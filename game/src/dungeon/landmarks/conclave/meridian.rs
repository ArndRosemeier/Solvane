//! The Meridian Gallery, a glass vault on the floor of the bay, and the lens
//! vault beside it.
use super::*;

/// Nave half across, springs, crown, half along, bay.
const HALL: [f32; 5] = [7., 5.7, 14.6, 42., 7.];

pub(super) fn gallery(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "meridian")?;
    let [half, spring, crown, b, bay] = HALL;
    let colors = [rgb(150, 156, 160), rgb(104, 114, 124), rgb(56, 100, 118)];
    room.pave(w, [13., b], 1.7, colors, |x, z| {
        (1.2..12.2).contains(&x.abs())
            && z.abs() < b - 0.9
            && !(half - 0.4..half + 2.2).contains(&x.abs())
    })?;
    line(&mut room)?;
    let bays = (b / bay) as i32;
    for i in -bays..=bays {
        let z = i as f32 * bay;
        for k in BOTH {
            let p = v(k * (half + 1.), 0., z);
            if room.free(p + Y, 1.) {
                room.m
                    .stone
                    .add_box(p + Y * 2.6, v(2.2, 5.5, 2.2), worn_marble())?;
                room.m.stops.push((p + Y * 2.7, v(1.1, 2.7, 1.1)));
                column(&mut room.m, v(k * (half - 0.45), 0., z), spring, 0.44, None)?;
            }
        }
        arch(
            &mut room.m.bronze,
            v(0., spring, z),
            X,
            [half - 0.25, crown - spring - 0.45, 0.],
            0.5,
            22,
            silver(),
        )?;
    }
    glass(&mut room)?;
    for i in -bays..bays {
        let z = (i as f32 + 0.5) * bay;
        for k in BOTH {
            instrument(&mut room, i, k, z)?;
        }
    }
    moon_gate(&mut room, -b + 0.3)?;
    let mut rng = Rng::new(307);
    for z in [-29., -8., 17., 36.] {
        rubble(
            &mut room.m,
            v(rng.range([3., 5.]) * if z > 0. { 1. } else { -1. }, 0., z),
            &mut rng,
            5,
            1.2,
        )?;
    }
    Ok(room)
}

/// The first meridian: a brass rail with a mark at every degree.
fn line(room: &mut Room) -> EngineResult<()> {
    let b = HALL[3] - 1.;
    for x in [-0.95, 0.95] {
        beam(
            &mut room.m.bronze,
            v(x, -0.02, -b),
            v(x, -0.02, b),
            0.16,
            brass(),
        )?;
    }
    let n = 56;
    for i in 0..=n {
        let z = -b + 2. * b * i as f32 / n as f32;
        if i % 4 == 0 {
            for r in [0.42, 0.78] {
                hoop(&mut room.m.bronze, v(0., 0.03, z), X, Z, r, 0.07, brass())?;
            }
            boss(&mut room.m.light, v(0., 0.02, z), 0.1, violet())?;
        } else {
            beam(
                &mut room.m.bronze,
                v(-0.8, 0.01, z),
                v(0.8, 0.01, z),
                0.075,
                brass(),
            )?;
        }
    }
    Ok(())
}

/// The vault of panes over the hall: purlins, leads, and the sea.
fn glass(room: &mut Room) -> EngineResult<()> {
    let [half, spring, crown, b, bay] = HALL;
    let steps = 9;
    let line = arc_line(steps, half - 0.1, crown - spring - 0.2, 0.);
    let n = (2. * b / (bay * 0.5)) as i32;
    for pair in line.windows(2) {
        let [(x0, y0), (x1, y1)] = [pair[0], pair[1]].map(|(x, y)| (x, spring + y));
        for j in 0..n {
            let [z0, z1] = [j, j + 1].map(|j| -b + j as f32 * bay * 0.5);
            let p = [v(x0, y0, z0), v(x1, y1, z0), v(x1, y1, z1), v(x0, y0, z1)];
            pane(&mut room.sea, p, v(-x0 - x1, 4. - y0 - y1, 0.), sea_light())?;
            if j % 2 == 1 {
                beam(&mut room.m.bronze, p[0], p[1], 0.17, tarnish())?;
            }
        }
        beam(
            &mut room.m.bronze,
            v(x1, y1, -b),
            v(x1, y1, b),
            0.22,
            tarnish(),
        )?;
    }
    for k in BOTH {
        beam(
            &mut room.m.stone,
            v(k * (half + 0.1), spring + 0.1, -b),
            v(k * (half + 0.1), spring + 0.1, b),
            0.9,
            marble(),
        )?;
    }
    for i in 0..5 {
        let z = -32. + 16. * i as f32;
        room.m.lamps.push((v(0., 10.4, z), sea_light(), 20., 20.));
    }
    Ok(())
}

/// A side bay: a stand with one of the academy's instruments, or a window.
fn instrument(room: &mut Room, i: i32, k: f32, z: f32) -> EngineResult<()> {
    let back = v(k * 12.6, 0., z);
    if !room.free(back + Y, 2.4) {
        return Ok(());
    }
    let side = -X * k;
    // Its window on the sea, in a frame of marble.
    let p = [
        v(back.x, 1.3, z - 2.1),
        v(back.x, 1.3, z + 2.1),
        v(back.x, 4.3, z + 2.1),
        v(back.x, 4.3, z - 2.1),
    ];
    pane(&mut room.sea, p, side, sea_light())?;
    for j in 0..4 {
        beam(&mut room.m.stone, p[j], p[(j + 1) % 4], 0.36, marble())?;
        // Its return into the wall.
        beam(&mut room.m.stone, p[j], p[j] + X * k, 0.32, worn_marble())?;
    }
    for t in [-0.7, 0.7] {
        beam(
            &mut room.m.bronze,
            v(back.x, 1.3, z + t),
            v(back.x, 4.3, z + t),
            0.12,
            silver(),
        )?;
    }
    let p = v(k * 10.9, 0., z);
    turned(
        &mut room.m.stone,
        p,
        [
            (0., 0.95, 0.),
            (0.25, 0.95, 0.),
            (0.35, 0.6, 0.),
            (0.9, 0.5, 0.),
            (1.05, 0.85, 0.),
            (1.2, 0.85, 0.),
        ],
        16,
        marble(),
    )?;
    room.m.stops.push((p + Y * 0.6, v(0.75, 0.6, 0.75)));
    let top = p + Y * 1.2;
    match (i * 2 + i32::from(k > 0.)).rem_euclid(5) {
        0 => {
            // A sextant as tall as a man.
            for (r, w) in [(1.3, 0.12), (1.05, 0.06)] {
                hoop(&mut room.m.bronze, top + Y * 1.4, Z, Y, r, w, brass())?;
            }
            for a in [-0.5f32, 0., 0.5] {
                let d = v(0., -a.cos(), a.sin());
                beam(
                    &mut room.m.bronze,
                    top + Y * 2.2,
                    top + Y * 1.4 + d * 1.25,
                    0.08,
                    silver(),
                )?;
            }
        }
        1 => {
            // A telescope that looks at nothing now.
            let (a, b) = (top + v(k * 0.5, 0.5, -0.3), top + v(-k * 0.9, 2., 0.6));
            beam(&mut room.m.bronze, top, top + Y * 1.1, 0.16, tarnish())?;
            rib(
                &mut room.m.bronze,
                [(a, 0.14), (a.lerp(b, 0.5), 0.2), (b, 0.28)],
                brass(),
            )?;
            boss(&mut room.m.light, b, 0.18, dimmed(violet(), 0.6))?;
        }
        2 => {
            boss(&mut room.m.lens, top + Y * 1.05, 0.85, rgb(120, 146, 160))?;
            hoop(
                &mut room.m.bronze,
                top + Y * 1.05,
                (X + Y * 0.4).normalize(),
                Z,
                1.05,
                0.09,
                brass(),
            )?;
            hoop(
                &mut room.m.bronze,
                top + Y * 1.05,
                Z,
                Y,
                0.98,
                0.08,
                silver(),
            )?;
        }
        3 => {
            for (j, (a, b)) in [(X, Y), (Z, Y), (X, Z), ((X + Z).normalize(), Y)]
                .into_iter()
                .enumerate()
            {
                hoop(
                    &mut room.m.bronze,
                    top + Y * 1.15,
                    a,
                    b,
                    1.1 - 0.13 * j as f32,
                    0.07,
                    [brass(), silver()][j % 2],
                )?;
            }
            boss(&mut room.m.light, top + Y * 1.15, 0.2, violet())?;
        }
        _ => {
            let mut rng = Rng::new((i + 30) as u64);
            candles(&mut room.m, top, &mut rng, 7)?;
            spilt_books(&mut room.m, top, &mut rng, 5, 0.4)?;
        }
    }
    if i % 2 == 0 {
        room.m.lamps.push((v(k * 10., 2.9, z), violet(), 6., 9.));
    }
    Ok(())
}

/// The round gate at the end: a moon of bronze that has rolled half aside.
fn moon_gate(room: &mut Room, z: f32) -> EngineResult<()> {
    let mid = v(0., 4.2, z);
    for (r, w, c) in [(5.3, 1., marble()), (6.1, 0.5, worn_marble())] {
        hoop(&mut room.m.stone, mid, X, Y, r, w, c)?;
    }
    hoop(&mut room.m.bronze, mid + Z * 0.5, X, Y, 5., 0.22, silver())?;
    for i in 0..24 {
        let a = TAU * i as f32 / 24.;
        let d = X * a.sin() + Y * a.cos();
        if (mid + d * 5.3).y > 0.3 {
            boss(
                &mut room.m.bronze,
                mid + d * 5.35 + Z * 0.55,
                0.16,
                if i % 3 == 0 { brass() } else { silver() },
            )?;
        }
    }
    room.m
        .lamps
        .push((mid + v(0., 1.5, 2.5), violet(), 16., 16.));
    Ok(())
}

pub(super) fn lens_vault(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "lens_vault")?;
    let colors = [rgb(80, 86, 100), rgb(52, 56, 72), rgb(120, 100, 170)];
    room.pave(w, [9., 9.], 1.1, colors, |x, z| {
        (x.abs() / 8.) + (z.abs() / 8.6).powi(2) < 0.95
    })?;
    // The great lens on its cradle, and four small ones that feed it.
    let mid = Y * 2.9;
    room.m
        .stone
        .add_box(Y * 0.3, v(3.4, 0.7, 1.6), worn_marble())?;
    room.m.stops.push((Y * 2.2, v(1.8, 2.2, 0.7)));
    for (r, w, c) in [(1.95, 0.3, brass()), (2.25, 0.16, silver())] {
        hoop(&mut room.m.bronze, mid, X, Y, r, w, c)?;
    }
    turned_disc(&mut room.m.light, mid, 1.8, dimmed(violet(), 0.13))?;
    for k in BOTH {
        beam(
            &mut room.m.bronze,
            v(k * 2.5, 0.6, 0.),
            v(k * 2.5, 3., 0.),
            0.3,
            tarnish(),
        )?;
        for z in [-5., 4.] {
            let p = v(k * 3.6, 0., z);
            turned(
                &mut room.m.bronze,
                p,
                [
                    (0., 0.5, 0.),
                    (0.12, 0.45, 0.),
                    (0.2, 0.09, 0.),
                    (1.8, 0.07, 0.),
                ],
                12,
                tarnish(),
            )?;
            hoop(&mut room.m.bronze, p + Y * 2.4, X, Y, 0.6, 0.1, silver())?;
            boss(&mut room.m.light, p + Y * 2.4, 0.2, violet())?;
            room.m.stops.push((p + Y * 1.2, v(0.3, 1.2, 0.3)));
        }
    }
    room.m
        .lamps
        .push((mid + v(0., 1.2, 2.4), violet(), 14., 14.));
    room.m
        .lamps
        .push((mid + v(0., 1.2, -2.6), violet(), 10., 12.));
    Ok(room)
}

/// Two faces of glass in a ring that looks along z.
fn turned_disc(m: &mut Mesh, p: Vec3, r: f32, c: Color) -> EngineResult<()> {
    for i in 0..24 {
        let [a, b] = [i, i + 1].map(|i| TAU * i as f32 / 24.);
        let at = |a: f32| p + X * (a.sin() * r) + Y * (a.cos() * r);
        for k in BOTH {
            let bulge = p + Z * (k * 0.3);
            pane(m, [at(a), at(b), bulge, bulge], Z * k, c)?;
        }
    }
    Ok(())
}
