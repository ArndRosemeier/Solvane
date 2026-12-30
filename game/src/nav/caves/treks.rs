//! Walkers on their way through a carved place: the host's side of [`super`].

use super::{Cave, CaveStore, Cell, NEAR_CELLS};
use crate::nav::REPLAN_M;
use engine::solids::Solid;
use solvane_base::flat;
use solvane_rules::fight::UnitId;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

/// So much of a way is worked out cell by cell at once (m), and more of it when so little is left.
const AHEAD_M: f32 = 24.0;
const LITTLE_M: f32 = 8.0;
/// A walker this near a corner has turned it (m).
const TURNED_M: f32 = 0.25;
/// A corner no farther off than this is on the next cell (m).
const BESIDE_M: f32 = 0.75;
/// From the edge to where it lands, at most, and a little.
const LEAP_M: f32 = (super::LEAP_CELLS as f32 + 1.0) * super::CELL_M;
/// Farther than this one does not look whether the way is straight (m).
const STRAIGHT_M: f32 = 40.0;

/// Whether one can walk from one place to another underground, and how far that is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WayBetween {
    /// No map holds the two: the open land, a town, a place nobody has come near yet.
    Unknown,
    /// None while the doors are as they are.
    Shut,
    Metres(f32),
}

struct Corner {
    at: [f32; 3],
    cell: Cell,
    /// It leaps down to it.
    leap: bool,
}

/// One walker's way. Mutate only via [`Caves::steer`].
struct Trek {
    dungeon: usize,
    goal: [f32; 3],
    /// What is left of it from tile to tile; the first is where the corners end.
    rest: Vec<(Cell, bool)>,
    corners: VecDeque<Corner>,
    /// How long it was when it was found; `None`: there is none.
    m: Option<f32>,
}

/// The carved places a host has maps of, with their doors, and who walks where.
#[derive(Default)]
pub(crate) struct Caves {
    store: Option<Arc<CaveStore>>,
    open: BTreeMap<usize, Cave>,
    shut: Vec<Solid>,
    treks: BTreeMap<UnitId, Trek>,
}

impl Caves {
    pub(crate) fn share(&mut self, store: Arc<CaveStore>) {
        *self = Self { store: Some(store), shut: std::mem::take(&mut self.shut), ..Self::default() };
    }

    /// The doors that are shut now.
    pub(crate) fn set_shut(&mut self, leaves: Vec<Solid>) {
        for (k, cave) in &mut self.open {
            if cave.set_shut(&leaves) {
                self.treks.retain(|_, t| t.dungeon != *k);
            }
        }
        self.shut = leaves;
    }

    pub(crate) fn clear(&mut self, unit: UnitId) {
        self.treks.remove(&unit);
    }

    pub(crate) fn active(&self, unit: UnitId) -> bool {
        self.treks.contains_key(&unit)
    }

    /// It has looked for a way to (about) there, and there is none.
    pub(crate) fn stranded(&self, unit: UnitId, target: [f32; 3]) -> bool {
        self.treks.get(&unit).is_some_and(|t| t.m.is_none() && flat::dist(t.goal, target) <= REPLAN_M)
    }

    /// It stands still because there is no way.
    pub(crate) fn shut_in(&self, unit: UnitId) -> bool {
        self.treks.get(&unit).is_some_and(|t| t.m.is_none())
    }

    /// The place whose floors `feet` stand on, and the cell.
    fn at(&mut self, feet: [f32; 3]) -> Option<(usize, Cell)> {
        for (k, map) in self.store.as_ref()?.all() {
            if map.near(feet, NEAR_CELLS).is_none() {
                continue;
            }
            let cave = self.open.entry(k).or_insert_with(|| {
                let mut cave = Cave::new(map.clone());
                cave.set_shut(&self.shut);
                cave
            });
            if let Some(cell) = cave.near(feet) {
                return Some((k, cell));
            }
        }
        None
    }

    /// Whether one walks from `a` to `b`, and how far.
    pub(crate) fn between(&mut self, a: [f32; 3], b: [f32; 3]) -> WayBetween {
        let Some((k, from)) = self.at(a) else { return WayBetween::Unknown };
        let cave = &self.open[&k];
        let Some(to) = cave.goal(b) else { return WayBetween::Unknown };
        cave.way(from, to).map_or(WayBetween::Shut, |w| WayBetween::Metres(w.m))
    }

    /// Whether rock, a door or a prop lies between `feet` on a carved floor and `goal`.
    pub(crate) fn bends(&mut self, feet: [f32; 3], goal: [f32; 3]) -> bool {
        let Some((k, from)) = self.at(feet) else { return false };
        let cave = &self.open[&k];
        cave.goal(goal).is_some_and(|to| flat::dist(feet, goal) >= STRAIGHT_M || !cave.clear(from, feet, goal, to))
    }

    /// Where `unit` with its feet on a carved floor goes next to get to `goal`; `want` is the step
    /// it would take straight there. `None`: it is not for these maps to say.
    pub(crate) fn steer(&mut self, unit: UnitId, feet: [f32; 3], want: [f32; 3], goal: [f32; 3]) -> Option<[f32; 3]> {
        let Some((k, from)) = self.at(feet) else {
            self.treks.remove(&unit);
            return None;
        };
        if flat::dist(feet, want) < 0.01 && !self.active(unit) {
            return Some(want);
        }
        let cave = &self.open[&k];
        // Whoever left the place is followed out by the mouth that suits best.
        let Some((goal, to)) = cave.goal(goal).map(|to| (goal, to)).or_else(|| cave.way_out(from, goal)) else {
            self.treks.remove(&unit);
            return None;
        };
        if flat::dist(feet, goal) < STRAIGHT_M && cave.clear(from, feet, goal, to) {
            self.treks.remove(&unit);
            return Some(want);
        }
        let old = self.treks.get(&unit).filter(|t| t.dungeon == k);
        // The farther it has to go, the less a few steps of its goal matter.
        let moved = |t: &Trek| flat::dist(t.goal, goal).max((t.goal[1] - goal[1]).abs()) > REPLAN_M.max(t.m.unwrap_or(0.0) * 0.1);
        // Pushed round a corner it looks again.
        let sees = |c: &Corner| cave.clear(from, feet, c.at, c.cell);
        let near = |c: &Corner| flat::dist(feet, c.at) <= if c.leap { LEAP_M } else { BESIDE_M };
        let strayed = |t: &Trek| t.corners.front().is_some_and(|c| !near(c) && !sees(c));
        if old.is_none_or(|t| moved(t) || strayed(t)) {
            self.treks.insert(unit, Trek::to(cave, k, (from, feet), goal, to));
        }
        let trek = self.treks.get_mut(&unit).expect("it has one now");
        trek.look_ahead(cave, feet);
        // On to the next corner as soon as it is seen, without stopping at this one.
        while trek.corners.len() > 1 && (flat::dist(feet, trek.corners[0].at) < TURNED_M || sees(&trek.corners[1])) {
            trek.corners.pop_front();
        }
        Some(trek.corners.front().map_or(feet, |c| [c.at[0], want[1], c.at[2]]))
    }
}

impl Trek {
    fn to(cave: &Cave, dungeon: usize, (from, feet): (Cell, [f32; 3]), goal: [f32; 3], to: Cell) -> Self {
        let way = cave.way(from, to);
        let mut trek = Self { dungeon, goal, m: way.as_ref().map(|w| w.m), rest: way.map_or(vec![], |w| w.steps), corners: VecDeque::new() };
        trek.look_ahead(cave, feet);
        trek
    }

    /// Works out more of the way when little of it is left from `feet`.
    fn look_ahead(&mut self, cave: &Cave, feet: [f32; 3]) {
        if self.rest.len() < 2 {
            return;
        }
        let (mut at, mut left) = (feet, 0.0);
        for c in &self.corners {
            left += flat::dist(at, c.at);
            at = c.at;
        }
        if left < LITTLE_M {
            let (corners, taken) = cave.corners(&self.rest, at, AHEAD_M);
            self.corners.extend(corners.into_iter().map(|(cell, leap)| Corner { at: cave.map.place(cell), cell, leap }));
            self.rest.drain(..taken);
        }
    }
}

impl Cave {
    /// The mouth to leave by for a place outside, and its cell.
    fn way_out(&self, from: Cell, outside: [f32; 3]) -> Option<([f32; 3], Cell)> {
        let outs = self.map.mouths.iter().filter_map(|(cell, at)| {
            let m = self.way(from, *cell)?.m + flat::dist(*at, outside);
            Some((m, (self.map.place(*cell), *cell)))
        });
        outs.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, out)| out)
    }
}
