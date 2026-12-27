//! Wilderness treasure is planned once on the land worker, independent of
//! the streaming order or population setting. A chest uses the same prepared
//! meshes, motion, reach, save and co-op latch as an underground fixture.
use engine::prelude::EngineResult;
use super::{DelveSetPlan, PreparedFixture, PreparedFixtureKind};
use crate::{
    camps::{self, CampPlan},
    encounters::Camp,
    host::Mechanism,
};
use engine::glam::Vec3;
use solvane_areas::{
    continent::Continent,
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

#[derive(engine_shelf::Keep)]
pub struct Cache {
    pub id: String,
    pub at: [f32; 3],
    pub yaw_deg: f32,
    pub reward: Thing,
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
                },
                site.seed,
            )
            .and_then(|d| d.one())
            .map_err(|e| format!("{} treasure: {e}", site.kind))?;
        result.push(Cache {
            id: format!("treasure/{}/{}/{:016x}", c.map.id, site.kind, site.seed),
            at,
            yaw_deg,
            reward: Thing::Gear(Box::new(item)),
        });
    }
    Ok(result)
}

impl DelveSetPlan {
    pub fn add_treasure(
        &mut self,
        c: &Continent,
        guide: &OverlandGuidelines,
        camps: &[Camp],
        plans: &[CampPlan],
        rules: &Rules,
        path: &Path,
    ) -> Result<(), String> {
        let mut caches = survey(c, guide, camps, plans, rules, path)?;
        caches.extend(crate::sylvaris::treasure(c, rules)?);
        caches.extend(crate::dungeon::underways::cache::treasure(c, rules)?);
        caches.extend(crate::towns::concord_cache(c, rules)?);
        self.fixtures
            .extend(caches.iter().map(|cache| PreparedFixture {
                id: cache.id.clone(),
                at: Vec3::from(cache.at),
                yaw_deg: cache.yaw_deg,
                kind: PreparedFixtureKind::Chest,
            }));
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
                kind: PreparedFixtureKind::KeySource { lever: None, written: false },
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
                key_source_id: id,
                key_name: lock.name.clone(),
                by_lever: false,
            });
        }
        self.rules.sites.push(SiteRules {
            drops: vec![],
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
