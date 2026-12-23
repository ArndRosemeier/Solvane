//! The broken seawall and the door of standing water in the cliff.
use super::*;

/// Its own frame: +z looks into the cliff, the origin is the landing.
pub(super) fn build(w: &Warren) -> EngineResult<Room> {
    let mouth = w.mouths().next().ok_or_else(|| bad("the academy has no mouth"))?;
    let at = Vec3::from_array(mouth.at);
    let mut room = Room::at(Place::new(at.x, at.y, at.z).with_yaw_deg(90.), 0x5ea);
    portal(&mut room)?;
    landing(&mut room)?;
    for i in 0..5 {
        pair(&mut room, i)?;
    }
    Ok(room)
}

/// The arch, with the sheet of sea standing in it.
fn portal(room: &mut Room) -> EngineResult<()> {
    let (half, spring) = (4.7, 3.4);
    for k in BOTH {
        for (out, z, h, r) in [(half + 0.75, 1.6, spring + 0.6, 0.62), (half + 2.3, 0.9, 8.6, 0.8)] {
            column(&mut room.m, v(k * out, -0.4, z), h, r, None)?;
        }
        let end = v(k * (half + 2.3), 8.5, 0.9);
        beam(&mut room.m.stone, end, end + Y * 1.7, 1.2, worn_marble())?;
        spike(&mut room.m.stone, &[(end + Y * 1.5, 0.75), (end + Y * 3.2, 0.12)], 7, marble())?;
        orb_lamp(&mut room.m, v(k * (half + 2.3), 4.6, -0.5), Vec3::ZERO, 0.34, sea_light(), 9., 13.)?;
    }
    let foot = v(0., spring, 1.6);
    for (grow, z, size, c) in [(0.45, 0., 0.9, marble()), (1.15, -0.3, 0.6, worn_marble()), (1.65, 0.1, 0.7, marble())] {
        let shape = [half + grow, 3.5 + grow, 0.35];
        arch(&mut room.m.stone, foot + Z * z, X, shape, size, 26, c)?;
    }
    arch(&mut room.m.bronze, foot - Z * 0.55, X, [half + 0.4, 3.9, 0.35], 0.16, 26, silver())?;
    for i in 0..13 {
        // The names of the founders, worn to studs of silver.
        let (x, y) = arc_line(12, half + 1.15, 4.65, 0.35)[i];
        boss(&mut room.m.bronze, foot + v(x, y, -0.62), 0.14, silver())?;
    }
    beam(&mut room.m.stone, v(-8., 9.4, 1.1), v(8., 9.4, 1.1), 0.8, marble())?;
    beam(&mut room.m.stone, v(-8.2, 10., 1.), v(-1.4, 10., 1.), 0.5, worn_marble())?;
    beam(&mut room.m.stone, v(3.2, 10., 1.), v(8.2, 10., 1.), 0.5, worn_marble())?;
    // The sheet, finely divided so that it can lean and shine.
    let (n, top) = (14, arc_line(14, half + 0.3, 3.8, 0.35));
    for pair in top.windows(2) {
        let _ = n;
        let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
        let z = 2.3;
        let p = [v(x0, -0.3, z), v(x1, -0.3, z), v(x1, spring + y1, z), v(x0, spring + y0, z)];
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

fn landing(room: &mut Room) -> EngineResult<()> {
    let colors = [worn_marble(), dark_marble(), rgb(70, 92, 122)];
    room.pave([5., 6.], 1.45, colors, |x, z| x.abs() < 4.6 && z > -6.5 && z < 2.)?;
    for k in BOTH {
        for z in [-1.2, -4.6] {
            // Mooring rings on low bollards.
            let p = v(k * 4.3, -0.1, z);
            turned(&mut room.m.stone, p, [(0., 0.46, 0.), (0.5, 0.38, 0.), (0.6, 0.5, 0.), (0.85, 0.46, 0.), (0.95, 0.3, 0.)], 14, worn_marble())?;
            room.m.stops.push((p + Y * 0.45, v(0.36, 0.45, 0.36)));
            hoop(&mut room.m.bronze, p + v(-k * 0.52, 0.42, 0.), Y, Z, 0.24, 0.07, tarnish())?;
        }
    }
    let mut rng = Rng::new(91);
    rubble(&mut room.m, v(-3.6, 0., -7.), &mut rng, 7, 1.1)
}

/// A pair of the old colonnade, further out and further gone each time.
fn pair(room: &mut Room, i: usize) -> EngineResult<()> {
    let z = -15. - 9. * i as f32;
    let sunk = -7. - 0.5 * i as f32;
    let whole = matches!(i, 1 | 3);
    let mut rng = Rng::new(17 + i as u64);
    for k in BOTH {
        let x = k * 8.6;
        let h = if whole { 15.5 } else { rng.range([8.5, 13.]) };
        column(&mut room.m, v(x, sunk, z), h, 0.92, (!whole).then_some(rng.next_u64()))?;
    }
    if whole {
        for (y, size, c) in [(15.6, 1., marble()), (16.5, 0.7, worn_marble())] {
            let reach = if i == 3 { 3.5 } else { 9.9 };
            beam(&mut room.m.stone, v(-9.9, sunk + y, z), v(reach, sunk + y, z), size, c)?;
        }
        for _ in 0..6 {
            weed(&mut room.m.cloth, v(rng.range([-9., 3.]), sunk + 15.2, z), rng.range([0.7, 2.6]), &mut rng)?;
        }
    }
    Ok(())
}
