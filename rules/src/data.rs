//! The game's rules as data: every type here is read from `data/*.json`.
//!
//! These are plain data records (DTOs). Nothing in the game mutates them after
//! loading; the combat state lives in `fight.rs` and only reads them.
//! Parsing is strict (`deny_unknown_fields`): a typo in a data file is a load
//! error, never a silently ignored field.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// Small shared enums
// ---------------------------------------------------------------------------

/// The three primary attributes (Chapter 06 §1.3): Strength, Dexterity, Resonance.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Attr {
    Str,
    Dex,
    Res,
}

pub const ATTRS: [Attr; 3] = [Attr::Str, Attr::Dex, Attr::Res];

/// What attribute points turn into (`combat.json` → `attributes.effects`).
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Derived {
    MaxHp,
    /// Attack power with any weapon.
    AttackPower,
    /// Attack power with a bow, two weapons or bare fists only.
    FinesseAttackPower,
    /// Weapon and spell crit chance.
    Crit,
    Dodge,
    Parry,
    /// Attack and cast speed.
    Haste,
    /// Longer Mez and fewer early Charm breaks, as a fraction.
    CcDuration,
    MaxMana,
    /// Spell damage and healing power.
    SpellPower,
    /// Resist rating on all six channels.
    ResistAll,
    /// Lower chance that hostile `cc.resisted` kinds land, as a fraction.
    CcResist,
}

/// The six resist channels (Chapter 06 §1.3).
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, engine_shelf::Keep)]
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
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
    /// The class's main pool (its first), whatever it is called. Only in
    /// `augments.json`; applying an augment names the real pool.
    Power,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum ArmorWeight {
    Cloth,
    Leather,
    Chain,
    Plate,
}

impl ArmorWeight {
    /// Its key in the data files, a word a player may read too.
    pub fn key(self) -> &'static str {
        match self {
            Self::Cloth => "cloth",
            Self::Leather => "leather",
            Self::Chain => "chain",
            Self::Plate => "plate",
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    /// Rusty, notched, cracked: what a mob carries for want of better
    /// ([`crate::loot::LootSource::Carried`]). Nothing else drops it.
    Worn,
    Common,
    Uncommon,
    Rare,
    Exquisite,
    Mythic,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
    /// The user and every living ally within `combat.json` `songs.range` (songs, auras).
    Party,
    /// Every living ally within `songs.range`, not the user (a song's mods on the
    /// bard's own toggle, the same mods passed on to the party).
    Allies,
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
    /// Goes for the nearest of its own friends in the fight, who fights back
    /// (`fight/quarry.rs`). Whoever no charm can hold (a rank's immunity) is safe from it.
    Turn,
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
    /// Adds to RegenPct for the primary mana, endurance or Ki pool only.
    PrimaryRegenPct,
    /// A share of the primary pool's full natural recovery on top, the same at
    /// every fill level. Other bonuses neither raise it nor are raised by it.
    PrimaryRegenFull,
    /// Added to the out-of-combat health recovery rate (1.0 doubles it).
    HpRegenPct,
    /// Added to the health recovery rate while sitting (Zen Meditation).
    SitHpPct,
    /// Share of maximum health recovered per second in combat (Iron Constitution).
    HpRegenCombat,
    Dodge,
    Parry,
    Block,
    ThreatPct,
    /// Fraction of armour ignored by this unit's attacks.
    ArmorPierce,
    /// Upkeep of this unit's songs (negative = cheaper).
    SongUpkeepPct,
    /// Flat points of a pool (health included) recovered every second, in a
    /// fight and out of it (gear's "per 5 s" lines, divided by 5).
    Regen(Resource),
    /// Share of the damage of this unit's weapon blows returned to it as health.
    Lifesteal,
    /// Damage over time this unit deals (DoT ticks).
    PeriodicDamagePct,
    /// Damage this unit deals to the undead and the Blighted (tags `undead`, `blighted`).
    BaneDamagePct,
    /// Damage and health of this unit's pet.
    PetPowerPct,
    /// Flat damage a blocked blow loses on top of the block's share.
    BlockValue,
    /// Chance to shrug off a stun and to stand firm against a knockback.
    Poise,
    /// Stealth rating: mobs notice the unit nearer (`ai.json` `stealth`).
    Stealth,
    /// Detection rating: metres added to how far round the unit the land is charted.
    Detection,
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
    /// Somebody of this unit's side died near it.
    FriendDied,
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
    /// The target lacks the tag, or every status that gives it ends within
    /// `s` seconds: renew a snare or a curse before it drops.
    TargetLacksSoon {
        tag: String,
        s: f32,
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
    /// The target's cast bar ends within `s` seconds: a well-timed interrupt
    /// costs a caster the whole cast, one at the start only a moment.
    TargetCastEndsWithin {
        s: f32,
    },
    /// The target is attacking someone else (a pet), so this unit is "behind".
    TargetLooksAway,
    /// This unit's own target is attacking it.
    HasAggro,
    InCombat,
    OutOfCombat,
    /// A mob that fights for the player who charmed it.
    Charmed,
    /// Nobody holds this mob charmed: it fights for its own side.
    Uncharmed,
    /// A living friend within `songs.range` (never the user, no pets) has less
    /// than this share of their health.
    FriendHurt {
        pct: f32,
    },
    /// No living friend is within `songs.range`; a pet is no company.
    Alone,
    /// At least one is.
    NotAlone,
    /// The alarm of this unit's den is up (`Fight::set_alarmed`), or not.
    AlarmUp,
    AlarmDown,
    /// A friend lies within `m` metres who could get up again (`raise_fallen`).
    FriendFallen {
        m: f32,
    },
    /// The target looks toward the user, or has its back to them. A
    /// `dodgeable` cast asks once more as it lands, so turning round in time
    /// spoils it.
    TargetFaces,
    TargetTurnsBack,
    /// A living friend of the target fights within `m` metres of it.
    TargetHasFriend {
        m: f32,
    },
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
    /// Use the living summon's attack type, falling back to `dtype`.
    #[serde(default)]
    pub use_pet_damage_type: bool,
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
    #[serde(default)]
    pub no_threat: bool,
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
    /// The holder finishes casting a spell.
    OnCast,
    /// The holder interrupts its target's cast.
    OnInterrupt,
    /// A foe falls to the holder or to its pet. The event's other unit is the fallen one:
    /// what would land on it lands on nobody, unless the proc reaches `around`.
    OnKill,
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
    /// Fires only while this holds (holder = user, the event's other unit = target).
    #[serde(default)]
    pub when: Option<Condition>,
    /// Only a hit of this kind of damage fires it (`on_hit` and `on_crit`).
    #[serde(default)]
    pub school: Option<DamageType>,
    /// Above 0: what lands on a foe also lands on every other foe already in the fight
    /// within this many metres of the event's other unit.
    #[serde(default)]
    pub around: f32,
    /// Applied by the holder; `target` is whoever the event involved.
    #[serde(deserialize_with = "effect_sequence")]
    pub effects: Vec<Effects>,
}

/// A single existing record and a list share the same in-memory representation.
/// Each trigger pays for one roll and cooldown, even for repeated effect kinds.
fn effect_sequence<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Effects>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Records {
        Many(Vec<Effects>),
        One(Box<Effects>),
    }
    match Records::deserialize(d)? {
        Records::One(record) => Ok(vec![*record]),
        Records::Many(records) if !records.is_empty() => Ok(records),
        Records::Many(_) => Err(serde::de::Error::custom("proc needs at least one effect")),
    }
}

/// A train summons mortal defenders. Orbits and costumes are illusions.
/// Scale affects only appearance. Combat numbers live in PetRules: what a whole
/// train has there is shared out among its members, times `strength`; its
/// health once more times `health`, its threat times `threat`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Pastime {
    Costume { scale: f32 },
    Train {
        creature: String,
        scale: f32,
        count: u8,
        #[serde(default = "one")]
        strength: f32,
        #[serde(default = "one")]
        health: f32,
        #[serde(default = "one")]
        threat: f32,
    },
    Orbit { creature: String, scale: f32, count: u8 },
}

impl Pastime {
    pub fn valid(&self) -> bool {
        let scale = match self {
            Self::Costume { scale } => scale,
            Self::Train { strength, health, threat, .. }
                if [strength, health, threat].iter().any(|v| **v <= 0. || !v.is_finite()) => return false,
            Self::Train { creature, scale, count, .. } => {
                if creature.is_empty() || !(1..=12).contains(count) {
                    return false;
                }
                scale
            }
            Self::Orbit { creature, scale, count } => {
                if creature.is_empty() || !(1..=4).contains(count) {
                    return false;
                }
                scale
            }
        };
        (0.03..=2.0).contains(scale)
    }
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
    /// Seconds. Omit for toggles and level-based charms.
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
    /// Paid every second from the holder's pool while the status is up (songs).
    /// When the pool cannot pay, the newest status with an upkeep ends.
    #[serde(default)]
    pub upkeep: Option<Cost>,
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
    /// Mastery multiplier for each early break roll, applied by Augment::scale_ability.
    #[serde(skip, default = "one")]
    pub charm_break_mult: f32,
    /// Enemy statuses are resisted with this channel (CC, debuffs). None = never resisted.
    #[serde(default)]
    pub resist: Option<ResistChannel>,
    /// Makes the land chance ignore the target's resist (still rolls level).
    #[serde(default)]
    pub unresistable: bool,
    /// The holder takes on the body of this creature (`looks/creatures.json`)
    /// while the status lasts: a druid's bear form. Only the drawn body
    /// changes; what the form does is in the status's other parts.
    #[serde(default)]
    pub form: Option<String>,
    #[serde(default)]
    pub pastime: Option<Box<Pastime>>,
}

impl StatusDef {
    /// Takes hold of every foe who is not immune to it, whatever its level and
    /// resistances (the tag `certain`): for powers with a long rest, which must not come to nothing.
    pub fn certain(&self) -> bool {
        self.tags.iter().any(|t| t == "certain")
    }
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
    /// Remove at most this many matching statuses, or all if omitted.
    #[serde(default)]
    pub limit: Option<usize>,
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
    /// A cooldown that survives death and time away from the character.
    pub persistent_cooldown: bool,
    /// Using this power does not reveal the caster.
    pub preserve_stealth: bool,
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
    /// Opens a see-through doorway to a travel node (the world carries it out).
    pub portal: Option<PortalFx>,
    /// An on/off power: used while the user holds every toggle status it puts
    /// on the user, it takes them off instead of putting them on again.
    pub switch: bool,
    /// Raises a fallen player (the world carries it out: the fight only
    /// casts it).
    pub resurrect: Option<ResurrectFx>,
    /// A calming spell (Pacify, Harmony): it lands on a foe without
    /// starting a fight with it.
    pub quiet: bool,
    /// The kind of magic an ability is when it deals no damage to name it
    /// (a stun of light, a root of ice): how it looks, sounds and which
    /// plane it opens. Damage names its own kind; this does not change any
    /// number.
    pub school: Option<DamageType>,
    /// Calls the user's chosen party member, wherever they are in this
    /// world, to the user's side (Call of the Hero; the world carries it out).
    pub call_ally: bool,
    /// Brings a gravestone within this many metres to the user's feet: the
    /// chosen party member's, else the user's own, else the nearest
    /// (Summon Remains; the world carries it out).
    pub summon_remains: Option<f32>,
    /// Opens a keyed lock within reach without its key (Pick Locks; the
    /// world carries it out).
    pub pick_lock: bool,
    /// The world sends the ability's target (the caster, or a party member)
    /// to their own bind point (Gate, Translocate).
    pub bind_travel: bool,
    /// The caster takes on the look of a people they choose, and that
    /// people's place in every faction's eyes (`factions.json` illusion and
    /// diplomacy) while a status tagged `illusion` lasts (Racial Illusion).
    pub illusion: bool,
    /// Conjures a weapon of the target's own fighting style, Magic/Silver,
    /// at the caster's level and this rarity, into the target's bags; it is
    /// never sold, banked or traded and fades when they leave the world
    /// (Conjure Armaments; the world carries it out).
    pub conjure_weapon: Option<crate::data::Rarity>,
    /// Plants a thing where the ability is used, for a while: a war banner,
    /// a totem (`looks/objects.json` names its model). It is a sight only;
    /// what it does is in the ability's other effects.
    pub object: Option<ObjectFx>,
    /// Leaves something on the ground that goes on working on whoever stands
    /// in it: spilt oil, a fire, hands out of the earth.
    pub ground: Option<Box<GroundFx>>,
    /// The nearest of the user's fallen friends gets up again and fights on.
    pub raise_fallen: Option<RaiseFallenFx>,
    /// Raises the alarm: the den of whoever uses it comes for its target
    /// (a lookout's whistle; the world carries it out, `Host::raise_alarm`).
    pub alarm: bool,
}

/// A patch of ground that works on the user's foes who stand in it, once a
/// second (`fight/ground.rs`). It ends with whoever laid it.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GroundFx {
    /// How it looks (`fx.json` `ground`).
    pub kind: String,
    /// Where it lies: at the target's feet unless it says `user`.
    #[serde(default = "at_target")]
    pub at: ObjectAt,
    /// Metres.
    pub radius: f32,
    /// Seconds one sees it before it does anything: the time to step out.
    #[serde(default)]
    pub delay: f32,
    /// Seconds it works after that.
    pub duration: f32,
    /// What it does each second to a foe inside.
    #[serde(default)]
    pub inside: Effects,
    /// It works once, at once, on the first foe who steps in, and is gone (a trap).
    #[serde(default)]
    pub springs: bool,
    /// An ability of this kind of damage that lands on somebody inside, or
    /// ground that does this kind of damage beside it, turns it into `lit`.
    /// It then works for whoever lit it, so the players can do it too.
    #[serde(default)]
    pub lit_by: Option<DamageType>,
    #[serde(default)]
    pub lit: Option<Box<GroundFx>>,
}

fn at_target() -> ObjectAt {
    ObjectAt::Target
}

/// A fallen friend within `range` metres (one that fell in this fight, no
/// boss, and only once) gets up where it lies.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RaiseFallenFx {
    pub range: f32,
    /// Share of its health it gets up with.
    pub health: f32,
}

/// A thing an ability plants in the world for a while.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ObjectFx {
    /// What it is (`looks/objects.json`).
    pub kind: String,
    /// Seconds it stands.
    pub duration: f32,
    /// Where it stands: at the user's feet, or at the feet of the unit the
    /// ability is aimed at.
    #[serde(default)]
    pub at: ObjectAt,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ObjectAt {
    #[default]
    User,
    Target,
}

/// A resurrection: a fallen player within `range` metres who has not yet
/// released gets up where they lie, their gravestone recovered; the spell
/// takes `debt_back` of their Ashen XP Debt away (`death.json` recovery).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ResurrectFx {
    pub range: f32,
    pub debt_back: f32,
    /// Share of health they get up with.
    pub health: f32,
}

/// Which travel network a node belongs to (`world.json` `travel`).
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum TravelNetwork {
    WaySpires,
    StarCircles,
    /// The GM gate's list of places ready to test
    /// (`data/world/<continent>/destinations.json`): open to game masters
    /// only, nothing to attune, no monument.
    Destinations,
}

impl TravelNetwork {
    /// The map place kind of its nodes (`map.json` places); the GM gate's
    /// destinations are not places of one kind.
    pub fn place_kind(self) -> Option<&'static str> {
        match self {
            TravelNetwork::WaySpires => Some("way_spire"),
            TravelNetwork::StarCircles => Some("star_circle"),
            TravelNetwork::Destinations => None,
        }
    }
}

/// A portal to a node of a travel network the user has attuned: a real
/// doorway opens in front of the user when the cast ends, showing the node,
/// and stays open `open_s` seconds; whoever walks through comes out there.
/// The fight only casts it; the host opens and closes the doorway.
/// The GM gate (`gm.json`) is the same effect on the `destinations` network.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PortalFx {
    pub network: TravelNetwork,
    /// Seconds the doorway stays open.
    pub open_s: f32,
}

// ---------------------------------------------------------------------------
// Abilities
// ---------------------------------------------------------------------------

/// `gm.json`: the game master's power pool, for testing. A player with the
/// GM switch on has these on top of their class's abilities, at any level.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GmFile {
    pub note: String,
    pub abilities: Vec<Ability>,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    #[default]
    Enemy,
    /// A chosen living friend, or the caster while targeting a foe or nobody.
    Ally,
    #[serde(rename = "self")]
    Caster,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cost {
    // Mutate only via Cost::scale_by. Resolve level scaling through Combat::cost_at.
    /// Level-one base before normal mana scaling, in the same units as amount.
    #[serde(default)]
    pub(crate) starter_amount: Option<f32>,
    pub resource: Resource,
    #[serde(default)]
    pub amount: f32,
    /// As a fraction of the pool's maximum.
    #[serde(default)]
    pub pct_of_max: f32,
    /// As a fraction of the class's reference pool at the user's level: what
    /// a player of the class has in the usual gear for its level, before its
    /// people's points (`Rules::reference_pool`; the Bard's songs). It grows
    /// with level but not with the mana a player adds, so more mana buys
    /// more (Arnd, 2026-12-20). Class abilities only; resolved through
    /// `Combat::cost_at` and the upkeep of a status.
    #[serde(default)]
    pub pct_of_base: f32,
    /// The reference pool by level `pct_of_base` is measured against, bound
    /// when the rules load.
    #[serde(skip)]
    pub(crate) base_pool: Option<BasePool>,
}

/// A class's reference pool by level (index 0 is level 1).
#[derive(Clone, Debug, PartialEq)]
pub struct BasePool(pub std::sync::Arc<[f32]>);

impl BasePool {
    /// At `level`, held at the last level past the cap.
    pub fn at(&self, level: u32) -> f32 {
        let i = (level.max(1) as usize - 1).min(self.0.len() - 1);
        self.0[i]
    }
}

impl Combat {
    pub(crate) fn mana_scale(&self, level: u32, reference: u32) -> f32 {
        self.mana_cost.at(level as f32) / self.mana_cost.at(reference as f32)
    }

    /// Level-adjusted flat cost for both the cast and its preview. Percentage
    /// costs still use the live maximum of the relevant pool at cast time.
    pub fn cost_at(&self, ab: &Ability, cost: &Cost, level: u32) -> Cost {
        let mut scaled = cost.clone();
        if cost.resource == Resource::Mana {
            if let Some(first) = scaled.starter_amount.take() {
                let end = self.starter_mana_end;
                if level < end {
                    let t = level.saturating_sub(1) as f32 / (end - 1) as f32;
                    scaled.amount = first + t * (cost.amount - first);
                }
            }
            let reference = ab.mana_cost_level.unwrap_or(ab.level).max(1);
            scaled.amount *= self.mana_scale(level, reference);
        }
        scaled.amount += scaled.base_amount(level);
        scaled.pct_of_base = 0.0;
        scaled
    }
}

impl Cost {
    /// Resolve a level-adjusted cost against its actual pool.
    pub fn from_pool(&self, max: f32) -> f32 {
        self.amount + self.pct_of_max * max
    }

    /// The `pct_of_base` share as a flat amount at `level`. The loader binds
    /// every class pool such a cost is measured against.
    pub fn base_amount(&self, level: u32) -> f32 {
        if self.pct_of_base == 0.0 {
            return 0.0;
        }
        let pool = (self.base_pool.as_ref())
            .expect("a pct_of_base cost is bound to its class pool when the rules load");
        self.pct_of_base * pool.at(level)
    }

    pub(crate) fn scale_by(&mut self, factor: f32) {
        self.amount *= factor;
        if let Some(first) = &mut self.starter_amount {
            *first *= factor;
        }
        self.pct_of_max *= factor;
        self.pct_of_base *= factor;
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ability {
    pub id: String,
    pub name: String,
    /// Level the ability unlocks at.
    pub level: u32,
    /// An extra lesson leaves the existing point schedule intact. Count
    /// points only through `Rules::augment_levels`, even when lessons coincide.
    #[serde(default)]
    pub(crate) keeps_augment_point: bool,
    /// Reference level of the listed mana cost when taught earlier than before.
    #[serde(default)]
    pub mana_cost_level: Option<u32>,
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
    /// Metres: the target must be at least this far (a bow cannot be drawn
    /// on a foe at arm's length). 0 for none. Weapon damage of such an
    /// ability always comes from the class weapon, never its close arms.
    #[serde(default)]
    pub min_range: f32,
    #[serde(default)]
    pub target: TargetKind,
    /// A spell on a friend that goes to the user's own pet while no friend
    /// is selected (Alacrity). Without a pet it goes to the user, as any does.
    #[serde(default)]
    pub pet_first: bool,
    #[serde(default)]
    pub cast_while_moving: bool,
    /// A telegraphed attack can be dodged behind cover or out of range.
    /// Once the wind-up completes even a missed release starts its cooldown.
    #[serde(default)]
    pub dodgeable: bool,
    /// Spells can be silenced and resisted; martial abilities cannot be silenced.
    #[serde(default)]
    pub spell: bool,
    /// Performed as music (a bard's songs, chords and lullabies): it plays
    /// as a song. It changes no number.
    #[serde(default)]
    pub sung: bool,
    #[serde(default)]
    pub requires: Vec<Condition>,
    pub effects: Effects,
    /// Only explicit caster pulses fan out at release. Other area spells
    /// retain their single-target and mezzed-target rules (GAPS CMB-16).
    #[serde(default)]
    pub aoe: Option<Aoe>,
    /// When set, the 1v1 simulator refuses to use the ability and says why.
    #[serde(default)]
    pub sim_unsupported: Option<String>,
    /// Free text: what the bible says, design notes.
    #[serde(default, rename = "note")]
    pub(crate) _design_note: String,
    /// Optional player-facing advice. Never fall back to internal design notes.
    #[serde(default)]
    pub description: String,
}

/// An area ability (GAPS CMB-16).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Aoe {
    /// Mutate only via ability data. Read through Ability::caster_pulse.
    #[serde(default)]
    caster_pulse: bool,
    /// Metres around the target (or the user, for self-centred abilities).
    pub radius: f32,
    /// Most foes hit; 0 = `combat.aoe.target_cap`.
    #[serde(default)]
    pub targets: u32,
    /// Also hits (and so wakes) mezzed foes. Off by default, so an area
    /// spell never breaks an Enchanter's Mez by accident.
    #[serde(default)]
    pub hits_mezzed: bool,
    /// Also reaches foes not yet in a fight (a calming spell). Off by
    /// default, so a blast never pulls a camp nobody meant to fight.
    #[serde(default)]
    pub unengaged: bool,
}

impl Ability {
    /// A hostile pulse hits exposed players around its caster at release.
    /// Its self statuses apply once after the wave if anyone was exposed.
    pub fn caster_pulse(&self) -> Option<&Aoe> {
        self.aoe.as_ref().filter(|a| a.caster_pulse)
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RotationStep {
    pub ability: String,
    #[serde(default)]
    pub when: Vec<Condition>,
    /// Whom it is aimed at. The conditions still speak of the foe.
    #[serde(default)]
    pub aim: Aim,
}

/// Whom a mob aims a step of its rotation at. A class's rotation always aims
/// at the foe: whom a player's spell goes to is the player's selection, and a
/// companion's care for its friends is the game's (`coop_tactics`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Aim {
    #[default]
    Foe,
    /// The friend near who has lost the largest share of their health.
    HurtFriend,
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

impl WeaponStyle {
    /// Its key in the data files.
    pub fn key(self) -> &'static str {
        match self {
            Self::OneHand => "one_hand",
            Self::OneHandShield => "one_hand_shield",
            Self::TwoHand => "two_hand",
            Self::DualWield => "dual_wield",
            Self::Ranged => "ranged",
            Self::Staff => "staff",
            Self::Unarmed => "unarmed",
        }
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WeaponDef {
    pub style: WeaponStyle,
    pub delay: f32,
    pub damage_type: DamageType,
    /// The weapon skill of the class weapon (`progression.json` skills).
    pub skill: String,
    /// A bow class's weapons for a foe at close quarters (the Ranger's
    /// twin blades, Arnd 2026-12-19): within `within` metres it fights with
    /// them instead of its bow.
    #[serde(default)]
    pub close: Option<CloseArmsDef>,
}

/// What a bow class fights with up close ([`WeaponDef::close`]).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CloseArmsDef {
    /// How it holds them (`dual_wield` for the Ranger).
    pub style: WeaponStyle,
    pub delay: f32,
    pub damage_type: DamageType,
    /// The weapon skill they count under (`progression.json` skills).
    pub skill: String,
    /// Metres: a foe this near is fought with these arms.
    pub within: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PoolDef {
    /// Mutate only via Rules::bind_base_pools. Independent of worn gear.
    #[serde(skip)]
    pub(crate) upkeep: Option<(BasePool, f32)>,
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
    /// Lost per second out of combat, only for a pool that also refills by
    /// itself in a fight (Focus). Counted charges (Ley Charge, Zeal, Edge,
    /// Dread, Momentum) never fade: a player keeps them until spent, so they
    /// are saved for the next pull (Arnd, 2026-12-16). Checked at load.
    #[serde(default)]
    pub decay_rest: f32,
}

/// Fractions of full, unboosted recovery. Mutate only via rules loading.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct PetUpkeep {
    pub first: BTreeMap<String, f32>,
    pub default_first: f32,
    pub additional: f32,
    pub minor: f32,
    pub geared_level: u32,
}

/// Full reserves regenerate at the pool rate. Empty reserves retain a
/// fraction of it. Mutate only via loading and Rules validation.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ResourceFlow {
    pub(crate) floor: f32,
    pub(crate) instant_s: f32,
    /// Maximum unbuffed mana per second in level-one units.
    pub(crate) combat_cap: f32,
    /// Sitting (meditation) multiplies out-of-combat recovery of health
    /// and reserves (Arnd 2026-12-14: 50% faster, 1.5).
    pub(crate) meditation_mult: f32,
    pub(crate) dr_kinds: Vec<Cc>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Behaviour {
    /// Distance the unit tries to fight from.
    pub preferred_range: f32,
    /// Steps back out of melee when the target cannot follow (rooted, snared, feared).
    #[serde(default)]
    pub kite: bool,
    /// Kites only foes at least this many levels above it, or of a rank
    /// above Standard: easy mobs it stands and fights, as a player would.
    /// Absent: kites everything it can.
    #[serde(default)]
    pub kite_from_delta: Option<i32>,
}

/// A short, repeatable exercise on an isolated copy. The ordered actions
/// use the same outcomes as opening lessons, or a direct hit for a follow-up.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OpeningTrial {
    pub description: String,
    pub gap_m: f32,
    pub actions: Vec<String>,
    #[serde(default)]
    pub wounded: bool,
    #[serde(default)]
    pub calm: bool,
    #[serde(default)]
    pub step: bool,
    /// The follow-up must land before this effect expires on the foe.
    pub hold: Option<String>,
    #[serde(default)]
    pub finish: TrialFinish,
}

#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrialFinish {
    #[default]
    Sequence,
    Withdraw,
    PetLead,
    Separate,
    Absorb,
    Song,
    Drain,
}

/// Ordered, optional opportunities on the visible action bar. Conditions use
/// the same resolved recipient as the ability, including an ally spell on self.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OpeningLesson {
    pub ability: String,
    pub description: String,
    pub outcome: LessonOutcome,
    #[serde(default)]
    pub when: Vec<Condition>,
    #[serde(default)]
    pub pressure: Pressure,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum LessonOutcome {
    Hit,
    Heal,
    Status(String),
    Summon,
}

#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Pressure {
    #[default]
    Any,
    Single,
    Pair,
    Pet,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClassDef {
    pub id: String,
    pub name: String,
    pub armor: ArmorWeight,
    pub weapon: WeaponDef,
    pub pools: Vec<PoolDef>,
    /// Which `combat.json` attribute profile turns its attributes into stats
    /// (`melee`, `hybrid` or `caster`).
    pub attribute_profile: String,
    /// Attribute values at level 1, before race.
    pub attributes: BTreeMap<Attr, f32>,
    /// Attribute gain per level.
    pub attribute_growth: BTreeMap<Attr, f32>,
    pub hp_base: f32,
    pub hp_per_level: f32,
    pub dodge: f32,
    #[serde(default)]
    pub parry: f32,
    #[serde(default)]
    pub block: f32,
    /// How gear attribute points split across attributes (sums to 1).
    pub gear_weights: BTreeMap<Attr, f32>,
    /// Fixed skills, 0 to 1: multipliers on what each covers (`progression.json`).
    pub skills: BTreeMap<String, f32>,
    pub behaviour: Behaviour,
    pub abilities: Vec<Ability>,
    #[serde(default)]
    pub first_lessons: Vec<OpeningLesson>,
    pub opening_trial: Option<OpeningTrial>,
    /// Priority list: the first usable entry is used.
    pub rotation: Vec<RotationStep>,
    /// The three Specialization / Mastery Paths (06 Part II, GAPS PRG-07).
    pub masteries: Vec<MasteryDef>,
    #[serde(default)]
    pub utilities: Vec<UtilityDef>,
    /// Always-on class traits from a level (Iron Constitution, Zen Meditation).
    #[serde(default)]
    pub passives: Vec<ClassPassive>,
    #[serde(default, rename = "note")]
    pub(crate) _design_note: String,
    /// Optional player-facing advice. Never fall back to internal design notes.
    #[serde(default)]
    pub description: String,
    /// The utilities a player casts, as abilities (`utility_spells.rs`),
    /// made when the class is loaded. Read them with `Rules::class_spells`.
    #[serde(skip)]
    pub utility_spells: Vec<Ability>,
}

impl ClassDef {
    /// What the calling itself gives of `attr` at `level`: its start and its growth.
    /// (What practice adds to that: [`crate::Rules::own_points`].)
    pub fn gift(&self, attr: Attr, level: u32) -> f32 {
        self.attributes[&attr] + self.attribute_growth[&attr] * (level.max(1) as f32 - 1.0)
    }
}

/// A class trait the player always has from `level`: its status goes on
/// through the one effects seam as a toggle (`Sheet::passives`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClassPassive {
    pub level: u32,
    pub name: String,
    /// What it does, in words (spell book, class overview).
    pub text: String,
    pub status: StatusDef,
}

/// One Mastery Path. Its tiers unlock at `progression.masteries.tier_levels`;
/// the last tier is the capstone.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MasteryDef {
    pub id: String,
    pub name: String,
    /// `solo`, `tank`, `healer`, `damage`, `pet`, `control` or `support`.
    pub role: String,
    pub tiers: Vec<MasteryTier>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MasteryTier {
    pub level: u32,
    /// What the bible promises, in words.
    pub text: String,
    /// Toggles the player always has while the mastery is active.
    #[serde(default)]
    pub passives: Vec<StatusDef>,
    /// Changes to the class's own abilities.
    #[serde(default)]
    pub augments: Vec<Augment>,
    /// The part of `text` the 1v1 simulator cannot express (groups, AoE,
    /// travel), said out loud. None = the tier is fully modelled.
    #[serde(default)]
    pub unsupported: Option<String>,
}

/// A change to one ability (masteries now, item augments later): numbers
/// scale, and `effects` are applied by the same seam right after the
/// ability's own.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Augment {
    pub ability: String,
    /// Extra reach on a ranged action and the lifespan of its timed statuses.
    #[serde(default)]
    pub range_add_m: f32,
    #[serde(default = "one")]
    pub duration_mult: f32,
    #[serde(default = "one")]
    pub charm_break_mult: f32,
    #[serde(default)]
    pub effects: Option<Effects>,
    #[serde(default = "one")]
    pub cooldown_mult: f32,
    #[serde(default = "one")]
    pub cost_mult: f32,
    #[serde(default = "one")]
    pub cast_mult: f32,
}

/// A racial perk (02 §1, GAPS STA-10). Combat numbers are `mods` (passives)
/// or an `ability` (actives) the simulator can run; numbers outside combat
/// are named in `values` and read by the system that owns them.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PerkDef {
    pub id: String,
    pub name: String,
    pub text: String,
    #[serde(default)]
    pub mods: Vec<StatMod>,
    #[serde(default)]
    pub ability: Option<Ability>,
    /// Named numbers for other systems; every key must be in `PERK_VALUES`.
    #[serde(default)]
    pub values: BTreeMap<String, f32>,
}

/// The perk value keys other systems read, and what each means.
pub const PERK_VALUES: &[(&str, &str)] = &[
    ("skill_bonus", "added to every skill the class has above 0"),
    (
        "vendor_price_pct",
        "vendor buy price change (negative = cheaper)",
    ),
    (
        "faction_bonus",
        "standing added with neutral merchant guilds",
    ),
    (
        "charm_resist_pct",
        "lower chance hostile Charm or Mez lands (fraction)",
    ),
    (
        "rest_mana_pct",
        "faster resting mana regeneration (fraction)",
    ),
    ("fall_damage_pct", "less fall damage (fraction)"),
    ("detect_m", "metres added to stealth detection"),
    ("knockback_pct", "shorter knockbacks taken (fraction)"),
    ("snare_pct", "weaker snares taken (fraction)"),
    (
        "aggro_radius_pct",
        "smaller aggro radius while the perk is up (fraction)",
    ),
    ("stealth_s", "seconds of stealth"),
    ("reach_m", "metres added to melee reach"),
    (
        "rest_hp_pct",
        "faster resting health regeneration (fraction)",
    ),
    ("sprint_cost_pct", "cheaper sprinting (fraction)"),
    ("salvage_pct", "more salvage yield (fraction)"),
    ("craft_speed_pct", "faster crafting (fraction)"),
    ("sell_price_pct", "better sell prices (fraction)"),
    ("swim_speed_pct", "faster swimming (fraction)"),
    (
        "search_m",
        "radius for finding hidden chests, nodes and traps",
    ),
    (
        "front_stun_immune",
        "1 = cannot be stunned from the front while upright",
    ),
    (
        "aura_detect_m",
        "metres to see invisible foes and illusions",
    ),
];

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RaceDef {
    pub id: String,
    pub name: String,
    pub attributes: BTreeMap<Attr, f32>,
    #[serde(default)]
    pub mods: Vec<StatMod>,
    pub perks: Vec<PerkDef>,
    /// `normal`, `low_light`, `infravision` or `ultravision` (`world.json` vision).
    pub vision: String,
    /// Body size class for spaces (`world.json` size, GAPS WLD-11).
    pub size: String,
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
    /// Tags every mob of this rank carries (`unmovable`: poise, no knockback).
    #[serde(default)]
    pub tags: Vec<String>,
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
    /// Health of a pet of power 1.0 for an owner of level L. Mob damage grows far faster than
    /// mob health, and a pet has no gear to keep up with it as players have.
    pub pet_hp: Curve,
    /// Physical mitigation the mob's armour gives against an attacker of its level.
    pub mitigation: f32,
    /// Resist rating per channel at level L.
    pub resist: Curve,
    pub delay: f32,
    pub reach: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FamilyDef {
    pub id: String,
    pub name: String,
    /// How it runs (`paces`).
    pub pace: String,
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
    /// Always-on statuses (toggles): auras, reactive bodies (an ooze's caustic touch).
    #[serde(default)]
    pub passives: Vec<StatusDef>,
    /// Its weapon shoots (bows, crossbows): auto-attacks reach 30 m.
    #[serde(default)]
    pub ranged: bool,
    /// Mechanics of this family that the rules do not model yet, said plainly.
    #[serde(default)]
    pub unsupported: Vec<String>,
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
    /// Threat the pet makes, as a multiple of what its hits and spells make (0 means 1).
    /// Only the Earth Elemental taunts (4); necromancer and enchanter pets hold a
    /// little (1.5); every other pet makes plain threat (1) (Arnd, 2026-12-14).
    #[serde(default)]
    pub threat_mult: f32,
    /// Skeleton look by owner level (`pet_rules.palettes`).
    #[serde(default)]
    pub palettes: Vec<PaletteStep>,
    #[serde(default)]
    pub passives: Vec<StatusDef>,
    #[serde(default)]
    pub abilities: Vec<Ability>,
    #[serde(default)]
    pub rotation: Vec<RotationStep>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MobsFile {
    pub curves: MobCurves,
    pub paces: crate::pace::Paces,
    /// Mobs of the first levels are softer: their players wear plain gear.
    pub fledgling: Fledgling,
    pub ranks: BTreeMap<Rank, RankDef>,
    pub families: Vec<FamilyDef>,
    pub pets: Vec<PetDef>,
    pub pet_rules: PetRules,
    pub training_dummy: TrainingDummyDef,
    pub sources: Sources,
}

/// What enemies come out of and one can destroy: a nest, an egg sac, a heap of
/// bones (`nests` in an encounters file). A thing to hit, not a creature.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    pub note: String,
    pub kinds: BTreeMap<String, SourceDef>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SourceDef {
    pub name: String,
    /// Health as a share of an ordinary enemy's of its level.
    pub hp: f32,
    /// Damage taken multiplier per damage type.
    #[serde(default)]
    pub weakness: BTreeMap<DamageType, f32>,
    /// It stirs so long (s) before anything comes out of it.
    pub warns_s: f32,
    /// What whoever is near reads then, after its name.
    pub stirs: String,
    /// It does not outlast what comes out: there is one brood, and it comes through it.
    #[serde(default)]
    pub breaks: bool,
    /// It fills its place, width, height and depth (m): nobody gets past while it stands.
    #[serde(default)]
    pub blocks: Option<[f32; 3]>,
    /// Somebody sleeps here whom a blow wakes, from however far it came.
    #[serde(default)]
    pub wakes_struck: bool,
    /// Nobody's nearness wakes it. It hears a fight within `wakes_m`, and one at a time comes
    /// out to help whoever fights there, until the last of them has fallen.
    #[serde(default)]
    pub hears: bool,
    /// It is an alarm bell, and this is what one reads when it rings.
    #[serde(default)]
    pub rings: Option<String>,
    /// A visitor who stands beside such a bell keeps it silent.
    #[serde(default)]
    pub held: Option<Held>,
    /// A rite is sung over it, and this is what one reads when that ends and something comes
    /// through (docs/dungeons/rites.md).
    #[serde(default)]
    pub rite: Option<String>,
    /// It burns, and the dead live off its smoke. Nothing has to come out of it.
    #[serde(default)]
    pub smoke: Option<Smoke>,
}

/// A bell that a hand keeps silent, like a great anvil.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Held {
    /// How near the visitor stands (m, from its middle).
    pub within_m: f32,
    /// What whoever is near reads when it was about to ring, after its name.
    pub says: String,
}

/// What a burning censer does (docs/dungeons/censers.md): the dead who stand in its smoke are
/// `stronger`, and whoever of them falls in it gets up once more, until it is knocked over.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Smoke {
    /// How far its smoke lies on the floor (m).
    pub radius_m: f32,
    pub stronger: StatusDef,
    /// What whoever is near reads when it is knocked over, after its name.
    pub falls: String,
    /// The coals that lie there afterwards. They burn for whoever knocked it over.
    pub spills: GroundFx,
}

impl SourceDef {
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if self.hp <= 0.0 {
            return Err("needs hp above 0");
        }
        // Long enough to step back or to strike it, short enough to wait for.
        if !(2.0..=8.0).contains(&self.warns_s) || self.stirs.trim().is_empty() {
            return Err("warns for 2 to 8 seconds, and says how it stirs");
        }
        if self.smoke.as_ref().is_some_and(|s| !(2.0..=12.0).contains(&s.radius_m) || s.stronger.duration < 1.0) {
            return Err("smokes 2 to 12 m far, and makes stronger for a second or more");
        }
        if self.held.as_ref().is_some_and(|h| self.rings.is_none() || !(2.0..=6.0).contains(&h.within_m)) {
            return Err("is `held` from 2 to 6 m, and rings");
        }
        match self.blocks {
            Some(m) if m.iter().any(|m| !(0.2..=8.0).contains(m)) => Err("blocks a place of 0.2 to 8 m"),
            _ => Ok(()),
        }
    }
}

/// The training dummy (`mobs.json` `training_dummy`): a straw target on a
/// post that stands still, never fights back and never heals by itself, to
/// try abilities on (the ability sweep, `game/src/ability_sweep.rs`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TrainingDummyDef {
    pub note: String,
    pub name: String,
    /// Health, whatever its level.
    pub hp: f32,
    /// Share of every blow, of any damage type, its padding takes off.
    pub resist: f32,
    /// A harmless cast it can be told to start, so an interrupt can be tried on it.
    pub chant: Ability,
}

/// The first levels' mobs (Arnd, 2026-12-12: characters start with only a weapon
/// and plain gear has no bonuses). At level 1 a mob's health and damage are
/// `hp` and `damage` of the curves'; the factors rise evenly to 1 at `until`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fledgling {
    pub note: String,
    pub until: u32,
    pub hp: f32,
    pub damage: f32,
}

impl Fledgling {
    /// (health, damage) factors for a mob of `level`.
    pub fn at(&self, level: u32) -> (f32, f32) {
        if level >= self.until || self.until <= 1 {
            return (1.0, 1.0);
        }
        let t = (level.max(1) - 1) as f32 / (self.until - 1) as f32;
        (
            self.hp + (1.0 - self.hp) * t,
            self.damage + (1.0 - self.damage) * t,
        )
    }
}

/// What every pet obeys (CLS-05, CLS-06). Numbers per pet are on `PetDef`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PetRules {
    /// A matching owner can keep one of each different matching summon.
    pub collective_owner_tag: String,
    pub collective_pet_tag: String,
    pub minion_level_pct: u32,
    pub minion: PetDef,
    /// Melee contact distance and stopping distance for a pursuing summon.
    pub melee_reach_m: f32,
    pub power: String,
    pub commands: Vec<String>,
    pub default_stance: String,
    pub persistence: BTreeMap<String, String>,
    pub charmed: CharmedPets,
    /// Skeleton palette ids (04 \u{a7}4.2), in rising order.
    pub palettes: Vec<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CharmedPets {
    pub xp_from_kills: bool,
    pub loot_from_kills: bool,
    pub kill_after_break: String,
    pub counts_toward_party: bool,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PaletteStep {
    /// Owner level from which this palette shows.
    pub level: u32,
    pub palette: String,
}

/// An out-of-combat class power (CLS-04): travel, tracking, conjured food,
/// a summoned mount, diplomacy. Not part of the combat kit.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UtilityDef {
    pub id: String,
    pub name: String,
    pub level: u32,
    /// `travel`, `tracking`, `summon_food`, `mount`, `diplomacy` or `buff`.
    pub kind: String,
    /// What rule it uses: a mount id for `mount`, else a pointer into the data.
    #[serde(default)]
    pub uses: Option<String>,
    /// A `buff`'s status: its mods act in fights (run speed), its tags in the
    /// world (`world.json` utility_tags). Applied through the one effects seam.
    #[serde(default)]
    pub status: Option<StatusDef>,
    /// The buff can be cast on party members, not only on the caster
    /// (a travel spell: sends a party member, not the caster).
    #[serde(default)]
    pub party: bool,
    /// Cast time in seconds when cast as a spell (`utility_spells.rs`).
    #[serde(default)]
    pub cast: f32,
    /// Seconds of rest after a use, through death and logout. All trains of a
    /// class that have one rest together.
    #[serde(default)]
    pub cooldown: f32,
    #[serde(default, rename = "note")]
    pub(crate) _design_note: String,
    /// Optional player-facing advice. Never fall back to internal design notes.
    #[serde(default)]
    pub description: String,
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
    /// Share of a plain kit's budget points a character grows as its own
    /// attributes ([`crate::Rules::own_points`]): plain gear holds none.
    pub own_share: f32,
    /// What one point above the baseline gives, per attribute.
    pub effects: BTreeMap<Attr, Vec<AttrEffect>>,
    /// Per profile, a multiplier on each effect (missing = 1).
    pub profiles: BTreeMap<String, BTreeMap<Derived, f32>>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AttrEffect {
    pub gives: Derived,
    /// Per point at level L: `a + b·L`.
    pub per_point: Curve,
}

impl Derived {
    /// Name for tooltips and sheets.
    pub fn name(self) -> &'static str {
        match self {
            Derived::MaxHp => "health",
            Derived::AttackPower => "attack power",
            Derived::FinesseAttackPower => "attack power (bow, two weapons, fists)",
            Derived::Crit => "critical chance",
            Derived::Dodge => "dodge",
            Derived::Parry => "parry",
            Derived::Haste => "attack and cast speed",
            Derived::CcDuration => "Mez duration and Charm stability",
            Derived::MaxMana => "mana",
            Derived::SpellPower => "spell power",
            Derived::ResistAll => "resist all",
            Derived::CcResist => "Mez, Fear, Charm and Silence resistance",
        }
    }

    /// A fraction (shown as a percentage) rather than a number of points.
    pub fn is_fraction(self) -> bool {
        matches!(
            self,
            Derived::Crit
                | Derived::Dodge
                | Derived::Parry
                | Derived::Haste
                | Derived::CcDuration
                | Derived::CcResist
        )
    }
}

impl AttrEffects {
    /// What one point of each attribute above the baseline gives a unit of
    /// `profile` at `level`, profile multipliers applied. The one place
    /// attributes become stats.
    pub fn rates(&self, profile: &str, level: u32) -> Vec<(Attr, Derived, f32)> {
        let mults = self.profiles.get(profile);
        let mut out = vec![];
        for (a, list) in &self.effects {
            for e in list {
                let m = mults.and_then(|m| m.get(&e.gives)).copied().unwrap_or(1.0);
                let v = e.per_point.at(level as f32) * m;
                if v != 0.0 {
                    out.push((*a, e.gives, v));
                }
            }
        }
        out
    }
}

/// Ordered from most forgiving to most demanding. Saves use names, never indices.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Challenge {
    Story,
    #[default]
    Normal,
    Veteran,
    Hard,
    Legend,
}

impl Challenge {
    pub const ALL: [Self; 5] = [
        Self::Story,
        Self::Normal,
        Self::Veteran,
        Self::Hard,
        Self::Legend,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Story => "story",
            Self::Normal => "normal",
            Self::Veteran => "veteran",
            Self::Hard => "hard",
            Self::Legend => "legend",
        }
    }
    pub fn named(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == key)
    }

    pub fn is_normal(&self) -> bool {
        *self == Self::Normal
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Combat {
    pub tick: f32,
    pub(crate) flow: ResourceFlow,
    pub(crate) pet_upkeep: PetUpkeep,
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
    /// Mana costs use the ability's reference level (by default its unlock level).
    /// At level L they are `cost · mana_cost(L) / mana_cost(reference level)`, so an
    /// ability stays affordable as pools grow (rank scaling, 06 Part II).
    mana_cost: Curve,
    /// Level at which the starter price has fully converged on the normal price.
    pub(crate) starter_mana_end: u32,
    /// Armour value per point of slot share: `k·(armor_c + armor_l·attacker_level)`.
    pub armor_c: f32,
    pub armor_l: f32,
    pub armor_cap: f32,
    pub resist_c: f32,
    pub resist_l: f32,
    pub resist_cap: f32,
    /// Spell land chance before the level adjustment is softened.
    pub land_base: f32,
    pub land_per_level: f32,
    /// Share of the difference from an even cast, measured after both caps.
    pub land_level_share: f32,
    pub land_c: f32,
    pub land_l: f32,
    pub land_min: f32,
    pub land_max: f32,
    /// The share of the land chance's misses that damage over time keeps when
    /// the players' side casts it (Arnd, 2026-12-27: it should be very hard to
    /// resist). Resistance still lowers what each tick does.
    pub dot_miss_share: f32,
    /// Mitigation each armour weight gives against an attacker of the wearer's level.
    pub armor_weights: BTreeMap<String, f32>,
    pub damage_types: BTreeMap<DamageType, Defence>,
    pub level_delta: Vec<DeltaRow>,
    pub attributes: AttrEffects,
    /// Threat per point of damage, and per point of effective healing.
    pub threat_damage: f32,
    pub threat_heal: f32,
    /// Threat a pet's owner gains on whoever kills the pet (Arnd,
    /// 2026-12-20: a caster cannot send pet after pet and never be noticed).
    pub threat_pet_death: f32,
    /// Share of all the threat a pet makes that its owner makes too.
    pub threat_pet_share: f32,
    /// Part of what a foe holds against a pet that passes to its owner when
    /// the pet is killed, dismissed or replaced, or its charm ends (Arnd,
    /// 2026-12-29: each pet after the first has more to beat).
    pub threat_pet_lost: f32,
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
    /// Global flat multipliers on all player power and all mob power.
    pub power: PowerTuning,
    pub difficulty: BTreeMap<String, Difficulty>,
    pub cc: CcRules,
    /// Stacking groups for statuses (GAPS CMB-15).
    pub stacking: BTreeMap<String, StackGroup>,
    pub aoe: AoeRules,
    pub positional: Positional,
    pub feign_death: FeignDeath,
    pub songs: SongRules,
    pub forms: FormRules,
    pub over_power: OverPower,
}

/// Target level minus caster level when a hostile control lands.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ControlBand {
    delta: i32,
    pub charm_seconds: f32,
    pub charm_break: f32,
    pub mez_break: f32,
}

impl CcRules {
    /// The band for a target `gap` levels above the caster. Beyond either end the
    /// last band there holds: level alone never forbids a cast.
    pub fn control_at(&self, gap: i32) -> ControlBand {
        let bands = &self.control_bands;
        match bands.binary_search_by_key(&gap, |b| b.delta) {
            Ok(i) => bands[i],
            Err(i) => bands[i.saturating_sub(1)],
        }
    }

    /// The highest level of a creature that a charmer of `level` keeps for good.
    pub fn permanent_charm_level(&self, level: u32) -> u32 {
        level * self.permanent_charm_pct / 100
    }

    /// How a charm by a caster of level `by` holds a creature of level `target`.
    pub fn charm_at(&self, by: u32, target: u32) -> ControlBand {
        let band = self.control_at(target as i32 - by as i32);
        if target > self.permanent_charm_level(by) {
            return band;
        }
        ControlBand { charm_seconds: f32::INFINITY, charm_break: 0., ..band }
    }

    pub(crate) fn valid_control_bands(&self) -> bool {
        let bands = &self.control_bands;
        (1..100).contains(&self.permanent_charm_pct)
            && bands.iter().any(|b| b.delta == 0)
            && bands.iter().all(|b| {
                b.charm_seconds.is_finite() && b.charm_seconds > 0.
                    && b.charm_break > 0. && b.charm_break < 1.
                    && (0.0..1.0).contains(&b.mez_break)
                    && (b.delta > 0 || b.mez_break == 0.)
            })
            && bands.windows(2).all(|p| {
                p[0].delta.checked_add(1) == Some(p[1].delta)
                    && p[0].charm_seconds >= p[1].charm_seconds
                    && p[0].charm_break <= p[1].charm_break
                    && p[0].mez_break <= p[1].mez_break
            })
    }
}

/// Crowd-control rules (GAPS CMB-11, STA-07).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CcRules {
    /// Mutate only via rules loading. Read both risks through CcRules::control_at.
    control_bands: Vec<ControlBand>,
    /// Charm is permanent on creatures up to this share of the charmer's level. A share and
    /// not a count of levels, since a few levels mean ever less the higher one gets
    /// (Arnd, 2026-12-29). Read it through CcRules::permanent_charm_level.
    pub permanent_charm_pct: u32,
    /// Seconds between independent Charm and Mez checks.
    pub control_check: f32,
    /// Average weapon hits credited to the former owner on release.
    pub charm_threat_hits: f32,
    /// Kinds that shorten when repeated on one target within `dr_window` s.
    pub dr_kinds: Vec<Cc>,
    pub dr_window: f32,
    /// Duration factor for the 1st, 2nd, ... application in the window; past
    /// the list the target is immune until the window ends.
    pub dr_steps: Vec<f32>,
    /// Kinds the caster's `cc_duration` (DEX) lengthens, up to `duration_cap`.
    pub duration_kinds: Vec<Cc>,
    pub duration_cap: f32,
    /// Kinds the target's `cc_resist` (Resonance) makes less likely to land, up to `resist_cap`.
    pub resisted: Vec<Cc>,
    pub resist_cap: f32,
    /// Kinds that miss less often than other spells when the players' side
    /// casts them: the share of the land chance's misses each keeps (Arnd,
    /// 2026-12-21: Mesmerize should be a reliable spell). A kind not listed
    /// keeps all of them.
    #[serde(default)]
    pub miss_share: BTreeMap<Cc, f32>,
    /// Every Root must state a break chance; this is the standard one (04 §4.7).
    pub root_break_standard: f32,
    /// An interrupted cast (or one broken by stun, mez or fear) waits for
    /// its own cooldown, and at least this many seconds: an interrupt costs
    /// the caster that spell, not just the moment the bar had run.
    pub interrupt_lockout: f32,
}

/// Statuses in one group do not stack. With `stat`, the stronger one holds
/// (strength = size of its `stat` modifiers) and a weaker one does not take
/// hold; without, the newer one replaces the older.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StackGroup {
    #[serde(default)]
    pub stat: Option<Stat>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AoeRules {
    /// Foes an area ability hits when it names no number.
    pub target_cap: u32,
    /// Player area effects never hurt players or their pets.
    pub friendly_fire: bool,
}

/// Facing arcs (GAPS CMB-17), in degrees, centred on the front and the back.
/// Flanks are what is left. The 1v1 simulator has no facing: there "behind"
/// means the foe is fighting someone else.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Positional {
    pub front_arc: f32,
    pub rear_arc: f32,
}

/// Feign Death (GAPS CMB-21).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FeignDeath {
    /// A failed attempt leaves the user on the floor this long (no actions).
    pub fail_lockout: f32,
    /// Seconds a fooled mob remembers the feigner; standing up near it within
    /// this time re-aggroes it (game only).
    pub memory: f32,
    pub note: String,
}

/// Bard songs (GAPS CLS-07).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SongRules {
    /// Songs a unit can keep up at once, whatever its pool could pay (the
    /// music is made for up to this many).
    pub max_songs: u32,
    /// Metres a song (any `party` or `allies` effect) reaches allies, and a
    /// pulse reaches its target.
    pub range: f32,
    pub note: String,
}

/// Wildshape and Lich Form (GAPS CLS-09).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FormRules {
    /// Gear stats keep applying inside a form.
    pub gear_applies: bool,
    /// A status with this tag forbids spells except the ids in `spells_allowed`.
    pub no_spells_tag: String,
    pub spells_allowed: Vec<String>,
    pub note: String,
}

/// Heroic Over-Power (06 §1.1–1.2, GAPS PRG-10): effective levels a player
/// gains from gear above their level, from `from_level` on.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OverPower {
    pub from_level: u32,
    /// Levels over which it ramps from 0 to full.
    pub ramp_levels: f32,
    /// Effective levels per item level of average gear above the player's level.
    pub per_ilvl: f32,
    pub cap: f32,
    pub note: String,
}

impl OverPower {
    /// Effective levels for a player of `level` wearing gear of average `ilvl`.
    pub fn bonus(&self, level: u32, ilvl: u32) -> f32 {
        if level < self.from_level {
            return 0.0;
        }
        let ramp = (((level - self.from_level) as f32 + 1.0) / self.ramp_levels).min(1.0);
        (ramp * self.per_ilvl * ilvl.saturating_sub(level) as f32).min(self.cap)
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Difficulty {
    /// Passive player and pet regeneration, including meditation.
    pub recovery: f32,
    /// Multiplies `combat.json` power.player for this difficulty.
    #[serde(default)]
    pub player: Power,
    /// Multiplies `combat.json` power.mob for this difficulty.
    #[serde(default)]
    pub mob: Power,
    #[serde(default, rename = "note")]
    pub(crate) _design_note: String,
    /// Optional player-facing advice. Never fall back to internal design notes.
    #[serde(default)]
    pub description: String,
}

/// Flat multipliers on one side's power: everything a unit of that side does
/// (melee, spells, damage over time, procs, pets) and its health. 1.0 is neutral.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Power {
    /// Maximum health.
    #[serde(default = "one")]
    pub hp: f32,
    /// Every point of damage the unit deals.
    #[serde(default = "one")]
    pub damage: f32,
    /// Every heal and absorb shield the unit casts.
    #[serde(default = "one")]
    pub healing: f32,
}

impl Default for Power {
    fn default() -> Self {
        Power {
            hp: 1.0,
            damage: 1.0,
            healing: 1.0,
        }
    }
}

impl Power {
    /// Both multipliers applied: `self × other`, field by field.
    pub fn times(self, o: Power) -> Power {
        Power {
            hp: self.hp * o.hp,
            damage: self.damage * o.damage,
            healing: self.healing * o.healing,
        }
    }
}

/// `combat.json` power: the global tuning knobs, one per side.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PowerTuning {
    pub player: Power,
    pub mob: Power,
    pub note: String,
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
    /// What reaching a level does at once.
    pub level_up: LevelUpRules,
    /// XP for finding named places.
    pub discovery: DiscoveryRules,
    pub masteries: MasteryRules,
    pub skills: SkillRules,
    pub note: String,
}

/// What reaching a level does at once.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LevelUpRules {
    /// Fill health and every pool.
    pub refill: bool,
    pub note: String,
}

/// XP for the first arrival at a named place, in kill equivalents at the
/// character's level, by the place's kind (`landmark`, `spot`, `poi`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryRules {
    pub kill_equivalents: BTreeMap<String, f32>,
    pub note: String,
}

/// How Mastery Paths are earned and swapped (GAPS PRG-07).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MasteryRules {
    /// Levels the three tiers of every path unlock at; the last is the capstone.
    pub tier_levels: Vec<u32>,
    /// Paths active at once.
    pub active: u32,
    /// Where the active path can be changed.
    pub swap_at: String,
    /// Coin cost of a swap, in hours of wage (0 = free).
    pub swap_cost_hours: f32,
    pub note: String,
}

/// Weapon, spell and utility skills (GAPS PRG-08). Fixed by class: a class's
/// value (0 to 1) is a multiplier, nothing is ever raised.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkillRules {
    pub list: Vec<SkillDef>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkillDef {
    pub id: String,
    pub name: String,
    /// `weapon`, `magic` or `utility`.
    pub kind: String,
    /// Weapon skills: the item kinds (`items.json` bases) the skill covers.
    #[serde(default)]
    pub kinds: Vec<String>,
    pub note: String,
}

impl SkillRules {
    /// The weapon skill that covers an item `kind` (bare hands: `hand_to_hand`).
    pub fn weapon_skill(&self, kind: Option<&str>) -> Option<&str> {
        let kind = kind.unwrap_or("fist");
        self.list
            .iter()
            .find(|s| s.kind == "weapon" && s.kinds.iter().any(|k| k == kind))
            .map(|s| s.id.as_str())
    }
}

impl Progression {
    /// XP needed to go from `level` to `level + 1`.
    pub fn xp_to_next(&self, level: u32, white_xp: f32) -> f32 {
        let l = level as f32;
        self.kill_xp.at(l) * white_xp * self.kills_per_level.at(l)
    }
}
