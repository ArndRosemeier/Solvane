//! Pointed marble arches where passages open into rooms, and along them.
use super::*;

/// One casting for each passage: a frame every few metres on its line, a cold
/// light on every second one.
pub(super) fn arches(w: &Warren) -> EngineResult<Vec<Room>> {
    let mut out = vec![];
    for run in stand::runs(w, 7.75) {
        let o = run.origin;
        let mut room = Room::at(Place::new(o.x, o.y, o.z), run.seed);
        for (count, (p, way)) in run.frames.into_iter().enumerate() {
            frame(&mut room, p, way, run.size, count)?;
        }
        out.push(room);
    }
    Ok(out)
}

fn frame(
    room: &mut Room,
    p: Vec3,
    way: Vec3,
    [wide, high]: [f32; 2],
    count: usize,
) -> EngineResult<()> {
    let across = way.cross(Y).normalize();
    let half = wide * 0.5 - 0.3;
    let spring = high * 0.4;
    for k in BOTH {
        let foot = p + across * (k * half);
        beam(
            &mut room.m.stone,
            foot - Y * 0.4,
            foot + Y * 0.55,
            0.66,
            worn_marble(),
        )?;
        beam(
            &mut room.m.stone,
            foot + Y * 0.5,
            foot + Y * spring,
            0.42,
            marble(),
        )?;
        hoop(
            &mut room.m.bronze,
            foot + Y * (spring - 0.1),
            X,
            Z,
            0.32,
            0.12,
            silver(),
        )?;
        room.m
            .stops
            .push((foot + Y * spring * 0.5, v(0.26, spring * 0.5, 0.26)));
        if count % 2 == 0 && (k > 0.) == (count % 4 == 0) {
            let lamp = foot - across * (k * 0.42) + Y * (spring - 0.2);
            orb_lamp(
                &mut room.m,
                lamp,
                Vec3::ZERO,
                0.24,
                [violet(), sea_light()][count / 2 % 2],
                5.,
                9.,
            )?;
        }
    }
    arch(
        &mut room.m.stone,
        p + Y * spring,
        across,
        [half, high - spring - 0.25, 1.],
        0.42,
        14,
        marble(),
    )?;
    boss(&mut room.m.bronze, p + Y * (high - 0.35), 0.24, silver())
}
