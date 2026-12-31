//! Who notices whom (`rules/src/perception.rs`, `data/perception.json`).
//!
//! **The players' eyes.** Everything a player may notice asks here, on the
//! host and on a guest's copy alike: nothing of it is sent, for it follows
//! from what both know. What the minimap makes of it is `noticing.rs`.
//!
//! **The enemies' eyes.** [`Host::notice_radius`] is the one distance at which
//! a mob notices somebody: rank and level, darkness, a light, sneaking,
//! stealth. The darkness is the mob's (underground, or at night), the light the
//! player's belt lantern ([`crate::intent::Intent::Lantern`]) or a Light spell.

use super::{Host, Mob, Stance};
use crate::intent::PlayerId;
use solvane_base::flat;
use solvane_rules::data::{Attr, Stat};
use solvane_rules::perception::{Apparent, Body, Eyes};
use solvane_rules::world_rules::AggroInput;
use solvane_rules::{Side, UnitId};

/// The tag of the Rogue's Sense Traps.
const SENSES_TRAPS: &str = "sense_traps";
/// The tag of a Light spell.
const LIGHT: &str = "light";
/// The class skill that makes a quiet walk of a walk.
const SNEAK: &str = "sneak";
/// A body slower than this stands still, m/s.
const STILL_MPS: f32 = 0.1;
/// So near its camp's middle somebody is in the light of the fire.
const BY_THE_FIRE_M: f32 = 25.0;

/// What a mob can notice of somebody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Quarry {
    pub level: u32,
    /// Carries a light (it only shows in the dark).
    pub lit: bool,
    /// The skill they sneak with now, 0 when they don't.
    pub sneaking: f32,
    /// Stealth rating (worn gear and buffs, `Stat::Stealth`).
    pub stealth: f32,
    /// How far one sees in the weather round them, of what one sees on a fair day.
    pub sight: f32,
}

/// How well an enemy is noticed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Seen, or in a fight with the group.
    Clear,
    /// Only heard behind a wall, or felt by a class gift.
    Vague,
}

impl Host {
    /// All the cunning `who` has: class, people, level, gear, buffs.
    pub(super) fn cunning(&self, who: PlayerId) -> Option<f32> {
        let unit = self.players.get(&who)?.unit;
        let own = self.fight.unit(unit).sheet().attrs.get(&Attr::Dex).copied().unwrap_or(0.0);
        Some(own + self.fight.status_stat(unit, Stat::Attr(Attr::Dex)))
    }

    /// The eyes of one player: class, people, level, gear, buffs.
    pub fn eyes(&self, who: PlayerId) -> Option<Eyes> {
        let (p, cunning) = (self.players.get(&who)?, self.cunning(who)?);
        let traps = self.fight.has_tag(p.unit, SENSES_TRAPS);
        let eyes = self.rules.eyes(&p.kit.class, &p.kit.race, p.kit.level, cunning, traps);
        Some(eyes.expect("a player's class and people are in the rules"))
    }

    /// The eyes `who` notices enemies with: the best of the group near them.
    pub fn group_eyes(&self, who: PlayerId) -> Option<Eyes> {
        let (me, near) = (self.players.get(&who)?.feet, self.rules.perception.bodies.group_m);
        let mates = self.players.iter().filter(|(id, p)| **id != who && p.dead_since.is_none() && flat::dist(p.feet, me) <= near);
        Some(mates.filter_map(|(id, _)| self.eyes(*id)).fold(self.eyes(who)?, Eyes::best))
    }

    /// From how far `who` alone notices `what`, which becomes apparent to
    /// ordinary cunning at `base_m` (a secret is found by each for themselves).
    pub fn notices_m(&self, who: PlayerId, base_m: f32, what: Apparent) -> Option<f32> {
        Some(self.rules.apparent_m(base_m, what, &self.eyes(who)?))
    }

    /// Whether somebody of `family` and `creature` is loud, large or hidden is
    /// in the data; `height_m` is the body's, as whoever draws it measured it.
    fn body<'a>(&'a self, m: &'a Mob, height_m: f32) -> Body<'a> {
        let family = match self.rules.creature(&m.creature) {
            Ok(c) => c.family.as_str(),
            Err(_) => self.rules.boss(&m.creature).map_or("", |b| b.family.as_str()),
        };
        Body {
            creature: &m.creature,
            family,
            height_m,
            still: self.keeps_still(m),
            hangs: m.hangs_up() || self.goes_veiled(m.unit),
            daylight: !self.dark_for(m),
            lit: !m.underground && self.dark_for(m) && self.has_a_light(m),
            notices_unlit_m: 0.0,
        }
    }

    fn keeps_still(&self, m: &Mob) -> bool {
        !self.fight.unit(m.unit).engaged() && !m.returning && m.speed_mps < STILL_MPS
    }

    /// How `who` notices the mob `unit` now with these `eyes`
    /// ([`Host::group_eyes`]), if at all; and whether a line of sight was
    /// asked for, the only part of it that costs something.
    pub fn notices(&self, who: PlayerId, eyes: &Eyes, unit: UnitId, height_m: f32) -> (Option<Notice>, bool) {
        let (Some(p), Some(m)) = (self.players.get(&who), self.mobs.get(&unit)) else { return (None, false) };
        let u = self.fight.unit(unit);
        if !u.alive() || m.gone() {
            return (None, false);
        }
        if u.engaged() && u.target().is_some_and(|t| self.fight.unit(t).side() == Side::Players) {
            return (Some(Notice::Clear), false);
        }
        let d = self.fight.distance(p.unit, unit);
        let unlit = Quarry { level: p.kit.level, lit: false, sneaking: 0.0, stealth: 0.0, sight: 1.0 };
        let body = Body { notices_unlit_m: self.notice_radius(m, &unlit), ..self.body(m, height_m) };
        let (sight, noise) = self.through_the_weather(who, m);
        let clear = self.rules.body_apparent_m(&body, eyes);
        let far = clear * sight;
        let asked = d <= far;
        if d <= far && self.fight.sees(p.unit, unit) && !self.gate_between(p.feet, m.feet) {
            return (Some(Notice::Clear), asked);
        }
        if self.rules.lurks(&body) {
            return (None, asked);
        }
        let heard = clear * noise * self.rules.perception.bodies.behind_wall;
        let felt = self.rules.felt_m(&p.kit.class, &p.kit.race, p.kit.level, &u.sheet().tags, m.underground);
        ((d <= heard.max(felt)).then_some(Notice::Vague), asked)
    }

    /// Whether `m` lies in wait and `who` has not noticed it: it is not
    /// offered as a target. An ordinary enemy in view always is.
    pub(super) fn waits_unnoticed(&self, who: PlayerId, m: &Mob) -> bool {
        let lurker = self.rules.perception.bodies.lurkers.contains_key(&m.creature) && self.keeps_still(m);
        if !lurker && !m.hangs_up() && !self.goes_veiled(m.unit) {
            return false;
        }
        self.group_eyes(who).is_some_and(|eyes| self.notices(who, &eyes, m.unit, 1.0).0 != Some(Notice::Clear))
    }

    /// Whether the mob belongs among the foes a map shows: wild animals do,
    /// people at peace with the player do not.
    pub fn is_foe_of(&self, m: &Mob, who: PlayerId) -> bool {
        m.wild.is_some() || matches!(self.stance(m.unit, who), Stance::Hostile | Stance::Wary)
    }

    /// Whether `m` would have a light in the dark: it carries its group's lantern, or sits by its camp's fire.
    fn has_a_light(&self, m: &Mob) -> bool {
        let camp = &self.camps[m.camp];
        m.lantern || (camp.has_a_fire() && flat::dist(camp.at, m.feet) < BY_THE_FIRE_M)
    }

    /// Whether it is dark where `m` is.
    fn dark_for(&self, m: &Mob) -> bool {
        m.underground || self.rules.ai.camp_life.is_night(self.hour)
    }

    /// How far `who` sees and hears `m` in the weather round them, of what they do on a fair day.
    fn through_the_weather(&self, who: PlayerId, m: &Mob) -> (f32, f32) {
        let (w, s) = (self.weather_round(who), &self.rules.ai.weather);
        if m.underground { (1.0, 1.0) } else { (s.sight(w), s.noise(w)) }
    }

    /// Whether `who` carries a light when it is dark. Companions do as the
    /// player whose world it is.
    fn carries_light(&self, who: PlayerId) -> bool {
        let Some(p) = self.players.get(&who) else { return false };
        let lead = if self.is_companion(who) { self.players.get(&PlayerId(0)).unwrap_or(p) } else { p };
        lead.lantern || self.fight.has_tag(p.unit, LIGHT)
    }

    pub(super) fn quarry(&self, who: PlayerId) -> Option<Quarry> {
        let p = self.players.get(&who)?;
        let skill = if p.walk { self.rules.skill(&p.kit.class, &p.kit.race, SNEAK) } else { Ok(0.0) };
        Some(Quarry {
            level: p.kit.level,
            lit: self.carries_light(who),
            sneaking: skill.expect("a player's class and people are in the rules"),
            stealth: self.fight.status_stat(p.unit, Stat::Stealth),
            sight: self.rules.ai.weather.sight(self.weather_round(who)),
        })
    }

    /// How near `who` may come now before the mob `unit` notices them, m.
    pub fn noticed_from_m(&self, unit: UnitId, who: PlayerId) -> Option<f32> {
        Some(self.notice_radius(self.mobs.get(&unit)?, &self.quarry(who)?))
    }

    /// How near somebody may come before `m` notices, m.
    pub(super) fn notice_radius(&self, m: &Mob, of: &Quarry) -> f32 {
        let dark = self.dark_for(m);
        let input = AggroInput {
            rank: Some(m.rank),
            mob_level: m.level,
            player_level: of.level,
            mob_tags: self.fight.unit(m.unit).sheet().tags.clone(),
            dark,
            open: !m.underground,
            player_lit: dark && of.lit,
            sneaking: of.sneaking,
            stealth: of.stealth,
            detection: 0.0,
            perks: vec![],
        };
        let plain = AggroInput { sneaking: 0.0, stealth: 0.0, ..input.clone() };
        let far = self.rules.aggro_radius(&input);
        if m.hangs_up() {
            return Self::hang_notice(m, far, self.rules.aggro_radius(&plain));
        }
        let sight = if m.underground { 1.0 } else { of.sight };
        // What it is doing in its camp: a sleeper notices late.
        far * sight * self.life_aggro_mult(m) * self.crew_notice_mult(m) * self.meal_notice(m) * self.bird_notice(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::Camp;
    use crate::host::{Kit, OpenGround, Space};
    use crate::intent::Intent;

    fn field(class: &str, space: impl Space + 'static, creature: &str, at: f32) -> (Host, PlayerId, UnitId) {
        let camp: Camp = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "C", "at": [0, at], "mobs": [{"creature": creature, "level": 10, "at": [0, 0], "yaw_deg": 0}]
        }))
        .unwrap();
        let mut h = Host::new(solvane_rules::test_rules(), space, "Downs", vec![]);
        h.spawn_camps(vec![camp], |_, _, y| Ok(y.unwrap_or(0.0))).unwrap();
        let who = h.join_as("Ada", Kit::new(class, "human", 10), [0.0; 3], 0.0).unwrap();
        let unit = *h.awake_mobs().iter().next().unwrap();
        h.mobs.get_mut(&unit).unwrap().underground = true;
        (h, who, unit)
    }

    /// A wall in front of everything past 3 m.
    struct Walled;
    impl Space for Walled {
        fn distance(&self, a: [f32; 3], b: [f32; 3]) -> f32 {
            OpenGround.distance(a, b)
        }
        fn sees(&self, a: [f32; 3], b: [f32; 3]) -> bool {
            OpenGround.distance(a, b) < 3.0
        }
    }

    fn notice(h: &Host, who: PlayerId, unit: UnitId) -> Option<Notice> {
        h.notices(who, &h.group_eyes(who).unwrap(), unit, 1.8).0
    }

    #[test]
    fn cunning_sees_farther_a_wall_leaves_a_vague_mark_and_a_mate_lends_their_eyes() {
        // A person becomes apparent at 30 m: the paladin is too dull at 25, the rogue is not.
        let (mut h, dull, orc) = field("paladin", OpenGround, "goblin_scavenger", 25.0);
        assert_eq!(notice(&h, dull, orc), None);
        h.join_as("Vex", Kit::new("rogue", "human", 10), [2.0, 0.0, 0.0], 0.0).unwrap();
        assert_eq!(notice(&h, dull, orc), Some(Notice::Clear), "the best eyes count for everyone");
        let (h, sharp, orc) = field("rogue", Walled, "goblin_scavenger", 25.0);
        assert_eq!(notice(&h, sharp, orc), Some(Notice::Vague));
        let (h, sharp, orc) = field("rogue", Walled, "goblin_scavenger", 45.0);
        assert_eq!(notice(&h, sharp, orc), None);
    }

    /// Who is seen from afar because it shines (`glowing`) has a light in its look.
    #[test]
    fn whoever_shines_in_the_rules_shines_in_the_picture() {
        let looks = crate::encounters::CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        for id in solvane_rules::test_rules().perception.bodies.glowing.keys() {
            for model in looks.models_of(id).unwrap() {
                assert!(looks.models[model].volumes.iter().any(|v| v.light.is_some()), "{model} has no light");
            }
        }
    }

    #[test]
    fn a_lurker_is_no_target_until_it_is_noticed_and_an_ordinary_enemy_always_is() {
        let (h, who, lurker) = field("paladin", OpenGround, "willow_lurker", 9.0);
        assert_eq!(notice(&h, who, lurker), None);
        assert!(h.tab_order(who).is_empty());
        let (h, who, lurker) = field("rogue", OpenGround, "willow_lurker", 9.0);
        assert_eq!(h.tab_order(who), vec![lurker]);
        let (h, who, orc) = field("paladin", OpenGround, "goblin_scavenger", 40.0);
        assert_eq!(notice(&h, who, orc), None);
        assert_eq!(h.tab_order(who), vec![orc]);
    }

    #[test]
    fn the_lantern_gives_away_in_the_dark_and_a_quiet_walk_helps_without_it() {
        let (mut h, who, orc) = field("rogue", OpenGround, "goblin_scavenger", 40.0);
        let r = |h: &Host| h.notice_radius(&h.mobs[&orc], &h.quarry(who).unwrap());
        let lit = r(&h);
        h.apply_intent(who, Intent::Lantern(false));
        let dark = r(&h);
        h.apply_intent(who, Intent::Walk(true));
        let quiet = r(&h);
        assert!(lit > 1.5 * dark && quiet < 0.6 * dark, "{lit} {dark} {quiet}");
        h.apply_intent(who, Intent::Lantern(true));
        assert_eq!(r(&h), lit, "nobody sneaks with a light");
        // By day outdoors a lantern shows nothing.
        h.mobs.get_mut(&orc).unwrap().underground = false;
        h.apply_intent(who, Intent::Walk(false));
        let day = r(&h);
        h.apply_intent(who, Intent::Lantern(false));
        assert!(r(&h) == day && day <= lit && day > dark);
    }

    #[test]
    fn a_light_in_the_dark_is_seen_from_far_away() {
        let (mut h, who, orc) = field("paladin", OpenGround, "goblin_scavenger", 45.0);
        h.mobs.get_mut(&orc).unwrap().underground = false;
        h.hour = 23.0;
        assert_eq!(notice(&h, who, orc), None);
        h.camps[0].site = Some(crate::encounters::CampSite::Waycamp { seed: 1, shelters: 1, yaw_deg: 0.0, faction: None });
        assert_eq!(notice(&h, who, orc), Some(Notice::Clear));
        // Away from its fire it is as dark as anybody.
        h.mobs.get_mut(&orc).unwrap().feet[2] += 30.0;
        assert!(!h.has_a_light(&h.mobs[&orc]));
        h.mobs.get_mut(&orc).unwrap().lantern = true;
        assert!(h.has_a_light(&h.mobs[&orc]));
    }

    #[test]
    fn a_thief_notices_a_secret_from_farther_than_a_paladin() {
        let far = |class: &str| {
            let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
            let who = h.join_as("Ada", Kit::new(class, "human", 10), [0.0; 3], 0.0).unwrap();
            h.notices_m(who, 4.0, Apparent::Secret).unwrap()
        };
        let [thief, brute] = ["rogue", "paladin"].map(far);
        assert!(thief > 2.0 * brute && brute >= 1.5, "{thief} {brute}");
    }
}
