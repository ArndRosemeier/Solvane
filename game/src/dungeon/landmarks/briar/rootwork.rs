//! Where the briar broke in: the root cellar, the foot of the dry well, and
//! the arches along the passages.
use super::parts::round;
use super::*;

/// The passages of the crypt are dressed stone, the others brick.
const STONE_WAYS: [&str; 4] = [
    "burial_way",
    "ossuary_way",
    "mourners_stair",
    "gardeners_tunnel",
];
/// The passages the briar has taken.
const BRIAR_WAYS: [&str; 6] = [
    "cellar_to_roots",
    "cells_to_roots",
    "well_steps",
    "burial_way",
    "mourners_stair",
    "gardeners_tunnel",
];

pub(super) fn root_cellar(room: &mut Room) -> EngineResult<()> {
    // What is left of the larder.
    for i in 0..12 {
        let out = round(TAU * i as f32 / 12. + 0.12);
        let d = room.reach(Y * 1.4, out, 14.);
        let p = out * (d - 0.15);
        if d < 13.5 && d > 5. && room.free(p, 2.1) {
            if i % 2 == 0 {
                room.recess(p, -out, [2.8, 3.3, 1.1], 0., true)?;
            }
            room.larder(p - out * 0.3, -out, 2.5)?;
        }
    }
    for i in 0..7 {
        let a = TAU * i as f32 / 7. + 0.35;
        limb(room, a, 0.42 + 0.1 * (i % 3) as f32)?;
    }
    for (p, n) in [(v(-3.6, 0., -4.2), 26), (v(4.6, 0., -3.2), 18)] {
        if room.free(p, 0.3) {
            basket(room, p, n)?;
        }
    }
    for a in [0.6, 2., 3.4, 4.9] {
        cellars::hanging(room, round(a) * 4. + Y * 4., 8)?;
    }
    room.m.lamps.push((v(-2.5, 4.4, -2.), heart_red(), 6., 11.));
    for p in [v(4.4, 3.2, 1.4), v(-5., 3., 2.6)] {
        room.lantern(p, 3.6, 11.)?;
    }
    room.strewn(Vec3::ZERO, 340, 8.5, [0.12, 0.06], dead_leaf())?;
    room.rubble(v(3., 0., 3.4), 34, 5., true)
}

/// One great root from the vault over the heading `a`, down across the room.
fn limb(room: &mut Room, a: f32, r: f32) -> EngineResult<()> {
    let up = (round(a) + Y * 1.1).normalize();
    let from = Y * 2.5;
    let d = room.reach(from, up, 16.);
    let head = from + up * (d + 0.6);
    let wall = room.reach(Y * 1.6, round(a + 0.5), 13.).min(12.);
    let foot = round(a + 0.5) * (wall - 1.3);
    if !room.free(foot, 1.2) {
        // Over a doorway it only looks down.
        let end = head * 0.7 + Y * 0.2;
        return room.briar(
            &[
                (head, r),
                (head * 0.86 - Y * 0.7, r * 0.8),
                (end - Y * 1.1, r * 0.4),
                (end - Y * 1.5 + round(a + 1.) * 1.2, 0.04),
            ],
            true,
        );
    }
    let y = room.ground(foot).unwrap_or(0.);
    let bow = round(a + 0.25) * (wall * 0.62);
    let path = [
        (head, r * 1.1),
        (bow + Y * (head.y * 0.62), r),
        (foot * 0.86 + Y * 2.1, r * 0.92),
        (foot + Y * (y + 0.35), r * 0.8),
        (round(a + 0.95) * (wall - 1.2) + Y * (y + 0.12), r * 0.5),
        (round(a + 1.25) * (wall - 0.9) - Y * 0.5, r * 0.2),
    ];
    room.briar(&path, true)?;
    room.stop(foot + Y * 1.1, Z, v(r, 1.1, r));
    Ok(())
}

/// A basket on its side and the turnips that rolled out of it.
fn basket(room: &mut Room, p: Vec3, count: usize) -> EngineResult<()> {
    let way = (round(0.8) + Y * 0.18).normalize();
    let side = Y.cross(way).normalize();
    let straw = rgb(136, 102, 62);
    let y = room.ground(p).unwrap_or(0.);
    let c = p + Y * (y + 0.36);
    lathe(
        &mut room.m.cloth,
        c,
        [way, side],
        &[
            (0.05, 0.05, 0.),
            (0., 0.27, 0.02),
            (0.3, 0.36, 0.03),
            (0.62, 0.4, 0.03),
            (0.66, 0.43, 0.),
            (0.64, 0.37, 0.),
            (0.2, 0.3, 0.),
            (0.1, 0.05, 0.),
        ],
        24,
        |k| dimmed(straw, if k % 2 == 0 { 0.95 } else { 0.68 }),
    )?;
    room.stop(c, way, v(0.36, 0.36, 0.34));
    for _ in 0..count {
        let q = p + way * 0.7 + round(room.rng.range([0., TAU])) * room.rng.range([0., 1.1]);
        let Some(y) = room.ground(q) else { continue };
        let r = room.rng.range([0.06, 0.1]);
        let up = (Y + round(room.rng.range([0., TAU])) * 0.8).normalize();
        let at = v(q.x, y + r * 0.85, q.z) - up * r;
        let tones = [rgb(206, 196, 172), rgb(158, 92, 118)];
        lathe(
            &mut room.m.cloth,
            at,
            [up, up.any_orthonormal_vector()],
            &[
                (-r * 0.7, 0.004, 0.),
                (0., r * 0.5, 0.),
                (r * 0.7, r, 0.),
                (r * 1.5, r * 0.86, 0.),
                (r * 1.85, r * 0.2, 0.),
            ],
            9,
            |k| tones[k % 3 / 2],
        )?;
    }
    Ok(())
}

pub(super) fn well_house(room: &mut Room) -> EngineResult<()> {
    for i in 0..2 {
        room.arch(
            Y * 5.,
            round(PI * 0.5 * i as f32 + PI * 0.25),
            9.,
            [0.5, 0.6],
            false,
        )?;
    }
    room.beam_of_light(
        v(0., 9.1, 0.),
        v(0.5, 0.1, -0.6),
        [2.6, 3.4],
        daylight(),
        0.9,
    )?;
    room.m.lamps.push((v(0., 6.4, 0.), daylight(), 6., 11.));
    room.strewn(Vec3::ZERO, 240, 4.6, [0.12, 0.06], dead_leaf())?;
    room.rubble(v(-2.6, 0., -2.4), 16, 1.6, false)?;
    // The bucket and its rope, cut when the well was closed.
    let p = v(-2.7, 0., 1.5);
    let y = room.ground(p).unwrap_or(0.);
    let way = (X * 0.5 + Z + Y * 0.1).normalize();
    let c = p + Y * (y + 0.2);
    let tone = |k: usize| dimmed(oak(), 0.6 + 0.08 * (k % 4) as f32);
    lathe(
        &mut room.m.enamel,
        c,
        [way, Y.cross(way).normalize()],
        &[
            (0., 0.17, 0.),
            (0.36, 0.21, 0.01),
            (0.37, 0.185, 0.),
            (0.05, 0.15, 0.),
        ],
        16,
        tone,
    )?;
    for t in [0.07, 0.29] {
        hoop(
            &mut room.m.bronze,
            c + way * t,
            Y.cross(way).normalize(),
            way.cross(Y.cross(way)).normalize(),
            0.182 + t * 0.11,
            0.03,
            old_iron(),
        )?;
    }
    for i in 0..5 {
        let q = p + v(0.5 + 0.02 * i as f32, y + 0.03 + 0.035 * i as f32, 0.7);
        hoop(
            &mut room.m.cloth,
            q,
            X,
            Z,
            0.24 - 0.02 * i as f32,
            0.045,
            rgb(132, 110, 78),
        )?;
    }
    for a in [0.9, 3.6] {
        let out = round(a);
        let d = room.reach(Y * 5., out, 9.);
        let foot = out * (room.reach(Y, out, 9.) - 0.5);
        if d < 8.5 && room.free(foot, 0.7) {
            room.briar(
                &[
                    (out * (d + 0.3) + Y * 5.4, 0.22),
                    (out * (d - 0.4) + Y * 3.6, 0.2),
                    (foot + Y * 1.6, 0.17),
                    (foot + Y * 0.1, 0.13),
                    (foot + round(a + 1.4) * 1.3 + Y * 0.04, 0.05),
                ],
                true,
            )?;
        }
    }
    Ok(())
}

/// The arches along one passage, and the briar where it has come through.
pub(super) fn passage(room: &mut Room, run: &stand::Run) -> EngineResult<()> {
    let brick = !STONE_WAYS.contains(&run.id.as_str());
    let taken = BRIAR_WAYS.contains(&run.id.as_str());
    let [wide, high] = run.size;
    for (n, &(p, way)) in run.frames.iter().enumerate() {
        let across = way.cross(Y).normalize();
        let c = p + Y * high * 0.42;
        let feet = room.arch(c, across, wide, [0.5, 0.72], brick)?;
        for (foot, k) in feet.into_iter().flatten().zip([1., -1.]) {
            let at = foot + across * (k * 0.12);
            // Its own floor: the passage may climb here.
            let floor = room.ground(v(at.x, p.y, at.z)).unwrap_or(p.y);
            post(room, at, across * -k, floor)?;
        }
        if taken && n % 2 == 1 {
            let k = if n % 4 == 1 { 1. } else { -1. };
            creeper(room, p, way, across * k, high)?;
        }
        if n % 3 == 0 {
            cellars::hanging(room, p + way * 2.6 + Y * 2.5, 4)?;
        }
    }
    Ok(())
}

/// The dressed post under one foot of an arch, facing `out`.
fn post(room: &mut Room, head: Vec3, out: Vec3, floor: f32) -> EngineResult<()> {
    let side = Y.cross(out);
    let up = head.y - floor + 0.1;
    if up < 0.5 {
        return Ok(());
    }
    let n = (up / 0.5).round().max(1.) as usize;
    let h = up / n as f32;
    for i in 0..n {
        let more = if i == 0 || i + 1 == n { 0.08 } else { 0. };
        let c = dimmed(
            limestone(),
            room.rng.range([0.6, 0.98]) * if i == 0 { 0.82 } else { 1. },
        );
        let half = v(0.36 + more, h * 0.5 - 0.007, 0.27 + more);
        block(
            &mut room.m.stone,
            v(head.x, floor + h * (i as f32 + 0.5) - 0.05, head.z),
            [side, Y, out],
            half,
            0.045,
            &mut room.rng,
            c,
        )?;
    }
    room.stop(
        v(head.x, floor + up * 0.5, head.z),
        out,
        v(0.36, up * 0.5, 0.27),
    );
    Ok(())
}

/// A stem along one wall of a passage, from the vault to the floor.
fn creeper(room: &mut Room, p: Vec3, way: Vec3, to: Vec3, high: f32) -> EngineResult<()> {
    let at = |s: f32, y: f32, most: f32| {
        let from = p + way * s + Y * y;
        from + to * (room.reach(from, to, 5.).min(most) - 0.12)
    };
    let r = 0.16;
    let path = [
        (at(0.8, high * 0.9, 1.2) + Y * 0.5, r),
        (at(1.6, high * 0.7, 2.6), r),
        (at(2.7, high * 0.42, 3.4), r * 0.9),
        (at(3.4, 0.7, 3.4), r * 0.8),
        (at(4.6, 0.12, 3.4), r * 0.55),
        (at(6., -0.1, 3.4), 0.03),
    ];
    room.briar(&path, true)
}
