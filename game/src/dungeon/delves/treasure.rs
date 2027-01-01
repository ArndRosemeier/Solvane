//! Wilderness treasure is planned once on the land worker, independent of
//! the streaming order or population setting. A chest uses the same prepared
//! meshes, motion, reach, save and co-op latch as an underground fixture.
use engine::prelude::EngineResult;
use super::{chests::Made, DelveSetPlan, PreparedFixture, PreparedFixtureKind};
use crate::{
    camps::{self, CampPlan},
    encounters::Camp,
    host::Mechanism,
};
use engine::glam::Vec3;
use solvane_areas::{
    continent::Continent,
    dungeon::{ChestLook, DoorSpec},
    life::traps::Hidden,
    life::walk_ok,
    noise::{hash3, Rng},
    overland_cells::{passage_homes, sheltered_floor, OverlandGuidelines},
    places::ResolvedHabitatPocket,
    world::{dist, P2},
};
use solvane_rules::{inventory::Thing, Rules};
use std::{collections::BTreeMap, path::Path};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    #[serde(rename = "note")]
    _note: String,
    camp_chance: f32,
    passage_chance: f32,
    pocket_chances: BTreeMap<String, f32>,
    spacing_m: f32,
}

impl Settings {
    fn load(path: &Path) -> Result<Self, String> {
        let s: Self = solvane_base::files::read_json(path)?;
        if !s.spacing_m.is_finite()
            || s.spacing_m <= 0.
            || [s.camp_chance, s.passage_chance]
                .into_iter()
                .chain(s.pocket_chances.values().copied())
                .any(|p| !(0.0..=1.0).contains(&p))
        {
            return Err(format!(
                "invalid spacing or probability in {}",
                path.display()
            ));
        }
        Ok(s)
    }
}

/// What one sees of a cache, and so what opens when it is emptied.
#[derive(Clone, Copy, PartialEq, Eq, Debug, engine_shelf::Keep)]
pub enum CacheLook {
    /// One of the boxes, pots and sacks dungeons keep things in, too.
    Kept(ChestLook),
    /// The smugglers' big copper chest in Contraband Cove.
    PayChest,
    /// The place it stands in draws it and gives it its body.
    Drawn,
}

#[derive(engine_shelf::Keep)]
pub struct Cache {
    pub id: String,
    pub at: [f32; 3],
    pub yaw_deg: f32,
    pub look: CacheLook,
    pub reward: Thing,
}

/// A cache somebody set down in one place, not one the survey found.
pub(crate) struct Fixed<'a> {
    pub id: &'a str,
    pub at: [f32; 3],
    pub yaw_deg: f32,
    pub level: u32,
    pub look: CacheLook,
    /// Keeps its roll apart from other caches'. A saved world expects what it
    /// rolled before: never change one.
    pub salt: u64,
}

impl Fixed<'_> {
    /// What lies in it follows the land's seed, like every other cache.
    pub(crate) fn fill(self, c: &Continent, rules: &Rules) -> Result<Cache, String> {
        let [x, _, z] = self.at;
        let region = &c.map.regions[c.region_index(x, z)];
        let source = solvane_rules::LootSource::Treasure {
            level: self.level,
            region: c.map.region_continent(region),
            great: false,
        };
        let seed = hash3(c.map.seed ^ self.salt, x as i64, z as i64);
        let item = rules.loot(&source, seed).and_then(|d| d.one()).map_err(|e| format!("{}: {e}", self.id))?;
        Ok(Cache {
            id: self.id.into(),
            at: self.at,
            yaw_deg: self.yaw_deg,
            look: self.look,
            reward: Thing::Gear(Box::new(item)),
        })
    }
}

impl Cache {
    pub(super) fn mechanism(&self) -> Mechanism {
        Mechanism::chest(&self.id, self.at, self.reward.clone())
    }
}

#[derive(Clone, Copy)]
enum Anchor<'a> {
    Camp(&'a CampPlan, u32),
    Passage,
    Pocket(&'a ResolvedHabitatPocket),
}

/// Use the clear parts of the existing habitat recipes. Keep the standing
/// spot on the open side of a wall or cairn instead of inside the landmark.
fn pocket_room(pk: &ResolvedHabitatPocket, at: P2) -> bool {
    if pk.den_anchor().is_some_and(|(den, _)| dist(at, den) < 3.) {
        return false;
    }
    let (x, z) = pk.to_local(at[0], at[1]);
    match pk.kind.as_str() {
        "barrow" => z > pk.radius_m * 0.70 && x.abs() < z * 0.40, // gap in stone circle
        "wall_stub" => z > 4., // open side of fold and fallen column
        "fallen_giant" => x.abs() > 5. && z.abs() < pk.fallen_trunk_half(), // flanks
        "cairn" => z < -2.,    // behind marker stake and bones
        "glade" => dist(pk.at, at) < pk.radius_m * 0.20, // within ring of stumps
        _ => false,
    }
}

struct Candidate<'a> {
    kind: &'a str,
    anchor: Anchor<'a>,
    center: P2,
    seed: u64,
    reach: f32,
}

impl Candidate<'_> {
    fn place(&self, c: &Continent) -> Option<([f32; 3], f32)> {
        let mut rng = Rng::new(self.seed);
        let turn = rng.f32() * std::f32::consts::TAU;
        let spots = match self.anchor {
            Anchor::Camp(plan, _) => camps::spots(plan),
            _ => Vec::new(),
        };
        // Choose a clear edge of the feature, leaving the middle of
        // a passage free. The chest front faces its approach.
        for n in 0..12 {
            let heading = turn + n as f32 * 2.399963;
            let (s, t) = heading.sin_cos();
            let d = self.reach * rng.range([0.78, 1.0]);
            let [x, z] = [self.center[0] + d * s, self.center[1] + d * t];
            let y = c.height(x, z);
            let face = if let Anchor::Pocket(pk) = self.anchor {
                if !pocket_room(pk, [x, z]) {
                    continue;
                }
                if pk.kind == "glade" {
                    -1.
                } else {
                    1.
                }
            } else {
                -1.
            };
            let approach = [x + face * s * 1.35, z + face * t * 1.35];
            if let Anchor::Camp(plan, _) = self.anchor {
                let clear = |p: P2| {
                    let free = |cx, cz, room| dist(p, [cx, cz]) > room;
                    plan.solids()
                        .iter()
                        .all(|q| free(q.foot[0] as f32, q.foot[2] as f32, q.radius as f32 + 0.7))
                        && plan
                            .props
                            .iter()
                            .all(|q| free(q.place.position.x, q.place.position.z, 0.9))
                        && plan.fires.iter().all(|f| free(f.pos.x, f.pos.z, 1.3))
                        && spots.iter().all(|q| free(q.at[0], q.at[2], 0.85))
                };
                if !clear([x, z]) || !clear(approach) {
                    continue;
                }
            }
            let cave = matches!(self.anchor, Anchor::Passage);
            if cave && c.passage_floor(x, z).is_none_or(|f| f.off_m < 1.0) {
                continue;
            }
            if !cave && (!walk_ok(c, [x, z], None) || c.on_passage(x, z, 4.)) {
                continue;
            }
            // Check the 0.926 × 0.568 m box, open lid swing and standing
            // room. Terrain, not an averaged roof or unshaped height, wins.
            let safe = |p: P2, rise: f32| {
                let [a, b] = p;
                let ground = c.height(a, b);
                (ground - y).abs() <= rise
                    && c.water_level(a, b).is_none_or(|w| w < ground - 0.1)
                    && if cave {
                        sheltered_floor(c, p)
                    } else {
                        c.rock_at(a, b).is_none()
                    }
            };
            if !safe([x, z], 0.) || !safe(approach, 0.32) {
                continue;
            }
            let flat = [-0.48, 0.48].into_iter().all(|side| {
                [-0.3, 0.3]
                    .into_iter()
                    .all(|front| safe([x + side * t + front * s, z - side * s + front * t], 0.07))
            });
            if flat {
                return Some((
                    [x, y, z],
                    heading.to_degrees() + if face < 0. { 180. } else { 0. },
                ));
            }
        }
        None
    }
}

/// Also used by the headless wilderness survey. Fixed camp geometry is the
/// one the renderer uses, so this never constructs a second settlement.
pub fn survey(
    c: &Continent,
    guide: &OverlandGuidelines,
    guards: &[Camp],
    plans: &[CampPlan],
    rules: &Rules,
    path: &Path,
) -> Result<Vec<Cache>, String> {
    let settings = Settings::load(path)?;
    let mut candidates = Vec::new();
    let mut offer = |kind, center: P2, anchor, chance, reach| {
        let [x, z] = center;
        let seed = hash3(
            c.map.seed ^ 0xcac4_e521,
            (x * 10.).round() as i64,
            (z * 10.).round() as i64,
        );
        if Rng::new(seed ^ 0x7d).chance(chance) {
            candidates.push(Candidate {
                kind,
                anchor,
                center,
                seed,
                reach,
            });
        }
    };
    for camp in guards {
        if camp.site.is_none()
            || camp.y.is_some()
            || camp.starter
            || camp.watch.is_some()
            || camp.mobs.is_empty()
            || camp.patrol.is_some()
        {
            continue;
        }
        if let Some(plan) = plans.iter().find(|p| p.centre.map(|v| v as f32) == camp.at) {
            offer(
                "camp",
                camp.at,
                Anchor::Camp(plan, camp.mobs.iter().map(|m| m.level).max().unwrap_or(1)),
                settings.camp_chance,
                plan.own_radius as f32 + 0.8,
            );
        }
    }
    for (p, kind) in passage_homes(c) {
        offer(kind, p, Anchor::Passage, settings.passage_chance, 1.95);
    }
    if let Some(plan) = &c.habitat_pockets {
        for p in &plan.pockets {
            if let Some(&chance) = settings.pocket_chances.get(&p.kind) {
                let reach = match p.kind.as_str() {
                    "glade" => p.radius_m * 0.16,
                    "fallen_giant" => p.fallen_trunk_half(),
                    "barrow" => p.radius_m * 0.95,
                    _ => p.radius_m * 0.70,
                };
                offer(&p.kind, p.at, Anchor::Pocket(p), chance, reach);
            }
        }
    }
    candidates.sort_by_key(|s| (matches!(s.anchor, Anchor::Pocket(_)), s.seed));
    let mut result = Vec::new();
    for site in candidates {
        let [x, z] = site.center;
        if !c.map.regions[c.region_index(x, z)].alpha {
            continue;
        }
        let Some((at, yaw_deg)) = site.place(c) else {
            continue;
        };
        let p = [at[0], at[2]];
        if result
            .iter()
            .any(|other: &Cache| dist([other.at[0], other.at[2]], p) < settings.spacing_m)
        {
            continue;
        }
        let region = &c.map.regions[c.region_index(p[0], p[1])];
        if !region.alpha {
            continue;
        }
        let level = match site.anchor {
            Anchor::Camp(_, guard) => guard,
            _ => (guide.field().at(c, p).round() as u32).max(1),
        };
        let tradition = c.map.region_continent(region);
        let item = rules
            .loot(
                &solvane_rules::LootSource::Treasure {
                    level,
                    region: tradition,
                    great: false,
                },
                site.seed,
            )
            .and_then(|d| d.one())
            .map_err(|e| format!("{} treasure: {e}", site.kind))?;
        result.push(Cache {
            id: format!("treasure/{}/{}/{:016x}", c.map.id, site.kind, site.seed),
            at,
            yaw_deg,
            look: CacheLook::Kept(found_in(site.seed)),
            reward: Thing::Gear(Box::new(item)),
        });
    }
    Ok(result)
}

/// What a find in the open lies in: what somebody could carry out there.
fn found_in(seed: u64) -> ChestLook {
    use ChestLook::{Cask, Crate, Log, Sack, SeaChest, Strongbox, Trunk};
    const LOOKS: [ChestLook; 7] = [Trunk, SeaChest, Crate, Strongbox, Sack, Log, Cask];
    LOOKS[(solvane_base::rng::mix64(seed) % LOOKS.len() as u64) as usize]
}

/// Every cache with a place of its own on this map. A chest that stands in
/// the world and can be reached belongs here: a shut one that is only drawn
/// cheats whoever finds it.
pub(crate) fn fixed(c: &Continent, rules: &Rules) -> Result<Vec<Cache>, String> {
    let mut caches = crate::sylvaris::treasure(c, rules)?;
    caches.extend(crate::dungeon::underways::cache::treasure(c, rules)?);
    caches.extend(crate::towns::concord_cache(c, rules)?);
    caches.extend(crate::towns::cove_cache(c, rules)?);
    caches.extend(crate::land::seabed::ship::chests(c, rules)?);
    caches.extend(crate::shallows::toll_cache(c, rules)?);
    Ok(caches)
}

/// The chests that lie in the open where somebody waits for whoever opens them, and the load of an
/// honest trader's cart.
fn lures(c: &Continent, hidden: &[Hidden], rules: &Rules) -> Result<Vec<Cache>, String> {
    let chests = hidden.iter().filter_map(|h| Some((h, super::ambush::chest_of(h)?)));
    chests
        .map(|(h, own)| {
            let [x, _, z] = engine::prelude::Place::new(h.at[0], 0., h.at[1]).with_yaw_deg(h.yaw_deg).to_matrix().transform_point3(own).to_array();
            let look = CacheLook::Kept(ChestLook::SeaChest);
            Fixed { id: &format!("{}/chest", h.id), at: [x, c.drawn_height(x, z), z], yaw_deg: h.yaw_deg + 180., level: h.level, look, salt: 0x4C_55_52_45 }.fill(c, rules)
        })
        .collect()
}

impl DelveSetPlan {
    pub fn add_treasure(
        &mut self,
        c: &Continent,
        guide: &OverlandGuidelines,
        (camps, plans): (&[Camp], &[CampPlan]),
        hidden: &[Hidden],
        rules: &Rules,
        path: &Path,
    ) -> Result<(), String> {
        let mut caches = survey(c, guide, camps, plans, rules, path)?;
        caches.extend(fixed(c, rules)?);
        caches.extend(lures(c, hidden, rules)?);
        if caches.iter().any(|cache| cache.look == CacheLook::PayChest) {
            self.pay_chest = Some(crate::towns::pay_chest().map_err(|e| e.to_string())?);
        }
        for cache in &caches {
            let kind = match cache.look {
                CacheLook::Kept(look) => {
                    let seed = solvane_base::rng::name_hash(0, &cache.id);
                    PreparedFixtureKind::Chest(Made::make(look, seed).map_err(|e| e.to_string())?)
                }
                CacheLook::PayChest => PreparedFixtureKind::PayChest,
                CacheLook::Drawn => PreparedFixtureKind::DrawnChest,
            };
            self.fixtures.push(PreparedFixture { id: cache.id.clone(), at: Vec3::from(cache.at), yaw_deg: cache.yaw_deg, kind });
        }
        self.rules.treasure = caches.into();
        self.add_shutters(c).map_err(|e| e.to_string())?;
        Ok(())
    }
}

// Bind the physical leaf and its host mechanism in the same pass. These use
// the shared party progress ledger and never occupy a character's inventory.
impl DelveSetPlan {
    fn add_shutters(&mut self, c: &Continent) -> EngineResult<()> {
        use super::{FixtureRule, SiteRules};
        let Some(g) = c
            .groves
            .iter()
            .find(|g| c.map.places[g.town].id == "sylvaris")
        else {
            return Ok(());
        };
        self.shutter = Some(crate::towns::canopy::Shutter::prepare()?);
        let origin = Vec3::from_array(g.origin);
        let mut fixtures = Vec::new();
        for lock in crate::sylvaris::locks() {
            let source = origin + Vec3::from_array(lock.source);
            let gate = origin + Vec3::from_array(lock.gate);
            let id = format!("syl_seal_{}", lock.id);
            let door = format!("syl_shutter_{}", lock.id);
            let (width, height) = (6., 6.);
            self.fixtures.push(PreparedFixture {
                id: id.clone(),
                at: source,
                yaw_deg: 0.,
                kind: PreparedFixtureKind::KeySource { lever: None, written: None, reads: false },
            });
            self.fixtures.push(PreparedFixture {
                id: door.clone(),
                at: gate,
                yaw_deg: 90.,
                kind: PreparedFixtureKind::Shutter { open_w: width, open_h: height },
            });
            fixtures.push(FixtureRule::KeySource {
                id: id.clone(),
                at: source.to_array(),
                label: format!("Attune {}", lock.name),
                key_name: lock.name.clone(),
                lever: false,
            });
            fixtures.push(FixtureRule::ProgressDoor {
                id: door,
                at: gate.to_array(),
                yaw_deg: 90.,
                width,
                height,
                passage: None,
                door: DoorSpec::keyed(id, lock.name.clone()),
                by_lever: false,
            });
        }
        self.rules.sites.push(SiteRules {
            drops: vec![],
            secrets: vec![],
            traps: vec![],
            levels: Default::default(),
            id: "sylvaris".into(),
            treasure_level: 36,
            covers: Vec::new(),
            fixtures,
            hazard_site: None,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        host::{Host, Motion},
        intent::Intent,
    };
    use std::path::PathBuf;

    fn files(dir: PathBuf, kind: &str, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files(path, kind, out);
            } else if path.extension().is_some_and(|e| e == kind) {
                out.push(path);
            }
        }
    }

    /// Whoever finds a shut chest expects something in it. What was plundered
    /// long ago stands open (`prop_dungeon_chest_base.glb`).
    #[test]
    fn a_shut_chest_is_never_only_scenery() {
        // The toll box holds what `toll::takings` says. The others are this
        // rule itself and the list of the model's parts.
        let known = ["toll.rs", "treasure.rs", "dungeon_props.json"];
        let mut all = vec![];
        files(solvane_base::repo::game().join("src"), "rs", &mut all);
        files(solvane_base::repo::data().join("looks"), "json", &mut all);
        assert!(all.len() > 300, "{} files", all.len());
        for path in all {
            if known.iter().any(|k| path.ends_with(k)) {
                continue;
            }
            let text = std::fs::read(&path).unwrap();
            let text = String::from_utf8_lossy(&text);
            for model in ["prop_sea_chest", "prop_dungeon_chest.glb"] {
                assert!(
                    !text.contains(model),
                    "{} draws {model}, which nobody can open: set down a `Fixed` cache, or a `cache` in the dungeon's file",
                    path.display()
                );
            }
        }
    }

    #[test]
    #[ignore = "slow: builds the continent"]
    fn every_chest_of_the_brass_coast_opens_for_who_stands_before_it() {
        let rules = solvane_rules::test_rules();
        let area = crate::land::game_area().unwrap();
        let land = crate::land::game_continent(solvane_base::repo::data(), area.clone(), 8.).unwrap();
        let land = std::sync::Arc::new(land);
        let all = fixed(&land, rules).unwrap();
        let space = crate::space::LandSpace { area, continent: Some(land.clone()) };
        let mut h = Host::new(rules, space, "Veridia", vec![]);
        crate::shallows::Expedition::survey(&land).unwrap().install(&mut h).unwrap();
        for cache in &all {
            h.install_mechanism(cache.mechanism()).unwrap();
        }
        for id in ["cove_pay_chest", "cove_runner_chest_sand", "cove_runner_chest_hold", "coast_toll_box"] {
            let cache = all.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no {id}"));
            let [x, y, z] = cache.at;
            println!("{id} at {x:.1}, {y:.2}, {z:.1}: {}", cache.reward.name());
            let ground = land.drawn_height(x, z);
            let stand = if id == "coast_toll_box" { 0.6 } else { 0. };
            assert!((y - ground - stand).abs() < 0.15, "{id} is {} m over the ground", y - ground);
            let [fx, fy, fz] = solvane_base::flat::ahead([x, y, z], cache.yaw_deg, 1.6);
            let feet = [fx, land.height(fx, fz).max(fy - stand), fz];
            let wet = land.water_level(fx, fz).is_some_and(|sea| sea > feet[1] + 1.);
            assert_eq!(wet, id != "cove_pay_chest", "{id}");
            let me = h.join(id, feet, cache.yaw_deg + 180.);
            h.report_motion(me, Motion { feet, swimming: wet, under: wet, ..Motion::default() });
            assert_eq!(h.near_mechanism(me), Some(id));
            h.apply_intent(me, Intent::LootCache { id: id.into(), index: None });
            assert!(h.mechanism_open(id), "{id} stays shut: {:?}", h.take_events());
        }
    }
}
