//! Who notices what, and from how far (`perception.json`; Arnd, 2026-12-30).
//!
//! Everything that can be noticed has **one distance**: that at which it becomes
//! apparent to somebody with ordinary cunning for their level. Low cunning
//! halves it, high cunning doubles it, and within arm's reach everybody
//! notices everything. [`Rules::eyes`] makes the eyes of a character,
//! [`Rules::apparent_m`] applies them. No dice and no other formula anywhere.
//!
//! The other way round, how far an enemy notices the player, is
//! [`Rules::aggro_radius`].

use crate::data::{Attr, Curve};
use crate::load::{LoadError, Rules};
use serde::Deserialize;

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

/// `perception.json`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Perception {
    pub note: String,
    pub cunning: CunningRule,
    /// Arm's reach, m: no distance is ever shorter.
    pub reach_m: f32,
    pub reach_note: String,
    /// Metres Sense Traps adds for a trap.
    pub sense_traps_m: f32,
    pub sense_traps_note: String,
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
    /// A hidden thing: a false wall, a loose stone, an inscription.
    Secret,
    /// A hidden thing that harms or raises the alarm.
    Trap,
}

impl Rules {
    /// The eyes of a `class` and `race` at `level` whose cunning is `cunning`
    /// in all (class, people, gear, buffs), with Sense Traps up or not.
    pub fn eyes(&self, class: &str, race: &str, level: u32, cunning: f32, senses_traps: bool) -> Result<Eyes, LoadError> {
        let p = &self.perception;
        let c = &p.cunning;
        let bare = self.natural_attrs(class, race, level)?[&Attr::Dex];
        let ordinary = c.ordinary.at(level as f32);
        let worn = ((cunning - bare) * c.gear).min(c.gear_most * ordinary);
        let share = (bare + worn).max(0.0) / ordinary;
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
        let gift = match what {
            Apparent::Open => 0.0,
            Apparent::Hiding => eyes.hiding_m,
            Apparent::Secret => eyes.secret_m,
            Apparent::Trap => eyes.secret_m + eyes.trap_m,
        };
        (base_m * eyes.sharp + gift).max(self.perception.reach_m)
    }

    pub(crate) fn check_perception(&self) -> Result<(), LoadError> {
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
            assert!(brute.sharp <= 0.75 && thief.sharp >= 1.7, "level {level}: {brute:?} {thief:?}");
            for e in [brute, thief] {
                assert!((c.low..=c.high).contains(&e.sharp));
                assert_eq!(r.apparent_m(0.5, Apparent::Secret, &e), r.perception.reach_m, "who leans on it finds it");
            }
            let far = r.apparent_m(8.0, Apparent::Secret, &thief);
            assert!(far > 2.0 * r.apparent_m(8.0, Apparent::Secret, &brute));
        }
        assert_eq!(r.apparent_m(8.0, Apparent::Secret, &Eyes::default()), 8.0);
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
}
