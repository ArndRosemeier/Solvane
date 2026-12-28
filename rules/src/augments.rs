//! Ability augments (Arnd, 2026-12-10; design page
//! <https://claude.ai/artifact/4T959zcVS27KaDgi6soTYW>).
//!
//! A level at which the class learns no new ability gives an augment point.
//! A point puts an augment from `augments.json` onto
//! an ability the character has: a weaker second effect, run by the same seam
//! as the ability's own (`Sheet::augments`, applied in `Fight::finish`).
//!
//! An augment carries its own price, added to the ability: cast time (`cast_s`)
//! and cost (`cost_pct` of what the ability already costs). Neutral augments
//! are weak and cost nothing, so an instant can stay instant. Taking the same
//! augment on the same ability again raises its rank: magnitude and price grow.
//! There is no cap; the rising price is the limit.
//!
//! How strong an augment is follows the ability it sits on: amounts (damage,
//! healing, shields) scale with the ability's weight, from its cast time and
//! cooldown, so a snare-and-burn on a 3 s strike is small and on a 30 s nuke
//! large. Percentages (slows, debuffs) follow the rank and the rune (its grade and level) alone.
//! Amounts grow with the character on their own (weapon and spell parts).

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::data::{
    Ability, Amount, Effects, Periodic, Rank, Rarity, Resource, Stat, StatMod, StatusDef,
    TargetKind, Who,
};
use crate::inventory::Goods;
use crate::load::{err, LoadError, Rules};
use crate::rng::Rng;
use crate::sheet::{parse_rarity, rarity_key, Sheet};

/// `augments.json`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AugmentsFile {
    pub note: String,
    pub respec: Respec,
    pub rank: RankRule,
    pub weight: WeightRule,
    /// All augment refunds together may restore this fraction of a flow
    /// spell's mana cost, or of its base mana return if it spends only Ley.
    pub flow_refund_cap: f32,
    pub augments: Vec<AugmentDef>,
    /// The augments each class may use, by class id. Every class has a pool.
    pub pools: BTreeMap<String, Vec<String>>,
    /// Where priced augments come from: runes from kills and vendors.
    pub runes: RuneRule,
}

/// Priced augments are not given by levels (Arnd, 2026-12-12): they come as
/// runes, found on a kill or (rarely) bought. A rune is a thing (Arnd,
/// 2026-12-16): set into an ability it is that augment there, once, using a
/// point like every augment; taken out it goes back to the bags whole, to be
/// set somewhere else. Neutral (free) augments need no rune.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RuneRule {
    #[serde(default)]
    pub note: String,
    /// The rune's name, `{name}` being the augment's.
    pub item_name: String,
    /// Chance a kill of this rank leaves a rune for its looter.
    pub drop_chance: BTreeMap<Rank, f32>,
    /// Chance that such a rune comes with a second one. Ranks not named: never.
    #[serde(default)]
    pub second_chance: BTreeMap<Rank, f32>,
    /// Share of dropped runes taken from the looter's own class pool (the
    /// rest from every priced augment, for trading or selling).
    pub class_bias: f32,
    /// Value of a legacy rune, independent of its baseline strength.
    pub value_rarity: Rarity,
    strength: BTreeMap<Rarity, f32>,
    /// Levels of the slain foe (or the market) that make one rune level.
    pub level_span: u32,
    /// Strength of each rune level, times the grade's; the last is whole.
    pub level_strength: Vec<f32>,
    /// Conditional percentages, in GRADES order. The drop roll is unchanged.
    drop_grades: BTreeMap<Rank, [u8; 4]>,
    vendor_grades: [u8; 4],
    /// Chance a vendor lays out one rune on a given Solvanic day.
    pub vendor_chance: f32,
    /// Stone, for one.
    pub weight: f32,
}

/// Goods kind of a rune (`economy.json` → `inventory.stack`).
pub const RUNE_KIND: &str = "augment";

const GRADES: [Rarity; 4] = [
    Rarity::Uncommon,
    Rarity::Rare,
    Rarity::Exquisite,
    Rarity::Mythic,
];

/// What saves before runes were things (0.495) had learned: the best grade
/// per augment. Read only: joining such a save turns it into runes
/// (`host_save.rs`).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(try_from = "SavedRunes")]
pub struct RuneBook(BTreeMap<String, Rarity>);

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedRunes {
    Graded(BTreeMap<String, Rarity>),
    Legacy(std::collections::BTreeSet<String>),
}

impl TryFrom<SavedRunes> for RuneBook {
    type Error = &'static str;

    fn try_from(saved: SavedRunes) -> Result<Self, Self::Error> {
        match saved {
            SavedRunes::Graded(book) if book.values().all(|g| GRADES.contains(g)) => Ok(Self(book)),
            SavedRunes::Graded(_) => Err("Invalid learned rune grade"),
            SavedRunes::Legacy(ids) => {
                let mut book = Self::default();
                for id in ids {
                    book.insert(id);
                }
                Ok(book)
            }
        }
    }
}

impl RuneBook {
    pub fn grade(&self, id: &str) -> Option<Rarity> {
        self.0.get(id).copied()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.0.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Augment id and grade, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Rarity)> {
        self.0.iter().map(|(id, g)| (id.as_str(), *g))
    }

    /// Grandfathered picks and baseline grants never replace a better rune.
    pub fn insert(&mut self, id: String) -> bool {
        if let std::collections::btree_map::Entry::Vacant(slot) = self.0.entry(id) {
            slot.insert(Rarity::Uncommon);
            true
        } else {
            false
        }
    }
}

/// Taking augments off and putting them on, out of combat only.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Respec {
    /// Seconds to take every augment off one ability (points go back to the pool).
    pub refund_s: f32,
    /// Seconds to apply a new set to one ability.
    pub apply_s: f32,
    #[serde(default)]
    pub note: String,
}

/// Rank n (the same augment n times on one ability): magnitude
/// × (1 + `magnitude_step` × (n − 1)), price × (1 + `price_step` × (n − 1)).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RankRule {
    pub magnitude_step: f32,
    pub price_step: f32,
}

/// An ability's weight: (cast × `cast` + cooldown × `cooldown`) / `divisor`,
/// held between `min` and `max`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WeightRule {
    pub cast: f32,
    pub cooldown: f32,
    pub divisor: f32,
    pub min: f32,
    pub max: f32,
}

/// What an ability must do for an augment to fit it.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Fits {
    /// Any ability.
    Any,
    /// Abilities aimed at a foe.
    Enemy,
    /// Abilities that deal direct damage.
    Damage,
    /// Abilities that heal.
    Heal,
    /// Abilities the user aims at itself (buffs, wards, heals).
    #[serde(rename = "self")]
    Caster,
    /// On/off powers (songs, forms): the augment changes what the power
    /// holds while it is on (`amplify`, extra stats on the user), never a
    /// second effect on use, so switching off stays free.
    Toggle,
    /// Summoning abilities (Arnd, 2026-12-12: a pet is cast rarely, so an
    /// effect on the cast means nothing). A pet augment holds while the pet
    /// lives: its statuses `on` `pet` are stat mods on the pet, those `on`
    /// `self` a small bonus on the caster. Summons take only these, and these
    /// go only on summons.
    Pet,
}

/// The price of one rank, added to the ability.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Price {
    /// Seconds of cast time added (an instant becomes a cast).
    pub cast_s: f32,
    /// Fraction added to every cost the ability has (0.2 = 20% dearer).
    pub cost_pct: f32,
    /// Pet augments only: the caster's pools refill this much slower while
    /// the pet is out (0.08 = 8% slower). A pet is summoned rarely, so its
    /// augments are paid while it lives, not when it is cast.
    pub regen_pct: f32,
}

impl Price {
    pub fn is_free(&self) -> bool {
        self.cast_s <= 0.0 && self.cost_pct <= 0.0 && self.regen_pct <= 0.0
    }
}

/// What a summon's pet augments give while its pet lives (`Sheet::pet_boons`,
/// by pet kind): toggles on the pet, and toggles on the caster (its bonuses
/// and the regen price). Every status is `on` `self` of the one who holds it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PetBoon {
    pub pet: Vec<StatusDef>,
    pub owner: Vec<StatusDef>,
}

/// Status ids of pet boons start with this (the caster's come off when the pet goes).
pub const PET_BOON: &str = "pet_boon_";

/// One entry of the catalogue.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AugmentDef {
    pub id: String,
    pub name: String,
    /// What it does, for the tooltip (numbers at weight 1, rank 1).
    pub text: String,
    pub fits: Fits,
    #[serde(default)]
    pub price: Price,
    /// Toggle augments only: the power's own effects (its stats, pulses,
    /// shields; not a cost like Lich Form's drain) grow by this fraction per rank step.
    #[serde(default)]
    pub amplify: f32,
    /// Full cleanses have no magnitude to scale. Only their surcharge falls.
    #[serde(default)]
    grade_discount: bool,
    /// The second effect at weight 1 and rank 1. A resource of `power` means
    /// the class's main pool (its first pool). On a toggle augment: only the
    /// `mods` of its statuses count, added to the power's own status.
    pub effects: Effects,
}

impl AugmentDef {
    pub fn grade_reduces_price(&self) -> bool {
        self.grade_discount
    }
}

/// The augments a character has put on its abilities: ability id → augment
/// ids, a repeated id being a higher rank. What a save keeps.
pub type Picks = BTreeMap<String, Vec<String>>;

/// One augment on one ability, at its rank.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub augment: String,
    pub rank: u32,
    /// The make of each pick that makes it (plain for neutral ones).
    pub makes: Vec<RuneMake>,
}

/// What decides how strong a rune is: its grade (luck) and its level (from
/// the level of what left it, `Rules::rune_level_at`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuneMake {
    pub grade: Rarity,
    /// 1 is the lowest. None: a rune from before runes had levels (1.005),
    /// or a priced augment named plainly (the simulator); full strength.
    pub level: Option<u32>,
}

impl RuneMake {
    /// Uncommon and of full strength.
    pub const PLAIN: RuneMake = RuneMake {
        grade: Rarity::Uncommon,
        level: None,
    };

    /// From the part of a rune's id before the `:`, `rare3` (grade and level).
    fn parse(tag: &str) -> Option<RuneMake> {
        let word = tag.trim_end_matches(|c: char| c.is_ascii_digit());
        let grade = parse_rarity(word).ok().filter(|g| GRADES.contains(g))?;
        let level = match &tag[word.len()..] {
            "" => None,
            n => Some(n.parse().ok().filter(|l| *l > 0)?),
        };
        Some(RuneMake { grade, level })
    }
}

/// Whether a pick is a rune set into the ability (the rune's own goods id,
/// `augment_<grade><level>:<id>_<value>`) rather than a neutral augment's id.
pub fn is_rune_pick(pick: &str) -> bool {
    pick.starts_with("augment_")
}

/// The augment a pick puts on: a neutral augment's id, or the augment of
/// the rune whose id the pick is.
pub fn pick_augment(pick: &str) -> &str {
    match pick.strip_prefix("augment_").and_then(|r| r.rsplit_once('_')) {
        Some((key, _value)) => key.split_once(':').map_or(key, |(_, id)| id),
        None => pick,
    }
}

/// A pick's make: the rune's own; plain for a rune from before grades, for a
/// priced augment named plainly (the simulator) and for neutral picks (which
/// no make touches).
pub fn pick_make(pick: &str) -> RuneMake {
    pick.strip_prefix("augment_")
        .and_then(|r| r.rsplit_once('_'))
        .and_then(|(key, _)| key.split_once(':'))
        .and_then(|(tag, _)| RuneMake::parse(tag))
        .unwrap_or(RuneMake::PLAIN)
}

/// Ranks of one ability's picks, in the order first taken: picks of the
/// same augment (two runes of Searing, say) make one augment of a higher rank.
pub fn ranks(picks: &[String]) -> Vec<Placed> {
    let mut out: Vec<Placed> = Vec::new();
    for pick in picks {
        let id = pick_augment(pick);
        let make = pick_make(pick);
        match out.iter_mut().find(|p| p.augment == id) {
            Some(p) => {
                p.rank += 1;
                p.makes.push(make);
            }
            None => out.push(Placed {
                augment: id.to_string(),
                rank: 1,
                makes: vec![make],
            }),
        }
    }
    out
}

impl Rules {
    pub fn augment(&self, id: &str) -> Result<&AugmentDef, LoadError> {
        self.augments
            .augments
            .iter()
            .find(|a| a.id == id)
            .ok_or_else(|| LoadError(format!("unknown augment `{id}`")))
    }

    /// Whether `id` comes only as a rune (every priced augment); neutral ones
    /// come with the levels and are put on with points.
    pub fn needs_rune(&self, id: &str) -> Result<bool, LoadError> {
        Ok(!self.augment(id)?.price.is_free())
    }

    /// Whether a pick spends one of the character's augment points: every
    /// pick does, a rune too (Arnd, 2026-12-16: a rune needs both the thing
    /// and a free point).
    pub fn takes_point(&self, _pick: &str) -> bool {
        true
    }

    /// Augment points spent by `picks`.
    pub fn points_spent<'a>(&self, picks: impl IntoIterator<Item = &'a String>) -> usize {
        picks.into_iter().filter(|p| self.takes_point(p)).count()
    }

    /// A rune as they were before grades and levels, with its original id and
    /// copper value (old saves still hold such).
    pub fn rune(&self, id: &str, level: u32) -> Result<Goods, LoadError> {
        self.make_rune(id, level, None)
    }

    /// The rune of `grade` that a foe (or a market) of `level` leaves.
    pub fn graded_rune(&self, id: &str, level: u32, grade: Rarity) -> Result<Goods, LoadError> {
        if !GRADES.contains(&grade) {
            return err("Common is not a rune grade");
        }
        self.make_rune(id, level, Some(grade))
    }

    fn make_rune(&self, id: &str, level: u32, grade: Option<Rarity>) -> Result<Goods, LoadError> {
        let def = self.augment(id)?;
        let r = &self.augments.runes;
        let value = self.item_value(level.max(1), grade.unwrap_or(r.value_rarity));
        let id = match grade {
            Some(g) => {
                let (grade, step) = (rarity_key(g), self.rune_level_at(level));
                format!("augment_{grade}{step}:{id}_{value}")
            }
            None => format!("augment_{id}_{value}"),
        };
        Ok(self.rune_goods(def, id, value))
    }

    fn rune_goods(&self, def: &AugmentDef, id: String, value: u64) -> Goods {
        let r = &self.augments.runes;
        Goods {
            id,
            name: r.item_name.replace("{name}", &def.name),
            kind: RUNE_KIND.into(),
            value,
            weight: r.weight,
        }
    }

    /// The make is explicit, never inferred from a price or display name.
    fn decode_rune(&self, g: &Goods) -> Option<(&AugmentDef, RuneMake)> {
        if g.kind != RUNE_KIND {
            return None;
        }
        let (key, value) = g.id.strip_prefix("augment_")?.rsplit_once('_')?;
        if value.parse::<u64>().ok()? != g.value {
            return None;
        }
        let (id, make) = match key.split_once(':') {
            Some((tag, id)) => (id, RuneMake::parse(tag)?),
            None => (key, RuneMake::PLAIN),
        };
        let def = self.augment(id).ok()?;
        (!def.price.is_free()).then_some((def, make))
    }

    pub fn rune_augment(&self, g: &Goods) -> Option<&AugmentDef> {
        self.decode_rune(g).map(|(def, _)| def)
    }

    pub fn rune_grade(&self, g: &Goods) -> Option<Rarity> {
        self.rune_make(g).map(|m| m.grade)
    }

    pub fn rune_make(&self, g: &Goods) -> Option<RuneMake> {
        self.decode_rune(g).map(|(_, make)| make)
    }

    /// The rune level that a foe (or a market) of `level` leaves, from 1.
    pub fn rune_level_at(&self, level: u32) -> u32 {
        let step = level.saturating_sub(1) / self.augments.runes.level_span + 1;
        step.min(self.top_rune_level())
    }

    pub fn top_rune_level(&self) -> u32 {
        self.augments.runes.level_strength.len() as u32
    }

    /// A rune's level as it is shown: one from before levels is as strong as
    /// the highest.
    pub fn rune_level(&self, make: RuneMake) -> u32 {
        let top = self.top_rune_level();
        make.level.map_or(top, |l| l.min(top))
    }

    /// The pick a rune makes when it is set into an ability: its own id, so
    /// taking it out gives back the very same rune (grade, level and value).
    pub fn rune_pick(&self, g: &Goods) -> Option<String> {
        self.decode_rune(g).map(|_| g.id.clone())
    }

    /// The rune a pick holds (None for a neutral pick): what taking it out
    /// of its ability gives back.
    pub fn pick_rune(&self, pick: &str) -> Option<Goods> {
        if !is_rune_pick(pick) {
            return None;
        }
        let (_, value) = pick.rsplit_once('_')?;
        let def = self.augment(pick_augment(pick)).ok()?;
        let g = self.rune_goods(def, pick.to_string(), value.parse().ok()?);
        self.decode_rune(&g).map(|_| g)
    }

    /// The augment a rune holds, if `class` may set it into an ability (its
    /// pool has it); otherwise why not, in words.
    pub fn usable_rune(&self, class: &str, g: &Goods) -> Result<&AugmentDef, String> {
        let def = self.rune_augment(g).ok_or("That is not a rune.")?;
        if !(self.augments.pools.get(class)).is_some_and(|p| p.contains(&def.id)) {
            return Err(format!("A {class} cannot use {}.", def.name));
        }
        Ok(def)
    }

    /// The abilities of `class` that take augment `aug`, in the order they
    /// are learned, those of later levels too: what a rune is worth to that class.
    pub fn abilities_for(&self, class: &str, aug: &str) -> Vec<&Ability> {
        let mut out: Vec<&Ability> = (self.classes.get(class).into_iter())
            .flat_map(|c| &c.abilities)
            .filter(|a| self.augment_fits(class, a, aug).is_ok())
            .collect();
        out.sort_by_key(|a| a.level);
        out
    }

    /// How strong a rune is: its level's strength times its grade's.
    pub fn rune_strength(&self, make: RuneMake) -> f32 {
        let r = &self.augments.runes;
        let level = r.level_strength[self.rune_level(make) as usize - 1];
        level * self.grade_strength(make.grade)
    }

    fn grade_strength(&self, grade: Rarity) -> f32 {
        let known = self.augments.runes.strength.get(&grade);
        known.copied().unwrap_or(1.0)
    }

    /// Effect and surcharge multipliers for one rune of `make` at `rank`
    /// (for its card and the book's preview).
    pub fn rune_factors(&self, def: &AugmentDef, rank: u32, make: RuneMake) -> (f32, f32) {
        self.factors(def, rank, self.rune_strength(make))
    }

    /// Effect and surcharge multipliers of a placed augment: its rank and,
    /// for a priced one, the mean strength of the runes that make it.
    pub fn placed_factors(&self, def: &AugmentDef, p: &Placed) -> (f32, f32) {
        let strength = if p.makes.is_empty() {
            1.0
        } else {
            p.makes.iter().map(|m| self.rune_strength(*m)).sum::<f32>() / p.makes.len() as f32
        };
        self.factors(def, p.rank, strength)
    }

    fn factors(&self, def: &AugmentDef, rank: u32, strength: f32) -> (f32, f32) {
        let r = &self.augments.rank;
        let n = rank.saturating_sub(1) as f32;
        let mag = 1.0 + r.magnitude_step * n;
        let price = 1.0 + r.price_step * n;
        let strength = if def.price.is_free() { 1.0 } else { strength };
        if def.grade_reduces_price() {
            (mag, price / strength)
        } else {
            (mag * strength, price)
        }
    }

    /// Every priced augment, in catalogue order (what runes can teach).
    fn priced(&self, pool: Option<&Vec<String>>) -> Vec<&str> {
        (self.augments.augments.iter())
            .filter(|a| !a.price.is_free())
            .filter(|a| pool.is_none_or(|p| p.contains(&a.id)))
            .map(|a| a.id.as_str())
            .collect()
    }

    /// The runes a kill of `rank` at `level` leaves its looter: none, one or
    /// (`second_chance`) two. Their own random stream (from `seed`), so the
    /// rest of a drop never changes.
    pub fn roll_runes(
        &self,
        rank: Rank,
        level: u32,
        looter_class: Option<&str>,
        seed: u64,
    ) -> Result<Vec<Goods>, LoadError> {
        let r = &self.augments.runes;
        let mut rng = Rng::new(seed ^ 0x5255_4e45_u64.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let own = looter_class.and_then(|c| self.augments.pools.get(c));
        let mut runes = vec![];
        for chances in [&r.drop_chance, &r.second_chance] {
            if !rng.chance(chances.get(&rank).copied().unwrap_or(0.0)) {
                break;
            }
            let pool = own.filter(|_| rng.chance(r.class_bias));
            runes.extend(self.draw_rune(level, pool, &r.drop_grades[&rank], &mut rng)?);
        }
        Ok(runes)
    }

    /// The rune a vendor lays out (`vendor_seed`: its day's seed), if any:
    /// any priced augment, priced at `level` (its market's top).
    pub fn vendor_rune(&self, level: u32, vendor_seed: u64) -> Result<Option<Goods>, LoadError> {
        let mut rng = Rng::new(vendor_seed ^ 0x5645_4e44_u64.wrapping_mul(0xBF58_476D_1CE4_E5B9));
        if !rng.chance(self.augments.runes.vendor_chance) {
            return Ok(None);
        }
        self.draw_rune(level, None, &self.augments.runes.vendor_grades, &mut rng)
    }

    /// Roll grade last so existing seeds keep both the drop and its augment.
    fn draw_rune(
        &self,
        level: u32,
        pool: Option<&Vec<String>>,
        odds: &[u8; 4],
        rng: &mut Rng,
    ) -> Result<Option<Goods>, LoadError> {
        let from = self.priced(pool);
        if from.is_empty() {
            return Ok(None);
        }
        let id = from[(rng.next_u64() % from.len() as u64) as usize];
        let mut roll = rng.next_u64() % 100;
        for (grade, &percent) in GRADES.into_iter().zip(odds) {
            if roll < u64::from(percent) {
                return self.graded_rune(id, level, grade).map(Some);
            }
            roll -= u64::from(percent);
        }
        err("augments.json: rune grade percentages do not cover the roll")
    }

    /// The levels from 2 up to `level` at which `class` learns no new ability:
    /// each gives one augment point (Arnd, 2026-12-09, again 2026-12-27).
    /// Utilities and mastery tiers are no abilities. Giving a class another
    /// ability takes a point away: `drop_misfits` fits old characters to it.
    pub fn augment_levels(&self, class: &str, level: u32) -> Result<Vec<u32>, LoadError> {
        let abilities = &self.class(class)?.abilities;
        Ok((2..=level.min(self.progression.level_cap))
            .filter(|l| !abilities.iter().any(|a| a.level == *l))
            .collect())
    }

    /// Augment points a character of `class` has earned by `level`.
    pub fn augment_points(&self, class: &str, level: u32) -> Result<u32, LoadError> {
        Ok(self.augment_levels(class, level)?.len() as u32)
    }

    /// An ability's weight (see the module text).
    pub fn ability_weight(&self, ab: &Ability) -> f32 {
        let w = &self.augments.weight;
        ((ab.cast * w.cast + ab.cooldown * w.cooldown) / w.divisor).clamp(w.min, w.max)
    }

    /// Whether augment `aug` may go on `ab` for `class`; the reason when not.
    pub fn augment_fits(&self, class: &str, ab: &Ability, aug: &str) -> Result<(), LoadError> {
        let def = self.augment(aug)?;
        let pool = self
            .augments
            .pools
            .get(class)
            .ok_or_else(|| LoadError(format!("augments.json: no pool for class `{class}`")))?;
        if !pool.iter().any(|p| p == aug) {
            return err(format!("augment `{aug}` is not in the {class} pool"));
        }
        let ok = match def.fits {
            Fits::Any => true,
            Fits::Enemy => ab.target == TargetKind::Enemy,
            Fits::Damage => ab.effects.damage.is_some(),
            Fits::Heal => ab.effects.heal.is_some() || has_hot(&ab.effects),
            // A heal that can now reach a friend still accepts a saved self
            // augment. Its own 'on' keeps the extra effect on the caster.
            Fits::Caster => ab.target != TargetKind::Enemy,
            Fits::Toggle => ab.effects.switch,
            Fits::Pet => ab.effects.summon.is_some(),
        };
        if !ok {
            return err(format!(
                "augment `{aug}` ({:?}) does not fit `{}`",
                def.fits, ab.id
            ));
        }
        if ab.effects.switch != (def.fits == Fits::Toggle) {
            return err(format!(
                "augment `{aug}`: on/off powers like `{}` take only toggle augments, and toggle augments only go on them",
                ab.id
            ));
        }
        if ab.effects.summon.is_some() != (def.fits == Fits::Pet) {
            return err(format!(
                "augment `{aug}`: summons like `{}` take only pet augments, and pet augments only go on summons",
                ab.id
            ));
        }
        if ab.effects.portal.is_some() {
            return err(format!(
                "augment `{aug}`: `{}` opens a portal and takes no augments",
                ab.id
            ));
        }
        Ok(())
    }

    /// The ability as it is with these picks: its cast time and costs with
    /// every price added, and the scaled second effects. Only `apply_augments_with`
    /// installs them after bounding refunds with the sheet's level and gear.
    /// `main_pool` is the class's first pool (`power`).
    pub fn augmented(
        &self,
        class: &str,
        ab: &Ability,
        picks: &[String],
        main_pool: Option<Resource>,
    ) -> Result<(Ability, Vec<Effects>), LoadError> {
        let weight = self.ability_weight(ab);
        let mut out = ab.clone();
        let mut extra = Vec::new();
        let mut cost_pct = 0.0;
        for p in ranks(picks) {
            self.augment_fits(class, ab, &p.augment)?;
            let def = self.augment(&p.augment)?;
            if def.fits == Fits::Pet {
                // Held by the pet while it lives (`pet_boon`), not by the cast.
                continue;
            }
            let (mag, price) = self.placed_factors(def, &p);
            out.cast += def.price.cast_s * price;
            cost_pct += def.price.cost_pct * price;
            if def.fits == Fits::Toggle {
                toggled(&mut out.effects, def, mag);
            } else {
                extra.push(scaled(&def.effects, weight * mag, mag, main_pool, &def.id)?);
            }
        }
        for c in &mut out.costs {
            // Ley is counted in whole charges. A surcharge on a full discharge
            // would require more than the maximum. Mana and cast time still rise.
            if c.resource != Resource::LeyCharge {
                c.scale_by(1.0 + cost_pct);
                // More than the whole pool could never be paid (Lay on Hands).
                c.pct_of_max = c.pct_of_max.min(1.0);
            }
        }
        // An on/off power pays its upkeep at the same price.
        for st in &mut out.effects.statuses {
            if let Some(u) = &mut st.upkeep {
                u.scale_by(1.0 + cost_pct);
            }
        }
        Ok((out, extra))
    }

    /// What the pet augments among `picks` on summon `ab` give while its pet
    /// lives: pet mods × the rank's magnitude, caster mods the same, and the
    /// regen price (× the rank's price) as one more caster toggle.
    pub fn pet_boon(
        &self,
        class: &str,
        ab: &Ability,
        picks: &[String],
    ) -> Result<PetBoon, LoadError> {
        let mut boon = PetBoon::default();
        let mut regen = 0.0;
        for p in ranks(picks) {
            self.augment_fits(class, ab, &p.augment)?;
            let def = self.augment(&p.augment)?;
            if def.fits != Fits::Pet {
                continue;
            }
            let (mag, price) = self.placed_factors(def, &p);
            regen += def.price.regen_pct * price;
            for st in &def.effects.statuses {
                let mut held = st.clone();
                held.id = format!("{PET_BOON}{}_{}", def.id, st.id);
                held.toggle = true;
                held.duration = 0.0;
                held.on = Who::Caster;
                for m in &mut held.mods {
                    m.value *= mag;
                    m.per_level *= mag;
                }
                match st.on {
                    Who::Pet => boon.pet.push(held),
                    _ => boon.owner.push(held),
                }
            }
        }
        if regen > 0.0 {
            boon.owner.push(StatusDef {
                id: format!("{PET_BOON}price"),
                on: Who::Caster,
                duration: 0.0,
                toggle: true,
                tags: vec![],
                mods: vec![StatMod {
                    stat: Stat::RegenPct,
                    value: -regen,
                    per_level: 0.0,
                }],
                cc: None,
                periodic: None,
                absorb: None,
                upkeep: None,
                procs: vec![],
                group: None,
                max_stacks: 1,
                break_chance_on_hit: 0.0,
                charm_break_mult: 1.0,
                resist: None,
                unresistable: false,
                form: None,
                pastime: None,
            });
        }
        Ok(boon)
    }

    /// `picks` without what a `class` of `level` cannot have on its sheet:
    /// augments that no longer fit their ability (or the class, or are no
    /// longer in the catalogue), abilities the class has not at that level,
    /// and picks past its points. A save from before a rule change (summons
    /// took any augment before 0.338) and a character set to a lower level
    /// get those points back. Where the points no longer reach, the free
    /// augments give way before the runes.
    pub fn drop_misfits(&self, class: &str, level: u32, picks: &Picks) -> Picks {
        let (Ok(cl), Ok(points)) = (self.class(class), self.augment_points(class, level)) else {
            return picks.clone();
        };
        let fits = |ability: &String, id: &String| {
            let has = |a: &&Ability| &a.id == ability && a.level <= level;
            let ab = cl.abilities.iter().chain(&cl.utility_spells).find(has);
            ab.is_some_and(|ab| self.augment_fits(class, ab, pick_augment(id)).is_ok())
        };
        let mut placed: Vec<(&String, usize, &String)> = (picks.iter())
            .flat_map(|(ability, ids)| ids.iter().enumerate().map(move |(i, id)| (ability, i, id)))
            .filter(|(ability, _, id)| fits(ability, id))
            .collect();
        placed.sort_by_key(|(_, _, id)| self.pick_rune(id).is_none());
        let mut left = points as usize;
        placed.retain(|(_, _, id)| {
            let cost = self.points_spent([*id]);
            let pays = cost <= left;
            left -= if pays { cost } else { 0 };
            pays
        });
        placed.sort();
        let mut out = Picks::new();
        for (ability, _, id) in placed {
            out.entry(ability.clone()).or_default().push(id.clone());
        }
        out
    }

    /// Bound refunds once when building the sheet. Use the actual cost after
    /// discounts, price increases and level scaling, independent of pool size.
    fn limit_flow_refunds(
        &self,
        ab: &Ability,
        level: u32,
        pool: Resource,
        maximum: f32,
        extra: &mut [Effects],
    ) {
        let spent: f32 = ab
            .costs
            .iter()
            .filter(|c| c.resource == pool)
            .map(|c| self.combat.cost_at(ab, c, level).from_pool(maximum))
            .sum();
        let basis = if pool == Resource::Mana
            && spent == 0.0
            && ab.costs.iter().any(|c| c.resource == Resource::LeyCharge)
        {
            // Harvest can be used at zero mana. Its fixed exchange rate sets the limit.
            ab.effects
                .resources
                .iter()
                .filter(|r| r.resource == pool && r.on == Who::Caster)
                .map(|r| (r.amount + r.pct_of_max * maximum).max(0.0))
                .sum()
        } else {
            spent
        };
        let mut left = self.augments.flow_refund_cap * basis;
        for grant in extra.iter_mut().flat_map(|fx| &mut fx.resources) {
            if grant.resource == pool && grant.on == Who::Caster {
                let refund = grant.amount + grant.pct_of_max * maximum;
                if refund > 0.0 {
                    if refund > left {
                        grant.amount = left;
                        grant.pct_of_max = 0.0;
                    }
                    left -= refund.min(left);
                }
            }
        }
    }

    /// Puts a character's augment picks onto its sheet. Fails on an unknown
    /// ability or augment, one that does not fit, one outside the class pool,
    /// or more picks than the character has points (a rune takes one too).
    pub fn apply_augments(
        &self,
        sheet: &mut Sheet,
        class: &str,
        picks: &Picks,
    ) -> Result<(), LoadError> {
        let spent = self.points_spent(picks.values().flatten());
        let have = self.augment_points(class, sheet.level)? as usize;
        if spent > have {
            return err(format!(
                "{spent} augment points spent, but a level {} {class} has {have}",
                sheet.level
            ));
        }
        let main_pool = sheet.pools.first().map(|p| p.resource);
        for (ability, ids) in picks {
            if ids.is_empty() {
                continue;
            }
            let Some(slot) = sheet.abilities.iter_mut().find(|a| &a.id == ability) else {
                return err(format!(
                    "augments on `{ability}`, which a level {} {class} does not have",
                    sheet.level
                ));
            };
            let (ab, mut extra) = self.augmented(class, slot, ids, main_pool)?;
            for p in &sheet.pools {
                if p.starts_full || p.regen_combat + p.regen_combat_pct > 0. {
                    self.limit_flow_refunds(
                        &ab,
                        sheet.level,
                        p.resource,
                        sheet.pool_max[&p.resource],
                        &mut extra,
                    );
                }
            }
            if let Some(kind) = &slot.effects.summon {
                let boon = self.pet_boon(class, slot, ids)?;
                if boon != PetBoon::default() {
                    sheet.pet_boons.insert(kind.clone(), boon);
                }
            }
            *slot = Arc::new(ab);
            sheet
                .augments
                .entry(ability.clone())
                .or_default()
                .extend(extra);
        }
        Ok(())
    }

    fn validate_augment_prices(&self) -> Result<(), LoadError> {
        let a = &self.augments;
        if !(0.0..1.0).contains(&a.flow_refund_cap) {
            return err("augments.json: flow_refund_cap must be at least zero and below one");
        }
        let w = &a.weight;
        if !(w.divisor > 0.0 && w.min > 0.0 && w.min <= w.max) {
            return err("augments.json: weight needs divisor > 0 and 0 < min <= max");
        }
        if a.rank.magnitude_step < 0.0 || a.rank.price_step < 0.0 {
            return err("augments.json: rank steps must not be negative");
        }
        if a.respec.refund_s < 0.0 || a.respec.apply_s < 0.0 {
            return err("augments.json: respec times must not be negative");
        }
        Ok(())
    }

    /// Where runes come from and how strong they are.
    fn validate_runes(&self) -> Result<(), LoadError> {
        let runes = &self.augments.runes;
        let in01 = |x: f32| (0.0..=1.0).contains(&x);
        if !runes.item_name.contains("{name}")
            || !in01(runes.class_bias)
            || !in01(runes.vendor_chance)
            || (runes.drop_chance.values())
                .chain(runes.second_chance.values())
                .any(|p| !in01(*p))
            || runes.weight < 0.0
        {
            return err(
                "augments.json: runes needs `{name}` in item_name, chances in 0..1, weight >= 0",
            );
        }
        if runes.strength.len() != GRADES.len()
            || GRADES.iter().any(|g| !runes.strength.contains_key(g))
            || self.grade_strength(Rarity::Uncommon) != 1.0
            || GRADES
                .windows(2)
                .any(|g| self.grade_strength(g[0]) >= self.grade_strength(g[1]))
        {
            return err("augments.json: rune strengths must rise from Uncommon at 1.0 to Mythic");
        }
        let steps = &runes.level_strength;
        if runes.level_span == 0
            || steps.first().is_none_or(|s| *s <= 0.0)
            || steps.last() != Some(&1.0)
            || steps.windows(2).any(|s| s[0] >= s[1])
        {
            return err(
                "augments.json: runes needs level_span >= 1 and level_strength rising from above 0 to 1.0",
            );
        }
        if runes.drop_chance.keys().ne(runes.drop_grades.keys())
            || runes
                .drop_grades
                .values()
                .chain([&runes.vendor_grades])
                .any(|odds| odds.iter().copied().map(u16::from).sum::<u16>() != 100)
        {
            return err(
                "augments.json: every drop rank and vendors need rune grades summing to 100",
            );
        }
        if !self.economy.inventory.stack.contains_key(RUNE_KIND) {
            return err("economy.json: inventory.stack has no `augment` (runes)");
        }
        Ok(())
    }

    pub(crate) fn validate_augments(&self) -> Result<(), LoadError> {
        self.validate_augment_prices()?;
        let a = &self.augments;
        self.validate_runes()?;
        let mut seen = std::collections::BTreeSet::new();
        let pets = std::collections::BTreeSet::new();
        for d in &a.augments {
            if d.id.contains(':') || is_rune_pick(&d.id) {
                return err("augments.json: ':' and a leading `augment_` are reserved for runes");
            }
            if !seen.insert(d.id.as_str()) {
                return err(format!("augments.json: duplicate augment `{}`", d.id));
            }
            if d.price.cast_s < 0.0 || d.price.cost_pct < 0.0 {
                return err(format!("augments.json: `{}` has a negative price", d.id));
            }
            let fx = &d.effects;
            if d.grade_reduces_price() && (d.price.is_free() || fx.cleanse.is_none()) {
                return err(format!(
                    "augments.json: `{}` discounts only a priced cleanse",
                    d.id
                ));
            }
            if fx.summon.is_some() || fx.portal.is_some() || fx.switch || fx.movement.is_some() {
                return err(format!(
                    "augments.json: `{}` may not summon, open portals, switch or move",
                    d.id
                ));
            }
            if d.fits != Fits::Pet && d.price.regen_pct > 0.0 {
                return err(format!(
                    "augments.json: `{}`: only pet augments have a regen price",
                    d.id
                ));
            }
            if d.fits == Fits::Pet {
                let pet_ok = d.price.cast_s <= 0.0
                    && d.price.cost_pct <= 0.0
                    && fx.damage.is_none()
                    && fx.heal.is_none()
                    && fx.resources.is_empty()
                    && fx.cleanse.is_none()
                    && fx.threat.is_none()
                    && fx.cooldowns.is_empty()
                    && !fx.statuses.is_empty()
                    && fx.statuses.iter().all(|s| {
                        matches!(s.on, Who::Pet | Who::Caster)
                            && s.toggle
                            && !s.mods.is_empty()
                            && s.periodic.is_none()
                            && s.absorb.is_none()
                            && s.cc.is_none()
                            && s.upkeep.is_none()
                            && s.procs.is_empty()
                    });
                if !pet_ok {
                    return err(format!(
                        "augments.json: pet augment `{}` holds only stat mods `on` `pet` or `self` (toggles), priced in regen_pct alone",
                        d.id
                    ));
                }
            }
            if d.fits != Fits::Pet && fx.statuses.iter().any(|s| s.toggle) {
                return err(format!("augments.json: `{}` puts on a toggle", d.id));
            }
            crate::load::check_effects("augments.json", &d.id, fx, &pets)?;
            if d.amplify < 0.0 || (d.amplify > 0.0 && d.fits != Fits::Toggle) {
                return err(format!(
                    "augments.json: `{}`: amplify is for toggle augments and not negative",
                    d.id
                ));
            }
            let only_mods = fx.damage.is_none()
                && fx.heal.is_none()
                && fx.resources.is_empty()
                && fx.cleanse.is_none()
                && fx.threat.is_none()
                && fx.statuses.iter().all(|s| {
                    s.periodic.is_none()
                        && s.absorb.is_none()
                        && s.cc.is_none()
                        && s.procs.is_empty()
                });
            if d.fits == Fits::Toggle && !only_mods {
                return err(format!(
                    "augments.json: toggle augment `{}` may only add stat mods",
                    d.id
                ));
            }
        }
        for class in self.classes.keys() {
            if !a.pools.contains_key(class) {
                return err(format!("augments.json: class `{class}` has no pool"));
            }
        }
        for (class, pool) in &a.pools {
            let cl = self.classes.get(class).ok_or_else(|| {
                LoadError(format!("augments.json: pool for unknown class `{class}`"))
            })?;
            for id in pool {
                if !seen.contains(id.as_str()) {
                    return err(format!(
                        "augments.json: {class} pool names unknown augment `{id}`"
                    ));
                }
                if !cl
                    .abilities
                    .iter()
                    .any(|ab| self.augment_fits(class, ab, id).is_ok())
                {
                    return err(format!(
                        "augments.json: {class} pool has `{id}`, which fits none of its abilities"
                    ));
                }
                let def = self.augment(id)?;
                let uses_power = def
                    .effects
                    .resources
                    .iter()
                    .any(|r| r.resource == Resource::Power);
                if uses_power && cl.pools.is_empty() {
                    return err(format!(
                        "augments.json: `{id}` gives `power`, but class `{class}` has no pool"
                    ));
                }
            }
            if !pool
                .iter()
                .any(|id| self.augment(id).is_ok_and(|d| d.price.is_free()))
            {
                return err(format!(
                    "augments.json: the {class} pool has no neutral (free) augment"
                ));
            }
        }
        Ok(())
    }
}

fn has_hot(fx: &Effects) -> bool {
    fx.statuses
        .iter()
        .any(|s| matches!(s.periodic, Some(Periodic::Heal { .. })))
}

/// A toggle augment on an on/off power: its toggle statuses (and what they
/// pulse) grow by `amplify × mag`, and the augment's stat mods (× `mag`) join
/// the first toggle status on the user.
fn toggled(fx: &mut Effects, def: &AugmentDef, mag: f32) {
    let k = 1.0 + def.amplify * mag;
    let mods: Vec<_> = def
        .effects
        .statuses
        .iter()
        .flat_map(|s| s.mods.iter().cloned())
        .collect();
    let mut first = true;
    for st in fx.statuses.iter_mut().filter(|s| s.toggle) {
        amplify_status(st, k);
        if first {
            for mut m in mods.iter().cloned() {
                m.value *= mag;
                m.per_level *= mag;
                st.mods.push(m);
            }
            first = false;
        }
    }
}

fn amplify_status(st: &mut crate::data::StatusDef, k: f32) {
    for m in &mut st.mods {
        m.value *= k;
        m.per_level *= k;
    }
    if let Some(a) = &mut st.absorb {
        scale_amount(a, k);
    }
    match &mut st.periodic {
        Some(Periodic::Damage { total, .. }) | Some(Periodic::Heal { total, .. }) => {
            scale_amount(total, k)
        }
        Some(Periodic::Pulse { effects, .. }) => amplify_effects(effects, k),
        // A drain (Lich Form's health) is a cost: it does not grow.
        _ => {}
    }
}

fn amplify_effects(fx: &mut Effects, k: f32) {
    if let Some(d) = &mut fx.damage {
        scale_amount(&mut d.amount, k);
    }
    if let Some(h) = &mut fx.heal {
        scale_amount(&mut h.amount, k);
    }
    for st in &mut fx.statuses {
        amplify_status(st, k);
    }
}

fn scale_amount(a: &mut Amount, k: f32) {
    a.weapon *= k;
    a.spell *= k;
    a.max_hp_pct *= k;
    a.flat *= k;
}

/// The augment's effects at this strength: amounts × `amount_k`, stat
/// percentages × `pct_k`; `power` becomes the class's main pool. Status ids
/// are the augment's own, so the same augment on two abilities refreshes one status.
fn scaled(
    fx: &Effects,
    amount_k: f32,
    pct_k: f32,
    main_pool: Option<Resource>,
    id: &str,
) -> Result<Effects, LoadError> {
    let mut fx = fx.clone();
    if let Some(d) = &mut fx.damage {
        scale_amount(&mut d.amount, amount_k);
    }
    if let Some(h) = &mut fx.heal {
        scale_amount(&mut h.amount, amount_k);
    }
    for s in &mut fx.statuses {
        if let Some(a) = &mut s.absorb {
            scale_amount(a, amount_k);
        }
        match &mut s.periodic {
            Some(Periodic::Damage { total, .. }) | Some(Periodic::Heal { total, .. }) => {
                scale_amount(total, amount_k)
            }
            _ => {}
        }
        for m in &mut s.mods {
            m.value *= pct_k;
            m.per_level *= pct_k;
        }
    }
    for r in &mut fx.resources {
        r.amount *= amount_k;
        r.pct_of_max *= amount_k;
        if r.resource == Resource::Power {
            r.resource = main_pool.ok_or_else(|| {
                LoadError(format!(
                    "augment `{id}` gives `power` to a class with no pool"
                ))
            })?;
        }
    }
    Ok(fx)
}

#[test]
fn changing_grade_odds_keeps_the_same_drops_and_vendor_stock() {
    let mut r = crate::test_rules().clone();
    let rolls = |r: &Rules| {
        (0..64)
            .map(|seed| {
                let kill = r.roll_runes(Rank::Boss, 26, Some("wizard"), seed);
                let kill = kill.unwrap().pop();
                let sale = r.vendor_rune(26, seed).unwrap();
                [kill, sale]
            })
            .collect::<Vec<_>>()
    };
    let before = rolls(&r);
    let runes = &mut r.augments.runes;
    runes.drop_grades.insert(Rank::Boss, [0, 0, 0, 100]);
    runes.vendor_grades = [0, 0, 100, 0];
    let mut seen = [false; 2];
    for (old, new) in before.iter().zip(rolls(&r)) {
        for (i, expected) in [Rarity::Mythic, Rarity::Exquisite].into_iter().enumerate() {
            let augment = |g: &Goods| r.rune_augment(g).unwrap().id.clone();
            assert_eq!(old[i].as_ref().map(augment), new[i].as_ref().map(augment));
            if let Some(g) = &new[i] {
                assert_eq!(r.rune_grade(g), Some(expected));
                seen[i] = true;
            }
        }
    }
    assert_eq!(seen, [true, true]);
}
