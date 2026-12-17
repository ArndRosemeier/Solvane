//! Where a pool's water stands: the carved hollow under its level that is
//! joined to its middle, the way water poured in at the middle would fill
//! it. A circle of water in a room whose floor runs on under the level ends
//! in mid-air (the old way: a sheet that stopped in a staircase of cells
//! over a dry floor two metres under its surface); a hollow fills to its
//! walls and to where its floor climbs out.
//!
//! One answer for everyone: [`Warren::water_level`] (swimming, what may
//! stand where) and the game's still water read the same corners.

use super::{Pool, Warren};

/// Corners of the flood grid, metres apart.
pub const FLOOD_CELL_M: f32 = 0.5;
/// How far past its `radius_m` a pool may fill before it counts as spilled
/// (a hollow that is not closed under the level).
pub const FLOOD_REACH_M: f32 = 20.0;
/// Corners sampled round the water: the bank the still water runs on under
/// the ground (three cells) and a margin.
const PAD_CELLS: usize = 5;
/// How far under the level a floor is looked for (a deeper hollow is
/// counted this deep).
const FLOOR_REACH_M: f32 = 40.0;

/// What lies under one corner, seen from just under the level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Under {
    /// Carved air with its floor at this height, under the level.
    Floor(f32),
    /// Rock at the level: the bank (the ground stands at or above the water).
    Rock,
}

/// A pool's water on a grid of corners `FLOOD_CELL_M` apart.
#[derive(Clone, Debug)]
pub struct Flood {
    pub level: f32,
    /// Corner (0, 0): x, z.
    pub min: [f32; 2],
    pub nx: usize,
    pub nz: usize,
    under: Vec<Under>,
    wet: Vec<bool>,
    /// The water reached its reach: the hollow is not closed.
    pub spilled: bool,
}

impl Flood {
    /// Fill `pool` over `warren`'s carved air.
    pub(super) fn of(warren: &Warren, pool: &Pool) -> Self {
        let c = FLOOD_CELL_M;
        let half = ((pool.radius_m + FLOOD_REACH_M) / c).ceil() as i64;
        let n = (2 * half + 1) as usize;
        let origin = [pool.at[0] - half as f32 * c, pool.at[1] - half as f32 * c];
        let sample = |i: usize, j: usize| {
            let p = [
                origin[0] + i as f32 * c,
                pool.level - 0.05,
                origin[1] + j as f32 * c,
            ];
            if warren.open(p) <= 0.0 {
                return Under::Rock;
            }
            let floor = warren.floor_below(p, FLOOR_REACH_M);
            Under::Floor(floor.unwrap_or(pool.level - FLOOR_REACH_M))
        };
        let mut seen: Vec<Option<Under>> = vec![None; n * n];
        let get = |i: usize, j: usize, seen: &mut Vec<Option<Under>>| {
            *seen[j * n + i].get_or_insert_with(|| sample(i, j))
        };
        // Start at the wet corner nearest the middle, within its radius.
        let mid = half as usize;
        let ring = (pool.radius_m / c).ceil() as usize;
        let mut start = None;
        'find: for r in 0..=ring.min(mid) {
            for j in mid - r..=mid + r {
                for i in mid - r..=mid + r {
                    if i.abs_diff(mid).max(j.abs_diff(mid)) == r
                        && matches!(get(i, j, &mut seen), Under::Floor(_))
                    {
                        start = Some((i, j));
                        break 'find;
                    }
                }
            }
        }
        let mut wet = vec![false; n * n];
        let mut spilled = false;
        let mut todo: Vec<(usize, usize)> = start.into_iter().collect();
        while let Some((i, j)) = todo.pop() {
            if wet[j * n + i] || !matches!(get(i, j, &mut seen), Under::Floor(_)) {
                continue;
            }
            wet[j * n + i] = true;
            if i == 0 || j == 0 || i + 1 == n || j + 1 == n {
                spilled = true;
                continue;
            }
            todo.extend([(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)]);
        }
        // Keep the box round the water, with the bank's margin.
        let (mut lo, mut hi) = ([n, n], [0, 0]);
        for (k, _) in wet.iter().enumerate().filter(|(_, w)| **w) {
            let (i, j) = (k % n, k / n);
            lo = [lo[0].min(i), lo[1].min(j)];
            hi = [hi[0].max(i), hi[1].max(j)];
        }
        if lo[0] > hi[0] {
            return Self {
                level: pool.level,
                min: pool.at,
                nx: 0,
                nz: 0,
                under: vec![],
                wet: vec![],
                spilled,
            };
        }
        let lo = [
            lo[0].saturating_sub(PAD_CELLS),
            lo[1].saturating_sub(PAD_CELLS),
        ];
        let hi = [
            (hi[0] + PAD_CELLS).min(n - 1),
            (hi[1] + PAD_CELLS).min(n - 1),
        ];
        let (nx, nz) = (hi[0] - lo[0] + 1, hi[1] - lo[1] + 1);
        let mut under = Vec::with_capacity(nx * nz);
        let mut kept = Vec::with_capacity(nx * nz);
        for j in lo[1]..=hi[1] {
            for i in lo[0]..=hi[0] {
                under.push(get(i, j, &mut seen));
                kept.push(wet[j * n + i]);
            }
        }
        Self {
            level: pool.level,
            min: [origin[0] + lo[0] as f32 * c, origin[1] + lo[1] as f32 * c],
            nx,
            nz,
            under,
            wet: kept,
            spilled,
        }
    }

    /// True when no corner is under water.
    pub fn is_empty(&self) -> bool {
        !self.wet.contains(&true)
    }

    /// The far corner of the grid: x, z.
    pub fn max(&self) -> [f32; 2] {
        [
            self.min[0] + (self.nx.max(1) - 1) as f32 * FLOOD_CELL_M,
            self.min[1] + (self.nz.max(1) - 1) as f32 * FLOOD_CELL_M,
        ]
    }

    /// The corner nearest (x, z), `None` off the grid.
    fn corner(&self, x: f32, z: f32) -> Option<usize> {
        let i = ((x - self.min[0]) / FLOOD_CELL_M).round();
        let j = ((z - self.min[1]) / FLOOD_CELL_M).round();
        if !(i >= 0.0 && j >= 0.0 && (i as usize) < self.nx && (j as usize) < self.nz) {
            return None;
        }
        Some(j as usize * self.nx + i as usize)
    }

    /// Whether the water stands over (x, z) (its nearest corner is wet).
    pub fn wet_at(&self, x: f32, z: f32) -> bool {
        self.corner(x, z).is_some_and(|k| self.wet[k])
    }

    /// The floor the still water's sheet stands on at (x, z): the floor
    /// under a wet corner, a height over the level on the bank (rock at the
    /// level), and `None` where a floor lies under the level but the water
    /// does not reach it (a hollow behind dry rock), so the sheet's bank
    /// never runs over it.
    pub fn sheet_floor(&self, x: f32, z: f32) -> Option<f32> {
        let k = self.corner(x, z)?;
        match self.under[k] {
            Under::Floor(f) if self.wet[k] => Some(f),
            Under::Floor(_) => None,
            Under::Rock => Some(self.level + 1.0),
        }
    }
}
