//! The world's life (W4): camps the plan puts over the alpha regions.
//!
//! `solvane_areas::life` reads the regions' spawn tables and the camp
//! recipes (`data/world/<map>/regions/`, `data/areas/camps/`), lays a level
//! field over the map and plans the camps on the land; this file turns that
//! plan into the game's [`Camp`]s, checked like the hand-placed ones, with
//! the land's habitat (meadow, wood's edge, wood) from the critters' ground.
//! The host lets them sleep while no player is near (`host_sleep.rs`).

use crate::ambient::CritterLand;
use crate::encounters::{check_camp, Camp, CampMob, CampSite, CreatureLooks, Hanging, Patrol};
use engine::prelude::{CritterGround, Habitat};
use solvane_areas::continent::Continent;
use solvane_areas::life::{
    along, held_camps, plan_camps, CampStage, Clash, HeldPlace, LevelField, LifeData, LifeLand, PlannedCamp,
};
use solvane_areas::life::traps::{Hidden, HiddenIs};
use solvane_areas::places::{CampPad, KeepOut, PlacedPocket, PocketKinds};
use solvane_areas::pockets::PocketsFile;
use solvane_base::flat;
use solvane_rules::Rules;
use std::collections::BTreeSet;
use std::path::Path;

/// The seed of the world's camps (the same world for everyone).
pub const SEED: u64 = 0x1F_E5EE_D004;

impl LifeLand for CritterLand {
    fn habitat(&self, x: f32, z: f32) -> Option<&'static str> {
        // No wild home at a Sylvaris well: its guards speak for the level above.
        if crate::sylvaris::near_a_well_foot(&self.continent, x, z) {
            return None;
        }
        match CritterGround::habitat(self, x, z) {
            Habitat::Meadow => Some("meadow"),
            Habitat::WoodEdge => Some("wood_edge"),
            Habitat::Wood => Some("wood"),
            _ => None,
        }
    }
}

/// The world's life as planned: the game's camps, the habitat pockets they
/// live in, the pocket kind rules, and the level field they were planned on.
pub struct WorldLife {
    pub camps: Vec<Camp>,
    pub pockets: Vec<PlacedPocket>,
    /// Where patrols of enemy factions pass each other.
    pub clashes: Vec<Clash>,
    /// The places that change hands.
    pub held: Vec<HeldPlace>,
    pub kinds: PocketKinds,
    pub field: LevelField,
    /// Pits, snares and ambushes, each with the id of its people's camp.
    pub hidden: Vec<Hidden>,
    /// What of it found no spot, and why (for whoever writes a region).
    pub hidden_short: Vec<String>,
    /// Kinds of places that should change hands and found no room, and why.
    pub held_short: Vec<String>,
}

/// What habitat pockets keep clear of: the story pockets
/// (`data/world/<map>/pockets.json`) and 30 m round each.
pub fn story_keep_outs(data: &Path, map_id: &str) -> Result<Vec<KeepOut>, String> {
    let path = data.join("world").join(map_id).join("pockets.json");
    let file: PocketsFile = solvane_base::files::read_json(&path)?;
    Ok(file
        .pockets
        .iter()
        .map(|p| KeepOut {
            id: p.id.clone(),
            at: p.at,
            radius_m: p.radius_m * p.aspect.max(1.0) + 30.0,
        })
        .collect())
}

/// Circular terrain pads for camps that sit on flattened ground (`bivouac` and
/// `waycamp`).
pub fn camp_pads(camps: &[Camp]) -> Vec<CampPad> {
    camps
        .iter()
        .filter_map(|c| match c.site.as_ref()? {
            CampSite::Bivouac { .. } => Some(CampPad {
                at: c.at,
                radius_m: 13.5,
            }),
            CampSite::Waycamp { .. } => Some(CampPad {
                at: c.at,
                radius_m: 9.5,
            }),
            // A caravan stands on its map place's own pad.
            CampSite::BanditHide { .. }
            | CampSite::WatchPost { .. }
            | CampSite::Caravan { .. }
            | CampSite::WatchCamp { .. }
            | CampSite::SunkenVillage { .. } => None,
        })
        .collect()
}

/// Yaw (deg, 0 = +Z, 90 = +X) facing the nearest road vertex within 350 m, or
/// a deterministic seeded angle if no road is near.
fn yaw_toward_road(continent: &Continent, at: [f32; 2], seed: u32) -> f32 {
    let mut best_d2 = 350.0f32 * 350.0;
    let mut best = None;
    for road in &continent.roads {
        for p in &road.line {
            let dx = p[0] - at[0];
            let dz = p[1] - at[1];
            let d2 = dx * dx + dz * dz;
            if d2 < best_d2 && d2 > 1.0 {
                best_d2 = d2;
                best = Some((dx, dz));
            }
        }
    }
    match best {
        Some((dx, dz)) => flat::yaw_of([dx, dz]).rem_euclid(360.0),
        None => ((seed % 360) as f32).rem_euclid(360.0),
    }
}

/// Yaw (deg) of a watch-camp: its mouth (local +X) faces away from the
/// widest gap between the roads that leave its place within 60 m, so its
/// ring (local -X) stands in that gap. A seeded angle where no road is near.
fn yaw_off_roads(continent: &Continent, at: [f32; 2], seed: u32) -> f32 {
    let mut bearings = Vec::new();
    for road in &continent.roads {
        for w in road.line.windows(2) {
            let (a, b) = (w[0], w[1]);
            let len = flat::dist(b, a);
            let steps = (len / 4.0).ceil().max(1.0) as usize;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let (dx, dz) = (
                    a[0] + (b[0] - a[0]) * t - at[0],
                    a[1] + (b[1] - a[1]) * t - at[1],
                );
                let d = dx.hypot(dz);
                if (20.0..60.0).contains(&d) {
                    bearings.push(flat::yaw_of([dx, dz]).rem_euclid(360.0));
                }
            }
        }
    }
    watch_yaw(&mut bearings, (seed % 360) as f32)
}

fn keep_dungeon_approaches_clear(continent: &Continent, keep: &mut Vec<KeepOut>) {
    // Keep habitat reshaping, pools and dressings clear of cuts and roofs.
    for w in &continent.dungeons {
        // The settlement footprint already excludes wild camps at a hatch.
        // Its buried rooms need no extra keep-out on the surface.
        if !w.is_walk_in() || !w.town_entries().is_empty() {
            continue;
        }
        // The land above a deep network remains usable. Only its
        // surveyed openings and their approaches reach the surface.
        if !w.file().entrances.is_empty() {
            keep.extend(w.mouths().map(|m| KeepOut {
                id: m.id.to_owned(),
                at: [m.at[0], m.at[2]],
                radius_m: 86.,
            }));
            continue;
        }
        let (lo, hi) = w.bounds();
        let [x, _, z] = w.file().site.yard.at;
        let size = (hi[0] - x)
            .abs()
            .max((lo[0] - x).abs())
            .hypot((hi[2] - z).abs().max((lo[2] - z).abs()));
        keep.push(KeepOut {
            id: w.id().to_owned(),
            at: [x, z],
            radius_m: size.max(76.) + 10.,
        });
    }
}

/// Put the watch on the open side of a junction (local -X).
pub(crate) fn watch_yaw(bearings: &mut [f32], fallback: f32) -> f32 {
    widest_gap(bearings).map_or(fallback, |gap| (gap + 90.).rem_euclid(360.))
}

/// The middle of the widest gap between bearings (deg), if there are any.
pub(crate) fn widest_gap(bearings: &mut [f32]) -> Option<f32> {
    bearings.sort_by(f32::total_cmp);
    let n = bearings.len();
    (0..n)
        .map(|i| {
            let (a, b) = (bearings[i], bearings[(i + 1) % n]);
            let gap = if i + 1 == n { b + 360.0 - a } else { b - a };
            (gap, a + gap * 0.5)
        })
        .max_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, mid)| mid.rem_euclid(360.0))
}

/// The planned camps of the land's map, as the game's camps, the habitat
/// pockets, and the level field they were planned on (both fixed special
/// places and all open-land packs/patrols; used by offline surveys & tests).
pub fn camps(
    data: &Path,
    land: &CritterLand,
    rules: &Rules,
    looks: &CreatureLooks,
) -> Result<WorldLife, String> {
    camps_scoped(data, land, rules, looks, true).map(|(world, _)| world)
}

/// Fixed special places only (story pockets, `at_places`, starter rings,
/// reserved named-rare hosts, terrain-coupled camp sites, and clashing road
/// patrols), plus the loaded [`LifeData`] so live play can stream stateless
/// overland packs/patrols on-demand via `OverlandGuidelines`.
pub fn fixed_camps(
    data: &Path,
    land: &CritterLand,
    rules: &Rules,
    looks: &CreatureLooks,
) -> Result<(WorldLife, LifeData), String> {
    camps_scoped(data, land, rules, looks, false)
}

fn camps_scoped(
    data: &Path,
    land: &CritterLand,
    rules: &Rules,
    looks: &CreatureLooks,
    include_overland: bool,
) -> Result<(WorldLife, LifeData), String> {
    let continent = &land.continent;
    let mut life = LifeData::load(data, &continent.map).map_err(|e| e.to_string())?;
    let map_id = continent.map.id.to_lowercase();
    let rares = load_rares(data, &map_id)?;
    for rare in &rares {
        if !rare.existing_host || !include_overland {
            life.reserve_rare_home(&rare.region, &rare.recipe);
        }
    }
    great_ones_live_there(&life, rules, looks)?;
    check_prey(&life, rules)?;
    check_trails(&life, &rares, rules)?;
    check_lanterns(&life, rules)?;
    let field = LevelField::new(&continent.map, &life);
    let levels = |id: &str| rules.creature(id).ok().map(|c| c.levels);
    let mut keep = story_keep_outs(data, &map_id)?;
    keep_dungeon_approaches_clear(continent, &mut keep);
    // At war when either lists the other among its enemies.
    let enemies = |a: &str, b: &str| {
        rules
            .faction(a)
            .is_ok_and(|f| f.enemies.iter().any(|e| e == b))
    };
    let plan = if include_overland {
        plan_camps(continent, &life, &field, land, &levels, &enemies, &keep, SEED)
    } else {
        solvane_areas::life::plan_fixed_camps(
            continent, &life, &field, land, &levels, &enemies, &keep, SEED,
        )
    }
    .map_err(|e| e.to_string())?;
    for c in &plan.camps {
        if let Some(f) = &c.faction {
            if rules.faction(f).is_err() {
                return Err(format!(
                    "planned camp {} ({}): no faction {f}",
                    c.id, c.recipe
                ));
            }
        }
    }
    // Check where the camp actually landed, including authored offsets.
    let mut planned = plan.camps;
    for c in &mut planned {
        let region = &continent.map.regions[continent.region_index(c.at[0], c.at[1])].id;
        for m in &mut c.mobs {
            // A start town's roamer: a boss at its own level.
            if let Ok(b) = rules.boss(&m.creature) {
                if c.window.is_none() {
                    return Err(format!(
                        "planned camp {} ({}): boss {} outside a ring's roamers",
                        c.id, c.recipe, m.creature
                    ));
                }
                m.level = b.level;
                continue;
            }
            let def = rules.creature(&m.creature).map_err(|e| e.to_string())?;
            if !def.r#where.contains(region) {
                return Err(format!(
                    "planned camp {} ({}): {} does not live in {} (bestiary `where`)",
                    c.id, c.recipe, m.creature, region
                ));
            }
        }
    }
    let in_turn = held_camps(&plan.held);
    let kinds: Vec<(String, String)> = planned
        .iter()
        .map(|c| {
            // Whoever is only there in turn can be nobody's constant home.
            let recipe = if in_turn.contains(c.id.as_str()) { "" } else { &c.recipe };
            (c.region.clone(), recipe.to_owned())
        })
        .collect();
    let mut camps: Vec<Camp> = planned
        .into_iter()
        .map(|p| {
            let yaw = if p.stage == CampStage::WatchCamp {
                yaw_off_roads(continent, p.at, p.seed)
            } else {
                yaw_toward_road(continent, p.at, p.seed)
            };
            let is_perch = life
                .habitats
                .get(&p.recipe)
                .is_some_and(|h| h.way == "perch");
            let waits = p.mobs.iter().any(|m| m.silk.is_some() || m.statue.is_some());
            let (seed, walks) = (p.seed, p.patrol.is_none() && !is_perch && !waits);
            let faction = p.faction.clone();
            let own = field.rounds(continent, p.level, p.at, faction.as_deref());
            let prey = eaten_by(&life, &p.recipe);
            let mut camp = camp_of_oriented(p, yaw);
            camp.prey = prey;
            if is_perch {
                assign_perches(continent, &plan.pockets, &life.kinds, &mut camp);
            }
            if walks {
                camp.roam = roam_ring(continent, camp.at, seed, &rules.veterans.roam, &own);
            }
            camp
        })
        .collect();
    lie_in_wait(&mut camps, &plan.hidden, rules);
    add_rares(&mut camps, &kinds, &rares, rules)?;
    crate::sylvaris::populate(continent, &mut camps);
    crate::towns::palace::populate(continent, &mut camps);
    // Whole-world surveys validate eagerly. Play validates the same sources
    // individually on the population worker, including city guards.
    if include_overland {
        for c in &camps {
            check_camp(c, rules, looks).map_err(|e| format!("planned {e}"))?;
        }
    }
    let world_life = WorldLife {
        camps,
        pockets: plan.pockets,
        clashes: plan.clashes,
        hidden: plan.hidden,
        hidden_short: plan.hidden_short,
        held_short: plan.held_short,
        held: plan.held,
        kinds: life.kinds.clone(),
        field,
    };
    Ok((world_life, life))
}

/// What a group of `recipe` eats, by its habitat.
fn eaten_by(life: &LifeData, recipe: &str) -> Vec<String> {
    life.habitats.get(recipe).map_or_else(Vec::new, |h| h.prey.clone())
}

/// Whatever a habitat names as `prey` is a creature, and none that hunts there itself.
fn check_prey(life: &LifeData, rules: &Rules) -> Result<(), String> {
    for (id, h) in &life.habitats {
        for eaten in &h.prey {
            rules.creature(eaten).map_err(|e| format!("habitat {id}: prey {eaten}: {e}"))?;
            if life.recipes.get(id).is_some_and(|r| r.mobs.iter().any(|m| &m.creature == eaten)) {
                return Err(format!("habitat {id}: {eaten} eats its own kind (prey)"));
            }
        }
    }
    Ok(())
}

/// Whoever carries its group's lantern has hips to hang it on: people, and the dead they become.
fn check_lanterns(life: &LifeData, rules: &Rules) -> Result<(), String> {
    for r in life.recipes.values().filter(|r| r.lantern) {
        let first = r.mobs.first().ok_or_else(|| format!("camp {}: a lantern and nobody to carry it", r.id))?;
        let def = rules.creature(&first.creature).map_err(|e| format!("camp {}: {e}", r.id))?;
        if !def.family.starts_with("humanoid") && def.family != "skeleton" {
            return Err(format!("camp {}: {} is no humanoid and has no belt for a lantern", r.id, first.creature));
        }
    }
    Ok(())
}

/// Whoever made a trail lives where it lies, and so does the named beast at its end.
fn check_trails(life: &LifeData, rares: &[Rare], rules: &Rules) -> Result<(), String> {
    use solvane_areas::life::trails::Lead;
    for (region, t) in life.all_trails() {
        let lives = |id: &str| match (rules.creature(id), rules.boss(id)) {
            (Ok(c), _) => c.r#where.iter().any(|w| w == region),
            (_, Ok(b)) => b.zone.as_deref() == Some(region),
            _ => false,
        };
        if t.maker != "people" && !lives(&t.maker) {
            return Err(format!("region {region}: trail {}: its maker {} does not live there (data/bestiary.json)", t.id, t.maker));
        }
        if let Lead::Named(beast) = &t.leads {
            if rares.iter().any(|r| r.named == *beast) {
                return Err(format!("region {region}: trail {}: {beast} is one of rares.json too, and would be there twice: take it out there", t.id));
            }
            if !rules.boss(beast).is_ok_and(|b| b.zone.as_deref() == Some(region)) {
                return Err(format!("region {region}: trail {}: no named beast {beast} of this region (data/bestiary.json bosses)", t.id));
            }
        }
    }
    Ok(())
}

/// Converts a single on-demand overland [`PlannedCamp`] into a runtime sleepy
/// [`Camp`], using the continent's already-compiled habitat & story pockets for
/// perches and building its veteran roam ring.
pub fn camp_from_planned(
    p: PlannedCamp,
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    rules: &Rules,
) -> Result<Camp, String> {
    let yaw = yaw_toward_road(continent, p.at, p.seed);
    let is_perch = life
        .habitats
        .get(&p.recipe)
        .is_some_and(|h| h.way == "perch");
    // A veteran ring sampled outdoors could take cave residents through rock.
    let sheltered = matches!(p.pocket.as_deref(), Some("cave" | "tunnel"));
    let waits = p.mobs.iter().any(|m| m.silk.is_some() || m.statue.is_some());
    let (seed, walks) = (p.seed, p.patrol.is_none() && !is_perch && !sheltered && !waits);
    let faction = p.faction.clone();
    let own = field.rounds(continent, p.level, p.at, faction.as_deref());
    let prey = eaten_by(life, &p.recipe);
    let mut camp = camp_of_oriented(p, yaw);
    camp.prey = prey;
    if is_perch {
        assign_perches_compiled(continent, &mut camp);
        settle_camp_perches(continent, &mut camp)?;
    }
    if walks {
        camp.roam = roam_ring(continent, camp.at, seed, &rules.veterans.roam, &own);
    }
    camp.sleeps = true;
    Ok(camp)
}

/// Puts a perch camp's perches on the top of the rocks really laid there
/// (`continent` with its habitat pockets attached), and its mobs on them.
/// Planned perches only guess how tall the stones stand.
pub fn settle_camp_perches(continent: &Continent, camp: &mut Camp) -> Result<(), String> {
    if camp.perches.is_empty() {
        return Ok(());
    }
    crate::habitat_pockets::settle_perches(continent, &mut camp.perches)
        .map_err(|e| format!("camp {}: perches: {e}", camp.id))?;
    perch_mobs(camp);
    Ok(())
}

/// Mob `i` of a perch camp takes perch `i` (round again when there are fewer).
fn perch_mobs(camp: &mut Camp) {
    let at = camp.at;
    for (i, m) in camp.mobs.iter_mut().enumerate() {
        let p = camp.perches[i % camp.perches.len()];
        m.at = [p.at[0] - at[0], p.at[2] - at[1]];
        m.yaw_deg = p.yaw_deg;
        m.perch_y = Some(p.at[1]);
    }
}

fn assign_perches_compiled(continent: &Continent, camp: &mut Camp) {
    let height = |x: f32, z: f32| continent.height(x, z);
    let mut perches = Vec::new();
    if let Some(sp) = &continent.pockets {
        perches.extend(sp.perches_near(camp.at, 32.0, &height));
    }
    if let Some(hp) = &continent.habitat_pockets {
        perches.extend(hp.perches_near(camp.at, 36.0, &height));
    }
    if perches.is_empty() {
        return;
    }
    camp.perches = perches;
    perch_mobs(camp);
}

/// The ring a veteran of the camp at `at` roams (`veterans.json` roam):
/// points round it, in order, on dry land not far above or below the camp,
/// with dry land on the way out to each. It keeps to its `own` ground all the
/// way round ([`LevelField::rounds`]). Too few: none.
pub fn roam_ring(
    continent: &Continent,
    at: [f32; 2],
    seed: u32,
    r: &solvane_rules::veterans::Roam,
    own: &dyn Fn([f32; 2]) -> bool,
) -> Vec<[f32; 3]> {
    let ground = continent.height(at[0], at[1]);
    let dry = |x: f32, z: f32| continent.water_level(x, z).is_none();
    let unit = |k: u64| engine::rng::unit_of_u64(engine::rng::mix64(((seed as u64) << 16) ^ k));
    let start = unit(0) * std::f32::consts::TAU;
    let step = std::f32::consts::TAU / r.points as f32;
    let mut ring = Vec::new();
    for k in 0..r.points {
        let a = start + step * (k as f32 + (unit(2 * k as u64 + 1) - 0.5) * 0.5);
        let d = r.radius_m[0] + (r.radius_m[1] - r.radius_m[0]) * unit(2 * k as u64 + 2);
        let (x, z) = (at[0] + d * a.sin(), at[1] + d * a.cos());
        let way_dry = (1..=4).all(|i| {
            let t = i as f32 / 4.0;
            dry(at[0] + (x - at[0]) * t, at[1] + (z - at[1]) * t)
        });
        let off_the_circle =
            !continent.embassy_clearance(x, z, solvane_areas::life::rules::EMBASSY_M);
        let on_own_ground = along(at, [x, z]).all(own);
        if way_dry && off_the_circle && on_own_ground && (continent.height(x, z) - ground).abs() <= r.max_rise_m {
            ring.push([x, 0.0, z]);
        }
    }
    let next = |k: usize| ring[(k + 1) % ring.len()];
    let round_is_own = (ring.iter().enumerate())
        .all(|(k, p): (usize, &[f32; 3])| along([p[0], p[2]], [next(k)[0], next(k)[2]]).all(own));
    if ring.len() < r.min_points || !round_is_own {
        ring.clear();
    }
    ring
}

/// Resolve canonical elevated [`PerchPoint`]s near a `way == "perch"` camp from
/// matching habitat (`tor`, `outcrop`, `boulder_field`) or story (`updraft_monoliths`)
/// pockets and anchor its mobs onto those perches.
fn assign_perches(
    continent: &Continent,
    pockets: &[PlacedPocket],
    kinds: &PocketKinds,
    camp: &mut Camp,
) {
    let height = |x: f32, z: f32| continent.height(x, z);
    let mut perches = Vec::new();
    // 1. Check nearby story pockets (e.g. `updraft_monoliths` sheared columns).
    if let Some(sp) = &continent.pockets {
        perches.extend(sp.perches_near(camp.at, 32.0, &height));
    }
    // 2. Check nearby habitat pockets (`tor`, `outcrop`, `boulder_field`).
    let near: Vec<PlacedPocket> = pockets
        .iter()
        .filter(|pk| {
            matches!(pk.kind.as_str(), "tor" | "outcrop" | "boulder_field")
                && flat::dist(pk.at, camp.at) <= pk.radius_m + 18.0
        })
        .cloned()
        .collect();
    if !near.is_empty() {
        let mini = solvane_areas::places::HabitatPocketPlan::compile(continent, &near, kinds, &[]);
        let shaped_h = |x: f32, z: f32| mini.shape_height(x, z, continent.height(x, z));
        perches.extend(mini.perches_near(camp.at, 36.0, &shaped_h));
    }
    if perches.is_empty() {
        return;
    }
    camp.perches = perches;
    perch_mobs(camp);
}

/// A named rare of the world's plan (`data/world/<map>/rares.json`).
#[derive(serde::Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Rare {
    /// Its bestiary `bosses` id.
    pub named: String,
    pub region: String,
    /// The camp recipe it joins.
    pub recipe: String,
    /// The creature of that camp it stands in for (its placeholder).
    pub stands_in_for: String,
    /// Use a normal placement so adding a rare to an established habitat
    /// does not reorder saved camp IDs. `add_rares` still requires a host.
    #[serde(default)]
    pub existing_host: bool,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RaresFile {
    #[allow(dead_code)]
    note: String,
    rares: Vec<Rare>,
}

/// Whoever may cross a region (`great` in its file) is of the bestiary, of that region, and has a body
/// that fights: wild game has none (`data/wildlife.json` draws it), and would only be missed when its day comes.
fn great_ones_live_there(life: &LifeData, rules: &Rules, looks: &CreatureLooks) -> Result<(), String> {
    for (region, great) in life.regions.iter().filter_map(|(id, r)| Some((id, r.great.as_ref()?))) {
        for (sight, who) in great.may.iter().flat_map(|s| s.who.iter().map(move |w| (s, w))) {
            let there = match rules.boss(who) {
                Ok(b) => b.zone.as_ref() == Some(region),
                Err(_) => rules.creature(who).map_err(|e| format!("great {}: {e}", sight.id))?.r#where.contains(region),
            };
            if !there {
                return Err(format!("region {region}: great {}: the bestiary does not put {who} there", sight.id));
            }
            looks.models_of(who).map_err(|e| format!("region {region}: great {}: {e}", sight.id))?;
        }
    }
    Ok(())
}

/// The named rares of map `map_id`.
pub fn load_rares(data: &Path, map_id: &str) -> Result<Vec<Rare>, String> {
    let path = data.join("world").join(map_id).join("rares.json");
    let file: RaresFile = solvane_base::files::read_json(&path)?;
    let mut seen = std::collections::HashSet::new();
    match file.rares.iter().find(|r| !seen.insert(r.named.as_str())) {
        // Two agents' merges left one there twice more than once: the older line names a recipe that is gone.
        Some(twice) => Err(format!("rares.json lists {} twice: keep the line whose recipe still lives there", twice.named)),
        None => Ok(file.rares),
    }
}

/// Puts each named rare in a planned camp of its recipe and region
/// (`kinds[i]` is camp i's region and recipe): beside the mob it stands in
/// for, in the camp whose placeholder is nearest two levels below it.
pub fn add_rares(
    camps: &mut [Camp],
    kinds: &[(String, String)],
    rares: &[Rare],
    rules: &Rules,
) -> Result<(), String> {
    for r in rares {
        let boss = rules
            .boss(&r.named)
            .map_err(|e| format!("rares.json {}: {e}", r.named))?;
        if boss.zone.as_deref() != Some(r.region.as_str()) {
            return Err(format!(
                "rares.json {}: the bestiary puts it in {:?}, not {}",
                r.named, boss.zone, r.region
            ));
        }
        let want = boss.level as i32 - 2;
        let best = camps
            .iter()
            .enumerate()
            .filter(|(i, c)| {
                kinds[*i] == (r.region.clone(), r.recipe.clone()) && c.named.is_empty()
            })
            .filter_map(|(i, c)| {
                let slot = c.mobs.iter().position(|m| m.creature == r.stands_in_for)?;
                Some((i, slot, (c.mobs[slot].level as i32 - want).abs()))
            })
            .min_by_key(|&(i, _, d)| (d, i));
        let Some((i, slot, _)) = best else {
            return Err(format!(
                "rares.json {}: no planned {} camp in {} with a {}",
                r.named, r.recipe, r.region, r.stands_in_for
            ));
        };
        let c = &mut camps[i];
        let p = c.mobs[slot].clone();
        c.mobs.push(CampMob {
            creature: r.named.clone(),
            level: boss.level,
            ..p
        });
        c.named.push([c.mobs.len() - 1, slot]);
    }
    Ok(())
}

/// Convenience loader for calibration tools: loads `Rules` and `CreatureLooks`
/// (including registered humanoid faction looks) from `data` and plans
/// Veridia's habitat pockets and camps, the fixed ones as the game has them.
pub fn plan_for_continent(
    data: &Path,
    area: std::sync::Arc<solvane_areas::Area>,
    continent: std::sync::Arc<Continent>,
) -> Result<WorldLife, String> {
    let rules = Rules::load(data.to_path_buf()).map_err(|e| e.to_string())?;
    let mut looks =
        CreatureLooks::load(&data.join("looks/creatures.json")).map_err(|e| e.to_string())?;
    let humanoids = crate::humanoids::HumanoidSpec::load(data)?;
    humanoids.register(&mut looks);
    let land = CritterLand { area, continent };
    Ok(fixed_camps(data, &land, &rules, &looks)?.0)
}

/// The one people a group belongs to, for keeping it away from that people's
/// enemies. A skirmish, two bands that feud, belongs to neither: as one of
/// them it could stand nowhere near the other's camps.
pub fn one_allegiance(factions: impl Iterator<Item = Option<String>>) -> Option<String> {
    let mut own = factions.flatten();
    let first = own.next()?;
    own.all(|f| f == first).then_some(first)
}

/// The people of an ambush crouch behind their cover until somebody comes near.
fn lie_in_wait(camps: &mut [Camp], hidden: &[Hidden], rules: &Rules) {
    let ambushes: BTreeSet<&str> = hidden.iter().filter(|h| matches!(h.is, HiddenIs::Ambush(_))).map(|h| h.camp.as_str()).collect();
    for camp in camps.iter_mut().filter(|c| ambushes.contains(c.id.as_str())) {
        camp.roam.clear();
        for m in &mut camp.mobs {
            m.lies = Some(rules.ai.traps.springs_m);
        }
    }
}

fn camp_of_oriented(p: PlannedCamp, yaw_deg: f32) -> Camp {
    let guards_from = p.beat.as_ref().map(|b| b.from);
    let site = p.site.map(|kit| match p.stage {
        CampStage::Bivouac => CampSite::Bivouac {
            seed: p.seed,
            shelters: kit.shelters,
            totem: kit.totem,
            stones: kit.stones,
            mark: kit.mark,
        },
        CampStage::BanditHide => CampSite::BanditHide {
            seed: p.seed,
            shelters: kit.shelters.clamp(1, 4),
            yaw_deg,
            faction: p.faction.clone(),
        },
        CampStage::Waycamp => CampSite::Waycamp {
            seed: p.seed,
            shelters: kit.shelters.clamp(1, 4),
            yaw_deg,
            faction: p.faction.clone(),
        },
        CampStage::WatchPost => CampSite::WatchPost {
            seed: p.seed,
            yaw_deg,
            faction: p.faction.clone(),
            region: Some(p.region.clone()),
        },
        CampStage::Caravan => CampSite::Caravan {
            seed: p.seed,
            yaw_deg,
            faction: p.faction.clone(),
        },
        CampStage::WatchCamp => CampSite::WatchCamp {
            seed: p.seed,
            yaw_deg,
            faction: p.faction.clone(),
        },
        CampStage::SunkenVillage => CampSite::SunkenVillage {
            seed: p.seed,
            yaw_deg,
            faction: p.faction.clone(),
        },
    });
    // From the start of the round to its end, and back with empty hands (only x and z are asked).
    let haul = p.carries.zip(p.patrol.as_ref()).map(|(load, (route, _))| {
        let there = |q: Option<&[f32; 2]>| q.map_or([p.at[0], 0.0, p.at[1]], |q| [p.at[0] + q[0], 0.0, p.at[1] + q[1]]);
        let home = there(route.first());
        crate::encounters::crew::Haul { load, home, from: home, to: there(route.last()) }
    });
    Camp {
        id: p.id,
        name: p.name,
        at: p.at,
        site,
        y: None,
        sleeps: true,
        front: None,
        side: None,
        crew: None,
        haul,
        nest: None,
        captive: None,
        prey: Vec::new(),
        warns: None,
        active: p.active,
        named: Vec::new(),
        watch: None,
        beat: p.beat,
        lantern: p.lantern,
        starter: p.starter,
        window: p.window,
        crosses: false,
        flies: vec![],
        poses_as: None,
        perches: Vec::new(),
        roam: Vec::new(),
        patrol: p.patrol.map(|(route, pause_s)| Patrol {
            route,
            pause_s,
            floors: None,
        }),
        mobs: p
            .mobs
            .into_iter()
            .map(|m| CampMob {
                creature: m.creature,
                level: m.level,
                at: m.at,
                yaw_deg: m.yaw_deg,
                role: m.role.unwrap_or_else(|| "folk".into()),
                perch_y: None,
                hangs: m.silk.map(|s| Hanging::Silk { near: s.near_m, high: s.high_m }),
                statue: m.statue, lies: None,
                from: guards_from,
            })
            .collect(),
    }
}

#[cfg(test)]
mod allegiance_tests {
    #[test]
    fn a_group_of_two_peoples_belongs_to_neither() {
        let of = |f: &[&str]| {
            super::one_allegiance(f.iter().map(|f| (!f.is_empty()).then(|| f.to_string())))
        };
        assert_eq!(of(&["redjaw", "", "redjaw"]).as_deref(), Some("redjaw"));
        assert_eq!(of(&["militia", "red_briar", "red_briar"]), None);
        assert_eq!(of(&["", ""]), None);
    }
}

#[cfg(test)]
mod starter_ring_tests {
    

    /// Every town a people starts in (starts.json) has a ring of low-level
    /// life (starter_rings.json), and every ring is a start town's.
    #[test]
    fn every_start_town_has_a_starter_ring() {
        let dir = solvane_base::repo::data().join("world/veridia");
        let read = |f: &str| -> serde_json::Value {
            serde_json::from_str(&std::fs::read_to_string(dir.join(f)).unwrap()).unwrap()
        };
        let (starts, rings) = (read("starts.json"), read("starter_rings.json"));
        let mut starts: Vec<&str> = starts["peoples"]
            .as_object()
            .unwrap()
            .values()
            .map(|p| p["place"].as_str().unwrap())
            .collect();
        starts.sort();
        starts.dedup();
        let mut rings: Vec<&str> = rings["towns"]
            .as_object()
            .unwrap()
            .keys()
            .map(|k| k.as_str())
            .collect();
        rings.sort();
        assert_eq!(starts, rings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What stops the game at loading, said before a merge: who made a trail lives there, and the
    /// beast at its end stands nowhere else.
    #[test]
    fn whoever_left_a_trail_lives_there_and_only_once() {
        let data = solvane_base::repo::data();
        let map = solvane_areas::world::WorldMap::load(&data, "veridia").unwrap();
        let life = LifeData::load(&data, &map).unwrap();
        let rares = load_rares(&data, "veridia").unwrap();
        assert_eq!(check_trails(&life, &rares, solvane_rules::test_rules()), Ok(()));
    }

    #[test]
    fn only_a_humanoid_carries_a_lantern() {
        let with = |creature: &str| {
            let recipe = format!(r#"{{"id": "night_hunt", "name": "Night hunt", "lantern": true, "mobs": [{{"creature": "{creature}", "count": [1, 2]}}]}}"#);
            let mut life = LifeData::default();
            life.recipes.insert("night_hunt".into(), serde_json::from_str(&recipe).unwrap());
            check_lanterns(&life, solvane_rules::test_rules())
        };
        assert_eq!(with("glade_poacher"), Ok(()));
        assert!(with("grey_wolf").unwrap_err().contains("no belt"));
    }
}
