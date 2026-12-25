//! The hoist downstairs is the same casting visible on the Cinderwick roofs.
//! Twelve glass hour marks still burn on its stopped wheel. The axle and twin
//! feed pipes enter rock overhead, leaving the full fighting floor open.
use super::DelvePlan;
use crate::towns::landmarks::{beam, flywheel};
use engine::masonry::masonry_box;
use engine::prelude::*;
use solvane_areas::dungeon::DelveArchetype;
use solvane_base::flat;
use std::f32::consts::TAU;

pub(super) const RADIUS: f32 = 1.84;
pub(super) const HEIGHT: f32 = 4.82;
pub(super) const SHAFT: f32 = 11.;

pub(super) fn anchor(plan: &DelvePlan) -> Place {
    let hall = &plan.rooms[plan.graph.goal];
    let [s, c] = flat::toward(hall.yaw_deg);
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
    let bronze = rgb(179, 112, 78);
    let oxide = rgb(73, 161, 147);
    let iron = rgb(88, 82, 77);
    let amber = rgb(222, 164, 86);
    // Chipped beam pockets descend from the vault. Each stepped corbel
    // transfers the load from the iron bearer into the rear wall.
    let mut stone = Mesh::new();
    let cut = super::delve_masonry_cut();
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let x = side * 3.5;
        for (j, (base, width, height, front, back)) in [
            (-1.48, 1.05, 0.62, 3.8, SHAFT),
            (-0.86, 1.34, 0.58, 2.4, SHAFT),
            (-0.28, 1.62, 0.42, 1.4, SHAFT),
            (0.14, 1.21, 4.1, 1.8, 4.),
        ]
        .into_iter()
        .enumerate()
        {
            stone.append_translated(
                &masonry_box(
                    Vec3::new(width, height, back - front),
                    &cut,
                    (i * 13 + j) as u32,
                )?,
                Vec3::new(x, base, (front + back) * 0.5),
            )?;
        }
    }
    texture_layer(MedievalLayer::Blockwork).apply_triplanar(&mut stone)?;
    stone.set_growth(Growth {
        moss: 0.22,
        lichen: 0.26,
        stains: 0.62,
    })?;
    let mut stone_place = place;
    stone_place.tint = rgb(138, 150, 146);
    scenery.push((stone.prepare(), stone_place));

    let mut drum = |p, axis, r, length, tint| {
        frame.append_translated(&Mesh::cylinder(p, axis, r, length, 12, tint)?, Vec3::ZERO)
    };
    drum(Vec3::Z * (SHAFT / 2.), Vec3::Z, 0.36, SHAFT, iron)?;
    for z in [0.65, 2.5, 5.0] {
        drum(Vec3::Z * z, Vec3::Z, 0.59, 0.4, bronze)?;
        drum(Vec3::Z * (z + 0.18), Vec3::Z, 0.64, 0.095, oxide)?;
    }
    // A feed trunk runs wall to wall behind the stopped clock. Each tee
    // sends a riser into the roof and carries a bolted inspection cover.
    const Z: f32 = 0.72;
    drum(Vec3::Z * Z, Vec3::X, 0.224, 24.5, oxide)?;
    for side in [-1., 1.] {
        let x = side * 2.65;
        drum(Vec3::new(x, 2.1, Z), Vec3::Y, 0.26, 4.2, oxide)?;
        drum(Vec3::new(x, 1.15, Z), Vec3::Y, 0.28, 1.24, bronze)?;
        for h in [0.51, 0.68, 1.79, 2.19] {
            drum(Vec3::new(x, h, Z), Vec3::Y, 0.35, 0.11, iron)?;
        }
        for (i, span) in [2.16, 3.19, 3.61, 5.6, 6.85, 8.3].into_iter().enumerate() {
            let tint = if i % 2 == 0 { bronze } else { iron };
            drum(Vec3::new(side * span, 0., Z), Vec3::X, 0.30, 0.19, tint)?;
        }
        drum(Vec3::new(x, 0., Z), Vec3::Z, 0.39, 0.8, iron)?;
        drum(Vec3::new(x, 0., Z - 0.35), Vec3::Z, 0.46, 0.16, bronze)?;
        drum(Vec3::new(x, 0., Z - 0.45), Vec3::Z, 0.29, 0.14, oxide)?;
        for i in 0..8 {
            let (s, c) = (TAU * i as f32 / 8.).sin_cos();
            drum(
                Vec3::new(x + 0.375 * s, 0.375 * c, Z - 0.45),
                Vec3::Z,
                0.047,
                0.1,
                iron,
            )?;
        }
    }
    // Axle cradle and outriggers. All the steelwork stays higher than
    // the bottom rim so a returning party can pass underneath either side.
    beam(
        &mut frame,
        Vec3::new(-4., -0.5, 1.48),
        Vec3::new(4., -0.5, 1.48),
        0.36,
        iron,
    )?;
    for side in [-1., 1.] {
        let shoe = Vec3::new(side * 3.5, -0.5, 1.48);
        beam(
            &mut frame,
            shoe,
            Vec3::new(side * 3.5, -0.5, 3.7),
            0.4,
            iron,
        )?;
        beam(
            &mut frame,
            shoe,
            Vec3::new(side * 3.5, 1.55, 2.21),
            0.24,
            bronze,
        )?;
        beam(
            &mut frame,
            shoe,
            Vec3::new(side * 5.6, -0.18, Z),
            0.21,
            iron,
        )?;
        beam(&mut frame, shoe, Vec3::new(side * 2.65, 0., Z), 0.23, iron)?;
        beam(
            &mut frame,
            Vec3::Z * 0.65,
            Vec3::new(side * 2.65, 1.79, Z),
            0.18,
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
        emission: 0.85,
        ..SurfaceMaterial::GLOWING
    });
    art.append_translated(&frame, Vec3::ZERO)?;
    art.append_translated(&glass, Vec3::ZERO)?;
    art.set_material_maps(texture_layer(MedievalLayer::Iron).material_maps())?;
    art.set_growth(Growth {
        moss: 0.,
        lichen: 0.08,
        stains: 0.49,
    })?;
    scenery.push((art.prepare(), place));
    let at = place
        .to_matrix()
        .transform_point3(Vec3::new(0., -0.5, -1.65));
    lamps.push(Lamp::point(at, rgb(235, 206, 168), 0.86, 5.25).shadows(false));
    Ok(())
}
