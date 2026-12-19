//! Guideline-driven overland cell evaluation (`128 m × 128 m`) for Issue #705 Phase 3.
//!
//! Fixed special places (hand-authored sites, bivouacs/waycamps, story pockets,
//! starter rings, reserved named-rare hosts, clashing road patrols) are planned
//! upfront via [`crate::life::plan_fixed_camps`]. Stateless open-land packs and
//! non-road patrols are evaluated lazily here on a 128 m cell grid aligned with
//! the host's spatial sleep index (`CAMP_CELL_M = 128.0`), producing stable camp
//! IDs (`cell_<cx>_<cz>_<home seed>_<recipe>`). Only the small passage index
//! is prepared up front.

use crate::continent::Continent;
use crate::life::{
    band_level, bog_ground_ok, fits_level, make, rules, LevelField, LifeData, LifeLand, PlannedCamp,
};
use crate::noise::{hash3, Rng};
use crate::places::sample_order;
use crate::world::{WorldMap, P2};
use std::collections::{BTreeMap, BTreeSet};

/// Side length of one overland cell in metres (aligned with `Host`'s `CAMP_CELL_M`).
pub const OVERLAND_CELL_M: f32 = 128.0;

/// Area of one overland cell in km² (`0.016384 km²`).
pub const OVERLAND_CELL_KM2: f32 = (OVERLAND_CELL_M * OVERLAND_CELL_M) / 1_000_000.0;

/// Stable ID prefix for camps generated from overland guideline cells.
pub const OVERLAND_CAMP_PREFIX: &str = "cell_";

/// Cell coordinates `(cx, cz)` containing world position `(x, z)`.
#[inline]
pub fn overland_cell(x: f32, z: f32) -> (i32, i32) {
    (
        (x / OVERLAND_CELL_M).floor() as i32,
        (z / OVERLAND_CELL_M).floor() as i32,
    )
}

/// World-space centre `[x, z]` of overland cell `(cx, cz)`.
#[inline]
pub fn overland_cell_center(cx: i32, cz: i32) -> P2 {
    [
        (cx as f32 + 0.5) * OVERLAND_CELL_M,
        (cz as f32 + 0.5) * OVERLAND_CELL_M,
    ]
}

/// One fixed camp's footprint recorded in [`FixedCampMask`] so on-demand
/// overland cells respect `GROUP_GAP_M`, `avoids["camp"]`, and `FACTION_GAP_M`.
#[derive(Clone, Debug)]
pub struct FixedPin {
    pub at: P2,
    pub is_site: bool,
    pub faction: Option<String>,
}

/// Lightweight 128 m spatial mask of all fixed special-place camps.
#[derive(Clone, Debug, Default)]
pub struct FixedCampMask {
    buckets: BTreeMap<(i32, i32), Vec<FixedPin>>,
}

impl FixedCampMask {
    pub fn new(pins: impl IntoIterator<Item = FixedPin>) -> Self {
        let mut buckets: BTreeMap<(i32, i32), Vec<FixedPin>> = BTreeMap::new();
        for pin in pins {
            let cell = overland_cell(pin.at[0], pin.at[1]);
            buckets.entry(cell).or_default().push(pin);
        }
        Self { buckets }
    }

    fn any_matching(&self, p: P2, radius_m: f32, pred: impl Fn(&FixedPin) -> bool) -> bool {
        if radius_m <= 0.0 || self.buckets.is_empty() {
            return false;
        }
        let (cx, cz) = overland_cell(p[0], p[1]);
        let r = (radius_m / OVERLAND_CELL_M).ceil() as i32;
        for dx in -r..=r {
            for dz in -r..=r {
                if let Some(list) = self.buckets.get(&(cx + dx, cz + dz)) {
                    if list
                        .iter()
                        .any(|pin| pred(pin) && dist(pin.at, p) < radius_m)
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn within_any(&self, p: P2, radius_m: f32) -> bool {
        self.any_matching(p, radius_m, |_| true)
    }

    pub fn within_site(&self, p: P2, radius_m: f32) -> bool {
        self.any_matching(p, radius_m, |pin| pin.is_site)
    }

    pub fn within_enemy(
        &self,
        p: P2,
        faction: &str,
        enemies: &dyn Fn(&str, &str) -> bool,
        radius_m: f32,
    ) -> bool {
        self.any_matching(p, radius_m, |pin| {
            pin.faction
                .as_deref()
                .is_some_and(|g| enemies(faction, g) || enemies(g, faction))
        })
    }
}

/// Immutable regional weights, level field and fixed exclusions for a world.
#[derive(Clone, Debug)]
pub struct OverlandGuidelines {
    seed: u64,
    life: LifeData,
    field: LevelField,
    fixed: FixedCampMask,
    density: BTreeMap<String, f32>,
}

impl OverlandGuidelines {
    pub fn new(seed: u64, life: LifeData, field: LevelField, fixed: FixedCampMask) -> Self {
        let density = life
            .regions
            .iter()
            .map(|(id, region)| {
                let weight = region
                    .life
                    .iter()
                    .filter(|l| life.recipes[&l.recipe].is_overland())
                    .map(|l| l.per_km2)
                    .sum();
                (id.clone(), weight)
            })
            .collect();
        Self {
            density,
            seed,
            life,
            field,
            fixed,
        }
    }

    pub fn life(&self) -> &LifeData {
        &self.life
    }

    pub fn field(&self) -> &LevelField {
        &self.field
    }

    /// Every creature ID that can be spawned by any overland region guideline
    /// on `map` (used to preload creature models & far meshes once at startup).
    pub fn overland_creatures(&self, map: &WorldMap) -> Vec<String> {
        let mut out = BTreeSet::new();
        for region in &map.regions {
            if !region.alpha {
                continue;
            }
            let Some(rl) = self.life.regions.get(&region.id) else {
                continue;
            };
            for line in &rl.life {
                let Some(recipe) = self.life.recipes.get(&line.recipe) else {
                    continue;
                };
                if !recipe.is_overland() {
                    continue;
                }
                for mob in &recipe.mobs {
                    out.insert(mob.creature.clone());
                }
            }
        }
        out.into_iter().collect()
    }
}

/// A persisted host preference. Lower settings reveal a stable subset of the
/// same homes, so changing the dial never renumbers a surviving camp's slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(from = "u8", into = "u8")]
pub struct Population(u8);

impl Population {
    pub const MAX: u8 = 10;
    pub fn includes(self, seed: u32) -> bool {
        hash3(0x5167, seed as i64, 0) % (Self::MAX as u64) < self.0 as u64
    }
}
impl Default for Population {
    fn default() -> Self {
        Self(Self::MAX)
    }
}
impl From<u8> for Population {
    fn from(v: u8) -> Self {
        Self(v.clamp(1, Self::MAX))
    }
}
impl From<Population> for u8 {
    fn from(v: Population) -> Self {
        v.0
    }
}

type Cell = (i32, i32);
use crate::world::dist;
use std::sync::Arc;
mod homes;
use homes::{Claim, Survey};

/// Static passage sites used both by lazy inhabitants and by treasure on
/// the land worker. Population settings can change only the inhabitants.
pub fn passage_homes(c: &Continent) -> impl Iterator<Item = (P2, &'static str)> {
    homes::passages(c).into_values().flatten().map(|d| (d.at, d.kind))
}

/// A dry, non-shaft floor with a roof and room for a standing occupant.
pub fn sheltered_floor(c: &Continent, p: P2) -> bool {
    homes::sheltered(c, p)
}

/// One cache per streamed world. Only raw, independent claims are cached.
/// Evaluating a neighbour never recurses, and eviction cannot change a winner.
pub struct CellPlanner {
    guide: Arc<OverlandGuidelines>,
    claims: BTreeMap<Cell, Arc<Vec<Claim>>>,
    order: std::collections::VecDeque<Cell>,
    passages: BTreeMap<Cell, Vec<homes::Den>>,
    population: Population,
}

impl CellPlanner {
    pub fn new(guide: Arc<OverlandGuidelines>, continent: &Continent) -> Self {
        Self {
            guide,
            claims: BTreeMap::new(),
            order: Default::default(),
            passages: homes::passages(continent),
            population: Population::default(),
        }
    }

    pub fn set_population(&mut self, population: Population) {
        self.population = population;
    }
    pub fn guidelines(&self) -> &OverlandGuidelines {
        &self.guide
    }

    fn proposals(&mut self, cell: Cell, survey: &Survey<'_>) -> Arc<Vec<Claim>> {
        if let Some(c) = self.claims.get(&cell) {
            return c.clone();
        }
        if self.order.len() >= 1024 {
            if let Some(old) = self.order.pop_front() {
                self.claims.remove(&old);
            }
        }
        let claims =
            Arc::new(survey.propose(cell, self.passages.get(&cell).map_or(&[], Vec::as_slice)));
        self.order.push_back(cell);
        self.claims.insert(cell, claims.clone());
        claims
    }

    /// Compare real homes (including across borders), not rolls or cell centres.
    /// A higher ranked claim wins every pair. No dependence on travel direction.
    pub fn eval_cell(
        &mut self,
        cx: i32,
        cz: i32,
        continent: &Continent,
        land: &dyn LifeLand,
        levels: &dyn Fn(&str) -> Option<[u32; 2]>,
        enemies: &dyn Fn(&str, &str) -> bool,
    ) -> Vec<PlannedCamp> {
        let guide = self.guide.clone();
        let survey = Survey {
            guide: &guide,
            continent,
            land,
            levels,
            enemies,
        };
        let here = self.proposals((cx, cz), &survey);
        let mut out = Vec::new();
        'home: for h in here.iter() {
            let reach = h.reach();
            let [x, z] = h.at;
            let (x0, z0) = overland_cell(x - reach, z - reach);
            let (x1, z1) = overland_cell(x + reach, z + reach);
            for nx in x0..=x1 {
                for nz in z0..=z1 {
                    if (nx, nz) == (cx, cz) {
                        continue;
                    }
                    if self
                        .proposals((nx, nz), &survey)
                        .iter()
                        .any(|other| other.rank() > h.rank() && h.conflicts(other, enemies))
                    {
                        continue 'home;
                    }
                }
            }
            if let Some(camp) = survey.materialize(h) {
                if self.population.includes(camp.seed) {
                    out.push(camp);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::{CampRecipe, Levels, LifeLine, MobRecipe, RegionLife};
    use crate::places::{spacing_spread, Clump};
    use crate::world::WorldMap;

    struct OpenMeadow;
    impl LifeLand for OpenMeadow {
        fn habitat(&self, _x: f32, _z: f32) -> Option<&'static str> {
            Some("meadow")
        }
    }

    fn tiny_world() -> (Continent, OverlandGuidelines) {
        let map: WorldMap = serde_json::from_str(
            r##"{
            "id": "test", "seed": 11, "bounds": [-2400,-2400,2400,2400],
            "frame": {"x":"east","z":"south","sea_level_m":0},
            "land": {"blend_m":100,"relief_scale_m":200,"relief_octaves":2,
                     "shore_m":40,"cliff_shore_m":20},
            "coast": [[-2000,-2000],[2000,-2000],[2000,2000],[-2000,2000]],
            "islands": [],
            "regions": [{"id":"downs","name":"Downs","levels":[1,10],"biome":"meadow",
                "outline":[[[-2000,-2000],[2000,-2000],[2000,2000],[-2000,2000]]],
                "base_m":14,"relief_m":0,"cliffs":false,"colour":"#669944","alpha":true}],
            "ridges":[], "lakes":[], "roads":[], "maps":[], "rivers":[],
            "places":[{"id":"oak_town","name":"Oak Town","kind":"settlement","region":"downs",
                "at":[0,0],"size":"town","footprint_m":120,"ground":"flat"}]
            }"##,
        )
        .unwrap();
        let continent = Continent::new(map, None, 32.0);
        let mut life = LifeData::default();
        life.recipes.insert(
            "wolf_pack".into(),
            CampRecipe {
                note: String::new(),
                id: "wolf_pack".into(),
                name: "Wolf Pack".into(),
                site: None,
                patrol: None,
                mobs: vec![MobRecipe {
                    creature: "wolf".into(),
                    count: [2, 3],
                    role: None,
                    level: 0,
                }],
                faction: None,
                spread_m: 5.0,
            },
        );
        life.habitats.insert(
            "wolf_pack".into(),
            serde_json::from_str(
                r#"{"homes":{"meadow":1.0},"way":"pack","territory_m":60.0,"avoids":{"town":120.0}}"#,
            )
            .unwrap(),
        );
        life.regions.insert(
            "downs".into(),
            RegionLife {
                note: String::new(),
                levels: Levels::default(),
                pockets: BTreeMap::new(),
                life: vec![LifeLine {
                    recipe: "wolf_pack".into(),
                    per_km2: 24.0,
                }],
                clump: Clump::default(),
                at_places: vec![],
                bog: false,
            },
        );
        let field = LevelField::new(&continent.map, &life);
        let mask = FixedCampMask::new([FixedPin {
            at: [600.0, 600.0],
            is_site: true,
            faction: None,
        }]);
        let guidelines = OverlandGuidelines::new(0x1F_E5EE_D004, life, field, mask);
        (continent, guidelines)
    }

    #[test]
    fn lower_density_keeps_the_same_homes_across_cell_boundaries() {
        let (c, guide) = tiny_world();
        let guide = Arc::new(guide);
        let mut rich = CellPlanner::new(guide.clone(), &c);
        let mut sparse = CellPlanner::new(guide, &c);
        sparse.set_population(3.into());
        let levels = |_: &str| Some([1, 20]);
        let enemies = |_: &str, _: &str| false;
        let mut full = Vec::new();
        let mut reduced = Vec::new();
        for x in 3..8 {
            for z in 3..8 {
                full.extend(rich.eval_cell(x, z, &c, &OpenMeadow, &levels, &enemies));
                reduced.extend(sparse.eval_cell(
                    10 - x,
                    10 - z,
                    &c,
                    &OpenMeadow,
                    &levels,
                    &enemies,
                ));
            }
        }
        assert!(!reduced.is_empty() && reduced.len() < full.len());
        assert!(reduced.iter().all(|h| full.contains(h)));
        for (i, h) in full.iter().enumerate() {
            assert!(full[..i]
                .iter()
                .all(|q| dist(h.at, q.at) >= rules::GROUP_GAP_M));
        }
    }

    #[test]
    fn eval_overland_cell_is_deterministic_respects_clearances_and_is_not_a_grid() {
        let (continent, guide) = tiny_world();
        let mut guide = CellPlanner::new(Arc::new(guide), &continent);
        // Compare against the original abundance. At 10× on an all-meadow
        // fixture the minimum separation dominates nearest-neighbour spread.
        guide.set_population(1.into());
        let levels = |id: &str| (id == "wolf").then_some([1, 20]);
        let enemies = |_: &str, _: &str| false;

        // Town cell (0, 0) and ocean cell (40, 40) produce zero overland camps.
        assert!(guide
            .eval_cell(0, 0, &continent, &OpenMeadow, &levels, &enemies)
            .is_empty());
        assert!(guide
            .eval_cell(40, 40, &continent, &OpenMeadow, &levels, &enemies)
            .is_empty());

        // Determinism and clearances across a 10x10 open-land block.
        let mut pts = Vec::new();
        for cx in 3..13 {
            for cz in 3..13 {
                let a = guide.eval_cell(cx, cz, &continent, &OpenMeadow, &levels, &enemies);
                let b = guide.eval_cell(cx, cz, &continent, &OpenMeadow, &levels, &enemies);
                assert_eq!(a, b, "cell ({cx}, {cz}) must be 100% deterministic");
                for camp in &a {
                    assert_eq!(overland_cell(camp.at[0], camp.at[1]), (cx, cz));
                    assert!(
                        dist(camp.at, [600.0, 600.0]) >= rules::GROUP_GAP_M,
                        "must respect fixed-camp clearance"
                    );
                    assert!(
                        dist(camp.at, [0.0, 0.0]) >= 240.0,
                        "must respect town clearance"
                    );
                    pts.push(camp.at);
                }
            }
        }
        assert!(
            pts.len() >= 15,
            "expected realistic open-land density, got {}",
            pts.len()
        );
        let spread = spacing_spread(&pts);
        assert!(
            spread > 0.25,
            "overland points must be organic, not a uniform grid (spread={spread:.3})"
        );
    }
}
