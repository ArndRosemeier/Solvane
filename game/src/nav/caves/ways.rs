//! Ways over the floors of a [`CaveMap`] with the doors that are shut now.
//!
//! A long way is found from tile to tile (a [`Net`] each: where one steps over its borders, and
//! how far those places are from each other inside it), a few hundred steps for the largest
//! dungeon. Only the next few metres of it are worked out cell by cell.

use super::{stopped, Cell, CaveMap, AROUND, CELL_M, TILE};
use engine::prelude::Vec3;
use engine::solids::Solid;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::sync::Arc;

/// Along a border open for longer than this one may step over in more than one place (cells).
const STRETCH: usize = 8;
/// What a jump costs beside its length (m): nobody hops down a kerb to save a step.
const LEAP_COST_M: f32 = 4.0;

/// The steps over a tile's borders.
#[derive(engine_shelf::Keep, Default)]
pub(super) struct Net {
    /// The cells of the tile where one comes in or goes out, sorted.
    steps: Vec<Cell>,
    /// How far each is from each inside the tile (m; infinite: no way).
    apart: Vec<f32>,
    /// From which of them one gets where outside, and how far that is.
    out: Vec<(u16, Cell, f32)>,
}

/// An `f32` one can sort.
#[derive(Clone, Copy, PartialEq)]
struct Metres(f32);
impl Eq for Metres {}
impl PartialOrd for Metres {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Metres {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

/// Cells are numbers already: one multiplication spreads them, and a search over a large place
/// takes half the time.
#[derive(Default)]
struct Spread(u64);
impl std::hash::Hasher for Spread {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u32(u32::from(*b)));
    }
    fn write_u32(&mut self, n: u32) {
        self.0 = (self.0 ^ u64::from(n)).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(26);
    }
}

/// The cells a search has reached: what each costs, where one came from, and whether on foot.
type Reached = HashMap<Cell, (f32, Cell, bool), std::hash::BuildHasherDefault<Spread>>;

fn shut_at(shut: &[Cell], f: Cell) -> bool {
    shut.binary_search(&f).is_ok()
}

/// The cells of one tile with their neighbours inside it.
struct Local {
    first: Cell,
    beside: Vec<[u16; 8]>,
    /// What it costs beside the steps to get onto each (m).
    more: Vec<f32>,
}

/// What it costs to get onto a cell beside the step itself (m): climbing over something.
fn more(map: &CaveMap, f: Cell) -> f32 {
    const OVER_COST_M: f32 = 4.0;
    if map.floors[f as usize].on.over { OVER_COST_M } else { 0.0 }
}

const NONE: u16 = u16::MAX;

impl Local {
    fn new(map: &CaveMap, t: usize, shut: &[Cell]) -> Self {
        let all = map.of_tile(t);
        let shut: Vec<Cell> = shut.iter().copied().filter(|f| all.contains(f)).collect();
        let some = &map.floors[all.start as usize..all.end as usize];
        // Where each column's floors begin.
        let mut begins = vec![0u16; (TILE * TILE) as usize + 1];
        for f in some {
            begins[f.column as usize + 1] += 1;
        }
        for k in 1..begins.len() {
            begins[k] += begins[k - 1];
        }
        let free = |k: usize| shut.is_empty() || !shut_at(&shut, all.start + k as Cell);
        let mut beside = vec![[NONE; 8]; some.len()];
        for (k, f) in some.iter().enumerate() {
            let (i, j) = (i32::from(f.column) % TILE, i32::from(f.column) / TILE);
            for (d, [di, dj]) in AROUND.into_iter().enumerate() {
                let (i, j) = (i + di, j + dj);
                if f.links & (1 << d) == 0 || !(0..TILE).contains(&i) || !(0..TILE).contains(&j) || !free(k) {
                    continue;
                }
                let column = (j * TILE + i) as usize;
                let there = begins[column] as usize..begins[column + 1] as usize;
                let to = there.min_by(|a, b| (some[*a].on.y - f.on.y).abs().total_cmp(&(some[*b].on.y - f.on.y).abs()));
                beside[k][d] = to.filter(|to| free(*to)).map_or(NONE, |to| to as u16);
            }
            // Not across the corner of a door.
            for d in [1, 3, 5, 7] {
                if beside[k][d - 1] == NONE || beside[k][(d + 1) % 8] == NONE {
                    beside[k][d] = NONE;
                }
            }
        }
        Self { first: all.start, beside, more: all.map(|f| more(map, f)).collect() }
    }

    /// How far every cell of the tile is from `from` (m), and from which neighbour one gets there.
    /// It ends early at `until`.
    fn from(&self, from: Cell, until: Option<Cell>) -> (Vec<f32>, Vec<u16>) {
        let mut far = vec![f32::INFINITY; self.beside.len()];
        let mut came = vec![NONE; self.beside.len()];
        let start = from - self.first;
        far[start as usize] = 0.0;
        let mut open = BinaryHeap::from([Reverse((Metres(0.0), start as u16))]);
        while let Some(Reverse((Metres(m), k))) = open.pop() {
            if until == Some(self.first + Cell::from(k)) {
                break;
            }
            if m > far[k as usize] {
                continue;
            }
            for (d, &to) in self.beside[k as usize].iter().enumerate() {
                if to == NONE {
                    continue;
                }
                let m = m + self.more[to as usize] + if d % 2 == 0 { CELL_M } else { CELL_M * std::f32::consts::SQRT_2 };
                if m < far[to as usize] {
                    (far[to as usize], came[to as usize]) = (m, k);
                    open.push(Reverse((Metres(m), to)));
                }
            }
        }
        (far, came)
    }
}

impl Net {
    pub(super) fn of(map: &CaveMap, t: usize, shut: &[Cell]) -> Self {
        let mut out: Vec<(Cell, Cell, f32)> = vec![];
        let [x, z] = map.tiles[t].at;
        for d in [0, 2] {
            out.extend(borders(map, t, d, shut).into_iter().map(|(a, b)| (a, b, CELL_M + more(map, b))));
            if let Some(before) = map.tile_at([x - AROUND[d][0], z - AROUND[d][1]]) {
                out.extend(borders(map, before, d, shut).into_iter().map(|(a, b)| (b, a, CELL_M + more(map, a))));
            }
        }
        let own = map.of_tile(t);
        let mut lands = vec![];
        for &(a, b) in map.leaps.iter().filter(|(a, b)| !shut_at(shut, *a) && !shut_at(shut, *b)) {
            if own.contains(&a) {
                let [p, q] = [a, b].map(|f| Vec3::from_array(map.place(f)));
                out.push((a, b, p.distance(q) + LEAP_COST_M));
            }
            if own.contains(&b) {
                lands.push(b);
            }
        }
        let mut steps: Vec<Cell> = out.iter().map(|o| o.0).chain(lands).collect();
        steps.sort_unstable();
        steps.dedup();
        let local = Local::new(map, t, shut);
        let mut apart = Vec::with_capacity(steps.len() * steps.len());
        for &s in &steps {
            let (far, _) = local.from(s, None);
            apart.extend(steps.iter().map(|o| far[(o - local.first) as usize]));
        }
        let out = out.into_iter().map(|(a, b, m)| (steps.binary_search(&a).expect("one of the steps") as u16, b, m)).collect();
        Self { steps, apart, out }
    }

    #[cfg(test)]
    pub(super) fn bytes(&self) -> usize {
        size_of::<Self>() + self.steps.len() * 4 + self.apart.len() * 4 + self.out.len() * size_of::<(u16, Cell, f32)>()
    }

    /// Where one gets to from step `s`: the cell, how far, and whether on foot inside the tile.
    fn next(&self, s: Cell) -> impl Iterator<Item = (Cell, f32, bool)> + '_ {
        let k = self.steps.binary_search(&s).expect("a step of this tile");
        let n = self.steps.len();
        let inside = self.steps.iter().zip(&self.apart[k * n..(k + 1) * n]).map(|(to, m)| (*to, *m, true));
        let over = self.out.iter().filter(move |o| o.0 as usize == k).map(|o| (o.1, o.2, false));
        inside.filter(|o| o.1.is_finite() && o.1 > 0.0).chain(over)
    }
}

/// Where one steps from tile `t` into the next one in direction `d` (0: along x, 2: along z):
/// the middle of every open stretch of that border, or a few places along a long one.
fn borders(map: &CaveMap, t: usize, d: usize, shut: &[Cell]) -> Vec<(Cell, Cell)> {
    let mut stretches: Vec<Vec<(i32, f32, Cell, Cell)>> = vec![];
    let mut found = vec![];
    for a in map.of_tile(t) {
        let f = &map.floors[a as usize];
        let (i, j) = (i32::from(f.column) % TILE, i32::from(f.column) / TILE);
        let (edge, along) = if d == 0 { (i, j) } else { (j, i) };
        if edge != TILE - 1 || f.links & (1 << d) == 0 || shut_at(shut, a) {
            continue;
        }
        let c = map.column(t, a);
        let b = map.beside(f.on, [c[0] + AROUND[d][0], c[1] + AROUND[d][1]]);
        found.extend(b.filter(|b| !shut_at(shut, *b)).map(|b| (along, f.on.y, a, b)));
    }
    found.sort_by_key(|f| f.0);
    let dear = |f: &(i32, f32, Cell, Cell)| map.floors[f.2 as usize].on.over || map.floors[f.3 as usize].on.over;
    for f in found {
        let goes_on = |s: &&mut Vec<(i32, f32, Cell, Cell)>| s.last().is_some_and(|l| l.0 + 1 == f.0 && dear(l) == dear(&f) && (l.1 - f.1).abs() < super::STEP_M);
        match stretches.iter_mut().find(goes_on) {
            Some(s) => s.push(f),
            None => stretches.push(vec![f]),
        }
    }
    let places = |s: &Vec<(i32, f32, Cell, Cell)>| {
        let n = s.len().div_ceil(STRETCH);
        (0..n).map(|k| s[(2 * k + 1) * s.len() / (2 * n)]).map(|(_, _, a, b)| (a, b)).collect::<Vec<_>>()
    };
    stretches.iter().flat_map(places).collect()
}

/// A way from tile to tile.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Way {
    /// The cells it goes by, and whether one walks to each inside a tile (or steps over a border,
    /// or jumps). The first is where it begins.
    pub(super) steps: Vec<(Cell, bool)>,
    pub m: f32,
}

/// The map of one place with its doors as they are now.
pub(crate) struct Cave {
    pub(super) map: Arc<CaveMap>,
    /// The cells no one gets past at a shut door, sorted.
    shut: Vec<Cell>,
    /// The nets of the tiles round those.
    nets: BTreeMap<usize, Net>,
}

impl Cave {
    pub(crate) fn new(map: Arc<CaveMap>) -> Self {
        Self { map, shut: vec![], nets: BTreeMap::new() }
    }

    /// Shuts these leaves and opens all others. Says whether that changed anything here.
    pub(crate) fn set_shut(&mut self, leaves: &[Solid]) -> bool {
        let map = &self.map;
        let mut shut: Vec<Cell> = vec![];
        for leaf in leaves {
            let (lo, hi) = leaf.bounds_xz();
            let [a, b] = [lo - super::ROOM_M, hi + super::ROOM_M].map(|v| super::cell_of(v.x, v.y));
            for c in (a[0]..=b[0]).flat_map(|i| (a[1]..=b[1]).map(move |j| [i, j])) {
                let [x, z] = super::centre(c);
                shut.extend(map.floors_at(c).filter(|f| stopped(std::iter::once(leaf), [x, map.floors[*f as usize].on.y, z])));
            }
        }
        shut.sort_unstable();
        shut.dedup();
        if shut == self.shut {
            return false;
        }
        let (old, new) = (&self.shut, &shut);
        let changed = old.iter().filter(|f| !shut_at(new, **f)).chain(new.iter().filter(|f| !shut_at(old, **f)));
        let mut tiles: Vec<usize> = changed.map(|f| map.tile_of(*f)).collect();
        tiles.dedup();
        let beside = |t: &usize| {
            let [x, z] = map.tiles[*t].at;
            [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].map(|[i, j]| map.tile_at([x + i, z + j])).into_iter().flatten()
        };
        let mut tiles: Vec<usize> = tiles.iter().flat_map(beside).collect();
        tiles.sort_unstable();
        tiles.dedup();
        for t in tiles {
            self.nets.insert(t, Net::of(map, t, &shut));
        }
        self.shut = shut;
        true
    }

    fn net(&self, t: usize) -> &Net {
        self.nets.get(&t).unwrap_or(&self.map.nets[t])
    }

    /// The nearest cell to `p` that no shut door stands on.
    pub(crate) fn near(&self, p: [f32; 3]) -> Option<Cell> {
        let f = self.map.near(p, super::NEAR_CELLS)?;
        if !shut_at(&self.shut, f) {
            return Some(f);
        }
        let on = self.map.floors[f as usize].on;
        super::round(super::cell_of(p[0], p[2]), super::NEAR_CELLS).find_map(|c| self.map.beside(on, c).filter(|f| !shut_at(&self.shut, *f)))
    }

    /// [`Self::near`], or where one swims over a diver.
    pub(super) fn goal(&self, p: [f32; 3]) -> Option<Cell> {
        self.near(p).or_else(|| self.map.over(p))
    }

    /// Whether one with `feet` on the cell `from` (or beside it: then from its middle) walks
    /// straight to `to`, which is on the cell `end`.
    pub(crate) fn clear(&self, from: Cell, feet: [f32; 3], to: [f32; 3], end: Cell) -> bool {
        let map = &*self.map;
        let mut t = map.tile_of(from);
        let mut c = map.column(t, from);
        let mut f = from;
        let a = if super::cell_of(feet[0], feet[2]) == c { [feet[0], feet[2]] } else { super::centre(c) };
        let (over, last) = ([to[0] - a[0], to[2] - a[1]], super::cell_of(to[0], to[2]));
        // Every cell the line touches, so that the rest of a clear line is clear too.
        let edge = |c: [i32; 2], k: usize| {
            let border = (c[k] + i32::from(over[k] > 0.0)) as f32 * CELL_M;
            if over[k] == 0.0 { f32::INFINITY } else { (border - a[k]) / over[k] }
        };
        while c != last {
            let at = [edge(c, 0), edge(c, 1)];
            if at[0].min(at[1]) > 1.0 {
                return false;
            }
            // Through a corner it goes over it.
            let step = [0, 1].map(|k| if at[k] <= at[1 - k] + 1e-4 { over[k].signum() as i32 } else { 0 });
            let Some(d) = AROUND.iter().position(|o| *o == step) else { return false };
            let floor = &map.floors[f as usize];
            if floor.links & (1 << d) == 0 {
                return false;
            }
            let next = [c[0] + step[0], c[1] + step[1]];
            let free = |f: &Cell| !shut_at(&self.shut, *f) && !map.floors[*f as usize].on.over;
            let Some(to) = map.beside(floor.on, next).filter(free) else { return false };
            (f, c) = (to, next);
            if !map.of_tile(t).contains(&f) {
                t = map.tile_of(f);
            }
        }
        f == end
    }

    /// The shortest way from `from` to `to`, if there is one.
    pub(crate) fn way(&self, from: Cell, to: Cell) -> Option<Way> {
        let map = &*self.map;
        if from == to {
            return Some(Way { steps: vec![(from, true)], m: 0.0 });
        }
        let [s, e] = [from, to].map(|f| map.tile_of(f));
        let first = Local::new(map, s, &self.shut);
        let far = first.from(from, None).0;
        let last = Local::new(map, e, &self.shut);
        let left = last.from(to, None).0;
        let goal = Vec3::from_array(map.place(to));
        let least = |f: Cell| Vec3::from_array(map.place(f)).distance(goal);
        let mut best = Reached::default();
        let mut open = BinaryHeap::new();
        let reach = |best: &mut Reached, open: &mut BinaryHeap<_>, f: Cell, came: (f32, Cell, bool)| {
            if came.0.is_finite() && best.get(&f).is_none_or(|b| came.0 < b.0) {
                best.insert(f, came);
                open.push(Reverse((Metres(came.0 + least(f)), f)));
            }
        };
        if s == e {
            reach(&mut best, &mut open, to, (far[(to - first.first) as usize], from, true));
        }
        for &f in &self.net(s).steps {
            reach(&mut best, &mut open, f, (far[(f - first.first) as usize], from, true));
        }
        while let Some(Reverse((Metres(guess), f))) = open.pop() {
            if f == to {
                break;
            }
            let m = best[&f].0;
            if guess > m + least(f) + 1e-3 {
                continue;
            }
            let t = map.tile_of(f);
            if t == e {
                reach(&mut best, &mut open, to, (m + left[(f - last.first) as usize], f, true));
            }
            for (next, more, walked) in self.net(t).next(f) {
                reach(&mut best, &mut open, next, (m + more, f, walked));
            }
        }
        let m = best.get(&to)?.0;
        let mut steps = vec![];
        let mut at = to;
        while at != from {
            let (_, came, walked) = best[&at];
            steps.push((at, walked));
            at = came;
        }
        steps.push((from, true));
        steps.reverse();
        Some(Way { steps, m })
    }

    /// The cells from `a` to `b` inside one tile, without `a`.
    fn cells(&self, a: Cell, b: Cell) -> Vec<Cell> {
        let local = Local::new(&self.map, self.map.tile_of(a), &self.shut);
        let came = local.from(a, Some(b)).1;
        let mut out = vec![b];
        let mut at = came[(b - local.first) as usize];
        while at != NONE && local.first + Cell::from(at) != a {
            out.push(local.first + Cell::from(at));
            at = came[at as usize];
        }
        out.reverse();
        out
    }

    /// The corners of the first `ahead_m` metres of `way` or more for one who stands at `feet` on
    /// its first cell, and how many of its steps they take. The last corner lies on the last of
    /// those steps. With each: whether one goes there from the one before without seeing it, in a
    /// leap down or over something low.
    pub(super) fn corners(&self, way: &[(Cell, bool)], feet: [f32; 3], ahead_m: f32) -> (Vec<(Cell, bool)>, usize) {
        let mut cells = vec![way[0].0];
        let mut leaps = vec![];
        let mut taken = 0;
        for (k, legs) in way.windows(2).enumerate() {
            let (a, (b, walked)) = (legs[0].0, legs[1]);
            if walked {
                cells.extend(self.cells(a, b));
            } else {
                let [from, to] = [a, b].map(|c| self.map.place(c));
                if !self.clear(a, from, to, b) {
                    leaps.push(cells.len());
                }
                cells.push(b);
            }
            taken = k + 1;
            if cells.len() as f32 * CELL_M >= ahead_m {
                break;
            }
        }
        // Pull the string tight, in long strides first.
        let (mut out, mut at) = (vec![], 0);
        let sees = |a: usize, b: usize| {
            let from = if a == 0 { feet } else { self.map.place(cells[a]) };
            self.clear(cells[a], from, self.map.place(cells[b]), cells[b])
        };
        let low = |k: usize| self.map.floors[cells[k] as usize].on.over;
        while at + 1 < cells.len() {
            let mut far = at + 1;
            if low(far) {
                // Over all of it at once.
                while far + 1 < cells.len() && low(far) && !leaps.contains(&(far + 1)) {
                    far += 1;
                }
                out.push((cells[far], true));
                at = far;
                continue;
            }
            for stride in [8, 3, 1] {
                while far + stride < cells.len() && sees(at, far + stride) {
                    far += stride;
                }
            }
            out.push((cells[far], leaps.contains(&far)));
            at = far;
        }
        (out, taken)
    }
}
