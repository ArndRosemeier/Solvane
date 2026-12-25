//! What lies in and along running water: stones that break the surface of a
//! riffle and of every steep brook, cobbles and shingle on the bars inside
//! the bends, wood the floods left there, ferns and rushes on the banks.
//!
//! Laid step by step along the course itself ([`Continent::river_steps`]),
//! by what the water does there, so a stone stands where the river is
//! shallow and a pool stays clear. The references and what they teach are
//! in `calibration/rivers`.
use super::{fracture, Land, PEBBLE};
use engine::{prelude::*, stream::Tile};
use solvane_areas::{
    continent::{Continent, RiverStep},
    noise::{hash3, smoothstep, unit, Rng},
    recipes::Stone,
};

const SALT: u64 = 0x57_4EA7;
/// Lies flat on the ground and is made that way (`strand`).
const SHINGLE: &str = "strand_shingle";
const STICKS: &str = "strand_sticks";
const DRIFTWOOD: &str = "strand_driftwood";

/// Stones up to this size (as a scale of the 2 m rock models) are cobbles:
/// models of their own that are not drawn from far off, and that nobody
/// bumps into.
pub(super) const COBBLE: f32 = 0.22;

/// The cobbles made of a rock shape's models.
pub(super) fn cobble_of(shape: &str) -> Option<&'static str> {
    match shape {
        "block" => Some("cobble_block"),
        "slab" => Some("cobble_slab"),
        _ => None,
    }
}

/// The bedded rocks' rubble is half a metre across as made.
const RUBBLE_M: f32 = 0.5;

/// One thing to lay: what, which of its kind, where, its size and how much
/// of it is sunk into the bed.
struct Find {
    kind: &'static str,
    key: u64,
    at: [f32; 2],
    size: f32,
    /// How flat it lies, 1 as made.
    flat: f32,
    sunk: f32,
    yaw: f32,
    stone: bool,
}

/// Lay a tile's share.
pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile, free: &dyn Fn(f32, f32) -> bool) {
    let (min, max) = (tile.min(), tile.max());
    // (A find may lie across the tile's edge from its step.)
    const WIDE: f32 = 32.0;
    let steps = c.river_steps([min.x - WIDE, min.y - WIDE], [max.x + WIDE, max.y + WIDE]);
    for step in steps {
        for f in finds(c, &step) {
            let [x, z] = f.at;
            if !tile.contains(x, z) || !free(x, z) || !open(c, x, z) {
                continue;
            }
            let Some(model) = land.models.fallen_at(c, f.kind, x, z, f.key) else {
                continue;
            };
            let y = c.drawn_height(x, z) - f.sunk * f.size;
            let mut place = Place::new(x, y, z).with_yaw_deg(f.yaw);
            place = if f.stone {
                place.with_stretch(Vec3::new(f.size, f.size * f.flat, f.size))
            } else {
                place.with_scale(f.size)
            };
            if f.stone && !fracture::of_the_wall(f.kind) {
                place = place.with_tint(washed(c, x, z, f.key));
            }
            if f.stone && f.size > COBBLE && !f.kind.ends_with("_rubble") {
                land.stand(tile, model, place);
            } else {
                tile.place(model, place);
            }
        }
    }
}

/// The colour of a stone the water has washed: half its region's own, paler
/// and greyer than what weathers on a hill, and no two quite alike.
fn washed(c: &Continent, x: f32, z: f32, key: u64) -> Color {
    let recipe = c
        .recipes
        .recipes
        .get(c.stone_region(x, z))
        .and_then(|r| r.as_ref());
    let own = recipe
        .and_then(|r| r.scatter.as_ref()?.rock_tint)
        .map_or(Color::WHITE, Color::from);
    let light = 1.0 + 0.5 * unit(key.rotate_left(17));
    let grey = unit(key.rotate_left(31));
    let part = |own: f32, wash: f32| 0.5 * (1.0 + own) * light * (1.0 + grey * (wash - 1.0));
    Color {
        r: part(own.r, 0.96),
        g: part(own.g, 1.1),
        b: part(own.b, 1.32),
        a: 1.0,
    }
}

/// Off the roads, their bridges and fords, and off the authored patch.
fn open(c: &Continent, x: f32, z: f32) -> bool {
    c.patch_at(x, z).is_none()
        && c.road_at(x, z)
            .is_none_or(|r| r.distance > r.width_m * 0.5 + 1.2)
        && !c.under_deck(x, z)
        && c.mapped_lake(x, z).is_none()
}

fn finds(c: &Continent, step: &RiverStep) -> Vec<Find> {
    let mut rng = Rng::new(hash3(
        c.map.seed ^ SALT,
        step.key.0 as i64,
        step.key.1 as i64,
    ));
    let region = c.stone_region(step.at[0], step.at[1]);
    let scatter = c
        .recipes
        .recipes
        .get(region)
        .and_then(|r| r.as_ref()?.scatter.as_ref());
    let stone = scatter.map(|s| s.stone).unwrap_or_default();
    let mut out = vec![];
    let mut lay = Lay {
        step,
        rng: &mut rng,
        stone,
        out: &mut out,
    };
    if step.brook {
        lay.brook(scatter.map_or(0.0, |s| s.ferns));
    } else {
        lay.river();
    }
    out
}

struct Lay<'a> {
    step: &'a RiverStep,
    rng: &'a mut Rng,
    stone: Stone,
    out: &'a mut Vec<Find>,
}

impl Lay<'_> {
    /// `t` across the channel: 0 its middle, -1 and 1 the water's edges.
    fn put(&mut self, kind: &'static str, t: f32, size: f32, flat: f32, sunk: f32, stone: bool) {
        let s = self.step;
        let run = self.rng.range([-0.5, 0.5]) * s.length_m;
        let off = t * s.reach.width_m * 0.5;
        let [ax, az] = s.along;
        let at = [s.at[0] + ax * run - az * off, s.at[1] + az * run + ax * off];
        let (key, yaw) = (self.rng.next_u64(), self.rng.range([0.0, 360.0]));
        let size = if kind.ends_with("_rubble") {
            size * 2.0 / RUBBLE_M
        } else {
            size
        };
        self.out.push(Find {
            kind,
            key,
            at,
            size,
            flat,
            sunk,
            yaw,
            stone,
        });
    }

    /// A stone the water has had for a while: rounder than what lies on a
    /// hill, where the rock allows it.
    fn worn(&mut self, size: f32) -> &'static str {
        let roll = self.rng.next_u64();
        if size <= COBBLE {
            return match self.stone {
                Stone::Granite => {
                    ["cobble_block", "cobble_slab", "cobble_slab", PEBBLE][(roll % 4) as usize]
                }
                bedded => fracture::rubble_stone(roll as usize, bedded),
            };
        }
        match self.stone {
            Stone::Granite if unit(roll) < 0.35 => "boulder",
            Stone::Sandstone if unit(roll) < 0.35 => "sand_boulder",
            other => fracture::loose_stone(roll >> 7, other),
        }
    }

    /// Many small ones and a few large.
    fn size(&mut self, [least, most]: [f32; 2]) -> f32 {
        let t = self.rng.f32();
        least + (most - least) * t * t
    }

    fn some(&mut self, mean: f32) -> u32 {
        (mean + self.rng.f32()).floor().max(0.0) as u32
    }

    fn brook(&mut self, ferns: f32) {
        let s = *self.step;
        if s.reach.ford > 0.6 {
            return;
        }
        let steep = smoothstep(0.03, 0.16, s.grade);
        let riffle = s.reach.width_m.min(4.0) * (0.35 + 0.5 * s.riffle.max(0.0) + 0.9 * steep);
        // Stones along both edges and through the shallows.
        for _ in 0..self.some(2.6 * riffle) {
            let t = self.rng.range([-1.25, 1.25]);
            let size = self.size([0.07, 0.2]) * (1.0 + 0.8 * steep);
            let kind = self.worn(size);
            self.put(kind, t, size, 0.72, 0.18, true);
        }
        // Boulders the steps are built of.
        for _ in 0..self.some(0.12 + 1.3 * steep) {
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let t = side * self.rng.range([0.55, 1.5]);
            let size = self.size([0.2, 0.36 + 0.3 * steep]);
            let kind = self.worn(size);
            self.put(kind, t, size, 0.8, 0.25, true);
        }
        for _ in 0..self.some(2.2) {
            let t = self.rng.range([-1.1, 1.1]);
            let size = self.rng.range([0.3, 0.9]);
            self.put(PEBBLE, t, size, 0.8, 0.05, true);
        }
        if self.rng.chance(0.2) {
            let t = self.rng.range([-0.9, 0.9]);
            self.put(SHINGLE, t, 1.0, 1.0, 0.0, false);
        }
        for _ in 0..self.some(1.5 * ferns) {
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let t = side * (1.0 + self.rng.range([0.7, 2.4]) / (0.5 * s.reach.width_m));
            let size = self.rng.range([0.6, 1.1]);
            self.put("fern", t, size, 1.0, 0.0, false);
        }
        if self.rng.chance(0.03) {
            self.put(STICKS, 0.9, 1.1, 1.0, 0.0, false);
        }
    }

    fn river(&mut self) {
        let s = *self.step;
        let wide = s.reach.width_m;
        let steep = smoothstep(0.01, 0.06, s.grade);
        // Boulders in the riffles and the rapids, in loose bars across.
        let shallow = smoothstep(0.1, 0.5, s.riffle).max(steep);
        for _ in 0..self.some(0.3 * wide.min(26.0) * shallow) {
            let t = self.rng.range([-0.95, 0.95]);
            let size = self.size([0.25, 0.75])
                * (1.0 + 0.8 * steep)
                * s.reach.depth_m.clamp(0.5, 1.5).sqrt();
            let kind = self.worn(size);
            self.put(kind, t, size, 0.85, 0.2, true);
        }
        // The bar inside a bend, and the island: cobbles and shingle.
        let bend = s.reach.bend;
        let bar = smoothstep(0.25, 0.7, bend.abs());
        let inside = -bend.signum();
        for _ in 0..self.some(8.0 * bar) {
            let t = inside * self.rng.range([0.45, 1.08]);
            if self.rng.chance(0.35) {
                self.put(SHINGLE, t, 1.25, 1.0, 0.0, false);
            } else {
                let size = self.size([0.07, 0.26]);
                let kind = self.worn(size);
                self.put(kind, t, size, 0.7, 0.2, true);
            }
        }
        if self.rng.chance(0.09 * bar) {
            let size = self.rng.range([0.9, 1.5]);
            self.put(DRIFTWOOD, inside * 0.8, size, 1.0, 0.05, false);
        }
        for _ in 0..self.some(6.0 * s.reach.isle) {
            let t = self.rng.range([-0.4, 0.5]);
            let size = self.size([0.1, 0.4]);
            let kind = self.worn(size);
            self.put(kind, t, size, 0.75, 0.2, true);
        }
        // Stones here and there along both waterlines.
        for _ in 0..self.some(2.0) {
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let t = side * (1.0 + self.rng.range([-1.6, 1.2]) / (0.5 * wide));
            let size = self.size([0.08, 0.4]);
            let kind = self.worn(size);
            self.put(kind, t, size, 0.72, 0.25, true);
        }
    }
}
