//! Read the skyline before the standards. Each roof bears on the same pair
//! of galleries, and the same cut of the rafters carries the front and back.
use super::*;

impl Embassy<'_> {
    pub(super) fn crown(&mut self) -> EngineResult<()> {
        use House::*;
        let d = self.w.dye;
        match self.house {
            Forge | Moot => self.hold(),
            Harbour => {
                self.pitch(2.4, 1., 0., rgb(69, 89, 113))?;
                for s in SIDES {
                    let p = v(s * POST, EAVE, FRONT);
                    taper(&mut self.w.cut, p, p + V::Y * 1.98, 0.9, 0.73, d.ash, 10)?;
                    for h in [1.32, 1.92] {
                        taper(
                            &mut self.w.metal,
                            p + V::Y * h,
                            p + V::Y * (h + 0.13),
                            0.87,
                            0.92,
                            d.bronze,
                            10,
                        )?;
                    }
                    taper(
                        &mut self.roof,
                        p + V::Y * 2.,
                        p + V::Y * 3.38,
                        1.08,
                        0.07,
                        d.cloth,
                        10,
                    )?;
                    let top = p + V::Y * 4.77;
                    beam(&mut self.w.metal, p + V::Y * 3.13, top, 0.069, d.bronze)?;
                    panel(
                        &mut self.roof,
                        [top, top - V::Y * 0.92, top + v(-s * 1.64, -0.5, 0.2)],
                        d.cloth,
                    )?;
                }
                Ok(())
            }
            March => {
                self.pitch(5.2, 1., 0., rgb(107, 69, 47))?;
                // Crossed ridge ends and deep king posts on both gables.
                for z in [-5.45, 2.81] {
                    let top = v(0., EAVE + 5.2, z);
                    beam(&mut self.wood, v(0., EAVE, z), top, 0.27, d.shadow)?;
                    beam(
                        &mut self.wood,
                        v(-5.45, EAVE, z),
                        v(5.45, EAVE, z),
                        0.28,
                        d.stone,
                    )?;
                    for s in SIDES {
                        let foot = v(s * 5.45, EAVE, z);
                        beam(
                            &mut self.wood,
                            foot,
                            top + (top - foot) * 0.16,
                            0.31,
                            d.shadow,
                        )?;

                        beam(
                            &mut self.wood,
                            foot * V::new(0.55, 1., 1.),
                            top - V::Y * 1.4,
                            0.16,
                            d.shadow,
                        )?;
                    }
                }
                self.chimney(-3.71, 3.8)
            }
            Shire => {
                self.pitch(1.59, 0.56, 0., rgb(115, 145, 58))?;
                self.chimney(3.21, 3.17)?;
                self.roundel(v(0., EAVE + 0.69, -5.42), 0.65)
            }
            Ember => {
                self.pitch(3.14, 1.54, 1.67, rgb(171, 53, 40))?;
                self.wings()
            }
            Tusks => {
                self.pitch(2.5, 1.25, 0., rgb(143, 57, 35))?;
                for s in SIDES {
                    let p = v(s * 5.57, 0.35, -3.71);
                    // Its foot stands in the flags, below the side wall's.
                    self.masonry(v(s * 5.51, 0.36, -3.71), v(1.59, 0.76, 1.81), d.shadow)?;
                    self.solid(v(s * 4.93, 2.18, -4.19), v(1.81, 3.28, 1.48));
                    tusk(
                        &mut self.w.metal,
                        &mut self.w.cut,
                        Mat4::from_translation(p),
                        -s,
                        7.08,
                    )?;
                }
                let rod = v(0., EAVE + 1.98, -5.55);
                beam(&mut self.w.metal, rod, rod + V::Z * 0.29, 0.18, d.bronze)?;
                self.w.standard(rod, 1.92, 2.34)
            }
            Crown | Canopy => self.boughs(),
        }
    }

    /// The gable, ribs and gold edging all follow the tile profile. Raise
    /// just the four tips for swept eaves, leaving the middle on its beam.
    fn pitch(&mut self, rise: f32, power: f32, tip: f32, color: Color) -> EngineResult<()> {
        let d = self.w.dye;
        for s in SIDES {
            let at = |t: f32, edge: f32| {
                let up = rise * (1. - t).powf(power) + tip * t.powi(4) * edge.powi(2);
                v(s * t * 6.52, EAVE + up, -1.32 + edge * 4.12)
            };
            for i in 0..10 {
                let a = i as f32 * 0.1;
                let b = (i + 1) as f32 * 0.1;
                let shade = color.lerp(d.ash, if i % 2 == 0 { 0.076 } else { 0. });
                for j in -3..3 {
                    let u = j as f32 / 3.;
                    let w = (j + 1) as f32 / 3.;
                    sheet(
                        &mut self.roof,
                        [at(a, u), at(b, u), at(b, w), at(a, w)],
                        shade,
                    )?;
                    if i == 9 {
                        beam(&mut self.wood, at(b, u), at(b, w), 0.25, d.shadow)?;
                    }
                }
                for edge in SIDES {
                    let p = at(a, edge);
                    let q = at(b, edge);
                    let low = EAVE - 0.09;
                    sheet(
                        &mut self.wood,
                        [p, q, q.with_y(low), p.with_y(low)],
                        d.shadow,
                    )?;
                    beam(&mut self.wood, p, q, 0.24, d.stone)?;
                    let out = V::Z * edge * 0.13;
                    beam(&mut self.w.metal, p + out, q + out, 0.079, d.bronze)?;
                }
            }
            for edge in SIDES {
                let post = at(0.54, edge);
                beam(&mut self.wood, post.with_y(EAVE), post, 0.19, d.stone)?;
            }
        }
        beam(
            &mut self.w.metal,
            v(0., EAVE + rise, -5.64),
            v(0., EAVE + rise, 2.93),
            0.19,
            d.bronze,
        )
    }

    fn chimney(&mut self, x: f32, height: f32) -> EngineResult<()> {
        let n = 9;
        let h = height / n as f32;
        for i in 0..n {
            let width = if i == n - 1 { 1.16 } else { 0.94 };
            let brick = if i % 2 == 0 {
                rgb(166, 72, 43)
            } else {
                rgb(193, 95, 55)
            };
            block(
                &mut self.w.cut,
                v(x, EAVE + (i as f32 + 0.5) * h, 0.6),
                v(width, h, width),
                0.074,
                brick,
            )?;
        }
        self.w.metal.add_box(
            v(x, EAVE + height, 0.6),
            v(0.75, 0.032, 0.75),
            rgb(38, 31, 33),
        )
    }

    fn roundel(&mut self, p: V, r: f32) -> EngineResult<()> {
        let d = self.w.dye;
        taper(
            &mut self.w.metal,
            p + V::Z * 0.11,
            p - V::Z * 0.12,
            r,
            r,
            d.bronze,
            16,
        )?;
        taper(
            &mut self.w.light,
            p - V::Z * 0.12,
            p - V::Z * 0.14,
            0.85 * r,
            0.85 * r,
            d.light,
            16,
        )?;
        self.w.sigil(p - V::Z * 0.17, 0.79 * r)
    }

    fn hold(&mut self) -> EngineResult<()> {
        let d = self.w.dye;
        let forge = self.house == House::Forge;
        let n = if forge { 5 } else { 2 };
        for i in 0..n {
            let p = v(0., EAVE + i as f32 * 0.59, -1.29);
            let width = 12.02 - i as f32 * 1.62;
            let depth = 8.12 - i as f32 * 0.94;
            let tint = if i % 2 == 0 { d.stone } else { d.shadow };
            section(
                &mut self.w.cut,
                p,
                [width, depth],
                p + V::Y * 0.59,
                [width - 0.46, depth - 0.3],
                0.49,
                tint,
            )?;
            block(
                &mut self.w.metal,
                p,
                v(width + 0.09, 0.089, depth + 0.09),
                0.46,
                d.bronze,
            )?;
        }
        for s in SIDES {
            let p = v(s * POST, EAVE, FRONT);
            let top = p + V::Y * if forge { 2.17 } else { 4.14 };
            section(&mut self.w.cut, p, [1.98; 2], top, [1.28; 2], 0.37, d.stone)?;
            block(&mut self.w.metal, top, v(1.46, 0.27, 1.46), 0.28, d.bronze)?;
            if forge {
                for i in -2..=2 {
                    self.w.light.add_box(
                        p + v(i as f32 * 0.21, 1.41, -0.81),
                        v(0.072, 1.07, 0.12),
                        d.light,
                    )?;
                }
            } else {
                let badge = top - v(0., 1.41, 0.88);
                block(
                    &mut self.w.cut,
                    badge + V::Z * 0.13,
                    v(1.44, 2.15, 0.22),
                    0.09,
                    d.shadow,
                )?;
                self.w.sigil(badge, 0.91)?;
            }
        }
        if forge {
            for z in [-5.41, 2.83] {
                block(
                    &mut self.w.cut,
                    v(0., EAVE + 0.26, z + if z < 0. { 0.21 } else { -0.21 }),
                    v(6.96, 1.37, 0.4),
                    0.12,
                    d.shadow,
                )?;
                for i in -2..=2 {
                    self.w.sigil(v(i as f32 * 1.31, EAVE + 0.26, z), 0.63)?;
                }
            }
        } else {
            // The winter moot's whalebone pair rises over the dry-stone lintel.
            for s in SIDES {
                rib(
                    &mut self.w.cut,
                    [
                        (v(s * POST, EAVE + 4.18, FRONT), 0.53),
                        (v(s * 3.68, EAVE + 5.37, FRONT), 0.44),
                        (v(s * 2.24, EAVE + 6.16, FRONT), 0.27),
                        (v(s * 0.39, EAVE + 6.42, FRONT), 0.046),
                    ],
                    d.ash,
                )?;
            }
        }
        Ok(())
    }

    /// The sun between the paired gilded pinions of the Ember Terraces.
    fn wings(&mut self) -> EngineResult<()> {
        let d = self.w.dye;
        let p = v(0., EAVE + 1.29, -5.64);
        beam(&mut self.w.metal, p, p + V::Z * 0.36, 0.24, d.bronze)?;
        self.roundel(p, 0.7)?;
        for s in SIDES {
            let shoulder = p + v(s * 0.64, 0., 0.);
            let elbow = p + v(s * 2.03, 0.63, 0.08);
            let tip = p + v(s * 4.91, -0.93, 0.);
            let wing = [shoulder, elbow, tip];
            panel(&mut self.roof, wing, d.cloth)?;
            for [a, b] in [[shoulder, elbow], [elbow, tip], [tip, shoulder]] {
                beam(&mut self.w.metal, a, b, 0.092, d.bronze)?;
            }
            for i in 0..4 {
                let base = shoulder.lerp(tip, i as f32 * 0.25);
                let end = shoulder.lerp(tip, (i + 1) as f32 * 0.25);
                let claw = end + v(0.33 * s, -0.79, 0.);
                panel(&mut self.roof, [base, end, claw], d.shadow)?;
                if i != 3 {
                    beam(&mut self.w.metal, elbow, end, 0.068, d.bronze)?;
                }
                beam(&mut self.w.metal, end, claw, 0.088, d.bronze)?;
            }
            beam(&mut self.w.metal, elbow, elbow + V::Z * 0.36, 0.2, d.bronze)?;
        }
        Ok(())
    }

    fn boughs(&mut self) -> EngineResult<()> {
        let d = self.w.dye;
        let crystal = self.house == House::Crown;
        let rise = if crystal { 5.36 } else { 2.89 };
        self.pitch(rise, if crystal { 2.3 } else { 0.77 }, 0.31, d.cloth)?;
        for s in SIDES {
            let p = v(POST * s, EAVE, FRONT);
            if crystal {
                for i in 0..3 {
                    let base = p + v((i as f32 - 1.) * 0.73, 0., 0.);
                    let height = if i == 1 { 4.81 } else { 2.73 };
                    taper(
                        &mut self.w.cut,
                        base,
                        base + V::Y * height,
                        0.48,
                        0.037,
                        d.ash,
                        7,
                    )?;
                    taper(
                        &mut self.w.metal,
                        base + V::Y * height,
                        base + V::Y * (height + 0.76),
                        0.092,
                        0.012,
                        d.bronze,
                        7,
                    )?;
                }
            } else {
                for i in 0..6 {
                    let k = i as f32 / 5.;
                    let fork = p + v(s * (2.92 * k - 2.), 2.89 - (k - 0.3).abs(), -0.62);
                    rib(
                        &mut self.wood,
                        [(p, 0.29), (fork - V::Y * 0.97, 0.14), (fork, 0.061)],
                        d.stone,
                    )?;
                    for j in 0..7 {
                        let a = std::f32::consts::TAU * j as f32 / 7.;
                        let leaf = fork + v(a.sin(), 0.45 + a.cos() * 0.2, a.cos()) * 0.82;
                        let tint = if j % 2 == 0 {
                            rgb(212, 169, 40)
                        } else {
                            rgb(149, 161, 41)
                        };
                        rib(
                            &mut self.wood,
                            [(fork, 0.07), (leaf, 0.46), (leaf + V::Y * 0.49, 0.042)],
                            tint,
                        )?;
                    }
                }
            }
            rib(
                &mut self.w.metal,
                [
                    (p + v(0., -0.12, -0.75), 0.16),
                    (p + v(-1.3 * s, 0.14, -1.42), 0.13),
                    (p + v(-2.87 * s, rise * 0.46, -1.46), 0.11),
                    (v(0., EAVE + rise, -5.71), 0.072),
                ],
                d.bronze,
            )?;
        }
        Ok(())
    }
}
