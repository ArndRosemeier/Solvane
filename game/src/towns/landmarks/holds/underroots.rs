//! Two ways around the Needle. Pale galleries hang below the exposed
//! roots and the only straight sightline is from the mouth to the stone.
use super::*;

pub(super) fn build(b: &mut Works<'_>) -> EngineResult<()> {
    let slate = rgb(49, 43, 66);
    let lamp = rgb(190, 122, 255);
    let pale = rgb(199, 189, 190);
    b.vault(rgb(56, 53, 64))?;
    let centre = v(0., 0., HEART);
    b.masonry(centre, v(19., 3., 46.), slate)?;
    for s in SIDES {
        b.lights
            .add_box([s * 9.5, 1.44, HEART], [0.2, 0.28, 46.], lamp)?;
        b.masonry(v(40. * s, 20., 109.), v(58., 43., 10.), slate)?;
        for i in 0..5 {
            let z = 19. + 21. * i as f32;
            let p = v(s * 8., b.site.level(z) - b.site.rise, z);
            b.masonry(p + Vec3::Y * 3., v(2.4, 8., 2.4), slate)?;
            taper(
                &mut b.stone,
                p + Vec3::Y * 7.,
                p + Vec3::Y * (13. + i as f32 * 2.),
                1.8,
                0.15,
                pale,
                6,
            )?;
            let hook = p + v(-s, 5., -2.);
            beam(&mut b.metal, p + Vec3::Y * 5., hook, 0.19, pale)?;
            b.lamp(hook - Vec3::Y, lamp)?;
        }
        for i in 0..6 {
            let z = 122. + 21.5 * i as f32;
            let x = (36. + (i % 2) as f32 * 12.) * s;
            root(b, v(x, 43., z), s, 11. + (i % 3) as f32 * 5.)?;
            spire(b, v(56. * s, 0., z), 13. + (i % 4) as f32 * 6.)?;
        }
        for z in [149., 203.] {
            let p = v(37. * s, 0., z);
            spire(b, p, 20.)?;
            // The paired ribs spring from the gallery of each tower.
            // Their crowns meet directly over the cross street.
            for dx in [-1.6, 1.6] {
                let x = dx + p.x;
                let start = v(x, 11., z);
                let shoulder = v(x, 18., z + 0.39 * (HEART - z));
                let crown = v(x, 21., HEART);
                beam(&mut b.carved, start, shoulder, 1.3, pale)?;
                beam(&mut b.carved, shoulder, crown, 1.3, pale)?;
                beam(
                    &mut b.metal,
                    shoulder + Vec3::Y * 0.8,
                    crown + Vec3::Y * 0.8,
                    0.32,
                    slate,
                )?;
            }
        }
        let hook = v(37. * s, 21., HEART);
        beam(
            &mut b.carved,
            hook - Vec3::X * 2.,
            hook + Vec3::X * 2.,
            1.3,
            pale,
        )?;
        beam(&mut b.metal, hook, hook - Vec3::Y * 9., 0.24, slate)?;
        b.lamp(hook - Vec3::Y * 10., lamp)?;
        for x in [9., 24., 39.] {
            spire(b, v(x * s, 0., 232.), 34. - x * 0.52)?;
        }
        for x in [13., 29., 45.] {
            root(b, v(x * s, 44., 107.), s, 24. + x * 0.16)?;
        }
        for z in [132., 220.] {
            b.lamp(v(13. * s, 2.7, z), lamp)?;
            b.masonry(v(13. * s, 1., z), v(1.7, 2., 1.7), slate)?;
        }
    }
    taper(
        &mut b.metal,
        centre + Vec3::Y,
        centre + Vec3::Y * 38.,
        9.,
        4.,
        rgb(31, 25, 48),
        4,
    )?;
    for h in [3., 32.] {
        taper(
            &mut b.lights,
            centre + Vec3::Y * h,
            centre + Vec3::Y * (h + 0.28),
            9.7 - h * 0.14,
            9.7 - h * 0.14,
            lamp,
            4,
        )?;
    }
    threshold(b, slate, pale)?;
    for i in -3..=3 {
        let x = i as f32 * 5.;
        let top = v(x, 40., 117.);
        let bottom = v(x, 23. + x.abs() * 0.32, 117.);
        beam(&mut b.metal, top, bottom, 0.14, pale)?;
        b.lamp(bottom, lamp)?;
    }
    Ok(())
}

fn spire(b: &mut Works<'_>, p: Vec3, h: f32) -> EngineResult<()> {
    let marble = rgb(170, 163, 167);
    b.masonry(p + Vec3::Y * 2., v(7., 5., 7.), rgb(69, 63, 86))?;
    let middle = p + Vec3::Y * (h * 0.59);
    taper(&mut b.carved, p, middle, 4., 2., marble, 8)?;
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let offset = v(a.cos(), 0., a.sin());
        beam(
            &mut b.lights,
            p + offset * 3.4 + Vec3::Y * h * 0.21,
            middle + offset * 2.15,
            0.43,
            rgb(139, 113, 234),
        )?;
    }
    taper(&mut b.carved, middle - Vec3::Y, middle, 2., 4., marble, 8)?;
    taper(
        &mut b.metal,
        middle,
        p + Vec3::Y * h,
        4.,
        0.07,
        rgb(64, 55, 96),
        8,
    )
}

fn root(b: &mut Works<'_>, p: Vec3, s: f32, length: f32) -> EngineResult<()> {
    let shape = |i: f32| {
        p + v(
            -s * i * 1.6 + (i * 1.4).sin() * 2.2,
            -length * i / 6.,
            (i * 0.97).sin() * 3.,
        )
    };
    let r = |i: f32| 0.18 + (6. - i) * 0.89;
    for k in 0..6 {
        let i = k as f32;
        let a = shape(i);
        let d = shape(i + 1.);
        taper(
            &mut b.wood,
            a,
            d,
            r(i) * 1.13,
            r(i + 1.),
            rgb(91, 74, 97),
            8,
        )?;
        let offset = v(-s * 0.68, 0., -0.7);
        beam(
            &mut b.lights,
            a + offset * r(i),
            d + offset * r(i + 1.),
            0.18,
            rgb(163, 110, 239),
        )?;
        if k % 2 == 0 {
            taper(
                &mut b.wood,
                d,
                d + v(3. * s, -6., -3.),
                1.4,
                0.06,
                rgb(103, 84, 108),
                6,
            )?;
        }
    }
    Ok(())
}

// Recessed silver tracery at the vault mouth. Echo the pointed arch on
// the far wall of the gallery and frame the Needle from the descent.
fn threshold(b: &mut Works<'_>, slate: Color, silver: Color) -> EngineResult<()> {
    let violet = rgb(130, 92, 181);
    for s in SIDES {
        for j in 0..3 {
            let z = 103.4 - j as f32 * 0.75;
            let x = 11.6 + j as f32 * 1.13;
            let profile = [
                v(x * s, -0.5, z),
                v(x * s, 14., z),
                v(x * 0.79 * s, 20., z),
                v(x * 0.48 * s, 24., z),
                v(0., 28., z),
            ];
            for pair in profile.windows(2) {
                beam(&mut b.carved, pair[0], pair[1], 1.3, slate)?;
                let near = Vec3::Z * 0.7;
                beam(&mut b.metal, pair[0] - near, pair[1] - near, 0.26, silver)?;
            }
        }
        for i in 0..5 {
            let x = (19. + i as f32 * 8.) * s;
            let h = 29. - i as f32 * 3.;
            b.stone
                .add_box(v(x, h / 2., 103.5), v(5.6, h, 1.8), rgb(38, 33, 49))?;
            for d in SIDES {
                let base = v(x + d * 2.7, 0., 102.44);
                let top = base + Vec3::Y * (h - 5.);
                beam(&mut b.carved, base, top, 0.53, silver)?;
                beam(&mut b.carved, top, v(x, h, 102.44), 0.53, silver)?;
                let cut = v(x + d * 1.27, h * 0.5, 102.42);
                for k in SIDES {
                    beam(
                        &mut b.metal,
                        cut,
                        v(x, h * 0.5 + k * 3., 102.42),
                        0.22,
                        silver,
                    )?;
                }
            }
            let at = v(x, h * 0.5, 102.38);
            taper(
                &mut b.lights,
                at - Vec3::Y * 1.6,
                at + Vec3::Y * 1.6,
                0.28,
                0.06,
                violet,
                5,
            )?;
        }
    }
    Ok(())
}
