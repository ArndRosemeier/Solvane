//! The Good Aunt. Follow the road past the boiler to the striped sail
//! stretched between two lashed masts. The hatch looks out over the sand.

use super::*;
use crate::{land::quad, towns::architecture::sheet};

#[derive(Default)]
struct Galley {
    oak: Mesh,
    hardware: Mesh,
    cloth: Mesh,
}

fn tar() -> Color {
    rgb(136, 117, 106)
}

fn rope() -> Color {
    rgb(192, 146, 86)
}

/// Stations along the gunwale (-1 to 1) and height from the buried keel.
/// The middle stays level under the sill. Beyond the posts the planks
/// sweep up together and meet inside the two stem timbers.
fn hull(u: f32, t: f32, side: f32) -> Vec3 {
    let end = ((u.abs() - 0.71) / 0.29).max(0.);
    let flare = t * (2. - t);
    Vec3::new(
        u * (1.51 + 0.48 * flare),
        -0.5 + 1.43 * t + 0.53 * end * end * t,
        side * (0.54 + 0.345 * flare) * (1. - 0.07 * u * u - 0.9 * u.powi(12)),
    )
}

fn plank(m: &mut Mesh, p: [Vec3; 4], tint: Color) -> EngineResult<()> {
    let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize();
    quad(m, &Mat4::IDENTITY, p, n, tint)
}

impl Galley {
    fn planking(&mut self) -> EngineResult<()> {
        // Narrow dark caulking between the courses. The pale boot stripe
        // follows the rising ends all the way around to the shore side.
        let courses: [(f32, Color); 8] = [
            (0., tar()),
            (0.31, rgb(142, 128, 111)),
            (0.43, rgb(75, 157, 167)),
            (0.55, rgb(93, 181, 190)),
            (0.66, rgb(255, 247, 215)),
            (0.81, rgb(108, 189, 191)),
            (0.94, tar()),
            (1., tar()),
        ];
        for i in -12_i32..12 {
            let a = i as f32 / 12.;
            let b = (i + 1) as f32 / 12.;
            for side in [-1., 1.] {
                let (u, v) = if side > 0. { (a, b) } else { (b, a) };
                let p = |x, t| hull(x, t, side);
                for course in courses.windows(2) {
                    let (lo, tint) = course[0];
                    let hi = course[1].0;
                    let scuff = (i as f32 * 2.19 + hi * 23.).sin().max(0.);
                    let tint = tint.lerp(rgb(212, 163, 115), 0.13 * scuff);
                    for (bottom, top, dye) in [(lo, hi - 0.008, tint), (hi - 0.008, hi, tar())] {
                        plank(
                            &mut self.oak,
                            [p(u, bottom), p(v, bottom), p(v, top), p(u, top)],
                            dye,
                        )?;
                    }
                }
                beam(&mut self.oak, p(u, 1.), p(v, 1.), 0.072, tar())?;
                if i % 3 == 0 && i.abs() < 12 {
                    let outward = Vec3::Z * side;
                    for t in [0.59, 0.72, 0.86] {
                        drum(&mut self.hardware, p(a, t), outward, 0.019, 0.032, iron())?;
                    }
                }
            }
            // Deck closes the hollow behind the rail, including the two
            // little exposed wedges outside the boarded galley.
            plank(
                &mut self.oak,
                [
                    hull(a, 1., 1.),
                    hull(b, 1., 1.),
                    hull(b, 1., -1.),
                    hull(a, 1., -1.),
                ],
                rgb(178, 149, 121),
            )?;
        }
        for sign in [-1., 1.] {
            let stem = |t| hull(sign, t, 0.);
            let head = stem(1.) + Vec3::Y * 0.18;
            for (lo, hi) in [(stem(0.), stem(0.5)), (stem(0.5), head)] {
                beam(&mut self.oak, lo, hi, 0.15, tar())?;
            }
            drum(&mut self.hardware, head, Vec3::Y, 0.104, 0.065, iron())?;
            for side in [-1., 1.] {
                let rib = |t| hull(sign * 0.75, t, side);
                for (lo, hi) in [(0., 0.45), (0.45, 1.)] {
                    beam(&mut self.oak, rib(lo), rib(hi), 0.106, tar())?;
                }
                block(
                    &mut self.hardware,
                    rib(1.) - Vec3::Y * 0.06,
                    Vec3::new(0.139, 0.115, 0.132),
                    iron(),
                )?;
            }
        }
        Ok(())
    }

    fn cabin(&mut self) -> EngineResult<()> {
        let v = Vec3::new;
        let stain = |i: usize| [rgb(206, 166, 131), rgb(182, 149, 128), rgb(221, 193, 159)][i % 3];
        // Close off the other three sides. A pair of braces and a tarred
        // belt carry the roof loads down to the hull on the return view.
        for i in 0..18 {
            block(
                &mut self.oak,
                v(-1.445 + i as f32 * 0.17, 0.91, -0.68),
                v(0.17, 1.60, 0.082 + (i % 2) as f32 * 0.012),
                stain(i),
            )?;
        }
        for x in [-1.53_f32, 1.53] {
            // Flat jamb between the round mast and the shutter hinge.
            block(
                &mut self.oak,
                v(x.signum() * 1.44, 1.03, 0.706),
                v(0.08, 1.27, 0.121),
                tar(),
            )?;
            for i in 0..8 {
                block(
                    &mut self.oak,
                    v(x, 0.91, -0.595 + i as f32 * 0.17),
                    v(0.085 + (i % 3) as f32 * 0.01, 1.56, 0.17),
                    stain(i),
                )?;
            }
            beam(
                &mut self.oak,
                v(x, 0.99, -0.75),
                v(0., 2.36, -0.75),
                0.103,
                tar(),
            )?;
            beam(
                &mut self.oak,
                v(x, 2.4, -0.79),
                v(x, 2.4, 0.76),
                0.13,
                tar(),
            )?;
        }
        for y in [1.01, 2.36] {
            block(&mut self.oak, v(0., y, -0.805), v(3.21, 0.12, 0.1), tar())?;
        }
        block(&mut self.oak, v(0., 2.30, 0.68), v(3.35, 0.12, 0.16), tar())?;
        block(
            &mut self.oak,
            v(0., 0.93, 0.8),
            v(2.84, 0.1, 0.4),
            rgb(252, 219, 169),
        )?;
        for x in [-1.16, 0., 1.16] {
            beam(
                &mut self.oak,
                v(x, 0.54, 0.83),
                v(x, 0.95, 0.936),
                0.105,
                stain(1),
            )?;
            drum(
                &mut self.hardware,
                v(x, 0.66, 0.926),
                Vec3::Z,
                0.025,
                0.057,
                iron(),
            )?;
        }
        Ok(())
    }

    fn rigging(&mut self) -> EngineResult<()> {
        let v = Vec3::new;
        for sign in [-1., 1.] {
            let x = sign * 1.53;
            for (z, top, radius) in [(0.68, 3.12, 0.104), (-0.68, 2.9, 0.082)] {
                let post = |y| v(x, y, z);
                drum(
                    &mut self.oak,
                    post((top + 0.69) * 0.5),
                    Vec3::Y,
                    radius,
                    top - 0.69,
                    tar(),
                )?;
                drum(
                    &mut self.hardware,
                    post(top - 0.069),
                    Vec3::Y,
                    radius + 0.009,
                    0.056,
                    iron(),
                )?;
                for y in [1.16, 2.36, 2.80] {
                    for i in -1..=1 {
                        let tilt = i as f32 * 0.038;
                        drum(
                            &mut self.cloth,
                            post(y + tilt),
                            v(tilt, 1., 0.04),
                            radius + 0.017,
                            0.033,
                            rope(),
                        )?;
                    }
                    drum(
                        &mut self.cloth,
                        post(y),
                        v(0.46, 1., -0.17),
                        radius + 0.021,
                        0.024,
                        rgb(227, 185, 118),
                    )?;
                }
                beam(
                    &mut self.cloth,
                    post(2.80),
                    hull(sign, 1., 0.) + Vec3::Y * 0.14,
                    0.032,
                    rope(),
                )?;
            }
            // Small outriggers hold the sail clear of the hatch.
            for (z, t) in [(-0.68, 0.), (0.68, 1.)] {
                beam(&mut self.oak, v(x, 2.36, z), sail(sign, t), 0.074, tar())?;
            }
        }
        Ok(())
    }
}

/// A belly between mastheads and a shorter fall over the two outriggers.
/// Creases from the seams run down to the little torn front hem.
fn sail(u: f32, t: f32) -> Vec3 {
    let edge = (u * u) * (0.25 - 0.13 * t);
    let crease = 0.012 * (9. * std::f32::consts::PI * u).cos();
    Vec3::new(
        1.51 * u,
        2.64 + 0.05 * t - 0.45 * t * (1. - t) - 1.2 * (t - 5. / 6.).max(0.) + edge + crease,
        -0.84 + 1.81 * t,
    )
}

fn awning(m: &mut Mesh) -> EngineResult<()> {
    let at = |i: i32, j: i32| sail(i as f32 / 18. - 1., j as f32 / 6.);
    let hem = |i| {
        let drop = 0.087 + 0.024 * (i as f32 * 4.7).sin();
        at(i, 6) + Vec3::new(0., -drop, 0.021)
    };
    for i in 0..36 {
        let stripe = match i / 4 {
            0 | 4 => rgb(224, 149, 46),
            2 | 6 | 8 => rgb(247, 181, 64),
            3 | 7 => rgb(177, 64, 34),
            _ => rgb(147, 54, 35),
        };
        for j in 0..6 {
            let tint = match (i, j) {
                (6..=8, 4) | (25..=26, 1) => rgb(215, 151, 108),
                (30..=31, 5) => rgb(139, 67, 48),
                _ => stripe,
            };
            sheet(
                m,
                [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)],
                tint,
            )?;
        }
        sheet(m, [at(i, 6), at(i + 1, 6), hem(i + 1), hem(i)], stripe)?;
        if i % 4 == 0 {
            beam(m, hem(i), hem(i) - Vec3::Y * 0.036, 0.013, rope())?;
        }
    }
    for (x, y, w) in [(6, 4, 3), (25, 1, 2), (30, 5, 2)] {
        for j in [y, y + 1] {
            for i in x..x + w {
                let p = at(i, j);
                let q = at(i + 1, j);
                beam(m, p.lerp(q, 0.2), p.lerp(q, 0.8), 0.012, rgb(255, 215, 149))?;
            }
        }
    }
    Ok(())
}

fn net(m: &mut Mesh) -> EngineResult<()> {
    // Suspended from two points on the starboard rail. Each knot follows
    // the flare of the planks below it, even where the net sags.
    let knot = |i: i32, j: i32| {
        let a = i as f32 / 6.;
        let b = j as f32 / 6.;
        let droop = a * (1. - a);
        let u = 0.734 + 0.205 * a - 0.03 * b;
        let t = 1. - 0.378 * b - 0.35 * droop;
        hull(u, t, 1.) + Vec3::Z * (0.022 + 0.07 * b + 0.22 * droop)
    };
    for j in 0..6 {
        for i in 0..6 {
            let k = if (i + j) % 2 == 0 { 0 } else { 1 };
            beam(m, knot(i + k, j), knot(i + 1 - k, j + 1), 0.013, rope())?;
        }
    }
    for i in (0..6).step_by(2) {
        beam(m, knot(i, 0), knot(i + 2, 0), 0.026, rope())?;
    }
    for i in [0, 6] {
        let p = knot(i, 0);
        beam(m, p - Vec3::Z * 0.10, p, 0.032, rope())?;
        beam(m, p, knot(i, 6), 0.021, rope())?;
    }
    for i in [0, 2, 4] {
        drum(m, knot(i, 6), Vec3::X, 0.037, 0.083, rgb(159, 96, 55))?;
    }
    Ok(())
}

pub(super) fn build(art: &mut Art, at: Place) -> EngineResult<()> {
    let mut galley = Galley::default();
    galley.planking()?;
    galley.cabin()?;
    galley.rigging()?;
    awning(&mut galley.cloth)?;
    net(&mut galley.cloth)?;
    galley.cloth.set_surface_material(SurfaceMaterial {
        roughness: 0.97,
        ..SurfaceMaterial::DEFAULT.with_variation(48., 8.)
    });
    metal(&mut galley.hardware);
    art.add(galley.hardware, at);
    art.add(galley.cloth, at);
    valenport::add_oak(art, galley.oak, at)
}

#[test]
fn the_sail_clears_the_open_hatch_and_the_ladle() {
    let mut m = Mesh::new();
    awning(&mut m).unwrap();
    let (lo, hi) = m.bounds().unwrap();
    assert!(lo.y > 2.30 && hi.x < 1.97);
    // The hem hangs beyond the counter-side edge of the shutter plane.
    assert!(hi.z > 0.76 && hi.z <= 1.);
}
