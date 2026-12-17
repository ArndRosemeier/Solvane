//! A continuous loop from the rooftop still to a street receiver. Choose
//! the widest uninterrupted strip of wall before cutting the awning.
use super::super::{crown::rib, roofline::kettle};
use super::{beam, gaps, Batch, Front, HouseShape, TownBuilding, Y};
use engine::prelude::*;
use engine::settlement::building::{roof_rise, WallSide};

impl Front {
    pub(super) fn workshop(
        &self,
        b: &mut Batch,
        top: f32,
        house: &TownBuilding,
        shell: &HouseShape,
        still: bool,
    ) -> EngineResult<()> {
        let len = self.plane.len;
        let clear = (top + 0.14).max(2.42);
        if house.style.side_steps == 0 && !house.style.arcade {
            self.counter(b, shell, house.seed)?;
        }
        if !still {
            let hem = 0.14 + ((house.seed >> 4) % 4) as f32 * 0.27;
            return self.shade(b, hem, len - 0.15, clear, house.seed);
        }
        let holes = shell
            .storeys
            .iter()
            .flat_map(|level| level.walls.iter())
            .filter(|wall| wall.id == WallSide::Front)
            .flat_map(|wall| wall.opens.iter().map(|o| (o.s0 as f32, o.s1 as f32)));
        let widest = gaps(len, holes)
            .into_iter()
            .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)));
        let Some((l, r)) = widest.filter(|(l, r)| r - l > 0.63) else {
            return self.shade(b, 0.12, len - 0.12, clear, house.seed);
        };
        let x = (l + r) * 0.5;
        let radius = ((r - l) * 0.38).min(0.42);
        let half = house.hu as f32 - if house.attached { 0.34 } else { 0. };
        let (u, z) = kettle(house.seed, half, (shell.back - shell.front) as f32);
        let h = shell.top as f32 + roof_rise(house, shell.front, shell.back) as f32 + 0.69;
        let start = self.pos(u + len * 0.5, h, -z);
        let end = self.pos(x, h, 0.33);
        let turn = (start - end).normalize();
        let metal = rgb(195, 95, 45);
        let pipe = |y| self.pos(x, y, 0.33);
        rib(
            &mut b.frame,
            [
                (start, 0.14),
                (end + turn * 0.34, 0.14),
                (end + turn * 0.09 - Y * 0.1, 0.14),
                (pipe(h - 0.38), 0.14),
                (pipe(1.), 0.14),
            ],
            metal,
        )?;
        for level in &shell.storeys {
            let y = level.y1 as f32 - 0.21;
            rib(
                &mut b.frame,
                [(pipe(y), 0.181), (pipe(y + 0.13), 0.181)],
                self.body,
            )?;
            beam(&mut b.wood, pipe(y), self.pos(x, y, 0.), 0.12, self.body)?;
        }
        // Keep a stair running alongside the wall clear of the receiver.
        if house.style.side_steps == 0 {
            self.receiver(b, x, radius)?;
        } else {
            rib(
                &mut b.frame,
                [
                    (pipe(1.09), 0.14),
                    (pipe(0.86), 0.14),
                    (self.pos(x, 0.83, 0.), 0.14),
                ],
                metal,
            )?;
        }
        self.shade(b, 0.12, x - 0.23, clear, house.seed)?;
        self.shade(b, x + 0.23, len - 0.12, clear, house.seed.wrapping_add(1))
    }

    // A service hatch on the first deep sill. Keep the hardware below
    // the window and the angled braces inside its width.
    fn counter(&self, b: &mut Batch, shell: &HouseShape, seed: u32) -> EngineResult<()> {
        let front = &shell.storeys[0].walls[0];
        let Some(o) = front
            .opens
            .iter()
            .find(|o| !o.door && o.t0 > 0.74 && o.s1 - o.s0 > 0.56)
        else {
            return Ok(());
        };
        let w = (o.s1 - o.s0) as f32;
        let x = (o.s0 + o.s1) as f32 * 0.5;
        let y = o.t0 as f32 - 0.44;
        self.wall_piece(&mut b.wood, x, y, w, 0.14, 0.55, rgb(133, 76, 45))?;
        for s in [-1., 1.] {
            let pos = x + w * 0.34 * s;
            beam(
                &mut b.wood,
                self.pos(pos, (y - 0.47).max(0.06), 0.025),
                self.pos(pos, y - 0.07, 0.46),
                0.108,
                self.body,
            )?;
            self.wall_piece(&mut b.frame, pos, y, 0.075, 0.15, 0.57, self.trim)?;
        }
        let shelf = self.pos(x, y + 0.07, 0.31);
        let along = self.plane.along;
        let brass = rgb(226, 156, 62);
        // The sill bounds both the brace and the stock. Alternate between
        // nested pipe offcuts, spools of wire and beaten copper flasks.
        if seed % 3 == 0 {
            let sleeve = |p: Vec3, t| p + along * (w * t);
            for (height, depth) in [(0.081, -0.09), (0.081, 0.09), (0.213, 0.)] {
                let p = shelf + Y * height + self.plane.out * depth;
                rib(
                    &mut b.frame,
                    [(sleeve(p, -0.42), 0.081), (sleeve(p, 0.42), 0.081)],
                    self.trim,
                )?;
                for t in [-0.28, 0.24] {
                    rib(
                        &mut b.frame,
                        [(sleeve(p, t), 0.09), (sleeve(p, t + 0.05), 0.09)],
                        brass,
                    )?;
                }
            }
        } else {
            let n = (w / 0.255).floor().clamp(2., 5.) as u32;
            for i in 0..n {
                let p = shelf + along * (w * ((i as f32 + 0.5) / n as f32 - 0.5));
                let h = 0.21 + ((seed.wrapping_add(i)) % 3) as f32 * 0.055;
                let dye = if i % 2 == 0 { self.trim } else { self.body };
                if seed % 3 == 1 {
                    rib(
                        &mut b.frame,
                        [
                            (p, 0.107),
                            (p + Y * 0.04, 0.107),
                            (p + Y * 0.041, 0.078),
                            (p + Y * (h - 0.04), 0.078),
                            (p + Y * (h - 0.039), 0.107),
                            (p + Y * h, 0.107),
                        ],
                        dye,
                    )?;
                } else {
                    rib(
                        &mut b.frame,
                        [
                            (p, 0.077),
                            (p + Y * h * 0.56, 0.111),
                            (p + Y * h * 0.8, 0.05),
                            (p + Y * h, 0.05),
                        ],
                        dye,
                    )?;
                }
                rib(
                    &mut b.frame,
                    [(p + Y * h * 0.41, 0.108), (p + Y * h * 0.55, 0.115)],
                    brass,
                )?;
            }
        }
        Ok(())
    }

    fn receiver(&self, b: &mut Batch, x: f32, r: f32) -> EngineResult<()> {
        let copper = rgb(196, 101, 47);
        let p = |y| self.pos(x, y, 0.33);
        rib(
            &mut b.frame,
            [
                (p(0.03), r * 0.75),
                (p(0.41), r * 0.75),
                (p(0.59), r),
                (p(1.04), r),
                (p(1.24), r * 0.66),
                (p(1.32), 0.15),
            ],
            copper,
        )?;
        for y in [0.09, 0.58, 1.] {
            let scale = if y < 0.5 { 0.88 } else { 1.08 };
            rib(
                &mut b.frame,
                [(p(y), scale * r), (p(y + 0.072), scale * r)],
                self.body,
            )?;
        }
        for y in [1.73, 2.18] {
            rib(&mut b.frame, [(p(y), 0.18), (p(y + 0.07), 0.18)], self.trim)?;
        }
        let dial = self.pos(x, 1.52, 0.53);
        let out = self.plane.out;
        rib(
            &mut b.frame,
            [(dial - out * 0.17, 0.15), (dial, 0.18)],
            self.trim,
        )?;
        rib(
            &mut b.frame,
            [(dial, 0.137), (dial + out * 0.03, 0.137)],
            rgb(245, 213, 147),
        )?;
        let pin = dial + out * 0.047;
        beam(
            &mut b.frame,
            pin,
            pin + Y * 0.087 + self.plane.along * 0.05,
            0.027,
            rgb(50, 27, 17),
        )
    }
}
