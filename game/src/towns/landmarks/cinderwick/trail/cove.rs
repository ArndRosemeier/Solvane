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
            beam(&mut s.oak, foot, at + Vec3::Y * 0.35, 0.28, spar)?;
            s.solid(foot, v(0.28, at.y - foot.y + 0.35, 0.28));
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
            block(&mut s.oak, foot, v(1.13, 0.94, 1.), rgb(173, 125, 94))?;
            for k in [-1., 1.] {
                block(
                    &mut s.oak,
                    foot + Vec3::X * k * 0.48,
                    v(0.095, 0.94, 1.08),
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
    let lid = chest + Vec3::Y * 0.71;
    drum(&mut s.metal, lid, Vec3::X, 0.43, 1.56, copper())?;
    for j in [-1., 1.] {
        let center = lid + Vec3::X * 0.64 * j;
        drum(&mut s.metal, center, Vec3::X, 0.46, 0.105, brass())?;
        block(
            &mut s.metal,
            center - Vec3::Y * 0.71,
            v(0.104, 0.71, 0.902),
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
    skiff(s)
}

fn skiff(s: &mut Site<'_>) -> EngineResult<()> {
    let root = s.ground(-5.4, 0.4) - Vec3::Y * 0.14;
    let plank = rgb(178, 127, 81);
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
                        if j == 3 { rgb(82, 153, 151) } else { plank },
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
