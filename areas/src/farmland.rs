//! Farmland on the continent (world plan W2): a region whose recipe has
//! `farmland` lays fields over its gentle land near the roads, the way the
//! Suncoast patch does on its own map: a turned, wandering grid of cells,
//! some of them fields, with a grass strip round each and dry-stone walls
//! or hedgerows on the edges between a field and the open land.
//!
//! Everything is a pure function of the point (a cell is or is not a field
//! by its seed and the land at its middle), so any tile can ask; the answer
//! per cell is kept, since every sample of the ground asks.

use solvane_base::flat::Turn;
use std::collections::HashMap;
use std::sync::Mutex;

use crate::continent::Continent;
use crate::noise::{hash3, noise2, smoothstep, unit};
use crate::recipes::FarmSpec;

/// The grass strip round a field, metres.
const MARGIN_M: f32 = 1.8;
/// A way from a home to its field is checked this often along it, metres.
const FARM_WAY_STEP_M: f32 = 35.0;
/// Fields keep this far from a road's edge, metres.
const ROAD_CLEAR_M: f32 = 6.0;

/// The answer per cell, shared by the stream's threads.
pub(crate) struct FarmCells {
    shards: Vec<Mutex<HashMap<(usize, i64, i64), bool>>>,
}

/// Answers are found again as they are asked for: none are kept.
impl engine_shelf::Keep for FarmCells {
    fn put(&self, _: &mut engine_shelf::Out) {}
    fn take(_: &mut engine_shelf::In<'_>) -> Result<Self, engine_shelf::Damaged> {
        Ok(Self::default())
    }
}

impl Default for FarmCells {
    fn default() -> Self {
        FarmCells {
            shards: (0..32).map(|_| Mutex::new(HashMap::new())).collect(),
        }
    }
}

/// One piece of a field's edge: a dry-stone wall from `from` to `to`, or a
/// hedge bush at the middle of the two.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FarmBound {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub wall: bool,
    /// For the piece's own variety (height, bush, yaw).
    pub key: u64,
    /// The same for every piece of one field edge (a hedgerow's kind and
    /// height stay the same along it).
    pub edge: u64,
    /// The region whose farmland it edges.
    pub region: usize,
}

/// How much of its fields land keeps this far from a farming settlement's
/// edge, 0..1: all within the first distance of `reach`, none past the second.
/// The continent and the hand-built patch share it, so their fields agree.
pub fn home_nearness(reach: [f32; 2], edge_m: f32) -> f32 {
    1.0 - smoothstep(reach[0], reach[1], edge_m)
}

/// A turned, warped grid of fields: a region's, or the patch's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FieldGrid {
    pub turn: Turn<f32>,
    warp_m: f32,
    seed: u64,
}

impl FieldGrid {
    pub fn new(turn_deg: f32, warp_m: f32, seed: u64) -> Self {
        Self {
            turn: Turn::deg(turn_deg),
            warp_m,
            seed,
        }
    }

    fn warped(&self, x: f32, z: f32) -> [f32; 2] {
        let off = |salt: u64| self.warp_m * noise2(self.seed ^ salt, x / 90.0, z / 90.0);
        [x + off(0x3A), z + off(0x3B)]
    }

    /// The grid coordinates (u, v) of a place.
    pub fn uv(&self, x: f32, z: f32) -> [f32; 2] {
        self.turn.to_own(self.warped(x, z))
    }

    /// The place at grid coordinates (u, v): the turn undone exactly, the
    /// warp by a few fixed-point steps (it is small and smooth).
    pub fn point(&self, u: f32, v: f32) -> [f32; 2] {
        let to = self.turn.to_world([u, v]);
        let mut p = to;
        for _ in 0..6 {
            let at = self.warped(p[0], p[1]);
            p = [p[0] + (to[0] - at[0]), p[1] + (to[1] - at[1])];
        }
        p
    }
}

impl Continent {
    /// A region's farmland recipe, if its people farm.
    pub fn farm(&self, r: usize) -> Option<&FarmSpec> {
        self.recipes.recipes.get(r)?.as_ref()?.farmland.as_ref()
    }

    fn farm_seed(&self, r: usize) -> u64 {
        self.map.seed ^ 0xF1E1_D000 ^ (r as u64).wrapping_mul(0x9E37_79B9)
    }

    /// The region's field grid.
    fn farm_grid(&self, r: usize, f: &FarmSpec) -> FieldGrid {
        FieldGrid::new(f.turn_deg, f.warp_m, self.farm_seed(r))
    }

    /// Is this cell of region `r`'s grid a field?
    fn farm_cell(&self, r: usize, f: &FarmSpec, cu: i64, cv: i64) -> bool {
        let key = (r, cu, cv);
        let shard = &self.farm_cells.shards
            [(hash3(r as u64, cu, cv) % self.farm_cells.shards.len() as u64) as usize];
        if let Some(&hit) = shard.lock().expect("farm cells").get(&key) {
            return hit;
        }
        let hit = self.farm_cell_now(r, f, cu, cv);
        shard.lock().expect("farm cells").insert(key, hit);
        hit
    }

    fn farm_cell_now(&self, r: usize, f: &FarmSpec, cu: i64, cv: i64) -> bool {
        let seed = self.farm_seed(r);
        // Cells come in sizes: some fields are two cells long.
        let pair = (unit(hash3(seed ^ 0xF1E1E, cu, 0)) < 0.5) as i64 * cv.rem_euclid(2);
        let roll = unit(hash3(seed ^ 0xF1E1D, cu, cv.div_euclid(2) * 2 + pair));
        if roll >= f.share {
            return false;
        }
        let [x, z] = self.farm_grid(r, f).point(
            (cu as f32 + 0.5) * f.cell_m[0],
            (cv as f32 + 0.5) * f.cell_m[1],
        );
        if self.region_index(x, z) != r || self.outside_patch(x, z) < 80.0 {
            return false;
        }
        // Someone lives near enough to work it, and of their land the fields
        // keep near the roads.
        let home = self.home_share(r, f, x, z);
        let road_d = self.road_at(x, z).map_or(f32::MAX, |rd| rd.distance);
        let near = 1.0 - smoothstep(f.near_road_m * 0.6, f.near_road_m, road_d);
        if roll >= f.share * home * (f.far_share + (1.0 - f.far_share) * near) {
            return false;
        }
        let h = self.height(x, z);
        if h < 3.0 || self.water_level(x, z).is_some() {
            return false;
        }
        if self
            .river_at(x, z)
            .is_some_and(|rv| rv.from_edge() < if rv.brook { 6.0 } else { 20.0 })
        {
            return false;
        }
        if self.dungeons.iter().any(|d| d.covers(x, z)) {
            return false;
        }
        if self.map.places.iter().any(|p| {
            let reach = p.footprint_m.unwrap_or(0.0) + 40.0;
            (p.at[0] - x).hypot(p.at[1] - z) < reach
        }) {
            return false;
        }
        // Keep the entire cell, including the boundary hedges, off gate approaches.
        if self.embassy_clearance(x, z, 0.65 * f.cell_m[0].hypot(f.cell_m[1]))
            || !self.cell_clear_of_landforms(r, f, cu, cv)
            || self.cell_on_the_strand(r, f, cu, cv)
        {
            return false;
        }
        // Gentle all over, not only at the middle.
        let (a, b) = (f.cell_m[0] * 0.3, f.cell_m[1] * 0.3);
        [(0.0, 0.0), (a, b), (-a, b), (a, -b), (-a, -b)]
            .iter()
            .all(|(dx, dz)| self.slope(x + dx, z + dz) <= f.max_slope)
    }

    /// How much of its fields the land at a point keeps, 0..1, by how far it
    /// lies from the nearest settlement that farms and can walk there. Nobody
    /// near: no field, whatever road passes.
    pub fn home_share(&self, r: usize, f: &FarmSpec, x: f32, z: f32) -> f32 {
        let mut share: f32 = 0.0;
        for p in self.map.places.iter().filter(|p| p.farms()) {
            let d = (p.at[0] - x).hypot(p.at[1] - z) - p.footprint_m.unwrap_or(0.0);
            if d >= f.home_m[1] {
                continue;
            }
            let here = home_nearness(f.home_m, d);
            if here > share && self.farm_way(r, p.at, [x, z]) {
                share = here;
            }
        }
        share
    }

    /// Can a cart go from a home to a field? Not through a lake or the sea,
    /// over a river where no road bridges it, or up a cliff.
    fn farm_way(&self, r: usize, home: [f32; 2], field: [f32; 2]) -> bool {
        let (dx, dz) = (field[0] - home[0], field[1] - home[1]);
        let steps = (dx.hypot(dz) / FARM_WAY_STEP_M).ceil().max(1.0) as usize;
        (1..steps).all(|k| {
            let t = k as f32 / steps as f32;
            let (x, z) = (home[0] + dx * t, home[1] + dz * t);
            let bridged = self.road_at(x, z).is_some_and(|rd| rd.distance < 30.0);
            let water = self.river_at(x, z).filter(|rv| rv.from_edge() < 0.0);
            // (A brook is stepped over.)
            let brook = water.is_some_and(|rv| rv.brook);
            let river = water.is_some() && !brook;
            let wet = !brook && (self.water_level(x, z).is_some() || self.height(x, z) < 0.5);
            let cliff = self.landform_at(r, x, z).is_some_and(|l| l.cliff > 0.3);
            !cliff && (bridged || !(river || wet))
        })
    }

    /// No cliff, scree or raised block reaches into the cell: a field lies
    /// whole on open land, so its corners count as much as its middle.
    fn cell_clear_of_landforms(&self, r: usize, f: &FarmSpec, cu: i64, cv: i64) -> bool {
        (0..9).all(|k| {
            let (u, v) = ((k % 3) as f32 * 0.5, (k / 3) as f32 * 0.5);
            let [x, z] = self
                .farm_grid(r, f)
                .point((cu as f32 + u) * f.cell_m[0], (cv as f32 + v) * f.cell_m[1]);
            !self
                .landform_at(r, x, z)
                .is_some_and(|l| l.cliff + l.talus + l.top > 0.05 || l.rise > 0.5)
        })
    }

    /// Does a corner of the cell reach down onto the sea's beach? Nobody
    /// sows sand, however high the middle of the field lies.
    fn cell_on_the_strand(&self, r: usize, f: &FarmSpec, cu: i64, cv: i64) -> bool {
        (0..4).any(|k| {
            let [x, z] = self.farm_grid(r, f).point(
                (cu + (k & 1)) as f32 * f.cell_m[0],
                (cv + (k >> 1)) as f32 * f.cell_m[1],
            );
            self.beach(x, z, self.height(x, z), 0.0) > 0.0
        })
    }

    /// Is this field cell an orchard?
    fn orchard_cell(&self, r: usize, f: &FarmSpec, cu: i64, cv: i64) -> bool {
        f.orchard > 0.0
            && unit(hash3(self.farm_seed(r) ^ 0x0C4A, cu, cv)) < f.orchard
            && self.farm_cell(r, f, cu, cv)
    }

    /// Region `r`'s farmland at a point: whether its cell is a field, and how
    /// far inside the field it is (0 on the grass strip round it, the road's
    /// corridor or a river's bank, 1 well inside).
    fn field_in(&self, r: usize, f: &FarmSpec, x: f32, z: f32) -> (bool, f32) {
        let [u, v] = self.farm_grid(r, f).uv(x, z);
        let (cu, cv) = ((u / f.cell_m[0]).floor(), (v / f.cell_m[1]).floor());
        if !self.farm_cell(r, f, cu as i64, cv as i64) {
            return (false, 0.0);
        }
        let du = (u - cu * f.cell_m[0]).min((cu + 1.0) * f.cell_m[0] - u);
        let dv = (v - cv * f.cell_m[1]).min((cv + 1.0) * f.cell_m[1] - v);
        let mut inside = smoothstep(MARGIN_M - 0.4, MARGIN_M + 0.4, du.min(dv));
        if let Some(rd) = self.road_at(x, z) {
            let edge = rd.width_m * 0.5 + ROAD_CLEAR_M;
            inside *= smoothstep(edge - 0.5, edge + 0.5, rd.distance);
        }
        if let Some(rv) = self.river_at(x, z) {
            let edge = rv.width_m * 0.5 + if rv.brook { 3.0 } else { 10.0 };
            inside *= smoothstep(edge - 1.0, edge + 1.0, rv.distance);
        }
        (true, inside)
    }

    /// How much of a field or orchard lies at a point, 0..1, blended
    /// across borders (nothing else is scattered there).
    pub fn field_at(&self, x: f32, z: f32) -> f32 {
        self.regions_at(x, z)
            .iter()
            .filter(|(_, w)| *w > 0.0)
            .filter_map(|&(r, w)| Some(self.field_in(r, self.farm(r)?, x, z).1 * w))
            .sum()
    }

    /// True if `(x, z)` lies inside any region's farmed field cell (including
    /// orchards and the grass margin/hedge/wall strip around fields).
    pub fn is_farmland(&self, x: f32, z: f32) -> bool {
        self.regions_at(x, z)
            .iter()
            .filter(|(_, w)| *w > 0.0)
            .any(|&(r, _)| self.farm(r).is_some_and(|f| self.field_in(r, f, x, z).0))
    }

    /// The ripe grain standing at a point, 0..1.
    pub fn grain_at(&self, x: f32, z: f32) -> f32 {
        self.regions_at(x, z)
            .iter()
            .filter(|(_, w)| *w > 0.0)
            .filter_map(|&(r, w)| {
                let f = self.farm(r)?;
                (f.grain > 0.0).then(|| self.farm_at(r, x, z).0 * f.grain * w)
            })
            .sum()
    }

    /// The cell of region `r`'s grid a point lies in.
    fn farm_cell_of(&self, r: usize, f: &FarmSpec, x: f32, z: f32) -> (i64, i64) {
        let [u, v] = self.farm_grid(r, f).uv(x, z);
        (
            (u / f.cell_m[0]).floor() as i64,
            (v / f.cell_m[1]).floor() as i64,
        )
    }

    /// The fruit trees of the orchards with their foot in [min, max): in
    /// rows along the grid, kept off the strip round the orchard.
    pub fn orchard_trees(&self, min: [f32; 2], max: [f32; 2]) -> Vec<([f32; 2], u64)> {
        let mut out = vec![];
        let mut regions: Vec<usize> = vec![];
        for x in [min[0], (min[0] + max[0]) * 0.5, max[0]] {
            for z in [min[1], (min[1] + max[1]) * 0.5, max[1]] {
                for (r, w) in self.regions_at(x, z) {
                    if w > 0.0 && !regions.contains(&r) {
                        regions.push(r);
                    }
                }
            }
        }
        for r in regions {
            let Some(f) = self.farm(r) else { continue };
            if f.orchard <= 0.0 {
                continue;
            }
            let mut cells = std::collections::BTreeSet::new();
            let step = 8.0;
            let mut x = min[0];
            while x <= max[0] + step {
                let mut z = min[1];
                while z <= max[1] + step {
                    cells.insert(self.farm_cell_of(r, f, x.min(max[0]), z.min(max[1])));
                    z += step;
                }
                x += step;
            }
            let [ra, rb] = f.orchard_row_m;
            for (cu, cv) in cells {
                if !self.orchard_cell(r, f, cu, cv) {
                    continue;
                }
                let seed = hash3(self.farm_seed(r) ^ 0x7EE5, cu, cv);
                let (u0, v0) = (cu as f32 * f.cell_m[0], cv as f32 * f.cell_m[1]);
                let pad = MARGIN_M + 2.0;
                let nu = ((f.cell_m[0] - 2.0 * pad) / ra).floor().max(1.0) as i64;
                let nv = ((f.cell_m[1] - 2.0 * pad) / rb).floor().max(1.0) as i64;
                for i in 0..=nu {
                    for j in 0..=nv {
                        let k = hash3(seed, i, j);
                        // A gap here and there where a tree died.
                        if unit(k) < 0.08 {
                            continue;
                        }
                        let u = u0 + pad + i as f32 * ra + (unit(k >> 9) - 0.5) * 0.6;
                        let v = v0 + pad + j as f32 * rb + (unit(k >> 17) - 0.5) * 0.6;
                        let p = self.farm_grid(r, f).point(u, v);
                        if p[0] < min[0] || p[0] >= max[0] || p[1] < min[1] || p[1] >= max[1] {
                            continue;
                        }
                        if self.field_in(r, f, p[0], p[1]).1 < 0.9 {
                            continue;
                        }
                        out.push((p, k));
                    }
                }
            }
        }
        out
    }

    /// The farmland at a point in region `r`: (field 0..1, grass strip 0..1:
    /// the uncut edge round a field). (0, 0) without farmland.
    pub fn farm_at(&self, r: usize, x: f32, z: f32) -> (f32, f32) {
        let Some(f) = self.farm(r) else {
            return (0.0, 0.0);
        };
        let (cell, inside) = self.field_in(r, f, x, z);
        if !cell {
            return (0.0, 0.0);
        }
        // An orchard keeps the floor's grass: neither field nor strip.
        let (cu, cv) = self.farm_cell_of(r, f, x, z);
        if self.orchard_cell(r, f, cu, cv) {
            return (0.0, 0.0);
        }
        (inside, 1.0 - inside)
    }

    /// A field's own greenness in region `r` (its recipe's `green`).
    pub fn field_green(&self, r: usize) -> Option<f32> {
        self.farm(r).map(|f| f.green)
    }

    /// The walls and hedges on the field edges whose pieces have their
    /// middle in [min, max): every edge between a field and the open land
    /// (or another field), with a gateway now and then, clear of roads,
    /// water and places.
    pub fn farm_bounds(&self, min: [f32; 2], max: [f32; 2]) -> Vec<FarmBound> {
        self.farm_bounds_where(min, max, |_, _, _| true)
    }

    /// [`Self::farm_bounds`], asking `keep(from, to, slack)` first: once for
    /// a whole edge, unwarped (`slack`: how far the warp may move it), then
    /// for each piece (`slack` 0). What it turns down is never warped or
    /// checked against the land (the costly part).
    fn farm_bounds_where(
        &self,
        min: [f32; 2],
        max: [f32; 2],
        keep: impl Fn([f32; 2], [f32; 2], f32) -> bool,
    ) -> Vec<FarmBound> {
        let mut regions: Vec<usize> = vec![];
        for x in [min[0], (min[0] + max[0]) * 0.5, max[0]] {
            for z in [min[1], (min[1] + max[1]) * 0.5, max[1]] {
                for (r, w) in self.regions_at(x, z) {
                    if w > 0.0 && !regions.contains(&r) {
                        regions.push(r);
                    }
                }
            }
        }
        let mut out = vec![];
        for r in regions {
            let Some(f) = self.farm(r) else { continue };
            let Some(b) = f.bounds.as_ref() else { continue };
            if b.segment_m <= 0.2 || b.hedge_spacing_m <= 0.2 {
                continue;
            }
            let seed = self.farm_seed(r);
            let pad = f.warp_m + 2.0;
            let corners = [
                (min[0] - pad, min[1] - pad),
                (max[0] + pad, min[1] - pad),
                (min[0] - pad, max[1] + pad),
                (max[0] + pad, max[1] + pad),
            ];
            let grid = self.farm_grid(r, f);
            let uv: Vec<(f32, f32)> = (corners.iter())
                .map(|&p| grid.turn.to_own(p).into())
                .collect();
            let lo = |k: fn(&(f32, f32)) -> f32, size: f32| {
                (uv.iter().map(k).fold(f32::MAX, f32::min) / size).floor() as i64 - 1
            };
            let hi = |k: fn(&(f32, f32)) -> f32, size: f32| {
                (uv.iter().map(k).fold(f32::MIN, f32::max) / size).ceil() as i64 + 1
            };
            let (u0, u1) = (lo(|p| p.0, f.cell_m[0]), hi(|p| p.0, f.cell_m[0]));
            let (v0, v1) = (lo(|p| p.1, f.cell_m[1]), hi(|p| p.1, f.cell_m[1]));
            // The cells of a field two cells long are one field.
            let one_field = |a: (i64, i64), b: (i64, i64)| {
                a.0 == b.0 && {
                    let pair = (unit(hash3(seed ^ 0xF1E1E, a.0, 0)) < 0.5) as i64;
                    let key = |cv: i64| cv.div_euclid(2) * 2 + pair * cv.rem_euclid(2);
                    key(a.1) == key(b.1)
                }
            };
            // Each edge (eu, ev, along v?) once: the one at a cell's low side.
            for eu in u0..=u1 {
                for ev in v0..=v1 {
                    for vertical in [true, false] {
                        let (ca, cb) = if vertical {
                            ((eu - 1, ev), (eu, ev))
                        } else {
                            ((eu, ev - 1), (eu, ev))
                        };
                        let (fa, fb) = (
                            self.farm_cell(r, f, ca.0, ca.1),
                            self.farm_cell(r, f, cb.0, cb.1),
                        );
                        if !(fa || fb) || (fa && fb && one_field(ca, cb)) {
                            continue;
                        }
                        let h = hash3(seed ^ 0xB0DE, eu * 2 + vertical as i64, ev);
                        let wall = unit(h) < b.wall_share.clamp(0.0, 1.0);
                        let len = if vertical { f.cell_m[1] } else { f.cell_m[0] };
                        let gate = (unit(h >> 7) < b.gate_chance)
                            .then(|| (0.2 + 0.6 * unit(h >> 13)) * len);
                        let step = if wall { b.segment_m } else { b.hedge_spacing_m };
                        let n = (len / step).ceil().max(1.0) as usize;
                        let (cu0, cv0) = (eu as f32 * f.cell_m[0], ev as f32 * f.cell_m[1]);
                        let (cu1, cv1) = if vertical {
                            (cu0, cv0 + len)
                        } else {
                            (cu0 + len, cv0)
                        };
                        let ends = [(cu0, cv0), (cu1, cv1)].map(|e| grid.turn.to_world(e));
                        if !keep(ends[0], ends[1], f.warp_m * 2.0 + 1.0) {
                            continue;
                        }
                        let at = |t: f32| {
                            if vertical {
                                self.farm_grid(r, f).point(cu0, cv0 + t)
                            } else {
                                self.farm_grid(r, f).point(cu0 + t, cv0)
                            }
                        };
                        for i in 0..n {
                            let (t0, t1) =
                                (i as f32 * len / n as f32, (i + 1) as f32 * len / n as f32);
                            let tm = (t0 + t1) * 0.5;
                            if gate.is_some_and(|g| (tm - g).abs() < b.gate_m * 0.5) {
                                continue;
                            }
                            let (p0, p1) = (at(t0), at(t1));
                            let mid = [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5];
                            if mid[0] < min[0]
                                || mid[0] >= max[0]
                                || mid[1] < min[1]
                                || mid[1] >= max[1]
                            {
                                continue;
                            }
                            if !keep(p0, p1, 0.0) || !self.bound_clear(r, mid) {
                                continue;
                            }
                            out.push(FarmBound {
                                from: p0,
                                to: p1,
                                wall,
                                key: hash3(h, i as i64, 0x5E6),
                                edge: h,
                                region: r,
                            });
                        }
                    }
                }
            }
        }
        out
    }

    /// Does a field's wall or hedgerow stand across the straight walk from
    /// `a` to `b`, within `margin` metres of it? Gates leave their gap; the
    /// loose shrubs of a region without hedgerows are walked through.
    pub fn farm_bound_across(&self, a: [f32; 2], b: [f32; 2], margin: f32) -> bool {
        // A piece is kept by its middle: reach out half a piece and more.
        let pad = margin + 4.0;
        let min = [a[0].min(b[0]) - pad, a[1].min(b[1]) - pad];
        let max = [a[0].max(b[0]) + pad, a[1].max(b[1]) + pad];
        let hedged = |r: usize| {
            self.farm(r)
                .and_then(|f| f.bounds.as_ref())
                .and_then(|b| b.hedge.as_ref())
                .is_some_and(|h| !h.kinds.is_empty())
        };
        let near = |from: [f32; 2], to: [f32; 2], slack: f32| {
            segments_apart(a, b, from, to) < margin + slack
        };
        self.farm_bounds_where(min, max, near)
            .iter()
            .any(|fb| fb.wall || hedged(fb.region))
    }

    /// May a wall or hedge stand at `p` (in region `r`, off roads, water,
    /// places, steep ground and the patch)?
    fn bound_clear(&self, r: usize, p: [f32; 2]) -> bool {
        let [x, z] = p;
        if self.region_index(x, z) != r || self.outside_patch(x, z) < 80.0 {
            return false;
        }
        if self
            .road_at(x, z)
            .is_some_and(|rd| rd.distance < rd.width_m * 0.5 + 3.0)
        {
            return false;
        }
        if self.water_level(x, z).is_some()
            || self
                .river_at(x, z)
                .is_some_and(|rv| rv.from_edge() < if rv.brook { 2.5 } else { 8.0 })
        {
            return false;
        }
        if self.map.places.iter().any(|pl| {
            let reach = pl.footprint_m.unwrap_or(0.0) + 30.0;
            (pl.at[0] - x).hypot(pl.at[1] - z) < reach
        }) {
            return false;
        }
        self.slope(x, z) < 0.45
    }
}

/// The least distance between the segments `a`-`b` and `c`-`d`.
fn segments_apart(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> f32 {
    let cross = |o: [f32; 2], p: [f32; 2], q: [f32; 2]| {
        (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0])
    };
    let (d1, d2) = (cross(a, b, c), cross(a, b, d));
    let (d3, d4) = (cross(c, d, a), cross(c, d, b));
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        return 0.0;
    }
    let to_seg = |p: [f32; 2], s: [f32; 2], e: [f32; 2]| {
        let (dx, dz) = (e[0] - s[0], e[1] - s[1]);
        let l2 = dx * dx + dz * dz;
        let t = if l2 > 0.0 {
            (((p[0] - s[0]) * dx + (p[1] - s[1]) * dz) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (p[0] - s[0] - dx * t).hypot(p[1] - s[1] - dz * t)
    };
    to_seg(a, c, d)
        .min(to_seg(b, c, d))
        .min(to_seg(c, a, b))
        .min(to_seg(d, a, b))
}
