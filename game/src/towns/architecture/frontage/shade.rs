//! A tensioned skin between the wall and a projecting spar. Both workshops
//! and forts use this cut, with different seams, scallops and supports.
use super::super::crown::rib;
use super::{beam, gaps, Batch, Front, Street, TownBuilding, WallOpening, Y};
use engine::prelude::*;

impl Front {
    /// Hang the company colours in a gap on the storey above the awning.
    /// Keep the raised bronze fork and its crossbar off the windows.
    pub(super) fn standard(
        &self,
        b: &mut Batch,
        holes: &[WallOpening],
        seed: u32,
    ) -> EngineResult<()> {
        let spans = gaps(
            self.plane.len,
            holes.iter().map(|o| (o.s0 as f32, o.s1 as f32)),
        );
        let Some((l, r)) = spans
            .into_iter()
            .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)))
            .filter(|(l, r)| r - l > 1.1)
        else {
            return Ok(());
        };
        let w = ((r - l) * 0.39).min(1.03);
        let x = (r + l) * 0.5;
        let h = self.h - 0.42;
        let gold = rgb(228, 157, 65);
        let cloth = if seed & 2 == 0 {
            rgb(167, 27, 17)
        } else {
            rgb(53, 38, 38)
        };
        let p = |s: f32, t: f32| {
            self.pos(
                x + s * w,
                h * (1. - t) + 0.23 * t,
                0.44 + 0.078 * (1. - s.abs()) + 0.07 * t,
            )
        };
        beam(&mut b.frame, p(-1.16, 0.), p(1.16, 0.), 0.113, gold)?;
        for hand in [-1., 1.] {
            let at = |s, t| p(s * hand, t);
            beam(
                &mut b.frame,
                self.pos(x + hand * w * 0.87, h, 0.),
                at(0.87, 0.),
                0.119,
                self.trim,
            )?;
            b.hide_panel([at(0., 0.), at(1., 0.), at(1., 0.82), at(0., 1.)], cloth)?;
            let raised = |s, t| at(s, t) + self.plane.out * 0.054;
            for (a, d) in [
                ((0.93, 0.), (0.93, 0.8)),
                ((0.93, 0.8), (0., 0.97)),
                ((0., 0.7), (0.52, 0.38)),
                ((0.52, 0.38), (0.31, 0.17)),
            ] {
                beam(
                    &mut b.frame,
                    raised(a.0, a.1),
                    raised(d.0, d.1),
                    0.077,
                    gold,
                )?;
            }
        }
        Ok(())
    }

    pub(super) fn shade(
        &self,
        b: &mut Batch,
        from: f32,
        to: f32,
        clear: f32,
        seed: u32,
    ) -> EngineResult<()> {
        let hide = self.style == Street::WarTent;
        let width = to - from;
        let drop = (self.h - clear - 0.09).min(if hide { 1.05 } else { 0.78 });
        if drop < 0.24 || width < 1.2 {
            return Ok(());
        }
        let depth = if hide {
            1.04
        } else {
            0.87 + ((seed >> 3) % 4) as f32 * 0.105
        };
        let count = (width / if hide { 2.1 } else { 1.32 })
            .round()
            .clamp(2., 6.) as u32;
        // The middle of each panel curls up between its two bound points.
        let at = |s: f32, t: f32| {
            let arch = 1. - ((s.fract() - 0.5) * 2.).powi(2);
            let u = s / count as f32;
            let sag = 4. * u * (1. - u);
            let scallop = arch * if hide { 0.45 } else { 0.09 };
            let y = clear
                + drop * (1. - t * (0.59 + 0.17 * sag - scallop * 0.55) - 0.25 * t * (1. - t));
            self.pos(from + width * u, y, 0.04 + t * (depth - 0.42 * scallop))
        };
        let seam = if hide {
            rgb(182, 121, 63)
        } else {
            rgb(99, 67, 38)
        };
        let dye = if hide {
            [rgb(246, 78, 42), rgb(219, 54, 29), rgb(250, 88, 59)]
        } else if seed & 16 != 0 {
            [rgb(159, 65, 36), rgb(236, 181, 84), rgb(185, 87, 42)]
        } else if seed & 32 != 0 {
            [rgb(47, 120, 115), rgb(234, 195, 115), rgb(44, 104, 108)]
        } else {
            [rgb(248, 163, 58), rgb(58, 164, 159), rgb(240, 189, 90)]
        };
        beam(
            &mut b.wood,
            at(0., 0.),
            at(count as f32, 0.),
            0.15,
            self.body,
        )?;
        for i in 0..=count {
            let s = i as f32;
            let a = at(s, 0.);
            let end = at(s, 1.);
            let seam_drop = if hide {
                0.24 * drop + 0.07
            } else {
                0.23 * drop + 0.055
            };
            rib(
                &mut b.wood,
                [
                    (a, 0.041),
                    (at(s, 0.5), 0.038),
                    (end, 0.031),
                    (end - Y * seam_drop, 0.024),
                ],
                seam,
            )?;
            if i == 0 || i == count || !hide {
                beam(
                    &mut b.wood,
                    self.pos(
                        if i == count {
                            to
                        } else {
                            from + width * s / count as f32
                        },
                        clear + 0.04,
                        0.03,
                    ),
                    end,
                    0.097,
                    self.body,
                )?;
            }
            if i == count {
                continue;
            }
            let col = dye[(i.wrapping_add(seed) % 3) as usize];
            for j in 0..4 {
                let u = s + j as f32 * 0.25;
                for t in [0., 0.5] {
                    let q = [
                        at(u, t),
                        at(u + 0.25, t),
                        at(u + 0.25, t + 0.5),
                        at(u, t + 0.5),
                    ];
                    b.hide_panel(q, col)?;
                }
                let a = at(u, 1.);
                let d = at(u + 0.25, 1.);
                // Sew a shaped valance below the spar. Seen from the street
                // the scallops need a vertical face, even against a bright sky.
                let hem = |p: Vec3, k: u32| {
                    let curve = [0., 0.82, 1., 0.82, 0.][k as usize];
                    let fall = if hide {
                        (seam_drop - 0.045) * (1. - 0.76 * curve)
                    } else {
                        0.23 * drop + 0.04 + 0.036 * ((i + seed % 2) % 2) as f32
                    };
                    p - Y * fall + self.plane.out * (0.02 + curve * 0.058)
                };
                let (ha, hd) = (hem(a, j), hem(d, j + 1));
                b.hide_panel([a, d, hd, ha], col)?;
                beam(&mut b.frame, ha, hd, 0.036, seam)?;
            }
        }
        Ok(())
    }

    pub(super) fn war_hide(
        &self,
        b: &mut Batch,
        holes: &[WallOpening],
        top: f32,
        house: &TownBuilding,
    ) -> EngineResult<()> {
        let len = self.plane.len;
        let spans = gaps(len, holes.iter().map(|o| (o.s0 as f32, o.s1 as f32)));
        let mut anchors = [0.16, len - 0.16];
        let clearance = (top + 0.13).max(2.42);
        // The feet lean away from the door but stay against the building.
        // On a side flight the ropes and uprights sit flush to the wall.
        for (l, r) in spans {
            let outer = l < 0.05 || r > len - 0.05;
            let w = (r - l).min(if outer { 1.38 } else { 0.76 });
            if w < 0.29 {
                continue;
            }
            let side = if l < 0.05 {
                1.
            } else if r > len - 0.05 {
                -1.
            } else {
                0.
            };
            let x = if side > 0. {
                l + w * 0.5
            } else if side < 0. {
                r - w * 0.5
            } else {
                (l + r) * 0.5
            };
            let radius = (w * 0.22).min(0.205);
            let inset = w * 0.5 - radius - 0.045;
            let foot = x - side * inset;
            let head = x + side * inset;
            let d = if house.style.side_steps != 0 {
                0.095
            } else {
                0.22
            };
            let a = self.pos(foot, 0.14, d);
            let tip = self.pos(head, self.h + 0.25, d + 0.22);
            self.wall_piece(
                &mut b.masonry,
                foot,
                0.24,
                radius * 2. + 0.07,
                0.48,
                d + 0.22,
                self.body,
            )?;
            rib(
                &mut b.wood,
                [
                    (a, radius),
                    (a.lerp(tip, 0.85), radius * 0.82),
                    (tip, radius * 0.39),
                ],
                rgb(92, 53, 35),
            )?;
            for t in [0.16, 0.64, 0.85] {
                let r = radius * (1.15 - t * 0.2);
                rib(
                    &mut b.frame,
                    [
                        (a.lerp(tip, t), r),
                        (a.lerp(tip, t + 0.017), r),
                        (a.lerp(tip, t + 0.022), r * 0.82),
                        (a.lerp(tip, t + 0.028), r),
                        (a.lerp(tip, t + 0.046), r),
                    ],
                    rgb(192, 139, 72),
                )?;
            }
            if outer {
                let index = usize::from(side < 0.);
                anchors[index] = foot + (head - foot) * 0.78;
            }
        }
        if self.h > top + 0.15 {
            self.wall_piece(
                &mut b.wood,
                len * 0.5,
                top + 0.09,
                len - 0.05,
                0.15,
                0.34,
                self.trim,
            )?;
        }
        for o in holes {
            let w = (o.s1 - o.s0) as f32;
            let x = (o.s0 + o.s1) as f32 * 0.5;
            if o.t0 > 0.3 {
                self.wall_piece(&mut b.wood, x, o.t0 as f32 - 0.12, w, 0.19, 0.26, self.trim)?;
            }
            if self.h - o.t1 as f32 > 0.24 {
                self.wall_piece(&mut b.wood, x, o.t1 as f32 + 0.11, w, 0.18, 0.25, self.trim)?;
            }
        }
        self.shade(b, anchors[0], anchors[1], clearance, house.seed)
    }
}
