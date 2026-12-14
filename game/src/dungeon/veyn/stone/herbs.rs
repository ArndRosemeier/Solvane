//! The beds, herb presses and copper still are fixed on the abbey survey.
//! The live flowers and mist have their own presentation in bloom.rs.
use super::super::{BEDS, LABEL};
use super::*;
use crate::title::{lathe, Facing};
use std::f32::consts::TAU;

// Small studs and herb buds need only a few facets at player scale.
fn bead(r: f32, sides: u32, color: Color) -> EngineResult<Mesh> {
    lathe(
        &[(0., -r), (r, 0.), (r * 0.68, r * 0.73), (0., r)],
        sides,
        color,
        Facing::Out,
        &|_, _| true,
    )
}
impl Builder {
    pub(super) fn herbs(&mut self) -> EngineResult<()> {
        for [u, v] in BEDS {
            self.wall([u, 0., v], [1.68, 0.69, 6.65], 0.)?;
            self.wall([u, 0.69, v], [1.81, 0.13, 6.8], 0.)?;
            self.trim
                .add_box([u, 0.82, v], [1.55, 0.04, 6.55], rgb(56, 44, 31))?;
            let mut leaves = Mesh::new();
            // Fan pleated leaves out from a vein, then let the ends curl down.
            for n in 0..52 {
                let at = Vec3::new(
                    u - 0.58 + (n % 4) as f32 * 0.38,
                    0.825,
                    v - 3. + (n / 4) as f32 * 0.5,
                );
                for j in 0..6 {
                    let t = 1.97 * n as f32 + j as f32 * 2.39;
                    let axis = Vec3::new(t.sin(), 0., t.cos());
                    let side = Vec3::Y.cross(axis);
                    let shade = rgb(33, 81, 69).lerp(rgb(131, 157, 81), 0.5 + 0.5 * (t * 3.).cos());
                    let h = 0.28 + 0.10 * t.cos();
                    let mut prev = [at - side * 0.012, at, at + side * 0.012];
                    for k in 1..=4 {
                        let f = k as f32 / 4.;
                        let root = at + axis * (0.39 * f) + Vec3::Y * (h * f * (3.25 - 2.5 * f));
                        let w = 0.008 + 0.11 * (f * 3.14).sin();
                        let row = [root - side * w, root + Vec3::Y * w * 0.35, root + side * w];
                        for i in 0..2 {
                            let c = if i == 0 {
                                shade
                            } else {
                                shade.lerp(rgb(32, 52, 48), 0.32)
                            };
                            quad(
                                &mut leaves,
                                &Mat4::IDENTITY,
                                [prev[i], prev[i + 1], row[i + 1], row[i]],
                                Vec3::Y + side * (i as f32 - 0.5),
                                c,
                            )?;
                        }
                        prev = row;
                    }
                }
            }
            // Tiny fallen petals track the stones close to the bed.
            for j in 0..52 {
                let t = j as f32 * 2.396;
                let edge = if u < 0. { 1. } else { -1. };
                let p = Vec3::new(
                    u + edge * (1.15 + 0.21 * t.cos()),
                    0.038 + (j % 4) as f32 * 0.001,
                    v + 3.46 * t.sin(),
                );
                let d = Vec3::new(t.cos(), 0., t.sin()) * 0.056;
                let e = Vec3::Y.cross(d) * 0.46;
                quad(
                    &mut leaves,
                    &Mat4::IDENTITY,
                    [p - d, p + e, p + d, p - e],
                    Vec3::Y,
                    rgb(206, 141, 55),
                )?;
            }
            let mut far = Mesh::new();
            far.add_box([u, 0.91, v], [1.48, 0.19, 6.45], rgb(65, 97, 62))?;
            self.out.fringe.push((
                leaves.prepare(),
                far.prepare(),
                self.site.place(0., 0., 0., 0.),
            ));
        }
        // A little cool transmitted light catches the apothecary against the
        // trees. The warm warning still belongs to the active bed alone.
        self.out.lamps.push(
            Lamp::point(
                self.site.point(1.48, 2.77, 47.42),
                rgb(165, 202, 176),
                2.1,
                5.4,
            )
            .shadows(false),
        );
        self.still()?;
        // Deep shelves on both sides leave the middle open for a returning party.
        let oak = rgb(86, 55, 33);
        for (n, x, z) in [
            (0, -11.05, 38.),
            (1, -11.05, 44.),
            (2, -4.95, 40.),
            (3, -4.95, 45.),
            (4, -11.05, 50.),
        ] {
            let at = Vec3::new(x, 0., z);
            let width = if n == 4 { 4.7 } else { 3.75 };
            let height = if n == 4 { 1.02 } else { 2.83 };
            self.out.solids.push((
                self.site.place(x, height / 2., z, 0.),
                Vec3::new(0.60, height / 2., width / 2.),
            ));
            self.trim
                .add_box(at + Vec3::Y * 0.46, [1.06, 0.92, width], oak)?;
            // Framed oak cupboard doors and round brass pulls.
            let side = if x < -8. { 1. } else { -1. };
            for d in 0..5 {
                let face = at + Vec3::new(side * 0.537, 0.5, (d as f32 - 2.) * width / 5.);
                self.trim
                    .add_box(face, [0.035, 0.68, width / 5. - 0.06], rgb(118, 72, 41))?;
                self.trim.add_box(
                    face + Vec3::X * side * 0.021,
                    [0.015, 0.56, width / 5. - 0.16],
                    rgb(72, 49, 32),
                )?;
                self.bronze.append_translated(
                    &bead(0.048, 6, rgb(190, 134, 59))?,
                    face + Vec3::new(side * 0.054, 0.19, 0.14),
                )?;
            }
            for k in [-1., 1.] {
                for d in [-1., 1.] {
                    self.trim.add_box(
                        at + Vec3::new(k * 0.48, height * 0.5, d * (width * 0.5 - 0.085)),
                        [0.12, height, 0.14],
                        rgb(117, 87, 52),
                    )?;
                }
            }
            for r in 0..if n == 4 { 1 } else { 4 } {
                let y = 0.97 + r as f32 * 0.59;
                self.trim
                    .add_box(at + Vec3::Y * y, [1.2, 0.10, width], rgb(134, 88, 56))?;
                for j in 0..10 {
                    let b = (n * 17 + j * 7 + r * 3) % 13;
                    if b < 3 || n == 4 && j > 0 && j < 9 {
                        continue;
                    }
                    let h = 0.14 + b as f32 * 0.016;
                    let color = [
                        rgb(77, 136, 127),
                        rgb(137, 53, 42),
                        rgb(178, 132, 52),
                        rgb(113, 98, 136),
                    ][b % 4];
                    let p = at
                        + Vec3::new(
                            if x < -8. { 0.25 } else { -0.24 },
                            y + 0.05,
                            (j as f32 - 4.5) * (width - 0.48) / 10.,
                        );
                    self.trim.append_translated(
                        &lathe(
                            &[
                                (0.104, 0.),
                                (0.123, h * 0.64),
                                (0.052, h * 0.78),
                                (0.056, h),
                                (0.064, h + 0.025),
                                (0., h + 0.027),
                            ],
                            9,
                            color,
                            Facing::Out,
                            &|_, _| true,
                        )?,
                        p,
                    )?;
                    self.trim.append_translated(
                        &Mesh::cylinder(p + Vec3::Y * (h + 0.052), Vec3::Y, 0.043, 0.065, 8, oak)?,
                        Vec3::ZERO,
                    )?;
                }
            }
            if n != 4 {
                // Bundles tied by the stems, silhouetted beneath the shelf cornice.
                for j in 0..5 {
                    let pt = at + Vec3::new(0., 3.84, (j as f32 - 2.) * 0.57);
                    let knot = pt - Vec3::Y * (0.36 + 0.16 * (j as f32 * 4.).sin());
                    beam(&mut self.trim, pt, knot, 0.026, oak)?;
                    for k in 0..9 {
                        let a = k as f32 * 2.4;
                        let tip =
                            knot + Vec3::new(a.sin() * 0.16, -0.41 - 0.1 * a.cos(), a.cos() * 0.16);
                        beam(&mut self.trim, knot, tip, 0.052, rgb(138, 129, 69))?;
                    }
                }
                beam(
                    &mut self.trim,
                    at + Vec3::new(0., 3.84, -1.89),
                    at + Vec3::new(0., 3.84, 1.89),
                    0.09,
                    oak,
                )?;
                for k in [-1., 1.] {
                    beam(
                        &mut self.trim,
                        at + Vec3::new(0., 3.84, k * 1.78),
                        at + Vec3::new(0., 2.8, k * 1.78),
                        0.086,
                        oak,
                    )?;
                }
            }
        }
        Ok(())
    }

    fn still(&mut self) -> EngineResult<()> {
        let at = Vec3::new(LABEL[0] - 1.12, 1.02, LABEL[1] + 0.48);
        let gold = rgb(206, 139, 71);
        let red = rgb(148, 83, 47);
        let green = rgb(78, 123, 100);
        let vessel = lathe(
            &[
                (0.52, 0.),
                (0.53, 0.11),
                (0.46, 0.14),
                (0.46, 0.83),
                (0.51, 0.88),
                (0.51, 0.94),
                (0.38, 1.),
                (0.44, 1.14),
                (0.40, 1.30),
                (0.27, 1.46),
                (0.088, 1.67),
                (0.07, 1.94),
            ],
            24,
            red,
            Facing::Out,
            &|_, _| true,
        )?;
        self.bronze.append_translated(&vessel, at)?;
        for (y, r, c) in [
            (0.15, 0.47, green),
            (0.83, 0.48, gold),
            (0.94, 0.49, green),
            (1.15, 0.445, gold),
        ] {
            self.bronze.append_translated(
                &Mesh::cylinder(at + Vec3::Y * y, Vec3::Y, r, 0.052, 24, c)?,
                Vec3::ZERO,
            )?;
        }
        for y in [0.15, 0.83, 0.94] {
            for j in -5..=5 {
                let t = j as f32 * TAU / 22.;
                let pos = at + Vec3::new(t.cos() * 0.49, y, t.sin() * 0.49);
                self.bronze.append_translated(&bead(0.029, 6, gold)?, pos)?;
            }
        }
        // A thick mortar and a pestle leaning over the stone lip.
        let pot = at + Vec3::new(0.13, 0., -2.14);
        self.trim.append_translated(
            &lathe(
                &[
                    (0.145, 0.),
                    (0.132, 0.07),
                    (0.24, 0.25),
                    (0.235, 0.29),
                    (0.19, 0.29),
                    (0.16, 0.15),
                    (0.012, 0.14),
                ],
                16,
                rgb(111, 107, 94),
                Facing::Out,
                &|_, _| true,
            )?,
            pot,
        )?;
        let tip = pot + Vec3::new(-0.15, 0.56, -0.15);
        beam(
            &mut self.trim,
            pot + Vec3::Y * 0.15,
            tip,
            0.09,
            rgb(98, 92, 77),
        )?;
        self.trim
            .append_translated(&bead(0.067, 8, rgb(118, 110, 91))?, tip)?;
        for j in 0..3 {
            let book = at + Vec3::new(-0.09 + j as f32 * 0.04, 0.065 + 0.13 * j as f32, 1.14);
            self.trim
                .add_box(book, [0.63, 0.095, 0.44], rgb(181, 146, 91))?;
            for dy in [-0.054, 0.054] {
                self.trim
                    .add_box(book + Vec3::Y * dy, [0.66, 0.025, 0.46], rgb(78, 39, 26))?;
            }
        }
        // Dried lavender and seed heads tied to a rack behind the condenser.
        let peg = at + Vec3::new(-0.67, 1.68, -1.69);
        for dir in [-1., 1.] {
            beam(
                &mut self.bronze,
                peg + Vec3::Z * dir,
                peg + Vec3::Z * dir - Vec3::X * 0.19,
                0.088,
                gold,
            )?;
        }
        beam(&mut self.bronze, peg - Vec3::Z, peg + Vec3::Z, 0.063, green)?;
        for j in 0..5 {
            let tie = peg + Vec3::Z * (j as f32 - 2.) * 0.42;
            for k in 0..8 {
                let t = k as f32 * 2.39;
                let end = tie
                    + Vec3::new(
                        t.sin() * 0.136,
                        -0.53 - 0.18 * t.sin() - 0.073 * j as f32,
                        t.cos() * 0.176,
                    );
                beam(&mut self.trim, tie, end, 0.021, rgb(128, 115, 55))?;
                let color = [rgb(139, 105, 159), rgb(181, 126, 56), rgb(126, 143, 69)][j % 3];
                for h in 0..4 {
                    let p = end + Vec3::Y * h as f32 * 0.054;
                    self.trim.append_translated(&bead(0.041, 5, color)?, p)?;
                }
            }
        }
        for i in 0..32 {
            let a = i as f32 * 2.37;
            let p = at + Vec3::new(0.25 + 0.12 * a.cos(), 0.012, 0.8 + 0.012 * i as f32);
            beam(
                &mut self.trim,
                p,
                p + Vec3::new(a.sin() * 0.12, 0.02, a.cos() * 0.09),
                0.032,
                rgb(114, 120, 56),
            )?;
        }
        let condenser = at - Vec3::Z * 1.32;
        self.bronze.append_translated(
            &lathe(
                &[(0.31, 0.), (0.29, 0.38), (0.13, 0.52), (0.11, 0.75)],
                16,
                green,
                Facing::Out,
                &|_, _| true,
            )?,
            condenser,
        )?;
        let mut prev = at + Vec3::Y * 1.91;
        for i in 1..=16 {
            let t = i as f32 / 16.;
            let p = at + Vec3::new(0., 1.91 + 0.42 * (t * 3.14).sin() - 0.17 * t, -1.05 * t);
            beam(&mut self.bronze, prev, p, 0.104, red)?;
            prev = p;
        }
        for i in 1..=90 {
            let t = i as f32 / 90.;
            let a = TAU * 5. * t;
            let p = condenser + Vec3::new(0.27 * a.sin(), 1.74 - t, 0.27 * a.cos());
            beam(&mut self.bronze, prev, p, 0.058, gold)?;
            prev = p;
        }
        beam(
            &mut self.bronze,
            prev,
            condenser + Vec3::Y * 0.7,
            0.06,
            gold,
        )?;
        let label = at + Vec3::new(0.47, 0.5, 0.);
        self.trim
            .add_box(label, [0.024, 0.38, 0.51], rgb(194, 164, 109))?;
        for j in 0..5 {
            self.trim.add_box(
                label + Vec3::new(0.014, 0.11 - 0.05 * j as f32, 0.),
                [0.008, 0.012, 0.32 - (j % 2) as f32 * 0.08],
                rgb(96, 46, 22),
            )?;
        }
        self.trim.append_translated(
            &Mesh::cylinder(
                label + Vec3::new(0.024, -0.12, 0.17),
                Vec3::X,
                0.088,
                0.032,
                12,
                rgb(167, 27, 19),
            )?,
            Vec3::ZERO,
        )?;
        self.out.solids.push((
            self.site.place(at.x, 2., LABEL[1], 0.),
            Vec3::new(0.5, 1., 1.03),
        ));
        self.out.lamps.push(
            Lamp::point(
                self.site.point(-9.45, 2.4, 50.),
                rgb(255, 185, 97),
                1.18,
                4.7,
            )
            .shadows(false),
        );
        Ok(())
    }
}
