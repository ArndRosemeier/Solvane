//! A traveller can pick out an inn or workshop from the lane.
use super::*;
use std::f32::consts::TAU;

impl Bay {
    pub(super) fn fittings(&self, b: &mut Batch) -> EngineResult<()> {
        match self.work {
            Coaching => self.wheel(b),
            Forestry => self.antlers(b),
            Hearth | Vigil | Ferry => self.beacon(b),
            HotSprings => self.vents(b),
            Shipwrights => self.rigging(b),
            Market if self.grand => self.lamps(b),
            _ => Ok(()),
        }
    }
    fn wheel(&self, b: &mut Batch) -> EngineResult<()> {
        let brass = rgb(202, 141, 54);
        let iron = rgb(63, 55, 50);
        let bone = rgb(223, 197, 143);
        let r = if self.grand { 0.51 } else { 0.29 };
        let hub = self.at(0., r * 0.94, 0.24);
        let rim = |i: i32| {
            let a = TAU * i as f32 / 16.;
            hub + (self.across * a.sin() + Y * a.cos()) * r
        };
        for i in 0..16 {
            beam(&mut b.frame, rim(i), rim(i + 1), 0.074, brass)?;
            if i % 2 == 0 {
                beam(&mut b.wood, hub, rim(i), 0.05, bone)?;
            }
        }
        beam(
            &mut b.frame,
            hub - self.out * 0.23,
            hub + self.out * 0.11,
            0.18,
            iron,
        )?;
        Ok(())
    }
    fn antlers(&self, b: &mut Batch) -> EngineResult<()> {
        let brass = rgb(202, 141, 54);
        let bone = rgb(223, 197, 143);
        let h = self.half;
        for s in BOTH {
            let foot = self.at(0., 0.19, 0.22);
            let arm = self.across * s * h * 0.46;
            let bend = foot + arm * 0.57 + Y * 0.12;
            let tip = foot + arm + Y * 0.61;
            rib(
                &mut b.wood,
                [
                    (foot, 0.09),
                    (bend, 0.073),
                    (tip, 0.042),
                    (tip + Y * 0.38, 0.009),
                ],
                bone,
            )?;
            for t in [0.26, 0.67] {
                let p = bend.lerp(tip, t);
                rib(
                    &mut b.wood,
                    [
                        (p, 0.048),
                        (p + Y * 0.19, 0.032),
                        (p + Y * 0.37 - arm * 0.1, 0.006),
                    ],
                    bone,
                )?;
            }
            beam(&mut b.frame, foot - self.out * 0.22, foot, 0.14, brass)?;
        }
        Ok(())
    }
    fn beacon(&self, b: &mut Batch) -> EngineResult<()> {
        let brass = rgb(202, 141, 54);
        let iron = rgb(63, 55, 50);
        let h = self.half;
        let cold = self.work == Ferry;
        let col = if cold {
            rgb(45, 33, 75)
        } else {
            rgb(83, 35, 14)
        };
        for s in BOTH {
            let p = self.at(s * (h - 0.18), 0., 0.18);
            let cap = p + Y * 0.71;
            let c = if cold { brass } else { iron };
            beam(&mut b.frame, p - self.out * 0.18, p + Y * 0.06, 0.24, c)?;
            rib(
                &mut b.glow,
                [(p, 0.085), (p + Y * 0.31, 0.181), (cap, 0.062)],
                col,
            )?;
            for axis in [self.across, self.out] {
                for k in BOTH {
                    let q = p + axis * k * 0.14;
                    rib(
                        &mut b.frame,
                        [
                            (q, 0.029),
                            (q + Y * 0.31 + axis * k * 0.081, 0.032),
                            (cap, 0.02),
                        ],
                        c,
                    )?;
                }
            }
            rib(
                &mut b.frame,
                [(cap - Y * 0.07, 0.18), (cap, 0.2), (cap + Y * 0.18, 0.025)],
                c,
            )?;
        }
        Ok(())
    }
    fn vents(&self, b: &mut Batch) -> EngineResult<()> {
        let brass = rgb(202, 141, 54);
        let h = self.half;
        for s in BOTH {
            let p = self.at(s * (h - 0.18), 0., 0.);
            let lip = p + Y * if self.grand && s > 0. { 1.54 } else { 0.97 };
            let copper = rgb(169, 89, 51);
            rib(
                &mut b.frame,
                [(p, 0.21), (p + Y * 0.34, 0.24), (lip, 0.14)],
                copper,
            )?;
            for q in [p + Y * 0.27, lip - Y * 0.09] {
                rib(&mut b.frame, [(q, 0.252), (q + Y * 0.08, 0.255)], brass)?;
            }
            rib(
                &mut b.frame,
                [(lip, 0.17), (lip + Y * 0.018, 0.165)],
                rgb(36, 31, 26),
            )?;
            if self.grand && s > 0. {
                b.vents.push(lip);
            }
        }
        Ok(())
    }
    fn rigging(&self, b: &mut Batch) -> EngineResult<()> {
        let brass = rgb(202, 141, 54);
        let bone = rgb(223, 197, 143);
        let h = self.half;
        for s in BOTH {
            let root = self.at(h * s, 0., 0.);
            let spar = root + Y * 1.04;
            beam(&mut b.wood, root, spar, 0.117, rgb(64, 49, 32))?;
            for i in 1..=4 {
                let foot = root - self.across * s * i as f32 * 0.29;
                beam(&mut b.frame, spar, foot, 0.026, bone)?;
            }
            rib(
                &mut b.frame,
                [
                    (spar - Y * 0.06, 0.092),
                    (spar + Y * 0.13, 0.085),
                    (spar + Y * 0.23, 0.018),
                ],
                brass,
            )?;
        }
        Ok(())
    }
    fn lamps(&self, b: &mut Batch) -> EngineResult<()> {
        let brass = rgb(202, 141, 54);
        let h = self.half;
        for s in BOTH {
            let p = self.at((h - 0.18) * s, 0., 0.12);
            beam(
                &mut b.frame,
                p - self.out * 0.17,
                p + Y * 0.27,
                0.082,
                brass,
            )?;
            b.lantern_glass(p + Y * 0.27, brass, rgb(98, 56, 20))?;
        }
        Ok(())
    }
}
