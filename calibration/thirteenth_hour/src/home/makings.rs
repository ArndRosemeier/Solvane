//! What stands in the room and no model file has: the hearth, tables, books,
//! the tree's tub, her washing. Each stands on y 0 with its front to +Z.
use super::kit::{bar, block, brick, chance, cherry, cushion, flame, gilding, knob, shade, slab, turned, walnut, wire, Kit};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn marble(i: u32) -> Color {
    shade((248, 220, 180), i, 0.1)
}

/// The small sun in the middle of the room: a glowing ball in a cage of
/// meridians, and the ring with stars that turns about it.
pub(super) fn sun() -> EngineResult<[PreparedMesh; 2]> {
    let mut cage = Mesh::new();
    let mut glow = Shape::ball(Vec3::ZERO, 0.62, rgb(255, 206, 132))?;
    let circle = |r: f32, turn: Quat| -> Vec<Vec3> {
        (0..=36)
            .map(|i| turn * (Quat::from_rotation_y(TAU * i as f32 / 36.) * Vec3::X * r))
            .collect()
    };
    for i in 0..6 {
        let turn = Quat::from_rotation_y(PI * i as f32 / 6.) * Quat::from_rotation_x(PI * 0.5);
        wire(&mut cage, &circle(0.8, turn), 0.018, gilding())?;
    }
    wire(&mut cage, &circle(0.83, Quat::IDENTITY), 0.03, gilding())?;
    // Rays every way: no side of the room is the under side.
    for i in 0..42 {
        let y = 1. - 2. * (i as f32 + 0.5) / 42.;
        let a = i as f32 * 2.399_963;
        let way = v((1. - y * y).sqrt() * a.cos(), y, (1. - y * y).sqrt() * a.sin());
        let long = if i % 2 == 0 { 1.42 } else { 1.14 };
        bar(&mut cage, &[(way * 0.82, 0.034), (way * long, 0.006)], 6, gilding())?;
    }
    let mut ring = Mesh::new();
    for r in [1.75, 1.84] {
        wire(&mut ring, &circle(r, Quat::IDENTITY), 0.022, gilding())?;
    }
    for i in 0..12 {
        let p = Quat::from_rotation_y(TAU * i as f32 / 12.) * Vec3::X * 1.795;
        if i % 3 == 0 {
            glow.append_translated(&Shape::ball(p, 0.1, rgb(255, 222, 170))?, Vec3::ZERO)?;
        } else {
            ring.append_translated(&Shape::ball(p, 0.055, gilding())?, Vec3::ZERO)?;
        }
    }
    let metal = SurfaceMaterial { metallic: 0.85, roughness: 0.3, ..Default::default() };
    cage.set_surface_material(metal);
    ring.set_surface_material(metal);
    glow.set_surface_material(SurfaceMaterial { emission: 3.4, ..Default::default() });
    cage.append_translated(&glow, Vec3::ZERO)?;
    Ok([cage.prepare(), ring.prepare()])
}

/// A hearth that stands free, with a brass flue and a cowl on it.
pub(super) fn hearth(kit: &mut Kit) -> EngineResult<()> {
    slab(&mut kit.stone, v(0., 0.05, 0.12), v(2.7, 0.1, 1.5), marble(1))?;
    // The back and the cheeks, of small stones round a black mouth.
    for row in 0..6 {
        for k in 0..8 {
            let (x, y) = (-1.05 + 0.3 * k as f32 + 0.07 * (row % 2) as f32, 0.21 + row as f32 * 0.2);
            if x.abs() < 0.62 && y < 0.95 {
                continue;
            }
            let i = (row * 8 + k) as u32;
            slab(&mut kit.stone, v(x, y, -0.16 + chance(i) * 0.02), v(0.29, 0.19, 0.62), shade((206, 180, 146), i, 0.36))?;
        }
    }
    slab(&mut kit.wood, v(0., 0.62, -0.335), v(1.36, 1.04, 0.2), rgb(60, 48, 44))?;
    // Pilasters, turned, and the mantel over them.
    for s in [-1., 1.] {
        slab(&mut kit.stone, v(1.08 * s, 0.24, 0.24), v(0.36, 0.28, 0.32), marble(5))?;
        turned(&mut kit.stone, v(1.08 * s, 0.36, 0.24), &[(0., 0.13), (0.05, 0.13), (0.09, 0.09), (0.5, 0.105), (0.82, 0.08), (0.86, 0.12), (0.92, 0.13)], 14, marble(6))?;
        knob(&mut kit.gilt, v(1.08 * s, 0.24, 0.41), 0.035)?;
    }
    slab(&mut kit.stone, v(0., 1.36, 0.04), v(2.56, 0.16, 0.86), marble(8))?;
    slab(&mut kit.stone, v(0., 1.47, 0.05), v(2.76, 0.07, 0.98), marble(9))?;
    // Swags of brass under it.
    for k in 0..4 {
        let x0 = -0.96 + 0.48 * k as f32;
        let path: Vec<_> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.;
                v(x0 + 0.48 * t, 1.35 - 0.1 * (PI * t).sin(), 0.485)
            })
            .collect();
        wire(&mut kit.gilt, &path, 0.016, gilding())?;
        knob(&mut kit.gilt, path[0], 0.03)?;
    }
    // Over it a panel with an arched head between turned posts, for a picture.
    let w = walnut();
    slab(&mut kit.wood, v(0., 1.56, -0.12), v(2.3, 0.12, 0.42), cherry())?;
    let head = |t: f32| 2.72 + 0.42 * (PI * t).sin().max(0.).powf(0.8);
    for k in 0..12 {
        let (a, b) = (k as f32 / 12., (k as f32 + 1.) / 12.);
        let top = head((a + b) * 0.5);
        slab(&mut kit.wood, v(-0.92 + 1.84 * (a + b) * 0.5, (1.6 + top) * 0.5, -0.16 + 0.012 * (k % 2) as f32), v(1.84 / 12., top - 1.6, 0.16), shade((255, 206, 168), k as u32, 0.12))?;
    }
    for (off, z, g) in [(0.05, -0.07, 0.05), (-0.09, -0.06, 0.022)] {
        let arch: Vec<_> = (0..=20)
            .map(|i| {
                let t = i as f32 / 20.;
                (v(-0.94 + 1.88 * t, head(t) + off, z), g)
            })
            .collect();
        bar(if g > 0.03 { &mut kit.wood } else { &mut kit.gilt }, &arch, 8, if g > 0.03 { cherry() } else { gilding() })?;
    }
    for s in [-1., 1.] {
        turned(&mut kit.wood, v(1.02 * s, 1.62, -0.08), &[(0., 0.09), (0.06, 0.1), (0.1, 0.055), (0.5, 0.07), (0.9, 0.05), (0.95, 0.085), (1.02, 0.09), (1.1, 0.06)], 12, w)?;
        turned(&mut kit.gilt, v(1.02 * s, 2.7, -0.08), &[(0., 0.06), (0.05, 0.03), (0.12, 0.07), (0.2, 0.05), (0.3, 0.01)], 10, gilding())?;
        // A sconce to each side of the picture.
        let foot = v(0.78 * s, 2.1, 0.0);
        bar(&mut kit.gilt, &[(foot - Vec3::Z * 0.06, 0.05), (foot + v(0., -0.06, 0.08), 0.014), (foot + v(0., 0.02, 0.17), 0.012), (foot + v(0., 0.05, 0.17), 0.04)], 8, gilding())?;
        turned(&mut kit.fine, foot + v(0., 0.05, 0.17), &[(0., 0.02), (0.12, 0.019)], 8, rgb(240, 226, 196))?;
        flame(&mut kit.glow, foot + v(0., 0.175, 0.17), 0.06)?;
    }
    turned(&mut kit.gilt, v(0., 3.17, -0.1), &[(0., 0.13), (0.04, 0.05), (0.1, 0.09), (0.2, 0.05), (0.26, 0.012)], 12, gilding())?;
    // The flue stops short: where the smoke goes is the other side's affair.
    turned(&mut kit.gilt, v(0., 1.5, -0.36), &[(0., 0.17), (0.06, 0.17), (0.08, 0.13), (1.9, 0.125), (1.94, 0.16), (2.0, 0.16), (2.02, 0.12), (2.24, 0.11)], 14, gilding())?;
    for i in 0..4 {
        let turn = Quat::from_rotation_y(TAU * i as f32 / 4.);
        wire(&mut kit.gilt, &[v(0., 3.72, -0.36) + turn * v(0.1, 0., 0.), v(0., 3.9, -0.36) + turn * v(0.14, 0., 0.)], 0.014, gilding())?;
    }
    turned(&mut kit.gilt, v(0., 3.88, -0.36), &[(0., 0.24), (0.03, 0.24), (0.12, 0.13), (0.2, 0.05), (0.26, 0.07), (0.3, 0.015)], 16, gilding())?;
    // Logs on dogs, their undersides burning; a fender before them.
    for (i, (x, y, z, a)) in [(-0.1, 0.24, 0.0, 0.1), (0.14, 0.25, 0.16, -0.16), (0.02, 0.38, 0.08, 0.35)].into_iter().enumerate() {
        let way = v(f32::cos(a), 0.04, f32::sin(a)) * 0.42;
        let mid = v(x, y, z);
        bar(&mut kit.wood, &[(mid - way, 0.075), (mid, 0.085), (mid + way, 0.068)], 8, rgb(120, 92, 78))?;
        bar(&mut kit.glow, &[(mid - way * 0.7 - Vec3::Y * 0.035, 0.05), (mid + way * 0.66 - Vec3::Y * 0.035, 0.054)], 6, rgb(255, 96 + 20 * i as u8, 34))?;
    }
    for i in 0..26 {
        let (a, r) = (chance(i * 3) * TAU, chance(i * 5 + 1).sqrt() * 0.4);
        brick(&mut kit.glow, v(a.cos() * r, 0.125, a.sin() * r * 0.45 + 0.08), Vec3::splat(0.05 + chance(i) * 0.04), Quat::from_rotation_y(a) * Quat::from_rotation_x(0.6), rgb(255, 92, 30))?;
    }
    for z in [0.76] {
        for y in [0.16, 0.3] {
            wire(&mut kit.gilt, &[v(-0.8, y, z - 0.3), v(-0.78, y, z), v(0.78, y, z), v(0.8, y, z - 0.3)], 0.018, gilding())?;
        }
        for k in 0..11 {
            let x = -0.75 + 0.15 * k as f32;
            wire(&mut kit.gilt, &[v(x, 0.1, z), v(x, 0.3, z)], 0.01, gilding())?;
        }
    }
    // Poker and tongs, and split logs in a heap.
    for (x, lean) in [(1.18, 0.05), (1.24, 0.1)] {
        wire(&mut kit.gilt, &[v(x, 0.1, 0.62), v(x + lean, 0.92, 0.46)], 0.012, gilding())?;
        knob(&mut kit.gilt, v(x + lean, 0.94, 0.455), 0.03)?;
    }
    for i in 0..9u32 {
        let (row, k) = if i < 4 { (0, i) } else if i < 7 { (1, i - 4) } else { (2, i - 7) };
        let mid = v(-1.72 + 0.17 * k as f32 + 0.085 * row as f32, 0.085 + 0.145 * row as f32, 0.1);
        let r = 0.075 + chance(i) * 0.012;
        bar(&mut kit.wood, &[(mid - Vec3::Z * 0.27, r), (mid + Vec3::Z * (0.25 + chance(i + 9) * 0.05), r)], 7, shade((214, 170, 140), i, 0.3))?;
    }
    Ok(())
}

/// A round table on a turned foot, with or without a cloth that hangs in folds.
pub(super) fn round_table(kit: &mut Kit, r: f32, high: f32, cloth: Option<Color>) -> EngineResult<()> {
    let w = walnut();
    turned(&mut kit.wood, Vec3::ZERO, &[(0.05, 0.12), (0.12, 0.16), (0.2, 0.07), (high * 0.5, 0.1), (high * 0.72, 0.05), (high - 0.09, 0.09), (high - 0.05, r * 0.5)], 14, w)?;
    for i in 0..3 {
        let turn = Quat::from_rotation_y(TAU * i as f32 / 3. + 0.4);
        let path: Vec<_> = [(0.05, 0.2, 0.05), (r * 0.3, 0.17, 0.045), (r * 0.52, 0.06, 0.035), (r * 0.62, 0.035, 0.04)]
            .iter()
            .map(|&(x, y, g)| (turn * v(x, y, 0.), g))
            .collect();
        bar(&mut kit.wood, &path, 8, w)?;
    }
    turned(&mut kit.wood, Vec3::ZERO, &[(high - 0.055, r * 0.97), (high - 0.04, r), (high - 0.012, r), (high, r * 0.985)], 40, w)?;
    let Some(color) = cloth else {
        return wire(&mut kit.gilt, &(0..=40).map(|i| Quat::from_rotation_y(TAU * i as f32 / 40.) * v(r + 0.004, high - 0.026, 0.)).collect::<Vec<_>>(), 0.011, gilding());
    };
    // The cloth: level on the top, then in folds nearly to the floor.
    const N: usize = 72;
    let spot = |i: usize, j: usize| {
        let a = TAU * i as f32 / N as f32;
        let (out, down) = [(0., 0.), (r * 0.55, 0.), (r * 0.99, 0.), (r + 0.018, 0.016), (r + 0.03, 0.12), (r + 0.045, 0.3), (r + 0.06, 0.52)][j];
        let fold = (a * 14.).sin() * 0.034 * (j.saturating_sub(3)) as f32;
        v(a.sin() * (out + fold), high + 0.006 - down * high / 0.76, a.cos() * (out + fold))
    };
    let mut rows = vec![];
    for j in 0..7 {
        let row: Vec<_> = (0..N)
            .map(|i| {
                let id = kit.cloth.add_point(spot(i, j) + if j == 0 { v(0.001 * (i as f32).cos(), 0., 0.001 * (i as f32).sin()) } else { Vec3::ZERO })?;
                kit.cloth.set_point_color(id, if j == 6 { rgb(226, 184, 130) } else { color })?;
                Ok(id)
            })
            .collect::<EngineResult<_>>()?;
        rows.push(row);
    }
    let mid = kit.cloth.add_point(v(0., high + 0.006, 0.))?;
    kit.cloth.set_point_color(mid, color)?;
    for i in 0..N {
        let k = (i + 1) % N;
        kit.cloth.add_triangle(mid, rows[1][i], rows[1][k])?;
        for j in 2..7 {
            kit.cloth.add_quad(rows[j - 1][i], rows[j][i], rows[j][k], rows[j - 1][k])?;
        }
    }
    Ok(())
}

/// Books in a row along x from `from`, on a board at `y`, no two alike.
fn row_of_books(kit: &mut Kit, from: Vec3, long: f32, room: f32, seed: u32) -> EngineResult<()> {
    let hues = [(120, 34, 34), (36, 66, 58), (40, 52, 92), (134, 92, 44), (84, 40, 72), (72, 58, 48), (168, 142, 100), (52, 84, 94)];
    let mut x = 0.;
    let mut i = seed * 131;
    while x < long - 0.03 {
        i += 1;
        let w = 0.024 + chance(i) * 0.04;
        if x + w > long {
            break;
        }
        // A gap now and then, and a book that leans into it.
        if chance(i * 7) < 0.06 {
            x += 0.07;
            continue;
        }
        let h = room * (0.66 + chance(i + 3) * 0.28);
        let d = 0.17 + chance(i + 5) * 0.05;
        let lean = if chance(i * 7 - 7) < 0.06 { 0.13 } else { 0. };
        let hue = hues[(chance(i + 11) * 7.99) as usize];
        let mid = from + v(x + (w - lean * h) * 0.5, h * 0.5, d * 0.5 - 0.02);
        let turn = Quat::from_rotation_z(lean);
        brick(&mut kit.fine, mid, v(w - 0.003, h, d), turn, shade(hue, i, 0.35))?;
        if !i.is_multiple_of(3) {
            brick(&mut kit.gilt, mid + turn * v(0., h * 0.3, d * 0.5), v(w - 0.004, 0.014, 0.004), turn, gilding())?;
        }
        x += w;
    }
    Ok(())
}

/// A bookcase with an arched head, full.
pub(super) fn bookcase(kit: &mut Kit, wide: f32, high: f32, seed: u32) -> EngineResult<()> {
    let w = walnut();
    let deep = 0.36;
    for s in [-1., 1.] {
        slab(&mut kit.wood, v(s * (wide * 0.5 - 0.03), high * 0.5, 0.), v(0.06, high, deep), w)?;
        turned(&mut kit.wood, v(s * (wide * 0.5 - 0.03), 0.16, deep * 0.5 + 0.012), &[(0., 0.03), (0.06, 0.036), (0.1, 0.022), (high - 0.42, 0.024), (high - 0.36, 0.036), (high - 0.3, 0.03)], 8, cherry())?;
    }
    slab(&mut kit.wood, v(0., high * 0.5 + 0.02, 0.02 - deep * 0.5), v(wide - 0.12, high - 0.04, 0.03), rgb(190, 150, 128))?;
    slab(&mut kit.wood, v(0., 0.08, 0.02), v(wide + 0.06, 0.16, deep + 0.06), w)?;
    slab(&mut kit.wood, v(0., high + 0.02, 0.02), v(wide + 0.08, 0.05, deep + 0.08), w)?;
    slab(&mut kit.wood, v(0., high + 0.06, 0.03), v(wide + 0.16, 0.035, deep + 0.14), cherry())?;
    let shelves = ((high - 0.2) / 0.37) as usize;
    let step = (high - 0.2) / shelves as f32;
    for k in 0..shelves {
        let y = 0.17 + step * k as f32;
        slab(&mut kit.wood, v(0., y, 0.01), v(wide - 0.12, 0.028, deep - 0.05), w)?;
        row_of_books(kit, v(0.07 - wide * 0.5, y + 0.014, 0.), wide - 0.14, step - 0.04, seed * 17 + k as u32)?;
    }
    // Its crest: two scrolls and a small globe.
    for s in [-1., 1.] {
        let path: Vec<_> = (0..=16)
            .map(|i| {
                let t = i as f32 / 16.;
                let r = 0.17 * (1. - t * 0.8);
                let a = t * TAU * 1.1;
                (v(s * (wide * 0.42 - 0.3 * t - r * a.sin()), high + 0.1 + 0.16 * t.min(0.6) + r * (1. - a.cos()) * 0.4, 0.08), 0.03 - 0.014 * t)
            })
            .collect();
        bar(&mut kit.wood, &path, 7, cherry())?;
    }
    turned(&mut kit.gilt, v(0., high + 0.075, 0.08), &[(0., 0.07), (0.04, 0.03), (0.1, 0.05), (0.18, 0.09), (0.27, 0.05), (0.33, 0.01)], 12, gilding())
}

/// Her writing desk: leather let into the top, drawers with brass, and what
/// she was in the middle of.
pub(super) fn desk(kit: &mut Kit) -> EngineResult<()> {
    let w = cherry();
    slab(&mut kit.wood, v(0., 0.77, 0.), v(1.84, 0.045, 0.92), w)?;
    slab(&mut kit.fine, v(0., 0.794, 0.03), v(1.5, 0.008, 0.66), rgb(52, 86, 70))?;
    slab(&mut kit.wood, v(0., 0.69, 0.), v(1.7, 0.11, 0.8), w)?;
    for s in [-1f32, 1.] {
        slab(&mut kit.wood, v(s * 0.62, 0.42, 0.), v(0.46, 0.46, 0.78), w)?;
        for k in 0..3 {
            let y = 0.27 + 0.15 * k as f32;
            for z in [-1f32, 1.] {
                slab(&mut kit.wood, v(s * 0.62, y, z * 0.392), v(0.4, 0.125, 0.02), walnut())?;
                knob(&mut kit.gilt, v(s * 0.62, y, z * 0.412), 0.016)?;
            }
        }
        for (x, z) in [(0.43, 0.34), (0.81, 0.34), (0.43, -0.34), (0.81, -0.34)] {
            turned(&mut kit.wood, v(s * x, 0., z), &[(0., 0.03), (0.03, 0.045), (0.09, 0.03), (0.2, 0.05)], 8, w)?;
        }
    }
    // A gallery of pigeon holes along the back, letters in most of them.
    slab(&mut kit.wood, v(0., 1.05, 0.36), v(1.7, 0.03, 0.2), w)?;
    for k in 0..=8 {
        slab(&mut kit.wood, v(-0.84 + 0.21 * k as f32, 0.915, 0.36), v(0.018, 0.25, 0.2), w)?;
        if k < 8 && k != 5 {
            for n in 0..3u32 {
                let i = k as u32 * 3 + n;
                block(&mut kit.fine, v(-0.735 + 0.21 * k as f32 + (n as f32 - 1.) * 0.03, 0.86 + chance(i) * 0.02, 0.35), v(0.012, 0.13 + chance(i + 4) * 0.05, 0.16), Quat::from_rotation_z(chance(i + 7) * 0.4 - 0.1), shade((232, 218, 190), i, 0.2))?;
            }
        }
    }
    // Sheets she has not finished, an inkwell and a pen in it.
    for i in 0..7u32 {
        let at = v(-0.36 + chance(i * 3) * 0.6, 0.8003 + i as f32 * 0.0045, -0.12 + chance(i * 5) * 0.16);
        block(&mut kit.fine, at, v(0.21, 0.0045, 0.29), Quat::from_rotation_y(chance(i + 2) * 0.9 - 0.45), shade((238, 226, 200), i, 0.1))?;
    }
    turned(&mut kit.fine, v(0.5, 0.798, -0.14), &[(0., 0.045), (0.05, 0.05), (0.06, 0.025), (0.075, 0.03)], 10, rgb(34, 44, 74))?;
    wire(&mut kit.fine, &[v(0.5, 0.84, -0.14), v(0.55, 1.0, -0.1), v(0.62, 1.1, -0.08)], 0.008, rgb(230, 224, 214))
}

/// The brass tub the tree grows in, on lion's feet, earth to the brim.
pub(super) fn tub(kit: &mut Kit, r: f32) -> EngineResult<()> {
    let g = gilding();
    turned(&mut kit.wood, Vec3::ZERO, &[(0.1, r * 0.72), (0.14, r * 0.8), (0.2, r * 0.76), (0.46, r * 0.95), (0.62, r), (0.66, r * 1.03)], 28, rgb(255, 196, 140))?;
    turned(&mut kit.wood, v(0., 0.705, 0.), &[(0., r * 0.99), (0.02, r * 0.9), (0.05, r * 0.4)], 20, rgb(120, 92, 80))?;
    for i in 0..5 {
        let turn = Quat::from_rotation_y(TAU * i as f32 / 5.);
        bar(&mut kit.gilt, &[(turn * v(r * 0.84, 0.0, 0.), 0.07), (turn * v(r * 0.8, 0.06, 0.), 0.055), (turn * v(r * 0.72, 0.18, 0.), 0.07)], 8, g)?;
    }
    // Withies: uprights, and rings that go in and out between them.
    for i in 0..24u32 {
        let turn = Quat::from_rotation_y(TAU * i as f32 / 24.);
        wire(&mut kit.wood, &[turn * v(r * 0.79, 0.21, 0.), turn * v(r * 0.97, 0.47, 0.), turn * v(r * 1.01, 0.61, 0.)], 0.02, shade((255, 214, 160), i, 0.3))?;
    }
    for k in 0..7u32 {
        let h = 0.235 + 0.062 * k as f32;
        let wide = if h < 0.46 { 0.76 + (h - 0.2) / 0.26 * 0.19 } else { 0.95 + (h - 0.46) / 0.16 * 0.05 };
        let ring: Vec<_> = (0..=24)
            .map(|i| {
                let a = TAU * i as f32 / 24.;
                let weave = if (i + k as i32) % 2 == 0 { 0.026 } else { 0.004 };
                (Quat::from_rotation_y(a) * v(r * wide + weave, h, 0.), 0.021)
            })
            .collect();
        bar(&mut kit.wood, &ring, 4, shade((255, 206, 150), k + 60, 0.3))?;
    }
    for (h, gauge) in [(0.18, 0.022), (0.68, 0.034)] {
        let ring: Vec<_> = (0..=32).map(|i| Quat::from_rotation_y(TAU * i as f32 / 32.) * v(r * if h > 0.5 { 1.03 } else { 0.78 }, h, 0.)).collect();
        wire(&mut kit.gilt, &ring, gauge, g)?;
    }
    for i in 0..18u32 {
        let (a, far) = (chance(i) * TAU, 0.3 + chance(i + 40) * 0.55);
        cushion(&mut kit.cloth, v(a.cos() * far * r, 0.73, a.sin() * far * r), v(0.24, 0.1, 0.2), Quat::from_rotation_y(a), shade((112, 142, 74), i, 0.4))?;
    }
    Ok(())
}

/// A plain clay pot, earth in it. Every other pot of the house wanders. This
/// one has found where it wants to be.
pub(super) fn pot(kit: &mut Kit) -> EngineResult<()> {
    let clay = rgb(196, 112, 76);
    turned(&mut kit.fine, Vec3::ZERO, &[(0., 0.17), (0.012, 0.2), (0.03, 0.2), (0.032, 0.12)], 18, rgb(178, 98, 66))?;
    turned(&mut kit.fine, Vec3::ZERO, &[(0.03, 0.105), (0.24, 0.155), (0.245, 0.172), (0.3, 0.178), (0.302, 0.16)], 18, clay)?;
    turned(&mut kit.wood, Vec3::ZERO, &[(0.29, 0.155), (0.306, 0.1), (0.312, 0.02)], 12, rgb(120, 92, 80))
}

/// A watering can, brass, a rose at its spout.
pub(super) fn can(kit: &mut Kit) -> EngineResult<()> {
    let g = gilding();
    turned(&mut kit.gilt, Vec3::ZERO, &[(0., 0.12), (0.02, 0.125), (0.22, 0.115), (0.26, 0.08), (0.28, 0.085)], 14, g)?;
    bar(&mut kit.gilt, &[(v(0.1, 0.06, 0.), 0.028), (v(0.22, 0.16, 0.), 0.02), (v(0.33, 0.33, 0.), 0.015), (v(0.36, 0.37, 0.), 0.045), (v(0.375, 0.39, 0.), 0.045)], 8, g)?;
    wire(&mut kit.gilt, &[v(-0.1, 0.08, 0.), v(-0.2, 0.14, 0.), v(-0.2, 0.26, 0.), v(-0.08, 0.36, 0.), v(0.06, 0.34, 0.), v(0.07, 0.26, 0.)], 0.011, g)
}

/// A pair of slippers, left as one steps out of them.
pub(super) fn slippers(kit: &mut Kit, color: Color) -> EngineResult<()> {
    for (x, z, a) in [(-0.09f32, 0., 0.12f32), (0.1, -0.1, -0.35)] {
        let turn = Quat::from_rotation_y(a);
        let at = v(x, 0., z);
        cushion(&mut kit.cloth, at + v(0., 0.02, 0.), v(0.1, 0.045, 0.27), turn, rgb(214, 178, 130))?;
        cushion(&mut kit.cloth, at + turn * v(0., 0.052, 0.06), v(0.108, 0.085, 0.15), turn, color)?;
    }
    Ok(())
}

/// A low round stool, buttoned, with a fringe.
pub(super) fn pouf(kit: &mut Kit, color: Color) -> EngineResult<()> {
    turned(&mut kit.cloth, Vec3::ZERO, &[(0.03, 0.31), (0.06, 0.35), (0.2, 0.37), (0.34, 0.35), (0.4, 0.28), (0.43, 0.12), (0.432, 0.02)], 22, color)?;
    for i in 0..40 {
        let turn = Quat::from_rotation_y(TAU * i as f32 / 40.);
        wire(&mut kit.cloth, &[turn * v(0.345, 0.08, 0.), turn * v(0.36, 0.006, 0.)], 0.008, rgb(236, 196, 120))?;
    }
    knob(&mut kit.gilt, v(0., 0.425, 0.), 0.028)
}

/// Rolled carpets that found no wall left to lie on.
pub(super) fn rolls(kit: &mut Kit) -> EngineResult<()> {
    for (i, (x, y, r, hue)) in [(-0.17, 0.15, 0.15, (150, 44, 40)), (0.15, 0.13, 0.13, (52, 82, 96)), (-0.02, 0.38, 0.12, (176, 132, 70))].into_iter().enumerate() {
        let long = 1.1 + 0.12 * i as f32;
        let c = shade(hue, i as u32, 0.1);
        bar(&mut kit.cloth, &[(v(x, y, -long), r), (v(x, y, long), r)], 14, c)?;
        for z in [-long, long] {
            // The end of the roll, turn upon turn.
            let path: Vec<_> = (0..=40)
                .map(|k| {
                    let t = k as f32 / 40.;
                    let a = t * TAU * 3.2;
                    v(x + a.cos() * r * (1. - t) * 0.95, y + a.sin() * r * (1. - t) * 0.95, z)
                })
                .collect();
            wire(&mut kit.cloth, &path, 0.008, rgb(226, 196, 150))?;
        }
        for z in [-0.6, 0.5] {
            let ring: Vec<_> = (0..=16).map(|k| {
                let a = TAU * k as f32 / 16.;
                v(x + a.cos() * (r + 0.004), y + a.sin() * (r + 0.004), z)
            }).collect();
            wire(&mut kit.cloth, &ring, 0.011, rgb(230, 204, 150))?;
        }
    }
    Ok(())
}

/// A sheet of cloth from `a` to `b` that hangs `down`, in soft folds, seen from both sides.
fn hung(m: &mut Mesh, a: Vec3, b: Vec3, down: f32, taper: f32, color: Color) -> EngineResult<()> {
    let out = (b - a).cross(Vec3::Y).normalize();
    for back in [false, true] {
        let mut rows = vec![];
        for j in 0..=5 {
            let t = j as f32 / 5.;
            let row: Vec<_> = (0..=10)
                .map(|i| {
                    let u = i as f32 / 10.;
                    let k = 0.5 + (u - 0.5) * (1. - taper * t);
                    let fold = (u * 17.).sin() * 0.03 * t + if back { -0.003 } else { 0.003 };
                    let id = m.add_point(a.lerp(b, k) - Vec3::Y * down * t + out * fold)?;
                    m.set_point_color(id, color)?;
                    Ok(id)
                })
                .collect::<EngineResult<_>>()?;
            rows.push(row);
        }
        for j in 1..rows.len() {
            for i in 1..rows[0].len() {
                let q = [rows[j][i - 1], rows[j][i], rows[j - 1][i], rows[j - 1][i - 1]];
                if back {
                    m.add_quad(q[3], q[2], q[1], q[0])?;
                } else {
                    m.add_quad(q[0], q[1], q[2], q[3])?;
                }
            }
        }
    }
    Ok(())
}

/// Her washing between two poles: it hangs down, and that is all it knows.
pub(super) fn washing(kit: &mut Kit) -> EngineResult<()> {
    for x in [-1.6, 1.6] {
        turned(&mut kit.wood, v(x, 0., 0.), &[(0., 0.2), (0.03, 0.19), (0.07, 0.05), (1.9, 0.028), (1.94, 0.05), (2.0, 0.02)], 10, walnut())?;
    }
    let line = |x: f32| v(x, 1.86 - 0.14 * (1. - (x / 1.6) * (x / 1.6)), 0.);
    let path: Vec<_> = (0..=16).map(|i| line(-1.6 + 0.2 * i as f32)).collect();
    wire(&mut kit.cloth, &path, 0.007, rgb(226, 212, 180))?;
    let peg = |kit: &mut Kit, x: f32| slab(&mut kit.wood, line(x) + v(0., 0.01, 0.), v(0.014, 0.08, 0.03), gilding());
    // Sheets, a nightshirt with sleeves, long drawers, stockings that do not match.
    for (a, b, down, taper, c) in [
        (-1.5, -0.95, 0.95, 0.06, rgb(236, 230, 220)),
        (-0.82, -0.36, 0.78, -0.3, rgb(196, 214, 226)),
        (0.96, 1.42, 0.7, 0.1, rgb(226, 178, 176)),
    ] {
        hung(&mut kit.cloth, line(a), line(b), down, taper, c)?;
        peg(kit, a + 0.03)?;
        peg(kit, b - 0.03)?;
    }
    hung(&mut kit.cloth, line(-1.0) - Vec3::Y * 0.02, line(-0.83) - Vec3::Y * 0.03, 0.4, 0.2, rgb(196, 214, 226))?;
    hung(&mut kit.cloth, line(-0.35) - Vec3::Y * 0.03, line(-0.19) - Vec3::Y * 0.02, 0.4, 0.2, rgb(196, 214, 226))?;
    for x in [0.0f32, 0.2] {
        hung(&mut kit.cloth, line(x), line(x + 0.18), 0.86, 0.35, rgb(240, 232, 214))?;
        peg(kit, x + 0.09)?;
    }
    for (x, c) in [(0.52f32, rgb(176, 52, 48)), (0.7, rgb(74, 96, 130))] {
        let top = line(x);
        bar(&mut kit.cloth, &[(top, 0.05), (top - Vec3::Y * 0.36, 0.04), (top - Vec3::Y * 0.5, 0.045), (top + v(0.06, -0.57, 0.), 0.04), (top + v(0.15, -0.58, 0.), 0.022)], 8, c)?;
        peg(kit, x)?;
    }
    Ok(())
}

/// A looking glass that tilts between two posts.
pub(super) fn mirror(kit: &mut Kit) -> EngineResult<()> {
    let w = cherry();
    for s in [-1., 1.] {
        turned(&mut kit.wood, v(s * 0.42, 0., 0.), &[(0.06, 0.03), (0.2, 0.05), (0.3, 0.025), (0.95, 0.034), (1.0, 0.05), (1.05, 0.025), (1.5, 0.02), (1.55, 0.04), (1.62, 0.01)], 8, w)?;
        bar(&mut kit.wood, &[(v(s * 0.42, 0.03, -0.3), 0.03), (v(s * 0.42, 0.13, 0.), 0.035), (v(s * 0.42, 0.03, 0.3), 0.03)], 7, w)?;
    }
    let turn = Quat::from_rotation_x(-0.14);
    let oval = |r: f32, i: usize, z: f32| {
        let (s, c) = (TAU * i as f32 / 36.).sin_cos();
        v(0., 0.98, 0.) + turn * v(s * 0.33 * r, c * 0.62 * r, z)
    };
    let ring: Vec<_> = (0..=36).map(|i| (oval(1.06, i, 0.), 0.03)).collect();
    bar(&mut kit.wood, &ring, 7, w)?;
    let edge: Vec<_> = (0..=36).map(|i| oval(1., i, 0.012)).collect();
    wire(&mut kit.gilt, &edge, 0.012, gilding())?;
    for (z, sign) in [(0.008, 1.), (-0.02, -1.)] {
        let mid = kit.fine.add_point(v(0., 0.98, 0.) + turn * v(0., 0., z))?;
        let c = if sign > 0. { rgb(188, 206, 214) } else { rgb(92, 60, 44) };
        kit.fine.set_point_color(mid, c)?;
        let rim: Vec<_> = (0..36)
            .map(|i| {
                let id = kit.fine.add_point(oval(1., i, z))?;
                kit.fine.set_point_color(id, c)?;
                Ok(id)
            })
            .collect::<EngineResult<_>>()?;
        for i in 0..36 {
            let (a, b) = (rim[i], rim[(i + 1) % 36]);
            // `oval` runs clockwise as seen from the front.
            if sign > 0. {
                kit.fine.add_triangle(mid, b, a)?;
            } else {
                kit.fine.add_triangle(mid, a, b)?;
            }
        }
    }
    Ok(())
}

/// A folded card that stands up by itself, a few lines on it.
pub(super) fn card(kit: &mut Kit) -> EngineResult<()> {
    let paper = rgb(242, 232, 206);
    for s in [-1f32, 1.] {
        let turn = Quat::from_rotation_x(s * 0.32);
        let mid = v(0., 0.09, s * 0.032);
        block(&mut kit.fine, mid, v(0.15, 0.19, 0.003), turn.inverse(), paper)?;
        for k in 0..5 {
            let w = 0.11 - chance(k + 3) * 0.05;
            block(&mut kit.fine, mid + turn.inverse() * v((w - 0.11) * 0.5, 0.055 - 0.026 * k as f32, s * 0.0024), v(w, 0.005, 0.0012), turn.inverse(), rgb(60, 52, 70))?;
        }
    }
    Ok(())
}

/// Three candles of three heights on a brass plate.
pub(super) fn candles(kit: &mut Kit) -> EngineResult<()> {
    turned(&mut kit.gilt, Vec3::ZERO, &[(0., 0.12), (0.01, 0.14), (0.02, 0.14), (0.021, 0.1)], 16, gilding())?;
    for (x, z, h) in [(0., 0.05, 0.2), (-0.06, -0.03, 0.12), (0.06, -0.035, 0.15)] {
        turned(&mut kit.fine, v(x, 0.015, z), &[(0., 0.036), (0.012, 0.027), (h, 0.026), (h + 0.004, 0.018)], 10, rgb(240, 226, 196))?;
        flame(&mut kit.glow, v(x, h + 0.022, z), 0.06)?;
    }
    Ok(())
}

/// Two cushions somebody sat on, on the floor, back to back.
pub(super) fn cushions(kit: &mut Kit) -> EngineResult<()> {
    for (i, (p, a, c)) in [(v(-0.2, 0.08, 0.), 0.3, (160, 50, 62)), (v(0.32, 0.07, 0.16), -0.5, (58, 104, 110)), (v(0.05, 0.2, 0.06), 0.9, (206, 160, 82))].into_iter().enumerate() {
        cushion(&mut kit.cloth, p, v(0.5, 0.17, 0.5), Quat::from_rotation_y(a), shade(c, i as u32, 0.1))?;
    }
    Ok(())
}
