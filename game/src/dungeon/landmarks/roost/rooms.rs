//! From the gate to the hub: shed skins, the honour guard's guest hall, the
//! aerie over the sea and the bridges the wind left standing.
use super::*;

/// The gate faces +z, down the ravine: ribs over the road, ice in the cleft.
pub(super) fn mouth(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    for (i, z) in [0.5, 4.6, 8.8, 13.2].into_iter().enumerate() {
        let h = 10.5 - 1.3 * i as f32;
        for k in BOTH {
            r.rib_bone(
                v(k * 5.7, 0., z),
                h,
                v(-k * 4.4, 0., 0.6),
                0.62 - 0.05 * i as f32,
            )?;
        }
    }
    // An arch of ice from fang to fang, and what hangs from it.
    let hung = [
        (-3.1, 7.4, 2.6),
        (-2.1, 9.4, 3.4),
        (-0.9, 11.6, 2.4),
        (1.1, 11.4, 3.1),
        (2.2, 9.2, 2.7),
        (3.3, 7.2, 3.2),
    ];
    let mut arch = vec![v(-7.7, 4., -0.8)];
    arch.extend(hung.map(|(x, y, _)| v(x, y + 0.5, -2.6)));
    arch.push(v(7.7, 4., -0.8));
    for s in arch.windows(2) {
        let on = (s[1] - s[0]).normalize() * 0.3;
        beam(&mut r.m.enamel, s[0] - on, s[1] + on, 1.05, ice())?;
    }
    for (x, y, h) in hung {
        r.hanging_ice(v(x, y, -2.6), h, 0.42)?;
    }
    for k in BOTH {
        r.ice_fang(v(k * 7.2, 0., -1.4), 5.6, 1.5, v(k * 0.8, 0., 0.9))?;
        r.m.crystal(v(k * 5.4, 0., -1.), 0.9, violet())?;
        r.m.lamps.push((v(k * 4.6, 2.2, 0.2), violet(), 5., 10.));
    }
    Ok(())
}

/// What a dragon leaves behind when it grows: the way in goes through it.
pub(super) fn moult_hall(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    husk(
        &mut r.husk,
        &[
            v(0.6, 0., 17.),
            v(1.6, 0., 8.),
            v(-0.6, 0., -2.),
            v(-3.4, 0., -11.),
        ],
        [3.2, 4.5, 4.7, 2.9],
        7,
    )?;
    husk(
        &mut r.husk,
        &[
            v(8.2, 0., 6.),
            v(8.6, 0., 1.),
            v(6.4, 0., -5.),
            v(5.4, 0., -9.5),
        ],
        [0.9, 1.7, 1.8, 0.7],
        11,
    )?;
    for (x, z, h) in [
        (-7.6, 8., 6.),
        (-8.8, 2.5, 4.2),
        (-8.4, -5., 7.),
        (7.4, -12., 5.4),
        (9.4, 5., 6.6),
        (4.4, 17.4, 3.6),
    ] {
        r.ice_fang(v(x, 0., z), h, 1.15, v(-x * 0.12, 0., 0.3))?;
    }
    for z in [12., 0., -12.] {
        let side = if z == 0. { 1. } else { -1. };
        r.m.lamps.push((v(6.2 * side, 3., z), violet(), 6., 13.));
        r.m.crystal(v(7.6 * side, 0., z + 0.8), 0.8, violet())?;
    }
    Ok(())
}

/// A shed skin along `line`: ringed, slit along its belly, torn in places.
/// Both sides show, so it is laid twice.
fn husk(m: &mut Mesh, line: &[Vec3; 4], wide: [f32; 4], seed: u64) -> EngineResult<()> {
    const ALONG: usize = 54;
    const ROUND: usize = 18;
    #[cfg(test)]
    crate::flicker::note(line, wide[1]);
    let at = |t: f32| {
        let x = (t * 3.).min(2.9999);
        let (i, f) = (x as usize, x.fract());
        let e = solvane_base::ease::smoothstep(0., 1., f);
        let bend = |k: usize| line[k.min(3)];
        // Through the points, turning gently.
        let (a, b, c, d) = (bend(i.saturating_sub(1)), bend(i), bend(i + 1), bend(i + 2));
        let p = b
            + (c - a) * (0.5 * f)
            + (a * 2. - b * 5. + c * 4. - d) * (0.5 * f * f)
            + (b * 3. - a - c * 3. + d) * (0.5 * f * f * f);
        (p, wide[i] + (wide[i + 1] - wide[i]) * e)
    };
    for inner in [false, true] {
        let mut rows: Vec<Vec<Option<PointId>>> = vec![];
        for i in 0..=ALONG {
            let t = i as f32 / ALONG as f32;
            let (p, r) = at(t);
            let way = (at((t + 0.02).min(1.)).0 - at((t - 0.02).max(0.)).0).normalize();
            let side = Y.cross(way).normalize();
            // Every third ring is a scale's edge and stands out.
            let ridge = if i % 3 == 0 { 1.045 } else { 0.985 };
            let mut row = vec![];
            for k in 0..=ROUND {
                let a = (-24. + 228. * k as f32 / ROUND as f32).to_radians();
                let sag = 0.09 * fbm2(seed, t * 14., a * 1.6, 3);
                let out = side * a.cos() + Y * a.sin();
                let q = p
                    + Y * (r * 0.42)
                    + out * (r * ridge * (1. + sag) - if inner { 0.05 } else { 0. });
                let q = v(q.x, q.y.max(p.y - 0.25), q.z);
                let scale = ((i / 3 + k) % 2) as f32;
                let id = m.add_point(q)?;
                m.set_point_color(
                    id,
                    forms::dimmed(rgb(198, 196, 212), 0.8 + 0.14 * scale + 0.1 * sag),
                )?;
                row.push(Some(id));
            }
            rows.push(row);
        }
        for i in 0..ALONG {
            for k in 0..ROUND {
                // Torn where it dried first, most of all near its ends.
                let edge = (i.min(ALONG - 1 - i) as f32 / 7.).min(1.);
                if fbm2(seed ^ 3, i as f32 * 0.31, k as f32 * 0.42, 3) > 0.3 + 0.22 * edge {
                    continue;
                }
                let q = [
                    rows[i][k],
                    rows[i][k + 1],
                    rows[i + 1][k + 1],
                    rows[i + 1][k],
                ]
                .map(|p| p.expect("laid"));
                if inner {
                    m.add_quad(q[0], q[1], q[2], q[3])?;
                } else {
                    m.add_quad(q[3], q[2], q[1], q[0])?;
                }
            }
        }
    }
    Ok(())
}

/// The honour guard's hall: guests eat here, and are looked over.
pub(super) fn honor_hall(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    let Room { m, rng, .. } = r;
    for k in 0..14 {
        let a = 360. * k as f32 / 14.;
        let d = round(a, 1.);
        let c = d * 2.7 + Y * (0.22 + rng.range([-0.04, 0.04]));
        block(
            &mut m.stone,
            c,
            [d, Y, v(-d.z, 0., d.x)],
            v(0.42, 0.42, 0.56),
            0.1,
            rng,
            slate(),
        )?;
    }
    m.stops.push((Y * 0.3, v(2.6, 0.45, 2.6)));
    m.beds.push((Y * 0.3, 1.9));
    m.lamps.push((Y * 3., treasure(), 12., 19.));
    // Three curved benches, open towards the ways in and out.
    for mid in [20f32, 105., 255.] {
        for i in -2..=2 {
            let d = round(mid + 13. * i as f32, 1.);
            let c = d * 7.6 + Y * 0.32;
            let axes = [d, Y, v(-d.z, 0., d.x)];
            let h = v(0.62, 0.42, 0.8);
            block(&mut m.stone, c, axes, h, 0.09, rng, slate())?;
            m.turned.push((
                Place::new(c.x, c.y, c.z).with_yaw_deg(flat::yaw_of(d)),
                v(0.8, 0.42, 0.62),
            ));
        }
    }
    // The guard's stands: a spear, a wing-shaped shield, a flag.
    for a in [8f32, 105., 177., 250., 282.] {
        let d = round(a, 1.);
        let side = v(-d.z, 0., d.x);
        let p = d * 14.2;
        m.stone_block(p + Y * 0.3, v(0.9, 0.6, 0.9), rng, slate())?;
        beam(&mut m.bronze, p, p + Y * 7.6, 0.24, gold())?;
        spike(
            &mut m.bronze,
            &[(p + Y * 7.5, 0.3), (p + Y * 9., 0.02)],
            a as u64,
            gold(),
        )?;
        for k in BOTH {
            for j in 0..4 {
                let t = j as f32;
                let low = p + Y * (3.4 - 0.18 * t) - d * 0.3;
                rib(
                    &mut m.bronze,
                    [
                        (low, 0.16),
                        (
                            low + side * k * (0.7 + 0.42 * t) + Y * (1.3 + 0.55 * t),
                            0.12,
                        ),
                        (
                            low + side * k * (1.1 + 0.62 * t) + Y * (2.2 + 0.3 * t),
                            0.02,
                        ),
                    ],
                    gold(),
                )?;
            }
        }
        hoop(
            &mut m.bronze,
            p + Y * 3.5 - d * 0.34,
            side,
            Y,
            0.95,
            0.2,
            gold(),
        )?;
        boss(&mut m.light, p + Y * 3.5 - d * 0.4, 0.42, violet())?;
    }
    Ok(())
}

/// The ledge over the sea where the wyverns nest. The nests are props.
pub(super) fn aerie(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    for (a, wide, h) in [
        (112f32, 2.2, 8.),
        (140., 1.7, 5.),
        (176., 2.6, 10.5),
        (214., 1.8, 6.),
        (246., 2.3, 8.5),
        (284., 1.6, 5.),
    ] {
        let d = round(a, 1.);
        let Room { m, rng, .. } = r;
        m.columns(d * 17.4, wide, h, d * 1.8, rng, slate())?;
    }
    for (a, h) in [(96f32, 5.), (195., 6.5), (228., 5.5)] {
        let d = round(a, 1.);
        r.rib_bone(d * 13.8, h, -d * 3., 0.36)?;
    }
    for a in [18f32, 34., 352.] {
        r.ice_fang(round(a, 15.4), 6.2, 1.4, round(a, 1.2))?;
    }
    r.m.crystal(round(26., 13.2), 1.1, violet())?;
    r.m.lamps
        .push((round(26., 11.6) + Y * 2.4, violet(), 7., 13.));
    Ok(())
}

/// A harp for the wind: a rib strung with wire, bronze pipes under it.
fn wind_harp(r: &mut Room, foot: Vec3, along: Vec3) -> EngineResult<()> {
    r.rib_bone(foot, 7.4, along * 4.4, 0.4)?;
    let m = &mut r.m;
    for i in 0..8 {
        let t = i as f32 / 7.;
        let low = foot + along * (0.7 + 2.9 * t);
        beam(
            &mut m.bronze,
            low + Y * 0.05,
            low + Y * (3.4 + 3.4 * (t * 2.4).sin().max(0.4)),
            0.035,
            rgb(190, 176, 150),
        )?;
    }
    beam(
        &mut m.bronze,
        foot,
        foot + along * 4.2 + Y * 0.3,
        0.26,
        gold(),
    )?;
    for i in 0..5 {
        let p = foot + along * (1. + 0.62 * i as f32) + v(-along.z, 0., along.x) * 0.5;
        turned(
            &mut m.bronze,
            p,
            [
                (0., 0.17, 0.),
                (1.2 + 0.32 * i as f32, 0.17, 0.),
                (1.25 + 0.32 * i as f32, 0.24, 0.),
                (1.2 + 0.3 * i as f32, 0.12, 0.),
            ],
            10,
            gold(),
        )?;
    }
    Ok(())
}

pub(super) fn first_crag(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    wind_harp(r, v(-5.4, 0., -1.8), v(0.5, 0., 0.866))?;
    let Room { m, rng, .. } = r;
    m.columns(v(-2.6, 0., 7.6), 1.6, 4.6, v(-0.5, 0., 0.9), rng, slate())
}

pub(super) fn second_crag(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    r.ice_fang(v(-5.8, 0., -3.2), 6.8, 1.5, v(-1., 0., -0.4))?;
    r.ice_fang(v(-3.4, 0., -5.9), 4.2, 1.1, v(-0.3, 0., -0.9))?;
    r.m.crystal(v(-3.8, 0., -3.4), 1.2, violet())?;
    r.m.lamps.push((v(-2.4, 2.4, -2.2), violet(), 7., 13.));
    Ok(())
}

/// Broken kerbs along the bridges, more gap than stone.
pub(super) fn bridges(r: &mut Room, w: &Warren, yard: Vec3) -> EngineResult<()> {
    let Room { m, rng, .. } = r;
    for p in w
        .file()
        .pieces
        .iter()
        .filter(|p| ["aerie_to_first_crag", "first_crag_to_second_crag"].contains(&&p.id[..]))
    {
        let PieceKind::Tunnel {
            points, width_m, ..
        } = &p.kind
        else {
            continue;
        };
        let line: Vec<Vec3> = points.iter().map(|p| Vec3::from_array(*p) - yard).collect();
        for s in line[..].windows(2) {
            let long = s[0].distance(s[1]);
            let d = (s[1] - s[0]) / long;
            let side = v(-d.z, 0., d.x).normalize();
            let mut t = 0.6;
            while t < long - 0.6 {
                for k in BOTH {
                    if rng.f32() < 0.55 {
                        continue;
                    }
                    let h = v(
                        rng.range([0.24, 0.42]),
                        rng.range([0.3, 0.75]),
                        rng.range([0.4, 0.8]),
                    );
                    let c = s[0] + d * t + side * (k * (width_m * 0.5 + 0.1)) + Y * (h.y * 0.5);
                    block(
                        &mut m.stone,
                        c,
                        [side, Y, v(d.x, 0., d.z).normalize()],
                        h,
                        0.12,
                        rng,
                        slate(),
                    )?;
                }
                t += rng.range([1.5, 2.6]);
            }
        }
    }
    Ok(())
}

/// Warm, small and guarded: the only soft room in the mountain.
pub(super) fn egg_cave(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    for (a, out, h) in [
        (20f32, 8.4, 2.2),
        (70., 8., 1.5),
        (-40., 8.6, 2.8),
        (-95., 8.2, 1.8),
        (120., 8.3, 2.4),
    ] {
        r.ice_fang(round(a, out), h, 0.8, round(a, -0.3))?;
    }
    for (x, z, h) in [
        (-3., 2.5, 1.9),
        (1.5, -4., 2.4),
        (4., 3.4, 1.6),
        (-1., 5.4, 1.4),
    ] {
        r.icicle(v(x, 7.6, z), h, 0.34)?;
    }
    // Kept warm: the light sits in the nests, and the ice behind stays blue.
    r.m.lamps.push((v(-3.2, 2.9, -1.2), treasure(), 8., 8.));
    r.m.lamps.push((v(4.4, 2.2, -3.4), treasure(), 5., 6.));
    Ok(())
}

/// Where the hot draught from the hoard meets the cold one from the rim: a
/// pillar of ice worn to a waist, and bones that turn in the wind.
pub(super) fn two_drafts(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    spike(
        &mut r.m.enamel,
        &[
            (v(0., -1., 0.), 3.4),
            (v(0.2, 2.6, 0.), 2.1),
            (v(0., 8., 0.3), 1.05),
            (v(-0.2, 15., 0.), 1.7),
            (v(0., 24., 0.), 3.6),
            (v(0., 31., 0.), 5.6),
        ],
        91,
        ice(),
    )?;
    r.m.stops.push((Y * 3., v(1.9, 4., 1.9)));
    for (i, (h, wide)) in [(11.5, 6.4), (15.5, 5.2)].into_iter().enumerate() {
        hoop(&mut r.bones, Y * h, X, Z, wide, 0.3, bone())?;
        for k in 0..12 {
            let d = round(30. * k as f32 + 9. * i as f32, 1.);
            let p = d * wide + Y * h;
            let long = r.rng.range([1.6, 3.6]);
            beam(&mut r.bones, p, p - Y * long, 0.05, bone())?;
            root(
                &mut r.bones,
                [
                    (p - Y * (long - 0.1), 0.06),
                    (p - Y * (long + 0.7), 0.18),
                    (p - Y * (long + 1.6) + d * 0.2, 0.14),
                    (p - Y * (long + 2.3) - d * 0.3, 0.03),
                ],
                0.2,
                bone(),
            )?;
        }
        for k in 0..3 {
            let d = round(120. * k as f32 + 40., wide);
            r.m.chain(
                v(d.x * 0.5, 25., d.z * 0.5),
                d + Y * h,
                0.26,
                rgb(120, 116, 126),
            )?;
        }
    }
    for (a, h) in [(160f32, 6.), (200., 4.4), (20., 5.2), (70., 3.6)] {
        r.ice_fang(round(a, 12.6), h, 1.2, round(a, -0.8))?;
    }
    // Warm from the hoard's side, cold from the rim's.
    r.m.lamps.push((v(-6.4, 4.5, 6.4), treasure(), 14., 18.));
    r.m.lamps.push((v(6., 5., -6.), violet(), 13., 18.));
    Ok(())
}
