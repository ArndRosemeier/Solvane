//! Who notices what, and from how far (`perception.json`; Arnd, 2026-12-30).
//!
//! Everything that can be noticed has **one distance**: that at which it becomes
//! apparent to somebody with ordinary cunning for their level. Low cunning
//! halves it, high cunning doubles it, and within arm's reach everybody
//! notices everything. [`Rules::eyes`] makes the eyes of a character,
//! [`Rules::apparent_m`] applies them. No dice and no other formula anywhere.
//!
//! The other way round, how far an enemy notices the player, is
//! [`Rules::aggro_radius`]. An ordinary enemy is always noticed before that,
//! even by the dullest eyes; only the lurkers of the data may surprise.

use crate::data::{Attr, Curve};
use crate::load::{LoadError, Rules};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CunningRule {
    /// Cunning class, level and usual gear give on average at level L.
    pub ordinary: Curve,
    /// Share of the cunning from gear and buffs that counts.
    pub gear: f32,
    /// The most gear and buffs add, as a share of `ordinary`.
    pub gear_most: f32,
    /// How strongly the eyes follow cunning (an exponent).
    pub steep: f32,
    /// What the lowest and the highest cunning do to a distance.
    pub low: f32,
    pub high: f32,
    pub note: String,
}

/// What it takes to see a trail at all, as shares of the ordinary cunning at
/// the level of the land it lies on.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TrackRule {
    pub easy: f32,
    pub sharp: f32,
    pub rare: f32,
    pub note: String,
}

/// `perception.json`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Perception {
    pub note: String,
    pub cunning: CunningRule,
    /// Arm's reach, m: no distance is ever shorter.
    pub reach_m: f32,
    pub reach_note: String,
    /// Share of its distance from which something is noticed that looks like the wall round it.
    pub unseen: f32,
    pub unseen_note: String,
    pub tracks: TrackRule,
    /// Metres Sense Traps adds for a trap.
    pub sense_traps_m: f32,
    pub sense_traps_note: String,
    pub bodies: Bodies,
    /// By the id of the utility or ability that gives it.
    pub senses: BTreeMap<String, Sense>,
    pub senses_note: String,
}

/// From how far enemies are noticed.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bodies {
    /// Height, m, and the distance at which ordinary eyes notice it, m.
    pub by_height: Vec<[f32; 2]>,
    /// Under the open sky by day everything carries this much farther.
    pub daylight: f32,
    /// From how far ordinary eyes notice whoever has a light in the dark under the open sky, m.
    pub lit_m: f32,
    /// Quiet and loud kinds, by `mobs.json` family.
    pub families: BTreeMap<String, f32>,
    /// Creatures that hide while they stand still, and from how far they are noticed, m.
    pub lurkers: BTreeMap<String, f32>,
    /// Creatures that shine by themselves: seen in the dark from so far, m.
    #[serde(default)]
    pub glowing: BTreeMap<String, f32>,
    /// Whoever waits under a roof hides there, and is noticed from this far, m.
    pub hanging: f32,
    /// An ordinary enemy is noticed at this many times the distance from
    /// which it would notice an unlit player, at the least.
    pub before_it_notices: f32,
    /// Heard behind a wall: this share of the distance.
    pub behind_wall: f32,
    /// How long the mark of what slipped away fades, s.
    pub fades_s: f32,
    /// How near a friend's eyes count for everyone, m.
    pub group_m: f32,
    pub note: String,
}

/// A class gift that feels some creatures through walls and hills.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sense {
    /// Mob tags it feels (`mobs.json`).
    pub tags: Vec<String>,
    pub metres: f32,
    /// The class skill that multiplies `metres`.
    #[serde(default)]
    pub skill: Option<String>,
    /// Whether it works underground.
    pub underground: bool,
    /// What it adds on the trails of such creatures, as a share of the
    /// ordinary cunning (times `skill`).
    #[serde(default)]
    pub trails: f32,
}

/// An enemy as far as noticing it goes.
#[derive(Clone, Copy, Debug)]
pub struct Body<'a> {
    pub creature: &'a str,
    pub family: &'a str,
    pub height_m: f32,
    /// Standing still and in no fight: the only time a lurker hides.
    pub still: bool,
    /// It waits under a roof, or goes under a veil.
    pub hangs: bool,
    /// Under the open sky by day.
    pub daylight: bool,
    /// By night under the open sky, with a lantern or beside a fire.
    pub lit: bool,
    /// From how far it would notice an unlit player ([`Rules::aggro_radius`]).
    pub notices_unlit_m: f32,
}

/// How well somebody notices things.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eyes {
    /// Multiplies every distance: 0.5 (low cunning) to 2 (high), 1 is ordinary.
    pub sharp: f32,
    /// Metres added for whoever is in hiding (Keen Eye).
    pub hiding_m: f32,
    /// Metres added for secrets and traps (Stone-Sense).
    pub secret_m: f32,
    /// Metres added for traps on top (Sense Traps, while it lasts).
    pub trap_m: f32,
}

impl Default for Eyes {
    /// Ordinary cunning and no gift.
    fn default() -> Self {
        Eyes { sharp: 1.0, hiding_m: 0.0, secret_m: 0.0, trap_m: 0.0 }
    }
}

impl Eyes {
    /// The best of both: in a group the sharpest eyes count for everyone.
    pub fn best(self, other: Eyes) -> Eyes {
        Eyes {
            sharp: self.sharp.max(other.sharp),
            hiding_m: self.hiding_m.max(other.hiding_m),
            secret_m: self.secret_m.max(other.secret_m),
            trap_m: self.trap_m.max(other.trap_m),
        }
    }
}

/// What there is to notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apparent {
    /// Somebody who does not hide.
    Open,
    /// Somebody in hiding.
    Hiding,
    /// A hidden thing that is there to see: an inscription, a false bottom, a false wall from behind.
    Secret,
    /// One that looks no different from the wall it is in: a false wall, a loose stone.
    Unseen,
    /// A hidden thing that harms or raises the alarm.
    Trap,
}

impl Bodies {
    fn by_size(&self, height_m: f32) -> f32 {
        let t = &self.by_height;
        let i = t.partition_point(|p| p[0] < height_m);
        match (i.checked_sub(1).map(|i| t[i]), t.get(i)) {
            (Some([h0, m0]), Some([h1, m1])) => m0 + (m1 - m0) * (height_m - h0) / (h1 - h0),
            (Some([_, m]), None) => m,
            (None, first) => first.map_or(0.0, |p| p[1]),
        }
    }
}

impl Rules {
    /// How much of `cunning` counts for noticing: all that calling and people
    /// give, and a share of what gear and buffs add ([`CunningRule`]). The strength that
    /// comes with practice ([`Rules::own_points`]) makes nobody's eyes sharper.
    pub fn cunning_counts(&self, class: &str, race: &str, level: u32, cunning: f32) -> Result<f32, LoadError> {
        let c = &self.perception.cunning;
        let bare = self.class(class)?.gift(Attr::Dex, level) + self.race(race)?.attributes[&Attr::Dex];
        let worn = ((cunning - self.natural_attrs(class, race, level)?[&Attr::Dex]) * c.gear).min(c.gear_most * c.ordinary.at(level as f32));
        Ok((bare + worn).max(0.0))
    }

    /// The cunning a trail asks for that is `share` ([`TrackRule`]) on land of `level`.
    pub fn trail_asks(&self, share: f32, level: u32) -> f32 {
        share * self.perception.cunning.ordinary.at(level as f32)
    }

    /// The cunning a tracker brings to a trail of creatures with `tags`: what
    /// counts for noticing, and the gift of a class that feels such creatures.
    pub fn tracker(&self, class: &str, race: &str, level: u32, cunning: f32, tags: &[String]) -> Result<f32, LoadError> {
        let ordinary = self.perception.cunning.ordinary.at(level as f32);
        let gift = self.best_sense(class, race, level, tags, false, |s| s.trails);
        Ok(self.cunning_counts(class, race, level, cunning)? + gift * ordinary)
    }

    /// The eyes of a `class` and `race` at `level` whose cunning is `cunning`
    /// in all (class, people, gear, buffs), with Sense Traps up or not.
    pub fn eyes(&self, class: &str, race: &str, level: u32, cunning: f32, senses_traps: bool) -> Result<Eyes, LoadError> {
        let p = &self.perception;
        let c = &p.cunning;
        let share = self.cunning_counts(class, race, level, cunning)? / c.ordinary.at(level as f32);
        let gift = |key: &str| -> Result<f32, LoadError> {
            Ok(self.race(race)?.perks.iter().filter_map(|p| p.values.get(key)).fold(0.0, |sum, v| sum + v))
        };
        Ok(Eyes {
            sharp: share.powf(c.steep).clamp(c.low, c.high),
            hiding_m: gift("detect_m")?,
            secret_m: gift("search_m")?,
            trap_m: if senses_traps { p.sense_traps_m } else { 0.0 },
        })
    }

    /// From how far `eyes` notice `what`, which becomes apparent to ordinary
    /// eyes at `base_m`. Never less than arm's reach.
    pub fn apparent_m(&self, base_m: f32, what: Apparent, eyes: &Eyes) -> f32 {
        let base_m = if what == Apparent::Unseen { base_m * self.perception.unseen } else { base_m };
        let gift = match what {
            Apparent::Open => 0.0,
            Apparent::Hiding => eyes.hiding_m,
            Apparent::Secret | Apparent::Unseen => eyes.secret_m,
            Apparent::Trap => eyes.secret_m + eyes.trap_m,
        };
        (base_m * eyes.sharp + gift).max(self.perception.reach_m)
    }

    /// Whether `b` is in hiding now.
    pub fn lurks(&self, b: &Body) -> bool {
        self.lurks_from(b).is_some()
    }

    /// From how far ordinary eyes notice `b` where it hides now, m.
    fn lurks_from(&self, b: &Body) -> Option<f32> {
        let k = &self.perception.bodies;
        if b.hangs { Some(k.hanging) } else { k.lurkers.get(b.creature).copied().filter(|_| b.still) }
    }

    /// From how far `eyes` notice an enemy in plain sight, m.
    pub fn body_apparent_m(&self, b: &Body, eyes: &Eyes) -> f32 {
        let k = &self.perception.bodies;
        if let Some(m) = self.lurks_from(b) {
            return self.apparent_m(m, Apparent::Hiding, eyes);
        }
        let kind = k.families.get(b.family).copied().unwrap_or(1.0);
        let light = if b.daylight { k.daylight } else { 1.0 };
        let glows = if b.daylight { 0.0 } else { k.glowing.get(b.creature).copied().unwrap_or(0.0) };
        let lit = if b.lit { k.lit_m } else { glows };
        let seen = self.apparent_m((k.by_size(b.height_m) * kind * light).max(lit), Apparent::Open, eyes);
        seen.max(b.notices_unlit_m * k.before_it_notices)
    }

    /// From how far a mob with `tags` is felt by the gifts of `class` at
    /// `level`, m; 0 when none of them feels it.
    pub fn felt_m(&self, class: &str, race: &str, level: u32, tags: &[String], underground: bool) -> f32 {
        self.best_sense(class, race, level, tags, underground, |s| s.metres)
    }

    /// The most any gift of `class` at `level` gives for creatures with `tags`, by its skill.
    fn best_sense(&self, class: &str, race: &str, level: u32, tags: &[String], underground: bool, gives: fn(&Sense) -> f32) -> f32 {
        let Ok(cl) = self.class(class) else { return 0.0 };
        let has = |id: &str| {
            cl.utilities.iter().any(|u| u.id == id && u.level <= level)
                || cl.abilities.iter().any(|a| a.id == id && a.level <= level)
        };
        (self.perception.senses.iter())
            .filter(|(id, s)| {
                (s.underground || !underground) && s.tags.iter().any(|t| tags.contains(t)) && has(id)
            })
            .map(|(_, s)| {
                let skill = s.skill.as_ref().map_or(Ok(1.0), |k| self.skill(class, race, k));
                gives(s) * skill.unwrap_or(0.0)
            })
            .fold(0.0, f32::max)
    }

    pub(crate) fn check_perception(&self) -> Result<(), LoadError> {
        let b = &self.perception.bodies;
        let family = |f: &String| self.mobs.families.iter().any(|m| &m.id == f);
        let creature = |c: &String| self.creature(c).is_ok() || self.boss(c).is_ok();
        if let Some(f) = b.families.keys().find(|f| !family(f)) {
            return Err(LoadError(format!("perception.json: unknown mob family `{f}`")));
        }
        if let Some(c) = b.lurkers.keys().chain(b.glowing.keys()).find(|c| !creature(c)) {
            return Err(LoadError(format!("perception.json: unknown creature `{c}` among the lurkers or the glowing")));
        }
        if b.by_height.is_empty() || b.by_height.windows(2).any(|w| w[0][0] >= w[1][0]) {
            return Err(LoadError("perception.json: bodies.by_height must rise".into()));
        }
        let (p, cap) = (&self.perception, self.progression.level_cap as f32);
        let c = &p.cunning;
        let ok = c.ordinary.at(1.0) > 0.0
            && c.ordinary.at(cap) > 0.0
            && c.low > 0.0
            && (c.low..=c.high).contains(&1.0)
            && c.steep >= 0.0
            && c.gear >= 0.0
            && c.gear_most >= 0.0
            && p.reach_m > 0.0
            && (0.0..=1.0).contains(&p.unseen)
            && 0.0 < p.tracks.easy
            && p.tracks.easy < p.tracks.sharp
            && p.tracks.sharp < p.tracks.rare
            && p.senses.values().all(|s| s.trails >= 0.0)
            && p.sense_traps_m >= 0.0;
        if !ok {
            return Err(LoadError("perception.json: a number is out of its range (low <= 1 <= high, the rest not negative)".into()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Attr, Rarity};
    use crate::sheet::GearSpec;
    use crate::test_rules;

    fn worn(class: &str, race: &str, level: u32, rarity: Rarity) -> Eyes {
        let r = test_rules();
        let sheet = r.player_sheet(class, race, level, GearSpec { ilvl: level, rarity }, "normal").unwrap();
        r.eyes(class, race, level, sheet.attrs[&Attr::Dex], false).unwrap()
    }

    #[test]
    fn low_cunning_halves_a_distance_high_doubles_it_and_reach_is_for_all() {
        let r = test_rules();
        let c = &r.perception.cunning;
        for level in [1, 10, 30, 60] {
            let [brute, thief] = ["paladin", "rogue"].map(|class| worn(class, "human", level, Rarity::Uncommon));
            println!("{level}: paladin {brute:?}, rogue {thief:?}");
            assert!(brute.sharp <= 0.75 && thief.sharp >= 1.65, "level {level}: {brute:?} {thief:?}");
            for e in [brute, thief] {
                assert!((c.low..=c.high).contains(&e.sharp));
                assert_eq!(r.apparent_m(0.5, Apparent::Secret, &e), r.perception.reach_m, "who leans on it finds it");
            }
            let far = r.apparent_m(8.0, Apparent::Secret, &thief);
            assert!(far > 2.0 * r.apparent_m(8.0, Apparent::Secret, &brute));
        }
        assert_eq!(r.apparent_m(8.0, Apparent::Secret, &Eyes::default()), 8.0);
    }

    /// The three steps of a trail against what each class brings (`--nocapture` prints it).
    #[test]
    fn a_thief_reads_at_ten_what_a_warrior_reads_at_thirty() {
        let r = test_rules();
        let t = &r.perception.tracks;
        let bare = |class: &str, level| r.natural_attrs(class, "human", level).unwrap()[&Attr::Dex];
        let sees = |class: &str, level, share: f32, land| r.tracker(class, "human", level, bare(class, level), &[]).unwrap() >= r.trail_asks(share, land);
        for level in [5, 20, 50] {
            let mut all: Vec<_> = r.classes.keys().map(|c| (bare(c, level), c.as_str())).collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            let asks = [t.easy, t.sharp, t.rare].map(|s| r.trail_asks(s, level).round());
            println!("level {level}: {:?} to {:?}; trails ask {asks:?}", all[0], all[all.len() - 1]);
        }
        for land in [5, 10, 20, 40] {
            assert!(sees("rogue", land + 1, t.rare, land) && !sees("monk", land, t.rare, land) && !sees("bard", land, t.sharp, land));
            assert!(sees("monk", land, t.sharp, land) && sees("warrior", land, t.easy, land) && !sees("paladin", land, t.easy, land));
        }
        assert!(sees("rogue", 10, t.rare, 10) && sees("warrior", 30, t.rare, 10) && !sees("warrior", 25, t.rare, 10));
        // A tracker's gift lifts it a step, for its own kind of quarry only.
        let of = |class: &str, tag: &str| r.tracker(class, "human", 12, bare(class, 12), &[tag.to_string()]).unwrap();
        let sharp = r.trail_asks(t.sharp, 12);
        assert!(of("druid", "animal") >= sharp && of("druid", "undead") < sharp);
        assert!(of("ranger", "humanoid") > of("ranger", "undead"));
    }

    #[test]
    fn gear_counts_less_than_class_and_level() {
        let r = test_rules();
        for level in [5, 30, 60] {
            let bare = r.natural_attrs("paladin", "human", level).unwrap()[&Attr::Dex];
            let none = r.eyes("paladin", "human", level, bare, false).unwrap();
            let all = r.eyes("paladin", "human", level, bare + 1000.0, false).unwrap();
            let thief = r.natural_attrs("rogue", "human", level).unwrap()[&Attr::Dex];
            let thief = r.eyes("rogue", "human", level, thief, false).unwrap();
            assert!(all.sharp > none.sharp && all.sharp < thief.sharp, "{none:?} {all:?} {thief:?}");
        }
    }

    #[test]
    fn the_gifts_of_the_senses_add_metres_where_they_belong() {
        let r = test_rules();
        let of = |race: &str, traps| r.eyes("warrior", race, 10, 20.0, traps).unwrap();
        let gain = |e: &Eyes, what| r.apparent_m(10.0, what, e) - r.apparent_m(10.0, Apparent::Open, e);
        let dwarf = of("dwarf", false);
        assert!(gain(&dwarf, Apparent::Secret) > 3.9 && gain(&dwarf, Apparent::Hiding) == 0.0);
        let sharp_eyed = r.races.values().find(|x| x.perks.iter().any(|p| p.id == "keen_eye")).unwrap();
        assert!(gain(&of(&sharp_eyed.id, false), Apparent::Hiding) > 3.9);
        assert!(gain(&of("human", true), Apparent::Trap) > 5.9);
    }

    /// How far each rank notices the player, and from how far the dullest and
    /// the sharpest eyes notice it first (`--nocapture` prints the table).
    #[test]
    fn an_ordinary_enemy_is_noticed_before_it_notices_an_unlit_player() {
        use crate::data::Rank;
        use crate::world_rules::AggroInput;
        let r = test_rules();
        let c = &r.perception.cunning;
        let eyes = |sharp| Eyes { sharp, ..Eyes::default() };
        println!("rank       before | day  | dark unlit | dark lit | dark sneaking | noticed from low / high");
        for rank in [Rank::Minion, Rank::Standard, Rank::Veteran, Rank::Boss, Rank::Sovereign] {
            let of = |dark, player_lit, sneaking| {
                let a = AggroInput { rank: Some(rank), mob_level: 10, player_level: 10, dark, player_lit, sneaking, ..Default::default() };
                r.aggro_radius(&a)
            };
            let (day, unlit, lit, sneak) = (of(false, false, 0.0), of(true, false, 0.0), of(true, true, 0.0), of(true, false, 1.0));
            assert!(sneak < unlit && unlit < day && day <= lit, "{rank:?}");
            for daylight in [false, true] {
                let notices_unlit_m = if daylight { day } else { unlit };
                let body = Body { creature: "", family: "ooze", height_m: 0.3, still: true, daylight, lit: false, notices_unlit_m, hangs: false };
                let [low, high] = [c.low, c.high].map(|s| r.body_apparent_m(&body, &eyes(s)));
                assert!(low > notices_unlit_m && high >= low, "{rank:?}");
                println!("{rank:<10?} {day:5.1}  | {day:4.1} | {unlit:10.1} | {lit:8.1} | {sneak:13.1} | {low:.1} / {high:.1} (daylight {daylight})");
            }
        }
        // One that lies in wait may surprise, until it moves.
        let lurker = |still| Body { creature: "willow_lurker", family: "crawler", height_m: 1.0, still, hangs: false, daylight: false, lit: true, notices_unlit_m: 7.2 };
        assert!(r.body_apparent_m(&lurker(true), &eyes(c.low)) < 7.2);
        assert!(r.body_apparent_m(&lurker(false), &eyes(c.low)) > 7.2);
        // Who shines by themselves is seen in the dark, by day like anybody of that size.
        let sprite = |creature, daylight| r.body_apparent_m(&Body { creature, daylight, family: "treant", height_m: 0.8, still: false, hangs: false, lit: false, notices_unlit_m: 7.2 }, &eyes(1.0));
        assert!(sprite("goldleaf_sprite", false) > 1.5 * sprite("", false) && sprite("goldleaf_sprite", true) == sprite("", true));
    }

    #[test]
    fn the_dead_are_felt_by_those_who_have_the_gift_and_only_from_its_level() {
        let r = test_rules();
        let dead = ["undead".to_string()];
        let felt = |class: &str, level, tags: &[String], underground| r.felt_m(class, "human", level, tags, underground);
        assert!(felt("shadowknight", 8, &dead, true) > 0.0);
        assert_eq!(felt("shadowknight", 7, &dead, true), 0.0);
        assert_eq!(felt("warrior", 60, &dead, true), 0.0);
        let beast = ["animal".to_string()];
        assert!(felt("druid", 10, &beast, false) > 0.0 && felt("druid", 10, &beast, true) == 0.0);
        assert!(felt("ranger", 12, &beast, false) > felt("druid", 12, &beast, false));
        // Every gift belongs to some class.
        for id in r.perception.senses.keys() {
            assert!(r.classes.values().any(|c| c.utilities.iter().any(|u| &u.id == id) || c.abilities.iter().any(|a| &a.id == id)), "{id}");
        }
    }
}
