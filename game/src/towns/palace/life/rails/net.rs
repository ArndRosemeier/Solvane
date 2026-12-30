//! The railings of the house as lines a light can run along, and the way
//! from one floor to another along them. Metres of the palace's own.
use super::super::*;
use solvane_base::flat;
use std::f32::consts::TAU;

/// Over the finials of the balusters, a hand's breadth above the gold rail.
const RAIL_M: f32 = 1.5;
/// This far in from the rail, so that no post or door jamb swallows a light.
const IN_M: f32 = 0.16;
/// Corners are cut off this long before the lamp post that stands in them.
const BEVEL_M: f32 = 1.15;
/// How far from the middle of the lane lights fly through a room, where the
/// wall is too far off to show anybody the way.
const LANE_M: f32 = 1.75;
/// How high a light leaps over the open side of a deck.
const LEAP_M: f32 = 0.85;

/// A line with a measure along it. On the two sides of a route the measure is
/// that of its middle, so that lights left and right go round a corner together.
#[derive(Clone, Default)]
pub(super) struct Track(Vec<(f32, Vec3)>);

impl Track {
    /// `points` stretched evenly over the measure from `from` to `to`.
    fn leg(&mut self, from: f32, to: f32, points: &[Vec3]) {
        let long: f32 = points.windows(2).map(|p| p[0].distance(p[1])).sum();
        let mut gone = 0.;
        let mut last = points[0];
        for &p in points {
            gone += last.distance(p);
            last = p;
            self.0.push((from + (to - from) * gone / long.max(0.001), p));
        }
    }

    pub fn len(&self) -> f32 {
        self.0.last().map_or(0., |p| p.0)
    }

    pub fn at(&self, s: f32) -> Vec3 {
        let i = self.0.partition_point(|p| p.0 < s).clamp(1, self.0.len() - 1);
        let ((a, p), (b, q)) = (self.0[i - 1], self.0[i]);
        p.lerp(q, ((s - a) / (b - a).max(0.0001)).clamp(0., 1.))
    }

    /// The measure nearest to `p` between two others, and how far off `p` is.
    pub fn near(&self, p: Vec3, from: f32, to: f32) -> (f32, f32) {
        let mut best = (from, f32::INFINITY);
        for w in self.0.windows(2).filter(|w| w[1].0 >= from && w[0].0 <= to) {
            let along = w[1].1 - w[0].1;
            let t = ((p - w[0].1).dot(along) / along.length_squared().max(0.0001)).clamp(0., 1.);
            let far = p.distance(w[0].1 + along * t);
            if far < best.1 {
                best = ((w[0].0 + (w[1].0 - w[0].0) * t).clamp(from, to), far);
            }
        }
        best
    }
}

struct Spot {
    key: &'static str,
    at: Vec3,
    half: Vec3,
    room: bool,
    exits: Vec<Vec3>,
}

/// Two decks and what joins them: a flight or a bridge from edge to edge, or a well.
struct Link {
    ends: [usize; 2],
    edges: [Vec3; 2],
    /// From the first end to the second, exact: a deck's exits are compared with it.
    dir: Vec3,
    well: bool,
}

impl Link {
    fn long(&self) -> f32 {
        self.edges[0].distance(self.edges[1])
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Where {
    Deck(usize),
    Link(usize),
}

pub(super) struct Net {
    spots: Vec<Spot>,
    links: Vec<Link>,
}

/// The way somebody can walk, and the lines left and right of it.
pub(super) struct Route {
    pub middle: Track,
    pub sides: [Track; 2],
    /// Where one leaves a deck: a light waits there to show which way.
    pub stops: Vec<f32>,
}

/// To the right of whoever walks towards `ahead`.
fn right(ahead: Vec3) -> Vec3 {
    ahead.cross(Y)
}

impl Net {
    pub fn lay(source: &'static PalaceSurvey) -> Self {
        let mut spots: Vec<Spot> = source
            .decks
            .iter()
            .map(|(key, &[x, y, z, u, v])| Spot {
                key,
                at: Vec3::new(x, y, z),
                half: Vec3::new(u, 0., v),
                room: source.rooms.contains_key(key),
                exits: vec![],
            })
            .collect();
        let of = |spots: &[Spot], key: &str| spots.iter().position(|s| s.key == key).expect("a way leads to a surveyed deck");
        // The inverted arch: open, but no way.
        let bowl = of(&spots, "bowl");
        spots[bowl].exits.push(-X);
        let mut links = vec![];
        for pair in source.ways.iter().flat_map(|way| way.windows(2)) {
            let ends = [of(&spots, &pair[0]), of(&spots, &pair[1])];
            let d = spots[ends[1]].at - spots[ends[0]].at;
            let dir = if d.x == 0. { Z * d.z.signum() } else { X * d.x.signum() };
            let edges = [spots[ends[0]].at + dir * spots[ends[0]].half, spots[ends[1]].at - dir * spots[ends[1]].half];
            spots[ends[0]].exits.push(dir);
            spots[ends[1]].exits.push(-dir);
            links.push(Link { ends, edges, dir, well: false });
        }
        for (_, foot, lip) in &source.wells {
            // The two that come up from the quay start outside the house.
            let Some(foot) = foot else { continue };
            let ends = [of(&spots, foot), of(&spots, lip)];
            // One steps into it from the only door of its deck.
            let dir = -spots[ends[0]].exits[0];
            links.push(Link { ends, edges: ends.map(|k| spots[k].at), dir, well: true });
        }
        Self { spots, links }
    }

    /// The floor under somebody whose feet are at `p`.
    pub fn locate(&self, p: Vec3) -> Option<Where> {
        let over = |y: f32| (-1.2..3.2).contains(&(p.y - y)).then_some((p.y - y).abs());
        let decks = self.spots.iter().enumerate().filter_map(|(i, s)| {
            let d = (p - s.at).abs();
            (d.x <= s.half.x + 0.3 && d.z <= s.half.z + 0.3).then_some(())?;
            Some((over(s.at.y)?, Where::Deck(i)))
        });
        let links = self.links.iter().enumerate().filter(|(_, l)| !l.well).filter_map(|(i, l)| {
            let [a, b] = l.edges;
            let (dir, run) = (l.dir, flat::dist(a, b));
            let s = (p - a).dot(dir);
            (s >= 0. && s <= run && (p - a).dot(right(dir)).abs() <= HALF + 0.3).then_some(())?;
            Some((over(a.lerp(b, s / run).y)?, Where::Link(i)))
        });
        decks.chain(links).min_by(|a, b| a.0.total_cmp(&b.0)).map(|w| w.1)
    }

    /// Which way link `k` leaves its end `e`.
    fn out(&self, k: usize, e: usize) -> Vec3 {
        let l = &self.links[k];
        match (l.well, e) {
            (true, _) => -self.spots[l.ends[e]].exits[0],
            (_, 0) => l.dir,
            _ => -l.dir,
        }
    }

    /// Round the edge of deck `i` with the rail to the right (`side` 1) or
    /// the left, from the opening towards `into` to the first one that `stop`
    /// names. Openings on the way are leapt over. Returns where it ends too.
    fn round(&self, i: usize, into: Vec3, side: f32, stop: impl Fn(Vec3) -> bool) -> (Vec<Vec3>, Vec3) {
        let s = &self.spots[i];
        let inset = if s.room { 0.34 } else { IN_M };
        let edge = |o: Vec3| s.at + o * (s.half - Vec3::splat(inset)) + Y * RAIL_M;
        let next = |o: Vec3| Y.cross(o) * side;
        let gap = HALF - IN_M;
        let mut o = into;
        let mut path = vec![edge(o) + next(o) * gap];
        // Once round and no farther, whatever `stop` says.
        for _ in 0..4 {
            let h = next(o);
            path.push(edge(o) + h * (s.half.dot(h.abs()) - BEVEL_M));
            path.push(edge(h) - next(h) * (s.half.dot(o.abs()) - BEVEL_M));
            o = h;
            if s.exits.contains(&o) {
                path.push(edge(o) - next(o) * gap);
                if stop(o) {
                    break;
                }
                path.push(edge(o) + Y * LEAP_M);
                path.push(edge(o) + next(o) * gap);
            }
        }
        (path, o)
    }

    /// Every rail of the house in closed lines: whoever keeps a hand on the
    /// rail to the right comes back to where they began.
    pub fn loops(&self) -> Vec<Track> {
        let walks: Vec<usize> = (0..self.links.len()).filter(|&k| !self.links[k].well).collect();
        let mut fresh: Vec<(usize, usize)> = walks.iter().flat_map(|&k| [(k, 0), (k, 1)]).collect();
        let mut all = vec![];
        while let Some(&first) = fresh.first() {
            let mut line: Vec<Vec3> = vec![];
            let (mut k, mut from) = first;
            loop {
                fresh.retain(|&f| f != (k, from));
                let l = &self.links[k];
                let ahead = self.out(k, from);
                let hand = right(ahead) * (HALF - IN_M) + Y * RAIL_M;
                line.extend([l.edges[from] + hand, l.edges[1 - from] + hand]);
                let deck = l.ends[1 - from];
                let leads = |o: Vec3| {
                    walks.iter().find_map(|&k| (0..2).find(|&e| self.links[k].ends[e] == deck && self.out(k, e) == o).map(|e| (k, e)))
                };
                let (round, o) = self.round(deck, -ahead, 1., |o| leads(o).is_some());
                line.extend(round);
                (k, from) = leads(o).expect("the rail stops at a way");
                if (k, from) == first {
                    break;
                }
            }
            line.push(line[0]);
            let long = line.windows(2).map(|p| p[0].distance(p[1])).sum();
            let mut track = Track::default();
            track.leg(0., long, &line);
            all.push(track);
        }
        all
    }

    /// The shortest way from `feet` to `goal` over decks, flights and wells.
    pub fn route(&self, feet: Vec3, goal: Vec3) -> Option<Route> {
        let (here, there) = (self.locate(feet)?, self.locate(goal)?);
        // How far each deck is from the goal, and the link one leaves it by.
        let mut far = vec![(f32::INFINITY, None); self.spots.len()];
        match there {
            Where::Deck(i) => far[i] = (0., None),
            Where::Link(k) => self.links[k].ends.iter().zip(self.links[k].edges).for_each(|(&i, p)| far[i] = (p.distance(goal), Some(k))),
        }
        for _ in 0..self.spots.len() {
            for (k, l) in self.links.iter().enumerate() {
                for e in 0..2 {
                    let step = l.long() + l.ends.iter().map(|&i| self.spots[i].half.max_element()).sum::<f32>();
                    if far[l.ends[1 - e]].0 + step < far[l.ends[e]].0 {
                        far[l.ends[e]] = (far[l.ends[1 - e]].0 + step, Some(k));
                    }
                }
            }
        }
        let mut lay = Lay::new(self, feet);
        let mut deck = match here {
            Where::Deck(i) => i,
            // On the very flight the goal is on.
            _ if here == there => return Some(lay.done(goal)),
            Where::Link(k) => {
                let l = &self.links[k];
                let cost = |e: usize| far[l.ends[e]].0 + feet.distance(l.edges[e]);
                let e = usize::from(cost(1) < cost(0));
                lay.flight(k, 1 - e, true);
                l.ends[e]
            }
        };
        while there != Where::Deck(deck) {
            let k = far[deck].1?;
            let l = &self.links[k];
            let e = usize::from(l.ends[1] == deck);
            if there == Where::Link(k) {
                lay.leave(deck, k, e);
                break;
            }
            lay.leave(deck, k, e);
            if l.well {
                lay.well(k, e);
            } else {
                lay.flight(k, e, false);
            }
            deck = l.ends[1 - e];
        }
        Some(lay.done(goal))
    }
}

/// A route while it is laid, leg by leg.
struct Lay<'a> {
    net: &'a Net,
    route: Route,
    gone: f32,
    middle: Vec3,
    hands: [Vec3; 2],
    /// The opening by which one came onto the deck, if one did.
    into: Option<Vec3>,
}

const SIDES: [f32; 2] = [-1., 1.];

impl<'a> Lay<'a> {
    fn new(net: &'a Net, feet: Vec3) -> Self {
        let up = Y * 1.25;
        Self {
            net,
            route: Route { middle: Track::default(), sides: Default::default(), stops: vec![] },
            gone: 0.,
            middle: feet,
            hands: [feet + up, feet + up],
            into: None,
        }
    }

    fn leg(&mut self, middle: &[Vec3], sides: [Vec<Vec3>; 2]) {
        let long: f32 = middle.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>().max(0.05);
        self.route.middle.leg(self.gone, self.gone + long, middle);
        for (k, side) in sides.into_iter().enumerate() {
            self.route.sides[k].leg(self.gone, self.gone + long, &side);
            self.hands[k] = side[side.len() - 1];
        }
        self.gone += long;
        self.middle = middle[middle.len() - 1];
    }

    /// Across deck `i` to where link `k` leaves it by its end `e`.
    fn leave(&mut self, i: usize, k: usize, e: usize) {
        let s = &self.net.spots[i];
        let well = self.net.links[k].well;
        let out = self.net.out(k, e);
        let edge = if well { s.at } else { s.at + out * s.half };
        let gate = |side: f32| edge + right(out) * side * (HALF - IN_M) + Y * RAIL_M;
        let sides = std::array::from_fn(|n| {
            let (side, from) = (SIDES[n], self.hands[n]);
            let Some(into) = self.into else {
                return if well { vec![from, spiral(s.at, -out, side, 0.)] } else { vec![from, gate(side)] };
            };
            if well {
                return vec![from, spiral(s.at, into, side, 0.)];
            }
            if s.room {
                // Along the lane that is kept clear for walkers.
                let (a, b) = (right(-into) * side * LANE_M, right(out) * side * LANE_M);
                let bend = if a.dot(b) > 0. { a } else { a + b };
                let lane = s.at + bend + Y * RAIL_M;
                return vec![from, lane + into * 5., lane + out * 5., gate(side)];
            }
            let mut path = self.net.round(i, into, side, |o| o == out).0;
            path.insert(0, from);
            path
        });
        let middle = if self.into.is_some() { vec![self.middle, s.at, edge] } else { vec![self.middle, edge] };
        self.leg(&middle, sides);
        self.route.stops.push(self.gone);
    }

    /// Along link `k` from its end `e`, or from where one stands on it.
    fn flight(&mut self, k: usize, e: usize, on_it: bool) {
        let l = &self.net.links[k];
        let ahead = self.net.out(k, e);
        let hand = |p: Vec3, side: f32| p + right(ahead) * side * (HALF - IN_M) + Y * RAIL_M;
        let end = l.edges[1 - e];
        let mut start = self.middle;
        if on_it {
            // On its floor, also for who is just jumping.
            let [a, b] = l.edges;
            start.y = a.lerp(b, (start - a).dot(l.dir) / (b - a).dot(l.dir)).y;
        }
        // Whoever stands on it has the rails at both hands.
        let sides = std::array::from_fn(|n| vec![if on_it { hand(start, SIDES[n]) } else { self.hands[n] }, hand(end, SIDES[n])]);
        self.leg(&[start, end], sides);
        self.into = Some(-ahead);
    }

    /// Up or down well `k` from its end `e`, round its column.
    fn well(&mut self, k: usize, e: usize) {
        let l = &self.net.links[k];
        let (a, b) = (l.edges[e], l.edges[1 - e]);
        let into = -self.net.out(k, e);
        let door = -self.net.out(k, 1 - e);
        let turn = into.angle_between(door);
        let n = 48;
        let sides = std::array::from_fn(|s| {
            (0..=n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    spiral(a.lerp(b, t), into, SIDES[s], (TAU * 2. + turn) * t)
                })
                .collect()
        });
        self.leg(&[a, b], sides);
        // One comes out in the middle of the far deck and leaves by its door.
        self.into = None;
        self.route.stops.push(self.gone);
    }

    fn done(mut self, goal: Vec3) -> Route {
        let sides = std::array::from_fn(|n| vec![self.hands[n], goal + Y * RAIL_M]);
        self.leg(&[self.middle, goal], sides);
        self.route
    }
}

/// On the rim of a well at `c`, `turn` round from the side that looks towards `door`.
fn spiral(c: Vec3, door: Vec3, side: f32, turn: f32) -> Vec3 {
    let r = Quat::from_rotation_y(turn - side * 0.7) * door;
    c + r * (R - 0.45) + Y * RAIL_M
}
