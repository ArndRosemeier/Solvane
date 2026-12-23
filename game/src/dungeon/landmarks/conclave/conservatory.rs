//! The Ley-Siphon Conservatory: a round well of three storeys, the siphon in
//! its crown, the core that hangs under it and the pylons that feed it.
use super::*;

/// The floor and the two ring walks: radius of the wall and height.
const RINGS: [(f32, f32); 3] = [(16., 0.), (22., 13.), (28., 26.)];
const CROWN: f32 = 44.;

pub(super) fn well(w: &Warren, wheels: &mut Vec<tide::Wheel>) -> EngineResult<Room> {
    let mut room = Room::new(w, "conservatory")?;
    let colors = [rgb(118, 130, 140), rgb(58, 76, 92), rgb(62, 128, 160)];
    room.pave(w, [16., 16.], 1.55, colors, |x, z| {
        Vec2::new(x, z).length() < 15.2
    })?;
    for (r, w) in [(3.2, 0.16), (6.4, 0.1), (9.8, 0.16), (13.4, 0.12)] {
        hoop(&mut room.m.bronze, Y * 0.03, X, Z, r, w, silver())?;
    }
    storey(&mut room, RINGS[0].0, 0., 13., 14, 0.6)?;
    storey(&mut room, RINGS[1].0, 13., 13., 20, 0.5)?;
    storey(&mut room, RINGS[2].0, 26., 10.2, 26, 0.46)?;
    ring_edge(&mut room, 16.1, 13., 34, 0.14)?;
    ring_edge(&mut room, 22.1, 26., 46, 0.1)?;
    ribs(&mut room)?;
    siphon(&mut room)?;
    for i in 0..4 {
        pylon(&mut room, i)?;
    }
    alcoves(&mut room)?;
    gardens(&mut room)?;
    drifting(&room, wheels)?;
    Ok(room)
}

/// Silver ribs that close the dome, with panes of sea between them.
fn ribs(room: &mut Room) -> EngineResult<()> {
    let (n, rows) = (26, 5);
    let at = |i: usize, j: usize| {
        let t = j as f32 / rows as f32 * 1.35;
        round(TAU * i as f32 / n as f32) * (27.2 * t.cos()) + Y * (36.2 + (CROWN - 36.6) * t.sin())
    };
    for i in 0..n {
        for j in 0..rows {
            beam(&mut room.m.bronze, at(i, j), at(i, j + 1), 0.34, silver())?;
            beam(&mut room.m.bronze, at(i, j), at(i + 1, j), 0.24, tarnish())?;
            let p = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let mid = p.iter().sum::<Vec3>() * 0.25;
            pane(&mut room.sea, p, Y * 20. - mid, sea_light())?;
        }
    }
    Ok(())
}

/// The great funnel in the crown, its beam, and the core it draws from.
fn siphon(room: &mut Room) -> EngineResult<()> {
    let top = Y * 28.;
    turned(
        &mut room.m.bronze,
        top,
        [
            (0., 0.75, 0.),
            (0.4, 1.15, 0.),
            (0.9, 0.95, 0.),
            (3.2, 1.5, 0.1),
            (6.4, 2.8, 0.14),
            (9.6, 4.9, 0.18),
            (12.4, 6.6, 0.2),
            (15.4, 6.9, 0.),
        ],
        28,
        silver(),
    )?;
    for (y, r) in [(0.6, 1.2), (3.2, 1.62), (6.4, 2.95), (9.6, 5.05)] {
        hoop(&mut room.m.bronze, top + Y * y, X, Z, r, 0.3, brass())?;
    }
    for i in 0..8 {
        let d = round(TAU * i as f32 / 8.);
        rib(
            &mut room.m.bronze,
            [
                (top + d * 1.2 + Y * 0.5, 0.18),
                (top + d * 4.6 + Y * 2.4, 0.22),
                (top + d * 9. + Y * 6.5, 0.22),
                (top + d * 16. + Y * 12.4, 0.26),
            ],
            tarnish(),
        )?;
    }
    let core = Y * 14.;
    // Grown crystals through one heart, each a shade of its own.
    for (i, (lean, long, r)) in [
        (0.05, 3.6, 0.95),
        (0.2, 2.9, 0.72),
        (0.27, 2.5, 0.6),
        (0.22, 3.1, 0.66),
        (0.34, 1.9, 0.5),
    ]
    .into_iter()
    .enumerate()
    {
        let d = round(2.4 * i as f32) * (lean * long);
        let tint = dimmed(sapphire(), 0.16 + 0.07 * (i % 3) as f32);
        shard(
            &mut room.m.light,
            core - d * 0.3 - Y * 0.4,
            core + d + Y * long,
            r,
            tint,
        )?;
        shard(
            &mut room.m.light,
            core + d * 0.3 + Y * 0.3,
            core + v(d.z, 0., -d.x) - Y * (long * 0.9),
            r * 0.94,
            tint,
        )?;
    }
    for i in 0..9 {
        let d = round(TAU * i as f32 / 9. + 0.3);
        let lift = Y * room.rng.range([-1.3, 1.3]);
        let p = core + d * 2.1 + lift;
        shard(
            &mut room.m.light,
            p - Y * 0.5,
            p + Y * room.rng.range([0.7, 1.7]) + d * 0.5,
            room.rng.range([0.16, 0.36]),
            dimmed(sapphire(), 0.4),
        )?;
    }
    for (r, a, b) in [
        (3.4, X, Z),
        (4., (X + Y * 0.5).normalize(), Z),
        (4.5, X, (Z + Y * 0.6).normalize()),
    ] {
        hoop(&mut room.m.bronze, core, a, b, r, 0.2, silver())?;
    }
    // Pins join the rings; three chains carry them from the funnel's lip.
    for k in BOTH {
        beam(
            &mut room.m.bronze,
            core + Z * (k * 3.35),
            core + Z * (k * 4.05),
            0.12,
            brass(),
        )?;
        beam(
            &mut room.m.bronze,
            core + X * (k * 3.35),
            core + X * (k * 4.55),
            0.12,
            brass(),
        )?;
    }
    for i in 0..3 {
        let d = round(TAU * i as f32 / 3.);
        beam(
            &mut room.m.bronze,
            core + d * 3.4,
            top + d * 0.95 + Y * 0.3,
            0.11,
            tarnish(),
        )?;
    }
    shaft(&mut room.arcs, core + Y * 3., top, 3.4, sapphire())?;
    shaft(
        &mut room.arcs,
        core - Y * 3.,
        Y * 0.1,
        2.2,
        dimmed(sapphire(), 0.7),
    )?;
    for k in BOTH {
        room.m
            .lamps
            .push((core + X * (k * 4.8), sapphire(), 15., 28.));
    }
    room.m.lamps.push((Y * 25., sapphire(), 24., 26.));
    room.m.lamps.push((Y * 3., candle(), 6., 14.));
    Ok(())
}

/// A silver pylon on a stepped foot; the arcs leap from its head to the core.
fn pylon(room: &mut Room, i: usize) -> EngineResult<()> {
    let d = round(TAU * (i as f32 + 0.5) / 4.);
    let p = d * 11.6;
    for (y, s) in [(0.15, 2.4), (0.5, 1.8), (0.9, 1.3)] {
        room.m
            .stone
            .add_box(p + Y * y, v(s, 0.44, s), dimmed(marble(), 1. - 0.1 * y))?;
    }
    room.m.stops.push((p + Y * 2., v(0.95, 2.2, 0.95)));
    turned(
        &mut room.m.bronze,
        p + Y,
        [
            (0., 0.5, 0.),
            (0.5, 0.62, 0.),
            (0.8, 0.36, 0.),
            (6.8, 0.22, 0.04),
            (7., 0.4, 0.),
            (7.3, 0.24, 0.),
        ],
        12,
        silver(),
    )?;
    for j in 0..5 {
        let (c, r) = (p + Y * (3. + 1.05 * j as f32), 0.72 - 0.08 * j as f32);
        hoop(&mut room.m.bronze, c, X, Z, r, 0.13, brass())?;
        for s in [X, Z] {
            beam(&mut room.m.bronze, c - s * r, c + s * r, 0.06, tarnish())?;
        }
    }
    let head = p + Y * 8.9;
    boss(&mut room.m.light, head, 0.42, dimmed(sapphire(), 0.6))?;
    for k in BOTH {
        rib(
            &mut room.m.bronze,
            [
                (p + Y * 8., 0.1),
                (head + d.cross(Y) * (k * 0.75), 0.1),
                (head + Y * 0.9 + d.cross(Y) * (k * 0.3), 0.03),
            ],
            silver(),
        )?;
    }
    spark(
        &mut room.arcs,
        head,
        Y * 14. + d * 1.6,
        2.2,
        1.5,
        sapphire(),
    )?;
    let next = round(TAU * (i as f32 + 1.5) / 4.) * 11.6 + Y * 8.9;
    spark(&mut room.arcs, head, next, 3.4, 1.3, sapphire())?;
    room.m.lamps.push((head - d * 0.9, sapphire(), 7., 12.));
    Ok(())
}

/// Between the columns of the two walks: tall windows of dark glass, leaded,
/// some still lit from behind.
fn alcoves(room: &mut Room) -> EngineResult<()> {
    for (n, r, y, wide, high) in [(20, 22., 13., 1.5, 7.), (26, 28., 26., 1.6, 5.4)] {
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5) / n as f32;
            let (out, side) = (round(a), Y.cross(round(a)));
            let p = out * (r - 0.6) + Y * (y + 1.4);
            if !room.free(p, 1.7) {
                continue;
            }
            for k in BOTH {
                beam(
                    &mut room.m.stone,
                    p + side * (k * wide),
                    p + side * (k * wide) + Y * (high - 2.),
                    0.42,
                    marble(),
                )?;
                // Its return into the wall.
                beam(
                    &mut room.m.stone,
                    p + side * (k * wide) + Y * 0.3,
                    p + side * (k * wide) + Y * 0.3 + out,
                    0.36,
                    worn_marble(),
                )?;
            }
            beam(
                &mut room.m.stone,
                p - side * (wide + 0.3),
                p + side * (wide + 0.3),
                0.5,
                worn_marble(),
            )?;
            arch(
                &mut room.m.stone,
                p + Y * (high - 2.),
                side,
                [wide, 2.1, 1.],
                0.42,
                12,
                marble(),
            )?;
            let glass = p + out * 0.1;
            let rows = 6;
            for j in 0..rows {
                let [y0, y1] = [j, j + 1].map(|j| (high - 0.5) * j as f32 / rows as f32);
                let w = |y: f32| wide * (1. - ((y - high + 2.) / 2.2).max(0.).powf(1.6));
                let q = [
                    -side * w(y0) + Y * y0,
                    side * w(y0) + Y * y0,
                    side * w(y1) + Y * y1,
                    -side * w(y1) + Y * y1,
                ];
                pane(&mut room.sea, q.map(|q| glass + q), -out, sea_light())?;
                beam(
                    &mut room.m.bronze,
                    glass + q[0],
                    glass + q[1],
                    0.09,
                    tarnish(),
                )?;
            }
            beam(&mut room.m.bronze, glass, glass + Y * high, 0.1, silver())?;
        }
    }
    Ok(())
}

/// What the conservatory grew: stone beds on every storey, gone to coral,
/// weed and pale crystal.
fn gardens(room: &mut Room) -> EngineResult<()> {
    let mut rng = Rng::new(305);
    for (storey, (r, y)) in RINGS.into_iter().enumerate() {
        let n = [7, 10, 13][storey];
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5) / n as f32;
            let p = round(a) * (r - 1.9) + Y * y;
            if !room.free(p + Y, 1.6) {
                continue;
            }
            planter(&mut room.m, p, a, &mut rng)?;
            if i % 3 == 0 {
                room.m
                    .lamps
                    .push((p + Y * 1.9 - round(a), sea_light(), 5., 9.));
            }
        }
        for _ in 0..12 + 8 * storey {
            let p = round(rng.range([0., TAU])) * (r - 1.1) + Y * (y + [12.2, 12.2, 9.4][storey]);
            weed(&mut room.m.cloth, p, rng.range([0.8, 3.6]), &mut rng)?;
        }
    }
    Ok(())
}

fn planter(m: &mut Casting, p: Vec3, a: f32, rng: &mut Rng) -> EngineResult<()> {
    let out = round(a);
    let axes = [Y.cross(out), Y, out];
    add_turned_box(
        &mut m.stone,
        p + Y * 0.36,
        axes,
        v(1.35, 0.4, 0.62),
        worn_marble(),
    )?;
    add_turned_box(
        &mut m.stone,
        p + Y * 0.8,
        axes,
        v(1.45, 0.08, 0.72),
        marble(),
    )?;
    m.turned.push((
        Place::new(p.x, p.y + 0.42, p.z).with_yaw_deg(a.to_degrees()),
        v(1.4, 0.44, 0.68),
    ));
    for i in 0..7 {
        let q = p + axes[0] * (-1.1 + 0.36 * i as f32) + Y * 0.8 + out * rng.range([-0.3, 0.3]);
        let lean = axes[0] * rng.range([-0.5, 0.5]) - out * rng.range([0., 0.5]);
        let h = rng.range([0.5, 1.9]);
        match i % 3 {
            0 => {
                let tint = [rgb(90, 200, 210), rgb(140, 110, 230)][usize::from(rng.f32() < 0.4)];
                for j in 0..4 {
                    let d = round(1.7 * j as f32 + i as f32);
                    let tip = q + d * (0.16 + 0.1 * j as f32) + Y * h * (0.42 - 0.08 * j as f32);
                    shard(
                        &mut m.light,
                        q + d * 0.08 - Y * 0.05,
                        tip,
                        0.075,
                        dimmed(tint, 0.34),
                    )?;
                }
            }
            1 => {
                // Branching coral.
                let c = [rgb(176, 96, 104), rgb(186, 150, 122), rgb(112, 122, 150)]
                    [(rng.f32() * 3.) as usize % 3];
                root(
                    &mut m.stone,
                    [
                        (q, 0.1),
                        (q + Y * h * 0.4 + lean * 0.2, 0.08),
                        (q + Y * h * 0.8 + lean, 0.03),
                    ],
                    0.,
                    c,
                )?;
                for k in BOTH {
                    let b = q + Y * h * 0.35 + lean * 0.15;
                    root(
                        &mut m.stone,
                        [
                            (b, 0.06),
                            (b + axes[0] * (k * 0.24) + Y * h * 0.2, 0.05),
                            (b + axes[0] * (k * 0.34) + Y * h * 0.5, 0.02),
                        ],
                        0.,
                        c,
                    )?;
                }
            }
            _ => {
                let c = dimmed(rgb(70, 116, 78), rng.range([0.6, 1.]));
                root(
                    &mut m.cloth,
                    [
                        (q, 0.06),
                        (q + Y * h * 0.5 + lean * 0.3, 0.07),
                        (q + Y * h * 0.9 + lean * 1.1, 0.045),
                        (q + Y * h * 0.95 + lean * 1.8, 0.01),
                    ],
                    0.,
                    c,
                )?;
            }
        }
    }
    Ok(())
}

/// Pieces of a stair and a balcony that broke loose and never came down.
fn drifting(room: &Room, wheels: &mut Vec<tide::Wheel>) -> EngineResult<()> {
    for (ring, (r, y, period, n)) in [(8.6, 11., 210., 7), (12., 21., -290., 9)]
        .into_iter()
        .enumerate()
    {
        let mut m = Mesh::new();
        let mut rng = Rng::new(44 + ring as u64);
        for i in 0..n {
            let a = TAU * (i as f32 + rng.range([-0.3, 0.3])) / n as f32;
            let p = round(a) * (r + rng.range([-1.6, 1.6])) + Y * rng.range([-2.8, 2.8]);
            let up = (Y + round(a + 1.) * rng.range([-0.5, 0.5])).normalize();
            let x = up.cross(round(a + 2.)).normalize();
            let axes = [x, up, x.cross(up)];
            let s = rng.range([0.5, 1.5]);
            add_turned_box(&mut m, p, axes, v(s, 0.2, s * 0.6), worn_marble())?;
            add_turned_box(
                &mut m,
                p + up * 0.3 + x * 0.2,
                axes,
                v(s * 0.7, 0.12, s * 0.55),
                marble(),
            )?;
            for j in 0..3 {
                let q = p + up * 0.4 + x * (s * (-0.4 + 0.4 * j as f32));
                beam(&mut m, q, q + up * rng.range([0.3, 0.8]), 0.17, marble())?;
            }
            for _ in 0..3 {
                let q = p + round(rng.range([0., TAU])) * (s + 0.4) + Y * rng.range([-0.8, 0.8]);
                add_turned_box(&mut m, q, axes, v(0.16, 0.1, 0.2), worn_marble())?;
            }
        }
        finish::marble()?.apply_triplanar(&mut m)?;
        let at = room.at.position + Y * y;
        wheels.push(tide::Wheel::turning(
            m.prepare(),
            Place::new(at.x, at.y, at.z),
            period,
        ));
    }
    Ok(())
}

/// The works behind the middle ring: stills and glass, still warm.
pub(super) fn works(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "siphon_works")?;
    let colors = [rgb(96, 104, 114), rgb(66, 74, 88), rgb(150, 120, 80)];
    room.pave(w, [9., 10.], 1.2, colors, |x, z| {
        x.abs() < 8.2 && z.abs() < 9.2
    })?;
    for (x, z, s) in [(4.8, -5.6, 1.2), (4.8, 0., 1.4), (4.8, 5.6, 1.1)] {
        let p = v(x, 0., z);
        room.m.stops.push((p + Y * 1.6, v(1.15 * s, 1.6, 1.15 * s)));
        turned(
            &mut room.m.bronze,
            p,
            [
                (0., 1.2 * s, 0.),
                (0.3, 1.2 * s, 0.),
                (0.4, s, 0.),
                (1.5, 1.15 * s, 0.),
                (2.3, 0.9 * s, 0.),
                (2.8, 0.34 * s, 0.),
                (4., 0.26 * s, 0.),
            ],
            24,
            brass(),
        )?;
        for (y, r) in [(0.6, 1.06), (1.5, 1.16), (2.2, 0.95)] {
            hoop(&mut room.m.bronze, p + Y * y, X, Z, r * s, 0.12, tarnish())?;
        }
        boss(
            &mut room.m.light,
            p + v(-1.08 * s, 1.1, 0.),
            0.28,
            sapphire(),
        )?;
        let up = p + Y * 4.;
        root(
            &mut room.m.bronze,
            [
                (up, 0.24),
                (up + v(-0.6, 1.6, 0.), 0.24),
                (up + v(-3., 2.4, 0.), 0.2),
                (up + v(-6.6, 1.6, 0.4), 0.2),
                (up + v(-9.4, 1.2, 0.4), 0.2),
            ],
            0.,
            tarnish(),
        )?;
        room.m.lamps.push((p + v(-2., 1.6, 0.), sapphire(), 6., 9.));
    }
    let mut rng = Rng::new(306);
    for z in [-7.5, 7.5] {
        bookcase(
            &mut room.m,
            v(-3., 0., z * 1.28),
            Z * -z.signum(),
            6.,
            3.4,
            &mut rng,
        )?;
    }
    candles(&mut room.m, v(-6.4, 0.03, -5.4), &mut rng, 6)?;
    Ok(room)
}
