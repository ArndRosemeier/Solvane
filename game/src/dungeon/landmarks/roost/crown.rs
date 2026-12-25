//! The dragons' own rooms: the hoard, the gallery of what they beat, the
//! winter eye, and the crater where Vaelryx lies.
use super::*;
use solvane_base::ease;

/// The heat of a sleeping dragon has run half the gold together.
pub(super) fn hoard(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    let drifts = [
        [-20., 8., 11., 5.6],
        [-19., -9., 12., 6.4],
        [-26., 0., 9., 5.],
        [-8., -16., 9., 4.2],
        [-5., 16.5, 10., 4.6],
        [9., 18., 8., 2.6],
        [5., -18., 7., 2.4],
        [21., -8.5, 5.5, 1.5],
        [22., 8.5, 5., 1.3],
        [6., 1., 7., 0.8],
    ];
    // It lies against the west wall as high as the wind of a wing threw it.
    r.dunes(Vec2::new(30., 23.), &drifts, &|p| {
        let out = Vec2::new(p.x / 29., p.y / 22.).length();
        2.6 * ease::smoothstep(0.72, 1., out) * ease::smoothstep(6., -10., p.x)
    })?;
    // Slag that ran and set: low ridges out of the big drifts.
    for path in [
        [
            v(-13.6, 0.1, -7.),
            v(-9.4, 0.12, -8.2),
            v(-5.6, 0.04, -7.2),
            v(-2.6, -0.12, -8.4),
        ],
        [
            v(-15., 0.1, 9.6),
            v(-11.6, 0.14, 10.4),
            v(-8.4, 0.06, 9.2),
            v(-5., -0.12, 9.4),
        ],
        [
            v(4.6, 0.1, 13.),
            v(5.4, 0.1, 10.6),
            v(8.2, 0.04, 9.4),
            v(10., -0.12, 7.6),
        ],
    ] {
        root(
            &mut r.m.bronze,
            [
                (path[0], 0.62),
                (path[1], 0.5),
                (path[2], 0.34),
                (path[3], 0.12),
            ],
            0.5,
            rgb(232, 170, 78),
        )?;
    }
    for (a, out, h) in [
        (100f32, 0.86, 9.),
        (168., 0.9, 11.),
        (196., 0.88, 8.),
        (-112., 0.86, 10.),
        (-20., 0.88, 6.),
    ] {
        let d = round(a, 1.);
        r.ice_fang(v(d.x * 29. * out, 0., d.z * 22. * out), h, 1.7, -d * 1.2)?;
    }
    for (x, y, z, h) in [
        (-10., 14.4, 3., 3.6),
        (-3., 14.8, -5., 4.4),
        (6., 14.6, 4., 3.),
        (-15., 12.6, -3., 3.2),
        (12., 13.4, -4., 3.4),
    ] {
        r.icicle(v(x, y, z), h, 0.6)?;
    }
    for (x, z, power) in [
        (-15.5, 0., 17.),
        (-6., -9.5, 11.),
        (-2., 9.5, 11.),
        (13., -3., 8.),
    ] {
        r.m.lamps.push((v(x, 4., z), treasure(), power, 17.));
    }
    Ok(())
}

/// The giants who climbed up here once, as Kaelithra left them. The figures
/// are props; this is what they stand on, and the gate at the gallery's end.
pub(super) fn fallen_titans(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    {
        let Room { m, rng, .. } = r;
        for (x, z, wide) in [(10.2, 13.5, 4.2), (11.6, -1., 4.4), (9.8, -15.5, 4.)] {
            for (j, y) in [0.18, 0.62].into_iter().enumerate() {
                let half = v(
                    wide - 0.5 * j as f32,
                    0.24 + 0.1 * (1 - j) as f32,
                    wide - 0.5 * j as f32,
                );
                m.stone_block(v(x, y, z), half, rng, slate())?;
            }
        }
        // What broke off them.
        for (x, z, s) in [
            (-5.6, 20.8, 0.9),
            (-3.8, 11., 0.6),
            (4.6, 6.4, 0.7),
            (5., -8., 0.55),
            (3.2, 22., 0.8),
            (-6.6, -20., 0.7),
        ] {
            let turn = round(x * 57., 1.);
            block(
                &mut m.stone,
                v(x, s * 0.4, z),
                [turn, Y, v(-turn.z, 0., turn.x)],
                v(s, s * 0.7, s * 0.8),
                0.2,
                rng,
                rgb(128, 128, 134),
            )?;
            m.stops.push((v(x, s * 0.4, z), Vec3::splat(s * 0.75)));
        }
    }
    // The Veil-Gate, shut: a ring of ice with violet light in its cracks.
    let gate = v(0., 5.4, -30.);
    for i in 0..22 {
        let a = TAU * i as f32 / 22.;
        let d = X * a.cos() + Y * a.sin();
        let Room { m, rng, .. } = r;
        block(
            &mut m.enamel,
            gate + d * 5.6,
            [d, v(-d.y, d.x, 0.), Z],
            v(0.72, 0.74, 0.8 + 0.12 * (i % 2) as f32),
            0.14,
            rng,
            ice(),
        )?;
        if i % 2 == 0 {
            shard(
                &mut m.light,
                gate + d * 4.7 + Z * 0.3,
                gate + d * (2.9 + 0.5 * (i % 4) as f32) + Z * 0.2,
                0.2,
                violet(),
            )?;
        }
    }
    r.m.stops.push((v(0., 2.6, -30.4), v(6., 3.2, 0.9)));
    r.m.lamps.push((v(0., 5., -26.), violet(), 18., 22.));
    for (x, z) in [(3., 13.5), (4., -1.), (2.6, -15.5)] {
        r.m.lamps.push((v(x, 6.4, z), rgb(172, 190, 255), 10., 15.));
    }
    for (x, z) in [(-9., 24.), (6.8, 25.5), (-10.4, 8.)] {
        r.ice_fang(v(x, 0., z), 9., 1.6, v(-x * 0.1, 0., 0.))?;
        r.m.crystal(v(x * 0.8, 0., z - 2.), 1., violet())?;
    }
    Ok(())
}

/// A lens of old ice in a round of bone: the roost's window on the weather.
pub(super) fn winter_eye(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    let eye = v(1.5, 8.4, -2.);
    for (wide, thick) in [(4.6, 0.62), (3.5, 0.28)] {
        hoop(&mut r.bones, eye, X, Y, wide, thick, bone())?;
    }
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let d = X * a.cos() + Y * a.sin();
        shard(
            &mut r.m.light,
            eye + d * 3.3,
            eye + d * (1.5 + 0.35 * (i % 2) as f32),
            0.27,
            if i % 4 == 0 {
                violet()
            } else {
                rgb(120, 206, 255)
            },
        )?;
    }
    boss(&mut r.m.light, eye, 0.72, rgb(20, 24, 48))?;
    for a in [38f32, 90., 142.] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.);
        r.m.chain(
            eye + d * 4.6 + Y * 7.5,
            eye + d * 4.6,
            0.3,
            rgb(120, 116, 126),
        )?;
    }
    r.m.lamps
        .push((eye + Z * 2.4 - Y * 2., rgb(140, 206, 255), 16., 20.));
    for (a, h) in [
        (-90f32, 6.),
        (-60., 8.),
        (-118., 5.),
        (-30., 5.4),
        (3., 6.6),
        (150., 5.),
    ] {
        r.ice_fang(round(a, 11.4), h, 1.3, round(a, -1.))?;
    }
    r.m.crystal(round(-75., 9.), 1.3, rgb(120, 206, 255))?;
    r.m.crystal(round(-10., 9.2), 1., violet())
}

/// Eight shoulders of basalt round the crater, and the bed of the dragon.
pub(super) fn crown_rim(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    for (a, wide, h) in [
        (78f32, 4.2, 13.),
        (112., 3.4, 9.),
        (152., 4., 12.),
        (190., 4.6, 15.),
        (228., 3.8, 11.),
        (264., 4.4, 14.),
        (300., 3.6, 9.5),
        (340., 4., 12.),
    ] {
        let d = round(a, 1.);
        let Room { m, rng, .. } = r;
        // Each a sheaf of broken slabs that the frost has pushed outward.
        let side = v(-d.z, 0., d.x);
        for (across, back, share, lean) in [
            (0., 0., 1., 0.42),
            (0.8, 1.6, 0.72, 0.5),
            (-0.85, 1., 0.55, 0.34),
            (0.3, -1.7, 0.34, 0.2),
        ] {
            let foot = d * (31. + back) + side * (across * wide);
            let half = v(
                wide * 0.62 * rng.range([0.8, 1.1]),
                h * share * 0.5,
                wide * rng.range([0.26, 0.4]),
            );
            let up = (Y + d * lean + side * rng.range([-0.12, 0.12])).normalize();
            let out = up.cross(side).normalize();
            let shade = forms::dimmed(slate(), rng.range([0.8, 1.05]));
            block(
                &mut m.stone,
                foot + up * (half.y - 1.4),
                [out.cross(up).normalize(), up, out],
                half,
                0.35,
                rng,
                shade,
            )?;
        }
        m.stops
            .push((d * 31.4 + Y * h * 0.3, v(wide * 0.8, h * 0.32, wide * 0.8)));
        let p = d * 26.8;
        r.m.crystal(p, 1.2, violet())?;
        if a as i32 % 4 == 0 {
            r.m.lamps.push((d * 25.4 + Y * 3., violet(), 11., 17.));
        }
    }
    // The bed: gold trodden flat, ringed with ribs, a perch behind it.
    let bed = v(-13., 0., -6.);
    let drifts = [
        [bed.x, bed.z, 10.5, 2.9],
        [bed.x + 4., bed.z + 8.5, 6.5, 2.],
        [bed.x + 3., bed.z - 9., 7., 2.3],
        [bed.x - 8., bed.z + 5., 6., 2.],
    ];
    r.dunes(Vec2::new(28., 24.), &drifts, &|_| 0.)?;
    for a in [120f32, 150., 180., 210., 240., 270.] {
        let d = round(a, 1.);
        r.rib_bone(bed + d * 8.8, 7.6, -d * 3.6, 0.46)?;
    }
    for a in [135f32, 200., 250.] {
        r.ice_fang(bed + round(a, 11.6), 6.5, 1.6, round(a, 1.4))?;
    }
    r.m.lamps.push((bed + v(3., 3.4, 1.), treasure(), 16., 20.));
    Ok(())
}
