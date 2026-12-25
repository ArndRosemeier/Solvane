//! The room under the orangery, where the briar was planted.
use super::parts::round;
use super::*;

/// Where the taproot comes down: off the middle, so the way in stays open.
const TAP: Vec3 = v(0., 0., 7.);
const HEART_Y: f32 = 3.7;

/// The heart in the world.
pub(super) fn beating(w: &Warren) -> EngineResult<Vec3> {
    let at = Stand::new(w, "heart")?.at;
    Ok(at.to_matrix().transform_point3(TAP + Y * HEART_Y))
}

pub(super) fn heart(room: &mut Room) -> EngineResult<()> {
    for i in 0..4 {
        room.arch(
            Y * 8.,
            round(PI * (0.25 * i as f32 + 0.125)),
            27.,
            [0.8, 1.],
            false,
        )?;
    }
    for i in 0..16 {
        let out = round(TAU * i as f32 / 16.);
        let d = room.reach(Y * 1.5, out, 24.);
        let p = out * d;
        if d < 23. && room.free(p, 2.2) {
            if i % 2 == 0 {
                room.recess(p, -out, [4., 7., 1.7], 1., false)?;
                room.candles(p - out * 1.2 + Y * 0.1, 6, i % 4 == 0)?;
                climbing(room, p, -out)?;
            } else {
                room.pier(out * (d - 0.2) + Y * 8., -out, [0.55, 0.45])?;
            }
        }
    }
    graves(room)?;
    taproot(room)?;
    runners(room)?;
    // What the roots hold: a bier, and over it what beats.
    block(
        &mut room.m.stone,
        TAP + Y * 0.3,
        [X, Y, Z],
        v(1.7, 0.5, 1.05),
        0.07,
        &mut room.rng,
        dimmed(limestone(), 0.7),
    )?;
    block(
        &mut room.m.stone,
        TAP + Y * 0.95,
        [X, Y, Z],
        v(1.5, 0.16, 0.85),
        0.05,
        &mut room.rng,
        dimmed(limestone(), 0.85),
    )?;
    flesh(room, TAP + Y * HEART_Y)?;
    for (p, power, reach) in [
        (TAP + v(0., HEART_Y, -3.2), 26., 20.),
        (TAP + v(3.4, 1.6, 0.6), 7., 11.),
        (TAP + v(-3.4, 1.6, 0.6), 7., 11.),
    ] {
        room.m.lamps.push((p, heart_red(), power, reach));
    }
    room.strewn(TAP - Z * 1.5, 1300, 11.5, [0.2, 0.15], rgb(190, 34, 56))?;
    room.strewn(v(0., 0., -4.), 420, 17., [0.17, 0.13], rgb(150, 28, 46))?;
    // A warm wash along the wall, so its graves can be read.
    for i in 0..4 {
        let out = round(TAU * (i as f32 + 0.5) / 4.);
        let d = room.reach(Y * 3., out, 24.).min(22.);
        room.lantern(out * (d - 3.2) + Y * 5.2, 6., 16.)?;
    }
    let pale = rgb(120, 190, 190);
    room.m.lamps.push((v(0., 15., -4.), pale, 24., 25.));
    room.beam_of_light(v(1., 21., 5.), v(-1., 0.4, -2.), [4., 9.], pale, 0.38)?;
    for a in [0.3, 1.9, 3.6, 5.2] {
        cellars::hanging(room, round(a) * 11. + Y * 7., 9)?;
    }
    Ok(())
}

/// A heart as tall as a man: two uneven lobes that run down to one point,
/// and the great vessels out of its top into the stems.
fn flesh(room: &mut Room, c: Vec3) -> EngineResult<()> {
    let tip = c + v(0.15, -1.65, -0.1);
    for (k, top, wide) in [(-1f32, 1.05, 1.), (1., 0.8, 0.88)] {
        let head = c + v(k * 0.48, top, 0.);
        let way = (head - tip).normalize();
        let long = head.distance(tip) + 0.45;
        let profile: [(f32, f32, f32); 19] = std::array::from_fn(|i| {
            let t = i as f32 / 18.;
            let round = (PI * t.powf(0.72)).sin().max(0.).powf(0.8);
            (long * t, 0.02 + 0.98 * wide * round, 0.035 * round)
        });
        lathe(&mut room.veins, tip, [way, X], &profile, 40, |_| {
            heart_red()
        })?;
    }
    for (a, r, out) in [
        (0.4, 0.26, 1.7),
        (2.3, 0.2, 1.9),
        (4., 0.23, 1.8),
        (5.3, 0.15, 2.),
    ] {
        let d = round(a);
        let from = c + Y * 0.9 + d * 0.3;
        rib(
            &mut room.veins,
            [
                (from, r),
                (from + Y * 0.8 + d * 0.15, r * 0.95),
                (from + Y * 1.4 + d * 0.6, r * 0.7),
                (from + Y * 1.7 + d * out, r * 0.25),
            ],
            heart_red(),
        )?;
    }
    Ok(())
}

/// The wall between the recesses and the piers: sealed graves one above the
/// other, each behind its slab, some of them pushed open from inside.
fn graves(room: &mut Room) -> EngineResult<()> {
    for i in 0..16 {
        let out = round(TAU * (i as f32 + 0.5) / 16.);
        let side = Y.cross(out);
        for row in 0..5 {
            let y = 1.1 + 1.55 * row as f32;
            let d = room.reach(Y * y, out, 24.);
            if d > 23. || (row == 0 && !room.free(out * d, 1.4)) {
                break;
            }
            let c = out * (d - 0.02) + Y * y;
            let old = room.rng.range([0.62, 0.95]);
            let frame = dimmed(limestone(), old * 0.8);
            block(
                &mut room.m.stone,
                c - Y * 0.7,
                [side, Y, out],
                v(1.2, 0.09, 0.3),
                0.03,
                &mut room.rng,
                frame,
            )?;
            if room.rng.f32() < 0.2 {
                // Only the dark behind the slab, and the briar in it.
                add_turned_box(
                    &mut room.m.cloth,
                    c - out * 0.04,
                    [side, Y, out],
                    v(1., 0.56, 0.16),
                    rgb(14, 10, 10),
                )?;
                let tip = c - out * 0.9 - Y * 0.5;
                room.briar(
                    &[
                        (c + out * 0.3, 0.14),
                        (c - out * 0.35 + side * 0.3, 0.12),
                        (tip, 0.09),
                        (tip - Y * 0.9 + side * 0.4, 0.03),
                    ],
                    false,
                )?;
                room.rose(tip - out * 0.1, -out, 0.2, rgb(160, 26, 44))?;
                continue;
            }
            block(
                &mut room.m.stone,
                c,
                [side, Y, out],
                v(1.04, 0.58, 0.2),
                0.05,
                &mut room.rng,
                dimmed(limestone(), old),
            )?;
            for line in 0..3 {
                let wide = room.rng.range([0.3, 0.7]);
                add_turned_box(
                    &mut room.m.cloth,
                    c - out * 0.2 + Y * (0.26 - 0.2 * line as f32),
                    [side, Y, out],
                    v(wide, 0.028, 0.012),
                    rgb(52, 42, 38),
                )?;
            }
        }
    }
    Ok(())
}

/// A stem that grew up out of a grave recess and over its arch.
fn climbing(room: &mut Room, p: Vec3, out: Vec3) -> EngineResult<()> {
    let side = Y.cross(out);
    for k in BOTH {
        let wild = room.rng.range([0.8, 1.2]);
        let line = [
            (p + side * (k * 0.6) + out * 3.2 - Y * 0.3, 0.14),
            (p + side * (k * 1.3) + out * 2.1 + Y * 0.3, 0.2),
            (p + side * (k * 2.25 * wild) + out * 1.8 + Y * 2.4, 0.18),
            (p + side * (k * 2.5) + out * 1.75 + Y * 4.8, 0.15),
            (p + side * (k * 1.5) + out * 1.8 + Y * 7.2, 0.12),
            (p + side * (k * 0.5 * wild) + out * 1.5 + Y * 8.3, 0.1),
            (p + side * (k * 0.9) - out * 0.8 + Y * 9.4, 0.07),
        ];
        room.briar(&line, k > 0.)?;
        let line = parts::bent(&line);
        for _ in 0..9 {
            let (q, r) = line[10 + (room.rng.f32() * 32.) as usize];
            let way =
                (out + round(room.rng.range([0., TAU])) * 0.6 + Y * room.rng.range([-0.2, 0.7]))
                    .normalize();
            let size = room.rng.range([0.13, 0.24]);
            room.rose(q + way * (r + 0.05), way, size, rgb(160, 26, 44))?;
        }
    }
    Ok(())
}

/// Stems that crept over the floor from the taproot to the walls and up
/// them, clear of the way in.
fn runners(room: &mut Room) -> EngineResult<()> {
    for i in 0..13 {
        let a = -0.75 + (PI + 1.5) * i as f32 / 12.;
        let out = round(a);
        let d = room.reach(TAP + Y * 1.6, out, 26.);
        let foot = TAP + out * d;
        if d > 25. || !room.free(foot, 1.5) {
            continue;
        }
        let side = Y.cross(out);
        let bend = |room: &mut Room| side * room.rng.range([-1.4, 1.4]);
        let low = |room: &Room, p: Vec3| room.ground(v(p.x, 0.4, p.z)).unwrap_or(0.);
        let mut path = vec![];
        for t in [0.24, 0.45, 0.66, 0.86] {
            let p = TAP + out * (d * t) + bend(room);
            path.push((v(p.x, low(room, p) + 0.06, p.z), 0.3 - 0.12 * t));
        }
        let mut wall = foot + bend(room) * 0.4;
        for y in [1.6, 4.4, 7.4, 10.4] {
            wall += bend(room) * 0.7;
            let from = v(wall.x, y, wall.z) - out * 5.;
            let r = room.reach(from, out, 14.);
            if r >= 13.9 {
                break;
            }
            path.push((from + out * (r - 0.1), 0.2 - 0.012 * y));
        }
        // It ends in the joint it came to break.
        if let Some(&(p, r)) = path.last() {
            path.push((p + Y * 0.9 + out * 0.9, r * 0.7));
        }
        room.briar(&path, true)?;
        let line = parts::bent(&path);
        for _ in 0..8 {
            let (q, r) = line[14 + (room.rng.f32() * 29.) as usize];
            let way = (Y * 0.5 - out * 0.8 + round(room.rng.range([0., TAU])) * 0.5).normalize();
            let size = room.rng.range([0.14, 0.24]);
            room.rose(q + way * (r + 0.05), way, size, rgb(160, 26, 44))?;
        }
    }
    Ok(())
}

/// Nine stems that come down together from the orangery, open round the
/// heart and run out over the floor.
fn taproot(room: &mut Room) -> EngineResult<()> {
    const STEMS: usize = 9;
    let top = 6. + room.reach(TAP + Y * 6., Y, 24.);
    for i in 0..STEMS {
        // They part in front, where the heart shows.
        let a = 0.95 - PI * 0.5 + (TAU - 1.9) * (i as f32 + 0.25) / (STEMS as f32 - 0.5) - 0.72;
        let r = room.rng.range([0.5, 0.72]);
        let far = room.rng.range([7., 10.5]);
        let at = |turn: f32, out: f32, y: f32| TAP + round(a + turn) * out + Y * y;
        let end = at(1.55, far, 0.);
        // The floor in front of the bier stays clear for whoever comes.
        let far = if end.z < -1. { far * 0.62 } else { far };
        let path = [
            (at(-1.5, 1.6, top + 1.), r * 1.15),
            (at(-0.9, 1.05, top * 0.72), r * 1.1),
            (at(-0.25, 0.95, top * 0.5), r * 1.1),
            (at(0.25, 1.35, 6.6), r * 1.05),
            (at(0.6, 2.5, 4.3), r),
            (at(0.85, 3., 2.2), r * 0.95),
            (at(1.05, 3.9, 0.7), r * 0.8),
            (at(1.3, far * 0.72, 0.18), r * 0.52),
            (at(1.55, far, -0.3), r * 0.18),
        ];
        room.briar(&path, true)?;
        let foot = at(0.95, 3.3, 0.8);
        room.stop(foot, Z, v(0.7, 0.8, 0.7));
        // Side stems that carry the roses.
        let line = parts::bent(&path);
        for k in 0..3 {
            let (p, _) = line[9 + 5 * k];
            let out = round(a + 0.4 * k as f32);
            let tip = p + out * 1.9 + Y * room.rng.range([-0.3, 0.9]);
            room.briar(
                &[(p, 0.13), (p + out * 0.9 + Y * 0.45, 0.09), (tip, 0.03)],
                false,
            )?;
            for _ in 0..3 {
                let way = (out
                    + Y * room.rng.range([-0.2, 0.9])
                    + round(room.rng.range([0., TAU])) * 0.5)
                    .normalize();
                let q = p.lerp(tip, room.rng.range([0.5, 1.])) + Y * 0.12;
                let size = room.rng.range([0.13, 0.22]);
                room.rose(q, way, size, rgb(150, 22, 38))?;
            }
        }
    }
    room.stop(TAP + Y * 3., Z, v(2.1, 3., 2.1));
    // Fine roots under the vault, reaching for the walls.
    for i in 0..10 {
        let a = TAU * i as f32 / 10.;
        let from = TAP + Y * (top - 1.5) + round(a) * 0.9;
        let out = (round(a) + Y * 0.12).normalize();
        let d = room.reach(from, out, 18.).min(9.);
        room.briar(
            &[
                (from, 0.3),
                (from + out * d * 0.4 - Y * 0.5, 0.24),
                (from + out * d * 0.8, 0.16),
                (from + out * (d + 0.5) + Y * 0.3, 0.08),
            ],
            true,
        )?;
    }
    Ok(())
}
