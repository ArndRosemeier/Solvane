//! Far bodies (world population plan, M3): the groups the world's plan put
//! over the land sleep while no player is within `host_sleep::WAKE_M`, so
//! past 220 m the land looked empty. Here a sleeping group that is out at
//! this hour shows as a cheap far body out to [`FAR_M`]: one Engine crowd
//! per creature model (a simplified mesh posed on the GPU, no AI, no
//! fight), each mob an agent where it stands (sleeping patrols wait until
//! a player comes near). When the group wakes, its real bodies take over.
//!
//! The far meshes are simplified on a background thread at start (tens of
//! milliseconds each) and handed to the world one a frame.

use crate::bodies::CreatureModels;
use crate::host::Host;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc;
use std::sync::Arc;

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
    ready: mpsc::Receiver<(String, FarModel)>,
    crowds: BTreeMap<String, CrowdId>,
    shown: BTreeMap<(usize, usize), (u64, CrowdId, CrowdAgentId, f32)>,
    next_look: f32,
}

impl FarLife {
    /// Starts simplifying the models of `creatures` (no humanoids: they
    /// are dressed only when their faction wakes) on a background thread.
    pub fn start(models: &CreatureModels, creatures: &[String]) -> Result<Self, String> {
        let mut todo: Vec<(String, Arc<AnimatedModel>)> = Vec::new();
        let mut seen = BTreeSet::new();
        for c in creatures {
            for id in models.looks.models_of(c).map_err(|e| e.to_string())? {
                if seen.insert(id.clone()) {
                    if let Some(m) = models.models.get(id) {
                        todo.push((id.clone(), m.model.clone()));
                    }
                }
            }
        }
        let (tx, rx) = mpsc::channel();
        engine::parallel::spawn_background("far bodies", move || {
            for (id, model) in todo {
                if tx
                    .send((id, FarModel::simplify(&model, FAR_DETAIL)))
                    .is_err()
                {
                    return;
                }
            }
        })
        .map_err(|e| format!("far bodies thread: {e}"))?;
        Ok(FarLife {
            ready: rx,
            crowds: BTreeMap::new(),
            shown: BTreeMap::new(),
            next_look: 0.0,
        })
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
        if let Ok((id, far)) = self.ready.try_recv() {
            let cm = &models.models[&id];
            let profile = CrowdProfile::new(cm.clips.idle.clone(), cm.clips.walk.clone())
                .walk_speed(cm.walk_mps)
                .near(0.0, 0)
                .far(FAR_M + 60.0)
                .shadows_within(0.0)
                .far_simplified(far);
            let crowd = world.add_crowd(cm.model.clone(), profile)?;
            self.crowds.insert(id, crowd);
        }
        // Immediately drop any far body whose camp slot was evicted or reused.
        let stale: Vec<(usize, usize)> = self
            .shown
            .iter()
            .filter(|&(&(c, _), &(gen, ..))| !host.camp_live(c) || host.camp_gen(c) != gen)
            .map(|(&k, _)| k)
            .collect();
        for k in stale {
            if let Some((_, c, a, _)) = self.shown.remove(&k) {
                world.remove_crowd_agent(c, a);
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
                    if (at[0] - eye[0]).hypot(at[2] - eye[2]) < FAR_M {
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
                if let Some((_, c, a, _)) = self.shown.remove(&k) {
                    world.remove_crowd_agent(c, a);
                }
            }
            for (c, variant) in want {
                let gen = host.camp_gen(c);
                if self.shown.get(&(c, variant)).is_some_and(|e| e.0 == gen) {
                    continue;
                }
                let Some(cm) = host.camps().get(c).and_then(|camp| camp.mobs.get(variant)) else {
                    continue;
                };
                let ids = models.looks.models_of(&cm.creature).map_err(bad)?;
                let id = &ids[variant % ids.len()];
                // Its far mesh is not ready yet (or humanoid): shown on a later look.
                let Some(&crowd) = self.crowds.get(id) else {
                    continue;
                };
                let scale = models.models[id].scale;
                let agent = world.add_crowd_agent(crowd, Place::new(0.0, -1000.0, 0.0))?;
                self.shown.insert((c, variant), (gen, crowd, agent, scale));
            }
        }
        // Every frame: where each stands.
        let wake = crate::host::sleep::WAKE_M;
        for (&(c, variant), &(_, crowd, agent, scale)) in &self.shown {
            let (at, yaw, speed) = spot_slot(host, c, variant);
            let y = continent.height(at[0], at[2]);
            let d = (at[0] - eye[0]).hypot(at[2] - eye[2]);
            let grow = 1.0 + (FAR_GROW - 1.0) * ((d - wake) / (FAR_M - wake)).clamp(0.0, 1.0);
            let scale = scale * grow;
            world.set_crowd_agent(
                crowd,
                agent,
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
