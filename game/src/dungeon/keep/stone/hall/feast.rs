use super::*;
use crate::title::{lathe, torus, Facing};

const TOP: f32 = 1.;
const PIER: f32 = 30.5;

impl Builder {
    pub(super) fn feast(&mut self, d: &mut Dress) -> EngineResult<()> {
        // The middle pair of piers create two protected spots from the
        // steward's end of the hall. All three tables still leave four aisles.
        for s in [-1., 1.] {
            let x = s * 2.75;
            self.wall([x, 0., PIER], [0.84, 9.95, 0.84])?;
            for y in [0., 0.35, 7.85, 8.35, 9.36] {
                self.wall([x, y, PIER], [1.10, 0.34, 1.10])?;
            }
            for dx in [-0.29, 0.29] {
                d.metal
                    .add_box([x + dx, 4.35, PIER - 0.44], [0.065, 7.2, 0.08], brass())?;
            }
            let a = Vec3::new(x, 7.96, PIER);
            beam(&mut d.wood, a, Vec3::new(x, 9.82, 33.), 0.28, oak())?;
            beam(&mut d.wood, a, Vec3::new(x, 9.82, 26.), 0.28, oak())?;
            self.table(d, s * 6.1, 29., 1.5, 8., 6)?;
            self.effigy(d, s * 10.15, 36.8)?;
            // On the west side the servants' lobby stands in the other's place.
            if s > 0. {
                self.effigy(d, 10.15, 32.)?;
            }
            // Fire emitters use the same local centres as the iron bowls.
            let p = Vec3::new(s * 4.5, 0., 38.8);
            self.wall(p.to_array(), [0.76, 1.03, 0.76])?;
            turned(
                &mut d.metal,
                p,
                &[(0.31, 1.), (0.55, 1.30), (0.54, 1.36)],
                12,
                iron(),
            )?;
            self.fires.push((self.origin + p + Vec3::Y * 1.35, false));
        }
        self.table(d, 0., 28.5, 2.8, 11., 9)?;
        // A lost house's silver shrine at the centre of the table. The
        // silhouette blocks a direct cast down the length of the runner.
        self.timber(
            d,
            Place::new(0., 1.58, PIER),
            Vec3::new(1.05, 1.16, 0.72),
            rgb(96, 44, 32),
        )?;
        for y in [1.12, 1.90, 2.13] {
            d.metal
                .add_box([0., y, PIER], [1.16, 0.08, 0.81], brass())?;
        }
        for i in -2..=2 {
            d.metal.add_box(
                [i as f32 * 0.24, 1.6, PIER - 0.375],
                [0.043, 1.02, 0.05],
                brass(),
            )?;
            d.candle(
                Vec3::new(i as f32 * 0.22, 2.17, PIER),
                0.44 - 0.09 * (i as f32).abs(),
            )?;
        }
        self.high_seat(d)?;
        self.pantry(d)?;
        d.chandelier(Vec3::new(0., 6.85, 26.))?;
        d.chandelier(Vec3::new(0., 6.85, 33.))?;
        Ok(())
    }

    fn table(
        &mut self,
        d: &mut Dress,
        x: f32,
        z: f32,
        width: f32,
        length: f32,
        places: i32,
    ) -> EngineResult<()> {
        self.timber(
            d,
            Place::new(x, TOP - 0.10, z),
            Vec3::new(width, 0.2, length),
            oak(),
        )?;
        let half = width * 0.5;
        let p = Vec3::new(x, TOP, z);
        for dz in [0., -length * 0.42, length * 0.42] {
            self.timber(
                d,
                Place::new(x, 0.44, z + dz),
                Vec3::new(width - 0.26, 0.8, 0.18),
                rgb(69, 43, 33),
            )?;
        }
        d.wood.add_box(
            p + Vec3::Y * 0.012,
            [width * 0.48, 0.03, length],
            rgb(91, 26, 47),
        )?;
        for s in [-1., 1.] {
            d.metal.add_box(
                p + Vec3::X * (s * width * 0.22) + Vec3::Y * 0.028,
                [0.037, 0.01, length],
                brass(),
            )?;
            d.wood.add_box(
                p + Vec3::Z * (s * length * 0.5) - Vec3::Y * 0.27,
                [width * 0.48, 0.57, 0.042],
                rgb(99, 28, 44),
            )?;
        }
        for i in 0..places {
            let dz = ((i as f32 + 0.5) / places as f32 - 0.5) * length;
            let guest = if i % 2 == 0 { 1. } else { -1. };
            let setting = p + Vec3::Z * dz;
            let r = half - 0.31;
            d.plate(setting + Vec3::X * (guest * r), i)?;
            if x == 0. {
                d.plate(setting - Vec3::X * (guest * r), i + 1)?;
            }
            if x == 0. && (z + dz - PIER).abs() < 0.8 {
                continue;
            }
            let setting = setting + Vec3::Y * 0.03;
            d.candle(
                setting + Vec3::X * 0.10 * guest,
                0.26 + 0.065 * (i % 4) as f32,
            )?;
            let goblet = setting + Vec3::Z * 0.37;
            d.cup(goblet, false)?;
            if x == 0. && i % 2 == 0 {
                // A curl of pale wine climbs to the place of a missing hand.
                // All cups answer together without spawning a light per guest.
                let mut last = goblet + Vec3::Y * 0.22;
                for k in 1..=12 {
                    let t = k as f32 / 12.;
                    let angle = TAU * t;
                    let q = goblet
                        + Vec3::new(
                            guest * t * 0.65 + 0.075 * angle.sin(),
                            0.22 + 0.57 * t,
                            0.095 * angle.cos(),
                        );
                    beam(&mut d.pulse, last, q, 0.018, rgb(101, 176, 226))?;
                    last = q;
                }
                d.cup(last, true)?;
            }
        }
        Ok(())
    }

    fn high_seat(&mut self, d: &mut Dress) -> EngineResult<()> {
        // The vacant high seat stands on the axis of the broken rose window.
        self.timber(
            d,
            Place::new(0., 0.43, 39.12),
            Vec3::new(1.64, 0.8, 1.08),
            rgb(79, 35, 27),
        )?;
        self.timber(
            d,
            Place::new(0., 1.62, 39.57),
            Vec3::new(1.6, 2.52, 0.2),
            oak(),
        )?;
        d.wood
            .add_box([0., 1.75, 39.43], [1.32, 1.86, 0.13], rgb(88, 19, 55))?;
        for s in [-1., 1.] {
            let post = Vec3::new(0.78 * s, 2.92, 39.41);
            d.metal
                .add_box(post - Vec3::Y * 1.08, [0.14, 2.36, 0.16], brass())?;
            beam(
                &mut d.metal,
                post,
                Vec3::new(0., 3.84, 39.41),
                0.17,
                brass(),
            )?;
            d.wood
                .add_box([0.72 * s, 0.975, 39.11], [0.22, 0.41, 1.15], oak())?;
        }
        Ok(())
    }

    fn pantry(&mut self, d: &mut Dress) -> EngineResult<()> {
        // The shortcut lever remains visible from the west aisle. Behind
        // the shelf, a single candle marks the cache by the pantry's back wall.
        self.wall([-9.33, 0., 27.15], [3.6, 3.8, 0.47])?;
        self.timber(
            d,
            Place::new(-10.49, 1.32, 24.),
            Vec3::new(0.72, 2.62, 4.4),
            oak(),
        )?;
        for i in 0..4 {
            let shelf = Vec3::new(-10.03, 0.36 + 0.6 * i as f32, 24.);
            d.wood
                .add_box(shelf, [0.44, 0.08, 4.42], rgb(119, 78, 44))?;
            for j in 0..7 {
                let p = shelf + Vec3::Z * (j as f32 - 3.) * 0.56 + Vec3::Y * 0.04;
                if (i + j) % 3 != 0 {
                    turned(
                        &mut d.wood,
                        p,
                        &[
                            (0.09, 0.),
                            (0.16, 0.16),
                            (0.12, 0.3),
                            (0.05, 0.34),
                            (0.063, 0.42),
                        ],
                        8,
                        rgb(125, 68, 38),
                    )?;
                }
            }
        }
        d.candle(Vec3::new(-10., 2.2, 25.68), 0.26)?;
        // Coopered barrels sit on the other side of the partition.
        for z in [28.2, 29.3, 30.4] {
            let p = Vec3::new(-10., 0.04, z);
            self.timber(
                d,
                Place::new(p.x, 0.61, p.z),
                Vec3::new(0.64, 1.14, 0.64),
                oak(),
            )?;
            turned(
                &mut d.wood,
                p,
                &[(0.47, 0.), (0.51, 0.55), (0.47, 1.15)],
                12,
                rgb(108, 70, 44),
            )?;
            for y in [0.12, 0.85, 1.1] {
                d.metal
                    .append_translated(&torus(0.49, 0.034, 12, 4, iron())?, p + Vec3::Y * y)?;
            }
        }
        Ok(())
    }

    fn effigy(&mut self, d: &mut Dress, x: f32, z: f32) -> EngineResult<()> {
        let p = Vec3::new(x, 0.29, z);
        self.wall([x, 0., z], [1., 0.29, 1.])?;
        self.timber(d, Place::new(x, 1.16, z), Vec3::new(0.26, 1.8, 0.26), oak())?;
        let rust = rgb(117, 73, 53);
        let steel = rgb(97, 97, 96);
        turned(
            &mut d.metal,
            p,
            &[(0.36, 0.75), (0.235, 1.03), (0.36, 1.44), (0.21, 1.55)],
            10,
            rust,
        )?;
        turned(
            &mut d.metal,
            p,
            &[(0.215, 1.54), (0.215, 1.84), (0.085, 2.015), (0.01, 2.12)],
            10,
            steel,
        )?;
        d.metal.add_box(
            p - Vec3::X * x.signum() * 0.19 + Vec3::Y * 1.775,
            [0.08, 0.06, 0.26],
            rgb(29, 25, 26),
        )?;
        for s in [-1., 1.] {
            let leg = p + Vec3::Z * s * 0.2;
            let arm = p + Vec3::Z * s * 0.395;
            turned(
                &mut d.metal,
                leg,
                &[(0.124, 0.), (0.098, 0.33), (0.136, 0.45), (0.11, 0.88)],
                7,
                steel,
            )?;
            turned(
                &mut d.metal,
                arm,
                &[
                    (0.074, 0.78),
                    (0.11, 1.29),
                    (0.17, 1.31),
                    (0.15, 1.47),
                    (0.04, 1.58),
                ],
                7,
                steel,
            )?;
            d.metal.add_box(
                leg + Vec3::Y * 0.07 - Vec3::X * x.signum() * 0.085,
                [0.34, 0.15, 0.2],
                rust,
            )?;
        }
        Ok(())
    }
}

fn turned(
    mesh: &mut Mesh,
    p: Vec3,
    profile: &[(f32, f32)],
    sides: u32,
    color: Color,
) -> EngineResult<()> {
    mesh.append_translated(&lathe(profile, sides, color, Facing::Out, &|_, _| true)?, p)
}

impl Dress {
    pub(in crate::dungeon::keep::stone) fn candle(&mut self, p: Vec3, h: f32) -> EngineResult<()> {
        turned(
            &mut self.metal,
            p,
            &[(0.106, 0.), (0.073, 0.053), (0.058, 0.089)],
            8,
            brass(),
        )?;
        turned(
            &mut self.wood,
            p,
            &[(0.055, 0.07), (0.04, h)],
            7,
            rgb(247, 217, 144),
        )?;
        turned(
            &mut self.flames,
            p,
            &[(0.01, h - 0.01), (0.046, h + 0.047), (0.004, h + 0.16)],
            6,
            rgb(255, 172, 54),
        )
    }

    fn cup(&mut self, p: Vec3, ghost: bool) -> EngineResult<()> {
        let (mesh, color) = if ghost {
            (&mut self.pulse, rgb(110, 191, 232))
        } else {
            (&mut self.metal, brass())
        };
        turned(
            mesh,
            p,
            &[
                (0.074, 0.),
                (0.014, 0.023),
                (0.015, 0.103),
                (0.06, 0.14),
                (0.083, 0.228),
            ],
            9,
            color,
        )
    }

    fn plate(&mut self, p: Vec3, i: i32) -> EngineResult<()> {
        let pewter = rgb(141, 140, 130);
        self.metal.append_translated(
            &lathe(
                &[(0., 0.), (0.17, 0.014), (0.207, 0.056)],
                10,
                pewter,
                Facing::Up,
                &|_, _| true,
            )?,
            p,
        )?;
        let fruit = [rgb(108, 30, 18), rgb(141, 96, 23), rgb(72, 89, 37)];
        for j in 0..3 {
            let t = TAU * (j as f32 / 3. + i as f32 * 0.09);
            turned(
                &mut self.wood,
                p + Vec3::new(t.sin() * 0.08, 0.014, t.cos() * 0.08),
                &[(0.035, 0.), (0.071, 0.067), (0.02, 0.128)],
                7,
                fruit[((i + j) % 3) as usize],
            )?;
        }
        Ok(())
    }

    fn chandelier(&mut self, p: Vec3) -> EngineResult<()> {
        self.metal
            .append_translated(&torus(1.63, 0.072, 32, 5, brass())?, p)?;
        let hub = p + Vec3::Y * 2.93;
        for i in 0..16 {
            let t = TAU * i as f32 / 16.;
            let q = p + Vec3::new(t.sin(), 0., t.cos()) * 1.63;
            if i % 4 == 0 {
                beam(&mut self.metal, hub, q, 0.054, iron())?;
            } else {
                self.candle(q, 0.34)?;
            }
        }
        Ok(())
    }
}
