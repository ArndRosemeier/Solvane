//! Room and passage kinds, and free placement of a room graph (Arnd,
//! 2026-12-16: delves read as a grid painted over; rooms and passages must
//! differ in size). The graph (rooms, links, roles, keys, doors) is decided
//! first and never changes here; this module only gives each room a kind and
//! a shape, each link a kind and a route, and finds places for them without a
//! lattice: distances and angles come from the graph and the sizes.
//!
//! Everything is seeded: the same seed gives the same cave.

use super::{Lobe, Plan, RoomForm};
use crate::noise::Rng;
use serde::Deserialize;
use solvane_base::flat::{self, Frame};
use std::f32::consts::TAU;

/// The narrowest a passage may be anywhere (the game camera and a group).
pub const MIN_WIDTH_M: f32 = 4.0;
/// The least rock left between a room and a passage or room it does not
/// join (metres, wall to wall).
pub const ROCK_BETWEEN_M: f32 = 5.0;

/// What a room is, before its size: the vocabulary that makes caves differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomKind {
    /// A small round room, about 10 to 13 m across and low.
    Nook,
    /// An ordinary room, 15 to 20 m, with one or two low side bays.
    Chamber,
    /// A long hall, about 40 to 55 m long and 14 to 17 m wide.
    Hall,
    /// A great cavern, 45 to 60 m across and tall, with lobes and pillars of
    /// rock left standing.
    Cavern,
    /// A wide, low hall held up by many pillars.
    Pillared,
}

/// What a passage is: each has its own width and height, and a passage can
/// still pinch and swell along its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PassageKind {
    /// Narrow and low (4 m), short.
    Squeeze,
    /// An ordinary passage that swells into a bay somewhere.
    Tunnel,
    /// A wide way (8 to 10 m), a place in its own right.
    Gallery,
    /// Narrow and as tall as the rock allows.
    Rift,
}

/// A room's shape: its main dome, lobes and pillars, in its own frame.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomShape {
    pub kind: RoomKind,
    /// Main dome: half width x, height, half depth z.
    pub size: [f32; 3],
    pub yaw_deg: f32,
    /// Its outline: the same for its lobes.
    pub plan: Plan,
    pub lobes: Vec<Lobe>,
    /// Pillars as a chamber takes them: x and z as fractions of the half
    /// sizes, and a radius in metres.
    pub pillars: Vec<[f32; 3]>,
}

impl RoomShape {
    /// The same room built to `form`: about as much floor inside straight
    /// walls, a hall as one long room, and pillars in rows. Bays that a cave
    /// has all round stay as one alcove.
    pub fn built_as(mut self, form: &RoomForm) -> Self {
        if form.plan == Plan::Cave {
            return self;
        }
        self.plan = form.plan;
        let share = match form.plan {
            Plan::Box | Plan::Apse => 0.88,
            Plan::Octagon => 0.96,
            Plan::Cross => 1.15,
            Plan::Cave | Plan::Oval | Plan::Lens => 1.0,
        };
        if self.kind == RoomKind::Hall {
            // seam-ok: the furthest bay of the hall's own row
            let long = self.lobes.iter().map(|l| l.at[1].abs()).fold(0.0, f32::max);
            self.size[2] = self.size[2].max(long);
            self.lobes.clear();
        }
        self.lobes.truncate(1);
        if form.plan == Plan::Lens {
            // A crack is long and narrow.
            self.lobes.clear();
            self.size[0] *= 0.72;
            self.size[2] = (self.size[2] * 1.35).max(self.size[0] * 1.8);
        }
        for s in std::iter::once(&mut self.size).chain(self.lobes.iter_mut().map(|l| &mut l.size)) {
            s[0] *= share;
            s[2] *= share;
        }
        if form.fitting(self.size).aisles.is_some() {
            self.pillars.clear();
        }
        for p in &mut self.pillars {
            p[0] = (p[0] / 0.42).round() * 0.46;
            p[1] = (p[1] / 0.36).round() * 0.42;
        }
        // Where three stood at random, two may now stand in one place, or in
        // the middle of the room.
        let mut kept: Vec<[f32; 3]> = vec![];
        for p in std::mem::take(&mut self.pillars) {
            if p[0] != 0.0 && p[1] != 0.0 && !kept.iter().any(|k| k[..2] == p[..2]) {
                kept.push(p);
            }
        }
        self.pillars = kept;
        self
    }

    /// The highest roof over the floor.
    pub fn top_m(&self) -> f32 {
        self.lobes
            .iter()
            .map(|l| l.size[1])
            .fold(self.size[1], f32::max)
    }

    /// The furthest the room reaches from its middle, in plan.
    pub fn reach_m(&self) -> f32 {
        self.lobes
            .iter()
            .map(|l| l.at[0].hypot(l.at[1]) + self.plan.reach(l.size[0], l.size[2]))
            .fold(self.plan.reach(self.size[0], self.size[2]), f32::max)
    }

    /// Keep a level landing across the entire room, including side bays.
    /// The carved outline can bulge past its nominal wall.
    pub fn landing_m(&self) -> f32 {
        self.reach_m() + 1.0
    }

    /// Whether the plan point (x, z) in the room's own frame is inside its
    /// planned outline (without the rock noise).
    pub fn inside_local(&self, x: f32, z: f32) -> bool {
        let e = |cx: f32, cz: f32, s: &[f32; 3]| {
            self.plan.inside([x - cx, z - cz], s[0], s[2]) > 0.0
        };
        e(0.0, 0.0, &self.size) || self.lobes.iter().any(|l| e(l.at[0], l.at[1], &l.size))
    }

    /// Whether the map point (x, z) is inside the room standing at `at`.
    pub fn inside(&self, at: [f32; 3], x: f32, z: f32) -> bool {
        let [lx, lz] = Frame::new(at, self.yaw_deg).to_own([x, z]);
        self.inside_local(lx, lz)
    }

    /// How far from the middle `at` the wall is, going towards (x, z).
    pub fn wall_towards(&self, at: [f32; 3], x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - at[0], z - at[2]);
        let len = dx.hypot(dz).max(1e-3);
        let (ux, uz) = (dx / len, dz / len);
        let mut r = 0.0;
        while r < self.reach_m() + 1.0 && self.inside(at, at[0] + ux * r, at[2] + uz * r) {
            r += 0.25;
        }
        r
    }
}

impl RoomKind {
    /// A shape of this kind, its roof never higher than `max_top_m` over its
    /// floor (the rock cover the caller can spare).
    pub fn shape(self, rng: &mut Rng, yaw_deg: f32, max_top_m: f32) -> RoomShape {
        let cap = |h: f32| h.min(max_top_m).max(super::MIN_HEADROOM_M + 0.2);
        let mut lobes = vec![];
        let mut pillars = vec![];
        let size = match self {
            RoomKind::Nook => {
                let r = rng.range([4.6, 5.8]);
                [r, cap(rng.range([4.8, 5.6])), r * rng.range([0.9, 1.2])]
            }
            RoomKind::Chamber => {
                let (a, b) = (rng.range([7.2, 9.4]), rng.range([7.2, 9.4]));
                let h = cap(rng.range([6.0, 7.4]));
                for _ in 0..rng.count([1, 2]) {
                    let ang = rng.range([0.0, TAU]);
                    let d = rng.range([0.78, 0.98]);
                    let r = rng.range([3.6, 5.4]);
                    lobes.push(Lobe {
                        at: [ang.sin() * a * d, ang.cos() * b * d],
                        size: [r, cap(rng.range([4.8, 5.6])), r * rng.range([0.8, 1.2])],
                    });
                }
                [a, h, b]
            }
            RoomKind::Hall => {
                let w = rng.range([6.8, 8.6]);
                let h = cap(rng.range([6.4, 8.0]));
                let len = rng.range([20.0, 27.0]);
                for sign in [-1.0f32, 1.0] {
                    for (k, t) in [0.52f32, 1.0].iter().enumerate() {
                        let r = w * rng.range([0.82, 1.0]);
                        lobes.push(Lobe {
                            at: [rng.range([-1.4, 1.4]), sign * len * t],
                            size: [r, cap(h * rng.range([0.8, 1.0]) - k as f32 * 0.6), r * 1.15],
                        });
                    }
                }
                [w, h, w * 1.15]
            }
            RoomKind::Cavern => {
                let (a, b) = (rng.range([15.0, 18.5]), rng.range([13.0, 16.5]));
                let h = cap(rng.range([10.0, 13.0]));
                let n = rng.count([3, 4]);
                let turn = rng.range([0.0, TAU]);
                for k in 0..n {
                    let ang = turn + k as f32 / n as f32 * TAU + rng.range([-0.35, 0.35]);
                    let d = rng.range([0.72, 0.92]);
                    let r = rng.range([7.5, 10.5]);
                    lobes.push(Lobe {
                        at: [ang.sin() * a * d, ang.cos() * b * d],
                        size: [
                            r,
                            cap(h * rng.range([0.55, 0.75])),
                            r * rng.range([0.85, 1.2]),
                        ],
                    });
                }
                for k in 0..rng.count([2, 3]) {
                    let ang = turn + 0.5 + k as f32 * 2.2 + rng.range([-0.3, 0.3]);
                    let d = rng.range([0.32, 0.55]);
                    pillars.push([ang.sin() * d, ang.cos() * d, rng.range([1.8, 2.6])]);
                }
                [a, h, b]
            }
            RoomKind::Pillared => {
                let (a, b) = (rng.range([15.0, 18.0]), rng.range([11.0, 13.5]));
                let h = cap(rng.range([5.2, 6.0]));
                let r = rng.range([6.0, 8.0]);
                let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
                lobes.push(Lobe {
                    at: [side * a * 0.85, rng.range([-0.3, 0.3]) * b],
                    size: [r, h, r * 1.2],
                });
                for i in [-1.0f32, 0.0, 1.0] {
                    for j in [-1.0f32, 1.0] {
                        if i == 0.0 && rng.chance(0.4) {
                            continue;
                        }
                        let x = i * 0.42 + rng.range([-0.06, 0.06]);
                        let z = j * 0.36 + rng.range([-0.06, 0.06]);
                        pillars.push([x, z, rng.range([1.3, 1.8])]);
                    }
                }
                [a, h, b]
            }
        };
        RoomShape {
            kind: self,
            size,
            yaw_deg,
            plan: Plan::Cave,
            lobes,
            pillars,
        }
    }
}

/// A passage's floor line and its width and height at each point.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    pub kind: PassageKind,
    pub points: Vec<[f32; 3]>,
    pub widths: Vec<f32>,
    pub heights: Vec<f32>,
}

impl Route {
    pub fn width_m(&self) -> f32 {
        self.widths.iter().copied().fold(MIN_WIDTH_M, f32::max)
    }
    pub fn height_m(&self) -> f32 {
        self.heights.iter().copied().fold(0.0, f32::max)
    }
    /// The narrowest it gets.
    pub fn narrowest_m(&self) -> f32 {
        self.widths.iter().copied().fold(f32::MAX, f32::min)
    }
}

/// One end of a passage: the room's middle (x, floor y, z) and its shape.
pub struct End<'a> {
    pub at: [f32; 3],
    pub shape: &'a RoomShape,
}

/// Lay a passage of `kind` from room `a` to room `b`. It leaves each room
/// through its wall, curves by `bend` (a share of its length, signed) and
/// ramps between the landings. Returns `None` if there is no space to
/// change height. Callers check [`steepest`] against their grade limit.
/// `roof_limit` (y) is the highest any roof may reach.
pub fn route(
    kind: PassageKind,
    a: &End,
    b: &End,
    bend: f32,
    rng: &mut Rng,
    roof_limit: f32,
) -> Option<Route> {
    // Where it leaves each room: inside the wall by a little, so the join
    // is cut by both.
    let ea = {
        let r = a.shape.wall_towards(a.at, b.at[0], b.at[2]) * 0.82;
        towards(a.at, b.at, r)
    };
    let eb = {
        let r = b.shape.wall_towards(b.at, a.at[0], a.at[2]) * 0.82;
        towards(b.at, a.at, r)
    };
    let (dx, dz) = (eb[0] - ea[0], eb[2] - ea[2]);
    let len = dx.hypot(dz).max(0.1);
    let (nx, nz) = (-dz / len, dx / len);
    // The curve starts inside each wall. Only change height between the
    // landings: a lower chamber carved through a ramp cuts a step into it.
    // The curve's projection on the chord advances linearly with t.
    let landing = |end: &End, p: [f32; 3]| (end.shape.landing_m() - flat::dist(end.at, p)).max(0.);
    let (start, finish) = if ea[1] == eb[1] {
        (0., len)
    } else {
        (landing(a, ea), len - landing(b, eb))
    };
    if finish <= start {
        return None;
    }
    // A quadratic curve through a control point off the straight line.
    let ctrl = [
        (ea[0] + eb[0]) * 0.5 + nx * bend * len,
        (ea[2] + eb[2]) * 0.5 + nz * bend * len,
    ];
    let steps = ((len / 3.5).ceil() as usize).max(2);
    let (w0, h0) = match kind {
        PassageKind::Squeeze => (rng.range([4.0, 4.4]), rng.range([4.7, 5.2])),
        PassageKind::Tunnel => (rng.range([4.8, 6.0]), rng.range([5.2, 6.2])),
        PassageKind::Gallery => (rng.range([8.0, 10.0]), rng.range([6.4, 7.8])),
        PassageKind::Rift => (rng.range([4.2, 4.8]), rng.range([9.0, 12.0])),
    };
    // A swell (a bay to stand in) or a pinch somewhere along it.
    let event = match kind {
        PassageKind::Tunnel if rng.chance(0.75) => {
            Some((rng.range([0.3, 0.7]), rng.range([1.6, 2.2])))
        }
        PassageKind::Gallery if rng.chance(0.5) => {
            Some((rng.range([0.3, 0.7]), rng.range([0.55, 0.65])))
        }
        PassageKind::Rift if rng.chance(0.5) => {
            Some((rng.range([0.3, 0.7]), rng.range([1.3, 1.5])))
        }
        _ => None,
    };
    let breadth = rng.range([0.08, 0.14]);
    let mut points = vec![a.at];
    let mut widths = vec![];
    let mut heights = vec![];
    for k in 0..=steps {
        let t = k as f32 / steps as f32;
        let u = 1.0 - t;
        let x = u * u * ea[0] + 2.0 * u * t * ctrl[0] + t * t * eb[0];
        let z = u * u * ea[2] + 2.0 * u * t * ctrl[1] + t * t * eb[2];
        let rise = ((t * len - start) / (finish - start)).clamp(0., 1.);
        let y = ea[1] + (eb[1] - ea[1]) * rise;
        points.push([x, y, z]);
        let bump = event.map_or(1.0, |(at, f)| {
            1.0 + (f - 1.0) * (-((t - at) / breadth).powi(2)).exp()
        });
        // A little breathing along it, never under the minimum.
        let breath = 1.0 + 0.08 * (t * 9.0 + bend * 7.0).sin();
        let w = (w0 * bump * breath).max(MIN_WIDTH_M);
        let h = (h0 * bump.max(1.0).sqrt() * breath).min(roof_limit - y);
        widths.push(w);
        heights.push(h.max(super::MIN_HEADROOM_M));
    }
    points.push(b.at);
    // The ends in the rooms' middles keep the width at the walls.
    widths.insert(0, widths[0]);
    heights.insert(0, heights[0]);
    widths.push(*widths.last().unwrap_or(&w0));
    heights.push(*heights.last().unwrap_or(&h0));
    Some(Route {
        kind,
        points,
        widths,
        heights,
    })
}

/// The point `r` metres from `from` towards `to`, on `from`'s floor.
fn towards(from: [f32; 3], to: [f32; 3], r: f32) -> [f32; 3] {
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let len = dx.hypot(dz).max(1e-3);
    [from[0] + dx / len * r, from[1], from[2] + dz / len * r]
}

/// The steepest stretch of a route's floor between its walls.
pub fn steepest(route: &Route) -> f32 {
    let n = route.points.len();
    route.points[1..n - 1]
        .windows(2)
        .map(|w| (w[1][1] - w[0][1]).abs() / flat::dist(w[1], w[0]).max(0.01))
        .fold(0.0, f32::max)
}

/// Push rooms apart and pull linked ones together until each link's gap
/// (wall to wall) is near what it asks and no two rooms come closer than
/// [`ROCK_BETWEEN_M`] plus room for a passage. `fixed` rooms stay put;
/// `keep_out` is a segment (x, z) every room keeps `clear` metres from.
pub fn relax(
    at: &mut [[f32; 2]],
    reach: &[f32],
    links: &[(usize, usize, f32)],
    fixed: &[bool],
    keep_out: ([f32; 2], [f32; 2], f32),
) {
    let n = at.len();
    for step in 0..400 {
        let k = 0.25 * (1.0 - step as f32 / 500.0);
        let mut push = vec![[0.0f32; 2]; n];
        for &(a, b, gap) in links {
            let want = reach[a] + reach[b] + gap;
            let (dx, dz) = (at[b][0] - at[a][0], at[b][1] - at[a][1]);
            let d = dx.hypot(dz).max(0.01);
            let f = (d - want) * 0.5 * k / d;
            push[a][0] += dx * f;
            push[a][1] += dz * f;
            push[b][0] -= dx * f;
            push[b][1] -= dz * f;
        }
        for a in 0..n {
            for b in a + 1..n {
                let want = reach[a] + reach[b] + ROCK_BETWEEN_M + 8.0;
                let (dx, dz) = (at[b][0] - at[a][0], at[b][1] - at[a][1]);
                let d = dx.hypot(dz).max(0.01);
                if d < want {
                    let f = (want - d) * 0.5 / d;
                    push[a][0] -= dx * f;
                    push[a][1] -= dz * f;
                    push[b][0] += dx * f;
                    push[b][1] += dz * f;
                }
            }
            let (p, q, clear) = keep_out;
            let (t, d) = seg(p, q, at[a]);
            let want = reach[a] + clear;
            if d < want {
                let c = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                let (dx, dz) = (at[a][0] - c[0], at[a][1] - c[1]);
                let l = dx.hypot(dz).max(0.01);
                push[a][0] += dx / l * (want - d);
                push[a][1] += dz / l * (want - d);
            }
        }
        for i in 0..n {
            if !fixed[i] {
                at[i][0] += push[i][0];
                at[i][1] += push[i][1];
            }
        }
    }
}

/// Where along p..q (0..1) the point x is nearest, and how far it is.
pub fn seg(p: [f32; 2], q: [f32; 2], x: [f32; 2]) -> (f32, f32) {
    let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
    let len2 = (dx * dx + dz * dz).max(1e-6);
    let t = (((x[0] - p[0]) * dx + (x[1] - p[1]) * dz) / len2).clamp(0.0, 1.0);
    (t, (x[0] - p[0] - dx * t).hypot(x[1] - p[1] - dz * t))
}

/// Why a layout leaves too little rock somewhere, or `None`: every route
/// keeps [`ROCK_BETWEEN_M`] from rooms it does not join and from routes it
/// shares no room with, and rooms keep it from each other.
pub fn crowding(
    rooms: &[([f32; 3], &RoomShape)],
    routes: &[(usize, usize, &Route)],
) -> Option<String> {
    for (i, (a, sa)) in rooms.iter().enumerate() {
        for (j, (b, sb)) in rooms.iter().enumerate().skip(i + 1) {
            let d = flat::dist(a, b);
            if d < sa.reach_m() + sb.reach_m() + ROCK_BETWEEN_M {
                return Some(format!("rooms {i} and {j} too close ({d:.1} m)"));
            }
        }
    }
    for (k, &(a, b, r)) in routes.iter().enumerate() {
        let n = r.points.len();
        let mid = &r.points[1..n - 1];
        for (i, (at, s)) in rooms.iter().enumerate() {
            if i == a || i == b {
                continue;
            }
            for (p, w) in mid.iter().zip(&r.widths[1..n - 1]) {
                let d = flat::dist(p, at);
                if d < s.reach_m() + w * 0.5 + ROCK_BETWEEN_M {
                    return Some(format!("route {k} runs by room {i} ({d:.1} m)"));
                }
            }
        }
        for (l, &(c, d, o)) in routes.iter().enumerate().skip(k + 1) {
            let shared: Vec<usize> = [a, b].into_iter().filter(|x| *x == c || *x == d).collect();
            let m = o.points.len();
            for (p, w) in mid.iter().zip(&r.widths[1..n - 1]) {
                // Near a room both join the two may meet.
                if shared
                    .iter()
                    .any(|s| flat::dist(p, rooms[*s].0) < rooms[*s].1.reach_m() + 10.0)
                {
                    continue;
                }
                for (q, v) in o.points[1..m - 1].iter().zip(&o.widths[1..m - 1]) {
                    if shared
                        .iter()
                        .any(|s| flat::dist(q, rooms[*s].0) < rooms[*s].1.reach_m() + 10.0)
                    {
                        continue;
                    }
                    let gap = flat::dist(p, q);
                    if gap < (w + v) * 0.5 + ROCK_BETWEEN_M {
                        return Some(format!("routes {k} and {l} too close ({gap:.1} m)"));
                    }
                }
            }
        }
    }
    None
}

/// Pick by weight: `weights` as (thing, weight), never empty.
pub fn pick<T: Copy>(rng: &mut Rng, weights: &[(T, f32)]) -> T {
    let total: f32 = weights.iter().map(|w| w.1).sum();
    let mut x = rng.f32() * total;
    for &(t, w) in weights {
        if x < w {
            return t;
        }
        x -= w;
    }
    weights[weights.len() - 1].0
}
