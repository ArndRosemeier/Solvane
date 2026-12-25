//! Lava led through the land in channels that people built
//! (`data/world/<continent>/lava_runs.json`): out of a spring in the rock,
//! down in level reaches between stone walls, over the edge into the sea.
//! This lays them out on the finished land and answers where the lava stands;
//! the game builds the walls and draws the lava
//! (`solvane_game::towns::landmarks::lava_run`).
//!
//! A channel stands on the land, it is not dug into it: its lava lies over
//! the highest ground between its walls, so the walls are always there to
//! keep a walker out.

use crate::dungeon::melt::rounded;
use crate::world::P2;
use crate::{bad, AreaError};
use serde::Deserialize;
use solvane_base::flat;
use std::path::Path;

/// How thick the walls are.
pub const WALL_M: f32 = 0.6;
/// The walls stand this far over the lava.
pub const FREEBOARD_M: f32 = 0.5;
/// The lava stands at least this far over the land under it.
const OVER_LAND_M: f32 = 0.55;
/// From one reach to the next it falls at least so far.
const LEAST_DROP_M: f32 = 1.0;
/// The ground is bare and black this far from the walls.
const SCORCHED_M: f32 = 1.6;
/// The pool where it falls into the sea.
const POOL_M: f32 = 3.2;
/// The land is asked for its height every so far down the way.
const STEP_M: f32 = 0.5;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RunsFile {
    #[serde(default, rename = "note")]
    _note: Option<String>,
    runs: Vec<RunSpec>,
}

/// One entry of `lava_runs.json`; its note says what each field means.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunSpec {
    pub id: String,
    pub width_m: f32,
    bend_m: f32,
    way: Vec<P2>,
    pub spring: [f32; 3],
    drops_m: Vec<f32>,
    #[serde(default)]
    pub bridges: Vec<RunBridge>,
    pub fall_out_m: f32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunBridge {
    pub at_m: f32,
    pub width_m: f32,
}

pub(crate) fn load(path: &Path) -> Result<Vec<RunSpec>, AreaError> {
    let file: RunsFile = crate::read(path)?;
    for r in &file.runs {
        let far = r
            .way
            .windows(2)
            .map(|w| flat::dist(w[0], w[1]))
            .sum::<f32>();
        let falls = r.drops_m.windows(2).all(|d| d[0] + 3.0 < d[1]);
        if r.way.len() < 2
            || !(1.0..=6.0).contains(&r.width_m)
            || !(1.0..=20.0).contains(&r.fall_out_m)
        {
            return bad(format!(
                "{}: lava run {} needs a way, 1 to 6 m of width and a fall of 1 to 20 m",
                path.display(),
                r.id
            ));
        }
        if !falls || r.drops_m.iter().any(|d| !(2.0..far - 5.0).contains(d)) {
            return bad(format!(
                "{}: lava run {}: drops go down its way, 3 m or more apart",
                path.display(),
                r.id
            ));
        }
    }
    Ok(file.runs)
}

/// A level stretch of a run between two drops.
#[derive(Debug, Clone, Copy)]
pub struct Reach {
    pub from_m: f32,
    pub to_m: f32,
    /// How high its lava stands.
    pub level: f32,
}

/// A run as it lies on the land.
#[derive(Debug, Clone)]
pub struct Run {
    pub spec: RunSpec,
    path: Vec<P2>,
    /// Metres down the way at each point of the path.
    down: Vec<f32>,
    pub reaches: Vec<Reach>,
    /// Where it falls into the sea, and how high the pool there stands.
    pub pool: [f32; 3],
    lo: P2,
    hi: P2,
}

impl Run {
    fn new(spec: RunSpec, sea: f32, height: &dyn Fn(f32, f32) -> f32) -> Self {
        let way: Vec<_> = spec.way.iter().map(|[x, z]| [*x, 0.0, *z]).collect();
        let path: Vec<P2> = rounded(&way, spec.bend_m)
            .into_iter()
            .map(|[x, _, z]| [x, z])
            .collect();
        let mut down = vec![0.0];
        for w in path.windows(2) {
            down.push(down[down.len() - 1] + flat::dist(w[0], w[1]));
        }
        let mut run = Run {
            spec,
            path,
            down,
            reaches: vec![],
            pool: [0.0; 3],
            lo: [0.0; 2],
            hi: [0.0; 2],
        };
        let ends = [&[0.0], &run.spec.drops_m[..], &[run.length_m()]].concat();
        run.reaches = ends
            .windows(2)
            .map(|w| Reach {
                from_m: w[0],
                to_m: w[1],
                level: run.over_land(w[0], w[1], height),
            })
            .collect();
        for i in (1..run.reaches.len()).rev() {
            let low = run.reaches[i].level + LEAST_DROP_M;
            run.reaches[i - 1].level = run.reaches[i - 1].level.max(low);
        }
        let (end, [dx, dz]) = run.at(run.length_m());
        let [x, z] = [
            end[0] + dx * run.spec.fall_out_m,
            end[1] + dz * run.spec.fall_out_m,
        ];
        run.pool = [x, height(x, z).max(sea) + 0.3, z];
        for k in 0..2 {
            let all = || run.path.iter().map(|p| p[k]).chain([[x, z][k]]);
            run.lo[k] = all().fold(f32::MAX, f32::min);
            run.hi[k] = all().fold(f32::MIN, f32::max);
        }
        run
    }

    /// The lowest a reach's lava may stand.
    fn over_land(&self, from_m: f32, to_m: f32, height: &dyn Fn(f32, f32) -> f32) -> f32 {
        let n = ((to_m - from_m) / STEP_M).ceil() as usize;
        let mut top = f32::MIN;
        for i in 0..=n {
            let ([x, z], [dx, dz]) = self.at(from_m + (to_m - from_m) * i as f32 / n as f32);
            for off in [-1.0, -0.5, 0.0, 0.5, 1.0].map(|k| k * self.outer_m()) {
                top = top.max(height(x + dz * off, z - dx * off));
            }
        }
        top + OVER_LAND_M
    }

    pub fn length_m(&self) -> f32 {
        self.down[self.down.len() - 1]
    }

    pub fn half_m(&self) -> f32 {
        self.spec.width_m * 0.5
    }

    /// From its middle to the outside of its walls.
    pub fn outer_m(&self) -> f32 {
        self.half_m() + WALL_M
    }

    /// The middle of the run `down_m` along it, and the way it runs there.
    pub fn at(&self, down_m: f32) -> (P2, P2) {
        let i = self
            .down
            .partition_point(|d| *d < down_m)
            .clamp(1, self.path.len() - 1);
        let (a, b) = (self.path[i - 1], self.path[i]);
        let long = self.down[i] - self.down[i - 1];
        let t = (down_m - self.down[i - 1]) / long;
        (
            [0, 1].map(|k| a[k] + (b[k] - a[k]) * t),
            [0, 1].map(|k| (b[k] - a[k]) / long),
        )
    }

    pub fn reach_at(&self, down_m: f32) -> &Reach {
        let i = self.reaches.partition_point(|r| r.to_m <= down_m);
        &self.reaches[i.min(self.reaches.len() - 1)]
    }

    /// Metres down the run nearest to a point, and how far off its middle
    /// that point lies.
    fn beside(&self, p: P2) -> (f32, f32) {
        let mut best = (0.0, f32::MAX);
        for (i, w) in self.path.windows(2).enumerate() {
            let (off, t) = super::seg(p, w[0], w[1]);
            if off < best.1 {
                best = (self.down[i] + (self.down[i + 1] - self.down[i]) * t, off);
            }
        }
        best
    }

    fn within(&self, [x, z]: P2, m: f32) -> bool {
        let m = m + self.outer_m().max(POOL_M);
        (self.lo[0] - m..=self.hi[0] + m).contains(&x)
            && (self.lo[1] - m..=self.hi[1] + m).contains(&z)
    }

    /// How far a point lies from the walls or the pool, less than nothing
    /// inside them.
    pub fn off(&self, p: P2) -> f32 {
        let [x, _, z] = self.pool;
        (self.beside(p).1 - self.outer_m()).min(flat::dist(p, [x, z]) - POOL_M)
    }

    /// How high the lava stands at a point, if there is any.
    fn lava(&self, p: P2) -> Option<f32> {
        if !self.within(p, 0.0) {
            return None;
        }
        let (down, off) = self.beside(p);
        if off < self.half_m() {
            return Some(self.reach_at(down).level);
        }
        let [x, y, z] = self.pool;
        (flat::dist(p, [x, z]) < POOL_M).then_some(y)
    }
}

impl super::Continent {
    /// The lava led through built channels.
    pub fn lava_runs(&self) -> &[Run] {
        &self.lava_runs
    }

    pub(super) fn run_at(&self, x: f32, z: f32) -> Option<f32> {
        self.lava_runs.iter().find_map(|r| r.lava([x, z]))
    }

    /// Whether a built channel lies within `reach` metres of a point.
    pub(super) fn run_near(&self, p: P2, reach: f32) -> bool {
        self.lava_runs
            .iter()
            .any(|r| r.within(p, reach) && r.off(p) < reach)
    }

    /// How burnt the ground is beside a channel (0..1).
    pub(super) fn run_burnt(&self, x: f32, z: f32) -> f32 {
        let near = |r: &&Run| r.within([x, z], SCORCHED_M);
        let burnt = |r: &Run| (1.0 - r.off([x, z]) / SCORCHED_M).clamp(0.0, 1.0);
        self.lava_runs
            .iter()
            .filter(near)
            .map(burnt)
            .fold(0.0, f32::max)
    }

    /// Lay the map's channels on the finished land.
    pub(super) fn lay_lava_runs(&mut self) {
        let sea = self.map.frame.sea_level_m;
        let laid = (self.map.lava_runs().iter())
            .map(|s| Run::new(s.clone(), sea, &|x, z| self.height(x, z)))
            .collect();
        self.lava_runs = laid;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_flame(height: &dyn Fn(f32, f32) -> f32) -> Run {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        Run::new(map.lava_runs()[0].clone(), 0.0, height)
    }

    /// On any hill the lava lies over the land in level reaches, each lower
    /// than the last, and it is lava between the walls and nowhere else.
    #[test]
    fn a_run_steps_down_over_the_land_between_its_walls() {
        let hill = |x: f32, z: f32| (z - 4300.0) * 0.1 + (x * 0.7).sin() * 0.4;
        let r = first_flame(&hill);
        assert_eq!(r.reaches.len(), 8);
        for w in r.reaches.windows(2) {
            assert!(w[1].level <= w[0].level - LEAST_DROP_M + 1e-3 && w[0].to_m == w[1].from_m);
        }
        for i in 0..(r.length_m() as usize) {
            let ([x, z], [dx, dz]) = r.at(i as f32 + 0.3);
            let level = r.lava([x, z]).unwrap();
            assert!(level > hill(x, z) + 0.5);
            let out = r.outer_m() + 0.05;
            assert!(r.lava([x + dz * out, z - dx * out]).is_none());
        }
        let [x, y, z] = r.pool;
        assert_eq!(r.lava([x, z]), Some(y));
    }
}
