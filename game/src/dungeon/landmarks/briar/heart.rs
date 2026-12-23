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
        room.arch(Y * 8., round(PI * (0.25 * i as f32 + 0.125)), 27., [0.8, 1.], false)?;
    }
    for i in 0..16 {
        let out = round(TAU * i as f32 / 16.);
        let d = room.reach(Y * 1.5, out, 24.);
        let p = out * d;
        if d < 23. && room.free(p, 2.2) {
            if i % 2 == 0 {
                room.recess(p, -out, [2.7, 4.6, 1.5], 1., false)?;
                room.candles(p - out * 0.6 + Y * 0.1, 6, i % 4 == 0)?;
            } else {
                room.pier(out * (d - 0.2) + Y * 8., -out, [0.55, 0.45])?;
            }
        }
    }
    taproot(room)?;
    // What the roots hold: a bier, and over it what beats.
    block(&mut room.m.stone, TAP + Y * 0.3, [X, Y, Z], v(1.7, 0.5, 1.05), 0.07, &mut room.rng, dimmed(limestone(), 0.7))?;
    block(&mut room.m.stone, TAP + Y * 0.95, [X, Y, Z], v(1.5, 0.16, 0.85), 0.05, &mut room.rng, dimmed(limestone(), 0.85))?;
    let shape = [(-1.5, 0.1), (-1.35, 0.5), (-0.95, 0.98), (-0.4, 1.3), (0.15, 1.38), (0.7, 1.2), (1.15, 0.82), (1.45, 0.4), (1.6, 0.08)];
    let profile = shape.map(|(h, r)| (h, r, 0.05 * r));
    lathe(&mut room.veins, TAP + Y * HEART_Y, [Y, X], &profile, 26, |_| heart_red())?;
    for (p, power, reach) in [(TAP + v(0., HEART_Y, -3.2), 26., 20.), (TAP + v(3.4, 1.6, 0.6), 7., 11.), (TAP + v(-3.4, 1.6, 0.6), 7., 11.)] {
        room.m.lamps.push((p, heart_red(), power, reach));
    }
    room.strewn(TAP - Z * 1.5, 520, 10.5, [0.11, 0.08], rgb(150, 26, 44))?;
    room.strewn(v(0., 0., -4.), 160, 15., [0.11, 0.08], rgb(132, 24, 40))?;
    let pale = rgb(120, 190, 190);
    room.m.lamps.push((v(0., 15., -4.), pale, 24., 25.));
    room.beam_of_light(v(1., 21., 5.), v(-1., 0.4, -2.), [4., 9.], pale, 0.38)?;
    for a in [0.3, 1.9, 3.6, 5.2] {
        cellars::hanging(room, round(a) * 11. + Y * 7., 9)?;
    }
    Ok(())
}

/// Nine stems that come down together from the orangery, open round the
/// heart and run out over the floor.
fn taproot(room: &mut Room) -> EngineResult<()> {
    const STEMS: usize = 9;
    let top = 6. + room.reach(TAP + Y * 6., Y, 24.);
    for i in 0..STEMS {
        let a = TAU * i as f32 / STEMS as f32 + 0.2;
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
            (at(0.6, 2.25, 4.3), r),
            (at(0.85, 2.75, 2.2), r * 0.95),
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
            room.briar(&[(p, 0.13), (p + out * 0.9 + Y * 0.45, 0.09), (tip, 0.03)], false)?;
            for _ in 0..3 {
                let way = (out + Y * room.rng.range([-0.2, 0.9]) + round(room.rng.range([0., TAU])) * 0.5).normalize();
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
        room.briar(&[(from, 0.3), (from + out * d * 0.4 - Y * 0.5, 0.24), (from + out * d * 0.8, 0.16), (from + out * (d + 0.5) + Y * 0.3, 0.08)], true)?;
    }
    Ok(())
}
