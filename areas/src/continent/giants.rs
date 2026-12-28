//! Woods of a few giant trees far apart instead of many common ones
//! (`scatter.giants` in a region's recipe): where such a tree may stand. The
//! whole region shares one loose lattice, so the trees keep their distance
//! across the borders of the land's tiles. Whether one does stand at a spot
//! the game asks the ground (`solvane_game::land::giants`); whoever lays out
//! something else on the open land keeps off every spot.

use super::Continent;
use crate::noise::{hash3, unit};
use crate::world::P2;
use solvane_base::flat;

/// How far from the middle of its cell a giant may stand, of the cell.
const STRAY: f32 = 0.17;

/// A place for a giant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GiantSpot {
    pub at: P2,
    /// The region whose giant it is.
    pub region: usize,
    /// Its own number, the same whoever asks: its shape, size and heading.
    pub roll: u64,
}

impl Continent {
    /// Every spot for a giant in the box from `min` to `max`.
    pub fn giant_spots(&self, min: P2, max: P2) -> Vec<GiantSpot> {
        let mut out = vec![];
        for (region, recipe) in self.recipes.recipes.iter().enumerate() {
            let giants = recipe.as_ref().and_then(|r| r.scatter.as_ref()?.giants.as_ref());
            let Some(apart) = giants.map(|g| g.apart_m) else {
                continue;
            };
            let seed = self.map.seed ^ 0x61A7 ^ ((region as u64) << 32);
            // Every other row half a cell along: no row lines up with the next.
            let row = |z: f32| (z / apart).floor() as i64;
            for j in row(min[1]) - 1..=row(max[1]) + 1 {
                let shift = if j.rem_euclid(2) == 0 { 0. } else { 0.5 };
                let column = |x: f32| (x / apart - shift).floor() as i64;
                for i in column(min[0]) - 1..=column(max[0]) + 1 {
                    let roll = hash3(seed, i, j);
                    let stray = |k: u64| (unit(hash3(roll, k as i64, 0)) * 2. - 1.) * STRAY;
                    let at = [
                        (i as f32 + 0.5 + shift + stray(1)) * apart,
                        (j as f32 + 0.5 + stray(2)) * apart,
                    ];
                    let inside = (0..2).all(|k| at[k] >= min[k] && at[k] < max[k]);
                    if inside && self.region_index(at[0], at[1]) == region {
                        out.push(GiantSpot { at, region, roll });
                    }
                }
            }
        }
        out
    }

    /// Is a spot for a giant within `reach` metres?
    pub fn near_giant(&self, [x, z]: P2, reach: f32) -> bool {
        self.giant_spots([x - reach, z - reach], [x + reach, z + reach])
            .iter()
            .any(|g| flat::dist(g.at, [x, z]) < reach)
    }
}
