//! An upright processional floor beneath an upside-down audience chamber.
//! Releasing the resonance never deletes geometry beneath anyone's feet.
use super::carving::*;
use super::*;
use engine::architecture::Walkway;

const HALL: Vec3 = Vec3::new(0., 36., 121.);
const TEAL: [u8; 3] = [126, 240, 226];

fn teal() -> Color {
    rgb(TEAL[0], TEAL[1], TEAL[2])
}

pub(super) fn build(w: &mut Carving, entry: Vec3) -> EngineResult<()> {
    let path = Walkway::new(&[
        (entry, 5.6),
        (Vec3::new(-34., 36., 76.), 5.),
        (Vec3::new(-15., 36., 80.), 5.),
        (Vec3::new(-4., 36., 88.), 6.),
        (Vec3::new(0., 36., 97.), 6.),
        (Vec3::new(0., 36., 106.), 7.),
    ])?;
    promenade(w, &path, 0.52, 0, teal())?;
    floor(w)?;
    let mut pane = Mesh::new();
    pendant(w, &mut pane, HALL - Y * 0.9, &oblong(13., 15.), 1, 13.)?;
    w.panes.push(pane);
    columns(w)?;
    vault(w)?;
    chandeliers(w)
}

/// Dark water of stone, with the resonance drawn in it.
fn floor(w: &mut Carving) -> EngineResult<()> {
    let plan = oblong(13., 15.);
    w.solid.add_box(HALL - Y * 0.45, Vec3::new(26., 0.9, 30.), ivory())?;
    slab(w, HALL, &plan, 0.9, true)?;
    let at = |x: f32, z: f32, h: f32| HALL + Vec3::new(x, PROUD * h, z);
    // A pale border under the columns, gold on both its sides.
    inlay(&mut w.marble, at(0., 0., 1.), &oblong(12., 14.), 1.9, ivory())?;
    for (x, z) in [(12.08, 14.08), (10.1, 12.1)] {
        inlay(&mut w.gilt, at(0., 0., 2.), &oblong(x, z), 0.09, gold())?;
    }
    for (r, wide) in [(6.2, 0.14), (5.7, 0.05), (3.1, 0.1)] {
        inlay(&mut w.gilt, at(0., 0., 1.), &round(r, 40), wide, gold())?;
    }
    for i in 0..12 {
        let ray = Vec2::from_angle(i as f32 * TAU / 12.);
        let p = |r: f32, h: f32| at(ray.x * r, ray.y * r, h);
        let (mesh, color) = if i % 2 == 0 { (&mut w.marble, rgb(150, 206, 206)) } else { (&mut w.gilt, gold()) };
        strip(mesh, p(3.2, 1.), p(5.6, 1.), [0.7, 0.05], color)?;
        strip(&mut w.marble, p(0.25, 1.), p(2.9, 1.), [0.04, 0.4], rgb(150, 206, 206))?;
    }
    // Curves that run out to the corners like ripples.
    for (i, j) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        for (k, wide) in [(0., 0.1), (0.7, 0.05)] {
            let path = bend(at(6.4 * i, k * j, 1.), at((6.6 + k) * i, 7.5 * j, 1.), at((k + 0.4) * i, 12. * j, 1.), 14);
            for pair in path.windows(2) {
                strip(&mut w.gilt, pair[0], pair[1], [wide, wide], gold())?;
            }
        }
    }
    let rail = |x: f32, z: f32| HALL + Vec3::new(x, 0., z);
    balustrade(w, &[rail(4.2, -14.7), rail(12.7, -14.7), rail(12.7, 14.7), rail(-12.7, 14.7), rail(-12.7, -14.7), rail(-4.2, -14.7)])
}

/// Each has a foot at both ends: the chamber above stands on them too.
fn columns(w: &mut Carving) -> EngineResult<()> {
    for s in [-1., 1.] {
        for j in -2..=2 {
            let foot = HALL + Vec3::new(11. * s, 0., 6. * j as f32);
            let at = |h: f32| foot + Y * h;
            rib(&mut w.solid, &[(at(-7.), 0.58), (at(26.), 0.58)], ivory())?;
            let shaft = [
                (at(-7.4), 0.03), (at(-5.6), 0.34), (at(-3.4), 0.5), (at(-1.), 0.9), (at(0.05), 0.98), (at(0.5), 0.96), (at(0.75), 0.7),
                (at(1.3), 0.52), (at(6.5), 0.46), (at(11.8), 0.52), (at(12.5), 0.78), (at(13.6), 0.98), (at(14.4), 0.7), (at(15.4), 0.5),
                (at(20.), 0.44), (at(24.4), 0.52), (at(25.2), 0.8), (at(25.9), 0.98), (at(26.3), 0.98),
            ];
            rib(&mut w.marble, &shaft, ivory())?;
            // Slender shafts stand against it, and carry the arches.
            for k in 0..4 {
                let d = Vec2::from_angle((k as f32 + 0.5) * TAU / 4.) * 0.56;
                let p = |h: f32| at(h) + Vec3::new(d.x, 0., d.y);
                rib(&mut w.marble, &[(p(0.7), 0.15), (p(12.9), 0.13)], ivory())?;
                rib(&mut w.gilt, &[(p(15.2), 0.05), (p(25.), 0.05)], gold())?;
            }
            for (h, r) in [(0.62, 0.93), (1.35, 0.76), (7., 0.76), (12.1, 0.76), (14.3, 0.8), (24.9, 0.76)] {
                hoop(&mut w.gilt, at(h), r, 0.07, Quat::IDENTITY, gold())?;
            }
            hoop(&mut w.light, at(13.95), 0.92, 0.035, Quat::IDENTITY, teal())?;
            // Leaves of the capital, bending out under the arches.
            for k in 0..8 {
                let d = Vec2::from_angle(k as f32 * TAU / 8.);
                let d = Vec3::new(d.x, 0., d.y);
                let leaf = bend(at(12.2) + d * 0.55, at(13.6) + d * 0.7, at(13.9) + d * 1.45, 5);
                let leaf: Vec<_> = leaf.iter().enumerate().map(|(i, &p)| (p, Vec2::new(0.05 + 0.2 * (1. - (i as f32 / 5. - 0.35).abs() * 1.4).max(0.), 0.05))).collect();
                bar(&mut w.marble, &leaf, 6, d, ivory())?;
            }
        }
    }
    Ok(())
}

/// Arches between the columns, glazed in teal, and ribs that cross the hall
/// and gather in bosses that hang where a floor's middle would be.
fn vault(w: &mut Carving) -> EngineResult<()> {
    let mut pane = Mesh::new();
    let tints = [rgba(92, 214, 214, 140), rgba(150, 140, 255, 130), rgba(120, 236, 220, 110)];
    let head = |s: f32, j: i32| HALL + Vec3::new(11. * s, 14.2, 6. * j as f32);
    for s in [-1., 1.] {
        for j in -2..2 {
            let (a, b) = (head(s, j), head(s, j + 1));
            let top = a.lerp(b, 0.5) + Y * 5.6;
            let mut spandrel = [Vec::new(), Vec::new()];
            for (k, (p, q)) in [(a, b), (b, a)].into_iter().enumerate() {
                let arch = bend(p + (q - p) * 0.06, p + (q - p) * 0.1 + Y * 3.9, top, 8);
                rib(&mut w.marble, &tapered(&arch, 0.24, 0.17), ivory())?;
                let within: Vec<_> = arch.iter().map(|p| *p - Y * 0.24).collect();
                rib(&mut w.gilt, &tapered(&within, 0.06, 0.05), gold())?;
                spandrel[k] = arch;
            }
            // Crystal between the arch and the ceiling's edge above it.
            let high = |p: Vec3| p.with_y(HALL.y + 24.6);
            for half in &spandrel {
                for (i, pair) in half.windows(2).enumerate() {
                    let (p, q) = (pair[0], pair[1]);
                    let mid = (p + q + high(p) + high(q)) * 0.25 + Vec3::X * s * 0.2;
                    let ring = [p, q, high(q), high(p)];
                    for e in 0..4 {
                        facet(&mut pane, [ring[e], ring[(e + 1) % 4], mid], tints[(i + e) % 3])?;
                    }
                }
            }
            rib(&mut w.marble, &[(top, 0.14), (high(top), 0.1)], ivory())?;
            rib(&mut w.gilt, &[(a.lerp(top, 0.5).with_y(HALL.y + 21.), 0.05), (b.lerp(top, 0.5).with_y(HALL.y + 21.), 0.05)], gold())?;
        }
        let (a, b) = (HALL + Vec3::new(11. * s, 25., -13.), HALL + Vec3::new(11. * s, 25., 13.));
        bar(&mut w.marble, &[(a, Vec2::new(0.5, 0.42)), (b, Vec2::new(0.5, 0.42))], 8, Y, ivory())?;
    }
    for j in -2i32..=2 {
        let middle = HALL + Vec3::new(0., 0., 6. * j as f32);
        // The boss hangs lowest at the ends, clear of the chandeliers.
        let boss = middle + Y * if j == 0 { 25. } else { 19.4 + 0.8 * (2 - j.abs()) as f32 };
        for s in [-1., 1.] {
            let arch = bend(head(s, j) - Vec3::X * s * 0.4, head(s, j) - Vec3::X * s * 2. + Y * 7.2, boss, 10);
            rib(&mut w.marble, &tapered(&arch, 0.28, 0.2), ivory())?;
            let below: Vec<_> = arch.iter().map(|p| *p - Y * 0.27).collect();
            rib(&mut w.gilt, &tapered(&below, 0.06, 0.06), gold())?;
            // A second rib above it holds the ceiling, with stems between.
            let over = bend(HALL + Vec3::new(10.6 * s, 25., 6. * j as f32), middle + Vec3::new(5. * s, 25.6, 0.), middle + Y * 25.2, 10);
            rib(&mut w.marble, &tapered(&over, 0.2, 0.2), ivory())?;
            for i in [3, 5, 7] {
                rib(&mut w.gilt, &[(arch[i], 0.045), (over[i], 0.035)], gold())?;
            }
        }
        if j != 0 {
            rib(&mut w.marble, &[(middle + Y * 25.2, 0.16), (boss + Y * 0.7, 0.2), (boss, 0.62), (boss - Y * 0.5, 0.5), (boss - Y * 1.5, 0.08)], ivory())?;
            hoop(&mut w.gilt, boss - Y * 0.1, 0.68, 0.07, Quat::IDENTITY, gold())?;
            shard(&mut pane, boss - Y * 1.2, boss - Y * 3.4, 0.3, 6, tints[0])?;
        }
    }
    w.stained.push(pane);
    Ok(())
}

/// Crowns of gold rings one under the other, smaller toward the floor.
fn chandeliers(w: &mut Carving) -> EngineResult<()> {
    let mut pane = Mesh::new();
    rib(&mut w.gilt, &[(HALL + Y * 25.3, 0.12), (HALL + Y * 5.4, 0.08)], gold())?;
    for j in 0..4 {
        let c = HALL + Y * (5. + 4.8 * j as f32);
        let r = 1.6 + j as f32 * 1.25;
        hoop(&mut w.gilt, c, r, 0.1, Quat::IDENTITY, gold())?;
        hoop(&mut w.gilt, c + Y * 0.45, r * 0.94, 0.05, Quat::IDENTITY, gold())?;
        let n = 6 + 2 * j;
        for i in 0..n {
            let d = Vec2::from_angle(TAU * i as f32 / n as f32);
            let d = Vec3::new(d.x, 0., d.y);
            let p = c + d * r;
            // Stems like a crown's points, turned to hang.
            let stem = bend(p, c + d * r * 1.15 + Y * 2., c + Y * 3.4 + d * 0.1, 7);
            rib(&mut w.gilt, &tapered(&stem, 0.055, 0.04), gold())?;
            shard(&mut pane, p - Y * 0.08, p - Y * if i % 2 == 0 { 1.7 } else { 1. }, 0.15, 5, rgba(140, 240, 226, 150))?;
            rib(&mut w.gilt, &[(p, 0.045), (c + d * r * 0.94 + Y * 0.45, 0.04)], gold())?;
            rib(&mut w.light, &[(p + Y * 0.1, 0.05), (p + Y * 0.32, 0.085), (p + Y * 0.62, 0.01)], teal())?;
        }
    }
    // The lowest carries an armillary in place of a flame.
    let c = HALL + Y * 5.6;
    for (r, tilt) in [(0.95, 0.4), (1.1, -0.8), (0.8, 1.3)] {
        hoop(&mut w.gilt, c, r, 0.045, Quat::from_rotation_x(tilt), gold())?;
    }
    rib(&mut w.gilt, &[(c - Vec3::X * 1.13, 0.035), (c + Vec3::X * 1.13, 0.035)], gold())?;
    rib(&mut w.gilt, &[(c - Y * 0.6, 0.03), (c + Y * 0.6, 0.05)], gold())?;
    shard(&mut pane, c + Y * 0.7, c - Y * 0.7, 0.4, 6, rgba(150, 250, 236, 150))?;
    w.stained.push(pane);
    Ok(())
}
