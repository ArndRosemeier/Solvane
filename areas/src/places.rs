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
//!    (`data/areas/habitats.json`, [`Habitat`]) wants to be: in the pockets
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
use crate::{read, AreaError};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// The land features a pocket rule or a home may name.
pub const FEATURES: [&str; 3] = ["meadow", "wood_edge", "wood"];

/// `data/world/pocket_kinds.json`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PocketKinds {
    #[serde(default)]
    pub note: String,
    pub kinds: BTreeMap<String, PocketKind>,
}

/// One kind of habitat pocket: its size and where it may appear.
#[derive(Clone, Debug, Deserialize)]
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
    pub terrain: Option<serde_json::Value>,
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
#[derive(Clone, Debug, Default, Deserialize)]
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

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cluster {
    pub extra: [u32; 2],
    pub within_m: [f32; 2],
}

/// A habitat profile: how one camp recipe (a group) chooses its home.
/// `data/areas/habitats.json`, keyed by recipe id.
#[derive(Clone, Debug, Deserialize)]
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
    /// How it lives: loner, pair, herd, pack, perch, ambush, den, camp,
    /// patrol, haunt.
    pub way: String,
    /// When it is out: always, day, night, dawn, dusk.
    #[serde(default = "always")]
    pub active: Vec<String>,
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
/// When a group may be out.
pub const TIMES: [&str; 5] = ["always", "day", "night", "dawn", "dusk"];
/// Whether a group with these `active` times (`TIMES`) is out at `hour`
/// (0..24). Day 6 to 20, night 20 to 6, dawn 4 to 8, dusk 17 to 21.
pub fn out_at(active: &[String], hour: f32) -> bool {
    let h = hour.rem_euclid(24.0);
    active.is_empty()
        || active.iter().any(|t| match t.as_str() {
            "day" => (6.0..20.0).contains(&h),
            "night" => !(6.0..20.0).contains(&h),
            "dawn" => (4.0..8.0).contains(&h),
            "dusk" => (17.0..21.0).contains(&h),
            _ => true,
        })
}

/// What a habitat may keep away from.
pub const AVOIDS: [&str; 3] = ["town", "road", "camp"];

/// How strongly a region's life gathers into neighbourhoods.
#[derive(Clone, Debug, Deserialize)]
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
        }
        if why.is_empty() {
            Ok(k)
        } else {
            Err(AreaError(why.join("; ")))
        }
    }
}

/// Reads `data/areas/habitats.json` and checks it.
pub fn load_habitats(
    data: &Path,
    kinds: &PocketKinds,
) -> Result<BTreeMap<String, Habitat>, AreaError> {
    let h: BTreeMap<String, Habitat> = read(&data.join("areas").join("habitats.json"))?;
    let mut why = Vec::new();
    for (id, h) in &h {
        if h.homes.is_empty() {
            why.push(format!("habitat {id}: no homes"));
        }
        for (k, w) in &h.homes {
            if !FEATURES.contains(&k.as_str()) && !kinds.kinds.contains_key(k) {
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
        if !WAYS.contains(&h.way.as_str()) {
            why.push(format!("habitat {id}: way {} (use {WAYS:?})", h.way));
        }
        for t in &h.active {
            if !TIMES.contains(&t.as_str()) {
                why.push(format!("habitat {id}: active {t} (use {TIMES:?})"));
            }
        }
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
    (a[0] - b[0]).hypot(a[1] - b[1])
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
        let edge = pl.footprint_m.unwrap_or(0.0);
        let k = if pl.kind == "settlement" { 60.0 } else { 40.0 };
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
    if continent.field_at(x, z) > 0.05 {
        return false;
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
fn sample_order(scores: &[f32], seed: u64) -> Vec<usize> {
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
    let mut out: Vec<PlacedPocket> = Vec::new();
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
            let scores: Vec<f32> = cands
                .iter()
                .zip(&sizes)
                .map(|(&p, &r)| {
                    pocket_fit(continent, land, kind, p, r.min(30.0), keep) * clump.at(rseed, p)
                })
                .collect();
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
    pockets: &[PlacedPocket],
    ri: usize,
    want: usize,
    clump: &Clump,
    seed: u64,
    ok: &dyn Fn(P2) -> bool,
    level_fit: &dyn Fn(P2) -> f32,
) -> Vec<Home> {
    let region = &continent.map.regions[ri].id;
    let mut cands: Vec<(P2, Option<usize>, f32)> = Vec::new();
    let mut rng = Rng::new(seed ^ 0x40E5);
    for (i, pk) in pockets.iter().enumerate() {
        if &pk.region != region {
            continue;
        }
        if let Some(&w) = habitat.homes.get(&pk.kind) {
            // At its edge or inside, not always at its middle.
            let a = rng.f32() * std::f32::consts::TAU;
            let d = pk.radius_m * rng.range([0.0, 0.7]);
            let w = if pk.den && matches!(habitat.way.as_str(), "den" | "loner" | "pack") {
                (w * 1.3).min(1.0)
            } else {
                w
            };
            cands.push(([pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()], Some(i), w));
        }
    }
    let land_w: Vec<(&str, f32)> = FEATURES
        .iter()
        .filter_map(|f| habitat.homes.get(*f).map(|w| (*f, *w)))
        .collect();
    if !land_w.is_empty() {
        let (pts, _) = region_samples(continent, ri, want * 25 + 20, seed ^ 0x1A4D);
        for p in pts {
            let Some(f) = land.habitat(p[0], p[1]) else {
                continue;
            };
            if let Some((_, w)) = land_w.iter().find(|(g, _)| *g == f) {
                cands.push((p, None, *w));
            }
        }
    }
    let rseed = hash3(seed, ri as i64, 0x90C);
    cands
        .into_iter()
        .filter_map(|(p, pocket, w)| {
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
            if let Some(&road) = habitat.avoids.get("road") {
                if continent
                    .road_at(p[0], p[1])
                    .is_some_and(|r| r.distance < road)
                {
                    return None;
                }
            }
            if let Some(&town) = habitat.avoids.get("town") {
                let near = continent.map.places.iter().any(|pl| {
                    pl.kind == "settlement" && dist(pl.at, p) < pl.footprint_m.unwrap_or(0.0) + town
                });
                if near {
                    return None;
                }
            }
            (score > 0.02).then_some(Home {
                at: p,
                pocket,
                score,
            })
        })
        .collect()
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
