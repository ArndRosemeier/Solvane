//! The paired founders stand under the uncut seam. The three cross
//! galleries meet between the piers, with the hot work at the far end.
use super::*;

pub(super) fn build(b: &mut Works<'_>) -> EngineResult<()> {
    b.vault(rgb(73, 72, 78))?;
    let basalt = rgb(90, 91, 101);
    let gold = rgb(203, 149, 72);
    for s in SIDES {
        b.masonry(v(39. * s, 18., 108.), v(56., 42., 12.), basalt)?;
        for i in 0..5 {
            let x = (14. + i as f32 * 11.) * s;
            let h = 40. - i as f32 * 4.;
            b.masonry(
                v(x, h / 2. - 2., 101.),
                v(8., h + 4., 9.),
                rgb(115, 114, 119),
            )?;
            for y in [4., h - 6., h - 3.] {
                b.metal.add_box([x, y, 101.], [8.6, 0.64, 9.7], gold)?;
            }
            if i > 0 {
                b.wood
                    .add_box([x, h * 0.49, 96.2], [4., h * 0.67, 0.32], rgb(28, 55, 104))?;
                let p = v(x, h * 0.55, 95.96);
                rune(&mut b.metal, p, 2., gold)?;
            }
        }
        founder(b, s * 15.)?;
        for z in [151., 200.] {
            for x in [18. * s, 51. * s] {
                pier(b, x, z)?;
            }
            let p = v(s * 18., 24., z);
            beam(&mut b.stone, p, v(s * 6., 36., z), 5., basalt)?;
            beam(
                &mut b.metal,
                p - Vec3::Z * 2.6,
                v(s * 6., 36., z - 2.6),
                0.45,
                gold,
            )?;
            b.stone.add_box([s * 7., 39., z], [15., 10., 6.], basalt)?;
        }
        for i in 0..8 {
            let z = 120. + 15. * i as f32;
            let h = 16. + (i % 3) as f32 * 8.;
            b.masonry(v(s * 59., h * 0.5, z), v(7., h, 11.), basalt)?;
            for k in 0..3 {
                b.lights.add_box(
                    [s * 55.45, h - 4., z + k as f32 * 2.5 - 2.5],
                    [0.2, 4., 0.74],
                    rgb(255, 154, 58),
                )?;
            }
        }
        for z in [30., 65., 94., 123., 171., 219.] {
            let p = v(s * 8., b.site.level(z) - b.site.rise, z);
            b.masonry(p + Vec3::Y, v(2., 3., 2.), basalt)?;
            b.lamp(p + Vec3::Y * 3.4, rgb(255, 154, 50))?;
        }
    }
    for i in -5..=5 {
        let x = i as f32 * 8.;
        let h = 38. - x.abs() * 0.5;
        b.masonry(v(x, h * 0.5, 235.), v(7.6, h, 8.), basalt)?;
        b.metal.add_box([x, h - 2., 235.], [7.9, 1., 9.], gold)?;
        let glow = rgb(245, 124, 32);
        b.stone.add_box(
            v(x, h * 0.46, 230.9),
            v(3.9, h * 0.78, 0.42),
            rgb(43, 37, 41),
        )?;
        for dx in [-0.74, 0., 0.74] {
            b.lights
                .add_box(v(x + dx, h * 0.46, 230.6), v(0.39, h * 0.68, 0.25), glow)?;
        }
        for k in 1..6 {
            b.metal.add_box(
                v(x, h * (0.1 + k as f32 * 0.12), 230.42),
                v(3.36, 0.42, 0.31),
                basalt,
            )?;
        }
        if i % 3 == 0 {
            b.illuminate(v(x, 4., 229.6), glow, 10., 15.);
        }
    }
    b.stone.add_box([0., 36., 106.], [30., 12., 16.], basalt)?;
    rune(&mut b.metal, v(0., 36., 97.8), 5., gold)
}

fn rune(m: &mut Mesh, p: Vec3, r: f32, c: Color) -> EngineResult<()> {
    for s in SIDES {
        for t in SIDES {
            beam(
                m,
                p + v(s * r * 0.68, 0., 0.),
                p + v(0., t * r, 0.),
                r * 0.13,
                c,
            )?;
        }
    }
    beam(
        m,
        p - Vec3::Y * r * 1.35,
        p + Vec3::Y * r * 1.35,
        r * 0.12,
        c,
    )
}

fn pier(b: &mut Works<'_>, x: f32, z: f32) -> EngineResult<()> {
    b.masonry(v(x, 21., z), v(7., 44., 8.), rgb(110, 110, 117))?;
    for y in [2., 27., 35.] {
        b.stone.add_box([x, y, z], [9., 3., 10.], rgb(80, 82, 94))?;
        b.metal
            .add_box([x, y + 1.5, z], [9.2, 0.4, 10.2], rgb(198, 151, 82))?;
    }
    let gold = rgb(193, 145, 71);
    for s in SIDES {
        let p = v(x, 0., z + 4.17 * s);
        b.wood
            .add_box(p + Vec3::Y * 16.5, v(5.1, 18., 0.27), rgb(26, 52, 98))?;
        let front = p + Vec3::Z * s * 0.21;
        rune(&mut b.metal, front + Vec3::Y * 15., 2.92, gold)?;
        for d in SIDES {
            let hem = front + Vec3::X * d * 2.35;
            beam(
                &mut b.metal,
                hem + Vec3::Y * 7.6,
                hem + Vec3::Y * 25.5,
                0.14,
                gold,
            )?;
            for h in [8., 8.65, 20.] {
                beam(
                    &mut b.metal,
                    hem + Vec3::Y * h,
                    front + Vec3::Y * (h + 1.6),
                    0.17,
                    gold,
                )?;
            }
        }
        b.metal
            .add_box(front + Vec3::Y * 25.5, v(6., 0.44, 0.48), gold)?;
    }
    Ok(())
}

fn founder(b: &mut Works<'_>, x: f32) -> EngineResult<()> {
    let c = rgb(148, 145, 137);
    let gold = rgb(190, 144, 72);
    let p = |dx, y, d: f32| v(x + dx, y, 92. + d);
    b.masonry(p(0., 0., 0.), v(11., 9., 10.), rgb(76, 80, 89))?;
    b.metal.add_box(p(0., 4.5, 0.), [11.4, 0.6, 10.4], gold)?;
    taper(&mut b.carved, p(0., 4., 0.), p(0., 21., 0.), 5., 3.7, c, 8)?;
    for s in SIDES {
        let a = p(4.3 * s, 19., 0.);
        let elbow = p(s * 4.3, 14.7, -2.);
        beam(&mut b.carved, a, elbow, 3.8, c)?;
        beam(&mut b.carved, elbow, p(s, 14., -5.), 2.9, c)?;
        b.metal.add_box(p(4.3 * s, 19., 0.), [4.4, 2., 7.], gold)?;
        b.carved.add_box(p(1.7 * s, 5.6, -4.), [2.9, 2.4, 4.], c)?;
    }
    b.carved.add_box(p(0., 22., -0.8), [5.5, 5.8, 5.3], c)?;
    taper(
        &mut b.metal,
        p(0., 23., -1.),
        p(0., 27., -1.),
        4.2,
        1.35,
        gold,
        8,
    )?;
    b.carved.add_box(p(0., 22., -3.7), [1., 2., 1.4], c)?;
    for j in -2..=2 {
        let dx = j as f32;
        taper(
            &mut b.carved,
            p(dx, 21., -3.7),
            p(dx * 0.64, 15. + dx.abs(), -4.6),
            0.97,
            0.28,
            c,
            6,
        )?;
    }
    b.metal.add_box(p(0., 11., -5.3), [1., 11., 1.], gold)?;
    b.carved
        .add_box(p(0., 7., -5.3), [8., 4., 3.5], rgb(85, 87, 90))?;
    rune(&mut b.metal, p(0., 7., -7.15), 1.6, gold)
}
