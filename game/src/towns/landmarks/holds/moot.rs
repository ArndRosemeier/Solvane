//! An assembly large enough to hold a whole winter caravan. Ribs rise in
//! pairs over the road and converge above the hearth, open to the snow.
use super::*;

pub(super) fn build(b: &mut Works<'_>) -> EngineResult<()> {
    let grey = rgb(102, 95, 89);
    let embers = rgb(255, 123, 29);
    for s in SIDES {
        for z in [19., 55., 91., 120.] {
            let p = v(s * 9., b.site.level(z) - b.site.rise, z);
            b.masonry(p + Vec3::Y, v(4., 4., 5.), grey)?;
            horn(b, p + Vec3::Y * 3., v(-s * 8.9, 17., 3.))?;
            b.lamp(p + v(-s * 1.35, 4., -1.6), embers)?;
        }
        for i in 0..7 {
            let z = 119. + i as f32 * 18.;
            let h = 8. + (i % 3) as f32 * 2.;
            b.masonry(v(62. * s, h * 0.5 - 1., z), v(7., h + 2., 17.8), grey)?;
            for k in 0..4 {
                b.stone.add_box(
                    [62. * s, h * k as f32 / 4., z],
                    [7.8, h * 0.21, 17.4],
                    rgb(131, 121, 111),
                )?;
            }
            if i % 2 == 0 {
                standing_stone(b, v(60. * s, h, z), 10. + i as f32)?;
            }
        }
        for z in [146., 206.] {
            let x = s * 46.;
            b.masonry(v(x, 2., z), v(6., 5., 8.), grey)?;
            standing_stone(b, v(x, 4.5, z), 23.)?;
            beam(
                &mut b.wood,
                v(x, 13., z),
                v(60. * s, 9., z),
                1.2,
                rgb(109, 59, 39),
            )?;
            b.wood
                .add_box([53. * s, 7., z], [8., 9., 0.35], rgb(135, 45, 29))?;
        }
        for i in 0..4 {
            let z = 233.;
            let x = s * (9. + i as f32 * 15.);
            b.masonry(v(x, 5., z), v(14., 12., 7.), grey)?;
            standing_stone(b, v(x, 11., z), 23. - i as f32 * 4.)?;
        }
        b.lamp(v(6. * s, 3., 230.), embers)?;
    }
    let centre = v(0., 0., HEART);
    b.masonry(centre, v(17., 3., 17.), grey)?;
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let d = v(a.sin(), 0., a.cos());
        let p = centre + d * 27.;
        b.masonry(p + Vec3::Y * 1.5, v(5., 4., 5.), grey)?;
        horn(b, p + Vec3::Y * 3., -d * 24. + Vec3::Y * 32.)?;
        if i % 2 == 0 {
            b.lamp(p + Vec3::Y * 4. - d * 2., embers)?;
        }
        let coal = centre + d * 5.;
        taper(
            &mut b.lights,
            coal + Vec3::Y,
            coal - d * 2. + Vec3::Y * (5. + (i % 3) as f32),
            2.,
            0.1,
            embers,
            7,
        )?;
    }
    taper(
        &mut b.metal,
        centre + Vec3::Y,
        centre + Vec3::Y * 3.,
        7.,
        10.,
        rgb(86, 55, 42),
        18,
    )
}

fn horn(b: &mut Works<'_>, base: Vec3, extent: Vec3) -> EngineResult<()> {
    let at = |t: f32| {
        base + v(
            extent.x * t * t,
            extent.y * (2. * t - t * t),
            extent.z * t * t,
        )
    };
    let r = |t: f32| 0.13 + extent.length() * 0.066 * (1. - t);
    for j in 0..9 {
        let a = j as f32 / 9.;
        let t = (j + 1) as f32 / 9.;
        taper(
            &mut b.carved,
            at(a),
            at(t),
            r(a) * 1.06,
            r(t),
            rgb(217, 201, 161),
            10,
        )?;
        if j == 1 || j == 5 {
            taper(
                &mut b.metal,
                at(a),
                at(a + 0.035),
                r(a) * 1.13,
                r(a) * 1.1,
                rgb(162, 92, 41),
                10,
            )?;
        }
    }
    Ok(())
}

fn standing_stone(b: &mut Works<'_>, p: Vec3, h: f32) -> EngineResult<()> {
    taper(
        &mut b.carved,
        p,
        p + v(0., h, 0.),
        4.,
        2.,
        rgb(83, 85, 86),
        5,
    )?;
    let q = p + v(0., h * 0.55, -3.);
    let frost = rgb(162, 217, 228);
    beam(
        &mut b.lights,
        q - Vec3::Y * h * 0.25,
        q + Vec3::Y * h * 0.25,
        0.28,
        frost,
    )?;
    for s in SIDES {
        beam(&mut b.lights, q, q + v(1.6 * s, 2.4, 0.), 0.28, frost)?;
    }
    Ok(())
}
