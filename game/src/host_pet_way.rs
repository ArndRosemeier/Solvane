//! Where a summoned pet's feet go. It has no body in Engine that a rail or a wall could hold: it
//! goes straight at its foe or to its owner's side, as ever, but it never steps off the floor it
//! is on into a drop that leads nowhere (off a bridge into the sea). There it takes the way the
//! walkers' maps know, down a stair and along a gallery, and where they know none it comes
//! across after a while, as mobs do ([`super::snag`]). In a carved place it goes round the rock
//! as well, room by room (`nav/caves.rs`). A shut door stops it too: it comes back
//! from a foe behind one ([`super::shut`]).

use super::pet_ladder::walks;
use super::{Avatar, Host, PlayerId, TAB_RANGE_M, TICK_HZ};
use solvane_base::flat::{self, Frame};
use solvane_rules::fight::Pos;
use solvane_rules::UnitId;
use std::collections::BTreeMap;
use thirteenth_hour::ArchSite;

/// A step down deeper than this leaves the floor (m).
const LEDGE_M: f32 = 1.5;
/// Two heights this near are one floor (m).
const LEVEL_M: f32 = 0.5;
/// The place beside its owner may lie so much higher or lower than theirs (m).
const BESIDE_M: f32 = 2.0;
/// Farther than this from where it began to try, it is getting on (m).
const GOT_ON_M: f32 = 0.75;
/// Trying for this long without getting on, it comes across to its foe (s) ...
const TO_FOE_S: f32 = 3.0;
/// ... or to its owner (s).
const TO_OWNER_S: f32 = 1.5;
/// How far from the middle of its foe it lands then (m).
const LANDS_M: f32 = 1.3;
/// Beside its owner it stands on the right, else on the left, behind them, or at their feet.
const SIDES: [[f32; 2]; 4] = [[1.45, -0.65], [-1.45, -0.65], [0.0, -1.3], [0.0, 0.0]];

/// Whoever did not try for so long begins anew (s).
const FORGETS_S: f32 = 0.5;

/// Where and when each pet began to try to get somewhere without getting on, and when it last
/// did. Only this file changes it.
#[derive(Default)]
pub(super) struct Tries(BTreeMap<UnitId, (Pos, f32, f32)>);

impl Tries {
    /// For how long it has tried from about here (s), standing at `at` at `now`.
    fn since(&mut self, id: UnitId, at: Pos, now: f32) -> f32 {
        let (from, began, last) = self.0.entry(id).or_insert((at, now, now));
        let got_on = flat::dist(*from, at) > GOT_ON_M || (from[1] - at[1]).abs() > GOT_ON_M;
        if got_on || now - *last > FORGETS_S {
            (*from, *began) = (at, now);
        }
        *last = now;
        now - *began
    }

    fn content(&mut self, id: UnitId) {
        self.0.remove(&id);
    }
}

impl Host {
    /// Where a pet stands beside `p`: on the floor they are on, never past the edge of it. When
    /// they walk up a wall it waits at the foot of it, whichever way they turn up there.
    pub(super) fn pet_side(&self, p: &Avatar, pet: UnitId) -> Pos {
        let floor = |at: Pos| self.fight.pet_water(at).float;
        let (feet, yaw_deg) = self.fight.foot_of_the_walls(p.feet).map_or((p.feet, p.yaw_deg), |foot| (foot, ArchSite::WAY_IN_DEG));
        let own = floor(feet);
        let frame = Frame::new(feet, yaw_deg);
        // Two files flank the owner. The little followers walk in a line
        // down the middle, so calling a procession never displaces a tank.
        let small = self.fight.unit(pet).minion();
        let rank = self.fight.pets_of(p.unit).take_while(|&id| id != pet)
            .filter(|&id| self.fight.unit(id).minion() == small).count();
        let preferred = if small {
            [0.0, -1.3 - rank as f32 * 1.15]
        } else {
            [SIDES[rank % 2][0], SIDES[0][1] - (rank / 2) as f32 * 1.65]
        };
        let mut sides = std::iter::once(preferred).chain(SIDES).map(|side| {
            let [x, z] = frame.to_world(side);
            [x, feet[1], z]
        });
        sides.find(|at| (floor(*at) - own).abs() < BESIDE_M && !self.into_gate(feet, *at)).unwrap_or(feet)
    }

    /// The place beside its charmer for a charmed mob that fights nobody.
    pub(super) fn charmer_side(&self, unit: UnitId) -> Option<Pos> {
        let owner = self.fight.unit(unit).owner()?;
        let p = self.players.values().find(|p| p.unit == owner)?;
        self.fight.can_follow(unit).then(|| self.pet_side(p, unit))
    }

    /// Every summoned pet and where it stands. (A charmed mob has a body of its own.)
    pub(super) fn pet_feet(&self) -> Vec<(UnitId, Pos)> {
        let pets = self.players.values().flat_map(|p| self.fight.pets_of(p.unit));
        pets.filter(|id| !self.mobs.contains_key(id)).map(|id| (id, self.fight.unit(id).pos())).collect()
    }

    /// Where the body of `unit` is. (The fight's own place of a mob is up to a step ahead of its
    /// body, on the straight line to whom it is after: over the edge as well.)
    fn stands(&self, unit: UnitId) -> Pos {
        self.mobs.get(&unit).map_or_else(|| self.fight.unit(unit).pos(), |m| m.feet)
    }

    /// The floor's height at `to` for a pet on the floor at `from` that is on its way to `goal`.
    /// `None`: a drop that leads down past where it wants to go.
    fn pet_floor(&self, from: Pos, to: Pos, goal: Pos) -> Option<f32> {
        let own = self.fight.pet_water(from).float.min(from[1]);
        let there = self.fight.pet_water([to[0], from[1], to[2]]);
        let lost = there.float < own.min(goal[1]) - LEDGE_M;
        (!lost).then(|| to[1].clamp(there.ground, there.float))
    }

    /// One step of `step` metres along the way the walkers' maps know. It stays where it is
    /// while they look for one, or know none.
    fn pet_routed(&mut self, id: UnitId, from: Pos, goal: Pos, step: f32, underground: bool) -> Pos {
        let next = self.routes.steer(id, from, walks(from, [goal[0], goal[2]], step), goal, underground);
        let to = walks(from, [next[0], next[2]], step);
        if self.into_gate(from, to) {
            return from;
        }
        self.pet_floor(from, to, goal).map_or(from, |y| [to[0], y, to[2]])
    }

    /// The fight has moved the pets from `before` straight towards their foes: mends each step
    /// that left the floor.
    pub(super) fn pets_chase(&mut self, before: Vec<(UnitId, Pos)>) {
        for (id, from) in before {
            let pet = self.fight.unit(id);
            let to = pet.pos();
            let foe = pet.target().filter(|t| pet.engaged() && self.fight.unit(*t).alive());
            let wells = self.fight.passages();
            let climbs = crate::dungeon::ladder::pet_rungs(self.town_entries(), from).is_some();
            if !pet.alive() || climbs || wells.covers(from) || wells.covers(to) {
                continue;
            }
            let Some((foe, goal)) = foe.filter(|_| self.fight.can_follow(id)).map(|t| (t, self.stands(t))) else {
                // Thrown or frightened, it still stops at the edge and at a shut door.
                if self.pet_floor(from, to, from).is_none() || self.into_gate(from, to) {
                    self.fight.set_pos(id, from);
                }
                continue;
            };
            let step = self.fight.speed(id) / TICK_HZ;
            // Leapt or pulled there: onto the floor its foe is on.
            if flat::dist(from, to) > step * 2.0 + 0.5 {
                if self.into_gate(from, to) {
                    self.fight.set_pos(id, from);
                } else if self.pet_floor(from, to, goal).is_none() {
                    let y = self.fight.pet_water([to[0], goal[1], to[2]]).float;
                    let at = if (y - goal[1]).abs() < LEDGE_M { [to[0], y, to[2]] } else { from };
                    self.fight.set_pos(id, at);
                }
                continue;
            }
            let lost = self.pet_floor(from, to, goal).is_none() || self.into_gate(from, to);
            if !lost && self.fight.in_range(id, foe) {
                self.routes.clear(id);
                self.pet_tries.content(id);
                continue;
            }
            if lost || self.routes.active(id) || self.routes.caves.bends(from, goal) {
                let underground = self.mobs.get(&foe).is_some_and(|m| m.underground);
                let at = self.pet_routed(id, from, goal, step, underground);
                self.fight.set_pos(id, at);
            }
            if self.pet_tries.since(id, self.fight.unit(id).pos(), self.time_s()) > TO_FOE_S {
                if self.gate_between(self.fight.unit(id).pos(), goal) {
                    self.pet_turns_back(id);
                } else {
                    self.pet_comes_across(id, goal);
                }
            }
        }
    }

    /// A shut door keeps it from its foe: back to its owner, who can send it again.
    pub(super) fn pet_turns_back(&mut self, id: UnitId) {
        self.routes.clear(id);
        self.pet_tries.content(id);
        if let Some(owner) = self.fight.unit(id).owner() {
            self.fight.recall_one(owner, id);
        }
    }

    /// No way there is known: it is beside its foe, or on the land under one in the air.
    fn pet_comes_across(&mut self, id: UnitId, foe: Pos) {
        let floor = |at: Pos| self.fight.pet_water(at);
        let under = floor(foe);
        if under.afloat() && under.float < foe[1] - LEDGE_M {
            return;
        }
        let at = self.fight.unit(id).pos();
        let beside = walks(foe, [at[0], at[2]], LANDS_M);
        let y = floor(beside).float;
        let to = if (y - under.float).abs() < LEDGE_M { [beside[0], y, beside[2]] } else { [foe[0], under.float, foe[2]] };
        self.fight.set_pos(id, to);
        self.routes.clear(id);
        self.pet_tries.content(id);
    }

    /// The fight steers a pet in pursuit. Otherwise it walks beside the
    /// owner, or rejoins them after travel instead of fighting across the map.
    pub(super) fn follow_pets(&mut self, only: Option<PlayerId>) {
        let owners = self.players.iter().filter(|(who, _)| only.is_none_or(|id| id == **who));
        let pets: Vec<_> = owners.flat_map(|(&who, p)| {
            self.fight.pets_of(p.unit).enumerate().map(move |(rank, id)| (who, id, rank))
        }).collect();
        for (who, id, rank) in pets {
            self.follow_pet(who, id, rank);
        }
    }

    fn follow_pet(&mut self, who: PlayerId, id: UnitId, rank: usize) {
        let Some(p) = self.players.get(&who) else { return };
        let (owner, feet) = (p.unit, p.feet);
        if let Some(to) = self.pet_climbs(p, id, rank) {
            self.fight.set_pos(id, to);
            return;
        }
        let from = self.fight.unit(id).pos();
        if self.fight.passages().covers(feet) {
            self.fight.set_pos(id, feet);
            return;
        }
        let pet = self.fight.unit(id);
        if self.fight.staying(id) || (pet.engaged() && pet.target().is_some_and(|t| self.fight.unit(t).alive())) {
            // Stay lasts across ordinary movement. Don't abandon the
            // pet on a different map or fight from outside command range.
            if self.fight.distance(owner, id) <= TAB_RANGE_M {
                return;
            }
            self.fight.recall_one(owner, id);
        }
        if !self.fight.can_follow(id) {
            return;
        }
        let place = self.pet_side(&self.players[&who], id);
        let left = flat::dist(from, place);
        // On a stair behind them it may be a whole storey higher.
        if left > 24.0 || ((from[1] - place[1]).abs() > 5.0 && !self.routes.active(id)) {
            self.pet_rejoins(id, owner, place, left);
            return;
        }
        let step = self.fight.speed(id) * 1.15 / TICK_HZ;
        let to = walks(from, [place[0], place[2]], step);
        // A charmed mob's own body finds its way (`Host::mob_order`).
        let walks_itself = self.mobs.contains_key(&id);
        let led = self.routes.active(id) || self.pet_floor(from, to, place).is_none() || self.into_gate(from, to);
        if !walks_itself && (led || self.routes.caves.bends(from, place)) {
            let at = self.pet_routed(id, from, place, step, false);
            self.fight.set_pos(id, at);
            if self.pet_tries.since(id, at, self.time_s()) > TO_OWNER_S {
                self.pet_rejoins(id, owner, place, left);
            }
            return;
        }
        self.pet_tries.content(id);
        // Seen from its own height and from its owner's the floor is the same, but on a stair or
        // beside a road over the water, where it keeps to its own until it is with them.
        let own = self.fight.pet_water([to[0], from[1], to[2]]).float;
        let theirs = self.fight.pet_water([to[0], place[1], to[2]]).float;
        let at = if walks_itself || (own - theirs).abs() < LEVEL_M || flat::dist(to, place) < LEVEL_M {
            // In water it changes its depth no faster than it swims.
            self.fight.pet_depth(id, [to[0], place[1], to[2]], owner, step)
        } else {
            [to[0], own, to[2]]
        };
        self.fight.set_pos(id, at);
    }

    /// At its owner's side at once, on their floor.
    fn pet_rejoins(&mut self, id: UnitId, owner: UnitId, place: Pos, left: f32) {
        self.routes.clear(id);
        self.pet_tries.content(id);
        // In water it changes its depth no faster than it swims.
        let step = if left > 24.0 { f32::INFINITY } else { self.fight.speed(id) * 1.15 / TICK_HZ };
        let at = self.fight.pet_depth(id, place, owner, step);
        self.fight.set_pos(id, at);
    }
}

#[cfg(test)]
#[path = "host_pet_way/tests.rs"]
mod tests;
