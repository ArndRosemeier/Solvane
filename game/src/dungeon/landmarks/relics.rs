//! Suspended fittings keep intersecting passages and the fighting floor free.
//! Local +Z follows the hall. The same casting can face any approach.
use super::*;

impl Casting {
    pub(super) fn fangs(&mut self, rift: bool) -> EngineResult<()> {
        let scale = if rift { 1. } else { 0.62 };
        let o = Y * (11.8 * scale);
        let jade = rgb(86, 250, 136);
        for k in BOTH {
            for j in -2..=2 {
                let t = j as f32;
                let tip = o + (X * k * (3.3 + t.abs()) + Z * t * 2.7 - Y * (6. - t.abs())) * scale;
                let bend = tip + (X * k * 2.8 + Y * 5.) * scale;
                spike(
                    &mut self.enamel,
                    &[
                        (bend + (X * k * 5. + Y * 15.) * scale, 2.3 * scale),
                        (bend, 1.14 * scale),
                        (tip + (X * k * 1.6 + Y * 1.8) * scale, 0.65 * scale),
                        (tip, 0.03),
                    ],
                    (j + 9) as u64,
                    rgb(68, 131, 84),
                )?;
                jewel(&mut self.light, bend - X * k * scale, 0.34 * scale, jade)?;
                hoop(
                    &mut self.bronze,
                    bend,
                    X,
                    Z,
                    1.2 * scale,
                    0.22 * scale,
                    gold(),
                )?;
            }
        }
        let glow = if rift { rgb(226, 95, 255) } else { jade };
        for i in 0..3 {
            let r = (4.4 - i as f32 * 0.52) * scale;
            hoop(&mut self.bronze, o, X, Y, r, 0.24 * scale, gold())?;
            hoop(
                &mut self.light,
                o,
                X,
                Y,
                r - 0.18 * scale,
                0.054 * scale,
                glow,
            )?;
        }
        for i in 0..24 {
            let t = TAU * i as f32 / 24.;
            let a = X * t.sin() + Y * t.cos();
            // The two level ones reach into the fangs that hold the rings.
            let far = match i {
                6 | 18 => 7.,
                i if i % 3 == 0 => 6.,
                _ => 5.,
            };
            // Four of them run on inward and hold the inner rings.
            let near = if i % 6 == 0 { 3.25 } else { 4.4 };
            beam(
                &mut self.bronze,
                o + a * scale * near,
                o + a * scale * far,
                0.24 * scale,
                gold(),
            )?;
        }
        if rift {
            rib(
                &mut self.light,
                [
                    (o + Y * 4., 0.04),
                    (o - X * 0.62 + Y, 0.48),
                    (o + X * 0.53, 0.18),
                    (o - Y * 4., 0.025),
                ],
                glow,
            )?;
        }
        self.lamps.push((o * 0.48, glow, 4., 14.));
        Ok(())
    }

    pub(super) fn mirrors(&mut self) -> EngineResult<()> {
        for i in 0..12 {
            let a = TAU * i as f32 / 12.;
            let d = X * a.cos() + Z * a.sin();
            let c = Y * (9. + (3. * a).cos() * 1.25) + d * 9.;
            let side = X * a.sin() - Z * a.cos();
            let axis = (Y + d * 0.28).normalize();
            let p = c + axis * 4.;
            beam(&mut self.bronze, p, p + Y * 18., 0.17, iron())?;
            rib(
                &mut self.lens,
                [(c - axis * 4., 0.025), (c, 1.42), (p, 0.025)],
                rgb(108, 192, 209),
            )?;
            for k in BOTH {
                let v = c + side * k * 1.84;
                for u in BOTH {
                    beam(&mut self.bronze, v, c + axis * u * 4., 0.16, gold())?;
                }
            }
            jewel(&mut self.light, c - d * 1.45, 0.39, cold())?;
        }
        hoop(&mut self.bronze, Y * 14., X, Z, 10.2, 0.28, gold())?;
        self.lamps.push((Y * 6., cold(), 4., 16.));
        Ok(())
    }

    pub(super) fn standard(&mut self, throne: bool) -> EngineResult<()> {
        let h = if throne { 14. } else { 10. };
        let blue = rgb(107, 189, 255);
        for k in BOTH {
            for j in -1..=1 {
                let p = X * k * h * 0.73 + Z * (j as f32 * h * 0.64);
                let top = p + Y * h;
                beam(&mut self.stone, top, top + Y * 15., 2.4, rgb(85, 92, 118))?;
                beam(
                    &mut self.bronze,
                    top - X * 1.82,
                    top + X * 1.82,
                    0.34,
                    gold(),
                )?;
                self.banner(top, 0., 2.4, rgb(47, 74, 130))?;
                jewel(&mut self.light, top - Z * 0.61, 0.5, blue)?;
            }
        }
        if throne {
            self.high_seat(blue)?;
        }
        self.lamps.push((Y * 5., blue, 4., 14.));
        Ok(())
    }

    // Behind the king, facing down the approach. Keep the centre clear even
    // when the tallest giant swings overhead. The two piers carry the lintel.
    fn high_seat(&mut self, blue: Color) -> EngineResult<()> {
        let back = Z * 13.;
        let lintel = back + Y * 14.;
        for k in BOTH {
            let foot = back + X * k * 9.;
            self.pier(foot, 14., 2.45)?;
            let shoulder = foot + Y * 14.;
            self.crystal(shoulder, 1.65, blue)?;
            let hung = shoulder - Z * 2.18 - Y * 0.9;
            self.banner(hung, -2.18, 2.7, rgb(41, 65, 113))?;
            for j in 0..3 {
                let p = shoulder - Y * (4. + j as f32 * 0.86);
                beam(
                    &mut self.bronze,
                    p,
                    lintel + X * k * (5. - j as f32 * 0.86),
                    0.43,
                    gold(),
                )?;
            }
            self.lamps.push((foot - Z * 2.8 + Y * 6., blue, 6., 12.));
        }
        beam(
            &mut self.bronze,
            lintel - X * 11.,
            lintel + X * 11.,
            1.,
            gold(),
        )?;
        for i in -4..=4 {
            let p = lintel + X * (i as f32 * 1.28);
            let tip = p + Y * (8. - (i as f32).abs() * 1.36);
            beam(&mut self.bronze, p, tip, 1.3, iron())?;
            beam(
                &mut self.light,
                p - Z * 0.68 + Y * 0.03,
                tip - Z * 0.68,
                0.11,
                blue,
            )?;
            boss(&mut self.bronze, tip, 0.82, gold())?;
        }
        let seal = back + Y * 8.6;
        for r in [4.1, 4.65] {
            hoop(&mut self.bronze, seal, X, Y, r, 0.21, gold())?;
        }
        for i in 0..24 {
            let a = TAU * i as f32 / 24.;
            let dir = X * a.cos() + Y * a.sin();
            beam(
                &mut self.light,
                seal + dir * 4.1,
                seal + dir * 4.65,
                0.14,
                blue,
            )?;
        }
        beam(&mut self.bronze, seal + Y * 4.6, lintel, 0.62, gold())?;
        Ok(())
    }

    pub(super) fn spines(&mut self, hoard: bool) -> EngineResult<()> {
        let scale = if hoard { 1. } else { 0.72 };
        let glow = if hoard { warm() } else { rgb(147, 154, 255) };
        for k in BOTH {
            for i in -3..=3 {
                let z = i as f32 * 4.;
                let o = Z * z + X * k * (15. - z.abs() * 0.32);
                let tip = (o - X * k * 6. + Y * (7. + z.abs() * 0.45)) * scale;
                let mid = (o + Y * 15.) * scale;
                spike(
                    &mut self.enamel,
                    &[
                        (tip, 0.05),
                        (mid, 2.25 * scale),
                        ((o + X * k * 8. + Y * 33.) * scale, 4. * scale),
                    ],
                    (i + 9) as u64,
                    rgb(92, 88, 112),
                )?;
                beam(&mut self.light, tip, mid - X * k * 2.23 * scale, 0.11, glow)?;
                boss(&mut self.bronze, tip, 0.17, gold())?;
                if hoard {
                    hoop(&mut self.bronze, mid, X, Z, 2.31, 0.3, gold())?;
                    for j in 0..4 {
                        let p = tip - Y * (0.62 + j as f32 * 0.67);
                        hoop(
                            &mut self.bronze,
                            p,
                            if j % 2 == 0 { X } else { Z },
                            Y,
                            0.38,
                            0.084,
                            gold(),
                        )?;
                    }
                }
            }
            self.lamps.push((X * k * 7. + Y * 5., glow, 5., 15.));
        }
        Ok(())
    }
}
