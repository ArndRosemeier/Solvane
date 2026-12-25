//! A continuous shade over the thresholds. Cantilever from the masonry at
//! the corners, keeping posts out of the street, door landings and workshops.
use super::*;

struct Bay {
    curve: Crescent,
    depth: f64,
    foot: Vec3,
    along: Vec3,
    out: Vec3,
    half: f32,
    rise: f32,
}

impl Bay {
    fn new(plot: &TownBuilding, [x, z]: [f64; 2]) -> Self {
        let c = Vec3::new(
            (plot.cx - x) as f32,
            plot.floor_y as f32,
            (plot.cz - z) as f32,
        );
        let out = plot_axes(plot).1;
        Self {
            curve: plot.crescent(),
            depth: plot.hv,
            foot: c - out * plot.hv as f32,
            along: Vec3::new(-out.z, 0., out.x),
            out,
            half: plot.hu as f32,
            rise: plot.floor_h as f32,
        }
    }

    fn wall(&self, a: f32) -> Vec3 {
        self.foot
            + self.along * a
            + self.out * (self.curve.map(a as f64, -self.depth) + self.depth) as f32
    }

    fn eave(&self, t: f32) -> Vec3 {
        self.wall(self.half * t) + Y * (self.rise + 0.12) - self.out * (2.45 - 0.58 * t * t)
    }

    fn draw(&self, b: &mut Batch) -> EngineResult<()> {
        let dark = rgb(53, 38, 44);
        let gold = rgb(221, 133, 44);
        let face = -self.out;
        for sign in [-1., 1.] {
            let foot = self.wall((self.half - 0.21) * sign);
            let knee = foot + Y * 2.35;
            let tip = self.eave(sign);
            let peak = tip + face * 0.88 + Y * 1.7;
            rib(
                &mut b.masonry,
                [
                    (foot - Y * 0.14, 0.52),
                    (knee, 0.39),
                    (tip - face * 0.48 - Y * 0.35, 0.6),
                    (tip, 0.53),
                    (peak, 0.03),
                ],
                dark,
            )?;
            rib(
                &mut b.frame,
                [
                    (foot + face * 0.5, 0.12),
                    (knee + face * 0.38, 0.085),
                    (tip + face * 0.35 - Y * 0.28, 0.18),
                    (peak, 0.038),
                ],
                gold,
            )?;
            // Bronze-lined arch springs from the flared brackets. Vary
            // the span with the facade, leaving the middle entirely open.
            let arch = |t: f32| self.eave(sign * t) - Y * (0.14 + 0.68 * t.powi(3));
            rib(
                &mut b.frame,
                [
                    (tip - face * 0.5 - Y * 0.65, 0.26),
                    (arch(0.85), 0.21),
                    (arch(0.58), 0.17),
                    (arch(0.), 0.09),
                ],
                gold,
            )?;
            let fang = tip + face * 0.59;
            rib(
                &mut b.glow,
                [
                    (fang - Y * 0.31, 0.035),
                    (fang + Y * 0.26, 0.154),
                    (fang + Y * 0.78, 0.025),
                ],
                rgb(255, 111, 12),
            )?;
            for i in 0..4 {
                let edge = |j| self.eave(sign * j as f32 * 0.25);
                let a = edge(i);
                let d = edge(i + 1);
                let back = |p: Vec3| {
                    self.wall((p - self.foot).dot(self.along)) + Y * (p.y - self.foot.y)
                        - face * 0.16
                };
                // (A finger below the storey's own underside.)
                sheet(
                    &mut b.masonry,
                    [a, d, back(d), back(a)].map(|p| p - Y * 0.012),
                    dark,
                )?;
                border(b, a, d, face)?;
            }
        }
        let p = self.eave(0.) + face * 0.12;
        let left = p - self.along * 0.85;
        let right = p + self.along * 0.85;
        sheet(
            &mut b.frame,
            [
                p - Y * 0.48,
                left + Y * 0.32,
                p + Y * 1.25,
                right + Y * 0.32,
            ],
            gold,
        )?;
        let q = p + Y * 0.33 + face * 0.06;
        sheet(
            &mut b.frame,
            [
                q - Y * 0.58,
                q - self.along * 0.58,
                q + Y * 0.63,
                q + self.along * 0.58,
            ],
            rgb(24, 111, 115),
        )?;
        Ok(())
    }
}

fn border(b: &mut Batch, a: Vec3, d: Vec3, face: Vec3) -> EngineResult<()> {
    for (low, high, tint) in [
        (-0.15, 0., rgb(192, 97, 32)),
        (0., 0.46, rgb(64, 39, 42)),
        (0.46, 0.61, rgb(251, 170, 59)),
    ] {
        let offset = |y: f32| Y * y + face * 0.24 * y;
        sheet(
            &mut b.frame,
            [
                a + offset(low),
                d + offset(low),
                d + offset(high),
                a + offset(high),
            ],
            tint,
        )?;
    }
    Ok(())
}

pub(super) fn coil(batch: &mut Batch, plan: &TownPlan) -> EngineResult<()> {
    // The frontage radius increases strictly from head to tail.
    let mut bays: Vec<_> = plan
        .buildings
        .iter()
        .map(|b| Bay::new(b, plan.centre))
        .collect();
    bays.sort_by(|a, b| {
        a.foot
            .with_y(0.)
            .length_squared()
            .total_cmp(&b.foot.with_y(0.).length_squared())
    });
    for bay in &bays {
        bay.draw(batch)?;
    }
    for pair in bays.windows(2) {
        let (a, d) = (pair[0].eave(1.), pair[1].eave(-1.));
        let face = -(pair[0].out + pair[1].out).normalize();
        let lift = (a.distance(d) * 0.27).min(5.);
        let at = |i: usize| {
            let t = i as f32 / 8.;
            a.lerp(d, t) + (Y - face * 0.26) * lift * (4. * t * (1. - t))
        };
        for i in 0..8 {
            let (p, q) = (at(i), at(i + 1));
            border(batch, p, q, face)?;
            sheet(
                &mut batch.masonry,
                [p, q, q - face * 1.3, p - face * 1.3],
                rgb(60, 40, 44),
            )?;
        }
    }
    Ok(())
}
