//! A sail over the pay chest. The skiff was beached and tied off to the
//! outermost fork of the shelter, leaving the east approach open.
use super::*;

pub(super) fn build(s: &mut Site<'_>) -> EngineResult<()> {
    let edge = s.ground(0., -3.1);
    let spar = rgb(217, 175, 123);
    let line = rgb(199, 148, 86);
    let peg = |x: f32, z: f32| edge + v(x, if z == 0. { 3.85 + 0.09 * x } else { 2.68 }, z);
    for sign in [-1., 1.] {
        for z in [0., -3.65] {
            let at = peg(3.2 * sign, z);
            let foot = s.ground(at.x, at.z) - Vec3::Y * 0.25;
            beam(&mut s.oak, foot, at + Vec3::Y * 0.35, 0.343, spar)?;
            s.solid(foot, v(0.343, at.y - foot.y + 0.35, 0.343));
            for i in -2..=2 {
                drum(
                    &mut s.metal,
                    at + Vec3::Y * (0.05 * i as f32),
                    Vec3::Y,
                    0.224,
                    0.053,
                    line,
                )?;
            }
        }
        let a = peg(3.2 * sign, 0.);
        let b = peg(3.2 * sign, -3.65);
        beam(&mut s.oak, a, b, 0.24, spar)?;
        beam(&mut s.oak, a - Vec3::Y * 1.35, a.lerp(b, 0.36), 0.17, spar)?;
        s.lamp(a - Vec3::X * sign * 0.35, 0.82)?;
    }
    for z in [0., -3.65] {
        beam(&mut s.oak, peg(-3.7, z), peg(3.7, z), 0.29, spar)?;
    }

    // The slack sail is folded down over the front spar, patched in two
    // colours. Stitch the ragged free edge to the same samples as the fabric.
    let mut sail = Mesh::new();
    let point = |i: usize, j: usize| {
        let u = i as f32 / 24.;
        let x = 6.4 * u - 3.2;
        let t = j as f32 / 8.;
        let fold = (19. * u).sin() * 0.06 + (63. * u).sin() * 0.024;
        if j <= 8 {
            peg(x, -3.65).lerp(peg(x, 0.), t)
                + Vec3::Y * (0.165 + fold - 0.44 * (TAU * t * 0.5).sin())
        } else {
            peg(x, 0.)
                + v(
                    0.,
                    -0.16 - 0.79 * (1. - (u * 2. - 1.).abs()) + fold,
                    0.31 + fold,
                )
        }
    };
    for i in 0..24 {
        for j in 0..9 {
            let p = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Y);
            let dye = match i {
                1 | 22 => rgb(139, 57, 23),
                2 | 21 => rgb(251, 199, 97),
                _ if (i / 3 + j / 7) % 2 == 0 => rgb(237, 130, 28),
                _ => rgb(252, 158, 45),
            };
            for normal in [n, -n] {
                quad(&mut sail, &Mat4::IDENTITY, p, normal, dye)?;
            }
        }
        let hem = point(i, 9);
        beam(&mut s.metal, hem, point(i + 1, 9), 0.036, line)?;
        if i % 3 != 1 {
            beam(
                &mut s.metal,
                hem,
                hem - Vec3::Y * (0.07 + 0.042 * ((i * 7) % 6) as f32),
                0.025,
                line,
            )?;
        }
    }
    sail.set_surface_material(SurfaceMaterial::DEFAULT.with_variation(55., 6.));
    texture_layer(FacadeLayer::Stucco).apply_scaled(&mut sail, 0.64)?;
    sail.set_growth(Growth {
        moss: 0.03,
        lichen: 0.013,
        stains: 0.66,
    })?;
    s.art.add(sail, s.at);

    for (x, z, count) in [
        (-1.75, -4.55, 2),
        (0., -5.8, 2),
        (1.3, -5.7, 1),
        (3.98, -3.93, 1),
    ] {
        let p = s.ground(x, z) - Vec3::Y * 0.05;
        for i in 0..count {
            let foot = p + Vec3::Y * (0.94 * i as f32);
            block(&mut s.oak, foot, v(1.13, 0.94, 1.), rgb(211, 170, 127))?;
            for k in [-1., 1.] {
                block(
                    &mut s.oak,
                    foot + v(k * 0.48, -0.012, 0.),
                    v(0.095, 0.964, 1.08),
                    spar,
                )?;
                for y in [0.09, 0.83] {
                    let end = foot + v(k * 0.53, y, k * 0.52);
                    beam(&mut s.oak, end, end - Vec3::X * k * 1.06, 0.077, spar)?;
                }
                let front = foot + v(-0.45, 0.47 - 0.34 * k, k * 0.51);
                beam(&mut s.oak, front, front + v(0.9, 0.68 * k, 0.), 0.106, spar)?;
            }
        }
        s.solid(p, v(1.13, 0.94 * count as f32, 1.04));
    }

    let chest = s.ground(1.57, -3.23);
    block(&mut s.metal, chest, v(1.56, 0.71, 0.85), patina())?;
    // Traces of the original plating where the wood kept it dry.
    for i in 0..44 {
        let a = i as f32;
        let x = 0.653 * (a * 2.39).sin();
        let y = 0.31 + 0.24 * (a * 1.94).cos();
        let stain = if i % 3 == 0 {
            copper()
        } else {
            rgb(61, 101, 87)
        };
        let w = 0.014 + 0.027 * (a * 1.4).sin().abs();
        drum(
            &mut s.metal,
            chest + v(x, y, 0.427),
            Vec3::Z,
            w,
            0.008,
            stain,
        )?;
    }
    let lid = chest + Vec3::Y * 0.71;
    drum(&mut s.metal, lid, Vec3::X, 0.43, 1.53, copper())?;
    block(
        &mut s.metal,
        lid - Vec3::Y * 0.054,
        v(1.59, 0.09, 0.92),
        iron(),
    )?;
    for k in -2..=2 {
        let cap = lid + Vec3::X * k as f32 * 0.25;
        drum(&mut s.metal, cap, Vec3::X, 0.441, 0.035, iron())?;
        for i in 0..4 {
            let a = TAU * (i as f32 + 0.23) / 8.;
            let n = v(0., a.sin(), a.cos());
            drum(&mut s.metal, cap + n * 0.442, n, 0.029, 0.025, brass())?;
        }
    }
    for j in [-1., 1.] {
        let center = lid + Vec3::X * 0.64 * j;
        drum(&mut s.metal, center, Vec3::X, 0.46, 0.105, brass())?;
        block(
            &mut s.metal,
            center - Vec3::Y * 0.71,
            v(0.12, 0.71, 0.902),
            brass(),
        )?;
        for i in 0..4 {
            drum(
                &mut s.metal,
                center + v(0., -0.59 + 0.18 * i as f32, 0.45),
                Vec3::Z,
                0.034,
                0.05,
                iron(),
            )?;
        }
    }
    block(
        &mut s.metal,
        chest + v(0., 0.46, 0.438),
        v(0.19, 0.31, 0.06),
        brass(),
    )?;
    s.solid(chest, v(1.56, 1.08, 0.89));
    cargo(s, edge)?;
    skiff(s)?;
    strand::edge(
        s,
        &[
            // Break the inland slope into two unequal crags. Keep a window to
            // the water above the skiff and a clear gap between the stacks.
            (4.72, -7.51, 2.52, 4.92),
            (1.6, -8.32, 2.05, 3.54),
            (-1.84, -9.41, 2.82, 3.86),
            (-4.65, -7.66, 1.87, 2.68),
            (-6.82, -5.43, 1.43, 1.63),
            (6.09, -4.55, 1.55, 2.21),
            (4.36, -2.61, 0.87, 0.84),
            (3.31, -2.51, 0.38, 0.45),
            (7.94, -4.23, 1.25, 1.05),
            (-8.1, -3.15, 1.26, 0.79),
            (-8.56, -1.47, 0.75, 0.51),
            (-6.89, 3.2, 0.93, 0.84),
            (-4.74, 4.41, 1.37, 0.98),
            (-3.17, 3.26, 0.91, 0.62),
            (-3.61, 1.75, 0.48, 0.29),
            (-2.51, -2.84, 0.58, 0.33),
            (4.53, 4.33, 1.2, 0.9),
            (-14.6, -6.76, 1.86, 1.24),
            (-16.43, -8.73, 2.69, 2.23),
        ],
    )
}

fn skiff(s: &mut Site<'_>) -> EngineResult<()> {
    let root = s.ground(-5.4, 0.4) - Vec3::Y * 0.14;
    let plank = rgb(227, 180, 113);
    let cap = rgb(230, 194, 139);
    let hull = |i: usize, j: usize, d: f32| {
        let t = i as f32 / 7. - 1.;
        let f = j as f32 * 0.25;
        root + v(
            d * (0.45 + f * 0.55) * (1. - 0.968 * t * t),
            0.87 * f + t * t * t * t * (0.44 + 0.18 * t),
            t * (2.95 + 0.25 * f),
        )
    };
    for d in [-1., 1.] {
        for i in 0..14 {
            for j in 0..4 {
                let p = [
                    hull(i, j, d),
                    hull(i + 1, j, d),
                    hull(i + 1, j + 1, d),
                    hull(i, j + 1, d),
                ];
                let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::X);
                for normal in [n, -n] {
                    quad(
                        &mut s.oak,
                        &Mat4::IDENTITY,
                        p,
                        normal,
                        if j == 3 { rgb(163, 205, 196) } else { plank },
                    )?;
                }
                beam(&mut s.oak, p[0], p[1], 0.033, plank)?;
            }
            beam(&mut s.oak, hull(i, 4, d), hull(i + 1, 4, d), 0.108, cap)?;
        }
    }
    for i in 0..14 {
        quad(
            &mut s.oak,
            &Mat4::IDENTITY,
            [
                hull(i, 0, -1.),
                hull(i, 0, 1.),
                hull(i + 1, 0, 1.),
                hull(i + 1, 0, -1.),
            ],
            Vec3::Y,
            plank,
        )?;
    }
    for i in [0, 14] {
        let a = hull(i, 0, 0.);
        let b = hull(i, 4, 0.) + Vec3::Y * 0.39;
        beam(&mut s.oak, a, b, 0.18, cap)?;
    }
    for i in [3, 7, 11] {
        let p = hull(i, 3, 0.);
        s.oak.add_box(
            p,
            v(1.76 * (1. - (i as f32 / 7. - 1.).powi(2)), 0.12, 0.39),
            cap,
        )?;
        s.solid(
            v(root.x, root.y, p.z),
            v(if i == 7 { 1.86 } else { 1.13 }, 0.95, 2.),
        );
    }
    let post = s.ground(-3.2, -3.1) + Vec3::Y * 0.54;
    beam(&mut s.metal, hull(0, 4, 0.), post, 0.048, rgb(202, 145, 86))?;
    beam(&mut s.oak, hull(4, 4, -1.), hull(13, 4, 1.), 0.079, cap)
}

fn cargo(s: &mut Site<'_>, edge: Vec3) -> EngineResult<()> {
    let line = rgb(203, 159, 96);
    let mut fibers = Mesh::new();

    for x in [-3.2, 3.2] {
        let p = s.ground(x, -3.1);
        for h in [0.46, 2.69] {
            let at = p + Vec3::Y * h;
            drum(&mut s.metal, at, Vec3::Y, 0.237, 0.17, patina())?;
            for k in 0..7 {
                let a = TAU * k as f32 / 7.;
                let n = v(a.cos(), 0., a.sin());
                drum(&mut s.metal, at + n * 0.234, n, 0.041, 0.063, brass())?;
            }
        }
    }
    let peg = edge + v(-3.2, 3.562, 0.);
    let prow = s.ground(-5.4, 0.4) + v(0., 1.24, -3.2);
    beam(&mut fibers, peg, prow, 0.043, line)?;
    // A wet net is drying down one side of the stall. The strands share
    // all their knots and sag together beneath the sloping roof timber.
    let net = |i: usize, j: usize| {
        let u = i as f32 / 10.;
        let t = j as f32 / 8.;
        let sag = (u * TAU * 0.5).sin();
        edge + v(
            -3.2 - 0.41 * t * sag,
            3.56 - 0.88 * u - 1.29 * t - 0.59 * sag,
            -3.65 * u,
        )
    };
    for i in 0..10 {
        for j in 0..8 {
            let size = if j == 0 { 0.037 } else { 0.018 };
            for d in 0..2 {
                beam(
                    &mut fibers,
                    net(i, j + d),
                    net(i + 1, j + 1 - d),
                    size,
                    line,
                )?;
            }
        }
    }

    for (x, z, r) in [
        (-2.77, -4.88, 0.49),
        (-2.63, -3.82, 0.42),
        (2.35, -5.56, 0.48),
        (4.65, -4.66, 0.46),
    ] {
        let p = s.ground(x, z) - Vec3::Y * 0.067;
        let h = r * 2.71;
        let barrel = |i: usize, t: f32| {
            let a = i as f32 * TAU / 16.;
            let w = r * (0.84 + 0.16 * (TAU * t * 0.5).sin());
            p + v(w * a.cos(), h * t, w * a.sin())
        };
        for i in 0..16 {
            let a = TAU * (i as f32 + 0.5) / 16.;
            for j in 0..4 {
                let (t, u) = (j as f32 * 0.25, (j + 1) as f32 * 0.25);
                let tint = if i % 3 == 0 {
                    rgb(185, 142, 85)
                } else {
                    rgb(240, 207, 146)
                };
                quad(
                    &mut s.oak,
                    &Mat4::IDENTITY,
                    [
                        barrel(i, t),
                        barrel(i + 1, t),
                        barrel(i + 1, u),
                        barrel(i, u),
                    ],
                    v(a.cos(), 0., a.sin()),
                    tint,
                )?;
            }
        }
        for t in [0.07, 0.26, 0.73, 0.965] {
            drum(
                &mut s.metal,
                p + Vec3::Y * (h * t),
                Vec3::Y,
                r * (0.89 + 0.16 * (TAU * t * 0.5).sin()),
                0.054,
                iron(),
            )?;
        }
        drum(
            &mut s.oak,
            p + Vec3::Y * h,
            Vec3::Y,
            r * 0.84,
            0.035,
            rgb(226, 181, 137),
        )?;
        s.solid(p, v(r * 1.72, h, r * 1.72));
    }
    let sack = s.ground(0.17, -3.12) - Vec3::Y * 0.055;
    bale(&mut fibers, sack, 0.87, true)?;
    s.solid(sack, v(0.73, 0.8, 0.71));
    let ball = s.ground(-1.04, -3.02);
    bale(&mut fibers, ball, 0.84, false)?;
    s.solid(ball, v(0.73, 0.74, 0.71));
    // A coil off the last load. The first turn sits on the beach.
    let p = |i: usize| {
        let a = i as f32 * TAU / 17.;
        let r = 0.317 + 0.017 * (a * 2.7).sin();
        v(
            r * a.cos() + 1.5,
            0.009 + i as f32 * 0.0032,
            r * a.sin() - 2.35,
        )
    };
    let foot = Vec3::Y * s.ground(1.5, -2.35).y;
    for j in 0..90 {
        beam(&mut fibers, p(j) + foot, p(j + 1) + foot, 0.058, line)?;
    }
    beam(
        &mut fibers,
        p(90) + foot,
        s.ground(1.55, -3.04) + Vec3::Y * 0.23,
        0.054,
        line,
    )?;
    texture_layer(FacadeLayer::Stucco).apply_scaled(&mut fibers, 0.39)?;
    s.art.add(fibers, s.at);
    Ok(())
}

fn bale(m: &mut Mesh, base: Vec3, size: f32, sack: bool) -> EngineResult<()> {
    let section = if sack {
        [0.32, 0.48, 0.49, 0.43, 0.17, 0.12, 0.24]
    } else {
        [0.24, 0.42, 0.49, 0.51, 0.46, 0.37, 0.09]
    };
    let point = |i: usize, j: usize| {
        let a = i as f32 * TAU / 16.;
        let r = section[j] + (a * 7.).sin() * 0.039;
        let t = j as f32 / 6.;
        base + v(
            r * a.cos() + 0.1 * t,
            t + 0.033 * (3. * a).cos(),
            r * a.sin(),
        ) * size
    };
    for i in 0..16 {
        let a = (i as f32 + 0.5) * TAU / 16.;
        for j in 0..6 {
            let p = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            let n = v(a.cos(), j as f32 * 0.25 - 0.53, a.sin()).normalize();
            quad(
                m,
                &Mat4::IDENTITY,
                p,
                n,
                if sack {
                    rgb(203, 151, 87)
                } else {
                    rgb(128, 74, 38)
                },
            )?;
            if !sack {
                for k in 0..2 {
                    beam(
                        m,
                        p[k] + n * 0.026,
                        p[k + 2] + n * 0.026,
                        0.032,
                        rgb(223, 180, 111),
                    )?;
                }
            } else if j == 5 || j == 4 {
                beam(
                    m,
                    p[0] + n * 0.022,
                    p[1] + n * 0.022,
                    0.051,
                    rgb(121, 87, 46),
                )?;
            }
        }
    }
    drum(
        m,
        base + v(0.1, 0.95, 0.) * size,
        Vec3::Y,
        0.139 * size,
        0.033,
        rgb(101, 64, 41),
    )
}
