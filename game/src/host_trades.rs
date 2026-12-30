//! What the trades of enemies need of the world: the fallen who get up again
//! (`Effects::raise_fallen`, a grave-caller's work), the whistle that calls
//! the den (`Effects::alarm`, a lookout's), and which way players look, which some abilities ask for
//! (`target_faces`, `target_turns_back`). The fight decides both; the host
//! tells it the headings and keeps its own record of who lies dead.

use super::*;

impl Host {
    /// Tells the fight where the players look. A companion looks at its target.
    pub(super) fn look_ways(&mut self) {
        for (who, p) in &self.players {
            let own = !self.companions.contains(who);
            self.fight.set_yaw(p.unit, own.then_some(p.yaw_deg));
        }
    }

    /// What an enemy's work does beyond the fight.
    pub(super) fn trade_event(&mut self, e: &FightEvent) {
        match e {
            FightEvent::Raised { unit, .. } => self.rises(*unit),
            // `Used` comes when the cast is done, so a broken whistle calls nobody.
            FightEvent::Used { unit, ability, .. } => {
                let calls = self.fight.unit(*unit).ability(ability).is_some_and(|a| a.effects.alarm);
                if calls {
                    let at = self.fight.unit(*unit).pos();
                    self.raise_alarm(at, *unit);
                }
            }
            _ => {}
        }
    }

    /// A mob got up where it lay: it is no corpse any more. What it had on it
    /// stays on it, and its next death pays nothing (`reward_kill`).
    fn rises(&mut self, unit: UnitId) {
        let now = self.time_s();
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.dead_since = None;
            m.returning = false;
            m.respawn_at = 0.0;
            m.hurt_at = now;
        }
    }

    /// `unit` was raised and is on its feet, so nobody takes its things. (On a
    /// guest's copy only the raised have things and stand.)
    pub(super) fn walks_again(&self, unit: UnitId) -> bool {
        (self.mirror || self.fight.raised(unit)) && self.mobs.get(&unit).is_some_and(|m| m.dead_since.is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kit, OpenGround, Publisher};
    use super::*;
    use solvane_rules::data::Rank;
    use solvane_rules::test_rules as rules;

    #[test]
    fn a_raised_one_keeps_its_things_and_pays_once_and_a_guest_sees_it_stand() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join_as("Ava", Kit::new("warrior", "human", 20), [0.; 3], 0.).unwrap();
        let hero = h.player(me).unwrap().unit;
        h.fight.set_unhurt(hero, true);
        let caller = h.spawn_mob("redjaw_scout", 12, [0., 0., 9.], 180., usize::MAX, 0).unwrap();
        let sheet = rules().trade_sheet("humanoid", Some("grave_caller"), Rank::Standard, 12, "normal").unwrap();
        h.fight.set_sheet(caller, sheet.clone());
        let mate = h.spawn_mob("redjaw_scout", 12, [0., 0., 6.], 180., usize::MAX, 0).unwrap();
        for u in [caller, mate] {
            h.fight.aggro(u, hero);
        }
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let mut guest = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        guest.fight.set_sheet(caller, sheet);
        let slay = |h: &mut Host| {
            h.fight.harm_from(Some(hero), mate, 1e9, solvane_rules::Cause::Status("test".into()));
            h.tick();
        };
        let mut told = |h: &mut Host, guest: &mut Host| {
            let events = h.take_events();
            guest.apply_tick(&publisher.tick(h, &events, 0.), me).unwrap();
            guest.mob(mate).unwrap().dead_since.is_some()
        };
        slay(&mut h);
        assert!(told(&mut h, &mut guest) && h.corpses().any(|(u, _)| u == mate));
        let paid = h.player(me).unwrap().kit.xp;
        let up = (0..200).any(|_| {
            h.tick();
            h.fight.raised(mate)
        });
        assert!(up && h.mob(mate).unwrap().dead_since.is_none());
        assert!(!told(&mut h, &mut guest), "the guest sees it stand");
        assert!(!h.corpses().any(|(u, _)| u == mate) && !guest.corpses().any(|(u, _)| u == mate));
        slay(&mut h);
        assert!(told(&mut h, &mut guest) && h.corpses().any(|(u, _)| u == mate), "what it had is there again");
        assert_eq!(h.player(me).unwrap().kit.xp, paid, "a second death pays nothing");
    }

    #[test]
    fn a_whistle_brings_the_den_and_a_broken_one_nobody() {
        for broken in [true, false] {
            let mut h = Host::new(rules(), OpenGround, "Den", vec![]);
            let me = h.join("Ava", [0., 0., -20.], 0.);
            let hero = h.player(me).unwrap().unit;
            h.fight.set_unhurt(hero, true);
            let [lookout, far] = [0., 40.].map(|z| h.spawn_mob("redjaw_scout", 5, [0., 0., z], 180., 0, 0).unwrap());
            for u in [lookout, far] {
                h.mobs.get_mut(&u).unwrap().underground = true;
            }
            let sheet = rules().trade_sheet("humanoid", Some("lookout"), Rank::Standard, 5, "normal").unwrap();
            h.fight.set_sheet(lookout, sheet);
            h.fight.aggro(lookout, hero);
            let casts = |h: &Host| h.fight.unit(lookout).cast_bar(h.fight.time()).is_some_and(|(a, ..)| a.effects.alarm);
            assert!((0..40).any(|_| { h.tick(); casts(&h) }), "it whistles first of all");
            if broken {
                h.fight.harm_from(Some(hero), lookout, 1e9, solvane_rules::Cause::Status("test".into()));
            }
            for _ in 0..50 {
                h.tick();
            }
            assert_eq!(h.fight.unit(far).engaged(), !broken);
            assert_eq!(h.fight.alarmed(far), !broken);
        }
    }
}
