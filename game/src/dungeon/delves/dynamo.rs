//! The hoist downstairs is the same casting visible on the Cinderwick roofs.
//! Twelve glass hour marks still burn on its stopped wheel. The axle and twin
//! feed pipes enter rock overhead, leaving the full fighting floor open.
use super::DelvePlan;
use crate::towns::landmarks::{beam, flywheel};
use engine::prelude::*;
use solvane_areas::dungeon::DelveArchetype;
use std::f32::consts::TAU;

pub(super) const RADIUS: f32 = 1.84;
pub(super) const HEIGHT: f32 = 4.82;
pub(super) const SHAFT: f32 = 11.;

pub(super) fn anchor(plan: &DelvePlan) -> Place {
    let hall = &plan.rooms[plan.graph.goal];
    let (s, c) = hall.yaw_deg.to_radians().sin_cos();
    let [x, y, z] = hall.center;
    Place::new(x + s * 2.15, y + HEIGHT, z + c * 2.15).with_yaw_deg(hall.yaw_deg)
}

pub(super) fn prepare(
    plan: &DelvePlan,
    scenery: &mut Vec<(PreparedMesh, Place)>,
    lamps: &mut Vec<Lamp>,
) -> EngineResult<()> {
    if plan.archetype != DelveArchetype::Dynamo {
        return Ok(());
    }
    let place = anchor(plan);
    let mut art = flywheel(RADIUS)?;
    let mut frame = Mesh::new();
    let mut glass = Mesh::new();
    let bronze = rgb(178, 101, 57);
    let oxide = rgb(59, 139, 131);
    let iron = rgb(81, 65, 53);
    let amber = rgb(255, 164, 71);
    let mut drum = |p, axis, r, length, tint| {
        frame.append_translated(&Mesh::cylinder(p, axis, r, length, 12, tint)?, Vec3::ZERO)
    };
    drum(Vec3::Z * (SHAFT / 2.), Vec3::Z, 0.23, SHAFT, iron)?;
    for z in [0.65, 2.5, 5.] {
        drum(Vec3::Z * z, Vec3::Z, 0.42, 0.4, bronze)?;
    }
    for side in [-1., 1.] {
        let x = side * 2.65;
        drum(Vec3::new(x / 2., 0., 0.65), Vec3::X, 0.14, 2.65, oxide)?;
        drum(Vec3::new(x, 2., 0.65), Vec3::Y, 0.23, 4.5, bronze)?;
        for h in [0., 0.42, 1.84, 2.25] {
            drum(Vec3::new(x, h, 0.65), Vec3::Y, 0.3, 0.14, iron)?;
        }
    }
    for side in [-1., 1.] {
        beam(
            &mut frame,
            Vec3::Z * 0.65,
            Vec3::new(side * 2.65, 2., 0.65),
            0.16,
            iron,
        )?;
    }
    for i in 0..12 {
        let (s, c) = (TAU * i as f32 / 12.).sin_cos();
        let mark = Vec3::new(s, c, 0.) * (0.96 * RADIUS) - Vec3::Z * 0.155;
        let r = if i % 3 == 0 { 0.095 } else { 0.052 };
        glass.append_translated(
            &Mesh::cylinder(mark, Vec3::Z, r, 0.08, 8, amber)?,
            Vec3::ZERO,
        )?;
    }
    frame.set_surface_material(SurfaceMaterial {
        roughness: 0.62,
        metallic: 0.52,
        ..SurfaceMaterial::METAL.with_variation(71., 3.5)
    });
    glass.set_surface_material(SurfaceMaterial {
        emission: 2.4,
        ..SurfaceMaterial::GLOWING
    });
    art.append_translated(&frame, Vec3::ZERO)?;
    art.append_translated(&glass, Vec3::ZERO)?;
    scenery.push((art.prepare(), place));
    let at = place
        .to_matrix()
        .transform_point3(Vec3::new(0., -0.5, -1.65));
    lamps.push(Lamp::point(at, amber, 2.35, 6.5).shadows(false));
    Ok(())
}
