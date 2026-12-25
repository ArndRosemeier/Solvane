//! An open stone quarry: a level floor sunk into the ground, benches with
//! sheer faces round it, a haul road laid down across them and blocks of
//! rock left standing. The terrain itself carries walkers, cover queries,
//! weather and wandering monsters, as it does on [`super::Terraces`].
use super::{WarrenError, WarrenFile, MAX_FLOOR_GRADE};
use crate::noise::{hash3, smoothstep, unit};
use serde::Deserialize;
use solvane_base::flat::{self, Frame};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pit {
    /// The middle of the lowest floor, in map metres.
    pub at: [f32; 3],
    pub yaw_deg: f32,
    /// Half the lowest floor along the pit's own x and z.
    pub half_m: [f32; 2],
    /// From the floor up: each face's height and the level bench on top of
    /// it. The last bench's face is cut off where it meets the land.
    pub benches: Vec<Bench>,
    /// Haul roads, graded over whatever they cross.
    #[serde(default)]
    pub roads: Vec<Road>,
    /// Rock left standing on the floors.
    #[serde(default)]
    pub blocks: Vec<Block>,
    /// Pieces under the open sky of the pit (its named courts).
    #[serde(default)]
    pub open: Vec<String>,
    /// Galleries that come out through a face.
    #[serde(default)]
    pub exits: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bench {
    pub rise_m: f32,
    pub tread_m: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Road {
    /// Its middle, in map metres.
    pub points: Vec<[f32; 3]>,
    pub width_m: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    /// Its middle in the pit's own frame.
    pub at: [f32; 2],
    pub half_m: [f32; 2],
    /// Its level top, in map metres.
    pub top_y: f32,
    #[serde(default)]
    pub yaw_deg: f32,
}

/// A stone face stands this far out of plumb over its whole height.
const BATTER_M: f32 = 0.7;
/// Quarrymen took a face down in lifts this long.
const LIFT_M: f32 = 7.;
/// How far one lift stands behind its neighbour, at most.
const SET_BACK_M: f32 = 1.6;
/// A road's shoulder, eased into what it crosses.
const SHOULDER_M: f32 = 1.5;
/// Land round the rim that the pit may still ask about.
const APRON_M: f32 = 24.;

impl Pit {
    /// From the middle of the lowest floor to the rim, along x and z.
    pub fn reach(&self) -> [f32; 2] {
        let out: f32 = self.benches.iter().map(|b| b.tread_m).sum();
        self.half_m.map(|h| h + out)
    }

    /// Above everything that was cut: the last face runs on up to the land.
    pub fn top(&self) -> f32 {
        self.at[1] + self.benches.iter().map(|b| b.rise_m).sum::<f32>() + 40.
    }

    pub fn frame(&self) -> Frame<f32> {
        Frame::new(self.at, self.yaw_deg)
    }

    /// How far outside the lowest floor, and which wall that is (0..4) with
    /// the place along it.
    fn out(&self, [u, v]: [f32; 2]) -> (f32, u32, f32) {
        let (a, b) = (u.abs() - self.half_m[0], v.abs() - self.half_m[1]);
        if a > b {
            (a, (u > 0.) as u32, v)
        } else {
            (b, 2 + (v > 0.) as u32, u)
        }
    }

    /// Inside the rim, or within `margin` metres of it.
    pub fn covers(&self, x: f32, z: f32, margin: f32) -> bool {
        let p = self.frame().to_own([x, z]);
        self.out(p).0 <= self.reach()[0] - self.half_m[0] + margin
    }

    fn on_road(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let mut best: Option<(f32, f32)> = None;
        for road in &self.roads {
            for w in road.points.windows(2) {
                let (t, d) = super::seg_t([w[0][0], w[0][2]], [w[1][0], w[1][2]], [x, z]);
                let over = d - road.width_m * 0.5;
                if over < SHOULDER_M && best.is_none_or(|b| over < b.0) {
                    best = Some((over, w[0][1] + (w[1][1] - w[0][1]) * t));
                }
            }
        }
        best
    }

    /// Ground where carts and walkers go: keep loose rock off it.
    pub fn lane(&self, x: f32, z: f32) -> bool {
        self.on_road(x, z).is_some_and(|r| r.0 <= 0.)
    }

    pub fn height(&self, x: f32, z: f32, ground: f32) -> f32 {
        if !self.covers(x, z, APRON_M) {
            return ground;
        }
        let mut y = self.cut(x, z, ground);
        if let Some((over, road)) = self.on_road(x, z) {
            y += (road - y) * (1. - smoothstep(0., SHOULDER_M, over));
        }
        y
    }

    fn cut(&self, x: f32, z: f32, ground: f32) -> f32 {
        let own = self.frame().to_own([x, z]);
        let (out, wall, along) = self.out(own);
        let mut y = self.at[1];
        let mut foot = 0.;
        for (k, bench) in self.benches.iter().enumerate() {
            // Each lift of a face stands a little before or behind the next.
            let lift = (along / LIFT_M).floor() as i64;
            let seed = (k as u64) << 8 | wall as u64;
            let back = unit(hash3(seed ^ 0x9a17, lift, 0)) * SET_BACK_M;
            let d = out - foot - back;
            if d <= 0. {
                break;
            }
            y += bench.rise_m * (d / BATTER_M).min(1.);
            foot += bench.tread_m;
        }
        if out > self.reach()[0] - self.half_m[0] {
            y = ground;
        }
        for b in &self.blocks {
            let [cx, cz] = self.frame().to_world(b.at);
            let [u, v] = Frame::new([cx, 0., cz], self.yaw_deg + b.yaw_deg).to_own([x, z]);
            let d = (u.abs() - b.half_m[0]).max(v.abs() - b.half_m[1]);
            if d < BATTER_M {
                y = y.max(y + (b.top_y - y) * (1. - (d / BATTER_M).max(0.)));
            }
        }
        y.min(ground)
    }

    /// The whole pit belongs to the dungeon, not only what is cut under it.
    pub(super) fn survey(&self, min: &mut [f32; 3], max: &mut [f32; 3]) {
        let [a, b] = self.reach();
        for (u, v) in [(-a, -b), (-a, b), (a, -b), (a, b)] {
            let [x, z] = self.frame().to_world([u, v]);
            (min[0], max[0]) = (min[0].min(x), max[0].max(x));
            (min[2], max[2]) = (min[2].min(z), max[2].max(z));
        }
    }

    pub(super) fn check(&self, file: &WarrenFile) -> Result<(), WarrenError> {
        let bad = |why: String| Err(WarrenError(format!("{}: pit {why}", file.id)));
        if self.benches.is_empty()
            || self.half_m.iter().any(|h| *h < 10.)
            || (self.benches.iter())
                .any(|b| b.rise_m <= 0. || b.tread_m < SET_BACK_M + BATTER_M + 4.)
        {
            return bad("needs a floor of 20 m and benches one can walk along".into());
        }
        for road in &self.roads {
            if road.width_m < 5. || road.points.len() < 2 {
                return bad("road is too narrow".into());
            }
            for w in road.points.windows(2) {
                let grade = (w[1][1] - w[0][1]).abs() / flat::dist(w[0], w[1]).max(0.01);
                if grade > MAX_FLOOR_GRADE {
                    return bad(format!("road grade {grade:.2} at {:?}", w[0]));
                }
            }
        }
        for id in self.open.iter().chain(&self.exits) {
            if !file.pieces.iter().any(|p| &p.id == id) {
                return bad(format!("names no piece {id}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pit() -> Pit {
        serde_json::from_value(serde_json::json!({
            "at": [0, 10, 0], "yaw_deg": 0, "half_m": [30, 20],
            "benches": [{"rise_m": 9, "tread_m": 12}, {"rise_m": 9, "tread_m": 12}],
            "roads": [{"width_m": 8, "points": [[-20, 10, 22], [10, 19, 22]]}],
            "blocks": [{"at": [0, 0], "half_m": [12, 3], "top_y": 17}]
        }))
        .unwrap()
    }

    #[test]
    fn a_pit_steps_down_by_level_benches_and_never_stands_above_the_land() {
        let p = pit();
        assert_eq!(p.height(20., 12., 40.), 10., "the floor");
        assert_eq!(p.height(38., 0., 40.), 19., "the first bench");
        assert_eq!(p.height(50., 0., 40.), 28., "the second bench");
        assert_eq!(p.height(56., 0., 40.), 40., "the land beyond the rim");
        assert_eq!(
            p.height(50., 0., 22.),
            22.,
            "a bench ends where the land is lower"
        );
        assert_eq!(p.height(0., 0., 40.), 17., "the block left standing");
        // No strip of uncut land is left between a bench and the wall behind it.
        for i in 0..240 {
            let (at, z) = (30. + i as f32 * 0.1, i as f32 * 0.1 - 12.);
            assert!(
                p.height(at, z, 40.) <= 28.,
                "land stands in the pit at {at} {z}"
            );
        }
        assert!((p.height(-5., 22., 40.) - 14.5).abs() < 0.01, "the road");
        assert!(p.lane(-5., 22.) && !p.lane(0., 0.));
        assert!(p.covers(53., 0., 0.) && !p.covers(56., 0., 0.));
    }
}
