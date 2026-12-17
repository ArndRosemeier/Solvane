//! A timber saddle drawn up at its ends. The same binding points carry
//! the outer skins, the seams, the gable infill and the paired forks.
use super::{beam, rib, Batch, Bay, SIDES, Y};
use crate::towns::architecture::crown::panel;
use engine::{prelude::*, settlement::town::TownBuilding};

#[derive(Clone, Copy, PartialEq)]
enum Frame {
    Fork,
    Tusks,
    Fan,
}

struct Saddle {
    frame: Frame,
    base: Vec3,
    across: Vec3,
    along: Vec3,
    rise: f32,
    lift: f32,
    dye: [Color; 3],
}

impl Bay {
    pub(super) fn hide(&self, batch: &mut Batch, house: &TownBuilding) -> EngineResult<()> {
        // The soft edges can reach over a free eave. Never cross a party wall.
        let width = house.hu as f32 + if house.attached { -0.21 } else { 0.68 };
        let dye = match (self.seed >> 8) % 4 {
            0 => [rgb(158, 53, 38), rgb(136, 44, 32), rgb(184, 71, 44)],
            1 => [rgb(126, 67, 45), rgb(144, 81, 49), rgb(163, 98, 56)],
            2 => [rgb(111, 48, 41), rgb(128, 50, 37), rgb(148, 57, 41)],
            _ => [rgb(184, 78, 42), rgb(154, 65, 36), rgb(169, 60, 38)],
        };
        let frame = match (self.seed >> 11) % 3 {
            0 if width >= 2.8 => Frame::Tusks,
            1 => Frame::Fan,
            _ => Frame::Fork,
        };
        let saddle = Saddle {
            frame,
            base: self.centre,
            across: self.across.normalize() * width,
            along: self.into + self.into.normalize() * 0.59,
            rise: self.rise,
            lift: (self.rise
                * match frame {
                    Frame::Tusks => 0.28,
                    Frame::Fan => 0.44,
                    Frame::Fork => 0.72,
                })
            .clamp(0.4, 1.85),
            dye,
        };
        let bays = (self.into.length() * 0.96).round().clamp(3., 5.) as usize;
        for side in SIDES {
            saddle.skins(batch, side, bays)?;
            saddle.truss(batch, side)?;
        }
        Ok(())
    }
}

impl Saddle {
    // x runs from the ridge to the eave on either side. Lift the ridge
    // higher at the entrance and pull the eave taut at each binding.
    fn at(&self, x: f32, z: f32) -> Vec3 {
        let u = x.abs();
        // Even a central bakery flue clears the rear binding. Chimneys
        // finish at least 70 cm above the weather ridge.
        let pull = z.powi(4) * if z < 0. { self.lift } else { 0.14 };
        let y =
            self.rise * (1. - u) + 0.15 + 0.29 * (2. * u - 1.).powi(2) + pull * (1. - u).powi(2);
        self.base + self.across * x + self.along * z + Y * y
    }

    fn skins(&self, b: &mut Batch, side: f32, n: usize) -> EngineResult<()> {
        let rope = rgb(189, 128, 67);
        let hem = rgb(70, 32, 29);
        let at = |i: usize, j: usize| {
            let u = i as f32 / 4.;
            let z = j as f32 / n as f32 - 1.;
            let sag = (j % 2) as f32 * u.powi(3);
            self.at(side * u, z) - Y * (0.12 * sag)
        };
        for j in 0..2 * n {
            let tint = self.dye[j / 2 % 3];
            for i in 0..4 {
                let (p, q) = (at(i, j), at(i + 1, j));
                b.hide_panel([p, q, at(i + 1, j + 1), at(i, j + 1)], tint)?;
                if j % 2 == 0 && j > 0 {
                    beam(&mut b.wood, p, q, 0.094, rope)?;
                }
            }
            let a = at(4, j);
            let d = at(4, j + 1);
            let drop = |k| Y * if k % 2 == 0 { 0.71 } else { 0.26 };
            b.hide_panel([a, d, d - drop(j + 1), a - drop(j)], hem)?;
            let l = a - drop(j);
            let r = d - drop(j + 1);
            b.hide_panel([l, r, r - Y * 0.095, l - Y * 0.095], rope)?;
        }
        Ok(())
    }

    fn truss(&self, b: &mut Batch, end: f32) -> EngineResult<()> {
        let oak = rgb(76, 43, 32);
        let band = rgb(203, 139, 66);
        let ridge = self.at(0., end);
        let foot = self.base + self.along * end;
        let outside = self.along.normalize() * end;
        let centre = foot + Y * 0.16;
        beam(
            &mut b.wood,
            centre - self.across,
            centre + self.across,
            0.31,
            oak,
        )?;
        beam(&mut b.wood, centre, ridge, 0.24, oak)?;
        for s in SIDES {
            let crown = |i: usize| self.at(s * i as f32 / 4., end);
            for i in 0..4 {
                panel(&mut b.hide, [centre, crown(i), crown(i + 1)], self.dye[2])?;
            }
            let heel = centre + self.across * s;
            panel(&mut b.hide, [centre, crown(4), heel], self.dye[1])?;
            // Carry the projecting gable back to the wall plate.
            let bearing = heel - outside * 0.89 - self.across * s * 0.18 - Y * 0.2;
            beam(&mut b.wood, bearing, heel, 0.28, oak)?;
            let p = heel + outside * 0.1;
            let peak = ridge + outside * 0.1;
            let tip = if self.frame == Frame::Fork && end < 0. {
                peak - self.across * s * 0.29 + Y * self.lift * 0.87 + outside * 0.49
            } else {
                peak - self.across * s * 0.105 + Y * 0.33 + outside * 0.15
            };
            let shoulder = crown(2) + outside * 0.11;
            rib(
                &mut b.wood,
                [
                    (p, 0.19),
                    (shoulder, 0.225),
                    (peak, 0.18),
                    (peak.lerp(tip, 0.62) - Y * 0.09, 0.095),
                    (tip, 0.015),
                ],
                oak,
            )?;
            for t in [0.15, 0.81] {
                beam(
                    &mut b.frame,
                    shoulder.lerp(peak, t),
                    shoulder.lerp(peak, t + 0.07),
                    0.415,
                    band,
                )?;
            }
            let spar = centre + outside * 0.16;
            if end > 0. {
                beam(&mut b.wood, spar, shoulder, 0.22, oak)?;
            } else {
                match self.frame {
                    Frame::Tusks => {
                        let socket = spar + self.across * s * 0.75;
                        beam(&mut b.wood, socket, shoulder, 0.24, oak)?;
                        let frame = Mat4::from_cols(
                            self.across.normalize().extend(0.),
                            Y.extend(0.),
                            (-outside).extend(0.),
                            socket.extend(1.),
                        );
                        super::tusk(
                            &mut b.frame,
                            &mut b.masonry,
                            frame,
                            s,
                            (self.across.length() * 0.54).min(2.46),
                        )?;
                    }
                    Frame::Fan => {
                        for t in [0.26, 0.56, 0.86] {
                            beam(&mut b.wood, spar, p.lerp(shoulder, t), 0.165, oak)?;
                        }
                        beam(&mut b.frame, spar, shoulder.lerp(peak, 0.54), 0.15, band)?;
                    }
                    Frame::Fork => {
                        beam(
                            &mut b.wood,
                            spar + self.across * s * 0.31,
                            shoulder,
                            0.23,
                            oak,
                        )?;
                        beam(&mut b.frame, spar, shoulder.lerp(peak, 0.46), 0.14, band)?;
                    }
                }
            }
        }
        Ok(())
    }
}
