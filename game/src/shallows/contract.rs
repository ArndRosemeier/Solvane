//! The shells open towards +Z, back towards the beach. The book stays
//! visible for other swimmers while each reader takes an impression.
use engine::prelude::*;
use std::f32::consts::TAU;

pub(super) const COVER_Y: f32 = 0.545;

pub(super) fn model() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    valve(&mut m, false)?;
    valve(&mut m, true)?;
    for i in 0..13 {
        let a = TAU * i as f32 / 13.;
        let p = Vec3::new(0.48 * a.cos(), 0.235, 0.36 * a.sin());
        m.append_translated(&Mesh::ball(p, 0.144, rgb(161, 98, 163))?, Vec3::ZERO)?;
    }
    let gold = rgb(252, 183, 62);
    let hide = rgb(117, 54, 29);
    let (s, c) = 0.54_f32.sin_cos();
    let axes = [Vec3::X, Vec3::new(0., c, -s), Vec3::new(0., s, c)];
    let mut piece = |x: f32, y: f32, z: f32, w, h, d, colour| {
        let p = Vec3::Y * COVER_Y + axes[0] * x + axes[1] * y + axes[2] * z;
        crate::dungeon::add_turned_box(&mut m, p, axes, Vec3::new(w, h, d) * 0.5, colour)
    };
    piece(0., 0., 0., 0.43, 0.57, 0.078, rgb(222, 196, 132))?;
    for side in [-1., 1.] {
        piece(0., 0., side * 0.049, 0.46, 0.60, 0.023, hide)?;
        for end in [-1., 1.] {
            piece(side * 0.19, end * 0.26, 0.064, 0.09, 0.09, 0.023, gold)?;
        }
    }
    piece(-0.219, 0., 0., 0.04, 0.59, 0.14, rgb(79, 35, 18))?;
    piece(0., 0., 0.066, 0.475, 0.047, 0.025, rgb(166, 86, 39))?;
    piece(0.09, 0., 0.082, 0.085, 0.075, 0.029, gold)?;
    Ok(m)
}

/// Ribbed fans with thickness. The top curves back towards the hinge.
fn valve(m: &mut Mesh, upper: bool) -> EngineResult<()> {
    let point = |angle: f32, t: f32, inside: bool| {
        let rib = (angle * 14.).cos();
        let r = t * (1. + 0.04 * rib);
        let x = angle.sin() * r * 0.75;
        let z = (angle.cos() * 0.55 + 0.51) * r;
        let depth = 0.23 * (1. - t * t) + 0.036 * rib * t - if inside { 0.05 } else { 0. };
        let hinge = Vec3::new(0., 0.19, -0.5);
        // Keep the bottom of the bowl in the sand, its rim above it.
        hinge
            + if upper {
                Vec3::new(x, z * 0.94, z * 0.27 - depth)
            } else {
                Vec3::new(x, z * 0.13 - depth, z)
            }
    };
    let mut prev = Vec::new();
    for i in 0..=84 {
        let a = i as f32 * TAU / 84.;
        let mut row = Vec::new();
        for j in 0..=13 {
            let inside = j >= 7;
            let t = if inside { 13 - j } else { j } as f32 / 6.;
            let id = m.add_point(point(a, t, inside))?;
            let tint = if j == 6 || j == 7 {
                rgb(255, 227, 163)
            } else if inside {
                rgb(226, 187, 200)
            } else {
                rgb(97, 90, 75).lerp(rgb(227, 196, 151), t * (0.72 + 0.26 * (a * 14.).cos()))
            };
            m.set_point_color(id, tint)?;
            row.push(id);
        }
        if i > 0 {
            for j in 0..13 {
                let [a, b, c, d] = [prev[j], row[j], row[j + 1], prev[j + 1]];
                let (b, d) = if upper { (d, b) } else { (b, d) };
                if j != (if upper { 12 } else { 0 }) {
                    m.add_triangle(a, b, c)?;
                }
                if j != (if upper { 0 } else { 12 }) {
                    m.add_triangle(a, c, d)?;
                }
            }
        }
        prev = row;
    }
    Ok(())
}
