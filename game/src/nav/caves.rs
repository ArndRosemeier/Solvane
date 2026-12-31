//! The walkable floors of a carved place, over all its rooms, ramps and storeys, and the ways
//! across them.
//!
//! A [`CaveMap`] is made once on a worker, beside the place's furniture (or by [`CaveStore::want`]
//! where nothing is furnished): a grid of half metres with as many floors above each other as the
//! rock has, read off the very floors a mob's feet are put on (`Warren::floor_below`), without
//! what the solids there block. It never changes. What does, the doors, lies over it in a
//! [`Cave`] ([`ways`]).
//!
//! A drop one can jump down but not climb is a link one way.

mod treks;
mod ways;
#[cfg(test)]
pub(crate) mod tests;

pub(crate) use treks::Caves;
pub use treks::WayBetween;
pub(crate) use ways::Cave;

use super::CELL_M;
use engine::glam::Vec2;
use engine::prelude::{Place, Vec3};
use engine::settlement::solids::SolidBox;
use engine::solids::Solid;
use solvane_areas::dungeon::Warren;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// Cells along the side of a tile: the map is searched tile by tile.
const TILE: i32 = 32;
/// A floor this much higher or lower than the last cell's is still walked onto (m).
const STEP_M: f32 = 0.72;
/// The deepest drop one jumps down (m). A body's floor is looked for 3.5 m under its feet.
const DROP_M: f32 = 3.2;
/// How far from the edge a jump lands at most (cells): the foot of a wall is no place to stand.
const LEAP_CELLS: i32 = 3;
/// Two floors nearer to each other than this are one (m).
const SAME_M: f32 = 0.8;
/// Half the width of a walker, with a little room (m).
const ROOM_M: f32 = crate::land::BODY_RADIUS_M + 0.02;
/// How far the rock keeps from a walker's chest and head (m).
const ROCK_M: f32 = 0.3;
/// How far a swimmer's feet hang under the surface (m).
const AFLOAT_M: f32 = 1.3;
/// A swimmer gets out onto a bank this high over its feet, and in from there (m): a quay that
/// stands little more than half a metre out of the water.
const BANK_M: f32 = 1.9;
/// Who has this much water over its feet is as good as swimming (m).
const WADE_M: f32 = 0.7;
/// Deeper than this no pool is (m).
const BOTTOM_M: f32 = 14.0;
/// Over a thing up to this high one climbs, where there is no way round (m); in the water, over
/// one that stands so high over its feet.
const LOW_M: f32 = 1.5;
/// Jumps that lie closer together than this are one (m).
const LEAPS_APART_M: f32 = 3.0;

/// How far from the feet the floor may be that somebody belongs to (cells): a body pushed against
/// a wall stands beside it.
const NEAR_CELLS: i32 = 5;

/// The eight neighbours of a cell; the odd ones lie across a corner.
const AROUND: [[i32; 2]; 8] = [[1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1], [0, -1], [1, -1]];

/// Where one can stand: a cell of the map.
pub(crate) type Cell = u32;

/// What a map is read off.
trait Ground {
    /// Where the feet are of one who comes to `p` (x, the height come from, z), going up no more
    /// than `up` and down no more than `down` (into the water, a bank). `None`: nobody stands there.
    fn stand(&self, p: [f32; 3], up: f32, down: f32) -> Option<Foothold>;
    /// How high the feet of one swim who is under water at `p`.
    fn surface(&self, _p: [f32; 3]) -> Option<f32> {
        None
    }

    /// Whether a body passes through `p` in a jump.
    fn air(&self, p: [f32; 3]) -> bool;
}

/// Where feet come to rest: on a floor, or swimming.
#[derive(Clone, Copy, Debug, PartialEq, engine_shelf::Keep)]
struct Foothold {
    y: f32,
    swims: bool,
    /// Something low stands there: rubble, a kerb, a crate.
    over: bool,
}

impl Foothold {
    /// Whether one gets from here to `to` and back without a jump.
    fn joins(self, to: Self) -> bool {
        let low = if self.y < to.y { self } else { to };
        (self.y - to.y).abs() < if low.swims { BANK_M } else { STEP_M }
    }
}

#[derive(engine_shelf::Keep)]
struct Floor {
    on: Foothold,
    /// Its place in its tile, row by row.
    column: u16,
    /// Which neighbours one walks to ([`AROUND`]).
    links: u8,
}

#[derive(engine_shelf::Keep)]
struct Tile {
    at: [i32; 2],
    /// Its first floor; they end where the next tile's begin.
    first: u32,
    low: f32,
    high: f32,
}

/// See the head of this file. Made by [`CaveMap::of`], never changed.
#[derive(engine_shelf::Keep)]
pub struct CaveMap {
    /// The tile at the corner, and how many there are each way.
    corner: [i32; 2],
    across: [i32; 2],
    /// Which tile lies where (`u32::MAX`: none).
    grid: Vec<u32>,
    tiles: Vec<Tile>,
    /// By tile, column and height.
    floors: Vec<Floor>,
    /// Jumps down, one way.
    leaps: Vec<(Cell, Cell)>,
    /// The ways between the tiles while no door is shut.
    nets: Vec<ways::Net>,
    /// Where one comes in from the open land.
    mouths: Vec<(Cell, [f32; 3])>,
}

/// What stops a walker, found by place.
struct Stops {
    solids: Vec<Solid>,
    squares: HashMap<[i32; 2], Vec<u32>>,
}

impl Stops {
    const SQUARE_M: f32 = 2.0;

    fn new(solids: Vec<Solid>) -> Self {
        let mut squares: HashMap<_, Vec<_>> = HashMap::new();
        for (i, s) in solids.iter().enumerate() {
            let (lo, hi) = s.bounds_xz();
            let [a, b] = [lo - ROOM_M, hi + ROOM_M].map(|v| (v / Self::SQUARE_M).floor().as_ivec2());
            for x in a.x..=b.x {
                for z in a.y..=b.y {
                    squares.entry([x, z]).or_default().push(i as u32);
                }
            }
        }
        Self { solids, squares }
    }

    /// How high over the feet of a walker the highest thing ends that stops it there (0: none does).
    fn height_at(&self, [x, y, z]: [f32; 3]) -> f32 {
        let square = [x, z].map(|v| (v / Self::SQUARE_M).floor() as i32);
        let near = self.squares.get(&square).into_iter().flatten().map(|i| &self.solids[*i as usize]);
        let there = near.filter(|s| stopped(std::iter::once(*s), [x, y, z]));
        let top = |s: &Solid| match s {
            Solid::Post { foot, height, .. } => foot.y + height,
            Solid::Box { center, half, .. } => center.y + half.y,
        };
        there.map(|s| top(s) - y).fold(0.0, f32::max)
    }

    fn stands_at(&self, [x, y, z]: [f32; 3]) -> bool {
        let square = [x, z].map(|v| (v / Self::SQUARE_M).floor() as i32);
        let near = self.squares.get(&square).into_iter().flatten().map(|i| &self.solids[*i as usize]);
        stopped(near, [x, y, z])
    }
}

/// Whether one of `solids` stops a walker with feet at `p`, as Engine's `World::slide` has it.
fn stopped<'a>(mut solids: impl Iterator<Item = &'a Solid>, [x, y, z]: [f32; 3]) -> bool {
    solids.any(|s| s.stops_feet_at(y) && s.push_out(Vec2::new(x, z), ROOM_M).is_some())
}

/// The boxes that stand level, as solids: walkers go over the tilted ones (stairs, ramps).
pub(crate) fn level(boxes: &[(Place, Vec3)]) -> impl Iterator<Item = Solid> + '_ {
    let flat = |p: &Place| p.pitch_degrees.abs() < 1.0 && p.roll_degrees.abs() < 1.0;
    boxes.iter().filter(move |(p, _)| flat(p)).map(|(p, half)| Solid::cuboid(p.position.to_array(), half.to_array(), p.yaw_degrees))
}

/// A shut door as what stops a walker.
pub(crate) fn leaf(b: &SolidBox) -> Solid {
    Solid::cuboid(b.center.map(|v| v as f32), b.half.map(|v| v as f32), b.yaw_deg as f32)
}

/// What a place has built of masonry, however it is furnished.
pub(crate) fn built(warren: &Warren) -> impl Iterator<Item = Solid> + '_ {
    let frames = warren.fittings.fixtures.iter().filter_map(|f| f.frame.as_ref()).flat_map(|f| f.infill.iter().cloned());
    let walls = warren.delve().into_iter().flat_map(|plan| plan.structural_boxes());
    walls.chain(frames).map(|b| Solid::cuboid(b.center, b.half, b.yaw_deg))
}

/// The height of the land as it is walked on, by x and z.
pub(crate) type Land<'a> = &'a dyn Fn(f32, f32) -> f32;

struct Rock<'a, F> {
    warren: &'a Warren,
    below: F,
    stops: Stops,
    land: Land<'a>,
    /// The land of the columns asked for, where it is the place's own.
    yards: RefCell<HashMap<[i32; 2], Option<f32>>>,
}

impl<F: Fn([f32; 3], f32) -> Option<f32>> Rock<'_, F> {
    /// The ground under the open sky that belongs to the place: its yard and its gorge, the
    /// benches of a quarry, the terraces, the islands of a realm. Never the country round it.
    fn yard(&self, x: f32, z: f32) -> Option<f32> {
        /// How near its walks the ground of a realm counts (m).
        const REALM_M: f32 = 10.0;
        *self.yards.borrow_mut().entry(cell_of(x, z)).or_insert_with(|| {
            let w = self.warren;
            if let Some(realm) = w.realm() {
                let y = realm.holds(x, z).then(|| (self.land)(x, z))?;
                return w.walks_near([x, y, z], REALM_M).then_some(y);
            }
            // The place's own where it lies as it does however high the country is.
            let y = (self.land)(x, z);
            let [low, high] = [50.0, 100.0].map(|h| w.shape_height(x, z, y + h));
            ((high - low).abs() < 25.0).then_some(y)
        })
    }

    /// Whether a body has room at `p`, in the rock or under the sky.
    fn room(&self, p: [f32; 3]) -> bool {
        self.warren.open(p) > ROCK_M || self.yard(p[0], p[2]).is_some_and(|y| p[1] > y + 0.5)
    }

    /// The open land there, or the floor laid on it that a body would step up to.
    fn lawn(&self, x: f32, z: f32) -> Option<f32> {
        const LAID_M: f32 = 1.5;
        let land = self.yard(x, z)?;
        Some((self.below)([x, land + LAID_M, z], LAID_M).map_or(land, |floor| floor.max(land)))
    }

    /// Whether whoever walks over the cell with its middle at `p` can slip off it, down to where
    /// one step does not lead up again.
    fn at_a_rim(&self, [x, y, z]: [f32; 3]) -> bool {
        const HALF_M: f32 = CELL_M * 0.48;
        const FROM_M: f32 = 0.9;
        const SLIP_M: f32 = 1.25;
        // Open land steeper than one walks up is a wall, not a path along it.
        const STEEP_M: f32 = 0.6;
        [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]].iter().any(|[i, j]| {
            let [x, z] = [x + i * HALF_M, z + j * HALF_M];
            let from = [x, y + FROM_M, z];
            // (Rock right under it is ground, without a search for where it begins.)
            let rock = || self.warren.open(from) > 0.0 && self.warren.open([x, y - 0.5, z]) <= 0.0;
            let ground = || rock() || (self.below)(from, FROM_M + SLIP_M).is_some() || self.yard(x, z).is_some_and(|l| l > y - STEEP_M && l < y + SLIP_M);
            let water = || self.level(x, z).is_some_and(|l| l - AFLOAT_M > y - BANK_M);
            let air = || self.warren.open(from) > 0.0 || self.yard(x, z).is_some_and(|l| l < y);
            air() && !ground() && !water() && self.deck([x, y, z]).is_none()
        })
    }

    /// How high the water stands. Its edge is known by the metre only, so beside it counts too.
    fn level(&self, x: f32, z: f32) -> Option<f32> {
        let at = |[i, j]: [f32; 2]| self.warren.water_level(x + i, z + j);
        at([0.0; 2]).or_else(|| [[CELL_M, 0.0], [-CELL_M, 0.0], [0.0, CELL_M], [0.0, -CELL_M]].into_iter().find_map(at))
    }

    /// A rope bridge over a gulf: a body keeps its height there.
    fn deck(&self, [x, y, z]: [f32; 3]) -> Option<f32> {
        self.warren.file().bridges.iter().find_map(|b| {
            let (off, t) = solvane_base::flat::to_line([x, z], b.from, b.to);
            let deck = b.deck(t)[1];
            (off < b.width_m * 0.5 - 0.2 && (deck - y).abs() < STEP_M).then_some(deck)
        })
    }
}

impl<F: Fn([f32; 3], f32) -> Option<f32>> Ground for Rock<'_, F> {
    fn stand(&self, [x, y, z]: [f32; 3], up: f32, down: f32) -> Option<Foothold> {
        // Where the water is too deep to stand in one swims at its top, however deep it is.
        let top = |f: f32| [x, f + AFLOAT_M - 0.1, z];
        let deep = self.level(x, z).map(|l| l - AFLOAT_M).filter(|f| self.warren.open(top(*f)) > 0.0 && (self.below)(top(*f), AFLOAT_M - 0.1).is_none());
        // (Under planks close over the water a body is lifted onto them: nobody swims there.)
        let afloat = deep.filter(|f| *f < y + up && *f > y - down.max(BANK_M) && self.warren.bank_over([x, *f, z]).is_none());
        let on = if let Some(y) = afloat {
            Foothold { y, swims: true, over: false }
        } else {
            // (From a little higher than a step: the ground there may be rock.)
            let from = up + 0.18;
            let y = (self.below)([x, y + from, z], from + down).or_else(|| self.lawn(x, z).filter(|l| *l < y + up)).or_else(|| self.deck([x, y, z]))?;
            // Nobody walks on the bottom of deep water.
            if deep.is_some_and(|f| f > y && (self.below)(top(f), BOTTOM_M).is_some_and(|b| (b - y).abs() < STEP_M)) {
                return None;
            }
            if self.at_a_rim([x, y, z]) {
                return None;
            }
            Foothold { y, swims: self.level(x, z).is_some_and(|l| l - y > WADE_M), over: false }
        };
        let (feet, down) = (on.y, if on.swims { down.max(BANK_M) } else { down });
        // (A swimmer lies against the bank it climbs: only the head needs room, and little.)
        let fits = if on.swims {
            self.warren.open([x, feet + 1.7, z]) > 0.0 || self.room([x, feet + 1.7, z])
        } else {
            [1.0, 1.7].iter().all(|h| self.room([x, feet + h, z]))
        };
        let ok = feet < y + up && feet > y - down && fits;
        if !ok || self.warren.lava_level([x, feet, z]).is_some() {
            return None;
        }
        let high = self.stops.height_at([x, feet, z]);
        (high <= if on.swims { BANK_M } else { LOW_M }).then_some(Foothold { over: high > 0.0, ..on })
    }

    fn surface(&self, [x, y, z]: [f32; 3]) -> Option<f32> {
        let top = self.level(x, z)? - AFLOAT_M;
        (top > y).then_some(top)
    }

    fn air(&self, p: [f32; 3]) -> bool {
        self.room(p) && !self.stops.stands_at([p[0], p[1] - 1.0, p[2]])
    }
}

/// How far down a seed looks for its floor (m).
const SEED_M: f32 = 3.0;

fn centre([i, j]: [i32; 2]) -> [f32; 2] {
    [i, j].map(|k| (k as f32 + 0.5) * CELL_M)
}

fn cell_of(x: f32, z: f32) -> [i32; 2] {
    [x, z].map(|v| (v / CELL_M).floor() as i32)
}

/// The cells round `c`, the nearest first, `r` cells out.
fn round(c: [i32; 2], r: i32) -> impl Iterator<Item = [i32; 2]> {
    let mut all: Vec<_> = (-r..=r).flat_map(|i| (-r..=r).map(move |j| [i, j])).collect();
    all.sort_by_key(|[i, j]| i * i + j * j);
    all.into_iter().map(move |[i, j]| [c[0] + i, c[1] + j])
}

/// The floors found so far, while a map grows from its seeds.
#[derive(Default)]
struct Growing {
    floors: Vec<([i32; 2], Foothold)>,
    columns: HashMap<[i32; 2], Vec<Cell>>,
    todo: Vec<Cell>,
    leaps: Vec<(Cell, Cell)>,
}

impl Growing {
    fn known(&self, c: [i32; 2], is_it: impl Fn(Foothold) -> bool) -> Option<Cell> {
        self.columns.get(&c)?.iter().copied().find(|f| is_it(self.floors[*f as usize].1))
    }

    fn put(&mut self, c: [i32; 2], on: Foothold) -> Cell {
        self.known(c, |o| (o.y - on.y).abs() < SAME_M).unwrap_or_else(|| {
            let id = self.floors.len() as Cell;
            self.floors.push((c, on));
            self.columns.entry(c).or_default().push(id);
            self.todo.push(id);
            id
        })
    }

    fn seed(&mut self, ground: &impl Ground, [x, y, z]: [f32; 3]) {
        let y = ground.surface([x, y, z]).unwrap_or(y);
        for c in round(cell_of(x, z), 4) {
            let [cx, cz] = centre(c);
            if let Some(floor) = ground.stand([cx, y + 0.5, cz], STEP_M, SEED_M) {
                self.put(c, floor);
                return;
            }
        }
    }

    fn grow(&mut self, ground: &impl Ground) {
        while let Some(from) = self.todo.pop() {
            let (c, on) = self.floors[from as usize];
            for [i, j] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let next = [c[0] + i, c[1] + j];
                if self.known(next, |o| on.joins(o)).is_some() {
                    continue;
                }
                let [x, z] = centre(next);
                if let Some(floor) = ground.stand([x, on.y, z], if on.swims { BANK_M } else { STEP_M }, STEP_M) {
                    self.put(next, floor);
                } else {
                    self.leap(ground, from, [i, j]);
                }
            }
        }
    }

    /// Off the edge beside `from`, if somebody can land there.
    fn leap(&mut self, ground: &impl Ground, from: Cell, [i, j]: [i32; 2]) {
        let (c, Foothold { y, .. }) = self.floors[from as usize];
        for k in 1..=LEAP_CELLS {
            let to = [c[0] + i * k, c[1] + j * k];
            let [x, z] = centre(to);
            if !ground.air([x, y + 1.0, z]) {
                return;
            }
            match ground.stand([x, y, z], STEP_M, DROP_M) {
                Some(floor) if floor.y <= y - STEP_M => {
                    let to = self.put(to, floor);
                    self.leaps.push((from, to));
                    return;
                }
                // Over a gap no wider than that one walks on without a jump: no way.
                Some(_) => return,
                None => {}
            }
        }
    }

    /// One jump for all those side by side.
    fn thin_leaps(&mut self) {
        let mut kept: Vec<(Cell, Cell)> = vec![];
        let mut near: HashMap<[i32; 2], Vec<(Cell, Cell)>> = HashMap::new();
        let place = |c: Cell| {
            let (c, on) = self.floors[c as usize];
            let [x, z] = centre(c);
            Vec3::new(x, on.y, z)
        };
        for (a, b) in std::mem::take(&mut self.leaps) {
            let square = place(a).to_array().map(|v| (v / LEAPS_APART_M).floor() as i32);
            let mut others = round([square[0], square[2]], 1).filter_map(|s| near.get(&s)).flatten();
            let apart = |p: Cell, q: Cell| place(p).distance(place(q)) >= LEAPS_APART_M;
            if others.all(|(c, d)| apart(a, *c) || apart(b, *d)) {
                near.entry([square[0], square[2]]).or_default().push((a, b));
                kept.push((a, b));
            }
        }
        self.leaps = kept;
    }

    fn finish(mut self, mouths: impl Iterator<Item = [f32; 3]>) -> CaveMap {
        self.thin_leaps();
        let tile = |c: [i32; 2]| c.map(|v| v.div_euclid(TILE));
        let column = |c: [i32; 2]| (c[1].rem_euclid(TILE) * TILE + c[0].rem_euclid(TILE)) as u16;
        let mut order: Vec<Cell> = (0..self.floors.len() as Cell).collect();
        let key = |f: Cell| {
            let (c, on) = self.floors[f as usize];
            (tile(c), column(c), on)
        };
        order.sort_by(|a, b| {
            let ((s, c, y), (t, d, z)) = (key(*a), key(*b));
            (s, c).cmp(&(t, d)).then(y.y.total_cmp(&z.y))
        });
        let mut now = vec![0; order.len()];
        let mut map = CaveMap { corner: [0; 2], across: [0; 2], grid: vec![], tiles: vec![], floors: vec![], leaps: vec![], nets: vec![], mouths: vec![] };
        for (new, &old) in order.iter().enumerate() {
            now[old as usize] = new as Cell;
            let (at, column, on) = key(old);
            let y = on.y;
            if map.tiles.last().is_none_or(|t| t.at != at) {
                map.tiles.push(Tile { at, first: new as u32, low: y, high: y });
            }
            let t = map.tiles.last_mut().expect("just pushed");
            (t.low, t.high) = (t.low.min(y), t.high.max(y));
            map.floors.push(Floor { on, column, links: 0 });
        }
        map.leaps = self.leaps.iter().map(|(a, b)| (now[*a as usize], now[*b as usize])).collect();
        map.leaps.sort_unstable();
        map.lay_grid();
        map.link();
        map.drop_specks();
        map.nets = (0..map.tiles.len()).map(|t| ways::Net::of(&map, t, &[])).collect();
        map.mouths = mouths.filter_map(|at| Some((map.near(at, 24)?, at))).collect();
        map
    }
}

impl CaveMap {
    /// The map of `warren` with `solids` standing in it. Seconds for a large one: on a worker.
    pub(crate) fn of(warren: &Warren, land: Land, solids: impl IntoIterator<Item = Solid>) -> Self {
        let stops = Stops::new(solids.into_iter().collect());
        let ground = Rock { warren, below: warren.floor_reader(), stops, land, yards: RefCell::default() };
        let seeds = warren.walked_points().map(|(_, at)| at);
        Self::grown(&ground, seeds, warren.mouths().map(|m| m.at))
    }

    fn grown(ground: &impl Ground, seeds: impl Iterator<Item = [f32; 3]>, mouths: impl Iterator<Item = [f32; 3]>) -> Self {
        let mut growing = Growing::default();
        for at in seeds {
            growing.seed(ground, at);
            growing.grow(ground);
        }
        growing.finish(mouths)
    }

    fn lay_grid(&mut self) {
        let ends = |k: usize| {
            let along = || self.tiles.iter().map(|t| t.at[k]);
            (along().min().unwrap_or(0), along().max().unwrap_or(-1))
        };
        let ([x, z], [to_x, to_z]) = ([ends(0).0, ends(1).0], [ends(0).1, ends(1).1]);
        (self.corner, self.across) = ([x, z], [to_x - x + 1, to_z - z + 1]);
        self.grid = vec![u32::MAX; (self.across[0] * self.across[1]) as usize];
        for (i, t) in self.tiles.iter().enumerate() {
            self.grid[((t.at[1] - z) * self.across[0] + t.at[0] - x) as usize] = i as u32;
        }
    }

    fn link(&mut self) {
        let mut links = vec![0u8; self.floors.len()];
        for t in 0..self.tiles.len() {
            for f in self.of_tile(t) {
                let (c, on) = (self.column(t, f), self.floors[f as usize].on);
                let beside = |from: Foothold, d: usize| {
                    let to = [c[0] + AROUND[d][0], c[1] + AROUND[d][1]];
                    self.beside(from, to).map(|g| self.floors[g as usize].on)
                };
                let sides = [0, 2, 4, 6].map(|d| beside(on, d));
                for d in 0..8 {
                    let on = if d % 2 == 0 {
                        sides[d / 2].is_some()
                    } else {
                        // Over a corner only where both ways round it are open.
                        let round = [sides[d / 2], sides[(d / 2 + 1) % 4]];
                        beside(on, d).is_some() && round.iter().all(|s| s.is_some_and(|s| beside(s, d).is_some()))
                    };
                    links[f as usize] |= u8::from(on) << d;
                }
            }
        }
        for (f, l) in self.floors.iter_mut().zip(links) {
            f.links = l;
        }
    }

    /// Forgets ground of a few cells that leads nowhere: whoever slides onto it, on a steep
    /// slope, belongs to the way beside it.
    fn drop_specks(&mut self) {
        const FEW: usize = 8;
        let n = self.floors.len();
        let mut next: Vec<Vec<Cell>> = vec![vec![]; n];
        for t in 0..self.tiles.len() {
            for f in self.of_tile(t) {
                let (c, floor) = (self.column(t, f), &self.floors[f as usize]);
                for (_, o) in AROUND.iter().enumerate().filter(|(d, _)| floor.links & (1 << d) != 0) {
                    if let Some(g) = self.beside(floor.on, [c[0] + o[0], c[1] + o[1]]) {
                        next[f as usize].push(g);
                        next[g as usize].push(f);
                    }
                }
            }
        }
        let mut kept = vec![false; n];
        for f in self.leaps.iter().flat_map(|(a, b)| [*a, *b]) {
            kept[f as usize] = true;
        }
        let mut seen = vec![false; n];
        for f in 0..n {
            if std::mem::replace(&mut seen[f], true) {
                continue;
            }
            let (mut all, mut k) = (vec![f], 0);
            while k < all.len() {
                for g in &next[all[k]] {
                    if !std::mem::replace(&mut seen[*g as usize], true) {
                        all.push(*g as usize);
                    }
                }
                k += 1;
            }
            let stays = all.len() >= FEW || all.iter().any(|f| kept[*f]);
            all.into_iter().for_each(|f| kept[f] = stays);
        }
        // How many stay before each: its new number.
        let mut now = vec![0; n + 1];
        for f in 0..n {
            now[f + 1] = now[f] + u32::from(kept[f]);
        }
        self.tiles.iter_mut().for_each(|t| t.first = now[t.first as usize]);
        self.leaps.iter_mut().for_each(|(a, b)| (*a, *b) = (now[*a as usize], now[*b as usize]));
        let mut f = 0;
        self.floors.retain(|_| {
            f += 1;
            kept[f - 1]
        });
    }

    fn of_tile(&self, t: usize) -> std::ops::Range<Cell> {
        let end = self.tiles.get(t + 1).map_or(self.floors.len() as u32, |n| n.first);
        self.tiles[t].first..end
    }

    fn tile_at(&self, at: [i32; 2]) -> Option<usize> {
        let [i, j] = [at[0] - self.corner[0], at[1] - self.corner[1]];
        let inside = (0..self.across[0]).contains(&i) && (0..self.across[1]).contains(&j);
        inside.then(|| self.grid[(j * self.across[0] + i) as usize]).filter(|t| *t != u32::MAX).map(|t| t as usize)
    }

    fn tile_of(&self, f: Cell) -> usize {
        self.tiles.partition_point(|t| t.first <= f) - 1
    }

    /// The column (on the whole map) of a floor of tile `t`.
    fn column(&self, t: usize, f: Cell) -> [i32; 2] {
        let (at, c) = (self.tiles[t].at, i32::from(self.floors[f as usize].column));
        [at[0] * TILE + c % TILE, at[1] * TILE + c / TILE]
    }

    /// The floors of a column, from the lowest.
    fn floors_at(&self, c: [i32; 2]) -> impl DoubleEndedIterator<Item = Cell> + '_ {
        let own = (c[1].rem_euclid(TILE) * TILE + c[0].rem_euclid(TILE)) as u16;
        let found = self.tile_at(c.map(|v| v.div_euclid(TILE))).map(|t| {
            let all = self.of_tile(t);
            let some = &self.floors[all.start as usize..all.end as usize];
            let first = some.partition_point(|f| f.column < own);
            let n = some[first..].iter().take_while(|f| f.column == own).count();
            all.start + first as u32..all.start + (first + n) as u32
        });
        found.into_iter().flatten()
    }

    /// The floor of the column `c` one gets to from `from` in the next one.
    fn beside(&self, from: Foothold, c: [i32; 2]) -> Option<Cell> {
        let off = |f: Cell| (self.floors[f as usize].on.y - from.y).abs();
        self.floors_at(c).filter(|f| from.joins(self.floors[*f as usize].on)).min_by(|a, b| off(*a).total_cmp(&off(*b)))
    }

    /// Whether `p` lies on the ground of the cell `f`, not beside it.
    fn is_on(&self, f: Cell, p: [f32; 3]) -> bool {
        self.column(self.tile_of(f), f) == cell_of(p[0], p[2])
    }

    /// Where the feet are on a cell.
    pub(crate) fn place(&self, f: Cell) -> [f32; 3] {
        let [x, z] = centre(self.column(self.tile_of(f), f));
        [x, self.floors[f as usize].on.y, z]
    }

    /// The cell one stands on whose feet are at `p`, or the nearest to there, up to `cells` away.
    pub(crate) fn near(&self, p: [f32; 3], cells: i32) -> Option<Cell> {
        // (A jump, a crate or a stair of boxes underfoot; a floor that lies a little higher.)
        const OVER_M: f32 = 2.2;
        const UNDER_M: f32 = BANK_M;
        // The floor under the feet, or a step up; without one, the lowest a little over them.
        const SOLE_M: f32 = STEP_M;
        let y = |f: &Cell| self.floors[*f as usize].on.y;
        let on = |c: [i32; 2]| {
            let under = self.floors_at(c).rfind(|f| (p[1] - OVER_M..=p[1] + SOLE_M).contains(&y(f)));
            under.or_else(|| self.floors_at(c).find(|f| (p[1]..=p[1] + UNDER_M).contains(&y(f))))
        };
        let c = cell_of(p[0], p[2]);
        // Who climbs out of the water is still at its height where the map is on the bank already.
        let bank = || {
            self.floors_at(c).next()?;
            let water = round(c, 2).find_map(|c| self.floors_at(c).find(|f| self.floors[*f as usize].on.swims && (p[1] - 0.5..p[1] + BANK_M).contains(&y(f))))?;
            self.floors_at(c).find(|f| (0.0..BANK_M + STEP_M).contains(&(y(f) - y(&water))))
        };
        on(c).or_else(bank).or_else(|| {
            self.floors_between(c, cells, [p[1] - OVER_M, p[1] + UNDER_M]).then(|| round(c, cells).find_map(on)).flatten()
        })
    }

    /// Whether a floor may lie this high up to `cells` from the column `c`. Every walker of the
    /// open land asks every map this every frame, so ask before looking at each column.
    fn floors_between(&self, c: [i32; 2], cells: i32, [low, high]: [f32; 2]) -> bool {
        let tiles = [-cells, cells].map(|r| [c[0] + r, c[1] + r].map(|v| v.div_euclid(TILE)));
        let mut tiles = (tiles[0][0]..=tiles[1][0]).flat_map(|i| (tiles[0][1]..=tiles[1][1]).map(move |j| [i, j]));
        tiles.any(|at| self.tile_at(at).is_some_and(|t| self.tiles[t].low <= high && self.tiles[t].high >= low))
    }

    /// Where one swims over a diver at `p`.
    pub(crate) fn over(&self, p: [f32; 3]) -> Option<Cell> {
        const DEEP_M: f32 = 12.0;
        let above = |f: &Cell| {
            let on = self.floors[*f as usize].on;
            on.swims && (p[1]..p[1] + DEEP_M).contains(&on.y)
        };
        // (As far as from the middle of a wide pier to its edge.)
        const BESIDE_M: f32 = 5.0;
        let (c, cells) = (cell_of(p[0], p[2]), (BESIDE_M / CELL_M) as i32);
        self.floors_between(c, cells, [p[1], p[1] + DEEP_M]).then(|| round(c, cells).find_map(|c| self.floors_at(c).find(above))).flatten()
    }

    /// How many places to stand it knows, and what it takes in memory (bytes).
    #[cfg(test)]
    pub(crate) fn size(&self) -> (usize, usize) {
        let own = self.floors.len() * size_of::<Floor>() + self.tiles.len() * size_of::<Tile>() + self.grid.len() * 4 + self.leaps.len() * 8;
        (self.floors.len(), own + self.nets.iter().map(ways::Net::bytes).sum::<usize>())
    }
}

/// The maps of a continent's dungeons, in its order: shared by the host, the copies companions
/// think with and whoever furnishes them. A map comes when its place does, and stays.
pub struct CaveStore {
    maps: Vec<OnceLock<Arc<CaveMap>>>,
}

impl CaveStore {
    pub fn new(dungeons: usize) -> Self {
        Self { maps: (0..dungeons).map(|_| OnceLock::new()).collect() }
    }

    /// On the worker that made the place.
    pub(crate) fn put(&self, dungeon: usize, map: Arc<CaveMap>) {
        // (The first stays: walkers are on it.)
        let _ = self.maps[dungeon].set(map);
    }

    /// Maps every place where nothing is furnished (a server without a picture), one after the
    /// other in the background: the rock, and what is built in it for good.
    pub fn survey(self: &Arc<Self>, continent: Arc<solvane_areas::continent::Continent>) -> std::io::Result<()> {
        let me = self.clone();
        let work = move || {
            for (k, warren) in continent.dungeons.iter().enumerate() {
                me.put(k, Arc::new(CaveMap::of(warren, &|x, z| continent.drawn_height(x, z), built(warren))));
            }
        };
        engine::parallel::spawn_background("cave-ways", work).map(|_| ())
    }

    fn all(&self) -> impl Iterator<Item = (usize, &Arc<CaveMap>)> {
        self.maps.iter().enumerate().filter_map(|(k, m)| Some((k, m.get()?)))
    }
}
