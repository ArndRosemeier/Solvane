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
    band_level, fits_level, make, pack_ground_ok, rules, LevelField, LifeData, LifeLand,
    PlannedCamp,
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
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct FixedPin {
    pub at: P2,
    pub is_site: bool,
    pub faction: Option<String>,
}

/// Lightweight 128 m spatial mask of all fixed special-place camps.
#[derive(Clone, Debug, Default, engine_shelf::Keep)]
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
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct OverlandGuidelines {
    seed: u64,
    life: LifeData,
    field: LevelField,
    fixed: FixedCampMask,
    density: BTreeMap<String, f32>,
}

impl OverlandGuidelines {
    /// The regions whose birds are of a kind of their own.
    pub fn birds(&self) -> BTreeMap<String, crate::life::SkyBird> {
        self.life.regions.iter().filter_map(|(id, r)| Some((id.clone(), r.birds?))).collect()
    }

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

/// The host chooses how much of the wilderness is occupied. Story sites and
/// starter hunts are fixed. Normal preserves the original full survey.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "lowercase")]
pub enum Population {
    Low,
    #[default]
    Normal,
    High,
}

impl Population {
    pub const ALL: [Self; 3] = [Self::Low, Self::Normal, Self::High];

    pub fn key(self) -> &'static str {
        ["low", "normal", "high"][self as usize]
    }

    pub fn named(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    pub fn keeps_normal_home(self, seed: u32) -> bool {
        self != Self::Low || hash3(0x5167, seed as i64, 0) % 3 == 0
    }

    /// The authored territory predates the full survey. Hold its radius
    /// constant at all three settings so no home moves when the dial turns.
    pub fn territory(metres: f32) -> f32 {
        metres / 10.0_f32.sqrt()
    }
}

type Cell = (i32, i32);
use crate::world::dist;
use std::sync::Arc;
mod homes;
mod moves;
use homes::{Claim, Survey};

/// Static passage sites used both by lazy inhabitants and by treasure on
/// the land worker. Population settings can change only the inhabitants.
pub fn passage_homes(c: &Continent) -> impl Iterator<Item = (P2, &'static str)> {
    homes::passages(c)
        .into_values()
        .flatten()
        .map(|d| (d.at, d.kind))
}

/// A dry, non-shaft floor with a roof and room for a standing occupant.
pub fn sheltered_floor(c: &Continent, p: P2) -> bool {
    homes::sheltered(c, p)
}

/// Keep the normal survey and the bounded High neighbourhood cache per streamed world.
/// Evaluating a neighbour never recurses, and eviction cannot change a winner.
pub struct CellPlanner {
    guide: Arc<OverlandGuidelines>,
    claims: BTreeMap<Cell, Arc<Vec<Claim>>>,
    order: std::collections::VecDeque<Cell>,
    passages: BTreeMap<Cell, Vec<homes::Den>>,
    population: Population,
    high: BTreeMap<Cell, Vec<PlannedCamp>>,
    high_order: std::collections::VecDeque<Cell>,
    today: moves::Today,
}

impl CellPlanner {
    pub fn new(guide: Arc<OverlandGuidelines>, continent: &Continent) -> Self {
        Self {
            guide,
            claims: BTreeMap::new(),
            order: Default::default(),
            passages: homes::passages(continent),
            population: Population::default(),
            high: BTreeMap::new(),
            high_order: Default::default(),
            today: moves::Today::default(),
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
        let dens = self.passages.get(&cell).map_or(&[][..], Vec::as_slice);
        let claims = Arc::new(survey.propose(cell, dens, self.today.turn(self.guide.seed, cell)));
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
        levels: crate::life::LevelsOf,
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
        let cell = (cx, cz);
        if self.population != Population::High {
            return self.resolved(cell, &survey, None);
        }
        // A single cell is often empty or full. Share the extra half of the
        // normal mob slots across a neighbourhood so a crowded cell can
        // contribute its share in a nearby clearing. Cache only on High.
        if !self.high.contains_key(&cell) {
            self.fill_neighbourhood(cell, &survey);
        }
        self.high[&cell].clone()
    }

    fn fill_neighbourhood(&mut self, (x, z): Cell, survey: &Survey<'_>) {
        const SIDE: i32 = 3;
        let x = x.div_euclid(SIDE) * SIDE;
        let z = z.div_euclid(SIDE) * SIDE;
        if self.high_order.len() >= 1024 / (SIDE * SIDE) as usize {
            if let Some((a, b)) = self.high_order.pop_front() {
                for i in a..a + SIDE {
                    for j in b..b + SIDE {
                        self.high.remove(&(i, j));
                    }
                }
            }
        }
        self.high_order.push_back((x, z));
        let mut occupied = Vec::new();
        let mut slots = 0;
        for i in x..x + SIDE {
            for j in z..z + SIDE {
                let base = self.resolved((i, j), survey, Some(&mut occupied));
                slots += base.iter().map(|h| h.mobs.len()).sum::<usize>();
                self.high.insert((i, j), base);
            }
        }

        // Every additional pack costs twice its slots. Use a weighted coin
        // for the last indivisible pack. Never grow the size of a fight.
        let turn = self.today.turn(self.guide.seed ^ 0xD1A1, (x, z));
        let seed = moves::seed_of(hash3(self.guide.seed ^ 0xD1A1, x as i64, z as i64), turn);
        let mut rng = Rng::new(seed);
        let width = OVERLAND_CELL_M * SIDE as f32;
        let origin = [x as f32 * OVERLAND_CELL_M, z as f32 * OVERLAND_CELL_M];
        let outside = |i, j| i < x || i >= x + SIDE || j < z || j >= z + SIDE;
        // Cheap point rejects are common on crowded ground. Bound the more
        // expensive terrain and habitat probes separately on difficult land.
        let mut probes = SIDE * SIDE * 24;
        for i in 0..(SIDE * SIDE * 192) {
            if slots == 0 || probes == 0 {
                break;
            }
            let [u, v] = [rng.f32() * width, rng.f32() * width];
            let margin = u.min(v).min(width - u).min(width - v);
            let at = [origin[0] + u, origin[1] + v];
            if margin < rules::GROUP_GAP_M * 0.5
                || occupied
                    .iter()
                    .any(|q| crate::world::dist2(at, q.at) < rules::GROUP_GAP_M.powi(2))
            {
                continue;
            }
            probes -= 1;
            let Some(h) = survey.supplement(at, hash3(seed, i as i64, 4)) else {
                continue;
            };
            // Adjacent neighbourhoods each reserve half of the required gap
            // for new homes. Check existing neighbours at their actual positions.
            if margin < h.reach() * 0.5
                || occupied.iter().any(|q| h.conflicts(q, survey.enemies))
                || self.blocked(&h, survey, outside, false)
            {
                continue;
            }
            let Some(camp) = survey.materialize(&h) else {
                continue;
            };
            let cost = camp.mobs.len() * 2;
            if slots < cost && !rng.chance(slots as f32 / cost as f32) {
                break;
            }
            slots = slots.saturating_sub(cost);
            occupied.push(h);
            self.high
                .get_mut(&overland_cell(at[0], at[1]))
                .unwrap()
                .push(camp);
        }
    }

    fn resolved(
        &mut self,
        cell: Cell,
        survey: &Survey<'_>,
        mut occupied: Option<&mut Vec<Claim>>,
    ) -> Vec<PlannedCamp> {
        let mut out = Vec::new();
        for h in self.proposals(cell, survey).iter() {
            if self.blocked(h, survey, |i, j| (i, j) != cell, true) {
                continue;
            }
            if let Some(camp) = survey.materialize(h) {
                if self.population.keeps_normal_home(camp.seed) {
                    if let Some(claims) = &mut occupied {
                        claims.push(h.clone());
                    }
                    out.push(camp);
                }
            }
        }
        out
    }

    fn blocked(
        &mut self,
        h: &Claim,
        survey: &Survey<'_>,
        check: impl Fn(i32, i32) -> bool,
        ranked: bool,
    ) -> bool {
        let reach = h.reach();
        let [x, z] = h.at;
        let (x0, z0) = overland_cell(x - reach, z - reach);
        let (x1, z1) = overland_cell(x + reach, z + reach);
        for nx in x0..=x1 {
            for nz in z0..=z1 {
                if check(nx, nz)
                    && self.proposals((nx, nz), survey).iter().any(|other| {
                        (!ranked || other.rank() > h.rank()) && h.conflicts(other, survey.enemies)
                    })
                {
                    return true;
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::{CampRecipe, LifeLine, MobRecipe, RegionLife};
    use crate::places::spacing_spread;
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
                    silk: None,
                    statue: None,
                }],
                faction: None,
                spread_m: 5.0,
                lantern: false,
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
                life: vec![LifeLine {
                    recipe: "wolf_pack".into(),
                    per_km2: 24.0,
                    active: None,
                }],
                ..RegionLife::default()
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
    fn presets_keep_homes_across_cell_boundaries() {
        let (c, guide) = tiny_world();
        let mut planner = CellPlanner::new(Arc::new(guide), &c);
        let levels = |_: &str| Some([1, 20]);
        let enemies = |_: &str, _: &str| false;
        let mut survey = |setting, reverse: bool| {
            planner.set_population(setting);
            let mut camps = Vec::new();
            for x in 3..12 {
                for z in 3..12 {
                    let (i, j) = if reverse { (14 - x, 14 - z) } else { (x, z) };
                    camps.extend(planner.eval_cell(i, j, &c, &OpenMeadow, &levels, &enemies));
                }
            }
            camps
        };
        let full = survey(Population::Normal, false);
        let reduced = survey(Population::Low, true);
        let busy = survey(Population::High, true);
        assert_eq!(full, survey(Population::Normal, false));
        let slots = |camps: &[PlannedCamp]| camps.iter().map(|c| c.mobs.len()).sum::<usize>();
        eprintln!(
            "slots {} {} {}",
            slots(&reduced),
            slots(&full),
            slots(&busy)
        );
        assert!(reduced.iter().all(|h| full.contains(h)));
        assert!(full.iter().all(|h| busy.contains(h)));
        assert!((0.28..0.39).contains(&(slots(&reduced) as f32 / slots(&full) as f32)));
        let ratio = slots(&busy) as f32 / slots(&full) as f32;
        assert!((1.45..1.55).contains(&ratio), "high ratio {ratio}");
        for (i, h) in busy.iter().enumerate() {
            assert!(busy[..i]
                .iter()
                .all(|q| dist(h.at, q.at) >= rules::GROUP_GAP_M));
        }
    }

    #[test]
    fn eval_overland_cell_is_deterministic_respects_clearances_and_is_not_a_grid() {
        let (continent, guide) = tiny_world();
        let mut guide = CellPlanner::new(Arc::new(guide), &continent);
        guide.set_population(Population::Low);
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
