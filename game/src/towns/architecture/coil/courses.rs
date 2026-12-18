//! Overhanging courses of glazed stone. Sweep them around the actual wing
//! ends and dip each span between floors to leave the grilles visible.
use super::*;

impl Mantle {
    pub(super) fn courses(
        &self,
        batch: &mut Batch,
        h: f32,
        floors: i64,
        storey: f32,
    ) -> EngineResult<()> {
        let brass = rgb(232, 149, 56);
        let glaze = if self.dark {
            rgb(38, 99, 102)
        } else {
            rgb(32, 75, 79)
        };
        let base = self.at - Y * h;
        for level in 1..=floors {
            let at = base + Y * (level as f32 * storey).min(h);
            for sign in [-1., 1.] {
                // Start in the middle of the entrance, rise to the forward
                // horn, wrap the side and return along the curved rear.
                let profile = |i: usize| {
                    let t = i as f32 / 6.;
                    let (u, v, crest) = if i <= 6 {
                        (t, -1., t.powi(3))
                    } else if i <= 12 {
                        (1., (t - 1.) * 2. - 1., (t * 2. - 3.).powi(2))
                    } else {
                        (3. - t, 1., (3. - t).powi(3))
                    };
                    let radius = 0.46 + 0.66 * crest;
                    let p = |r: f32, y: f32| {
                        self.bent(
                            at + self.along * (sign * u * (self.w + r))
                                + self.out * (v * (self.d + r)),
                        ) + Y * (y + 0.48 * crest)
                    };
                    [
                        p(-0.2, -0.46),
                        p(radius * 0.84, -0.26),
                        p(radius, -0.16),
                        p(radius + 0.09, 0.18),
                        p(radius + 0.08, 0.27),
                        p(-0.20, 0.34),
                    ]
                };
                let mut a = profile(0);
                for i in 1..=18 {
                    let d = profile(i);
                    for (j, tint) in [rgb(56, 34, 41), brass, glaze, brass, rgb(93, 41, 37)]
                        .into_iter()
                        .enumerate()
                    {
                        sheet(&mut batch.frame, [a[j], d[j], d[j + 1], a[j + 1]], tint)?;
                    }
                    if i == 6 || i == 12 {
                        let corner = d[3];
                        let dir = (corner - at).with_y(0.).normalize();
                        let spike = corner + dir * 0.23 + Y * 1.14;
                        rib(
                            &mut batch.frame,
                            [(d[1], 0.27), (corner, 0.32), (spike, 0.021)],
                            brass,
                        )?;
                    }
                    a = d;
                }
            }
        }
        Ok(())
    }
}
