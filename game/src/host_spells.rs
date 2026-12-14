//! Spells the world carries out (the fight only casts them, like a
//! resurrection or a portal): Call of the Hero, Summon Remains, Pick Locks,
//! Gate and Translocate. And staying unseen (Hide, Camouflage, Invisibility,
//! Shroud of the Grave): mobs do not notice a hidden player; an attack, a
//! cast or a fight ends it, and a run ends hiding but not invisibility
//! (`world.json` `utility_tags`). Which class utilities a player can cast
//! is [`utility_works`].

use super::{flat, Event, Host, Refused};
use crate::intent::PlayerId;
use solvane_rules::data::{Effects, UtilityDef};
use solvane_rules::{FightEvent, UnitId};

/// Status ids or tags that hide a player from every mob.
pub const HIDING: [&str; 4] = ["stealth", "hidden", "camouflage", "invisible"];

/// Hides a player from undead mobs only (Hallowed Veil, Shroud of the Grave).
pub const UNSEEN_BY_DEAD: &str = "invisible_undead";

/// Hiding that a run ends (invisibility holds at any speed).
const RUN_SHOWS: [&str; 3] = ["stealth", "hidden", "camouflage"];

/// Every tag that hides, for ending them all at once.
const ALL_HIDING: [&str; 5] = ["stealth", "hidden", "camouflage", "invisible", UNSEEN_BY_DEAD];

/// The `world.json` utility tags the game carries out. A buff utility whose
/// tags are all here (run speed needs none) is castable; the rest stay off
/// the sheet until the game has what they act on (falls, traps, sight of
/// the unseen, sizes, looks).
pub const WORKING_TAGS: [&str; 7] = [
    "buff",
    "invisible",
    "invisible_undead",
    "hidden",
    "camouflage",
    "water_breathing",
    "light",
];

/// Whether the game carries a class utility out, so a player can cast it.
pub fn utility_works(ut: &UtilityDef) -> bool {
    match ut.kind.as_str() {
        "summon_food" => true,
        "travel" => ut.uses.as_deref() == Some("bind"),
        "buff" => ut
            .status
            .as_ref()
            .is_some_and(|s| s.tags.iter().all(|t| WORKING_TAGS.contains(&t.as_str()))),
        _ => false,
    }
}

/// How much faster than a walk a hidden player may go before it shows.
const WALK_SLACK: f32 = 1.15;

/// Where a called ally lands: this far in front of the caller.
const CALLED_M: f32 = 1.5;

fn hides(fx: &Effects) -> bool {
    fx.statuses
        .iter()
        .any(|s| ALL_HIDING.iter().any(|h| s.id == *h || s.tags.iter().any(|t| t == h)))
}

impl Host {
    /// Hidden from every mob (Hide, Camouflage, Invisibility).
    pub fn hidden(&self, unit: UnitId) -> bool {
        HIDING.iter().any(|t| self.fight.has_tag(unit, t))
    }

    /// `unit` is hidden from the mob `from`: from all, or from the undead
    /// while unseen by the dead.
    pub fn hidden_from(&self, unit: UnitId, from: UnitId) -> bool {
        self.hidden(unit)
            || (self.fight.has_tag(unit, UNSEEN_BY_DEAD) && self.fight.has_tag(from, "undead"))
    }

    fn any_hiding(&self, unit: UnitId) -> bool {
        self.hidden(unit) || self.fight.has_tag(unit, UNSEEN_BY_DEAD)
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
        if fx.bind_travel {
            if let FightEvent::Used { target, .. } = e {
                if let Some(sent) = self.player_of(*target) {
                    self.send_home(sent, by);
                }
            }
        }
    }

    /// Gate, Translocate: `who` goes to their own bind point.
    fn send_home(&mut self, who: PlayerId, by: PlayerId) {
        let Some(p) = self.players.get(&who) else {
            return;
        };
        if p.dead_since.is_some() {
            return;
        }
        let (to, yaw) = (p.home, p.yaw_deg);
        self.put_player(who, to, yaw);
        self.emit(Event::PutAt { who, to });
        self.emit(Event::SentHome { who, by });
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
        if self.player_of(unit).is_some() && self.any_hiding(unit) {
            self.fight.end_tagged(unit, &ALL_HIDING);
        }
    }

    /// Running (faster than a walk) shows a hidden player.
    pub(super) fn hiding_tick(&mut self) {
        let walk = self.speeds.walk_mps * WALK_SLACK;
        let shown: Vec<UnitId> = self
            .players
            .values()
            .filter(|p| p.speed_mps > walk)
            .filter(|p| RUN_SHOWS.iter().any(|t| self.fight.has_tag(p.unit, t)))
            .map(|p| p.unit)
            .collect();
        if shown.is_empty() {
            return;
        }
        for unit in shown {
            self.fight.end_tagged(unit, &RUN_SHOWS);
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

    fn has(h: &Host, who: PlayerId, id: &str) -> bool {
        let unit = h.player(who).unwrap().unit;
        (h.fight().unit(unit).sheet().abilities.iter()).any(|a| a.id == id)
    }

    #[test]
    fn class_utilities_the_game_carries_out_are_on_the_sheet() {
        let mut h = host();
        let wiz = h.join_as("Ava", Kit::new("wizard", "human", 20), [0.; 3], 0.).unwrap();
        for id in ["gate", "invisibility", "translocate"] {
            assert!(has(&h, wiz, id), "{id} castable");
        }
        // Nothing in the game acts on floating, seeing the unseen or a scout eye yet.
        for id in ["levitate", "see_invisible", "eye_of_the_spire"] {
            assert!(!has(&h, wiz, id), "{id} stays off");
        }
        let rogue = h.join_as("Bo", Kit::new("rogue", "human", 20), [9.; 3], 0.).unwrap();
        let unit = h.player(rogue).unwrap().unit;
        let hides = (h.fight().unit(unit).sheet().abilities.iter()).filter(|a| a.id == "hide");
        assert_eq!(hides.count(), 1, "the Rogue's Hide is its ability, not a second one");
    }

    #[test]
    fn spirit_of_the_wolf_speeds_the_party_out_of_a_fight() {
        let mut h = host();
        let me = h.join_as("Ava", Kit::new("shaman", "human", 12), [0.; 3], 0.).unwrap();
        let unit = h.player(me).unwrap().unit;
        let before = h.fight().speed(unit);
        cast(&mut h, me, "spirit_of_the_wolf");
        assert!(h.fight().speed(unit) > before * 1.4, "+45% run speed");
    }

    #[test]
    fn invisibility_holds_at_a_run_and_shroud_hides_only_from_the_dead() {
        let mut h = host();
        let me = h.join_as("Ava", Kit::new("wizard", "human", 14), [0.; 3], 0.).unwrap();
        let unit = h.player(me).unwrap().unit;
        let gnoll = h.spawn_mob("redjaw_scout", 12, [0., 0., 40.], 180., 0, 0).unwrap();
        cast(&mut h, me, "invisibility");
        h.put_player(me, [0., 0., 37.], 0.);
        h.player_mut_for_test(me).speed_mps = h.speeds().run_mps;
        h.tick();
        assert!(h.hidden(unit), "a run does not end invisibility");
        assert!(!h.fight().unit(gnoll).engaged(), "unseen");

        let mut h = host();
        let sk = h.join_as("Ava", Kit::new("shadowknight", "human", 14), [0.; 3], 0.).unwrap();
        let unit = h.player(sk).unwrap().unit;
        let bones = h.spawn_mob("ivory_skeleton", 12, [0., 0., 40.], 180., 0, 0).unwrap();
        let gnoll = h.spawn_mob("redjaw_scout", 12, [40., 0., 0.], 270., 1, 0).unwrap();
        cast(&mut h, sk, "shroud_of_the_grave");
        assert!(h.hidden_from(unit, bones) && !h.hidden_from(unit, gnoll));
    }

    #[test]
    fn gate_takes_the_caster_home_and_translocate_sends_a_friend() {
        let mut h = host();
        let wiz = h.join_as("Ava", Kit::new("wizard", "human", 20), [500., 0., 0.], 0.).unwrap();
        let friend = h.join_as("Bo", Kit::new("warrior", "human", 20), [503., 0., 0.], 0.).unwrap();
        h.set_home(wiz, [0., 0., 0.]);
        h.set_home(friend, [-40., 0., 10.]);
        let unit = h.player(friend).unwrap().unit;
        h.apply_intent(wiz, Intent::Target(Some(unit as u32)));
        cast(&mut h, wiz, "translocate");
        assert!(flat(h.player(friend).unwrap().feet, [-40., 0., 10.]) < 0.5, "sent home");
        cast(&mut h, wiz, "gate");
        assert!(flat(h.player(wiz).unwrap().feet, [0.; 3]) < 0.5, "the wizard is home");
    }

    #[test]
    fn enduring_breath_keeps_a_diver_breathing() {
        let mut h = host();
        let me = h.join_as("Ava", Kit::new("shaman", "human", 14), [0.; 3], 0.).unwrap();
        cast(&mut h, me, "enduring_breath");
        let p = h.player_mut_for_test(me);
        p.swim.swimming = true;
        p.swim.under = true;
        for _ in 0..TICK_HZ as usize {
            h.tick();
        }
        assert_eq!(h.player(me).unwrap().swim.breath_used_s, 0.0);
    }
}
