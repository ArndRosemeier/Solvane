//! Lava that runs through a dungeon in a bed cut into its floor: a slag canal
//! along a wall, a moat round an anvil. A run is a line over the floor; the
//! bed is carved along it, the melt stands a little under the floor beside
//! it, and where the line goes on into a wall the bed goes on as a culvert.
//!
//! One answer for everyone: what burns ([`Warren::lava_level`]), where nothing
//! may stand ([`Warren::dry_floor_below`]) and what the game draws all read
//! the same line.

use super::{Warren, WarrenError};
use serde::Deserialize;
use solvane_base::flat;

/// The melt stands this far under the floor beside it.
pub const LAVA_UNDER_M: f32 = 0.25;
/// The kerb laid along the bed: how wide it is, how high over the floor.
pub const KERB_M: f32 = 0.95;
pub const KERB_HIGH_M: f32 = 0.16;
/// A bridge's walk over the floor beside it.
pub const BRIDGE_HIGH_M: f32 = 0.3;
/// The bed is cut this far past the melt's edge, under the kerb that hides
/// how roughly the voxels draw it.
const CUT_PAST_M: f32 = 0.45;
/// A culvert is open this high over the floor in front of it.
pub const CULVERT_HIGH_M: f32 = 1.1;
/// Points round a bend.
const BEND: usize = 9;

/// One run of lava, as the dungeon's file gives it.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LavaRun {
    pub id: String,
    /// Down the flow: x, the height of the floor beside it, z.
    pub points: Vec<[f32; 3]>,
    pub width_m: f32,
    /// How deep the bed lies under the floor.
    #[serde(default = "deep")]
    pub depth_m: f32,
    /// It pours into its head from an iron lip here.
    #[serde(default)]
    pub lip: Option<[f32; 3]>,
    #[serde(default)]
    pub bridges: Vec<LavaBridge>,
}

/// A slab laid across a run: `at_m` metres down it, `width_m` to walk on.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct LavaBridge {
    pub at_m: f32,
    pub width_m: f32,
}

fn deep() -> f32 {
    1.6
}

/// Where a place lies beside a run.
#[derive(Clone, Copy, Debug)]
pub struct Beside {
    /// Metres down the run, and from its middle.
    pub down_m: f32,
    pub off_m: f32,
    /// The floor beside it there.
    pub floor: f32,
}

/// A run with its bends rounded.
#[derive(Clone, Debug)]
pub struct Lava {
    pub run: LavaRun,
    path: Vec<[f32; 3]>,
    /// Metres down the run at each point of the path.
    down: Vec<f32>,
    /// The box round the bed.
    lo: [f32; 3],
    hi: [f32; 3],
}

impl Lava {
    pub(super) fn new(run: &LavaRun) -> Result<Self, WarrenError> {
        let bad = |why: &str| Err(WarrenError(format!("lava {}: {why}", run.id)));
        if run.points.len() < 2 {
            return bad("needs two points");
        }
        if !(1.2..=8.0).contains(&run.width_m) || !(1.0..=4.0).contains(&run.depth_m) {
            return bad("1.2 to 8 m wide and 1 to 4 m deep");
        }
        let path = rounded(&run.points, run.width_m * 0.5 + KERB_M + 0.1);
        let mut down = vec![0.0];
        for w in path.windows(2) {
            let long = flat::dist(w[0], w[1]);
            if long < 0.01 {
                return bad("two points in one place");
            }
            down.push(down[down.len() - 1] + long);
        }
        let long = down[down.len() - 1];
        if (run.bridges.iter())
            .any(|b| b.at_m - b.width_m * 0.5 < 0.0 || b.at_m + b.width_m * 0.5 > long)
        {
            return bad("a bridge past its end");
        }
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        let r = run.width_m * 0.5 + 2.0;
        for p in &path {
            for (k, (under, over)) in [(r, r), (run.depth_m + 2.0, 3.0), (r, r)]
                .into_iter()
                .enumerate()
            {
                lo[k] = lo[k].min(p[k] - under);
                hi[k] = hi[k].max(p[k] + over);
            }
        }
        Ok(Self {
            run: run.clone(),
            path,
            down,
            lo,
            hi,
        })
    }

    pub fn length_m(&self) -> f32 {
        self.down[self.down.len() - 1]
    }

    /// The middle of the run `down_m` along it (at the floor's height), and
    /// the way it runs there (x, z).
    pub fn at(&self, down_m: f32) -> ([f32; 3], [f32; 2]) {
        let i = (self.down.partition_point(|d| *d < down_m)).clamp(1, self.path.len() - 1);
        let (a, b) = (self.path[i - 1], self.path[i]);
        let long = self.down[i] - self.down[i - 1];
        let t = (down_m - self.down[i - 1]) / long;
        let p = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
        (p, [(b[0] - a[0]) / long, (b[2] - a[2]) / long])
    }

    pub fn beside(&self, x: f32, z: f32) -> Beside {
        let mut best = Beside {
            down_m: 0.0,
            off_m: f32::MAX,
            floor: 0.0,
        };
        for (i, w) in self.path.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let (ux, uz) = (b[0] - a[0], b[2] - a[2]);
            let t = (((x - a[0]) * ux + (z - a[2]) * uz) / (ux * ux + uz * uz)).clamp(0.0, 1.0);
            let off_m = (x - a[0] - ux * t).hypot(z - a[2] - uz * t);
            if off_m < best.off_m {
                best = Beside {
                    down_m: self.down[i] + (self.down[i + 1] - self.down[i]) * t,
                    off_m,
                    floor: a[1] + (b[1] - a[1]) * t,
                };
            }
        }
        best
    }

    pub(super) fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        (self.lo, self.hi)
    }

    /// How far inside the bed `p` is, as [`Warren::open`] counts.
    pub(super) fn air(&self, p: [f32; 3]) -> f32 {
        if (0..3).any(|k| p[k] < self.lo[k] || p[k] > self.hi[k]) {
            return -100.0;
        }
        let b = self.beside(p[0], p[2]);
        (self.run.width_m * 0.5 + CUT_PAST_M - b.off_m)
            .min(p[1] - (b.floor - self.run.depth_m))
            .min(b.floor + CULVERT_HIGH_M - p[1])
    }

    /// The walk of a bridge over (x, z), if one lies there.
    pub(super) fn bridge(&self, x: f32, z: f32) -> Option<f32> {
        if self.run.bridges.is_empty() {
            return None;
        }
        let b = self.beside(x, z);
        (b.off_m <= self.run.width_m * 0.5 + KERB_M
            && (self.run.bridges.iter()).any(|s| (b.down_m - s.at_m).abs() <= s.width_m * 0.5))
        .then_some(b.floor + BRIDGE_HIGH_M)
    }
}

impl Warren {
    /// Its lava, in the order of the file.
    pub fn lava(&self) -> &[Lava] {
        &self.lava
    }

    /// The height of the melt under or round `p`, if feet at `p` are over a
    /// run of it with nothing between.
    pub fn lava_level(&self, p: [f32; 3]) -> Option<f32> {
        self.lava.iter().find_map(|l| {
            let b = l.beside(p[0], p[2]);
            let on_bridge = l.bridge(p[0], p[2]).is_some_and(|y| p[1] > y - 0.5);
            let near = (b.floor - l.run.depth_m - 1.0..b.floor + 6.0).contains(&p[1]);
            (b.off_m <= l.run.width_m * 0.5 && near && !on_bridge).then_some(b.floor - LAVA_UNDER_M)
        })
    }

    /// Whether a run or its kerb lies at (x, z) near the floor height `y`,
    /// or within `margin` metres of there: nothing is laid or set there.
    pub fn by_lava(&self, x: f32, y: f32, z: f32, margin: f32) -> bool {
        self.lava.iter().any(|l| {
            let b = l.beside(x, z);
            b.off_m <= l.run.width_m * 0.5 + KERB_M + margin
                && (y - b.floor).abs() < l.run.depth_m + 1.5
        })
    }
}

/// The line through `points` with its bends taken round by an arc of `r`
/// metres (less where they lie close), so that the inner kerb never folds.
pub(crate) fn rounded(points: &[[f32; 3]], r: f32) -> Vec<[f32; 3]> {
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
    let long = |a: [f32; 3], b: [f32; 3]| flat::dist(a, b).max(0.01);
    let last = points.len() - 1;
    // Of a length between two bends each has its half.
    let share = |end: bool| if end { 0.9 } else { 0.48 };
    let mut out = vec![points[0]];
    for (i, w) in points.windows(3).enumerate() {
        let (a, b, c) = (w[0], w[1], w[2]);
        let (la, lc) = (long(a, b), long(b, c));
        let way = |p: [f32; 3], q: [f32; 3], l: f32| [(q[0] - p[0]) / l, (q[2] - p[2]) / l];
        let (u, v) = (way(a, b, la), way(b, c, lc));
        let turn = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
        let half_tan = (turn.abs() * 0.5).tan();
        // How far before and after the corner the arc touches the lines.
        let off = (r * half_tan)
            .min(la * share(i == 0))
            .min(lc * share(i + 2 == last));
        if off < 0.02 {
            out.push(b);
            continue;
        }
        let r = off / half_tan * turn.signum();
        let (from, to) = (mix(b, a, off / la), mix(b, c, off / lc));
        for k in 0..=BEND {
            let t = k as f32 / BEND as f32;
            let (sin, cos) = (turn * t).sin_cos();
            // Along the first line, and square to it toward the bend's middle.
            let (on, over) = (r * sin, r * (1.0 - cos));
            let y = from[1] + (to[1] - from[1]) * t;
            out.push([
                from[0] + u[0] * on - u[1] * over,
                y,
                from[2] + u[1] * on + u[0] * over,
            ]);
        }
    }
    out.push(points[last]);
    out
}

#[cfg(test)]
mod tests {
    use super::super::{Warren, WarrenFile};
    use super::*;

    fn hall() -> Warren {
        let file: WarrenFile = serde_json::from_value(serde_json::json!({
            "id": "p", "name": "P", "place": "p", "seed": 7,
            "site": {
                "gorge": { "from": [0, 0, -100], "to": [0, 0, -60], "width_m": [10, 20], "wall_steep": 2.5 },
                "yard": { "at": [0, 0, -60], "radius_m": 15, "wall_steep": 2.5 }
            },
            "pieces": [{ "id": "hall", "kind": "chamber", "at": [0, 0, 0], "size": [16, 9, 16], "pillars": [] }],
            "lava": [{ "id": "canal", "points": [[-20, 0, 6], [6, 0, 6], [6, 0, -20]], "width_m": 3,
                "bridges": [{ "at_m": 18, "width_m": 4 }] }]
        }))
        .unwrap();
        Warren::new(file).unwrap()
    }

    /// The melt burns where its bed is cut and nowhere else, a bridge carries
    /// over it, and nothing is set in it or on its kerb.
    #[test]
    fn lava_runs_in_its_bed_under_the_bridge_and_into_the_wall() {
        let w = hall();
        let run = &w.lava()[0];
        // In the bed: melt over a deeper floor.
        assert_eq!(w.lava_level([-8., 0., 6.]), Some(-LAVA_UNDER_M));
        let bed = w.floor_below([-8., 1., 6.], 5.).unwrap();
        assert!((-1.9..-1.2).contains(&bed), "{bed}");
        assert!(w.dry_floor_below([-8., 1., 6.], 5.).is_none());
        assert!(w.dry_floor_below([-8., 1., 3.8], 5.).is_none(), "the kerb");
        // On the floor beside it.
        assert!(w.lava_level([-8., 0., 0.]).is_none());
        assert!(w.dry_floor_below([-8., 1., 0.], 5.).unwrap().abs() < 0.4);
        // On the bridge, and in the melt under it.
        let ([x, _, z], _) = run.at(18.);
        assert_eq!(w.floor_below([x, 1., z], 5.), Some(BRIDGE_HIGH_M));
        assert!(w.lava_level([x, BRIDGE_HIGH_M, z]).is_none());
        assert!(w.lava_level([x, -1.2, z]).is_some());
        // On into the rock as a culvert, low under the wall.
        assert!(w.open([-19., 0.5, 6.]) > 0. && w.open([-19., 2., 6.]) < 0.);
    }

    /// The arcs meet the lines, and no step of the line turns back.
    #[test]
    fn a_bend_is_a_smooth_arc_either_way() {
        for corner in [[8., 0., 8.], [8., 0., -8.]] {
            let line = rounded(&[[0., 0., 0.], [8., 0., 0.], corner], 3.);
            let near = line
                .iter()
                .map(|p| flat::dist(*p, [8., 0., 0.]))
                .fold(f32::MAX, f32::min);
            assert!((1.1..1.4).contains(&near), "{near}");
            for w in line.windows(3) {
                let ways = [flat::yaw_to(w[0], w[1]), flat::yaw_to(w[1], w[2])];
                assert!(
                    solvane_base::angle::turn_deg(ways[0], ways[1]).abs() < 16.,
                    "{w:?}"
                );
            }
            assert_eq!(line.last(), Some(&corner));
        }
    }

    #[test]
    fn a_run_with_a_bridge_past_its_end_is_refused() {
        let mut file = hall().file().clone();
        file.lava[0].bridges[0].at_m = 400.;
        assert!(Warren::new(file).is_err());
    }
}
