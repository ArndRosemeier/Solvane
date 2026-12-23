//! Suspended apparatus. Keep the meridian and the floor beneath the
//! suspended buckets open. The upper gallery sees the reverse face.
use super::*;

impl Casting {
    pub(super) fn water_clock(&mut self) -> EngineResult<()> {
        let hub = Y * 18.;
        for k in BOTH {
            let foot = X * (k * 14.);
            self.pier(foot, 29., 1.65)?;
            self.banner(foot + Y * 25. + Z * 2., 2., 2.8, teal())?;
            let bearing = foot + Y * 28.;
            beam(&mut self.bronze, bearing, hub, 0.39, gold())?;
            for j in BOTH {
                let edge = bearing + Z * j * 2.;
                beam(&mut self.bronze, bearing, edge, 0.32, gold())?;
                beam(&mut self.bronze, edge, hub + Z * j * 1.4, 0.16, iron())?;
            }
            // One counterweight has sunk further than its twin.
            let weight = X * (k * 11.6) + Y * (12. + k * 4.);
            beam(
                &mut self.bronze,
                weight,
                X * (k * 11.6) + Y * 28.,
                0.12,
                iron(),
            )?;
            rib(
                &mut self.bronze,
                [
                    (weight - Y * 2., 0.4),
                    (weight - Y, 1.1),
                    (weight + Y, 1.1),
                    (weight + Y * 2., 0.3),
                ],
                gold(),
            )?;
            self.crystal(weight - Y * 2.7, 0.65, cold())?;
            self.lamps.push((weight + Z * 2., cold(), 6., 12.));
        }
        beam(
            &mut self.bronze,
            -X * 14. + Y * 28.,
            X * 14. + Y * 28.,
            0.47,
            gold(),
        )?;
        beam(&mut self.bronze, hub - Z * 2., hub + Z * 2., 1.4, iron())?;
        for k in BOTH {
            let face = hub + Z * k * 1.1;
            for r in [2., 8., 9.5] {
                hoop(&mut self.bronze, face, X, Y, r, 0.21, gold())?;
            }
            hoop(&mut self.light, face + Z * k * 0.2, X, Y, 8., 0.055, cold())?;
            jewel(&mut self.light, hub + Z * k * 2.1, 0.88, warm())?;
            self.lamps.push((hub + Z * k * 3.5, warm(), 9., 20.));
        }
        for i in 0..24 {
            let a = TAU * (i as f32 + 0.25) / 24.;
            let radial = X * a.cos() + Y * a.sin();
            let tangent = Y * a.cos() - X * a.sin();
            let p = hub + radial * 9.5;
            beam(&mut self.bronze, p - Z * 1.3, p + Z * 1.3, 0.16, gold())?;
            if i % 2 == 0 {
                for k in BOTH {
                    let o = hub + Z * k * 1.1;
                    beam(
                        &mut self.bronze,
                        o + radial,
                        o + radial * 8. + tangent * 0.85,
                        0.18,
                        gold(),
                    )?;
                }
            }
            // Open scoops aligned to the rim, with a bright lip on every third.
            for k in BOTH {
                // Two centimetres proud of the rim hoop's face.
                let lip = p + Z * k * 0.97;
                beam(
                    &mut self.enamel,
                    lip,
                    lip - radial * 1.5 + tangent * 0.75,
                    0.51,
                    teal(),
                )?;
            }
            if i % 3 == 0 {
                jewel(&mut self.light, p + radial * 0.3, 0.32, warm())?;
            }
        }
        Ok(())
    }

    pub(super) fn rail(&mut self) -> EngineResult<()> {
        self.stops.push((Y * 0.63, Vec3::new(8., 0.66, 0.19)));
        for i in -4i32..=4 {
            let p = X * (2. * i as f32);
            beam(&mut self.bronze, p - Y * 0.3, p + Y * 1.26, 0.13, iron())?;
            if i.abs() == 2 {
                jewel(&mut self.light, p + Y * 1.37, 0.19, warm())?;
                self.lamps.push((p + Y * 1.6, warm(), 2., 6.));
            }
        }
        for h in [0.36, 1.18] {
            beam(
                &mut self.bronze,
                -X * 8. + Y * h,
                X * 8. + Y * h,
                0.11,
                gold(),
            )?;
        }
        Ok(())
    }
}
