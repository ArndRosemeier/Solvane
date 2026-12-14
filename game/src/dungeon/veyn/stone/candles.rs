//! Wax, stone and suspended tinctures. Only the two live wards need updates.
use super::super::{BOOKREST, VOTIVES};
use super::*;
use crate::title::{lathe, Facing};

impl Builder {
    fn plinth(&mut self, p: Vec3, size: Vec3, colour: Color) -> EngineResult<()> {
        self.out
            .solids
            .push((self.site.place(p.x, p.y, p.z, 0.), size * 0.5));
        self.trim.add_box(p, size, colour)
    }
    fn offerings(&mut self, p: Vec3, count: usize, seed: usize) -> EngineResult<()> {
        let gold = rgb(132, 72, 26);
        let flame = lathe(
            &[(0.008, 0.), (0.023, 0.038), (0.003, 0.117)],
            6,
            gold,
            Facing::Out,
            &|_, _| true,
        )?;
        for i in 0..count {
            let hash = (seed + 17 * i + i * i * 3) % 37;
            let x = (i as f32 - (count - 1) as f32 * 0.5) * 0.154;
            let foot = p + Vec3::new(x, 0., 0.046 * ((hash % 5) as f32 - 2.));
            let h = 0.075 + 0.009 * hash as f32;
            let wax = rgb(229, 212, 171).lerp(rgb(191, 133, 66), (hash % 8) as f32 * 0.064);
            let pillar = lathe(
                &[
                    (0.085, 0.),
                    (0.068, 0.037),
                    (0.05, h - 0.025),
                    (0.056, h),
                    (0.009, h - 0.012),
                ],
                8,
                wax,
                Facing::Out,
                &|_, _| true,
            )?;
            self.trim.append_translated(&pillar, foot)?;
            if hash % 7 != 0 {
                self.lights.append_translated(&flame, foot + Vec3::Y * h)?;
            }
            // Irregular wax curtains flow over the lip and cling to the carved face.
            if hash % 3 != 0 {
                let lip = if count == 2 { 0.35 } else { 0.252 };
                let edge = p + Vec3::new(x, 0., -lip);
                let length = 0.059 + 0.012 * hash as f32;
                let drip = lathe(
                    &[
                        (0.004, -length),
                        (0.019, -length + 0.032),
                        (0.015, -length * 0.57),
                        (0.052, 0.),
                    ],
                    6,
                    wax,
                    Facing::Out,
                    &|_, _| true,
                )?;
                self.trim.append_translated(&drip, edge)?;
                beam(&mut self.trim, foot, edge, 0.049, wax)?;
            }
        }
        Ok(())
    }

    pub(super) fn candles(&mut self) -> EngineResult<()> {
        let stone = rgb(95, 99, 97);
        let vein = rgb(154, 146, 122);
        let brass = rgb(188, 135, 58);
        for side in [-1., 1.] {
            for i in 0..3 {
                let u = 13. + side * 4.68;
                let v = 39. + i as f32 * 3.;
                let at = |h| Vec3::new(u, h, v);
                self.plinth(at(0.48), Vec3::new(4.1, 0.96, 0.46), stone)?;
                self.trim.add_box(at(0.92), [4.18, 0.12, 0.49], vein)?;
                self.trim
                    .add_box(at(0.16), [4.18, 0.17, 0.50], rgb(71, 75, 79))?;
                for j in -2..=2 {
                    let p = at(0.5) + Vec3::new(j as f32 * 0.8, 0., -0.234);
                    for s in [-1., 1.] {
                        let corner = p + Vec3::X * s * 0.28;
                        beam(&mut self.trim, corner, corner - Vec3::Y * 0.23, 0.042, vein)?;
                        beam(&mut self.trim, corner, p + Vec3::Y * 0.3, 0.046, vein)?;
                    }
                    dressing::ring(&mut self.bronze, p, 0.11, 0.018, brass)?;
                }
                self.offerings(at(0.98), 26, i * 9 + if side < 0. { 1 } else { 4 })?;
                self.out.lamps.push(
                    Lamp::point(
                        self.site.point(u - side * 1.1, 1.56, v - 0.22),
                        rgb(255, 176, 88),
                        2.6,
                        3.8,
                    )
                    .shadows(false)
                    .flicker(0.096),
                );
            }
            let p = Vec3::new(13. + side * 1.04, 1.44, 59.32);
            self.offerings(p, 12, 11)?;
            self.offerings(p + Vec3::Z * 0.63, 12, 26)?;
            self.out.lamps.push(
                Lamp::point(self.site.point(p.x, 2.25, p.z), rgb(255, 184, 97), 3.7, 4.6)
                    .shadows(false)
                    .flicker(0.074),
            );
        }
        for [u, v] in VOTIVES {
            let at = |h| Vec3::new(u, h, v);
            self.plinth(at(0.37), Vec3::new(1.16, 0.74, 0.63), rgb(59, 63, 64))?;
            for h in [0.11, 0.68, 0.74] {
                self.bronze.add_box(at(h), [1.21, 0.052, 0.68], brass)?;
            }
            for d in [-1., 1.] {
                self.offerings(at(0.766) + Vec3::X * d * 0.413, 2, 12)?;
            }
            for i in 0..8 {
                let t = i as f32 * std::f32::consts::TAU / 8.;
                let axis = Vec3::new(t.sin(), 0., t.cos());
                let shoulder = at(0.98) + axis * 0.194;
                beam(
                    &mut self.bronze,
                    at(0.822) + axis * 0.151,
                    shoulder,
                    0.014,
                    brass,
                )?;
                beam(
                    &mut self.bronze,
                    shoulder,
                    at(1.16) + axis * 0.065,
                    0.014,
                    brass,
                )?;
            }
            for side in [-1., 1.] {
                let face = at(0.39) + Vec3::Z * side * 0.323;
                dressing::ring(&mut self.bronze, face, 0.128, 0.024, brass)?;
                for d in [-1., 1.] {
                    beam(
                        &mut self.bronze,
                        face + Vec3::X * d * 0.128,
                        face + Vec3::Y * 0.245,
                        0.023,
                        brass,
                    )?;
                    self.bronze
                        .add_box(face + Vec3::X * d * 0.53, [0.038, 0.68, 0.038], brass)?;
                }
            }
            self.bronze.append_translated(
                &Mesh::cylinder(at(0.8), Vec3::Y, 0.24, 0.065, 16, brass)?,
                Vec3::ZERO,
            )?;
            self.bronze.append_translated(
                &Mesh::cylinder(at(1.18), Vec3::Y, 0.076, 0.052, 12, brass)?,
                Vec3::ZERO,
            )?;
        }
        // A trail of spilled medicine leads from the last patient to the register.
        let [u, v] = BOOKREST;
        for i in 0..10 {
            let off = if i % 2 == 0 { -0.108 } else { 0.108 };
            let t = i as f32 / 9.;
            let p = Vec3::new(u - 0.74 - t * 1.4 + off, 0.044, v - t * 3.82);
            for (shift, r) in [(-0.078, 0.047), (0.027, 0.062)] {
                self.lights.append_translated(
                    &Mesh::cylinder(p + Vec3::Z * shift, Vec3::Y, r, 0.004, 8, rgb(18, 68, 63))?,
                    Vec3::ZERO,
                )?;
            }
        }
        self.out.lamps.push(
            Lamp::point(self.site.point(u, 1.78, v), rgb(251, 187, 94), 1.6, 2.5).shadows(false),
        );
        Ok(())
    }
}
