//! Trades of enemies (`data/mob_trades.json`): small character classes for
//! mobs, four to six abilities that belong together and the weapon that shows
//! them. A bestiary creature or boss names one (`trade`); its family still says
//! what kind of being it is (resistances, sounds, loot), the trade how it
//! fights. So one trade fits any people and any level.
//!
//! A trade may take abilities over from the families of `mobs.json`
//! (`borrows`), so an ability has one home. [`Rules::creature_sheet`] is the
//! only place a creature's numbers are made.

use crate::bestiary::CreatureDef;
use crate::data::{Ability, Aim, Behaviour, Condition, DamageType, FamilyDef, Rank, RotationStep};
use crate::load::{check_kit, err, LoadError, Rules};
use crate::sheet::Sheet;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// The fewest and most abilities a trade has: what one can learn to read in a fight.
/// (An ability that only a charmed one uses in place of another counts as that one.)
pub const KIT: std::ops::RangeInclusive<usize> = 4..=6;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MobTradesFile {
    pub note: String,
    pub trades: Vec<MobTrade>,
}

/// What a player can do about an ability. Every class has a way to each of them.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// It is a cast long enough to be broken, or hidden from.
    Interrupt,
    /// Go out of its reach or out of sight before it lands, or off the ground it works on.
    StepAside,
    /// Kill or hold whoever does it before the others: it helps their friends.
    KillFirst,
    /// Go close, or stay close: it needs room.
    CloseIn,
    /// Do not let it stay behind you: turn round before it lands.
    KeepFacing,
    /// Turn your back before it lands.
    LookAway,
    /// Wait until it is over, or fight somebody else meanwhile.
    WaitItOut,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MobTrade {
    pub id: String,
    pub name: String,
    /// Health and damage on top of family and rank.
    #[serde(default = "one")]
    pub hp: f32,
    #[serde(default = "one")]
    pub damage: f32,
    /// What its weapon does (the family's when absent).
    #[serde(default)]
    pub damage_type: Option<DamageType>,
    /// Its weapon shoots: auto-attacks reach 30 m.
    #[serde(default)]
    pub ranged: bool,
    /// Where it fights from (its reach when absent).
    #[serde(default)]
    pub behaviour: Option<Behaviour>,
    /// Abilities of `mobs.json` families and of other trades it has too, by id. Loading puts
    /// them into `abilities`.
    #[serde(default)]
    pub borrows: Vec<String>,
    /// Every ability, the borrowed ones first.
    #[serde(default)]
    pub abilities: Vec<Ability>,
    pub rotation: Vec<RotationStep>,
    /// What a player does about each ability (every one is listed).
    pub answers: BTreeMap<String, Answer>,
    /// The weapon in its hand and in its loot (an item base), unless
    /// `loot.json` arms says otherwise for the creature. A trade of animals has none.
    #[serde(default)]
    pub arms: Option<String>,
    #[serde(default)]
    pub note: String,
}

fn one() -> f32 {
    1.0
}

impl MobTradesFile {
    /// Puts the borrowed abilities into every trade.
    pub(crate) fn borrow(&mut self, families: &[FamilyDef]) -> Result<(), LoadError> {
        let own: Vec<Ability> = self.trades.iter().flat_map(|t| t.abilities.iter().cloned()).collect();
        for t in &mut self.trades {
            let mut kit = Vec::with_capacity(t.borrows.len() + t.abilities.len());
            for id in &t.borrows {
                let Some(a) = families.iter().flat_map(|f| &f.abilities).chain(&own).find(|a| &a.id == id) else {
                    return err(format!(
                        "mob_trades.json `{}`: borrows `{id}`, which no family of mobs.json and no trade has",
                        t.id
                    ));
                };
                kit.push(a.clone());
            }
            kit.append(&mut t.abilities);
            t.abilities = kit;
        }
        Ok(())
    }
}

impl MobTrade {
    /// Makes `s` (a family's sheet) one of this trade.
    fn put_on(&self, s: &mut Sheet) {
        s.max_hp *= self.hp;
        s.weapon_dps *= self.damage;
        s.spell_scale *= self.damage;
        s.weapon_type = self.damage_type.unwrap_or(s.weapon_type);
        s.ranged_weapon = self.ranged;
        s.tags.push(format!("trade_{}", self.id));
        let level = s.level;
        s.abilities = (self.abilities.iter())
            .filter(|a| a.level <= level)
            .cloned()
            .map(Arc::new)
            .collect();
        s.abilities.sort_by_key(|a| a.level);
        s.rotation = self.rotation.clone();
        s.behaviour = self.behaviour.clone().unwrap_or(Behaviour {
            preferred_range: s.reach,
            kite: false,
            kite_from_delta: None,
        });
    }

    /// How many abilities one meets in a fight: those only a charmed one has are left out.
    pub fn met(&self) -> usize {
        (self.abilities.iter())
            .filter(|a| !a.requires.contains(&Condition::Charmed))
            .count()
    }
}

impl Rules {
    pub fn mob_trade(&self, id: &str) -> Result<&MobTrade, LoadError> {
        (self.mob_trades.trades.iter())
            .find(|t| t.id == id)
            .ok_or_else(|| LoadError(format!("unknown mob trade `{id}`")))
    }

    /// A mob of `family` with a trade, or without one.
    pub fn trade_sheet(
        &self,
        family: &str,
        trade: Option<&str>,
        rank: Rank,
        level: u32,
        difficulty: &str,
    ) -> Result<Sheet, LoadError> {
        let mut s = self.mob_sheet(family, rank, level, difficulty)?;
        if let Some(t) = trade {
            self.mob_trade(t)?.put_on(&mut s);
        }
        Ok(s)
    }

    /// The sheet of bestiary creature `def` at `rank` (its own, or a
    /// veteran's) and `level`, under its own name.
    pub fn creature_sheet(
        &self,
        def: &CreatureDef,
        rank: Rank,
        level: u32,
        difficulty: &str,
    ) -> Result<Sheet, LoadError> {
        let mut s = self.trade_sheet(&def.family, def.trade.as_deref(), rank, level, difficulty)?;
        s.name = def.name.clone();
        self.own_pace(&mut s, def.pace.as_deref())?;
        if def.captive {
            s.tags.push(crate::fight::CAPTIVE_TAG.into());
        }
        Ok(s)
    }

    /// The abilities of `family` with a trade, or without one.
    pub(crate) fn own_kit(&self, family: &FamilyDef, trade: Option<&str>) -> Result<Vec<Ability>, LoadError> {
        Ok(match trade {
            Some(t) => self.mob_trade(t)?.abilities.clone(),
            None => family.abilities.clone(),
        })
    }

    /// The trade of a bestiary creature or boss.
    pub fn trade_of(&self, creature: &str) -> Option<&MobTrade> {
        let id = match self.creature(creature) {
            Ok(c) => c.trade.as_deref(),
            Err(_) => self.boss(creature).ok().and_then(|b| b.trade.as_deref()),
        }?;
        self.mob_trade(id).ok()
    }

    pub(crate) fn validate_mob_trades(&self) -> Result<(), LoadError> {
        let pets: BTreeSet<&str> = self.mobs.pets.iter().map(|p| p.id.as_str()).collect();
        let mut ids = BTreeSet::new();
        for t in &self.mob_trades.trades {
            let what = format!("mob_trades.json `{}`", t.id);
            if !ids.insert(t.id.as_str()) {
                return err(format!("{what}: there are two of them"));
            }
            check_kit(&what, &t.abilities, &t.rotation, &pets)?;
            if !KIT.contains(&t.met()) {
                return err(format!("{what}: {} abilities, a trade has {KIT:?}", t.met()));
            }
            if !(0.3..=3.0).contains(&t.hp) || !(0.3..=3.0).contains(&t.damage) {
                return err(format!("{what}: hp and damage must be 0.3..=3"));
            }
            if let Some(arms) = t.arms.as_ref().filter(|a| !self.base(a).is_ok_and(|b| b.weapon.is_some())) {
                return err(format!("{what}: arms `{arms}` is no weapon of items.json"));
            }
            for a in &t.abilities {
                self.check_trade_ability(&what, t, a)?;
            }
            if let Some(id) = t.answers.keys().find(|id| t.abilities.iter().all(|a| &a.id != *id)) {
                return err(format!("{what}: an answer to `{id}`, which it does not have"));
            }
        }
        for (id, class) in &self.classes {
            if let Some(s) = class.rotation.iter().find(|s| s.aim != Aim::Foe) {
                return err(format!("class `{id}` `{}`: only a mob's rotation aims at friends", s.ability));
            }
        }
        let creatures = (self.bestiary.creatures.iter()).map(|c| (&c.id, &c.trade));
        let bosses = (self.bestiary.bosses.iter()).map(|b| (&b.id, &b.trade));
        for (id, trade) in creatures.chain(bosses) {
            if let Some(t) = trade {
                self.mob_trade(t).map_err(|e| LoadError(format!("bestiary.json `{id}`: {}", e.0)))?;
            }
        }
        Ok(())
    }

    /// An ability of a trade is used, waits between uses, and its answer is
    /// one its numbers allow.
    fn check_trade_ability(&self, what: &str, t: &MobTrade, a: &Ability) -> Result<(), LoadError> {
        let what = format!("{what} `{}`", a.id);
        if a.cooldown <= 0.0 {
            return err(format!("{what}: a mob has no mana, so it needs a cooldown"));
        }
        if t.rotation.iter().all(|s| s.ability != a.id) {
            return err(format!("{what}: is not in the rotation"));
        }
        let Some(answer) = t.answers.get(&a.id) else {
            return err(format!("{what}: has no answer: what does a player do about it?"));
        };
        let fits = match answer {
            Answer::Interrupt => a.cast >= SLOWEST_ANSWER_S,
            Answer::StepAside => a.cast >= SLOWEST_ANSWER_S && a.dodgeable || a.effects.ground.is_some(),
            Answer::LookAway => a.dodgeable && a.requires.contains(&Condition::TargetFaces),
            Answer::KeepFacing => a.dodgeable && a.requires.contains(&Condition::TargetTurnsBack),
            _ => true,
        };
        if !fits {
            return err(format!(
                "{what}: nobody can {answer:?} it: it needs a cast of {SLOWEST_ANSWER_S} s, `dodgeable` as well to step aside, and `target_faces` or `target_turns_back` in `requires` to turn"
            ));
        }
        Ok(())
    }
}

/// A cast shorter than this ends before most people have seen it.
const SLOWEST_ANSWER_S: f32 = 1.2;
