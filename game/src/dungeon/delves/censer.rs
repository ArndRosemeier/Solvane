//! A standing censer that lets the blight out: a brass vessel on three iron
//! legs, chest high. Its lid lifts and smoulders as a warning, then a heavy
//! violet-grey cloud rolls down and lies over the floor as far as it harms. It
//! follows the host's one hazard clock, as [`steam`](super::steam) does.
use crate::dungeon::landmarks::forms::{beam, boss, dimmed, hoop, turned};
use crate::dungeon::weather;
use engine::fx_volumes::{FxVolume, FxVolumeId};
use engine::prelude::*;
use engine::rng::smoothstep;
use solvane_areas::dungeon::HazardPhase;
use std::f32::consts::TAU;

const Y: Vec3 = Vec3::Y;
/// The smoke only while someone is this near.
const NEAR_M: f32 = 60.;
/// How high the rim of the vessel stands, and how far its feet are apart.
const RIM_M: f32 = 1.22;
const FOOT_M: f32 = 0.5;
/// How far the lid lifts while the cloud comes out.
const LIFT_M: f32 = 0.17;

/// One censer, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Censer {
    id: String,
    center: Vec3,
    radius_m: f32,
    stand: PreparedMesh,
    lid: PreparedMesh,
}

fn iron() -> Color {
    rgb(74, 70, 70)
}
fn brass() -> Color {
    rgb(176, 136, 74)
}

/// The legs, their ring and the vessel, from the middle of the floor there.
fn stand() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in 0..3 {
        let d = Vec2::from_angle(TAU * i as f32 / 3.);
        let at = |r: f32, y: f32| Vec3::new(d.x * r, y, d.y * r);
        beam(&mut m, at(FOOT_M, 0.02), at(0.34, 0.55), 0.052, iron())?;
        beam(&mut m, at(0.34, 0.55), at(0.31, RIM_M - 0.08), 0.052, iron())?;
        boss(&mut m, at(FOOT_M, 0.05), 0.055, dimmed(iron(), 0.7))?;
        beam(&mut m, at(0.05, 0.42), at(0.36, 0.42), 0.035, dimmed(iron(), 0.8))?;
    }
    hoop(&mut m, Y * 0.42, Vec3::X, Vec3::Z, 0.37, 0.04, dimmed(iron(), 0.8))?;
    hoop(&mut m, Y * (RIM_M - 0.1), Vec3::X, Vec3::Z, 0.33, 0.05, iron())?;
    // The bowl hangs in the ring: a foot, a belly, a rolled rim, and the coals inside.
    let bowl = [(-0.46, 0.03, 0.), (-0.42, 0.09, 0.), (-0.36, 0.06, 0.), (-0.3, 0.17, 0.), (-0.16, 0.28, 0.), (-0.04, 0.29, 0.), (0., 0.32, 0.), (0.02, 0.3, 0.), (-0.05, 0.24, 0.), (-0.09, 0., 0.)];
    turned(&mut m, Y * RIM_M, bowl, 24, brass())?;
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        boss(&mut m, Vec3::new(a.cos() * 0.29, RIM_M - 0.1, a.sin() * 0.29), 0.02, dimmed(brass(), 0.6))?;
    }
    Ok(m)
}

/// The pierced lid with its little cross, from the rim it lies on.
fn lid() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let dome = [(0., 0.29, 0.), (0.05, 0.3, 0.), (0.06, 0.25, 0.), (0.16, 0.2, 0.), (0.24, 0.1, 0.), (0.27, 0.05, 0.), (0.31, 0.06, 0.), (0.34, 0., 0.)];
    turned(&mut m, Y * 0.012, dome, 24, brass())?;
    beam(&mut m, Y * 0.33, Y * 0.5, 0.03, dimmed(brass(), 0.8))?;
    beam(&mut m, Vec3::new(-0.06, 0.43, 0.), Vec3::new(0.06, 0.43, 0.), 0.028, dimmed(brass(), 0.8))?;
    // The holes it is pierced with, black with soot.
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        boss(&mut m, Vec3::new(a.cos() * 0.218, 0.13, a.sin() * 0.218), 0.028, rgb(24, 18, 26))?;
    }
    Ok(m)
}

impl Censer {
    pub fn prepare(id: &str, center: Vec3, radius_m: f32, floor: &dyn Fn(f32, f32) -> Option<f32>) -> EngineResult<Self> {
        let center = center.with_y(floor(center.x, center.z).unwrap_or(center.y));
        let (mut stand, mut lid) = (stand()?, lid()?);
        weather::metal().apply_scaled(&mut stand, 1.2)?;
        weather::metal().apply_scaled(&mut lid, 1.2)?;
        Ok(Self { id: id.into(), center, radius_m, stand: stand.prepare(), lid: lid.prepare() })
    }

    /// One walks round it.
    pub fn body(&self) -> (Place, Vec3) {
        let c = self.center + Y * 0.7;
        (Place::new(c.x, c.y, c.z), Vec3::new(0.36, 0.7, 0.36))
    }

    pub fn place(self, world: &mut World) -> EngineResult<LiveCenser> {
        let c = self.center;
        world.place_prepared(self.stand, Place::new(c.x, c.y, c.z))?;
        let lid = world.place_prepared(self.lid, Place::new(c.x, c.y + RIM_M, c.z))?;
        Ok(LiveCenser { id: self.id, center: c, radius_m: self.radius_m, lid, smoke: vec![], stage: 0 })
    }
}

/// How far the cloud lies over the floor (0..1), and how much smoulders out of the lid.
fn breath(phase: HazardPhase) -> [f32; 2] {
    match phase {
        HazardPhase::Dormant => [0., 0.1],
        HazardPhase::Warning(p) => [0., 0.25 + 0.75 * p],
        HazardPhase::Active(p) => [smoothstep(0., 0.14, p) * (1. - smoothstep(0.82, 1., p)), 1. - 0.9 * p],
    }
}

/// A censer in the world.
pub struct LiveCenser {
    pub id: String,
    center: Vec3,
    radius_m: f32,
    lid: EntityId,
    smoke: Vec<FxVolumeId>,
    /// 0 quiet, 1 smouldering, 2 open.
    stage: u8,
}

impl LiveCenser {
    /// Once a frame. The sound that begins now, if one does.
    pub fn sync(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        let near = world.camera().eye().distance(self.center) < NEAR_M;
        let stage = match phase {
            _ if !near => 0,
            HazardPhase::Dormant => 0,
            HazardPhase::Warning(_) => 1,
            HazardPhase::Active(_) => 2,
        };
        let [lies, smoulders] = if near { breath(phase) } else { [0.; 2] };
        if near {
            // It rattles on its rim, then stands open.
            let rattle = if stage == 1 { (time * 31.).sin().max(0.) * 0.022 * smoulders } else { 0. };
            let c = self.center;
            world.set_place(self.lid, Place::new(c.x, c.y + RIM_M + rattle + LIFT_M * lies, c.z).with_roll_deg(rattle * 180.))?;
        }
        self.cloud(world, [lies, smoulders], time)?;
        if stage == self.stage {
            return Ok(None);
        }
        let begun = stage > self.stage;
        self.stage = stage;
        let name = if stage == 2 { "puff_burst" } else { "steam_hiss" };
        Ok(begun.then_some((name, self.center + Y)))
    }

    /// The thread out of the lid, and the bank on the floor: where it lies, it harms.
    fn cloud(&mut self, world: &mut World, [lies, smoulders]: [f32; 2], time: f32) -> EngineResult<()> {
        if lies.max(smoulders) <= 0.01 {
            for id in self.smoke.drain(..) {
                world.fx_volumes_mut().remove(id);
            }
            return Ok(());
        }
        let blight = rgb(148, 128, 164);
        let sway = Vec3::new((time * 0.9).sin(), 0., (time * 1.2).cos()) * 0.05;
        let high = 0.35 + 0.8 * smoulders;
        let thread = FxVolume::smoke(self.center + sway + Y * (RIM_M + high * 0.5 + 0.1), 0.12 + 0.12 * smoulders, blight)
            .capsule(Vec3::NEG_Y, high)
            .taper(0.3)
            .flow(Y * (0.7 + 0.8 * smoulders))
            .density(0.3 + 0.3 * smoulders)
            .detail(2.)
            .erosion(0.55)
            .opacity((0.25 + 0.4 * smoulders).min(0.65))
            .seed(7);
        let bank = FxVolume::smoke(self.center + Y * 0.45, self.radius_m * (0.25 + 0.8 * lies), blight)
            .flow(Vec3::new(sway.x, 0.12, sway.z) * 4.)
            .density(0.34 * lies)
            .erosion(0.5)
            .opacity((0.72 * lies).min(0.72))
            .seed(9);
        for (i, v) in [thread, bank].into_iter().enumerate() {
            match self.smoke.get(i) {
                Some(id) => world.fx_volumes_mut().set(*id, v)?,
                None => self.smoke.push(world.fx_volumes_mut().spawn(v)?),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cloud_lies_only_while_it_harms_and_the_lid_smoulders_before() {
        assert_eq!(breath(HazardPhase::Dormant)[0], 0.);
        assert_eq!(breath(HazardPhase::Warning(1.))[0], 0.);
        assert!(breath(HazardPhase::Warning(0.9))[1] > 2. * breath(HazardPhase::Warning(0.1))[1]);
        assert!(breath(HazardPhase::Active(0.4))[0] > 0.99 && breath(HazardPhase::Active(1.))[0] < 0.01);
    }
}
