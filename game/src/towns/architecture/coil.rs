//! The Ember Coil. Crescent rooms along one winding street.
use super::{
    house_shape, panel, plot_axes, rib, sheet, Art, Batch, BuildingKind, RoofCover, RoofKind,
    TownBuilding, TownPlan, WallKind,
};
use engine::{
    prelude::*,
    settlement::{crescent::Crescent, town::Crest},
};
use std::f32::consts::TAU;

mod arcade;
mod courses;
mod layout;
pub(super) use layout::plan;
mod spire;

const Y: Vec3 = Vec3::Y;

fn shape(b: &mut TownBuilding) {
    b.wall = WallKind::Stone;
    b.cover = RoofCover::Slate;
    b.pitch = 0.045;
    b.roof = RoofKind::Hip;
    let s = &mut b.style;
    s.spires = false;
    s.no_jetty = true;
    s.arcade = false;
    s.balcony = false;
    s.awning = None;
    s.shutters = Some(0.);
    s.grilles = true;
    s.ashlar = true;
    let dark = s.crest == Some(Crest::Basalt);
    s.stone = Some(if dark { [83, 65, 66] } else { [172, 87, 56] });
    s.paint = Some([162, 77, 32]);
    s.timber = Some([69, 40, 36]);
    s.band = Some([224, 142, 58]);
}

pub(super) fn build(plan: &TownPlan, art: &mut Art) -> EngineResult<()> {
    let [x, z] = plan.centre;
    let mut batch = Batch::default();
    arcade::coil(&mut batch, plan)?;
    for b in &plan.buildings {
        let base = Vec3::new((b.cx - x) as f32, b.floor_y as f32, (b.cz - z) as f32);
        let (u, v) = plot_axes(b);
        let height = house_shape(b).top as f32;
        let roof = Mantle {
            curve: b.crescent(),
            at: base + Y * height,
            // All the peaks lean clockwise, irrespective of plot handedness.
            along: Vec3::new(-v.z, 0., v.x),
            out: v,
            w: b.hu as f32,
            d: b.hv as f32,
            dark: b.style.crest == Some(Crest::Basalt),
        };
        roof.braces(&mut batch, height)?;
        roof.courses(&mut batch, height, b.floors, b.floor_h as f32)?;
        let temple = b.sanctuary.is_some();
        let great = temple || matches!(b.kind, BuildingKind::Hall | BuildingKind::Inn);
        let tiers = if great {
            3
        } else if b.kind == BuildingKind::Cottage {
            1
        } else {
            2
        };
        let rise = if great {
            2.65
        } else {
            1.8 + (b.seed % 6) as f32 * 0.14
        };
        for j in 0..tiers {
            let taper = 1. - 0.21 * j as f32;
            roof.scales(
                &mut batch,
                j as f32 * rise * 0.68,
                taper,
                rise,
                j + 1 == tiers && !temple,
            )?;
        }
        if let Some(sa) = b.sanctuary {
            spire::first_flame(&mut batch, base + Y * sa.h as f32, u, v)?;
        }
    }
    batch.publish(art, Place::new(x as f32, 0., z as f32))
}

struct Mantle {
    curve: Crescent,
    at: Vec3,
    along: Vec3,
    out: Vec3,
    w: f32,
    d: f32,
    dark: bool,
}

impl Mantle {
    fn bent(&self, p: Vec3) -> Vec3 {
        let local = p - self.at;
        let a = local.dot(self.along);
        let v = local.dot(self.out);
        p + self.out * (self.curve.map(a as f64, v as f64) as f32 - v)
    }

    // Follow the swept floor at the eave and curl into a spiked ridge.
    fn scales(
        &self,
        batch: &mut Batch,
        lift: f32,
        taper: f32,
        rise: f32,
        cap: bool,
    ) -> EngineResult<()> {
        let centre = self.at + Y * lift + self.along * (1. - taper) * self.w * 0.5;
        let high = self.bent(centre + Y * rise * 1.52 + self.along * self.w * 0.44);
        let bronze = rgb(221, 137, 56);
        let basalt = rgb(55, 40, 47);
        let red = if self.dark {
            rgb(122, 57, 38)
        } else {
            rgb(173, 57, 29)
        };
        let point = |i: usize| {
            let a = TAU * i as f32 / 24.;
            let (s, c) = a.sin_cos();
            let dir = self.along * c * (self.w + 1.23) + self.out * s * (self.d + 1.23);
            let edge = dir * taper / (c.powi(6) + s.powi(6)).powf(1. / 6.);
            let tip = if i % 2 == 0 { 1. } else { 0. };
            let curl = c.max(0.).powi(4);
            let p =
                centre + edge * (0.94 + 0.06 * tip) + Y * (0.12 + 0.35 * tip + curl * rise * 0.67);
            let shoulder = centre + edge * 0.64 + Y * (rise * (0.64 + 0.09 * tip + 0.4 * curl));
            let neck =
                centre + edge * 0.32 + self.along * self.w * 0.23 + Y * rise * (0.91 + 0.2 * c);
            [
                centre + edge * 0.66 - Y * 0.04,
                p - Y * 0.31,
                p - Y * 0.17,
                p,
                shoulder,
                neck,
            ]
            .map(|p| self.bent(p))
        };
        for i in 0..24 {
            let (a, b) = (point(i), point(i + 1));
            let face = if i % 2 == 0 {
                red
            } else {
                red.lerp(basalt, 0.27)
            };
            for (j, tint) in [basalt, bronze, basalt, face, basalt]
                .into_iter()
                .enumerate()
            {
                let mesh = if j == 1 {
                    &mut batch.frame
                } else {
                    &mut batch.masonry
                };
                sheet(mesh, [a[j], b[j], b[j + 1], a[j + 1]], tint)?;
            }
            if cap {
                panel(&mut batch.frame, [a[5], b[5], high], face)?;
            }
            if i % 4 == 0 {
                rib(
                    &mut batch.frame,
                    [(a[3], 0.085), (a[4], 0.073), (a[5], 0.032)],
                    bronze,
                )?;
            }
        }
        if cap {
            let tail = high - self.along * 0.8 - Y * 0.8;
            rib(
                &mut batch.frame,
                [
                    (tail, 0.44),
                    (high, 0.34),
                    (high + self.along * 1.2 + Y * 0.37, 0.16),
                    (high + self.along * 1.85 + Y * 1.16, 0.018),
                ],
                bronze,
            )?;
        }
        Ok(())
    }

    fn braces(&self, batch: &mut Batch, h: f32) -> EngineResult<()> {
        // Engaged buttresses clasp the four wall corners. All projections
        // above the pavement flare out only at the top of the wall.
        for i in [-1., 1.] {
            for j in [-1., 1.] {
                let x = self.along * i;
                let z = self.out * j;
                let p = self.bent(self.at + x * self.w + z * self.d);
                let f = (x + z) * 0.7;
                let foot = p - Y * (h + 0.2);
                rib(
                    &mut batch.masonry,
                    [
                        (foot, 0.49),
                        (p - Y * (h - 0.64), 0.38),
                        (p - Y * 0.64, 0.24),
                        (p + f * 0.41 + Y * 0.14, 0.47),
                    ],
                    rgb(64, 43, 47),
                )?;
                rib(
                    &mut batch.frame,
                    [
                        (foot + f * 0.42, 0.09),
                        (p + f * 0.22 - Y * 0.67, 0.068),
                        (p + f * 0.87 + Y * 0.2, 0.12),
                    ],
                    rgb(208, 122, 41),
                )?;
            }
        }
        Ok(())
    }
}
