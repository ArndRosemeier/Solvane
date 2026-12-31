//! The room behind the bottles, where the Lady mixed what her household
//! drank on its last evening; and the way four prisoners dug.
use super::parts::round;
use super::*;
use forms::turned;

fn copper() -> Color {
    rgb(206, 118, 70)
}

pub(super) fn still_room(room: &mut Room) -> EngineResult<()> {
    // Jars along both sides, and what went into them on the bench at the back.
    for s in BOTH {
        let from = v(s, 1.2, 0.);
        let p = X * (s * (1. + room.reach(from, X * s, 6.) - 0.12));
        room.larder(p, -X * s, 2.5)?;
    }
    let back = 1. + room.reach(v(0., 1.2, 1.), Z, 6.) - 0.62;
    let (p, top) = (v(0., 0., back), 0.92);
    add_turned_box(&mut room.m.enamel, p + Y * top, [X, Y, Z], v(1.15, 0.045, 0.46), dimmed(oak(), 0.7))?;
    for [x, z] in [[-1.02, -0.36], [1.02, -0.36], [-1.02, 0.36], [1.02, 0.36]] {
        beam(&mut room.m.enamel, p + v(x, -0.03, z), p + v(x, top, z), 0.1, dimmed(oak(), 0.6))?;
    }
    room.stop(p + Y * 0.48, Z, v(1.15, 0.48, 0.46));
    let desk = p + Y * (top + 0.045);
    // Seven glasses for the table upstairs, and one she did not fill.
    for i in 0..8 {
        let q = desk + v(0.13 * i as f32 - 0.5, 0., -0.24 + 0.05 * (i % 2) as f32);
        let glass = [(0., 0.032, 0.), (0.008, 0.03, 0.), (0.014, 0.006, 0.), (0.07, 0.006, 0.), (0.085, 0.026, 0.), (0.15, 0.03, 0.), (0.148, 0.025, 0.), (0.1, 0.016, 0.)];
        turned(&mut room.glass, q, glass, 8, if i < 7 { rgb(92, 18, 34) } else { rgb(150, 160, 156) })?;
    }
    for x in [-0.86, -0.72, 0.74] {
        room.bottle(desk + v(x, 0., 0.2), Y, 1.15)?;
    }
    add_turned_box(&mut room.m.cloth, desk + v(0.1, 0.02, 0.14), [X, Y, Z], v(0.2, 0.02, 0.15), rgb(196, 182, 146))?;
    room.candles(desk + v(0.95, 0., -0.1), 4, true)?;
    // The roses it was made of, black by now, but for the one that is not.
    for i in 0..5 {
        let q = desk + v(-0.42 + 0.1 * i as f32, 0.05, 0.22);
        room.rose(q, (Y + round(1.3 * i as f32) * 0.5).normalize(), 0.055, if i == 2 { rgb(196, 24, 48) } else { rgb(44, 26, 24) })?;
    }
    alembic(room, v(1.55, 0., 1.6))?;
    drying(room, 0.9)?;
    room.lantern(v(-0.5, 2.9, -0.6), 2.6, 8.)?;
    room.strewn(v(0., 0., 1.), 60, 2.6, [0.09, 0.05], rgb(96, 20, 34))
}

/// Poles from shelf to shelf, and the roses that dry on them, heads down.
fn drying(room: &mut Room, z: f32) -> EngineResult<()> {
    for (k, z) in [z, z - 1.5].into_iter().enumerate() {
        let y = 2.3;
        let [a, b] = BOTH.map(|s| X * (s * (0.72 + room.reach(v(s, 1.2, 0.), X * s, 6.))) + v(0., y, z));
        beam(&mut room.m.enamel, a, b, 0.07, dimmed(oak(), 0.62))?;
        for i in 0..9 {
            let top = a.lerp(b, 0.1 + 0.1 * i as f32 + room.rng.range([-0.02, 0.02]));
            for _ in 0..5 {
                let foot = top - Y * room.rng.range([0.34, 0.52]) + round(room.rng.range([0., TAU])) * room.rng.range([0.02, 0.1]);
                rib(&mut room.bark, [(top, 0.008), (top.lerp(foot, 0.5), 0.006), (foot, 0.006)], rgb(70, 74, 48))?;
                let tint = if (i + k) % 4 == 0 { rgb(150, 30, 48) } else { rgb(88, 44, 40) };
                room.rose(foot, (foot - top).normalize(), 0.05, tint)?;
            }
        }
    }
    Ok(())
}

/// A copper still on its brick hearth, and the worm that led the drops away.
fn alembic(room: &mut Room, p: Vec3) -> EngineResult<()> {
    for row in 0..4 {
        for i in 0..9 {
            let a = TAU * (i as f32 + 0.5 * (row % 2) as f32) / 9.;
            let (out, shade) = (round(a), room.rng.range([0.6, 1.05]));
            room.lay(p + out * 0.42 + Y * (0.07 + 0.145 * row as f32), [Y.cross(out), Y, out], v(0.14, 0.066, 0.09), true, shade)?;
        }
    }
    turned(&mut room.m.stone, p, [(0., 0.36, 0.), (0.5, 0.36, 0.), (0.56, 0.44, 0.), (0.6, 0.4, 0.)], 14, dimmed(limestone(), 0.5))?;
    let pot = [(0.6, 0.16, 0.), (0.66, 0.36, 0.), (0.86, 0.43, 0.), (1.02, 0.36, 0.), (1.12, 0.17, 0.), (1.2, 0.15, 0.), (1.24, 0.24, 0.), (1.4, 0.2, 0.), (1.5, 0.04, 0.)];
    turned(&mut room.m.bronze, p, pot, 18, copper())?;
    for (y, r) in [(0.9, 0.435), (1.16, 0.18)] {
        hoop(&mut room.m.bronze, p + Y * y, X, Z, r, 0.03, dimmed(copper(), 0.7))?;
    }
    // The neck, down to a flask on the floor.
    let out = v(-0.95, 0., 0.3).normalize();
    let line = [(p + Y * 1.42, 0.05), (p + Y * 1.46 + out * 0.3, 0.045), (p + Y * 1.1 + out * 0.72, 0.032), (p + Y * 0.36 + out * 0.8, 0.02)];
    rib(&mut room.m.bronze, line, copper())?;
    turned(&mut room.glass, p + out * 0.8, [(0., 0.1, 0.), (0.12, 0.14, 0.), (0.26, 0.05, 0.), (0.38, 0.04, 0.)], 10, rgb(72, 20, 30))?;
    room.stop(p + Y * 0.7, Z, v(0.45, 0.7, 0.45));
    Ok(())
}
