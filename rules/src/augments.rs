//! Ability augments (Arnd, 2026-12-10; design page
//! <https://claude.ai/artifact/4T959zcVS27KaDgi6soTYW>).
//!
//! Every level at which a class learns no ability and opens no mastery tier
//! gives one augment point. A point puts an augment from `augments.json` onto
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
//! large. Percentages (slows, debuffs) follow rank and rune grade alone.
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

/// Priced augments are not given by levels (Arnd, 2026-12-12): a character
/// learns one from its rune, found on a kill or (rarely) bought, and only
/// then may spend points on it. Neutral (free) augments need no rune.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RuneRule {
    #[serde(default)]
    pub note: String,
    /// The rune's name, `{name}` being the augment's.
    pub item_name: String,
    /// Chance a kill of this rank leaves a rune for its looter.
    pub drop_chance: BTreeMap<Rank, f32>,
    /// Share of dropped runes taken from the looter's own class pool (the
    /// rest from every priced augment, for trading or selling).
    pub class_bias: f32,
    /// Value of a legacy rune, independent of its baseline strength.
    pub value_rarity: Rarity,
    strength: BTreeMap<Rarity, f32>,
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

/// Best grade learned per augment. Mutate only via Rules::learn_rune or RuneBook::insert.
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
}

/// Ranks of one ability's picks, in the order first taken.
pub fn ranks(picks: &[String]) -> Vec<Placed> {
    let mut out: Vec<Placed> = Vec::new();
    for id in picks {
        match out.iter_mut().find(|p| &p.augment == id) {
            Some(p) => p.rank += 1,
            None => out.push(Placed {
                augment: id.clone(),
                rank: 1,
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

    /// Whether `id` must be learned from a rune before points go on it (every
    /// priced augment); neutral ones come with the levels.
    pub fn needs_rune(&self, id: &str) -> Result<bool, LoadError> {
        Ok(!self.augment(id)?.price.is_free())
    }

    /// The first augment in `picks` the character may not use yet: priced
    /// and not in `learned`.
    pub fn unlearned<'a>(
        &self,
        picks: impl IntoIterator<Item = &'a String>,
        learned: &RuneBook,
    ) -> Result<Option<&'a str>, LoadError> {
        for id in picks {
            if self.needs_rune(id)? && !learned.contains(id) {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    /// Recreate old goods including their original id and copper value.
    pub fn rune(&self, id: &str, level: u32) -> Result<Goods, LoadError> {
        self.make_rune(id, level, None)
    }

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
            Some(g) => format!("augment_{}:{id}_{value}", rarity_key(g)),
            None => format!("augment_{id}_{value}"),
        };
        Ok(Goods {
            id,
            name: r.item_name.replace("{name}", &def.name),
            kind: RUNE_KIND.into(),
            value,
            weight: r.weight,
        })
    }

    /// The grade is explicit, never inferred from a price or display name.
    fn decode_rune(&self, g: &Goods) -> Option<(&AugmentDef, Rarity)> {
        if g.kind != RUNE_KIND {
            return None;
        }
        let (key, value) = g.id.strip_prefix("augment_")?.rsplit_once('_')?;
        if value.parse::<u64>().ok()? != g.value {
            return None;
        }
        let (id, grade) = match key.split_once(':') {
            Some((tag, id)) => (id, parse_rarity(tag).ok()?),
            None => (key, Rarity::Uncommon),
        };
        if !GRADES.contains(&grade) {
            return None;
        }
        Some((self.augment(id).ok()?, grade))
    }

    pub fn rune_augment(&self, g: &Goods) -> Option<&AugmentDef> {
        self.decode_rune(g).map(|(def, _)| def)
    }

    pub fn rune_grade(&self, g: &Goods) -> Option<Rarity> {
        self.decode_rune(g).map(|(_, grade)| grade)
    }

    /// Whether a baseline grant is available to this character.
    pub fn can_learn(&self, class: &str, id: &str, learned: &RuneBook) -> Result<(), String> {
        let def = self.augment(id).map_err(|e| e.0)?;
        self.check_rune(class, def, Rarity::Uncommon, learned)
    }

    fn check_rune(
        &self,
        class: &str,
        def: &AugmentDef,
        grade: Rarity,
        learned: &RuneBook,
    ) -> Result<(), String> {
        if def.price.is_free() {
            return Err(format!("{} comes with your levels.", def.name));
        }
        if !self
            .augments
            .pools
            .get(class)
            .is_some_and(|p| p.contains(&def.id))
        {
            return Err(format!("A {class} cannot use {}.", def.name));
        }
        if let Some(known) = learned.grade(&def.id).filter(|known| *known >= grade) {
            return Err(format!("You already know {known:?} {}.", def.name));
        }
        Ok(())
    }

    fn rune_upgrade(
        &self,
        class: &str,
        g: &Goods,
        book: &RuneBook,
    ) -> Result<(&AugmentDef, Rarity), String> {
        let (def, grade) = self.decode_rune(g).ok_or("That is not a rune.")?;
        self.check_rune(class, def, grade, book)?;
        Ok((def, grade))
    }

    pub fn can_learn_rune(&self, class: &str, g: &Goods, book: &RuneBook) -> Result<(), String> {
        self.rune_upgrade(class, g, book).map(|_| ())
    }

    pub fn learn_rune(&self, class: &str, g: &Goods, book: &mut RuneBook) -> Result<(), String> {
        let (def, grade) = self.rune_upgrade(class, g, book)?;
        book.0.insert(def.id.clone(), grade);
        Ok(())
    }

    pub fn rune_strength(&self, grade: Rarity) -> f32 {
        self.augments
            .runes
            .strength
            .get(&grade)
            .copied()
            .unwrap_or(1.0)
    }

    /// Effect and surcharge multipliers for a prospective rune, including rank.
    pub fn rune_factors(&self, def: &AugmentDef, rank: u32, grade: Rarity) -> (f32, f32) {
        let r = &self.augments.rank;
        let n = rank.saturating_sub(1) as f32;
        let mag = 1.0 + r.magnitude_step * n;
        let price = 1.0 + r.price_step * n;
        let strength = if def.price.is_free() {
            1.0
        } else {
            self.rune_strength(grade)
        };
        if def.grade_reduces_price() {
            (mag, price / strength)
        } else {
            (mag * strength, price)
        }
    }

    /// Live factors for spells, toggles, pet boons and their previews.
    pub fn augment_factors(&self, def: &AugmentDef, rank: u32, book: &RuneBook) -> (f32, f32) {
        self.rune_factors(def, rank, book.grade(&def.id).unwrap_or(Rarity::Uncommon))
    }

    /// Every priced augment, in catalogue order (what runes can teach).
    fn priced(&self, pool: Option<&Vec<String>>) -> Vec<&str> {
        (self.augments.augments.iter())
            .filter(|a| !a.price.is_free())
            .filter(|a| pool.is_none_or(|p| p.contains(&a.id)))
            .map(|a| a.id.as_str())
            .collect()
    }

    /// The rune a kill of `rank` at `level` leaves its looter, if any. Its
    /// own random stream (from `seed`), so the rest of a drop never changes.
    pub fn roll_rune(
        &self,
        rank: Rank,
        level: u32,
        looter_class: Option<&str>,
        seed: u64,
    ) -> Result<Option<Goods>, LoadError> {
        let r = &self.augments.runes;
        let mut rng = Rng::new(seed ^ 0x5255_4e45_u64.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let p = r.drop_chance.get(&rank).copied().unwrap_or(0.0);
        if !rng.chance(p) {
            return Ok(None);
        }
        let own = looter_class.and_then(|c| self.augments.pools.get(c));
        let pool = own.filter(|_| rng.chance(r.class_bias));
        self.draw_rune(level, pool, &r.drop_grades[&rank], &mut rng)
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

    /// The levels at which `class` learns no ability and opens no mastery
    /// tier, from 2 up to `level`: each gives one augment point.
    pub fn augment_levels(&self, class: &str, level: u32) -> Result<Vec<u32>, LoadError> {
        let cl = self.class(class)?;
        let tiers = &self.progression.masteries.tier_levels;
        Ok((2..=level.min(self.progression.level_cap))
            .filter(|l| !cl.abilities.iter().any(|a| a.level == *l) && !tiers.contains(l))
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
        self.augmented_with(class, ab, picks, main_pool, &RuneBook::default())
    }

    pub fn augmented_with(
        &self,
        class: &str,
        ab: &Ability,
        picks: &[String],
        main_pool: Option<Resource>,
        book: &RuneBook,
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
            let (mag, price) = self.augment_factors(def, p.rank, book);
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
        self.pet_boon_with(class, ab, picks, &RuneBook::default())
    }

    pub fn pet_boon_with(
        &self,
        class: &str,
        ab: &Ability,
        picks: &[String],
        book: &RuneBook,
    ) -> Result<PetBoon, LoadError> {
        let mut boon = PetBoon::default();
        let mut regen = 0.0;
        for p in ranks(picks) {
            self.augment_fits(class, ab, &p.augment)?;
            let def = self.augment(&p.augment)?;
            if def.fits != Fits::Pet {
                continue;
            }
            let (mag, price) = self.augment_factors(def, p.rank, book);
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
                resist: None,
                unresistable: false,
            });
        }
        Ok(boon)
    }

    /// `picks` without the augments that no longer fit their ability (or the
    /// class, or are no longer in the catalogue): a save from before a rule
    /// change (summons took any augment before 0.338) gets those points back.
    pub fn drop_misfits(&self, class: &str, picks: &Picks) -> Picks {
        let Ok(cl) = self.class(class) else {
            return picks.clone();
        };
        let mut out = Picks::new();
        for (ability, ids) in picks {
            let Some(ab) = cl.abilities.iter().find(|a| &a.id == ability) else {
                out.insert(ability.clone(), ids.clone());
                continue;
            };
            let kept: Vec<String> = (ids.iter())
                .filter(|id| self.augment_fits(class, ab, id).is_ok())
                .cloned()
                .collect();
            if !kept.is_empty() {
                out.insert(ability.clone(), kept);
            }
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
    /// or more picks than the character has points.
    pub fn apply_augments(
        &self,
        sheet: &mut Sheet,
        class: &str,
        picks: &Picks,
    ) -> Result<(), LoadError> {
        self.apply_augments_with(sheet, class, picks, &RuneBook::default())
    }

    pub fn apply_augments_with(
        &self,
        sheet: &mut Sheet,
        class: &str,
        picks: &Picks,
        book: &RuneBook,
    ) -> Result<(), LoadError> {
        let spent: usize = picks.values().map(Vec::len).sum();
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
            let (ab, mut extra) = self.augmented_with(class, slot, ids, main_pool, book)?;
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
                let boon = self.pet_boon_with(class, slot, ids, book)?;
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

    pub(crate) fn validate_augments(&self) -> Result<(), LoadError> {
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
        let runes = &a.runes;
        let in01 = |x: f32| (0.0..=1.0).contains(&x);
        if !runes.item_name.contains("{name}")
            || !in01(runes.class_bias)
            || !in01(runes.vendor_chance)
            || runes.drop_chance.values().any(|p| !in01(*p))
            || runes.weight < 0.0
        {
            return err(
                "augments.json: runes needs `{name}` in item_name, chances in 0..1, weight >= 0",
            );
        }
        if runes.strength.len() != GRADES.len()
            || GRADES.iter().any(|g| !runes.strength.contains_key(g))
            || self.rune_strength(Rarity::Uncommon) != 1.0
            || GRADES
                .windows(2)
                .any(|g| self.rune_strength(g[0]) >= self.rune_strength(g[1]))
        {
            return err("augments.json: rune strengths must rise from Uncommon at 1.0 to Mythic");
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
        let mut seen = std::collections::BTreeSet::new();
        let pets = std::collections::BTreeSet::new();
        for d in &a.augments {
            if d.id.contains(':') {
                return err("augments.json: ':' is reserved for the rune grade");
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
    let mut r = Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../data")).unwrap();
    let rolls = |r: &Rules| {
        (0..64)
            .map(|seed| {
                let kill = r.roll_rune(Rank::Boss, 26, Some("wizard"), seed).unwrap();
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
