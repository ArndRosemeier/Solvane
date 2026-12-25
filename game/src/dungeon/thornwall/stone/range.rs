//! What the fire left inside the servants' range: their hall with the table
//! laid for the last dinner and the bells of the house over it, and the room
//! where they slept.
use super::*;
use Vec3 as V;

/// The wall between the two rooms, and the middle of its doorway.
const BETWEEN: f32 = -52.;
const DOOR_V: f32 = 73.2;

const fn at(u: f32, h: f32, v: f32) -> V {
    V::new(u, RISE + h, v)
}

/// Where a thing's own +u points once it is turned by `yaw`.
fn turned(yaw: f32) -> Vec2 {
    engine::flat::Turn::deg(yaw).to_world([1., 0.]).into()
}

fn char_black() -> Color {
    rgb(44, 38, 34)
}

fn shade(c: Color, by: f32) -> Color {
    let part = |x: u8| (f32::from(x) * by).clamp(0., 255.) as u8;
    let [r, g, b, _] = c.to_srgba8();
    rgb(part(r), part(g), part(b))
}

impl Builder {
    pub(super) fn range_rooms(&mut self) -> EngineResult<()> {
        self.between()?;
        self.hearth()?;
        self.long_table()?;
        self.bells()?;
        for (i, u) in [-49.4, -46.6, -43.8, -41.].into_iter().enumerate() {
            self.bedstead(at(u, 0., 77.9), i)?;
        }
        for (i, (u, v)) in [(-50.6, 75.6), (-40.2, 75.4), (-39.6, 72.)]
            .into_iter()
            .enumerate()
        {
            self.chest(at(u, 0., v), 25. * i as f32 - 20.)?;
        }
        // What came down of the upper floor: joists leant from the walls
        // and boards over them.
        for (a, b) in [
            (at(-64.6, 3.4, 79.4), at(-62.9, 0.1, 77.4)),
            (at(-54.2, 3.7, 79.4), at(-55.2, 0.1, 77.7)),
            (at(-47.8, 3.6, 70.6), at(-48.9, 0.08, 73.9)),
            (at(-39.2, 3.5, 70.6), at(-41.9, 0.08, 72.6)),
        ] {
            beam(&mut self.trim, a, b, 0.22, char_black())?;
        }
        for (u, v, n) in [
            (-63.4, 78.2, 9),
            (-54.9, 78.2, 7),
            (-48.4, 74.4, 10),
            (-41.4, 73.2, 8),
        ] {
            self.fallen_boards(at(u, 0., v), n)?;
        }
        Ok(())
    }

    /// The cross wall, open where the door was.
    fn between(&mut self) -> EngineResult<()> {
        let ([_, _], [v0, v1]) = SERVANTS;
        let base = RISE - 0.5;
        let (from, to) = (v0 + 0.35, v1 - 0.35);
        for (a, b, h, top) in [
            (from, DOOR_V - 1.2, 0., 5.5),
            (DOOR_V - 1.2, DOOR_V + 1.2, 3.3, 2.2),
            (DOOR_V + 1.2, to, 0., 5.5),
        ] {
            self.wall(
                [BETWEEN, base + h, (a + b) * 0.5],
                [b - a, top, 0.7],
                90.,
                0.5,
            )?;
        }
        Ok(())
    }

    /// The kitchen fire at the end of the hall, big enough to stand in.
    fn hearth(&mut self) -> EngineResult<()> {
        let u = SERVANTS.0[0] + 0.95;
        for k in [-1f32, 1.] {
            self.wall([u, RISE - 0.3, 75. + k * 1.7], [1.2, 2.3, 0.7], 0., 0.)?;
        }
        self.wall([u, RISE + 2., 75.], [4.3, 0.55, 1.2], 90., 0.)?;
        self.wall([u - 0.1, RISE + 2.55, 75.], [3., 2.4, 0.95], 90., 0.6)?;
        // A crane over the ashes, and the pot that is still on it.
        let post = at(u + 0.3, 0., 73.75);
        beam(&mut self.iron, post, post + V::Y * 1.75, 0.07, iron())?;
        let arm = post + V::new(0.1, 1.65, 1.35);
        beam(&mut self.iron, post + V::Y * 1.65, arm, 0.06, iron())?;
        beam(
            &mut self.iron,
            post + V::Y * 1.1,
            post.lerp(arm, 0.55) + V::Y * 0.75,
            0.04,
            iron(),
        )?;
        beam(&mut self.iron, arm, arm - V::Y * 0.62, 0.03, iron())?;
        let pot = arm - V::Y * 1.2;
        self.pot(pot, 0.34)?;
        for i in 0..7 {
            let a = i as f32 * 2.4;
            let p = at(u + 0.15 + 0.3 * a.sin(), 0.07, 75. + 0.7 * a.cos());
            beam(
                &mut self.trim,
                p,
                p + V::new(0.5 * (a * 1.7).cos(), 0.06, 0.5 * (a * 1.7).sin()),
                0.12,
                char_black(),
            )?;
        }
        Ok(())
    }

    /// A round-bellied iron pot on its three feet.
    fn pot(&mut self, foot: V, r: f32) -> EngineResult<()> {
        let rings = [
            (0., 0.3),
            (0.12, 0.72),
            (0.4, 1.),
            (0.8, 0.95),
            (1.05, 0.76),
            (1.12, 0.84),
            (1.16, 0.84),
        ];
        for pair in rings.windows(2) {
            for i in 0..12 {
                let turn = |i: usize| {
                    let a = std::f32::consts::TAU * i as f32 / 12.;
                    V::new(a.cos(), 0., a.sin())
                };
                let p = |(h, w): (f32, f32), i: usize| foot + turn(i) * (w * r) + V::Y * (h * r);
                let ids = [
                    p(pair[0], i),
                    p(pair[1], i),
                    p(pair[1], i + 1),
                    p(pair[0], i + 1),
                ]
                .map(|q| self.iron.add_point(q));
                let [a, b, c, d] = ids;
                let ids = [a?, b?, c?, d?];
                for id in ids {
                    self.iron.set_point_color(id, iron())?;
                }
                self.iron.add_quad(ids[0], ids[1], ids[2], ids[3])?;
            }
        }
        Ok(())
    }

    /// Eleven places laid, the benches pushed back in a hurry.
    fn long_table(&mut self) -> EngineResult<()> {
        let (from, to, v) = (-62.6, -55.6, 76.);
        for i in 0..5 {
            let c = shade(oak(), self.rng.range(0.7, 1.15));
            let z = v - 0.44 + 0.22 * i as f32;
            let (a, b) = (
                from + self.rng.range(-0.08, 0.08),
                to + self.rng.range(-0.08, 0.08),
            );
            self.board(
                [(a + b) * 0.5, 0.78, z],
                [(b - a) * 0.5, 0.03, 0.105],
                0.,
                c,
            )?;
        }
        for u in [from + 0.7, (from + to) * 0.5, to - 0.7] {
            for k in [-1f32, 1.] {
                beam(
                    &mut self.trim,
                    at(u, 0., v + 0.42 * k),
                    at(u, 0.76, v + 0.26 * k),
                    0.1,
                    oak(),
                )?;
            }
            beam(
                &mut self.trim,
                at(u, 0.3, v - 0.36),
                at(u, 0.3, v + 0.36),
                0.07,
                oak(),
            )?;
        }
        self.solid(
            [(from + to) * 0.5, 0.4, v],
            [(to - from) * 0.5, 0.4, 0.55],
            0.,
        );
        for (u, z, yaw, long) in [
            (-60.8, v - 1.05, 4., 1.5),
            (-57.2, v - 1.35, -17., 1.5),
            (-59., v + 1.05, 0., 3.),
        ] {
            self.board([u, 0.44, z], [long, 0.03, 0.16], yaw, shade(oak(), 0.85))?;
            for k in [-0.8f32, 0.8] {
                let d = turned(yaw) * long * k;
                self.board(
                    [u + d.x, 0.21, z + d.y],
                    [0.04, 0.21, 0.14],
                    yaw,
                    shade(oak(), 0.7),
                )?;
            }
        }
        let pewter = rgb(150, 150, 146);
        for i in 0..11 {
            let k = if i % 2 == 0 { -1. } else { 1. };
            let u = from + 0.5 + 0.6 * i as f32;
            let p = at(u, 0.815, v + 0.3 * k);
            self.disc(p, 0.13, 0.02, pewter)?;
            let cup = p + V::new(0.2, 0., -0.06 * k);
            if i % 4 == 3 {
                beam(
                    &mut self.bronze,
                    cup + V::Y * 0.03,
                    cup + V::new(0.1, 0.03, 0.03),
                    0.065,
                    pewter,
                )?;
            } else {
                beam(&mut self.bronze, cup, cup + V::Y * 0.11, 0.065, pewter)?;
            }
        }
        Ok(())
    }

    /// The bells of the house in a row over the door, one for every room.
    /// The last one has been pulled so hard that it hangs by its spring.
    fn bells(&mut self) -> EngineResult<()> {
        let u = BETWEEN - 0.35;
        let brass = rgb(168, 128, 62);
        self.board(
            [u - 0.05, 2.75, 76.7],
            [0.04, 0.14, 2.1],
            0.,
            shade(oak(), 0.8),
        )?;
        for i in 0..8 {
            let v = 75. + 0.48 * i as f32;
            let low = if i == 7 { 0.3 } else { 0. };
            let top = at(u - 0.12, 2.8, v);
            let end = top + V::new(-0.16, 0.06 - low * 0.6, 0.02);
            beam(&mut self.iron, top, end, 0.02, iron())?;
            beam(&mut self.iron, end, end - V::Y * 0.1, 0.02, iron())?;
            for (h, r) in [(0.14, 0.03), (0.18, 0.05), (0.22, 0.062), (0.26, 0.078)] {
                self.disc(end - V::Y * h, r, 0.042, shade(brass, 1.15 - h))?;
            }
        }
        Ok(())
    }

    /// An iron bedstead, its boards through and its straw on the floor.
    fn bedstead(&mut self, p: V, n: usize) -> EngineResult<()> {
        let (half, long) = (0.52, 2.);
        for (z, high) in [(0., 0.72), (long, 1.1)] {
            for k in [-1f32, 1.] {
                let foot = p + V::new(k * half, 0., z - 1.);
                beam(&mut self.iron, foot, foot + V::Y * high, 0.055, rust())?;
            }
            for h in [0.42, high - 0.04] {
                let mid = p + V::new(0., h, z - 1.);
                beam(
                    &mut self.iron,
                    mid - V::X * half,
                    mid + V::X * half,
                    0.04,
                    rust(),
                )?;
            }
            for i in 1..5 {
                let foot = p + V::new(half * (0.4 * i as f32 - 1.), 0.42, z - 1.);
                beam(
                    &mut self.iron,
                    foot,
                    foot + V::Y * (high - 0.46),
                    0.022,
                    rust(),
                )?;
            }
        }
        for k in [-1f32, 1.] {
            let from = p + V::new(k * half, 0.4, -1.);
            beam(&mut self.iron, from, from + V::Z * long, 0.05, rust())?;
        }
        for i in 0..7 {
            if (i + n) % 5 == 2 {
                continue;
            }
            let z = -0.85 + 0.28 * i as f32;
            let drop = if (i + n) % 3 == 0 { 0.3 } else { 0. };
            let c = shade(oak(), self.rng.range(0.6, 1.));
            beam(
                &mut self.trim,
                p + V::new(-half, 0.43, z),
                p + V::new(half, 0.43 - drop, z + 0.06),
                0.05,
                c,
            )?;
        }
        self.out.solids.push((
            self.site.place(p.x, p.y + 0.3, p.z, 0.),
            V::new(half, 0.3, 1.02),
        ));
        Ok(())
    }

    /// A servant's chest: everything they owned.
    fn chest(&mut self, p: V, yaw: f32) -> EngineResult<()> {
        let along = turned(yaw);
        for i in 0..3 {
            let c = shade(oak(), self.rng.range(0.75, 1.2));
            self.board(
                [p.x, 0.08 + 0.145 * i as f32, p.z],
                [0.42, 0.07, 0.24],
                yaw,
                c,
            )?;
        }
        self.board(
            [p.x, 0.47, p.z],
            [0.45, 0.035, 0.265],
            yaw,
            shade(oak(), 0.9),
        )?;
        for k in [-0.28f32, 0.28] {
            let d = along * k;
            self.board(
                [p.x + d.x, 0.235, p.z + d.y],
                [0.025, 0.24, 0.252],
                yaw,
                rust(),
            )?;
        }
        self.solid([p.x, 0.25, p.z], [0.45, 0.25, 0.26], yaw);
        Ok(())
    }

    /// Floorboards from the storey above, one over the other.
    fn fallen_boards(&mut self, p: V, n: usize) -> EngineResult<()> {
        for i in 0..n {
            let yaw = self.rng.range(-50., 50.);
            let long = self.rng.range(0.5, 1.2);
            let c = shade(char_black(), self.rng.range(0.8, 1.7));
            let d = [self.rng.range(-1., 1.), self.rng.range(-0.8, 0.8)];
            self.board(
                [p.x + d[0], 0.03 + 0.03 * i as f32, p.z + d[1]],
                [long, 0.018, 0.1],
                yaw,
                c,
            )?;
        }
        Ok(())
    }

    /// One squared piece of wood or iron over the range's floor.
    fn board(
        &mut self,
        [u, h, v]: [f32; 3],
        half: [f32; 3],
        yaw: f32,
        c: Color,
    ) -> EngineResult<()> {
        let along = V::new(turned(yaw).x, 0., turned(yaw).y);
        crate::dungeon::add_turned_box(
            &mut self.trim,
            at(u, h, v),
            [along, V::Y, along.cross(V::Y)],
            half.into(),
            c,
        )
    }

    /// A flat round thing: a plate, the lip of a bell.
    fn disc(&mut self, p: V, r: f32, high: f32, c: Color) -> EngineResult<()> {
        let mesh = Shape::cylinder(p + V::Y * high * 0.5, V::Y, r, high, 12, c)?;
        self.bronze.append_translated(&mesh, V::ZERO)
    }

    fn solid(&mut self, [u, h, v]: [f32; 3], half: [f32; 3], yaw: f32) {
        self.out
            .solids
            .push((self.site.place(u, RISE + h, v, yaw), half.into()));
    }
}
