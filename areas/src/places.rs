//! The small places of the open land and where life lives in them (the
//! world population plan, spec "Pockets and life in Veridia").
//!
//! Two steps, both pure and seeded, so the host, every guest and the map
//! tool get the same plan:
//!
//! 1. [`plan_pockets`]: **habitat pockets** (copses, thickets, tors, gullies,
//!    ponds...) from each region's `pockets` table (kinds per km²) and the
//!    kinds' rules in `data/world/pocket_kinds.json` ([`PocketKinds`]). How
//!    a kind looks is drawn elsewhere (Veridia's pockets); this only says
//!    where each one is, how big and turned how.
//! 2. [`place_life`]: groups (camp recipes) where their **habitat profile**
//!    (`data/areas/habitats/`, [`Habitat`]) wants to be: in the pockets
//!    they like, near water, away from towns, roads and camps, each kind
//!    keeping its territory.
//!
//! Nothing is laid on a grid. Candidates are drawn at random over the land,
//! scored, and picked by weighted sampling, and a slow noise (the region's
//! **clump field**) makes rich and poor stretches, so life gathers into
//! neighbourhoods with quiet land between them.

use crate::continent::Continent;
use crate::life::LifeLand;
use crate::noise::{fbm2, hash3, smoothstep, unit, Rng};
use crate::world::P2;
use crate::{read, spread, AreaError};
use serde::Deserialize;
use solvane_base::flat::{self, Frame};
use std::collections::BTreeMap;
use std::path::Path;

/// The land features a pocket rule or a home may name.
pub const FEATURES: [&str; 3] = ["meadow", "wood_edge", "wood"];

/// `data/world/pocket_kinds.json`.
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct PocketKinds {
    #[serde(default)]
    pub note: String,
    pub kinds: BTreeMap<String, PocketKind>,
}

/// Terrain shaping specification in `data/world/pocket_kinds.json`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, engine_shelf::Keep)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum HabitatTerrainSpec {
    #[default]
    None,
    /// Raised mound (`tor` flat-topped, `barrow` smooth grassed dome).
    Mound { height_m: [f32; 2] },
    /// Winding trough (`gully` steep walls, `dry_wash` broad shallow bed).
    Cut { depth_m: [f32; 2] },
    /// Watertight hollow (`pond`, `spring`, `waterhole`).
    Bowl {
        depth_m: [f32; 2],
        #[serde(default)]
        rim_m: f32,
    },
    /// Flat circular pad (`bivouac`, `waycamp`).
    Pad,
}

/// One kind of habitat pocket: its size and where it may appear.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct PocketKind {
    #[serde(default)]
    pub note: String,
    /// Footprint radius range (m); a long kind (gully) is this long and
    /// `width_m` wide.
    pub size_m: [f32; 2],
    #[serde(default)]
    pub width_m: Option<[f32; 2]>,
    /// A stage for camps: placed by camp recipes, not by a region's mix.
    #[serde(default)]
    pub stage: bool,
    /// Terrain shaping for whoever draws it (bowl, mound, cut, pad, none).
    #[serde(default)]
    pub terrain: HabitatTerrainSpec,
    #[serde(default)]
    pub rules: PocketRules,
    /// Extra pockets of the same kind close by (ponds, barrows, cairns).
    #[serde(default)]
    pub cluster: Option<Cluster>,
    /// The chance a den lies inside (where predators live).
    #[serde(default)]
    pub den_chance: f32,
}

/// Where a pocket kind may appear. Every field is optional.
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct PocketRules {
    /// Slope range (rise per metre) at its middle.
    #[serde(default)]
    pub slope: Option<[f32; 2]>,
    /// The land features it stands in (any when empty).
    #[serde(default)]
    pub features: Vec<String>,
    /// On a crest (higher than the land round it).
    #[serde(default)]
    pub crest: bool,
    /// In low ground (lower than the land round it).
    #[serde(default)]
    pub low: bool,
    /// Within this of a river or lake (m).
    #[serde(default)]
    pub water_within_m: Option<f32>,
    /// Water kinds may lie where the ground is wet; others keep dry.
    #[serde(default)]
    pub wet: bool,
    /// Distance range from a road's middle (m); `[min, max]`.
    #[serde(default)]
    pub road_m: Option<[f32; 2]>,
    /// At the edge of fields (hedge corners): a field within 40 m, none under it.
    #[serde(default)]
    pub field_edge: bool,
}

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Cluster {
    pub extra: [u32; 2],
    pub within_m: [f32; 2],
}

/// A habitat profile: how one camp recipe (a group) chooses its home.
/// `data/areas/habitats/<recipe id>.json`.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Habitat {
    #[serde(default)]
    pub note: String,
    /// Pocket kinds and land features it lives in, with a weight 0..1.
    pub homes: BTreeMap<String, f32>,
    /// Water it drinks at, within this (m); none: it does not need water.
    #[serde(default)]
    pub water_m: Option<f32>,
    /// Distances it keeps (m): `town` (from a settlement's edge), `road`,
    /// `camp` (from camps with a site).
    #[serde(default)]
    pub avoids: BTreeMap<String, f32>,
    /// Slope range of its home.
    #[serde(default = "any_slope")]
    pub slope: [f32; 2],
    /// Distance kept from groups of the same recipe.
    pub territory_m: f32,
    /// Chance that a roaming group drawn at a pocket stays to tend it.
    /// No effect on road patrols, starter rings or open-ground groups.
    #[serde(default)]
    pub resident_chance: f32,
    /// How it lives: loner, pair, herd, pack, perch, ambush, den, camp,
    /// patrol, haunt.
    pub way: String,
    /// When it is out: always, day, night, dawn, dusk.
    #[serde(default = "always")]
    pub active: Vec<String>,
    /// What it eats: `creature`s of the bestiary, wild animals too. Now and then it hunts one
    /// where a player can see it, and it comes to a carcass (`ai.json` `prey`).
    #[serde(default)]
    pub prey: Vec<String>,
    /// Lives only this near (m) to one of the region's giant trees: under a crown.
    #[serde(default)]
    pub giant_m: Option<f32>,
    /// Only this near to the sea's edge (m): who comes out of it, and who goes down to it.
    #[serde(default)]
    pub sea_m: Option<f32>,
}

impl Habitat {
    /// Whether `p` is as steep as it likes, and far enough from roads and towns.
    pub(crate) fn suits(&self, continent: &Continent, p: P2) -> bool {
        (self.slope[0]..=self.slope[1]).contains(&continent.slope(p[0], p[1])) && !self.shuns(continent, p)
    }

    /// Whether what it lives by is too far from `p`: its giant tree, or the sea.
    pub(crate) fn lacks(&self, continent: &Continent, p: P2) -> bool {
        self.giant_m.is_some_and(|m| !continent.near_giant(p, m))
            || self.sea_m.is_some_and(|m| continent.coast_distance(p[0], p[1]) > m)
    }

    /// Whether a road or a town is too near for it at `p`, or what it lives by too far.
    fn shuns(&self, continent: &Continent, p: P2) -> bool {
        let far = |what: &str| self.avoids.get(what).copied();
        self.lacks(continent, p)
            || far("road").is_some_and(|m| continent.road_at(p[0], p[1]).is_some_and(|r| r.distance < m))
            || far("town").is_some_and(|m| {
                (continent.map.places.iter())
                    .any(|pl| pl.kind == "settlement" && dist(pl.at, p) < pl.footprint_m.unwrap_or(0.0) + m)
            })
    }
}

fn any_slope() -> [f32; 2] {
    [0.0, 0.45]
}

fn always() -> Vec<String> {
    vec!["always".into()]
}

/// The ways a group may live.
pub const WAYS: [&str; 10] = [
    "loner", "pair", "herd", "pack", "perch", "ambush", "den", "camp", "patrol", "haunt",
];
pub use crate::times::{asks_the_sky, out_at, time_faults, Sky, SKIES, TIMES};

/// What a habitat may keep away from.
pub const AVOIDS: [&str; 3] = ["town", "road", "camp"];

/// How strongly a region's life gathers into neighbourhoods.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Clump {
    /// Size of the rich and poor stretches (m).
    pub wavelength_m: f32,
    /// The field swings between these factors.
    pub swing: [f32; 2],
}

impl Default for Clump {
    fn default() -> Self {
        Clump {
            wavelength_m: 450.0,
            swing: [0.1, 1.8],
        }
    }
}

impl Clump {
    /// The factor at a point (seeded per region).
    pub fn at(&self, seed: u64, p: P2) -> f32 {
        let n = fbm2(seed, p[0] / self.wavelength_m, p[1] / self.wavelength_m, 2) * 0.5 + 0.5;
        let n = smoothstep(0.15, 0.85, n);
        self.swing[0] + (self.swing[1] - self.swing[0]) * n
    }
}

impl PocketKinds {
    pub fn load(data: &Path) -> Result<PocketKinds, AreaError> {
        let k: PocketKinds = read(&data.join("world").join("pocket_kinds.json"))?;
        let mut why = Vec::new();
        for (id, k) in &k.kinds {
            if k.size_m[0] <= 0.0 || k.size_m[0] > k.size_m[1] {
                why.push(format!("pocket kind {id}: size_m from..to above 0"));
            }
            if let Some(w) = k.width_m {
                if w[0] <= 0.0 || w[0] > w[1] {
                    why.push(format!("pocket kind {id}: width_m from..to above 0"));
                }
            }
            for f in &k.rules.features {
                if !FEATURES.contains(&f.as_str()) {
                    why.push(format!("pocket kind {id}: feature {f} (use {FEATURES:?})"));
                }
            }
            if k.rules.crest && k.rules.low {
                why.push(format!("pocket kind {id}: crest or low, not both"));
            }
            if !(0.0..=1.0).contains(&k.den_chance) {
                why.push(format!("pocket kind {id}: den_chance 0..1"));
            }
            match k.terrain {
                HabitatTerrainSpec::Mound { height_m }
                    if height_m[0] < 0.0 || height_m[0] > height_m[1] =>
                {
                    why.push(format!("pocket kind {id}: mound height_m from..to >= 0"));
                }
                HabitatTerrainSpec::Cut { depth_m }
                    if depth_m[0] < 0.0 || depth_m[0] > depth_m[1] =>
                {
                    why.push(format!("pocket kind {id}: cut depth_m from..to >= 0"));
                }
                HabitatTerrainSpec::Bowl { depth_m, rim_m }
                    if depth_m[0] < 0.0 || depth_m[0] > depth_m[1] || rim_m < 0.0 =>
                {
                    why.push(format!(
                        "pocket kind {id}: bowl depth_m from..to >= 0 and rim_m >= 0"
                    ));
                }
                _ => {}
            }
        }
        if why.is_empty() {
            Ok(k)
        } else {
            Err(AreaError(why.join("; ")))
        }
    }
}

/// Reads the folder `data/areas/habitats` (one file per recipe) and checks it.
pub fn load_habitats(
    data: &Path,
    kinds: &PocketKinds,
) -> Result<BTreeMap<String, Habitat>, AreaError> {
    let h: BTreeMap<String, Habitat> = solvane_base::files::read_folder(&data.join("areas/habitats")).map_err(AreaError)?;
    let mut why = Vec::new();
    for (id, h) in &h {
        if h.homes.is_empty() {
            why.push(format!("habitat {id}: no homes"));
        }
        for (k, w) in &h.homes {
            if !FEATURES.contains(&k.as_str()) && !matches!(k.as_str(),"cave"|"tunnel"|"marsh_bank") && !kinds.kinds.contains_key(k) {
                why.push(format!(
                    "habitat {id}: home {k} is no pocket kind or feature"
                ));
            }
            if !(0.0..=1.0).contains(w) {
                why.push(format!("habitat {id}: home {k} weight 0..1"));
            }
        }
        for a in h.avoids.keys() {
            if !AVOIDS.contains(&a.as_str()) {
                why.push(format!("habitat {id}: avoids {a} (use {AVOIDS:?})"));
            }
        }
        if !(0.0..=1.0).contains(&h.resident_chance) {
            why.push(format!("habitat {id}: resident_chance 0..1"));
        }
        if !WAYS.contains(&h.way.as_str()) {
            why.push(format!("habitat {id}: way {} (use {WAYS:?})", h.way));
        }
        why.extend(time_faults(&h.active).into_iter().map(|f| format!("habitat {id}: {f}")));
        if h.territory_m < 0.0 || h.slope[0] > h.slope[1] {
            why.push(format!("habitat {id}: territory_m >= 0 and slope from..to"));
        }
    }
    if why.is_empty() {
        Ok(h)
    } else {
        Err(AreaError(why.join("; ")))
    }
}

/// A habitat pocket the plan put on the land.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedPocket {
    pub id: String,
    pub kind: String,
    pub region: String,
    pub at: P2,
    /// Footprint radius (its length for a long kind).
    pub radius_m: f32,
    /// Width of a long kind (gully, wash); `None` for round ones.
    pub width_m: Option<f32>,
    pub yaw_deg: f32,
    pub seed: u32,
    /// A den lies inside.
    pub den: bool,
}

/// Something the pockets and the life keep clear of: a story pocket, a
/// place of the map (its footprint), with the distance to keep.
#[derive(Clone, Debug)]
pub struct KeepOut {
    /// The story pocket's id (`pockets.json`).
    pub id: String,
    pub at: P2,
    pub radius_m: f32,
}

fn dist(a: P2, b: P2) -> f32 {
    flat::dist(a, b)
}

/// Random points over the land of region `ri`, seeded; and the share of
/// the region's bounding box that is its land (for its area in km²).
pub fn region_samples(continent: &Continent, ri: usize, n: usize, seed: u64) -> (Vec<P2>, f32) {
    let region = &continent.map.regions[ri];
    let pts: Vec<P2> = region.outline.iter().flatten().copied().collect();
    if pts.is_empty() {
        return (Vec::new(), 0.0);
    }
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in &pts {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
    }
    let mut out = Vec::new();
    let mut tried = 0usize;
    let mut rng = Rng::new(seed ^ (ri as u64 * 0x2545_F491));
    let box_km2 = (hi[0] - lo[0]) * (hi[1] - lo[1]) / 1e6;
    // Draw until n are on the region's land (or the box is plainly empty).
    while out.len() < n && tried < n * 40 {
        tried += 1;
        let p = [rng.range([lo[0], hi[0]]), rng.range([lo[1], hi[1]])];
        if continent.region_index(p[0], p[1]) == ri && continent.map.on_land(p) {
            out.push(p);
        }
    }
    let km2 = if tried == 0 {
        0.0
    } else {
        box_km2 * out.len() as f32 / tried as f32
    };
    (out, km2)
}

/// How much higher a point lies than the land 40 m round it (m).
pub fn prominence(continent: &Continent, p: P2) -> f32 {
    let h = continent.height(p[0], p[1]);
    let ring: f32 = (0..8)
        .map(|k| {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            continent.height(p[0] + 40.0 * a.cos(), p[1] + 40.0 * a.sin())
        })
        .sum::<f32>()
        / 8.0;
    h - ring
}

/// Conservative town farmland clearance (m) beyond a settlement's footprint,
/// matching `engine::settlement::farmland::farmland_reach(r) * 1.25 + 40.0`
/// used by `game::towns::MapTowns` so habitat pockets never land inside town
/// fields or farmsteads.
pub fn settlement_farm_clearance(pl: &crate::world::Place) -> f32 {
    if pl.kind != "settlement" {
        return 40.0;
    }
    if pl.in_map.is_none() && pl.size.is_some() && pl.culture.is_some() {
        let r = pl.footprint_m.unwrap_or(120.0);
        let reach = (90.0 + 2.2 * r).clamp(110.0, 420.0);
        reach * 1.25 + 40.0
    } else {
        60.0
    }
}

/// True if `(x, z)` lies inside any region farmland cell/margin/hedge or any
/// settlement's town farmland reach.
pub fn on_any_farmland(continent: &Continent, p: P2, margin_m: f32) -> bool {
    let [x, z] = p;
    if continent.is_farmland(x, z) || continent.field_at(x, z) > 0.01 {
        return true;
    }
    for pl in &continent.map.places {
        if pl.kind == "settlement"
            && pl.in_map.is_none()
            && pl.size.is_some()
            && pl.culture.is_some()
        {
            let edge = pl.footprint_m.unwrap_or(120.0);
            if dist(pl.at, p) < edge + settlement_farm_clearance(pl) + margin_m {
                return true;
            }
        }
    }
    false
}

/// Rules every habitat pocket keeps: towns and their fields, roads,
/// rivers, the map's other places, story pockets and the coast.
fn pocket_ground(
    continent: &Continent,
    p: P2,
    r: f32,
    rules: &PocketRules,
    keep: &[KeepOut],
) -> bool {
    let [x, z] = p;
    let map = &continent.map;
    if continent.coast_distance(x, z) < r + 10.0 || continent.outside_patch(x, z) < r + 40.0 {
        return false;
    }
    for pl in &map.places {
        let edge = if pl.kind == "settlement"
            && pl.in_map.is_none()
            && pl.size.is_some()
            && pl.culture.is_some()
        {
            pl.footprint_m.unwrap_or(120.0)
        } else {
            pl.footprint_m.unwrap_or(0.0)
        };
        let k = settlement_farm_clearance(pl);
        if dist(pl.at, p) < edge + k + r {
            return false;
        }
    }
    if keep.iter().any(|k| dist(k.at, p) < k.radius_m + r) {
        return false;
    }
    let road = continent
        .road_at(x, z)
        .map(|rd| rd.distance - rd.width_m * 0.5);
    let [rmin, rmax] = rules.road_m.unwrap_or([8.0, f32::MAX]);
    match road {
        Some(d) if d < rmin + r => return false,
        Some(d) if d > rmax => return false,
        None if rmax < f32::MAX => return false,
        _ => {}
    }
    if continent
        .river_at(x, z)
        .is_some_and(|rv| rv.distance < rv.width_m * 0.5 + if rules.wet { 4.0 } else { 15.0 } + r)
    {
        return false;
    }
    // Exclude all region farmland cells, margins, walls and hedgerows across
    // the pocket's footprint (`field_edge` kinds like `hedge_island` sit right
    // outside a field edge so keep their own core clear while allowing nearby fields).
    let farm_r = if rules.field_edge {
        (r * 0.55).max(3.5)
    } else if rules.wet {
        r + 14.0
    } else {
        r + 16.0
    };
    let on_field =
        |q: P2| continent.is_farmland(q[0], q[1]) || continent.field_at(q[0], q[1]) > 0.01;
    if on_field(p) {
        return false;
    }
    for ring in [farm_r * 0.5, farm_r] {
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            if on_field([x + ring * a.cos(), z + ring * a.sin()]) {
                return false;
            }
        }
    }
    if !rules.wet {
        // Dry under the middle and the rim.
        let dry = |q: P2| {
            continent
                .water_level(q[0], q[1])
                .is_none_or(|l| l < continent.height(q[0], q[1]) - 0.3)
        };
        let rim = (0..6).map(|k| {
            let a = k as f32 * std::f32::consts::TAU / 6.0;
            [x + r * a.cos(), z + r * a.sin()]
        });
        if !std::iter::once(p).chain(rim).all(dry) {
            return false;
        }
    }
    true
}

/// How well a pocket kind fits a point, 0..1 (0: it may not appear).
fn pocket_fit(
    continent: &Continent,
    land: &dyn LifeLand,
    kind: &PocketKind,
    p: P2,
    r: f32,
    keep: &[KeepOut],
) -> f32 {
    let rules = &kind.rules;
    if !pocket_ground(continent, p, r, rules, keep) {
        return 0.0;
    }
    let [x, z] = p;
    let mut fit = 1.0;
    if let Some([lo, hi]) = rules.slope {
        let s = continent.slope(x, z);
        if s < lo || s > hi {
            return 0.0;
        }
    }
    if !rules.features.is_empty() {
        match land.habitat(x, z) {
            Some(f) if rules.features.iter().any(|g| g == f) => {}
            _ => return 0.0,
        }
        // Woodland pockets (e.g. `glade`, `fallen_giant`) belong inside real forest,
        // not straddling a bare desert/mesa biome edge.
        if rules.features.len() == 1 && rules.features[0] == "wood" {
            let dominant = continent
                .regions_at(x, z)
                .into_iter()
                .map(|(_, w)| w)
                .fold(0.0f32, f32::max);
            if dominant < 0.90 {
                return 0.0;
            }
            let probe = r + 18.0;
            let wood_sides = [[probe, 0.0], [-probe, 0.0], [0.0, probe], [0.0, -probe]]
                .into_iter()
                .filter(|[dx, dz]| land.habitat(x + dx, z + dz) == Some("wood"))
                .count();
            if wood_sides < 3 {
                return 0.0;
            }
        }
    }
    if rules.crest || rules.low {
        let pr = prominence(continent, p);
        let v = if rules.crest { pr } else { -pr };
        if v < 0.3 {
            return 0.0;
        }
        fit *= smoothstep(0.3, 3.0, v).max(0.2);
    }
    if let Some(w) = rules.water_within_m {
        let near = continent
            .river_at(x, z)
            .map(|rv| rv.distance)
            .unwrap_or(f32::MAX)
            .min(continent.lake_distance(x, z));
        if near > w {
            return 0.0;
        }
    }
    if rules.field_edge {
        let near = (0..8).any(|k| {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            continent.field_at(x + 35.0 * a.cos(), z + 35.0 * a.sin()) > 0.3
        });
        if !near {
            return 0.0;
        }
    }
    fit
}

/// Weighted sampling without replacement (Efraimidis-Spirakis): every
/// candidate gets the key `u^(1/w)`; higher keys go first.
pub(crate) fn sample_order(scores: &[f32], seed: u64) -> Vec<usize> {
    let mut keyed: Vec<(f32, usize)> = scores
        .iter()
        .enumerate()
        .filter(|(_, &w)| w > 0.0)
        .map(|(i, &w)| {
            let u = unit(hash3(seed, i as i64, 0x5A3)).max(1e-6);
            (u.powf(1.0 / w), i)
        })
        .collect();
    keyed.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    keyed.into_iter().map(|(_, i)| i).collect()
}

/// The habitat pockets of every alpha region: each region's `mix` (kind ->
/// pockets per km²) over its land, clumped by its clump field.
pub fn plan_pockets(
    continent: &Continent,
    land: &dyn LifeLand,
    kinds: &PocketKinds,
    mixes: &BTreeMap<String, (BTreeMap<String, f32>, Clump)>,
    keep: &[KeepOut],
    seed: u64,
) -> Result<Vec<PlacedPocket>, AreaError> {
    let mut out: Vec<PlacedPocket> = story_parts(continent, kinds)?;
    for (ri, region) in continent.map.regions.iter().enumerate() {
        let Some((mix, clump)) = mixes.get(&region.id) else {
            continue;
        };
        if !region.alpha || mix.is_empty() {
            continue;
        }
        let rseed = hash3(seed, ri as i64, 0x90C);
        let (_, km2) = region_samples(continent, ri, 400, rseed);
        // Water kinds first (they anchor life), then big ones, then small.
        let mut order: Vec<(&String, &f32)> = mix.iter().collect();
        order.sort_by(|a, b| {
            let ka = &kinds.kinds[a.0];
            let kb = &kinds.kinds[b.0];
            kb.rules
                .wet
                .cmp(&ka.rules.wet)
                .then(kb.size_m[1].total_cmp(&ka.size_m[1]))
                .then(a.0.cmp(b.0))
        });
        let mut n = 0usize;
        for (ki, (kind_id, per_km2)) in order.into_iter().enumerate() {
            let kind = kinds.kinds.get(kind_id).ok_or_else(|| {
                AreaError(format!("region {}: no pocket kind {kind_id}", region.id))
            })?;
            let kseed = hash3(rseed, ki as i64, 0xC0DE);
            let mut rng = Rng::new(kseed);
            let want = (per_km2 * km2 * rng.range([0.8, 1.2])).round() as usize;
            if want == 0 {
                continue;
            }
            let (cands, _) = region_samples(continent, ri, want * 30 + 20, kseed);
            let sizes: Vec<f32> = cands.iter().map(|_| rng.range(kind.size_m)).collect();
            let scores = spread::each(cands.len(), |i| {
                let (p, r) = (cands[i], sizes[i]);
                pocket_fit(continent, land, kind, p, r.min(30.0), keep) * clump.at(rseed, p)
            });
            let mut placed = 0usize;
            for i in sample_order(&scores, kseed) {
                if placed >= want {
                    break;
                }
                let (p, r) = (cands[i], sizes[i]);
                if out.iter().any(|q| dist(q.at, p) < q.radius_m.max(r) + 10.0) {
                    continue;
                }
                let mut put = |p: P2, r: f32, rng: &mut Rng, out: &mut Vec<PlacedPocket>| {
                    out.push(PlacedPocket {
                        id: format!("{}_{}_{}", region.id, kind_id, n),
                        kind: kind_id.clone(),
                        region: region.id.clone(),
                        at: p,
                        radius_m: r,
                        width_m: kind.width_m.map(|w| rng.range(w)),
                        yaw_deg: rng.range([0.0, 360.0]),
                        seed: (rng.next_u64() >> 32) as u32,
                        den: rng.chance(kind.den_chance),
                    });
                    n += 1;
                };
                put(p, r, &mut rng, &mut out);
                placed += 1;
                if let Some(c) = &kind.cluster {
                    for _ in 0..rng.count(c.extra) {
                        let a = rng.f32() * std::f32::consts::TAU;
                        let d = rng.range(c.within_m);
                        let q = [p[0] + d * a.cos(), p[1] + d * a.sin()];
                        let rq = rng.range(kind.size_m);
                        if continent.region_index(q[0], q[1]) == ri
                            && pocket_fit(continent, land, kind, q, rq.min(30.0), keep) > 0.0
                            && !out
                                .iter()
                                .any(|o| dist(o.at, q) < o.radius_m.max(rq) + 10.0)
                        {
                            put(q, rq, &mut rng, &mut out);
                        }
                    }
                }
            }
        }
    }
    Ok(out)
}

/// The habitat pockets that make up composed story pockets (`parts` in
/// `pockets.json`): placed first and where the story says, not by the mix.
pub fn story_parts(
    continent: &Continent,
    kinds: &PocketKinds,
) -> Result<Vec<PlacedPocket>, AreaError> {
    let mut out = Vec::new();
    let Some(plan) = &continent.pockets else {
        return Ok(out);
    };
    for p in &plan.pockets {
        // One region for all of a place, the one its loose stones are of: on
        // a border grey boulders lay among red rock.
        let ri = continent.rock_region(p.spec.at[0], p.spec.at[1]);
        for (i, part) in p.spec.parts.iter().enumerate() {
            let kind = kinds.kinds.get(&part.kind).ok_or_else(|| {
                AreaError(format!("story pocket {}: no pocket kind {}", p.spec.id, part.kind))
            })?;
            if part.radius_m <= 0.0 {
                return Err(AreaError(format!("story pocket {}: part {i} radius_m > 0", p.spec.id)));
            }
            let at = p.world_xz(part.at[0], part.at[1]);
            // A real threshold replaces the decorative mound and its sealed
            // doorway together. Keep the original indices of all other parts.
            if part.kind == "barrow"
                && continent
                    .dungeons
                    .iter()
                    .any(|w| w.mouths().any(|m| flat::dist(m.at, at) <= part.radius_m))
            {
                continue;
            }
            out.push(PlacedPocket {
                id: format!("{}_{}_{}", p.spec.id, part.kind, i),
                kind: part.kind.clone(),
                region: continent.map.regions[ri].id.clone(),
                at,
                radius_m: part.radius_m,
                width_m: part.width_m.or(kind.width_m.map(|w| (w[0] + w[1]) * 0.5)),
                yaw_deg: (p.spec.yaw_deg + part.yaw_deg).rem_euclid(360.0),
                seed: (hash3(p.spec.seed, i as i64, 0x57A7) >> 32) as u32,
                den: part.den,
            });
        }
    }
    Ok(out)
}

/// Where a group of one recipe may live and how much it wants each spot.
pub struct Home {
    pub at: P2,
    /// The pocket it lives in, if any.
    pub pocket: Option<usize>,
    pub score: f32,
}

/// Scores the homes a habitat may take in region `ri`: its liked pockets
/// and random spots of its liked land features, by its needs and fears.
/// `ok(p)`: the camp's own ground rules (slope, water, towns); `level_fit(p)`
/// 0..1 how well the level field suits the recipe there.
#[allow(clippy::too_many_arguments)]
pub fn homes(
    continent: &Continent,
    land: &dyn LifeLand,
    habitat: &Habitat,
    pockets: &[ResolvedHabitatPocket],
    ri: usize,
    want: usize,
    clump: &Clump,
    seed: u64,
    ok: &(dyn Fn(P2) -> bool + Sync),
    level_fit: &(dyn Fn(P2) -> f32 + Sync),
) -> Vec<Home> {
    let region = &continent.map.regions[ri].id;
    let mut cands: Vec<(P2, Option<usize>, f32)> = Vec::new();
    let mut rng = Rng::new(seed ^ 0x40E5);
    for (i, pk) in pockets.iter().enumerate() {
        if &pk.region != region {
            continue;
        }
        if let Some(&w) = habitat.homes.get(&pk.kind) {
            let at = pk.home_at(&mut rng);
            let w = if pk.den && matches!(habitat.way.as_str(), "den" | "loner" | "pack") {
                (w * 1.3).min(1.0)
            } else {
                w
            };
            cands.push((at, Some(i), w));
        }
    }
    // A meadow gets many fallback samples per group but a matching
    // pocket gets just one. Compensate for that sampling ratio after
    // the suitability cut so a liked home is not drowned out by volume.
    const SAMPLES_PER_GROUP: usize = 25;
    let land_w: Vec<(&str, f32)> = FEATURES
        .iter()
        .filter_map(|f| habitat.homes.get(*f).map(|w| (*f, *w)))
        .collect();
    if !land_w.is_empty() {
        let (pts, _) = region_samples(continent, ri, want * SAMPLES_PER_GROUP + 20, seed ^ 0x1A4D);
        let features = spread::map(&pts, |p| land.habitat(p[0], p[1]));
        for (p, feature) in pts.into_iter().zip(features) {
            let Some(f) = feature else {
                continue;
            };
            if let Some((_, w)) = land_w.iter().find(|(g, _)| *g == f) {
                cands.push((p, None, *w));
            }
        }
    }
    let rseed = hash3(seed, ri as i64, 0x90C);
    let homes = spread::map(&cands, |&(p, pocket, w)| {
        // A spot at a pocket's edge may fall over the region's border.
        if continent.region_index(p[0], p[1]) != ri {
            return None;
        }
        let s = continent.slope(p[0], p[1]);
        if s < habitat.slope[0] || s > habitat.slope[1] || !ok(p) {
            return None;
        }
        let mut score = w * clump.at(rseed, p) * level_fit(p);
        if let Some(wm) = habitat.water_m {
            let near = continent
                .river_at(p[0], p[1])
                .map(|rv| rv.distance)
                .unwrap_or(f32::MAX)
                .min(continent.lake_distance(p[0], p[1]))
                .min(
                    pockets
                        .iter()
                        .filter(|q| {
                            q.kind == "pond" || q.kind == "spring" || q.kind == "waterhole"
                        })
                        .map(|q| dist(q.at, p))
                        .fold(f32::MAX, f32::min),
                );
            score *= if near <= wm { 1.0 } else { 0.35 };
        }
        if habitat.shuns(continent, p) {
            return None;
        }
        (score > 0.02).then_some(Home {
            at: p,
            pocket,
            score: if pocket.is_some() {
                score * SAMPLES_PER_GROUP as f32
            } else {
                score
            },
        })
    });
    homes.into_iter().flatten().collect()
}

/// Picks up to `want` homes by weighted sampling, each keeping
/// `territory_m` from the others of its recipe (`same`) and `gap_m` from
/// every group (`all`), and `camp_m` from camps with a site (`camps`).
#[allow(clippy::too_many_arguments)]
pub fn pick_homes(
    homes: &[Home],
    want: usize,
    territory_m: f32,
    gap_m: f32,
    camp_m: f32,
    same: &mut Vec<P2>,
    all: &[P2],
    camps: &[P2],
    seed: u64,
) -> Vec<usize> {
    let scores: Vec<f32> = homes.iter().map(|h| h.score).collect();
    let mut out = Vec::new();
    for i in sample_order(&scores, seed) {
        if out.len() >= want {
            break;
        }
        let p = homes[i].at;
        if same.iter().any(|&q| dist(q, p) < territory_m)
            || all.iter().any(|&q| dist(q, p) < gap_m)
            || camps.iter().any(|&q| dist(q, p) < camp_m)
            || out.iter().any(|&j: &usize| dist(homes[j].at, p) < gap_m)
        {
            continue;
        }
        same.push(p);
        out.push(i);
    }
    out
}

/// Spread of the nearest-neighbour distances of `pts` (standard deviation
/// over mean): about 0.52 for points thrown at random, near 0 for a grid.
pub fn spacing_spread(pts: &[P2]) -> f32 {
    if pts.len() < 3 {
        return 1.0;
    }
    let nn: Vec<f32> = pts
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            pts.iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, &q)| dist(p, q))
                .fold(f32::MAX, f32::min)
        })
        .collect();
    let mean = nn.iter().sum::<f32>() / nn.len() as f32;
    let var = nn.iter().map(|d| (d - mean).powi(2)).sum::<f32>() / nn.len() as f32;
    var.sqrt() / mean.max(1e-3)
}

// ------------------------------------------------------------ compiled habitat plan

/// Bucket cell size (m) for [`HabitatPocketPlan`]'s spatial index.
const HABITAT_BUCKET_M: f32 = 128.0;

/// All 17 open-land habitat pocket kinds (excluding the 4 camp stages).
pub const HABITAT_KINDS: [&str; 17] = [
    "copse",
    "thicket",
    "hedge_island",
    "tor",
    "outcrop",
    "boulder_field",
    "gully",
    "dry_wash",
    "pond",
    "spring",
    "waterhole",
    "fallen_giant",
    "glade",
    "wall_stub",
    "barrow",
    "cairn",
    "acacia_island",
];

/// A flat circular pad shaped under a `bivouac` or `waycamp` camp stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CampPad {
    pub at: P2,
    pub radius_m: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, engine_shelf::Keep)]
struct ResolvedCampPad {
    at: P2,
    center_y: f32,
    radius_m: f32,
    aabb: [f32; 4],
}

/// Concrete, deterministically sampled terrain shaping for one habitat pocket.
#[derive(Clone, Copy, Debug, PartialEq, engine_shelf::Keep)]
pub enum ResolvedHabitatTerrain {
    None,
    Mound {
        height_m: f32,
        flat_top: bool,
    },
    Cut {
        depth_m: f32,
        width_m: f32,
        bend_amp: f32,
    },
    Bowl {
        depth_m: f32,
        rim_m: f32,
        /// Minimum un-shaped rim/center height anchoring the watertight basin.
        basin_ref: f32,
        water_y: Option<f32>,
        /// Length (m) of the downhill seep runnel for `spring` (0 otherwise).
        runnel_m: f32,
    },
    Pad,
}

/// Semantic ground patina painted by habitat pockets; resolved to Palette layer
/// indices in `game/src/land.rs` via region roles or `Palette::index_of`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HabitatPaint {
    /// Wet mossy hollow (spring seep, fallen giant hollow, wet pond edge).
    MossHollow,
    /// Muddy/trampled water margin (pond, waterhole).
    Mud,
    /// Bare trodden dirt (thicket hollow, den apron, waterhole outer ring).
    TroddenEarth,
    /// Stony bed & scree (gully bed, boulder field, cairn foot).
    RiverStones,
    /// Sandy/pebble wash bed (dry_wash, arid gully).
    Gravel,
    /// Forest floor needle/leaf litter (copse interior).
    ForestLitter,
    /// Sunlit flower-rich meadow turf (glade).
    MeadowGlade,
    /// Arid red dust / termite apron (acacia_island termite patch).
    RedDust,
    /// Region talus / scree under rocks (tor, outcrop, boulder_field).
    RegionTalus,
    /// Region bank surface (pond/waterhole outer apron).
    RegionBank,
    /// Region natural turf/floor surface (keeps `tor` mounds grassy between
    /// jointed blocks instead of slope-triggered chalk-pebble talus).
    RegionFloor,
}

/// A compiled habitat pocket ready for O(1) terrain shaping, ground painting,
/// water queries, tree clearing, and streamed per-tile prop placement.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct ResolvedHabitatPocket {
    pub id: String,
    pub kind: String,
    pub region: String,
    pub at: P2,
    /// Un-shaped ground height at `at`.
    pub center_y: f32,
    /// Footprint radius (m); total length (m) for `gully` and `dry_wash`.
    pub radius_m: f32,
    /// Width (m) for `gully` and `dry_wash`; `None` for round kinds.
    pub width_m: Option<f32>,
    /// Orientation in degrees (0 = +Z, 90 = +X). Auto-aligned downhill for
    /// `gully`, `dry_wash`, and `spring` when local slope > 0.04.
    pub yaw_deg: f32,
    pub seed: u32,
    pub den: bool,
    pub terrain: ResolvedHabitatTerrain,
    /// World AABB `[min_x, min_z, max_x, max_z]`.
    pub aabb: [f32; 4],
}

impl ResolvedHabitatPocket {
    /// Pick one camp centre in the actual shape. Mutate only via `homes` or `overland_cells`.
    pub(crate) fn home_at(&self, rng: &mut Rng) -> P2 {
        let a = rng.f32() * std::f32::consts::TAU;
        let t = rng.f32();
        match self.terrain {
            ResolvedHabitatTerrain::Cut { width_m, .. } => {
                let z = (t - 0.5) * 0.66 * self.radius_m;
                self.to_world(self.cut_centerline_x(z) + a.sin() * width_m * 0.1, z)
            }
            ResolvedHabitatTerrain::Bowl { .. } => {
                // Outside the dug bed, still on its raised bank.
                let d = self.bowl_radius() * (0.90 + 0.09 * t);
                self.to_world(a.cos() * d, a.sin() * d)
            }
            _ if self.kind == "fallen_giant" => {
                let side = if a.sin() < 0.0 { -1.0 } else { 1.0 };
                self.to_world(side * self.radius_m * 0.54, (t - 0.5) * self.radius_m * 0.8)
            }
            _ => {
                let d = self.radius_m * (0.38 + 0.46 * t);
                self.to_world(a.cos() * d, a.sin() * d)
            }
        }
    }

    /// Transform world `(x, z)` into pocket-local `(lx, lz)` where `+lz` points
    /// along `yaw_deg` (sin, cos) and `+lx` points perpendicular right (cos, -sin).
    #[inline]
    pub fn to_local(&self, x: f32, z: f32) -> (f32, f32) {
        let [lx, lz] = Frame::new(self.at, self.yaw_deg).to_own([x, z]);
        (lx, lz)
    }

    /// Transform pocket-local `(lx, lz)` into world `[x, z]`.
    #[inline]
    pub fn to_world(&self, lx: f32, lz: f32) -> P2 {
        Frame::new(self.at, self.yaw_deg).to_world([lx, lz])
    }

    /// Centerline lateral S-bend offset `cx` (m) at longitudinal coordinate `lz`
    /// for `gully` and `dry_wash`.
    #[inline]
    pub fn cut_centerline_x(&self, lz: f32) -> f32 {
        let half_len = (self.radius_m * 0.5).max(1.0);
        match self.terrain {
            ResolvedHabitatTerrain::Cut { bend_amp, .. } => {
                bend_amp * (lz / half_len * std::f32::consts::PI).sin()
            }
            _ => 0.0,
        }
    }

    /// Gentle downhill meander lateral offset `cx` (m) for a `spring`'s runnel.
    #[inline]
    pub fn spring_runnel_x(&self, lz: f32) -> f32 {
        let sign = if self.seed & 1 == 0 { 1.0 } else { -1.0 };
        sign * 1.1 * (lz * 0.24).sin()
    }

    /// Half-length of a `fallen_giant` trunk (m); butt root-plate sits at `-half`,
    /// crown tip at `+half` (14-20 m total trunk length).
    #[inline]
    pub fn fallen_trunk_half(&self) -> f32 {
        (self.radius_m * 0.42).clamp(7.0, 10.0)
    }

    /// Effective bowl radius (m); enforces `>= 4.5 m` for `spring` so the water
    /// plane never rasterizes into stepped squares on the 1 m water grid.
    #[inline]
    pub fn bowl_radius(&self) -> f32 {
        if self.kind == "spring" {
            self.radius_m.max(4.5)
        } else {
            self.radius_m.max(1.0)
        }
    }

    /// World `[x, z]` of the dug root-pit hollow right behind a `fallen_giant`'s
    /// standing root plate.
    pub fn fallen_root_pit(&self) -> Option<P2> {
        if self.kind != "fallen_giant" {
            return None;
        }
        let butt_z = -self.fallen_trunk_half() - 0.85;
        Some(self.to_world(0.0, butt_z))
    }

    /// Canonical world `[x, z]` and outward-facing `yaw_deg` of the `den` mouth
    /// when `self.den == true`, tucked naturally into the pocket's shelter.
    pub fn den_anchor(&self) -> Option<(P2, f32)> {
        if !self.den {
            return None;
        }
        let side = if (self.seed >> 3) & 1 == 0 { 1.0 } else { -1.0 };
        let (lx, lz, rel_yaw) = match self.kind.as_str() {
            "fallen_giant" => {
                // Tucked right under the root-plate hollow facing outward.
                let butt_z = -self.fallen_trunk_half();
                (side * 0.9, butt_z - 0.95, 180.0 + side * 22.0)
            }
            "outcrop" => (0.0, 1.3, 0.0),
            "tor" => (0.0, self.radius_m * 0.62, 0.0),
            "gully" | "dry_wash" => {
                let hw = self.width_m.unwrap_or(8.0) * 0.5;
                let lz = self.radius_m * 0.12 * side;
                let cx = self.cut_centerline_x(lz);
                (
                    cx + side * (hw * 0.55),
                    lz,
                    if side > 0.0 { 270.0 } else { 90.0 },
                )
            }
            "thicket" | "hedge_island" => (
                side * self.radius_m * 0.36,
                self.radius_m * 0.36,
                side * 35.0,
            ),
            "wall_stub" => (side * 1.45, 1.65, side * 12.0),
            "acacia_island" => (
                side * self.radius_m * 0.32,
                self.radius_m * 0.25,
                side * 40.0,
            ),
            _ => (side * (self.radius_m * 0.28).min(4.0), 1.4, side * 25.0),
        };
        let pos = self.to_world(lx, lz);
        let yaw = (self.yaw_deg + rel_yaw).rem_euclid(360.0);
        Some((pos, yaw))
    }

    /// Organic radially-warped effective radius for `tor` mounds.
    #[inline]
    fn tor_eff_radius(&self, dx: f32, dz: f32) -> f32 {
        let r = self.radius_m.max(1.0);
        let w = fbm2(self.seed as u64 ^ 0x70A, dx / r * 1.4, dz / r * 1.4, 2);
        r * (0.88 + 0.20 * w)
    }

    /// Shape terrain height `h` at `(x, z)` for this pocket.
    fn shape_height(&self, x: f32, z: f32, mut h: f32) -> f32 {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        let d = dx.hypot(dz);
        match self.terrain {
            ResolvedHabitatTerrain::None => {}
            ResolvedHabitatTerrain::Mound { height_m, flat_top } => {
                if flat_top {
                    let r_eff = self.tor_eff_radius(dx, dz);
                    let u = d / r_eff;
                    if u < 1.28 {
                        let f = if u < 0.36 {
                            1.0
                        } else {
                            1.0 - smoothstep(0.36, 1.28, u)
                        };
                        h += height_m * f;
                    }
                } else {
                    let u = d / self.radius_m.max(1.0);
                    if u < 1.05 {
                        let f = (1.0 - smoothstep(0.0, 1.05, u)).powf(1.35);
                        h += height_m * f;
                    }
                }
            }
            ResolvedHabitatTerrain::Cut {
                depth_m, width_m, ..
            } => {
                let (lx, lz) = self.to_local(x, z);
                let half_len = (self.radius_m * 0.5).max(1.0);
                if lz.abs() < half_len {
                    let cx = self.cut_centerline_x(lz);
                    let lat = (lx - cx).abs();
                    let hw = (width_m * 0.5).max(1.0);
                    let edge = hw * 1.24;
                    if lat < edge {
                        let end_t = 1.0 - smoothstep(half_len * 0.72, half_len, lz.abs());
                        let wall = if self.kind == "gully" {
                            // Crisp recessed U-trough with sloped banks (deep enough to read
                            // clearly at 2.5 m without ever going vertical).
                            1.0 - smoothstep(hw * 0.28, hw * 1.16, lat)
                        } else {
                            // Broad shallow dish with clear cut banks.
                            1.0 - smoothstep(hw * 0.28, hw * 1.20, lat)
                        };
                        h -= depth_m * end_t * wall;
                    }
                }
            }
            ResolvedHabitatTerrain::Bowl {
                depth_m,
                rim_m,
                basin_ref,
                runnel_m,
                ..
            } => {
                let r = self.bowl_radius();
                let u = d / r;
                if u < 1.52 {
                    // Gently lift any low downhill rim arc all the way past the
                    // `1.20 * r` water-mask boundary so the terrain surface itself
                    // clips a smooth round shoreline with zero square grid edges.
                    let rim_floor = basin_ref + rim_m + 0.36;
                    if u >= 0.58 && u < 1.50 {
                        let rim_w = smoothstep(0.58, 0.80, u) * (1.0 - smoothstep(1.25, 1.50, u));
                        let lift = (rim_floor - h).max(0.0) + rim_m * 0.65;
                        h += lift * rim_w;
                    }
                    if u < 0.90 {
                        let bed = basin_ref - depth_m;
                        let pit_w = 1.0 - smoothstep(0.24, 0.88, u);
                        let target = h.min(rim_floor) + (bed - h.min(rim_floor)) * pit_w;
                        h = h.min(target);
                    }
                }
                // Subtle downhill seep swale for `spring` starting strictly outside
                // the watertight rim (`lz > 1.32 * r`) so it never breaches the pool.
                if runnel_m > 0.0 {
                    let (lx, lz) = self.to_local(x, z);
                    if lz > r * 1.32 && lz < runnel_m {
                        let cx = self.spring_runnel_x(lz);
                        let lat = (lx - cx).abs();
                        if lat < 1.9 {
                            let along = smoothstep(r * 1.32, r * 1.65, lz)
                                * (1.0 - smoothstep(runnel_m * 0.75, runnel_m, lz));
                            let across = 1.0 - smoothstep(0.45, 1.9, lat);
                            h -= 0.16 * along * across;
                        }
                    }
                }
            }
            ResolvedHabitatTerrain::Pad => {
                let r = self.radius_m.max(1.0);
                let outer = r * 1.35;
                if d < outer {
                    let w = 0.85 * (1.0 - smoothstep(r * 0.55, outer, d));
                    h += (self.center_y - h) * w;
                }
            }
        }
        // Dramatic torn-up root-pit crater under `fallen_giant` root plate.
        if let Some(pit) = self.fallen_root_pit() {
            let pd = flat::dist([x, z], pit);
            if pd < 4.2 {
                let w = 1.0 - smoothstep(0.65, 4.2, pd);
                h -= 1.15 * w;
            }
        }
        // Small dug earth scoop in front of a `den` mouth.
        if let Some((dp, dyaw)) = self.den_anchor() {
            let dd = flat::dist([x, z], Frame::new(dp, dyaw).to_world([0.0, 0.85]));
            if dd < 2.2 {
                let w = 1.0 - smoothstep(0.4, 2.2, dd);
                h -= 0.40 * w;
            }
        }
        h
    }

    /// Water surface level inside `pond`, `spring` pool, or `waterhole`.
    fn water_level(&self, x: f32, z: f32) -> Option<f32> {
        let ResolvedHabitatTerrain::Bowl {
            water_y: Some(wy), ..
        } = self.terrain
        else {
            return None;
        };
        let d = flat::dist([x, z], self.at);
        // Extend cleanly past the shoreline into the raised watertight rim (`1.20 * r`)
        // so Engine's water plane is clipped strictly by the smooth terrain slope, never
        // by 1 m square water grid cells.
        (d < self.bowl_radius() * 1.20).then_some(wy)
    }

    /// Whether wild trees should be suppressed at `(x, z)` so they don't clip
    /// into this pocket's interior or sculpted rim.
    fn clears_trees(&self, x: f32, z: f32) -> bool {
        let d = flat::dist([x, z], self.at);
        match self.kind.as_str() {
            "glade" => d < self.radius_m * 0.92,
            "barrow" => d < self.radius_m * 1.15,
            "pond" | "waterhole" => d < self.bowl_radius() * 1.22,
            "spring" => {
                if d < self.bowl_radius() * 1.25 {
                    return true;
                }
                if let ResolvedHabitatTerrain::Bowl { runnel_m, .. } = self.terrain {
                    let (lx, lz) = self.to_local(x, z);
                    if lz > 0.0 && lz < runnel_m {
                        return (lx - self.spring_runnel_x(lz)).abs() < 2.6;
                    }
                }
                false
            }
            "gully" | "dry_wash" => {
                let (lx, lz) = self.to_local(x, z);
                let half_len = self.radius_m * 0.5;
                let hw = self.width_m.unwrap_or(8.0) * 0.5;
                lz.abs() < half_len + 1.5 && (lx - self.cut_centerline_x(lz)).abs() < hw + 1.8
            }
            "tor" => d < self.radius_m * 0.85,
            "copse" => d < self.radius_m * 0.65,
            "thicket" => d < self.radius_m * 0.80,
            "acacia_island" => d < self.radius_m * 1.15,
            "hedge_island" | "outcrop" | "wall_stub" | "cairn" => d < self.radius_m * 0.78,
            "fallen_giant" => {
                let (lx, lz) = self.to_local(x, z);
                let half = self.fallen_trunk_half();
                lz.abs() < half + 7.5 && lx.abs() < 12.5
            }
            "boulder_field" => d < self.radius_m * 0.95,
            _ => false,
        }
    }

    /// Suppress voxel cliff-face rock blocks over sculpted habitat bowls, mounds,
    /// and troughs so their earth/turf rims read cleanly.
    fn suppresses_cliffs(&self, x: f32, z: f32) -> bool {
        match self.kind.as_str() {
            "tor" | "barrow" => flat::dist([x, z], self.at) < self.radius_m * 1.3,
            "pond" | "spring" | "waterhole" => {
                flat::dist([x, z], self.at) < self.bowl_radius() * 1.45
            }
            "gully" | "dry_wash" => {
                let (lx, lz) = self.to_local(x, z);
                let half_len = self.radius_m * 0.5;
                let hw = self.width_m.unwrap_or(8.0) * 0.5;
                lz.abs() < half_len + 2.0 && (lx - self.cut_centerline_x(lz)).abs() < hw * 1.35
            }
            _ => false,
        }
    }

    /// Grass green factor (`0.0..=1.5`) applied inside this pocket.
    fn grass_factor(&self, x: f32, z: f32) -> f32 {
        let d = flat::dist([x, z], self.at);
        let r = self.radius_m.max(1.0);
        let mut factor: f32 = match self.kind.as_str() {
            "glade" => {
                let w = 1.0 - smoothstep(r * 0.55, r * 1.0, d);
                1.0 + 0.50 * w
            }
            "pond" => {
                let br = self.bowl_radius();
                let bare = 1.0 - smoothstep(br * 0.72, br * 1.12, d);
                (1.0 - 0.90 * bare).max(0.05)
            }
            "waterhole" => {
                let br = self.bowl_radius();
                let bare = 1.0 - smoothstep(br * 0.85, br * 1.32, d);
                (1.0 - 0.95 * bare).max(0.02)
            }
            "spring" => {
                let br = self.bowl_radius();
                let mut f = 1.0f32;
                if d < br * 1.05 {
                    f = f.min(0.18 + 0.82 * smoothstep(br * 0.55, br * 1.05, d));
                }
                if let ResolvedHabitatTerrain::Bowl { runnel_m, .. } = self.terrain {
                    let (lx, lz) = self.to_local(x, z);
                    if lz > br * 0.75 && lz < runnel_m {
                        let lat = (lx - self.spring_runnel_x(lz)).abs();
                        if lat < 3.0 {
                            let boost = (1.0 - smoothstep(0.8, 3.0, lat))
                                * (1.0 - smoothstep(runnel_m * 0.75, runnel_m, lz));
                            f = f.max(1.0 + 0.35 * boost);
                        }
                    }
                }
                f
            }
            "gully" | "dry_wash" => {
                let (lx, lz) = self.to_local(x, z);
                let half_len = r * 0.5;
                let hw = self.width_m.unwrap_or(8.0) * 0.5;
                if lz.abs() < half_len {
                    let lat = (lx - self.cut_centerline_x(lz)).abs();
                    let w = (1.0 - smoothstep(hw * 0.4, hw * 0.95, lat))
                        * (1.0 - smoothstep(half_len * 0.75, half_len, lz.abs()));
                    (1.0 - 0.88 * w).max(0.06)
                } else {
                    1.0
                }
            }
            "thicket" => {
                // Trodden hollow inside the dense shrub ring.
                let w = 1.0 - smoothstep(r * 0.22, r * 0.48, d);
                1.0 - 0.65 * w
            }
            "wall_stub" => {
                // Slightly shorter turf right around the ruined masonry foot so
                // cut-stone walls and fallen drums read clearly from walking height.
                let w = 1.0 - smoothstep(r * 0.25, r * 0.62, d);
                1.0 - 0.55 * w
            }
            "cairn" | "boulder_field" => {
                let w = 1.0 - smoothstep(r * 0.35, r * 0.85, d);
                1.0 - 0.52 * w
            }
            "acacia_island" => {
                // Flattened dry steppe patch right around the prominent termite mound.
                let (lx, lz) = self.to_local(x, z);
                let td = lx.hypot(lz - 2.2);
                if td < 4.2 {
                    1.0 - 0.80 * (1.0 - smoothstep(1.4, 4.2, td))
                } else {
                    1.0
                }
            }
            _ => 1.0,
        };
        if let Some((dp, dyaw)) = self.den_anchor() {
            let dd = flat::dist([x, z], dp);
            let apron = flat::dist([x, z], Frame::new(dp, dyaw).to_world([0.0, 1.5]));
            let dmin = dd.min(apron);
            if dmin < 3.4 {
                factor = factor.min(0.04 + 0.96 * smoothstep(1.3, 3.4, dmin));
            }
        }
        factor
    }

    /// Wildflower/tussock factor (`0.0..=2.0`) applied inside this pocket.
    fn wild_factor(&self, x: f32, z: f32) -> f32 {
        let d = flat::dist([x, z], self.at);
        let r = self.radius_m.max(1.0);
        let mut factor = match self.kind.as_str() {
            "glade" => {
                let w = 1.0 - smoothstep(r * 0.55, r * 1.0, d);
                1.0 + 1.0 * w
            }
            "pond" | "waterhole" | "gully" | "dry_wash" => self.grass_factor(x, z).min(1.0),
            _ => 1.0,
        };
        if let Some((dp, dyaw)) = self.den_anchor() {
            let dd = flat::dist([x, z], dp);
            let apron = flat::dist([x, z], Frame::new(dp, dyaw).to_world([0.0, 1.5]));
            let dmin = dd.min(apron);
            if dmin < 3.4 {
                factor = factor.min(0.04 + 0.96 * smoothstep(1.3, 3.4, dmin));
            }
        }
        factor
    }

    /// Ragged ground paint patina at `(x, z)`, if any.
    fn paint_at(&self, x: f32, z: f32) -> Option<(HabitatPaint, f32)> {
        let r = self.radius_m.max(1.0);
        let d = flat::dist([x, z], self.at);
        let ragged = fbm2(self.seed as u64 ^ 0x5A17, x * 0.14, z * 0.14, 2) * 0.22;
        let mut best: Option<(HabitatPaint, f32)> = None;
        let mut consider = |kind: HabitatPaint, s: f32| {
            let s = s.clamp(0.0, 1.0);
            if s > 0.02 && best.is_none_or(|(_, b)| s > b) {
                best = Some((kind, s));
            }
        };

        match self.kind.as_str() {
            "copse" => {
                let u = d / r + ragged;
                consider(
                    HabitatPaint::ForestLitter,
                    0.78 * (1.0 - smoothstep(0.45, 0.96, u)),
                );
            }
            "thicket" => {
                let u = d / r + ragged * 0.7;
                consider(
                    HabitatPaint::TroddenEarth,
                    0.72 * (1.0 - smoothstep(0.20, 0.52, u)),
                );
            }
            // Keep `tor` mounds in natural grass/turf between the jointed blocks
            // so slope-triggered `TALUS`/`CLIFF` chalk-pebble scatter never puts
            // floating white flints on the mound flanks.
            "tor" => {
                let u = d / r;
                consider(
                    HabitatPaint::RegionFloor,
                    0.94 * (1.0 - smoothstep(0.75, 1.32, u)),
                );
            }
            "outcrop" => {
                let u = d / r + ragged;
                consider(
                    HabitatPaint::RegionTalus,
                    0.70 * (1.0 - smoothstep(0.42, 0.96, u)),
                );
            }
            "boulder_field" => {
                // Blend natural woodland litter/earth with patchy talus so hillsides
                // never turn into a uniform tiled cobblestone sheet.
                let u = d / r + ragged;
                consider(
                    HabitatPaint::ForestLitter,
                    0.62 * (1.0 - smoothstep(0.45, 0.98, u)),
                );
                let patch = fbm2(self.seed as u64 ^ 0xB01D, x * 0.18, z * 0.18, 2);
                if patch > 0.05 {
                    consider(
                        HabitatPaint::RegionTalus,
                        0.48 * (1.0 - smoothstep(0.30, 0.88, u)),
                    );
                }
            }
            "gully" => {
                let (lx, lz) = self.to_local(x, z);
                let half_len = r * 0.5;
                let hw = self.width_m.unwrap_or(8.0) * 0.5;
                if lz.abs() < half_len {
                    let lat = (lx - self.cut_centerline_x(lz)).abs();
                    let along = 1.0 - smoothstep(half_len * 0.68, half_len, lz.abs());
                    let bank = 1.0 - smoothstep(hw * 0.45, hw * 1.08, lat + ragged * hw);
                    let inner = 1.0 - smoothstep(hw * 0.18, hw * 0.64, lat + ragged * hw * 0.8);
                    // Earthy eroded inner banks + patchy gravel/cobble channel floor
                    // (breaks up evenly-tiled cobblestone repeats and flat tan ends).
                    consider(HabitatPaint::RegionBank, 0.72 * along * bank);
                    let patch = fbm2(self.seed as u64 ^ 0x6011, x * 0.22, z * 0.22, 2);
                    let bed_paint = if self.region == "grom_vash_the_red_crags"
                        || self.region == "the_eastern_bloodsteppe"
                        || patch < 0.08
                    {
                        HabitatPaint::Gravel
                    } else {
                        HabitatPaint::RiverStones
                    };
                    consider(bed_paint, 0.82 * along * inner);
                }
            }
            "dry_wash" => {
                let (lx, lz) = self.to_local(x, z);
                let half_len = r * 0.5;
                let hw = self.width_m.unwrap_or(10.0) * 0.5;
                if lz.abs() < half_len {
                    let lat = (lx - self.cut_centerline_x(lz)).abs();
                    let along = 1.0 - smoothstep(half_len * 0.74, half_len, lz.abs());
                    // Cobble-strewn inner channel + pale gravel bars along outer edges.
                    let cobble = 1.0 - smoothstep(hw * 0.28, hw * 0.82, lat + ragged * hw);
                    let bar = 1.0 - smoothstep(hw * 0.62, hw * 1.12, lat + ragged * hw);
                    consider(HabitatPaint::RiverStones, 0.88 * along * cobble);
                    consider(HabitatPaint::Gravel, 0.76 * along * bar);
                }
            }
            "pond" => {
                let u = d / self.bowl_radius() + ragged * 0.5;
                consider(HabitatPaint::Mud, 0.88 * (1.0 - smoothstep(0.68, 1.05, u)));
                consider(
                    HabitatPaint::MossHollow,
                    0.55 * smoothstep(0.70, 0.92, u) * (1.0 - smoothstep(1.02, 1.28, u)),
                );
            }
            "waterhole" => {
                let u = d / self.bowl_radius() + ragged * 0.5;
                consider(HabitatPaint::Mud, 0.90 * (1.0 - smoothstep(0.68, 1.04, u)));
                consider(
                    HabitatPaint::TroddenEarth,
                    0.82 * smoothstep(0.75, 0.96, u) * (1.0 - smoothstep(1.10, 1.38, u)),
                );
            }
            "spring" => {
                let br = self.bowl_radius();
                let u = d / br + ragged * 0.45;
                consider(HabitatPaint::Mud, 0.72 * (1.0 - smoothstep(0.45, 0.88, u)));
                consider(
                    HabitatPaint::MossHollow,
                    0.90 * (1.0 - smoothstep(0.65, 1.28, u)),
                );
                if let ResolvedHabitatTerrain::Bowl { runnel_m, .. } = self.terrain {
                    let (lx, lz) = self.to_local(x, z);
                    if lz > br * 0.65 && lz < runnel_m {
                        let lat = (lx - self.spring_runnel_x(lz)).abs();
                        let along = 1.0 - smoothstep(runnel_m * 0.72, runnel_m, lz);
                        consider(
                            HabitatPaint::RiverStones,
                            0.84 * along * (1.0 - smoothstep(0.35, 1.25, lat)),
                        );
                        consider(
                            HabitatPaint::MossHollow,
                            0.82 * along * (1.0 - smoothstep(0.95, 2.7, lat + ragged * 1.8)),
                        );
                    }
                }
            }
            "fallen_giant" => {
                if let Some(pit) = self.fallen_root_pit() {
                    let pd = flat::dist([x, z], pit);
                    // Exposed dark torn earth & mud inside the uprooted crater pit.
                    consider(
                        HabitatPaint::Mud,
                        0.92 * (1.0 - smoothstep(1.2, 3.2, pd + ragged * 1.6)),
                    );
                    consider(
                        HabitatPaint::TroddenEarth,
                        0.82 * (1.0 - smoothstep(2.0, 4.4, pd + ragged * 1.8)),
                    );
                }
                let (lx, lz) = self.to_local(x, z);
                let half = self.fallen_trunk_half();
                if lz.abs() < half + 1.5 && lx.abs() < 3.4 {
                    consider(
                        HabitatPaint::ForestLitter,
                        0.66 * (1.0 - smoothstep(1.0, 3.2, lx.abs())),
                    );
                }
            }
            "glade" => {
                let u = d / r + ragged;
                consider(
                    HabitatPaint::MeadowGlade,
                    0.88 * (1.0 - smoothstep(0.45, 0.98, u)),
                );
            }
            "cairn" => {
                let u = d / r + ragged * 0.6;
                consider(
                    HabitatPaint::RegionTalus,
                    0.78 * (1.0 - smoothstep(0.35, 0.92, u)),
                );
            }
            "acacia_island" => {
                let (lx, lz) = self.to_local(x, z);
                let td = lx.hypot(lz - 2.2);
                consider(
                    HabitatPaint::RedDust,
                    0.88 * (1.0 - smoothstep(1.3, 4.4, td + ragged * 2.0)),
                );
            }
            "wall_stub" => {
                let u = d / r + ragged;
                consider(
                    HabitatPaint::MossHollow,
                    0.48 * (1.0 - smoothstep(0.25, 0.72, u)),
                );
            }
            "barrow" => {
                // Trodden stone threshold right outside the barrow doorway.
                let door = self.to_world(0.0, r * 0.85);
                let dd = flat::dist([x, z], door);
                consider(
                    HabitatPaint::RegionBank,
                    0.65 * (1.0 - smoothstep(0.9, 2.8, dd)),
                );
            }
            _ => {}
        }

        if let Some((dp, dyaw)) = self.den_anchor() {
            let dd = flat::dist([x, z], Frame::new(dp, dyaw).to_world([0.0, 1.0]));
            consider(
                HabitatPaint::TroddenEarth,
                0.85 * (1.0 - smoothstep(0.8, 2.8, dd + ragged * 1.4)),
            );
        }

        best
    }
}

/// Spatial bucket index over all compiled habitat pockets and camp pads,
/// enabling O(1) terrain shaping, water, ground paint, and per-tile streaming.
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct HabitatPocketPlan {
    pub pockets: Vec<ResolvedHabitatPocket>,
    pads: Vec<ResolvedCampPad>,
    x0: f32,
    z0: f32,
    cell: f32,
    nx: usize,
    nz: usize,
    pocket_buckets: Vec<Vec<u32>>,
    pad_buckets: Vec<Vec<u32>>,
}

impl Default for HabitatPocketPlan {
    fn default() -> Self {
        Self {
            pockets: Vec::new(),
            pads: Vec::new(),
            x0: 0.0,
            z0: 0.0,
            cell: HABITAT_BUCKET_M,
            nx: 0,
            nz: 0,
            pocket_buckets: Vec::new(),
            pad_buckets: Vec::new(),
        }
    }
}

impl HabitatPocketPlan {
    /// Resolve pocket shapes once per planning pass. The population pass
    /// does not yet have pads and does not need the terrain bucket index.
    pub(crate) fn resolve(
        continent: &Continent,
        placed: &[PlacedPocket],
        kinds: &PocketKinds,
    ) -> Vec<ResolvedHabitatPocket> {
        let mut pockets = Vec::with_capacity(placed.len());
        for pk in placed {
            let [x, z] = pk.at;
            let center_y = continent.height(x, z);
            let mut rng = Rng::new(pk.seed as u64 ^ 0x4AB1_7A70);

            // Auto-align directional water/cut features to downhill gradient when slope > 0.04.
            let yaw_deg = if matches!(pk.kind.as_str(), "gully" | "dry_wash" | "spring") {
                let gx = (continent.height(x + 4.0, z) - continent.height(x - 4.0, z)) / 8.0;
                let gz = (continent.height(x, z + 4.0) - continent.height(x, z - 4.0)) / 8.0;
                if gx.hypot(gz) > 0.04 {
                    flat::yaw_of([-gx, -gz]).rem_euclid(360.0)
                } else {
                    pk.yaw_deg
                }
            } else {
                pk.yaw_deg
            };

            let spec = kinds
                .kinds
                .get(&pk.kind)
                .map(|k| &k.terrain)
                .unwrap_or(&HabitatTerrainSpec::None);

            let terrain = match *spec {
                HabitatTerrainSpec::None => ResolvedHabitatTerrain::None,
                HabitatTerrainSpec::Mound { height_m } => ResolvedHabitatTerrain::Mound {
                    height_m: rng.range(height_m),
                    flat_top: pk.kind == "tor",
                },
                HabitatTerrainSpec::Cut { depth_m } => {
                    let depth = rng.range(depth_m);
                    let width = pk.width_m.unwrap_or(8.0);
                    let sign = if pk.seed & 1 == 0 { 1.0 } else { -1.0 };
                    let frac = if pk.kind == "gully" { 0.35 } else { 0.25 };
                    ResolvedHabitatTerrain::Cut {
                        depth_m: depth,
                        width_m: width,
                        bend_amp: sign * width * frac,
                    }
                }
                HabitatTerrainSpec::Bowl { depth_m, rim_m } => {
                    let depth = rng.range(depth_m);
                    let r = if pk.kind == "spring" {
                        pk.radius_m.max(4.5)
                    } else {
                        pk.radius_m.max(1.0)
                    };
                    let mut min_rim = center_y;
                    for ring in [0.88f32, 1.18] {
                        for k in 0..16 {
                            let a = k as f32 * std::f32::consts::TAU / 16.0;
                            let rh =
                                continent.height(x + r * ring * a.cos(), z + r * ring * a.sin());
                            min_rim = min_rim.min(rh);
                        }
                    }
                    let basin_ref = center_y.min(min_rim);
                    let water_y = match pk.kind.as_str() {
                        // Full nearly to its lowest rim: a third of its depth
                        // lower it was a puddle in a bare crater.
                        "pond" => Some(basin_ref - 0.08),
                        "waterhole" => Some(basin_ref - depth * 0.42),
                        "spring" => Some(basin_ref - depth * 0.22),
                        _ => Some(basin_ref - depth * 0.30),
                    };
                    let runnel_m = if pk.kind == "spring" {
                        rng.range([12.0, 25.0])
                    } else {
                        0.0
                    };
                    ResolvedHabitatTerrain::Bowl {
                        depth_m: depth,
                        rim_m,
                        basin_ref,
                        water_y,
                        runnel_m,
                    }
                }
                HabitatTerrainSpec::Pad => ResolvedHabitatTerrain::Pad,
            };

            // Conservative world AABB covering terrain shaping, runnel, and props.
            let reach = match terrain {
                ResolvedHabitatTerrain::Cut {
                    width_m, bend_amp, ..
                } => (pk.radius_m * 0.5).hypot(width_m * 0.75 + bend_amp.abs()) + 4.0,
                ResolvedHabitatTerrain::Bowl { runnel_m, .. } => {
                    let r = if pk.kind == "spring" {
                        pk.radius_m.max(4.5)
                    } else {
                        pk.radius_m.max(1.0)
                    };
                    (r * 1.56).max(runnel_m + 4.0)
                }
                _ => pk.radius_m * 1.45 + 4.0,
            };
            let aabb = [x - reach, z - reach, x + reach, z + reach];

            pockets.push(ResolvedHabitatPocket {
                id: pk.id.clone(),
                kind: pk.kind.clone(),
                region: pk.region.clone(),
                at: pk.at,
                center_y,
                radius_m: pk.radius_m,
                width_m: pk.width_m,
                yaw_deg,
                seed: pk.seed,
                den: pk.den,
                terrain,
                aabb,
            });
        }
        pockets
    }

    /// Compile all placed habitat pockets and camp pads on the un-shaped
    /// `continent` into a spatially indexed plan.
    pub fn compile(
        continent: &Continent,
        placed: &[PlacedPocket],
        kinds: &PocketKinds,
        camp_pads: &[CampPad],
    ) -> Self {
        let pockets = Self::resolve(continent, placed, kinds);
        let pads: Vec<ResolvedCampPad> = camp_pads
            .iter()
            .filter(|p| p.radius_m > 0.0)
            .map(|p| {
                let outer = p.radius_m * 1.4;
                ResolvedCampPad {
                    at: p.at,
                    center_y: continent.height(p.at[0], p.at[1]),
                    radius_m: p.radius_m,
                    aabb: [
                        p.at[0] - outer,
                        p.at[1] - outer,
                        p.at[0] + outer,
                        p.at[1] + outer,
                    ],
                }
            })
            .collect();

        if pockets.is_empty() && pads.is_empty() {
            return Self::default();
        }

        let (mut min_x, mut min_z) = (f32::MAX, f32::MAX);
        let (mut max_x, mut max_z) = (f32::MIN, f32::MIN);
        for b in pockets
            .iter()
            .map(|p| p.aabb)
            .chain(pads.iter().map(|p| p.aabb))
        {
            min_x = min_x.min(b[0]);
            min_z = min_z.min(b[1]);
            max_x = max_x.max(b[2]);
            max_z = max_z.max(b[3]);
        }
        let cell = HABITAT_BUCKET_M;
        let x0 = (min_x / cell).floor() * cell;
        let z0 = (min_z / cell).floor() * cell;
        let nx = (((max_x - x0) / cell).ceil() as usize).max(1) + 1;
        let nz = (((max_z - z0) / cell).ceil() as usize).max(1) + 1;
        let mut pocket_buckets = vec![Vec::new(); nx * nz];
        let mut pad_buckets = vec![Vec::new(); nx * nz];

        let cell_of = |x: f32, z: f32| -> (isize, isize) {
            (
                ((x - x0) / cell).floor() as isize,
                ((z - z0) / cell).floor() as isize,
            )
        };
        for (idx, p) in pockets.iter().enumerate() {
            let (i0, j0) = cell_of(p.aabb[0], p.aabb[1]);
            let (i1, j1) = cell_of(p.aabb[2], p.aabb[3]);
            for j in j0.max(0)..=j1.min(nz as isize - 1) {
                for i in i0.max(0)..=i1.min(nx as isize - 1) {
                    pocket_buckets[j as usize * nx + i as usize].push(idx as u32);
                }
            }
        }
        for (idx, p) in pads.iter().enumerate() {
            let (i0, j0) = cell_of(p.aabb[0], p.aabb[1]);
            let (i1, j1) = cell_of(p.aabb[2], p.aabb[3]);
            for j in j0.max(0)..=j1.min(nz as isize - 1) {
                for i in i0.max(0)..=i1.min(nx as isize - 1) {
                    pad_buckets[j as usize * nx + i as usize].push(idx as u32);
                }
            }
        }

        Self {
            pockets,
            pads,
            x0,
            z0,
            cell,
            nx,
            nz,
            pocket_buckets,
            pad_buckets,
        }
    }

    #[inline]
    fn bucket_index(&self, x: f32, z: f32) -> Option<usize> {
        if self.nx == 0 || self.nz == 0 {
            return None;
        }
        let i = ((x - self.x0) / self.cell).floor() as isize;
        let j = ((z - self.z0) / self.cell).floor() as isize;
        if i < 0 || j < 0 || i >= self.nx as isize || j >= self.nz as isize {
            return None;
        }
        Some(j as usize * self.nx + i as usize)
    }

    #[inline]
    fn pockets_in_bucket(&self, x: f32, z: f32) -> &[u32] {
        self.bucket_index(x, z)
            .map_or(&[], |k| self.pocket_buckets[k].as_slice())
    }

    #[inline]
    fn pads_in_bucket(&self, x: f32, z: f32) -> &[u32] {
        self.bucket_index(x, z)
            .map_or(&[], |k| self.pad_buckets[k].as_slice())
    }

    /// Indices of all pockets whose AABB overlaps `[min, max]`, sorted and
    /// deduplicated.
    pub fn in_tile(&self, min: P2, max: P2) -> Vec<usize> {
        if self.nx == 0 || self.nz == 0 {
            return Vec::new();
        }
        let i0 = ((min[0] - self.x0) / self.cell).floor() as isize;
        let j0 = ((min[1] - self.z0) / self.cell).floor() as isize;
        let i1 = ((max[0] - self.x0) / self.cell).floor() as isize;
        let j1 = ((max[1] - self.z0) / self.cell).floor() as isize;
        if i1 < 0 || j1 < 0 || i0 >= self.nx as isize || j0 >= self.nz as isize {
            return Vec::new();
        }
        let mut out = Vec::new();
        for j in j0.max(0)..=j1.min(self.nz as isize - 1) {
            for i in i0.max(0)..=i1.min(self.nx as isize - 1) {
                for &idx in &self.pocket_buckets[j as usize * self.nx + i as usize] {
                    let b = &self.pockets[idx as usize].aabb;
                    if b[2] >= min[0] && b[0] <= max[0] && b[3] >= min[1] && b[1] <= max[1] {
                        out.push(idx as usize);
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// All pockets whose AABB contains `(x, z)` (zero-allocation iterator).
    pub fn overlaps(&self, x: f32, z: f32) -> impl Iterator<Item = &ResolvedHabitatPocket> {
        self.pockets_in_bucket(x, z).iter().filter_map(move |&idx| {
            let p = &self.pockets[idx as usize];
            let b = &p.aabb;
            (x >= b[0] && x <= b[2] && z >= b[1] && z <= b[3]).then_some(p)
        })
    }

    /// Apply habitat pocket terrain shaping and camp pad flattening to `base_h`.
    pub fn shape_height(&self, x: f32, z: f32, mut base_h: f32) -> f32 {
        for p in self.overlaps(x, z) {
            base_h = p.shape_height(x, z, base_h);
        }
        for &idx in self.pads_in_bucket(x, z) {
            let pad = &self.pads[idx as usize];
            let b = &pad.aabb;
            if x >= b[0] && x <= b[2] && z >= b[1] && z <= b[3] {
                let d = flat::dist([x, z], pad.at);
                let outer = pad.radius_m * 1.35;
                if d < outer {
                    let w = 0.85 * (1.0 - smoothstep(pad.radius_m * 0.55, outer, d));
                    base_h += (pad.center_y - base_h) * w;
                }
            }
        }
        base_h
    }

    /// Still water surface inside a `pond`, `spring` pool, or `waterhole`.
    pub fn water_level(&self, x: f32, z: f32) -> Option<f32> {
        for p in self.overlaps(x, z) {
            if let Some(wy) = p.water_level(x, z) {
                return Some(wy);
            }
        }
        None
    }

    /// Whether wild trees should be suppressed at `(x, z)` for a habitat pocket.
    pub fn clear_trees(&self, x: f32, z: f32) -> bool {
        self.overlaps(x, z).any(|p| p.clears_trees(x, z))
    }

    /// Whether harsh voxel cliff blocks should be suppressed at `(x, z)`.
    pub fn suppress_cliffs(&self, x: f32, z: f32) -> bool {
        self.overlaps(x, z).any(|p| p.suppresses_cliffs(x, z))
    }

    /// Grass multiplier (`0..=1.5`) at `(x, z)`.
    pub fn grass_factor(&self, x: f32, z: f32) -> f32 {
        let mut f = 1.0f32;
        for p in self.overlaps(x, z) {
            let pf = p.grass_factor(x, z);
            if pf < 1.0 {
                f = f.min(pf);
            } else if pf > 1.0 {
                f = f.max(pf);
            }
        }
        f
    }

    /// Wildflower/tussock multiplier (`0..=1.8`) at `(x, z)`.
    pub fn wild_factor(&self, x: f32, z: f32) -> f32 {
        let mut f = 1.0f32;
        for p in self.overlaps(x, z) {
            let pf = p.wild_factor(x, z);
            if pf < 1.0 {
                f = f.min(pf);
            } else if pf > 1.0 {
                f = f.max(pf);
            }
        }
        f
    }

    /// Strongest habitat pocket ground patina at `(x, z)`, if any.
    pub fn paint_at(&self, x: f32, z: f32) -> Option<(HabitatPaint, f32)> {
        let mut best: Option<(HabitatPaint, f32)> = None;
        for p in self.overlaps(x, z) {
            if let Some((kind, s)) = p.paint_at(x, z) {
                if best.is_none_or(|(_, b)| s > b) {
                    best = Some((kind, s));
                }
            }
        }
        best
    }

    /// Canonical elevated perch points across nearby `tor`, `outcrop`, and
    /// `boulder_field` habitat pockets within `radius_m` of `at`.
    pub fn perches_near(
        &self,
        at: P2,
        radius_m: f32,
        height: &dyn Fn(f32, f32) -> f32,
    ) -> Vec<crate::pockets::PerchPoint> {
        let mut out = Vec::new();
        for p in &self.pockets {
            if !matches!(p.kind.as_str(), "tor" | "outcrop" | "boulder_field") {
                continue;
            }
            if dist(at, p.at) <= radius_m + p.radius_m {
                for perch in p.perches(height) {
                    if dist(at, [perch.at[0], perch.at[2]]) <= radius_m {
                        out.push(perch);
                    }
                }
            }
        }
        out
    }

    /// Nearest `glade` habitat pockets within `max_dist_m` of `at`, sorted by distance.
    pub fn nearest_glades(&self, at: P2, max_dist_m: f32) -> Vec<&ResolvedHabitatPocket> {
        let mut found: Vec<(f32, &ResolvedHabitatPocket)> = self
            .pockets
            .iter()
            .filter(|p| p.kind == "glade")
            .filter_map(|p| {
                let d = dist(at, p.at);
                (d <= max_dist_m).then_some((d, p))
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.into_iter().map(|(_, p)| p).collect()
    }
}

/// One deterministic stacked rock piece in a `tor` summit crown, shared
/// canonically between 3D rendering (`habitat_pockets.rs`) and elevated
/// [`crate::pockets::PerchPoint`] computation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TorRockSpec {
    pub at: P2,
    /// `"block"` (broad interlocking summit base) or `"slab"` (overhanging capstone).
    pub shape: &'static str,
    /// True for Tier-2 overhanging capstones perched on top of the Tier-1 base blocks.
    pub capstone: bool,
    /// Extra vertical offset (m) above ground `crest_y` before `sink_frac`.
    pub lift_y: f32,
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub roll_deg: f32,
    pub stretch: [f32; 3],
    pub sink_frac: f32,
    /// Approximate top surface elevation offset above local `crest_y` (m).
    pub top_offset_y: f32,
    pub seed_offset: u64,
}

impl ResolvedHabitatPocket {
    /// Canonical multi-tier stacked rock crown for a `tor` summit:
    /// Tier 1 = 4–5 broad interlocking base blocks (`d < 2.4 m`, `sink = 0.22`),
    /// Tier 2 = 2–3 overhanging tabular `Slab` capstones perched ON TOP at
    /// `crest_y + 1.45..2.75 m` so the tor rises `3.5–5.0 m` unmistakably above
    /// the grassy hill at `2.5 m` eye height.
    pub fn tor_crown_rocks(&self) -> Vec<TorRockSpec> {
        use std::f32::consts::TAU;
        if self.kind != "tor" {
            return Vec::new();
        }
        let mut rng = Rng::new(self.seed as u64 ^ 0x70A0_C001);
        let mut out = Vec::new();
        // Tier 1: 4-5 broad interlocking summit base blocks forming a 2.0-2.5 m pedestal.
        let base_n = rng.count([4, 5]) as usize;
        for i in 0..base_n {
            let a = self.yaw_deg.to_radians()
                + i as f32 * (TAU / base_n as f32)
                + rng.range([-0.24, 0.24]);
            let d = if i == 0 {
                rng.range([0.0, 0.65])
            } else {
                rng.range([1.35, 2.35])
            };
            let at = [self.at[0] + d * a.cos(), self.at[1] + d * a.sin()];
            let s = rng.range([1.65, 2.20]);
            let stretch = [s * 1.18, s * 1.22, s * 1.06];
            let sink_frac = 0.22;
            // Engine's RockShape::Block stands 1.21..1.48 m at unit scale (measured
            // over seeds 0..12); the low end keeps a perch on the stone, not above it.
            let top_offset_y = stretch[1] * (1.3 - sink_frac);
            out.push(TorRockSpec {
                at,
                shape: "block",
                capstone: false,
                lift_y: 0.0,
                yaw_deg: rng.range([0.0, 360.0]),
                pitch_deg: rng.range([-4.0, 4.0]),
                roll_deg: rng.range([-4.0, 4.0]),
                stretch,
                sink_frac,
                top_offset_y,
                seed_offset: i as u64,
            });
        }
        // Tier 2: 2-3 broad overhanging tabular `Slab` capstones perched ON TOP
        // of the Tier 1 base pedestal (`crest_y + 1.50..2.75 m`, total height 3.5-5.0 m).
        let cap_n = rng.count([2, 3]) as usize;
        for j in 0..cap_n {
            let a = self.yaw_deg.to_radians()
                + (j as f32 + 0.35) * (TAU / cap_n as f32)
                + rng.range([-0.22, 0.22]);
            let d = if j == 0 {
                rng.range([0.0, 0.55])
            } else {
                rng.range([0.75, 1.55])
            };
            let at = [self.at[0] + d * a.cos(), self.at[1] + d * a.sin()];
            let s = rng.range([1.55, 2.05]);
            let lift_y = if j == 0 {
                rng.range([2.15, 2.70])
            } else {
                rng.range([1.50, 2.10])
            };
            let stretch = [s * 1.38, s * 1.12, s * 1.15];
            // A RockShape::Slab stands 0.60..0.75 m at unit scale (measured):
            // 1.05 hung nests and perched mobs about a metre in the air.
            let top_offset_y = lift_y + stretch[1] * 0.62;
            out.push(TorRockSpec {
                at,
                shape: "slab",
                capstone: true,
                lift_y,
                yaw_deg: rng.range([0.0, 360.0]),
                pitch_deg: rng.range([-6.0, 6.0]),
                roll_deg: rng.range([-6.0, 6.0]),
                stretch,
                sink_frac: 0.0,
                top_offset_y,
                seed_offset: 30 + j as u64,
            });
        }
        out
    }

    /// Canonical elevated perch points derived deterministically from this
    /// habitat pocket's rock-crown or tall monolith geometry (`tor`, `outcrop`,
    /// `boulder_field`).
    pub fn perches(&self, height: &dyn Fn(f32, f32) -> f32) -> Vec<crate::pockets::PerchPoint> {
        use crate::pockets::PerchPoint;
        use std::f32::consts::TAU;
        let r = self.radius_m.max(3.0);
        match self.kind.as_str() {
            "tor" => {
                let crest_y = height(self.at[0], self.at[1]);
                self.tor_crown_rocks()
                    .into_iter()
                    .filter(|rock| rock.capstone)
                    .map(|rock| PerchPoint {
                        at: [rock.at[0], crest_y + rock.top_offset_y, rock.at[1]],
                        yaw_deg: rock.yaw_deg,
                        radius_m: (rock.stretch[0] * 0.55).clamp(0.85, 1.65),
                    })
                    .collect()
            }
            "outcrop" => {
                let mut rng = Rng::new(self.seed as u64 ^ 0x5EED_4AB1);
                let main_n = rng.count([3, 6]) as usize;
                let open_arc = 1.15f32;
                let mut out = Vec::with_capacity(main_n);
                for i in 0..main_n {
                    let frac = if main_n <= 1 {
                        0.5
                    } else {
                        i as f32 / (main_n - 1) as f32
                    };
                    let ang = open_arc * 0.5 + frac * (TAU - open_arc);
                    let d = r * rng.range([0.30, 0.46]);
                    let p = self.to_world(d * ang.sin(), d * ang.cos());
                    let face_in = (self.yaw_deg + ang.to_degrees() + 180.0).rem_euclid(360.0);
                    let _lean = rng.range([16.0, 28.0]);
                    let sc = rng.range([1.45, 2.35]);
                    let _roll = rng.range([-6.0, 6.0]);
                    let gy = height(p[0], p[1]);
                    let top_h = if i % 2 == 0 { sc * 1.45 } else { sc * 1.68 };
                    out.push(PerchPoint {
                        at: [p[0], gy + top_h, p[1]],
                        yaw_deg: face_in,
                        radius_m: (sc * 0.55).clamp(0.75, 1.35),
                    });
                }
                out
            }
            "boulder_field" => {
                let mut rng = Rng::new(self.seed as u64 ^ 0x5EED_4AB1);
                // Perches on the first four of its big rocks.
                const PERCHES: usize = 4;
                let mut out = Vec::with_capacity(PERCHES);
                for i in 0..PERCHES {
                    let a = i as f32 * 2.399_96 + rng.range([-0.26, 0.26]);
                    let d = r * rng.range([0.04, 0.66]).sqrt();
                    let p = [self.at[0] + d * a.cos(), self.at[1] + d * a.sin()];
                    let sc = rng.range([1.65, 2.65]);
                    let yaw = rng.range([0.0, 360.0]);
                    let _pitch = rng.range([-7.0, 7.0]);
                    let _roll = rng.range([-7.0, 7.0]);
                    let gy = height(p[0], p[1]);
                    out.push(PerchPoint {
                        at: [p[0], gy + sc * 1.25, p[1]],
                        yaw_deg: yaw,
                        radius_m: (sc * 0.45).clamp(0.75, 1.25),
                    });
                }
                out
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod perch_tests {
    use super::*;

    fn make_resolved(
        kind: &str,
        radius_m: f32,
        terrain: ResolvedHabitatTerrain,
    ) -> ResolvedHabitatPocket {
        ResolvedHabitatPocket {
            id: format!("test_{kind}"),
            kind: kind.into(),
            region: "suncoast_downs".into(),
            at: [500.0, 600.0],
            radius_m,
            width_m: None,
            yaw_deg: 30.0,
            seed: 4242,
            den: false,
            center_y: 25.0,
            terrain,
            aabb: [460.0, 560.0, 540.0, 640.0],
        }
    }

    #[test]
    fn homes_follow_gully_bends_and_stand_on_dry_banks() {
        let cut = make_resolved(
            "gully",
            60.0,
            ResolvedHabitatTerrain::Cut {
                width_m: 8.0,
                depth_m: 2.5,
                bend_amp: -3.0,
            },
        );
        let bank = make_resolved(
            "pond",
            8.0,
            ResolvedHabitatTerrain::Bowl {
                depth_m: 2.0,
                rim_m: 0.2,
                basin_ref: 25.0,
                water_y: Some(24.92),
                runnel_m: 0.0,
            },
        );
        let mut rng = Rng::new(0xACA);
        for _ in 0..64 {
            let [x, z] = cut.home_at(&mut rng);
            let (lx, lz) = cut.to_local(x, z);
            assert!(lz.abs() < cut.radius_m * 0.5);
            assert!((lx - cut.cut_centerline_x(lz)).abs() <= 0.81);
            let [x, z] = bank.home_at(&mut rng);
            let ground = bank.shape_height(x, z, 23.8);
            assert!(ground > bank.water_level(x, z).unwrap());
            assert!(dist([x, z], bank.at) <= bank.radius_m);
        }
    }

    #[test]
    fn tor_outcrop_boulder_field_emit_elevated_perches() {
        let h = |_: f32, _: f32| 25.0f32;
        // Tor capstones top out 2.6..4.1 m above the crest (measured Engine slab heights).
        for (kind, min_lift) in [("tor", 2.4f32), ("outcrop", 1.8), ("boulder_field", 1.5)] {
            let pk = make_resolved(kind, 18.0, ResolvedHabitatTerrain::None);
            let perches = pk.perches(&h);
            assert!(!perches.is_empty(), "{kind} must emit canonical perches");
            for p in &perches {
                let gy = h(p.at[0], p.at[2]);
                assert!(
                    p.at[1] >= gy + min_lift,
                    "{kind} perch y={} must be >= ground({gy}) + {min_lift}",
                    p.at[1]
                );
                assert!(p.radius_m > 0.5);
            }
        }
    }

    #[test]
    fn fallen_giant_root_pit_carves_deep_crater() {
        let pk = make_resolved("fallen_giant", 14.0, ResolvedHabitatTerrain::None);
        let pit = pk.fallen_root_pit().expect("fallen_giant has a root pit");
        let h_pit = pk.shape_height(pit[0], pit[1], 25.0);
        assert!(
            h_pit < 24.0,
            "fallen_giant root pit should drop ~1.15 m below 25.0, got {h_pit}"
        );
    }
}
