//! Profiles in local coordinates. +x faces downhill or towards open sea.
//! A process shapes a group of landforms, never a repeated prop.
use super::Site;
use crate::{
    noise::{noise2, smoothstep as ease, Rng},
    recipes::{RegionRecipe, Stone},
    world::{Region, P2},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(super) enum Form {
    Headland,
    Stacks,
    Cirque,
    Spurs,
    Moraine,
    Hogbacks,
    Amphitheatre,
    Wash,
    Vent,
    Fault,
    Swales,
    Oxbow,
    Tor,
    Sink,
    Terraces,
}
use Form::*;

pub(super) fn habitat(r: &Region, recipe: &RegionRecipe, shore: bool) -> &'static [Form] {
    let rock = recipe.scatter.as_ref().map(|s| s.stone).unwrap_or_default();
    let woodland = recipe
        .scatter
        .as_ref()
        .and_then(|s| s.trees)
        .unwrap_or(r.look.trees);
    if shore && (r.cliffs || r.look.rocks > 0.8) {
        return &[Headland, Stacks, Spurs, Amphitheatre];
    }
    if recipe.relief.as_ref().is_some_and(|s| s.hollows > 0.) || r.base_m < 17. {
        return &[Swales, Oxbow, Terraces, Moraine];
    }
    if rock == Stone::Chalk {
        return &[Sink, Amphitheatre, Swales, Terraces, Spurs];
    }
    if r.base_m > 85. && rock == Stone::Granite {
        return &[Cirque, Hogbacks, Spurs, Tor, Moraine, Fault];
    }
    if rock == Stone::Sandstone || r.look.dry > 0.55 {
        return &[Wash, Fault, Amphitheatre, Vent, Hogbacks, Terraces];
    }
    if woodland > 1.3 {
        return &[Spurs, Tor, Sink, Oxbow, Amphitheatre, Terraces];
    }
    if r.look.rocks > 0.75 {
        return &[Tor, Vent, Fault, Spurs, Hogbacks, Moraine];
    }
    &[Swales, Oxbow, Moraine, Terraces, Spurs]
}

fn ridge(x: f32, width: f32) -> f32 {
    (1. - x.abs() / width).max(0.)
}
fn bench(x: f32, width: f32) -> f32 {
    ease(width, 0.65 * width, x.abs())
}

impl Site {
    // Harder beds outlast their neighbours. Vary their spacing, dip and
    // exposed length individually, keeping a shared direction of strike.
    fn beds(&self, along: f32, across: f32, flat: bool) -> f32 {
        let mut rng = Rng::new(self.seed ^ 0xbed5);
        let mut crest = 0.0_f32;
        let spacing = 1.35 / self.count;
        let mut offset = -1.;
        while offset < 1. {
            let width = spacing * rng.range([0.31, 0.78]);
            let height = rng.range([0.38, 1.]);
            let middle = rng.range([-0.5, 0.5]);
            let length = rng.range([0.45, 1.2]);
            let run = along - middle;
            let d = across - offset + run * rng.range([-0.16, 0.16]);
            let shape = if flat {
                bench(d, width)
            } else {
                ridge(d, width)
            };
            crest = crest.max(shape * height * ease(length, 0.15, run.abs()));
            offset += spacing * rng.range([0.64, 1.38]);
        }
        crest
    }

    pub(super) fn profile(&self, [dx, dz]: P2) -> f32 {
        let [a, b] = self.axis;
        let u = (a * dx + b * dz) / self.radius;
        let v = (a * dz - b * dx) / (self.radius * self.breadth);
        let fade = ease(1., 0.43, u * u + v * v);
        if fade <= 0. {
            return 0.;
        }
        let crinkle = noise2(self.seed, u * 6., v * 6.);
        let x = u + 0.12 * noise2(self.seed ^ 11, u * 2., v * 2.) + self.bend * v * v;
        let y = v + 0.13 * noise2(self.seed ^ 13, u * 2., v * 2.) + self.bend * u * u;
        let r = (x * x + y * y).sqrt() + 0.055 * crinkle;
        let n = self.count;
        let channel = y + 0.22 * (n * x).sin();
        let h = match self.form {
            // A promontory with a broken spine and one high shoulder.
            Headland => {
                ridge(y, 0.48 - 0.18 * x) * ease(0.78, 0.36, x)
                    + 0.4 * ridge(y - 0.44, 0.27) * ease(0.3, -0.5, x)
            }
            Stacks => {
                bench(y, 0.29) * self.beds(y, x, true) * (0.86 - 0.22 * x)
                    + 0.35 * bench(y + 0.5, 0.22) * self.beds(y + 0.5, x + 0.16, true)
            }
            // Bowl open on the downhill side, with a steep inner headwall.
            Cirque => {
                ease(0.24, 0.48, r) * ease(0.85, 0.5, r) * ease(0.64, 0.08, x)
                    - 0.25 * bench(r, 0.31)
            }
            Spurs => {
                (0.62 - 0.35 * x) * (0.2 + self.beds(x, y / (1.15 + 0.54 * x), false))
                    + 0.24 * ridge(x + 0.52, 0.25)
            }
            Moraine => {
                0.62 * ridge(x + 0.45 * y * y + 0.22, 0.29)
                    + 0.34 * ridge(x + 0.68 * y * y - 0.35, 0.2)
            }
            Hogbacks => self.beds(x, y + 0.13 * x, false),
            Amphitheatre => ease(0.4, 0.57, r) * ease(0.55, -0.12, x) * (0.85 + 0.13 * crinkle),
            // Tributaries join the main wash on the downstream half.
            Wash => {
                0.52 - 0.76 * ridge(channel, 0.25)
                    - 0.41 * ridge(channel.abs() + 0.68 * x - 0.12, 0.15) * ease(0.15, -0.23, x)
            }
            Vent => {
                ridge(r - 0.4, 0.47) * ease(0.04, 0.27, y.abs() + 0.39 - x) * ease(0.15, 0.34, r)
            }
            Fault => {
                ease(0.12, -0.06, x + if y > 0. { 0.23 } else { -0.1 }) * ease(0., 0.22, y.abs())
                    - 0.18 * ridge(y, 0.24)
            }
            Swales => 0.37 * (n * 3.1 * channel).cos() + 0.21 * (x * n).sin(),
            Oxbow => {
                0.38 * ridge(r - 0.58, 0.23) - 0.39 * ridge(r - 0.32, 0.16) * ease(0.43, 0., x)
            }
            Tor => {
                let mut peak = 0.0_f32;
                for (cx, cy, w, h) in [
                    (0., 0., 0.35, 1.),
                    (0.36, -0.33, 0.22, 0.6),
                    (-0.4, 0.23, 0.29, 0.75),
                ] {
                    let d = (x - cx)
                        .abs()
                        .max((y - cy).abs())
                        .max(0.67 * (x + y - cx - cy).abs());
                    peak = peak.max(h * (0.6 * bench(d, w) + 0.4 * ridge(d, w * 1.7)));
                }
                peak
            }
            Sink => {
                -0.78 * ease(0.54, 0.13, r) + 0.2 * ridge(r - 0.55, 0.18)
                    - 0.28 * bench(x - 0.57, 0.17) * bench(y, 0.23)
            }
            Terraces => {
                0.29 * (ease(0.46, 0.32, x) + ease(0.1, -0.06, x) + ease(-0.23, -0.35, x))
                    * ease(0., 0.29, channel.abs())
            }
        };
        fade * h * (1. + 0.13 * crinkle)
    }
}
