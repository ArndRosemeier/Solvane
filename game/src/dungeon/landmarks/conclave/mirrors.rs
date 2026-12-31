//! The Hall of Fractured Mirrors and the scriptorium off its aisle.
use super::*;

/// Nave half across, springs, crown, half along, bays.
const NAVE: [f32; 5] = [7.5, 10.4, 20., 40., 7.];

/// Where the living glass of data/encounters stands in the arcades (x, z in
/// the world): those bays stay empty, and every other mirror here is broken.
const LIVING: [[f32; 2]; 7] = [
    [-1979.5, 1698.4],
    [-1972.5, 1681.6],
    [-1993.5, 1681.6],
    [-2000.5, 1698.4],
    [-2014.5, 1698.4],
    [-2014.5, 1681.6],
    [-2021.5, 1681.6],
];

/// A mirror that broke long ago, by the door of the vestibule: what the glass
/// on the other side of the door would look like without anybody in it.
pub(super) fn dead_glass(w: &Warren) -> EngineResult<Room> {
    let floor = Room::new(w, "vestibule")?.at.position.y;
    let at = Place::new(-1979.2, floor, 1638.2).with_yaw_deg(180.);
    let mut room = Room::at(at, 315);
    looking_glass(&mut room, Vec3::ZERO, 1., true)?;
    Ok(room)
}

pub(super) fn nave(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "mirrors")?;
    let [half, spring, crown, b, bay] = NAVE;
    let colors = [rgb(44, 48, 60), rgb(30, 34, 46), rgb(108, 96, 160)];
    room.pave(w, [14., b], 1.75, colors, |x, z| {
        x.abs() < 13.2 && z.abs() < b - 0.9 && (x.abs() < half || (x.abs() > half + 2.2))
    })?;
    for z in [-22., 0., 22.] {
        // Star rings set into the black floor.
        for r in [2.2, 3.4, 5.2] {
            hoop(&mut room.m.bronze, v(0., 0.03, z), X, Z, r, 0.09, silver())?;
        }
    }
    let bays = (b / bay) as i32;
    for i in -bays..=bays {
        let z = i as f32 * bay;
        for k in BOTH {
            let p = v(k * (half - 0.35), 0., z);
            if room.free(p + Y, 1.) {
                column(&mut room.m, p, spring, 0.56, None)?;
                // The pier behind it, dressed on the three sides one sees.
                room.m.stone.add_box(
                    v(k * (half + 1.), 3.9, z),
                    v(2.2, 8.2, 2.2),
                    worn_marble(),
                )?;
                room.m
                    .stops
                    .push((v(k * (half + 1.), 3.9, z), v(1.1, 4.1, 1.1)));
            }
        }
        arch(
            &mut room.m.stone,
            v(0., spring, z),
            X,
            [half - 0.3, crown - spring - 0.7, 0.],
            0.62,
            24,
            marble(),
        )?;
        orb_or_ruin(&mut room, i, z)?;
    }
    for i in -bays..bays {
        let z = (i as f32 + 0.5) * bay;
        for k in BOTH {
            side_bay(&mut room, i, k, z)?;
        }
    }
    for x in [-3.6, 0., 3.6] {
        let y = spring + (crown - spring - 0.5) * (1. - (x / half).powi(2)).sqrt();
        beam(
            &mut room.m.stone,
            v(x, y, -b + 0.5),
            v(x, y, b - 0.5),
            0.4,
            worn_marble(),
        )?;
    }
    // The end wall is dressed smooth to carry the window.
    room.m.stone.add_box(
        v(0., 8.1, -b - 0.1),
        v(11., 16.4, 0.7),
        dimmed(worn_marble(), 0.8),
    )?;
    rose(&mut room, -b + 0.55)?;
    dais(&mut room, -b)?;
    Ok(room)
}

/// How high the nave's vault stands `x` from its middle.
fn crown_of(x: f32) -> f32 {
    let [half, spring, crown, ..] = NAVE;
    spring + (crown - spring) * (1. - (x / half).powi(2)).max(0.).sqrt()
}

/// Along the crown: violet orbs, and between them weed and hanging shards.
fn orb_or_ruin(room: &mut Room, i: i32, z: f32) -> EngineResult<()> {
    let mut rng = Rng::new(900 + i.unsigned_abs() as u64 * 7 + u64::from(i > 0));
    if i % 2 == 0 {
        orb_lamp(
            &mut room.m,
            v(0., 9.2, z),
            v(0., crown_of(0.) + 0.6, z),
            0.5,
            violet(),
            13.,
            17.,
        )?;
    } else {
        for _ in 0..5 {
            let x = rng.range([-4., 4.]);
            weed(
                &mut room.m.cloth,
                v(x, crown_of(x) - 0.75, z),
                rng.range([1., 4.2]),
                &mut rng,
            )?;
        }
    }
    Ok(())
}

/// One bay of the arcade: an arch over it, and a mirror or a view of books.
fn side_bay(room: &mut Room, i: i32, k: f32, z: f32) -> EngineResult<()> {
    let [half, spring, ..] = NAVE;
    let x = k * (half + 0.1);
    let mut rng = Rng::new((i + 40) as u64 * 5 + u64::from(k > 0.));
    arch(
        &mut room.m.stone,
        v(x, 5.6, z),
        Z,
        [2.45, 2.2, 0.2],
        0.5,
        14,
        marble(),
    )?;
    beam(
        &mut room.m.stone,
        v(x, spring - 0.6, z - 3.5),
        v(x, spring - 0.6, z + 3.5),
        0.55,
        marble(),
    )?;
    let back = v(k * 13.6, 0., z);
    if room.free(back + Y, 2.6) {
        bookcase(&mut room.m, back, X * -k, 5.6, 6.6, &mut rng)?;
        spilt_books(&mut room.m, back - X * (k * 2.), &mut rng, 7, 1.2)?;
    }
    let stand = v(k * (half + 0.9), 0., z);
    let here = room.at.to_matrix().transform_point3(stand);
    if LIVING.iter().any(|p| flat::dist(*p, here) < 1.5) {
        return Ok(());
    }
    if (i + i32::from(k > 0.)).rem_euclid(2) == 0 && room.free(v(x, 1., z), 1.8) {
        looking_glass(room, stand, -k, true)?;
    } else if rng.f32() < 0.6 {
        candles(
            &mut room.m,
            v(k * 10.6, 0.03, z + rng.range([-1.6, 1.6])),
            &mut rng,
            5,
        )?;
    }
    Ok(())
}

/// A tall pointed mirror in a silver frame on a plinth. A broken one has lost
/// its upper half, and the pieces hang in the air where they came loose.
fn looking_glass(room: &mut Room, p: Vec3, k: f32, broken: bool) -> EngineResult<()> {
    let (half, spring, rise) = (1.25, 3.9, 1.9);
    let foot = p + Y * 0.75;
    room.m
        .stone
        .add_box(p + Y * 0.36, v(1.1, 0.74, 3.5), worn_marble())?;
    room.m.stops.push((p + Y * 3., v(0.4, 3., 1.7)));
    let front = X * (k * 0.12);
    for (s, inner) in [(half + 0.14, false), (half + 0.32, true)] {
        let c = if inner { tarnish() } else { silver() };
        for e in BOTH {
            beam(
                &mut room.m.bronze,
                foot + Z * (e * s),
                foot + v(0., spring, e * s),
                0.2,
                c,
            )?;
        }
        arch(
            &mut room.m.bronze,
            foot + Y * spring,
            Z,
            [s, rise + s - half, 1.],
            0.2,
            14,
            c,
        )?;
    }
    for e in BOTH {
        // Scrolls at the shoulders, a finial at the point.
        hoop(
            &mut room.m.bronze,
            foot + v(0., spring, e * (half + 0.55)),
            Z,
            Y,
            0.24,
            0.1,
            silver(),
        )?;
        hoop(
            &mut room.m.bronze,
            foot + v(0., 0.5, e * (half + 0.5)),
            Z,
            Y,
            0.18,
            0.09,
            silver(),
        )?;
    }
    boss(
        &mut room.m.bronze,
        foot + Y * (spring + rise + 0.5),
        0.2,
        brass(),
    )?;
    room.m.stone.add_box(
        foot + v(-k * 0.1, spring * 0.5, 0.),
        v(0.12, spring, half * 2.),
        dark_marble(),
    )?;
    let tint = rgb(255, 255, 255);
    let glass = |a: f32, b: f32| {
        [
            v(0., a, -half),
            v(0., a, half),
            v(0., b, half),
            v(0., b, -half),
        ]
        .map(|q| foot + front + q)
    };
    if !broken {
        glazed(&mut room.mirror, glass(0.02, spring), X * k, |q| {
            [
                ((q - foot).z / half + 1.) * 0.5,
                (q - foot).y / (spring + rise),
            ]
        })?;
        for q in arc_line(14, half, rise, 1.).windows(2) {
            let [(z0, y0), (z1, y1)] = [q[0], q[1]];
            let p = [
                v(0., spring, z0),
                v(0., spring, z1),
                v(0., spring + y1, z1),
                v(0., spring + y0, z0),
            ];
            glazed(&mut room.mirror, p.map(|q| foot + front + q), X * k, |q| {
                [
                    ((q - foot).z / half + 1.) * 0.5,
                    (q - foot).y / (spring + rise),
                ]
            })?;
        }
        return Ok(());
    }
    pane(&mut room.mirror, glass(0.02, spring * 0.42), X * k, tint)?;
    for _ in 0..16 {
        let c = foot
            + v(
                k * room.rng.range([0.2, 2.8]),
                room.rng.range([1.4, 6.6]),
                room.rng.range([-2.4, 2.4]),
            );
        splinter(room, c, k)?;
    }
    Ok(())
}

/// A face of a larger glass, with the uv of the whole of it.
fn glazed(
    m: &mut Mesh,
    p: [Vec3; 4],
    towards: Vec3,
    uv: impl Fn(Vec3) -> [f32; 2],
) -> EngineResult<()> {
    let facing = (p[1] - p[0]).cross(p[2] - p[0]).dot(towards) >= 0.;
    let mut ids = vec![];
    for q in p {
        let id = m.add_point(q)?;
        m.set_point_uv(id, uv(q))?;
        m.set_point_color(id, rgb(255, 255, 255))?;
        ids.push(id);
    }
    if !facing {
        ids.reverse();
    }
    m.add_quad(ids[0], ids[1], ids[2], ids[3])
}

/// A piece of mirror that never fell.
fn splinter(room: &mut Room, c: Vec3, k: f32) -> EngineResult<()> {
    let s = room.rng.range([0.12, 0.55]);
    let n = (X * k + v(0., room.rng.range([-0.7, 0.7]), room.rng.range([-0.9, 0.9]))).normalize();
    let (a, b) = (
        n.any_orthonormal_vector(),
        n.cross(n.any_orthonormal_vector()),
    );
    let turn = room.rng.range([0., TAU]);
    let (a, b) = (
        a * turn.cos() + b * turn.sin(),
        b * turn.cos() - a * turn.sin(),
    );
    let p = [
        a * s,
        b * (s * 0.5),
        a * (-s * 0.8) + b * (s * 0.1),
        b * (-s * 0.42),
    ]
    .map(|q| c + q);
    pane(&mut room.mirror, p, n, rgb(255, 255, 255))?;
    pane(
        &mut room.mirror,
        p.map(|q| q - n * 0.012),
        -n,
        rgb(255, 255, 255),
    )
}

/// The great window over the dais: the sea behind it, seen through violet.
fn rose(room: &mut Room, z: f32) -> EngineResult<()> {
    let mid = v(0., 11.6, z);
    let r = 3.6;
    for i in 0..12 {
        let [a, b] = [i, i + 1].map(|i| TAU * i as f32 / 12.);
        let at = |a: f32, r: f32| mid + X * (a.sin() * r) + Y * (a.cos() * r);
        for (r0, r1, c) in [(0.9, 2.2, violet()), (2.2, r, rgb(92, 104, 214))] {
            let c = dimmed(c, room.rng.range([0.3, 0.75]));
            pane(
                &mut room.m.light,
                [at(a, r0), at(b, r0), at(b, r1), at(a, r1)].map(|p| p - Z * 0.1),
                Z,
                c,
            )?;
        }
        beam(
            &mut room.m.bronze,
            at(a, 0.7),
            at(a, r + 0.1),
            0.14,
            silver(),
        )?;
    }
    for (r, w, c) in [
        (0.8, 0.2, silver()),
        (2.2, 0.14, silver()),
        (r, 0.3, silver()),
    ] {
        hoop(&mut room.m.bronze, mid, X, Y, r, w, c)?;
    }
    hoop(&mut room.m.stone, mid, X, Y, r + 0.5, 0.8, marble())?;
    boss(&mut room.m.light, mid - Z * 0.1, 0.62, violet())?;
    for x in [-3.2, 0., 3.2] {
        // Three lancets under it.
        let foot = v(x, 2.6, z);
        for e in BOTH {
            beam(
                &mut room.m.stone,
                foot + X * (e * 1.25),
                foot + v(e * 1.25, 3.2, 0.),
                0.32,
                marble(),
            )?;
        }
        arch(
            &mut room.m.stone,
            foot + Y * 3.2,
            X,
            [1.25, 1.5, 1.],
            0.32,
            12,
            marble(),
        )?;
        for (j, c) in [
            violet(),
            rgb(70, 96, 200),
            rgb(110, 84, 200),
            rgb(60, 130, 190),
        ]
        .into_iter()
        .enumerate()
        {
            let y = j as f32 * 0.95;
            let c = dimmed(c, room.rng.range([0.25, 0.6]));
            pane(
                &mut room.m.light,
                [
                    v(-1.1, y, -0.05),
                    v(1.1, y, -0.05),
                    v(1.1, y + 0.9, -0.05),
                    v(-1.1, y + 0.9, -0.05),
                ]
                .map(|p| foot + p),
                Z,
                c,
            )?;
        }
    }
    room.m
        .lamps
        .push((mid + v(0., -1., 3.), violet(), 34., 26.));
    shaft(
        &mut room.arcs,
        mid + Z * 0.4,
        v(0., 0.2, z + 14.),
        5.5,
        dimmed(violet(), 0.35),
    )
}

fn dais(room: &mut Room, end: f32) -> EngineResult<()> {
    for i in 0..3 {
        let mut step = Mesh::new();
        let (h, d, wide) = (
            0.24 * (i + 1) as f32,
            6.6 - 1.1 * i as f32,
            12. - 1.4 * i as f32,
        );
        // (No two steps share a plane, even inside the stack.)
        let sunk = 0.2 + 0.03 * i as f32;
        step.add_box(
            v(0., (h - sunk) * 0.5, end + d * 0.5 - 0.03 * i as f32),
            v(wide, h + sunk, d),
            dimmed(marble(), 0.8 + 0.1 * i as f32),
        )?;
        room.m.solid(&step);
        room.m.stone.append_translated(&step, Vec3::ZERO)?;
    }
    let mut rng = Rng::new(77);
    for k in BOTH {
        candles(&mut room.m, v(k * 4., 0.72, end + 1.6), &mut rng, 8)?;
        spilt_books(&mut room.m, v(k * 2.8, 0.74, end + 2.6), &mut rng, 9, 0.8)?;
    }
    // The librarian's desk, slanted, an open codex on it.
    let desk = v(0., 0.72, end + 1.7);
    room.m
        .enamel
        .add_box(desk + Y * 0.5, v(2.6, 1., 0.8), rgb(84, 66, 62))?;
    room.m
        .enamel
        .add_box(desk + Y * 1.05, v(3., 0.12, 1.1), rgb(110, 88, 76))?;
    room.m.stops.push((desk + Y * 0.55, v(1.5, 0.55, 0.55)));
    for k in BOTH {
        let up = (Y + X * k * 0.12).normalize();
        add_turned_box(
            &mut room.m.cloth,
            desk + v(k * 0.33, 1.17, 0.),
            [up.cross(Z), up, Z],
            v(0.32, 0.035, 0.42),
            rgb(222, 210, 180),
        )?;
    }
    Ok(())
}

pub(super) fn scriptorium(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "scriptorium")?;
    room.floor_rough = 0.62; // the one dry room
    let mut rng = Rng::new(304);
    let colors = [rgb(112, 100, 92), rgb(80, 72, 70), rgb(84, 74, 120)];
    room.pave(w, [8., 8.], 1.2, colors, |x, z| {
        x.abs() < 7.3 && z.abs() < 7.3
    })?;
    for k in BOTH {
        bookcase(&mut room.m, v(k * 7.6, 0., 0.), X * -k, 13., 3.8, &mut rng)?;
        for z in [-4.4, 0., 4.4] {
            // Copyists' desks under one lamp each.
            let p = v(k * 3.9, 0., z);
            let up = (Y - X * k * 0.35).normalize();
            room.m
                .enamel
                .add_box(p + Y * 0.42, v(0.7, 0.86, 1.5), rgb(74, 58, 54))?;
            add_turned_box(
                &mut room.m.enamel,
                p + Y * 1.03,
                [up.cross(Z), up, Z],
                v(0.55, 0.05, 0.9),
                rgb(112, 88, 74),
            )?;
            add_turned_box(
                &mut room.m.cloth,
                p + Y * 1.11,
                [up.cross(Z), up, Z],
                v(0.34, 0.012, 0.46),
                rgb(214, 202, 172),
            )?;
            room.m.stops.push((p + Y * 0.55, v(0.5, 0.55, 0.85)));
        }
        beam(
            &mut room.m.stone,
            v(k * 7.7, 4., -7.6),
            v(k * 7.7, 4., 7.6),
            0.5,
            marble(),
        )?;
    }
    for z in [-6., -2., 2., 6.] {
        for k in BOTH {
            beam(
                &mut room.m.enamel,
                v(k * 7.6, 4.1, z),
                v(0., 7.5, z),
                0.34,
                rgb(70, 56, 52),
            )?;
        }
        beam(
            &mut room.m.enamel,
            v(-5.4, 5.2, z),
            v(5.4, 5.2, z),
            0.26,
            rgb(70, 56, 52),
        )?;
    }
    for z in [-4., 4.] {
        orb_lamp(
            &mut room.m,
            v(0., 3.9, z),
            v(0., 7.8, z),
            0.28,
            candle(),
            7.,
            10.,
        )?;
    }
    let mut far = Rng::new(9);
    candles(&mut room.m, v(0., 0.03, -6.4), &mut far, 9)?;
    spilt_books(&mut room.m, v(1., 0.03, -4.), &mut far, 24, 2.2)?;
    Ok(room)
}
