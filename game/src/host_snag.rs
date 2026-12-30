//! Mobs that are stuck free themselves (Arnd, 2026-12-27: "Lets have mobs be able to cheat a
//! bit and unstuck themselves").
//!
//! A mob walks by the maps in `nav.rs` and round what Engine finds solid. The two can disagree (a
//! prop no map holds), a hedge can have no gate, a body can stand inside a thing. So the host
//! watches every mob that wants to go somewhere: one that gets nowhere for [`STUCK_S`] while
//! something holds it slips straight through, as far as the next free ground
//! (`land::slip_body`), and walks on. A closed gate is never slipped through, nor a wall in a
//! building it knows and cannot see past: there it gives up, as before. One that cannot get home
//! at all is put there.

use super::{Host, Pos, THERE_M};
use solvane_base::flat;
use solvane_rules::UnitId;

/// Wanting to go and getting nowhere for this long is being stuck (s).
pub(super) const STUCK_S: f32 = 1.5;
/// Farther than this from where it began to try, it is getting on (m).
const GOT_ON_M: f32 = 0.75;
/// Sliding along something counts as getting on when it comes this much nearer (m).
const NEARER_M: f32 = 0.25;
/// A slip is over after this long, come what may (s): time to cross a field to its hedge.
const SLIP_S: f32 = 20.0;
/// How far a slip looks for free ground (m): through a wagon or a hedgerow, not a hill.
const SLIP_M: f32 = 8.0;
/// On its way home and stuck for this long, it is put there (s).
const HOME_ANYWAY_S: f32 = 8.0;

/// How a mob gets on, for [`Host::way`]. Only this file changes it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Snag {
    /// Where and when it began to try without getting away.
    from: Option<(Pos, f32)>,
    /// Something solid held it on its last step.
    held: bool,
    slip: Option<Slip>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Slip {
    until: f32,
    /// No map knows a way: straight on, whatever the maps say.
    straight: bool,
    /// It has come to what is in its way (and is through once that lets go).
    met: bool,
    /// The point it makes for, and where it stood when that was last looked at.
    to: Pos,
    at: Pos,
}

impl Snag {
    /// What Engine said of its last step.
    pub(super) fn felt(&mut self, held: bool) {
        self.held = held;
        if let Some(s) = &mut self.slip {
            if s.met && !held {
                self.slip = None;
            } else {
                s.met |= held;
            }
        }
    }

    /// It stands at `feet` and `tries` to get to `goal`, or is content. Led along a wall by
    /// nothing but the wall (`routed`: by a map) it gets on only where that brings it nearer.
    fn watch(&mut self, feet: Pos, goal: Pos, now: f32, tries: bool, routed: bool) {
        self.slip = self.slip.filter(|s| tries && now < s.until);
        let gets_on = |at: Pos| {
            let nearer = flat::dist(feet, goal) < flat::dist(at, goal) - NEARER_M;
            flat::dist(at, feet) > GOT_ON_M && (routed || !self.held || nearer)
        };
        if !tries {
            self.from = None;
        } else if self.from.is_none_or(|(at, _)| gets_on(at)) {
            self.from = Some((feet, now));
        }
    }

    pub(super) fn stuck(&self, now: f32, for_s: f32) -> bool {
        self.from.is_some_and(|(_, since)| now - since >= for_s)
    }

    /// A shut gate is in the way of its slip.
    pub(super) fn refused(&mut self) {
        self.slip = None;
    }

    /// Is it to be put home, having found no way there?
    pub(super) fn lost(&self, now: f32) -> bool {
        self.stuck(now, HOME_ANYWAY_S)
    }
}

impl Host {
    /// The maps of the carved places, shared with whoever makes them (`nav/caves.rs`).
    pub fn share_cave_ways(&mut self, ways: std::sync::Arc<crate::nav::CaveStore>) {
        self.routes.caves.share(ways);
    }

    /// Whether one walks from `a` to `b` through a carved place, over all its rooms and storeys
    /// and with its doors as they are now, and how far that is. To send a mob there, give it the
    /// place as its goal: [`Self::way`] leads it.
    pub fn way_between(&mut self, a: Pos, b: Pos) -> crate::nav::WayBetween {
        self.routes.caves.between(None, a, b)
    }

    /// [`Self::way_between`] for `unit`, which opens the doors on its way that are its own.
    pub fn way_for(&mut self, unit: UnitId, a: Pos, b: Pos) -> crate::nav::WayBetween {
        self.show_own_doors(unit);
        self.routes.caves.between(Some(unit), a, b)
    }

    /// The next point on the way of `unit` to `want` (and in the end to `goal`), and where it
    /// slips to through whatever is solid when it was stuck.
    pub(super) fn way(&mut self, unit: UnitId, want: Pos, goal: Pos) -> (Pos, Option<Pos>) {
        let now = self.time_s();
        let Some(m) = self.mobs.get(&unit) else {
            return (want, None);
        };
        let (feet, returning, mut snag) = (m.feet, m.returning, m.snag);
        // In the middle of a thing: on to the far side, whatever changes meanwhile.
        if let Some(s) = snag.slip.as_mut().filter(|s| s.met && flat::dist(s.at, feet) > 1e-3 && now < s.until) {
            s.at = feet;
            let to = s.to;
            self.mobs.get_mut(&unit).expect("found above").snag = snag;
            return (to, Some(to));
        }
        let mut want = match snag.slip {
            Some(s) if s.straight => goal,
            _ => {
                let underground = m.underground;
                self.show_own_doors(unit);
                self.routes.steer(unit, feet, want, goal, underground)
            }
        };
        let shut = self.routes.shut_in(unit);
        // (The fight's place, which a chaser follows, can be where a held body already is.)
        let unrouted = !self.routes.active(unit) && (returning || self.is_after_its_foe(unit));
        let tries = flat::dist(feet, want) > THERE_M || shut.is_some() || unrouted;
        snag.watch(feet, goal, now, tries && !self.has_its_foe(unit), self.routes.active(unit));
        let straight = snag.slip.is_some_and(|s| s.straight)
            || (snag.stuck(now, STUCK_S) && shut.is_some_and(|s| s.level && (s.outdoors || self.sees_its_foe(unit))));
        if snag.slip.is_some() || straight || (snag.stuck(now, STUCK_S) && snag.held && shut.is_none()) {
            if straight {
                self.routes.clear(unit);
                want = goal;
            }
            // Along its route to the next corner; without one, towards where it is going.
            let end = if self.routes.active(unit) { want } else { goal };
            let t = (SLIP_M / flat::dist(feet, end).max(1e-3)).min(1.0);
            let to = [feet[0] + (end[0] - feet[0]) * t, feet[1], feet[2] + (end[2] - feet[2]) * t];
            let (until, met) = snag.slip.map_or((now + SLIP_S, false), |s| (s.until, s.met));
            snag.slip = (!self.into_gate(feet, to)).then_some(Slip { until, straight, met, to, at: feet });
        }
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.snag = snag;
        }
        (want, snag.slip.map(|s| s.to))
    }

    fn is_after_its_foe(&self, unit: UnitId) -> bool {
        let u = self.fight.unit(unit);
        u.engaged() && u.target().is_some() && self.fight.can_follow(unit)
    }

    /// Whom it fights is in front of it: it stands where it wants to.
    fn has_its_foe(&self, unit: UnitId) -> bool {
        let u = self.fight.unit(unit);
        u.engaged() && !self.mobs[&unit].returning && u.target().is_some_and(|t| self.fight.in_range(unit, t))
    }

    /// Sees whom it is after (true when it is after nobody).
    fn sees_its_foe(&self, unit: UnitId) -> bool {
        self.fight.unit(unit).target().is_none_or(|t| self.fight.sees(unit, t))
    }
}

#[cfg(test)]
#[path = "host_snag/tests.rs"]
mod tests;
