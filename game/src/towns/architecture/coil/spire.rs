//! Two intertwined flights of plated stone open into the horns of the
//! sanctuary. The fire hangs in the gap, visible from the southern road.
use super::*;

pub(super) fn first_flame(b: &mut Batch, at: Vec3, u: Vec3, v: Vec3) -> EngineResult<()> {
    let gold = rgb(239, 157, 49);
    for side in [-1., 1.] {
        let scale = |t: f32| {
            let (s, c) = ((t - 1.) * TAU * 1.35).sin_cos();
            let outward = (u * c + v * s) * side;
            let r = 6.7 - 4.1 * t + 1.8 * (t * TAU).cos();
            let base = at + Y * (t * 25. - 2.);
            let lip = base + outward * r;
            [
                base + outward * (r - 2.6) - Y * 5.,
                lip - Y * 2.7,
                lip - Y * 0.68,
                lip,
                base + outward * (r - 2.3) + Y * 1.9,
                base + outward * (r - 3.),
            ]
        };
        for i in 0..96 {
            let a = scale(i as f32 / 96.);
            let d = scale((i + 1) as f32 / 96.);
            for (j, tint) in [
                rgb(47, 30, 40),
                rgb(145, 52, 30),
                gold,
                rgb(81, 41, 43),
                rgb(46, 27, 38),
                rgb(51, 32, 38),
            ]
            .into_iter()
            .enumerate()
            {
                let mesh = if j == 2 { &mut b.frame } else { &mut b.masonry };
                let k = (j + 1) % 6;
                sheet(mesh, [a[j], d[j], d[k], a[k]], tint)?;
            }
            if i % 4 == 0 {
                let n = (a[3] - at).with_y(0.).normalize();
                let tip = a[3] + n * 1.6 + Y * 2.6;
                let end = scale((i + 4) as f32 / 96.);
                panel(&mut b.frame, [a[3], tip, end[3]], rgb(186, 86, 33))?;
                rib(&mut b.frame, [(a[2], 0.27), (tip, 0.04)], gold)?;
            }
        }
        let p = |x, y| at + u * (x * side) + Y * y;
        let horn = [
            (p(3.2, 18.), 2.75),
            (p(6.7, 22.), 2.36),
            (p(9.5, 26.), 1.81),
            (p(10.3, 31.), 1.31),
            (p(9., 36.), 0.86),
            (p(6.4, 40.), 0.31),
            (p(5.5, 43.), 0.025),
        ];
        rib(&mut b.masonry, horn, rgb(69, 39, 47))?;
        for sign in [-1., 1.] {
            rib(
                &mut b.frame,
                horn.map(|(q, r)| (q + v * sign * r * 0.86, 0.02 + r * 0.17)),
                gold,
            )?;
        }
    }

    let sun = at + Y * 30.;
    let rim = |i: usize, r: f32| {
        let (s, c) = (TAU * i as f32 / 48.).sin_cos();
        sun + (u * c + Y * s) * r
    };
    for i in 0..48 {
        sheet(
            &mut b.frame,
            [rim(i, 5.6), rim(i + 1, 5.6), rim(i + 1, 6.), rim(i, 6.)],
            gold,
        )?;
        sheet(
            &mut b.glow,
            [rim(i, 5.44), rim(i + 1, 5.44), rim(i + 1, 5.6), rim(i, 5.6)],
            rgb(255, 154, 31),
        )?;
        if i % 2 == 0 {
            panel(
                &mut b.frame,
                [rim(i, 6.), rim(i + 1, 7.55), rim(i + 2, 6.)],
                gold,
            )?;
        }
    }
    for i in 0..7 {
        let a = TAU * i as f32 / 7.;
        let d = u * a.cos() + v * a.sin();
        let dye = if i == 0 {
            rgb(255, 192, 60)
        } else {
            rgb(253, 78, 12)
        };
        let length = if i == 0 { 5. } else { 2.7 + a.cos() };
        rib(
            &mut b.glow,
            [
                (sun - Y * 4.6, 0.17),
                (sun - Y * 1.2 + d * 1.45, 1.36),
                (sun + Y * 0.7 + d * 1.65, 0.83),
                (sun + Y * length + d * 0.76, 0.04),
            ],
            dye,
        )?;
    }
    Ok(())
}
