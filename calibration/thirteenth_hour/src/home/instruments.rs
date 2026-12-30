//! Her music and her painting: a harpsichord with a painted lid, a harp, an
//! easel with a room on it that stands on its head, and what is stacked round them.
use super::kit::{bar, block, chance, cherry, gilding, knob, paint, picture, shade, slab, turned, walnut, wire, Kit};
use super::{Files, Made, Make};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The harpsichord's outline seen from above: the keys at +Z, a long tail,
/// the bent side to the right.
fn outline() -> Vec<Vec2> {
    let mut out = vec![Vec2::new(-0.46, 0.95), Vec2::new(0.46, 0.95), Vec2::new(0.46, 0.35)];
    out.extend((1..=12).map(|i| {
        let t = i as f32 / 12.;
        Vec2::new(0.46 - 0.72 * (t * PI * 0.5).sin().powf(1.25), 0.35 - 1.55 * t)
    }));
    out.push(Vec2::new(-0.46, -1.2));
    out
}

/// A board of that outline between two heights, tilted about the straight side.
fn board(m: &mut Mesh, low: f32, high: f32, grow: f32, turn: impl Fn(Vec3) -> Vec3, color: Color) -> EngineResult<()> {
    let ring: Vec<Vec2> = outline()
        .into_iter()
        .map(|p| p + Vec2::new(p.x + 0.1, p.y + 0.1).normalize() * grow)
        .collect();
    let mut rows = vec![];
    // The top and the foot of its side carry points of their own: a sharp edge.
    for y in [low, low, high, high] {
        let row: Vec<_> = ring
            .iter()
            .map(|p| {
                let id = m.add_point(turn(v(p.x, y, p.y)))?;
                m.set_point_color(id, color)?;
                Ok(id)
            })
            .collect::<EngineResult<_>>()?;
        rows.push(row);
    }
    let n = ring.len();
    for i in 0..n {
        let k = (i + 1) % n;
        m.add_quad(rows[1][i], rows[1][k], rows[2][k], rows[2][i])?;
    }
    // Strips between the straight side and the bent one: the outline is not convex.
    let fan = |m: &mut Mesh, row: &[engine::mesh::PointId], up: bool| -> EngineResult<()> {
        let mut tri = |a: usize, b: usize, c: usize| {
            if up { m.add_triangle(row[a], row[b], row[c]) } else { m.add_triangle(row[c], row[b], row[a]) }
        };
        tri(0, 1, 2)?;
        for i in 2..n - 2 {
            tri(0, i, i + 1)?;
        }
        tri(0, n - 2, n - 1)
    };
    fan(m, &rows[3], true)?;
    fan(m, &rows[0], false)
}

pub(super) fn harpsichord(kit: &mut Kit, files: Files<'_>) -> EngineResult<Vec<Mesh>> {
    let case = rgb(40, 74, 70);
    let still = |p: Vec3| p;
    board(&mut kit.fine, 0.68, 0.72, 0.012, still, rgb(196, 146, 74))?;
    board(&mut kit.fine, 0.72, 0.9, 0., still, case)?;
    board(&mut kit.wood, 0.9, 0.905, -0.035, still, rgb(255, 220, 160))?;
    let rim: Vec<_> = outline().iter().chain([&outline()[0]]).map(|p| v(p.x, 0.91, p.y)).collect();
    wire(&mut kit.gilt, &rim, 0.014, gilding())?;
    let low: Vec<_> = rim.iter().map(|p| *p * v(1.012, 0., 1.006) + Vec3::Y * 0.735).collect();
    wire(&mut kit.gilt, &low, 0.009, gilding())?;
    // Keys: long black ones and short white ones, as they were then.
    slab(&mut kit.fine, v(0., 0.79, 1.02), v(0.92, 0.05, 0.2), case)?;
    for i in 0..29 {
        let x = -0.42 + 0.03 * i as f32;
        slab(&mut kit.fine, v(x, 0.825, 1.03), v(0.027, 0.02, 0.17), rgb(44, 36, 34))?;
        if ![2, 6].contains(&(i % 7)) {
            slab(&mut kit.fine, v(x + 0.015, 0.843, 0.985), v(0.014, 0.02, 0.09), rgb(238, 226, 200))?;
        }
    }
    slab(&mut kit.fine, v(0., 0.93, 0.89), v(0.9, 0.09, 0.03), rgb(150, 44, 40))?;
    // Strings over the soundboard, and its rose.
    for i in 0..22 {
        let x = -0.4 + 0.038 * i as f32;
        let end = 0.35 - 1.5 * (1. - ((x + 0.42) / 0.86).clamp(0., 1.)).powf(0.7);
        wire(&mut kit.gilt, &[v(x, 0.925, 0.8), v(x, 0.925, end.min(0.5))], 0.0025, gilding())?;
    }
    // Six turned legs.
    for (x, z) in [(-0.4, 0.85), (0.4, 0.85), (-0.4, 0.), (0.32, 0.05), (-0.38, -1.02), (0., -0.55)] {
        turned(&mut kit.gilt, v(x, 0., z), &[(0., 0.03), (0.03, 0.045), (0.07, 0.02), (0.2, 0.035), (0.42, 0.022), (0.5, 0.045), (0.55, 0.025), (0.69, 0.06)], 10, gilding())?;
    }
    // The lid stands open on its stick, a landscape painted inside it.
    let open = Quat::from_rotation_z(1.0);
    let lift = move |p: Vec3| v(-0.47, 0.92, 0.) + open * (p - v(-0.47, 0.92, 0.));
    board(&mut kit.fine, 0.925, 0.945, 0.01, lift, case)?;
    wire(&mut kit.wood, &[v(0.4, 0.9, 0.1), lift(v(0.1, 0.92, 0.1))], 0.012, walnut())?;
    let q = [(-0.4, 0.86), (0.34, 0.86), (0.34, 0.3), (-0.4, 0.3)].map(|(x, z)| lift(v(x, 0.921, z)));
    let mut lid = picture([q[0], q[1], q[2], q[3]], [0.05, 0.1, 0.95, 0.9], rgb(255, 250, 240))?;
    paint(&mut lid, files, "paint_garden.jpg")?;
    // Music on the desk, and a stool.
    for s in [-1f32, 1.] {
        block(&mut kit.fine, v(s * 0.11, 1.08, 0.83), v(0.21, 0.28, 0.004), Quat::from_rotation_x(-0.3) * Quat::from_rotation_y(s * -0.06), rgb(240, 230, 206))?;
        for k in 0..6 {
            block(&mut kit.fine, v(s * 0.11, 1.17 - 0.036 * k as f32, 0.803 + 0.0114 * k as f32 + 0.0035), v(0.17, 0.006, 0.002), Quat::from_rotation_x(-0.3) * Quat::from_rotation_y(s * -0.06), rgb(70, 60, 72))?;
        }
    }
    turned(&mut kit.wood, v(0.1, 0., 1.62), &[(0., 0.2), (0.04, 0.19), (0.07, 0.05), (0.3, 0.035), (0.42, 0.06), (0.46, 0.19)], 14, cherry())?;
    turned(&mut kit.cloth, v(0.1, 0.45, 1.62), &[(0., 0.2), (0.05, 0.21), (0.09, 0.18), (0.1, 0.05)], 18, rgb(150, 44, 52))?;
    Ok(vec![lid])
}

/// A concert harp, taller than she is.
pub(super) fn harp(kit: &mut Kit) -> EngineResult<()> {
    let g = gilding();
    slab(&mut kit.wood, v(0.1, 0.07, 0.), v(0.75, 0.13, 0.4), cherry())?;
    // The pillar, fluted by its rings, and a crown on it.
    turned(&mut kit.gilt, v(0.42, 0.12, 0.), &[(0., 0.08), (0.06, 0.09), (0.12, 0.05), (0.2, 0.06), (0.24, 0.042), (1.45, 0.036), (1.5, 0.06), (1.56, 0.05), (1.68, 0.1), (1.72, 0.09)], 12, g)?;
    for i in 0..7 {
        let turn = Quat::from_rotation_y(TAU * i as f32 / 7.);
        bar(&mut kit.gilt, &[(v(0.42, 1.82, 0.) + turn * v(0.08, 0., 0.), 0.018), (v(0.42, 1.93, 0.) + turn * v(0.115, 0., 0.), 0.006)], 6, g)?;
    }
    // The sound box leans to the player, the neck swings over in an S.
    let foot = v(0.16, 0.14, 0.);
    let head = v(-0.62, 1.36, 0.);
    bar(&mut kit.wood, &[(foot, 0.17), (foot.lerp(head, 0.5), 0.125), (head, 0.075)], 12, rgb(255, 196, 140))?;
    let neck = |t: f32| {
        let x = -0.62 + 1.04 * t;
        v(x, 1.4 + 0.36 * t - 0.17 * (t * TAU).sin(), 0.)
    };
    let path: Vec<_> = (0..=16).map(|i| (neck(i as f32 / 16.), 0.05)).collect();
    bar(&mut kit.gilt, &path, 9, g)?;
    knob(&mut kit.gilt, neck(0.), 0.085)?;
    for i in 0..27 {
        let t = (i as f32 + 1.) / 28.;
        let a = neck(t) - Vec3::Y * 0.04;
        let b = foot.lerp(head, 1. - t * 0.94) + v(0.08, 0.06, 0.);
        let c = if i % 7 == 0 { rgb(196, 60, 52) } else if i % 7 == 3 { rgb(60, 70, 120) } else { rgb(236, 220, 180) };
        wire(&mut kit.fine, &[a, b.with_z(0.)], 0.0032, c)?;
    }
    Ok(())
}

/// A canvas on its stretcher, or framed, `wide` by `high`, its foot at y 0,
/// leaning back by `lean`.
fn canvas(kit: &mut Kit, files: Files<'_>, name: &str, size: [f32; 2], foot: Vec3, lean: f32, framed: bool) -> EngineResult<Mesh> {
    let [wide, high] = size;
    let turn = Quat::from_rotation_x(-lean);
    let p = |x: f32, y: f32, z: f32| foot + turn * v(x, y, z);
    slab_at(kit, p(0., high * 0.5, -0.012), v(wide, high, 0.022), turn)?;
    if framed {
        for (y, s) in [(0., v(wide + 0.12, 0.09, 0.06)), (high, v(wide + 0.12, 0.09, 0.06))] {
            block(&mut kit.gilt, p(0., y, 0.004), s, turn, gilding())?;
        }
        for x in [-0.5, 0.5] {
            block(&mut kit.gilt, p(x * wide, high * 0.5, 0.002), v(0.09, high, 0.056), turn, gilding())?;
            for y in [0., high] {
                knob(&mut kit.gilt, p(x * wide, y, 0.034), 0.042)?;
            }
        }
    }
    let h = wide * 0.5;
    let q = [p(-h, high, 0.002), p(h, high, 0.002), p(h, 0., 0.002), p(-h, 0., 0.002)];
    let mut m = picture(q, [0., 0., 1., 1.], rgb(255, 255, 255))?;
    paint(&mut m, files, name)?;
    Ok(m)
}

fn slab_at(kit: &mut Kit, mid: Vec3, size: Vec3, turn: Quat) -> EngineResult<()> {
    block(&mut kit.fine, mid, size, turn, rgb(206, 190, 160))
}

/// The easel with the picture she is at.
pub(super) fn easel(kit: &mut Kit, files: Files<'_>) -> EngineResult<Vec<Mesh>> {
    let w = rgb(255, 224, 186);
    for s in [-1f32, 1.] {
        block(&mut kit.wood, v(s * 0.3, 0.98, 0.02), v(0.055, 2.0, 0.035), Quat::from_rotation_z(s * 0.16) * Quat::from_rotation_x(-0.12), w)?;
    }
    block(&mut kit.wood, v(0., 0.92, -0.48), v(0.05, 1.96, 0.035), Quat::from_rotation_x(0.36), w)?;
    slab(&mut kit.wood, v(0., 0.72, 0.13), v(1.0, 0.05, 0.12), w)?;
    slab(&mut kit.wood, v(0., 1.62, -0.03), v(0.5, 0.045, 0.05), w)?;
    // Drips on the ledge, a colour each.
    for i in 0..9u32 {
        let hue = [(196, 60, 52), (60, 110, 160), (230, 180, 70), (70, 130, 90)][i as usize % 4];
        turned(&mut kit.fine, v(-0.42 + 0.1 * i as f32, 0.742, 0.165), &[(0., 0.02 + chance(i) * 0.015), (0.004, 0.01)], 7, shade(hue, i, 0.2))?;
    }
    Ok(vec![canvas(kit, files, "paint_easel.jpg", [0.9, 1.2], v(0., 0.75, 0.13), 0.12, false)?])
}

/// Canvases that lean against each other, one of them framed.
pub(super) fn canvases(kit: &mut Kit, files: Files<'_>) -> EngineResult<Vec<Mesh>> {
    let front = canvas(kit, files, "paint_supper.jpg", [0.72, 0.96], v(0., 0.05, 0.3), 0.24, true)?;
    // Behind it two that only show an edge, and one with its face away.
    for (x, z, w, h) in [(0.28, 0.12, 0.9, 1.15), (-0.2, 0.02, 0.62, 1.32)] {
        let turn = Quat::from_rotation_x(-0.2);
        let mid = v(x, 0.02, z) + turn * v(0., h * 0.5, 0.);
        block(&mut kit.fine, mid, v(w, h, 0.03), turn, rgb(214, 200, 172))?;
        for s in [-0.5f32, 0.5] {
            block(&mut kit.wood, mid + turn * v(s * (w - 0.06), 0., 0.018), v(0.05, h, 0.012), turn, rgb(255, 224, 186))?;
        }
    }
    Ok(vec![front])
}

/// A framed picture that lies with its back on whatever it is put on.
pub(super) fn framed(kit: &mut Kit, files: Files<'_>, name: &str, wide: f32, high: f32) -> EngineResult<Vec<Mesh>> {
    Ok(vec![canvas(kit, files, name, [wide, high], v(0., 0.05, 0.), 0.2, true)?])
}

/// A table of paints: pots, brushes in a jar, a palette, rags, and what missed.
pub(super) fn paints(kit: &mut Kit) -> EngineResult<()> {
    let w = rgb(255, 224, 186);
    slab(&mut kit.wood, v(0., 0.72, 0.), v(0.86, 0.035, 0.52), w)?;
    slab(&mut kit.wood, v(0., 0.3, 0.), v(0.72, 0.025, 0.4), w)?;
    for (x, z) in [(-0.38, -0.21), (0.38, -0.21), (-0.38, 0.21), (0.38, 0.21)] {
        slab(&mut kit.wood, v(x, 0.35, z), v(0.045, 0.7, 0.045), w)?;
    }
    let hues = [(196, 54, 48), (226, 170, 60), (56, 100, 158), (74, 132, 84), (232, 224, 206), (120, 62, 130), (212, 120, 60)];
    for (i, hue) in hues.into_iter().enumerate() {
        let i = i as u32;
        let foot = v(-0.36 + 0.105 * i as f32, 0.738, -0.15 + chance(i) * 0.08);
        turned(&mut kit.fine, foot, &[(0., 0.035), (0.07, 0.038), (0.075, 0.03)], 10, rgb(214, 200, 180))?;
        turned(&mut kit.fine, foot, &[(0.07, 0.029), (0.079, 0.026)], 10, shade(hue, i, 0.1))?;
        // Splashes round the table's feet: a room can be mopped, or painted.
        let a = chance(i + 30) * TAU;
        turned(&mut kit.fine, v(a.cos() * 0.75, 0.002, a.sin() * 0.62), &[(0., 0.035 + chance(i + 9) * 0.06), (0.004, 0.02)], 9, shade(hue, i, 0.1))?;
    }
    turned(&mut kit.fine, v(0.26, 0.738, 0.1), &[(0., 0.05), (0.13, 0.055), (0.135, 0.04)], 12, rgb(94, 130, 140))?;
    for i in 0..7u32 {
        let lean = v(chance(i) - 0.5, 0., chance(i + 7) - 0.5) * 0.16;
        let (a, b) = (v(0.26, 0.8, 0.1), v(0.26, 1.06 + chance(i) * 0.06, 0.1) + lean);
        wire(&mut kit.wood, &[a, b], 0.006, w)?;
        bar(&mut kit.fine, &[(b, 0.011), (b + (b - a).normalize() * 0.045, 0.004)], 6, shade(hues[i as usize % 7], i, 0.2))?;
    }
    // The palette, with its thumb of colours.
    turned(&mut kit.wood, v(-0.12, 0.738, 0.1), &[(0., 0.17), (0.012, 0.172)], 18, cherry())?;
    for (i, hue) in hues.into_iter().enumerate() {
        let a = 0.5 + i as f32 * 0.72;
        turned(&mut kit.fine, v(-0.12 + a.cos() * 0.12, 0.75, 0.1 + a.sin() * 0.12), &[(0., 0.025), (0.012, 0.012)], 7, shade(hue, i as u32, 0.1))?;
    }
    Ok(())
}

/// Parts that came with a picture of their own.
pub(super) fn pictures(made: &mut Made, pictures: Vec<Mesh>, place: Place) {
    for mesh in pictures {
        made.add(mesh, place, Make::Plain, true);
    }
}
