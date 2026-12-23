//! Far bodies (world population plan, M3): the groups the world's plan put
//! over the land sleep while no player is within `host_sleep::WAKE_M`, so
//! past 220 m the land looked empty. Here a sleeping group that is out at
//! this hour shows as a cheap far body out to [`FAR_M`]: one Engine crowd
//! per creature model (a simplified mesh posed on the GPU, no AI, no
//! fight), each mob an agent where it stands (sleeping patrols wait until
//! a player comes near). When the group wakes, its real bodies take over.
//!
//! Only surface variants in resident camps get simplified, off-thread.
mod residency;

use crate::bodies::CreatureModels;
use crate::host::Host;
use engine::parallel::Job;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_base::flat;
use std::collections::{BTreeMap, BTreeSet};

/// Sleeping groups this near (m) show as far bodies.
pub const FAR_M: f32 = 700.0;
/// Share of a model's triangles its far body keeps.
pub const FAR_DETAIL: f32 = 0.06;
/// How much bigger a far body is drawn at [`FAR_M`] than up close (grows
/// from 1 at `WAKE_M`): at 400 m a boar is two pixels and lost in the
/// haze; drawn a little larger, distant life reads (as Engine's birds do).
pub const FAR_GROW: f32 = 1.8;
/// How often (s) the set of far bodies is looked at again.
const LOOK_S: f32 = 0.5;

pub struct FarLife {
    simplifying: Option<Job<(String, FarModel)>>,
    residency: residency::Residency,
    waiting: bool,
    crowds: BTreeMap<String, CrowdId>,
    shown: BTreeMap<(usize, usize), FarBody>,
    next_look: f32,
}

/// One far body that is drawn.
struct FarBody {
    /// Its camp's [`Host::camp_gen`] when it was put out.
    gen: u64,
    crowd: CrowdId,
    agent: CrowdAgentId,
    scale: f32,
    /// Where it last stood and the land's height there.
    ground: Option<([f32; 2], f32)>,
}

impl FarBody {
    /// The land's height under `at`. Working the land out costs far more
    /// than the rest of a far body, and nearly all of them stand still.
    fn ground(&mut self, continent: &Continent, at: [f32; 2]) -> f32 {
        match self.ground {
            Some((was, y)) if was == at => y,
            _ => {
                let y = continent.height(at[0], at[1]);
                self.ground = Some((at, y));
                y
            }
        }
    }
}

impl FarLife {
    pub fn start(models: &CreatureModels, root: &std::path::Path) -> Self {
        Self {
            simplifying: None,
            residency: residency::Residency::new(models, root),
            waiting: false,
            crowds: BTreeMap::new(),
            shown: BTreeMap::new(),
            next_look: 0.,
        }
    }

    pub fn prepare<'a>(
        &mut self,
        host: &Host,
        models: &mut CreatureModels,
        people: &crate::humanoids::HumanoidSpec,
        bodies: impl Iterator<Item = &'a str>,
        time: f32,
        loading: bool,
    ) -> EngineResult<()> {
        self.waiting = self
            .residency
            .update(host, models, people, bodies, time, loading)?;
        Ok(())
    }

    pub fn waiting(&self) -> bool {
        self.waiting
    }

    fn prepare_crowds(&mut self, world: &mut World, models: &CreatureModels) -> EngineResult<()> {
        let wanted = self.residency.surface();
        self.crowds.retain(|id, crowd| {
            if wanted.contains(id) {
                return true;
            }
            self.shown.retain(|_, b| b.crowd != *crowd);
            world.remove_crowd(*crowd);
            false
        });
        if let Some(job) = &self.simplifying {
            let Some(result) = job.poll() else {
                return Ok(());
            };
            self.simplifying = None;
            let (id, far) = result.map_err(bad)?;
            if wanted.contains(&id) {
                let cm = &models.models[&id];
                let profile = CrowdProfile::new(cm.clips.idle.clone(), cm.clips.walk.clone())
                    .walk_speed(cm.walk_mps)
                    .near(0., 0)
                    .far(FAR_M + 60.)
                    .shadows_within(0.)
                    .far_simplified(far);
                self.crowds
                    .insert(id, world.add_crowd(cm.model.clone(), profile)?);
            }
        }
        if let Some(id) = wanted
            .iter()
            .find(|id| !self.crowds.contains_key(*id) && models.models.contains_key(*id))
        {
            let model = models.models[id].model.clone();
            let key = id.clone();
            self.simplifying = Some(
                Job::start("surface silhouette", move || {
                    (key, FarModel::simplify(&model, FAR_DETAIL))
                })
                .map_err(bad)?,
            );
        }
        Ok(())
    }

    /// How many far bodies are drawn now.
    pub fn shown(&self) -> usize {
        self.shown.len()
    }

    /// Whether slot `(camp, variant)` shows as a far body now.
    pub fn shows_slot(&self, camp: usize, variant: usize) -> bool {
        self.shown.contains_key(&(camp, variant))
    }

    /// Variants of `camp` currently shown as far bodies.
    pub fn camp_slots(&self, camp: usize) -> Vec<usize> {
        self.shown
            .range((camp, 0)..=(camp, usize::MAX))
            .map(|(&(_, variant), _)| variant)
            .collect()
    }

    /// Far meshes handed to the world so far.
    pub fn crowds(&self) -> usize {
        self.crowds.len()
    }

    /// Hands at most one ready far mesh to the world, then shows, moves and
    /// takes away far bodies round `eye` (the player's feet).
    pub fn tick(
        &mut self,
        world: &mut World,
        host: &Host,
        models: &CreatureModels,
        continent: &Continent,
        eye: [f32; 3],
        time: f32,
    ) -> EngineResult<()> {
        self.prepare_crowds(world, models)?;
        // Immediately drop any far body whose camp slot was evicted or reused.
        let stale: Vec<(usize, usize)> = self
            .shown
            .iter()
            .filter(|&(&(c, _), b)| !host.camp_live(c) || host.camp_gen(c) != b.gen)
            .map(|(&k, _)| k)
            .collect();
        for k in stale {
            if let Some(b) = self.shown.remove(&k) {
                world.remove_crowd_agent(b.crowd, b.agent);
            }
        }
        // Which slots of asleep groups are near enough and out now — directly
        // from camp specs with zero Mob or Fight::Unit allocated.
        if time >= self.next_look {
            self.next_look = time + LOOK_S;
            let mut want = BTreeSet::new();
            let hour = host.hour();
            let now = host.time_s();
            for (c, camp) in host.camps().iter().enumerate() {
                // Far bodies use surface height. Never lift sleepers through a cave roof.
                if !host.camp_live(c) || camp.y.is_some() || !camp.sleeps || !camp.out(hour, now) {
                    continue;
                }
                if !host.camp_asleep(c) && camp.watch.is_none() {
                    continue;
                }
                for variant in 0..camp.mobs.len() {
                    if !host.camp_slot_asleep_visible(c, variant) {
                        continue;
                    }
                    let at = spot_slot(host, c, variant).0;
                    if flat::dist(at, eye) < FAR_M {
                        want.insert((c, variant));
                    }
                }
            }
            let gone: Vec<(usize, usize)> = self
                .shown
                .keys()
                .filter(|k| !want.contains(k))
                .copied()
                .collect();
            for k in gone {
                if let Some(b) = self.shown.remove(&k) {
                    world.remove_crowd_agent(b.crowd, b.agent);
                }
            }
            for (c, variant) in want {
                let gen = host.camp_gen(c);
                if self.shown.get(&(c, variant)).is_some_and(|b| b.gen == gen) {
                    continue;
                }
                let Some(cm) = host.camps().get(c).and_then(|camp| camp.mobs.get(variant)) else {
                    continue;
                };
                let id = models.looks.model_for(&cm.creature, variant).map_err(bad)?;
                // Its far mesh is not ready yet (or humanoid): shown on a later look.
                let Some(&crowd) = self.crowds.get(id) else {
                    continue;
                };
                let scale = models.models[id].scale;
                let agent = world.add_crowd_agent(crowd, Place::new(0.0, -1000.0, 0.0))?;
                let body = FarBody {
                    gen,
                    crowd,
                    agent,
                    scale,
                    ground: None,
                };
                self.shown.insert((c, variant), body);
            }
        }
        // Every frame: where each stands.
        let wake = crate::host::sleep::WAKE_M;
        for (&(c, variant), body) in &mut self.shown {
            let (at, yaw, speed) = spot_slot(host, c, variant);
            // A home up on a perch (the top of a rock) holds it there, not the land inside.
            let ground = body.ground(continent, [at[0], at[2]]);
            let perched = host.patrol(c).is_none() && at[1] > ground + 0.25;
            let y = if perched { at[1] } else { ground };
            let d = flat::dist(at, eye);
            let grow = 1.0 + (FAR_GROW - 1.0) * ((d - wake) / (FAR_M - wake)).clamp(0.0, 1.0);
            let scale = body.scale * grow;
            world.set_crowd_agent(
                body.crowd,
                body.agent,
                Place::new(at[0], y, at[2])
                    .with_yaw_deg(yaw)
                    .with_scale(scale),
                speed,
            )?;
        }
        Ok(())
    }
}

/// Where slot `(camp, variant)` of a sleeping group stands, which way it faces
/// and how fast it walks: its place in a patrol's file, else its grounded home.
pub fn spot_slot(host: &Host, camp: usize, variant: usize) -> ([f32; 3], f32, f32) {
    if let Some(p) = host.patrol(camp) {
        if let Some(offset) = p.slot_offset(variant) {
            let speed = if host.camp_asleep(camp) || p.standing(host.time_s()) {
                0.0
            } else {
                p.walk_mps
            };
            return (p.place_of(offset), p.yaw_deg, speed);
        }
    }
    let (home, yaw) = host.camp_slot_home(camp, variant);
    (home, yaw, 0.0)
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

#[test]
#[ignore = "slow: reads and simplifies a real creature model"]
fn underground_models_load_without_a_crowd_and_retire() {
    use std::time::{Duration, Instant};
    let root = solvane_base::repo::game();
    let data = root.join("../data");
    let mut looks =
        crate::encounters::CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
    let people = crate::humanoids::HumanoidSpec::load(&data).unwrap();
    people.register(&mut looks);
    let mut models = CreatureModels {
        looks,
        models: BTreeMap::new(),
    };
    let mut far = FarLife::start(&models, root);
    let mut world = World::new();
    let rules = solvane_rules::test_rules();
    let mut host = Host::new(rules, crate::host::OpenGround, "Test", vec![]);
    let mut camp = crate::encounters::Camp::post(
        "den".into(),
        "Den".into(),
        [0., 0.],
        "grey_timber_wolf".into(),
        6,
    );
    for underground in [true, false] {
        camp.y = underground.then_some(-100.);
        crate::camps::spawn(
            &mut host,
            vec![camp.clone()],
            &models.looks,
            |_, _| 0.,
            |_, _, y| Ok(y.unwrap_or_default()),
        )
        .unwrap();
        let start = Instant::now();
        loop {
            far.prepare(&host, &mut models, &people, std::iter::empty(), 0., true)
                .unwrap();
            far.prepare_crowds(&mut world, &models).unwrap();
            if !far.waiting() && far.simplifying.is_none() {
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(15));
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(models.models.len(), 1);
        assert_eq!(far.crowds.len(), usize::from(!underground));
        assert!(host.evict_sleepy_camp(0));
    }
    far.prepare(&host, &mut models, &people, std::iter::empty(), 20., true)
        .unwrap();
    far.prepare_crowds(&mut world, &models).unwrap();
    assert!(models.models.is_empty());
    assert!(far.crowds.is_empty());
}
