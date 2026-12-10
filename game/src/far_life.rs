//! Far bodies (world population plan, M3): the groups the world's plan put
//! over the land sleep while no player is within `host_sleep::WAKE_M`, so
//! past 220 m the land looked empty. Here a sleeping group that is out at
//! this hour shows as a cheap far body out to [`FAR_M`]: one Engine crowd
//! per creature model (a simplified mesh posed on the GPU, no AI, no
//! fight), each mob an agent where it would stand, a patrol walking its
//! round. When the group wakes, its real bodies take over.
//!
//! The far meshes are simplified on a background thread at start (tens of
//! milliseconds each) and handed to the world one a frame.

use crate::bodies::CreatureModels;
use crate::host::Host;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::places::out_at;
use solvane_rules::fight::UnitId;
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
    shown: BTreeMap<UnitId, (CrowdId, CrowdAgentId, f32)>,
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
        std::thread::Builder::new()
            .name("far bodies".into())
            .spawn(move || {
                engine::parallel::background_thread();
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

    /// Whether mob `u` shows as a far body now.
    pub fn shows(&self, u: UnitId) -> bool {
        self.shown.contains_key(&u)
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
        // Which dozing mobs of sleeping groups are near enough and out now.
        if time >= self.next_look {
            self.next_look = time + LOOK_S;
            let mut want = BTreeSet::new();
            for m in host.mobs() {
                if m.wild.is_some() || !host.dozing(m.unit) {
                    continue;
                }
                let camp = &host.camps()[m.camp];
                if !camp.sleeps || !out_at(&camp.active, host.hour()) {
                    continue;
                }
                let at = spot(host, m.unit).0;
                if (at[0] - eye[0]).hypot(at[2] - eye[2]) < FAR_M {
                    want.insert(m.unit);
                }
            }
            let gone: Vec<UnitId> = self
                .shown
                .keys()
                .filter(|u| !want.contains(u))
                .copied()
                .collect();
            for u in gone {
                if let Some((c, a, _)) = self.shown.remove(&u) {
                    world.remove_crowd_agent(c, a);
                }
            }
            for u in want {
                if self.shown.contains_key(&u) {
                    continue;
                }
                let Some(m) = host.mob(u) else { continue };
                let ids = models.looks.models_of(&m.creature).map_err(bad)?;
                let id = &ids[m.variant % ids.len()];
                // Its far mesh is not ready yet: shown on a later look.
                let Some(&crowd) = self.crowds.get(id) else {
                    continue;
                };
                let scale = models.models[id].scale;
                let agent = world.add_crowd_agent(crowd, Place::new(0.0, -1000.0, 0.0))?;
                self.shown.insert(u, (crowd, agent, scale));
            }
        }
        // Every frame: where each stands (a patrol walks on).
        let wake = crate::host::sleep::WAKE_M;
        for (&u, &(crowd, agent, scale)) in &self.shown {
            let (at, yaw, speed) = spot(host, u);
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

/// Where mob `u` of a sleeping group stands, which way it faces and how
/// fast it walks: its place in a patrol's file, else its home.
pub fn spot(host: &Host, u: UnitId) -> ([f32; 3], f32, f32) {
    let m = host.mob(u).expect("a mob of the host");
    if let Some(p) = host.patrol(m.camp) {
        if let Some((_, slot)) = p.file.iter().find(|(unit, _)| *unit == u) {
            let speed = if p.standing(host.time_s()) {
                0.0
            } else {
                p.walk_mps
            };
            return (p.place_of(*slot), p.yaw_deg, speed);
        }
    }
    (m.home, m.home_yaw, 0.0)
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}
