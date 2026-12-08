//! Life on the land (world plan W4): how strong the land's creatures are
//! where ([`LevelField`]), and where their camps stand ([`plan_camps`]).
//!
//! Each region of the world map has a file `data/world/<continent>/regions/<id>.json`
//! ([`RegionLife`]): anchors for its level field and the table of camps that
//! live in it. A camp is built from a recipe in `data/areas/camps/<id>.json`
//! ([`CampRecipe`]): a bivouac with its people, a watch, a patrol or a pack.
//!
//! The level field is lowest at a region's town and rises towards its far
//! edges; anchors pull it to a level near a spot (the Redjaw scouting party
//! east of Valenport stands at 9-10 in a land that is 5 there by distance).
//! Across a border the regions' fields blend as the regions do.
//!
//! The plan is deterministic: the same map, files and seed give the same
//! camps, so the host, every guest and the map tool agree without sending
//! them anywhere.

use crate::continent::Continent;
use crate::noise::{hash3, unit, Rng};
use crate::world::{Place, WorldMap, P2};
use crate::{read, AreaError};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// A region's life: `data/world/<continent>/regions/<id>.json`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionLife {
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub levels: Levels,
    #[serde(default)]
    pub camps: CampTable,
}

/// How a region's level field is shaped beyond "low at the town, high at
/// the far edge".
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Levels {
    /// The place the field is lowest at (the region's band start); by
    /// default its largest settlement.
    #[serde(default)]
    pub town: Option<String>,
    #[serde(default)]
    pub anchors: Vec<Anchor>,
}

/// A spot the level field is pulled to.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    pub at: P2,
    pub level: f32,
    /// Fully this level within half the radius, fading out at the radius.
    pub radius_m: f32,
    #[serde(default)]
    pub note: String,
}

/// The camps of a region.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampTable {
    /// How many camps the open land of the region holds.
    #[serde(default)]
    pub count: usize,
    /// Least distance between two camps (m).
    #[serde(default = "default_gap")]
    pub gap_m: f32,
    /// What may live in the open land, and how often.
    #[serde(default)]
    pub spawns: Vec<Spawn>,
    /// Camps at the map's own places (a gulch, a roost): there whatever
    /// the table says.
    #[serde(default)]
    pub at_places: Vec<AtPlace>,
}

fn default_gap() -> f32 {
    320.0
}

/// One line of a region's spawn table.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    /// A camp recipe (`data/areas/camps/<id>.json`).
    pub recipe: String,
    pub weight: f32,
    /// Where it may stand: meadow, wood_edge, wood (any when empty).
    #[serde(default)]
    pub habitat: Vec<String>,
}

/// A camp at a place of the map.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtPlace {
    pub place: String,
    pub recipe: String,
}

/// How a kind of camp is made: `data/areas/camps/<id>.json`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampRecipe {
    #[serde(default)]
    pub note: String,
    pub id: String,
    /// What a camp of this kind is called (its mobs keep their own names).
    pub name: String,
    /// An open camp round a fire (Engine's bivouac).
    #[serde(default)]
    pub site: Option<SiteRecipe>,
    /// A camp on the move, along a round it picks from the land.
    #[serde(default)]
    pub patrol: Option<PatrolRecipe>,
    /// Who lives there.
    pub mobs: Vec<MobRecipe>,
    /// Mobs of a camp without a site or patrol stand within this of its middle.
    #[serde(default = "default_spread")]
    pub spread_m: f32,
}

fn default_spread() -> f32 {
    5.0
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteRecipe {
    pub shelters: [u32; 2],
    /// The chance of a bone totem.
    #[serde(default)]
    pub totem: f32,
    /// Standing stones behind the totem (when it has one).
    #[serde(default)]
    pub stones: [u32; 2],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatrolRecipe {
    /// Points of the round after its start.
    pub legs: [u32; 2],
    /// Length of each leg (m).
    pub leg_m: [f32; 2],
    pub pause_s: [f32; 2],
    /// How far one walks behind the one in front of it (m): about two
    /// body lengths (a rat pack close, a lion pride wide).
    #[serde(default = "file_m")]
    pub file_m: f32,
}

fn file_m() -> f32 {
    3.2
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MobRecipe {
    /// A bestiary creature.
    pub creature: String,
    pub count: [u32; 2],
    /// Its part in a camp with a site (`ai.json` camp_life roles).
    #[serde(default)]
    pub role: Option<String>,
    /// Levels above (or below) the camp's.
    #[serde(default)]
    pub level: i32,
}

/// Everything life on a continent is planned from.
#[derive(Clone, Debug, Default)]
pub struct LifeData {
    /// By region id; a region without a file has no camps and a plain field.
    pub regions: BTreeMap<String, RegionLife>,
    pub recipes: BTreeMap<String, CampRecipe>,
}

impl LifeData {
    /// Reads `data/world/<continent>/regions/*.json` and `data/areas/camps/*.json`.
    pub fn load(data: &Path, map: &WorldMap) -> Result<LifeData, AreaError> {
        let folder = map.frame_continent().to_lowercase();
        let dir = data.join("world").join(folder).join("regions");
        let mut regions = BTreeMap::new();
        for r in &map.regions {
            let path = dir.join(format!("{}.json", r.id));
            if path.exists() {
                regions.insert(r.id.clone(), read::<RegionLife>(&path)?);
            }
        }
        if let Ok(list) = std::fs::read_dir(&dir) {
            for e in list.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                let id = name.trim_end_matches(".json");
                if name.ends_with(".json") && map.region(id).is_none() {
                    return Err(AreaError(format!(
                        "{}: the map has no region {id}",
                        e.path().display()
                    )));
                }
            }
        }
        let mut recipes = BTreeMap::new();
        let cdir = data.join("areas").join("camps");
        if let Ok(list) = std::fs::read_dir(&cdir) {
            let mut paths: Vec<_> = list.flatten().map(|e| e.path()).collect();
            paths.sort();
            for p in paths {
                if p.extension().is_some_and(|x| x == "json") {
                    let r: CampRecipe = read(&p)?;
                    let stem = p
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    if r.id != stem {
                        return Err(AreaError(format!(
                            "{}: id {} is not the file's name",
                            p.display(),
                            r.id
                        )));
                    }
                    recipes.insert(r.id.clone(), r);
                }
            }
        }
        let life = LifeData { regions, recipes };
        life.check(map)?;
        Ok(life)
    }

    /// What does not fit together: recipes a table names but nobody wrote,
    /// places that are not on the map, empty or odd ranges.
    fn check(&self, map: &WorldMap) -> Result<(), AreaError> {
        let mut why = Vec::new();
        for (id, r) in &self.regions {
            for s in &r.camps.spawns {
                if !self.recipes.contains_key(&s.recipe) {
                    why.push(format!("region {id}: no camp recipe {}", s.recipe));
                }
                if s.weight <= 0.0 {
                    why.push(format!("region {id}: {} has no weight", s.recipe));
                }
                for h in &s.habitat {
                    if !HABITATS.contains(&h.as_str()) {
                        why.push(format!(
                            "region {id}: {} in habitat {h} (use {HABITATS:?})",
                            s.recipe
                        ));
                    }
                }
            }
            if r.camps.count > 0 && r.camps.spawns.is_empty() {
                why.push(format!(
                    "region {id}: {} camps but no spawns",
                    r.camps.count
                ));
            }
            for a in &r.camps.at_places {
                if !self.recipes.contains_key(&a.recipe) {
                    why.push(format!("region {id}: no camp recipe {}", a.recipe));
                }
                if !map.places.iter().any(|p| p.id == a.place) {
                    why.push(format!("region {id}: the map has no place {}", a.place));
                }
            }
            if let Some(t) = &r.levels.town {
                if !map.places.iter().any(|p| &p.id == t) {
                    why.push(format!("region {id}: the map has no place {t}"));
                }
            }
            for a in &r.levels.anchors {
                if a.radius_m <= 0.0 {
                    why.push(format!(
                        "region {id}: an anchor at {:?} with no radius",
                        a.at
                    ));
                }
            }
        }
        for (id, r) in &self.recipes {
            if r.mobs.is_empty()
                || r.mobs
                    .iter()
                    .any(|m| m.count[0] > m.count[1] || m.count[1] == 0)
            {
                why.push(format!(
                    "camp recipe {id}: mobs with counts from..to, at least one"
                ));
            }
            if r.site.is_some() && r.patrol.is_some() {
                why.push(format!("camp recipe {id}: a site or a patrol, not both"));
            }
            if let Some(s) = &r.site {
                if s.shelters[0] < 1 || s.shelters[0] > s.shelters[1] || s.shelters[1] > 6 {
                    why.push(format!("camp recipe {id}: 1 to 6 shelters"));
                }
                if r.mobs.iter().any(|m| m.role.is_none()) {
                    why.push(format!("camp recipe {id}: everyone at a site has a role"));
                }
            } else if r.mobs.iter().any(|m| m.role.is_some()) {
                why.push(format!("camp recipe {id}: a role needs a site to live in"));
            }
            if let Some(p) = &r.patrol {
                if p.legs[0] < 1
                    || p.legs[0] > p.legs[1]
                    || p.leg_m[0] < 10.0
                    || p.leg_m[0] > p.leg_m[1]
                {
                    why.push(format!(
                        "camp recipe {id}: a patrol has 1 or more legs of 10 m or more"
                    ));
                }
                if !(0.8..=10.0).contains(&p.file_m) {
                    why.push(format!(
                        "camp recipe {id}: file_m is 0.8 to 10 m between walkers"
                    ));
                }
            }
        }
        if why.is_empty() {
            Ok(())
        } else {
            Err(AreaError(why.join("; ")))
        }
    }
}

/// The habitats a spawn may ask for.
pub const HABITATS: [&str; 3] = ["meadow", "wood_edge", "wood"];

impl WorldMap {
    /// The continent this map is of, as its data folder names it.
    pub fn frame_continent(&self) -> &str {
        &self.id
    }
}

/// How strong the land's creatures are at a point.
#[derive(Clone, Debug)]
pub struct LevelField {
    regions: Vec<RegionField>,
}

#[derive(Clone, Debug)]
struct RegionField {
    band: [f32; 2],
    town: P2,
    /// From the town to the region's farthest edge.
    reach_m: f32,
    anchors: Vec<Anchor>,
}

impl LevelField {
    pub fn new(map: &WorldMap, life: &LifeData) -> LevelField {
        let regions = map
            .regions
            .iter()
            .map(|r| {
                let rl = life.regions.get(&r.id);
                let town = rl
                    .and_then(|l| l.levels.town.as_ref())
                    .and_then(|t| map.places.iter().find(|p| &p.id == t))
                    .or_else(|| main_town(map, &r.id))
                    .map(|p| p.at)
                    .unwrap_or_else(|| centre(&r.outline));
                let reach_m = r
                    .outline
                    .iter()
                    .flatten()
                    .map(|q| (q[0] - town[0]).hypot(q[1] - town[1]))
                    .fold(1.0_f32, f32::max);
                RegionField {
                    band: [r.levels[0] as f32, r.levels[1] as f32],
                    town,
                    reach_m,
                    anchors: rl.map(|l| l.levels.anchors.clone()).unwrap_or_default(),
                }
            })
            .collect();
        LevelField { regions }
    }

    /// The level of region `r`'s own field at a point.
    pub fn of_region(&self, r: usize, p: P2) -> f32 {
        let f = &self.regions[r];
        let d = (p[0] - f.town[0]).hypot(p[1] - f.town[1]);
        let t = (d / f.reach_m).clamp(0.0, 1.0);
        let mut level = f.band[0] + (f.band[1] - f.band[0]) * t;
        for a in &f.anchors {
            let d = (p[0] - a.at[0]).hypot(p[1] - a.at[1]);
            let w = 1.0 - crate::noise::smoothstep(a.radius_m * 0.5, a.radius_m, d);
            level += (a.level - level) * w;
        }
        level.clamp(f.band[0], f.band[1])
    }

    /// The level at a point, blended across region borders as the land is.
    pub fn at(&self, continent: &Continent, p: P2) -> f32 {
        continent
            .regions_at(p[0], p[1])
            .iter()
            .filter(|(_, w)| *w > 0.0)
            .map(|&(r, w)| self.of_region(r, p) * w)
            .sum::<f32>()
    }
}

/// A region's largest settlement.
fn main_town<'a>(map: &'a WorldMap, region: &str) -> Option<&'a Place> {
    let rank = |s: Option<&str>| match s {
        Some("capital") => 4,
        Some("town") => 3,
        Some("village") => 2,
        Some("hamlet") => 1,
        _ => 0,
    };
    map.places
        .iter()
        .filter(|p| p.kind == "settlement" && p.region == region)
        .max_by_key(|p| rank(p.size.as_deref()))
}

fn centre(rings: &[Vec<P2>]) -> P2 {
    let pts: Vec<&P2> = rings.iter().flatten().collect();
    let n = pts.len().max(1) as f32;
    [
        pts.iter().map(|p| p[0]).sum::<f32>() / n,
        pts.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

/// A camp the plan put on the land.
#[derive(Clone, Debug, PartialEq)]
pub struct PlannedCamp {
    pub id: String,
    pub name: String,
    pub region: String,
    pub recipe: String,
    pub at: P2,
    /// The level field here, rounded.
    pub level: u32,
    pub seed: u32,
    /// Shelters, totem and stones of its bivouac.
    pub site: Option<(usize, bool, usize)>,
    /// Its round (relative to `at`) and pauses.
    pub patrol: Option<(Vec<P2>, [f32; 2])>,
    pub mobs: Vec<PlannedMob>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlannedMob {
    pub creature: String,
    pub level: u32,
    pub role: Option<String>,
    /// Relative to the camp (its place in the file for a patrol); zero at a site.
    pub at: P2,
    pub yaw_deg: f32,
}

/// What the plan asks of the land beyond the continent's own answers.
pub trait LifeLand {
    /// meadow, wood_edge or wood; `None` where nothing lives (water, town,
    /// bare rock, road).
    fn habitat(&self, x: f32, z: f32) -> Option<&'static str>;
}

/// Rules a camp's ground keeps.
pub mod rules {
    /// From a settlement's edge, so its mobs never leash into the town.
    pub const TOWN_M: f32 = 120.0;
    /// From the edge of any other place of the map (dungeons, landmarks).
    pub const PLACE_M: f32 = 60.0;
    /// From a road's middle and a river's.
    pub const ROAD_M: f32 = 45.0;
    pub const RIVER_M: f32 = 40.0;
    /// From the coast.
    pub const COAST_M: f32 = 60.0;
    /// Steepest ground a camp's middle and its ring stand on (rise per metre).
    pub const SLOPE: f32 = 0.2;
    /// Steepest middle for a camp without a site (packs, patrols): they lie in the open.
    pub const PACK_SLOPE: f32 = 0.28;
    /// Steepest ground a patrol walks over.
    pub const WALK_SLOPE: f32 = 0.45;
    /// The ring checked round a camp's middle.
    pub const RING_M: f32 = 14.0;
    /// Grid the land is searched on.
    pub const CELL_M: f32 = 160.0;
    /// Clear of an authored map (it has its own camps).
    pub const PATCH_M: f32 = 120.0;
}

/// Plans the camps of every alpha region of `continent`. `levels(creature)`
/// is a creature's bestiary range (`None` if unknown: an error).
pub fn plan_camps(
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    land: &dyn LifeLand,
    levels: &dyn Fn(&str) -> Option<[u32; 2]>,
    seed: u64,
) -> Result<Vec<PlannedCamp>, AreaError> {
    let map = &continent.map;
    for r in life.recipes.values() {
        for m in &r.mobs {
            if levels(&m.creature).is_none() {
                return Err(AreaError(format!(
                    "camp recipe {}: no creature {}",
                    r.id, m.creature
                )));
            }
        }
    }
    let mut out: Vec<PlannedCamp> = Vec::new();
    for (ri, region) in map.regions.iter().enumerate() {
        let Some(rl) = life.regions.get(&region.id) else {
            continue;
        };
        if !region.alpha {
            continue;
        }
        let mut n = 0usize;
        // Camps at the map's own places first.
        for ap in &rl.camps.at_places {
            let place = map
                .places
                .iter()
                .find(|p| p.id == ap.place)
                .expect("checked at load");
            let recipe = &life.recipes[&ap.recipe];
            let lvl = band_level(field.at(continent, place.at), region);
            let s = hash3(seed, ri as i64 * 7919, n as i64 + 100_000);
            let camp = make(
                continent,
                recipe,
                region,
                ri,
                n,
                place.at,
                lvl,
                s,
                levels,
                Some(&place.id),
            )
            .ok_or_else(|| {
                AreaError(format!(
                    "region {}: {} does not fit at {} (level {lvl})",
                    region.id, recipe.id, place.id
                ))
            })?;
            out.push(camp);
            n += 1;
        }
        // Then the open land: cells of the region in a shuffled order.
        let cells = region_cells(continent, ri, seed);
        let total: f32 = rl.camps.spawns.iter().map(|s| s.weight).sum();
        for (cell, (x, z)) in cells.into_iter().enumerate() {
            if n >= rl.camps.count + rl.camps.at_places.len() {
                break;
            }
            let p = [x, z];
            if !ground_ok(continent, p, None, rules::PACK_SLOPE)
                || out.iter().any(|c| dist(c.at, p) < rl.camps.gap_m)
            {
                continue;
            }
            let here = land.habitat(x, z);
            // A camp with a site (shelters, a fire) wants flat ground.
            let flat = camp_ground(continent, p, rules::SLOPE);
            let lvl = band_level(field.at(continent, p), region);
            let h = hash3(seed ^ 0x51A7, ri as i64, cell as i64);
            // Pick by weight among the spawns that may live here.
            let fits: Vec<&Spawn> = rl
                .camps
                .spawns
                .iter()
                .filter(|s| {
                    s.habitat.is_empty() || here.is_some_and(|h| s.habitat.iter().any(|x| x == h))
                })
                .filter(|s| flat || life.recipes[&s.recipe].site.is_none())
                .filter(|s| fits_level(&life.recipes[&s.recipe], lvl, levels))
                .collect();
            if fits.is_empty() || total <= 0.0 {
                continue;
            }
            let sum: f32 = fits.iter().map(|s| s.weight).sum();
            let mut pick = unit(h) * sum;
            let spawn = fits
                .iter()
                .find(|s| {
                    pick -= s.weight;
                    pick <= 0.0
                })
                .unwrap_or(&fits[fits.len() - 1]);
            let recipe = &life.recipes[&spawn.recipe];
            if let Some(c) = make(continent, recipe, region, ri, n, p, lvl, h, levels, None) {
                out.push(c);
                n += 1;
            }
        }
    }
    Ok(out)
}

/// The level of a camp of `region` where the field says `level`: inside
/// the region's band (the field blends across borders).
fn band_level(level: f32, region: &crate::world::Region) -> u32 {
    (level.round() as u32).clamp(region.levels[0].max(1), region.levels[1].max(1))
}

fn dist(a: P2, b: P2) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The jittered cell middles of region `ri`, in an order of the seed.
fn region_cells(continent: &Continent, ri: usize, seed: u64) -> Vec<(f32, f32)> {
    let b = continent.map.bounds;
    let c = rules::CELL_M;
    let mut cells = Vec::new();
    let (nx, nz) = (
        ((b[2] - b[0]) / c).ceil() as i64,
        ((b[3] - b[1]) / c).ceil() as i64,
    );
    for j in 0..nz {
        for i in 0..nx {
            let h = hash3(seed ^ 0xCE11, i, j);
            let x = b[0] + (i as f32 + 0.2 + 0.6 * unit(h)) * c;
            let z = b[1] + (j as f32 + 0.2 + 0.6 * unit(h.rotate_left(21))) * c;
            if continent.region_index(x, z) == ri {
                cells.push((h, x, z));
            }
        }
    }
    cells.sort_by_key(|c| c.0);
    cells.into_iter().map(|(_, x, z)| (x, z)).collect()
}

/// Can a camp stand here? `home`: the map place a camp belongs to (its
/// own ground does not keep it away).
pub fn ground_ok(continent: &Continent, p: P2, home: Option<&str>, max_slope: f32) -> bool {
    use rules::*;
    let map = &continent.map;
    let [x, z] = p;
    if !map.on_land(p) || continent.coast_distance(x, z) < COAST_M {
        return false;
    }
    if continent.outside_patch(x, z) < PATCH_M {
        return false;
    }
    for pl in map.places.iter().filter(|pl| Some(pl.id.as_str()) != home) {
        let edge = pl.footprint_m.unwrap_or(0.0);
        let keep = if pl.kind == "settlement" {
            TOWN_M
        } else {
            PLACE_M
        };
        if dist(pl.at, p) < edge + keep {
            return false;
        }
    }
    if continent.road_at(x, z).is_some_and(|r| r.distance < ROAD_M) {
        return false;
    }
    if continent
        .river_at(x, z)
        .is_some_and(|r| r.distance < RIVER_M + r.width_m * 0.5)
    {
        return false;
    }
    let h = continent.height(x, z);
    if continent.water_level(x, z).is_some_and(|l| l > h - 0.5) {
        return false;
    }
    camp_ground(continent, p, max_slope)
}

/// Where a patrol walks: like a camp's ground, but any slope a walker takes.
pub fn walk_ok(continent: &Continent, p: P2, home: Option<&str>) -> bool {
    let [x, z] = p;
    let map = &continent.map;
    if !map.on_land(p) || continent.coast_distance(x, z) < rules::COAST_M * 0.5 {
        return false;
    }
    if continent.outside_patch(x, z) < rules::PATCH_M {
        return false;
    }
    for pl in map.places.iter().filter(|pl| Some(pl.id.as_str()) != home) {
        let keep = if pl.kind == "settlement" {
            rules::TOWN_M
        } else {
            rules::PLACE_M
        };
        if dist(pl.at, p) < pl.footprint_m.unwrap_or(0.0) + keep {
            return false;
        }
    }
    let h = continent.height(x, z);
    continent.slope(x, z) < rules::WALK_SLOPE
        && continent.water_level(x, z).is_none_or(|l| l < h - 0.3)
        && continent
            .road_at(x, z)
            .is_none_or(|r| r.distance > r.width_m)
}

/// A camp's middle and the ring round it: gentle and dry.
fn camp_ground(continent: &Continent, p: P2, max_slope: f32) -> bool {
    use rules::*;
    let [x, z] = p;
    let ring = (0..8).map(|k| {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        [x + RING_M * a.cos(), z + RING_M * a.sin()]
    });
    std::iter::once(p).chain(ring).all(|q| {
        continent.slope(q[0], q[1]) < max_slope
            && continent
                .water_level(q[0], q[1])
                .is_none_or(|l| l < continent.height(q[0], q[1]) - 0.5)
    })
}

/// Every creature of the recipe can live at `lvl` give or take two.
fn fits_level(r: &CampRecipe, lvl: u32, levels: &dyn Fn(&str) -> Option<[u32; 2]>) -> bool {
    r.mobs.iter().all(|m| {
        let want = lvl as i32 + m.level;
        levels(&m.creature).is_some_and(|[lo, hi]| want + 2 >= lo as i32 && want - 2 <= hi as i32)
    })
}

/// A mob's level: the camp's (plus its offset, give or take one), inside
/// its bestiary range and within two of the camp's.
fn mob_level(lvl: u32, off: i32, range: [u32; 2], rng: &mut Rng) -> u32 {
    let jitter = (rng.next_u64() % 3) as i32 - 1;
    let want = lvl as i32 + off + jitter;
    let lo = (range[0] as i32).max(lvl as i32 - 2).max(1);
    let hi = (range[1] as i32).min(lvl as i32 + 2);
    want.clamp(lo, hi.max(lo)) as u32
}

#[allow(clippy::too_many_arguments)]
fn make(
    continent: &Continent,
    recipe: &CampRecipe,
    region: &crate::world::Region,
    ri: usize,
    n: usize,
    at: P2,
    lvl: u32,
    h: u64,
    levels: &dyn Fn(&str) -> Option<[u32; 2]>,
    home: Option<&str>,
) -> Option<PlannedCamp> {
    if !fits_level(recipe, lvl, levels) {
        return None;
    }
    let mut rng = Rng::new(h);
    let mut mobs = Vec::new();
    for m in &recipe.mobs {
        // Inside the region's band too, where the creature's range allows.
        let range = levels(&m.creature)?;
        let band = [
            range[0].max(region.levels[0]),
            range[1].min(region.levels[1]),
        ];
        let range = if band[0] <= band[1] { band } else { range };
        for _ in 0..rng.count(m.count) {
            mobs.push(PlannedMob {
                creature: m.creature.clone(),
                level: mob_level(lvl, m.level, range, &mut rng),
                role: m.role.clone(),
                at: [0.0, 0.0],
                yaw_deg: 0.0,
            });
        }
    }
    if mobs.is_empty() {
        return None;
    }
    let site = recipe.site.as_ref().map(|s| {
        let shelters = rng.count(s.shelters) as usize;
        let totem = rng.chance(s.totem);
        let stones = if totem {
            rng.count(s.stones) as usize
        } else {
            0
        };
        (shelters, totem, stones)
    });
    let patrol = match &recipe.patrol {
        Some(p) => {
            // Its places in the file: two abreast, staggered, `file_m` apart.
            let f = p.file_m;
            for (i, m) in mobs.iter_mut().enumerate() {
                m.at = [
                    if i % 2 == 1 { f * 0.65 } else { 0.0 },
                    (i / 2) as f32 * f + (i % 2) as f32 * f * 0.35,
                ];
            }
            Some((round(continent, at, p, &mut rng, home)?, p.pause_s))
        }
        None => {
            if site.is_none() {
                // A pack or a watch: about its middle, facing out.
                let k = mobs.len() as f32;
                for (i, m) in mobs.iter_mut().enumerate() {
                    let a = (i as f32 + rng.f32() * 0.5) / k * std::f32::consts::TAU;
                    let r = if k > 1.0 {
                        recipe.spread_m * (0.5 + 0.5 * rng.f32())
                    } else {
                        0.0
                    };
                    m.at = [r * a.sin(), r * a.cos()];
                    m.yaw_deg = a.to_degrees() + rng.range([-40.0, 40.0]);
                }
            }
            None
        }
    };
    Some(PlannedCamp {
        id: format!("{}_{}", region.id, n),
        name: recipe.name.clone(),
        region: region.id.clone(),
        recipe: recipe.id.clone(),
        at,
        level: lvl,
        seed: (h >> 32) as u32 ^ ri as u32,
        site,
        patrol,
        mobs,
    })
}

/// A patrol's round from its start: legs that keep to good ground.
fn round(
    continent: &Continent,
    at: P2,
    p: &PatrolRecipe,
    rng: &mut Rng,
    home: Option<&str>,
) -> Option<Vec<P2>> {
    let legs = rng.count(p.legs);
    let mut pts = vec![[0.0, 0.0]];
    let mut heading = rng.f32() * std::f32::consts::TAU;
    let mut here = at;
    for _ in 0..legs {
        let mut found = None;
        for t in 0..12 {
            let turn = (t as f32 * 0.5).ceil() * if t % 2 == 0 { 0.45 } else { -0.45 };
            let a = heading + turn;
            let len = rng.range(p.leg_m);
            let q = [here[0] + len * a.sin(), here[1] + len * a.cos()];
            let ok = (1..=8).all(|k| {
                let f = k as f32 / 8.0;
                let s = [
                    here[0] + (q[0] - here[0]) * f,
                    here[1] + (q[1] - here[1]) * f,
                ];
                walk_ok(continent, s, home)
            });
            if ok {
                found = Some((q, a));
                break;
            }
        }
        let (q, a) = found?;
        pts.push([q[0] - at[0], q[1] - at[1]]);
        here = q;
        heading = a + rng.range([-0.9, 0.9]);
    }
    (pts.len() >= 2).then_some(pts)
}
