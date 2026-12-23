//! Death on the host, as `data/death.json` has it (the numbers are the
//! rules', `solvane_rules::death`).
//!
//! From the first debt level, a fallen hero leaves their purse in a
//! gravestone and is Tether-Fractured until they recover it (their
//! sheet is rebuilt with the echo penalty: `sheet_for` reads the stone on the
//! kit). They may wait at the body for a resurrection up to
//! `release.wait_limit` seconds, or release at once ([`Intent::Release`]):
//! they get up at their bind point. When everyone at the table has fallen,
//! everyone releases. The stone is recovered by walking back to it, by a
//! night at an inn, by a temple's grave-keeper or by a resurrection.
//!
//! A gravestone remembers whose world it stands in; a character that comes
//! into another world (a guest going home, or visiting) with a stone left
//! behind gets the grave-keeper's recovery for free (`co_op`
//! guest_leaves_with_gravestone): penalty and coin back, debt kept.

use super::{Event, Host};
use crate::intent::PlayerId;
use solvane_rules::data::ResurrectFx;
use solvane_rules::death::{Gravestone, Recover};
use solvane_rules::{FightEvent, ItemOp};

impl Host {
    /// Whose world this is: gravestones made here remember it.
    pub fn set_world(&mut self, name: impl Into<String>) {
        self.world = name.into();
    }

    pub fn world_name(&self) -> &str {
        &self.world
    }

    /// Sets where `who` gets up after dying (their bind point).
    pub fn set_home(&mut self, who: PlayerId, feet: [f32; 3]) {
        if let Some(p) = self.players.get_mut(&who) {
            p.home = feet;
        }
    }

    /// A stone left in another world is recalled as the data says.
    pub(super) fn recall_foreign_stone(&mut self, who: PlayerId) {
        let foreign = self
            .players
            .get(&who)
            .and_then(|p| p.kit.gravestone.as_ref())
            .is_some_and(|s| s.world != self.world);
        if foreign {
            let how = match self.rules.death.co_op.guest_leaves_with_gravestone.as_str() {
                "inn_rest" => Recover::InnRest,
                "walk_back" => Recover::WalkBack,
                _ => Recover::GraveKeeper,
            };
            self.recover_stone(who, how, 0.0);
        }
    }

    /// `who` fell where they lie: the purse goes into a new gravestone.
    pub(super) fn bury(&mut self, who: PlayerId) {
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        p.raising = None;
        if !self.rules.death_debt_applies(p.kit.level) {
            // A stone from an older save keeps its position and its coin.
            return;
        }
        let purse = p.inventory.coin();
        if purse > 0 && p.inventory.apply(self.rules, ItemOp::Pay(purse)).is_err() {
            return;
        }
        let fell = self
            .rules
            .fall(p.kit.gravestone.as_ref(), purse, &self.world, p.feet);
        let at = fell.stone.feet;
        let coin = fell.stone.coin;
        p.kit.gravestone = Some(fell.stone);
        self.refit(who);
        self.emit(Event::Fell {
            who,
            at,
            coin,
            merged: fell.merged,
        });
    }

    /// The stone is recovered `how`; false when there was none.
    pub fn recover_stone(&mut self, who: PlayerId, how: Recover, spell_share: f32) -> bool {
        let Some(p) = self.players.get_mut(&who) else {
            return false;
        };
        let mut prog = p.kit.progress();
        let got = match self
            .rules
            .recover(&mut p.kit.gravestone, how, &mut prog, spell_share)
        {
            Ok(Some(g)) => g,
            Ok(None) => return false,
            Err(e) => {
                crate::glog!("solvane: cannot recover a gravestone: {e}");
                return false;
            }
        };
        p.kit.set_progress(prog);
        if got.coin > 0 {
            let _ = p.inventory.apply(self.rules, ItemOp::Coin(got.coin));
        }
        self.refit(who);
        self.emit(Event::Recovered {
            who,
            how,
            coin: got.coin,
            debt_off: got.debt_off,
        });
        true
    }

    /// Puts a gravestone on `who` without a fall (the services demo:
    /// something for an inn's room to bring home).
    pub fn set_gravestone_for_demo(&mut self, who: PlayerId, stone: Gravestone) {
        if let Some(p) = self.players.get_mut(&who) {
            p.kit.gravestone = Some(stone);
        }
        self.refit(who);
    }

    /// `who` released: up at their bind point, the stone where it is.
    pub(super) fn release(&mut self, who: PlayerId) {
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if p.dead_since.is_none() {
            return;
        }
        let (unit, home) = (p.unit, p.home);
        p.dead_since = None;
        p.teleport = Some(home);
        p.forced = None;
        p.feet = home;
        p.raising = None;
        self.fight.revive(unit, 1.0);
        self.fight.set_pos(unit, home);
        self.emit(Event::Released { who });
        self.emit(Event::PutAt { who, to: home });
        self.drain_fight();
    }

    /// Every tick: the wait at the body runs out, a whole table that fell
    /// releases, and a player who reaches their stone recovers it.
    pub(super) fn death_tick(&mut self, now: f32) {
        let wait = self.rules.release_wait();
        let all_fell = self.in_party() && self.players.values().all(|p| p.dead_since.is_some());
        let release: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|(_, p)| p.dead_since.is_some_and(|t| all_fell || now - t >= wait))
            .map(|(w, _)| *w)
            .collect();
        for who in release {
            self.release(who);
        }
        let reach = self.rules.walk_back_reach();
        let back: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|(_, p)| p.dead_since.is_none())
            .filter(|(_, p)| {
                p.kit.gravestone.as_ref().is_some_and(|s| {
                    s.world == self.world
                        && (0..3)
                            .map(|i| (p.feet[i] - s.feet[i]).powi(2))
                            .sum::<f32>()
                            .sqrt()
                            <= reach
                })
            })
            .map(|(w, _)| *w)
            .collect();
        for who in back {
            self.recover_stone(who, Recover::WalkBack, 0.0);
        }
    }

    /// The fallen player a resurrection of `who` would raise: their target if
    /// that is a fallen player, else the nearest fallen player in range.
    pub fn fallen_near(&self, who: PlayerId, range: f32) -> Option<PlayerId> {
        let me = self.players.get(&who)?;
        let target = self.fight.unit(me.unit).target();
        let dist = |p: &super::Avatar| {
            (0..3)
                .map(|i| (p.feet[i] - me.feet[i]).powi(2))
                .sum::<f32>()
                .sqrt()
        };
        let fallen = self
            .players
            .iter()
            .filter(|(w, p)| **w != who && p.dead_since.is_some() && dist(p) <= range);
        fallen
            .clone()
            .find(|(_, p)| Some(p.unit) == target)
            .or_else(|| fallen.min_by(|a, b| dist(a.1).total_cmp(&dist(b.1))))
            .map(|(w, _)| *w)
    }

    /// A resurrection went off (or its cast stopped).
    pub(super) fn raise_fight_event(&mut self, e: &FightEvent) {
        let (unit, ability, done) = match e {
            FightEvent::Used { unit, ability, .. } => (*unit, ability.as_str(), true),
            FightEvent::CastStopped { unit, ability, .. } => (*unit, ability.as_str(), false),
            FightEvent::Interrupted { unit, .. } => (*unit, "", false),
            _ => return,
        };
        let Some((by, (ab, fallen))) = self
            .players
            .iter()
            .find(|(_, p)| p.unit == unit)
            .and_then(|(w, p)| p.raising.clone().map(|r| (*w, r)))
        else {
            return;
        };
        if !ability.is_empty() && ability != ab {
            return;
        }
        if let Some(p) = self.players.get_mut(&by) {
            p.raising = None;
        }
        if !done {
            return;
        }
        let Some(rez) = self
            .fight
            .unit(unit)
            .ability(&ab)
            .and_then(|a| a.effects.resurrect.clone())
        else {
            return;
        };
        self.raise(fallen, by, &rez);
    }

    /// `fallen` gets up where they lie, raised by `by`.
    fn raise(&mut self, fallen: PlayerId, by: PlayerId, rez: &ResurrectFx) {
        let Some(p) = self.players.get_mut(&fallen) else {
            return;
        };
        if p.dead_since.is_none() {
            return;
        }
        let unit = p.unit;
        p.dead_since = None;
        self.fight.revive(unit, rez.health.clamp(0.05, 1.0));
        self.emit(Event::Raised { who: fallen, by });
        self.recover_stone(fallen, Recover::Resurrection, rez.debt_back);
        self.drain_fight();
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kit, OpenGround};
    use super::*;
    use crate::intent::{Cheat, Intent};

    use solvane_rules::test_rules as rules;

    fn host() -> Host {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        h.set_world("Veridia@Ava");
        h
    }

    fn die(h: &mut Host, who: PlayerId) {
        h.apply_intent(who, Intent::Cheat(Cheat::Die));
    }

    #[test]
    fn early_death_keeps_coin_and_wears_gear_without_a_gravestone() {
        for level in [1, rules().death.xp_debt.from_level - 1] {
            let mut h = host();
            let me = h
                .join_as("Ava", Kit::new("warrior", "human", level), [0.; 3], 0.)
                .unwrap();
            h.grant_coin(me, 70);
            let mut expected = h.inventory(me).unwrap().clone();
            expected.apply(rules(), ItemOp::DeathWear).unwrap();
            h.put_player(me, [10., 0., 0.], 0.);
            die(&mut h, me);
            let p = h.player(me).unwrap();
            assert!(p.dead_since.is_some() && p.kit.gravestone.is_none());
            assert_eq!(p.kit.debt, 0.);
            assert_eq!(p.inventory, expected);
            h.apply_intent(me, Intent::Release);
            let p = h.player(me).unwrap();
            assert!(p.dead_since.is_none() && p.feet == p.home);
            assert!(!h.take_events().iter().any(|e| matches!(
                e.event,
                Event::Fell { .. } | Event::Debt { .. } | Event::Recovered { .. }
            )));
        }
    }

    #[test]
    fn a_warden_still_has_a_name_after_the_last_player_falls() {
        let mut h = host();
        let me = h
            .join_as("Ava", Kit::new("warrior", "human", 1), [0.; 3], 0.)
            .unwrap();
        let unit = h.player(me).unwrap().unit;
        let guard = h
            .spawn_mob("cinderwick_town_guard", 32, [1., 0., 0.], 0., 0, 0)
            .unwrap();
        h.fight
            .harm_from(Some(guard), unit, 1035., solvane_rules::Cause::Swing);
        h.drain_fight();
        h.dematerialize_unit(0, guard, false);
        assert!(h.fight.unit(guard).sheet().name.is_empty());
        assert_eq!(h.unit_identity(guard), Some(("Brass Quay warden", 32)));
        let mut lines: Vec<_> = h
            .take_events()
            .iter()
            .filter_map(|s| crate::view::log_line(&h, me, &s.event).map(|l| l.0))
            .collect();
        let leash = Event::MobLeashed { unit: guard };
        lines.push(crate::view::log_line(&h, me, &leash).unwrap().0);
        assert!(lines
            .iter()
            .any(|l| l.starts_with("Brass Quay warden hits you")));
        assert!(lines
            .iter()
            .any(|l| l == "You have been slain by Brass Quay warden"));
        assert!(lines
            .iter()
            .any(|l| l == "Brass Quay warden gives up the chase"));
    }

    #[test]
    fn protected_death_does_not_move_or_empty_a_legacy_stone() {
        let mut h = host();
        let me = h
            .join_as("Ava", Kit::new("warrior", "human", 1), [0.; 3], 0.)
            .unwrap();
        let old = Gravestone {
            world: h.world_name().into(),
            feet: [30., 0., 0.],
            coin: 100,
        };
        h.set_gravestone_for_demo(me, old.clone());
        h.grant_coin(me, 20);
        let purse = h.inventory(me).unwrap().coin();
        h.put_player(me, [10., 0., 0.], 0.);
        die(&mut h, me);
        h.apply_intent(me, Intent::Release);
        assert_eq!(h.inventory(me).unwrap().coin(), purse);
        assert_eq!(h.player(me).unwrap().kit.gravestone.as_ref(), Some(&old));
        h.put_player(me, old.feet, 0.);
        h.tick();
        assert_eq!(h.inventory(me).unwrap().coin(), purse + old.coin);
        assert!(h.player(me).unwrap().kit.gravestone.is_none());
    }

    #[test]
    fn a_friend_can_raise_a_beginner_without_a_gravestone() {
        let mut h = host();
        let cleric = h
            .join_as("Bo", Kit::new("cleric", "human", 60), [0.; 3], 0.)
            .unwrap();
        let me = h
            .join_as("Ava", Kit::new("warrior", "human", 1), [5., 0., 0.], 0.)
            .unwrap();
        h.set_home(me, [50., 0., 0.]);
        die(&mut h, me);
        h.apply_intent(cleric, Intent::UseAbility("reviviscence".into()));
        for _ in 0..(5. * super::super::TICK_HZ) as usize {
            h.tick();
        }
        let p = h.player(me).unwrap();
        assert!(p.dead_since.is_none() && p.kit.gravestone.is_none());
        assert_eq!(p.feet, [5., 0., 0.]);
        assert!(h.take_events().iter().any(|e| matches!(e.event,
            Event::Raised { who, by } if who == me && by == cleric)));
    }

    #[test]
    fn a_fall_leaves_a_stone_with_the_purse_and_walking_back_recovers_it() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.set_home(me, [50.0, 0.0, 0.0]);
        h.player_mut_for_test(me)
            .inventory
            .apply(rules(), ItemOp::Coin(300))
            .unwrap();
        h.put_player(me, [10.0, 0.0, 10.0], 0.0);
        let unit = h.player(me).unwrap().unit;
        let armour = h.fight().unit(unit).sheet().armor;
        die(&mut h, me);
        let p = h.player(me).unwrap();
        let stone = p.kit.gravestone.clone().expect("a stone where they fell");
        assert_eq!((stone.coin, stone.feet), (300, [10.0, 0.0, 10.0]));
        assert_eq!(p.inventory.coin(), 0, "the purse went into the stone");
        // Released: up at home, still fractured.
        h.apply_intent(me, Intent::Release);
        let p = h.player(me).unwrap();
        assert!(p.dead_since.is_none() && p.feet == [50.0, 0.0, 0.0]);
        assert!(h.fight().unit(unit).alive());
        assert!(
            h.fight().unit(unit).sheet().armor <= armour,
            "the echo penalty weakens worn gear"
        );
        // Walking back to the stone ends it.
        h.put_player(me, [11.0, 0.0, 10.0], 0.0);
        h.take_events();
        h.tick();
        let p = h.player(me).unwrap();
        assert!(p.kit.gravestone.is_none());
        assert_eq!(p.inventory.coin(), 300);
        assert!(h.take_events().iter().any(|e| matches!(
            e.event,
            Event::Recovered {
                how: Recover::WalkBack,
                coin: 300,
                ..
            }
        )));
    }

    #[test]
    fn a_second_fall_merges_the_stones_and_the_wait_at_the_body_runs_out() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.player_mut_for_test(me)
            .inventory
            .apply(rules(), ItemOp::Coin(100))
            .unwrap();
        die(&mut h, me);
        h.apply_intent(me, Intent::Release);
        h.player_mut_for_test(me)
            .inventory
            .apply(rules(), ItemOp::Coin(20))
            .unwrap();
        h.put_player(me, [30.0, 0.0, 0.0], 0.0);
        die(&mut h, me);
        let s = h.player(me).unwrap().kit.gravestone.clone().unwrap();
        assert_eq!((s.coin, s.feet[0]), (120, 30.0));
        // Nobody released: after wait_limit they get up at home anyway.
        let ticks = (rules().release_wait() * super::super::TICK_HZ) as usize + 2;
        for _ in 0..ticks {
            h.tick();
        }
        assert!(h.player(me).unwrap().dead_since.is_none());
    }

    #[test]
    fn a_resurrection_raises_a_fallen_friend_where_they_lie() {
        let mut h = host();
        let cleric = h
            .join_as("Bo", Kit::new("cleric", "human", 60), [0.0, 0.0, 0.0], 0.0)
            .unwrap();
        let me = h.join("Ava", [5.0, 0.0, 0.0], 0.0);
        // Nobody fallen: refused.
        h.take_events();
        h.apply_intent(cleric, Intent::UseAbility("reviviscence".into()));
        assert!(h.take_events().iter().any(|e| matches!(
            e.event,
            Event::Refused {
                why: crate::host::Refused::NoFallen,
                ..
            }
        )));
        die(&mut h, me);
        h.player_mut_for_test(me).kit.debt = 100.0;
        h.apply_intent(cleric, Intent::UseAbility("reviviscence".into()));
        for _ in 0..(5.0 * super::super::TICK_HZ) as usize {
            h.tick();
        }
        let p = h.player(me).unwrap();
        assert!(p.dead_since.is_none(), "raised");
        assert_eq!(p.feet, [5.0, 0.0, 0.0], "where they lay");
        assert!(p.kit.gravestone.is_none());
        assert!(
            p.kit.debt < 10.0,
            "the spell takes most of the debt: {}",
            p.kit.debt
        );
    }

    #[test]
    fn a_stone_left_in_another_world_is_recalled_on_joining() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        die(&mut h, me);
        let kit = h.player(me).unwrap().kit.clone();
        let mut other = Host::new(rules(), OpenGround, "Downs", vec![]);
        other.set_world("Veridia@Bo");
        let inv = h.player(me).unwrap().inventory.clone();
        let again = other
            .join_with(PlayerId(1), "Ava", kit.clone(), inv.clone(), [0.0; 3], 0.0)
            .unwrap();
        other.recall_foreign_stone(again);
        assert!(other.player(again).unwrap().kit.gravestone.is_none());
        // Back in its own world the stone stays.
        let mut same = host();
        let back = same
            .join_with(PlayerId(1), "Ava", kit, inv, [0.0; 3], 0.0)
            .unwrap();
        same.recall_foreign_stone(back);
        assert!(same.player(back).unwrap().kit.gravestone.is_some());
    }
}
