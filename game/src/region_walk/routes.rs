//! The ways of the walks: along the region's roads, and straight across its wild.

use solvane_areas::continent::Continent;
use solvane_areas::world::P2;
use solvane_base::flat;
use engine::rng::SplitMix64;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Metres between two points of a way.
const STEP_M: f32 = 10.0;
/// A road that ends here goes on where another one of the region begins this near.
const JOIN_M: f32 = 60.0;
/// The grid the ways through the wild are looked for on.
const CELL_M: f32 = 16.0;
/// How far a way through the wild keeps off a road, and what a cell nearer costs.
const OFF_ROAD_M: f32 = 40.0;
const ON_ROAD_COSTS: f32 = 4.0;
/// The steepest ground a way leads over (rise per metre): easy ground, or in a region of mountains
/// all that a player can walk up (45 degrees, Engine's `Character`).
pub const STEEPEST: [f32; 2] = [0.7, 1.0];

#[derive(Clone, Debug)]
pub struct Route {
    pub name: String,
    pub road: bool,
    pub line: Vec<P2>,
}

impl Route {
    pub fn length_m(&self) -> f32 {
        length(&self.line)
    }
}

fn length(line: &[P2]) -> f32 {
    line.windows(2).map(|w| flat::dist(w[0], w[1])).sum()
}

/// Whether somebody on foot can stand there: dry, not too steep, outside every town.
pub fn open(c: &Continent, [x, z]: P2, steepest: f32) -> bool {
    c.map.on_land([x, z])
        && !in_town(c, [x, z])
        && c.slope(x, z) < steepest
        && c.water_level(x, z).is_none_or(|w| w < c.height(x, z) + 0.4)
}

fn in_town(c: &Continent, p: P2) -> bool {
    c.map.places.iter().any(|t| t.kind == "settlement" && flat::dist(t.at, p) < t.footprint_m.unwrap_or(0.0))
}

fn resampled(line: &[P2]) -> Vec<P2> {
    let mut out = vec![];
    for w in line.windows(2) {
        let n = (flat::dist(w[0], w[1]) / STEP_M).ceil().max(1.0) as usize;
        out.extend((0..n).map(|i| {
            let t = i as f32 / n as f32;
            [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]
        }));
    }
    out.extend(line.last());
    out
}

/// Up to `most` ways along the roads of the region `ri`, outside its towns, the longest first.
pub fn roads(c: &Continent, ri: usize, most: usize, [shortest, longest]: [f32; 2]) -> Vec<Route> {
    let mut runs: Vec<(String, Vec<P2>)> = vec![];
    for r in &c.roads {
        let name = c.map.roads.iter().find(|m| m.id == r.id).map_or(&r.id, |m| &m.name);
        for run in resampled(&r.line).chunk_by(|a, b| here(c, ri, *a) == here(c, ri, *b)) {
            if here(c, ri, run[0]) && run.len() > 1 {
                runs.push((name.clone(), run.to_vec()));
            }
        }
    }
    joined(&mut runs);
    let mut ways: Vec<Route> = vec![];
    for (name, run) in runs {
        // A long road is several walks, as many as fill it.
        let n = (length(&run) / longest).ceil().max(1.0) as usize;
        let size = run.len().div_ceil(n);
        ways.extend(run.chunks(size).map(|line| Route { name: name.clone(), road: true, line: line.to_vec() }));
    }
    ways.retain(|w| w.length_m() >= shortest);
    ways.sort_by(|a, b| b.length_m().total_cmp(&a.length_m()));
    ways.truncate(most);
    ways
}

fn here(c: &Continent, ri: usize, p: P2) -> bool {
    c.region_index(p[0], p[1]) == ri && !in_town(c, p)
}

/// Lets roads that meet be walked as one.
fn joined(runs: &mut Vec<(String, Vec<P2>)>) {
    let ends = |r: &(String, Vec<P2>)| [r.1[0], r.1[r.1.len() - 1]];
    while let Some((i, j)) = (0..runs.len()).flat_map(|i| (i + 1..runs.len()).map(move |j| (i, j))).find(|&(i, j)| {
        ends(&runs[i]).iter().any(|a| ends(&runs[j]).iter().any(|b| flat::dist(*a, *b) < JOIN_M))
    }) {
        let (name, mut other) = runs.remove(j);
        let run = &mut runs[i];
        let near = |a: P2, b: P2| flat::dist(a, b) < JOIN_M;
        let [head, _] = ends(run);
        if near(head, other[0]) || near(head, other[other.len() - 1]) {
            run.1.reverse();
        }
        if !near(run.1[run.1.len() - 1], other[0]) {
            other.reverse();
        }
        run.1.extend(other);
        if run.0 != name && !run.0.split(", ").any(|n| n == name) {
            run.0 = format!("{}, {name}", run.0);
        }
    }
}

/// The ground of a region on a grid: where one can walk, and which parts hang together.
struct Grid {
    at: P2,
    n: [usize; 2],
    /// What a step onto the cell costs, 0 where nobody walks.
    cost: Vec<f32>,
    part: Vec<usize>,
}

impl Grid {
    fn new(c: &Continent, ri: usize, steepest: f32) -> Self {
        let points = c.map.regions[ri].outline.iter().flatten();
        let (lo, hi) = points.fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| {
            ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])])
        });
        let n = [0, 1].map(|k| ((hi[k] - lo[k]) / CELL_M).ceil().max(1.0) as usize);
        let mut grid = Grid { at: lo, n, cost: vec![0.0; n[0] * n[1]], part: vec![usize::MAX; n[0] * n[1]] };
        for i in 0..grid.cost.len() {
            let p = grid.point(i);
            if here(c, ri, p) && open(c, p, steepest) {
                let road = c.road_at(p[0], p[1]).is_some_and(|r| r.distance < OFF_ROAD_M);
                grid.cost[i] = if road { ON_ROAD_COSTS } else { 1.0 };
            }
        }
        for i in 0..grid.cost.len() {
            if grid.cost[i] == 0.0 || grid.part[i] != usize::MAX {
                continue;
            }
            let mut todo = vec![i];
            grid.part[i] = i;
            while let Some(a) = todo.pop() {
                for (b, _) in grid.beside(a).collect::<Vec<_>>() {
                    if grid.part[b] == usize::MAX {
                        grid.part[b] = i;
                        todo.push(b);
                    }
                }
            }
        }
        grid
    }

    fn point(&self, i: usize) -> P2 {
        let [x, z] = [i % self.n[0], i / self.n[0]];
        [self.at[0] + (x as f32 + 0.5) * CELL_M, self.at[1] + (z as f32 + 0.5) * CELL_M]
    }

    /// The cells one can step to from `a`, and how long the step is.
    fn beside(&self, a: usize) -> impl Iterator<Item = (usize, f32)> + '_ {
        let [x, z] = [(a % self.n[0]) as i32, (a / self.n[0]) as i32];
        (-1..=1).flat_map(move |dz| (-1..=1).map(move |dx| (dx, dz))).filter_map(move |(dx, dz)| {
            let (u, v) = (x + dx, z + dz);
            let inside = u >= 0 && v >= 0 && u < self.n[0] as i32 && v < self.n[1] as i32;
            let b = if inside { (v * self.n[0] as i32 + u) as usize } else { a };
            (b != a && self.cost[b] > 0.0).then(|| (b, CELL_M * ((dx * dx + dz * dz) as f32).sqrt()))
        })
    }

    /// The best way from `a` to `b`, which lie in one part.
    fn way(&self, a: usize, b: usize) -> Vec<P2> {
        let mut far = vec![f32::MAX; self.cost.len()];
        let mut from = vec![usize::MAX; self.cost.len()];
        let goal = self.point(b);
        let key = |d: f32, i: usize| Reverse(((d + flat::dist(self.point(i), goal)) * 100.0) as u64);
        let mut heap = BinaryHeap::from([(key(0.0, a), a)]);
        far[a] = 0.0;
        while let Some((k, i)) = heap.pop() {
            if i == b {
                break;
            }
            if k != key(far[i], i) {
                continue;
            }
            for (j, step) in self.beside(i) {
                let d = far[i] + step * self.cost[j];
                if d < far[j] {
                    far[j] = d;
                    from[j] = i;
                    heap.push((key(d, j), j));
                }
            }
        }
        let mut way = vec![self.point(b)];
        let mut i = b;
        while i != a && from[i] != usize::MAX {
            i = from[i];
            way.push(self.point(i));
        }
        way.reverse();
        way
    }
}

/// Up to `most` ways straight across the wild of the region `ri`, far from each other.
pub fn wild(c: &Continent, ri: usize, most: usize, long_m: [f32; 2]) -> Vec<Route> {
    STEEPEST.iter().map(|&s| across(&Grid::new(c, ri, s), ri, most, long_m)).find(|w| !w.is_empty()).unwrap_or_default()
}

fn across(grid: &Grid, ri: usize, most: usize, [shortest, longest]: [f32; 2]) -> Vec<Route> {
    let cells: Vec<usize> = (0..grid.cost.len()).filter(|&i| grid.cost[i] == 1.0).collect();
    if cells.is_empty() {
        return vec![];
    }
    let mut rng = SplitMix64::new(0x3A1C ^ ri as u64);
    let mut any = || cells[(rng.next_u64() % cells.len() as u64) as usize];
    // Pairs as far apart as a walk is long, or as far as the region allows.
    let mut pairs: Vec<(usize, usize, f32)> = (0..4000).map(|_| (any(), any())).filter(|&(a, b)| grid.part[a] == grid.part[b])
        .map(|(a, b)| (a, b, flat::dist(grid.point(a), grid.point(b)))).collect();
    let want = pairs.iter().map(|p| p.2).fold(0.0, f32::max).min(longest * 0.85) * 0.9;
    pairs.retain(|p| (want..=longest * 0.95).contains(&p.2));
    let mid = |&(a, b, _): &(usize, usize, f32)| {
        let (a, b) = (grid.point(a), grid.point(b));
        [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
    };
    let mut ways: Vec<Route> = vec![];
    let mut mids: Vec<P2> = vec![];
    while ways.len() < most {
        let apart = |p: &(usize, usize, f32)| mids.iter().map(|m| flat::dist(*m, mid(p))).fold(f32::MAX, f32::min);
        let Some(best) = pairs.iter().copied().max_by(|p, q| apart(p).total_cmp(&apart(q))) else { break };
        pairs.retain(|p| *p != best);
        mids.push(mid(&best));
        let mut line = resampled(&grid.way(best.0, best.1));
        line.truncate((longest / STEP_M) as usize);
        if length(&line) >= shortest {
            let way = |a: P2, b: P2| ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"]
                [((180.0 - flat::yaw_to(a, b)).rem_euclid(360.0) / 45.0).round() as usize % 8];
            let [a, b] = [line[0], line[line.len() - 1]];
            ways.push(Route { name: format!("across the wild from {:.0} {:.0}, {}", a[0], a[1], way(a, b)), road: false, line });
        }
    }
    ways
}
