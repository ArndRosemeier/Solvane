//! Pointed marble arches where passages open into rooms, and along them.
use super::*;

/// One casting for each passage: a frame every few metres on its line, a cold
/// light on every second one.
pub(super) fn arches(w: &Warren) -> EngineResult<Vec<Room>> {
    let mut out = vec![];
    for (n, d) in w.file().pieces.iter().enumerate() {
        let PieceKind::Tunnel { points, width_m, height_m, .. } = &d.kind else { continue };
        let points: Vec<Vec3> = points.iter().map(|p| Vec3::from_array(*p)).collect();
        let origin = points[0];
        let mut room = Room::at(Place::new(origin.x, origin.y, origin.z), n as u64 + 700);
        let mut next = 2.;
        let mut gone = 0.;
        let mut count = 0;
        for pair in points.windows(2) {
            let (a, d) = (pair[0], pair[1] - pair[0]);
            let run = flat::dist(pair[0], pair[1]);
            while next < gone + run {
                let p = a + d * ((next - gone) / run);
                next += 0.75;
                if in_a_room(w, p) {
                    continue;
                }
                let flat_way = v(d.x, 0., d.z).normalize();
                frame(&mut room, p - origin, flat_way, [*width_m, *height_m], count)?;
                count += 1;
                next += 7.;
            }
            gone += run;
        }
        if count > 0 {
            out.push(room);
        }
    }
    Ok(out)
}

/// Whether the point of a passage lies in a chamber it crosses.
fn in_a_room(w: &Warren, p: Vec3) -> bool {
    w.file().pieces.iter().any(|d| {
        let PieceKind::Chamber { at, size, yaw_deg, .. } = &d.kind else { return false };
        let c = Vec3::from_array(*at);
        let l = Place::new(c.x, c.y, c.z).with_yaw_deg(*yaw_deg).to_matrix().inverse().transform_point3(p);
        l.x.abs() < size[0] + 0.4 && l.z.abs() < size[2] + 0.4 && l.y > -2. && l.y < size[1]
    })
}

fn frame(room: &mut Room, p: Vec3, way: Vec3, [wide, high]: [f32; 2], count: usize) -> EngineResult<()> {
    let across = way.cross(Y).normalize();
    let half = wide * 0.5 - 0.3;
    let spring = high * 0.4;
    for k in BOTH {
        let foot = p + across * (k * half);
        beam(&mut room.m.stone, foot - Y * 0.4, foot + Y * 0.55, 0.66, worn_marble())?;
        beam(&mut room.m.stone, foot + Y * 0.5, foot + Y * spring, 0.42, marble())?;
        hoop(&mut room.m.bronze, foot + Y * (spring - 0.1), X, Z, 0.32, 0.12, silver())?;
        room.m.stops.push((foot + Y * spring * 0.5, v(0.26, spring * 0.5, 0.26)));
        if count % 2 == 0 && (k > 0.) == (count % 4 == 0) {
            let lamp = foot - across * (k * 0.42) + Y * (spring - 0.2);
            orb_lamp(&mut room.m, lamp, Vec3::ZERO, 0.24, [violet(), sea_light()][count / 2 % 2], 5., 9.)?;
        }
    }
    arch(&mut room.m.stone, p + Y * spring, across, [half, high - spring - 0.25, 1.], 0.42, 14, marble())?;
    boss(&mut room.m.bronze, p + Y * (high - 0.35), 0.24, silver())
}
