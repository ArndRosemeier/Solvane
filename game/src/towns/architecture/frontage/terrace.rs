//! A battered basalt arcade, with a bright line of glazed stone that
//! continues from one opening to the next beneath the broad cornice.
use super::{beam, gaps, Batch, Front, WallOpening};
use engine::prelude::*;
impl Front {
    pub(super) fn arcade(
        &self,
        b: &mut Batch,
        holes: &[WallOpening],
        top: f32,
    ) -> EngineResult<()> {
        let len = self.plane.len;
        let jade = rgb(37, 165, 169);
        let basalt = rgb(99, 64, 59);
        let room = self.h - top;
        if room < 0.24 {
            return self.wall(b, holes);
        }
        let h = top + room * 0.32;
        for (l, r) in gaps(len, holes.iter().map(|o| (o.s0 as f32, o.s1 as f32))) {
            let w = (r - l).min(1.58);
            if w < 0.17 {
                continue;
            }
            let x = if l < 0.05 {
                l + w * 0.5
            } else if r > len - 0.05 {
                r - w * 0.5
            } else {
                (l + r) * 0.5
            };
            self.buttress(b, x, w, h)?;
        }
        let band = (self.h - h) * 0.5;
        let width = len - 0.04;
        self.wall_piece(
            &mut b.masonry,
            len * 0.5,
            h + band * 0.5,
            width,
            band,
            0.44,
            basalt,
        )?;
        self.wall_piece(
            &mut b.masonry,
            len * 0.5,
            h + band * 1.5,
            width,
            band,
            0.58,
            self.body,
        )?;
        self.wall_piece(
            &mut b.frame,
            len * 0.5,
            h + band * 1.48,
            width,
            band * 0.67,
            0.61,
            jade,
        )?;
        for y in [h + band * 0.08, h + band * 1.9] {
            self.wall_piece(
                &mut b.frame,
                len * 0.5,
                y,
                width,
                band * 0.145,
                0.64,
                self.trim,
            )?;
        }
        let n = (len / 0.75).round().clamp(3., 16.) as u32;
        // Gold chevrons echo the stepped plan at the scale of a single tile.
        if band > 0.2 {
            for i in 0..n {
                let x = len * (i as f32 + 0.5) / n as f32;
                let y = h + band * 1.48;
                for s in [-1., 1.] {
                    beam(
                        &mut b.frame,
                        self.pos(x, y - band * 0.22, 0.606),
                        self.pos(x + s * 0.14, y + band * 0.22, 0.606),
                        0.043,
                        self.trim,
                    )?;
                }
            }
        }
        for i in 1..n {
            self.wall_piece(
                &mut b.frame,
                len * i as f32 / n as f32,
                h + band * 1.48,
                0.044,
                band * 0.8,
                0.636,
                self.trim,
            )?;
        }
        for o in holes {
            let w = (o.s1 - o.s0) as f32;
            let x = (o.s1 + o.s0) as f32 * 0.5;
            if !o.door && o.t0 > 0.3 {
                self.wall_piece(&mut b.masonry, x, o.t0 as f32 - 0.14, w, 0.25, 0.32, basalt)?;
                self.wall_piece(
                    &mut b.frame,
                    x,
                    o.t0 as f32 - 0.09,
                    w,
                    0.076,
                    0.36,
                    self.trim,
                )?;
            }
            let ht = h - o.t1 as f32;
            self.wall_piece(
                &mut b.masonry,
                x,
                h - ht * 0.42,
                w,
                ht * 0.84,
                0.26,
                self.body,
            )?;
            self.wall_piece(&mut b.frame, x, h - ht * 0.69, w, ht * 0.15, 0.3, self.trim)?;
        }
        Ok(())
    }

    fn buttress(&self, b: &mut Batch, x: f32, w: f32, h: f32) -> EngineResult<()> {
        let foot = 0.54;
        let neck = h - 0.31;
        self.wall_piece(&mut b.masonry, x, 0.2, w, 0.4, 0.51, self.body)?;
        self.wall_piece(&mut b.masonry, x, 0.47, w * 0.92, 0.14, 0.47, self.body)?;
        self.wall_piece(&mut b.frame, x, 0.392, w, 0.05, 0.525, self.trim)?;
        self.wall_piece(
            &mut b.masonry,
            x,
            h - 0.155,
            w * 0.92,
            0.31,
            0.48,
            self.body,
        )?;
        self.wall_piece(&mut b.frame, x, neck, w * 0.84, 0.065, 0.485, self.trim)?;
        let points = |y, d: f32, r| {
            [
                self.pos(x - r, y, -0.01),
                self.pos(x - r, y, d),
                self.pos(x + r, y, d),
                self.pos(x + r, y, -0.01),
            ]
        };
        let base = points(foot, 0.43, w * 0.49);
        let crown = points(neck, 0.31, w * 0.27);
        for i in 0..3 {
            let normal = [-self.plane.along, self.plane.out, self.plane.along][i];
            crate::land::quad(
                &mut b.masonry,
                &Mat4::IDENTITY,
                [base[i], base[i + 1], crown[i + 1], crown[i]],
                normal,
                rgb(72, 60, 63),
            )?;
        }
        if w > 0.54 {
            // Bronze inlay follows the sloping face in alternating steps.
            let glyph = [
                (-0.2, 0.19),
                (-0.04, 0.19),
                (-0.04, 0.39),
                (0.1, 0.39),
                (0.1, 0.62),
                (0.21, 0.62),
                (0.21, 0.81),
            ];
            let curve =
                glyph.map(|(u, t)| self.pos(x + w * u, foot + (neck - foot) * t, 0.445 - 0.12 * t));
            for pair in curve.windows(2) {
                beam(
                    &mut b.frame,
                    pair[0],
                    pair[1],
                    (w * 0.103).min(0.11),
                    self.trim,
                )?;
            }
        }
        Ok(())
    }
}
