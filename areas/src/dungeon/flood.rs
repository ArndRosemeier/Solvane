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
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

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

/// A pool's water on a grid of corners `FLOOD_CELL_M` apart.
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct Flood {
    pub level: f32,
    /// Corner (0, 0): x, z.
    pub min: [f32; 2],
    pub nx: usize,
    pub nz: usize,
    /// Carved air just under the level at each corner the fill looked at
    /// (the water and the ring round it); `None` where it never looked.
    air: Vec<Option<bool>>,
    wet: Vec<bool>,
    /// The water reached its reach: the hollow is not closed.
    pub spilled: bool,
    /// Corner (0, 0) of the fill's whole grid, and where the kept corners
    /// begin on it: the corner nearest a spot is found on that grid, the
    /// same corner [`Flood::wet_near`] finds.
    origin: [f32; 2],
    lo: [usize; 2],
}

/// Density samples a pool's questions may take from their spots
/// ([`Flood::wet_near`]) before the pool is filled once for all, as a
/// share of the corners under its radius (about what a fill takes that
/// fills the radius): asking never costs much more than filling would.
const NEAR_SHARE: f32 = 0.25;

/// A pool's water as the warren keeps it: filled on the first question
/// that needs the fill, the questions before it answered from their spots
/// while their samples stay within [`NEAR_SHARE`] of a fill.
#[derive(Debug, Default)]
pub(super) struct Water {
    fill: std::sync::OnceLock<Flood>,
    sampled: AtomicUsize,
}

impl engine_shelf::Keep for Water {
    fn put(&self, out: &mut engine_shelf::Out) {
        self.fill.put(out);
        self.sampled.load(Relaxed).put(out);
    }
    fn take(from: &mut engine_shelf::In<'_>) -> Result<Self, engine_shelf::Damaged> {
        use engine_shelf::Keep;
        Ok(Self { fill: Keep::take(from)?, sampled: usize::take(from)?.into() })
    }
}

impl Clone for Water {
    fn clone(&self) -> Self {
        Self {
            fill: self.fill.clone(),
            sampled: AtomicUsize::new(self.sampled.load(Relaxed)),
        }
    }
}

impl Water {
    /// The fill, made on the first call.
    pub(super) fn flood(&self, warren: &Warren, pool: &Pool) -> &Flood {
        self.fill.get_or_init(|| Flood::of(warren, pool))
    }

    /// Whether the water stands over (x, z): [`Flood::wet_at`] of the fill.
    pub(super) fn wet_at(&self, warren: &Warren, pool: &Pool, x: f32, z: f32) -> bool {
        if let Some(flood) = self.fill.get() {
            return flood.wet_at(x, z);
        }
        let corners = std::f32::consts::PI * (pool.radius_m / FLOOD_CELL_M).powi(2);
        let budget = (corners * NEAR_SHARE) as usize;
        let left = budget.saturating_sub(self.sampled.load(Relaxed));
        let (near, samples) = Flood::wet_near(warren, pool, x, z, left);
        self.sampled.fetch_add(samples, Relaxed);
        near.unwrap_or_else(|| self.flood(warren, pool).wet_at(x, z))
    }

    #[cfg(test)]
    pub(super) fn filled(&self) -> bool {
        self.fill.get().is_some()
    }
}

/// The corners a pool's fill may look at: `n` by `n` of them round its
/// middle, corner `half` on each side of it, corner (0, 0) at `origin`.
struct Grid {
    half: i64,
    n: usize,
    origin: [f32; 2],
}

impl Grid {
    fn of(pool: &Pool) -> Self {
        let c = FLOOD_CELL_M;
        let half = ((pool.radius_m + FLOOD_REACH_M) / c).ceil() as i64;
        Self {
            half,
            n: (2 * half + 1) as usize,
            origin: [pool.at[0] - half as f32 * c, pool.at[1] - half as f32 * c],
        }
    }

    /// Air just under the level at corner (i, j) means a floor under it:
    /// one question a corner (the floor's height is the sheet's business,
    /// see [`Flood::sheet_floor`]). Only such a corner can be wet.
    fn air(&self, warren: &Warren, pool: &Pool, i: usize, j: usize) -> bool {
        let c = FLOOD_CELL_M;
        let p = [
            self.origin[0] + i as f32 * c,
            pool.level - 0.05,
            self.origin[1] + j as f32 * c,
        ];
        warren.open(p) > 0.0
    }

    /// The corner nearest (x, z), on or off the grid.
    fn nearest(&self, x: f32, z: f32) -> [i64; 2] {
        [
            ((x - self.origin[0]) / FLOOD_CELL_M).round() as i64,
            ((z - self.origin[1]) / FLOOD_CELL_M).round() as i64,
        ]
    }

    /// Whether the fill goes on from corner (i, j) to its neighbours: not
    /// from the grid's edge, where the water counts as spilled.
    fn inner(&self, i: usize, j: usize) -> bool {
        i > 0 && j > 0 && i + 1 < self.n && j + 1 < self.n
    }

    /// Where the fill starts: the corner with air nearest the middle,
    /// within the pool's radius.
    fn start(
        &self,
        pool: &Pool,
        mut air: impl FnMut(usize, usize) -> bool,
    ) -> Option<(usize, usize)> {
        let mid = self.half as usize;
        let ring = (pool.radius_m / FLOOD_CELL_M).ceil() as usize;
        for r in 0..=ring.min(mid) {
            for j in mid - r..=mid + r {
                for i in mid - r..=mid + r {
                    if i.abs_diff(mid).max(j.abs_diff(mid)) == r && air(i, j) {
                        return Some((i, j));
                    }
                }
            }
        }
        None
    }
}

impl Flood {
    /// Whether `pool`'s water stands over (x, z), the answer of
    /// [`Self::wet_at`] on the whole fill, found from (x, z) itself. The
    /// fill wets a corner it can reach from its start through corners with
    /// air under the level; so a search back from (x, z)'s corner, over
    /// the corners the water could have come through, answers it while
    /// they are few: rock at the level, a sealed hollow, a dry ledge. A
    /// handful of density samples where the fill of a lake takes tens of
    /// thousands. `None` when the search would take more than `limit`
    /// density samples (the spot is in or beside a large water): ask the
    /// fill. Also gives the samples it took.
    pub(super) fn wet_near(
        warren: &Warren,
        pool: &Pool,
        x: f32,
        z: f32,
        limit: usize,
    ) -> (Option<bool>, usize) {
        let g = Grid::of(pool);
        let [i, j] = g.nearest(x, z);
        let n = g.n as i64;
        if !(0..n).contains(&i) || !(0..n).contains(&j) {
            return (Some(false), 0);
        }
        let mut samples = 0;
        // Per corner of the grid: 0 not asked, AIR or ROCK, and FOUND once
        // the search has reached it.
        const AIR: u8 = 1;
        const ROCK: u8 = 2;
        const FOUND: u8 = 4;
        let mut state = vec![0u8; g.n * g.n];
        let air = |state: &mut [u8], samples: &mut usize, i: usize, j: usize| {
            let k = j * g.n + i;
            if state[k] & (AIR | ROCK) == 0 {
                *samples += 1;
                state[k] |= if g.air(warren, pool, i, j) { AIR } else { ROCK };
            }
            state[k] & AIR != 0
        };
        let from = (i as usize, j as usize);
        if limit == 0 {
            return (None, 0);
        }
        if !air(&mut state, &mut samples, from.0, from.1) {
            return (Some(false), 1);
        }
        let start = g.start(pool, |i, j| air(&mut state, &mut samples, i, j));
        let mut todo = vec![from];
        while let Some((i, j)) = todo.pop() {
            if start == Some((i, j)) {
                return (Some(true), samples);
            }
            let next = [
                (i.wrapping_sub(1), j),
                (i + 1, j),
                (i, j.wrapping_sub(1)),
                (i, j + 1),
            ];
            for (a, b) in next {
                if a >= g.n || b >= g.n || !g.inner(a, b) || state[b * g.n + a] & FOUND != 0 {
                    continue;
                }
                if samples >= limit {
                    return (None, samples);
                }
                if air(&mut state, &mut samples, a, b) {
                    state[b * g.n + a] |= FOUND;
                    todo.push((a, b));
                }
            }
        }
        (Some(false), samples)
    }

    /// Fill `pool` over `warren`'s carved air.
    pub(super) fn of(warren: &Warren, pool: &Pool) -> Self {
        let c = FLOOD_CELL_M;
        let g = Grid::of(pool);
        let (n, origin) = (g.n, g.origin);
        let air = |i: usize, j: usize| g.air(warren, pool, i, j);
        let mut seen: Vec<Option<bool>> = vec![None; n * n];
        let mut get = |i: usize, j: usize| *seen[j * n + i].get_or_insert_with(|| air(i, j));
        // Start at the wet corner nearest the middle, within its radius.
        let start = g.start(pool, &mut get);
        let mut wet = vec![false; n * n];
        let mut spilled = false;
        let mut todo: Vec<(usize, usize)> = start.into_iter().collect();
        while let Some((i, j)) = todo.pop() {
            if wet[j * n + i] || !get(i, j) {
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
                air: vec![],
                wet: vec![],
                spilled,
                origin,
                lo: [0, 0],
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
        let mut looked = Vec::with_capacity(nx * nz);
        let mut kept = Vec::with_capacity(nx * nz);
        for j in lo[1]..=hi[1] {
            for i in lo[0]..=hi[0] {
                looked.push(seen[j * n + i]);
                kept.push(wet[j * n + i]);
            }
        }
        Self {
            level: pool.level,
            min: [origin[0] + lo[0] as f32 * c, origin[1] + lo[1] as f32 * c],
            nx,
            nz,
            air: looked,
            wet: kept,
            spilled,
            origin,
            lo,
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
        let i = ((x - self.origin[0]) / FLOOD_CELL_M).round() as i64 - self.lo[0] as i64;
        let j = ((z - self.origin[1]) / FLOOD_CELL_M).round() as i64 - self.lo[1] as i64;
        if !(i >= 0 && j >= 0 && (i as usize) < self.nx && (j as usize) < self.nz) {
            return None;
        }
        Some(j as usize * self.nx + i as usize)
    }

    /// Whether the water stands over (x, z) (its nearest corner is wet).
    pub fn wet_at(&self, x: f32, z: f32) -> bool {
        self.corner(x, z).is_some_and(|k| self.wet[k])
    }

    /// The floor the still water's sheet stands on at (x, z), a corner of
    /// the grid: the floor under a wet corner, a height over the level on
    /// the bank (rock at the level), and `None` where a floor lies under
    /// the level but the water does not reach it (a hollow behind dry rock),
    /// so the sheet's bank never runs over it.
    pub fn sheet_floor(&self, warren: &Warren, x: f32, z: f32) -> Option<f32> {
        let k = self.corner(x, z)?;
        let under = [x, self.level - 0.05, z];
        if self.wet[k] {
            let floor = warren.floor_below(under, FLOOR_REACH_M);
            return Some(floor.unwrap_or(self.level - FLOOR_REACH_M));
        }
        // Past the ring the fill looked at, air is a hollow of its own.
        let air = self.air[k].unwrap_or_else(|| warren.open(under) > 0.0);
        (!air).then_some(self.level + 1.0)
    }
}
