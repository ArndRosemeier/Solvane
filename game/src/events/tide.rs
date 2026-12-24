//! The lowest tide as a player sees it: the sea draws back from the shore
//! and returns, by the host's word ([`Host::ebb`]). What the bed bears is
//! put up whenever the eye is near, tide or no tide; the chest in the cave
//! is there only while the event is.
use super::shore::{self, Built, Part};
use crate::host::Host;
use crate::sounds::{EventMoment, Sounds};
use engine::living_lights::{LivingId, LivingLights};
use engine::mesh::PreparedMesh;
use engine::parallel::Job;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_rules::happenings::{Kind, Shore};
use std::sync::Arc;

/// The bed's things are there within this of the eye, and go beyond the
/// second.
const NEAR_M: f32 = 380.0;
const FAR_M: f32 = 460.0;
/// Meshes handed to the world in one frame.
const A_FRAME: usize = 3;
/// How long the chest's lid takes to open.
const LID_S: f32 = 0.7;
/// How late the sea's turning may still be heard by someone who arrives.
const HEARD_S: f64 = 2.0;

/// The bed of one shore, going up piece by piece.
struct Bared {
    id: String,
    building: Option<Job<EngineResult<Built>>>,
    waiting: Vec<Part>,
    entities: Vec<EntityId>,
    /// The sea-lights of its cave.
    lights: LivingLights,
    ceiling: Option<LivingId>,
    lamp: Option<LampId>,
}

impl Bared {
    fn take_down(mut self, world: &mut World) {
        if let Some(id) = self.ceiling {
            self.lights.remove(world, id);
        }
        if let Some(id) = self.lamp {
            world.remove_lamp(id);
        }
        for id in self.entities {
            world.despawn(id);
        }
    }
}

type Lid = [(PreparedMesh, [Place; 2]); 2];

struct Chest {
    event: String,
    building: Option<Job<EngineResult<Lid>>>,
    parts: Vec<(EntityId, [Place; 2])>,
    open: f32,
}

#[derive(Default)]
pub struct Tides {
    bared: Vec<Bared>,
    chest: Option<Chest>,
    /// What was last heard: whose event, and whether the sea came back.
    heard: Option<(String, bool)>,
}

impl Tides {
    pub fn update(
        &mut self,
        world: &mut World,
        host: &Host,
        sounds: &mut Sounds,
        land: &Arc<Continent>,
        clock_s: f64,
        dt: f32,
    ) -> EngineResult<()> {
        let eye = world.camera().eye();
        let ebb = host.ebb();
        land.tide().set(ebb);
        world.set_tide(-ebb.by([eye.x, eye.z]));
        self.hear(world, host, sounds, eye, clock_s)?;
        self.beds(world, host, land, eye)?;
        self.keep_chest(world, host, dt)
    }

    /// The sea is heard as it goes and as it comes back.
    fn hear(&mut self, world: &mut World, host: &Host, sounds: &mut Sounds, eye: Vec3, clock_s: f64) -> EngineResult<()> {
        let Some(now) = host.events().now.as_ref().filter(|n| n.kind == Kind::LowTide) else {
            return Ok(());
        };
        let tide = &host.rules().events.tide;
        let at = Vec3::from(now.at);
        for (back, when) in [(false, now.starts_s), (true, now.ends_s - tide.turns_s)] {
            let turns = (when..when + HEARD_S).contains(&clock_s);
            let told = self.heard.as_ref().is_some_and(|(id, b)| *id == now.id() && *b == back);
            if turns && !told && eye.distance(at) < tide.within_m {
                self.heard = Some((now.id(), back));
                let moment = if back { EventMoment::TideReturns } else { EventMoment::TideLeaves };
                sounds.event(world, moment, eye, at)?;
            }
        }
        Ok(())
    }

    fn beds(&mut self, world: &mut World, host: &Host, land: &Arc<Continent>, eye: Vec3) -> EngineResult<()> {
        let far = |s: &Shore| solvane_base::flat::dist(eye, [s.cave[0], s.cave[1]]);
        for shore in &host.rules().events.tide.shores {
            let up = self.bared.iter().position(|b| b.id == shore.id);
            match up {
                None if far(shore) < NEAR_M => {
                    let (land, of) = (land.clone(), shore.clone());
                    self.bared.push(Bared {
                        id: shore.id.clone(),
                        building: Some(Job::start("sea bed", move || shore::build(&land, &of))?),
                        waiting: vec![],
                        entities: vec![],
                        lights: LivingLights::new(),
                        ceiling: None,
                        lamp: None,
                    });
                }
                Some(i) if far(shore) > FAR_M => {
                    self.bared.swap_remove(i).take_down(world);
                }
                _ => {}
            }
        }
        for bed in &mut self.bared {
            if let Some(made) = bed.building.as_ref().and_then(Job::poll) {
                bed.building = None;
                let made = made.map_err(EngineError::InvalidValue)??;
                bed.waiting = made.parts;
                bed.ceiling = Some(bed.lights.add_ceiling(world, made.lights)?);
                bed.lamp = Some(world.add_lamp(made.lamp)?);
            }
            let from = bed.waiting.len().saturating_sub(A_FRAME);
            for (mesh, place, solid) in bed.waiting.drain(from..) {
                let id = world.place_prepared(mesh, place)?;
                if solid {
                    world.add_body(id, Body::fixed().shape(BodyShape::Mesh))?;
                }
                bed.entities.push(id);
            }
        }
        Ok(())
    }

    fn keep_chest(&mut self, world: &mut World, host: &Host, dt: f32) -> EngineResult<()> {
        let events = &host.rules().events;
        let now = host.events().now.as_ref().filter(|n| n.kind == Kind::LowTide);
        let wanted = now.map(|n| n.id());
        if self.chest.as_ref().map(|c| &c.event) != wanted.as_ref() {
            for (id, _) in self.chest.take().into_iter().flat_map(|c| c.parts) {
                world.despawn(id);
            }
            if let Some((now, shore)) = now.and_then(|n| Some((n, events.shore(n)?))) {
                let (foot, yaw) = (Vec3::from(now.at), shore.cave[2]);
                self.chest = Some(Chest {
                    event: now.id(),
                    building: Some(Job::start("sea chest", move || shore::chest(foot, yaw))?),
                    parts: vec![],
                    open: 0.0,
                });
            }
        }
        let Some(chest) = &mut self.chest else {
            return Ok(());
        };
        if let Some(made) = chest.building.as_ref().and_then(Job::poll) {
            chest.building = None;
            for (mesh, places) in made.map_err(EngineError::InvalidValue)?? {
                chest.parts.push((world.place_prepared(mesh, places[0])?, places));
            }
        }
        // It stands open once it is empty, on every seat alike.
        let to = if host.cache_pile(&chest.event).is_none() { 1.0 } else { 0.0 };
        let was = chest.open;
        chest.open += (to - was).clamp(-dt / LID_S, dt / LID_S);
        if chest.open != was {
            for (id, [shut, open]) in &chest.parts {
                let pitch = shut.pitch_degrees + (open.pitch_degrees - shut.pitch_degrees) * chest.open;
                world.set_place(*id, shut.with_pitch_deg(pitch))?;
            }
        }
        Ok(())
    }
}
