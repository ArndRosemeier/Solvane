//! Two rings of cells round a post. The servants who had seen what the Lady
//! did were put here a week before the last dinner.
use super::parts::round;
use super::*;

/// From the middle to a side under the gallery, and over it.
const LOW_R: f32 = 11.;
const HIGH_R: f32 = 15.;
const GALLERY_Y: f32 = 6.;

pub(super) fn cells(room: &mut Room) -> EngineResult<()> {
    let mut count = 0;
    for i in 0..8 {
        let out = round(PI * 0.25 * i as f32);
        let side = Y.cross(out);
        for (y, r, step, size) in [
            (0., LOW_R, 3.05, [2., 3., 1.25]),
            (GALLERY_Y, HIGH_R, 3.5, [2.2, 3.3, 1.2]),
        ] {
            for j in -1..=1 {
                let from = side * (step * j as f32) + out * (r - 3.) + Y * y;
                let d = room.reach(from + Y * 1.6, out, 7.);
                let p = from + out * (d + 3. - 3.);
                if d > 4.4
                    || !room.free(p, size[0] * 0.5 + 0.7)
                    || !room.free(from, size[0] * 0.5 + 0.2)
                {
                    continue;
                }
                count += 1;
                cell(room, p, -out, size, count)?;
            }
        }
        gallery(room, out)?;
        // Ribs that gather over the post.
        let a = round(PI * (0.25 * i as f32 + 0.125));
        if i < 4 {
            room.arch(Y * 10., a, 18., [0.7, 0.8], true)?;
        }
    }
    post(room)?;
    room.rubble(v(5.5, 0., -5.), 20, 2.4, true)?;
    room.strewn(v(0., 0., 0.), 160, 10., [0.34, 0.02], rgb(146, 124, 76))?;
    room.strewn(Vec3::ZERO, 260, 10.5, [0.11, 0.06], dead_leaf())?;
    for a in [0.4, 2.2, 3.7, 5.3] {
        cellars::hanging(room, round(a) * 7. + Y * 9., 6)?;
    }
    for a in [0.9, 2.5, 4., 5.6] {
        room.lantern(round(a) * 8.6 + Y * 7.6, 4.6, 14.)?;
    }
    room.beam_of_light(
        v(0., 15., 0.),
        v(-1.4, 0.5, 1.),
        [2.2, 5.5],
        daylight(),
        0.5,
    )?;
    room.m.lamps.push((v(2.4, 11., 0.), daylight(), 13., 17.));
    Ok(())
}

/// One cell: bars, straw, a bowl, a chain; some of the doors stand open.
fn cell(room: &mut Room, p: Vec3, out: Vec3, size: [f32; 3], n: usize) -> EngineResult<()> {
    let side = Y.cross(out);
    room.recess(p, out, size, 0., true)?;
    let [wide, high, deep] = size;
    let front = p + out * (deep - 0.12);
    // One a doctor would remember: the door is off and a candle burns in it.
    let kept = n == 5;
    if !kept {
        let ajar = if n % 4 == 1 {
            room.rng.range([50., 95.])
        } else {
            0.
        };
        room.bars(front, out, [wide - 0.02, high], ajar)?;
    }
    let mid = p + out * (deep * 0.42);
    for _ in 0..22 {
        let q = mid
            + side * room.rng.range([-0.8, 0.8])
            + out * room.rng.range([-0.3, 0.35])
            + Y * room.rng.range([0.03, 0.08]);
        let way = (round(room.rng.range([0., TAU])) + Y * room.rng.range([-0.1, 0.3])).normalize();
        parts::leaf(
            &mut room.m.cloth,
            q,
            way,
            [0.42, 0.02],
            dimmed(rgb(150, 126, 74), room.rng.range([0.5, 1.])),
        )?;
    }
    let ring = p + out * 0.16 + side * (wide * 0.3) + Y * 1.5;
    hoop(&mut room.m.bronze, ring, side, Y, 0.09, 0.03, old_iron())?;
    beam(
        &mut room.m.bronze,
        ring + Y * 0.09,
        ring + Y * 0.09 - out * 0.7,
        0.04,
        old_iron(),
    )?;
    room.m.chain(
        ring - Y * 0.08,
        ring - Y * 0.95 + out * 0.1,
        0.1,
        old_iron(),
    )?;
    if kept {
        room.candles(mid - side * 0.4 + Y * 0.06, 5, true)?;
        // The days, five to a bundle.
        for i in 0..23 {
            let q =
                p + out * 0.2 + side * (0.075 * i as f32 + 0.06 * (i / 5) as f32 - 0.85) + Y * 1.35;
            beam(
                &mut room.m.cloth,
                q,
                q + Y * 0.2 + side * 0.015,
                0.018,
                rgb(206, 200, 186),
            )?;
        }
    }
    Ok(())
}

/// The edge of the gallery on one side of the ring, and its iron rail.
fn gallery(room: &mut Room, out: Vec3) -> EngineResult<()> {
    let side = Y.cross(out);
    let half = LOW_R * (PI * 0.125).tan();
    let n = 6;
    let step = 2. * half / n as f32;
    for i in 0..n {
        let x = step * (i as f32 + 0.5) - half;
        let from = side * x + out * (LOW_R - 3.) + Y * (GALLERY_Y - 0.4);
        let d = room.reach(from, out, 6.);
        if d > 5.5 {
            continue;
        }
        let edge = from + out * d;
        let c = dimmed(limestone(), room.rng.range([0.62, 0.95]));
        let at = v(edge.x, GALLERY_Y - 0.12, edge.z) + out * 0.1;
        block(
            &mut room.m.stone,
            at,
            [side, Y, out],
            v(step * 0.5 - 0.01, 0.24, 0.5),
            0.05,
            &mut room.rng,
            c,
        )?;
        // Corbels, and a rail with some of it gone.
        block(
            &mut room.m.stone,
            at - Y * 0.42 + out * 0.14,
            [side, Y, out],
            v(0.16, 0.22, 0.34),
            0.05,
            &mut room.rng,
            dimmed(c, 0.85),
        )?;
        let foot = at + Y * 0.2 - out * 0.1;
        beam(&mut room.m.bronze, foot, foot + Y * 1.12, 0.075, old_iron())?;
        if room.rng.f32() < 0.78 {
            for y in [0.6, 1.08] {
                beam(
                    &mut room.m.bronze,
                    foot + Y * y - side * step * 0.02,
                    foot + side * step * 0.98 + Y * y,
                    0.05,
                    old_iron(),
                )?;
            }
        }
    }
    Ok(())
}

/// The post with its irons, over a drain nobody looks into twice.
fn post(room: &mut Room) -> EngineResult<()> {
    let c = dimmed(limestone(), 0.78);
    let top = 6. + room.reach(Y * 6., Y, 14.);
    turned(
        &mut room.m.stone,
        Vec3::ZERO,
        [
            (-0.1, 1.5, 0.),
            (0.5, 1.46, 0.),
            (0.7, 1.12, 0.),
            (0.95, 0.92, 0.04),
            (5.4, 0.86, 0.04),
            (5.7, 1.06, 0.),
            (6., 1.08, 0.),
            (6.2, 0.86, 0.04),
            (top - 1.6, 0.8, 0.04),
            (top - 0.8, 1.3, 0.),
            (top + 0.3, 2.2, 0.),
        ],
        16,
        c,
    )?;
    room.m.stops.push((Y * 3., v(1.1, 3., 1.1)));
    for y in [1.7, 3.3, 9.6] {
        hoop(&mut room.m.bronze, Y * y, X, Z, 0.95, 0.15, old_iron())?;
    }
    for i in 0..6 {
        let out = round(TAU * i as f32 / 6. + 0.3);
        let ring = out * 1.05 + Y * 3.3;
        hoop(&mut room.m.bronze, ring, out, Y, 0.13, 0.04, old_iron())?;
        let end = out * room.rng.range([1.5, 2.1]) + Y * 0.12;
        room.m
            .chain(ring - Y * 0.1, end, 0.17, dimmed(old_iron(), 0.85))?;
    }
    for i in 0..4 {
        let out = round(PI * 0.5 * i as f32 + PI * 0.125);
        let from = out * 1. + Y * 9.6;
        let d = room.reach(from, out, 17.);
        if d < 16.5 {
            room.m
                .chain(from, from + out * (d + 0.2) - Y * 0.7, 0.34, old_iron())?;
        }
    }
    // The drain's kerb and grating round the post.
    for i in 0..16 {
        let a = TAU * (i as f32 + 0.5) / 16.;
        let out = round(a);
        let tone = dimmed(limestone(), room.rng.range([0.55, 0.85]));
        block(
            &mut room.m.stone,
            out * 3.05 + Y * 0.06,
            [Y.cross(out), Y, out],
            v(0.58, 0.13, 0.3),
            0.04,
            &mut room.rng,
            tone,
        )?;
        for k in 0..2 {
            let d = round(a + 0.098 * k as f32 * 2.);
            beam(
                &mut room.m.bronze,
                d * 1.4 + Y * 0.13,
                d * 2.86 + Y * 0.11,
                0.06,
                dimmed(old_iron(), 0.8),
            )?;
        }
    }
    hoop(&mut room.m.bronze, Y * 0.12, X, Z, 2.1, 0.07, old_iron())
}
