//! The inn takes a deep cover. Smaller shops get one bay made by the
//! same hands. A roof hangs entirely from the lintel, clear of the stair.
use super::*;
use crate::dungeon::add_turned_box;

impl Bay {
    pub(super) fn at(&self, x: f32, y: f32, d: f32) -> Vec3 {
        self.tip + self.across * x + Y * y + self.out * d
    }

    pub(super) fn shelter(&self, b: &mut Batch) -> EngineResult<()> {
        let oak = rgb(89, 52, 32);
        let edge = rgb(192, 134, 59);
        let h = self.half;
        let d = self.depth;
        for sign in BOTH {
            let x = (h - 0.18) * sign;
            let root = self.at(x, 0., -d - 0.06);
            let end = self.at(x, 0., 0.12);
            beam(&mut b.wood, root, end, 0.154, oak)?;
            beam(
                &mut b.wood,
                root + Y * 0.19,
                end - self.out * 0.48,
                0.11,
                oak,
            )?;
            beam(
                &mut b.frame,
                end - self.out * 0.12,
                end - self.out * 0.05,
                0.19,
                edge,
            )?;
        }
        beam(
            &mut b.wood,
            self.at(-h, 0., 0.),
            self.at(h, 0., 0.),
            0.17,
            oak,
        )?;
        match self.work {
            Forestry | Hearth | Coaching => self.gable(b),
            HotSprings | RainGarden | HopFarm | Orchard => self.pergola(b),
            _ => self.canvas(b),
        }
    }

    // Project the point out from under the eave rather than into the
    // windows of the storey above. Boards follow the changing pitch.
    fn gable(&self, b: &mut Batch) -> EngineResult<()> {
        let h = self.half;
        let rise = if self.grand { 1.14 } else { 0.64 };
        let peak = self.at(0., rise, 0.08);
        let oak = rgb(122, 76, 45);
        let cream = rgb(216, 184, 129);
        // The peak starts beyond the balcony rail or projecting upper
        // floor. Carry a flat section of cover back to the wall.
        let inset = if self.balcony { 1.38 } else { 0.58 };
        let back = self.at(0., 0.11, inset - self.depth);
        b.hide_panel(
            [
                self.at(-h, 0.19, -self.depth),
                self.at(h, 0.19, -self.depth),
                back + self.across * h,
                back - self.across * h,
            ],
            self.dye,
        )?;
        beam(&mut b.wood, back, peak, 0.15, oak)?;
        for s in BOTH {
            let edge = self.at(s * h, 0., 0.08);
            let root = back + self.across * s * h;
            beam(&mut b.wood, edge, peak, 0.19, oak)?;

            beam(
                &mut b.frame,
                edge + self.out * 0.1,
                peak + self.out * 0.1,
                0.053,
                cream,
            )?;
            for i in 0..6 {
                let left = i as f32 / 6.;
                let right = (i + 1) as f32 / 6.;
                let p = edge.lerp(peak, left);
                let q = edge.lerp(peak, right);
                let tint = self.dye.lerp(oak, 0.12 * (i % 2) as f32);
                b.hide_panel([p, q, root.lerp(back, right), root.lerp(back, left)], tint)?;
                if self.work == Hearth {
                    super::super::crown::panel(&mut b.hide, [p, q, self.tip], tint)?;
                }
            }
        }
        beam(&mut b.wood, self.tip, peak, 0.12, oak)
    }

    fn pergola(&self, b: &mut Batch) -> EngineResult<()> {
        let accent = rgb(204, 146, 69);
        let half = self.half;
        let glazed = self.work == RainGarden;
        let n = (half * 3.1).ceil() as i32;
        let step = half / n as f32;
        let d = self.depth;
        for i in -n..=n {
            let x = i as f32 * step;
            let curl = if glazed {
                0.52 * (x / half).powi(4)
            } else {
                0.
            };
            let nose = self.at(x, 0.09 + curl, 0.18);
            let root = self.at(x, 0.19, -d);
            let col = if i % 3 == 0 { accent } else { self.dye };
            if glazed {
                beam(&mut b.frame, self.at(x, 0., 0.), nose, 0.09, accent)?;
                if i < n {
                    let k = 0.52 * ((x + step) / half).powi(4);
                    b.hide_panel(
                        [
                            root,
                            nose,
                            self.at(x + step, 0.09 + k, 0.18),
                            root + self.across * step,
                        ],
                        self.dye,
                    )?;
                }
                beam(&mut b.frame, root, nose, 0.052, col)?;
            } else {
                let along = (nose - root).normalize();
                add_turned_box(
                    &mut b.wood,
                    (nose + root) * 0.5,
                    [self.across, along.cross(self.across), along],
                    Vec3::new(step * 0.35, 0.053, nose.distance(root) * 0.5),
                    col,
                )?;
            }
            if matches!(self.work, Orchard | HopFarm | RainGarden) && i % 2 == 0 {
                if self.work == Orchard {
                    b.fruit(nose, i)?
                } else {
                    let height = 0.46 + 0.15 * (i.rem_euclid(3) as f32) + curl * 0.52;
                    rib(
                        &mut b.frame,
                        [(nose - Y * 0.09, 0.12), (nose + Y * 0.09, 0.19)],
                        self.dye,
                    )?;
                    b.leaves.push((nose - Y * 0.12, height));
                }
            }
        }
        Ok(())
    }

    fn canvas(&self, b: &mut Batch) -> EngineResult<()> {
        let sail = self.work == Shipwrights;
        let linen = rgb(231, 202, 145);
        let n = if self.grand { 11 } else { 7 };
        let p = |i: i32, row: i32| {
            let t = i as f32 * 2. / n as f32 - 1.;
            let f = row as f32 / 4.;
            let belly = (f * std::f32::consts::PI).sin();
            let y = if sail {
                0.64 * t * t * f + 0.36 * belly
            } else {
                -0.16 * belly
            };
            self.at(
                self.half * t,
                0.19 - f * 0.11 + y,
                self.depth * (f - 1.) + 0.115 * f,
            )
        };
        for i in 0..n {
            let dye = match self.work {
                Market if i % 2 != 0 => linen,
                Shipwrights if i > 0 && i < n - 1 => linen,
                Vigil | Ferry if i == 1 || i == n - 2 => rgb(187, 121, 59),
                _ => self.dye,
            };
            for row in 0..4 {
                b.hide_panel(
                    [p(i, row), p(i + 1, row), p(i + 1, row + 1), p(i, row + 1)],
                    dye,
                )?;
            }
            let a = p(i, 4);
            let c = p(i + 1, 4);
            if sail {
                beam(&mut b.wood, a, c, 0.095, rgb(96, 59, 32))?;
            } else {
                let drop = if self.grand { 0.32 } else { 0.22 };
                b.hide_panel(
                    [
                        a,
                        c,
                        c - Y * drop + self.out * 0.05,
                        a - Y * drop + self.out * 0.05,
                    ],
                    dye,
                )?;
                super::super::crown::panel(
                    &mut b.hide,
                    [
                        a - Y * drop + self.out * 0.05,
                        c - Y * drop + self.out * 0.05,
                        (a + c) * 0.5 - Y * (drop + 0.09) + self.out * 0.06,
                    ],
                    dye,
                )?;
            }
        }
        Ok(())
    }
}
