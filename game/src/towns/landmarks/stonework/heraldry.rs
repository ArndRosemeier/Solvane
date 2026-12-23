//! The split diamond recurs in stone, metalwork and the woven standards.
use super::*;

impl Workshop {
    pub fn sigil(&mut self, p: V, r: f32) -> EngineResult<()> {
        let c = self.dye.bronze;
        for s in SIDES {
            let outer = p + V::X * r * s * 0.76;
            for k in SIDES {
                beam(&mut self.metal, outer, p + V::Y * k * r, 0.089 * r, c)?;
                beam(
                    &mut self.fine,
                    p + v(s * 0.46, 0., 0.) * r,
                    p + V::Y * k * r * 0.61,
                    0.054 * r,
                    c,
                )?;
            }
        }
        beam(
            &mut self.metal,
            p - V::Y * r * 1.14,
            p + V::Y * r * 1.14,
            0.11 * r,
            c,
        )
    }

    /// Two arms that carry a standard's rod off the stone `reach` m behind it.
    pub fn brackets(&mut self, rod: V, width: f32, reach: f32) -> EngineResult<()> {
        let gold = self.dye.bronze;
        for s in SIDES {
            let front = rod + V::X * s * width * 0.38;
            let wall = front + V::Z * reach;
            beam(
                &mut self.metal,
                front,
                wall + V::Z * 0.1,
                width * 0.05,
                gold,
            )?;
            block(
                &mut self.metal,
                wall,
                v(width * 0.13, width * 0.2, 0.16),
                width * 0.02,
                gold,
            )?;
        }
        Ok(())
    }

    /// The border and the device follow the same folds as the blue field.
    pub fn standard(&mut self, rod: V, width: f32, length: f32) -> EngineResult<()> {
        let gold = self.dye.bronze;
        let pole = V::X * width * 0.64;
        taper(
            &mut self.metal,
            rod - pole,
            rod + pole,
            width * 0.039,
            width * 0.039,
            gold,
            8,
        )?;
        let fabric = |x: f32, t: f32| {
            let ripple =
                (x * TAU * 1.55 + t * 1.9).sin() * 0.022 + (x * TAU * 3.1 - t * 0.9).sin() * 0.009;
            let point = (1. - x.abs()) * width * 0.47 * t.powi(3);
            rod + v(
                x * width * 0.5,
                -length * t - point,
                (ripple - 0.058 * t) * width,
            )
        };
        for i in 0..20 {
            let x = i as f32 * 0.1 - 1.;
            for j in 0..6 {
                let t = j as f32 / 6.;
                let u = (j + 1) as f32 / 6.;
                let q = [
                    fabric(x, t),
                    fabric(x + 0.1, t),
                    fabric(x + 0.1, u),
                    fabric(x, u),
                ];
                let normal = (q[1] - q[0]).cross(q[3] - q[0]).normalize();
                for s in SIDES {
                    quad(
                        &mut self.cloth,
                        &Mat4::IDENTITY,
                        q,
                        normal * s,
                        self.dye.cloth,
                    )?;
                }
            }
        }
        let stitch = |x, t| fabric(x, t) - V::Z * width * 0.031;
        for s in SIDES {
            for (x, r) in [(0.925, 0.024), (0.82, 0.009)] {
                for j in 0..6 {
                    let t = j as f32 / 6.;
                    beam(
                        &mut self.metal,
                        stitch(x * s, t),
                        stitch(x * s, t + 1. / 6.),
                        width * r,
                        gold,
                    )?;
                }
            }
            for t in [0.07, 0.113, 0.82, 0.89, 0.982] {
                for i in 0..8 {
                    let x = i as f32 * 0.115;
                    beam(
                        &mut self.metal,
                        stitch(x * s, t),
                        stitch((x + 0.115) * s, t),
                        0.019 * width,
                        gold,
                    )?;
                }
            }
            let foot = rod + pole * s;
            block(
                &mut self.metal,
                foot,
                V::splat(0.126 * width),
                width * 0.037,
                gold,
            )?;
        }
        let badge = rod - v(0., length * 0.42, width * 0.073);
        self.sigil(badge, width * 0.47)
    }
}
