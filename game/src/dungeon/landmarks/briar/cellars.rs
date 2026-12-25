//! The wine cellar under the kitchen garden and the bottle store behind it.
use super::parts::round;
use super::*;

/// Middle of the rock piers from the middle of the nave, and their spacing.
const PIER_X: f32 = 5.4;
const BAY_M: f32 = 6.;
/// Height of the nave's springing.
const SPRING: f32 = 3.4;

pub(super) fn wine_cellar(room: &mut Room) -> EngineResult<()> {
    for k in -3..=3 {
        let z = BAY_M * k as f32;
        room.arch(v(0., SPRING, z), X, 7., [0.75, 0.95], true)?;
        for s in BOTH {
            let p = v(s * PIER_X, 0., z);
            if room.free(p, 0.6) {
                footing(room, p)?;
            }
        }
    }
    for (n, s) in BOTH.into_iter().enumerate() {
        for i in 0..6 {
            let z = BAY_M * (i as f32 - 2.5);
            room.arch(v(s * PIER_X, 2.3, z), Z, 4.5, [0.5, 1.5], true)?;
            let p = v(s * 9.1, 0., z);
            if room.free(p, 1.4) {
                bay(room, p, -X * s, (i + n * 2) % 6)?;
            }
        }
    }
    // Where the grate lets the day in.
    let z = 13.;
    room.beam_of_light(
        v(0., 9., z),
        v(-0.7, 0.05, z - 0.9),
        [2.5, 3.6],
        daylight(),
        1.,
    )?;
    room.m.lamps.push((v(0., 5.6, z), daylight(), 16., 11.));
    room.strewn(v(-0.6, 0., z - 0.8), 260, 4.4, [0.11, 0.06], dead_leaf())?;
    room.strewn(
        v(0., 0., -4.),
        260,
        13.,
        [0.1, 0.05],
        dimmed(dead_leaf(), 0.8),
    )?;
    room.rubble(v(0.8, 0., z + 0.6), 26, 3., true)?;
    room.rubble(v(3.6, 0., -14.), 22, 2., true)?;
    room.rubble(v(-3.4, 0., -1.5), 16, 1.6, true)?;
    for k in 0..7 {
        // Roots that found the joints of the vault.
        let z = -16. + 5. * k as f32 + room.rng.range([-1.4, 1.4]);
        let x = room.rng.range([-2.6, 2.6]);
        if (z - 13.).abs() < 2.6 {
            continue; // the shaft of the grate
        }
        hanging(room, v(x, 5., z), 5)?;
    }
    Ok(())
}

/// The limestone round the foot and the head of a rock pier.
fn footing(room: &mut Room, p: Vec3) -> EngineResult<()> {
    let half = 1.22;
    for (y, h, more) in [
        (0.28, 0.42, 0.14),
        (0.92, 0.22, 0.02),
        (SPRING - 0.12, 0.17, 0.12),
        (SPRING + 0.2, 0.15, 0.24),
    ] {
        for k in 0..4 {
            let out = round(PI * 0.5 * k as f32);
            let side = Y.cross(out);
            // Two sides share a corner: the one lies a little higher.
            for s in BOTH {
                let c = dimmed(limestone(), room.rng.range([0.64, 0.98]));
                let reach = (half + more) * 0.5;
                let at = p
                    + out * (half + more - 0.2)
                    + side * (s * reach)
                    + Y * (y + 0.012 * (k % 2) as f32);
                let size = v(reach - 0.01, h, 0.22 + 0.01 * k as f32);
                block(
                    &mut room.m.stone,
                    at,
                    [side, Y, out],
                    size,
                    0.05,
                    &mut room.rng,
                    c,
                )?;
            }
        }
    }
    room.stop(p + Y * 1.7, Z, v(half + 0.1, 1.7, half + 0.1));
    Ok(())
}

/// What one bay of the aisles holds.
fn bay(room: &mut Room, p: Vec3, out: Vec3, kind: usize) -> EngineResult<()> {
    let side = Y.cross(out);
    match kind {
        0 => room.rack(p - out * 0.1, out, 3.6, 7),
        1 | 2 | 4 => {
            let r = room.rng.range([1.35, 1.52]);
            room.tun(p + out * 1.35, out, r, 2.5)
        }
        3 => {
            // One was stove in: staves, hoops and the stain it left.
            for i in 0..11 {
                let a = 0.55 * i as f32;
                let q = p + out * (1.2 + 0.5 * a.sin()) + side * (0.28 * (i as f32 - 5.));
                let way = (round(a) + Y * 0.12 * (i % 3) as f32).normalize();
                beam(
                    &mut room.m.enamel,
                    q + Y * 0.1,
                    q + way * 1.9 + Y * 0.12,
                    0.13,
                    dimmed(oak(), room.rng.range([0.5, 0.9])),
                )?;
            }
            for (d, r) in [(1.1, 1.3), (1.9, 1.18)] {
                let tilt = (Y * 0.14 + out).normalize();
                hoop(
                    &mut room.m.bronze,
                    p + out * d + Y * 0.12,
                    side,
                    tilt,
                    r,
                    0.055,
                    old_iron(),
                )?;
            }
            room.strewn(p + out * 1.8, 30, 1.8, [0.18, 0.05], rgb(84, 30, 34))
        }
        _ => {
            room.rack(p - out * 0.1, out, 2.6, 6)?;
            for i in 0..16 {
                let q = p + out * room.rng.range([0.8, 2.2]) + side * room.rng.range([-1.6, 1.6]);
                let way = round(1.9 * i as f32);
                if let Some(y) = room.ground(q) {
                    room.bottle(q + Y * (y + 0.05), way, 1.12)?;
                }
            }
            Ok(())
        }
    }
}

/// Thin roots hanging from the rock over `p`.
pub(super) fn hanging(room: &mut Room, p: Vec3, count: usize) -> EngineResult<()> {
    for _ in 0..count {
        let q = p + round(room.rng.range([0., TAU])) * room.rng.range([0., 0.9]);
        let up = room.reach(q, Y, 24.);
        if up >= 23.9 {
            continue;
        }
        let top = q + Y * (up + 0.25);
        let long = room.rng.range([0.7, 2.3]);
        let sway = round(room.rng.range([0., TAU])) * long * 0.13;
        let c = dimmed(rgb(104, 84, 64), room.rng.range([0.6, 1.]));
        rib(
            &mut room.bark,
            [
                (top, 0.035),
                (top - Y * long * 0.35 + sway, 0.026),
                (top - Y * long * 0.7 + sway * 0.4, 0.016),
                (top - Y * long + sway * 1.3, 0.004),
            ],
            c,
        )?;
    }
    Ok(())
}

pub(super) fn bottle_store(room: &mut Room) -> EngineResult<()> {
    for s in BOTH {
        for i in -1..=1 {
            let from = v(3. * i as f32, 1.2, s * 2.);
            let d = room.reach(from, Z * s, 8.);
            let p = v(from.x, 0., s * (2. + d - 0.25));
            if d < 7. && room.free(p - Z * s * 0.4, 0.2) {
                room.rack(p - Z * s * 0.1, -Z * s, 2.7, 8)?;
            }
        }
    }
    room.lantern(v(1.2, 3.6, -0.4), 3.4, 11.)?;
    room.strewn(Vec3::ZERO, 70, 4.5, [0.1, 0.05], dimmed(dead_leaf(), 0.8))?;
    // The butler's desk: the tally of what went out by water.
    let p = v(-3.2, 0., 3.3);
    let top = 0.86;
    add_turned_box(
        &mut room.m.enamel,
        p + Y * top,
        [X, Y, Z],
        v(0.7, 0.04, 0.42),
        dimmed(oak(), 0.8),
    )?;
    for [x, z] in [[-0.6, -0.33], [0.6, -0.33], [-0.6, 0.33], [0.6, 0.33]] {
        beam(
            &mut room.m.enamel,
            p + v(x, -0.02, z),
            p + v(x, top, z),
            0.085,
            dimmed(oak(), 0.7),
        )?;
    }
    add_turned_box(
        &mut room.m.cloth,
        p + v(-0.1, top + 0.06, 0.),
        [X, Y, Z],
        v(0.17, 0.02, 0.24),
        rgb(196, 182, 146),
    )?;
    room.stop(p + Y * 0.45, Z, v(0.7, 0.45, 0.42));
    room.candles(p + v(0.42, top + 0.05, 0.06), 3, true)
}
