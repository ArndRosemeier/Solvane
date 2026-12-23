//! Open galleries around the passage. Keep the two writing desks against
//! the outer walls and hang the lights beside, never in, the sight line.
use super::*;

impl Embassy<'_> {
    pub(super) fn hall(&mut self) -> EngineResult<()> {
        self.paving()?;
        self.destination_board()?;
        let d = self.w.dye;
        // The wall ends inside the slab that lies on it.
        let wall = EAVE - 0.05;
        self.masonry(v(0., wall * 0.5, 2.15), v(10.3, wall, 0.52), d.stone)?;
        self.masonry(v(0., EAVE - 0.1, -1.32), v(10.7, 0.2, 8.26), d.shadow)?;
        // A held-open arch, independent of the portal's visibility or animation.
        let radius = 1.65;
        let spring = 3.32;
        self.w.arch(v(0., spring, -0.34), radius, 0.68)?;
        self.solid(v(0., spring + 1.53, 0.), v(4.5, 0.96, 0.68));
        for s in SIDES {
            let foot = V::X * s * (radius + 0.32);
            self.w.pier(foot, 0.68, spring)?;
            self.solid(foot + V::Y * spring * 0.5, v(0.68, spring, 0.68));
            self.gallery(s)?;
            self.panes(s)?;
            self.desk(s)?;
            self.lamp(v(3.43 * s, 3.13, FRONT))?;
            // Bind the inner arch to the ceiling and carry the trim to the rear.
            for x in [1.32, 3.43] {
                self.wood
                    .add_box(v(s * x, EAVE - 0.31, -1.41), v(0.18, 0.29, 7.45), d.shadow)?;
            }
        }
        Ok(())
    }

    fn paving(&mut self) -> EngineResult<()> {
        let d = self.w.dye;
        // A single walking plane over the joints in the flags. Station feet
        // include the 12 cm rise from the cleared ground to the threshold.
        let center = v(0., -0.17, -1.5);
        let size = v(12., 0.34, 8.6);
        self.solid(center, size);
        self.w.cut.add_box(center - V::Y * 0.055, size, d.shadow)?;
        for i in 0..10 {
            for j in 0..8 {
                let p = v(i as f32 * 1.2 - 5.4, -0.031, j as f32 * 1.075 - 5.2625);
                let tint = d.stone.lerp(d.ash, ((i * 3 + j * 7) % 9) as f32 * 0.08);
                self.w.cut.add_box(p, v(1.187, 0.062, 1.063), tint)?;
            }
        }
        for s in SIDES {
            let rail = v(s * 1.37, 0.004, -2.91);
            self.w.cut.add_box(rail, v(0.22, 0.014, 5.76), d.cloth)?;
            for edge in SIDES {
                self.w.metal.add_box(
                    rail + V::X * edge * 0.12,
                    v(0.035, 0.026, 5.775),
                    d.bronze,
                )?;
            }
            for i in 0..8 {
                let p = rail + v(0., 0.01, 2.53 - i as f32 * 0.72);
                taper(
                    &mut self.w.metal,
                    p,
                    p + V::Y * 0.008,
                    0.072,
                    0.066,
                    d.bronze,
                    4,
                )?;
            }
        }
        Ok(())
    }

    // Paired lights over each desk. The same leaded panes face the street
    // behind the house, with the masonry between carrying the roof.
    fn panes(&mut self, s: f32) -> EngineResult<()> {
        let d = self.w.dye;
        for side in SIDES {
            let at = |x: f32, y: f32, depth: f32| v(3.21 * s + x, y, 2.15 + side * (0.26 + depth));
            for x in [-0.42, 0.42] {
                let p = at(x, 2.83, 0.031);
                self.wood.add_box(p, v(0.82, 2.73, 0.11), d.shadow)?;
                let light = at(x, 2.83, 0.091);
                self.w.light.add_box(light, v(0.55, 2.36, 0.029), d.light)?;
                for y in [2.28, 3.38] {
                    self.w.sigil(at(x, y, 0.13), 0.47)?;
                }
                for y in [2.28, 2.83, 3.38] {
                    self.wood
                        .add_box(at(x, y, 0.11), v(0.72, 0.053, 0.054), d.shadow)?;
                }
            }
            for y in [1.43, 4.23] {
                block(
                    &mut self.w.cut,
                    at(0., y, 0.04),
                    v(2.16, 0.18, 0.34),
                    0.06,
                    d.ash,
                )?;
            }
        }
        Ok(())
    }

    fn gallery(&mut self, s: f32) -> EngineResult<()> {
        let d = self.w.dye;
        let post = v(s * POST, 0., FRONT);
        let width = 1.38;
        let h = EAVE - 0.18;
        if self.house == House::Canopy {
            for k in SIDES {
                rib(
                    &mut self.wood,
                    [
                        (post + V::X * k * 0.35, 0.42),
                        (post + v(-0.15 * k, 1.65, 0.3 * k), 0.36),
                        (post + v(-0.33 * k, 3.42, 0.), 0.27),
                        (post + v(0.88 * k, h, 0.), 0.22),
                    ],
                    d.stone,
                )?;
            }
        } else {
            self.w.pier(post, width, h)?;
        }
        self.solid(post + V::Y * h * 0.5, v(width, h, width));
        self.masonry(v(POST * s, 0.48, -0.84), v(0.64, 0.96, 5.52), d.stone)?;
        self.masonry(v(POST * s, 3.15, 0.93), v(0.79, 4.42, 0.79), d.shadow)?;
        self.wood.add_box(
            v(POST * s, EAVE - 0.22, -1.32),
            v(0.78, 0.31, 8.18),
            d.shadow,
        )?;
        let rod = post + v(0., h - 0.22, -0.83);
        for dx in SIDES {
            let p = rod + V::X * dx * 0.41;
            beam(&mut self.w.metal, p, p + V::Z * 0.54, 0.067, d.bronze)?;
        }
        self.w.standard(rod, 1.16, 2.89)?;
        for z in [FRONT, 0.93] {
            let a = v(POST * s, h - 1.61, z);
            rib(
                &mut self.wood,
                [
                    (a, 0.19),
                    (a + v(-s * 0.91, 1.04, 0.), 0.15),
                    (a + v(-s * 2.31, 1.64, 0.), 0.13),
                ],
                d.shadow,
            )?;
        }
        for i in 0..5 {
            let p = v(s * POST, 0.96, -3.55 + i as f32 * 0.85);
            beam(&mut self.wood, p, p + v(0., 0.54, 0.425), 0.074, d.shadow)?;
            beam(
                &mut self.wood,
                p + V::Z * 0.85,
                p + v(0., 0.54, 0.425),
                0.074,
                d.shadow,
            )?;
        }
        self.wood
            .add_box(v(s * POST, 1.5, -1.43), v(0.18, 0.12, 4.34), d.shadow)?;
        self.solid(v(s * POST, 1.26, -1.43), v(0.18, 0.6, 4.34));
        Ok(())
    }

    fn lamp(&mut self, p: V) -> EngineResult<()> {
        let d = self.w.dye;
        beam(&mut self.w.metal, p, p.with_y(EAVE - 0.31), 0.041, d.bronze)?;
        taper(
            &mut self.w.light,
            p - V::Y * 0.43,
            p + V::Y * 0.32,
            0.14,
            0.26,
            d.light,
            6,
        )?;
        for i in 0..6 {
            let a = std::f32::consts::TAU * i as f32 / 6.;
            let dir = v(a.cos(), 0., a.sin());
            beam(
                &mut self.w.metal,
                p + dir * 0.15 - V::Y * 0.44,
                p + dir * 0.28 + V::Y * 0.33,
                0.036,
                d.bronze,
            )?;
        }
        for (y, a, b) in [(-0.61, 0.04, 0.2), (0.32, 0.35, 0.065)] {
            taper(
                &mut self.w.metal,
                p + V::Y * y,
                p + V::Y * (y + 0.19),
                a,
                b,
                d.bronze,
                6,
            )?;
        }
        let world = self.at.to_matrix().transform_point3(p);
        self.art.fixtures.push((
            Lamp::point(world, d.light, 7., 8.).flicker(0.09),
            Exposure::Open,
        ));
        Ok(())
    }

    fn desk(&mut self, s: f32) -> EngineResult<()> {
        let d = self.w.dye;
        let p = v(s * 3.77, 0., -1.58);
        let size = v(1.16, 0.98, 2.18);
        self.solid(p + V::Y * 0.49, size);
        self.wood
            .add_box(p + V::Y * 0.45, v(1., 0.9, 2.), d.shadow)?;
        self.wood
            .add_box(p + V::Y * 0.94, v(size.x, 0.08, size.z), d.stone)?;
        for z in [-0.62, 0., 0.62] {
            let front = p + v(-s * 0.515, 0.46, z);
            self.wood.add_box(front, v(0.047, 0.62, 0.54), d.stone)?;
            self.w
                .metal
                .add_box(front - V::X * s * 0.049, v(0.065, 0.06, 0.14), d.bronze)?;
        }
        // Unrolled papers, the brass rods at either end and a stack of dispatches.
        let letter = p + v(-0.06 * s, 0.99, -0.21);
        self.wood
            .add_box(letter, v(0.58, 0.018, 0.69), rgb(247, 215, 161))?;
        if s > 0. {
            self.dispatch(letter)?;
        }
        for end in SIDES {
            let a = letter + V::X * end * 0.29 + V::Y * 0.042;
            taper(
                &mut self.w.metal,
                a - V::Z * 0.39,
                a + V::Z * 0.39,
                0.052,
                0.052,
                d.bronze,
                8,
            )?;
        }
        for i in 0..4 {
            let book = p + v(
                s * 0.1,
                1.026 + 0.092 * i as f32,
                0.58 + 0.025 * (i % 2) as f32,
            );
            let tint = if i % 2 == 0 { d.cloth } else { d.shadow };
            self.wood.add_box(book, v(0.5, 0.092, 0.62), tint)?;
            self.w
                .fine
                .add_box(book - V::X * s * 0.249, v(0.016, 0.048, 0.19), d.bronze)?;
        }
        Ok(())
    }
}
