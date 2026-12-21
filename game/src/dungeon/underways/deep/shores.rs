//! Look for the cold gills on the broken aqueduct. Follow the small caps
//! to the striped roofs, then the line of low lamps to the fishing nets.
use super::*;

pub(super) fn forest(r: &mut Room, w: &Warren) -> EngineResult<()> {
    for (x, z, h) in [
        (-5.4, -9.6, 6.1),
        (6., -6., 8.4),
        (-6., 6., 5.6),
        (11., 5.25, 7.2),
    ] {
        let p = r.floor(w, x, z)?;
        cap(r, p, h)?;
        r.solid(p + Y * h * 0.4, v(h * 0.146, h * 0.8, h * 0.146));
        r.shine(p + Y * h * 0.65, blue(), h * 6., 11.);
        // Smaller fruiting bodies and drifting spores on the damp side.
        for i in 0..7 {
            let a = radial(i, 7);
            let d = 0.81 + 0.63 * a.x * a.x;
            // The outer edge of a cluster can run into the cave wall.
            // Only fruit on dry ground, leaving bare rock in those gaps.
            let Ok(at) = r.floor(w, x + a.x * d, z + a.z * d) else {
                continue;
            };
            cap(r, at, 0.27 + 0.39 * (a.z + 1.) * 0.5)?;
            for k in 0..4 {
                let speck =
                    at + radial(i + k * 3, 11) * 0.46 + Y * (1.12 + k as f32 * 0.58 + a.x * 0.3);
                r.light
                    .add_box(speck, Vec3::splat(0.035 + 0.012 * a.z), cream())?;
            }
        }
    }
    // The old growers fitted bronze collars around two of the stalks.
    let a = r.floor(w, -6., 6.)?;
    let b = r.floor(w, 11., 5.25)?;
    for p in [a, b] {
        let collar = p + Y * 2.9;
        drum(&mut r.metal, collar, Y, 0.69, 0.26, bronze())?;
        drum(&mut r.metal, collar, Y, 0.735, 0.087, gold())?;
    }
    Ok(())
}

pub(super) fn cap(r: &mut Room, p: Vec3, h: f32) -> EngineResult<()> {
    let crown = p + Y * h * 0.78;
    let radius = h * 0.39;
    rib(
        &mut r.stone,
        [
            (p - Y * h * 0.07, h * 0.114),
            (p + Y * h * 0.15, h * 0.078),
            (p + v(-0.035, 0.51, 0.016) * h, h * 0.054),
            (crown, h * 0.085),
        ],
        rgb(157, 195, 166),
    )?;
    let n = if h > 2. { 18 } else { 7 };
    let rim = |i: usize| {
        let a = radial(i, n);
        crown + a * radius * (1. + 0.045 * (a.x * 9.).sin()) + Y * radius * (0.14 + 0.085 * a.z)
    };
    let apex = p + Y * h;
    for i in 0..n {
        let edge = |j| rim(j).lerp(apex, 0.27) + Y * radius * 0.165;
        let a = rim(i);
        let b = rim(i + 1);
        let pigment = rgb(25, 126, 150).lerp(rgb(48, 197, 173), (i % 4) as f32 * 0.22);
        sheet(&mut r.stone, [a, b, edge(i + 1), edge(i)], pigment)?;
        crate::towns::architecture::panel(&mut r.stone, [edge(i), edge(i + 1), apex], pigment)?;
        crate::towns::architecture::panel(&mut r.light, [a, b, crown - Y * radius * 0.25], blue())?;
        if h > 2. {
            beam(&mut r.metal, a, b, 0.058, gold())?;
            beam(
                &mut r.stone,
                crown - Y * radius * 0.27,
                a,
                h * 0.014,
                rgb(93, 187, 169),
            )?;
            if i % 3 == 0 {
                let q = a.lerp(apex, 0.09) + Y * radius * 0.059;
                drum(&mut r.light, q, Y, 0.093, 0.06, cream())?;
            }
        }
    }
    Ok(())
}

pub(super) fn market(r: &mut Room, w: &Warren) -> EngineResult<()> {
    for sign in BOTH {
        // The two east stalls are staggered: the northern one's back
        // clears the finger lock passage, the other leaves Lamp Street open.
        let north = if sign > 0. { 13.4 } else { -12.3 };
        let south = if sign > 0. { 10. } else { -12.3 };
        let stop = if sign > 0. { 10 } else { 6 };
        let accent = if sign > 0. {
            rgb(53, 166, 154)
        } else {
            rgb(205, 51, 54)
        };
        for side in BOTH {
            // Leave the broker's place on the near side of each counter.
            let x = if side > 0. { south } else { north };
            let p = r.floor(w, x, if side > 0. { stop as f32 } else { -6. })?;
            let desk = p + Y * 0.52;
            r.oak.add_box(desk, [1.52, 1.18, 3.54], oak())?;
            r.solid(desk, v(1.52, 1.18, 3.54));
            r.oak.add_box(desk + Y * 0.59, [1.78, 0.12, 3.8], cream())?;
            for i in 0..8 {
                let at = p + Z * (i as f32 * 0.39 - 1.37);
                r.oak.add_box(
                    at - X * sign * 0.77 + Y * 0.51,
                    [0.055, 0.95, 0.36],
                    if i % 3 == 0 { cream() } else { accent },
                )?;
                let fruit = at + Y * 1.25;
                drum(&mut r.oak, fruit, Y, 0.215, 0.21, bronze())?;
                for j in 0..3 {
                    let dye = [gold(), rgb(196, 47, 63), rgb(122, 189, 64)][i / 3];
                    drum(
                        &mut r.stone,
                        fruit + radial(j, 3) * 0.099 + Y * 0.118,
                        Y,
                        0.091,
                        0.16,
                        dye,
                    )?;
                }
            }
            booth(r, w, p, sign, accent)?;
        }
        let across = |j| {
            v(
                north + (south - north) * j as f32 / (stop + 6) as f32,
                5.25,
                -6. + j as f32,
            )
        };
        for i in 2..(4 + stop) {
            let a = across(i);
            let b = across(i + 1);
            r.oak.add_box(a.lerp(b, 0.5), [1.53, 0.15, 0.96], oak())?;
            for s in BOTH {
                let rail = Y * 0.91 + X * s * 0.72;
                beam(&mut r.oak, a + rail, b + rail, 0.072, oak())?;
                beam(&mut r.oak, a + rail, a + X * s * 0.72, 0.057, oak())?;
            }
            if i % 2 == 1 {
                drum(&mut r.light, a + Y + X * 0.72, Y, 0.088, 0.23, amber())?;
            }
        }
        for s in BOTH {
            let at = across(6) + X * s * 0.7;
            let roof = r.roof(w, at)?;
            // Seat the hanger below the adjacent railing post, inside the deck.
            beam(&mut r.metal, at - Y * 0.04, roof, 0.088, iron())?;
        }
    }
    Ok(())
}

/// The night staff live above their stalls. Each loft hangs from the
/// vault and meets the neighbouring loft at the lantern bridge.
fn booth(r: &mut Room, w: &Warren, p: Vec3, s: f32, accent: Color) -> EngineResult<()> {
    let loft = v(p.x, 5.25, p.z);
    r.oak.add_box(loft, [3.46, 0.3, 4.2], oak())?;
    r.oak
        .add_box(loft + Y * 1.33, [2.82, 2.61, 3.7], rgb(165, 119, 76))?;
    let face = -Z * p.z.signum();
    let door = loft + face * 1.86 + Y * 1.11;
    r.oak.add_box(door, [1.32, 1.97, 0.1], accent)?;
    r.oak.add_box(door + Y, [1.54, 0.1, 0.19], cream())?;
    r.metal
        .add_box(door + face * 0.07 + X * 0.42, [0.21, 0.08, 0.1], gold())?;
    for side in BOTH {
        let post = p + Z * 1.71 * side;
        beam(&mut r.oak, post, post + Y * 5.31, 0.151, oak())?;
        for dx in BOTH {
            let q = loft + v(dx * 1.56, 0., side * 1.94);
            let roof = r.roof(w, q)?;
            beam(&mut r.metal, q, roof, 0.094, iron())?;
        }
        let pane = loft + v(-s * 1.418, 1.37, side * 0.88);
        r.light.add_box(pane, [0.08, 1.19, 0.78], amber())?;
        r.oak
            .add_box(pane - X * s * 0.05, [0.075, 1.35, 0.053], iron())?;
        r.oak
            .add_box(pane - X * s * 0.05, [0.081, 0.064, 0.97], iron())?;
    }
    let top = |i: usize| p + v(0., 3.84, i as f32 * 0.51 - 2.04);
    let lip = |i| top(i) + v(-s * 1.85, -0.83, 0.);
    for i in 0..8 {
        let dye = if i % 2 == 0 { accent } else { cream() };
        sheet(&mut r.oak, [top(i), top(i + 1), lip(i + 1), lip(i)], dye)?;
        crate::towns::architecture::panel(
            &mut r.oak,
            [lip(i), lip(i + 1), lip(i).lerp(lip(i + 1), 0.5) - Y * 0.235],
            dye,
        )?;
    }
    for i in [0, 8] {
        beam(&mut r.oak, top(i), lip(i), 0.078, oak())?;
        beam(&mut r.oak, top(i), top(i) - Y * 1.63, 0.062, oak())?;
        beam(&mut r.oak, lip(i), top(i) - Y * 1.63, 0.071, oak())?;
    }
    beam(&mut r.oak, top(0), top(8), 0.083, bronze())?;
    beam(&mut r.oak, lip(0), lip(8), 0.066, bronze())?;
    let lamp = lip(4) - Y * 0.42;
    beam(&mut r.metal, lamp, lip(4), 0.029, iron())?;
    r.lantern(lamp, amber(), 0.141)?;
    r.shine(lamp, amber(), 21., 10.);
    Ok(())
}

pub(super) fn pier(r: &mut Room, w: &Warren) -> EngineResult<()> {
    for s in BOTH {
        let a = r.floor(w, -5.24, s * 5.45)?;
        let b = r.floor(w, -5.24, s * 8.)?;
        for p in [a, b] {
            let size = v(0.36, 3.81, 0.36);
            r.oak.add_box(p + Y * 1.72, size, oak())?;
            r.solid(p + Y * 1.72, size);
            for y in [0.7, 3.08, 3.51] {
                drum(&mut r.oak, p + Y * y, Y, 0.275, 0.144, cream())?;
            }
            beam(
                &mut r.oak,
                p + Y * 3.48,
                p + Y * 3.48 + X * 0.81,
                0.112,
                oak(),
            )?;
            let cage = p + Y * 2.92 + X * 0.71;
            beam(&mut r.metal, cage, p + Y * 3.48 + X * 0.71, 0.045, iron())?;
            r.lantern(cage, amber(), 0.18)?;
        }
        r.shine(a + v(0.71, 2.92, 0.), amber(), 25., 10.);
        let knot = |i: i32, j: i32| {
            let t = i as f32 / 10.;
            a.lerp(b, t)
                + v(
                    0.012 * j as f32,
                    3.11 - 0.18 * j as f32 - 1.65 * t * (1. - t),
                    0.,
                )
        };
        for i in 0..10 {
            beam(&mut r.oak, knot(i, 0), knot(i + 1, 0), 0.049, cream())?;
            for j in 0..8 {
                let k = (i + j) % 2;
                beam(
                    &mut r.oak,
                    knot(i + k, j),
                    knot(i + 1 - k, j + 1),
                    0.023,
                    cream(),
                )?;
            }
            if i % 2 == 0 {
                drum(&mut r.metal, knot(i, 8), Z, 0.079, 0.16, bronze())?;
            }
        }
    }
    floats(r, w)
}

/// Follow the low lights on the fishing line. The tether runs into the
/// lake bed at either end. Every cork samples the real flooded area.
fn floats(r: &mut Room, w: &Warren) -> EngineResult<()> {
    let lake = w
        .file()
        .pools
        .iter()
        .find(|p| p.id == "blackwater")
        .ok_or_else(|| bad("Missing Blackwater"))?;
    let mut previous = None;
    for i in 0..15 {
        let t = i as f32 / 14.;
        let q = v(
            lake.at[0] + 8. - 4. * (TAU * t).sin(),
            lake.level,
            lake.at[1] - 12. + 24. * t,
        );
        if w.water_level(q.x, q.z) != Some(lake.level) {
            return Err(bad(format!("Blackwater marker on dry land at {q:?}")));
        }
        let p = r.at.to_matrix().inverse().transform_point3(q);
        if let Some(last) = previous {
            beam(&mut r.oak, last, p, 0.048, oak())?;
        }
        previous = Some(p);
        if i == 0 || i == 14 {
            let bed = w
                .floor_below(q.to_array(), 7.)
                .ok_or_else(|| bad("Fishing line needs a bed"))?;
            let down = Y * (q.y - bed + 0.25);
            beam(&mut r.oak, p + Y * 1.47, p - down, 0.128, oak())?;
            r.lantern(p + Y * 1.48, blue(), 0.192)?;
            r.shine(p + Y * 1.48, blue(), 27., 8.);
        } else {
            drum(&mut r.oak, p, Z, 0.212, 0.39, bronze())?;
            drum(&mut r.light, p + Y * 0.19, Y, 0.161, 0.235, amber())?;
            if i % 4 == 0 {
                r.shine(p + Y * 0.3, amber(), 5., 5.);
            }
        }
    }
    Ok(())
}
