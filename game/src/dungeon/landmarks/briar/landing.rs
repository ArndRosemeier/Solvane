//! The boat cellar: a quay on black water, two barges that never left, and
//! the gate through which the river trade came.
use super::parts::round;
use super::*;

/// The water's edge, the middle of the basin and half its length.
const EDGE_X: f32 = -1.15;
const BASIN_X: f32 = 5.5;
const HALF_Z: f32 = 15.;
/// The water below the quay.
const WATER_Y: f32 = -0.7;

pub(super) fn boat_cellar(room: &mut Room) -> EngineResult<()> {
    for i in 0..5 {
        room.arch(v(0., 4., 6.4 * (i as f32 - 2.)), X, 16., [0.95, 1.1], true)?;
    }
    quay(room)?;
    for i in 0..5 {
        let z = 6.4 * (i as f32 - 2.) + 3.2;
        let d = room.reach(v(-8., 1.5, z), -X, 8.);
        let p = v(-8. - d, 0., z);
        if d < 7.5 && room.free(p, 2.4) {
            room.recess(p, X, [3.4, 3.9, 1.5], 0., true)?;
        }
    }
    water_gate(room)?;
    barge(room, v(2.1, WATER_Y, -5.4), Z, 8.4, 0.)?;
    barge(
        room,
        v(8.2, WATER_Y - 0.25, 4.6),
        (Z + X * 0.12).normalize(),
        7.2,
        0.16,
    )?;
    crane(room, v(-3.1, 0., 2.6))?;
    for z in [-11., -8., -2.4, 6., 11.5] {
        let p = v(EDGE_X - 0.9, 0., z);
        turned(
            &mut room.m.bronze,
            p,
            [
                (-0.05, 0.24, 0.),
                (0.08, 0.2, 0.),
                (0.16, 0.14, 0.),
                (0.42, 0.13, 0.),
                (0.5, 0.21, 0.),
                (0.58, 0.2, 0.),
                (0.62, 0.1, 0.),
            ],
            14,
            dimmed(old_iron(), 0.9),
        )?;
        room.stop(p + Y * 0.3, Z, v(0.2, 0.3, 0.2));
    }
    // Mooring ropes, one of them long and slack.
    for (a, b, sag) in [
        (v(-2.05, 0.4, -8.), v(1.7, 0.5, -9.2), 0.5),
        (v(-2.05, 0.4, -2.4), v(1.7, 0.5, -1.6), 0.45),
        (v(-2.05, 0.4, 6.), v(7.8, 0.25, 8.), 0.95),
    ] {
        let at = |t: f32| a.lerp(b, t) - Y * sag * 4. * t * (1. - t);
        hoop(&mut room.m.cloth, a, X, Z, 0.155, 0.05, rgb(118, 96, 66))?;
        rib(
            &mut room.m.cloth,
            [
                (at(0.), 0.03),
                (at(0.2), 0.03),
                (at(0.4), 0.03),
                (at(0.6), 0.03),
                (at(0.8), 0.03),
                (at(1.), 0.03),
            ],
            rgb(128, 106, 74),
        )?;
    }
    for z in [-12., -3., 8.] {
        cellars::hanging(room, v(-6., 6., z), 6)?;
        cellars::hanging(room, v(5., 6., z + 2.), 5)?;
    }
    room.strewn(v(-6., 0., 0.), 300, 13., [0.11, 0.06], dead_leaf())?;
    room.rubble(v(-9., 0., -12.), 18, 2.2, true)?;
    for z in [-9.6, 0., 9.6] {
        room.lantern(v(-4.6, 3.9, z), 4.6, 14.)?;
    }
    room.lantern(v(6.2, 3.4, -11.), 3.6, 13.)?;
    Ok(())
}

/// Coping stones along the water, worn round where the ropes ran.
fn quay(room: &mut Room) -> EngineResult<()> {
    let n = 20;
    for i in 0..n {
        let step = 2. * HALF_Z / n as f32;
        let z = -HALF_Z + step * (i as f32 + 0.5);
        for row in 0..3 {
            let y = [0.03, -0.42, -0.86][row];
            let c = dimmed(
                limestone(),
                room.rng.range([0.6, 0.95]) * [1., 0.62, 0.45][row],
            );
            let half = v(if row == 0 { 0.52 } else { 0.4 }, 0.21, step * 0.5 - 0.012);
            let x = EDGE_X - if row == 0 { 0.06 } else { 0.1 };
            let at = v(
                x,
                y + room.rng.range([-0.02, 0.02]),
                z + if row == 1 { step * 0.5 } else { 0. },
            );
            block(
                &mut room.m.stone,
                at,
                [X, Y, Z],
                half,
                0.06,
                &mut room.rng,
                c,
            )?;
        }
    }
    Ok(())
}

/// The gate to the river at the far end: a great ring of stone, its bars, and
/// green day behind them.
fn water_gate(room: &mut Room) -> EngineResult<()> {
    let d = room.reach(v(BASIN_X, 2., 8.), Z, 12.);
    let z = 8. + d - 0.35;
    let (r, spring) = (3.9, 0.9);
    let line = arc_line(22, r + 0.4, r + 0.4, 0.);
    for pair in line.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|(x, y)| v(BASIN_X + x, spring + y, z - 0.1));
        let way = (b - a).normalize();
        let c = dimmed(limestone(), room.rng.range([0.66, 0.95]));
        let half = v(a.distance(b) * 0.5 - 0.01, 0.44, 0.55);
        block(
            &mut room.m.stone,
            (a + b) * 0.5,
            [way, way.cross(Z), Z],
            half,
            0.05,
            &mut room.rng,
            c,
        )?;
    }
    for k in BOTH {
        for i in 0..5 {
            let c = dimmed(limestone(), room.rng.range([0.5, 0.85]));
            let at = v(
                BASIN_X + k * (r + 0.42),
                spring - 0.26 - 0.52 * i as f32,
                z - 0.1,
            );
            block(
                &mut room.m.stone,
                at,
                [X, Y, Z],
                v(0.46, 0.25, 0.57),
                0.05,
                &mut room.rng,
                c,
            )?;
        }
    }
    let head = |x: f32| spring + (r * r - x * x).max(0.).sqrt();
    for i in -8i32..=8 {
        let x = 0.45 * i as f32;
        let c = dimmed(old_iron(), room.rng.range([0.6, 1.]));
        beam(
            &mut room.m.bronze,
            v(BASIN_X + x, -2.4, z),
            v(BASIN_X + x, head(x) + 0.1, z),
            0.11,
            c,
        )?;
    }
    for y in [0.1, 1.4, 2.7, 4.] {
        let x = (r * r - (y - spring).max(0.).powi(2)).max(0.).sqrt();
        beam(
            &mut room.m.bronze,
            v(BASIN_X - x, y, z - 0.07),
            v(BASIN_X + x, y, z - 0.07),
            0.1,
            old_iron(),
        )?;
    }
    let green = rgb(126, 196, 146);
    // The day beyond, a sheet that fades to its foot, and what falls in.
    for (i, wide) in [r * 0.98, r * 0.8, r * 0.55].into_iter().enumerate() {
        let at = z + 0.24 - 0.03 * i as f32;
        let top = head(wide * 0.75) + 0.2;
        room.glow_sheet(
            [
                v(BASIN_X - wide, top, at),
                v(BASIN_X + wide, top, at),
                v(BASIN_X + wide, -1.6, at),
                v(BASIN_X - wide, -1.6, at),
            ],
            Color { a: 1.6, ..green },
        )?;
    }
    room.m
        .lamps
        .push((v(BASIN_X - 1., 3.2, z - 10.), green, 16., 24.));
    for i in 0..5 {
        let x = BASIN_X + 1.3 * (i as f32 - 2.);
        let (a, b) = (v(x, 3.4, z - 0.2), v(x * 0.96, WATER_Y, z - 7.));
        room.glow_sheet(
            [a - X * 0.7, a + X * 0.7, b + X * 1.1, b - X * 1.1],
            Color { a: 0.55, ..green },
        )?;
    }
    room.m
        .lamps
        .push((v(BASIN_X, 2.4, z - 2.4), green, 30., 30.));
    room.stop(v(BASIN_X, 1.4, z + 0.1), Z, v(r + 0.6, 4., 0.3));
    Ok(())
}

/// A flat river barge, `long` metres, its cargo under a cover, listing by
/// `list` (radians).
fn barge(room: &mut Room, p: Vec3, along: Vec3, long: f32, list: f32) -> EngineResult<()> {
    const RIBS: usize = 13;
    let level = Y.cross(along).normalize();
    let up = (Y * list.cos() + level * list.sin()).normalize();
    let side = up.cross(along).normalize();
    let half = long * 0.5;
    let wide = |t: f32| 1.32 * (1. - t.abs().powi(4)).max(0.).powf(0.55) + 0.1;
    let rise = |t: f32| 0.55 * t.abs().powi(3);
    let at = |t: f32, k: f32, row: usize| {
        let (out, y) = [
            (0.78, -0.42),
            (0.92, -0.12),
            (1., 0.18),
            (1.03, 0.46),
            (1.04, 0.72),
        ][row];
        p + along * (t * half * (1. + 0.02 * row as f32))
            + side * (k * wide(t) * out)
            + up * (y + rise(t))
    };
    let t = |i: usize| 2. * i as f32 / (RIBS - 1) as f32 - 1.;
    for k in BOTH {
        for row in 0..5 {
            let tone = room.rng.range([0.42, 0.72]);
            for i in 0..RIBS - 1 {
                let c = dimmed(oak(), tone * room.rng.range([0.92, 1.06]));
                let (a, b) = (at(t(i), k, row), at(t(i + 1), k, row));
                let way = (b - a).normalize();
                let tall = (at(t(i), k, (row + 1).min(4)) - at(t(i), k, row.min(3))).normalize();
                let out = way.cross(tall).normalize();
                let size = v(
                    a.distance(b) * 0.5 + 0.02,
                    if row == 4 { 0.07 } else { 0.165 },
                    if row == 4 { 0.09 } else { 0.035 },
                );
                add_turned_box(
                    &mut room.m.enamel,
                    (a + b) * 0.5,
                    [way, out.cross(way), out],
                    size,
                    c,
                )?;
            }
        }
    }
    for i in 1..RIBS - 1 {
        let (a, b) = (at(t(i), -1., 0), at(t(i), 1., 0));
        let c = dimmed(oak(), room.rng.range([0.36, 0.5]));
        add_turned_box(
            &mut room.m.enamel,
            (a + b) * 0.5 + up * 0.05,
            [side, up, along],
            v(a.distance(b) * 0.5, 0.04, half / RIBS as f32 + 0.02),
            c,
        )?;
    }
    for i in [2, 9, 11] {
        beam(
            &mut room.m.enamel,
            at(t(i), -0.98, 3),
            at(t(i), 0.98, 3),
            0.17,
            dimmed(oak(), 0.6),
        )?;
    }
    // Decks at both ends, and a cover over what was to go out that night.
    for k in BOTH {
        for j in 0..4 {
            let s = k * (0.66 + 0.09 * j as f32);
            let (a, b) = (at(s, -1., 4), at(s, 1., 4));
            let c = dimmed(oak(), room.rng.range([0.5, 0.7]));
            add_turned_box(
                &mut room.m.enamel,
                (a + b) * 0.5 - up * 0.02,
                [side, up, along],
                v(a.distance(b) * 0.5, 0.03, half * 0.045),
                c,
            )?;
        }
    }
    let hump = |x: f32, z: f32| {
        0.75 + 0.45 * (1. - x.powi(4)) * (1. - (z * 1.05).powi(6)) + 0.06 * (x * 5. + z * 9.).sin()
    };
    let spot = |i: usize, j: usize| {
        let (x, z) = (i as f32 / 5. - 1., j as f32 / 5. - 1.);
        p + along * (z * half * 0.42 + half * 0.05) + side * (x * 1.36) + up * hump(x, z)
    };
    for i in 0..10 {
        for j in 0..10 {
            let shade = 0.7 + 0.3 * ((i * 3 + j) as f32 * 0.9).sin().abs();
            sheet(
                &mut room.m.cloth,
                [
                    spot(i, j),
                    spot(i, j + 1),
                    spot(i + 1, j + 1),
                    spot(i + 1, j),
                ],
                dimmed(rgb(116, 104, 82), shade),
            )?;
        }
    }
    let at = Place::new(p.x, p.y + 0.25, p.z).with_yaw_deg(flat::yaw_of(along));
    room.m.turned.push((at, v(1.2, 0.65, half * 0.9)));
    Ok(())
}

/// The quay's crane: a post, a jib over the water, a chain and its hook.
fn crane(room: &mut Room, p: Vec3) -> EngineResult<()> {
    let wood = dimmed(oak(), 0.68);
    let out = (X + Z * -0.55).normalize();
    block(
        &mut room.m.stone,
        p + Y * 0.12,
        [X, Y, Z],
        v(0.62, 0.22, 0.62),
        0.05,
        &mut room.rng,
        dimmed(limestone(), 0.8),
    )?;
    let head = p + Y * 4.4;
    beam(&mut room.m.enamel, p + Y * 0.3, head, 0.3, wood)?;
    let tip = p + out * 3.6 + Y * 5.1;
    beam(&mut room.m.enamel, p + Y * 2.9 - out * 0.1, tip, 0.21, wood)?;
    beam(&mut room.m.enamel, head - Y * 0.15, tip, 0.13, wood)?;
    beam(
        &mut room.m.enamel,
        p + Y * 1.3,
        p + out * 1.3 + Y * 3.72,
        0.14,
        wood,
    )?;
    for y in [0.9, 2.4, 4.2] {
        hoop(&mut room.m.bronze, p + Y * y, X, Z, 0.2, 0.06, old_iron())?;
    }
    hoop(
        &mut room.m.bronze,
        tip - Y * 0.2,
        out,
        Y,
        0.17,
        0.08,
        old_iron(),
    )?;
    room.m
        .chain(tip - Y * 0.35, tip - Y * 3.6, 0.2, old_iron())?;
    let hook = tip - Y * 3.62;
    rib(
        &mut room.m.bronze,
        [
            (hook, 0.05),
            (hook - Y * 0.24, 0.05),
            (hook - Y * 0.42 + out * 0.12, 0.045),
            (hook - Y * 0.34 + out * 0.27, 0.03),
            (hook - Y * 0.2 + out * 0.3, 0.008),
        ],
        old_iron(),
    )?;
    // The winch on the post.
    let axle = p + Y * 1.12;
    let side = Y.cross(out);
    lathe(
        &mut room.m.enamel,
        axle - side * 0.42 - out * 0.32,
        [side, Y],
        &[
            (0., 0.2, 0.),
            (0.05, 0.2, 0.),
            (0.06, 0.13, 0.),
            (0.78, 0.13, 0.),
            (0.79, 0.2, 0.),
            (0.84, 0.2, 0.),
        ],
        14,
        |_| dimmed(oak(), 0.8),
    )?;
    let crank = axle - out * 0.32 + side * 0.5;
    beam(
        &mut room.m.bronze,
        crank,
        crank + round(0.6) * 0.08 + Y * 0.36,
        0.05,
        old_iron(),
    )?;
    room.stop(p + Y * 2.2, Z, v(0.4, 2.2, 0.4));
    Ok(())
}
