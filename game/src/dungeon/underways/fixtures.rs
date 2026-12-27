//! Shared locations of the deep works, their moving shortcut grilles and
//! the brass warning bell above the eastern lip of the market grate.
use super::{bad, place, sluice, ID, Y, Z};
use crate::{
    dungeon::hoist,
    host::{Host, Mechanism},
};
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
pub use solvane_rules::quests::fixtures::{BLOOM, FERRY, FREIGHT, HEART, SHUTTER, SIGNAL, TOWER};

pub const TOLL_GATE: &str = "underways/toll_gate";
pub const FLUMES: &str = "underways/flumes";
pub const GROWERS: &str = "underways/growers";
pub const BLOOM_AT: [f32; 3] = [-1640., -43., 3493.];
pub const FERRY_AT: [f32; 3] = [-1710., -98., 3483.];
pub const SHUTTER_AT: [f32; 3] = [-1551., -148., 3442.];
pub const SIGNAL_AT: [f32; 3] = [-1494.2, 8.388178, 3472.];
pub const HEART_AT: [f32; 3] = [-1560., -206., 3320.];
pub const FLUMES_AT: [f32; 3] = [-1563., -206., 3320.];
pub const GROWERS_AT: [f32; 3] = [-1557., -206., 3320.];

/// The vane bank is offset beside the sightline. Study and interact from
/// the dry approach inside the gallery, but accept clicks on the metal too.
pub(crate) fn shutter_centre() -> Vec3 {
    Vec3::from_array(SHUTTER_AT) + Vec3::new(0.86, 1.58, 1.02)
}

#[derive(Clone, Copy)]
pub struct Gate {
    pub id: &'static str,
    pub sill: Vec3,
    pub half: Vec3,
    pub yaw: f32,
    pub lever: Vec3,
}

// These straight, five-metre-wide returns run east-west. The bars extend
// into the rock at each jamb and beneath the lowest dip in the paving.
pub const GATES: [Gate; 2] = [
    Gate::east(FREIGHT, -1420., -26., 3562.),
    Gate::east(TOWER, -1510., -104., 3390.),
];

pub const STRONGROOM: Gate = Gate {
    id: TOLL_GATE,
    sill: Vec3::new(-1576., -74.5, 3520.),
    half: GATES[0].half,
    yaw: -90.,
    lever: Vec3::new(-1576.2, -73., 3520.),
};

impl Gate {
    const fn east(id: &'static str, x: f32, y: f32, z: f32) -> Self {
        Self {
            id,
            sill: Vec3::new(x, y - 0.5, z),
            half: Vec3::new(3.35, 3.1, Mechanism::HALF_DEPTH),
            yaw: 90.,
            lever: Vec3::new(x + 1.65, y + 1.05, z + 1.85),
        }
    }

    fn pose(self, lift: f32) -> Place {
        place(self.sill + Y * self.half.y * (1. + 2. * lift)).with_yaw_deg(self.yaw)
    }
}

#[derive(engine_shelf::Keep)]
pub struct Prepared {
    grille: PreparedMesh,
    door: PreparedMesh,
    procession: procession::Parts,
    handle: PreparedMesh,
    mount: PreparedMesh,
    bell: bell::Parts,
    clank: Sound,
}

struct Moving {
    leaf: EntityId,
    handle: Option<EntityId>,
    lift: f32,
}

pub struct Scene {
    gates: [Moving; 3],
    procession: procession::Scene,
    bell: bell::Bell,
    clank: Sound,
    synced: bool,
}

mod bell;
pub(crate) mod procession;

impl Prepared {
    pub fn prepare(w: &Warren, solids: &mut Vec<(Place, Vec3)>) -> EngineResult<Self> {
        if w.id() != ID {
            return Err(bad("The warning bell belongs to the Underways"));
        }
        for g in GATES {
            solids.push((place(g.lever - Y * 0.65), Vec3::new(0.13, 0.75, 0.16)));
        }
        let mut mount = Mesh::new();
        mount.add_box(-Y * 0.65, [0.26, 1.5, 0.32], sluice::patina())?;
        mount.add_box(-Y * 0.92, [0.49, 0.26, 0.5], sluice::bronze())?;
        mount.add_box(-Y * 0.19, [0.39, 0.082, 0.4], sluice::brass())?;
        let mut handle = Mesh::cylinder(Vec3::ZERO, Z, 0.17, 0.45, 12, sluice::brass())?;
        handle.add_box(Y * 0.32, [0.081, 0.65, 0.1], sluice::bronze())?;
        let grip = Mesh::cylinder(Y * 0.62, Z, 0.092, 0.51, 10, sluice::brass())?;
        handle.append_translated(&grip, Vec3::ZERO)?;
        Ok(Self {
            grille: sluice::grille(GATES[0].half, false)?,
            door: sluice::grille(STRONGROOM.half, true)?,
            procession: procession::Parts::prepare(solids)?,
            mount: sluice::casting(mount)?,
            handle: sluice::casting(handle)?,
            bell: bell::Parts::prepare(solids)?,
            clank: hoist::strike(148., 0.21)?,
        })
    }

    pub fn spawn(self, world: &mut World, entities: &mut Vec<EntityId>) -> EngineResult<Scene> {
        let mut gate = |g: Gate| -> EngineResult<Moving> {
            let mesh = if g.id == TOLL_GATE {
                &self.door
            } else {
                &self.grille
            };
            let leaf = world.place_prepared(mesh.clone(), g.pose(0.))?;
            world.add_body(leaf, Body::kinematic().shape(BodyShape::Box(g.half)))?;
            entities.push(leaf);
            let handle = if g.id == TOLL_GATE {
                None
            } else {
                let stand = world.place_prepared(self.mount.clone(), place(g.lever))?;
                let handle = world
                    .place_prepared(self.handle.clone(), place(g.lever).with_roll_deg(-32.))?;
                entities.extend([stand, handle]);
                Some(handle)
            };
            Ok(Moving {
                leaf,
                handle,
                lift: 0.,
            })
        };
        Ok(Scene {
            gates: [gate(GATES[0])?, gate(GATES[1])?, gate(STRONGROOM)?],
            procession: self.procession.spawn(world, entities)?,
            bell: self.bell.spawn(world, entities)?,
            clank: self.clank,
            synced: false,
        })
    }
}

impl Scene {
    pub fn sync(&mut self, world: &mut World, host: &Host, dt: f32) -> EngineResult<()> {
        for (gate, moving) in [GATES[0], GATES[1], STRONGROOM].iter().zip(&mut self.gates) {
            // A rejoin or stale mirror cannot lower a leaf onto an occupant.
            if moving.lift == 1. || !host.mechanism_open(gate.id) {
                continue;
            }
            moving.lift = if self.synced {
                (moving.lift + dt.max(0.) * 0.92).min(1.)
            } else {
                1.
            };
            let t = moving.lift;
            world.set_place(moving.leaf, gate.pose(engine::ease::s_curve(t)))?;
            if let Some(handle) = moving.handle {
                let pull = -32. + 96. * (t * 5.).min(1.);
                world.set_place(handle, place(gate.lever).with_roll_deg(pull))?;
            }
            if self.synced && t == 1. {
                world.play_sound_at(&self.clank, gate.lever);
            }
        }
        self.synced = true;
        self.procession.sync(world, host)?;
        self.bell.sync(world, host)
    }
}

#[cfg(test)]
mod tests;
