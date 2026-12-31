//! The last run of the signal bridge. The same Crossing supplies the
//! floor to the tower, the keeper, the host and the local walker.
use super::{bad, place, weather, Y, Z};
use crate::towns::landmarks::beam;
use engine::prelude::*;
use solvane_areas::dungeon::Crossing;
use solvane_base::flat;

pub(in crate::dungeon) fn build(
    span: &Crossing,
    batches: &mut Vec<(PreparedMesh, Vec<Place>)>,
    solids: &mut Vec<(Place, Vec3)>,
) -> EngineResult<()> {
    let a = Vec3::from_array(span.from);
    let b = Vec3::from_array(span.to);
    if b.x <= a.x || b.z != a.z {
        return Err(bad("The signal bridge must face the eastern window"));
    }
    let centre = (a + b) * 0.5;
    let x = Vec3::X;
    let half = span.width_m * 0.5;
    let len = span.length();
    let mut m = Mesh::new();
    let slate = rgb(80, 95, 106);
    let brass = rgb(194, 136, 65);
    let stone = rgb(214, 201, 168);
    let mut stop = |p: Vec3, size: Vec3| solids.push((place(centre + p), size * 0.5));
    let bed = Vec3::new(len, 0.82, span.width_m);
    m.add_box(-Y * 0.46, bed, slate)?;
    stop(-Y * 0.41, bed);
    let bays = (len / 2.).ceil() as usize;
    let stride = len / bays as f32;
    for i in 0..bays {
        let p = x * ((i as f32 + 0.5) * stride - len * 0.5);
        let shade = if i % 2 == 0 {
            stone
        } else {
            rgb(185, 173, 149)
        };
        m.add_box(p - Y * 0.04, [stride - 0.018, 0.08, span.width_m + 0.04], shade)?;
        for side in [-1., 1.] {
            let at = p + Z * side * (half - 0.15);
            m.add_box(at + Y * 0.58, [0.25, 1.22, 0.25], slate)?;
            m.add_box(at + Y * 1.17, [0.32, 0.12, 0.32], brass)?;
            m.add_box(at - Y * 0.92, [0.46, 0.7, 0.48], slate)?;
            if i % 2 == 1 {
                beam(
                    &mut m,
                    at - Y * 1.14,
                    at - Y * 4.3 - Z * side * 1.4,
                    0.28,
                    slate,
                )?;
            }
        }
    }
    for side in [-1., 1.] {
        let edge = Z * side * (half - 0.15);
        for h in [0.18, 0.63, 1.12] {
            m.add_box(edge + Y * h, [len, 0.115, 0.17], brass)?;
        }
        m.add_box(edge - Y * 4.27 - Z * side * 1.4, [len, 0.4, 0.46], slate)?;
        stop(edge + Y * 0.92, Vec3::new(len, 1.84, 0.3));
    }
    // Remain behind the stone sill, including at the two outer jambs.
    let sill = b - centre - x * 0.095;
    stop(sill + Y * 1.5, Vec3::new(0.25, 3., span.width_m));
    m.add_box(sill + Y * 0.285, [0.41, 0.57, span.width_m], slate)?;
    m.add_box(sill + Y * 0.58, [0.48, 0.09, span.width_m + 0.04], brass)?;
    weather::metal().apply_scaled(&mut m, 1.4)?;
    batches.push((m.prepare(), vec![place(centre)]));
    Ok(())
}

/// Catch the lamp on an inlaid brass lip. The shelf stands on the floor,
/// with a flat run-up on the east side and an ordinary drop back down.
pub(in crate::dungeon) fn shelf(
    span: &Crossing,
    batches: &mut Vec<(PreparedMesh, Vec<Place>)>,
    solids: &mut Vec<(Place, Vec3)>,
) -> EngineResult<()> {
    let a = Vec3::from_array(span.from);
    let b = Vec3::from_array(span.to);
    let origin = (a + b) * 0.5;
    let length = span.length();
    let pose = place(origin).with_yaw_deg(flat::yaw_along_x(b - a));
    let mut m = Mesh::new();
    let rust = rgb(130, 91, 61);
    let gold = rgb(249, 183, 62);
    let size = Vec3::new(length, 2.18, span.width_m);
    m.add_box(-Y * size.y * 0.5, size, rgb(116, 112, 108))?;
    solids.push((
        Place {
            position: origin - Y * size.y * 0.5,
            ..pose
        },
        size * 0.5,
    ));
    for i in 0..=8 {
        let p = Vec3::X * (length * 0.5) + Z * ((i as f32 - 4.) * span.width_m / 8.);
        m.add_box(p - Y * 0.96, [0.13, 1.87, 0.12], rust)?;
        for j in 0..=4 {
            let at = p - Y * (0.2 + 0.36 * j as f32);
            m.append_translated(&Mesh::ball(at, 0.084, gold)?, Vec3::ZERO)?;
        }
    }
    m.add_box(
        Vec3::X * (length * 0.5) - Y * 0.052,
        [0.22, 0.144, span.width_m + 0.1],
        gold,
    )?;
    for side in [-1., 1.] {
        let end = Z * side * (span.width_m * 0.5);
        m.add_box(end - Y * 0.07, [length - 0.04, 0.16, 0.09], rust)?;
        // Riveted plates down the long sides, a strap over every seam.
        for i in 0..=(length / 1.5) as usize {
            let foot = end + Vec3::X * (i as f32 * 1.5 - length * 0.5 + 0.1);
            m.add_box(foot - Y * 1.12, [0.15, 1.96, 0.1], rust)?;
            for j in 0..5 {
                m.append_translated(&Mesh::ball(foot + Z * side * 0.05 - Y * (0.3 + 0.4 * j as f32), 0.05, gold)?, Vec3::ZERO)?;
            }
        }
    }
    weather::metal().apply_scaled(&mut m, 1.4)?;
    batches.push((m.prepare(), vec![pose]));
    Ok(())
}
