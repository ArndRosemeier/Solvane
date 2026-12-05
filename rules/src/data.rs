//! The game's rules as data: every type here is read from `data/*.json`.
//!
//! These are plain data records (DTOs). Nothing in the game mutates them after
//! loading; the combat state lives in `fight.rs` and only reads them.
//! Parsing is strict (`deny_unknown_fields`): a typo in a data file is a load
//! error, never a silently ignored field.

use serde::Deserialize;
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// Small shared enums
// ---------------------------------------------------------------------------

/// The six primary attributes (Chapter 06 §1.3).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Attr {
    Str,
    Agi,
    Sta,
    Int,
    Wis,
    Wil,
}

pub const ATTRS: [Attr; 6] = [
    Attr::Str,
    Attr::Agi,
    Attr::Sta,
    Attr::Int,
    Attr::Wis,
    Attr::Wil,
];

/// The six resist channels (Chapter 06 §1.3).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum ResistChannel {
    Fire,
    Cold,
    Poison,
    Disease,
    Arcane,
    Shadow,
}

/// Every damage type an ability or attack can deal. Which defence applies to
/// each one is data (`combat.json` → `damage_types`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum DamageType {
    Slash,
    Pierce,
    Blunt,
    Fire,
    Cold,
    Poison,
    Disease,
    Arcane,
    Shadow,
    Radiant,
    Nature,
    Lightning,
    Astral,
    Psychic,
    Spirit,
}

/// What protects against a damage type.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Defence {
    /// Physical: armour mitigation.
    Armor,
    /// One resist channel.
    Resist(ResistChannel),
}

/// Resource pools (Chapter 06 §1.3; Monk's pool is `ki`, Ranger's `focus`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Resource {
    Mana,
    Endurance,
    Ki,
    Focus,
    Zeal,
    Dread,
    Momentum,
    Edge,
    LeyCharge,
    /// Health used as a resource (Cannibalize, Lich Form).
    Hp,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArmorWeight {
    Cloth,
    Leather,
    Chain,
    Plate,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Exquisite,
    Mythic,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Rank {
    Minion,
    Standard,
    Veteran,
    Boss,
    Sovereign,
}

/// Who an effect lands on.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    #[default]
    Target,
    #[serde(rename = "self")]
    Caster,
    /// The user's pet (Mend Elemental, Cinder-Mantle on the pet). Nothing happens without one.
    Pet,
}

/// Crowd control a status imposes.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Cc {
    /// Cannot act or move.
    Stun,
    /// Cannot move; can act.
    Root,
    /// Cannot act or move; any damage ends it.
    Mez,
    /// Runs away from its attacker and does not act.
    Fear,
    /// Cannot cast spells.
    Silence,
    /// Fights for the caster. Needs a second enemy; the 1v1 simulator refuses it.
    Charm,
}

// ---------------------------------------------------------------------------
// Stats that statuses and gear modify
// ---------------------------------------------------------------------------

/// A number a status or item changes. Percent stats are fractions (0.10 = 10%).
/// Modifiers of one stat add up; the total is applied where the stat is used.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Stat {
    Attr(Attr),
    MaxHpPct,
    ArmorPct,
    /// All damage this unit deals.
    DamageDonePct,
    /// All damage this unit takes (negative = reduction).
    DamageTakenPct,
    /// Physical damage this unit takes (negative = reduction).
    PhysicalTakenPct,
    /// Melee attack speed. A Slow is a negative value on the target.
    MeleeHaste,
    /// Cast speed. Negative on a target lengthens its casts.
    SpellHaste,
    MoveSpeedPct,
    Resist(ResistChannel),
    ResistAll,
    CritChance,
    CritDamage,
    AttackPower,
    SpellPower,
    HealingPower,
    HealingDonePct,
    HealingTakenPct,
    /// Multiplies regeneration of every pool.
    RegenPct,
    Dodge,
    Parry,
    Block,
    ThreatPct,
    /// Fraction of armour ignored by this unit's attacks.
    ArmorPierce,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StatMod {
    pub stat: Stat,
    pub value: f32,
    /// Added per level of the status's source above 1 (Turgur's slow grows 35% → 55%).
    #[serde(default)]
    pub per_level: f32,
}

// ---------------------------------------------------------------------------
// Conditions: when an ability may be used, when a bonus applies, rotations
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Parry,
    Block,
    Dodge,
    Crit,
    Kill,
    /// This unit stunned or interrupted its target.
    Stunned,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "if", rename_all = "snake_case", deny_unknown_fields)]
pub enum Condition {
    TargetHpBelow {
        pct: f32,
    },
    TargetHpAbove {
        pct: f32,
    },
    SelfHpBelow {
        pct: f32,
    },
    SelfHpAbove {
        pct: f32,
    },
    SelfResourceAtLeast {
        resource: Resource,
        amount: f32,
    },
    SelfResourcePctBelow {
        resource: Resource,
        pct: f32,
    },
    SelfResourcePctAbove {
        resource: Resource,
        pct: f32,
    },
    /// The target has a status or innate tag (`undead`, `snared`, `stunned`...).
    TargetHas {
        tag: String,
    },
    TargetLacks {
        tag: String,
    },
    SelfHas {
        tag: String,
    },
    SelfLacks {
        tag: String,
    },
    DistanceAbove {
        m: f32,
    },
    DistanceBelow {
        m: f32,
    },
    PetPresent,
    PetAbsent,
    PetHpBelow {
        pct: f32,
    },
    PetLacks {
        tag: String,
    },
    /// This unit had the event within the last `within` seconds.
    Recent {
        event: Event,
        within: f32,
    },
    TargetCasting,
    /// The target is attacking someone else (a pet), so this unit is "behind".
    TargetLooksAway,
    /// This unit's own target is attacking it.
    HasAggro,
    InCombat,
    OutOfCombat,
    Any {
        of: Vec<Condition>,
    },
    All {
        of: Vec<Condition>,
    },
}

// ---------------------------------------------------------------------------
// Amounts: how big an effect is, as a function of who uses it
// ---------------------------------------------------------------------------

/// The size of a damage, heal or absorb. All parts add up.
/// `spell` scales with the user's level (the "rank scaling": abilities grow
/// continuously with level, there are no ranks) plus their spell or healing
/// power; `weapon` multiplies one average weapon hit (attack power included).
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Amount {
    /// × average weapon hit (1.45 = 145% weapon damage).
    pub weapon: f32,
    /// × the level reference value (`combat.json` → `spell_reference`).
    pub spell: f32,
    /// × the receiver's maximum health.
    pub max_hp_pct: f32,
    /// A fixed number.
    pub flat: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bonus {
    pub when: Condition,
    /// Multiplies the damage when `when` holds (1.4 = +40%).
    #[serde(default = "one")]
    pub mult: f32,
    /// Makes the hit a guaranteed critical when `when` holds.
    #[serde(default)]
    pub crit: bool,
}

fn one() -> f32 {
    1.0
}
fn one_u32() -> u32 {
    1
}
fn three() -> f32 {
    3.0
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Damage {
    pub amount: Amount,
    #[serde(rename = "type")]
    pub dtype: DamageType,
    /// Number of separate hits (each rolls hit and crit on its own).
    #[serde(default = "one_u32")]
    pub hits: u32,
    /// Skips the resist roll and resist mitigation.
    #[serde(default)]
    pub unresistable: bool,
    /// Fraction of armour ignored.
    #[serde(default)]
    pub armor_pierce: f32,
    #[serde(default)]
    pub bonus: Vec<Bonus>,
    /// Fraction of the damage dealt that heals the user.
    #[serde(default)]
    pub lifesteal: f32,
    /// Extra critical chance for this damage.
    #[serde(default)]
    pub crit_chance: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Heal {
    pub amount: Amount,
    #[serde(default = "default_heal_who")]
    pub on: Who,
}

fn default_heal_who() -> Who {
    Who::Caster
}

/// A repeating part of a status: damage, healing or a pool change per tick.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Periodic {
    /// Total damage over the whole duration, split across ticks.
    Damage {
        total: Amount,
        #[serde(rename = "type")]
        dtype: DamageType,
        #[serde(default = "three")]
        tick: f32,
    },
    /// Total healing over the whole duration, split across ticks.
    Heal {
        total: Amount,
        #[serde(default = "three")]
        tick: f32,
    },
    /// A pool change every tick on the status holder (negative drains).
    Resource {
        resource: Resource,
        per_tick_pct: f32,
        #[serde(default = "three")]
        tick: f32,
    },
    /// Re-applies a set of effects every tick from the status holder (songs, auras).
    Pulse {
        effects: Box<Effects>,
        #[serde(default = "three")]
        tick: f32,
    },
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    /// The holder hits with a weapon or ability.
    OnHit,
    OnCrit,
    /// The holder is hit by a melee attack.
    OnStruck,
    OnParry,
    OnDodge,
    OnBlock,
    /// The holder drops below `proc_hp_pct` health.
    OnLowHp,
}

/// An effect a status fires on an event: weapon coatings, damage shields,
/// item aspects and augments all use this.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Proc {
    pub trigger: Trigger,
    #[serde(default = "one")]
    pub chance: f32,
    /// Internal cooldown in seconds.
    #[serde(default)]
    pub icd: f32,
    #[serde(default)]
    pub hp_pct: f32,
    /// Applied by the holder; `target` is whoever the event involved.
    pub effects: Box<Effects>,
}

/// A buff, debuff, damage or healing over time, crowd control, toggle, song,
/// coating or shield: anything that stays on a unit for a while.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StatusDef {
    /// Re-applying the same id refreshes it (or adds a stack).
    pub id: String,
    #[serde(default)]
    pub on: Who,
    /// Seconds. Ignored for toggles.
    #[serde(default)]
    pub duration: f32,
    /// Stays until toggled off or replaced.
    #[serde(default)]
    pub toggle: bool,
    /// Tags conditions can test (`snared`, `rooted`, `song`, `form`...).
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub mods: Vec<StatMod>,
    #[serde(default)]
    pub cc: Option<Cc>,
    #[serde(default)]
    pub periodic: Option<Periodic>,
    /// Absorbs this much damage before it ends.
    #[serde(default)]
    pub absorb: Option<Amount>,
    #[serde(default)]
    pub procs: Vec<Proc>,
    /// Statuses in one group do not stack: the newer one replaces the older.
    /// Without a group, statuses with different ids always stack.
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default = "one_u32")]
    pub max_stacks: u32,
    /// Chance per hit taken that the status breaks (Root).
    #[serde(default)]
    pub break_chance_on_hit: f32,
    /// Enemy statuses are resisted with this channel (CC, debuffs). None = never resisted.
    #[serde(default)]
    pub resist: Option<ResistChannel>,
    /// Makes the land chance ignore the target's resist (still rolls level).
    #[serde(default)]
    pub unresistable: bool,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ResourceFx {
    pub resource: Resource,
    #[serde(default)]
    pub on: Who,
    /// Flat change (negative takes).
    #[serde(default)]
    pub amount: f32,
    /// Change as a fraction of the pool's maximum.
    #[serde(default)]
    pub pct_of_max: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields, default)]
pub struct ThreatFx {
    /// Multiplies the threat this ability's damage or healing makes.
    pub mult: f32,
    /// Flat threat added on the target.
    pub flat: f32,
    /// Puts the user on top of the target's threat list.
    pub taunt: bool,
    /// Fraction of the user's threat removed from the target (Evade, Concussion).
    pub drop_pct: f32,
    /// Wipes the user from every enemy's threat list (Feign Death).
    pub wipe: bool,
    /// Chance the wipe works (Feign Death success).
    pub wipe_chance: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields, default)]
pub struct MovementFx {
    /// The user moves this many metres toward the target (negative: away).
    pub self_move: f32,
    /// The user ends up right behind the target.
    pub behind_target: bool,
    /// The target is pulled into the user's melee range.
    pub pull_target: bool,
    /// The target is pushed this many metres away.
    pub knockback: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CleanseFx {
    #[serde(default = "default_heal_who")]
    pub on: Who,
    /// Removes statuses with any of these tags.
    pub tags: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CooldownFx {
    pub ability: String,
    /// Seconds taken off; a huge value resets.
    pub reduce: f32,
}

/// Everything one ability use can do. An ability fills in only the parts it
/// needs. `fight::Fight::use_ability` applies it; augments are a second
/// `Effects` applied by the same function.
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Effects {
    pub damage: Option<Damage>,
    pub heal: Option<Heal>,
    pub statuses: Vec<StatusDef>,
    pub resources: Vec<ResourceFx>,
    pub threat: Option<ThreatFx>,
    /// Stops the target's current cast.
    pub interrupt: bool,
    pub movement: Option<MovementFx>,
    pub cleanse: Option<CleanseFx>,
    /// Pet template id (`pets` in `mobs.json`).
    pub summon: Option<String>,
    pub cooldowns: Vec<CooldownFx>,
    /// Removes the user's own statuses with these ids (toggles off, ends a form).
    pub end_statuses: Vec<String>,
}

// ---------------------------------------------------------------------------
// Abilities
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    #[default]
    Enemy,
    #[serde(rename = "self")]
    Caster,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cost {
    pub resource: Resource,
    #[serde(default)]
    pub amount: f32,
    /// As a fraction of the pool's maximum.
    #[serde(default)]
    pub pct_of_max: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ability {
    pub id: String,
    pub name: String,
    /// Level the ability unlocks at.
    pub level: u32,
    #[serde(default)]
    pub costs: Vec<Cost>,
    /// Cast time in seconds (0 = instant).
    #[serde(default)]
    pub cast: f32,
    #[serde(default)]
    pub cooldown: f32,
    /// Metres. 0 means the user's melee reach.
    #[serde(default)]
    pub range: f32,
    #[serde(default)]
    pub target: TargetKind,
    /// Triggers the global cooldown.
    #[serde(default = "yes")]
    pub gcd: bool,
    #[serde(default)]
    pub cast_while_moving: bool,
    /// Spells can be silenced and resisted; martial abilities cannot be silenced.
    #[serde(default)]
    pub spell: bool,
    #[serde(default)]
    pub requires: Vec<Condition>,
    pub effects: Effects,
    /// When set, the 1v1 simulator refuses to use the ability and says why.
    #[serde(default)]
    pub sim_unsupported: Option<String>,
    /// Free text: what the bible says, design notes.
    #[serde(default)]
    pub note: String,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RotationStep {
    pub ability: String,
    #[serde(default)]
    pub when: Vec<Condition>,
}

// ---------------------------------------------------------------------------
// Classes and races
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WeaponStyle {
    OneHand,
    OneHandShield,
    TwoHand,
    DualWield,
    Ranged,
    Staff,
    Unarmed,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WeaponDef {
    pub style: WeaponStyle,
    pub delay: f32,
    pub damage_type: DamageType,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PoolDef {
    pub resource: Resource,
    /// Fixed maximum (Endurance 100, Zeal 3...). For mana this is the class
    /// base at level 1 before attributes.
    pub max: f32,
    #[serde(default)]
    pub max_per_level: f32,
    /// Starts full (mana, endurance) or empty (zeal, momentum).
    #[serde(default)]
    pub starts_full: bool,
    /// Per second, in combat.
    #[serde(default)]
    pub regen_combat: f32,
    /// Per second, out of combat.
    #[serde(default)]
    pub regen_rest: f32,
    /// Regeneration as a fraction of the maximum per second (mana scales with pool).
    #[serde(default)]
    pub regen_combat_pct: f32,
    #[serde(default)]
    pub regen_rest_pct: f32,
    /// Lost per second out of combat (momentum-type pools).
    #[serde(default)]
    pub decay_rest: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Behaviour {
    /// Distance the unit tries to fight from.
    pub preferred_range: f32,
    /// Steps back out of melee when the target cannot follow (rooted, snared, feared).
    #[serde(default)]
    pub kite: bool,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClassDef {
    pub id: String,
    pub name: String,
    pub armor: ArmorWeight,
    pub weapon: WeaponDef,
    pub pools: Vec<PoolDef>,
    /// Attribute values at level 1, before race.
    pub attributes: BTreeMap<Attr, f32>,
    /// Attribute gain per level.
    pub attribute_growth: BTreeMap<Attr, f32>,
    pub hp_base: f32,
    pub hp_per_level: f32,
    /// Which attribute fills the mana pool (INT or WIS); none for pure martials.
    #[serde(default)]
    pub mana_attr: Option<Attr>,
    /// Which attribute is spell power (INT or WIS).
    #[serde(default)]
    pub power_attr: Option<Attr>,
    pub dodge: f32,
    #[serde(default)]
    pub parry: f32,
    #[serde(default)]
    pub block: f32,
    /// How gear attribute points split across attributes (sums to 1).
    pub gear_weights: BTreeMap<Attr, f32>,
    /// Songs a Bard can keep up at once.
    #[serde(default)]
    pub song_slots: u32,
    pub behaviour: Behaviour,
    pub abilities: Vec<Ability>,
    /// Priority list: the first usable entry is used.
    pub rotation: Vec<RotationStep>,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RaceDef {
    pub id: String,
    pub name: String,
    pub attributes: BTreeMap<Attr, f32>,
    #[serde(default)]
    pub mods: Vec<StatMod>,
    pub perks: Vec<String>,
}

// ---------------------------------------------------------------------------
// Mobs and pets
// ---------------------------------------------------------------------------

/// `a + b·L + c·L²` for level L.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Curve {
    pub a: f32,
    #[serde(default)]
    pub b: f32,
    #[serde(default)]
    pub c: f32,
}

impl Curve {
    pub fn at(&self, level: f32) -> f32 {
        self.a + self.b * level + self.c * level * level
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RankDef {
    pub hp: f32,
    pub damage: f32,
    /// Crowd control this rank ignores.
    #[serde(default)]
    pub immune: Vec<Cc>,
    pub xp: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MobCurves {
    /// Standard-rank health at level L.
    pub hp: Curve,
    /// Standard-rank melee damage per second at level L (before mitigation).
    pub dps: Curve,
    /// Melee damage per second of a pet of power 1.0 for an owner of level L.
    /// Pets follow player damage, not mob damage (mob damage is tuned against player health).
    pub pet_dps: Curve,
    /// Physical mitigation the mob's armour gives against an attacker of its level.
    pub mitigation: f32,
    /// Resist rating per channel at level L.
    pub resist: Curve,
    pub delay: f32,
    pub move_speed: f32,
    pub reach: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FamilyDef {
    pub id: String,
    pub name: String,
    /// Innate tags conditions can test (`undead`, `beast`, `construct`...).
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "one")]
    pub hp: f32,
    #[serde(default = "one")]
    pub damage: f32,
    pub damage_type: DamageType,
    #[serde(default)]
    pub immune: Vec<Cc>,
    /// Extra resist rating per channel (negative = weakness).
    #[serde(default)]
    pub resist: BTreeMap<ResistChannel, f32>,
    /// Damage taken multiplier per damage type (1.2 = +20%).
    #[serde(default)]
    pub weakness: BTreeMap<DamageType, f32>,
    /// Only magic weapons, spells and pets hurt it (spectral undead).
    #[serde(default)]
    pub needs_magic: bool,
    #[serde(default)]
    pub abilities: Vec<Ability>,
    #[serde(default)]
    pub rotation: Vec<RotationStep>,
    #[serde(default)]
    pub behaviour: Option<Behaviour>,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PetDef {
    pub id: String,
    pub name: String,
    /// Fraction of a Standard mob of the owner's level (health and damage).
    pub power: f32,
    #[serde(default = "one")]
    pub hp: f32,
    #[serde(default = "one")]
    pub damage: f32,
    pub damage_type: DamageType,
    #[serde(default)]
    pub tags: Vec<String>,
    /// The pet taunts: it starts with this much threat per second it fights.
    #[serde(default)]
    pub threat_mult: f32,
    #[serde(default)]
    pub abilities: Vec<Ability>,
    #[serde(default)]
    pub rotation: Vec<RotationStep>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MobsFile {
    pub curves: MobCurves,
    pub ranks: BTreeMap<Rank, RankDef>,
    pub families: Vec<FamilyDef>,
    pub pets: Vec<PetDef>,
}

// ---------------------------------------------------------------------------
// combat.json: the formulas' constants
// ---------------------------------------------------------------------------

/// One row of the level-delta table. `delta` = defender level − attacker level.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DeltaRow {
    pub delta: i32,
    pub con: String,
    /// Chance an attack from the lower side lands before avoidance.
    pub hit: f32,
    /// Damage multiplier for a player hitting a mob at this delta.
    pub player_damage: f32,
    /// Damage multiplier for a mob hitting a player at −delta.
    pub mob_damage: f32,
    /// XP for killing a mob at this delta (fraction of the level's base).
    pub xp: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AttrEffects {
    /// Attribute value with no bonus.
    pub baseline: f32,
    /// Max HP per STA point above baseline: `a + b·L`.
    pub hp_per_sta: Curve,
    /// Max mana per INT/WIS point above baseline: `a + b·L`.
    pub mana_per_point: Curve,
    pub ap_per_str: f32,
    pub ap_per_agi: f32,
    pub sp_per_point: f32,
    pub dodge_per_agi: f32,
    pub parry_per_agi: f32,
    pub crit_per_agi: f32,
    pub spell_crit_per_int: f32,
    pub regen_per_wil: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Combat {
    pub tick: f32,
    pub gcd: f32,
    pub gcd_min: f32,
    pub melee_reach: f32,
    pub run_speed: f32,
    pub haste_cap: f32,
    pub slow_cap: f32,
    pub crit_base: f32,
    pub crit_mult: f32,
    pub heal_crit_mult: f32,
    /// Attack power per one point of weapon DPS.
    pub ap_per_dps: f32,
    /// Spell damage of a coefficient-1.0 ability at level L.
    pub spell_reference: Curve,
    /// How much spell power adds to the reference (per point).
    pub sp_scale: f32,
    pub heal_reference: Curve,
    pub hp_scale: f32,
    /// Mana costs in the data are the cost at the ability's unlock level; at
    /// level L they are `cost · mana_cost(L) / mana_cost(unlock level)`, so an
    /// ability stays affordable as pools grow (rank scaling, 06 Part II).
    pub mana_cost: Curve,
    /// Armour value per point of slot share: `k·(armor_c + armor_l·attacker_level)`.
    pub armor_c: f32,
    pub armor_l: f32,
    pub armor_cap: f32,
    pub resist_c: f32,
    pub resist_l: f32,
    pub resist_cap: f32,
    /// Spell land chance: clamp(base + per_level·A − R/(R + c + l·L), min, max).
    pub land_base: f32,
    pub land_per_level: f32,
    pub land_c: f32,
    pub land_l: f32,
    pub land_min: f32,
    pub land_max: f32,
    /// Mitigation each armour weight gives against an attacker of the wearer's level.
    pub armor_weights: BTreeMap<String, f32>,
    pub damage_types: BTreeMap<DamageType, Defence>,
    pub level_delta: Vec<DeltaRow>,
    pub attributes: AttrEffects,
    /// Threat per point of damage, and per point of effective healing.
    pub threat_damage: f32,
    pub threat_heal: f32,
    /// Aggro moves when another unit's threat exceeds the holder's by this factor.
    pub threat_flip_melee: f32,
    pub threat_flip_ranged: f32,
    /// Shield/parry/block: physical damage a block removes, as a fraction.
    pub block_amount: f32,
    /// Health regained per second out of combat, as a fraction of maximum.
    pub hp_regen_rest_pct: f32,
    /// Campfire multiplier on resting regeneration (04 §4.7: 4×).
    pub campfire_mult: f32,
    /// Seconds a mob that lost every target waits before it notices the player again.
    pub reacquire: f32,
    /// Longest fight the simulator runs before calling it a stalemate.
    pub max_fight: f32,
    pub difficulty: BTreeMap<String, Difficulty>,
    pub gear: GearRules,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Difficulty {
    pub mob_hp: f32,
    pub mob_damage: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GearRules {
    /// ItemPowerBudget = (a + b·iLvl + c·iLvl²) · rarity · slot weight.
    pub budget: Curve,
    pub rarity: BTreeMap<String, f32>,
    /// Weapon DPS at iLvl = (a + b·iLvl) · weapon rarity · hand factor.
    pub weapon_dps: Curve,
    pub weapon_rarity: BTreeMap<String, f32>,
    pub hand: BTreeMap<String, f32>,
    /// Slot weights (share of an item's budget); armour slots also share armour.
    pub slots: BTreeMap<String, f32>,
    /// Budget points one point of a stat costs.
    pub cost: BTreeMap<String, f32>,
    /// Fraction of all gear budget spent on primary attributes in the simulator's gear model.
    pub attribute_share: f32,
}

// ---------------------------------------------------------------------------
// progression.json: experience
// ---------------------------------------------------------------------------

/// XP rules (GAPS PRG-01, PRG-02). A kill is worth
/// `kill_xp(mob level) × rank xp × level_delta xp`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Progression {
    pub level_cap: u32,
    /// XP for killing a Standard mob of level L, before the con bonus (`level_delta.xp`).
    pub kill_xp: Curve,
    /// XP needed to go from level L to L+1, measured in even-con Standard kills.
    pub kills_per_level: Curve,
    /// Share of all XP the design expects from quests and exploration (the rest from kills).
    pub quest_share: f32,
    /// Seconds between fights for finding and pulling the next mob.
    pub pull_seconds: f32,
    /// Hours of play the curve is built for, from Lv 1 to the cap.
    pub target_hours: f32,
    pub note: String,
}

impl Progression {
    /// XP needed to go from `level` to `level + 1`.
    pub fn xp_to_next(&self, level: u32, white_xp: f32) -> f32 {
        let l = level as f32;
        self.kill_xp.at(l) * white_xp * self.kills_per_level.at(l)
    }
}
