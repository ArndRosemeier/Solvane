//! Open cuts in the blocks: the mouths of the clefts, and the ways up.
//!
//! Where a cleft ends at the open, the wall it splits runs across its end
//! and shuts it; each such end is cut open to the land outside. And a
//! plateau whose walls stand all round it cannot be walked onto: ravines
//! climb from a wall's foot back into the block until they come out on
//! its top, steep enough to be a climb and gentle enough for a horse.

use super::passage::{Opening, Passage, Station};
use super::{unbend, District, DistrictSample, FLOOR_M};
use crate::noise::{hash3, smoothstep, unit};
use crate::world::P2;
use solvane_base::flat;

/// A way up climbs this much per metre.
pub(super) const GRADE: f32 = 0.34;
/// Its sides stand this steep, metres up per metre out.
const SIDE: f32 = 1.5;
/// A way up keeps this far from the passages, the clefts' mouths and the
/// other ways up, metres: no floor over a tunnel's roof, no ravine into a
/// gorge or into another ravine.
const OFF_PASSAGE_M: f32 = 30.0;
/// On the grid the district is walked on, a step steeper than this is a
/// wall (a walker takes more, but the grid rounds a low wall off).
const WALK: f32 = 0.6;
/// The grid the district is walked on to find its shut tops, metres.
const WALK_CELL_M: f32 = 5.0;
/// A top smaller than this gets no way up: a stack stays a stack.
const LEAST_TOP_M2: f32 = 5000.0;
const OPEN: u32 = u32::MAX - 1;

/// The district's land on the grid it is walked on: metres over the sea,
/// near enough (the smoothed land under it and its own rise).
struct Walked {
    h: Vec<f32>,
    nx: usize,
    nz: usize,
    origin: P2,
    /// Cells a walker comes to by a way up.
    open: Vec<usize>,
}

impl Walked {
    fn cell(&self, q: P2) -> Option<usize> {
        let (i, j) = (
            ((q[0] - self.origin[0]) / WALK_CELL_M).round(),
            ((q[1] - self.origin[1]) / WALK_CELL_M).round(),
        );
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.nx && (j as usize) < self.nz)
            .then(|| j as usize * self.nx + i as usize)
    }

    fn at(&self, k: usize) -> P2 {
        [
            self.origin[0] + (k % self.nx) as f32 * WALK_CELL_M,
            self.origin[1] + (k / self.nx) as f32 * WALK_CELL_M,
        ]
    }

    /// Walk on from the cells in `stack`, marking each new one with
    /// `mark`: how many were walked.
    fn walk(&self, stack: &mut Vec<usize>, top: &mut [u32], mark: u32) -> usize {
        let (nx, nz, step) = (self.nx, self.nz, WALK * WALK_CELL_M);
        let mut n = 0;
        while let Some(k) = stack.pop() {
            n += 1;
            let (i, j) = (k % nx, k / nx);
            let near = [
                (i > 0).then(|| k - 1),
                (i + 1 < nx).then(|| k + 1),
                (j > 0).then(|| k - nx),
                (j + 1 < nz).then(|| k + nx),
            ];
            for k2 in near.into_iter().flatten() {
                if top[k2] == u32::MAX && (self.h[k2] - self.h[k]).abs() <= step {
                    top[k2] = mark;
                    stack.push(k2);
                }
            }
        }
        n
    }

    /// The ground no walker comes to from the district's border or by a
    /// way up, a step
    /// being too steep at more than [`WALK`]: the tops (and what else the
    /// walls shut in), each a patch of its own, the largest first.
    fn shut(&self) -> ShutTops {
        let (nx, nz) = (self.nx, self.nz);
        let mut top = vec![u32::MAX; nx * nz];
        let mut stack: Vec<usize> = (0..nx * nz)
            .filter(|k| k % nx == 0 || k % nx == nx - 1 || k / nx == 0 || k / nx == nz - 1)
            .chain(self.open.iter().copied())
            .collect();
        for &k in &stack {
            top[k] = OPEN;
        }
        self.walk(&mut stack, &mut top, OPEN);
        let mut sizes: Vec<(usize, u32)> = vec![];
        for k in 0..nx * nz {
            if top[k] == u32::MAX {
                let mark = sizes.len() as u32;
                top[k] = mark;
                stack.push(k);
                sizes.push((self.walk(&mut stack, &mut top, mark), mark));
            }
        }
        let mut rank = vec![OPEN; sizes.len()];
        sizes.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        sizes.retain(|(n, _)| *n as f32 * WALK_CELL_M * WALK_CELL_M >= LEAST_TOP_M2);
        for (r, (_, mark)) in sizes.iter().enumerate() {
            rank[*mark as usize] = r as u32;
        }
        for t in top.iter_mut().filter(|t| **t != OPEN) {
            *t = rank[*t as usize];
        }
        ShutTops {
            top,
            nx,
            nz,
            origin: self.origin,
            tops: sizes.len(),
        }
    }
}

/// The tops no walker comes to: per cell of the grid the top it belongs
/// to (the largest is 0), or `OPEN`.
struct ShutTops {
    top: Vec<u32>,
    nx: usize,
    nz: usize,
    origin: P2,
    tops: usize,
}

impl ShutTops {
    fn top_at(&self, q: P2) -> Option<usize> {
        let (i, j) = (
            ((q[0] - self.origin[0]) / WALK_CELL_M).round(),
            ((q[1] - self.origin[1]) / WALK_CELL_M).round(),
        );
        if i < 0.0 || j < 0.0 || i as usize >= self.nx || j as usize >= self.nz {
            return None;
        }
        let t = self.top[j as usize * self.nx + i as usize];
        (t != OPEN).then_some(t as usize)
    }
}

/// A way up as it could be cut: its foot in the layout (where its floor
/// leaves the land or a lower top), the floor's height there, the heading
/// in, the length to the top, and a lot.
#[derive(Clone, Copy)]
struct Climb {
    foot: P2,
    from_m: f32,
    inn: P2,
    len: f32,
    lot: f32,
}

/// A step lower than this between two tops needs no way up, metres.
const LEAST_CLIMB_M: f32 = 6.0;
/// The longest way up, metres.
const MOST_M: f32 = 480.0;
/// A way comes out on its top no more than this over it (a step of its
/// search and a little), unless the top slopes away under it: the land
/// falls no more than [`FALL_M`] in that step.
const OVER_M: f32 = 2.0;
const FALL_M: f32 = 2.5;

/// A cleft's mouth is looked for this far out from the cleft's end, metres:
/// no scarp with its talus runs out further.
const MOUTH_M: f32 = 150.0;
/// A cleft that ends against this much standing rock is a blind end, not
/// a mouth, metres.
const PLUG_M: f32 = 14.0;
/// The land outside a mouth leads on this far, climbing no more than
/// [`CLIMB_M`] over its base, metres.
const LEADS_M: f32 = 24.0;
const CLIMB_M: f32 = 4.0;

/// Does the land lead on from `land`, away from the cleft's end? `rise` is
/// the blocks' height over it.
fn leads_on(land: P2, end: P2, rise: &dyn Fn(P2) -> f32) -> bool {
    const STEP: f32 = 2.0;
    let out = [land[0] - end[0], land[1] - end[1]];
    let mut seen = std::collections::HashSet::from([(0i32, 0i32)]);
    let mut stack = vec![(0, 0)];
    while let Some((i, j)) = stack.pop() {
        if (i as f32).hypot(j as f32) * STEP > LEADS_M {
            return true;
        }
        for next in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
            let q = [
                land[0] + next.0 as f32 * STEP,
                land[1] + next.1 as f32 * STEP,
            ];
            let outside = (q[0] - end[0]) * out[0] + (q[1] - end[1]) * out[1] > 0.0;
            if outside && rise(q) <= CLIMB_M && seen.insert(next) {
                stack.push(next);
            }
        }
    }
    false
}

impl District {
    /// Where a cleft ends at the open, the wall it splits runs across its
    /// end: the two blocks' edges meet at the joint, and their ledges and
    /// talus lie over the cleft's floor. Each such end gets an open cut
    /// from the cleft's floor out to where the land lies at its base, the
    /// nearest way of a few to either side of straight on.
    pub(super) fn open_mouths(&self) -> Vec<Passage> {
        let seed = self.frame.seed;
        let rise = |q: P2| {
            let [x, z] = unbend(seed, q);
            self.column(x, z).map(|col| {
                let stands = col.tiers[..col.n]
                    .iter()
                    .any(|t| t.e > 0.0 && t.full >= 0.5);
                (self.uncut(&col, x, z).rise, stands)
            })
        };
        let mut seen = std::collections::HashSet::new();
        let mut out = vec![];
        let clefts = self
            .tiers
            .iter()
            .flat_map(|t| &t.edges)
            .filter(|e| e.gap > 0.0);
        for e in clefts {
            for (end, from) in [(e.p0, e.p1), (e.p1, e.p0)] {
                let len = flat::dist(end, from);
                let u = [(end[0] - from[0]) / len, (end[1] - from[1]) / len];
                let key =
                    [end[0], end[1], u[0] * 64.0, u[1] * 64.0].map(|v| (v * 2.0).round() as i64);
                if len < 1.0 || !seen.insert(key) {
                    continue;
                }
                // The way out: the shortest of five headings that comes to
                // the land's base without crossing a block.
                let way = [0.0f32, -20.0, 20.0, -40.0, 40.0]
                    .iter()
                    .filter_map(|deg| {
                        let (sin, cos) = deg.to_radians().sin_cos();
                        let dir = [u[0] * cos - u[1] * sin, u[0] * sin + u[1] * cos];
                        let (mut t, mut rock) = (3.0, 0.0);
                        while t <= MOUTH_M {
                            // Past the rasters lies open land.
                            let Some((h, stands)) =
                                rise([end[0] + dir[0] * t, end[1] + dir[1] * t])
                            else {
                                return Some((t, dir));
                            };
                            if h < 1.0 {
                                return Some((t, dir));
                            }
                            if stands {
                                rock += 3.0;
                                if rock > PLUG_M {
                                    return None;
                                }
                            }
                            t += 3.0;
                        }
                        None
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                let Some((reach, dir)) = way.filter(|(t, _)| *t > 6.0) else {
                    continue;
                };
                let back = e.gap.min(len * 0.5) + FLOOR_M;
                // A dip in the block, no way out: its cut would be a niche.
                let land = [end[0] + dir[0] * reach, end[1] + dir[1] * reach];
                if !leads_on(land, end, &|q| rise(q).map_or(0.0, |r| r.0)) {
                    continue;
                }
                let a = unbend(seed, [end[0] - u[0] * back, end[1] - u[1] * back]);
                let mid = unbend(seed, end);
                let b = unbend(
                    seed,
                    [
                        end[0] + dir[0] * (reach + 6.0),
                        end[1] + dir[1] * (reach + 6.0),
                    ],
                );
                let station = |at: P2, half_m: f32| Station {
                    at,
                    half_m,
                    height_m: 0.0,
                };
                out.push(Passage::cut(vec![
                    station(a, FLOOR_M),
                    station(mid, FLOOR_M),
                    station(b, FLOOR_M + 0.04 * reach + 2.0),
                ]));
            }
        }
        out
    }

    /// The open cuts at the clefts' mouths, in world metres: each one's
    /// middle line from the cleft's floor out to the land.
    pub fn mouth_cuts(&self) -> Vec<Vec<P2>> {
        self.cuts.iter().map(|p| p.way().line).collect()
    }

    /// The open cut of a cleft's mouth a world point lies in or beside.
    pub(super) fn cut_at(&self, q: P2) -> Option<Opening> {
        self.cuts
            .iter()
            .filter_map(|p| p.at(q))
            .min_by(|a, b| a.over.total_cmp(&b.over))
    }

    /// The way up a world point lies in or beside; its `height_m` is the
    /// floor's height over the district's base there.
    pub(super) fn ramp_at(&self, q: P2) -> Option<Opening> {
        self.ramps
            .iter()
            .filter_map(|p| p.at(q))
            .min_by(|a, b| a.over.total_cmp(&b.over))
    }

    /// `whole` with the ways up cut into it: a floor that climbs from the
    /// foot of the wall to the top, between steep rock sides.
    pub(super) fn climb(&self, at: P2, whole: DistrictSample) -> DistrictSample {
        let Some(o) = self.ramp_at(at) else {
            return whole;
        };
        let out = o.over.max(0.0);
        let side = o.height_m + out * SIDE;
        if side >= whole.rise {
            return whole;
        }
        let rock = if out > 0.0 {
            smoothstep(1.0, 4.0, whole.rise - side)
        } else {
            0.0
        };
        DistrictSample {
            rise: side,
            cliff: rock,
            talus: 0.0,
            ..whole
        }
    }

    /// Every way up that could be cut, the shortest first: from three
    /// places on each open edge straight back into its block, as far as
    /// the floor needs to reach the top at [`GRADE`]. It starts on the
    /// land at the wall's foot, or on the lower top the wall stands on (a
    /// bench). A way that would leave its block again before it is up is
    /// none.
    fn climbs(&self) -> Vec<Climb> {
        let seed = self.frame.seed;
        // The land's rise at a point of the layout, and the top it lies
        // on there (the land outside the blocks is 0).
        let look = |q: P2| {
            let [x, z] = unbend(seed, q);
            self.column(x, z).map(|col| {
                let on = col.tiers[..col.n]
                    .iter()
                    .filter(|t| t.e > 0.0 && t.full >= 0.5);
                (
                    self.uncut(&col, x, z).rise,
                    on.map(|t| t.full).fold(0.0, f32::max),
                )
            })
        };
        let mut found = vec![];
        let open = self
            .tiers
            .iter()
            .flat_map(|t| &t.edges)
            .filter(|e| e.gap <= 0.0);
        for (e, share) in open.flat_map(|e| [0.25, 0.5, 0.75].map(|t| (e, t))) {
            let on = [
                e.p0[0] + (e.p1[0] - e.p0[0]) * share,
                e.p0[1] + (e.p1[1] - e.p0[1]) * share,
            ];
            let len = flat::dist(e.p1, e.p0);
            if len < 40.0 {
                continue;
            }
            let n = [(e.p1[1] - e.p0[1]) / len, -(e.p1[0] - e.p0[0]) / len];
            let top =
                |side: f32| look([on[0] + n[0] * side, on[1] + n[1] * side]).map_or(0.0, |l| l.1);
            // Into the higher side.
            let (a, b) = (top(12.0), top(-12.0));
            let inn = if a > b + LEAST_CLIMB_M {
                n
            } else if b > a + LEAST_CLIMB_M {
                [-n[0], -n[1]]
            } else {
                continue;
            };
            let at = |s: f32| [on[0] + inn[0] * s, on[1] + inn[1] * s];
            // Out to the wall's foot: the land, or the top below.
            let mut out = 6.0;
            let from_m = loop {
                match look(at(-out)) {
                    Some((rise, shelf)) if rise > shelf + 1.0 && out < 150.0 => out += 3.0,
                    Some((rise, shelf))
                        if rise > shelf + 1.0 || shelf > a.max(b) - LEAST_CLIMB_M =>
                    {
                        break None
                    }
                    Some((rise, _)) => break Some(rise),
                    None => break Some(0.0),
                }
            };
            let Some(from_m) = from_m else {
                continue;
            };
            // Back in, until the floor comes out on the top. The floor
            // never runs over the land: its foot moves in to the last
            // place the land lies under it (the wall stands back from its
            // edge here and there, and talus is less steep than the way).
            let (mut foot, mut s) = (-out, -out);
            let mut before = from_m;
            let head = loop {
                s += 3.0;
                let Some((rise, shelf)) = look(at(s)) else {
                    break None;
                };
                let before = std::mem::replace(&mut before, rise);
                let floor = from_m + GRADE * (s - foot);
                let on_top = shelf > from_m + LEAST_CLIMB_M && rise >= shelf - 1.0;
                if on_top && floor >= rise {
                    // Out on a top well under the floor, where the land
                    // fell away in one step, the way has left a thin block
                    // by its far wall: no way up. (A top that slopes away
                    // from its edge lies under the floor too, and is one.)
                    break (floor <= rise + OVER_M || before - rise <= FALL_M).then_some(s);
                } else if s - foot > MOST_M || rise < from_m - 1.5 {
                    // Too long a climb, or a gap under the way.
                    break None;
                } else if !on_top && floor > rise {
                    foot = s - (rise - from_m).max(0.0) / GRADE;
                }
            };
            if let Some(head) = head {
                found.push(Climb {
                    foot: at(foot),
                    from_m,
                    inn,
                    len: head - foot,
                    lot: unit(hash3(
                        seed ^ 0xA3B0,
                        (on[0] * 0.5) as i64,
                        (on[1] * 0.5) as i64,
                    )),
                });
            }
        }
        found.sort_by(|a, b| a.len.total_cmp(&b.len).then(a.lot.total_cmp(&b.lot)));
        found
    }

    /// The world point `s` metres up a way.
    fn up(&self, c: &Climb, s: f32) -> P2 {
        unbend(
            self.frame.seed,
            [c.foot[0] + c.inn[0] * s, c.foot[1] + c.inn[1] * s],
        )
    }

    /// Does a way up keep clear of the passages, the clefts' mouths and
    /// the ways up cut before it? (Two ways that come out at one place cut
    /// a notch into each other's floor.)
    fn clear_of_passages(&self, c: &Climb) -> bool {
        (0..=(c.len / 12.0) as usize + 1).all(|k| {
            let q = self.up(c, k as f32 * 12.0);
            let cut = self.passages.iter().chain(&self.cuts).chain(&self.ramps);
            cut.into_iter().all(|p| p.line_off(q) >= OFF_PASSAGE_M)
        })
    }

    /// Cut the ways up (asked once, when the district is laid, after its
    /// passages). The district is walked from its border; of the tops no
    /// walker comes to, the largest that a way can reach gets the
    /// shortest such way, and the district is walked again, until every
    /// top is open or the ways are spent.
    pub(super) fn lay_ramps(&mut self) {
        if self.spec.ways_up == 0 {
            return;
        }
        let climbs = self.climbs();
        let mut land = self.walked();
        // The ways that were cut and could not be walked (see `walks`).
        let mut failed = vec![false; climbs.len()];
        while self.ramps.len() < self.spec.ways_up as usize {
            let shut = land.shut();
            let way = (0..shut.tops).find_map(|top| {
                climbs.iter().enumerate().find(|(i, c)| {
                    !failed[*i]
                        && shut.top_at(self.up(c, c.len + 12.0)) == Some(top)
                        && shut.top_at(self.up(c, 0.0)).is_none()
                        && self.clear_of_passages(c)
                })
            });
            let Some((i, c)) = way else {
                break;
            };
            let n = ((c.len + 10.0) / 12.0).ceil() as usize;
            let line = (0..=n)
                .map(|k| {
                    // It ends where it comes out on the top.
                    let s = (-10.0 + k as f32 * 12.0).min(c.len + 2.0);
                    let wide = unit(hash3(
                        self.frame.seed ^ 0xA3B1,
                        (c.lot * 1.0e6) as i64,
                        k as i64,
                    ));
                    Station {
                        at: self.up(c, s),
                        half_m: 3.0 + 2.5 * wide,
                        height_m: c.from_m + GRADE * s.max(0.0),
                    }
                })
                .collect();
            self.ramps.push(Passage::cut(line));
            if !self.walks(&self.ramps[self.ramps.len() - 1]) {
                self.ramps.pop();
                failed[i] = true;
                continue;
            }
            // Where it comes out, the top is open from now on (the grid
            // is too coarse to follow a ravine's floor).
            land.open.extend(land.cell(self.up(c, c.len + 12.0)));
        }
    }

    /// Can a walker take this way, as it is cut, from end to end? Every
    /// 3 m of it no steeper than [`WALK`]: not where it comes out at a far
    /// rim or on the lip of a crack in its top, and the land drops beside
    /// its last steps.
    fn walks(&self, way: &Passage) -> bool {
        let level = |q: P2| self.datum_at(q[0], q[1]) + self.sample(q[0], q[1]).rise;
        way.line.windows(2).all(|w| {
            let (a, b) = (w[0].at, w[1].at);
            let len = flat::dist(b, a);
            let n = (len / 3.0).ceil().max(1.0) as usize;
            let at = |k: usize| {
                let t = k as f32 / n as f32;
                level([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
            };
            (0..n).all(|k| (at(k + 1) - at(k)).abs() <= WALK * len / n as f32)
        })
    }

    /// The district's land on the grid it is walked on.
    fn walked(&self) -> Walked {
        let b = self.bbox;
        let (nx, nz) = (
            ((b[2] - b[0]) / WALK_CELL_M).ceil() as usize + 1,
            ((b[3] - b[1]) / WALK_CELL_M).ceil() as usize + 1,
        );
        let mut land = Walked {
            h: vec![0.0; nx * nz],
            nx,
            nz,
            origin: [b[0], b[1]],
            open: vec![],
        };
        for k in 0..nx * nz {
            let [x, z] = land.at(k);
            land.h[k] = self.datum_at(x, z) + self.sample(x, z).rise;
        }
        land
    }

    /// The ways up, in world metres: each one's middle line from the foot
    /// of the wall to the top.
    pub fn ways_up(&self) -> Vec<Vec<P2>> {
        self.ramps.iter().map(|p| p.way().line).collect()
    }
}
