//! Guideline-driven overland cell evaluation (`128 m × 128 m`) for Issue #705 Phase 3.
//!
//! Fixed special places (hand-authored sites, bivouacs/waycamps, story pockets,
//! starter rings, reserved named-rare hosts, clashing road patrols) are planned
//! upfront via [`crate::life::plan_fixed_camps`]. Stateless open-land packs and
//! non-road patrols are evaluated lazily here on a 128 m cell grid aligned with
//! the host's spatial sleep index (`CAMP_CELL_M = 128.0`), producing stable camp
//! IDs (`cell_<cx>_<cz>_<slot>`) and organic clumped spacing with zero startup
//! cost for distant regions.

use crate::continent::Continent;
use crate::life::{
    band_level, bog_ground_ok, fits_level, ground_ok, make, rules, CampRecipe, LevelField,
    LifeData, LifeLand, PlannedCamp, RegionLife,
};
use crate::noise::{hash3, Rng};
use crate::places::{sample_order, Clump, Habitat, Home, ResolvedHabitatPocket, FEATURES};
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

fn dist(a: P2, b: P2) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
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
                    if list.iter().any(|pin| pred(pin) && dist(pin.at, p) < radius_m) {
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

/// Pure, deterministic evaluator for `128 m × 128 m` overland cells.
/// Construct once at world startup from `LifeData`, `LevelField`, and the
/// fixed-camp mask; evaluate any cell `(cx, cz)` on demand in sub-millisecond time.
#[derive(Clone, Debug)]
pub struct OverlandGuidelines {
    seed: u64,
    life: LifeData,
    field: LevelField,
    fixed: FixedCampMask,
}

impl OverlandGuidelines {
    pub fn new(seed: u64, life: LifeData, field: LevelField, fixed: FixedCampMask) -> Self {
        Self {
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

    /// Evaluates one `128 m × 128 m` overland cell `(cx, cz)` deterministically,
    /// returning all stateless open-land packs and non-road patrols whose home
    /// falls in this cell. Camp IDs are stable: `cell_<cx>_<cz>_<slot>`.
    pub fn eval_cell(
        &self,
        cx: i32,
        cz: i32,
        continent: &Continent,
        land: &dyn LifeLand,
        levels: &dyn Fn(&str) -> Option<[u32; 2]>,
        enemies: &dyn Fn(&str, &str) -> bool,
    ) -> Vec<PlannedCamp> {
        let x0 = cx as f32 * OVERLAND_CELL_M;
        let z0 = cz as f32 * OVERLAND_CELL_M;
        let probes = [
            [x0 + 64.0, z0 + 64.0],
            [x0 + 32.0, z0 + 32.0],
            [x0 + 96.0, z0 + 32.0],
            [x0 + 32.0, z0 + 96.0],
            [x0 + 96.0, z0 + 96.0],
        ];
        // Tally land probes per alpha region so ocean/unpopulated cells exit immediately.
        let mut region_counts: BTreeMap<usize, u32> = BTreeMap::new();
        for p in probes {
            if continent.map.on_land(p) {
                let ri = continent.region_index(p[0], p[1]);
                let region = &continent.map.regions[ri];
                if region.alpha && self.life.regions.contains_key(&region.id) {
                    *region_counts.entry(ri).or_default() += 1;
                }
            }
        }
        if region_counts.is_empty() {
            return Vec::new();
        }

        let cell_pockets = collect_cell_pockets(continent, [x0, z0], [x0 + OVERLAND_CELL_M, z0 + OVERLAND_CELL_M]);
        let water_pockets = collect_water_pockets(
            continent,
            [x0 - OVERLAND_CELL_M, z0 - OVERLAND_CELL_M],
            [x0 + 2.0 * OVERLAND_CELL_M, z0 + 2.0 * OVERLAND_CELL_M],
        );

        let mut out: Vec<PlannedCamp> = Vec::new();
        let mut by_recipe: BTreeMap<String, Vec<P2>> = BTreeMap::new();
        for (ri, count) in region_counts {
            let share = count as f32 / probes.len() as f32;
            self.eval_region_in_cell(
                cx,
                cz,
                ri,
                share,
                continent,
                land,
                levels,
                enemies,
                &cell_pockets,
                &water_pockets,
                &mut out,
                &mut by_recipe,
            );
        }
        for (slot, camp) in out.iter_mut().enumerate() {
            camp.id = format!("{OVERLAND_CAMP_PREFIX}{cx}_{cz}_{slot}");
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn eval_region_in_cell(
        &self,
        cx: i32,
        cz: i32,
        ri: usize,
        share: f32,
        continent: &Continent,
        land: &dyn LifeLand,
        levels: &dyn Fn(&str) -> Option<[u32; 2]>,
        enemies: &dyn Fn(&str, &str) -> bool,
        cell_pockets: &[&ResolvedHabitatPocket],
        water_pockets: &[P2],
        out: &mut Vec<PlannedCamp>,
        by_recipe: &mut BTreeMap<String, Vec<P2>>,
    ) {
        let region = &continent.map.regions[ri];
        let Some(rl) = self.life.regions.get(&region.id) else {
            return;
        };
        let rseed = hash3(self.seed, ri as i64, 0x90C);
        let center = overland_cell_center(cx, cz);
        let clump_here = rl.clump.at(rseed, center);

        for (li, line) in rl.life.iter().enumerate() {
            let Some(recipe) = self.life.recipes.get(&line.recipe) else {
                continue;
            };
            if !recipe.is_overland() {
                continue;
            }
            let Some(habitat) = self.life.habitats.get(&line.recipe) else {
                continue;
            };
            let lseed = cell_line_seed(self.seed, cx, cz, ri, li);
            let mut rng = Rng::new(lseed);
            let expected = line.per_km2 * OVERLAND_CELL_KM2 * clump_here * share;
            let want = roll_count(expected, &mut rng);
            if want == 0 {
                continue;
            }
            if self.neighbor_claims_territory(cx, cz, ri, li, line.per_km2, &rl.clump, rseed, habitat.territory_m) {
                continue;
            }
            let homes = self.cell_candidates(
                cx,
                cz,
                ri,
                rl,
                recipe,
                habitat,
                rseed,
                lseed,
                continent,
                land,
                levels,
                cell_pockets,
                water_pockets,
            );
            if homes.is_empty() {
                continue;
            }
            self.pick_in_cell(
                &homes,
                want,
                ri,
                recipe,
                habitat,
                lseed,
                continent,
                levels,
                enemies,
                cell_pockets,
                out,
                by_recipe,
            );
        }
    }

    /// Order-independent cross-cell territory guard: if `territory_m` exceeds half
    /// a cell and a higher-priority neighbor cell also rolls this same recipe,
    /// yield so large predators stay separated across cell borders.
    #[allow(clippy::too_many_arguments)]
    fn neighbor_claims_territory(
        &self,
        cx: i32,
        cz: i32,
        ri: usize,
        li: usize,
        per_km2: f32,
        clump: &Clump,
        rseed: u64,
        territory_m: f32,
    ) -> bool {
        if territory_m < OVERLAND_CELL_M * 0.75 {
            return false;
        }
        let my_prio = cell_line_seed(self.seed ^ 0x51A7, cx, cz, ri, li);
        let reach = ((territory_m / OVERLAND_CELL_M).ceil() as i32).min(2);
        let my_at = overland_cell_center(cx, cz);
        for dx in -reach..=reach {
            for dz in -reach..=reach {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let (nx, nz) = (cx + dx, cz + dz);
                let nat = overland_cell_center(nx, nz);
                if dist(my_at, nat) >= territory_m {
                    continue;
                }
                let n_prio = cell_line_seed(self.seed ^ 0x51A7, nx, nz, ri, li);
                if n_prio <= my_prio {
                    continue;
                }
                let nseed = cell_line_seed(self.seed, nx, nz, ri, li);
                let mut nrng = Rng::new(nseed);
                let n_exp = per_km2 * OVERLAND_CELL_KM2 * clump.at(rseed, nat);
                if roll_count(n_exp, &mut nrng) > 0 {
                    return true;
                }
            }
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn cell_candidates(
        &self,
        cx: i32,
        cz: i32,
        ri: usize,
        rl: &RegionLife,
        recipe: &CampRecipe,
        habitat: &Habitat,
        rseed: u64,
        lseed: u64,
        continent: &Continent,
        land: &dyn LifeLand,
        levels: &dyn Fn(&str) -> Option<[u32; 2]>,
        cell_pockets: &[&ResolvedHabitatPocket],
        water_pockets: &[P2],
    ) -> Vec<Home> {
        let region = &continent.map.regions[ri];
        let x0 = cx as f32 * OVERLAND_CELL_M;
        let z0 = cz as f32 * OVERLAND_CELL_M;
        let mut raw: Vec<(P2, Option<usize>, f32)> = Vec::new();
        let mut rng = Rng::new(lseed ^ 0x40E5);

        for (pi, pk) in cell_pockets.iter().enumerate() {
            if pk.region != region.id {
                continue;
            }
            if let Some(&w) = habitat.homes.get(&pk.kind) {
                let at = pk.home_at(&mut rng);
                let w = if pk.den && matches!(habitat.way.as_str(), "den" | "loner" | "pack") {
                    (w * 1.3).min(1.0)
                } else {
                    w
                };
                raw.push((at, Some(pi), w));
            }
        }

        let land_w: Vec<(&str, f32)> = FEATURES
            .iter()
            .filter_map(|f| habitat.homes.get(*f).map(|w| (*f, *w)))
            .collect();
        if !land_w.is_empty() {
            const SAMPLES: usize = 12;
            for _ in 0..SAMPLES {
                let p = [x0 + rng.f32() * OVERLAND_CELL_M, z0 + rng.f32() * OVERLAND_CELL_M];
                let Some(f) = land.habitat(p[0], p[1]) else {
                    continue;
                };
                if let Some((_, w)) = land_w.iter().find(|(g, _)| *g == f) {
                    raw.push((p, None, *w));
                }
            }
        }

        let slope_max = rules::PACK_SLOPE;
        raw.into_iter()
            .filter_map(|(p, pocket, w)| {
                if continent.region_index(p[0], p[1]) != ri {
                    return None;
                }
                let s = continent.slope(p[0], p[1]);
                if s < habitat.slope[0] || s > habitat.slope[1] {
                    return None;
                }
                let ok = if rl.bog {
                    bog_ground_ok(continent, p, slope_max)
                } else {
                    ground_ok(continent, p, None, slope_max)
                };
                if !ok {
                    return None;
                }
                let lvl = band_level(self.field.at(continent, p), region);
                if !fits_level(recipe, lvl, levels) {
                    return None;
                }
                if let Some(&road) = habitat.avoids.get("road") {
                    if continent.road_at(p[0], p[1]).is_some_and(|r| r.distance < road) {
                        return None;
                    }
                }
                if let Some(&town) = habitat.avoids.get("town") {
                    let near = continent.map.places.iter().any(|pl| {
                        pl.kind == "settlement"
                            && dist(pl.at, p) < pl.footprint_m.unwrap_or(0.0) + town
                    });
                    if near {
                        return None;
                    }
                }
                let mut score = w * rl.clump.at(rseed, p);
                if let Some(wm) = habitat.water_m {
                    let near = continent
                        .river_at(p[0], p[1])
                        .map(|rv| rv.distance)
                        .unwrap_or(f32::MAX)
                        .min(continent.lake_distance(p[0], p[1]))
                        .min(
                            water_pockets
                                .iter()
                                .map(|&q| dist(q, p))
                                .fold(f32::MAX, f32::min),
                        );
                    score *= if near <= wm { 1.0 } else { 0.35 };
                }
                (score > 0.02).then_some(Home {
                    at: p,
                    pocket,
                    score: if pocket.is_some() { score * 4.0 } else { score },
                })
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_in_cell(
        &self,
        homes: &[Home],
        want: usize,
        ri: usize,
        recipe: &CampRecipe,
        habitat: &Habitat,
        lseed: u64,
        continent: &Continent,
        levels: &dyn Fn(&str) -> Option<[u32; 2]>,
        enemies: &dyn Fn(&str, &str) -> bool,
        cell_pockets: &[&ResolvedHabitatPocket],
        out: &mut Vec<PlannedCamp>,
        by_recipe: &mut BTreeMap<String, Vec<P2>>,
    ) {
        let region = &continent.map.regions[ri];
        let scores: Vec<f32> = homes.iter().map(|h| h.score).collect();
        let camp_m = habitat.avoids.get("camp").copied().unwrap_or(0.0);
        let mut placed = 0usize;
        for i in sample_order(&scores, lseed) {
            if placed >= want {
                break;
            }
            let p = homes[i].at;
            if self.fixed.within_any(p, rules::GROUP_GAP_M)
                || self.fixed.within_site(p, camp_m)
                || out.iter().any(|c| dist(c.at, p) < rules::GROUP_GAP_M)
                || by_recipe
                    .get(&recipe.id)
                    .is_some_and(|same| same.iter().any(|&q| dist(q, p) < habitat.territory_m))
            {
                continue;
            }
            if let Some(f) = &recipe.faction {
                let near_enemy = self.fixed.within_enemy(p, f, enemies, rules::FACTION_GAP_M)
                    || out.iter().any(|c| {
                        c.faction
                            .as_deref()
                            .is_some_and(|g| enemies(f, g) || enemies(g, f))
                            && dist(c.at, p) < rules::FACTION_GAP_M
                    });
                if near_enemy {
                    continue;
                }
            }
            let h = hash3(lseed, i as i64, out.len() as i64);
            let lvl = band_level(self.field.at(continent, p), region);
            let resident = recipe.resident_at(habitat, &homes[i], h);
            let Some(mut camp) = make(
                continent,
                resident.as_ref().unwrap_or(recipe),
                region,
                ri,
                out.len(),
                p,
                lvl,
                h,
                levels,
                None,
                None,
            ) else {
                continue;
            };
            camp.pocket = homes[i].pocket.map(|pi| cell_pockets[pi].id.clone());
            camp.active = habitat.active.clone();
            by_recipe.entry(recipe.id.clone()).or_default().push(camp.at);
            out.push(camp);
            placed += 1;
        }
    }
}

fn cell_line_seed(seed: u64, cx: i32, cz: i32, ri: usize, li: usize) -> u64 {
    let cell_mix = (cx as i64).wrapping_mul(73_856_093) ^ (cz as i64).wrapping_mul(19_349_663);
    hash3(seed, cell_mix, (ri as i64) * 1024 + (li as i64) + 0xCE11)
}

fn roll_count(expected: f32, rng: &mut Rng) -> usize {
    if expected <= 0.0 {
        return 0;
    }
    let whole = expected.floor() as usize;
    let frac = expected - whole as f32;
    whole + usize::from(rng.f32() < frac)
}

fn collect_cell_pockets(continent: &Continent, min: P2, max: P2) -> Vec<&ResolvedHabitatPocket> {
    let Some(plan) = continent.habitat_pockets.as_deref() else {
        return Vec::new();
    };
    plan.in_tile(min, max)
        .into_iter()
        .map(|idx| &plan.pockets[idx])
        .collect()
}

fn collect_water_pockets(continent: &Continent, min: P2, max: P2) -> Vec<P2> {
    let Some(plan) = continent.habitat_pockets.as_deref() else {
        return Vec::new();
    };
    plan.in_tile(min, max)
        .into_iter()
        .map(|idx| &plan.pockets[idx])
        .filter(|pk| matches!(pk.kind.as_str(), "pond" | "spring" | "waterhole"))
        .map(|pk| pk.at)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::{CampRecipe, Levels, LifeLine, MobRecipe};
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
    fn eval_overland_cell_is_deterministic_respects_clearances_and_is_not_a_grid() {
        let (continent, guide) = tiny_world();
        let levels = |id: &str| (id == "wolf").then_some([1, 20]);
        let enemies = |_: &str, _: &str| false;

        // Town cell (0, 0) and ocean cell (40, 40) produce zero overland camps.
        assert!(guide.eval_cell(0, 0, &continent, &OpenMeadow, &levels, &enemies).is_empty());
        assert!(guide.eval_cell(40, 40, &continent, &OpenMeadow, &levels, &enemies).is_empty());

        // Determinism and clearances across a 10x10 open-land block.
        let mut pts = Vec::new();
        for cx in 3..13 {
            for cz in 3..13 {
                let a = guide.eval_cell(cx, cz, &continent, &OpenMeadow, &levels, &enemies);
                let b = guide.eval_cell(cx, cz, &continent, &OpenMeadow, &levels, &enemies);
                assert_eq!(a, b, "cell ({cx}, {cz}) must be 100% deterministic");
                for (slot, camp) in a.iter().enumerate() {
                    assert_eq!(camp.id, format!("cell_{cx}_{cz}_{slot}"));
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
        assert!(pts.len() >= 15, "expected realistic open-land density, got {}", pts.len());
        let spread = spacing_spread(&pts);
        assert!(
            spread > 0.25,
            "overland points must be organic, not a uniform grid (spread={spread:.3})"
        );
    }
}
