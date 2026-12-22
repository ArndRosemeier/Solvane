//! House the light source in the material of each district. Place only
//! the nearby light in the scene, using the town's normal sleep rules.
use super::super::Exposure;
use super::*;

impl Works<'_> {
    pub(super) fn illuminate(&mut self, p: Vec3, colour: Color, power: f32, reach: f32) {
        let vaulted = self.site.style != Style::Moot && p.z >= RUN;
        let exposure = if vaulted {
            Exposure::Sheltered
        } else {
            Exposure::Open
        };
        let flicker = match self.site.style {
            Style::Underroots => 0.,
            Style::Forge => 0.13,
            Style::Moot => 0.26,
        };
        let pos = self.at.to_matrix().transform_point3(p);
        let lamp = Lamp::point(pos, colour, power, reach).flicker(flicker);
        self.art.fixtures.push((lamp, exposure));
    }

    pub(super) fn lamp(&mut self, p: Vec3, c: Color) -> EngineResult<()> {
        self.illuminate(p, c, 8., 12.);
        let y = Vec3::Y;
        let bronze = rgb(172, 115, 58);
        let iron = rgb(58, 50, 53);
        match self.site.style {
            Style::Forge => {
                let size = v(1.48, 0.23, 1.48);
                for s in SIDES {
                    self.metal.add_box(p + y * s * 0.79, size, bronze)?;
                    for z in SIDES {
                        self.metal.add_box(
                            p + v(s * 0.49, 0., z * 0.49),
                            v(0.18, 1.6, 0.18),
                            iron,
                        )?;
                    }
                }
                self.lights.add_box(p, v(0.89, 1.43, 0.89), c)?;
                self.metal.add_box(p, v(1.12, 0.16, 1.12), bronze)?;
                taper(
                    &mut self.metal,
                    p + y * 0.88,
                    p + y * 1.26,
                    0.95,
                    0.41,
                    iron,
                    4,
                )
            }
            Style::Moot => {
                taper(&mut self.metal, p - y, p - y * 0.31, 0.41, 0.96, iron, 9)?;
                taper(
                    &mut self.metal,
                    p - y * 0.34,
                    p - y * 0.19,
                    1.,
                    1.,
                    bronze,
                    9,
                )?;
                taper(
                    &mut self.lights,
                    p - y * 0.2,
                    p + y * 0.36,
                    0.75,
                    0.39,
                    c,
                    9,
                )?;
                for i in 0..6 {
                    let a = TAU * i as f32 / 6.;
                    let d = v(a.sin(), 0., a.cos());
                    taper(
                        &mut self.carved,
                        p + d * 0.78 - y * 0.38,
                        p + d * 0.47 + y * 0.83,
                        0.16,
                        0.038,
                        rgb(205, 169, 119),
                        5,
                    )?;
                }
                Ok(())
            }
            Style::Underroots => {
                let silver = rgb(172, 151, 185);
                for s in SIDES {
                    let tip = p + y * s * 0.92;
                    taper(&mut self.lights, p, tip, 0.42, 0.09, c, 6)?;
                    taper(
                        &mut self.metal,
                        p + y * s * 0.74,
                        tip + y * s * 0.12,
                        0.32,
                        0.11,
                        silver,
                        6,
                    )?;
                    for d in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
                        beam(&mut self.metal, p + d * 0.81, tip, 0.088, silver)?;
                    }
                }
                Ok(())
            }
        }
    }
}

impl Works<'_> {
    /// A roof readable across the square. Shield, scales and star mark the
    /// hall, market and sanctuary regardless of which culture built them.
    pub(super) fn awning(
        &mut self,
        p: Vec3,
        out: Vec3,
        side: Vec3,
        trim: Color,
        kind: solvane_areas::world::VenueKind,
    ) -> EngineResult<()> {
        use solvane_areas::world::VenueKind;
        let (cover, peak) = match self.site.style {
            Style::Forge => (rgb(34, 66, 117), 1.6),
            Style::Moot => (rgb(132, 43, 21), 2.2),
            Style::Underroots => (rgb(69, 37, 86), 3.),
        };
        let y = Vec3::Y;
        let ridge = p + y * peak;
        let back = out * -0.85;
        let front = out * 3.62;
        for s in SIDES {
            let eave = p + side * s * 3.86;
            let surface = [eave + back, eave + front, ridge + front, ridge + back];
            let normal = (ridge - eave).cross(out).normalize();
            for d in SIDES {
                quad(&mut self.wood, &Mat4::IDENTITY, surface, normal * d, cover)?;
            }
            beam(&mut self.metal, eave + back, eave + front, 0.19, trim)?;
            beam(&mut self.metal, eave + front, ridge + front, 0.29, trim)?;
            beam(&mut self.wood, p + front, eave + front, 0.37, cover)?;
        }
        beam(&mut self.metal, ridge + back, ridge + front, 0.22, trim)?;
        let centre = p + front + out * 0.28 + y * 0.42;
        taper(
            &mut self.metal,
            centre - out * 0.28,
            centre,
            1.3,
            1.24,
            trim,
            8,
        )?;
        taper(
            &mut self.wood,
            centre,
            centre + out * 0.09,
            1.06,
            1.06,
            cover,
            8,
        )?;
        let glyph = |x, f| centre + side * x + y * f + out * 0.16;
        let mut line = |a, t| beam(&mut self.metal, a, t, 0.13, trim);
        for s in SIDES {
            match kind {
                VenueKind::Market => {
                    line(glyph(0., 0.42), glyph(s * 0.6, 0.42))?;
                    line(glyph(s * 0.6, 0.42), glyph(s * 0.6, -0.27))?;
                    line(glyph(s * 0.33, -0.27), glyph(s * 0.87, -0.27))?;
                }
                VenueKind::Temple => {
                    line(glyph(0., 0.), glyph(s * 0.88, 0.))?;
                    line(glyph(0., 0.), glyph(s * 0.49, 0.49))?;
                    line(glyph(0., 0.), glyph(s * 0.49, -0.49))?;
                }
                _ => {
                    line(glyph(0., 0.56), glyph(s * 0.6, 0.56))?;
                    line(glyph(s * 0.6, 0.56), glyph(s * 0.6, -0.17))?;
                    line(glyph(s * 0.6, -0.17), glyph(0., -0.78))?;
                }
            }
        }
        line(glyph(0., -0.77), glyph(0., 0.82))
    }
}
