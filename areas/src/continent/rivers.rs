//! Rivers and brooks as the land sees them: their course, their channel at
//! every step of it, and the cross-section the ground is carved to.
//!
//! The map gives a river one line, one width and one depth. No river looks
//! like that: it grows on its way down, runs narrow where it falls and
//! broad where the land is level, goes from deep pool to shallow riffle
//! every few widths, swings across its valley floor with a cut bank
//! outside each bend and gravel inside, and parts round an island where it
//! is broad. [`RiverLine::course`] lays that out inside the corridor the
//! map gives it, so the valley, the roads and the towns beside it stay
//! where they are; at bridges and by places the river is as mapped.
//!
//! Brooks ([`crate::world::Brook`]) are the small streams of the land's own
//! drainage. Their lines are traced ahead of time (the game's example
//! `trace_brooks`); their water is laid on the land as it is, here.
use super::*;

/// The channel at one step of a river's course.
#[derive(Clone, Copy, Debug)]
pub struct Reach {
    pub width_m: f32,
    pub depth_m: f32,
    /// Which way the river turns here and how hard, -1..1: its outer bank
    /// lies on this side of the line (1 where [`RiverNear::side`] is 1).
    pub bend: f32,
    /// How far an island stands out of the middle, 0..1.
    pub isle: f32,
    /// Rise of a brook's own small valley per metre from its bank (rivers
    /// have the map's valley instead).
    pub lay: f32,
    /// How much a road's ford lies here, 0..1: shallow, with level banks.
    pub ford: f32,
}

impl Reach {
    fn mix(self, o: Reach, t: f32) -> Reach {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Reach {
            width_m: l(self.width_m, o.width_m),
            depth_m: l(self.depth_m, o.depth_m),
            bend: l(self.bend, o.bend),
            isle: l(self.isle, o.isle),
            lay: l(self.lay, o.lay),
            ford: l(self.ford, o.ford),
        }
    }

    pub(super) fn plain(width_m: f32, depth_m: f32) -> Reach {
        Reach {
            width_m,
            depth_m,
            bend: 0.,
            isle: 0.,
            lay: 0.,
            ford: 0.,
        }
    }
}

/// A river as the land sees it: its course (densified inland) and the
/// water's surface at every point, falling from source to mouth.
/// Mutate only via Continent::bake_rivers and Continent::bake_brooks.
pub struct RiverLine {
    /// The last segment continues the bed into the sea, without extending
    /// the valley, levees or the surrounding settlement's grading.
    pub(super) sea_outlet: bool,
    pub id: String,
    /// A small stream of the land's own drainage, not one of the map's
    /// rivers.
    pub brook: bool,
    /// The middle of the valley: the map's line. As many points as `line`.
    pub(super) axis: Vec<P2>,
    /// The middle of the water.
    pub line: Vec<P2>,
    pub surface: Vec<f32>,
    // How far the rapids sit below the original valley grade at each sample.
    pub(super) incision: Vec<f32>,
    /// The point lies in a lake (the lake shapes the ground there).
    pub in_lake: Vec<bool>,
    /// The channel at every point of `line`.
    pub reach: Vec<Reach>,
    /// The width and depth the map gives (a brook's at its mouth).
    pub width_m: f32,
    pub depth_m: f32,
    pub valley_m: f32,
}

/// The nearest river to a point.
#[derive(Clone, Copy, Debug)]
pub struct RiverNear {
    pub river: usize,
    pub brook: bool,
    pub distance: f32,
    /// Which side of the line the point lies on, -1 or 1.
    pub side: f32,
    pub surface: f32,
    pub(super) incision: f32,
    /// The channel here.
    pub width_m: f32,
    pub depth_m: f32,
    pub(super) reach: Reach,
    pub in_lake: bool,
}

/// How wide a brook's bank is and how high it stands over the water.
const BROOK_BANK_M: f32 = 1.3;
const BROOK_RISE: f32 = 0.4;
/// How far a brook shapes the land beside it, metres from its line.
pub(super) const BROOK_REACH_M: f32 = 30.0;
/// Spacing of a brook's points.
const BROOK_STEP_M: f32 = 4.0;
/// How deep a brook stands where a road fords it.
const BROOK_FORD_M: f32 = 0.16;
/// A river keeps the map's channel this far from a bridge, and changes to
/// its own over the second.
const CALM_M: [f32; 2] = [45.0, 90.0];

impl RiverLine {
    pub(super) fn section(&self, river: usize, k: usize, t: f32, distance: f32) -> RiverNear {
        let lerp = |v: &[f32]| v[k] + (v[k + 1] - v[k]) * t;
        let reach = self.reach[k].mix(self.reach[k + 1], t);
        RiverNear {
            river,
            brook: self.brook,
            distance,
            side: 1.0,
            surface: lerp(&self.surface),
            incision: lerp(&self.incision),
            width_m: reach.width_m,
            depth_m: reach.depth_m,
            reach,
            in_lake: self.in_lake[k] && self.in_lake[k + 1],
        }
    }

    /// The nearest of the segments `at` to a point, by how far the point
    /// lies from the water's edge.
    pub(super) fn nearest(rivers: &[RiverLine], at: &[(u16, u32)], p: P2) -> Option<RiverNear> {
        let mut best: Option<(f32, usize, usize, f32, f32)> = None;
        for &(ri, s) in at {
            let r = &rivers[ri as usize];
            let s = s as usize;
            let (d, t) = seg(p, r.line[s], r.line[s + 1]);
            let (a, b) = (r.reach[s].width_m, r.reach[s + 1].width_m);
            let edge = d - 0.5 * (a + (b - a) * t);
            if best.is_none_or(|b| edge < b.0) {
                best = Some((edge, ri as usize, s, t, d));
            }
        }
        let (_, ri, s, t, d) = best?;
        let r = &rivers[ri];
        let mut near = r.section(ri, s, t, d);
        let (a, b) = (r.line[s], r.line[s + 1]);
        let cross = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        near.side = if cross < 0.0 { -1.0 } else { 1.0 };
        Some(near)
    }

    /// Lay the river's own course and channel into its corridor (see the
    /// module's head). `calm` says how much a point must stay as mapped
    /// (0..1).
    pub(super) fn course(&mut self, seed: u64, calm: impl Fn(P2) -> f32) {
        let n = self.axis.len();
        if n < 4 {
            return;
        }
        let (w0, d0) = (self.width_m, self.depth_m);
        let arcs = arc_lengths(&self.axis);
        let total = arcs[n - 1].max(1.0);
        let mut held: Vec<f32> = (0..n)
            .map(|k| {
                if self.in_lake[k] {
                    1.0
                } else {
                    calm(self.axis[k])
                }
            })
            .collect();
        // Calm ends: the source as mapped, and the mouth with its passage
        // through the shore.
        for (k, h) in held.iter_mut().enumerate() {
            let end = 1.0 - smoothstep(1.5 * w0, 4.0 * w0 + 30.0, arcs[k]);
            let mouth = 1.0 - smoothstep(60.0 + 3.0 * w0, 160.0 + 6.0 * w0, total - arcs[k]);
            *h = h.max(mouth).max(if self.in_lake[0] || end < 1.0 {
                end * 0.5
            } else {
                0.0
            });
        }
        soften(&mut held, &arcs, 40.0);
        let noise = |salt: u64, s: f32| noise2(seed ^ salt, s, 0.37) * 1.4;
        let grade = self.grades(&arcs, 60.0);
        let mut reach = Vec::with_capacity(n);
        let mut offset = Vec::with_capacity(n);
        let (mut beat, mut swing) = (0.0f32, 0.0f32);
        for k in 0..n {
            let ds = if k == 0 { 0.0 } else { arcs[k] - arcs[k - 1] };
            let s = arcs[k];
            // Pool and riffle every six or seven widths, the swings about
            // twice as long, neither in step with a ruler.
            beat += std::f32::consts::TAU * ds / (6.5 * w0)
                * (1.0 + 0.45 * noise(0xBEA7, s / (9.0 * w0)));
            swing += std::f32::consts::TAU * ds / (12.0 * w0)
                * (1.0 + 0.4 * noise(0x5716, s / (15.0 * w0)));
            let riffle = beat.sin();
            let slow = noise(0x510, s / (13.0 * w0));
            let share = s / total;
            let steep = smoothstep(0.015, 0.07, grade[k]);
            let grown = 0.62 + 0.48 * share.powf(0.7);
            let w = w0 * grown * (1.0 - 0.42 * steep) * (1.0 + 0.42 * slow + 0.13 * riffle);
            let w = w.clamp((0.36 * w0).max(3.2_f32.min(w0)), 1.3 * w0);
            // The same water runs shallow where it is broad.
            let d = d0 * (0.65 + 0.4 * share) * (1.0 - 0.5 * riffle) * (w0 * grown / w).sqrt();
            let d = d.clamp((0.28 * d0).max(0.3_f32.min(d0)), 1.75 * d0);
            let free = 1.0 - held[k];
            let broad = if w0 > 12.0 {
                smoothstep(1.0, 1.2, w / w0)
            } else {
                0.0
            };
            let isle = broad * smoothstep(0.0, 0.35, noise(0x151E, s / (3.2 * w0)));
            let mut here = Reach::plain(w0, d0).mix(
                Reach {
                    isle,
                    ..Reach::plain(w, d)
                },
                free,
            );
            here.isle = isle * smoothstep(0.7, 1.0, free);
            reach.push(here);
            let room = (w0 - here.width_m).max(0.0) * 0.5 + 0.22 * w0;
            offset.push(swing.sin() * room * free * (1.0 - 0.35 * steep));
        }
        self.line = (0..n)
            .map(|k| {
                let [x, z] = across(&self.axis, k);
                [
                    self.axis[k][0] + x * offset[k],
                    self.axis[k][1] + z * offset[k],
                ]
            })
            .collect();
        self.reach = reach;
        self.bend(&held);
    }

    /// The fall per metre round each point, over `over` metres either way.
    fn grades(&self, arcs: &[f32], over: f32) -> Vec<f32> {
        let n = arcs.len();
        (0..n)
            .map(|k| {
                let a = (0..k)
                    .rev()
                    .find(|&i| arcs[k] - arcs[i] >= over)
                    .unwrap_or(0);
                let b = (k..n).find(|&i| arcs[i] - arcs[k] >= over).unwrap_or(n - 1);
                (self.surface[a] - self.surface[b]) / (arcs[b] - arcs[a]).max(1.0)
            })
            .collect()
    }

    /// Set each point's bend from the course as laid.
    fn bend(&mut self, held: &[f32]) {
        let n = self.line.len();
        let turn: Vec<f32> = (0..n)
            .map(|k| {
                // Over about a width and a half either way.
                let reach = (1.5 * self.reach[k].width_m).max(8.0);
                let step = flat::dist(self.line[0], self.line[1]).max(0.5);
                let m = (reach / step).ceil() as usize;
                if k < m || k + m >= n {
                    return 0.0;
                }
                let (a, b, c) = (self.line[k - m], self.line[k], self.line[k + m]);
                let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
                let sin =
                    (u[0] * v[1] - u[1] * v[0]) / (flat::dist(a, b) * flat::dist(b, c)).max(1e-3);
                // Turning towards side 1 throws the water against side -1.
                (-2.6 * sin).clamp(-1.0, 1.0)
            })
            .collect();
        for k in 0..n {
            self.reach[k].bend = turn[k] * (1.0 - held[k]);
        }
    }
}

/// The unit direction across a line at its point `k`, towards the side
/// [`RiverNear::side`] calls 1.
pub(super) fn across(line: &[P2], k: usize) -> P2 {
    let (a, b) = (line[k.saturating_sub(1)], line[(k + 1).min(line.len() - 1)]);
    let len = flat::dist(a, b).max(1e-3);
    [-(b[1] - a[1]) / len, (b[0] - a[0]) / len]
}

/// Spread each value over the neighbours within `over` metres: nothing
/// along the line falls faster than 1 over that length.
fn soften(v: &mut [f32], arcs: &[f32], over: f32) {
    for k in 1..v.len() {
        v[k] = v[k].max(v[k - 1] - (arcs[k] - arcs[k - 1]) / over);
    }
    for k in (1..v.len()).rev() {
        v[k - 1] = v[k - 1].max(v[k] - (arcs[k] - arcs[k - 1]) / over);
    }
}

impl RiverNear {
    // Keep the valley, roads and bridge approaches at their original grade.
    pub(super) fn valley_level(self) -> f32 {
        self.surface + self.incision
    }

    pub(super) fn in_channel(self) -> bool {
        !self.in_lake && self.distance < self.bank_edge()
    }

    pub(super) fn above_mouth(self, sea: f32) -> bool {
        !self.in_lake && self.surface > sea + 0.05
    }

    /// Where the water is held: half the channel and its bank.
    pub(super) fn bank_edge(self) -> f32 {
        self.width_m * 0.5 + if self.brook { BROOK_BANK_M } else { BANK_M }
    }

    /// How far the point lies from the water's edge (negative in the water).
    pub fn from_edge(self) -> f32 {
        self.distance - self.width_m * 0.5
    }

    // Give each metre of extra bank height another metre of run, leaving
    // at least half the channel open even in a steep narrow creek.
    pub(super) fn water_half_width(self) -> f32 {
        self.width_m * 0.5 - self.incision.min(self.width_m * 0.24)
    }

    fn rise(self) -> f32 {
        if self.brook {
            BROOK_RISE * (1.0 - 0.8 * self.reach.ford)
        } else {
            BANK_RISE
        }
    }

    /// The same cross-section for carving, rebuilding the levee after
    /// grading, and sizing bridge supports.
    pub(super) fn profile(self, depth: f32) -> f32 {
        let ch = self.water_half_width();
        let edge = self.bank_edge();
        if self.distance < ch {
            self.surface - 0.1 - self.bed(depth, self.distance / ch)
        } else if self.distance < edge {
            // Undercut and steep outside a bend, a gentle beach inside.
            let outer = (self.reach.bend * self.side).max(0.0);
            let top = edge - 0.6 * outer * (edge - ch);
            self.surface - 0.1 + (self.rise() + self.incision) * smoothstep(ch, top, self.distance)
        } else {
            let back = self.distance - edge - if self.brook { 2.0 } else { LEVEE_TOP_M };
            let back = back.max(0.0);
            // (A brook on a hillside holds up its own bank, not the hill.)
            let steeper = if self.brook { 0.08 * back * back } else { 0.0 };
            self.valley_level() + self.rise() - LEVEE_BACK * back - steeper
        }
    }

    /// How far the bed lies under the water's edge, `t` of the way (0..1)
    /// from the middle to the bank: deepest towards the outside of a bend,
    /// with a gravel bar along the inside, and an island in the middle of
    /// a broad reach. Negative where bar or island stand out of the water.
    fn bed(self, depth: f32, t: f32) -> f32 {
        let Reach { bend, isle, .. } = self.reach;
        let out = t * self.side * bend.signum();
        let hard = bend.abs();
        let bowl = if self.brook {
            1.0 - t.powi(4)
        } else {
            1.0 - t * t
        };
        let skew = (1.0 + 0.9 * hard * out) * (1.0 - 0.6 * hard * smoothstep(0.0, 0.9, -out));
        let mut deep = depth * bowl * skew;
        // The bar's crest, with a chute between it and the bank behind it.
        let bar = smoothstep(0.35, 0.72, -out) * (1.0 - smoothstep(0.86, 1.0, -out));
        let bar = bar * smoothstep(0.25, 0.7, hard);
        deep += (-0.32 - deep) * bar;
        let isle = isle * (1.0 - smoothstep(0.1, 0.36, (t * self.side - 0.06).abs()));
        deep + (-0.6 - deep) * isle
    }

    /// The highest a brook lets the land stand beside it: its bed, its bank,
    /// and the sides of the small valley it has cut. `None` where a river's
    /// channel ends.
    pub(super) fn cut(self, depth: f32) -> Option<f32> {
        if self.in_channel() {
            return Some(self.profile(depth));
        }
        let past = self.distance - self.bank_edge();
        (self.brook && !self.in_lake).then(|| {
            // Its valley is a narrow one, wider only where a road goes down
            // to a ford: it eats into no road that runs beside it.
            let steeper = 0.03 - 0.018 * self.reach.ford;
            self.valley_level() + self.rise() + past * self.reach.lay + steeper * past * past
        })
    }
}

/// What water runs by a point: the nearest of the map's rivers and the
/// nearest brook, each by its water's edge.
#[derive(Clone, Copy)]
pub(super) struct Waters {
    pub river: Option<RiverNear>,
    pub brook: Option<RiverNear>,
}

impl Waters {
    /// The one whose water is nearer.
    pub fn nearer(self) -> Option<RiverNear> {
        match (self.river, self.brook) {
            (Some(r), Some(b)) => Some(if b.from_edge() < r.from_edge() { b } else { r }),
            (r, b) => r.or(b),
        }
    }

    /// The river channels cut into the land `h`.
    pub fn carve(self, h: f32, river_depth: impl Fn(&RiverNear) -> f32) -> f32 {
        let mut h = h;
        for r in [self.river, self.brook].into_iter().flatten() {
            if let Some(cut) = r.cut(river_depth(&r)) {
                h = h.min(cut);
            }
        }
        h
    }

    /// The land `h` with every bank standing over its water, except where
    /// the other one's channel opens it.
    pub fn hold(self, h: f32, sea: f32) -> f32 {
        let bank = |r: Option<RiverNear>, other: Option<RiverNear>| -> Option<f32> {
            let r = r.filter(|r| r.above_mouth(sea) && r.distance >= r.water_half_width())?;
            let open = other.and_then(|o| o.cut(o.depth_m)).unwrap_or(f32::MAX);
            Some(r.profile(0.0).min(open))
        };
        let mut h = h;
        for b in [bank(self.river, self.brook), bank(self.brook, self.river)] {
            h = b.map_or(h, |b| h.max(b));
        }
        h
    }
}

impl Continent {
    /// The rivers and brooks by a point.
    pub(super) fn waters(&self, x: f32, z: f32) -> Waters {
        Waters {
            river: RiverLine::nearest(&self.rivers, self.river_index.at(x, z), [x, z]),
            brook: RiverLine::nearest(&self.rivers, self.brook_index.at(x, z), [x, z]),
        }
    }

    /// The valley of the map's river nearest to a point: its level, and how
    /// far the point lies from the valley's middle. The width is the map's.
    /// (Brooks lie in the land as it is.)
    pub(super) fn valley_at(&self, x: f32, z: f32) -> Option<RiverNear> {
        let mut best: Option<RiverNear> = None;
        for &(ri, s) in self.valley_index.at(x, z) {
            let r = &self.rivers[ri as usize];
            let s = s as usize;
            if r.sea_outlet && s + 2 == r.axis.len() {
                continue;
            }
            let (d, t) = seg([x, z], r.axis[s], r.axis[s + 1]);
            if best.is_none_or(|b| d < b.distance) {
                best = Some(RiverNear {
                    width_m: r.width_m,
                    ..r.section(ri as usize, s, t, d)
                });
            }
        }
        best
    }

    /// The river or brook whose water is nearest to a point: the channel
    /// used by the bed, water surface, vegetation and atlas.
    pub fn river_at(&self, x: f32, z: f32) -> Option<RiverNear> {
        self.waters(x, z).nearer()
    }

    /// How much a river must keep the channel the map gives it at a point:
    /// at its bridges and fords, by places and what was placed beside it,
    /// and along roads.
    pub(super) fn river_calm(&self, river: &str, p: P2) -> f32 {
        let near = |d: f32, from: f32, over: f32| 1.0 - smoothstep(from, from + over, d);
        let mut calm = 0.0f32;
        for road in &self.map.roads {
            for c in road.crossings.iter().filter(|c| c.river == river) {
                calm = calm.max(near(flat::dist(c.at, p), CALM_M[0], CALM_M[1]));
            }
            calm = calm.max(near(polyline_distance(&road.line, p, false), 30.0, 30.0));
        }
        for q in &self.map.places {
            let r = q.footprint_m.unwrap_or(20.0) * 1.15;
            calm = calm.max(near(flat::dist(q.at, p), r + 30.0, 70.0));
        }
        for (at, r) in &self.recipes.placed {
            calm = calm.max(near(flat::dist(*at, p), r + 25.0, 40.0));
        }
        if let Some(patch) = &self.patch {
            calm = calm.max(near(patch.outside(p[0], p[1]), 60.0, 80.0));
        }
        for d in &self.districts {
            if in_box(&d.bbox, p[0], p[1]) {
                calm = 1.0;
            }
        }
        calm
    }

    /// Lay the traced brooks on the land with its roads. A brook that joins
    /// another is listed after it.
    pub(super) fn bake_brooks(&mut self) {
        let mut idx = Buckets::new(self.map.bounds, 48.0);
        let first = self.rivers.len();
        let laid = spread::map(&self.map.brooks, |b| self.lay_brook(b));
        for (b, (line, ground, width, ford)) in self.map.brooks.iter().zip(laid) {
            let mouth = line[line.len() - 1];
            // What it runs into: a lake, a river, an earlier brook or the sea.
            let end = self.mapped_lake(mouth[0], mouth[1]).or_else(|| {
                RiverLine::nearest(&self.rivers, self.river_index.at(mouth[0], mouth[1]), mouth)
                    .filter(|r| r.from_edge() < 1.0)
                    .or_else(|| {
                        RiverLine::nearest(&self.rivers, idx.at(mouth[0], mouth[1]), mouth)
                            .filter(|r| r.from_edge() < 2.0)
                    })
                    .map(|r| r.surface)
            });
            let end = end.unwrap_or(self.map.frame.sea_level_m);
            let r = brook_line(&b.id, self.map.seed, line, &ground, &width, &ford, end);
            idx.add(self.rivers.len() as u16, &r.line, BROOK_REACH_M);
            self.rivers.push(r);
        }
        debug_assert!(self.rivers[first..].iter().all(|r| r.brook));
        self.brook_index = idx;
    }

    /// A brook's winding line, the ground it runs over at each point (the
    /// lowest of its middle and both banks), its width there and how much
    /// of a road it crosses.
    #[allow(clippy::type_complexity)]
    fn lay_brook(&self, b: &crate::world::Brook) -> (Vec<P2>, Vec<f32>, Vec<f32>, Vec<f32>) {
        let line: Vec<P2> = b.line.iter().map(|p| [p[0], p[1]]).collect();
        let line = rounded(&line);
        let line = densify(&line, BROOK_STEP_M);
        let arcs = arc_lengths(&line);
        let n = line.len();
        let total = arcs[n - 1].max(1.0);
        let seed =
            self.map.seed ^ crate::noise::hash3(0xB700C, b.line[0][0] as i64, b.line[0][1] as i64);
        let width: Vec<f32> = arcs
            .iter()
            .map(|s| b.width_m[0] + (b.width_m[1] - b.width_m[0]) * (s / total))
            .collect();
        let ford_at = |p: P2| {
            self.road_at(p[0], p[1]).map_or(0.0, |r| {
                let edge = r.width_m * 0.5 + 1.0;
                1.0 - smoothstep(edge, edge + 9.0, r.distance)
            })
        };
        // It wanders a few widths off the traced line, less where it falls
        // steeply, ends or meets a road.
        let straight: Vec<f32> = line.iter().map(|p| self.shored(p[0], p[1])).collect();
        let wound: Vec<P2> = (0..n)
            .map(|k| {
                let (a, c) = (k.saturating_sub(5), (k + 5).min(n - 1));
                let grade = (straight[a] - straight[c]).abs() / (arcs[c] - arcs[a]).max(1.0);
                let ends = smoothstep(0.0, 24.0, arcs[k]) * smoothstep(4.0, 30.0, total - arcs[k]);
                let free =
                    ends * (1.0 - ford_at(line[k])) * (1.0 - 0.8 * smoothstep(0.06, 0.2, grade));
                let s = arcs[k];
                let bends =
                    noise2(seed, s / 17.0, 0.5) * 2.4 + noise2(seed ^ 0x9, s / 41.0, 0.5) * 2.0;
                let o = bends * (1.0 + width[k]) * free;
                let [x, z] = across(&line, k);
                [line[k][0] + x * o, line[k][1] + z * o]
            })
            .collect();
        let ford: Vec<f32> = wound.iter().map(|p| ford_at(*p)).collect();
        let ground = (0..n)
            .map(|k| {
                let [x, z] = across(&wound, k);
                let e = width[k] * 0.5 + BROOK_BANK_M;
                [0.0, -e, e, -e - 2.5, e + 2.5]
                    .iter()
                    .map(|d| {
                        let (px, pz) = (wound[k][0] + x * d, wound[k][1] + z * d);
                        self.roaded(px, pz, self.road_at(px, pz))
                    })
                    .fold(f32::MAX, f32::min)
            })
            .collect();
        (wound, ground, width, ford)
    }
}

/// A line's corners cut twice (Chaikin), its ends kept.
fn rounded(line: &[P2]) -> Vec<P2> {
    let mut out = line.to_vec();
    for _ in 0..2 {
        let mut next = vec![out[0]];
        for w in out.windows(2) {
            let mix = |t: f32| {
                [
                    w[0][0] + (w[1][0] - w[0][0]) * t,
                    w[0][1] + (w[1][1] - w[0][1]) * t,
                ]
            };
            next.push(mix(0.25));
            next.push(mix(0.75));
        }
        next.push(out[out.len() - 1]);
        out = next;
    }
    out
}

/// A brook on its ground: the water falls all the way to `end`, in steps
/// and pools where the land is steep, and the channel changes from pool to
/// riffle.
fn brook_line(
    id: &str,
    seed: u64,
    line: Vec<P2>,
    ground: &[f32],
    width: &[f32],
    ford: &[f32],
    end: f32,
) -> RiverLine {
    let n = line.len();
    let arcs = arc_lengths(&line);
    let seed = seed ^ crate::noise::hash3(0xB700C5, line[0][0] as i64, line[0][1] as i64);
    let mut surface = Vec::with_capacity(n);
    let mut prev = f32::MAX;
    for k in 0..n {
        let under = BROOK_RISE * (1.0 - 0.8 * ford[k]) + 0.04;
        prev = prev.min(ground[k] - under);
        surface.push(prev.max(end));
    }
    let noise = |salt: u64, s: f32| noise2(seed ^ salt, s, 0.61) * 1.4;
    let mut r = RiverLine {
        sea_outlet: false,
        id: id.into(),
        brook: true,
        axis: vec![],
        incision: vec![0.0; n],
        in_lake: vec![false; n],
        reach: vec![],
        width_m: width[n - 1],
        depth_m: 0.5,
        valley_m: 0.0,
        surface,
        line,
    };
    let grade = r.grades(&arcs, 14.0);
    r.reach = (0..n)
        .map(|k| {
            let s = arcs[k];
            let w = width[k];
            let riffle =
                (std::f32::consts::TAU * s / (7.0 * w + 6.0) + 2.0 * noise(0x3, s / 40.0)).sin();
            let steep = smoothstep(0.05, 0.2, grade[k]);
            let wide =
                w * (1.0 + 0.28 * noise(0x7, s / 23.0) - 0.14 * riffle) * (1.0 - 0.15 * steep);
            let deep = (0.24 + 0.075 * w) * (1.0 - 0.45 * riffle);
            let f = ford[k];
            Reach {
                width_m: wide.max(2.0) * (1.0 + 0.45 * f),
                depth_m: deep + (BROOK_FORD_M - deep) * f,
                bend: 0.0,
                isle: 0.0,
                lay: (0.42 + 0.3 * noise(0xB, s / 31.0) + 0.3 * steep).clamp(0.24, 0.9) * (1.0 - f)
                    + 0.12 * f,
                ford: f,
            }
        })
        .collect();
    r.bend(ford);
    step_pools(&mut r.surface, &grade, ford, end);
    r
}

/// Where a brook falls steeply it does so from pool to pool: level water,
/// then a short drop. Never above the even fall it replaces.
fn step_pools(surface: &mut [f32], grade: &[f32], ford: &[f32], end: f32) {
    const DROP_M: f32 = 0.55;
    let mut prev = f32::MAX;
    for (k, s) in surface.iter_mut().enumerate() {
        let amount = smoothstep(0.05, 0.1, grade[k]) * (1.0 - ford[k]);
        let t = (*s - end) / DROP_M;
        let down = t.floor();
        let stepped = end + DROP_M * (down + smoothstep(0.62, 1.0, t - down));
        prev = prev.min(*s + (stepped - *s) * amount);
        *s = prev.max(end);
    }
}

/// One step of a river's or brook's course, for what lies along it.
#[derive(Clone, Copy, Debug)]
pub struct RiverStep {
    /// The river and the step, the same whoever asks.
    pub key: (usize, usize),
    pub brook: bool,
    /// Its middle, the way it runs (a unit vector) and how long it is.
    pub at: P2,
    pub along: P2,
    pub length_m: f32,
    pub reach: Reach,
    /// How much the water falls here per metre.
    pub grade: f32,
    /// How much shallower than the reaches round it the water is, -1..1:
    /// a riffle over 0, a pool under it.
    pub riffle: f32,
}

impl Continent {
    /// The steps of the rivers and brooks whose middles lie in a rectangle
    /// (not in lakes, nor past the shore).
    pub fn river_steps(&self, min: P2, max: P2) -> Vec<RiverStep> {
        let mut keys = vec![];
        for index in [&self.river_index, &self.brook_index] {
            let (i0, j0) = index.cell_of(min[0], min[1]);
            let (i1, j1) = index.cell_of(max[0], max[1]);
            for (j, i) in (j0..=j1).flat_map(|j| (i0..=i1).map(move |i| (j, i))) {
                let mid = |k: isize, o: f32| o + (k as f32 + 0.5) * index.cell;
                keys.extend(index.at(mid(i, index.x0), mid(j, index.z0)));
            }
        }
        keys.sort_unstable();
        keys.dedup();
        keys.into_iter()
            .filter_map(|(ri, s)| {
                let (ri, s) = (ri as usize, s as usize);
                let r = &self.rivers[ri];
                let (a, b) = (r.line[s], r.line[s + 1]);
                let at = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
                let inside = (min[0]..max[0]).contains(&at[0]) && (min[1]..max[1]).contains(&at[1]);
                let length_m = flat::dist(a, b);
                let past = r.sea_outlet && s + 2 == r.line.len();
                if !inside || r.in_lake[s] || past || length_m < 0.1 {
                    return None;
                }
                let n = r.line.len();
                let span = if r.brook {
                    6
                } else {
                    ((4.0 * r.width_m / STEP_M) as usize).max(4)
                };
                let near = &r.reach[s.saturating_sub(span)..(s + span + 1).min(n)];
                let mean = near.iter().map(|r| r.depth_m).sum::<f32>() / near.len() as f32;
                let reach = r.reach[s].mix(r.reach[s + 1], 0.5);
                Some(RiverStep {
                    key: (ri, s),
                    brook: r.brook,
                    at,
                    along: [(b[0] - a[0]) / length_m, (b[1] - a[1]) / length_m],
                    length_m,
                    reach,
                    grade: (r.surface[s] - r.surface[s + 1]) / length_m,
                    riffle: (1.6 * (1.0 - reach.depth_m / mean.max(0.05))).clamp(-1.0, 1.0),
                })
            })
            .collect()
    }
}
