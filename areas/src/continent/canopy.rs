//! The upper city's shelf and its river share one local frame with the
//! walk from the lower market. A platform never flattens the town below.
mod banks;
use super::{smoothstep, Continent};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Crystal,
    Arbor,
}

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
pub struct Site {
    pub style: Style,
    /// East, rise above the market and south, in metres.
    pub offset: [f32; 3],
    pub approach: String,
    pub plan: Option<Plan>,
}

/// Local metres, mature height and seed for each founding tree. Street
/// ends are tree indices, followed by the central court.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub trees: [(f32, f32, f32, f32, u64); 14],
    pub streets: Vec<(usize, usize)>,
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

#[derive(Clone, Copy, Debug, engine_shelf::Keep)]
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

/// How far a grove's ground reaches from its origin: across (x) and back
/// and ahead (z).
const REACH_X: f32 = 360.;
const REACH_Z: [f32; 2] = [-220., 525.];

/// The ground each canopy town of the map lays out (as [`Grove::contains`]),
/// as rings, before the land is made: its approach is built for its road as
/// drawn, so no road winds there.
pub(super) fn grounds(map: &crate::world::WorldMap) -> Vec<Vec<[f32; 2]>> {
    map.places
        .iter()
        .filter_map(|p| {
            let o = p.canopy.as_ref()?.origin(p.at, 0.);
            let (x0, x1) = (o[0] - REACH_X, o[0] + REACH_X);
            let (z0, z1) = (o[2] + REACH_Z[0], o[2] + REACH_Z[1]);
            Some(vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]])
        })
        .collect()
}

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
        let v = z - self.origin[2];
        let offset = match self.style {
            Style::Crystal => 14. * (v * 0.029).sin(),
            Style::Arbor => {
                // Both turns finish clear of the lips and plunge pools.
                // Keep the heart tree on the western shelf for its whole spread.
                let bend = smoothstep(4., 54., v) * (1. - smoothstep(205., 292., v));
                let stream = 12. * (v * 0.027).sin();
                let reach = 63. + 10. * (v * 0.043 + 2.5).sin();
                stream + (reach - stream) * bend
            }
        };
        self.origin[0] + offset
    }
    pub fn level(&self, z: f32) -> f32 {
        FALLS
            .iter()
            .filter(|l| z >= self.origin[2] + l.z)
            .fold(self.origin[1] - 52., |level, l| level + l.height)
    }

    pub fn contains(&self, x: f32, z: f32) -> bool {
        let dz = z - self.origin[2];
        (x - self.origin[0]).abs() <= REACH_X && (REACH_Z[0]..=REACH_Z[1]).contains(&dz)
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
        let plateau = original + (shoulder - original) * slope;
        original + (self.carve(x, z, plateau) - original) * edge
    }
}
