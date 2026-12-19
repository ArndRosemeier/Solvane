//! Passages: ways through a block at the level of the land round it, from
//! the open ground on one side to the open ground on the other. The land is
//! cut down to its base along the passage ([`District::sample`]) and the
//! rock above stays as a roof ([`District::rock`]): a tunnel under the
//! plateau, with a gully through the talus at each mouth.
//!
//! There are two kinds, and they are told apart at a glance. A natural one
//! follows the joints: it jogs from one joint to the next, is never the
//! same width twice, pinches to a squeeze and opens into chambers, and has
//! blind side rooms and here and there a hole in its roof. A made one was
//! cut for a road: straight, one arched section from end to end, a floor a
//! cart can use.

use super::{unbend, Frame, Located, Slab, Stand};
use crate::noise::{hash3, noise2, smoothstep, unit};
use crate::recipes::DistrictSpec;
use crate::world::{seg_dist, P2};

/// A natural passage's walls lean in over this much, metres.
pub(super) const WALL_M: f32 = 2.0;
/// A made passage's walls are cut sheer: this is what a metre grid holds.
pub(super) const CUT_WALL_M: f32 = 0.8;
/// The roof over a passage is at least this thick, metres; thinner, the
/// passage is an open gully.
pub(super) const LEAST_ROOF_M: f32 = 3.0;
/// How far beside its openings a passage still shapes the land (the V of
/// its gully through the talus), metres.
pub(super) const REACH_M: f32 = 60.0;
/// Passages keep this far from each other, metres.
const APART_M: f32 = 140.0;
/// A mouth's gully runs on at most this far past the block, metres.
const GULLY_M: f32 = 90.0;
/// Stations along a passage stand this far apart, metres.
const STEP_M: f32 = 6.0;

/// How a passage came to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Opened along the joints by water: no two stretches alike.
    Natural,
    /// Cut by people for a road.
    Made,
}

/// Land that falls steeper than this along a way is a cliff of its own: no
/// passage leads over it.
const LAND_CLIFF: f32 = 1.0;

/// A passage's section at one place on its line, in world metres.
#[derive(Clone, Copy, Debug)]
pub(super) struct Station {
    pub at: P2,
    /// Half its width at the floor.
    pub half_m: f32,
    /// Its height at the middle.
    pub height_m: f32,
}

/// One passage.
#[derive(Clone, Debug)]
pub(super) struct Passage {
    pub kind: Kind,
    /// The way through, from the open to the open.
    pub line: Vec<Station>,
    /// Blind side rooms: the neck where it leaves the line, and the room.
    pub rooms: Vec<[Station; 2]>,
    /// Holes in the roof: centre and radius.
    pub shafts: Vec<(P2, f32)>,
    /// Where the rock begins at each end, and the way out from there (set
    /// once the blocks can be asked: [`super::District::bake`]).
    pub mouths: Vec<(P2, P2)>,
    bbox: [f32; 4],
}

/// A passage as the game and the tests see it, in world metres.
#[derive(Clone, Debug)]
pub struct Way {
    pub kind: Kind,
    /// The middle line from the open to the open, about 6 m apart, with
    /// the width at the floor and the height at each point.
    pub line: Vec<P2>,
    pub wide_m: Vec<f32>,
    pub high_m: Vec<f32>,
    /// Blind side rooms: where the neck leaves the line, the room's
    /// middle and its radius.
    pub rooms: Vec<(P2, P2, f32)>,
    /// Holes in the roof: centre and radius.
    pub shafts: Vec<(P2, f32)>,
    /// Where the rock begins at each end, and the way out from there.
    pub mouths: Vec<(P2, P2)>,
}

/// The floor of a passage under a point, as what lies on it sees it
/// (`District::passage_floor`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub kind: Kind,
    /// Metres to the nearest middle line (the way through, or a neck into
    /// a side room): where one walks.
    pub off_m: f32,
    /// Half the floor's width where the point lies deepest in it, metres.
    pub half_m: f32,
    /// Under a hole in the roof.
    pub shaft: bool,
}

/// A passage at a point: how far the point lies outside the floor (below
/// zero on it), and the section there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Opening {
    pub kind: Kind,
    /// Metres outside the floor's edge.
    pub over: f32,
    /// Metres from the middle line.
    pub off: f32,
    pub half_m: f32,
    pub height_m: f32,
}

impl Opening {
    /// How far from the floor's edge the wall has closed, metres.
    pub fn wall(&self) -> f32 {
        match self.kind {
            Kind::Natural => WALL_M,
            Kind::Made => CUT_WALL_M,
        }
    }

    /// The ceiling here, in metres over the floor: a rough arch that comes
    /// down to the walls in a natural passage, a pointed vault on upright
    /// walls in a made one.
    pub fn ceiling(&self) -> f32 {
        match self.kind {
            Kind::Natural => {
                let t = (self.off / (self.half_m + WALL_M)).min(1.0);
                self.height_m * (0.55 + 0.45 * (1.0 - t * t).sqrt())
            }
            Kind::Made => {
                let spring = self.height_m * 0.55;
                let t = (self.off / self.half_m).min(1.0);
                spring + (self.height_m - spring) * (1.0 - t * t).powf(0.75)
            }
        }
    }
}

impl Passage {
    fn new(kind: Kind, line: Vec<Station>, rooms: Vec<[Station; 2]>, shafts: Vec<(P2, f32)>) -> Passage {
        let mut bbox = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for s in line.iter().chain(rooms.iter().flatten()) {
            let r = s.half_m + REACH_M + WALL_M;
            bbox = [
                bbox[0].min(s.at[0] - r),
                bbox[1].min(s.at[1] - r),
                bbox[2].max(s.at[0] + r),
                bbox[3].max(s.at[1] + r),
            ];
        }
        Passage {
            kind,
            line,
            rooms,
            shafts,
            mouths: vec![],
            bbox,
        }
    }

    /// An open cut along `line`: the land is cut down to its base as for a
    /// passage, and no rock is left over it.
    pub fn cut(line: Vec<Station>) -> Passage {
        Passage::new(Kind::Natural, line, vec![], vec![])
    }

    /// The box that holds every point this passage opens or roofs.
    pub fn bbox(&self) -> [f32; 4] {
        self.bbox
    }

    /// The passage at a world point, if the point is anywhere near it: of
    /// all its stretches and rooms, the one the point lies deepest in.
    pub fn at(&self, q: P2) -> Option<Opening> {
        let b = &self.bbox;
        if q[0] < b[0] || q[1] < b[1] || q[0] > b[2] || q[1] > b[3] {
            return None;
        }
        let stretches = self.line.windows(2).map(|w| (&w[0], &w[1]));
        let necks = self.rooms.iter().map(|r| (&r[0], &r[1]));
        let mut best: Option<Opening> = None;
        for (a, b) in stretches.chain(necks) {
            let (off, t) = seg_dist(q, a.at, b.at);
            let half_m = a.half_m + (b.half_m - a.half_m) * t;
            let over = off - half_m;
            if best.is_none_or(|o| over < o.over) {
                best = Some(Opening {
                    kind: self.kind,
                    over,
                    off,
                    half_m,
                    height_m: a.height_m + (b.height_m - a.height_m) * t,
                });
            }
        }
        best
    }

    pub fn way(&self) -> Way {
        Way {
            kind: self.kind,
            line: self.line.iter().map(|s| s.at).collect(),
            wide_m: self.line.iter().map(|s| 2.0 * s.half_m).collect(),
            high_m: self.line.iter().map(|s| s.height_m).collect(),
            rooms: self.rooms.iter().map(|r| (r[0].at, r[1].at, r[1].half_m)).collect(),
            shafts: self.shafts.clone(),
            mouths: self.mouths.clone(),
        }
    }

    /// Does the land itself carry the way from end to end? Not where it
    /// drops over a cliff of its own on the way (the coast's fall to the
    /// sea before a mouth): `land` is the land without the district.
    pub(super) fn keeps_off_cliffs(&self, land: &dyn Fn(f32, f32) -> f32) -> bool {
        self.line.windows(2).all(|w| {
            let (a, b) = (w[0].at, w[1].at);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1.0);
            (land(b[0], b[1]) - land(a[0], a[1])).abs() <= LAND_CLIFF * len
        })
    }

    /// The floor under a world point: none beside it. Of all the middle
    /// lines (the way through, and each neck into a side room) the nearest
    /// counts, whether or not its own floor holds the point: what lies by
    /// one wall must not stand in a doorway beside it.
    pub fn floor(&self, q: P2) -> Option<Floor> {
        let o = self.at(q).filter(|o| o.over <= 0.0)?;
        let stretches = self.line.windows(2).map(|w| (w[0].at, w[1].at));
        let necks = self.rooms.iter().map(|r| (r[0].at, r[1].at));
        let off_m = stretches.chain(necks).map(|(a, b)| seg_dist(q, a, b).0).fold(o.off, f32::min);
        Some(Floor { kind: self.kind, off_m, half_m: o.half_m, shaft: self.under_shaft(q) })
    }

    /// Is this world point under a hole in the roof?
    pub fn under_shaft(&self, q: P2) -> bool {
        self.shafts
            .iter()
            .any(|(c, r)| (q[0] - c[0]).hypot(q[1] - c[1]) < *r)
    }

    /// The nearest this passage's line comes to a world point, metres.
    pub(super) fn line_off(&self, q: P2) -> f32 {
        self.line
            .windows(2)
            .map(|w| seg_dist(q, w[0].at, w[1].at).0)
            .fold(f32::MAX, f32::min)
    }

    fn ends(&self) -> [P2; 2] {
        [self.line[0].at, self.line[self.line.len() - 1].at]
    }
}

/// A way through a block as the slabs give it, in the layout: from the
/// open at its first point to the open at its last, straight or with one
/// turn where it changes from a joint of one family to a joint of the
/// other, with the block's own edges at `in_m` and `out_m` along it.
struct Run {
    pts: Vec<P2>,
    in_m: f32,
    out_m: f32,
    lot: u64,
}

impl Run {
    fn len(&self) -> f32 {
        self.pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum()
    }

    /// The point `s` metres along the run and the way it heads there.
    fn along(&self, s: f32) -> (P2, P2) {
        let mut left = s;
        let last = self.pts.len() - 2;
        for (k, w) in self.pts.windows(2).enumerate() {
            let len = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            if left <= len || k == last {
                let dir = [(w[1][0] - w[0][0]) / len, (w[1][1] - w[0][1]) / len];
                return ([w[0][0] + dir[0] * left, w[0][1] + dir[1] * left], dir);
            }
            left -= len;
        }
        unreachable!("a run has two points or more")
    }

    fn ends(&self) -> [P2; 2] {
        [self.pts[0], self.pts[self.pts.len() - 1]]
    }

    fn lot(&self, salt: u64) -> f32 {
        unit(hash3(self.lot ^ salt, 0, 0))
    }

    /// A made passage: the straight line between the run's ends in the
    /// world, one section all the way.
    fn made(&self, seed: u64) -> Passage {
        let [a, b] = self.ends().map(|p| unbend(seed, p));
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        let n = (len / STEP_M).ceil().max(1.0) as usize;
        let (half_m, height_m) = (3.6 + 0.6 * self.lot(0x3A01), 7.4 + 1.0 * self.lot(0x3A02));
        let line = (0..=n)
            .map(|k| {
                let t = k as f32 / n as f32;
                Station {
                    at: [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
                    half_m,
                    height_m,
                }
            })
            .collect();
        Passage::new(Kind::Made, line, vec![], vec![])
    }

    /// A natural passage along the run: it jogs over to the next joint
    /// part of the way through, wanders, pinches and opens into chambers,
    /// and has blind rooms off to the sides.
    fn natural(&self, seed: u64) -> Passage {
        let len = self.len();
        let salt = seed ^ self.lot;
        let wave = |k: u64, s: f32, over_m: f32| noise2(salt ^ k, s / over_m, 0.37);
        // Chambers stand well inside the rock.
        let inside = (self.out_m - self.in_m - 36.0).max(0.0);
        let chambers: Vec<(f32, f32)> = (0..2u64)
            .filter(|k| inside > 20.0 + 50.0 * *k as f32)
            .map(|k| {
                let share = (k as f32 + self.lot(0x3B10 + k)) / 2.0;
                (self.in_m + 18.0 + inside * share, 7.0 + 6.0 * self.lot(0x3B20 + k))
            })
            .collect();
        let jog_at = self.in_m + (self.out_m - self.in_m) * (0.3 + 0.4 * self.lot(0x3B01));
        let jog = (8.0 + 8.0 * self.lot(0x3B02)) * if self.lot(0x3B03) < 0.5 { -1.0 } else { 1.0 };
        let station = |s: f32| {
            let rock = smoothstep(self.in_m - 6.0, self.in_m + 10.0, s)
                * (1.0 - smoothstep(self.out_m - 10.0, self.out_m + 6.0, s));
            let aside = jog * smoothstep(jog_at - 7.0, jog_at + 7.0, s) + 5.0 * wave(1, s, 55.0);
            // Narrow where the noise runs low, a squeeze where it runs lowest.
            let narrow = 0.5 + 0.5 * wave(2, s, 19.0);
            let mut half_m = 1.7 + 3.6 * narrow * narrow;
            let mut height_m = 3.4 + 3.0 * (0.5 + 0.5 * wave(3, s, 27.0));
            for (at, r) in &chambers {
                let bell = (-((s - at) / (r * 1.1)).powi(2)).exp();
                half_m += (r - half_m).max(0.0) * bell;
                height_m += r * 1.2 * bell;
            }
            // A cave's mouth is its widest and highest place but for a
            // chamber: frost and falls have opened it.
            for at in [self.in_m + 8.0, self.out_m - 8.0] {
                let bell = (-((s - at) / 13.0).powi(2)).exp();
                half_m += (6.5 - half_m).max(0.0) * bell;
                height_m += 6.5 * bell;
            }
            // Through the talus it is an open gully of one width.
            let half_m = 3.0 + (half_m - 3.0) * rock;
            let (p, dir) = self.along(s);
            let side = [-dir[1], dir[0]];
            let p = [p[0] + side[0] * aside * rock, p[1] + side[1] * aside * rock];
            (p, side, half_m, height_m)
        };
        let n = (len / STEP_M).ceil().max(1.0) as usize;
        let world = |p: P2, half_m: f32, height_m: f32| Station {
            at: unbend(seed, p),
            half_m,
            height_m,
        };
        let line: Vec<Station> = (0..=n)
            .map(|k| {
                let (p, _, half_m, height_m) = station(len * k as f32 / n as f32);
                world(p, half_m, height_m)
            })
            .collect();
        // Side rooms along the cross joints, clear of the chambers.
        let mut rooms = vec![];
        for k in 0..3u64 {
            let s = self.in_m + 14.0 + (self.out_m - self.in_m - 28.0).max(0.0) * (k as f32 + self.lot(0x3B30 + k)) / 3.0;
            if self.out_m - self.in_m < 50.0 + 30.0 * k as f32
                || chambers.iter().any(|(at, r)| (s - at).abs() < r + 10.0)
            {
                continue;
            }
            let (p, side, half_m, _) = station(s);
            let to = if self.lot(0x3B40 + k) < 0.5 { -1.0 } else { 1.0 };
            let reach = half_m + 12.0 + 14.0 * self.lot(0x3B50 + k);
            let room = [p[0] + side[0] * to * reach, p[1] + side[1] * to * reach];
            let r = 4.5 + 4.0 * self.lot(0x3B60 + k);
            rooms.push([world(p, 1.6, 3.2), world(room, r, r * 1.1 + 1.5)]);
        }
        // Daylight falls into the biggest chamber through a hole in its roof.
        let shafts = chambers
            .iter()
            .filter(|(_, r)| *r > 9.5)
            .map(|(at, r)| (unbend(seed, station(*at).0), r * 0.4))
            .collect();
        Passage::new(Kind::Natural, line, rooms, shafts)
    }
}

/// Every way through a standing block from the open ground on one side to
/// the open ground on another, if that is not too far: straight along the
/// strike, straight across it, and round a corner of the block (in along a
/// joint of one family, out along a joint of the other), which is the way
/// through the biggest and tallest blocks.
fn runs(f: &Frame, spec: &DistrictSpec, slabs: &[Slab], located: &Located) -> Vec<Run> {
    let stands = |p: [f32; 2]| {
        located
            .slab(p[0], p[1])
            .is_some_and(|i| slabs[i].stand != Stand::Out)
    };
    // From a place in a block out of it one way, then on through the talus:
    // how far the block's edge is, and how far the leg runs.
    let leave = |from: [f32; 2], dir: [f32; 2]| {
        let at = |t: f32| [from[0] + dir[0] * t, from[1] + dir[1] * t];
        let mut t = 0.0;
        while stands(at(t)) && t < spec.passage_m[1] {
            t += 4.0;
        }
        let edge = t;
        while !stands(at(t)) && t - edge < GULLY_M {
            t += 4.0;
        }
        // Stop short of the next block's wall.
        (edge, if stands(at(t)) { edge + (t - edge) * 0.5 } else { t })
    };
    let mut out = vec![];
    for (i, s) in slabs.iter().enumerate().filter(|(_, s)| s.stand == Stand::Cap) {
        for way in 0..8u64 {
            let lot = hash3(f.seed ^ 0x7A55, i as i64, way as i64);
            let share = |salt: u64| 0.2 + 0.6 * unit(hash3(lot ^ salt, 0, 0));
            let from = [
                s.u[0] + (s.u[1] - s.u[0]) * share(0x7A56),
                s.v[0] + (s.v[1] - s.v[0]) * share(0x7A57),
            ];
            let sign = |bit: u64| if lot >> bit & 1 == 0 { -1.0 } else { 1.0 };
            // Two legs from one place in the block: opposite ways along one
            // joint family (a straight run), or one leg along each (a turn).
            let (one, other) = match way % 4 {
                0 => ([0.0, -1.0], [0.0, 1.0]),
                1 => ([-1.0, 0.0], [1.0, 0.0]),
                _ => ([sign(40), 0.0], [0.0, sign(41)]),
            };
            let ((e0, t0), (e1, t1)) = (leave(from, one), leave(from, other));
            let through = e0 + e1;
            if through < spec.passage_m[0] || through > spec.passage_m[1] {
                continue;
            }
            let xz = |dir: [f32; 2], t: f32| f.xz(from[0] + dir[0] * t, from[1] + dir[1] * t);
            let (a, mid, b) = (xz(one, t0), f.xz(from[0], from[1]), xz(other, t1));
            let far = |p: P2, q: P2| (p[0] - q[0]).hypot(p[1] - q[1]);
            out.push(Run {
                in_m: far(a, xz(one, e0)),
                out_m: far(a, mid) + far(mid, xz(other, e1)),
                pts: if way % 4 < 2 { vec![a, b] } else { vec![a, mid, b] },
                lot,
            });
        }
    }
    out.sort_by_key(|r| r.lot);
    out
}

/// The passages through the standing slabs. The made ones come first: of
/// all the ways through, the ones nearest to where people travel (`near`
/// is how far a world point is from a road or a place). The rest are
/// natural, wherever the lot falls. `roofed` says whether the blocks roof
/// a passage well enough.
pub(super) fn trace(
    f: &Frame,
    spec: &DistrictSpec,
    slabs: &[Slab],
    located: &Located,
    near: &dyn Fn(P2) -> f32,
    roofed: &dyn Fn(&Passage) -> bool,
) -> Vec<Passage> {
    let runs = runs(f, spec, slabs, located);
    let mut out: Vec<Passage> = vec![];
    let take = |way: Passage, out: &mut Vec<Passage>| {
        let crowded = out.iter().any(|p| {
            way.ends().iter().any(|q| p.line_off(*q) < APART_M)
                || p.ends().iter().any(|q| way.line_off(*q) < APART_M)
        });
        if !crowded && roofed(&way) {
            out.push(way);
        }
    };
    let made = spec.passages_made.min(spec.passages) as usize;
    if made > 0 {
        let mut by_road: Vec<(f32, &Run)> = runs
            .iter()
            .map(|r| {
                let [a, b] = r.ends().map(|p| unbend(f.seed, p));
                (near(a).min(near(b)), r)
            })
            .collect();
        by_road.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, run) in by_road {
            if out.len() >= made {
                break;
            }
            take(run.made(f.seed), &mut out);
        }
    }
    for run in &runs {
        if out.len() >= spec.passages as usize {
            break;
        }
        take(run.natural(f.seed), &mut out);
    }
    out
}
