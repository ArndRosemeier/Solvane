//! How a crew behaves (`ai.json` `crew`), and what a save keeps of one. A crew is the
//! people of a den: some stay at home, the others walk rounds in pairs.
use crate::load::LoadError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CrewAi {
    /// They come upon a body from this near (m), when nothing is in between.
    pub find_m: f32,
    /// A body nobody has found lies this long (s).
    pub body_s: f32,
    /// A round takes this many times what it should before the others miss the pair.
    pub overdue: f32,
    /// How long (s) they stay uneasy after they found or missed somebody.
    pub uneasy_s: f32,
    /// How much farther they notice a visitor meanwhile, and under an alarm.
    pub uneasy_notice: f32,
    /// How near each other a pair walks then (share of its places in the file).
    pub uneasy_close: f32,
    /// An alarm ends this long (s) after they last saw a visitor.
    pub calm_s: f32,
    /// Hunters and whoever hurries home walk this many times as fast.
    pub hurry: f32,
    /// Hunters look round this long (s) where the visitor was seen last.
    pub hunt_look_s: f32,
    /// No more of them than this join one fight because their own call them.
    pub fight_at_once: usize,
    /// Under an alarm this long (s) they are at a loss, and so are they at once when
    /// only `last_few` are left. What they do then is the crew's own `at_loss`.
    pub at_loss_s: f32,
    pub last_few: usize,
    /// The dead of a crew, and whoever left, come back no sooner than this (s) after
    /// the last visitor left.
    pub absent_s: f32,
    /// Of a crew that `calls`, one pair in this time (s) is heard on its way home.
    pub call_every_s: f32,
    /// Of a crew that `scents`: blood spilt within `scent_m` of one of its ways draws the next of
    /// them after `scent_s`, unless none of them was free for `scent_lasts_s`. It feeds for
    /// `feeds_s` and notices only this share as far meanwhile.
    pub scent_m: f32,
    pub scent_s: f32,
    pub scent_lasts_s: f32,
    pub feeds_s: f32,
    pub feeds_notice: f32,
    /// Of a crew of `neighbours`: a fight within `hears_m` of where a household sits is heard there
    /// after `noise_s`. It comes `comes_s` after the fight, or into one that has lasted `joins_s`
    /// with a single enemy, and has forgotten it after `heard_s`.
    pub hears_m: f32,
    pub noise_s: f32,
    pub comes_s: f32,
    pub joins_s: f32,
    pub heard_s: f32,
    /// What a pair that goes `veiled` wears. It ends within `veil_drops_m` of whoever they fight, or as
    /// soon as they are hurt or begin a cast, and is back `veil_back_s` after the fight.
    pub veil: crate::data::StatusDef,
    pub veil_drops_m: f32,
    pub veil_back_s: f32,
    /// What whoever is near reads of them, by kind: the first list that names a tag of the
    /// speaker's family and has the word. The last names no tag and has every word.
    pub says: Vec<CrewLines>,
    pub note: String,
}

/// How one kind of creature speaks as a crew (`ai.json` `crew.says`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CrewLines {
    /// Family tags (`mobs.json`) it holds for.
    pub tags: Vec<String>,
    /// By word (the game's `CrewWord`): what comes after the name.
    pub words: BTreeMap<String, String>,
}

impl CrewAi {
    /// What a creature with these family tags does, in words for the log.
    pub fn says(&self, tags: &[String], word: &str) -> Option<&str> {
        let theirs = |l: &&CrewLines| l.tags.is_empty() || l.tags.iter().any(|t| tags.contains(t));
        self.says.iter().filter(theirs).find_map(|l| l.words.get(word)).map(String::as_str)
    }

    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        let sizes = [
            self.find_m, self.body_s, self.overdue, self.uneasy_s, self.uneasy_notice, self.uneasy_close,
            self.calm_s, self.hurry, self.hunt_look_s, self.at_loss_s, self.absent_s,
            self.call_every_s, self.scent_m, self.scent_s, self.scent_lasts_s, self.feeds_s, self.feeds_notice,
            self.hears_m, self.noise_s, self.comes_s, self.joins_s, self.heard_s,
            self.veil_drops_m, self.veil_back_s,
        ];
        if sizes.into_iter().all(|n| n.is_finite() && n > 0.) && self.overdue >= 1. && self.fight_at_once > 0 {
            Ok(())
        } else {
            Err(LoadError("ai.crew needs positive values and an overdue of 1 or more".into()))
        }
    }
}

/// How nests hatch and graves open (`ai.json` `nests`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NestAi {
    /// The next of them come this long (s) after the last, while a visitor is near.
    pub every_s: f32,
    /// Near means this many times as far as what wakes it.
    pub stays_awake: f32,
    /// No more of one nest than this are out at once.
    pub at_once: usize,
    /// Where they rise again, one who fell gets up after this long (s), with this share of
    /// its health.
    pub rises_s: f32,
    pub rises_health: f32,
    /// One that nobody has hurt for this long (s) is whole again.
    pub mends_s: f32,
    /// An alarm bell that hears a fight rings this often (s).
    pub rings_every_s: f32,
    /// A rite that nobody disturbs is over after this long (s).
    pub rite_s: f32,
    /// What one sees of it on the bowl: one more of it with every part of the rite that is sung.
    /// It outlasts one part a little, so that the light sinks when they stop.
    pub rite: crate::data::StatusDef,
    /// Holds whoever gets up off the ground while it does.
    pub gets_up: crate::data::StatusDef,
    pub creeps: CreepAi,
    pub note: String,
}

/// How rot creeps over the floor out of a knot (`creeps` of a nest).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CreepAi {
    /// It reaches so much farther (m) each time.
    pub step_m: f32,
    /// Seconds from one step to the next. The next edge shows for `warns_s` before it counts.
    pub every_s: f32,
    pub warns_s: f32,
    /// What it does each second to a visitor who stands in it.
    pub inside: crate::data::Effects,
    /// Whoever of its kind stands in it has this.
    pub mends: crate::data::StatusDef,
    /// Its kind: one of these tags of a family.
    pub mends_tags: Vec<String>,
}

impl CreepAi {
    /// The patch as far as `radius`, until the next one takes its place.
    pub fn patch(&self, radius: f32) -> crate::data::GroundFx {
        crate::data::GroundFx {
            kind: "rot".into(),
            at: crate::data::ObjectAt::User,
            radius,
            delay: self.warns_s,
            duration: self.every_s,
            inside: self.inside.clone(),
            lit_by: None,
            lit: None,
            springs: false,
        }
    }
}

impl NestAi {
    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        let c = &self.creeps;
        if !(c.step_m > 0. && c.warns_s >= 1. && c.every_s > c.warns_s) {
            return Err(LoadError("ai.nests.creeps needs a step and at least a second of warning, less than `every_s`".into()));
        }
        let sizes = [self.every_s, self.stays_awake, self.rises_s, self.rises_health, self.mends_s, self.rings_every_s, self.rite_s];
        if sizes.into_iter().all(|n| n.is_finite() && n > 0.) && self.rises_health <= 1. && self.at_once > 0 && self.rite.max_stacks > 1 && self.rite.duration > self.rite_part_s() {
            Ok(())
        } else {
            Err(LoadError("ai.nests needs positive values, rises_health up to 1, and a rite in parts that last longer than one is sung".into()))
        }
    }

    /// So long (s) one part of a rite is sung.
    pub fn rite_part_s(&self) -> f32 {
        self.rite_s / self.rite.max_stacks as f32
    }
}

/// What the dark hour of a place does to whoever lives there (`ai.json` `dark_hour`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DarkHourAi {
    /// It lasts as long as the light does.
    pub stronger: crate::data::StatusDef,
    pub note: String,
}

/// Whoever waits under a roof and drops, or as a statue and wakes (`ai.json` `hangs`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HangAi {
    /// The fall takes this long (s).
    pub drops_s: f32,
    /// Down on the floor it gathers itself for so long (s) before it strikes.
    pub gathers_s: f32,
    /// A statue needs this long (s) to wake, before it takes a step or strikes.
    pub wakes_s: f32,
    /// Whoever crouches behind cover needs this long (s) to be up, before it takes a step or strikes.
    pub springs_s: f32,
    /// No bird sings so near (m) somebody who crouches in wait.
    pub hushes_m: f32,
    /// Home again, it rests this long (s) and climbs back up when nobody is within `clear_m`.
    pub rests_s: f32,
    pub clear_m: f32,
    pub climbs_s: f32,
    /// None lets go over a visitor whom so many fight already.
    pub at_once: usize,
    /// Whoever has one of these tags does not cling: a rope round the waist holds it.
    pub on_a_rope: Vec<String>,
    /// For whoever has one of these tags down is up: it stands on the roof as others do on the floor, and
    /// needs neither thread nor rope.
    pub upside_down: Vec<String>,
    pub fire_eaters: FireEaters,
    pub note: String,
}

/// Who drinks the light of the lamps round it: they burn low where it is, and well again when it
/// has gone. Under a roof it hangs by its feet, head down, and cinders fall from its mouth.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FireEaters {
    /// Whoever has one of these tags.
    pub tags: Vec<String>,
    /// Lamps this near (m) burn low, at this share of their strength while it waits.
    pub lamps_m: f32,
    pub waits: f32,
    /// The same while it is down on the floor: one has to see the fight.
    pub fights: f32,
}

impl HangAi {
    /// Whether a rope holds somebody with those tags, and no claws.
    pub fn roped(&self, has: impl Fn(&str) -> bool) -> bool {
        self.on_a_rope.iter().any(|tag| has(tag))
    }

    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        let sizes = [self.drops_s, self.gathers_s, self.wakes_s, self.rests_s, self.clear_m, self.climbs_s];
        let eats = &self.fire_eaters;
        let shares = [eats.waits, eats.fights].into_iter().all(|n| (0. ..=1.).contains(&n));
        if sizes.into_iter().chain([eats.lamps_m]).all(|n| n.is_finite() && n > 0.) && shares && self.at_once > 0 {
            Ok(())
        } else {
            Err(LoadError("ai.hangs needs positive values, and shares of light from 0 to 1".into()))
        }
    }
}

/// What a crew remembers over a save. Its dead are with everybody else's, and where
/// its pairs are follows from the clock.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct SavedCrew {
    /// Seconds left of its unease.
    pub uneasy_s: f32,
    pub alarm: Option<SavedAlarm>,
    /// Pairs whose loss it knows of.
    pub known: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SavedAlarm {
    /// Up since so many seconds, and for so many more.
    pub since_s: f32,
    pub left_s: f32,
    /// Where they last saw a visitor.
    pub seen: [f32; 3],
}
