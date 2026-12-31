//! The Loom-Forged loot roller (06 §3.9 `rollItem`, GAPS LOT-01..07).
//!
//! Every item is built from one seed: the same seed and source give the same
//! item. [`Rules::loot`] (source.rs) is the one function that makes loot, for
//! every [`LootSource`]: kills here, the others in this folder. `build_item`
//! (through one private `assemble`) is the only place an item's numbers are
//! computed, and it is private to this module.

use crate::data::{ArmorWeight, Rank, Rarity};
use crate::items::*;
use crate::load::{LoadError, Rules};
use crate::rng::Rng;
use crate::sheet::rarity_key;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod carried;
mod digest;
mod kits;
mod source;
mod treasure;
mod vendor;
mod veteran;

pub(crate) use carried::Arms;
pub use source::LootSource;

/// Components eligible for this player. In-range party members receive both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropShare {
    Both,
    OrdinaryOnly,
    SeededOnly,
}

/// Mutate only via Rules::drop_context. Applied after smart loot exclusions.
#[derive(Deserialize, Debug, Default, Clone, Copy, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct BaseWeights {
    weapon: Option<f32>,
    plate: Option<f32>,
}

impl BaseWeights {
    pub(crate) fn valid(self) -> bool {
        [self.weapon, self.plate]
            .into_iter()
            .flatten()
            .all(|w| w.is_finite() && w > 0.)
    }

    fn weight(self, base: &BaseDef) -> f32 {
        if base.weapon.is_some() {
            self.weapon.unwrap_or(1.)
        } else if base.armor_weight == Some(ArmorWeight::Plate) {
            self.plate.unwrap_or(1.)
        } else {
            1.
        }
    }
}

/// Where and from whom loot falls.
#[derive(Debug, Clone)]
pub struct DropContext {
    pub mob_level: u32,
    pub rank: Rank,
    /// Mob family id (`mobs.json`).
    pub family: String,
    /// Region bias id (`loot.json` → `regions`, kind `region`).
    pub region: Option<String>,
    /// Lineage bias id (kind `lineage`), stacks with the region.
    pub lineage: Option<String>,
    pub dungeon: bool,
    /// The looter's class: steers `usable_bias` of the drops to usable bases.
    pub looter_class: Option<String>,
    /// Seeded items this mob can drop (bosses, Sovereigns).
    pub seeded_pool: Vec<String>,
    pub(crate) base_weights: BaseWeights,
    /// The looter has never killed this mob before.
    pub first_kill: bool,
    pub share: DropShare,
    /// Chance of one more item: a plain piece of armour (bestiary `gear_chance`).
    pub gear_chance: f32,
    /// Set from the bestiary via Rules::drop_context.
    pub(crate) guarantee_gear: bool,
    /// A veteran: rolled at its rank, with a keepsake named for it.
    pub veteran: Option<VeteranLoot>,
    /// The weapon it was seen to carry ([`LootSource::Carried`]): it always lies in its loot.
    pub carried: Option<Item>,
    /// It is of a kind that carries its weapons: they are no part of its other finds.
    pub(crate) armed_kind: bool,
}

/// Who a veteran was, for the keepsake it leaves (`veterans.json` → `keepsake`).
#[derive(Debug, Clone, PartialEq)]
pub struct VeteranLoot {
    /// Its mob family (`mobs.json`), which names its keepsake's style.
    pub family: String,
    /// Its own name, as the keepsake gives it ("Brask's Sword").
    pub owner: String,
}

impl DropContext {
    pub fn new(mob_level: u32, rank: Rank, family: &str) -> Self {
        DropContext {
            mob_level,
            rank,
            family: family.to_string(),
            region: None,
            lineage: None,
            dungeon: false,
            looter_class: None,
            seeded_pool: vec![],
            base_weights: BaseWeights::default(),
            first_kill: false,
            share: DropShare::Both,
            gear_chance: 0.0,
            guarantee_gear: false,
            veteran: None,
            carried: None,
            armed_kind: false,
        }
    }

    /// A veteran of `family` called `owner`: its rank's drops and a keepsake.
    pub fn veteran(&mut self, family: &str, owner: &str) {
        self.rank = Rank::Veteran;
        self.veteran = Some(VeteranLoot {
            family: family.to_string(),
            owner: owner.to_string(),
        });
    }
}

/// One line of an item's stats and where it came from.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, engine_shelf::Keep)]
pub struct Line {
    /// `implicit`, `minor`, `locked`, or an affix id.
    pub source: String,
    /// Budget points the line spent.
    pub points: f32,
    pub stats: BTreeMap<ItemStat, f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, engine_shelf::Keep)]
pub struct WeaponStats {
    pub dps: f32,
    pub delay: f32,
    pub min: f32,
    pub max: f32,
    pub damage_type: crate::data::DamageType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, engine_shelf::Keep)]
pub struct Item {
    pub seed: u64,
    pub name: String,
    pub base: String,
    pub slot: Slot,
    pub rarity: Rarity,
    pub ilvl: u32,
    pub required_level: u32,
    pub material: String,
    /// Magic/Silver tag: hurts Spectral undead and planar outsiders.
    pub magic: bool,
    pub quality: f32,
    pub budget: f32,
    pub armor: f32,
    pub block: f32,
    pub light_radius: f32,
    pub weapon: Option<WeaponStats>,
    /// Sum of all lines, rounded, capped.
    pub stats: BTreeMap<ItemStat, f32>,
    pub lines: Vec<Line>,
    pub affixes: Vec<String>,
    pub aspect: Option<String>,
    pub socket: bool,
    pub tempering: u32,
    /// Stone.
    pub weight: f32,
    /// Copper a vendor charges for it (it buys at `economy.json` → `sell_ratio`).
    pub value: u64,
    pub seeded: Option<String>,
    /// Made by a spell (Conjure Armaments): never sold, banked or traded,
    /// and gone when the character is saved and left.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub conjured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Drop {
    /// Copper.
    pub coin: u64,
    /// Vendor value (copper) of each trophy: pelts, fangs, scrap.
    pub trophies: Vec<u64>,
    pub items: Vec<Item>,
    /// Augment runes (`augments.json` → `runes`), rolled on their own stream.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runes: Vec<crate::inventory::Goods>,
    /// Bags (`loot.json` → `bags`), rolled on their own stream.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bags: Vec<crate::inventory::BagDef>,
}

/// What `build_item` needs; everything random is already decided except the
/// item's own seed-driven parts (implicit option, affixes, aspect, spreads).
#[derive(Debug, Clone)]
pub struct ItemSpec {
    pub base: String,
    pub rarity: Rarity,
    pub ilvl: u32,
    pub region: Option<String>,
    pub lineage: Option<String>,
    /// `None` rolls the drop range.
    pub quality: Option<f32>,
    pub crafted: bool,
    /// Personal loot for this class: its affixes lean to the stats the class
    /// uses (`loot.json` `class_affix_floor`). `None` rolls them evenly.
    pub class: Option<String>,
}

fn pick<T>(rng: &mut Rng, items: &[(T, f32)]) -> Option<usize> {
    let total: f32 = items.iter().map(|(_, w)| w.max(0.0)).sum();
    if total <= 0.0 {
        return None;
    }
    let mut x = rng.f32() * total;
    for (i, (_, w)) in items.iter().enumerate() {
        x -= w.max(0.0);
        if x < 0.0 {
            return Some(i);
        }
    }
    Some(items.len() - 1)
}

fn uniform(rng: &mut Rng, r: [f32; 2]) -> f32 {
    r[0] + (r[1] - r[0]) * rng.f32()
}

fn int_in(rng: &mut Rng, lo: i32, hi: i32) -> i32 {
    lo + (rng.next_u64() % ((hi - lo + 1).max(1) as u64)) as i32
}

/// The `economy.json` → `inventory.bag_sizes` key of a bag of `rarity`
/// (a common bag is the vendor's size).
pub fn bag_size_key(rarity: Rarity) -> &'static str {
    match rarity {
        Rarity::Worn | Rarity::Common => "vendor",
        Rarity::Uncommon => "uncommon",
        Rarity::Rare => "rare",
        Rarity::Exquisite => "exquisite",
        Rarity::Mythic => "mythic",
    }
}

/// What the rarity tables roll. [`Rarity::Worn`] is no find: only a mob carries it.
pub(crate) const RARITIES: [Rarity; 5] = [
    Rarity::Common,
    Rarity::Uncommon,
    Rarity::Rare,
    Rarity::Exquisite,
    Rarity::Mythic,
];

fn next_rarity(r: Rarity) -> Rarity {
    match r {
        Rarity::Worn => Rarity::Common,
        Rarity::Common => Rarity::Uncommon,
        Rarity::Uncommon => Rarity::Rare,
        Rarity::Rare | Rarity::Exquisite => Rarity::Exquisite,
        Rarity::Mythic => Rarity::Mythic,
    }
}

/// Construct only via Rules::equipment_roll for both kills and the wage estimate.
struct EquipmentRoll {
    carry: Carry,
    chance: f32,
    count: [u32; 2],
}

impl RankLoot {
    /// One purse per eligible kill. The wage estimate uses the same base as the roll.
    fn purse(&self, family: &FamilyLoot, base: f32) -> Option<f32> {
        family.coin.then_some(base * self.purse_share)
    }
}

/// What an item is made of: its tier's stuff, or a regional one of that tier.
/// A worn one is named for the state it is in.
fn material_of(kind: MaterialKind, tier: &TierDef, rarity: Rarity, biases: &[&RegionDef], rng: &mut Rng) -> String {
    if rarity == Rarity::Worn {
        return match kind {
            MaterialKind::Wood => tier.worn_wood.clone(),
            _ => tier.worn_metal.clone(),
        };
    }
    let default = match kind {
        MaterialKind::Metal => tier.metal.clone(),
        MaterialKind::Hide => tier.hide.clone(),
        MaterialKind::Cloth => tier.cloth.clone(),
        MaterialKind::Wood => tier.wood.clone(),
        MaterialKind::None => String::new(),
    };
    let mut opts = vec![(default, 1.0)];
    for bias in biases {
        for m in &bias.materials {
            if m.kind == kind && m.tier == tier.tier {
                opts.push((m.name.clone(), m.weight));
            }
        }
    }
    let i = pick(rng, &opts).unwrap_or(0);
    opts.swap_remove(i).0
}

impl Rules {
    /// The level a character needs to wear an item of `ilvl` (items.json
    /// `required_level`). Items made under an older rule get it again as
    /// they load ([`crate::inventory::Inventory::refresh_requirements`]).
    pub fn required_level(&self, ilvl: u32) -> u32 {
        let rl = &self.items.required_level;
        ((ilvl as i32 + rl.offset).max(1) as u32).min(rl.max)
    }

    pub fn base(&self, id: &str) -> Result<&BaseDef, LoadError> {
        self.items
            .bases
            .iter()
            .find(|b| b.id == id)
            .ok_or_else(|| LoadError(format!("unknown item base `{id}`")))
    }

    pub fn tier_for(&self, ilvl: u32) -> &TierDef {
        self.items
            .tiers
            .iter()
            .find(|t| (t.ilvl[0]..=t.ilvl[1]).contains(&ilvl))
            // Load validation: tiers cover 1..=ilvl_max without gaps.
            .unwrap_or_else(|| panic!("no material tier covers iLvl {ilvl}"))
    }

    fn region(&self, id: &Option<String>) -> Result<Option<&RegionDef>, LoadError> {
        match id {
            None => Ok(None),
            Some(id) => self
                .loot
                .regions
                .iter()
                .find(|r| &r.id == id)
                .map(Some)
                .ok_or_else(|| LoadError(format!("unknown loot region `{id}`"))),
        }
    }

    /// How much `class` gets from one point of `stat`, 0 to 1: its attributes by
    /// its gear weights (the main one 1), pool and style stats 1 or 0, the rest
    /// (resists, regeneration, light...) half.
    pub fn stat_use(&self, class: &str, stat: ItemStat) -> Result<f32, LoadError> {
        use crate::data::{Attr, Resource, WeaponStyle};
        use ItemStat as S;
        let cl = self.class(class)?;
        let attr = |a: Attr| {
            let top = cl.gear_weights.values().copied().fold(0.0f32, f32::max);
            let w = cl.gear_weights.get(&a).copied().unwrap_or(0.0);
            if top > 0.0 {
                w / top
            } else {
                0.0
            }
        };
        let pool = |r: Resource| cl.pools.iter().any(|p| p.resource == r);
        let yes = |b: bool| if b { 1.0 } else { 0.0 };
        let caster = cl.attribute_profile == "caster";
        let skill = |k: &str| cl.skills.get(k).copied().unwrap_or(0.0) > 0.0;
        Ok(match stat {
            S::Str => attr(Attr::Str),
            S::Dex => attr(Attr::Dex),
            S::Res => attr(Attr::Res),
            S::MaxMana
            | S::ManaRegen
            | S::SpellPower
            | S::SpellCritPct
            | S::SpellHastePct
            | S::HealingPower
            | S::DotPowerPct
            | S::PetPowerPct => yes(pool(Resource::Mana)),
            S::AttackPower | S::MeleeHastePct | S::CritPct | S::ArmorPenPct => yes(!caster),
            S::EnduranceRegen => yes(pool(Resource::Endurance)),
            S::BlockPct | S::BlockValue => {
                yes(matches!(cl.weapon.style, WeaponStyle::OneHandShield))
            }
            S::ParryPct => yes(cl.parry > 0.0),
            S::StealthRating => yes(skill("sneak")),
            S::DetectionRating => yes(skill("tracking")),
            S::SongPotencyPct => yes(class == "bard"),
            _ => 0.5,
        })
    }

    /// Weight factor of affix `a` on an item rolled for `spec.class`: from
    /// `class_affix_floor` (no use to the class) to 1 (all its stats used).
    fn class_lean(&self, spec: &ItemSpec, a: &AffixDef) -> f32 {
        let Some(class) = &spec.class else { return 1.0 };
        let total: f32 = a.stats.iter().map(|s| s.share).sum();
        if total <= 0.0 {
            return 1.0;
        }
        let used: f32 = a
            .stats
            .iter()
            .map(|s| s.share * self.stat_use(class, s.stat).unwrap_or(0.5))
            .sum::<f32>()
            / total;
        let floor = self.loot.class_affix_floor;
        floor + (1.0 - floor) * used
    }

    /// May `class` equip `base`? Armour of its own weight or lighter, its weapon
    /// skills, its focus, anything else.
    pub fn can_use(&self, class: &str, base: &BaseDef) -> Result<bool, LoadError> {
        let cl = self.class(class)?;
        let cu = self
            .items
            .class_use
            .get(class)
            .ok_or_else(|| LoadError(format!("items.json: class_use has no `{class}`")))?;
        if !base.classes.is_empty() {
            return Ok(base.classes.iter().any(|c| c == class));
        }
        if let Some(w) = base.armor_weight {
            return Ok(w <= cl.armor);
        }
        if base.weapon.is_some() || base.shield.is_some() {
            return Ok(cu.weapons.iter().any(|k| k == &base.kind));
        }
        Ok(true)
    }

    // A guaranteed lair cache may contain the victims' equipment. Simply
    // being in a dungeon, carrying coin or having high rank grants no cache.
    fn equipment_roll(
        &self,
        fam: &FamilyLoot,
        rl: &RankLoot,
        level: u32,
        lair: bool,
    ) -> EquipmentRoll {
        let carry = if lair { Carry::Gear } else { fam.carry };
        let (chance, count) = match carry {
            Carry::Gear => {
                let plain = &self.items.mundane;
                let mult = if level <= plain.max_mob_level {
                    plain.item_mult
                } else {
                    1.0
                };
                ((rl.item_chance * mult).min(1.0), rl.items)
            }
            Carry::Keepsake => (self.loot.keepsake_chance, [1, 1]),
            Carry::None => (0.0, [0, 0]),
        };
        EquipmentRoll {
            carry,
            chance,
            count,
        }
    }

    /// Loot for one kill (`LootSource::Kill`). Same seed and context, same drop.
    fn kill_drop(&self, ctx: &DropContext, seed: u64) -> Result<Drop, LoadError> {
        let mut rng = Rng::new(seed);
        let rl = &self.loot.ranks[&ctx.rank];
        let fam =
            self.loot.mob_families.get(&ctx.family).ok_or_else(|| {
                LoadError(format!("loot.json: mob_families has no `{}`", ctx.family))
            })?;
        let coin_base = self.loot.coin.at(ctx.mob_level as f32).max(0.0) * rl.coin;
        let ordinary = ctx.share != DropShare::SeededOnly;
        let coin = match rl.purse(fam, coin_base) {
            Some(purse) if ordinary => (purse * uniform(&mut rng, self.loot.coin_spread))
                .round()
                .max(1.0) as u64,
            _ => 0,
        };
        let mut trophies = vec![];
        if ordinary && rng.chance(fam.trophy_chance) {
            trophies.push((coin_base * self.loot.trophy_value).round().max(1.0) as u64);
        }
        let mut items = vec![];
        let roll = self.equipment_roll(fam, rl, ctx.mob_level, ctx.guarantee_gear);
        let gear = ordinary && roll.carry == Carry::Gear;
        let chance = if ctx.armed_kind { roll.chance * (1.0 - self.loot.arms.share) } else { roll.chance };
        items.extend(ctx.carried.clone());
        if ordinary && rng.chance(chance) {
            let n = int_in(&mut rng, roll.count[0] as i32, roll.count[1] as i32);
            for _ in 0..n {
                items.push(self.roll_item(ctx, roll.carry, Rarity::Common, rng.next_u64())?);
            }
        }
        if gear && ctx.gear_chance > 0.0 {
            // Its own stream: the ordinary drop stays what it was.
            let mut g = Rng::new(seed ^ 0x6765_6172_6472_6f70);
            if g.chance(ctx.gear_chance) {
                items.push(self.roll_armour(ctx, g.next_u64())?);
            }
        }
        if ctx.share != DropShare::OrdinaryOnly && !ctx.seeded_pool.is_empty() {
            let s = &self.loot.seeded;
            let p = match ctx.rank {
                Rank::Sovereign => s.sovereign,
                _ if ctx.first_kill => s.boss_first_kill,
                _ => s.boss_repeat,
            };
            if rng.chance(p) {
                let i = (rng.next_u64() % ctx.seeded_pool.len() as u64) as usize;
                items.push(self.roll_seeded(&ctx.seeded_pool[i], rng.next_u64())?);
            }
        }
        // A named reward already satisfies the guarantee. Keep the fallback
        // on its own stream so it cannot change rarity, runes or bag rolls.
        if gear && ctx.guarantee_gear && items.len() == usize::from(ctx.carried.is_some()) {
            items.push(self.roll_armour(ctx, seed ^ 0x6775_6172_6469_616e)?);
        }
        // Every veteran leaves something magic: its keepsake, a find it rolled
        // anyway, or one more on its own stream (the rest stays what it was).
        let magic = ctx.veteran.is_some() || items.iter().any(|i| i.rarity > Rarity::Common);
        if ordinary && ctx.rank == Rank::Veteran && !magic {
            let m_seed = crate::rng::mix64(seed ^ 0x4D_4147_4943);
            items.push(self.roll_item(ctx, roll.carry, Rarity::Uncommon, m_seed)?);
        }
        // A veteran's keepsake, on its own stream, for this looter's class.
        if let Some(v) = &ctx.veteran {
            let class = ctx.looter_class.as_deref();
            let k_seed = crate::rng::mix64(seed ^ 0x4B45_4550);
            items.push(self.veteran_keepsake(&v.family, &v.owner, ctx.mob_level, class, k_seed)?);
        }
        let mut runes = vec![];
        if ordinary {
            let class = ctx.looter_class.as_deref();
            runes = self.roll_runes(ctx.rank, ctx.mob_level, class, seed)?;
        }
        let mut bags = vec![];
        if gear {
            bags.extend(self.roll_bag(ctx.rank, ctx.mob_level, seed)?);
        }
        Ok(Drop {
            coin,
            trophies,
            items,
            runes,
            bags,
        })
    }

    /// The bag a gear carrier leaves, if any: its own stream of `seed`, so the rest of
    /// the drop is the same with or without bags. Rarity from the rank's table,
    /// cells from `economy.json` → `inventory.bag_sizes`.
    fn roll_bag(
        &self,
        rank: Rank,
        level: u32,
        seed: u64,
    ) -> Result<Option<crate::inventory::BagDef>, LoadError> {
        let b = &self.loot.bags;
        let mut rng = Rng::new(seed ^ 0x4241_4753_u64.wrapping_mul(0xD6E8_FEB8_6659_FD93));
        if !rng.chance(b.drop_chance.get(&rank).copied().unwrap_or(0.0)) {
            return Ok(None);
        }
        let odds: Vec<(Rarity, f32)> = RARITIES
            .iter()
            .map(|r| (*r, self.loot.ranks[&rank].rarity[r]))
            .collect();
        let rarity = odds[pick(&mut rng, &odds).unwrap_or(0)].0;
        self.loot_bag(rarity, level).map(Some)
    }

    /// A bag of `rarity` as a kill of `level` leaves it.
    pub fn loot_bag(
        &self,
        rarity: Rarity,
        level: u32,
    ) -> Result<crate::inventory::BagDef, LoadError> {
        let b = &self.loot.bags;
        let key = bag_size_key(rarity);
        let slots = *self.economy.inventory.bag_sizes.get(key).ok_or_else(|| {
            LoadError(format!("economy.json: inventory.bag_sizes has no `{key}`"))
        })?;
        let mult = b.value_mult.get(&rarity).copied().unwrap_or(1.0);
        Ok(crate::inventory::BagDef {
            name: b.names.get(&rarity).cloned().unwrap_or_default(),
            slots,
            rarity: Some(rarity),
            value: ((self.price("bag", level)? as f64) * mult as f64)
                .round()
                .max(1.0) as u64,
            weight: b.weight,
        })
    }

    /// The odds of a find of `rank` that is `least` or better: the rank's own table from there up.
    fn find_odds(&self, rank: Rank, least: Rarity) -> Vec<(Rarity, f32)> {
        let table = &self.loot.ranks[&rank].rarity;
        RARITIES.iter().filter(|r| **r >= least).map(|r| (*r, table[r])).collect()
    }

    /// One random item from a kill: rarity from the rank table (`least` or better), item level
    /// from the mob, a base (biased to the looter's class), then `build_item`.
    fn roll_item(&self, ctx: &DropContext, carry: Carry, least: Rarity, seed: u64) -> Result<Item, LoadError> {
        let mut rng = Rng::new(seed);
        let odds = self.find_odds(ctx.rank, least);
        let mut rarity = odds[pick(&mut rng, &odds).unwrap_or(0)].0;
        if ctx.dungeon && rng.chance(self.loot.dungeon.upgrade_chance) {
            rarity = next_rarity(rarity);
        }
        // The first levels drop plain gear only (items.json `mundane`), or the least asked for.
        if ctx.mob_level <= self.items.mundane.max_mob_level {
            rarity = least;
        }
        let r = &self.items.rarities[&rarity];
        let spread = int_in(&mut rng, self.items.ilvl_roll[0], self.items.ilvl_roll[1]);
        let ilvl = (ctx.mob_level as i32 + r.ilvl_offset + spread)
            .clamp(1, self.items.ilvl_max as i32) as u32;
        let usable = match &ctx.looter_class {
            Some(c) if rng.chance(self.loot.usable_bias) => Some(c.as_str()),
            _ => None,
        };
        let mut bases = vec![];
        for b in &self.items.bases {
            if !b.drops || (carry != Carry::Gear && !matches!(b.slot, Slot::Ring | Slot::Trinket)) {
                continue;
            }
            if let Some(c) = usable {
                if !self.can_use(c, b)? {
                    continue;
                }
                // Smart loot gives the class its own armour weight, not lighter.
                if let Some(w) = b.armor_weight {
                    if w != self.class(c)?.armor {
                        continue;
                    }
                }
            }
            bases.push((b.id.as_str(), ctx.base_weights.weight(b)));
        }
        let Some(bi) = pick(&mut rng, &bases) else {
            return Err(LoadError("items.json: no base can drop".into()));
        };
        // Preserve the original category roll and build seed. A usable dagger
        // can still lose to a caster's first staff even several levels later.
        let item_seed = rng.next_u64();
        let base = bases[bi].0;
        let start = self.character.start.level;
        let early = ctx.mob_level > start && ctx.mob_level <= self.items.starter_weapon_through;
        let (base, ilvl) = match &ctx.looter_class {
            Some(class) if early && self.base(base)?.weapon.is_some() => {
                let floor = match ctx.rank {
                    Rank::Minion | Rank::Standard if !ctx.guarantee_gear => start + 1,
                    _ => ctx.mob_level,
                };
                let wearable = ctx
                    .mob_level
                    .saturating_sub_signed(self.items.required_level.offset);
                let base = self.primary_weapon_base(class, rng.next_u64())?;
                (base, ilvl.max(floor).min(wearable).min(self.items.ilvl_max))
            }
            _ => (base, ilvl),
        };
        let spec = ItemSpec {
            base: base.to_string(),
            rarity,
            ilvl,
            region: ctx.region.clone(),
            lineage: ctx.lineage.clone(),
            quality: None,
            crafted: false,
            class: usable.map(str::to_string),
        };
        self.build_item(&spec, item_seed)
    }

    /// A plain piece of armour from a kill (bestiary `gear_chance`): Common, of
    /// the looter's own armour weight when there is a looter, at the mob's level.
    fn roll_armour(&self, ctx: &DropContext, seed: u64) -> Result<Item, LoadError> {
        let mut rng = Rng::new(seed);
        let weight = match &ctx.looter_class {
            Some(c) => Some((c.as_str(), self.class(c)?.armor)),
            None => None,
        };
        let mut bases = vec![];
        for b in self
            .items
            .bases
            .iter()
            .filter(|b| b.drops && b.shield.is_none())
        {
            let Some(w) = b.armor_weight else { continue };
            if let Some((c, own)) = weight {
                if w != own || !self.can_use(c, b)? {
                    continue;
                }
            }
            bases.push((b.id.as_str(), 1.0));
        }
        let Some(bi) = pick(&mut rng, &bases) else {
            return Err(LoadError("items.json: no armour base can drop".into()));
        };
        let r = &self.items.rarities[&Rarity::Common];
        let spread = int_in(&mut rng, self.items.ilvl_roll[0], self.items.ilvl_roll[1]);
        let ilvl = (ctx.mob_level as i32 + r.ilvl_offset + spread)
            .clamp(1, self.items.ilvl_max as i32) as u32;
        let spec = ItemSpec {
            base: bases[bi].0.to_string(),
            rarity: Rarity::Common,
            ilvl,
            region: ctx.region.clone(),
            lineage: ctx.lineage.clone(),
            quality: None,
            crafted: false,
            class: None,
        };
        self.build_item(&spec, rng.next_u64())
    }

    /// A seeded archetype (named boss drop or relic stage): locked identity,
    /// procedural secondary affixes.
    fn roll_seeded(&self, id: &str, seed: u64) -> Result<Item, LoadError> {
        let sd = self
            .loot
            .seeded_items
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| LoadError(format!("unknown seeded item `{id}`")))?;
        let spec = ItemSpec {
            base: sd.base.clone(),
            rarity: sd.rarity,
            ilvl: sd.ilvl,
            region: None,
            lineage: None,
            quality: Some(1.0),
            crafted: false,
            class: None,
        };
        let mut rng = Rng::new(seed);
        let mut item = self.assemble(&spec, &mut rng, seed, Some(sd))?;
        item.seeded = Some(sd.id.clone());
        Ok(item)
    }

    /// Builds the item `spec` describes. The only place item numbers are made;
    /// private to the loot module, so every item comes through [`Rules::loot`].
    fn build_item(&self, spec: &ItemSpec, seed: u64) -> Result<Item, LoadError> {
        let mut rng = Rng::new(seed);
        self.assemble(spec, &mut rng, seed, None)
    }

    /// Budget points of an item before quality.
    pub fn item_budget(&self, ilvl: u32, rarity: Rarity, slot_weight: f32) -> f32 {
        self.items.budget.at(ilvl as f32) * self.items.rarities[&rarity].budget * slot_weight
    }

    /// Vendor price of an item in copper.
    pub fn item_value(&self, ilvl: u32, rarity: Rarity) -> u64 {
        (self.economy.item_value_per_point
            * self.items.budget.at(ilvl as f32)
            * self.items.rarities[&rarity].value)
            .round()
            .max(1.0) as u64
    }

    fn assemble(
        &self,
        spec: &ItemSpec,
        rng: &mut Rng,
        seed: u64,
        seeded: Option<&SeededDef>,
    ) -> Result<Item, LoadError> {
        let b = self.base(&spec.base)?;
        let sd = &self.items.slots[&b.slot];
        let r = &self.items.rarities[&spec.rarity];
        let tier = self.tier_for(spec.ilvl);
        let region = self.region(&spec.region)?;
        let lineage = self.region(&spec.lineage)?;
        let biases: Vec<&RegionDef> = region.into_iter().chain(lineage).collect();
        let q = &self.items.quality;
        let quality = match spec.quality {
            Some(v) => v,
            None if spec.crafted => uniform(rng, q.crafted),
            None => uniform(rng, q.drop),
        };
        let budget = self.item_budget(spec.ilvl, spec.rarity, sd.budget) * quality;

        // Material name: the tier's, or a regional material of that tier.
        let material = match seeded {
            Some(s) => s.material.clone(),
            None => material_of(b.material, tier, spec.rarity, &biases, rng),
        };

        // Lines: the base's own stats, then affixes (or locked + affixes when seeded).
        let mut lines: Vec<(String, f32, Vec<StatShare>)> = vec![];
        let (n_pre, n_suf) = match seeded {
            Some(s) => (s.prefixes, s.suffixes),
            None => {
                let opts = &r.affixes;
                let o = opts[(rng.next_u64() % opts.len() as u64) as usize];
                (o[0], o[1])
            }
        };
        let affix_ids =
            self.pick_affixes(spec, b.slot, sd.group, n_pre, n_suf, &biases, seeded, rng)?;
        // Plain low-level gear (items.json `mundane`): damage or armour, no lines.
        let plain = seeded.is_none()
            && (spec.rarity == Rarity::Worn
                || spec.rarity == Rarity::Common && spec.ilvl <= self.items.mundane.max_ilvl);
        let minor =
            seeded.is_none() && !plain && !b.implicit.is_empty() && rng.chance(r.minor_chance);
        // Budget shares: implicit (or locked), an optional minor, the rest to affixes.
        let (fixed_share, minor_share) = match seeded {
            Some(_) => {
                // Locked lines take the implicit share plus the affix slots the seeded item does not roll.
                let normal = r.affixes.first().map(|o| o[0] + o[1]).unwrap_or(0).max(1) as f32;
                let rolled = (n_pre + n_suf) as f32;
                (
                    r.implicit_share + (1.0 - r.implicit_share) * (1.0 - rolled / normal).max(0.0),
                    0.0,
                )
            }
            None if plain || b.implicit.is_empty() => (0.0, 0.0),
            None if minor => (r.implicit_share - r.minor_share, r.minor_share),
            None => (r.implicit_share, 0.0),
        };
        if let Some(s) = seeded {
            lines.push(("locked".into(), budget * fixed_share, s.locked.clone()));
        } else if fixed_share > 0.0 {
            let opt = &b.implicit[(rng.next_u64() % b.implicit.len() as u64) as usize];
            lines.push(("implicit".into(), budget * fixed_share, opt.clone()));
        }
        if minor {
            if let Some(a) = self.pick_minor(spec, b.slot, sd.group, rng) {
                lines.push(("minor".into(), budget * minor_share, a.stats.clone()));
            }
        }
        let rest = budget * (1.0 - fixed_share - minor_share);
        let weights: Vec<f32> = affix_ids.iter().map(|_| 0.85 + 0.3 * rng.f32()).collect();
        let wsum: f32 = weights.iter().sum();
        for (id, w) in affix_ids.iter().zip(&weights) {
            let a = self.affix(id)?;
            lines.push((id.clone(), rest * w / wsum, a.stats.clone()));
        }

        // Stat values.
        let mut out_lines = vec![];
        let mut stats: BTreeMap<ItemStat, f32> = BTreeMap::new();
        for (src, points, shares) in &lines {
            let mut ls = BTreeMap::new();
            for s in shares {
                let def = &self.items.stats[&s.stat];
                let mut v = points * s.share / def.cost;
                if s.stat.is_resist() {
                    v *= 1.0 + tier.bonus.resist_pct;
                }
                if matches!(s.stat, ItemStat::CritPct | ItemStat::SpellCritPct) {
                    v *= 1.0 + tier.bonus.crit_pct;
                }
                *ls.entry(s.stat).or_insert(0.0) += v;
                *stats.entry(s.stat).or_insert(0.0) += v;
            }
            out_lines.push(Line {
                source: src.clone(),
                points: *points,
                stats: ls,
            });
        }
        for (k, v) in stats.iter_mut() {
            let def = &self.items.stats[k];
            if def.cap > 0.0 {
                *v = v.min(def.cap);
            }
            let m = 10f32.powi(def.decimals as i32);
            *v = (*v * m).round() / m;
        }
        stats.retain(|_, v| *v > 0.0);

        // Armour, block, light, weapon.
        let mut armor = 0.0;
        if let Some(w) = b.armor_weight {
            let mit = self.combat.armor_weights[w.key()];
            armor = self.armor_for(mit, spec.ilvl as f32) * sd.armor * (1.0 + tier.bonus.armor_pct);
        }
        let mut block = 0.0;
        if let Some(sh) = &b.shield {
            let mit = self.combat.armor_weights["plate"];
            armor = self.armor_for(mit, spec.ilvl as f32) * sh.armor * (1.0 + tier.bonus.armor_pct);
            block = sh.block;
        }
        let light_radius = b.light.as_ref().map(|l| l.radius).unwrap_or(0.0)
            + stats.get(&ItemStat::LightRadiusM).copied().unwrap_or(0.0);
        let weapon = match &b.weapon {
            None => None,
            Some(w) => {
                let hand =
                    self.items.hand.get(&w.hand).ok_or_else(|| {
                        LoadError(format!("items.json: hand has no `{}`", w.hand))
                    })?;
                let dps = self.items.weapon_dps.at(spec.ilvl as f32)
                    * r.weapon
                    * hand
                    * (1.0 + tier.bonus.weapon_pct)
                    * quality;
                let avg = dps * w.delay;
                let s = self.items.hit_spread;
                Some(WeaponStats {
                    dps: (dps * 10.0).round() / 10.0,
                    delay: w.delay,
                    min: (avg * (1.0 - s)).round(),
                    max: (avg * (1.0 + s)).round(),
                    damage_type: w.damage_type,
                })
            }
        };

        // Aspect.
        let aspect = match seeded {
            Some(s) => Some(s.signature.clone()),
            None if rng.chance(r.aspect_chance(spec.ilvl)) => self.pick_aspect(b, &biases, rng),
            None => None,
        };

        let magic = tier.magic || (spec.ilvl >= 15 && spec.rarity > Rarity::Common);
        let name = match seeded {
            Some(s) => {
                let suf = affix_ids
                    .iter()
                    .filter_map(|id| self.affix(id).ok())
                    .find(|a| self.affix_kind(a) == AffixKind::Suffix);
                match suf {
                    Some(a) => format!("{} {}", s.name, a.name),
                    None => s.name.clone(),
                }
            }
            None => self.item_name(b, &material, &affix_ids),
        };
        let required_level = self.required_level(spec.ilvl);
        Ok(Item {
            seed,
            name,
            base: b.id.clone(),
            slot: b.slot,
            rarity: spec.rarity,
            ilvl: spec.ilvl,
            required_level,
            material,
            magic,
            quality: (quality * 1000.0).round() / 1000.0,
            budget,
            armor: armor.round(),
            block,
            light_radius,
            weapon,
            stats,
            lines: out_lines,
            affixes: affix_ids,
            aspect,
            socket: r.socket,
            tempering: r.tempering
                + if spec.crafted {
                    q.crafted_extra_tempering
                } else {
                    0
                },
            weight: b.weight,
            value: self.item_value(spec.ilvl, spec.rarity),
            seeded: None,
            conjured: false,
        })
    }

    pub fn affix(&self, id: &str) -> Result<&AffixDef, LoadError> {
        self.loot
            .affixes
            .iter()
            .find(|a| a.id == id)
            .ok_or_else(|| LoadError(format!("unknown affix `{id}`")))
    }

    fn affix_family(&self, a: &AffixDef) -> &AffixFamily {
        self.loot
            .affix_families
            .iter()
            .find(|f| f.id == a.family)
            // Load validation: every affix names a known family.
            .unwrap_or_else(|| panic!("affix `{}` has unknown family", a.id))
    }

    fn affix_kind(&self, a: &AffixDef) -> AffixKind {
        self.affix_family(a).kind
    }

    fn affix_allowed(&self, a: &AffixDef, slot: Slot, group: SlotGroup, ilvl: u32) -> bool {
        let slots = a
            .slots
            .as_ref()
            .unwrap_or_else(|| &self.affix_family(a).slots);
        a.min_ilvl <= ilvl
            && slots.contains(&group)
            && a.only.as_ref().is_none_or(|o| o.contains(&slot))
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_affixes(
        &self,
        spec: &ItemSpec,
        slot: Slot,
        group: SlotGroup,
        n_pre: u32,
        n_suf: u32,
        biases: &[&RegionDef],
        seeded: Option<&SeededDef>,
        rng: &mut Rng,
    ) -> Result<Vec<String>, LoadError> {
        let mut chosen: Vec<String> = vec![];
        let mut families: Vec<String> = vec![];
        for (kind, n) in [(AffixKind::Prefix, n_pre), (AffixKind::Suffix, n_suf)] {
            for _ in 0..n {
                let mut opts = vec![];
                for a in &self.loot.affixes {
                    let fam = self.affix_family(a);
                    if fam.kind != kind
                        || families.contains(&fam.id)
                        || !self.affix_allowed(a, slot, group, spec.ilvl)
                    {
                        continue;
                    }
                    if let Some(s) = seeded {
                        if !fam.tags.iter().any(|t| s.pool_tags.contains(t)) {
                            continue;
                        }
                    }
                    let mut w = a.weight * self.class_lean(spec, a);
                    for bias in biases {
                        w *= bias.affix_mult.get(&fam.id).copied().unwrap_or(1.0);
                        w *= bias.affix_mult.get(&a.id).copied().unwrap_or(1.0);
                    }
                    opts.push((a, w));
                }
                let Some(i) = pick(rng, &opts) else { break };
                families.push(opts[i].0.family.clone());
                chosen.push(opts[i].0.id.clone());
            }
        }
        Ok(chosen)
    }

    /// A Common's unnamed minor affix: any affix that fits the slot.
    fn pick_minor(
        &self,
        spec: &ItemSpec,
        slot: Slot,
        group: SlotGroup,
        rng: &mut Rng,
    ) -> Option<&AffixDef> {
        let opts: Vec<(&AffixDef, f32)> = self
            .loot
            .affixes
            .iter()
            .filter(|a| self.affix_allowed(a, slot, group, spec.ilvl))
            .map(|a| (a, a.weight * self.class_lean(spec, a)))
            .collect();
        pick(rng, &opts).map(|i| opts[i].0)
    }

    fn pick_aspect(
        &self,
        base: &BaseDef,
        biases: &[&RegionDef],
        rng: &mut Rng,
    ) -> Option<String> {
        let opts: Vec<(&AspectDef, f32)> = self
            .loot
            .aspects
            .iter()
            .filter(|a| !a.signature && a.treasure_weight.is_none() && self.aspect_allowed(a, base))
            .map(|a| (a, a.regional_weight(biases)))
            .collect();
        pick(rng, &opts).map(|i| opts[i].0.id.clone())
    }

    /// 06 §3.6 grammar (as settled in systems/LOOT.md): `[Prefix] [Material] [Base] [of Suffix]`,
    /// Commons `[Material] [Base]`. Exquisite and Mythic show their aspect as a badge, not in the name.
    fn item_name(&self, b: &BaseDef, material: &str, affixes: &[String]) -> String {
        let mut pre = None;
        let mut suf = None;
        for id in affixes {
            if let Ok(a) = self.affix(id) {
                match self.affix_kind(a) {
                    AffixKind::Prefix if pre.is_none() => pre = Some(a.name.as_str()),
                    AffixKind::Suffix if suf.is_none() => suf = Some(a.name.as_str()),
                    _ => {}
                }
            }
        }
        let mut parts = vec![];
        if let Some(p) = pre {
            parts.push(p);
        }
        if !material.is_empty() {
            parts.push(material);
        }
        parts.push(&b.name);
        if let Some(s) = suf {
            parts.push(s);
        }
        parts.join(" ")
    }

    /// Expected copper per kill from coin, trophies and selling the items
    /// (at `economy.sell_ratio`), for the wage check. Analytic, no rolling.
    pub fn expected_income_per_kill(&self, level: u32, rank: Rank, family: &str) -> f64 {
        let rl = &self.loot.ranks[&rank];
        let Some(fam) = self.loot.mob_families.get(family) else {
            return 0.0;
        };
        let coin_base = self.loot.coin.at(level as f32).max(0.0) * rl.coin;
        let spread = (self.loot.coin_spread[0] + self.loot.coin_spread[1]) as f64 / 2.0;
        let coin = rl
            .purse(fam, coin_base)
            .map_or(0.0, |purse| (f64::from(purse) * spread).max(1.0));
        let trophy =
            fam.trophy_chance as f64 * f64::from(coin_base * self.loot.trophy_value).max(1.0);
        // The first levels drop Common only, more often (items.json `mundane`).
        let mundane = level <= self.items.mundane.max_mob_level;
        let roll = self.equipment_roll(fam, rl, level, false);
        let n_items = f64::from(roll.chance) * f64::from(roll.count[0] + roll.count[1]) / 2.0;
        // What one find of `least` or better is worth on average.
        let find_value = |least: Rarity| {
            let odds = if mundane { vec![(least, 1.0)] } else { self.find_odds(rank, least) };
            let total: f64 = odds.iter().map(|(_, w)| f64::from(*w)).sum();
            odds.iter()
                .map(|(r, w)| {
                    let il = (level as i32 + self.items.rarities[r].ilvl_offset).clamp(1, 65) as u32;
                    f64::from(*w) / total.max(1e-9) * self.item_value(il, *r) as f64
                })
                .sum::<f64>()
        };
        let mut finds = n_items * find_value(Rarity::Common);
        if rank == Rank::Veteran {
            // One more, magic, when nothing it rolled was (`kill_drop`).
            let common = if mundane { 1.0 } else { f64::from(rl.rarity[&Rarity::Common]) };
            finds += (1.0 - n_items.min(1.0) * (1.0 - common)) * find_value(Rarity::Uncommon);
        }
        coin + (trophy + finds) * self.economy.sell_ratio as f64
    }
}

#[test]
fn vault_bias_only_changes_eligible_weapon_and_plate_weights() {
    let rules = crate::test_rules();
    let vault = rules.drop_context("baron_aldric_vane", 26, true).unwrap();
    let hall = rules.drop_context("steward_malrik", 20, true).unwrap();
    for (id, expected) in [("greatsword", 2.), ("plate_head", 3.), ("reliquary", 1.)] {
        let base = rules.base(id).unwrap();
        assert_eq!(vault.base_weights.weight(base), expected);
        assert_eq!(hall.base_weights.weight(base), 1.);
    }
    assert!(!rules
        .can_use("wizard", rules.base("plate_head").unwrap())
        .unwrap());
}

/// `rarity_key` re-exported for callers printing items.
pub fn rarity_name(r: Rarity) -> &'static str {
    rarity_key(r)
}

#[test]
fn class_loot_leans_its_affixes_to_the_class_but_still_rolls_others() {
    let rules = crate::test_rules();
    assert_eq!(
        rules.stat_use("warrior", ItemStat::SpellPower).unwrap(),
        0.0
    );
    assert_eq!(rules.stat_use("wizard", ItemStat::SpellPower).unwrap(), 1.0);
    assert!(
        rules.stat_use("wizard", ItemStat::Str).unwrap()
            < rules.stat_use("wizard", ItemStat::Res).unwrap()
    );
    // Share of a warrior's affix weight that goes to stats it uses, on chests rolled for
    // the warrior and on chests rolled for nobody.
    let used = |class: Option<&str>| {
        let (mut sum, mut n) = (0.0, 0.0);
        for seed in 0..120u64 {
            let spec = ItemSpec {
                base: "plate_chest".into(),
                rarity: Rarity::Rare,
                ilvl: 30,
                region: None,
                lineage: None,
                quality: None,
                crafted: false,
                class: class.map(str::to_string),
            };
            let item = rules.build_item(&spec, seed).unwrap();
            for id in &item.affixes {
                let a = rules.affix(id).unwrap();
                let w = &spec;
                let lean = rules.class_lean(
                    &ItemSpec {
                        class: Some("warrior".into()),
                        ..w.clone()
                    },
                    a,
                );
                sum += lean;
                n += 1.0;
            }
        }
        sum / n
    };
    let (lean, even) = (used(Some("warrior")), used(None));
    assert!(
        lean > even + 0.15,
        "for the warrior {lean:.2}, for nobody {even:.2}"
    );
    assert!(lean < 0.98, "off-class affixes still roll: {lean:.2}");
}

#[test]
fn loot_bags_have_their_rarity_size_and_roll_on_their_own_stream() {
    let r = crate::test_rules();
    let plain = r.vendor_bag(20).unwrap();
    for (rarity, key) in [
        (Rarity::Common, "vendor"),
        (Rarity::Uncommon, "uncommon"),
        (Rarity::Rare, "rare"),
        (Rarity::Exquisite, "exquisite"),
        (Rarity::Mythic, "mythic"),
    ] {
        let b = r.loot_bag(rarity, 20).unwrap();
        assert_eq!(b.slots, r.economy.inventory.bag_sizes[key], "{rarity:?}");
        assert_eq!(b.rarity, Some(rarity));
        assert!(!b.name.is_empty() && b.value >= plain.value);
    }
    // Same seed, same bag; a boss leaves one about as often as loot.json says.
    let mut n = 0;
    for seed in 0..2000 {
        let a = r.roll_bag(Rank::Boss, 20, seed).unwrap();
        assert_eq!(a, r.roll_bag(Rank::Boss, 20, seed).unwrap());
        n += usize::from(a.is_some());
    }
    let want = r.loot.bags.drop_chance[&Rank::Boss] * 2000.0;
    assert!(
        (n as f32 - want).abs() < want * 0.3,
        "{n} bags, want about {want}"
    );
}

#[test]
fn only_carriers_roll_full_gear_even_when_bonus_armour_and_bags_are_certain() {
    let mut r = crate::test_rules().clone();
    assert_eq!(r.loot.keepsake_chance, 0.01);
    r.loot.keepsake_chance = 1.0;
    r.loot.bags.drop_chance.insert(Rank::Standard, 1.0);
    for f in &r.mobs.families {
        if !f.tags.iter().any(|t| t == "beast")
            && !matches!(f.id.as_str(), "ooze" | "dragonkin" | "elemental_fire")
        {
            continue;
        }
        let mut ctx = DropContext::new(2, Rank::Standard, &f.id);
        ctx.gear_chance = 1.0;
        ctx.dungeon = true;
        let drop = r.kill_drop(&ctx, 17).unwrap();
        assert!(drop.bags.is_empty(), "{}", f.id);
        let wild = f.tags.iter().any(|t| t == "wild");
        assert_eq!(drop.items.len(), usize::from(!wild), "{}", f.id);
        for item in drop.items {
            let slot = r.base(&item.base).unwrap().slot;
            assert!(matches!(slot, Slot::Ring | Slot::Trinket), "{}", f.id);
        }
    }
    let mut ctx = r.drop_context("terrace_robber", 1, false).unwrap();
    assert_eq!(ctx.gear_chance, 0.35);
    ctx.gear_chance = 1.0;
    let drop = r.kill_drop(&ctx, 17).unwrap();
    assert!(drop.coin > 0 && drop.bags.len() == 1);
    assert!(drop.items.iter().any(|i| i.armor > 0.0));
    ctx.share = DropShare::SeededOnly;
    let personal = r.kill_drop(&ctx, 17).unwrap();
    assert!(personal.items.is_empty() && personal.bags.is_empty());
}

#[test]
fn ordinary_enchantments_grow_with_item_level_and_named_gear_keeps_its_signature() {
    let rules = crate::test_rules();
    let chance = |rarity: Rarity, level| rules.items.rarities[&rarity].aspect_chance(level);
    for level in 1..=rules.items.ilvl_max {
        for rarity in [Rarity::Worn, Rarity::Common, Rarity::Uncommon] {
            assert_eq!(chance(rarity, level), 0.);
        }
        let rare = chance(Rarity::Rare, level);
        let exquisite = chance(Rarity::Exquisite, level);
        assert!(0. < rare && rare < exquisite && exquisite < 1.);
        assert_eq!(chance(Rarity::Mythic, level), 1.);
        if level > 1 {
            assert!(rare > chance(Rarity::Rare, level - 1));
            assert!(exquisite > chance(Rarity::Exquisite, level - 1));
        }
    }
    for (level, rare, exquisite) in [(10, 0.05, 0.25), (60, 0.20, 0.75)] {
        assert!((chance(Rarity::Rare, level) - rare).abs() < 0.0001);
        assert!((chance(Rarity::Exquisite, level) - exquisite).abs() < 0.0001);
    }
    // Exercise the public assembler as well as the curve. A fixed recipe and
    // fixed seeds catch a caller using the same chance at both ends.
    let count = |ilvl| {
        let spec = ItemSpec {
            base: "staff".into(), rarity: Rarity::Exquisite, ilvl, region: None,
            lineage: None, quality: None, crafted: false, class: None,
        };
        (0..64).filter(|&seed| {
            let item = rules.loot(&LootSource::Exact(&spec), seed).unwrap().one().unwrap();
            rules.item_aspect(&item).is_some()
        }).count()
    };
    assert!(count(10) < 28 && count(60) > 36);
    let id = "sailcloth_keepsake";
    let item = rules.loot(&LootSource::Seeded { id }, 12).unwrap().one().unwrap();
    let named = rules.loot.seeded_items.iter().find(|s| s.id == id).unwrap();
    assert_eq!(rules.item_aspect(&item).unwrap().id, named.signature);
}

#[test]
fn equipment_rolls_stay_private_to_the_kill_roller() {
    let src = include_str!("loot.rs");
    for name in ["roll_item", "roll_bag", "roll_armour", "equipment_roll"] {
        let declaration = format!("fn {name}(");
        assert!(src
            .lines()
            .any(|line| line.trim_start().starts_with(&declaration)));
    }
}
