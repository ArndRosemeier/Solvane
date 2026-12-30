//! What makes a room lived in: a sofa for two, a folding screen, books in
//! piles, sheets that slid off the desk, leaves under the tree, a cage whose
//! bird was let out. Each stands on y 0 with its front to +Z.
use super::kit::{bar, block, brick, chance, cherry, cushion, gilding, knob, paint, picture, shade, slab, turned, walnut, wire, Kit};
use super::Files;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Velvet, two seats wide, one of them flatter than the other.
pub(super) fn sofa(kit: &mut Kit, velvet: (u8, u8, u8)) -> EngineResult<()> {
    let w = walnut();
    let c = |i: u32| shade(velvet, i, 0.12);
    slab(&mut kit.wood, v(0., 0.25, 0.), v(1.96, 0.12, 0.82), w)?;
    slab(&mut kit.cloth, v(0., 0.36, 0.02), v(1.9, 0.12, 0.8), c(1))?;
    for (x, plump) in [(-0.44, 0.24), (0.44, 0.19)] {
        cushion(&mut kit.cloth, v(x, 0.47, 0.06), v(0.9, plump, 0.82), Quat::IDENTITY, c(2))?;
        let back = Quat::from_rotation_x(-0.2);
        cushion(&mut kit.cloth, v(x, 0.8, -0.32), v(0.92, 0.78, 0.3), back, c(3))?;
        for (bx, by) in [(-0.2, 0.1), (0.2, 0.1), (0., -0.1)] {
            knob(&mut kit.gilt, v(x + bx, 0.8 + by, -0.32) + back * v(0., 0., 0.142), 0.012)?;
        }
    }
    slab(&mut kit.cloth, v(0., 0.7, -0.45), v(1.9, 0.72, 0.1), c(4))?;
    for s in [-1f32, 1.] {
        slab(&mut kit.cloth, v(s * 0.98, 0.48, 0.02), v(0.14, 0.32, 0.8), c(5))?;
        bar(&mut kit.cloth, &[(v(s * 1., 0.66, -0.42), 0.11), (v(s * 1., 0.66, 0.4), 0.115)], 12, c(6))?;
        turned(&mut kit.wood, v(s * 1., 0.3, 0.44), &[(0., 0.035), (0.1, 0.05), (0.26, 0.032), (0.34, 0.06), (0.42, 0.05)], 10, cherry())?;
        knob(&mut kit.gilt, v(s * 1., 0.66, 0.42), 0.04)?;
        for z in [-0.36, 0.38] {
            bar(&mut kit.wood, &[(v(s * 0.93, 0.0, z), 0.032), (v(s * 0.9, 0.09, z), 0.022), (v(s * 0.88, 0.2, z), 0.05)], 8, w)?;
        }
    }
    // The carved rail along its back, higher in the middle.
    let rail: Vec<_> = (0..=24)
        .map(|i| {
            let t = i as f32 / 24. * 2. - 1.;
            (v(t * 1.02, 1.07 + 0.13 * (t * PI * 0.5).cos() + 0.03 * (t * PI * 3.).cos(), -0.47), 0.042)
        })
        .collect();
    bar(&mut kit.wood, &rail, 8, cherry())?;
    turned(&mut kit.gilt, v(0., 1.24, -0.47), &[(0., 0.05), (0.04, 0.08), (0.1, 0.03), (0.14, 0.01)], 10, gilding())?;
    // A plaid somebody left over the arm, and a small cushion.
    for (i, x) in [(0u32, 0.86f32), (1, 0.98), (2, 1.1)] {
        block(&mut kit.cloth, v(x, 0.785 - (x - 0.98).abs() * 0.22, 0.12), v(0.13, 0.018, 0.46), Quat::from_rotation_z((0.98 - x) * 3.4), shade((176, 92, 52), i, 0.3))?;
    }
    block(&mut kit.cloth, v(1.13, 0.56, 0.12), v(0.016, 0.36, 0.46), Quat::from_rotation_z(0.03), rgb(168, 84, 48))?;
    cushion(&mut kit.cloth, v(-0.72, 0.68, 0.02), v(0.4, 0.4, 0.15), Quat::from_rotation_y(0.5) * Quat::from_rotation_x(-0.35), rgb(200, 150, 74))
}

/// Three leaves of a painted screen, half folded.
pub(super) fn screen(kit: &mut Kit, files: Files<'_>) -> EngineResult<Vec<Mesh>> {
    let mut out = vec![];
    let mut hinge = v(-0.98, 0., 0.);
    for (k, a) in [0.5f32, -0.55, 0.45].into_iter().enumerate() {
        let turn = Quat::from_rotation_y(a);
        let way = turn * Vec3::X;
        let mid = hinge + way * 0.37;
        for (y, h) in [(0.12, 0.1), (1.88, 0.1), (0.62, 0.05)] {
            block(&mut kit.wood, mid + Vec3::Y * y, v(0.7, h, 0.031), turn, cherry())?;
        }
        for s in [-1f32, 1.] {
            block(&mut kit.wood, mid + way * s * 0.345 + Vec3::Y * 0.97, v(0.045, 1.94, 0.04), turn, walnut())?;
            knob(&mut kit.gilt, mid + way * s * 0.345 + Vec3::Y * 1.97, 0.026)?;
        }
        block(&mut kit.cloth, mid + Vec3::Y * 0.98, v(0.66, 1.76, 0.012), turn, rgb(196, 168, 120))?;
        let q = |x: f32, y: f32| mid + way * x + Vec3::Y * y + turn * v(0., 0., 0.0105);
        let u = k as f32 / 3.;
        let mut m = picture([q(-0.32, 1.83), q(0.32, 1.83), q(0.32, 0.65), q(-0.32, 0.65)], [u, 0., u + 0.333, 1.], rgb(236, 214, 178))?;
        paint(&mut m, files, "paint_garden.jpg")?;
        out.push(m);
        hinge += way * 0.76;
    }
    Ok(out)
}

/// Books in a pile, as they were put down, the top one open.
pub(super) fn pile(kit: &mut Kit, seed: u32) -> EngineResult<()> {
    let hues = [(112, 30, 32), (34, 62, 54), (38, 48, 86), (126, 84, 40), (78, 36, 66), (66, 52, 42)];
    let mut y = 0.;
    for i in 0..5 + seed % 5 {
        let k = seed * 37 + i;
        let size = v(0.17 + chance(k) * 0.08, 0.028 + chance(k + 3) * 0.035, 0.24 + chance(k + 5) * 0.08);
        let turn = Quat::from_rotation_y((chance(k + 7) - 0.5) * 1.1);
        let mid = v((chance(k + 9) - 0.5) * 0.05, y + size.y * 0.5, (chance(k + 11) - 0.5) * 0.05);
        let hue = shade(hues[(chance(k + 13) * 5.99) as usize], k, 0.3);
        // Boards thick enough that the leaves under them do not flicker through.
        const BOARD: f32 = 0.006;
        brick(&mut kit.fine, mid + turn * v(0.006, 0., 0.), size * v(0.98, 1., 0.96) - Vec3::Y * BOARD * 2., turn, rgb(224, 206, 170))?;
        for s in [-1f32, 1.] {
            brick(&mut kit.fine, mid + Vec3::Y * s * (size.y - BOARD) * 0.5, size.with_y(BOARD), turn, hue)?;
        }
        brick(&mut kit.fine, mid - turn * Vec3::X * size.x * 0.49, size * v(0.03, 0.99, 0.995), turn, hue)?;
        y += size.y + 0.001;
    }
    for s in [-1f32, 1.] {
        block(&mut kit.fine, v(s * 0.075, y + 0.018, 0.), v(0.15, 0.014, 0.22), Quat::from_rotation_z(s * -0.16), rgb(236, 222, 190))?;
    }
    Ok(())
}

/// Sheets of paper that slid down and were not picked up.
pub(super) fn sheets(kit: &mut Kit, seed: u32) -> EngineResult<()> {
    let mut lie: Vec<Vec3> = vec![];
    for i in 0..9u32 {
        let k = seed * 53 + i;
        let (a, r) = (chance(k) * TAU, chance(k + 2).sqrt() * 0.85);
        // One that fell on another lies clear of it and of its ink.
        let flat = v(a.cos() * r, 0., a.sin() * r);
        let under = lie.iter().filter(|p| p.with_y(0.).distance(flat) < 0.36);
        let mid = flat.with_y(under.fold(0.0045, |y, low| f32::max(y, low.y + 0.0092)));
        lie.push(mid);
        let turn = Quat::from_rotation_y(chance(k + 5) * TAU);
        slab_turned(kit, mid, v(0.21, 0.0016, 0.29), turn, shade((232, 216, 182), k, 0.14))?;
        for line in 0..5 {
            let long = 0.15 - chance(k + line) * 0.06;
            slab_turned(kit, mid + turn * v((long - 0.15) * 0.5, 0.0026, -0.1 + 0.04 * line as f32), v(long, 0.005, 0.006), turn, rgb(76, 62, 70))?;
        }
    }
    Ok(())
}

fn slab_turned(kit: &mut Kit, mid: Vec3, size: Vec3, turn: Quat, color: Color) -> EngineResult<()> {
    brick(&mut kit.fine, mid, size, turn, color)
}

/// Leaves the tree has dropped, a little curled, thicker near its foot.
pub(super) fn leaves(kit: &mut Kit) -> EngineResult<()> {
    let hues = [(108, 124, 46), (176, 132, 42), (190, 88, 34), (150, 52, 34), (86, 104, 44)];
    for i in 0..90u32 {
        let (a, r) = (chance(i) * TAU, 1.0 + chance(i + 200).powi(2) * 1.7);
        let foot = v(a.cos() * r, 0.008, a.sin() * r);
        let turn = Quat::from_rotation_y(chance(i + 90) * TAU);
        let (long, curl) = (0.05 + chance(i + 40) * 0.045, 0.006 + chance(i + 60) * 0.02);
        let color = shade(hues[i as usize % 5], i, 0.4);
        let mut ids = vec![];
        for (x, z, y) in [(0., -1., 1.), (0.62, -0.1, 0.4), (0., 1., 1.), (-0.62, -0.1, 0.4), (0., 0., 0.)] {
            let id = kit.fine.add_point(foot + turn * v(x * long, y * curl, z * long))?;
            kit.fine.set_point_color(id, color)?;
            ids.push(id);
        }
        for k in 0..4 {
            kit.fine.add_triangle(ids[4], ids[(k + 1) % 4], ids[k])?;
        }
    }
    Ok(())
}

/// A bird cage on a stand, its door open and nobody in it.
pub(super) fn cage(kit: &mut Kit) -> EngineResult<()> {
    let g = gilding();
    turned(&mut kit.gilt, Vec3::ZERO, &[(0., 0.2), (0.02, 0.19), (0.05, 0.06), (0.4, 0.022), (0.5, 0.05), (0.6, 0.02), (1.02, 0.024), (1.05, 0.1)], 12, g)?;
    turned(&mut kit.wood, v(0., 1.05, 0.), &[(0., 0.25), (0.03, 0.26), (0.05, 0.255)], 18, cherry())?;
    let rib = |a: f32, t: f32| {
        let (r, y) = if t < 0.6 { (0.235, 1.1 + t * 0.75) } else { (0.235 * ((t - 0.6) / 0.4 * PI * 0.5).cos(), 1.55 + 0.26 * ((t - 0.6) / 0.4 * PI * 0.5).sin()) };
        v(a.sin() * r, y, a.cos() * r)
    };
    for i in 0..18 {
        // The door's place is left open.
        let from = if [0, 1, 17].contains(&i) { 4 } else { 0 };
        let a = TAU * i as f32 / 18.;
        let line: Vec<_> = (from..=10).map(|k| rib(a, (k as f32 / 10.).min(0.985))).collect();
        wire(&mut kit.gilt, &line, 0.0045, g)?;
    }
    for t in [0.02, 0.4, 0.6] {
        let ring: Vec<_> = (0..=24).map(|i| rib(TAU * i as f32 / 24., t)).collect();
        wire(&mut kit.gilt, &ring, 0.008, g)?;
    }
    for k in 0..4 {
        let x = 0.09 + 0.055 * k as f32;
        wire(&mut kit.gilt, &[v(x, 1.12, 0.24 + x * 0.6), v(x, 1.38, 0.24 + x * 0.6)], 0.0045, g)?;
    }
    for y in [1.12, 1.38] {
        wire(&mut kit.gilt, &[v(0.08, y, 0.235), v(0.27, y, 0.4)], 0.006, g)?;
    }
    wire(&mut kit.wood, &[v(-0.14, 1.32, 0.), v(0.14, 1.32, 0.)], 0.008, walnut())?;
    turned(&mut kit.gilt, v(0., 1.8, 0.), &[(0., 0.03), (0.04, 0.045), (0.08, 0.015), (0.12, 0.006)], 8, g)?;
    // One feather.
    block(&mut kit.fine, v(0.16, 0.012, 0.34), v(0.03, 0.004, 0.14), Quat::from_rotation_y(0.7), rgb(214, 190, 92))
}
