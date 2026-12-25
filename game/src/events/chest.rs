//! The chest an event leaves to be found. It is there while the event is,
//! and stands open once it is empty, on every seat alike.
use crate::dungeon::landmarks::hewn;
use crate::host::Host;
use engine::mesh::PreparedMesh;
use engine::parallel::Job;
use engine::prelude::*;

/// How long its lid takes to open.
const LID_S: f32 = 0.7;

/// Its body and its lid, shut and open.
pub type Parts = [(PreparedMesh, [Place; 2]); 2];

pub struct Chest {
    event: String,
    building: Option<Job<EngineResult<Parts>>>,
    parts: Vec<(EntityId, [Place; 2])>,
    open: f32,
}

/// The chest on the ground at `foot`.
pub fn parts(foot: Vec3, yaw_deg: f32) -> EngineResult<Parts> {
    let props = crate::pockets::props_dir();
    let model = |part: &str| {
        crate::material_assets::mesh(
            props.join(format!("dungeon/prop_dungeon_chest_{part}.glb")),
            &props,
        )
        .map(|m| m.prepare())
    };
    let turn = hewn::axes(yaw_deg);
    let base = Place::new(foot.x, foot.y, foot.z).with_yaw_deg(yaw_deg);
    let hinge = foot + Vec3::Y * 0.44 - turn[2] * 0.275;
    let shut = Place::new(hinge.x, hinge.y, hinge.z).with_yaw_deg(yaw_deg);
    Ok([
        (model("base")?, [base; 2]),
        (model("lid")?, [shut, shut.with_pitch_deg(-100.)]),
    ])
}

impl Chest {
    /// Keep the chest of `event`, if it has one: its id, and where the chest
    /// stands and which way it looks.
    pub fn keep(
        kept: &mut Option<Self>,
        event: Option<(String, Vec3, f32)>,
        world: &mut World,
        host: &Host,
        dt: f32,
    ) -> EngineResult<()> {
        if kept.as_ref().map(|c| &c.event) != event.as_ref().map(|(id, ..)| id) {
            for (id, _) in kept.take().into_iter().flat_map(|c| c.parts) {
                world.despawn(id);
            }
            if let Some((event, foot, yaw)) = event {
                let building = Some(Job::start("chest", move || parts(foot, yaw))?);
                *kept = Some(Self {
                    event,
                    building,
                    parts: vec![],
                    open: 0.0,
                });
            }
        }
        kept.as_mut().map_or(Ok(()), |c| c.tick(world, host, dt))
    }

    fn tick(&mut self, world: &mut World, host: &Host, dt: f32) -> EngineResult<()> {
        if let Some(made) = self.building.as_ref().and_then(Job::poll) {
            self.building = None;
            for (mesh, places) in made.map_err(EngineError::InvalidValue)?? {
                self.parts
                    .push((world.place_prepared(mesh, places[0])?, places));
            }
        }
        let to = if host.cache_pile(&self.event).is_none() {
            1.0
        } else {
            0.0
        };
        let was = self.open;
        self.open += (to - was).clamp(-dt / LID_S, dt / LID_S);
        if self.open != was {
            for (id, [shut, open]) in &self.parts {
                let pitch =
                    shut.pitch_degrees + (open.pitch_degrees - shut.pitch_degrees) * self.open;
                world.set_place(*id, shut.with_pitch_deg(pitch))?;
            }
        }
        Ok(())
    }
}
