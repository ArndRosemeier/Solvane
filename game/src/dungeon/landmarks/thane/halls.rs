//! Where the giants eat, swear and are judged: the mead hall, the oath
//! table and the throne.
use super::*;

/// Under a table's top a rider still has room.
const TABLE_M: f32 = 4.1;

/// The hall lies along its own z: the great door at -z, the high end at +z.
pub(super) fn mead_hall(r: &mut Room, _: &Warren, _: Place) -> EngineResult<()> {
    for k in BOTH {
        table(r, v(6.9 * k, 0., -5.), 13.5, k)?;
    }
    hearth(r, -17., 5.)?;
    // Tie beams from pier to pier, a king post and struts under the ridge.
    for i in -2..=2 {
        let z = i as f32 * 11.;
        let y = 12.4;
        let m = &mut r.m;
        for (a, b, thick) in [
            (v(-14., y, z), v(14., y, z), 1.1),
            (v(0., y, z), v(0., 23.4, z), 0.8),
            (v(-9., y + 0.3, z), v(-1., 19.5, z), 0.62),
            (v(9., y + 0.3, z), v(1., 19.5, z), 0.62),
        ] {
            beam(&mut m.enamel, a, b, thick, oak())?;
        }
        for k in BOTH {
            hoop(&mut m.bronze, v(k * 9., y, z), Y, Z, 0.66, 0.16, steel())?;
            hoop(&mut m.bronze, v(k * 0.9, y, z), Y, Z, 0.66, 0.16, steel())?;
        }
    }
    beam(
        &mut r.m.enamel,
        v(0., 22.6, -33.),
        v(0., 22.6, 33.),
        0.7,
        oak(),
    )?;
    // The trophies' chains; the skulls hang in them (the looks' `places`).
    for (z, drop) in [(-22., 1.1), (0., 1.6), (22., 1.1)] {
        for k in BOTH {
            r.m.chain(
                v(k * 1.5, 12.2, z),
                v(k * 1.1, 11.6 - drop, z),
                0.34,
                steel(),
            )?;
        }
    }
    for i in -2..=2 {
        for k in BOTH {
            let z = i as f32 * 11. + 5.5;
            r.m.banner(
                v(k * 12.9, 11., z),
                0.,
                1.6,
                if i % 2 == 0 {
                    rgb(96, 44, 34)
                } else {
                    rgb(48, 66, 96)
                },
            )?;
        }
    }
    // The high end: two steps up, a long bench for the jarl's own table.
    for (j, (z, w)) in [(24.4, 10.5), (26.6, 9.6)].into_iter().enumerate() {
        let c = v(0., 0.2 + 0.36 * j as f32, z + 3.);
        r.m.stone_block(c, v(w, 0.3 + 0.18 * j as f32, 3.4), &mut r.rng, dark())?;
    }
    for k in BOTH {
        r.fire_basket(v(8.4 * k, 0., 21.), 3.6, 1.25)?;
    }
    // Firelight caught in the smoke under the roof, and cold light through a
    // slot of ice in each gable.
    for z in [-22., 0., 22.] {
        r.m.lamps
            .push((v(0., 15.5, z), rgb(255, 176, 112), 11., 22.));
    }
    for k in BOTH {
        shard(
            &mut r.m.light,
            v(0., 13.8, k * 33.2),
            v(0., 21.5, k * 33.2),
            0.9,
            rgb(74, 138, 196),
        )?;
        r.m.lamps
            .push((v(0., 16., k * 29.), rgb(140, 200, 255), 14., 22.));
    }
    Ok(())
}

/// A table for giants along z with its bench on the wall's side.
fn table(r: &mut Room, c: Vec3, half: f32, side: f32) -> EngineResult<()> {
    let Room { m, rng, .. } = r;
    // Four planks to the top, none quite as long as its neighbour.
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 1.12;
        let long = half - rng.range([0., 0.7]);
        let y = TABLE_M + 0.26 + rng.range([-0.03, 0.03]);
        let (off, shade) = (
            rng.range([-0.3, 0.3]),
            forms::dimmed(oak(), rng.range([0.8, 1.05])),
        );
        block(
            &mut m.enamel,
            c + v(x, y, off),
            [X, Y, Z],
            v(0.545, 0.26, long),
            0.07,
            rng,
            shade,
        )?;
    }
    m.stops
        .push((c + Y * (TABLE_M + 0.26), v(2.22, 0.28, half)));
    let legs = 4;
    for i in 0..legs {
        let z = (i as f32 / (legs - 1) as f32 * 2. - 1.) * (half - 1.4);
        for k in BOTH {
            m.timber(
                c + v(k * 1.62, TABLE_M * 0.5 - 0.1, z),
                v(0.36, TABLE_M * 0.5 + 0.1, 0.42),
                rng,
                oak(),
            )?;
            beam(
                &mut m.enamel,
                c + v(k * 1.5, TABLE_M - 1.3, z),
                c + v(k * 0.3, TABLE_M - 0.02, z),
                0.3,
                oak(),
            )?;
        }
        beam(
            &mut m.enamel,
            c + v(-2.1, TABLE_M - 0.24, z),
            c + v(2.1, TABLE_M - 0.24, z),
            0.5,
            oak(),
        )?;
    }
    let bench = c + X * side * 3.7;
    for i in 0..2 {
        let x = (i as f32 - 0.5) * 0.86;
        block(
            &mut m.enamel,
            bench + v(x, 2.2 + 0.02 * i as f32, 0.),
            [X, Y, Z],
            v(0.42, 0.17, half - 0.4 * i as f32),
            0.05,
            rng,
            oak(),
        )?;
    }
    m.stops.push((bench + Y * 2.2, v(0.86, 0.18, half)));
    for i in 0..5 {
        let z = (i as f32 * 0.5 - 1.) * (half - 0.9);
        m.timber(bench + v(0., 0.98, z), v(0.62, 1.06, 0.24), rng, oak())?;
    }
    // What was left standing: horns of mead, platters, a keg.
    let top = TABLE_M + 0.55;
    for i in 0..11 {
        let z = -half + 1.6 + i as f32 * (2. * half - 3.2) / 10. + rng.range([-0.5, 0.5]);
        let x = if i % 2 == 0 { 1.2 } else { -1.2 } + rng.range([-0.3, 0.3]);
        let p = c + v(x, top - 0.04, z);
        match i % 4 {
            0 | 2 => tankard(m, p, rng.range([0.8, 1.05]))?,
            1 => turned(
                &mut m.bronze,
                p,
                [
                    (0., 0.4, 0.),
                    (0.08, 0.86, 0.),
                    (0.2, 0.98, 0.),
                    (0.21, 0.9, 0.),
                    (0.12, 0.7, 0.),
                ],
                20,
                rgb(150, 142, 128),
            )?,
            _ => barrel(m, p, 0.62, 1.4)?,
        }
    }
    Ok(())
}

fn tankard(m: &mut Casting, p: Vec3, s: f32) -> EngineResult<()> {
    turned(
        &mut m.enamel,
        p,
        [
            (0., 0.5 * s, 0.),
            (0.1 * s, 0.52 * s, 0.03),
            (1.1 * s, 0.42 * s, 0.03),
            (1.16 * s, 0.43 * s, 0.),
            (1.1 * s, 0.34 * s, 0.),
            (0.95 * s, 0.33 * s, 0.),
        ],
        16,
        oak(),
    )?;
    for y in [0.18, 0.92] {
        hoop(
            &mut m.bronze,
            p + Y * y * s,
            X,
            Z,
            0.5 * s,
            0.09 * s,
            steel(),
        )?;
    }
    hoop(
        &mut m.bronze,
        p + v(0.62 * s, 0.6 * s, 0.),
        X,
        Y,
        0.3 * s,
        0.1 * s,
        steel(),
    )
}

/// A standing barrel, `r` round its belly and `h` high.
pub(super) fn barrel(m: &mut Casting, foot: Vec3, r: f32, h: f32) -> EngineResult<()> {
    turned(
        &mut m.enamel,
        foot,
        [
            (0., r * 0.8, 0.),
            (h * 0.03, r * 0.84, r * 0.02),
            (h * 0.28, r * 0.97, r * 0.02),
            (h * 0.5, r, r * 0.02),
            (h * 0.72, r * 0.97, r * 0.02),
            (h * 0.97, r * 0.84, r * 0.02),
            (h, r * 0.8, 0.),
            (h * 0.965, r * 0.74, 0.),
        ],
        24,
        oak(),
    )?;
    for (t, wide) in [(0.09, 0.9), (0.3, 0.985), (0.7, 0.985), (0.91, 0.9)] {
        hoop(
            &mut m.bronze,
            foot + Y * h * t,
            X,
            Z,
            r * wide,
            r * 0.09,
            steel(),
        )?;
    }
    Ok(())
}

/// The fire trench down the middle of the hall, from `a` to `b` along z.
fn hearth(r: &mut Room, a: f32, b: f32) -> EngineResult<()> {
    let Room { m, rng, .. } = r;
    let mut z = a;
    while z < b {
        let half = rng.range([0.8, 1.35]).min((b - z) * 0.5).max(0.3);
        for k in BOTH {
            let c = v(k * 1.95, 0.2 + rng.range([-0.05, 0.05]), z + half);
            block(
                &mut m.stone,
                c,
                [X, Y, Z],
                v(0.4, 0.46, half - 0.03),
                0.09,
                rng,
                dark(),
            )?;
        }
        z += half * 2.;
    }
    for z in [a - 0.2, b + 0.2] {
        m.stone_block(v(0., 0.2, z), v(2.3, 0.5, 0.42), rng, dark())?;
    }
    m.stops
        .push((v(0., 0.25, (a + b) * 0.5), v(2.35, 0.5, (b - a) * 0.5)));
    // Whole trunks laid across, and the coals between them.
    let n = 5;
    for i in 0..n {
        let z = a + (b - a) * (i as f32 + 0.5) / n as f32;
        m.beds.push((v(0., 0.28, z), 1.35));
        m.lamps.push((v(0., 2.1, z), fire(), 7.5, 17.));
        for k in BOTH {
            beam(
                &mut m.enamel,
                v(-1.5, 0.35, z + k * 1.2),
                v(1.4, 0.62, z + k * 0.7),
                0.42,
                rgb(52, 40, 34),
            )?;
        }
    }
    Ok(())
}

/// One slab for the whole company to lay their hands on, seven seats of
/// basalt round it and the oath running round its rim.
pub(super) fn oath_table(r: &mut Room, _: &Warren, _: Place) -> EngineResult<()> {
    {
        let Room { m, rng, .. } = r;
        for k in 0..6 {
            let d = Vec2::from_angle(TAU * k as f32 / 6.) * 2.7;
            hex(
                &mut m.stone,
                v(d.x, -0.6, d.y),
                v(d.x, 1.45, d.y),
                0.72,
                rng,
                dark(),
            )?;
        }
        turned(
            &mut m.stone,
            Y * 1.3,
            [
                (0., 3.6, 0.),
                (0.12, 4.35, 0.09),
                (0.62, 4.5, 0.09),
                (0.74, 4.38, 0.),
                (0.7, 3.2, 0.),
                (0.74, 3.05, 0.),
            ],
            28,
            basalt(),
        )?;
        m.stops.push((Y * 1., v(3.2, 1.05, 3.2)));
        for turn in [22.5f32, 45.] {
            m.turned
                .push((Place::new(0., 1., 0.).with_yaw_deg(turn), v(3.2, 1.05, 3.2)));
        }
        // Six seats: the ways in from three sides stay open.
        for a in [22f32, 95., 142., 200., 262., 318.] {
            let d = Vec2::from_angle(a.to_radians());
            let p = v(d.x, 0., d.y) * 8.4;
            m.columns(p, 1.35, 1.7, Vec3::ZERO, rng, basalt())?;
            m.columns(
                p + v(d.x, 0., d.y) * 1.7,
                1.2,
                4.6,
                v(d.x, 0., d.y) * 0.5,
                rng,
                dark(),
            )?;
        }
    }
    for k in 0..12 {
        let a = TAU * k as f32 / 12.;
        let d = v(a.cos(), 0., a.sin());
        r.runes(d * 4.42 + Y * 1.7, v(-d.z, 0., d.x), Y, d, 0.46, 2)?;
    }
    r.m.lamps.push((Y * 3.4, rune(), 9., 15.));
    for a in [58f32, 230.] {
        let d = Vec2::from_angle(a.to_radians()) * 11.6;
        r.fire_basket(v(d.x, 0., d.y), 3.2, 0.95)?;
    }
    Ok(())
}

/// The way in is at -z, the seat at +z on three broad steps, behind a rail
/// of the spears of an army that came to take it.
pub(super) fn throne(r: &mut Room) -> EngineResult<()> {
    let seat = v(0., 0., 17.);
    {
        let Room { m, rng, .. } = r;
        // Three rounds of steps, each a ring of hewn blocks on a core.
        for (j, (wide, top)) in [(10.6, 0.42), (9., 0.84), (7.4, 1.26)]
            .into_iter()
            .enumerate()
        {
            turned(
                &mut m.stone,
                seat + Y * -0.7,
                [(0., wide - 0.5, 0.), (0.7 + top - 0.03, wide - 0.45, 0.)],
                24,
                dark(),
            )?;
            let n = 26 - j * 4;
            for k in 0..n {
                let a = TAU * (k as f32 + 0.5 * (j % 2) as f32) / n as f32;
                let d = v(a.cos(), 0., a.sin());
                let half = v(0.72, 0.36, PI * wide / n as f32 - 0.04);
                // Neighbours overlap at their inner ends: every other one lies higher.
                let up = 0.014 * (k % 2) as f32 + rng.range([0., 0.006]);
                let c = seat + d * (wide - 0.7) + Y * (top - 0.34 + up);
                block(
                    &mut m.stone,
                    c,
                    [d, Y, v(-d.z, 0., d.x)],
                    half,
                    0.08,
                    rng,
                    if (k + j) % 3 == 0 { basalt() } else { dark() },
                )?;
            }
            // A round step as three square stops turned about.
            for turn in [0f32, 30., 60.] {
                let half = wide * 0.76;
                m.turned.push((
                    Place::new(seat.x, top * 0.5, seat.z).with_yaw_deg(turn),
                    v(half, top * 0.5, half),
                ));
            }
        }
        spear_rail(m, seat, rng)?;
        // Rune pillars down both sides of the cross.
        for (x, z, h) in [
            (8.6, -18., 20.),
            (8.9, -8.5, 22.),
            (17.5, 7.8, 17.),
            (13.4, 20.5, 19.),
        ] {
            for k in BOTH {
                m.columns(v(k * x, 0., z), 2.1, h, Vec3::ZERO, rng, basalt())?;
                m.crystal(v(k * (x - 1.4), 0., z + 1.9), 0.9, rune())?;
            }
        }
    }
    for (x, z) in [(8.6, -18.), (8.9, -8.5)] {
        for k in BOTH {
            for y in [3.4, 5.4, 7.4] {
                r.runes(v(k * (x - 2.25), y, z), Y, Z, -X * k, 0.95, 1)?;
            }
            r.m.lamps.push((v(k * (x - 3.4), 4.6, z), rune(), 8., 13.));
        }
    }
    for k in BOTH {
        r.fire_basket(v(12.4 * k, 0., 9.6), 4.6, 1.6)?;
        r.fire_basket(v(5.6 * k, 0., -24.), 3.4, 1.1)?;
        r.m.banner(v(5.4 * k, 20., 25.2), 0., 3.2, rgb(42, 62, 104))?;
        // Its pole rests on two irons let into the wall behind.
        for side in BOTH {
            let x = 5.4 * k + 2. * side;
            beam(
                &mut r.m.bronze,
                v(x, 19.95, 25.05),
                v(x, 20.7, 31.),
                0.24,
                steel(),
            )?;
        }
    }
    r.m.lamps
        .push((seat + v(0., 9., -5.), rgb(150, 205, 255), 24., 26.));
    // Clear ice in tall slots behind the seat and down the arms of the cross:
    // the only windows in the hall.
    for (x, z, low, high, wide) in [
        (0f32, 27.2f32, 9., 25., 1.5),
        (-5.2, 27.6, 7., 20., 1.1),
        (5.2, 27.6, 7., 20., 1.1),
        (-27., 4., 6., 18., 1.2),
        (-27., -4., 6., 18., 1.2),
        (27., 4., 6., 18., 1.2),
        (27., -4., 6., 18., 1.2),
    ] {
        let across: Vec3 = if x.abs() > 20. { Z } else { X };
        for (off, cut) in [(0., 0.), (-0.62, 0.22), (0.62, 0.16)] {
            let foot = v(x, low + (high - low) * cut * 0.5, z) + across * (off * wide);
            shard(
                &mut r.m.light,
                foot,
                foot + Y * ((high - low) * (1. - cut)),
                wide * 0.42,
                rgb(74, 138, 196),
            )?;
        }
        let inward = v(
            -x.signum() * f32::from(x.abs() > 20.),
            0.,
            -f32::from(z > 20.),
        );
        r.m.lamps.push((
            v(x, (low + high) * 0.45, z) + inward * 3.,
            rgb(140, 200, 255),
            13.,
            20.,
        ));
    }
    for z in [-14., 4.] {
        r.m.lamps
            .push((v(0., 17., z), rgb(150, 196, 240), 15., 26.));
    }
    Ok(())
}

/// Spears bent over and driven into the floor in a ring, open towards the hall.
fn spear_rail(m: &mut Casting, seat: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let ring = 13.2;
    let n = 84;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let d = v(a.cos(), 0., a.sin());
        // Five metres of the ring stay open where the petitioner stands, and
        // the wall is close behind the seat.
        if d.z < -0.93 || d.z > 0.62 {
            continue;
        }
        let along = v(-d.z, 0., d.x);
        let foot = seat + d * ring;
        let up = rng.range([1.7, 2.5]);
        let turn = along * rng.range([1.3, 2.4]) * if i % 2 == 0 { 1. } else { -1. };
        let mid = foot + Y * up + turn * 0.45;
        let end = foot + Y * (up * rng.range([0.72, 0.95])) + turn * 1.25 - d * 0.2;
        let shaft = if i % 3 == 0 { oak() } else { rgb(96, 78, 62) };
        beam(&mut m.enamel, foot - Y * 0.5, mid, 0.13, shaft)?;
        beam(&mut m.enamel, mid, end, 0.12, shaft)?;
        spike(
            &mut m.bronze,
            &[(end, 0.13), (end + (end - mid).normalize() * 0.7, 0.01)],
            i as u64,
            steel(),
        )?;
        if i % 3 == 0 {
            m.stops.push((foot + Y * 0.9, v(0.62, 1., 0.62)));
        }
    }
    Ok(())
}
