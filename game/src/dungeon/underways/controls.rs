//! Survey marks and the signal mechanism. Keep the two-colour diversion
//! legible both here and at the surface bell after saving or rejoining.
use super::{
    fixtures::*,
    glow, place,
    sluice::{brass, bronze, patina},
    Y, Z,
};
use crate::{host::Host, towns::landmarks::beam};
use engine::prelude::*;
use std::f32::consts::TAU;

const X: Vec3 = Vec3::X;
fn copper() -> Color {
    rgb(232, 119, 38)
}
fn water() -> Color {
    rgb(38, 204, 194)
}

#[derive(engine_shelf::Keep)]
pub(super) struct Plan(Vec<(PreparedMesh, Vec3, Motion)>);
pub(super) struct Scene(Vec<Moving>);

struct Moving {
    id: EntityId,
    base: Vec3,
    motion: Motion,
    last: f32,
}

#[derive(Clone, Copy, engine_shelf::Keep)]
enum Motion {
    Still,
    Stroke,
    Relief(&'static str),
    Bloom,
}

fn disk(m: &mut Mesh, p: Vec3, axis: Vec3, r: f32, h: f32, col: Color) -> EngineResult<()> {
    m.append_translated(&Mesh::cylinder(p, axis, r, h, 16, col)?, Vec3::ZERO)
}

impl Plan {
    fn add(&mut self, mesh: Mesh, p: Vec3, motion: Motion) {
        self.0.push((mesh.prepare(), p, motion));
    }

    pub(super) fn prepare() -> EngineResult<Self> {
        let mut plan = Plan(Vec::new());
        plan.flower()?;
        plan.landing()?;
        plan.shutter()?;
        for (at, id, dye) in [
            (FLUMES_AT, FLUMES, copper()),
            (GROWERS_AT, GROWERS, water()),
        ] {
            plan.valve(Vec3::from_array(at), id, dye)?;
        }
        Ok(plan)
    }

    fn flower(&mut self) -> EngineResult<()> {
        let mut stem = Mesh::new();
        for (h, r) in [(0.01, 0.42), (0.14, 0.31), (0.21, 0.23)] {
            disk(&mut stem, Y * h, Y, r, 0.17, patina())?;
        }
        beam(&mut stem, Y * 0.26, Y * 0.92, 0.125, rgb(122, 194, 71))?;
        let mut flower = Mesh::ball(Vec3::ZERO, 0.13, rgb(255, 199, 67))?;
        for i in 0..8 {
            let (s, c) = (TAU * i as f32 / 8.).sin_cos();
            let d = X * c + Z * s;
            beam(&mut stem, Y * 0.33, Y * 0.62 + d * 0.31, 0.085, patina())?;
            let petal = d * 0.24 + Y * 0.17;
            beam(&mut flower, Vec3::ZERO, petal, 0.107, water())?;
            flower.append_translated(&Mesh::ball(petal, 0.079, rgb(153, 255, 194))?, Vec3::ZERO)?;
        }
        flower.set_surface_material(glow(1.7));
        let p = Vec3::from_array(BLOOM_AT);
        self.add(stem, p, Motion::Still);
        self.add(flower, p + Y * 0.91, Motion::Bloom);
        Ok(())
    }

    fn landing(&mut self) -> EngineResult<()> {
        // A pair of strokes on both faces of the bollard mark landing II.
        let mut m = Mesh::new();
        for (h, r, d) in [(0.07, 0.38, 0.31), (0.53, 0.16, 0.96), (1., 0.27, 0.12)] {
            disk(&mut m, Y * h, Y, r, d, patina())?;
        }
        m.add_box(Y * 1.25, [0.58, 0.44, 0.19], bronze())?;
        for side in [-1., 1.] {
            m.add_box(Y * 1.25 + X * side * 0.09, [0.048, 0.28, 0.215], brass())?;
            disk(&mut m, Y * 0.79 + X * side * 0.19, Z, 0.102, 0.34, brass())?;
        }
        self.add(m, FERRY_AT.into(), Motion::Still);
        Ok(())
    }

    fn shutter(&mut self) -> EngineResult<()> {
        // The stuck vanes cover one side of the arch, leaving the central
        // line to the parapet open even before the keeper gets help.
        let mut m = Mesh::new();
        for side in [-1., 1.] {
            m.add_box(Z * side * 0.48, [0.096, 2.77, 0.098], bronze())?;
            for i in -3..=3 {
                disk(
                    &mut m,
                    Z * side * 0.5 + Y * (i as f32 * 0.39),
                    Z,
                    0.058,
                    0.12,
                    brass(),
                )?;
            }
        }
        for i in -3..=3 {
            m.add_box(Y * (i as f32 * 0.39), [0.065, 0.255, 0.93], brass())?;
        }
        self.add(m, shutter_centre(), Motion::Stroke);
        Ok(())
    }

    fn valve(&mut self, p: Vec3, id: &'static str, dye: Color) -> EngineResult<()> {
        let mut stand = Mesh::new();
        disk(&mut stand, Y * 0.08, Y, 0.39, 0.32, patina())?;
        disk(&mut stand, Y * 0.64, Y, 0.19, 1.12, bronze())?;
        for h in [0.26, 0.45, 0.92, 1.16] {
            disk(&mut stand, Y * h, Y, 0.247, 0.098, dye)?;
        }
        let bearing = Y * 1.2;
        disk(&mut stand, bearing, Z, 0.17, 0.45, patina())?;
        self.add(stand, p, Motion::Still);
        let mut wheel = Mesh::new();
        for i in 0..16 {
            let rim = |i: usize| {
                let (s, c) = (TAU * i as f32 / 16.).sin_cos();
                (X * c + Y * s) * 0.46
            };
            beam(&mut wheel, rim(i), rim(i + 1), 0.079, dye)?;
            if i % 4 == 0 {
                beam(&mut wheel, Vec3::ZERO, rim(i), 0.044, brass())?;
            }
        }
        disk(&mut wheel, Vec3::ZERO, Z, 0.11, 0.115, brass())?;
        disk(&mut wheel, Y * 0.456 + Z * 0.068, Z, 0.057, 0.21, bronze())?;
        self.add(wheel, p + bearing + Z * 0.25, Motion::Relief(id));
        Ok(())
    }

    pub(super) fn spawn(
        self,
        world: &mut World,
        entities: &mut Vec<EntityId>,
    ) -> EngineResult<Scene> {
        let mut items = Vec::new();
        for (mesh, p, motion) in self.0 {
            let id = world.place_prepared(mesh, place(p))?;
            entities.push(id);
            if !matches!(motion, Motion::Still) {
                items.push(Moving {
                    id,
                    base: p,
                    motion,
                    last: 0.,
                });
            }
        }
        Ok(Scene(items))
    }
}

impl Scene {
    pub(super) fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        let eye = world.camera().eye();
        for item in &mut self.0 {
            let p = item.base;
            if eye.distance_squared(p) > 80. * 80. {
                continue;
            }
            let value = match item.motion {
                Motion::Still => continue,
                Motion::Bloom => (host.time_s() * 2.).sin() * 9.,
                Motion::Stroke => {
                    if host.mechanism_open(SHUTTER) {
                        if host.mechanism_open(HEART) {
                            1.
                        } else {
                            let t = host.time_s().rem_euclid(5.);
                            ((t - 0.44).abs().min((t - 1.6).abs()) * 3.).min(1.)
                        }
                    } else {
                        0.
                    }
                }
                Motion::Relief(key) => {
                    if host.mechanism_open(key) {
                        135.
                    } else {
                        0.
                    }
                }
            };
            // Static valves and a resting shutter leave the world transform alone.
            if value == item.last {
                continue;
            }
            let pose = match item.motion {
                Motion::Still => continue,
                Motion::Bloom => place(p).with_yaw_deg(value),
                Motion::Stroke => place(p + Z * value * 1.12),
                Motion::Relief(_) => place(p).with_roll_deg(value),
            };
            world.set_place(item.id, pose)?;
            item.last = value;
        }
        Ok(())
    }
}
