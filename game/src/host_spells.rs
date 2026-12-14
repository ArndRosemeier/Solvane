//! Spells the world carries out (the fight only casts them, like a
//! resurrection or a portal): Call of the Hero, Summon Remains and Pick
//! Locks. And staying hidden (Hide, Camouflage, Master Tracking): mobs do
//! not notice a hidden player; an attack, a cast, a fight or a run ends it
//! (`world.json` `utility_tags`).

use super::{flat, Event, Host, Refused};
use crate::intent::PlayerId;
use solvane_rules::data::Effects;
use solvane_rules::{FightEvent, UnitId};

/// Status ids or tags that hide a player from mobs.
pub const HIDING: [&str; 3] = ["stealth", "hidden", "camouflage"];

/// How much faster than a walk a hidden player may go before it shows.
const WALK_SLACK: f32 = 1.15;

/// Where a called ally lands: this far in front of the caller.
const CALLED_M: f32 = 1.5;

fn hides(fx: &Effects) -> bool {
    fx.statuses
        .iter()
        .any(|s| HIDING.iter().any(|h| s.id == *h || s.tags.iter().any(|t| t == h)))
}

impl Host {
    /// Hidden from mobs (Hide, Camouflage).
    pub fn hidden(&self, unit: UnitId) -> bool {
        HIDING.iter().any(|t| self.fight.has_tag(unit, t))
    }

    /// Before a spell the world carries out is cast: whether it has
    /// anything to do, so the mana is not spent on nothing.
    pub(super) fn world_spell_check(&self, who: PlayerId, fx: &Effects) -> Result<(), Refused> {
        if fx.call_ally && self.called_ally(who).is_none() {
            return Err(Refused::NoAlly);
        }
        if let Some(range) = fx.summon_remains {
            if self.remains_for(who, range).is_none() {
                return Err(Refused::NoRemains);
            }
        }
        if fx.pick_lock && self.lock_near(who).is_none() {
            return Err(Refused::NoLock);
        }
        Ok(())
    }

    /// The party member `who` has targeted, standing, anywhere in this world.
    fn called_ally(&self, who: PlayerId) -> Option<PlayerId> {
        let me = self.players.get(&who)?;
        let t = self.fight.unit(me.unit).target()?;
        let ally = self.player_of(t).filter(|a| *a != who)?;
        self.players[&ally].dead_since.is_none().then_some(ally)
    }

    /// Whose gravestone Summon Remains brings: the target's, else one's own,
    /// else the nearest within `range` metres (not a body still lying there).
    fn remains_for(&self, who: PlayerId, range: f32) -> Option<PlayerId> {
        let me = self.players.get(&who)?;
        let target = self.fight.unit(me.unit).target().and_then(|t| self.player_of(t));
        let stone = |w: &PlayerId| {
            let p = &self.players[w];
            p.kit
                .gravestone
                .as_ref()
                .filter(|s| p.dead_since.is_none() && s.world == self.world)
                .map(|s| flat(s.feet, me.feet))
                .filter(|d| *d <= range)
        };
        let mut all: Vec<(PlayerId, f32)> = self
            .players
            .keys()
            .filter_map(|w| Some((*w, stone(w)?)))
            .collect();
        all.sort_by(|a, b| a.1.total_cmp(&b.1));
        [target, Some(who)]
            .into_iter()
            .flatten()
            .find(|w| all.iter().any(|(a, _)| a == w))
            .or_else(|| all.first().map(|(w, _)| *w))
    }

    /// A spell the world carries out went off.
    pub(super) fn world_spell_event(&mut self, e: &FightEvent) {
        let FightEvent::Used { unit, ability, .. } = e else {
            return;
        };
        let Some(by) = self.player_of(*unit) else {
            return;
        };
        let Some(fx) = (self.fight.unit(*unit).sheet().abilities.iter())
            .find(|a| a.id == *ability)
            .map(|a| a.effects.clone())
        else {
            return;
        };
        let me = &self.players[&by];
        let (feet, yaw) = (me.feet, me.yaw_deg);
        if fx.call_ally {
            if let Some(ally) = self.called_ally(by) {
                let (s, c) = yaw.to_radians().sin_cos();
                let to = [feet[0] + s * CALLED_M, feet[1], feet[2] + c * CALLED_M];
                self.put_player(ally, to, (yaw + 180.0).rem_euclid(360.0));
                self.emit(Event::PutAt { who: ally, to });
                self.emit(Event::Called { who: ally, by });
            }
        }
        if let Some(range) = fx.summon_remains {
            if let Some(owner) = self.remains_for(by, range) {
                if let Some(s) = self.players.get_mut(&owner).and_then(|p| p.kit.gravestone.as_mut()) {
                    s.feet = feet;
                    self.emit(Event::RemainsSummoned { who: owner, by, at: feet });
                }
            }
        }
        if fx.pick_lock {
            if let Some(id) = self.lock_near(by) {
                self.pick_lock(by, id);
            }
        }
    }

    /// A hidden player shows when they attack, cast or are drawn into a fight.
    pub(super) fn break_hiding(&mut self, e: &FightEvent) {
        let unit = match e {
            FightEvent::Swing { unit, .. } | FightEvent::Engaged { unit } => *unit,
            FightEvent::CastStarted { unit, ability, .. } | FightEvent::Used { unit, ability, .. } => {
                let gives = (self.fight.unit(*unit).sheet().abilities.iter())
                    .find(|a| a.id == *ability)
                    .is_some_and(|a| hides(&a.effects));
                if gives {
                    return;
                }
                *unit
            }
            _ => return,
        };
        if self.player_of(unit).is_some() && self.hidden(unit) {
            self.fight.end_tagged(unit, &HIDING);
        }
    }

    /// Running (faster than a walk) shows a hidden player.
    pub(super) fn hiding_tick(&mut self) {
        let walk = self.speeds.walk_mps * WALK_SLACK;
        let shown: Vec<UnitId> = self
            .players
            .values()
            .filter(|p| p.speed_mps > walk && self.hidden(p.unit))
            .map(|p| p.unit)
            .collect();
        if shown.is_empty() {
            return;
        }
        for unit in shown {
            self.fight.end_tagged(unit, &HIDING);
        }
        self.drain_fight();
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kit, Mechanism, OpenGround, TICK_HZ};
    use super::*;
    use crate::intent::{Cheat, Intent};
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap())
    }

    fn host() -> Host {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        h.set_world("Veridia@Ava");
        h
    }

    /// Uses `ability` and lets the cast run out.
    fn cast(h: &mut Host, who: PlayerId, ability: &str) {
        h.take_events();
        h.apply_intent(who, Intent::UseAbility(ability.into()));
        for _ in 0..(6.0 * TICK_HZ) as usize {
            h.tick();
        }
    }

    fn refused(h: &mut Host, why: Refused) -> bool {
        h.take_events()
            .iter()
            .any(|e| matches!(e.event, Event::Refused { why: w, .. } if w == why))
    }

    #[test]
    fn call_of_the_hero_brings_the_targeted_friend_from_afar() {
        let mut h = host();
        let mage = h.join_as("Ava", Kit::new("magician", "human", 44), [0.; 3], 0.).unwrap();
        let friend = h.join_as("Bo", Kit::new("warrior", "human", 44), [800., 0., 300.], 0.).unwrap();
        cast(&mut h, mage, "call_of_the_hero");
        assert!(refused(&mut h, Refused::NoAlly), "nobody targeted: no mana spent");
        let unit = h.player(friend).unwrap().unit;
        h.apply_intent(mage, Intent::Target(Some(unit as u32)));
        cast(&mut h, mage, "call_of_the_hero");
        let at = h.player(friend).unwrap().feet;
        assert!(flat(at, [0.; 3]) < 2.0, "called to the mage's side: {at:?}");
    }

    #[test]
    fn summon_remains_brings_a_friends_gravestone_to_the_necromancer() {
        let mut h = host();
        let necro = h.join_as("Ava", Kit::new("necromancer", "human", 42), [0.; 3], 0.).unwrap();
        let friend = h.join_as("Bo", Kit::new("warrior", "human", 42), [300., 0., 0.], 0.).unwrap();
        cast(&mut h, necro, "summon_remains");
        assert!(refused(&mut h, Refused::NoRemains));
        h.set_home(friend, [600., 0., 0.]);
        h.apply_intent(friend, Intent::Cheat(Cheat::Die));
        h.apply_intent(friend, Intent::Release);
        cast(&mut h, necro, "summon_remains");
        let stone = h.player(friend).unwrap().kit.gravestone.clone().expect("the stone stays");
        assert!(flat(stone.feet, [0.; 3]) < 0.5, "at the necromancer's feet: {:?}", stone.feet);
    }

    #[test]
    fn pick_locks_opens_a_keyed_door_without_the_key() {
        let mut h = host();
        let rogue = h.join_as("Ava", Kit::new("rogue", "human", 16), [0., 0., -1.], 0.).unwrap();
        cast(&mut h, rogue, "pick_locks");
        assert!(refused(&mut h, Refused::NoLock));
        h.install_mechanism(Mechanism::keyed("vault", [0.; 3], 0., 3., 3., "brass")).unwrap();
        cast(&mut h, rogue, "pick_locks");
        assert!(h.mechanism_open("vault"));
    }

    #[test]
    fn a_hidden_ranger_walks_past_a_mob_until_running_shows_them() {
        let mut h = host();
        let me = h.join_as("Ava", Kit::new("ranger", "human", 12), [0.; 3], 0.).unwrap();
        let unit = h.player(me).unwrap().unit;
        let gnoll = h.spawn_mob("redjaw_scout", 12, [0., 0., 40.], 180., 0, 0).unwrap();
        cast(&mut h, me, "master_tracking");
        assert!(h.hidden(unit));
        h.put_player(me, [0., 0., 37.], 0.);
        h.tick();
        assert!(!h.fight().unit(gnoll).engaged(), "unseen while hidden");
        h.player_mut_for_test(me).speed_mps = h.speeds().run_mps;
        h.tick();
        assert!(!h.hidden(unit), "running shows them");
        h.tick();
        assert!(h.fight().unit(gnoll).engaged());
    }
}
