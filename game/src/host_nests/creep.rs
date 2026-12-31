//! Rot that creeps over the floor out of a knot of roots (`creeps` of a nest). While a visitor
//! is near it reaches a step farther every few seconds, and one sees the next edge before it
//! counts. When everybody has gone it draws back the way it came. It gnaws at visitors, and its
//! own kind mends in it. It ends with its knot (`Fight::ground`: a patch ends with its owner).

use crate::host::{Host, UnitId};
use solvane_rules::fight::Cause;

/// The cause of the harm it does (`death_ui.rs` says what helps).
pub const CREEPING_ROT: &str = "creeping_rot";

/// How far the rot of one knot is.
#[derive(Default)]
pub(super) struct Rot {
    /// So many steps are out.
    steps: u32,
    reach_m: f32,
    next: f32,
}

impl Rot {
    pub(super) fn is_out(&self) -> bool {
        self.steps > 0
    }

    /// One step on, or one back, between `from` and `to` metres.
    fn step(&mut self, near: bool, [from, to]: [f32; 2], step_m: f32) {
        let most = 1 + ((to - from) / step_m).ceil() as u32;
        self.steps = if near { (self.steps + 1).min(most) } else { self.steps.saturating_sub(1) };
        self.reach_m = if self.steps == 0 { 0. } else { (from + step_m * (self.steps - 1) as f32).min(to) };
    }
}

impl Host {
    pub(super) fn nest_creeps(&mut self, camp: usize, knot: UnitId, near: bool, now: f32) {
        let Some(range) = self.camps[camp].nest.as_ref().and_then(|n| n.creeps) else { return };
        let ai = &self.rules.ai.nests.creeps;
        let (reach_m, next) = self.nests.open.get(&camp).map_or((0., 0.), |o| (o.rot.reach_m, o.rot.next));
        if !near && reach_m == 0. {
            return;
        }
        if reach_m > 0. {
            self.rot_mends(knot, reach_m);
        }
        if now < next {
            return;
        }
        let rot = &mut self.nests.open.entry(camp).or_default().rot;
        rot.step(near, range, ai.step_m);
        rot.next = now + ai.every_s;
        if rot.is_out() {
            let patch = ai.patch(rot.reach_m);
            self.fight.spread_ground(knot, &patch, Cause::Status(CREEPING_ROT.into()));
        }
    }

    /// Whoever is of its kind and stands in it gets better there.
    fn rot_mends(&mut self, knot: UnitId, reach_m: f32) {
        let ai = &self.rules.ai.nests.creeps;
        let at = self.fight.unit(knot).pos();
        let kind = |u: &UnitId| ai.mends_tags.iter().any(|t| self.fight.has_tag(*u, t));
        let inside: Vec<UnitId> = (self.mobs.awake().iter().copied())
            .filter(|u| *u != knot && self.fight.unit(*u).alive() && super::interaction(at, self.fight.unit(*u).pos()) <= reach_m && kind(u))
            .filter(|u| self.fight.unit(*u).hp() < self.fight.max_hp(*u))
            .collect();
        let mends = ai.mends.clone();
        for unit in inside {
            if self.fight.status_remaining(unit, &mends.id).is_none_or(|left| left < 0.7) {
                self.fight.give_status(unit, &mends);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::OpenGround;

    #[test]
    fn rot_creeps_while_somebody_is_near_and_ends_with_its_knot() {
        let nest: crate::encounters::crew::Nest = serde_json::from_value(serde_json::json!({
            "id": "knot", "name": "Rot", "source": "rot_knot", "level": 5, "at": [0, 0, 0], "wakes_m": 8, "creeps": [2, 4]
        }))
        .unwrap();
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Barrow", vec![]);
        let camp = crate::encounters::Camp { sleeps: true, ..nest.camp().unwrap() };
        h.register_sleepy_camp(camp, None, vec![crate::host::LifeLook { can: vec![], walk_mps: 1.5 }], |_, _, _| Ok(0.0)).unwrap();
        let who = h.join("Ava", [3., 0., 0.], 0.);
        let me = h.player(who).unwrap().unit;
        let every = (h.rules.ai.nests.creeps.every_s * crate::host::TICK_HZ) as usize;
        let (mut reach, mut lowest) = (vec![], 1f32);
        for _ in 0..4 {
            // (Somebody this new does not last: they fall in it and get up again elsewhere.)
            for _ in 0..every {
                h.tick();
                lowest = lowest.min(h.fight.unit(me).hp() / h.fight.max_hp(me));
            }
            reach.push(h.fight.ground().iter().map(|p| p.fx.radius).fold(0., f32::max));
        }
        assert_eq!((reach[0] <= 3., reach[3]), (true, 4.), "a step at a time, and no farther than it may: {reach:?}");
        assert!(lowest < 0.95, "it gnaws at whoever stands in it");
        let knot = h.camp_mobs[&h.camp_ids["knot"]].iter().copied().next().unwrap();
        h.fight.harm(knot, 1.0e9, Cause::Status("test".into()));
        (0..30).for_each(|_| h.tick());
        assert!(h.fight.ground().is_empty(), "it ends with its knot");
    }

    #[test]
    fn it_draws_back_the_way_it_came() {
        let mut r = Rot::default();
        let mut go = |near| { r.step(near, [1.5, 3.], 1.); r.reach_m };
        assert_eq!([true, true, true, true].map(&mut go), [1.5, 2.5, 3., 3.]);
        assert_eq!([false, false, false, false].map(&mut go), [2.5, 1.5, 0., 0.]);
    }
}
