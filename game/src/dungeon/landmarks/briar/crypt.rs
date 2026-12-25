//! The family's own vault below the chapel, and the ossuary beside it.
use super::parts::round;
use super::*;

const SPRING: f32 = 4.8;
/// Half the width of the crypt's arms.
const ARM: f32 = 6.;

fn white() -> Color {
    rgb(226, 220, 206)
}

pub(super) fn crypt(room: &mut Room) -> EngineResult<()> {
    for k in BOTH {
        for d in [7.9, 11.2, 14.5] {
            room.arch(v(0., SPRING, k * d), X, 9., [0.6, 0.7], false)?;
            room.arch(v(k * d, SPRING, 0.), Z, 9., [0.6, 0.7], false)?;
        }
    }
    for i in 0..4 {
        let a = PI * (0.5 * i as f32 + 0.25);
        if i < 2 {
            room.arch(Y * SPRING, round(a), 12., [0.6, 0.6], false)?;
        }
        let corner = round(a) * (ARM + 0.1) * 2f32.sqrt();
        if room.free(corner, 0.4) {
            clustered(room, corner)?;
        }
    }
    for along in [Z, X] {
        let side = Y.cross(along);
        for k in BOTH {
            for s in BOTH {
                for d in [8.7, 12.2] {
                    let from = along * (k * d) + side * (s * 3.);
                    let reach = room.reach(from + Y * 1.5, side * s, 6.);
                    let p = from + side * (s * reach);
                    if reach < 5. && room.free(p, 1.7) {
                        coffins(room, p, side * -s)?;
                    }
                }
            }
        }
    }
    // The blind rose of the Thornwalls at the end of each arm.
    for out in [Z, -Z, X, -X] {
        let d = room.reach(Y * 6.4, out, 26.);
        if d < 25. {
            blind_rose(room, out * (d - 0.05) + Y * 6.4, -out)?;
        }
    }
    // Her parents, her husband, her sons; and at the head of the nave her own,
    // which is open and was never used.
    let mut n = 0;
    for (p, out) in [
        (v(-2.7, 0., 10.2), -Z),
        (v(2.7, 0., 10.2), -Z),
        (v(-10.4, 0., -2.9), X),
        (v(10.4, 0., -2.9), -X),
        (v(-10.4, 0., 2.9), X),
        (v(10.4, 0., 2.9), -X),
    ] {
        if !room.free(p, 1.) {
            continue;
        }
        room.tomb(p, out, false)?;
        n += 1;
        if n % 2 == 1 {
            room.candles(p + out * 1.2 + Y * 1.32, 4, true)?;
        }
        garland(room, p, out, 16)?;
    }
    let own = v(0., 0., -10.6);
    room.tomb(own, Z, true)?;
    garland(room, own, Z, 30)?;
    room.candles(own + v(-1.3, 0.05, 1.2), 7, true)?;
    room.m.lamps.push((v(0., 7.5, -9.), daylight(), 9., 14.));
    room.beam_of_light(
        v(0.4, 11.4, -11.),
        v(0., 0.5, -10.),
        [1.2, 3.],
        daylight(),
        0.65,
    )?;
    room.strewn(v(0., 0., -9.), 260, 6., [0.1, 0.08], white())?;
    room.strewn(
        Vec3::ZERO,
        420,
        14.,
        [0.12, 0.06],
        dimmed(dead_leaf(), 0.85),
    )?;
    room.rubble(v(5., 0., -5.), 16, 2.2, false)?;
    room.ledgers(-Z * 7.4, Z, 8, 1)?;
    for k in BOTH {
        room.ledgers(X * (k * 3.6), X * k, 4, 1)?;
        room.lantern(v(k * 3.4, 4.6, 3.4), 3.2, 11.)?;
    }
    Ok(())
}

/// Four shafts round a pier, tied by rings, that carry the crossing.
fn clustered(room: &mut Room, p: Vec3) -> EngineResult<()> {
    let c = dimmed(limestone(), 0.95);
    block(
        &mut room.m.stone,
        p + Y * 0.25,
        [X, Y, Z],
        v(1., 0.4, 1.),
        0.07,
        &mut room.rng,
        dimmed(c, 0.8),
    )?;
    for i in 0..4 {
        let q = p + round(PI * (0.5 * i as f32 + 0.25)) * 0.62;
        turned(
            &mut room.m.stone,
            q + Y * 0.6,
            [
                (0., 0.34, 0.),
                (0.16, 0.34, 0.),
                (0.26, 0.25, 0.),
                (2.1, 0.23, 0.),
                (2.16, 0.31, 0.),
                (2.3, 0.31, 0.),
                (2.36, 0.23, 0.),
                (3.8, 0.22, 0.),
                (4.1, 0.38, 0.),
                (4.3, 0.42, 0.),
            ],
            14,
            dimmed(c, room.rng.range([0.85, 1.05])),
        )?;
    }
    block(
        &mut room.m.stone,
        p + Y * 5.06,
        [X, Y, Z],
        v(1.12, 0.2, 1.12),
        0.06,
        &mut room.rng,
        c,
    )?;
    room.m.stops.push((p + Y * 2.5, v(0.95, 2.5, 0.95)));
    Ok(())
}

/// A lancet recess with coffins on two shelves.
fn coffins(room: &mut Room, p: Vec3, out: Vec3) -> EngineResult<()> {
    let side = Y.cross(out);
    room.recess(p, out, [2.35, 4.1, 1.3], 1., false)?;
    for (n, y) in [0.62, 1.85].into_iter().enumerate() {
        let slab = v(1.16, 0.09, 0.62);
        block(
            &mut room.m.stone,
            p + out * 0.5 + Y * y,
            [side, Y, out],
            slab,
            0.03,
            &mut room.rng,
            dimmed(limestone(), 0.8),
        )?;
        if n == 1 && room.rng.f32() < 0.25 {
            continue;
        }
        let c = dimmed(rgb(106, 86, 68), room.rng.range([0.55, 0.95]));
        let at = p + out * 0.56 + Y * (y + 0.36);
        block(
            &mut room.m.enamel,
            at,
            [side, Y, out],
            v(0.98, 0.25, 0.31),
            0.05,
            &mut room.rng,
            c,
        )?;
        block(
            &mut room.m.enamel,
            at + Y * 0.3,
            [side, Y, out],
            v(1.02, 0.055, 0.35),
            0.03,
            &mut room.rng,
            dimmed(c, 1.12),
        )?;
        for x in [-0.7, 0., 0.7] {
            add_turned_box(
                &mut room.m.bronze,
                at + side * x + out * 0.32 + Y * 0.02,
                [side, Y, out],
                v(0.035, 0.26, 0.012),
                old_iron(),
            )?;
        }
        for x in [-0.35, 0.35] {
            hoop(
                &mut room.m.bronze,
                at + side * x + out * 0.34,
                side,
                Y,
                0.07,
                0.022,
                rgb(140, 110, 66),
            )?;
        }
    }
    if room.rng.f32() < 0.5 {
        let x = room.rng.range([-0.7, 0.7]);
        room.candles(p + out * 1.02 + side * x + Y * 0.05, 3, false)?;
    }
    Ok(())
}

/// White roses on a stem that climbs over a tomb and lies about it.
fn garland(room: &mut Room, p: Vec3, out: Vec3, count: usize) -> EngineResult<()> {
    let side = Y.cross(out);
    for k in BOTH {
        let line = [
            (p + side * (k * 2.1) - out * 1.9 - Y * 0.2, 0.09),
            (p + side * (k * 1.2) - out * 1.5 + Y * 0.35, 0.085),
            (p + side * (k * 0.86) - out * 0.8 + Y * 1.18, 0.07),
            (p + side * (k * 0.35) - out * 0.1 + Y * 1.5, 0.055),
            (p + side * (k * 0.8) + out * 0.7 + Y * 1.22, 0.04),
            (p + side * (k * 1.05) + out * 1.4 + Y * 0.5, 0.02),
        ];
        room.briar(&line, false)?;
        let line = parts::bent(&line);
        for _ in 0..count / 2 {
            let (q, r) = line[4 + (room.rng.f32() * 38.) as usize];
            let way = (Y * 0.8
                + side * (k * room.rng.range([0., 1.]))
                + round(room.rng.range([0., TAU])) * 0.6)
                .normalize();
            let size = room.rng.range([0.075, 0.13]);
            let q = q + round(room.rng.range([0., TAU])) * 0.1;
            room.rose(q + way * r, way, size, white())?;
        }
    }
    Ok(())
}

/// Walls laid of thigh bones, with skulls in courses.
pub(super) fn ossuary(room: &mut Room) -> EngineResult<()> {
    for k in BOTH {
        let (mut stacked, mut last) = (false, Vec3::ZERO);
        for i in 0..11 {
            let z = -5.4 + 1.02 * i as f32;
            let d = room.reach(v(0., 1.3, z), X * k, 8.);
            let p = v(k * (d - 0.1), 0., z);
            let here = d < 7. && room.free(p, 0.9);
            if here {
                bones(room, p, -X * k, 1.02)?;
            }
            // A stone jamb holds the pile wherever it begins or ends.
            if here != stacked {
                let q = v(if here { p.x } else { last.x }, 1.24, z - 0.51);
                block(
                    &mut room.m.stone,
                    q - X * (k * 0.2),
                    [X, Y, Z],
                    v(0.46, 1.3, 0.17),
                    0.05,
                    &mut room.rng,
                    dimmed(limestone(), 0.85),
                )?;
            }
            (stacked, last) = (here, p);
        }
        if stacked {
            block(
                &mut room.m.stone,
                last + v(-0.2 * k, 1.24, 0.51),
                [X, Y, Z],
                v(0.46, 1.3, 0.17),
                0.05,
                &mut room.rng,
                dimmed(limestone(), 0.85),
            )?;
        }
    }
    room.arch(v(0., 3., -2.), X, 8., [0.45, 0.6], false)?;
    room.arch(v(0., 3., 3.), X, 8., [0.45, 0.6], false)?;
    let d = room.reach(v(0., 1.2, 2.), Z, 9.);
    let p = v(0., 0., 1. + d);
    block(
        &mut room.m.stone,
        p + Y * 0.45,
        [X, Y, Z],
        v(1.2, 0.5, 0.5),
        0.06,
        &mut room.rng,
        dimmed(limestone(), 0.9),
    )?;
    block(
        &mut room.m.stone,
        p + Y * 1.02,
        [X, Y, Z],
        v(1.36, 0.1, 0.62),
        0.04,
        &mut room.rng,
        limestone(),
    )?;
    room.m.stops.push((p + Y * 0.55, v(1.3, 0.56, 0.6)));
    for x in [-0.95, 0.95] {
        room.candles(p + v(x, 1.13, 0.), 5, x > 0.)?;
    }
    skull(room, p + Y * 1.12, -Z)?;
    room.lantern(v(0., 3.6, 0.5), 3.4, 11.)?;
    room.strewn(Vec3::ZERO, 40, 6., [0.12, 0.05], rgb(88, 70, 50))
}

/// A round window of stone with no glass in it: rings, eight petals, and a
/// thorn between each two.
fn blind_rose(room: &mut Room, c: Vec3, out: Vec3) -> EngineResult<()> {
    let side = Y.cross(out);
    let tone = |k: f32| dimmed(limestone(), k);
    for (r, thick, stands, k) in [
        (1.95, 0.2, 0.05, 0.9),
        (1.55, 0.1, 0.12, 0.75),
        (0.42, 0.11, 0.14, 0.95),
    ] {
        hoop(
            &mut room.m.stone,
            c + out * stands,
            side,
            Y,
            r,
            thick,
            tone(k),
        )?;
    }
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let way = side * a.cos() + Y * a.sin();
        hoop(
            &mut room.m.stone,
            c + out * 0.1 + way * 0.98,
            side,
            Y,
            0.38,
            0.07,
            tone(0.85),
        )?;
        let b = a + PI / 8.;
        let thorn = side * b.cos() + Y * b.sin();
        lathe(
            &mut room.m.stone,
            c + out * 0.08 + thorn * 1.9,
            [thorn, out],
            &[(0., 0.16, 0.), (0.2, 0.1, 0.), (0.62, 0.012, 0.)],
            8,
            |_| tone(0.9),
        )?;
    }
    Ok(())
}

/// One stretch of the bone wall, `wide` metres.
fn bones(room: &mut Room, p: Vec3, out: Vec3, wide: f32) -> EngineResult<()> {
    let side = Y.cross(out);
    let bone = rgb(226, 208, 170);
    let deep = 0.42;
    for row in 0..15 {
        let y = 0.1 + 0.155 * row as f32;
        if row % 5 == 4 {
            for i in 0..5 {
                let x = wide * ((i as f32 + 0.5) / 5. - 0.5) + room.rng.range([-0.015, 0.015]);
                skull(
                    room,
                    p + side * x + out * (deep - 0.12) + Y * (y - 0.06),
                    out,
                )?;
            }
            continue;
        }
        let n = 8;
        for i in 0..n {
            let x = wide * ((i as f32 + 0.5 + 0.5 * (row % 2) as f32) / n as f32 - 0.5);
            let q = p + side * x + Y * y + out * room.rng.range([deep - 0.05, deep + 0.03]);
            let c = dimmed(bone, room.rng.range([0.7, 1.05]));
            // The end of a thigh bone: two knuckles.
            lathe(
                &mut room.m.stone,
                q - out * 0.3,
                [out, side],
                &[
                    (0., 0.04, 0.),
                    (0.24, 0.045, 0.),
                    (0.3, 0.07, 0.),
                    (0.35, 0.03, 0.),
                ],
                6,
                |_| c,
            )?;
        }
    }
    room.stop(p + out * 0.2 + Y * 1.2, out, v(wide * 0.5, 1.2, 0.24));
    Ok(())
}

fn skull(room: &mut Room, p: Vec3, out: Vec3) -> EngineResult<()> {
    let side = Y.cross(out);
    let c = dimmed(rgb(236, 220, 186), room.rng.range([0.6, 1.]));
    let r = 0.092;
    lathe(
        &mut room.m.stone,
        p - out * 0.09 + Y * 0.13,
        [out, side],
        &[
            (0., 0.02, 0.),
            (0.02, r * 0.62, 0.),
            (0.07, r, 0.),
            (0.14, r * 0.95, 0.),
            (0.185, r * 0.62, 0.),
            (0.195, r * 0.3, 0.),
        ],
        10,
        |_| c,
    )?;
    add_turned_box(
        &mut room.m.stone,
        p + out * 0.06 + Y * 0.045,
        [side, Y, out],
        v(0.045, 0.035, 0.035),
        dimmed(c, 0.9),
    )?;
    let dark = rgb(26, 20, 16);
    for k in BOTH {
        let eye = p + out * 0.085 + side * (k * 0.036) + Y * 0.125;
        lathe(
            &mut room.m.cloth,
            eye,
            [out, side],
            &[(0., 0.024, 0.), (0.018, 0.02, 0.)],
            6,
            |_| dark,
        )?;
    }
    Ok(())
}
