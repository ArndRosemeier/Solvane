//! A continuous loop from the rooftop still to a street receiver. Choose
//! the widest uninterrupted strip of wall before cutting the awning.
use super::super::{crown::rib, roofline::boiler};
use super::{beam, gaps, Batch, Front, HouseShape, TownBuilding, Y};
use engine::prelude::*;
use engine::settlement::building::WallSide;

#[derive(Clone, Copy)]
pub(super) struct Riser {
    pub centre: f32,
    radius: f32,
}

impl Riser {
    /// Pick one vertical strip through every storey. The receiver below
    /// and the projecting bays above must agree on where this pipe runs.
    pub fn fit(shell: &HouseShape, len: f32) -> Option<Self> {
        let holes = shell
            .storeys
            .iter()
            .flat_map(|level| level.walls.iter())
            .filter(|wall| wall.id == WallSide::Front)
            .flat_map(|wall| wall.opens.iter().map(|o| (o.s0 as f32, o.s1 as f32)));
        let widest = gaps(len, holes)
            .into_iter()
            .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)));
        let (l, r) = widest.filter(|(l, r)| r - l > 0.63)?;
        Some(Self {
            centre: (l + r) * 0.5,
            radius: ((r - l) * 0.38).min(0.42),
        })
    }
}

impl Front {
    pub(super) fn workshop(
        &self,
        b: &mut Batch,
        top: f32,
        house: &TownBuilding,
        shell: &HouseShape,
        riser: Option<Riser>,
    ) -> EngineResult<()> {
        let len = self.plane.len;
        let clear = (top + 0.14).max(2.42);
        let awning = |b: &mut Batch, from: f32, to: f32, seed: u32| {
            if house.floors == 1 && seed & 4 != 0 && to - from > 2.1 && self.h - clear > 0.51 {
                self.copper_hood(b, from, to, clear + 0.13, 1.36, seed)
            } else {
                self.shade(b, from, to, clear, seed)
            }
        };
        if house.style.side_steps == 0 && !house.style.arcade {
            self.counter(b, shell, house.seed)?;
        }
        let Some(Riser { centre: x, radius }) = riser else {
            let hem = 0.14 + ((house.seed >> 4) % 4) as f32 * 0.27;
            return awning(b, hem, len - 0.15, house.seed);
        };
        let (u, h, z) = boiler(house, shell);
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
            // (Above the undersides of the eaves and of the storey's band.)
            let y = level.y1 as f32 - 0.2;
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
        awning(b, 0.12, x - 0.23, house.seed)?;
        awning(b, x + 0.23, len - 0.12, house.seed.wrapping_add(1))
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
        for y in [0.09, 0.57, 0.985] {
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
        self.gauge(b, self.pos(x, 1.52, 0.53), 0.18)
    }

    /// The small receiver dial and the large street-facing pressure
    /// instrument share the same face, bezel and needle.
    pub(super) fn gauge(&self, b: &mut Batch, dial: Vec3, r: f32) -> EngineResult<()> {
        let out = self.plane.out;
        let m = &mut b.frame;
        rib(m, [(dial - out * 0.17, r * 0.84), (dial, r)], self.trim)?;
        rib(
            m,
            [(dial, r * 0.77), (dial + out * 0.03, r * 0.77)],
            rgb(245, 213, 147),
        )?;
        let pin = dial + out * 0.047;
        if r > 0.3 {
            for i in -2..=2 {
                let (s, c) = (i as f32 * 0.63).sin_cos();
                let bearing = (Y * c + self.plane.along * s) * r;
                beam(
                    m,
                    pin + bearing * 0.51,
                    pin + bearing * 0.64,
                    0.031,
                    self.body,
                )?;
            }
        }
        beam(
            m,
            pin,
            pin + (Y * 0.48 + self.plane.along * 0.28) * r,
            0.15 * r,
            rgb(50, 27, 17),
        )
    }
}
