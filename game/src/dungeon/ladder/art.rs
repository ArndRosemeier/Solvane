//! Metal fittings are prepared with the other salt-weathered cave dressing.
//! A raised grating marks the storm drain. Inside the inn, the planked door
//! carries its brass bolt on the underside where the climber can reach it.
use super::{pose, Prepared, TownEntry, LID_HALF, RAIL_INSET};
use crate::dungeon::weather;
use engine::prelude::*;

pub(in crate::dungeon) fn prepare(
    e: &TownEntry,
    surfaces: &mut Vec<(PreparedMesh, Place)>,
    lamps: &mut Vec<Lamp>,
) -> EngineResult<Prepared> {
    let v = Vec3::new;
    let (w, d, h) = (e.width_m, e.depth_m, e.drop_m);
    let z = d * 0.5 - RAIL_INSET;
    let iron = rgb(74, 80, 83);
    let copper = rgb(191, 110, 53);
    let brass = rgb(248, 179, 78);
    let mut metal = Mesh::new();
    let mut cover = Mesh::new();
    let steps = (h / 0.31).ceil() as usize;
    for i in 0..steps {
        let y = -(i as f32 + 0.6) * h / steps as f32;
        let rung = Mesh::cylinder(
            v(0., y, z),
            Vec3::X,
            0.034,
            1.02,
            8,
            if i % 5 == 0 { brass } else { copper },
        )?;
        metal.append_translated(&rung, Vec3::ZERO)?;
    }
    for sign in [-1., 1.] {
        let x = sign * 0.47;
        metal.add_box(v(x, -h * 0.5, z), v(0.095, h, 0.105), iron)?;
        for i in (0..steps).step_by(5) {
            let at = v(x, -(i as f32 + 0.6) * h / steps as f32, z);
            metal.add_box(at + Vec3::Z * 0.1, v(0.14, 0.13, 0.33), copper)?;
            metal.add_box(at - Vec3::Z * 0.07, Vec3::splat(0.055), brass)?;
        }
        // The hinge plates and their rivets wrap both faces of the lid.
        metal.add_box(
            v(sign * (0.5 * w + 0.05), -0.035, 0.),
            v(0.12, 0.1, d + 0.2),
            iron,
        )?;
        metal.add_box(
            v(0., -0.035, sign * (0.5 * d + 0.05)),
            v(w, 0.1, 0.12),
            copper,
        )?;
        let strap = sign * 0.34 * d;
        cover.add_box(v(0., 0., strap), v(w, 2. * LID_HALF, 0.14), iron)?;
        for j in -2..=2 {
            cover.add_box(
                v(j as f32 * w * 0.22, 0., strap),
                v(0.053, 0.15, 0.053),
                brass,
            )?;
        }
        let hinge = Mesh::cylinder(v(-0.5 * w, -0.04, strap), Vec3::Z, 0.092, 0.25, 10, copper)?;
        metal.append_translated(&hinge, Vec3::ZERO)?;
    }
    let inn = e.building.is_some();
    let bars = if inn { 8 } else { 14 };
    for i in 0..bars {
        let x = ((i as f32 + 0.5) / bars as f32 - 0.5) * w;
        let width = if inn { w / bars as f32 - 0.004 } else { 0.075 };
        let tint = if inn {
            rgb(157 + (i % 3) * 11, 94, 48)
        } else {
            iron
        };
        cover.add_box(v(x, 0., 0.), v(width, 0.115, d), tint)?;
    }
    if inn {
        // A bolt across the bottom and a large pull, visible from below.
        cover.add_box(v(0.29 * w, -0.105, 0.), v(w * 0.42, 0.085, 0.10), brass)?;
        for x in [0.19, 0.37] {
            cover.add_box(v(x * w, -0.115, 0.), v(0.08, 0.13, 0.19), iron)?;
        }
        cover.add_box(v(0.29 * w, -0.19, 0.), v(0.065, 0.19, 0.065), brass)?;
        weather::wood().apply_triplanar(&mut cover)?;
    } else {
        for x in [-0.46, 0., 0.46] {
            cover.add_box(v(x * w, 0., 0.), v(0.12, 0.12, d), copper)?;
        }
        cover.add_box(Vec3::ZERO, v(w, 0.124, 0.11), iron)?;
        weather::metal().apply_triplanar(&mut cover)?;
    }
    for y in [-1.25, -h + 2.4] {
        let at = v(w * 0.5 - 0.19, y, z - 0.26);
        metal.add_box(at, v(0.23, 0.36, 0.24), brass)?;
        metal.add_box(at + v(0.09, 0.2, 0.), v(0.43, 0.07, 0.32), iron)?;
        let p = pose(e, at.x - 0.25, at.y, at.z).position;
        lamps.push(Lamp::point(p, rgb(255, 164, 67), 66., 9.));
    }
    weather::metal().apply_triplanar(&mut metal)?;
    surfaces.push((metal.prepare(), pose(e, 0., 0., 0.)));
    Ok(Prepared {
        entry: e.clone(),
        cover: cover.prepare(),
    })
}
