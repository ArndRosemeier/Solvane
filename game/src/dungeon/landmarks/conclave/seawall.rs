//! The broken seawall and the door of standing water in the cliff.
use super::*;

/// Its own frame: +z looks into the cliff, the origin is the landing.
pub(super) fn build(w: &Warren, height: &dyn Fn(f32, f32) -> f32) -> EngineResult<Room> {
    let mouth = w
        .mouths()
        .next()
        .ok_or_else(|| bad("the academy has no mouth"))?;
    let at = Vec3::from_array(mouth.at);
    let mut room = Room::at(Place::new(at.x, at.y, at.z).with_yaw_deg(90.), 0x5ea);
    room.floor_rough = 0.5;
    portal(&mut room)?;
    landing(w, &mut room)?;
    // The lowest ground within `r` metres of a spot of the shore.
    let frame = room.at.to_matrix();
    let ground = |x: f32, z: f32, r: f32| {
        [[0., 0.], [-r, -r], [r, -r], [-r, r], [r, r]]
            .map(|[a, b]| frame.transform_point3(v(x + a, 0., z + b)))
            .map(|q| height(q.x, q.z) - at.y)
            .into_iter()
            .fold(f32::MAX, f32::min)
    };
    for i in 0..8 {
        pair(&mut room, i, &ground)?;
    }
    breakwater(&mut room, &ground)?;
    Ok(room)
}

/// The arch, with the sheet of sea standing in it.
fn portal(room: &mut Room) -> EngineResult<()> {
    let (half, spring) = (4.7, 3.4);
    for k in BOTH {
        for (out, z, h, r) in [
            (half + 0.75, 1.6, spring + 0.6, 0.62),
            (half + 2.3, 0.9, 8.6, 0.8),
        ] {
            column(&mut room.m, v(k * out, -0.4, z), h, r, None)?;
        }
        let end = v(k * (half + 2.3), 8.5, 0.9);
        beam(&mut room.m.stone, end, end + Y * 1.7, 1.2, worn_marble())?;
        spike(
            &mut room.m.stone,
            &[(end + Y * 1.5, 0.75), (end + Y * 3.2, 0.12)],
            7,
            marble(),
        )?;
        orb_lamp(
            &mut room.m,
            v(k * (half + 2.3), 4.6, -0.5),
            Vec3::ZERO,
            0.34,
            sea_light(),
            9.,
            13.,
        )?;
    }
    let foot = v(0., spring, 1.6);
    for (grow, z, size, c) in [
        (0.45, 0., 0.9, marble()),
        (1.15, -0.3, 0.6, worn_marble()),
        (1.65, 0.1, 0.7, marble()),
    ] {
        let shape = [half + grow, 3.5 + grow, 0.35];
        arch(&mut room.m.stone, foot + Z * z, X, shape, size, 26, c)?;
    }
    arch(
        &mut room.m.bronze,
        foot - Z * 0.55,
        X,
        [half + 0.4, 3.9, 0.35],
        0.16,
        26,
        silver(),
    )?;
    for i in 0..13 {
        // The names of the founders, worn to studs of silver.
        let (x, y) = arc_line(12, half + 1.15, 4.65, 0.35)[i];
        boss(&mut room.m.bronze, foot + v(x, y, -0.62), 0.14, silver())?;
    }
    beam(
        &mut room.m.stone,
        v(-8., 9.4, 1.13),
        v(8., 9.4, 1.13),
        0.8,
        marble(),
    )?;
    beam(
        &mut room.m.stone,
        v(-8.2, 10., 1.),
        v(-1.4, 10., 1.),
        0.5,
        worn_marble(),
    )?;
    beam(
        &mut room.m.stone,
        v(3.2, 10., 1.),
        v(8.2, 10., 1.),
        0.5,
        worn_marble(),
    )?;
    // The sheet, finely divided so that it can lean and shine.
    let top = arc_line(14, half + 0.3, 3.8, 0.35);
    for pair in top.windows(2) {
        let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
        let z = 2.3;
        let p = [
            v(x0, -0.3, z),
            v(x1, -0.3, z),
            v(x1, spring + y1, z),
            v(x0, spring + y0, z),
        ];
        for turn in BOTH {
            let mut ids = vec![];
            for q in p {
                let id = room.curtain.add_point(q)?;
                room.curtain.set_point_uv(id, [q.x, q.y + 0.3])?;
                room.curtain.set_point_color(id, sea_light())?;
                ids.push(id);
            }
            if turn > 0. {
                ids.reverse();
            }
            room.curtain.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        }
    }
    room.m.lamps.push((v(0., 3., 0.4), sea_light(), 16., 18.));
    room.m.lamps.push((v(0., 3.2, 4.6), sea_light(), 12., 16.));
    Ok(())
}

fn landing(w: &Warren, room: &mut Room) -> EngineResult<()> {
    let colors = [worn_marble(), dark_marble(), rgb(70, 92, 122)];
    room.pave(w, [5., 6.], 1.45, colors, |x, z| {
        x.abs() < 4.6 && z > -6.5 && z < 2.
    })?;
    room.pave(w, [4.4, 42.], 1.6, colors, |x, z| {
        x.abs() < 4.2 && (-41. ..-6.6).contains(&z)
    })?;
    for k in BOTH {
        for z in [-1.2, -4.6] {
            // Mooring rings on low bollards.
            let p = v(k * 4.3, -0.1, z);
            turned(
                &mut room.m.stone,
                p,
                [
                    (0., 0.46, 0.),
                    (0.5, 0.38, 0.),
                    (0.6, 0.5, 0.),
                    (0.85, 0.46, 0.),
                    (0.95, 0.3, 0.),
                ],
                14,
                worn_marble(),
            )?;
            room.m.stops.push((p + Y * 0.45, v(0.36, 0.45, 0.36)));
            hoop(
                &mut room.m.bronze,
                p + v(-k * 0.52, 0.42, 0.),
                Y,
                Z,
                0.24,
                0.07,
                tarnish(),
            )?;
        }
    }
    let mut rng = Rng::new(91);
    rubble(&mut room.m, v(-3.6, 0., -7.), &mut rng, 7, 1.1)
}

/// A pair of the old colonnade, further out and further gone each time.
fn pair(room: &mut Room, i: usize, ground: &impl Fn(f32, f32, f32) -> f32) -> EngineResult<()> {
    let z = -14. - 9. * i as f32;
    let [left, right] = BOTH.map(|k| ground(k * 6.3, z, 1.) - 0.35);
    let foot = left.min(right);
    let whole = matches!(i, 1 | 3 | 6);
    let mut rng = Rng::new(17 + i as u64);
    for k in BOTH {
        let h = if whole { 9.4 } else { rng.range([2.6, 7.6]) };
        column(
            &mut room.m,
            v(k * 6.3, foot, z),
            h,
            0.7,
            (!whole).then_some(rng.next_u64()),
        )?;
    }
    if whole {
        for (y, size, short, c) in [(9.6, 0.9, 0., marble()), (10.3, 0.6, 0.12, worn_marble())] {
            let reach = if i == 3 { 2.6 } else { 7.4 - short };
            beam(
                &mut room.m.stone,
                v(short - 7.4, foot + y, z),
                v(reach, foot + y, z),
                size,
                c,
            )?;
        }
        for _ in 0..6 {
            weed(
                &mut room.m.cloth,
                v(rng.range([-6.5, 2.5]), foot + 9.2, z),
                rng.range([0.5, 1.6]),
                &mut rng,
            )?;
        }
    } else {
        // The drums that came down, half in the sand.
        for _ in 0..2 {
            let [x, z] = [rng.range([-9., 9.]), z + rng.range([-3., 3.])];
            if x.abs() < 4.6 {
                continue;
            }
            let p = v(x, ground(x, z, 0.6) + 0.3, z);
            let along = round(rng.range([0., TAU])) * 0.8;
            rib(
                &mut room.m.stone,
                [(p - along, 0.66), (p + along, 0.62)],
                worn_marble(),
            )?;
            room.m.stops.push((p, v(0.7, 0.6, 0.7)));
        }
    }
    Ok(())
}

/// What the storms left of the seawall: great blocks in two courses along the
/// tide line, with a gap where the academy's boats came in.
fn breakwater(room: &mut Room, ground: &impl Fn(f32, f32, f32) -> f32) -> EngineResult<()> {
    let mut rng = Rng::new(620);
    for k in BOTH {
        for i in 0..11 {
            let x = k * (10.5 + 3.1 * i as f32);
            let z = -51. - 0.09 * (i * i) as f32 * 0.4;
            for course in 0..2 {
                // A block of the upper course went with the one under it.
                if rng.f32() < 0.12 + 0.38 * course as f32 {
                    break;
                }
                let lean = round(rng.range([0., TAU])) * rng.range([0., 0.12]);
                let up = (Y + lean).normalize();
                let side = up.cross(Z).normalize();
                let half = v(rng.range([1.25, 1.52]), 0.85, rng.range([1.2, 1.6]));
                let p = v(
                    x + 0.7 * course as f32,
                    ground(x, z, 1.2) + 0.45 + 1.62 * course as f32,
                    z + rng.range([-0.4, 0.4]),
                );
                let c = dimmed(marble(), rng.range([0.55, 0.9]));
                add_turned_box(&mut room.m.stone, p, [side, up, side.cross(up)], half, c)?;
                room.m.stops.push((p, half));
            }
        }
    }
    Ok(())
}
