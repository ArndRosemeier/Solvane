//! Spells the world carries out (the fight only casts them, like a
//! resurrection or a portal): Call of the Hero, Summon Remains, Pick Locks,
//! Gate and Translocate. And staying unseen (Hide, Camouflage, Invisibility,
//! Shroud of the Grave): mobs do not notice a hidden player; an attack, a
//! cast, a fight or an interaction (a chest, a door, a talk, a trade) ends
//! it, and a run ends hiding but not invisibility
//! (`world.json` `utility_tags`). Which class utilities a player can cast
//! is [`utility_works`].

use super::{Event, Host, Refused};
use crate::intent::{Intent, PlayerId};
use solvane_base::flat;
use solvane_rules::data::{Effects, Rarity, StatusDef};
use solvane_rules::inventory::{ItemOp, Thing};
use solvane_rules::{FightEvent, UnitId};

impl super::Avatar {
    /// Equipment temporarily covers spell illusions. The spell clock keeps
    /// running underneath and neither can overwrite the character's race.
    /// Worn order breaks ties, including two rings. This is derived on both
    /// sides from the replicated gear, including after a save or reconnect.
    pub fn disguise<'a>(&'a self, rules: &'a solvane_rules::Rules) -> Option<&'a str> {
        self.inventory
            .worn_iter()
            .find_map(|w| rules.item_aspect(w.intact(rules)?)?.disguise.as_deref())
            .or(self.kit.illusion.as_deref())
    }
}

/// Status ids or tags that hide a player from every mob.
pub const HIDING: [&str; 4] = ["stealth", "hidden", "camouflage", "invisible"];

/// Hides a player from undead mobs only (Hallowed Veil, Shroud of the Grave).
pub const UNSEEN_BY_DEAD: &str = "invisible_undead";

/// Hiding that a run ends (invisibility holds at any speed).
const RUN_SHOWS: [&str; 3] = ["stealth", "hidden", "camouflage"];

/// Every tag that hides, for ending them all at once.
const ALL_HIDING: [&str; 5] = ["stealth", "hidden", "camouflage", "invisible", UNSEEN_BY_DEAD];

/// Whether the game carries a class utility out (the list is in the rules).
pub use solvane_rules::utility_spells::castable as utility_works;

/// How much faster than a walk a hidden player may go before it shows.
const WALK_SLACK: f32 = 1.15;

/// Where a called ally lands: this far in front of the caller.
const CALLED_M: f32 = 1.5;
/// How far in front of the caster Summon Remains sets the gravestone (m).
const REMAINS_M: f32 = 1.6;

/// Whether `intent` deals with the world or a person: a chest, a lever, a
/// door, a corpse, a talk, a trade, a service, the home stone. One the host
/// carries out shows a hidden player, as an attack or a cast does.
pub(super) fn interacts(intent: &Intent) -> bool {
    use super::ExchangeOp;
    match intent {
        Intent::Interact(_)
        | Intent::Try { .. }
        | Intent::LootCache { .. }
        | Intent::PickUp { .. }
        | Intent::OpenDoor(_)
        | Intent::Loot { .. }
        | Intent::Hail { .. }
        | Intent::Ask { .. }
        | Intent::Converse { .. }
        | Intent::AcceptQuest(_)
        | Intent::Trade(_)
        | Intent::Service(_)
        | Intent::HomeStone
        | Intent::StepIntoPicture(_) => true,
        // Starting or taking up a trade with another player; what follows
        // happens to one who already shows.
        Intent::Exchange(op) => matches!(op, ExchangeOp::Ask { .. } | ExchangeOp::Answer { accept: true }),
        _ => false,
    }
}

/// How a status hides whom it is on: what the host holds it to, and what
/// the player is told of it (`spell_text::hiding_ends`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hiding {
    /// Only the undead are fooled.
    pub from_dead_only: bool,
    /// Anything faster than a walk ends it.
    pub run_ends: bool,
}

/// How `s` hides whom it is on, if it does.
pub fn hiding(s: &StatusDef) -> Option<Hiding> {
    let is = |h: &&str| s.id == **h || s.tags.iter().any(|t| t == *h);
    ALL_HIDING.iter().any(|h| is(h)).then(|| Hiding {
        from_dead_only: !HIDING.iter().any(|h| is(h)),
        run_ends: RUN_SHOWS.iter().any(|h| is(h)),
    })
}

fn hides(fx: &Effects) -> bool {
    fx.statuses.iter().any(|s| hiding(s).is_some())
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
        if let Some(rarity) = fx.conjure_weapon {
            let to = self.armed(who);
            let item = self.conjured_for(who, to, rarity).map_err(|e| {
                crate::glog!("solvane: conjuring a weapon: {e}");
                Refused::CantNow
            })?;
            let mut bags = self.players[&to].inventory.clone();
            let take = ItemOp::Take { thing: Thing::Gear(Box::new(item)), count: 1 };
            if bags.apply(self.rules, take).is_err() {
                return Err(Refused::BagsFull);
            }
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
                .map(|s| flat::dist(s.feet, me.feet))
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
        let Some(ab) = self.fight.unit(*unit).ability(ability).cloned() else {
            return;
        };
        let fx = &ab.effects;
        let me = &self.players[&by];
        let (feet, yaw) = (me.feet, me.yaw_deg);
        // Only place the new arrivals. Older summons may already be in combat.
        let train = matches!(fx.appearance(), Some(solvane_rules::data::Pastime::Train { .. }));
        if fx.summon.is_some() || train {
            let arrivals: Vec<_> = self.fight.pets_of(*unit).filter(|&id| {
                let pet = self.fight.unit(id);
                (train && pet.minion()) || (fx.summon.is_some() && pet.pet_kind() == fx.summon.as_deref())
            }).collect();
            for pet in arrivals {
                let place = self.pet_side(me, pet);
                self.fight.set_pos(pet, place);
            }
        }
        if fx.call_ally {
            if let Some(ally) = self.called_ally(by) {
                let to = flat::ahead(feet, yaw, CALLED_M);
                self.put_player(ally, to, (yaw + 180.0).rem_euclid(360.0));
                self.emit(Event::PutAt { who: ally, to });
                self.emit(Event::Called { who: ally, by });
            }
        }
        if let Some(range) = fx.summon_remains {
            if let Some(owner) = self.remains_for(by, range) {
                // In front of the necromancer, where it can be seen and
                // reached, not inside the caster's body.
                let at = flat::ahead(feet, yaw, REMAINS_M);
                if let Some(s) = self.players.get_mut(&owner).and_then(|p| p.kit.gravestone.as_mut()) {
                    s.feet = at;
                    self.emit(Event::RemainsSummoned { who: owner, by, at });
                }
            }
        }
        if fx.pick_lock {
            if let Some(id) = self.lock_near(by) {
                self.pick_lock(by, id);
            }
        }
        if let Some(rarity) = fx.conjure_weapon {
            let to = self.armed(by);
            match self.conjured_for(by, to, rarity) {
                Ok(item) => {
                    let name = item.name.clone();
                    let take = ItemOp::Take { thing: Thing::Gear(Box::new(item)), count: 1 };
                    let ok = (self.players.get_mut(&to))
                        .is_some_and(|p| p.inventory.apply(self.rules, take).is_ok());
                    if ok {
                        self.emit(Event::Conjured { who: to, by, item: name });
                    } else {
                        self.emit(Event::Refused { who: by, why: Refused::BagsFull });
                    }
                }
                Err(e) => crate::glog!("solvane: no conjured weapon: {e}"),
            }
        }
        if fx.illusion {
            if let Some(people) = self.illusion_aims.remove(&by) {
                if let Some(p) = self.players.get_mut(&by) {
                    p.kit.illusion = Some(people.clone());
                }
                self.emit(Event::Illusion {
                    who: by,
                    people: Some(people),
                });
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

    /// Who Conjure Armaments arms: the party member `who` targets, else
    /// `who` themselves.
    fn armed(&self, who: PlayerId) -> PlayerId {
        let me = &self.players[&who];
        (self.fight.unit(me.unit).target())
            .and_then(|t| self.player_of(t))
            .filter(|p| self.players[p].dead_since.is_none())
            .unwrap_or(who)
    }

    /// The weapon `by` conjures for `to`: `to`'s style at `by`'s level.
    fn conjured_for(
        &self,
        by: PlayerId,
        to: PlayerId,
        rarity: Rarity,
    ) -> Result<solvane_rules::loot::Item, solvane_rules::load::LoadError> {
        let (caster, holder) = (&self.players[&by], &self.players[&to]);
        let seed = self.tick_count() ^ (holder.unit as u64) << 20;
        let source = solvane_rules::LootSource::Conjured {
            class: &holder.kit.class,
            ilvl: caster.kit.level,
            rarity,
        };
        self.rules.loot(&source, seed)?.one()
    }

    /// An illusion ends with its status: the player looks like themselves.
    pub(super) fn illusion_tick(&mut self) {
        let over: Vec<PlayerId> = (self.players.iter())
            .filter(|(_, p)| p.kit.illusion.is_some() && !self.fight.has_tag(p.unit, "illusion"))
            .map(|(w, _)| *w)
            .collect();
        for who in over {
            if let Some(p) = self.players.get_mut(&who) {
                p.kit.illusion = None;
            }
            self.illusion_aims.remove(&who);
            self.emit(Event::Illusion { who, people: None });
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
                let keeps_hidden = self.fight.unit(*unit).ability(ability)
                    .is_some_and(|a| a.effects.preserve_stealth || hides(&a.effects));
                if keeps_hidden {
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

    /// After an interaction (see [`interacts`]): unless the host turned it
    /// down, every kind of hiding on `who` ends.
    pub(super) fn shown_by_interaction(&mut self, who: PlayerId, unit: UnitId, seen: usize) {
        let refused = self.journal.fresh().get(seen..).unwrap_or(&[]).iter().any(|s| s.event.refuses(who));
        if refused || !self.any_hiding(unit) {
            return;
        }
        self.fight.end_tagged(unit, &ALL_HIDING);
        self.drain_fight();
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
    
    
    

    use solvane_rules::test_rules as rules;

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
        assert!(
            flat::dist(at, [0.; 3]) < 2.0,
            "called to the mage's side: {at:?}"
        );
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
        // Before the necromancer (who faces +z), clear of the caster's body.
        let d = flat::dist(stone.feet, [0.; 3]);
        assert!(
            (1.0..2.5).contains(&d) && stone.feet[2] > 1.0,
            "in front of the necromancer: {:?}",
            stone.feet
        );
    }

    #[test]
    fn pick_locks_opens_a_locked_door_but_none_of_a_lever_or_a_boss() {
        let mut h = host();
        let rogue = h.join_as("Ava", Kit::new("rogue", "human", 16), [0., 0., -1.], 0.).unwrap();
        cast(&mut h, rogue, "pick_locks");
        assert!(refused(&mut h, Refused::NoLock));
        let far = [50., 0., 0.];
        let door = |id: &str, x: f32, key: &str| Mechanism::progress_door(id, [x, 0., 0.], 0., 3., 3., key, key);
        // Nobody can find the third key: a boss has it.
        for m in [
            door("vault", 0., "signet"),
            door("sluice", 20., "wheel"),
            door("armoury", 40., "chief's key"),
            Mechanism::key_source("signet", far, "Take signet", "signet"),
            Mechanism::key_source("wheel", far, "Turn wheel", "wheel").pulled(),
        ] {
            h.install_mechanism(m).unwrap();
        }
        for (id, x, opens) in [("vault", 0., true), ("sluice", 20., false), ("armoury", 40., false)] {
            h.put_player(rogue, [x, 0., -1.], 0.);
            h.take_events();
            cast(&mut h, rogue, "pick_locks");
            assert_eq!(h.mechanism_open(id), opens, "{id}");
            assert_ne!(refused(&mut h, Refused::NoLock), opens, "{id}");
        }
        assert!(!h.mechanism_open("signet"), "the key is still there to be found");
    }

    #[test]
    fn a_rogue_can_prepare_knifes_edge_without_showing() {
        let mut h = host();
        let rogue = h.join_as("Ava", Kit::new("rogue", "human", 9), [0.; 3], 0.).unwrap();
        let unit = h.player(rogue).unwrap().unit;
        cast(&mut h, rogue, "hide");
        assert!(h.hidden(unit));
        cast(&mut h, rogue, "knifes_edge");
        assert!(h.fight().has_tag(unit, "knifes_edge"));
        assert!(h.hidden(unit));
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

    /// Every spell of every class that hides says how it is lost, and the
    /// host keeps to it: a walk never ends it, a run only where it says so.
    #[test]
    fn hiding_ends_at_a_run_only_where_its_words_say_so() {
        let r = rules();
        let mut told = std::collections::BTreeSet::new();
        for class in r.classes.keys() {
            for ab in r.class_spells(class) {
                let Some((s, how)) = ab.effects.statuses.iter().find_map(|s| Some((s, hiding(s)?))) else {
                    continue;
                };
                let words = crate::spell_text::ability_details(r, ab, None).lines.join(". ");
                assert!(words.contains(&crate::spell_text::hiding_ends(how, "the Walk key")), "{}: {words}", ab.id);
                assert_eq!(words.contains("when you run"), how.run_ends, "{}: {words}", ab.id);
                if !told.insert(s.id.clone()) {
                    continue;
                }
                let mut h = host();
                let me = h.join_as("Ava", Kit::new("wizard", "human", 20), [0.; 3], 0.).unwrap();
                let unit = h.player(me).unwrap().unit;
                h.fight.give_status(unit, s);
                for (mps, holds) in [(h.speeds().walk_mps, true), (h.speeds().run_mps, !how.run_ends)] {
                    h.player_mut_for_test(me).speed_mps = mps;
                    h.tick();
                    assert_eq!(h.any_hiding(unit), holds, "{} at {mps} m/s", ab.id);
                }
            }
        }
        assert!(told.len() >= 6, "{told:?}");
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
    fn phase_veil_drops_the_wizard_out_of_a_fight_and_keeps_them_unseen() {
        let mut h = host();
        let me = h.join_as("Ava", Kit::new("wizard", "human", 24), [0., 0., 37.], 0.).unwrap();
        let unit = h.player(me).unwrap().unit;
        let gnoll = h.spawn_mob("redjaw_scout", 22, [0., 0., 40.], 180., 0, 0).unwrap();
        h.tick();
        assert!(h.fight().unit(gnoll).engaged(), "the gnoll goes for the wizard");
        cast(&mut h, me, "phase_veil");
        assert!(h.hidden(unit), "unseen");
        assert_eq!(h.fight().unit(gnoll).threat_on(unit), 0.0, "forgotten");
        h.player_mut_for_test(me).speed_mps = h.speeds().run_mps;
        for _ in 0..(4.0 * TICK_HZ) as usize {
            h.tick();
        }
        assert!(h.hidden(unit), "still unseen at a run");
        assert_ne!(h.fight().unit(gnoll).target(), Some(unit), "the gnoll does not find them again");
    }

    #[test]
    fn a_click_on_the_buff_ends_invisibility() {
        let mut h = host();
        let me = h.join_as("Ava", Kit::new("wizard", "human", 14), [0.; 3], 0.).unwrap();
        let unit = h.player(me).unwrap().unit;
        cast(&mut h, me, "invisibility");
        assert!(h.hidden(unit));
        h.apply_intent(me, Intent::CancelBuff("invisibility".into()));
        assert!(!h.hidden(unit), "seen again");
        assert!(h.take_events().iter().any(|e| matches!(
            &e.event,
            Event::Fight(FightEvent::StatusOff { status, .. }) if status == "invisibility"
        )));
    }

    #[test]
    fn opening_a_chest_or_talking_shows_the_invisible_and_the_hidden() {
        let gold = || Thing::Goods(solvane_rules::inventory::Goods {
            id: "gold".into(), name: "gold".into(), kind: "quest".into(), value: 0, weight: 0.,
        });
        for (class, level, ability) in [("wizard", 14, "invisibility"), ("rogue", 20, "hide")] {
            let mut h = host();
            let me = h.join_as("Ava", Kit::new(class, "human", level), [0.; 3], 0.).unwrap();
            let unit = h.player(me).unwrap().unit;
            h.install_mechanism(Mechanism::chest("far", [30., 0., 0.], gold())).unwrap();
            h.install_mechanism(Mechanism::chest("box", [1., 0., 0.], gold())).unwrap();
            cast(&mut h, me, ability);
            assert!(h.hidden(unit), "{ability}: unseen");
            h.apply_intent(me, Intent::Interact("far".into()));
            h.apply_intent(me, Intent::Hail { person: "nobody".into() });
            assert!(h.hidden(unit), "{ability}: what the host turns down shows nobody");
            h.apply_intent(me, Intent::Interact("box".into()));
            assert!(!h.hidden(unit), "{ability}: opening the chest shows them");
        }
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
        assert!(
            flat::dist(h.player(friend).unwrap().feet, [-40., 0., 10.]) < 0.5,
            "sent home"
        );
        cast(&mut h, wiz, "gate");
        assert!(
            flat::dist(h.player(wiz).unwrap().feet, [0.; 3]) < 0.5,
            "the wizard is home"
        );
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

    #[test]
    fn worn_disguise_covers_a_spell_until_removed_or_broken() {
        use solvane_rules::inventory::Loc;
        let mut h = host();
        let me = h
            .join_as("Ava", Kit::new("enchanter", "human", 34), [0.; 3], 0.)
            .unwrap();
        let p = h.players.get_mut(&me).unwrap();
        let mut ring = rules()
            .loot(&solvane_rules::LootSource::Exact(&solvane_rules::ItemSpec {
                    base: "band".into(),
                    craft: None,
                    rarity: Rarity::Uncommon,
                    ilvl: 5,
                    region: None,
                    lineage: None,
                    quality: None,
                    crafted: false,
                    class: None,
                }), 42).and_then(|d| d.one())
            .unwrap();
        ring.aspect = Some("halfling_disguise".into());
        let id = p
            .inventory
            .apply(
                rules(),
                ItemOp::Take {
                    thing: Thing::Gear(Box::new(ring)),
                    count: 1,
                },
            )
            .unwrap()
            .added
            .unwrap();
        assert_eq!(p.disguise(rules()), None);
        let equip = |p: &mut super::super::Avatar| {
            let from = p.inventory.find(id).unwrap();
            p.inventory.apply(rules(), ItemOp::Equip { from }).unwrap();
            let Loc::Worn(slot) = p.inventory.find(id).unwrap() else {
                panic!("ring")
            };
            assert_eq!(p.disguise(rules()), Some("halfling"));
            slot
        };
        p.kit.illusion = Some("orc".into());
        let slot = equip(p);
        p.inventory
            .apply(rules(), ItemOp::Unequip { slot })
            .unwrap();
        assert_eq!(p.disguise(rules()), Some("orc"));
        let slot = equip(p);
        p.kit.illusion = None;
        assert_eq!(p.disguise(rules()), Some("halfling"));
        p.inventory.set_durability(Loc::Worn(slot), 0.);
        assert_eq!(p.disguise(rules()), None);
        assert_eq!(p.kit.race, "human");
    }

    #[test]
    fn racial_illusion_shows_a_people_to_the_factions_until_it_fades() {
        let mut h = host();
        let me = h.join_as("Ava", Kit::new("enchanter", "human", 34), [0.; 3], 0.).unwrap();
        let unit = h.player(me).unwrap().unit;
        let own = h.standing_of(me, "iron_tusk_clans");
        cast(&mut h, me, "racial_illusion");
        assert!(refused(&mut h, Refused::ChooseLook), "a people first");
        h.apply_intent(me, Intent::Illusion { ability: "racial_illusion".into(), people: "kobold".into() });
        assert!(refused(&mut h, Refused::UnknownPeople));
        h.apply_intent(me, Intent::Illusion { ability: "racial_illusion".into(), people: "orc".into() });
        for _ in 0..(3.0 * TICK_HZ) as usize {
            h.tick();
        }
        assert_eq!(h.player(me).unwrap().kit.illusion.as_deref(), Some("orc"));
        assert!(own < -1000.0 && h.standing_of(me, "iron_tusk_clans") > 700.0, "the clans see an orc");
        // Alliance: a poor standing rises, but never past Indifferent by itself.
        let elves = h.standing_of(me, "shadow_houses_of_nyx_vael");
        assert!(elves <= 99.0);
        h.fight.end_tagged(unit, &["illusion"]);
        h.tick();
        assert_eq!(h.player(me).unwrap().kit.illusion, None);
        assert_eq!(h.standing_of(me, "iron_tusk_clans"), own);
    }

    #[test]
    fn conjure_armaments_arms_a_friend_with_a_weapon_that_never_leaves_them() {
        let mut h = host();
        let mage = h.join_as("Ava", Kit::new("magician", "human", 20), [0.; 3], 0.).unwrap();
        let friend = h.join_as("Bo", Kit::new("warrior", "human", 20), [4., 0., 0.], 0.).unwrap();
        let unit = h.player(friend).unwrap().unit;
        h.apply_intent(mage, Intent::Target(Some(unit as u32)));
        cast(&mut h, mage, "conjure_armaments");
        let inv = h.inventory(friend).unwrap().clone();
        let (at, stack) = (inv.cells().into_iter())
            .find_map(|(at, s)| s.filter(|s| s.thing.conjured()).map(|s| (at, s.clone())))
            .expect("a conjured weapon in the warrior's bags");
        let Thing::Gear(item) = &stack.thing else { panic!("gear") };
        assert!(item.magic && item.weapon.is_some() && item.ilvl == 20, "{item:?}");
        let mut sold = inv.clone();
        let sell = ItemOp::Sell { from: at, count: 1, price: 1 };
        assert_eq!(sold.apply(rules(), sell).err(), Some(solvane_rules::inventory::Refusal::Conjured));
        assert!(!inv.to_save().cells().iter().any(|(_, s)| s.is_some_and(|s| s.thing.conjured())));
    }
}
