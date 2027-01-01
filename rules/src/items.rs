//! `items.json` (the item model) and `loot.json` (drops, affixes, aspects,
//! regional bias, seeded items) as strict types. The roller is `loot.rs`.

use crate::data::{ArmorWeight, Curve, DamageType, Rank, Rarity, StatusDef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// items.json
// ---------------------------------------------------------------------------

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    MainHand,
    OffHand,
    TwoHand,
    Ranged,
    Head,
    Shoulders,
    Chest,
    Wrists,
    Hands,
    Waist,
    Legs,
    Feet,
    Neck,
    Ring,
    Trinket,
    Cloak,
    LightSource,
    ClassFocus,
    MountTack,
}

pub const ALL_SLOTS: [Slot; 19] = [
    Slot::MainHand,
    Slot::OffHand,
    Slot::TwoHand,
    Slot::Ranged,
    Slot::Head,
    Slot::Shoulders,
    Slot::Chest,
    Slot::Wrists,
    Slot::Hands,
    Slot::Waist,
    Slot::Legs,
    Slot::Feet,
    Slot::Neck,
    Slot::Ring,
    Slot::Trinket,
    Slot::Cloak,
    Slot::LightSource,
    Slot::ClassFocus,
    Slot::MountTack,
];

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum SlotGroup {
    Weapon,
    Armor,
    Jewelry,
    Cloak,
    Light,
    /// The Class Focus slot (Bard instrument, Magician orb): not the Ranger/Monk resource `focus` (NAM-05).
    ClassFocus,
    Tack,
}

/// Everything an item can carry. Costs and caps are in `items.json` → `stats`.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum ItemStat {
    Str,
    Dex,
    Res,
    MaxHp,
    MaxMana,
    Armor,
    AttackPower,
    SpellPower,
    HealingPower,
    MeleeHastePct,
    SpellHastePct,
    CritPct,
    SpellCritPct,
    DodgePct,
    ParryPct,
    BlockPct,
    BlockValue,
    HpRegen,
    ManaRegen,
    EnduranceRegen,
    ResFire,
    ResCold,
    ResPoison,
    ResDisease,
    ResArcane,
    ResShadow,
    ArmorPenPct,
    LifestealPct,
    ThreatPct,
    PetPowerPct,
    DotPowerPct,
    UndeadBanePct,
    PotionPct,
    /// Strength of the wearer's songs (Bard).
    SongPotencyPct,
    /// Healing the wearer receives.
    HealingTakenPct,
    PoisePct,
    LightRadiusM,
    MoveSpeedPct,
    StealthRating,
    /// Adds to the climbing skill (percentage points; `world.json` movement `climb`).
    ClimbPct,
    DetectionRating,
}

/// Where an item stat takes effect once worn. Every stat has a place:
/// an item line no rule reads would be a line that does nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StatUse {
    /// Read straight off the worn gear when the sheet is built (`player_sheet_with`),
    /// or by the light and climbing rules.
    Sheet,
    /// A combat stat on the gear's hidden passive status: the value times the factor.
    Fight(crate::data::Stat, f32),
    /// Waiting for its system: nothing reads it yet, so nothing may roll it
    /// (`every_stat_an_item_can_carry_does_something`).
    Unread,
}

impl ItemStat {
    /// Where this stat counts when the item is worn.
    pub fn takes_effect(self) -> StatUse {
        use crate::data::{Resource, Stat};
        use ItemStat as S;
        match self {
            S::Str
            | S::Dex
            | S::Res
            | S::MaxHp
            | S::MaxMana
            | S::Armor
            | S::AttackPower
            | S::SpellPower
            | S::MeleeHastePct
            | S::SpellHastePct
            | S::CritPct
            | S::SpellCritPct
            | S::DodgePct
            | S::ParryPct
            | S::BlockPct
            | S::ResFire
            | S::ResCold
            | S::ResPoison
            | S::ResDisease
            | S::ResArcane
            | S::ResShadow
            | S::ThreatPct
            | S::LightRadiusM
            | S::MoveSpeedPct
            | S::ClimbPct => StatUse::Sheet,
            S::HealingPower => StatUse::Fight(Stat::HealingPower, 1.0),
            S::HealingTakenPct => StatUse::Fight(Stat::HealingTakenPct, 0.01),
            S::ArmorPenPct => StatUse::Fight(Stat::ArmorPierce, 0.01),
            // "Per 5 s" on the item; the fight recovers per second.
            S::HpRegen => StatUse::Fight(Stat::Regen(Resource::Hp), 0.2),
            S::ManaRegen => StatUse::Fight(Stat::Regen(Resource::Mana), 0.2),
            S::EnduranceRegen => StatUse::Fight(Stat::Regen(Resource::Endurance), 0.2),
            S::LifestealPct => StatUse::Fight(Stat::Lifesteal, 0.01),
            S::DotPowerPct => StatUse::Fight(Stat::PeriodicDamagePct, 0.01),
            S::UndeadBanePct => StatUse::Fight(Stat::BaneDamagePct, 0.01),
            S::PetPowerPct => StatUse::Fight(Stat::PetPowerPct, 0.01),
            S::BlockValue => StatUse::Fight(Stat::BlockValue, 1.0),
            S::PoisePct => StatUse::Fight(Stat::Poise, 0.01),
            S::StealthRating => StatUse::Fight(Stat::Stealth, 1.0),
            S::DetectionRating => StatUse::Fight(Stat::Detection, 1.0),
            // Potions and bandages are not in the game yet; song potency is the bard thread's.
            S::PotionPct | S::SongPotencyPct => StatUse::Unread,
        }
    }

    pub fn is_attribute(self) -> bool {
        matches!(self, ItemStat::Str | ItemStat::Dex | ItemStat::Res)
    }
    pub fn is_resist(self) -> bool {
        matches!(
            self,
            ItemStat::ResFire
                | ItemStat::ResCold
                | ItemStat::ResPoison
                | ItemStat::ResDisease
                | ItemStat::ResArcane
                | ItemStat::ResShadow
        )
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StatDef {
    /// Budget points one unit of the stat costs.
    pub cost: f32,
    /// Most one item may carry (0 = no cap).
    pub cap: f32,
    /// Least a bonus gives of it: an item too small for that much never rolls it.
    pub least: f32,
    /// Decimals the rolled value keeps.
    pub decimals: u32,
    pub name: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RarityDef {
    /// Power budget multiplier (06 §3.3).
    pub budget: f32,
    /// How its pieces are made; a Common may be made better or worse ([`crate::loot::Craft`]).
    pub craft: crate::loot::Craft,
    /// Added to the mob level to get the item level (LOT-02).
    pub ilvl_offset: i32,
    /// Share of this rarity's budget that rolled items put into primary
    /// attributes; the simulator's gear model uses it. A pin keeps it equal to
    /// what the roller makes.
    pub attribute_share: f32,
    /// Possible [prefixes, suffixes] counts; one is picked at random. Each raises one stat.
    pub affixes: Vec<[u32; 2]>,
    /// Its random items always have an enchantment; those of the others never do.
    pub enchanted: bool,
    /// Has an open Loom-Socket.
    pub socket: bool,
    /// Ch. 05 §4.7.3 emissive ceiling.
    pub emissive_cap: f32,
    /// Vendor value multiplier.
    pub value: f32,
    /// Loom-Tempering charges (reforges) the item starts with.
    pub tempering: u32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SlotDef {
    /// Share of an item's power budget this slot gets.
    pub budget: f32,
    /// Share of a full armour set's armour value.
    #[serde(default)]
    pub armor: f32,
    pub group: SlotGroup,
    /// Slots this one occupies on the paperdoll (two-hand fills main and off hand).
    #[serde(default)]
    pub fills: Vec<Slot>,
    /// Paperdoll slots of this kind (two rings).
    #[serde(default = "one_u32")]
    pub count: u32,
}

fn one_u32() -> u32 {
    1
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RequiredLevel {
    /// Required level = item level + offset, at most `max`. At -5 anybody
    /// wears an item up to 5 levels above them (Arnd, 2026-12-21).
    pub offset: i32,
    pub max: u32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Quality {
    /// Craft-quality multiplier range of dropped items.
    pub drop: [f32; 2],
    /// Range of artisan-crafted (Masterwork) bases.
    pub crafted: [f32; 2],
    pub crafted_extra_tempering: u32,
}

#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields, default)]
pub struct TierBonus {
    pub armor_pct: f32,
    pub weapon_pct: f32,
    /// Multiplies rolled resist values.
    pub resist_pct: f32,
    /// Multiplies rolled critical chance values.
    pub crit_pct: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TierDef {
    pub tier: u32,
    pub ilvl: [u32; 2],
    pub metal: String,
    pub hide: String,
    pub cloth: String,
    pub wood: String,
    /// What a worn weapon of this tier is called before its base ("Rusty" Short Sword).
    pub worn_metal: String,
    pub worn_wood: String,
    pub bonus: TierBonus,
    /// Every item of this tier carries the Magic/Silver tag.
    pub magic: bool,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MaterialKind {
    Metal,
    Hide,
    Cloth,
    Wood,
    None,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WeaponBase {
    pub delay: f32,
    pub damage_type: DamageType,
    /// Key into `hand`.
    pub hand: String,
    /// What a caster's weapon is for, as damage is for a blade: the share of a Common item's
    /// budget in its slot that it gives in spell power ([`crate::Rules::spell_power`]).
    #[serde(default)]
    pub spell_power: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ShieldBase {
    pub block: f32,
    /// Share of a full plate set's armour.
    pub armor: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LightBase {
    pub radius: f32,
    pub fuel: String,
    pub minutes: f32,
    pub warmth: bool,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BaseDef {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    /// Weapon skill or item family (`sword`, `shield`, `plate`, `instrument`...).
    pub kind: String,
    #[serde(default)]
    pub weapon: Option<WeaponBase>,
    #[serde(default)]
    pub shield: Option<ShieldBase>,
    #[serde(default)]
    pub light: Option<LightBase>,
    #[serde(default)]
    pub armor_weight: Option<ArmorWeight>,
    /// Classes that may use it; empty = everyone allowed by weight and weapon skills.
    #[serde(default)]
    pub classes: Vec<String>,
    /// Stone.
    pub weight: f32,
    /// A cloak's armour, as a share of a full plate set's.
    #[serde(default)]
    pub armor: f32,
    /// What the magic of this kind of thing likes to raise (a quiver's pierces armour, a drum's
    /// lends spell power): `lean_share` of its magic pieces raise one of these.
    #[serde(default)]
    pub leans: Vec<ItemStat>,
    pub material: MaterialKind,
    /// Random drops can be this base (tack comes from vendors and crafting).
    #[serde(default = "yes")]
    pub drops: bool,
    #[serde(default)]
    pub note: String,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClassUse {
    pub weapons: Vec<String>,
    pub dual_wield: bool,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TackDef {
    pub speed_pct: BTreeMap<Rarity, f32>,
    pub bag_slots: BTreeMap<Rarity, u32>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Durability {
    pub max: f32,
    pub loss_per_death: f32,
    /// Mutate only via items.json. Check wear with Durability::intact.
    broken_at: f32,
    pub repair_value_share: f32,
    pub note: String,
}

impl Durability {
    pub fn intact(&self, durability: f32) -> bool {
        durability > self.broken_at
    }

    pub(crate) fn after_death(&self, durability: f32) -> f32 {
        (durability - self.loss_per_death).max(self.broken_at)
    }
}

#[test]
fn broken_gear_stops_at_the_same_boundary_for_combat_and_the_sheet() {
    let d = &crate::test_rules().items.durability;
    assert!(!d.intact(d.broken_at));
    assert!(d.intact(d.broken_at + 1.));
    assert_eq!(d.after_death(d.broken_at), d.broken_at);
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ItemsFile {
    pub note: String,
    /// ItemPowerBudget = (a + b·iLvl + c·iLvl²) · rarity budget · slot budget · quality.
    pub budget: Curve,
    pub ilvl_max: u32,
    pub required_level: RequiredLevel,
    pub rarities: BTreeMap<Rarity, RarityDef>,
    pub crafts: crate::loot::Crafts,
    /// How often a magic piece raises what its base `leans` to (where that is worth having yet).
    pub lean_share: f32,
    pub kits: Kits,
    /// Random item-level spread added to mob level + rarity offset.
    pub ilvl_roll: [i32; 2],
    pub quality: Quality,
    /// Last encounter level where random weapons target the primary class style.
    pub starter_weapon_through: u32,
    /// Weapon DPS at iLvl = (a + b·iLvl) · hand · how well it is made.
    pub weapon_dps: Curve,
    pub hand: BTreeMap<String, f32>,
    /// A one-hand weapon in the off hand adds this share of its DPS.
    pub off_hand_weapon: f32,
    /// Min/max hit = average hit × (1 ∓ spread).
    pub hit_spread: f32,
    pub slots: BTreeMap<Slot, SlotDef>,
    pub stats: BTreeMap<ItemStat, StatDef>,
    pub tiers: Vec<TierDef>,
    pub wood_kinds: Vec<String>,
    /// Stone a full armour set of each weight weighs.
    pub set_weight: BTreeMap<ArmorWeight, f32>,
    pub tack: TackDef,
    pub durability: Durability,
    pub class_use: BTreeMap<String, ClassUse>,
    /// The plain gear of the first levels: no bonuses, only damage, armour and the like.
    pub mundane: Mundane,
    pub bases: Vec<BaseDef>,
}

/// What a character of a level usually wears: the simulator's gear model
/// ([`crate::Rules::model_gear`]) and the kits of test characters.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kits {
    pub note: String,
    /// How its plain pieces are made.
    pub craft: crate::loot::CraftOdds,
    /// Share of the pieces that are of the kit's rarity; the rest are plain.
    pub magic: BTreeMap<Rarity, f32>,
}

/// What very low level mobs drop is plain (Arnd, 2026-12-12).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mundane {
    pub note: String,
    /// Random drops from mobs up to this level are always Common (bosses'
    /// seeded items are not random drops).
    pub max_mob_level: u32,
    /// Those mobs drop items this many times as often (plain gear to hunt for).
    pub item_mult: f32,
}

// ---------------------------------------------------------------------------
// loot.json
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RankLoot {
    /// Chance a kill drops items at all.
    pub item_chance: f32,
    /// How many items when it does: [min, max].
    pub items: [u32; 2],
    /// Share of the rank's value paid directly to the ordinary loot owner.
    pub(crate) purse_share: f32,
    /// Multiplies the level curve for both purses and trophies.
    pub coin: f32,
    pub rarity: BTreeMap<Rarity, f32>,
    /// How its plain finds are made.
    pub craft: crate::loot::CraftOdds,
    /// Plain masterwork pieces it leaves beside them, every time (a gear carrier).
    pub masterworks: u32,
}

/// What is always good, whoever finds it (`loot.json` → `good_finds`): a plain
/// one is a masterwork.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GoodFinds {
    pub note: String,
    pub rarity: BTreeMap<Rarity, f32>,
}

/// What lies in chests (`loot.json` → `treasure`); a plain piece is a masterwork.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TreasureOdds {
    pub note: String,
    pub chest: BTreeMap<Rarity, f32>,
    /// The chest at a dungeon's end.
    pub great: BTreeMap<Rarity, f32>,
}

/// Bags on bodies (`loot.json` → `bags`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BagLoot {
    pub note: String,
    /// Chance a kill of the rank leaves a bag.
    pub drop_chance: BTreeMap<Rank, f32>,
    pub rarity: BTreeMap<Rank, BTreeMap<Rarity, f32>>,
    /// What a bag of each rarity is called.
    pub names: BTreeMap<Rarity, String>,
    /// Its value as a multiple of the vendor bag's price.
    pub value_mult: BTreeMap<Rarity, f32>,
    /// Stone.
    pub weight: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DungeonLoot {
    pub upgrade_chance: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FamilyLoot {
    /// Read only via Rules::equipment_roll. Required even for new non-carriers.
    pub(crate) carry: Carry,
    /// What its trophy is called (a pelt, a fang, gear-scrap).
    #[serde(default)]
    pub trophy: String,
    /// Validated against family tags at load. Read via RankLoot::purse.
    pub(crate) coin: bool,
    /// Chance of a trophy (pelt, fang, gear-scrap): vendor value and crafting material.
    pub trophy_chance: f32,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Carry {
    Gear,
    Keepsake,
    None,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SeededRules {
    pub boss_first_kill: f32,
    pub boss_repeat: f32,
    pub sovereign: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AffixKind {
    Prefix,
    Suffix,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AffixFamily {
    pub id: String,
    pub kind: AffixKind,
    pub name: String,
    pub slots: Vec<SlotGroup>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AffixDef {
    pub id: String,
    pub family: String,
    pub name: String,
    pub min_ilvl: u32,
    pub weight: f32,
    /// The one stat it raises.
    pub stat: ItemStat,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Overrides the family's slot groups.
    #[serde(default)]
    pub slots: Option<Vec<SlotGroup>>,
    /// Narrows it further to these slots (climbing lines only on gloves,
    /// boots and belts).
    #[serde(default)]
    pub only: Option<Vec<Slot>>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AspectDef {
    pub id: String,
    pub name: String,
    pub tradition: String,
    pub tags: Vec<String>,
    /// A toggle the wearer starts every fight with; its procs are the aspect.
    pub status: StatusDef,
    #[serde(default)]
    pub slots: Option<Vec<SlotGroup>>,
    /// Exact paperdoll slots and base kinds narrow the group filter.
    #[serde(default)]
    pub only: Option<Vec<Slot>>,
    #[serde(default)]
    pub kinds: Option<Vec<String>>,
    /// How often it comes up beside the others that fit, in chests and on kills alike.
    #[serde(default = "even_weight")]
    pub weight: f32,
    #[serde(default)]
    pub motion: Option<crate::gear::GearMotion>,
    #[serde(default)]
    pub disguise: Option<String>,
    /// What the wearer notices, in plain words. The card adds the numbers.
    pub description: String,
    /// The own enchantment of one named item; never rolled at random.
    #[serde(default)]
    pub signature: bool,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RegionMaterial {
    pub kind: MaterialKind,
    pub name: String,
    pub tier: u32,
    pub weight: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RegionDef {
    pub id: String,
    /// `region` (where) or `lineage` (who dropped it); both can apply at once.
    pub kind: String,
    pub materials: Vec<RegionMaterial>,
    /// Weight multipliers keyed by affix family id or affix id.
    pub affix_mult: BTreeMap<String, f32>,
    /// Weight multipliers keyed by aspect tag.
    pub aspect_mult: BTreeMap<String, f32>,
    /// Salvage essence of the region.
    pub essence: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SeededDef {
    pub id: String,
    pub name: String,
    /// Boss or quest that gives it.
    pub source: String,
    pub base: String,
    pub rarity: Rarity,
    pub ilvl: u32,
    pub material: String,
    /// The stats its bonuses raise, one each; they share its whole budget.
    pub raises: Vec<ItemStat>,
    /// Its own enchantment, which no other item has. Most named items have none;
    /// those of an enchanted rarity must.
    #[serde(default)]
    pub signature: Option<String>,
}

fn even_weight() -> f32 {
    1.0
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LootFile {
    pub note: String,
    pub ranks: BTreeMap<Rank, RankLoot>,
    pub good_finds: GoodFinds,
    pub treasure: TreasureOdds,
    /// Base copper at level L, before the rank multiplier and purse share.
    pub coin: Curve,
    pub coin_spread: [f32; 2],
    pub dungeon: DungeonLoot,
    /// Absolute probability of one small find on a keepsake carrier.
    pub(crate) keepsake_chance: f32,
    pub mob_families: BTreeMap<String, FamilyLoot>,
    /// The weapons mobs carry, seen in their hands and left in their loot.
    pub(crate) arms: crate::loot::Arms,
    /// A trophy's vendor value as a share of the mob's coin curve.
    pub trophy_value: f32,
    pub trophy_note: String,
    /// Bags a kill can leave ([`crate::Rules::loot`]).
    pub bags: BagLoot,
    pub seeded: SeededRules,
    /// How co-op loot is shared. Only `personal` exists.
    pub co_op: String,
    /// Share of item drops picked from bases the looter's class can use.
    pub usable_bias: f32,
    /// Weight an affix keeps on a usable drop when the looter's class uses none
    /// of its stats (1 = no lean).
    pub class_affix_floor: f32,
    pub class_affix_note: String,
    pub usable_note: String,
    pub affix_families: Vec<AffixFamily>,
    pub affixes: Vec<AffixDef>,
    pub aspects: Vec<AspectDef>,
    pub regions: Vec<RegionDef>,
    pub seeded_items: Vec<SeededDef>,
}
