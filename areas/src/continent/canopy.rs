//! The upper city's shelf and its river share one local frame with the
//! walk from the lower market. A platform never flattens the town below.
use super::{smoothstep, Continent};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Crystal,
    Arbor,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Site {
    pub style: Style,
    /// East, rise above the market and south, in metres.
    pub offset: [f32; 3],
    pub approach: String,
}

impl Site {
    /// The common-knowledge landmark is also the actual first step of the climb.
    pub(crate) fn entrance(
        &self,
        map: &crate::world::WorldMap,
        [x, z]: [f32; 2],
    ) -> Option<[f32; 2]> {
        let p = map
            .places
            .iter()
            .find(|p| p.id == self.approach && p.kind == "landmark")?;
        let run = p.at[0] - x;
        (run > 0. && self.offset[0] > run + 152. && p.at[1] == z).then_some(p.at)
    }

    /// Shared by the terrain survey and the people standing above it.
    pub fn origin(&self, [x, z]: [f32; 2], market_y: f32) -> [f32; 3] {
        let [dx, lift, dz] = self.offset;
        [x + dx, market_y + lift, z + dz]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Grove {
    pub town: usize,
    pub style: Style,
    pub origin: [f32; 3],
    pub entry: [f32; 3],
}

pub const MOUTH: f32 = -150.;
pub const SOURCE: f32 = 450.;

#[derive(Clone, Copy)]
pub struct Drop {
    pub z: f32,
    pub height: f32,
    pub width: f32,
    pub speed: f32,
    pub split: Option<f32>,
}

pub const FALLS: [Drop; 4] = [
    Drop {
        z: 64.,
        height: 35.,
        width: 43.,
        speed: 5.2,
        split: Some(6.),
    },
    Drop {
        z: 168.,
        height: 12.,
        width: 31.,
        speed: 3.8,
        split: None,
    },
    Drop {
        z: 198.,
        height: 9.,
        width: 18.,
        speed: 3.2,
        split: None,
    },
    Drop {
        z: 316.,
        height: 16.,
        width: 36.,
        speed: 4.3,
        split: Some(-7.),
    },
];

impl Grove {
    pub(super) fn survey(c: &Continent) -> Vec<Self> {
        c.map
            .places
            .iter()
            .enumerate()
            .filter_map(|(town, p)| {
                let site = p.canopy.as_ref()?;
                let [x, z] = p.at;
                let [foot, road] = site.entrance(&c.map, p.at)?;
                Some(Self {
                    town,
                    style: site.style,
                    origin: site.origin(p.at, c.height(x, z)),
                    entry: [foot, c.height(foot, road), road],
                })
            })
            .collect()
    }

    pub fn center(&self, z: f32) -> f32 {
        self.origin[0] + 14. * ((z - self.origin[2]) * 0.029).sin()
    }
    pub fn level(&self, z: f32) -> f32 {
        FALLS
            .iter()
            .filter(|l| z >= self.origin[2] + l.z)
            .fold(self.origin[1] - 52., |level, l| level + l.height)
    }

    pub fn contains(&self, x: f32, z: f32) -> bool {
        let dz = z - self.origin[2];
        (x - self.origin[0]).abs() <= 360. && (-220. ..=525.).contains(&dz)
    }

    pub fn water(&self, x: f32, z: f32) -> Option<f32> {
        ((MOUTH..=SOURCE).contains(&(z - self.origin[2])) && (x - self.center(z)).abs() < 39.)
            .then(|| self.level(z))
    }

    /// A narrow lane through ground scatter along the climbing street.
    pub fn path(&self, x: f32, z: f32) -> bool {
        let dx = x - self.entry[0];
        let length = self.origin[0] - 67. - self.entry[0];
        if dx < -55. || dx > length {
            return false;
        }
        let t = (dx / length).max(0.);
        (z - self.entry[2] - t * (self.origin[2] - self.entry[2])).abs() < 13.
    }

    pub fn grade(&self, x: f32, z: f32, original: f32) -> f32 {
        if !self.contains(x, z) {
            return original;
        }
        let u = x - self.origin[0];
        let v = z - self.origin[2];
        // Ease into the mountain on the far bank. The west end of the
        // approach stays flush with the actual road.
        let edge = (1. - smoothstep(277., 360., u.abs()))
            * smoothstep(-220., -165., v)
            * (1. - smoothstep(460., 525., v));
        let slope = smoothstep(self.entry[0] + 8., self.origin[0] - 144., x)
            .max(smoothstep(-80., 0., v) * smoothstep(-340., -270., u));
        let shoulder = self.origin[1] + v.max(0.) * 0.116 + 7. + 1.2 * (u * 0.09 + v * 0.07).sin();
        let mut plateau = original + (shoulder - original) * slope;
        if u.abs() < 64. {
            let d = (x - self.center(z)).abs();
            let y = self.level(z);
            // Weather the banks in world space so the two ravines have
            // different silhouettes. Preserve the width at each spill lip.
            let crags = crate::noise::fbm2(0xc18f, x / 21., z / 19., 3);
            let mut radius = 20. + 5. * crags;
            let mut bed = y - 8.;
            let mut ridge = 0_f32;
            for l in FALLS {
                let dz = v - l.z;
                let blend = (1. - dz.abs() / if dz >= 0. { 16. } else { 27. }).max(0.);
                radius += (l.width * 0.5 + if dz < 0. { 6. } else { 0. } - radius) * blend;
                if (0. ..6.).contains(&dz) {
                    bed += (y - 0.55 - bed) * (1. - dz / 6.).powi(2);
                }
                if let Some(mid) = l.split {
                    let at = (x - self.center(z) - mid).hypot(dz * 0.45);
                    ridge = ridge
                        .max((1. - at / 3.8).max(0.) * if dz < 0. { l.height + 12. } else { 9. });
                }
            }
            let bank = plateau.max(y + 4.);
            let shore = smoothstep(radius - 1., radius + 12., d);
            let strata = crate::noise::fbm2(0xbade, x / 6., z / 8., 3);
            let shore = shore
                + shore * (1. - shore) * (strata * 0.7 + (23. * shore + v * 0.22).sin() * 0.16);
            let cap = smoothstep(MOUTH - 1., MOUTH + 12., v)
                * (1. - smoothstep(SOURCE - 12., SOURCE + 1., v));
            let channel = bed + (bank - bed) * shore + ridge;
            plateau += (channel - plateau) * cap * (1. - smoothstep(35., 46., d));
        }
        original + (plateau - original) * edge
    }
}
