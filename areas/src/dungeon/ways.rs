//! The walks of a dungeon as a net of points on its floors, so that somebody
//! can be led to a place in it bend by bend. A straight line through the rock
//! says nothing about which passage to take.
//!
//! The net is read off the pieces once, on loading ([`Ways::of`]). A [`Lead`]
//! then knows the way to one place from everywhere at once, and asking it for
//! the next bend is cheap enough for every frame.
use super::{Lobe, PieceKind, Warren};
use solvane_base::flat::{self, Frame};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Points along a passage lie no farther apart (m).
const STEP_M: f32 = 6.0;
/// A floor this much steeper is climbed by a ladder or fallen down.
const STEEP: f32 = 0.9;
/// What a climb or a shut door costs beside its length (m): the open way
/// round is taken where there is one.
const HARD_M: f32 = 600.0;
/// How far off the net somebody may stand and still be led (m).
const NEAR_M: f32 = 30.0;
/// The next bend is looked for this far along the way (m).
const AHEAD_M: f32 = 28.0;
/// The height of the eye that looks along the way (m).
const EYE_M: f32 = 1.3;

/// A way in from the open land.
#[derive(Clone, Debug, PartialEq)]
pub struct WayIn {
    pub name: String,
    pub at: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct Ways {
    points: Vec<[f32; 3]>,
    /// From each point: where to and how far.
    links: Vec<Vec<(usize, f32)>>,
    /// The points that stand in each piece, whichever piece they belong to.
    within: Vec<Vec<usize>>,
    /// The ways in, each with its point.
    ways_in: Vec<(WayIn, usize)>,
}

/// The way to one place, from everywhere.
#[derive(Clone, Debug)]
pub struct Lead {
    /// None for the way out, which ends at whichever way in suits best.
    to: Option<[f32; 3]>,
    left: Vec<Left>,
}

/// What is left of a way from one of its points.
#[derive(Clone, Copy, Debug)]
struct Left {
    /// With what climbs and shut doors cost beside their length.
    cost: f32,
    m: f32,
    /// The point after it (none at the last).
    next: Option<usize>,
}

/// Where to go now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Next {
    /// The farthest spot of the way that can be seen from here.
    pub at: [f32; 3],
    /// The whole way that is left (m).
    pub left_m: f32,
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    flat::dist(a, b).hypot(a[1] - b[1])
}

fn up([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x, y + EYE_M, z]
}

/// What it costs to go from `a` to `b`: up a drop only by climbing.
fn cost(a: [f32; 3], b: [f32; 3]) -> f32 {
    let rise = b[1] - a[1];
    let hard = rise > 2. && rise > STEEP * flat::dist(a, b);
    dist(a, b) + if hard { HARD_M } else { 0. }
}

/// `points` with more between them where they lie far apart.
fn fine(points: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let mut out: Vec<_> = points.first().copied().into_iter().collect();
    for w in points.windows(2) {
        let n = (dist(w[0], w[1]) / STEP_M).ceil().max(1.) as usize;
        out.extend((1..=n).map(|k| super::lerp3(w[0], w[1], k as f32 / n as f32)));
    }
    out
}

/// The floor points of a piece, in the order they are walked where it is a passage.
fn floor_points(kind: &PieceKind) -> (Vec<[f32; 3]>, bool) {
    match kind {
        PieceKind::Tunnel { points, .. } | PieceKind::Cut { points, .. } => (fine(points), true),
        PieceKind::Chamber { at, yaw_deg, lobes, .. } => {
            let frame = Frame::new(*at, *yaw_deg);
            let lobe = |l: &Lobe| {
                let [x, z] = frame.to_world(l.at);
                [x, at[1], z]
            };
            (std::iter::once(*at).chain(lobes.iter().map(lobe)).collect(), false)
        }
        PieceKind::Shaft { at, radius_m, ramp_m, ramp_from_y, ramp_to_y, turns, start_deg, .. } => {
            let n = (turns.abs() * 24.).ceil().max(1.) as usize;
            let r = radius_m - ramp_m * 0.5;
            let ramp = (0..=n).map(|k| {
                let t = k as f32 / n as f32;
                let [s, c] = flat::toward(start_deg + 360. * turns * t);
                [at[0] + s * r, ramp_from_y + (ramp_to_y - ramp_from_y) * t, at[2] + c * r]
            });
            (ramp.collect(), true)
        }
    }
}

impl Warren {
    /// Points on every floor there is, a few metres apart along the passages, in the
    /// order of the file's pieces (their index beside each), then the crossings and
    /// bridges (no index).
    pub fn walked_points(&self) -> impl Iterator<Item = (Option<usize>, [f32; 3])> + '_ {
        let file = self.file();
        let pieces = file.pieces.iter().enumerate().flat_map(|(i, p)| floor_points(&p.kind).0.into_iter().map(move |at| (Some(i), at)));
        let crossings = file.crossings.iter().flat_map(|c| fine(&[c.from, c.to]));
        let bridges = file.bridges.iter().flat_map(|b| [b.from, b.deck(0.5), b.to]);
        pieces.chain(crossings.chain(bridges).map(|at| (None, at)))
    }
}

impl Ways {
    pub fn of(w: &Warren) -> Ways {
        let file = w.file();
        let mut net = Ways {
            points: vec![],
            links: vec![],
            within: vec![vec![]; file.pieces.len()],
            ways_in: vec![],
        };
        for p in &file.pieces {
            let (points, walked) = floor_points(&p.kind);
            net.string(&points, walked);
        }
        for b in &file.bridges {
            net.string(&[b.from, b.deck(0.5), b.to], true);
        }
        for c in &file.crossings {
            net.string(&fine(&[c.from, c.to]), true);
        }
        for g in &file.gates {
            net.string(&[g.outside.at, g.inside.at], true);
            // A doorway has no length, however far apart its ends stand.
            let n = net.points.len();
            net.links[n - 2] = vec![(n - 1, 1.)];
            net.links[n - 1] = vec![(n - 2, 1.)];
        }
        for i in 0..net.points.len() {
            w.occupied_pieces(net.points[i], |piece| net.within[piece].push(i));
        }
        for piece in 0..net.within.len() {
            let here = net.within[piece].clone();
            for (k, &a) in here.iter().enumerate() {
                for &b in &here[k + 1..] {
                    net.meet(w, a, b);
                }
            }
        }
        net.open_ways_in(w);
        net.join_loose_ends();
        net
    }

    fn string(&mut self, points: &[[f32; 3]], walked: bool) {
        let first = self.points.len();
        self.points.extend(points);
        self.links.resize(self.points.len(), vec![]);
        if walked {
            for i in first + 1..self.points.len() {
                self.link(i - 1, i);
            }
        }
    }

    fn link(&mut self, a: usize, b: usize) {
        let [p, q] = [self.points[a], self.points[b]];
        self.links[a].push((b, cost(p, q)));
        self.links[b].push((a, cost(q, p)));
    }

    /// Two points of one piece: one walks between them if one sees the other.
    fn meet(&mut self, w: &Warren, a: usize, b: usize) {
        let [p, q] = [self.points[a], self.points[b]];
        if self.links[a].iter().all(|l| l.0 != b) && w.clear_line(up(p), up(q)) {
            self.link(a, b);
        }
    }

    fn open_ways_in(&mut self, w: &Warren) {
        // A realm lies beyond a door of its own, on no land one could walk over.
        if w.realm().is_some() {
            return;
        }
        for e in w.town_entries() {
            let top = self.points.len();
            self.string(&[e.at, e.landing()], false);
            // A ladder, both ways. A barred lid lifts from below only, so it is
            // neither a way in nor one to send anybody out by.
            self.links[top + 1].push((top, e.drop_m));
            if !e.barred {
                self.links[top].push((top + 1, e.drop_m));
                self.ways_in.push((WayIn { name: e.name.clone(), at: e.at }, top));
            }
            w.occupied_pieces(e.landing(), |piece| {
                for b in self.within[piece].clone() {
                    self.meet(w, top + 1, b);
                }
            });
        }
        let mut doors: Vec<_> = (w.mouths()).map(|m| WayIn { name: m.name.to_owned(), at: m.at }).collect();
        if doors.is_empty() && self.ways_in.is_empty() {
            doors.push(WayIn { name: w.file().name.clone(), at: w.file().site.yard.at });
        }
        for door in doors {
            let i = self.points.len();
            self.string(&[door.at], false);
            if let Some(b) = self.nearest(door.at, 60., |k| k < i) {
                self.link(i, b);
            }
            self.ways_in.push((door, i));
        }
    }

    fn nearest(&self, at: [f32; 3], reach: f32, ok: impl Fn(usize) -> bool) -> Option<usize> {
        // A floor above or below is farther off than it looks.
        let far = |i: usize| flat::dist(self.points[i], at) + 3. * (self.points[i][1] - at[1]).abs();
        (0..self.points.len())
            .filter(|&i| ok(i))
            .map(|i| (far(i), i))
            .filter(|(d, _)| *d < reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    /// Parts of the net that meet no other are tied to the nearest point of the
    /// largest: a passage that ends at a ledge, a court under the open sky.
    fn join_loose_ends(&mut self) {
        loop {
            let part = self.parts();
            let size = |p: usize| part.iter().filter(|q| **q == p).count();
            let Some(main) = part.iter().copied().max_by_key(|p| (size(*p), Reverse(*p))) else { return };
            let gap = (0..self.points.len())
                .filter(|&i| part[i] != main)
                .filter_map(|i| {
                    let j = self.nearest(self.points[i], NEAR_M, |k| part[k] == main)?;
                    Some((dist(self.points[i], self.points[j]), i, j))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, i, j)) = gap else { return };
            self.link(i, j);
        }
    }

    /// Which part of the net each point belongs to.
    fn parts(&self) -> Vec<usize> {
        let mut part = vec![usize::MAX; self.points.len()];
        for first in 0..part.len() {
            if part[first] != usize::MAX {
                continue;
            }
            let mut todo = vec![first];
            while let Some(i) = todo.pop() {
                if std::mem::replace(&mut part[i], first) != first {
                    todo.extend(self.links[i].iter().map(|l| l.0).filter(|&j| part[j] == usize::MAX));
                }
            }
        }
        part
    }

    /// The points one walks to from `at`, with how far they are.
    fn round(&self, w: &Warren, at: [f32; 3]) -> Vec<(usize, f32)> {
        let mut out: Vec<(usize, f32)> = vec![];
        w.occupied_pieces(at, |piece| {
            for &i in &self.within[piece] {
                let p = self.points[i];
                if out.iter().all(|(j, _)| *j != i) && w.clear_line(up(at), up(p)) {
                    out.push((i, dist(at, p)));
                }
            }
        });
        if out.is_empty() {
            out.extend(self.nearest(at, NEAR_M, |_| true).map(|i| (i, dist(at, self.points[i]))));
        }
        out
    }

    /// The way to `to`. `shut` says whether a door that is closed now stands
    /// between two spots at eye height. None if `to` is off the net.
    pub fn lead(&self, w: &Warren, to: [f32; 3], shut: impl Fn([f32; 3], [f32; 3]) -> bool) -> Option<Lead> {
        let ends = self.round(w, to).into_iter().map(|(i, m)| (i, m, m)).collect();
        self.back_from(ends, Some(to), shut)
    }

    /// The way out onto the land, by the door that is best for going on to `toward`.
    pub fn out(&self, toward: [f32; 3], shut: impl Fn([f32; 3], [f32; 3]) -> bool) -> Option<Lead> {
        let ends = self.ways_in.iter().map(|(door, i)| (*i, flat::dist(door.at, toward), 0.)).collect();
        self.back_from(ends, None, shut)
    }

    /// The ways from everywhere to the nearest of `ends`: each with its point,
    /// what it costs to end there and how far it still is (m).
    fn back_from(
        &self,
        ends: Vec<(usize, f32, f32)>,
        to: Option<[f32; 3]>,
        shut: impl Fn([f32; 3], [f32; 3]) -> bool,
    ) -> Option<Lead> {
        if ends.is_empty() {
            return None;
        }
        // Backwards from the end: what leads to each point.
        let mut into: Vec<Vec<(usize, f32)>> = vec![vec![]; self.points.len()];
        for (a, links) in self.links.iter().enumerate() {
            for &(b, m) in links {
                let door = shut(up(self.points[a]), up(self.points[b]));
                into[b].push((a, m + if door { HARD_M } else { 0. }));
            }
        }
        let mut left = vec![Left { cost: f32::INFINITY, m: 0., next: None }; self.points.len()];
        let mut open = BinaryHeap::new();
        let key = |m: f32| (m * 100.) as u64;
        for (i, cost, m) in ends {
            left[i] = Left { cost, m, next: None };
            open.push(Reverse((key(cost), i)));
        }
        while let Some(Reverse((k, b))) = open.pop() {
            if k > key(left[b].cost) {
                continue;
            }
            for &(a, step) in &into[b] {
                let cost = step + left[b].cost;
                if cost < left[a].cost {
                    left[a] = Left { cost, m: step.min(dist(self.points[a], self.points[b])) + left[b].m, next: Some(b) };
                    open.push(Reverse((key(cost), a)));
                }
            }
        }
        Some(Lead { to, left })
    }

    /// The way in that makes the whole walk from `from`, out on the land, the shortest.
    pub fn best_way_in(&self, lead: &Lead, from: [f32; 3]) -> Option<(&WayIn, f32)> {
        (self.ways_in.iter())
            .map(|(door, i)| (door, flat::dist(door.at, from), &lead.left[*i]))
            .filter(|(.., left)| left.cost.is_finite())
            .min_by(|a, b| (a.1 + a.2.cost).total_cmp(&(b.1 + b.2.cost)))
            .map(|(door, over_land, left)| (door, over_land + left.m))
    }

    /// Whether somebody at `feet` is in the dungeon, not on the land over it.
    pub fn holds(w: &Warren, feet: [f32; 3]) -> bool {
        let mut inside = false;
        if w.covers(feet[0], feet[2]) {
            w.occupied_pieces(feet, |_| inside = true);
        }
        inside
    }

    /// Where to go now from `feet` inside the dungeon.
    pub fn next(&self, w: &Warren, lead: &Lead, feet: [f32; 3]) -> Option<Next> {
        let seen = |at| w.clear_line(up(feet), up(at));
        if let Some(to) = lead.to.filter(|to| dist(feet, *to) < AHEAD_M && seen(*to)) {
            return Some(Next { at: to, left_m: dist(feet, to) });
        }
        let (mut i, step) = (self.round(w, feet).into_iter())
            .filter(|(i, _)| lead.left[*i].cost.is_finite())
            .min_by(|a, b| (a.1 + lead.left[a.0].cost).total_cmp(&(b.1 + lead.left[b.0].cost)))?;
        let left_m = step + lead.left[i].m;
        let mut at = self.points[i];
        while let Some(j) = lead.left[i].next {
            let p = self.points[j];
            if dist(feet, p) > AHEAD_M || !seen(p) {
                break;
            }
            (at, i) = (p, j);
        }
        // Standing on the last point that can be seen: on round the corner.
        if flat::dist(at, feet) < 2. {
            at = lead.left[i].next.map(|j| self.points[j]).or(lead.to).unwrap_or(at);
        }
        Some(Next { at, left_m })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warren(id: &str) -> Warren {
        Warren::load(&solvane_base::repo::data().join("dungeons"), id).unwrap()
    }

    /// Follows the lead in short steps until `there` and says how far it went.
    fn follow(w: &Warren, ways: &Ways, lead: &Lead, from: [f32; 3], there: [f32; 3]) -> f32 {
        let (mut at, mut gone) = (from, 0.);
        while dist(at, there) > 3. {
            let next = ways.next(w, lead, at).expect("a way on");
            let d = dist(at, next.at);
            let step = d.min(1.5);
            at = super::super::lerp3(at, next.at, step / d.max(0.01));
            gone += step;
            assert!(gone < 1500., "walks in circles near {at:?} toward {:?}", next.at);
        }
        gone
    }

    #[test]
    #[ignore = "slow: builds the net of the whole Underways, 1.5 s here"]
    fn a_net_leads_from_every_way_in_to_gillmother_bend_by_bend_and_out_again() {
        let w = warren("underways");
        let ways = Ways::of(&w);
        let open = |_, _| false;
        let her = [-1750., -56., 3542.];
        let lead = ways.lead(&w, her, open).unwrap();
        for e in w.town_entries() {
            let gone = follow(&w, &ways, &lead, e.landing(), her);
            let said = ways.next(&w, &lead, e.landing()).unwrap().left_m;
            assert!((150. ..600.).contains(&gone) && (gone - said).abs() < 0.2 * said, "{}: {gone} m, not {said}", e.name);
        }
        // From the land: the entrance that makes the whole walk shortest, never the barred one.
        let near = |x, z| ways.best_way_in(&lead, [x, 8., z]).unwrap().0.name.as_str();
        assert_eq!(near(-1500., 3472.), "Market grate");
        assert_eq!(near(-1640., 3469.), "Broken aqueduct · 6");
        // And out again, by the door toward the town.
        let grate = w.town_entries().iter().find(|e| e.name == "Market grate").unwrap();
        let out = ways.out([-1500., 8., 3472.], open).unwrap();
        follow(&w, &ways, &out, her, grate.at);
    }

    #[test]
    fn a_shut_door_is_walked_round_where_there_is_another_way() {
        // A small cave of the tests' own: the game's places grow.
        let w = Warren::load(&solvane_base::repo::root().join("areas/tests/fixtures"), "small_cave").unwrap();
        let ways = Ways::of(&w);
        let far = |i: &usize| dist(ways.points[*i], ways.ways_in[0].0.at);
        let end = (0..ways.points.len()).max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
        let to = ways.points[end];
        let free = ways.lead(&w, to, |_, _| false).unwrap();
        let (_, m) = ways.best_way_in(&free, ways.ways_in[0].0.at).unwrap();
        assert!(m.is_finite() && m > 20.);
        // Every door shut: the only way still leads there, as long as before or longer.
        let shut = ways.lead(&w, to, |_, _| true).unwrap();
        assert!(ways.best_way_in(&shut, ways.ways_in[0].0.at).unwrap().1 >= m - 0.1);
    }

    /// Every creature that lives in a dungeon can be led to from outside.
    #[test]
    #[ignore = "slow: builds the net of every dungeon"]
    fn every_dungeon_camp_can_be_reached_from_a_way_in() {
        let data = solvane_base::repo::data();
        let file = solvane_base::files::read_folder::<serde_json::Value>(&data.join("encounters")).unwrap();
        let num = |v: &serde_json::Value| v.as_f64().unwrap() as f32;
        let mut lost = vec![];
        for w in Warren::load_all(&data.join("dungeons")).unwrap() {
            let began = std::time::Instant::now();
            let ways = Ways::of(&w);
            println!("{}: {} points, {} ways in, {:?}", w.id(), ways.points.len(), ways.ways_in.len(), began.elapsed());
            for camp in file[w.id()]["camps"].as_array().unwrap() {
                let (Some(y), [x, z]) = (camp["y"].as_f64(), [num(&camp["at"][0]), num(&camp["at"][1])]) else { continue };
                let at = [x, y as f32, z];
                if !Ways::holds(&w, at) {
                    println!("  under the open sky: {}", camp["id"]);
                    continue;
                }
                let lead = ways.lead(&w, at, |_, _| false);
                let reached = lead.is_some_and(|l| {
                    w.realm().is_some() || ways.best_way_in(&l, w.file().site.yard.at).is_some_and(|(_, m)| m < 3000.)
                });
                if !reached {
                    lost.push(format!("{} {}", w.id(), camp["id"]));
                }
            }
        }
        assert!(lost.is_empty(), "{lost:#?}");
    }
}
