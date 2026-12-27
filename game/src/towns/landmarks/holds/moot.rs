//! An assembly large enough to hold a whole winter caravan. Ribs rise in
//! pairs over the road and converge above the hearth, open to the snow.
use super::*;
use crate::dungeon::landmarks::hewn::Cut;
use solvane_areas::noise::Rng;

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
            // The courses stand out of the wall by more than a foot: one body for all four.
            b.solid(v(62. * s, h * 0.5 - 1., z), v(7.8, h + 2., 17.4));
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
        b.masonry(v(6. * s, 1., 228.), v(2., 2.4, 2.), grey)?;
        b.lamp(v(6. * s, 3.2, 228.), embers)?;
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
        let next = a + TAU / 12.;
        let q = centre + v(next.sin(), 0., next.cos()) * 27.;
        valance(b, p, q, i)?;
    }
    hearth(b, centre)
}

// A scalloped hide between the tusks. A continuous lower hem frames the
// fire without cutting the views through the ring at traveller height.
fn valance(b: &mut Works<'_>, p: Vec3, q: Vec3, index: usize) -> EngineResult<()> {
    let edge = |t: f32, drop: f32| {
        let over = p.lerp(q, t);
        let inward = (v(0., 0., HEART) - over).normalize();
        over + inward * (1.42 - drop * 0.21) + Vec3::Y * (15. - (t * TAU * 0.5).sin() * 1.65 - drop)
    };
    let hide = if index % 3 == 0 {
        rgb(110, 40, 31)
    } else {
        rgb(157, 58, 27)
    };
    let hem = rgb(219, 157, 84);
    let face = (q - p).cross(Vec3::Y);
    for i in 0..6 {
        let t = i as f32 / 6.;
        let u = (i + 1) as f32 / 6.;
        let low = |f: f32| edge(f, 2.3 + 1.6 * (1. - (2. * f - 1.).abs()));
        let cloth = [edge(t, 0.), edge(u, 0.), low(u), low(t)];
        let n = (cloth[1] - cloth[0]).cross(cloth[3] - cloth[0]).normalize();
        for side in SIDES {
            quad(&mut b.wood, &Mat4::IDENTITY, cloth, n * side, hide)?;
        }
        beam(&mut b.wood, cloth[0], cloth[1], 0.2, rgb(62, 43, 32))?;
        beam(&mut b.metal, cloth[2], cloth[3], 0.16, hem)?;
    }
    for side in SIDES {
        let centre = edge(0.5, 1.25) + face.normalize() * side * 0.12;
        let spine = Vec3::Y * 1.55;
        let wing = (q - p).normalize() * 0.92;
        beam(
            &mut b.metal,
            centre - spine,
            centre + spine * 0.57,
            0.16,
            hem,
        )?;
        for s in SIDES {
            beam(
                &mut b.metal,
                centre - spine * 0.55,
                centre + s * wing,
                0.15,
                hem,
            )?;
        }
    }
    Ok(())
}

fn hearth(b: &mut Works<'_>, centre: Vec3) -> EngineResult<()> {
    let y = Vec3::Y;
    let iron = rgb(72, 49, 42);
    let brass = rgb(166, 93, 42);
    let coal = centre + y * 3.;
    taper(&mut b.metal, centre + y, coal, 6., 9., iron, 20)?;
    taper(
        &mut b.metal,
        coal - y * 0.27,
        coal + y * 0.06,
        9.2,
        9.35,
        brass,
        20,
    )?;
    taper(
        &mut b.lights,
        coal,
        coal + y * 0.12,
        8.36,
        8.1,
        rgb(196, 55, 14),
        20,
    )?;
    let radial = |i: usize, n: usize| {
        let a = i as f32 * TAU / n as f32;
        v(a.sin(), 0., a.cos())
    };
    for i in 0..18 {
        let d = radial(i, 18);
        let foot = coal + d * 7.;
        let end = coal + radial(i + 2, 18) * 1.46 + y * (1.9 + (i % 3) as f32 * 0.53);
        taper(&mut b.wood, foot, end, 0.87, 0.53, rgb(58, 36, 29), 6)?;
    }
    for i in 0..5 {
        let p = coal + radial(i, 5) * 3.76 + y * 1.35;
        b.illuminate(p, rgb(255, 131, 49), 16., 16.);
        let at = b.at.to_matrix().transform_point3(p);
        b.art.emitter(
            ParticleEmitter::flames(at, 4.1)
                .with_rate(48.)
                .with_seed(850 + i as u32),
        );
    }
    Ok(())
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

/// A stone split from the crag and set upright: flat faces, broken edges, a
/// slanting break for a top. The frost rune sits on the face to the south.
fn standing_stone(b: &mut Works<'_>, p: Vec3, h: f32) -> EngineResult<()> {
    let (foot, top) = (v(3.6, 0., 3.3), v(2.1, h, 1.9));
    #[cfg(test)]
    crate::flicker::note(&[p - foot, p + v(foot.x, h, foot.z)], 0.05);
    let at = |x: f32, up: bool, z: f32| {
        if up {
            v(top.x * x, h, top.z * z)
        } else {
            v(foot.x * x, 0., foot.z * z)
        }
    };
    let upright = |x: [f32; 2], z: [f32; 2]| {
        vec![
            at(x[0], false, z[0]),
            at(x[0], true, z[0]),
            at(x[1], true, z[1]),
            at(x[1], false, z[1]),
        ]
    };
    let mut stone = Cut::of(vec![
        upright([-1., 1.], [-1., -1.]),
        upright([1., -1.], [1., 1.]),
        upright([1., 1.], [-1., 1.]),
        upright([-1., -1.], [1., -1.]),
        vec![
            at(-1., true, -1.),
            at(-1., true, 1.),
            at(1., true, 1.),
            at(1., true, -1.),
        ],
        vec![
            at(-1., false, -1.),
            at(1., false, -1.),
            at(1., false, 1.),
            at(-1., false, 1.),
        ],
    ]);
    let mut rng = Rng::new((p.x * 8.) as i64 as u64 ^ ((p.z * 8.) as i64 as u64) << 20);
    stone.knock(
        v(rng.range([-0.7, 0.7]), 1., rng.range([-0.2, 0.7])),
        rng.range([0.05, 0.11]),
    );
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        // Two breaks along each edge, one of them only high up or low down.
        for lean in [rng.range([0.02, 0.1]), rng.range([-0.3, 0.45])] {
            let n = v(x * rng.range([0.6, 1.4]), lean, z * rng.range([0.4, 1.1]));
            stone.knock(n, rng.range([0.05, 0.11]));
        }
    }
    let shades: Vec<f32> = (0..32).map(|_| rng.f32()).collect();
    let (dark, bright) = (rgb(74, 76, 79), rgb(112, 113, 112));
    stone.lay(&mut b.rock, p, [Vec3::X, Vec3::Y, Vec3::Z], |i| {
        dark.lerp(bright, shades[i % 32])
    })?;

    let on_face = |x: f32, y: f32| p + v(x, y, -foot.z + (foot.z - top.z) * y / h);
    let mid = h * 0.52;
    let frost = rgb(162, 217, 228);
    beam(
        &mut b.lights,
        on_face(0., mid - h * 0.24),
        on_face(0., mid + h * 0.24),
        0.22,
        frost,
    )?;
    for s in SIDES {
        beam(
            &mut b.lights,
            on_face(0., mid),
            on_face(1.05 * s, mid + 2.4),
            0.22,
            frost,
        )?;
    }
    Ok(())
}
