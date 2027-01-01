//! A fight: units in a space, a fixed time step, a seeded random generator.
//!
//! The simulator fights on a line (every unit at `[x, 0, 0]`, [`Line`]); the
//! game puts the same fight in the 3D world with its own [`Space`] (distance
//! and line of sight). Fight moves units in its own model (chasing, kiting,
//! fleeing, charges, knockback); the game carries those moves out with
//! Engine and writes back where everyone really is with
//! [`Fight::set_pos`] before the next step.
//!
//! The canonical seams:
//! - `Fight::use_ability` is the ONLY way an ability is used (player input,
//!   rotations, mob AI and pets all go through it).
//! - `Fight::apply_effects` is the ONLY place an `Effects` record changes the
//!   fight. Abilities, procs, songs, auras and augments all call it.
//! - `Fight::step` is the ONLY way time passes.
//! - `Fight::command_pet` gives orders to a living summon.
//!
//! Unit state is private: mutate only through these seams. The one
//! exception is a co-op guest's copy of the host's fight ([`mirror`]): it
//! never steps and takes every unit's state from the host instead.

mod lessons;
mod flight;
mod friends;
mod ground;
pub use ground::Patch;
mod lunge;
mod pace;
pub use flight::{Flight, TAKES_WING};
pub use lunge::{Lunge, Posture};

use crate::data::*;
use crate::load::Rules;
use crate::pace::Breath;
use crate::rng::Rng;
use crate::sheet::Sheet;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A unit carrying this tag (a status's id or tag, e.g. the GM power
/// Aggro Off) is not noticed: mobs and wild animals do not react to it
/// coming near, and not even to its attacks: they take the damage and die,
/// but never turn on it, chase it or strike back (for testing attacks).
/// Its pets count as unnoticed too.
pub const UNNOTICED_TAG: &str = "unnoticed";
/// A sheet tag: a prisoner of others (`captive` in the bestiary). It is nobody's foe.
pub const CAPTIVE_TAG: &str = "captive";
/// How far a sitting unit may drift (m) before it counts as moving: a body
/// standing on a slope settles by a little every frame.
const SIT_DRIFT_M: f32 = 0.12;
/// How far a bow reaches with auto-attack.
const BOW_REACH_M: f32 = 30.0;
/// How far past its close-arms distance a foe must get before a bow class
/// puts its blades away, so they do not flicker at the edge.
const CLOSE_SLACK_M: f32 = 1.0;

/// The weapons a unit fights with right now ([`Fight::arms`]).
#[derive(Clone, Copy, Debug)]
struct Arms {
    dps: f32,
    delay: f32,
    dtype: DamageType,
    magic: bool,
    /// Multiplier on every hit: the class's skill with these weapons.
    skill: f32,
    /// How far auto-attack reaches with them.
    reach: f32,
}

pub mod mirror;
mod depths;
pub use depths::{Depths, PET_TALL_M};
mod quarry;
mod recovery;
#[cfg(test)]
mod recovery_tests;
pub use recovery::{Gauge, Part as RecoveryPart, RecoveryRates, Source as RecoverySource};
mod auras;
pub use auras::{Aura, Tick, TickKind};
mod pet_orders;
mod roster;
mod upkeep;
mod cooldown_save;
#[cfg(test)]
mod upkeep_tests;
pub use upkeep::PetBill;
pub mod person;
mod threat;
use threat::ThreatChange;
pub use pet_orders::{PetCommand, PetStance};

#[cfg(test)]
mod pet_measure;
#[cfg(test)]
mod band_tests;
#[cfg(test)]
mod trade_tests;
#[cfg(test)]
mod person_tests;
#[cfg(test)]
mod crowd_tests;
#[cfg(test)]
mod pet_tests;
#[cfg(test)]
mod roster_tests;
#[cfg(test)]
mod tight_spot_tests;
#[cfg(test)]
mod world_only_tests;
#[cfg(test)]
mod close_arms_tests;
#[cfg(test)]
mod gear_stat_tests;
#[cfg(test)]
mod slot_tests;

pub type UnitId = usize;

/// A place in the fight: metres, Y up (the simulator uses `[x, 0, 0]`).
pub type Pos = [f32; 3];

/// Allow a few steps up a staircase but exclude the landing overhead.
pub fn same_floor(a: Pos, b: Pos) -> bool {
    (a[1] - b[1]).abs() <= 2.0
}

/// Where a fight happens: how far apart two places are and whether one can
/// see the other. The simulator's line needs neither (see [`Line`]).
pub trait Space: Send + Sync {
    fn passages(&self) -> crate::passage::Passages {
        Default::default()
    }
    fn distance(&self, a: Pos, b: Pos) -> f32;
    /// Floor at a walking pet's new horizontal position.
    fn ground_y(&self, pos: Pos) -> f32 {
        pos[1]
    }
    /// How low and how high the feet of a body `tall` metres high can be here.
    fn depths(&self, pos: Pos, _tall: f32) -> Depths {
        Depths::dry(self.ground_y(pos))
    }
    fn sees(&self, _from: Pos, _to: Pos) -> bool {
        true
    }
    /// Whoever walks up walls and ceilings here: the floor at the foot of it,
    /// where those wait who cannot. `None` on every ordinary ground.
    fn foot_of_the_walls(&self, _feet: Pos) -> Option<Pos> {
        None
    }
    /// So many metres on from `feet` along the heading there, over the
    /// curves: the place, its up, and the heading that leads on. `None` on
    /// every ordinary ground.
    fn along_the_walls(&self, _feet: Pos, _yaw_deg: f32, _metres: f32) -> Option<(Pos, Pos, f32)> {
        None
    }
    /// Someone whose feet are here stands in lava.
    fn in_lava(&self, _feet: Pos) -> bool {
        false
    }
}

/// The simulator's line: distance along x, everyone sees everyone.
#[derive(Debug, Clone, Copy, Default)]
pub struct Line;

impl Space for Line {
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        (a[0] - b[0]).abs()
    }
}

/// An open floor: a step aside counts as much as one back. For the
/// simulator's groups ([`crate::skirmish`]).
#[derive(Debug, Clone, Copy, Default)]
pub struct Floor;

impl Space for Floor {
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        solvane_base::flat::dist(a, b)
    }
}

/// Why a unit moved other than walking (for animation and the log).
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    /// Toward the target (a charge or a leap).
    Charge,
    /// Away from the target (a disengage).
    Retreat,
    /// Right behind the target.
    Behind,
    /// Pulled into the user's reach.
    Pulled,
    /// Pushed away.
    Knockback,
}

/// What made a hit, a heal or a miss.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
pub enum Cause {
    /// A weapon swing (auto-attack).
    Swing,
    /// An ability, by id.
    Ability(String),
    /// A status: damage or healing over time, a pulse, a proc.
    Status(String),
}

/// How an attack failed to land.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissKind {
    Miss,
    Dodge,
    Parry,
    Resist,
    Immune,
    /// Spectral foes ignore mundane weapons.
    PassesThrough,
    /// Repeated interrupts have hardened this caster.
    InterruptHardened,
}

/// A cast that ended without an interrupt. Older event streams lack the reason.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum CastStop {
    #[default]
    Unknown,
    Cancelled,
    Movement,
    Disengaged,
    Death,
    PetLost,
    TargetDead,
    InvalidTarget,
    OutOfRange,
    OutOfSight,
    /// The pool ran dry before the cast was done.
    OutOfPower,
    /// The target turned round in time (`target_faces`, `target_turns_back`).
    TurnedAway,
}

/// Something that happened in the fight: the one stream the game's
/// animation, sound, combat log and floating numbers read
/// ([`Fight::enable_events`], [`Fight::take_events`]).
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
pub enum FightEvent {
    /// A unit entered combat.
    Engaged {
        unit: UnitId,
    },
    /// A unit left combat (the fight around it is over, or it reset).
    Disengaged {
        unit: UnitId,
    },
    /// A cast bar started.
    CastStarted {
        unit: UnitId,
        ability: String,
        target: UnitId,
        seconds: f32,
    },
    /// A cast bar ended without a release or an attributed interrupt.
    CastStopped {
        unit: UnitId,
        ability: String,
        #[serde(default)]
        reason: CastStop,
    },
    /// An ability went off (instant, or at the end of its cast). `distance`:
    /// metres to the target then (a bolt's look can travel that far; the
    /// rules apply the effects at once, as the simulator does).
    Used {
        unit: UnitId,
        ability: String,
        target: UnitId,
        distance: f32,
    },
    /// A weapon swing (the hit or miss follows).
    Swing {
        unit: UnitId,
        target: UnitId,
    },
    Hit {
        user: UnitId,
        target: UnitId,
        amount: f32,
        crit: bool,
        blocked: bool,
        cause: Cause,
        dtype: DamageType,
        /// What the target's resistance to `dtype` took off the blow beyond
        /// the usual resistance of its level, in the same terms as `amount`
        /// (negative: what a weakness or a lowered resistance added), so a
        /// player sees why a hit landed light (floating numbers, log).
        #[serde(default)]
        resisted: f32,
    },
    Missed {
        user: UnitId,
        target: UnitId,
        kind: MissKind,
        cause: Cause,
        /// The status that was resisted or refused, when only it missed
        /// (the blow of the same ability may have landed).
        #[serde(default)]
        status: Option<String>,
    },
    Healed {
        user: UnitId,
        target: UnitId,
        amount: f32,
        crit: bool,
        cause: Cause,
    },
    StatusOn {
        unit: UnitId,
        status: String,
        from: UnitId,
    },
    StatusOff {
        unit: UnitId,
        status: String,
    },
    Interrupted {
        unit: UnitId,
        by: UnitId,
        ability: String,
        /// The interrupting ability or proc, when known.
        #[serde(default)]
        cause: Option<Cause>,
        /// The control status that actually broke the cast, if any.
        #[serde(default)]
        status: Option<String>,
    },
    /// A forced move (the unit's place in the fight jumped; Engine follows).
    Moved {
        unit: UnitId,
        kind: MoveKind,
    },
    Died {
        unit: UnitId,
        killer: UnitId,
    },
    Revived {
        unit: UnitId,
    },
    /// A fallen mob got up again where it lay (its `Revived` came just before).
    Raised {
        unit: UnitId,
        by: UnitId,
    },
    /// Something lies on the ground: harmless for `delay` seconds, then it
    /// works for `seconds` (`Effects::ground`).
    GroundLaid {
        id: u32,
        by: UnitId,
        /// `fx.json` `ground`.
        kind: String,
        at: Pos,
        radius: f32,
        delay: f32,
        seconds: f32,
    },
    /// Patch `id` is over, or burns now as another.
    GroundGone {
        id: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Players,
    Mobs,
}

#[derive(Debug, Clone)]
struct Status {
    def: Arc<StatusDef>,
    source: UnitId,
    ends: f32,
    stacks: u32,
    next_tick: f32,
    tick: f32,
    /// Damage, healing or pool change per tick, fixed when applied.
    per_tick: f32,
    absorb_left: f32,
    proc_ready: Vec<f32>,
    applied_at: f32,
    control: Option<ControlCheck>,
}

#[derive(Debug, Clone)]
struct Cast {
    ability: Arc<Ability>,
    target: UnitId,
    ends: f32,
    started: f32,
}

/// What happened to one unit during a fight.
#[derive(Debug, Clone, Default)]
pub struct Metrics {
    pub damage_done: f64,
    pub damage_taken: f64,
    pub healing_done: f64,
    pub overheal: f64,
    pub casting_time: f64,
    pub uses: BTreeMap<String, u32>,
    pub swings: u32,
    pub misses: u32,
    pub crits: u32,
    pub resisted: u32,
    pub refused: BTreeMap<String, u32>,
    pub spent: BTreeMap<String, f64>,
    /// Procs that fired, by the id of the status that carries them (item aspects included).
    pub procs: BTreeMap<String, u32>,
}

/// Automatic defence must never turn a selected bystander into a pull.
/// Mutate only via combat entry/exit or Fight::set_auto_attack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Swings {
    Off,
    Defend,
    On,
}

/// Mutate only via Fight::apply_status and Fight::check_controls on the host.
#[derive(Debug, Clone, Copy)]
struct ControlCheck {
    chance: f32,
    next: f32,
}

/// Resolved once on landing, before a charm changes the target's side.
struct StatusTiming {
    duration: f32,
    control: Option<ControlCheck>,
}

/// What a charm took from a mob, given back when it breaks.
/// Mutate only via Fight::charm and free_charmed.
#[derive(Debug, Clone, Copy)]
struct Charmed {
    side: Side,
    team: u16,
}

#[derive(Debug, Clone)]
pub struct Unit {
    posture: Option<Posture>,
    sheet: Sheet,
    side: Side,
    /// Which mob band it fights for ([`Fight::set_team`]): mobs of two teams
    /// that feud ([`Fight::set_feud`]) are foes; 0 for everyone at first.
    team: u16,
    hp: f32,
    pools: BTreeMap<Resource, f32>,
    pos: Pos,
    /// How much farther than a person's its body reaches from its middle (m).
    bulk_m: f32,
    statuses: Vec<Status>,
    ready_at: BTreeMap<String, f32>,
    /// Mutate only via Fight::toggle_meditation and activity interrupts.
    meditating: bool,
    /// Where the unit sat down: meditation ends only on leaving it, not on the
    /// standing body's small settling.
    /// None on a guest's copy: there a rest ends when the host says so, however
    /// far the shown body is still easing into its place.
    sat_at: Option<Pos>,
    /// Earliest next action after an instant release or failed feign.
    locked_until: f32,
    cast: Option<Cast>,
    swing_ready: f32,
    target: Option<UnitId>,
    /// Mutate only via Fight::record_threat for gains and combat cleanup for losses.
    threat: threat::Threat,
    owner: Option<UnitId>,
    /// Mutate only via Fight::command_pet (guests mirror the host).
    orders: pet_orders::PetOrders,
    /// Mutate only via Fight::bind_pet / unbind_pet (guests mirror the host).
    roster: roster::Roster,
    /// The summon template or train member kind, resolved by Rules::pet.
    pet_kind: Option<String>,
    /// A charmed mob's own side and team while it fights for its charmer.
    /// Mutate only via Fight::charm and Fight::free_charmed (guests mirror the host).
    charmed: Option<Charmed>,
    alive: bool,
    events: BTreeMap<u8, f32>,
    idle_until: f32,
    /// Diminishing returns: per CC kind, when the window opened and how many landed.
    dr: BTreeMap<Cc, (f32, u32)>,
    /// Interrupts landed on this unit's casts: when the window opened and how
    /// many. Past `cc.dr_steps` in one `cc.dr_window` it shrugs them off.
    interrupted: (f32, u32),
    /// In combat (regenerates at the combat rate, mobs act).
    engaged: bool,
    /// A player steers it: the fight neither moves it nor picks its abilities.
    controlled: bool,
    /// Swings its weapon at its target when in reach (players toggle it).
    swings: Swings,
    /// Cheat switches for testing (the game's cheat menu): `aggro_off`
    /// makes the unit unnoticed like the `unnoticed` tag; `unhurt` takes
    /// no damage (god mode).
    aggro_off: bool,
    /// The alarm of its den is up. Mutate only via `Fight::set_alarmed`.
    alarmed: bool,
    /// Mutate only via Fight::breathe.
    breath: Breath,
    /// Raised (`Effects::raise_fallen`) since it last came into the world.
    raised: bool,
    /// Which way it looks (degrees), for a player. Without it a unit looks at its target.
    yaw_deg: Option<f32>,
    /// Host-authorised travel only. Independent of aggro and status effects.
    journey: Option<(Pos, f32)>,
    unhurt: bool,
    /// A bow class fights its foe at close quarters with its close arms
    /// ([`crate::sheet::CloseArms`]). Mutate only via `Fight::update_close`
    /// and a bow ability's use (guests mirror the host).
    close: bool,
    pub metrics: Metrics,
}

/// Construct only via Recovery::new for both live ticks and rest estimates.
/// At fraction x of a pool, recovery per second is base + gain*x*x.
/// Sitting (`flow.meditation_mult`) multiplies it out of combat.
struct Recovery {
    base: f32,
    gain: f32,
}

/// What resistance took off a blow of `amount` that kept the share `kept`
/// of itself (negative when a weakness added to it). A blow that kept
/// nothing says nothing: no resistance goes that far (`resist_cap`).
fn resisted_of(amount: f32, kept: f32) -> f32 {
    if kept > 1e-3 && amount.is_finite() {
        amount / kept - amount
    } else {
        0.0
    }
}

/// Health recovered per second out of combat, as a share of maximum health.
fn rest_hp_pct(rules: &Combat, meditating: bool) -> f32 {
    let sit = if meditating {
        rules.flow.meditation_mult
    } else {
        1.
    };
    rules.hp_regen_rest_pct * sit
}

/// The class and status boost on out-of-combat health recovery: 1 plus
/// `HpRegenPct`, plus `SitHpPct` while sitting. `stat` sums a stat's mods.
fn rest_hp_boost(stat: impl Fn(Stat) -> f32, meditating: bool) -> f32 {
    let sit = if meditating { stat(Stat::SitHpPct) } else { 0. };
    (1. + stat(Stat::HpRegenPct) + sit).max(0.)
}

/// A stat summed over a sheet's passives (no fight: the class overview).
fn passive_stat(sheet: &Sheet, stat: Stat) -> f32 {
    sheet
        .passives
        .iter()
        .flat_map(|p| p.mods.iter())
        .filter(|m| m.stat == stat)
        .map(|m| m.value + m.per_level * (sheet.level.max(1) as f32 - 1.))
        .sum()
}

/// Seconds out of combat for a player with `sheet` on difficulty `mode` to
/// recover from `from` (a fraction of the maximum) to full, standing or
/// sitting: `resource` None is health. Unbuffed, no songs: what the class
/// overview shows.
pub fn refill_seconds(
    rules: &Rules,
    sheet: &Sheet,
    mode: Challenge,
    resource: Option<Resource>,
    from: f32,
    sitting: bool,
) -> f32 {
    let c = &rules.combat;
    let recovery = c.difficulty[mode.key()].recovery;
    let from = from.clamp(0., 1.);
    let Some(r) = resource else {
        let boost = rest_hp_boost(|st| passive_stat(sheet, st), sitting);
        return (1. - from) / (rest_hp_pct(c, sitting) * recovery * boost).max(1e-6);
    };
    let Some(p) = sheet.pools.iter().find(|p| p.resource == r) else {
        return 0.;
    };
    let max = sheet.pool_max.get(&r).copied().unwrap_or(p.max);
    let mult = (1.0 + sheet.regen_pct).max(0.01) * recovery;
    Recovery::new(p, max, mult, c, None, sitting).seconds_left(from * max, max)
}

impl Recovery {
    fn new(
        p: &PoolDef,
        max: f32,
        mult: f32,
        rules: &Combat,
        combat_level: Option<u32>,
        meditating: bool,
    ) -> Self {
        let flow = &rules.flow;
        let full = if let Some(level) = combat_level {
            let rate = p.regen_combat + p.regen_combat_pct * max;
            // Flat physical rates never scale with mana gear.
            if p.resource == Resource::Mana {
                rate.min(flow.combat_cap * rules.mana_scale(level, 1))
            } else {
                rate
            }
        } else {
            // Never speed up pools that only fill through actions.
            let sit = if meditating && p.starts_full {
                flow.meditation_mult
            } else {
                1.
            };
            (p.regen_rest + p.regen_rest_pct * max) * sit
        } * mult;
        Self {
            base: full * flow.floor,
            gain: full * (1. - flow.floor),
        }
    }

    fn per_second(&self, current: f32, max: f32) -> f32 {
        if self.gain == 0. || max <= 0. {
            return self.base;
        }
        self.base + self.gain * (current / max).clamp(0., 1.).powi(2)
    }

    fn seconds_left(&self, current: f32, max: f32) -> f32 {
        if self.base <= 0. || current >= max {
            return 0.;
        }
        if self.gain == 0. {
            return (max - current) / self.base;
        }
        // Integrate max / (base + gain*x*x) from current fraction to full.
        let k = (self.gain / self.base).sqrt();
        max * (k.atan() - (k * current / max).atan()) / (self.base * self.gain).sqrt()
    }
}

impl Unit {
    /// A prisoner of others: nobody's foe.
    fn captive(&self) -> bool {
        self.sheet.is_mob && self.sheet.tags.iter().any(|t| t == CAPTIVE_TAG)
    }

    fn fresh(sheet: Sheet, side: Side, pos: Pos, engaged: bool) -> Self {
        let mut pools = BTreeMap::new();
        for p in &sheet.pools {
            let max = sheet.pool_max[&p.resource];
            pools.insert(p.resource, if p.starts_full { max } else { 0.0 });
        }
        let hp = sheet.max_hp;
        Unit {
            sheet,
            side,
            team: 0,
            hp,
            pools,
            pos,
            bulk_m: 0.0,
            statuses: Vec::new(),
            ready_at: BTreeMap::new(),
            meditating: false,
            sat_at: Some(pos),
            locked_until: 0.0,
            cast: None,
            posture: None,
            swing_ready: 0.0,
            target: None,
            threat: Default::default(),
            owner: None,
            orders: Default::default(),
            roster: Default::default(),
            pet_kind: None,
            charmed: None,
            alive: true,
            events: BTreeMap::new(),
            idle_until: 0.0,
            dr: BTreeMap::new(),
            interrupted: (0.0, 0),
            engaged,
            controlled: false,
            swings: Swings::On,
            aggro_off: false,
            alarmed: false,
            breath: Breath::default(),
            raised: false,
            yaw_deg: None,
            journey: None,
            unhurt: false,
            close: false,
            metrics: Metrics::default(),
        }
    }

    fn parked() -> Self {
        Unit {
            sheet: Sheet::parked(),
            side: Side::Mobs,
            team: 0,
            hp: 0.0,
            pools: BTreeMap::new(),
            pos: [0.0; 3],
            bulk_m: 0.0,
            statuses: Vec::new(),
            ready_at: BTreeMap::new(),
            meditating: false,
            sat_at: Some([0.0; 3]),
            locked_until: 0.0,
            cast: None,
            posture: None,
            swing_ready: 0.0,
            target: None,
            threat: Default::default(),
            owner: None,
            orders: Default::default(),
            roster: Default::default(),
            pet_kind: None,
            charmed: None,
            alive: false,
            events: BTreeMap::new(),
            idle_until: 0.0,
            dr: BTreeMap::new(),
            interrupted: (0.0, 0),
            engaged: false,
            controlled: false,
            swings: Swings::Off,
            aggro_off: false,
            alarmed: false,
            breath: Breath::default(),
            raised: false,
            yaw_deg: None,
            journey: None,
            unhurt: false,
            close: false,
            metrics: Metrics::default(),
        }
    }

    pub fn sheet(&self) -> &Sheet {
        &self.sheet
    }
    /// The equipped version, including changes made by augments. Casts,
    /// world actions and presentation must all read this same record.
    pub fn ability(&self, id: &str) -> Option<&Arc<Ability>> {
        self.sheet.abilities.iter().find(|a| a.id == id)
    }
    pub fn hp(&self) -> f32 {
        self.hp
    }
    pub fn alive(&self) -> bool {
        self.alive
    }
    pub fn pos(&self) -> Pos {
        self.pos
    }
    pub fn engaged(&self) -> bool {
        self.engaged
    }
    pub fn controlled(&self) -> bool {
        self.controlled
    }
    pub fn auto_attacking(&self) -> bool {
        self.swings != Swings::Off
    }

    fn enter_combat(&mut self) -> bool {
        if self.engaged {
            return false;
        }
        self.engaged = true;
        self.meditating = false;
        if self.controlled && self.side == Side::Players && self.swings == Swings::Off {
            self.swings = Swings::Defend;
        }
        true
    }
    pub fn target(&self) -> Option<UnitId> {
        self.target
    }
    /// The pet template a summoned pet was made from.
    pub fn pet_kind(&self) -> Option<&str> {
        self.pet_kind.as_deref()
    }
    /// A mob fighting for the player who charmed it (its owner).
    pub fn charmed(&self) -> bool {
        self.charmed.is_some()
    }
    /// The ability being cast, its target, and the seconds done and in all.
    pub fn cast_bar(&self, now: f32) -> Option<(&Ability, UnitId, f32, f32)> {
        self.cast
            .as_ref()
            .map(|c| (&*c.ability, c.target, now - c.started, c.ends - c.started))
    }
    /// The statuses on the unit: definition, seconds left (infinite for toggles), stacks, who put it there.
    pub fn statuses(&self, now: f32) -> impl Iterator<Item = (&StatusDef, f32, u32, UnitId)> + '_ {
        self.statuses
            .iter()
            .map(move |s| (&*s.def, s.ends - now, s.stacks, s.source))
    }
    /// Seconds until `ability` is ready again (0 when ready).
    pub fn cooldown_left(&self, ability: &str, now: f32) -> f32 {
        self.ready_at
            .get(ability)
            .map_or(0.0, |t| (t - now).max(0.0))
    }
    /// Threat this unit holds against `other`.
    pub fn threat_on(&self, other: UnitId) -> f32 {
        self.threat.on(other)
    }
    /// Everyone it holds threat against, and how much.
    pub fn threats(&self) -> impl Iterator<Item = (UnitId, f32)> + '_ {
        self.threat.iter()
    }
    /// Whether this unit holds any threat against anyone.
    pub fn has_threat(&self) -> bool {
        self.threat.top() > 0.0
    }
    /// The same opponents keep an owner in combat and allow a pet to assist.
    fn holds_threat(&self, owner: UnitId, pet: Option<UnitId>) -> bool {
        let holds = |who| self.threat_on(who) > 0.0 || self.target == Some(who);
        self.alive && self.engaged && (holds(owner) || pet.is_some_and(holds))
    }
    pub fn side(&self) -> Side {
        self.side
    }
    /// The mob team it fights for (0 unless the game set one).
    pub fn team(&self) -> u16 {
        self.team
    }
    /// The owner of a pet; `None` for everyone else.
    pub fn owner(&self) -> Option<UnitId> {
        self.owner
    }
    pub fn pool(&self, r: Resource) -> f32 {
        self.pools.get(&r).copied().unwrap_or(0.0)
    }
    /// Class sheets carry reserves. Mob and pet sheets use independent timers.
    pub fn uses_reserves(&self) -> bool {
        !self.sheet.pools.is_empty()
    }

    pub fn mana_fraction_for_flow(&self) -> Option<f32> {
        let max = *self.sheet.pool_max.get(&Resource::Mana)?;
        Some((self.pool(Resource::Mana) / max.max(1.)).clamp(0., 1.))
    }

    pub fn meditating(&self) -> bool {
        self.meditating
    }

    pub fn casting(&self) -> bool {
        self.cast.is_some()
    }
    pub fn status_ids(&self) -> Vec<String> {
        self.statuses.iter().map(|s| s.def.id.clone()).collect()
    }
}

/// Why `use_ability` refused.
#[derive(Debug, Clone, PartialEq)]
pub enum Refused {
    Dead,
    Unknown,
    Busy,
    Cooldown,
    Cost,
    Range,
    Disabled,
    Silenced,
    Moving,
    Requirement,
    NoPet,
    NoTarget,
    /// The target is out of sight (a hill, a wall).
    Sight,
    /// A form (Wildshape) forbids spells.
    Form,
    /// The target is nearer than the ability's `min_range` (a bow at arm's length).
    TooClose,
    Unsupported(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Used {
    Instant,
    Casting,
}

/// Read-only combat feedback for one action slot, from Fight::ability_states.
#[derive(Clone, Copy, Debug)]
pub struct AbilityState {
    pub recipient: Option<UnitId>,
    pub usable: bool,
    pub active: bool,
    pub requires_pet: bool,
}

impl Ability {
    /// Direct gate on a living summon, including for spells targeting the caster.
    pub fn requires_pet(&self) -> bool {
        self.requires.contains(&Condition::PetPresent)
    }
}

#[derive(Clone, Copy)]
struct Ctx {
    spell: bool,
    threat_mult: f32,
    depth: u8,
    periodic: bool,
    auto: bool,
}

/// How a tick of damage or healing over time lands.
const TICK: Ctx = Ctx { spell: true, threat_mult: 1.0, depth: 0, periodic: true, auto: false };

/// How ground lands on whoever stands in it.
const GROUND: Ctx = Ctx { spell: true, threat_mult: 1.0, depth: 1, periodic: false, auto: false };

#[cfg(test)]
fn test_ctx() -> Ctx {
    Ctx { spell: false, threat_mult: 1., depth: 0, periodic: false, auto: false }
}

const EV_PARRY: u8 = 0;
const EV_BLOCK: u8 = 1;
/// Tags of a status that the fight itself acts on. No blow takes the holder's last point of health.
const DEATHLESS: &str = "deathless";
/// Only a foe under a status of the holder's tagged [`DUEL_FOE`] can hurt the holder.
const DUEL: &str = "duel";
const DUEL_FOE: &str = "duel_foe";
const EV_DODGE: u8 = 2;
const EV_CRIT: u8 = 3;
const EV_KILL: u8 = 4;
const EV_STUNNED: u8 = 5;
const EV_FRIEND_DIED: u8 = 6;

fn ev_key(e: Event) -> u8 {
    match e {
        Event::Parry => EV_PARRY,
        Event::Block => EV_BLOCK,
        Event::Dodge => EV_DODGE,
        Event::Crit => EV_CRIT,
        Event::Kill => EV_KILL,
        Event::Stunned => EV_STUNNED,
        Event::FriendDied => EV_FRIEND_DIED,
    }
}

pub struct Fight<'r> {
    passages: crate::passage::Passages,
    difficulty: Challenge,
    rules: &'r Rules,
    t: f32,
    dt: f32,
    units: Vec<Unit>,
    rng: Rng,
    /// Set by `engage`: units added later join in combat (the simulator's adds).
    engage_new: bool,
    space: Option<Box<dyn Space + 'r>>,
    log: Option<Vec<String>>,
    events: Option<Vec<FightEvent>>,
    /// What the effects being applied come from (for events).
    cause: Option<Cause>,
    /// The ends of the line, when the fight happens in a room rather than in the open.
    bounds: Option<(f32, f32)>,
    /// Pairs of mob teams that fight each other (smaller team first).
    feuds: std::collections::BTreeSet<(u16, u16)>,
    /// Mobs that hunt another one, few at a time. Mutate only in fight/quarry.rs.
    quarries: Vec<quarry::Quarry>,
    /// Player units and the mob teams their blasts pass over.
    truces: std::collections::BTreeSet<(UnitId, u16)>,
    /// Units that may hold threat or a mob target; keeps `disengage`/`lay_dead`
    /// O(active fighters) instead of scanning every sleeping/dead unit.
    combat_refs: std::collections::BTreeSet<UnitId>,
    /// Living units in this fight; keeps `step`/`calm` O(active units) instead
    /// of scanning dead or parked slots.
    /// Mutate only via unit lifecycle seams (`add_unit_at`, `revive`,
    /// `recycle_unit`, `mark_dead`, `park_unit`, `apply_mirror`).
    alive_units: std::collections::BTreeSet<UnitId>,
    /// Mobs that fell in this fight and still lie where they can be raised.
    /// Mutate only where one dies, comes back or is buried (`fight/ground.rs`).
    fallen: std::collections::BTreeSet<UnitId>,
    /// What lies on the ground, and how many patches there have been (their ids).
    ground: Vec<Patch>,
    patches_laid: u32,
    /// Player-side unit slots (players and player pets), kept small for `calm`.
    player_units: Vec<UnitId>,
    /// Units somebody plays, with their hands ([`person`]): the simulator's
    /// only. Mutate only via `Fight::play` and what they do.
    people: BTreeMap<UnitId, person::Person>,
    /// How often each slot was given to a new unit ([`Fight::life`]); missing
    /// entries are 0. Mutate only via `recycle_unit`.
    lives: Vec<u32>,
}

impl<'r> Fight<'r> {
    pub fn difficulty(&self) -> Challenge {
        self.difficulty
    }

    pub fn set_difficulty(&mut self, mode: Challenge) {
        if mode == self.difficulty {
            return;
        }
        // Some camps already exist when a hero joins. Preserve wounds and
        // dead units without rebuilding AI, cooldowns or threat tables.
        let power = self
            .rules
            .power(crate::sheet::Side::Mob, mode.key())
            .expect("validated combat difficulty");
        for u in &mut self.units {
            if u.side == Side::Mobs && !u.sheet.name.is_empty() {
                let ratio = power.hp / u.sheet.power.hp;
                u.hp *= ratio;
                u.sheet.max_hp *= ratio;
                u.sheet.power = power;
            }
        }
        self.difficulty = mode;
    }

    fn recovery_factor(&self, id: UnitId) -> f32 {
        if self.units[id].side == Side::Players {
            self.rules.combat.difficulty[self.difficulty.key()].recovery
        } else {
            1.0
        }
    }

    pub fn new(rules: &'r Rules, seed: u64, dt: f32) -> Self {
        Fight {
            difficulty: Challenge::default(),
            rules,
            t: 0.0,
            dt,
            units: Vec::new(),
            rng: Rng::new(seed),
            engage_new: false,
            space: None,
            log: None,
            events: None,
            cause: None,
            bounds: None,
            feuds: Default::default(),
            quarries: Vec::new(),
            truces: Default::default(),
            combat_refs: Default::default(),
            passages: Default::default(),
            alive_units: Default::default(),
            lives: Vec::new(),
            fallen: Default::default(),
            ground: Vec::new(),
            patches_laid: 0,
            player_units: Vec::new(),
            people: Default::default(),
        }
    }

    /// Puts `id` (a mob) in mob team `team`. Mobs of one team are friends;
    /// mobs of two teams are foes only when the teams feud.
    pub fn set_team(&mut self, id: UnitId, team: u16) {
        self.units[id].team = team;
    }

    /// Teams `a` and `b` fight each other (or no longer do).
    pub fn set_feud(&mut self, a: u16, b: u16, on: bool) {
        let k = (a.min(b), a.max(b));
        if on && a != b {
            self.feuds.insert(k);
        } else {
            self.feuds.remove(&k);
        }
    }

    /// The blasts of player unit `who` (and its summons) pass over team
    /// `team`, which it fights beside, unless aimed at one of them.
    pub fn set_truce(&mut self, who: UnitId, team: u16, on: bool) {
        if on {
            self.truces.insert((who, team));
        } else {
            self.truces.remove(&(who, team));
        }
    }

    /// Whether `user`'s blasts pass over `id`: it stands with a team at
    /// truce and has not turned on them.
    fn spares(&self, user: UnitId, id: UnitId) -> bool {
        if self.truces.is_empty() {
            return false;
        }
        let owner = self.units[user].owner.unwrap_or(user);
        let u = &self.units[id];
        self.truces.contains(&(owner, u.team)) && u.target != Some(owner) && u.target != Some(user)
    }

    /// `a` and `b` may fight: players and mobs always, two mobs when their
    /// teams feud or one hunts the other.
    pub fn foes(&self, a: UnitId, b: UnitId) -> bool {
        let (ua, ub) = (&self.units[a], &self.units[b]);
        if ua.side != ub.side {
            return !(ua.captive() || ub.captive());
        }
        ua.side == Side::Mobs
            && (self.hunts(a, b)
                || ua.team != ub.team
                    && self
                        .feuds
                        .contains(&(ua.team.min(ub.team), ua.team.max(ub.team))))
    }

    /// A prisoner of others (`captive` in the bestiary): nobody's foe.
    pub fn captive(&self, id: UnitId) -> bool {
        self.units[id].captive()
    }

    /// `a` and `b` stand together: the same side, and for mobs the same team.
    pub fn friends(&self, a: UnitId, b: UnitId) -> bool {
        let (ua, ub) = (&self.units[a], &self.units[b]);
        ua.side == ub.side && (ua.side == Side::Players || ua.team == ub.team && !self.hunts(a, b))
    }

    /// Fight in `space` instead of on the simulator's line.
    pub fn set_space(&mut self, space: impl Space + 'r) {
        self.passages = space.passages();
        self.space = Some(Box::new(space));
    }

    pub fn moving_decks(&mut self, decks: impl Iterator<Item = crate::passage::Bounds>) {
        self.passages.moving_decks(decks);
    }
    pub fn passages(&self) -> &crate::passage::Passages {
        &self.passages
    }

    /// Host calls on a confirmed crossing and again on the arrival acknowledgement.
    /// The deadline also releases disconnected riders.
    pub fn set_journey(&mut self, id: UnitId, landing: Option<Pos>) {
        self.units[id].journey = landing.map(|at| (at, self.t + 125.));
    }

    pub fn journey_landing(&self, id: UnitId) -> Option<Pos> {
        self.units[id]
            .journey
            .filter(|(_, until)| *until > self.t)
            .map(|(at, _)| at)
    }

    fn protected(&self, id: UnitId) -> bool {
        let inside = |i: UnitId| {
            self.journey_landing(i).is_some() || self.passages.covers(self.units[i].pos)
        };
        inside(id) || self.units[id].owner.is_some_and(inside)
    }

    // One boundary for direct hits, late effects, pets and support spells.
    pub fn transit_blocks(&self, a: UnitId, b: UnitId) -> bool {
        let separated = |id: UnitId| self.units[id].owner.is_some_and(|owner|
            self.passages.separates(self.units[id].pos, self.units[owner].pos));
        self.protected(a)
            || self.protected(b)
            || separated(a) || separated(b)
            || self.passages.blocks(self.units[a].pos, self.units[b].pos)
    }

    /// Record a [`FightEvent`] for everything that happens (the game; the
    /// simulator leaves it off).
    pub fn enable_events(&mut self) {
        self.events = Some(Vec::new());
    }

    /// The events since the last call.
    pub fn take_events(&mut self) -> Vec<FightEvent> {
        self.events.as_mut().map(std::mem::take).unwrap_or_default()
    }

    fn emit(&mut self, e: impl FnOnce(&Self) -> FightEvent) {
        if self.events.is_some() {
            let ev = e(self);
            if let Some(v) = &mut self.events {
                v.push(ev);
            }
        }
    }

    fn cause(&self) -> Cause {
        self.cause.clone().unwrap_or(Cause::Swing)
    }

    /// Where the unit really is (the game's report after Engine moved it).
    pub fn set_pos(&mut self, id: UnitId, pos: Pos) {
        if pos.iter().all(|v| v.is_finite()) {
            let u = &mut self.units[id];
            let walked_off = u.sat_at.is_some_and(|sat| {
                let (dx, dz) = (pos[0] - sat[0], pos[2] - sat[2]);
                dx * dx + dz * dz > SIT_DRIFT_M * SIT_DRIFT_M || (pos[1] - sat[1]).abs() > SIT_DRIFT_M
            });
            if walked_off {
                u.meditating = false;
            }
            u.pos = pos;
        }
    }

    /// Active recovery is voluntary and only holds while resting.
    pub fn toggle_meditation(&mut self, id: UnitId) -> bool {
        let u = &self.units[id];
        let on = !u.meditating
            && u.alive
            && !u.engaged
            && !u.casting()
            && !self.disabled(id)
            && u.uses_reserves()
            && self.t + 1e-4 >= u.locked_until;
        self.units[id].meditating = on;
        if on {
            self.units[id].sat_at = Some(self.units[id].pos);
        }
        on
    }

    /// A player steers this unit: the fight never moves it or picks its
    /// abilities, and it swings only with auto-attack on.
    pub fn set_controlled(&mut self, id: UnitId, on: bool) {
        self.units[id].controlled = on;
        if on {
            self.set_auto_attack(id, false);
        }
    }

    /// Auto-attack on or off (players).
    pub fn set_auto_attack(&mut self, id: UnitId, on: bool) {
        self.units[id].swings = if on { Swings::On } else { Swings::Off };
    }

    /// `mob` notices `who` (aggro radius, a call for help, a pull): both
    /// enter combat and the mob turns on them.
    pub fn aggro(&mut self, mob: UnitId, who: UnitId) {
        if !self.units[mob].alive || !self.units[who].alive || !self.foes(mob, who) {
            return;
        }
        // Aggro Off: the foe never turns on an unnoticed unit; only the
        // unnoticed one is in the fight (so its swings go on).
        if let Some(u) = [mob, who].into_iter().find(|u| self.unnoticed(*u)) {
            self.join_combat(u);
            return;
        }
        self.record_threat(mob, who, ThreatChange::Notice);
        if !self.units[mob].controlled
            && self.units[mob].target.is_none_or(|t| !self.units[t].alive)
        {
            self.set_target(mob, who);
        }
        self.join_combat(mob);
        self.join_combat(who);
    }

    fn join_combat(&mut self, id: UnitId) {
        if self.units[id].enter_combat() {
            self.emit(|_| FightEvent::Engaged { unit: id });
            for p in self.pets_of(id).collect::<Vec<_>>() {
                self.join_combat(p);
            }
            if let Some(o) = self.units[id].owner {
                self.join_combat(o);
            }
        }
    }

    /// Takes a unit out of combat: its threat, others' threat on it and its
    /// cast go.
    pub fn disengage(&mut self, id: UnitId) {
        self.drop_out(id, true);
    }

    /// As [`Fight::disengage`]. Without `foes_look_away`, whoever has the unit
    /// as its target keeps it: a guest's copy, where who aims at whom is the
    /// host's to say (it is sent once, when it changes).
    fn drop_out(&mut self, id: UnitId, foes_look_away: bool) {
        self.end_pet_encounter(id);
        self.call_off(id);
        let u = &mut self.units[id];
        u.posture = None;
        let was = u.engaged;
        u.engaged = false;
        if u.controlled && u.side == Side::Players {
            u.swings = Swings::Off;
        }
        u.threat.clear();
        if u.side == Side::Mobs || u.owner.is_some() {
            u.target = None;
        }
        self.combat_refs.remove(&id);
        self.end_cast(id, CastStop::Disengaged);
        for &o in &self.combat_refs {
            if o != id {
                self.units[o].threat.forget(id);
                if foes_look_away && self.units[o].side == Side::Mobs && self.units[o].target == Some(id) {
                    self.units[o].target = None;
                }
            }
        }
        if was {
            self.emit(|_| FightEvent::Disengaged { unit: id });
        }
    }

    /// A mob gives up the chase. Clear the encounter but keep its wounds.
    /// Fight::regen handles recovery both on the walk home and after arrival.
    pub fn reset(&mut self, id: UnitId) {
        self.disengage(id);
        // A new pull always opens with its warning. Release anyone still
        // fleeing this caster, leaving other casters' effects untouched.
        let pulses: Vec<_> = self.units[id]
            .sheet
            .abilities
            .iter()
            .filter(|a| a.caster_pulse().is_some())
            .cloned()
            .collect();
        for pulse in pulses {
            self.units[id].ready_at.remove(&pulse.id);
            for unit in 0..self.units.len() {
                while let Some(i) = self.units[unit].statuses.iter().position(|s| {
                    s.source == id && pulse.effects.statuses.iter().any(|def| def.id == s.def.id)
                }) {
                    let gone = self.units[unit].statuses.remove(i);
                    self.emit(|_| FightEvent::StatusOff {
                        unit,
                        status: gone.def.id.clone(),
                    });
                }
            }
        }
        let gone: Vec<String> = self.units[id]
            .statuses
            .iter()
            .map(|s| s.def.id.clone())
            .collect();
        self.units[id].statuses.clear();
        self.end_orphaned_train(id);
        for status in gone {
            self.emit(|_| FightEvent::StatusOff { unit: id, status });
        }
        self.cap_hp(id);
    }

    /// Players whose fight is over leave combat: no living foe in combat
    /// holds threat on them or targets them. Returns who left.
    pub fn calm(&mut self) -> Vec<UnitId> {
        let mut out = vec![];
        let mut candidates = self.player_units.clone();
        for &id in &self.alive_units {
            if self.units[id].charmed.is_some() {
                candidates.push(id);
            }
        }
        for id in candidates {
            let u = &self.units[id];
            if !u.engaged || u.side != Side::Players {
                continue;
            }
            let held = self.combat_refs.iter().any(|&mid| {
                self.units[mid].side != u.side && self.holds_family_threat(mid, id)
            });
            // A pet stays in combat while its owner does.
            let owner_fights = u.owner.is_some_and(|o| self.units[o].engaged);
            // Nobody fights back an unnoticed unit: it stays in combat while
            // it has a living foe targeted (its auto-attack goes on).
            let attacking = u
                .target
                .is_some_and(|t| self.units[t].alive && self.units[t].side != u.side)
                && self.unnoticed(id);
            if !held && !owner_fights && !attacking {
                out.push(id);
            }
        }
        for id in &out {
            self.disengage(*id);
        }
        out
    }

    /// Back on its feet with this share of its health (a revival, a respawn).
    pub fn revive(&mut self, id: UnitId, hp_share: f32) {
        self.disengage(id);
        self.fallen.remove(&id);
        let u = &mut self.units[id];
        u.alive = true;
        u.raised = false;
        u.hp = 1.0;
        u.cast = None;
        u.statuses.clear();
        self.alive_units.insert(id);
        // Death took everything off; what the sheet itself gives (gear,
        // class and creature passives) comes back with life.
        self.apply_passives(id);
        self.refresh_pet_boon(id);
        self.units[id].hp = (self.max_hp(id) * hp_share.clamp(0.01, 1.0)).max(1.0);
        self.emit(|_| FightEvent::Revived { unit: id });
    }

    /// Dead without a fight: a saved world puts back the mobs that were
    /// dead when it was saved. No events (nothing happened in this fight).
    pub fn lay_dead(&mut self, id: UnitId) {
        self.disengage(id);
        self.mark_dead(id);
    }

    /// Parks a dematerialized unit slot in the free pool: lays it dead and
    /// replaces its sheet and transient maps with minimal empty placeholders
    /// so sleeping slots retain negligible RAM.
    pub fn park_unit(&mut self, id: UnitId) {
        self.forget_slot(id);
        self.disengage(id);
        self.park_out_of_sight(id);
    }

    /// As [`Fight::park_unit`], on a guest's copy: the unit lives on in the
    /// host's world, so what others have to do with it (a wound it left, a
    /// target it is) stays as the host said.
    pub fn park_out_of_sight(&mut self, id: UnitId) {
        self.drop_out(id, false);
        self.mark_dead(id);
        self.combat_refs.remove(&id);
        self.alive_units.remove(&id);
        self.units[id] = Unit::parked();
    }

    /// Nobody keeps pointing at slot `id`, which soon belongs to another
    /// unit: a wound it left would be that stranger's doing, and a cast or a
    /// selection aimed at it would jump across the world.
    fn forget_slot(&mut self, id: UnitId) {
        let others: Vec<UnitId> = self.alive_units.iter().copied().filter(|o| *o != id).collect();
        for o in others {
            while let Some(i) = self.units[o].statuses.iter().position(|s| s.source == id) {
                let gone = self.units[o].statuses.remove(i);
                self.emit(|_| FightEvent::StatusOff {
                    unit: o,
                    status: gone.def.id.clone(),
                });
            }
            if self.units[o].cast.as_ref().is_some_and(|c| c.target == id) {
                self.end_cast(o, CastStop::TargetDead);
            }
            if self.units[o].target == Some(id) {
                self.units[o].target = None;
            }
        }
    }

    /// Which life of slot `id` this is: 0 for the unit first made there, one
    /// more each time [`Fight::recycle_unit`] gives the slot to another unit.
    /// A game server tells players to drop the old body when it changes.
    pub fn life(&self, id: UnitId) -> u32 {
        self.lives.get(id).copied().unwrap_or(0)
    }

    /// Reuses a parked unit slot as a fresh living unit with `sheet`, `side`
    /// and `pos`, re-applying its passives and emitting `FightEvent::Revived`.
    pub fn recycle_unit(&mut self, id: UnitId, sheet: Sheet, side: Side, pos: Pos) {
        if self.lives.len() <= id {
            self.lives.resize(id + 1, 0);
        }
        self.lives[id] = self.lives[id].wrapping_add(1);
        // On a host nobody aims at a parked slot. On a guest's copy someone in
        // sight may already be fighting the unit that now comes into it.
        self.drop_out(id, false);
        self.combat_refs.remove(&id);
        self.units[id] = Unit::fresh(sheet, side, pos, self.engage_new);
        if side == Side::Players && !self.player_units.contains(&id) {
            self.player_units.push(id);
        }
        self.alive_units.insert(id);
        self.apply_passives(id);
        self.emit(|_| FightEvent::Revived { unit: id });
    }

    /// Appends an already-parked empty slot (for co-op snapshot restoration
    /// when host unit indices have parked gaps in the free pool).
    pub fn add_parked_unit(&mut self) -> UnitId {
        let id = self.units.len();
        self.units.push(Unit::parked());
        id
    }

    // Keep a fallen foe's threat until the host awards kill credit. Its
    // summon, on the other hand, must leave combat immediately.
    fn mark_dead(&mut self, id: UnitId) {
        self.leave_quarrels(id);
        self.call_off(id);
        self.alive_units.remove(&id);
        self.fallen.remove(&id);
        self.unbind_pet(id);
        self.units[id].alive = false;
        self.release_pet(id);
        // A charmed mob dies as what it was: a mob (its corpse, its loot).
        if let Some(c) = self.units[id].charmed.take() {
            self.units[id].side = c.side;
            self.units[id].team = c.team;
            self.units[id].owner = None;
        }
        let u = &mut self.units[id];
        if u.controlled {
            u.swings = Swings::Off;
        }
        u.meditating = false;
        u.hp = 0.0;
        u.statuses.clear();
        self.end_cast(id, CastStop::Death);
    }

    /// Walls at `lo` and `hi`: nobody moves past them (a room; kiting has an end).
    pub fn set_bounds(&mut self, lo: f32, hi: f32) {
        self.bounds = Some((lo.min(hi), lo.max(hi)));
    }

    fn clamp_positions(&mut self) {
        if let Some((lo, hi)) = self.bounds {
            for &id in &self.alive_units {
                self.units[id].pos[0] = self.units[id].pos[0].clamp(lo, hi);
            }
        }
    }

    /// Keep a readable log of everything that happens (slow; for one fight).
    pub fn enable_log(&mut self) {
        self.log = Some(Vec::new());
    }
    pub fn log(&self) -> &[String] {
        self.log.as_deref().unwrap_or(&[])
    }
    pub fn time(&self) -> f32 {
        self.t
    }
    /// Seconds of one step.
    pub fn dt(&self) -> f32 {
        self.dt
    }
    /// Seconds left on status `id` on `unit` (`None`: it does not have it).
    pub fn status_remaining(&self, unit: UnitId, id: &str) -> Option<f32> {
        self.units[unit]
            .statuses
            .iter()
            .find(|s| s.def.id == id)
            .map(|s| s.ends - self.t)
    }

    pub fn unit(&self, id: UnitId) -> &Unit {
        &self.units[id]
    }
    pub fn units(&self) -> &[Unit] {
        &self.units
    }
    /// Anyone is in combat.
    pub fn engaged(&self) -> bool {
        self.alive_units.iter().any(|&id| self.units[id].engaged)
            || self.player_units.iter().any(|&id| self.units[id].engaged)
    }

    fn say(&mut self, msg: impl FnOnce() -> String) {
        if let Some(l) = &mut self.log {
            l.push(format!("{:7.2}  {}", self.t, msg()));
        }
    }

    /// A unit at `x` on the simulator's line.
    pub fn add_unit(&mut self, sheet: Sheet, side: Side, x: f32) -> UnitId {
        self.add_unit_at(sheet, side, [x, 0.0, 0.0])
    }

    /// A unit at a place in the fight's space.
    pub fn add_unit_at(&mut self, sheet: Sheet, side: Side, pos: Pos) -> UnitId {
        let id = self.units.len();
        self.units.push(Unit::fresh(sheet, side, pos, self.engage_new));
        if side == Side::Players {
            self.player_units.push(id);
        }
        self.alive_units.insert(id);
        // Passives (item aspects, augments) are toggles the unit puts on itself
        // through the one effects seam.
        self.apply_passives(id);
        id
    }

    /// Swaps a unit's sheet (a player equips or takes off gear): health and pools keep
    /// their share of the new maximum, the old sheet's passives (item aspects) come off and
    /// the new ones go on through the effects seam. Nothing else about the unit changes.
    pub fn set_sheet(&mut self, id: UnitId, sheet: Sheet) {
        let hp_share = if self.max_hp(id) > 0.0 {
            self.units[id].hp / self.max_hp(id)
        } else {
            1.0
        };
        let shares: Vec<(Resource, f32)> = self.units[id]
            .pools
            .keys()
            .map(|r| {
                let m = self.pool_max(id, *r);
                (
                    *r,
                    if m > 0.0 {
                        self.units[id].pool(*r) / m
                    } else {
                        0.0
                    },
                )
            })
            .collect();
        let old: Vec<String> = self.units[id]
            .sheet
            .passives
            .iter()
            .map(|p| p.id.clone())
            .collect();
        self.units[id].statuses.retain(|s| !old.contains(&s.def.id));
        // A toggle of an ability the new sheet no longer has (an on/off power
        // taken off the bar) comes off with it.
        let toggles = |sh: &Sheet| -> Vec<String> {
            sh.abilities
                .iter()
                .flat_map(|a| a.effects.statuses.iter())
                .filter(|s| s.toggle && s.on == Who::Caster)
                .map(|s| s.id.clone())
                .collect()
        };
        let kept = toggles(&sheet);
        let gone: Vec<String> = toggles(&self.units[id].sheet)
            .into_iter()
            .filter(|t| !kept.contains(t))
            .collect();
        self.units[id]
            .statuses
            .retain(|s| !gone.contains(&s.def.id));
        let current = &self.units[id].sheet;
        let refit = current.level != sheet.level
            || current.power != sheet.power
            || current.pet_boons != sheet.pet_boons;
        self.units[id].sheet = sheet;
        // Nobody goes on casting what they no longer know (a respec, a level
        // set): co-op guests know a cast only by the sheet it is on.
        let u = &self.units[id];
        if (u.cast.as_ref()).is_some_and(|c| !u.sheet.abilities.iter().any(|a| a.id == c.ability.id)) {
            self.end_cast(id, CastStop::Cancelled);
        }
        let mut pools = BTreeMap::new();
        for p in self.units[id].sheet.pools.clone() {
            let share = shares
                .iter()
                .find(|(r, _)| *r == p.resource)
                .map(|(_, v)| *v);
            pools.insert(p.resource, 0.0);
            let m = self.pool_max(id, p.resource);
            let v = match share {
                Some(v) => v * m,
                None if p.starts_full => m,
                None => 0.0,
            };
            pools.insert(p.resource, v);
        }
        self.units[id].pools = pools;
        self.apply_passives(id);
        let max = self.max_hp(id);
        if self.units[id].alive {
            self.units[id].hp = (hp_share * max).clamp(1.0, max);
        }
        self.end_orphaned_train(id);
        if refit {
            for p in self.pets_of(id).collect::<Vec<_>>() {
                // A charmed mob came from no template: it keeps its own sheet.
                if let Some(kind) = self.units[p].pet_kind() {
                    let sheet = self.summon_sheet(id, kind).expect("existing summon");
                    self.set_sheet(p, sheet);
                }
            }
            self.refresh_pet_boon(id);
        }
    }

    /// Selection can also mean inspecting an ally. Only a living foe is an
    /// attack target, even when the selection changes during a swing.
    fn selected_foe(&self, unit: UnitId) -> Option<UnitId> {
        self.foe_target(unit, self.units[unit].target)
    }

    fn foe_target(&self, unit: UnitId, target: Option<UnitId>) -> Option<UnitId> {
        target.filter(|&t| self.can_target_foe(unit, t))
    }

    /// The common hostile recipient check. Range, cover and shape belong to
    /// the delivery. Being unnoticed protects the recipient, not the attacker.
    fn can_target_foe(&self, user: UnitId, target: UnitId) -> bool {
        self.units.get(target).is_some_and(|u| u.alive)
            && self.foes(user, target)
            && !self.unnoticed(target)
            && !self.transit_blocks(user, target)
    }

    /// A summon chooses through its orders alone, even when hit or taunted.
    pub fn set_target(&mut self, unit: UnitId, target: UnitId) {
        if self.units[unit].owner.is_none() {
            self.units[unit].target = Some(target);
            if self.units[unit].side == Side::Mobs {
                self.combat_refs.insert(unit);
            }
        }
    }

    /// Clearing a selection leaves the summon's own orders intact.
    pub fn clear_target(&mut self, unit: UnitId) {
        if self.units[unit].owner.is_none() {
            self.units[unit].target = None;
        }
    }

    /// Starts combat: mobs notice whoever targeted them.
    pub fn engage(&mut self) {
        self.engage_new = true;
        for u in &mut self.units {
            u.enter_combat();
        }
        let n = self.units.len();
        for m in 0..n {
            if self.units[m].side != Side::Mobs {
                continue;
            }
            for p in 0..n {
                if self.units[p].side == Side::Players
                    && self.units[p].target == Some(m)
                    && self.units[p].owner.is_none()
                {
                    self.record_threat(m, p, ThreatChange::Add(1.0));
                    self.units[m].target = Some(p);
                }
            }
        }
    }

    /// Refills health and every pool (a rest before the pull). Statuses and pets stay.
    pub fn rest_to_full(&mut self, id: UnitId) {
        self.units[id].hp = self.max_hp(id);
        let pools: Vec<Resource> = self.units[id].pools.keys().copied().collect();
        for r in pools {
            let full = self.units[id]
                .sheet
                .pools
                .iter()
                .find(|p| p.resource == r)
                .is_some_and(|p| p.starts_full);
            let v = if full { self.pool_max(id, r) } else { 0.0 };
            self.units[id].pools.insert(r, v);
        }
    }

    /// Fills health and the pools that start full (mana, endurance); counted
    /// pools that build up in a fight (zeal) keep what they have. A level-up.
    pub fn refill(&mut self, id: UnitId) {
        self.refill_to(id, 1.0);
    }

    /// Like [`Fight::refill`], to `share` (0..1) of full: a cheat for
    /// trying recovery from low.
    pub fn refill_to(&mut self, id: UnitId, share: f32) {
        if !self.units[id].alive {
            return;
        }
        let share = share.clamp(0.0, 1.0);
        self.units[id].hp = (self.max_hp(id) * share).max(1.0);
        let full: Vec<Resource> = self.units[id]
            .sheet
            .pools
            .iter()
            .filter(|p| p.starts_full)
            .map(|p| p.resource)
            .collect();
        for r in full {
            let m = self.pool_max(id, r);
            self.units[id].pools.insert(r, m * share);
        }
    }

    /// Every status on `id` ends at once (each says so): a clean start for
    /// the next try in a test (the ability sweep), never a game rule.
    pub fn clear_statuses(&mut self, id: UnitId) {
        let gone: Vec<String> = self.units[id]
            .statuses
            .drain(..)
            .map(|s| s.def.id.clone())
            .collect();
        self.end_orphaned_train(id);
        for status in gone {
            self.emit(|_| FightEvent::StatusOff { unit: id, status });
        }
    }

    /// Every cooldown of `id` is over: a test (the ability sweep, the cheat menu).
    pub fn clear_cooldowns(&mut self, id: UnitId) {
        self.units[id].ready_at.clear();
    }

    /// `mob` holds `v` threat on `who` (a test: the ability sweep gives a
    /// threat drop something to drop).
    pub fn set_threat(&mut self, mob: UnitId, who: UnitId, v: f32) {
        self.record_threat(mob, who, ThreatChange::Set(v));
    }

    /// Sets one of `id`'s pools to `v`, within 0 and its maximum: a test
    /// (the ability sweep fills a counted pool to what an ability costs).
    pub fn set_pool(&mut self, id: UnitId, r: Resource, v: f32) {
        if self.units[id].pools.contains_key(&r) {
            let v = v.clamp(0.0, self.pool_max(id, r));
            self.units[id].pools.insert(r, v);
        }
    }

    /// The most `id`'s pool `r` holds (health for `Resource::Hp`).
    pub fn pool_limit(&self, id: UnitId, r: Resource) -> f32 {
        self.pool_max(id, r)
    }

    fn has_upkeep(&self, id: UnitId) -> bool {
        self.units[id].statuses.iter().any(|s| s.def.upkeep.is_some())
            || self.pets_of(id).next().is_some()
    }

    /// Duel forecast, off the play thread. Assume current modifiers, no
    /// campfire and no new actions. A song or pet can turn recovery into
    /// drain, so replay the real upkeep and eviction rules for up to 10 min.
    pub fn rest_seconds(&self, id: UnitId) -> f32 {
        let u = &self.units[id];
        if self.has_upkeep(id) {
            let mut rest = Fight::new(self.rules, 0, self.dt);
            // Status modifiers can refer to other combatants by index.
            rest.difficulty = self.difficulty;
            rest.units = self.units.clone();
            rest.disengage(id);
            let mut elapsed = 0.;
            while rest.has_upkeep(id) {
                elapsed += self.dt;
                if rest.regen(id) {
                    return elapsed;
                }
                // A perfectly balanced drain can hold the bar below full.
                if elapsed >= 600. || self.dt <= 0. {
                    return elapsed;
                }
            }
            return elapsed + rest.rest_seconds(id);
        }
        let recovery = self.recovery_factor(id);

        let max = self.max_hp(id);
        let hp_rate = rest_hp_pct(&self.rules.combat, u.meditating)
            * rest_hp_boost(|st| self.stat(id, st), u.meditating);
        let mut t = (max - u.hp).max(0.0) / (hp_rate * max * recovery).max(1e-6);
        for p in &u.sheet.pools {
            if p.starts_full {
                let m = self.pool_max(id, p.resource);
                let rp = self.regen_factor(id, p.upkeep.is_some());
                let rate = Recovery::new(p, m, rp, &self.rules.combat, None, u.meditating);
                t = t.max(rate.seconds_left(u.pool(p.resource), m));
            }
        }
        t
    }

    // -----------------------------------------------------------------------
    // Stats as they are now (sheet + statuses)
    // -----------------------------------------------------------------------

    /// What `id`'s statuses add to `stat` now (a test reads it: the
    /// ability sweep checks a status's mods took hold).
    pub fn status_stat(&self, id: UnitId, stat: Stat) -> f32 {
        self.stat(id, stat)
    }

    fn stat(&self, id: UnitId, stat: Stat) -> f32 {
        let mut v = 0.0;
        for s in &self.units[id].statuses {
            for m in &s.def.mods {
                if m.stat == stat {
                    let lv = self.units[s.source].sheet.level.max(1) as f32 - 1.0;
                    v += (m.value + m.per_level * lv) * s.stacks as f32;
                }
            }
        }
        v
    }

    pub fn max_hp(&self, id: UnitId) -> f32 {
        let u = &self.units[id];
        let from_attrs = self.attr_bonus(id, Derived::MaxHp).max(0.0);
        (u.sheet.max_hp + from_attrs) * (1.0 + self.stat(id, Stat::MaxHpPct)) * self.pet_power(id)
    }

    /// Losing a health buff can lower the ceiling. Never heal up to it.
    fn cap_hp(&mut self, id: UnitId) -> f32 {
        let max = self.max_hp(id);
        self.units[id].hp = self.units[id].hp.min(max);
        max
    }

    /// `id` heals no higher than `share` of its health, wherever it rests (whoever broke off a
    /// fight comes back with its wounds).
    pub fn keep_wounds(&mut self, id: UnitId, share: f32) {
        let most = self.max_hp(id) * share;
        self.units[id].hp = self.units[id].hp.min(most);
    }

    fn pool_max(&self, id: UnitId, r: Resource) -> f32 {
        if r == Resource::Hp {
            return self.max_hp(id);
        }
        self.units[id]
            .sheet
            .pool_max
            .get(&r)
            .copied()
            .unwrap_or(0.0)
    }

    /// True when the user holds every toggle status an on/off power
    /// (`Effects::switch`) puts on the user, so using it again turns it off.
    fn switch_is_on(&self, user: UnitId, fx: &Effects) -> bool {
        if !fx.switch {
            return false;
        }
        let mut own = fx
            .statuses
            .iter()
            .filter(|s| s.toggle && s.on == Who::Caster)
            .peekable();
        own.peek().is_some()
            && own.all(|s| self.units[user].statuses.iter().any(|h| h.def.id == s.id))
    }

    /// True when the unit carries `tag`: on its sheet, or as a status's id or tag.
    pub fn has_tag(&self, id: UnitId, tag: &str) -> bool {
        let u = &self.units[id];
        u.sheet.tags.iter().any(|t| t == tag)
            || u.statuses
                .iter()
                .any(|s| s.def.id == tag || s.def.tags.iter().any(|t| t == tag))
    }

    /// Unnoticed (Aggro Off: the cheat switch or `UNNOTICED_TAG`): the
    /// unit, or its owner.
    pub fn unnoticed(&self, id: UnitId) -> bool {
        let quiet = |u: UnitId| {
            self.journey_landing(u).is_some()
                || self.passages.covers(self.units[u].pos)
                || self.units[u].aggro_off
                || self.has_tag(u, UNNOTICED_TAG)
        };
        quiet(id) || self.units[id].owner.is_some_and(quiet)
    }

    /// The Aggro Off switch (a cheat for testing): mobs and animals do not
    /// notice the unit, never turn on it, and a mob it attacks does not
    /// fight back. Off again, everything is as before.
    pub fn set_aggro_off(&mut self, id: UnitId, on: bool) {
        self.units[id].aggro_off = on;
        if !on {
            return;
        }
        // Forget only this player and their summon. Disengaging a whole
        // boss here would also erase every other player's threat.
        let pets: Vec<_> = self.pets_of(id).collect();
        for mob in 0..self.units.len() {
            if !self.units[mob].alive || !self.foes(mob, id) {
                continue;
            }
            let mut lost = self.forget_opponent(mob, id);
            for &pet in &pets {
                lost |= self.forget_opponent(mob, pet);
            }
            if lost {
                if self.has_opponent(mob) {
                    self.choose_target(mob);
                } else {
                    self.disengage(mob);
                }
            }
        }
    }

    /// Whether the Aggro Off switch is on (not the tag).
    pub fn aggro_off(&self, id: UnitId) -> bool {
        self.units[id].aggro_off
    }

    /// God mode (a cheat for testing): the unit takes no damage at all.
    pub fn set_unhurt(&mut self, id: UnitId, on: bool) {
        self.units[id].unhurt = on;
    }

    pub fn unhurt(&self, id: UnitId) -> bool {
        self.units[id].unhurt
    }

    fn has_cc(&self, id: UnitId, cc: Cc) -> bool {
        self.units[id].statuses.iter().any(|s| s.def.cc == Some(cc))
    }

    /// Cannot act at all (stunned, mezzed or feared).
    fn disabled(&self, id: UnitId) -> bool {
        self.has_cc(id, Cc::Stun) || self.has_cc(id, Cc::Mez) || self.has_cc(id, Cc::Fear)
    }

    fn can_move(&self, id: UnitId) -> bool {
        !(self.has_cc(id, Cc::Stun) || self.has_cc(id, Cc::Mez) || self.has_cc(id, Cc::Root))
    }

    /// Voluntary movement, whether following an owner or closing on a foe.
    pub fn can_follow(&self, id: UnitId) -> bool {
        let u = &self.units[id];
        u.alive
            && !u.orders.staying()
            && self.can_move(id)
            && !self.has_cc(id, Cc::Fear)
            && u.cast.as_ref().is_none_or(|c| c.ability.cast_while_moving)
    }

    /// A mount competes with movement buffs, then snares slow both.
    pub fn riding_multiplier(&self, id: UnitId, bonus: f32) -> f32 {
        let (mut buff, mut snare) = (0.0, 0.0);
        for s in &self.units[id].statuses {
            for m in &s.def.mods {
                if m.stat == Stat::MoveSpeedPct {
                    let lv = self.units[s.source].sheet.level.max(1) as f32 - 1.0;
                    let delta = (m.value + m.per_level * lv) * s.stacks as f32;
                    buff += delta.max(0.0);
                    snare += delta.min(0.0);
                }
            }
        }
        self.rules.world.speed_mult(buff, bonus, snare)
    }

    /// Roll only on a damaging hit to a rider, using the fight's replayable RNG.
    pub fn thrown_from_mount(&mut self, unit: UnitId, resistance: f32) -> bool {
        let d = &self.rules.world.mounts.dismount;
        if !self.rng.chance(d.on_hit_chance * (1.0 - resistance)) {
            return false;
        }
        self.give_status(
            unit,
            &StatusDef {
                id: "thrown".into(),
                duration: d.daze_s,
                cc: Some(Cc::Stun),
                on: Who::Caster,
                toggle: false,
                tags: vec![],
                mods: vec![],
                periodic: None,
                absorb: None,
                upkeep: None,
                procs: vec![],
                group: None,
                max_stacks: 1,
                break_chance_on_hit: 0.0,
                charm_break_mult: 1.0,
                resist: None,
                unresistable: true,
                form: None,
                pastime: None,
            },
        );
        true
    }

    /// How fast the unit runs now (m/s; slows and haste included).
    pub fn speed(&self, id: UnitId) -> f32 {
        (self.own_speed(id) * (1.0 + self.stat(id, Stat::MoveSpeedPct))).max(0.0)
    }

    /// Haste now: buffs, plus DEX buffs, plus (cast speed) the sheet's own. The sheet's
    /// attack speed is already in its weapon delay.
    fn haste(&self, id: UnitId, stat: Stat) -> f32 {
        let c = &self.rules.combat;
        let base = if stat == Stat::SpellHaste {
            self.units[id].sheet.spell_haste
        } else {
            0.0
        };
        (base + self.attr_bonus(id, Derived::Haste) + self.stat(id, stat))
            .clamp(-c.slow_cap, c.haste_cap)
    }

    pub fn distance(&self, a: UnitId, b: UnitId) -> f32 {
        self.space_distance(self.units[a].pos, self.units[b].pos)
    }

    /// How much farther than a person's the body of `id` reaches from its
    /// middle (m, 0 at first): reach counts from there ([`Self::gap`]).
    pub fn set_bulk(&mut self, id: UnitId, bulk_m: f32) {
        self.units[id].bulk_m = bulk_m;
    }

    /// The way from `a` to `b` as blows and spells measure it: between two
    /// people from middle to middle, and less by whatever a bigger body fills
    /// of it. One stands before a dragon's claws, never under its belly.
    pub fn gap(&self, a: UnitId, b: UnitId) -> f32 {
        (self.distance(a, b) - self.bulks(a, b)).max(0.0)
    }

    /// Whether `id` has `foe` where it wants it: in sight, within its arms' reach or at
    /// the distance it keeps.
    pub fn in_range(&self, id: UnitId, foe: UnitId) -> bool {
        let near = self.gap(id, foe) <= self.arms(id).reach
            || self.distance(id, foe) <= self.units[id].sheet.behaviour.preferred_range;
        near && self.sees(id, foe)
    }

    fn bulks(&self, a: UnitId, b: UnitId) -> f32 {
        self.units[a].bulk_m + self.units[b].bulk_m
    }

    /// Whether `a` sees `b` (always on the line).
    pub fn sees(&self, a: UnitId, b: UnitId) -> bool {
        self.space_sees(self.units[a].pos, self.units[b].pos)
    }

    fn space_distance(&self, a: Pos, b: Pos) -> f32 {
        match &self.space {
            None => (a[0] - b[0]).abs(),
            Some(s) => s.distance(a, b),
        }
    }

    fn space_sees(&self, a: Pos, b: Pos) -> bool {
        if self.passages.blocks(a, b) {
            return false;
        }
        self.space.as_ref().is_none_or(|s| s.sees(a, b))
    }

    /// Where those wait who cannot follow somebody up the walls
    /// ([`Space::foot_of_the_walls`]).
    pub fn foot_of_the_walls(&self, feet: Pos) -> Option<Pos> {
        self.space.as_ref()?.foot_of_the_walls(feet)
    }

    /// [`Space::along_the_walls`].
    pub fn along_the_walls(&self, feet: Pos, yaw_deg: f32, metres: f32) -> Option<(Pos, Pos, f32)> {
        self.space.as_ref()?.along_the_walls(feet, yaw_deg, metres)
    }

    /// Whether a unit stands in lava.
    pub fn in_lava(&self, id: UnitId) -> bool {
        self.space
            .as_ref()
            .is_some_and(|s| s.in_lava(self.units[id].pos))
    }

    /// The direction from `a` to `b` over the ground (x and z), unit length;
    /// along +x when they stand on the same spot.
    fn toward(&self, a: UnitId, b: UnitId) -> Pos {
        let (pa, pb) = (self.units[a].pos, self.units[b].pos);
        let (dx, dz) = (pb[0] - pa[0], pb[2] - pa[2]);
        if dz == 0.0 {
            // The line: exactly ±1, as the simulator always had.
            return [if dx == 0.0 { 1.0 } else { dx.signum() }, 0.0, 0.0];
        }
        let l = (dx * dx + dz * dz).sqrt();
        [dx / l, 0.0, dz / l]
    }

    fn shift(&mut self, id: UnitId, dir: Pos, by: f32) {
        let u = &mut self.units[id];
        let p = &mut u.pos;
        p[0] += dir[0] * by;
        p[2] += dir[2] * by;
        if u.owner.is_some() {
            if let Some(space) = &self.space {
                // In water it keeps its depth (`pet_dives` changes it).
                let water = space.depths(*p, PET_TALL_M);
                p[1] = p[1].clamp(water.ground, water.float);
            }
        }
    }

    fn attack_power(&self, id: UnitId) -> f32 {
        self.units[id].sheet.attack_power
            + self.attr_bonus(id, Derived::AttackPower)
            + self.attr_bonus(id, Derived::FinesseAttackPower)
            + self.stat(id, Stat::AttackPower)
    }

    fn spell_power(&self, id: UnitId) -> f32 {
        self.units[id].sheet.spell_power
            + self.attr_bonus(id, Derived::SpellPower)
            + self.stat(id, Stat::SpellPower)
    }

    /// What buffs and debuffs on attributes add to `d` right now, through the
    /// unit's own attribute rates (mobs and pets have none).
    fn attr_bonus(&self, id: UnitId, d: Derived) -> f32 {
        self.units[id]
            .sheet
            .attr_rates
            .iter()
            .filter(|(_, g, _)| *g == d)
            .map(|(a, _, r)| self.stat(id, Stat::Attr(*a)) * r)
            .sum()
    }

    /// One average weapon hit, attack power and weapon skill included, before multipliers.
    pub fn avg_weapon_hit(&self, id: UnitId) -> f32 {
        let a = self.arms(id);
        (a.dps + self.attack_power(id) / self.rules.combat.ap_per_dps) * a.delay * a.skill
    }

    /// The weapons `id` fights with right now: a bow class's close arms at
    /// close quarters ([`Fight::fights_close`]), else its sheet's weapon.
    fn arms(&self, id: UnitId) -> Arms {
        let u = &self.units[id];
        match u.sheet.close.as_ref().filter(|_| u.close) {
            Some(c) => Arms {
                dps: c.weapon_dps,
                delay: c.delay,
                dtype: c.weapon_type,
                magic: c.magic_weapon,
                skill: c.skill_mult,
                reach: u.sheet.reach,
            },
            None => Arms {
                dps: u.sheet.weapon_dps,
                delay: u.sheet.delay,
                dtype: u.sheet.weapon_type,
                magic: u.sheet.magic_weapon,
                skill: u.sheet.weapon_skill,
                reach: if u.sheet.ranged_weapon {
                    BOW_REACH_M
                } else {
                    u.sheet.reach
                },
            },
        }
    }

    /// True while a bow class fights its foe with its close arms (the
    /// Ranger's blades): from when the foe comes within `within` metres
    /// until it is `CLOSE_SLACK_M` beyond, or the bow is used again.
    pub fn fights_close(&self, id: UnitId) -> bool {
        self.units[id].close
    }

    /// Draws a bow class's close arms when its foe comes near and puts them
    /// away when it is clear again; a bow being drawn keeps the bow.
    fn update_close(&mut self, id: UnitId) {
        let Some(within) = self.units[id].sheet.close.as_ref().map(|c| c.within) else {
            return;
        };
        let drawing = (self.units[id].cast.as_ref()).is_some_and(|c| c.ability.min_range > 0.0);
        let d = self.selected_foe(id).map(|t| self.gap(id, t));
        let close = &mut self.units[id].close;
        *close = match d {
            None => false,
            Some(d) if *close => d <= within + CLOSE_SLACK_M,
            Some(d) => d <= within && !drawing,
        };
    }

    /// What `a` comes to for `user` on `receiver` right now, before the
    /// rolls, the receiver's defences and the level difference: the base a
    /// blow or a heal is made from (a test checks a hit against it).
    pub fn foresee(&self, user: UnitId, receiver: UnitId, a: &Amount, heal: bool) -> f32 {
        self.amount(user, receiver, a, heal)
    }

    /// The level difference's factor on `att`'s damage to `def` (1 for friends).
    pub fn level_factor(&self, att: UnitId, def: UnitId) -> f32 {
        self.level_mult(att, def)
    }

    fn amount(&self, user: UnitId, receiver: UnitId, a: &Amount, heal: bool) -> f32 {
        let power = if heal {
            self.spell_power(user) + self.stat(user, Stat::HealingPower)
        } else {
            self.spell_power(user)
        };
        let receiver_hp = if a.max_hp_pct != 0.0 {
            self.max_hp(receiver)
        } else {
            0.0
        };
        crate::sheet::amount_value(
            &self.rules.combat,
            &self.units[user].sheet,
            self.avg_weapon_hit(user),
            power,
            receiver_hp,
            a,
            heal,
        )
    }

    fn land_chance(&self, user: UnitId, target: UnitId, channel: Option<ResistChannel>) -> f32 {
        let c = &self.rules.combat;
        let ul = self.units[user].sheet.level as f32;
        let tl = self.units[target].sheet.level as f32;
        let a = (ul - tl).clamp(-8.0, 8.0);
        let r = channel
            .map(|ch| self.resist(target, ch))
            .unwrap_or(0.0)
            .max(0.0);
        let player_level = if self.units[user].side == Side::Players {
            ul
        } else {
            tl
        };
        // Soften only the level swing. Even against a target with no resistance,
        // the advantage was at most six points before taking the level share.
        let penalty = r / (r + c.land_c + c.land_l * player_level);
        let chance = |gap: f32| {
            (c.land_base + c.land_per_level * gap - penalty).clamp(c.land_min, c.land_max)
        };
        let even = chance(0.0);
        even + c.land_level_share * (chance(a) - even)
    }

    fn resist(&self, id: UnitId, ch: ResistChannel) -> f32 {
        self.units[id].sheet.resist.get(&ch).copied().unwrap_or(0.0)
            + self.attr_bonus(id, Derived::ResistAll)
            + self.stat(id, Stat::Resist(ch))
            + self.stat(id, Stat::ResistAll)
    }

    /// Defender level minus attacker level, with Heroic Over-Power counted
    /// as extra levels on the player's side.
    fn eff_delta(&self, att: UnitId, def: UnitId) -> f32 {
        let a = &self.units[att].sheet;
        let d = &self.units[def].sheet;
        (d.level as f32 + d.over_power) - (a.level as f32 + a.over_power)
    }

    fn hit_chance(&self, att: UnitId, def: UnitId) -> f32 {
        self.rules.delta_lerp(self.eff_delta(att, def), |r| r.hit)
    }

    fn level_mult(&self, att: UnitId, def: UnitId) -> f32 {
        let a = &self.units[att];
        let d = &self.units[def];
        if a.side == d.side {
            // Friends, or two mobs at war: no level difference counts.
            return 1.0;
        }
        let diff = self.eff_delta(att, def);
        if a.side == Side::Players {
            self.rules.delta_lerp(diff, |r| r.player_damage)
        } else {
            self.rules.delta_lerp(-diff, |r| r.mob_damage)
        }
    }

    // -----------------------------------------------------------------------
    // Conditions
    // -----------------------------------------------------------------------

    pub fn check(&self, user: UnitId, target: Option<UnitId>, cond: &Condition) -> bool {
        let u = &self.units[user];
        let hp_pct = |id: UnitId| self.units[id].hp / self.max_hp(id);
        let pool_pct = |r: Resource| {
            let m = self.pool_max(user, r);
            if m <= 0.0 {
                0.0
            } else if r == Resource::Hp {
                u.hp / m
            } else {
                u.pool(r) / m
            }
        };
        match cond {
            Condition::TargetHpBelow { pct } => target.is_some_and(|t| hp_pct(t) < *pct),
            Condition::TargetHpAbove { pct } => target.is_some_and(|t| hp_pct(t) > *pct),
            Condition::SelfHpBelow { pct } => hp_pct(user) < *pct,
            Condition::SelfHpAbove { pct } => hp_pct(user) > *pct,
            Condition::SelfResourceAtLeast { resource, amount } => {
                u.pool(*resource) >= *amount - 1e-4
            }
            Condition::SelfResourcePctBelow { resource, pct } => pool_pct(*resource) < *pct,
            Condition::SelfResourcePctAbove { resource, pct } => pool_pct(*resource) > *pct,
            Condition::TargetHas { tag } => target.is_some_and(|t| self.has_tag(t, tag)),
            Condition::TargetLacks { tag } => target.is_some_and(|t| !self.has_tag(t, tag)),
            Condition::SelfHas { tag } => self.has_tag(user, tag),
            Condition::SelfLacks { tag } => !self.has_tag(user, tag),
            Condition::DistanceAbove { m } => target.is_some_and(|t| self.distance(user, t) > *m),
            Condition::DistanceBelow { m } => target.is_some_and(|t| self.distance(user, t) < *m),
            Condition::PetPresent => self.pet_of(user).is_some(),
            Condition::PetAbsent => self.pet_of(user).is_none(),
            Condition::PetHpBelow { pct } => self.cared_pet(user).is_some_and(|p| hp_pct(p) < *pct),
            Condition::PetLacks { tag } => self.cared_pet(user).is_some_and(|p| !self.has_tag(p, tag)),
            Condition::Recent { event, within } => u
                .events
                .get(&ev_key(*event))
                .is_some_and(|t| self.t - t <= *within),
            Condition::TargetLacksSoon { tag, s } => target.is_some_and(|t| {
                let v = &self.units[t];
                !v.sheet.tags.iter().any(|x| x == tag)
                    && !v.statuses.iter().any(|st| {
                        (st.def.id == *tag || st.def.tags.iter().any(|x| x == tag))
                            && st.ends - self.t > *s
                    })
            }),
            Condition::TargetCasting => target.is_some_and(|t| self.units[t].cast.is_some()),
            Condition::TargetCastEndsWithin { s } => target.is_some_and(|t| {
                self.units[t].cast.as_ref().is_some_and(|c| c.ends - self.t <= *s)
            }),
            Condition::TargetLooksAway => {
                target.is_some_and(|t| self.units[t].target != Some(user))
            }
            Condition::HasAggro => target.is_some_and(|t| self.units[t].target == Some(user)),
            Condition::InCombat => u.engaged,
            Condition::OutOfCombat => !u.engaged,
            Condition::Charmed => u.charmed(),
            Condition::Uncharmed => !u.charmed(),
            Condition::FriendHurt { pct } => self.most_hurt_friend(user).is_some_and(|(_, left)| left < *pct),
            Condition::Alone => self.alone(user),
            Condition::NotAlone => !self.alone(user),
            Condition::AlarmUp => u.alarmed,
            Condition::AlarmDown => !u.alarmed,
            Condition::FriendFallen { m } => self.fallen_friend(user, *m).is_some(),
            Condition::TargetFaces => target.is_some_and(|t| self.looks_toward(t, user)),
            Condition::TargetTurnsBack => target.is_some_and(|t| self.turns_back(t, user)),
            Condition::TargetHasFriend { m } => target.is_some_and(|t| self.friend_in_fight(t, *m).is_some()),
            Condition::Any { of } => of.iter().any(|c| self.check(user, target, c)),
            Condition::All { of } => of.iter().all(|c| self.check(user, target, c)),
        }
    }

    // -----------------------------------------------------------------------
    // The seam: using an ability
    // -----------------------------------------------------------------------

    /// Preview the same combat checks as a cast, in sheet order.
    pub fn ability_states(
        &self,
        user: UnitId,
    ) -> impl Iterator<Item = (&Ability, AbilityState)> + '_ {
        self.ability_states_on(user, self.units[user].target)
    }

    /// A guest can consider a new selection without mutating its mirror.
    /// Only the one non-self target can need a sight trace, at most once.
    pub fn ability_states_on(
        &self,
        user: UnitId,
        target: Option<UnitId>,
    ) -> impl Iterator<Item = (&Ability, AbilityState)> + '_ {
        let mut visible = None;
        self.units[user].sheet.abilities.iter().map(move |a| {
            let recipient = self.can_use(user, a, target, &mut visible).ok();
            let state = AbilityState {
                recipient,
                usable: recipient.is_some(),
                active: self.switch_is_on(user, &a.effects),
                requires_pet: a.requires_pet(),
            };
            (a.as_ref(), state)
        })
    }

    /// Uses `ability` (by id) from `user`'s kit on `target` (ignored for
    /// self-targeted abilities). The ONLY way an ability is used.
    pub fn use_ability(
        &mut self,
        user: UnitId,
        ability: &str,
        target: Option<UnitId>,
    ) -> Result<Used, Refused> {
        let ab = self.units[user].ability(ability).cloned().ok_or(Refused::Unknown)?;
        let target = self.can_use(user, &ab, target, &mut None)?;
        self.units[user].meditating = false;
        if ab.min_range > 0.0 {
            // Taking up the bow again: the blades go away.
            self.units[user].close = false;
        }
        self.units[user]
            .metrics
            .uses
            .entry(ab.id.clone())
            .and_modify(|n| *n += 1)
            .or_insert(1);
        let cast = ab.cast / (1.0 + self.haste(user, Stat::SpellHaste));
        if cast > 0.0 {
            self.units[user].cast = Some(Cast {
                ability: ab.clone(),
                target,
                ends: self.t + cast,
                started: self.t,
            });
            let name = ab.name.clone();
            let who = self.units[user].sheet.name.clone();
            self.say(|| format!("{who} begins casting {name}"));
            let ability = ab.id.clone();
            self.emit(|_| FightEvent::CastStarted {
                unit: user,
                ability,
                target,
                seconds: cast,
            });
            return Ok(Used::Casting);
        }
        // Instant actions land now. One release occupies the hands briefly.
        // Toggling off is free and does not start another action.
        if self.units[user].uses_reserves() && !self.switch_is_on(user, &ab.effects) {
            self.units[user].locked_until = self.t + self.rules.combat.flow.instant_s;
        }
        let before = self.events.is_some().then(|| self.status_sets());
        self.finish(user, &ab, target);
        if let Some(before) = before {
            self.statuses_gone(before);
        }
        Ok(Used::Instant)
    }

    fn cast_range(&self, user: UnitId, ab: &Ability) -> f32 {
        if ab.range > 0.0 {
            ab.range
        } else {
            self.units[user].sheet.reach
        }
    }

    fn within_pulse(&self, user: UnitId, target: UnitId, area: &Aoe) -> bool {
        same_floor(self.units[user].pos, self.units[target].pos)
            && self.distance(user, target) <= area.radius
    }

    fn can_use(
        &self,
        user: UnitId,
        ab: &Ability,
        target: Option<UnitId>,
        visible: &mut Option<bool>,
    ) -> Result<UnitId, Refused> {
        let u = &self.units[user];
        let target = match ab.target {
            TargetKind::Caster => user,
            TargetKind::Ally => {
                let picked = target.or(u.target);
                if picked.is_some_and(|t| t >= self.units.len()) {
                    return Err(Refused::NoTarget);
                }
                match picked.filter(|&t| self.friends(user, t)) {
                    Some(t) if t == user || self.units[t].alive => t,
                    Some(_) => return Err(Refused::NoTarget),
                    None if ab.pet_first => self.cared_pet(user).unwrap_or(user),
                    None => user,
                }
            }
            TargetKind::Enemy => self
                .foe_target(user, target.or(u.target))
                .ok_or(Refused::NoTarget)?,
        };
        if self.transit_blocks(user, target) {
            return Err(Refused::NoTarget);
        }
        // The simulator's line (no space) cannot carry these out; the world can.
        if let (Some(why), None) = (&ab.sim_unsupported, &self.space) {
            return Err(Refused::Unsupported(why.clone()));
        }
        if !u.alive {
            return Err(Refused::Dead);
        }
        if u.cast.is_some() {
            return Err(Refused::Busy);
        }
        if self.disabled(user) {
            return Err(Refused::Disabled);
        }
        if ab.spell && self.has_cc(user, Cc::Silence) {
            return Err(Refused::Silenced);
        }
        // A form can forbid casting without trapping its owner inside it.
        let off = self.switch_is_on(user, &ab.effects);
        let forms = &self.rules.combat.forms;
        if ab.spell
            && !off
            && self.has_tag(user, &forms.no_spells_tag)
            && !forms.spells_allowed.iter().any(|s| s == &ab.id)
        {
            return Err(Refused::Form);
        }
        if u.ready_at.get(&ab.id).is_some_and(|t| *t > self.t + 1e-4) {
            return Err(Refused::Cooldown);
        }
        if u.locked_until > self.t + 1e-4 {
            return Err(Refused::Busy);
        }
        for r in &ab.requires {
            if !self.check(user, Some(target), r) {
                return Err(match r {
                    Condition::PetPresent => Refused::NoPet,
                    _ => Refused::Requirement,
                });
            }
        }
        if !self.can_pay(user, ab) {
            return Err(Refused::Cost);
        }
        if target != user {
            let in_range = match ab.caster_pulse() {
                Some(area) => self.within_pulse(user, target, area),
                None => self.gap(user, target) <= self.cast_range(user, ab) + 0.05,
            };
            if !in_range {
                return Err(Refused::Range);
            }
            if ab.min_range > 0.0 && self.gap(user, target) < ab.min_range - 0.05 {
                return Err(Refused::TooClose);
            }
            if !*visible.get_or_insert_with(|| self.sees(user, target)) {
                return Err(Refused::Sight);
            }
        }
        Ok(target)
    }

    /// Every pool holds what `ab` costs now. Turning a power off costs nothing.
    fn can_pay(&self, user: UnitId, ab: &Ability) -> bool {
        self.switch_is_on(user, &ab.effects)
            || ab.costs.iter().all(|c| {
                self.cost_value(user, ab, c) <= self.available(user, c.resource) + 1e-4
            })
    }

    fn cost_value(&self, user: UnitId, ab: &Ability, c: &Cost) -> f32 {
        let price = self
            .rules
            .combat
            .cost_at(ab, c, self.units[user].sheet.level);
        price.from_pool(self.pool_max(user, price.resource))
    }

    fn available(&self, user: UnitId, r: Resource) -> f32 {
        if r == Resource::Hp {
            self.units[user].hp - 1.0
        } else {
            self.units[user].pool(r)
        }
    }

    fn start_cooldown(&mut self, user: UnitId, ab: &Ability) {
        if ab.cooldown > 0.0 {
            self.units[user]
                .ready_at
                .insert(ab.id.clone(), self.t + ab.cooldown);
        }
    }

    /// Pays the costs, starts the cooldown and applies the effects.
    fn finish(&mut self, user: UnitId, ab: &Arc<Ability>, target: UnitId) {
        if self.transit_blocks(user, target) {
            return;
        }
        // Costs are paid when the ability lands (`finish_cast` checked them).
        // Turning a power off costs nothing.
        let off = self.switch_is_on(user, &ab.effects);
        let costs: &[Cost] = if off { &[] } else { &ab.costs };
        for c in costs {
            let v = self.cost_value(user, ab, c);
            *self.units[user]
                .metrics
                .spent
                .entry(format!("{:?}", c.resource))
                .or_insert(0.0) += v as f64;
            if c.resource == Resource::Hp {
                self.units[user].hp -= v;
            } else if let Some(p) = self.units[user].pools.get_mut(&c.resource) {
                *p -= v;
            }
        }
        self.start_cooldown(user, ab);
        let name = ab.name.clone();
        let who = self.units[user].sheet.name.clone();
        self.say(|| format!("{who} uses {name}"));
        let ability = ab.id.clone();
        self.emit(|f| FightEvent::Used {
            unit: user,
            ability,
            target,
            distance: f.distance(user, target),
        });
        let outer = if self.events.is_some() {
            self.cause.replace(Cause::Ability(ab.id.clone()))
        } else {
            None
        };
        let ctx = Ctx {
            spell: ab.spell,
            threat_mult: 1.0,
            depth: 0,
            periodic: false,
            auto: false,
        };
        if let Some(area) = ab.caster_pulse() {
            // The marked target triggered the cast. At release everyone
            // gets their own cover check, even if the mark has escaped.
            let cap = if area.targets == 0 {
                self.rules.combat.aoe.target_cap
            } else {
                area.targets
            };
            // Keep self statuses in the normal ability record for the
            // sheet, sounds and HUD. Apply them once, after all victims,
            // so earlier victims never amplify a blast for later ones.
            let mut wave = Arc::clone(ab);
            let mut caster = Effects::default();
            if ab.effects.statuses.iter().any(|s| s.on == Who::Caster) {
                let statuses = &mut Arc::make_mut(&mut wave).effects.statuses;
                (*statuses, caster.statuses) = std::mem::take(statuses)
                    .into_iter()
                    .partition(|s| s.on != Who::Caster);
            }
            let mut hits = 0;
            for id in 0..self.units.len() {
                if hits >= cap {
                    break;
                }
                let u = &self.units[id];
                if u.side == Side::Players
                    && u.owner.is_none()
                    && self.can_target_foe(user, id)
                    && self.within_pulse(user, id, area)
                    && self.sees(user, id)
                    && self.land_ability(user, &wave, id, ctx)
                {
                    hits += 1;
                }
            }
            if hits > 0 && !caster.statuses.is_empty() {
                self.apply_effects(user, user, &caster, ctx);
            }
        } else if let Some(area) = ab
            .aoe
            .as_ref()
            .filter(|_| self.units[user].side == Side::Players)
        {
            self.land_area(user, ab, target, &area.clone(), ctx);
        } else {
            self.land_ability(user, ab, target, ctx);
        }
        if ab.spell && !off {
            self.fire_procs(user, target, Trigger::OnCast, ctx);
        }
        if let Some(d) = &ab.effects.damage {
            self.kindle(user, self.units[target].pos, 0.0, d.dtype);
        }
        if self.events.is_some() {
            self.cause = outer;
        }
    }

    /// A player's area ability: the whole ability on its target, then its
    /// part for foes ([`area_part`]) on every other foe around the target
    /// (around the user when it targets the user), up to the cap. Only foes
    /// already in a fight are caught unless the area says `unengaged` (a
    /// calming spell), so a blast never pulls a camp nobody meant to fight.
    fn land_area(&mut self, user: UnitId, ab: &Ability, target: UnitId, area: &Aoe, ctx: Ctx) {
        let cap = if area.targets == 0 {
            self.rules.combat.aoe.target_cap
        } else {
            area.targets
        };
        // A knockback moves the first target. The wave still starts at the point of impact.
        let centre = self.units[target].pos;
        let mut hits = 0;
        if target == user {
            // Self-centred: only the user's own share lands on the user.
            self.land_part(user, ab, user, ctx, Part::Caster);
        } else if self.land_part(user, ab, target, ctx, Part::Whole) {
            hits += 1;
        }
        for id in 0..self.units.len() {
            if hits >= cap {
                break;
            }
            if id != target
                && self.caught(user, id, centre, area.radius)
                && (self.units[id].engaged || area.unengaged)
                && self.land_part(user, ab, id, ctx, Part::Area)
            {
                hits += 1;
            }
        }
    }

    /// Whether `id` is a foe `user` may hit that stands within `radius` metres of `centre`.
    fn caught(&self, user: UnitId, id: UnitId, centre: Pos, radius: f32) -> bool {
        let pos = self.units[id].pos;
        id != user
            && same_floor(centre, pos)
            && self.space_distance(centre, pos) <= radius
            && self.space_sees(centre, pos)
            && self.can_target_foe(user, id)
            && !self.spares(user, id)
    }

    fn land_ability(&mut self, user: UnitId, ab: &Ability, target: UnitId, ctx: Ctx) -> bool {
        self.land_part(user, ab, target, ctx, Part::Whole)
    }

    fn land_part(
        &mut self,
        user: UnitId,
        ab: &Ability,
        target: UnitId,
        ctx: Ctx,
        part: Part,
    ) -> bool {
        if self.transit_blocks(user, target) {
            return false;
        }
        if part != Part::Caster
            && ab.aoe.as_ref().is_some_and(|a| !a.hits_mezzed)
            && target != user
            && self.has_cc(target, Cc::Mez)
        {
            let who = self.units[target].sheet.name.clone();
            self.say(|| format!("{} passes over the mezzed {who}", ab.name));
            return false;
        }
        let off = self.switch_is_on(user, &ab.effects);
        // A whole cast can borrow its base record. Snapshot the extras so
        // applying an effect cannot change this cast's remaining parts.
        let extra = (!off)
            .then(|| self.units[user].sheet.augments.get(&ab.id).cloned())
            .flatten();
        for record in std::iter::once(&ab.effects).chain(extra.iter().flatten()) {
            let fx = part.of(record);
            self.apply_effects(user, target, &fx, ctx_with_threat(ctx, &fx));
        }
        true
    }

    // -----------------------------------------------------------------------
    // The seam: applying effects
    // -----------------------------------------------------------------------

    /// Applies one `Effects` record from `user` to `target`. Abilities, procs,
    /// songs and augments all come through here.
    fn apply_effects(&mut self, user: UnitId, target: UnitId, fx: &Effects, ctx: Ctx) {
        if self.transit_blocks(user, target) {
            return;
        }
        if ctx.depth > 3 || !self.units[user].alive {
            return;
        }
        // An on/off power that is on goes off (`Effects::switch`).
        if self.switch_is_on(user, fx) {
            self.units[user].statuses.retain(|h| {
                !fx.statuses
                    .iter()
                    .any(|s| s.toggle && s.on == Who::Caster && s.id == h.def.id)
            });
            let name = self.units[user].sheet.name.clone();
            self.say(|| format!("{name} switches a power off"));
            self.end_orphaned_train(user);
            self.cap_hp(user);
            return;
        }
        // A hostile act starts the fight between the two (a pull).
        if self.foes(target, user)
            && self.units[target].alive
            && !fx.quiet
            && !fx_is_empty(fx)
            && (!self.units[target].engaged || !self.units[user].engaged)
        {
            self.aggro(target, user);
        }
        if let Some(m) = &fx.movement {
            self.apply_movement(user, target, m);
        }
        if let Some(d) = &fx.damage {
            if self.units[target].alive && self.foes(target, user) {
                self.hit(user, target, d, ctx);
            }
        }
        if let Some(h) = &fx.heal {
            // A heal never mends a foe (a pulse's heal aimed at the fight's mark).
            for rec in self.who(user, target, h.on) {
                if self.foes(rec, user) {
                    continue;
                }
                let v = self.amount(user, rec, &h.amount, true);
                let ctx = if h.no_threat {
                    Ctx {
                        threat_mult: 0.0,
                        ..ctx
                    }
                } else {
                    ctx
                };
                self.heal(user, rec, v, ctx, true);
            }
        }
        for s in &fx.statuses {
            for holder in self.who(user, target, s.on) {
                self.apply_status(user, holder, s, ctx);
            }
        }
        for r in &fx.resources {
            for who in self.who(user, target, r.on) {
                let v = r.amount + r.pct_of_max * self.pool_max(who, r.resource);
                self.change_pool(who, r.resource, v);
            }
        }
        if let Some(th) = &fx.threat {
            self.apply_threat_fx(user, target, th);
        }
        if fx.interrupt {
            self.interrupt(user, target, ctx);
        }
        if let Some(cl) = &fx.cleanse {
            for who in self.who(user, target, cl.on) {
                let mut left = cl.limit.unwrap_or(usize::MAX);
                self.units[who].statuses.retain(|s| {
                    if left > 0 && s.def.tags.iter().any(|t| cl.tags.contains(t)) {
                        left -= 1;
                        return false;
                    }
                    true
                });
                self.end_orphaned_train(who);
            }
        }
        if let Some(g) = &fx.ground {
            self.lay_ground(user, target, g);
        }
        if let Some(r) = &fx.raise_fallen {
            self.raise_fallen(user, r);
        }
        if let Some(p) = &fx.summon {
            self.summon(user, p).expect("summon validated at load");
        }
        // A negative `reduce` puts another ability on cooldown (shared cooldowns).
        let now = self.t;
        for cd in &fx.cooldowns {
            let t = self.units[user]
                .ready_at
                .entry(cd.ability.clone())
                .or_insert(now);
            // An expired entry stays in ready_at. Start a shared lockout
            // from this cast even if the previous one ended minutes ago.
            *t = (t.max(now) - cd.reduce).max(now);
        }
        if !fx.end_statuses.is_empty() {
            self.units[user]
                .statuses
                .retain(|s| !fx.end_statuses.contains(&s.def.id));
        }
    }

    /// Everyone an effect `on` lands on.
    fn who(&self, user: UnitId, target: UnitId, on: Who) -> Vec<UnitId> {
        match on {
            Who::Caster => vec![user],
            Who::Target => vec![target],
            Who::Pet => self.cared_pet(user).into_iter().collect(),
            Who::Party | Who::Allies => {
                let reach = self.rules.combat.songs.range;
                (0..self.units.len())
                    .filter(|&u| {
                        (u != user || on == Who::Party)
                            && self.units[u].alive
                            && self.friends(u, user)
                            && (u == user || self.distance(user, u) <= reach)
                    })
                    .collect()
            }
        }
    }

    fn apply_movement(&mut self, user: UnitId, target: UnitId, m: &MovementFx) {
        let dir = self.toward(user, target);
        if m.behind_target {
            if self.space.is_none() {
                self.units[user].pos = self.units[target].pos;
            } else {
                // In the world: just behind the target's back as it faces its own target.
                let back = self.units[target]
                    .target
                    .filter(|t| *t != target)
                    .map(|t| self.toward(t, target))
                    .unwrap_or(dir);
                let reach = self.units[user].sheet.reach * 0.6 + self.bulks(user, target);
                let to = self.units[target].pos;
                self.units[user].pos = [to[0] + back[0] * reach, to[1], to[2] + back[2] * reach];
            }
            self.emit(|_| FightEvent::Moved {
                unit: user,
                kind: MoveKind::Behind,
            });
        } else if m.self_move != 0.0 {
            let d = self.distance(user, target);
            let step = if m.self_move > 0.0 {
                // In the world a charge stops at reach instead of on top of the target.
                let stop = if self.space.is_some() {
                    self.units[user].sheet.reach * 0.8 + self.bulks(user, target)
                } else {
                    0.0
                };
                m.self_move.min((d - stop).max(0.0))
            } else {
                m.self_move
            };
            self.shift(user, dir, step);
            let kind = if step >= 0.0 {
                MoveKind::Charge
            } else {
                MoveKind::Retreat
            };
            self.emit(|_| FightEvent::Moved { unit: user, kind });
        }
        if m.pull_target {
            let reach = self.units[user].sheet.reach * 0.8 + self.bulks(user, target);
            let from = self.units[user].pos;
            self.units[target].pos = [
                from[0] + dir[0] * reach,
                self.units[target].pos[1],
                from[2] + dir[2] * reach,
            ];
            self.emit(|_| FightEvent::Moved {
                unit: target,
                kind: MoveKind::Pulled,
            });
        }
        if m.knockback > 0.0
            && self.foes(target, user)
            && !self.has_tag(target, "unmovable")
            && !self.rng.chance(self.poise(target))
        {
            self.shift(target, dir, m.knockback);
            self.emit(|_| FightEvent::Moved {
                unit: target,
                kind: MoveKind::Knockback,
            });
        }
    }

    fn change_pool(&mut self, who: UnitId, r: Resource, v: f32) {
        if r == Resource::Hp {
            let max = self.max_hp(who);
            let u = &mut self.units[who];
            u.hp = (u.hp + v).min(max);
            if u.hp <= 0.0 {
                u.hp = 1.0;
            }
            return;
        }
        let max = self.pool_max(who, r);
        if let Some(p) = self.units[who].pools.get_mut(&r) {
            *p = (*p + v).clamp(0.0, max);
        }
    }

    fn apply_threat_fx(&mut self, user: UnitId, target: UnitId, th: &ThreatFx) {
        if th.wipe && !self.unnoticed(user) {
            // Every foe forgets the user, whoever the ability aims at (a
            // feign or a vanish aims at the user itself).
            self.wipe_threat(user, th.wipe_chance);
        }
        if th.drop_pct > 0.0 && target == user {
            // A self-aimed drop (Fall Back, Evade & Feint) lowers the user on
            // every foe's list, as a wipe does.
            for m in 0..self.units.len() {
                if self.foes(m, user) && self.units[m].threat.on(user) > 0.0 {
                    self.units[m].threat.reduce(user, th.drop_pct);
                }
            }
            return;
        }
        if !self.foes(target, user) || self.unnoticed(user) {
            return;
        }
        if th.flat != 0.0 {
            self.add_threat(target, user, th.flat);
        }
        if th.taunt {
            self.record_threat(target, user, ThreatChange::Taunt);
            if self.taunt_turns(target, user) {
                self.set_target(target, user);
            }
        }
        if th.drop_pct > 0.0 {
            self.units[target].threat.reduce(user, th.drop_pct);
        }
    }

    /// Feign Death, Smoke-Bomb Vanish, Phase Veil: every foe forgets `user`
    /// (`chance_in` 0 means it always works); a failed feign leaves them down.
    fn wipe_threat(&mut self, user: UnitId, chance_in: f32) {
        let chance = if chance_in > 0.0 { chance_in } else { 1.0 };
        if self.rng.chance(chance) {
            for m in 0..self.units.len() {
                if self.foes(m, user) && self.forget_opponent(m, user) {
                    self.units[m].idle_until = self.t + self.rules.combat.reacquire;
                }
            }
            // A player who just slipped away must not swing straight back
            // into the fight (and out of their own veil or feign).
            if self.units[user].controlled {
                self.units[user].swings = Swings::Off;
            }
            let who = self.units[user].sheet.name.clone();
            self.say(|| format!("{who} drops off every threat list"));
        } else {
            // A failed feign leaves the user on the floor, still on every list (CMB-21).
            let lock = self.t + self.rules.combat.feign_death.fail_lockout;
            let u = &mut self.units[user];
            u.locked_until = u.locked_until.max(lock);
            u.swing_ready = u.swing_ready.max(lock);
            let who = u.sheet.name.clone();
            self.say(|| format!("{who}'s feign fails"));
        }
    }

    /// Harm from the world, not from a foe (drowning): `amount` of health
    /// off at once, no mitigation, shown as a hit of the unit on itself
    /// with `cause` (`Cause::Status("drowning")` reads "Drowning"). It can kill.
    pub fn harm(&mut self, id: UnitId, amount: f32, cause: Cause) {
        self.harm_from(None, id, amount, cause);
    }

    /// Fixed damage from a persistent hazard. World hazards have no owner.
    /// A hostile field keeps its real source for targeting and combat events.
    pub fn harm_from(&mut self, source: Option<UnitId>, id: UnitId, amount: f32, cause: Cause) {
        if self.protected(id) {
            return;
        }
        if source.is_some_and(|user| !self.can_target_foe(user, id)) {
            return;
        }
        let user = source.unwrap_or(id);
        if !self.units[id].alive || amount.is_nan() || amount <= 0.0 || self.units[id].unhurt {
            return;
        }
        let amount = self.spare_last(id, amount);
        let dealt = amount.min(self.units[id].hp.max(0.0));
        self.units[id].meditating = false;
        self.units[id].hp -= amount;
        self.units[id].metrics.damage_taken += dealt as f64;
        let c = cause.clone();
        self.emit(move |_| FightEvent::Hit {
            user,
            target: id,
            amount: dealt,
            crit: false,
            blocked: false,
            cause: c,
            dtype: DamageType::Blunt,
            resisted: 0.0,
        });
        if self.units[id].hp <= 0.0 {
            let owner = self.pet_owner(id);
            self.mark_dead(id);
            self.mourn(id);
            let n = self.units[id].sheet.name.clone();
            self.say(|| format!("{n} dies ({cause:?})"));
            self.emit(|_| FightEvent::Died {
                unit: id,
                killer: user,
            });
            self.blame_pet_owner(owner, user);
        }
    }

    /// A voluntary cancellation (including a change of pet orders).
    pub fn stop_cast(&mut self, id: UnitId) {
        self.end_cast(id, CastStop::Cancelled);
    }

    pub fn moved_during_cast(&mut self, id: UnitId) {
        self.end_cast(id, CastStop::Movement);
    }

    fn end_cast(&mut self, id: UnitId, reason: CastStop) {
        if let Some(c) = self.units[id].cast.take() {
            self.emit(|_| FightEvent::CastStopped {
                unit: id,
                ability: c.ability.id.clone(),
                reason,
            });
        }
    }

    /// A cast broken by an interrupt, stun, mez or fear: the ability waits
    /// for its own cooldown, and at least `cc.interrupt_lockout` seconds.
    fn lock_out(&mut self, id: UnitId, ab: &Ability) {
        let until = self.t + ab.cooldown.max(self.rules.combat.cc.interrupt_lockout);
        let ready = self.units[id].ready_at.entry(ab.id.clone()).or_insert(until);
        *ready = ready.max(until);
    }

    fn interrupt(&mut self, user: UnitId, target: UnitId, ctx: Ctx) {
        if self.units[target].cast.is_none() {
            return;
        }
        // Repeated interrupts harden a caster like repeated stuns: one that
        // is locked out again and again still gets a cast through.
        let (now, cc) = (self.t, &self.rules.combat.cc);
        let (window, steps) = (cc.dr_window, cc.dr_steps.len() as u32);
        let e = &mut self.units[target].interrupted;
        if e.1 == 0 || now - e.0 > window {
            *e = (now, 0);
        }
        if e.1 >= steps {
            let who = self.units[target].sheet.name.clone();
            self.say(|| format!("{who} is hardened against interrupts for now"));
            self.emit(|f| FightEvent::Missed {
                user,
                target,
                kind: MissKind::InterruptHardened,
                cause: f.cause(),
                status: None,
            });
            return;
        }
        e.1 += 1;
        self.break_cast(user, target, None, ctx);
    }

    // A landed control effect has already passed its own resistance and
    // diminishing returns. Only the effect taking the cast earns credit.
    fn break_cast(&mut self, user: UnitId, target: UnitId, status: Option<&str>, ctx: Ctx) {
        if let Some(c) = self.units[target].cast.take() {
            let who = self.units[target].sheet.name.clone();
            let name = c.ability.name.clone();
            self.say(|| format!("{who}'s {name} is interrupted"));
            self.lock_out(target, &c.ability);
            let ability = c.ability.id.clone();
            self.emit(|f| FightEvent::Interrupted {
                unit: target,
                by: user,
                ability,
                cause: f.cause.clone(),
                status: status.map(str::to_owned),
            });
            let t = self.t;
            self.units[user].events.insert(EV_STUNNED, t);
            if self.foes(user, target) {
                self.fire_procs(user, target, Trigger::OnInterrupt, ctx);
            }
        }
    }

    fn summon_sheet(&self, owner: UnitId, kind: &str) -> Result<Sheet, String> {
        let owner_sheet = &self.units.get(owner).ok_or("missing pet owner")?.sheet;
        let mut sheet = self
            .rules
            .pet_sheet(kind, owner_sheet.level)
            .map_err(|e| format!("pet {kind}: {e}"))?;
        crate::sheet::apply_power(&mut sheet, owner_sheet.power);
        // Pet augments on its summon: toggles it holds while it lives.
        if let Some(b) = owner_sheet.pet_boons.get(kind) {
            sheet.passives.extend(b.pet.iter().cloned());
        }
        Ok(sheet)
    }

    /// The caster's side of its pet augments: on while its pet lives, off
    /// when the pet goes (dies, is replaced) or the augments change.
    fn refresh_pet_boon(&mut self, owner: UnitId) {
        use crate::augments::PET_BOON;
        let Some(u) = self.units.get_mut(owner) else {
            return;
        };
        u.statuses.retain(|s| !s.def.id.starts_with(PET_BOON));
        if !u.alive {
            return;
        }
        let boons = &self.units[owner].sheet.pet_boons;
        let statuses = self.major_pets(owner)
            .filter_map(|p| boons.get(self.units[p].pet_kind()?))
            .flat_map(|b| b.owner.iter().cloned())
            .collect();
        self.apply_passive_statuses(owner, statuses);
    }

    fn apply_passives(&mut self, id: UnitId) {
        self.apply_passive_statuses(id, self.units[id].sheet.passives.clone());
    }

    fn apply_passive_statuses(&mut self, id: UnitId, statuses: Vec<StatusDef>) {
        if !self.units[id].alive {
            return; // `revive` puts them back
        }
        let ctx = Ctx {
            spell: false,
            threat_mult: 0.0,
            depth: 0,
            periodic: false,
            auto: false,
        };
        // Not through `apply_effects`: nothing may refuse what a unit wears,
        // not even a passage that keeps everyone else's spells out.
        for s in &statuses {
            for holder in self.who(id, id, s.on) {
                if holder == id || !self.transit_blocks(id, holder) {
                    self.apply_status(id, holder, s, ctx);
                }
            }
        }
    }

    /// A saved summon can only come back beside a living owner who knows
    /// its spell. Never replace an active pet via a second load.
    pub fn restore_pet(&mut self, owner: UnitId, kind: &str) -> Result<UnitId, String> {
        let u = self.units.get(owner).ok_or("missing pet owner")?;
        if !u.alive
            || self.pet_replaced_by(owner, kind).is_some()
            || !u
                .sheet
                .abilities
                .iter()
                .any(|a| a.effects.summon.as_deref() == Some(kind))
        {
            return Err(format!("cannot restore `{kind}` for this owner"));
        }
        self.summon(owner, kind)
    }

    fn summon(&mut self, owner: UnitId, pet: &str) -> Result<UnitId, String> {
        let id = self.add_pet_mirror(owner, pet)?;
        if !self.units[id].minion() {
            if let Some(old) = self.pet_replaced_by(owner, pet) {
                self.dismiss_pet(old);
            }
            self.units[id].orders = pet_orders::PetOrders::mirrored(self.pet_stance(owner), false);
        }
        self.units[id].engaged |= self.units[owner].engaged;
        self.bind_pet(owner, id);
        self.choose_pet_target(owner, id);
        let name = self.units[id].sheet.name.clone();
        self.say(|| format!("{name} answers the summons"));
        Ok(id)
    }

    /// Ends every status on `id` whose id or a tag is in `tags` (stealth
    /// broken by an attack, a cast or a run). True when one ended.
    pub fn end_tagged(&mut self, id: UnitId, tags: &[&str]) -> bool {
        let hit = |s: &Status| {
            tags.iter()
                .any(|t| s.def.id == *t || s.def.tags.iter().any(|g| g == t))
        };
        let gone: Vec<String> = self.units[id]
            .statuses
            .iter()
            .filter(|s| hit(s))
            .map(|s| s.def.id.clone())
            .collect();
        self.units[id].statuses.retain(|s| !hit(s));
        if !gone.is_empty() {
            self.end_orphaned_train(id);
        }
        for status in &gone {
            let status = status.clone();
            self.emit(|_| FightEvent::StatusOff { unit: id, status });
        }
        !gone.is_empty()
    }

    /// Whether the holder may end the status `status` on itself (a click on
    /// its icon): one a friend (or `id` itself) put there. A foe's debuff stays,
    /// and so does what it has from its class, gear or living pet.
    pub fn can_cancel(&self, id: UnitId, status: &str) -> bool {
        self.units.get(id).is_some_and(|u| {
            !u.sheet.passives.iter().any(|p| p.id == status)
                && !status.starts_with(crate::augments::PET_BOON)
                && (u.statuses.iter()).any(|s| s.def.id == status && !self.foes(id, s.source))
        })
    }

    /// The holder ends one of its own buffs, if it may
    /// ([`Fight::can_cancel`]). True when one ended.
    pub fn cancel_buff(&mut self, id: UnitId, status: &str) -> bool {
        if !self.can_cancel(id, status) {
            return false;
        }
        self.units[id].statuses.retain(|s| s.def.id != status);
        self.end_orphaned_train(id);
        let status = status.to_string();
        self.emit(|_| FightEvent::StatusOff { unit: id, status });
        true
    }

    /// Lays a status on `holder` from outside any ability (a meal at an inn).
    pub fn give_status(&mut self, holder: UnitId, def: &StatusDef) {
        self.apply_passive_statuses(holder, vec![def.clone()]);
    }

    /// The resistance a hostile status is rolled against: its own, that of
    /// the damage it deals over time, arcane for the rest; none if unresistable.
    fn status_channel(&self, def: &StatusDef) -> Option<ResistChannel> {
        if def.unresistable {
            return None;
        }
        def.resist.or_else(|| match &def.periodic {
            Some(Periodic::Damage { dtype, .. }) => match self.rules.combat.damage_types[dtype] {
                Defence::Resist(ch) => Some(ch),
                Defence::Armor => None,
            },
            _ => Some(ResistChannel::Arcane),
        })
    }

    fn status_timing(&mut self, user: UnitId, holder: UnitId, def: &StatusDef) -> Option<StatusTiming> {
        let hostile = self.foes(holder, user);
        if hostile {
            if let Some(cc) = def.cc {
                if self.units[holder].sheet.immune_to(def) {
                    let who = self.units[holder].sheet.name.clone();
                    self.say(|| format!("{who} is immune to {cc:?}"));
                    self.emit_immune(user, holder, &def.id);
                    return None;
                }
            }
            let mut land = self.land_chance(user, holder, self.status_channel(def));
            if let Some(cc) = def.cc {
                land = self.cc_land(user, land, cc) * self.cc_kept(holder, cc);
            } else if matches!(def.periodic, Some(Periodic::Damage { .. })) {
                land = self.surer_land(user, land, self.rules.combat.dot_miss_share);
            }
            if !def.certain() && !self.rng.chance(land) {
                self.units[user].metrics.resisted += 1;
                let id = def.id.clone();
                self.say(|| format!("{id} is resisted"));
                let status = Some(def.id.clone());
                self.emit(|f| FightEvent::Missed {
                    user,
                    target: holder,
                    kind: MissKind::Resist,
                    cause: f.cause(),
                    status,
                });
                return None;
            }
        }
        let mut duration = if def.toggle { f32::INFINITY } else { def.duration };
        let mut control = None;
        let mut dur_mult = 1.0;
        if let (true, Some(cc)) = (hostile, def.cc) {
            let rules = &self.rules.combat.cc;
            if matches!(cc, Cc::Charm | Cc::Mez) {
                let (by, target) = (self.units[user].sheet.level, self.units[holder].sheet.level);
                let band = rules.charm_at(by, target);
                let chance = if cc == Cc::Charm {
                    duration = band.charm_seconds;
                    band.charm_break * def.charm_break_mult
                } else {
                    band.mez_break
                };
                if chance > 0. {
                    control = Some(ControlCheck { chance, next: self.t + rules.control_check });
                }
            }
            if rules.duration_kinds.contains(&cc) {
                dur_mult += self.control_bonus(user);
            }
            if self.diminishes(user, cc) {
                let now = self.t;
                let e = self.units[holder].dr.entry(cc).or_insert((now, 0));
                if now - e.0 > rules.dr_window {
                    *e = (now, 0);
                }
                let n = e.1 as usize;
                e.1 += 1;
                match rules.dr_steps.get(n) {
                    Some(f) => dur_mult *= f,
                    None => {
                        let who = self.units[holder].sheet.name.clone();
                        self.say(|| format!("{who} is hardened against {cc:?} for now"));
                        self.emit_immune(user, holder, &def.id);
                        return None;
                    }
                }
            }
        }
        Some(StatusTiming { duration: duration * dur_mult, control })
    }

    /// How often `def` ticks on `holder`, and what each tick is worth from `user` as they are now.
    fn tick_of(&self, user: UnitId, holder: UnitId, def: &StatusDef) -> (f32, f32) {
        match &def.periodic {
            Some(Periodic::Damage { total, tick, .. }) => {
                let n = (def.duration / tick).round().max(1.0);
                (*tick, self.amount(user, holder, total, false) / n)
            }
            Some(Periodic::Heal { total, tick }) => {
                let n = (def.duration / tick).round().max(1.0);
                (*tick, self.amount(user, holder, total, true) / n)
            }
            Some(Periodic::Resource {
                per_tick_pct, tick, ..
            }) => (*tick, *per_tick_pct),
            Some(Periodic::Pulse { tick, .. }) => (*tick, 0.0),
            None => (0.0, 0.0),
        }
    }

    /// At equal strength a recurring short pulse must not erase a long
    /// blessing. Refreshing the same status still uses the normal stack rules.
    fn stronger_status(&self, holder: UnitId, def: &StatusDef, stat: Stat, duration: f32) -> bool {
        let strength = |d: &StatusDef| {
            d.mods.iter().filter(|m| m.stat == stat).map(|m| m.value).sum::<f32>().abs()
        };
        let new = strength(def);
        self.units[holder].statuses.iter().any(|s| {
            if s.def.group != def.group || s.def.id == def.id || s.ends <= self.t {
                return false;
            }
            let held = strength(&s.def);
            held > new + 1e-6 || ((held - new).abs() <= 1e-6 && s.ends > self.t + duration)
        })
    }

    fn apply_status(&mut self, user: UnitId, holder: UnitId, def: &StatusDef, ctx: Ctx) {
        if !self.units[holder].alive {
            return;
        }
        let Some(StatusTiming { duration, control }) = self.status_timing(user, holder, def) else {
            return;
        };
        let def = Arc::new(def.clone());
        // Stacking groups (CMB-15): the same id refreshes or stacks; another
        // member of the group gives way to a stronger one or blocks a weaker one.
        if let Some(g) = &def.group {
            let group = &self.rules.combat.stacking[g.as_str()];
            if group.stat.is_some_and(|stat| self.stronger_status(holder, &def, stat, duration)) {
                let id = def.id.clone();
                self.say(|| format!("{id} does not take hold (a stronger or longer effect is up)"));
                return;
            }
            let g = g.clone();
            self.units[holder]
                .statuses
                .retain(|s| s.def.group.as_deref() != Some(g.as_str()) || s.def.id == def.id);
        }
        if def.toggle && def.tags.iter().any(|t| t == "song") {
            // No song slots: a song's upkeep is the limit. Past the ceiling the
            // oldest song gives way.
            let slots = self.rules.combat.songs.max_songs as usize;
            let mut songs: Vec<(f32, String)> = self.units[holder]
                .statuses
                .iter()
                .filter(|s| s.def.tags.iter().any(|t| t == "song") && s.def.id != def.id)
                .map(|s| (s.applied_at, s.def.id.clone()))
                .collect();
            songs.sort_by(|a, b| a.0.total_cmp(&b.0));
            while songs.len() >= slots {
                let (_, old) = songs.remove(0);
                self.units[holder].statuses.retain(|s| s.def.id != old);
            }
        }
        let (tick, per_tick) = self.tick_of(user, holder, &def);
        let absorb = def
            .absorb
            .as_ref()
            .map(|a| self.amount(user, holder, a, true) * self.units[user].sheet.power.healing)
            .unwrap_or(0.0);
        let now = self.t;
        let u = &mut self.units[holder];
        if let Some(s) = u.statuses.iter_mut().find(|s| s.def.id == def.id) {
            s.ends = now + duration;
            s.control = control;
            s.stacks = (s.stacks + 1).min(def.max_stacks);
            s.per_tick = per_tick.max(s.per_tick);
            s.absorb_left = absorb.max(s.absorb_left);
            s.source = user;
            // The new cast's own terms: a rank or an augment may have changed them.
            s.proc_ready.resize(def.procs.len(), 0.0);
            s.tick = tick;
            s.def = def.clone();
        } else {
            let procs = def.procs.len();
            u.statuses.push(Status {
                def: def.clone(),
                source: user,
                ends: now + duration,
                stacks: 1,
                next_tick: now + tick,
                tick,
                per_tick,
                absorb_left: absorb,
                proc_ready: vec![0.0; procs],
                applied_at: now,
                control,
            });
        }
        if matches!(def.cc, Some(Cc::Stun) | Some(Cc::Mez) | Some(Cc::Fear)) {
            self.break_cast(user, holder, Some(&def.id), ctx);
            self.units[user].events.insert(EV_STUNNED, now);
        }
        let who = self.units[holder].sheet.name.clone();
        let id = def.id.clone();
        self.say(|| format!("{who} gains {id}"));
        let status = def.id.clone();
        self.emit(|_| FightEvent::StatusOn {
            unit: holder,
            status,
            from: user,
        });
        self.start_train(holder, &def);
        if def.cc == Some(Cc::Charm) && self.foes(holder, user) {
            self.charm(user, holder);
        }
        if def.cc == Some(Cc::Turn) {
            self.turn_on_friend(holder);
        }
    }

    /// Tells the caster that `holder` cannot take `status` (now).
    fn emit_immune(&mut self, user: UnitId, holder: UnitId, status: &str) {
        self.emit(|f| FightEvent::Missed {
            user,
            target: holder,
            kind: MissKind::Immune,
            cause: f.cause(),
            status: Some(status.to_string()),
        });
    }

    /// `id` (a mob a charm just took hold of) fights for `owner` as its
    /// pet until the charm ends ([`Fight::free_charmed`]). An earlier pet
    /// goes: a summon is dismissed, a charmed mob is let go.
    fn charm(&mut self, owner: UnitId, id: UnitId) {
        for old in self.major_pets(owner).collect::<Vec<_>>() {
            self.dismiss_pet(old);
        }
        self.disengage(id);
        let (side, team) = (self.units[owner].side, self.units[owner].team);
        let u = &mut self.units[id];
        u.charmed = Some(Charmed {
            side: u.side,
            team: u.team,
        });
        u.side = side;
        u.team = team;
        u.owner = Some(owner);
        u.orders = Default::default();
        self.bind_pet(owner, id);
        if self.units[owner].engaged {
            self.join_combat(id);
        }
        self.choose_pet_target(owner, id);
        let (who, name) = (
            self.units[owner].sheet.name.clone(),
            self.units[id].sheet.name.clone(),
        );
        self.say(|| format!("{name} now fights for {who}"));
    }

    /// A charm ends (its time ran out, it broke, its owner fell): the mob
    /// is a foe again and, if its charmer still stands, turns on them.
    fn free_charmed(&mut self, id: UnitId) {
        if self.units[id].charmed.is_none() {
            return;
        }
        self.leave_quarrels(id);
        let Some(c) = self.units[id].charmed.take() else {
            return;
        };
        self.unbind_pet(id);
        let owner = self.units[id].owner.take();
        let u = &mut self.units[id];
        u.statuses.retain(|s| s.def.cc != Some(Cc::Charm));
        u.side = c.side;
        u.team = c.team;
        u.orders = Default::default();
        self.disengage(id);
        let name = self.units[id].sheet.name.clone();
        self.say(|| format!("{name} breaks free"));
        if let Some(o) = owner.filter(|o| self.units[*o].alive && self.units[id].alive) {
            let hits = self.rules.combat.cc.charm_threat_hits;
            let threat = self.damage_threat(o, hits * self.avg_weapon_hit(o), 1.);
            self.aggro_with_threat(id, o, threat);
        }
    }

    /// A pet leaves its owner: a summon vanishes, a charmed mob is set free.
    fn dismiss_pet(&mut self, pet: UnitId) {
        if self.units[pet].charmed.is_some() {
            self.free_charmed(pet);
        } else {
            self.leave_quarrels(pet);
            self.lay_dead(pet);
        }
    }

    /// Time left on the actual bond, including modifiers and repeat penalties.
    /// Infinity means permanent. Guests use the same host expiry.
    pub fn charm_remaining(&self, id: UnitId) -> Option<f32> {
        let pet = self.units.get(id)?;
        pet.charmed.as_ref()?;
        pet.statuses(self.t).find_map(|(def, left, ..)| {
            (def.cc == Some(Cc::Charm)).then_some(left.max(0.0))
        })
    }

    /// Both effects roll on the same cadence. The host fixes the risk on
    /// landing, but a charmer's live DEX can still help at each check.
    fn check_controls(&mut self, id: UnitId) {
        let now = self.t;
        for i in 0..self.units[id].statuses.len() {
            let status = &self.units[id].statuses[i];
            let Some(check) = status.control else { continue };
            if check.next > now || status.ends <= now {
                continue;
            }
            let chance = if status.def.cc == Some(Cc::Charm) {
                check.chance * (1.0 - self.control_bonus(status.source))
            } else {
                check.chance
            };
            let status = &mut self.units[id].statuses[i];
            if self.rng.chance(chance) {
                status.ends = now;
            } else {
                status.control = Some(ControlCheck {
                    next: now + self.rules.combat.cc.control_check,
                    ..check
                });
            }
        }
    }

    // -----------------------------------------------------------------------
    // Damage and healing
    // -----------------------------------------------------------------------

    /// Resolve elemental damage identically for mitigation, combat events,
    /// and the spell the caster sees and hears.
    pub fn damage_type(&self, user: UnitId, d: &Damage) -> DamageType {
        if d.use_pet_damage_type {
            self.pet_of(user)
                .map_or(d.dtype, |p| self.units[p].sheet.weapon_type)
        } else {
            d.dtype
        }
    }

    fn hit(&mut self, user: UnitId, target: UnitId, d: &Damage, ctx: Ctx) {
        for _ in 0..d.hits.max(1) {
            if !self.units[target].alive {
                return;
            }
            let base = self.amount(user, target, &d.amount, false);
            self.deal(user, target, base, d, ctx);
        }
    }

    /// A blow after a block: the block's share off, then the blocker's block value.
    fn after_block(&self, target: UnitId, dmg: f32, blocked: bool) -> f32 {
        if !blocked {
            return dmg;
        }
        let dmg = dmg * (1.0 - self.rules.combat.block_amount);
        (dmg - self.stat(target, Stat::BlockValue).max(0.0)).max(0.0)
    }

    /// The share of a blow's damage the user drinks back: the ability's own, plus
    /// lifesteal from gear and buffs on weapon blows (not spells or ticks).
    fn lifesteal(&self, user: UnitId, d: &Damage, ctx: Ctx, weapon_based: bool) -> f32 {
        if weapon_based && !ctx.spell && !ctx.periodic {
            d.lifesteal + self.stat(user, Stat::Lifesteal).max(0.0)
        } else {
            d.lifesteal
        }
    }

    /// What the user's own stats make of a blow on `target`: damage over
    /// time on ticks, bane on the undead and the Blighted, and its owner's
    /// pet power when the user is a pet.
    fn dealt_mult(&self, user: UnitId, target: UnitId, ctx: Ctx) -> f32 {
        let mut m = 1.0;
        if ctx.periodic {
            m *= (1.0 + self.stat(user, Stat::PeriodicDamagePct)).max(0.0);
        }
        if self.has_tag(target, "undead") || self.has_tag(target, "blighted") {
            m *= (1.0 + self.stat(user, Stat::BaneDamagePct)).max(0.0);
        }
        m * self.pet_power(user) * self.posture_multiplier(user, target, ctx.periodic)
    }

    fn control_bonus(&self, user: UnitId) -> f32 {
        (self.units[user].sheet.cc_duration + self.attr_bonus(user, Derived::CcDuration))
            .clamp(0.0, self.rules.combat.cc.duration_cap)
    }

    fn diminishes(&self, user: UnitId, cc: Cc) -> bool {
        self.rules.combat.cc.dr_kinds.contains(&cc)
            || (self.units[user].uses_reserves() && self.rules.combat.flow.dr_kinds.contains(&cc))
    }

    /// A hostile `cc`'s land chance once its kind's `miss_share` has taken
    /// away part of the misses (`combat.json` cc `miss_share`).
    fn cc_land(&self, user: UnitId, land: f32, cc: Cc) -> f32 {
        let share = self.rules.combat.cc.miss_share.get(&cc).copied().unwrap_or(1.0);
        self.surer_land(user, land, share)
    }

    /// `land` with only `miss_share` of its misses left. Only the players' side
    /// casts so surely; what a mob casts on a player keeps the plain chance.
    fn surer_land(&self, user: UnitId, land: f32, miss_share: f32) -> f32 {
        if self.units[user].side != Side::Players {
            return land;
        }
        1.0 - (1.0 - land) * miss_share
    }

    /// The share of a hostile `cc`'s land chance that gets past `holder`'s
    /// crowd-control resistance (`combat.json` cc `resisted`) and, for a stun, its poise.
    fn cc_kept(&self, holder: UnitId, cc: Cc) -> f32 {
        let rules = &self.rules.combat.cc;
        let mut kept = 1.0;
        if rules.resisted.contains(&cc) {
            let r = (self.units[holder].sheet.cc_resist
                + self.attr_bonus(holder, Derived::CcResist))
            .clamp(0.0, rules.resist_cap);
            kept *= 1.0 - r;
        }
        if cc == Cc::Stun {
            kept *= 1.0 - self.poise(holder);
        }
        kept
    }

    /// The chance `id` shrugs off a stun or stands firm against a knockback (0..0.9).
    fn poise(&self, id: UnitId) -> f32 {
        self.stat(id, Stat::Poise).clamp(0.0, 0.9)
    }

    /// 1 plus the owner's pet power for a pet (or a charmed mob); 1 for anyone else.
    fn pet_power(&self, id: UnitId) -> f32 {
        self.units[id]
            .owner
            .map_or(1.0, |o| (1.0 + self.stat(o, Stat::PetPowerPct)).max(0.0))
    }

    /// What a blow of `dmg` comes to on `target` once both sides' stats and its defence are
    /// counted, with the share its resistance left ([`Fight::defend`]).
    fn lands(&self, user: UnitId, target: UnitId, d: &Damage, dtype: DamageType, mut dmg: f32, ctx: Ctx) -> (f32, f32) {
        dmg *= self.dealt_mult(user, target, ctx);
        dmg *= self.level_mult(user, target);
        let (mut dmg, kept) = self.defend(user, target, d, dtype, dmg);
        dmg *= (1.0 + self.stat(user, Stat::DamageDonePct)).max(0.0);
        dmg *= (1.0 + self.stat(target, Stat::DamageTakenPct)).max(0.0);
        (dmg, kept)
    }

    /// Rolls and applies one hit of `base` damage.
    fn deal(&mut self, user: UnitId, target: UnitId, base: f32, d: &Damage, ctx: Ctx) {
        // Periodic damage and reactive hits can outlive the original target
        // selection. Recheck at impact without requiring the source to live.
        if user != target && !self.can_target_foe(user, target) || self.duel_keeps_out(target, user) {
            return;
        }
        let c = &self.rules.combat;
        let weapon_based = d.amount.weapon > 0.0 || ctx.auto;
        let mut mult = 1.0;
        let mut forced_crit = false;
        for b in &d.bonus {
            if self.check(user, Some(target), &b.when) {
                mult *= b.mult;
                forced_crit |= b.crit;
            }
        }
        // Spectral foes ignore mundane weapons (04 §4.7 pillar 4).
        if self.units[target].sheet.needs_magic
            && weapon_based
            && !self.arms(user).magic
            && !ctx.spell
        {
            self.units[user].metrics.misses += 1;
            let who = self.units[target].sheet.name.clone();
            self.say(|| format!("the blow passes through {who}"));
            self.emit(|f| FightEvent::Missed {
                user,
                target,
                kind: MissKind::PassesThrough,
                cause: f.cause(),
                status: None,
            });
            return;
        }
        let mut blocked = false;
        if !ctx.periodic && !d.unresistable {
            // Weapons roll the con table's hit chance; spells the spell land chance (06 §1.2).
            let hit = if ctx.spell {
                self.land_chance(user, target, None)
            } else {
                self.hit_chance(user, target)
            };
            let roll = self.rng.f32();
            if roll > hit {
                self.units[user].metrics.misses += 1;
                let kind = if ctx.spell {
                    MissKind::Resist
                } else {
                    MissKind::Miss
                };
                self.emit(|f| FightEvent::Missed {
                    user,
                    target,
                    kind,
                    cause: f.cause(),
                    status: None,
                });
                return;
            }
            if !ctx.spell {
                // Avoidance only from the front: a defender facing someone else cannot parry or block.
                let facing = self.units[target].target == Some(user);
                let dodge = self.units[target].sheet.dodge
                    + self.attr_bonus(target, Derived::Dodge)
                    + self.stat(target, Stat::Dodge);
                let parry = if facing {
                    self.units[target].sheet.parry
                        + self.attr_bonus(target, Derived::Parry)
                        + self.stat(target, Stat::Parry)
                } else {
                    0.0
                };
                let block = if facing {
                    self.units[target].sheet.block + self.stat(target, Stat::Block)
                } else {
                    0.0
                };
                let r = self.rng.f32();
                let now = self.t;
                if r < dodge {
                    self.units[target].events.insert(EV_DODGE, now);
                    self.units[user].metrics.misses += 1;
                    self.emit(|f| FightEvent::Missed {
                        user,
                        target,
                        kind: MissKind::Dodge,
                        cause: f.cause(),
                        status: None,
                    });
                    self.fire_procs(target, user, Trigger::OnDodge, ctx);
                    return;
                }
                if r < dodge + parry {
                    self.units[target].events.insert(EV_PARRY, now);
                    self.units[user].metrics.misses += 1;
                    self.emit(|f| FightEvent::Missed {
                        user,
                        target,
                        kind: MissKind::Parry,
                        cause: f.cause(),
                        status: None,
                    });
                    self.fire_procs(target, user, Trigger::OnParry, ctx);
                    return;
                }
                if r < dodge + parry + block {
                    self.units[target].events.insert(EV_BLOCK, now);
                    blocked = true;
                    self.fire_procs(target, user, Trigger::OnBlock, ctx);
                }
            }
        }
        let mut dmg = base * mult * self.units[user].sheet.power.damage;
        let mut crit = false;
        if !ctx.periodic {
            let chance = if ctx.spell {
                self.units[user].sheet.spell_crit
            } else {
                self.units[user].sheet.crit
            } + self.attr_bonus(user, Derived::Crit)
                + self.stat(user, Stat::CritChance)
                + d.crit_chance;
            if forced_crit || self.rng.chance(chance) {
                crit = true;
                dmg *= c.crit_mult + self.stat(user, Stat::CritDamage);
                self.units[user].metrics.crits += 1;
                let now = self.t;
                self.units[user].events.insert(EV_CRIT, now);
            }
        }
        dmg = self.after_block(target, dmg, blocked);
        let dtype = self.damage_type(user, d);
        let (dmg, kept) = self.lands(user, target, d, dtype, dmg, ctx);
        let lifesteal = self.lifesteal(user, d, ctx, weapon_based);
        self.take_damage(user, target, dmg.max(0.0), ctx, lifesteal, crit);
        if self.events.is_some() {
            // The hit event goes before the death take_damage may have noted.
            let amount = dmg.max(0.0);
            let ev = FightEvent::Hit {
                user,
                target,
                amount,
                crit,
                blocked,
                cause: self.cause(),
                dtype,
                resisted: resisted_of(amount, kept),
            };
            if let Some(v) = &mut self.events {
                let at = v
                    .iter()
                    .rposition(|e| matches!(e, FightEvent::Died { unit, .. } if *unit == target))
                    .unwrap_or(v.len());
                v.insert(at, ev);
            }
        }
        if !ctx.periodic {
            self.fire_procs_of(user, target, Trigger::OnHit, Some(dtype), ctx);
            if crit {
                self.fire_procs_of(user, target, Trigger::OnCrit, Some(dtype), ctx);
            }
            if !ctx.spell {
                self.fire_procs(target, user, Trigger::OnStruck, ctx);
            }
            // Roots may snap on a direct hit (not on damage over time).
            let mut broken = Vec::new();
            for (i, s) in self.units[target].statuses.iter().enumerate() {
                if s.def.break_chance_on_hit > 0.0 {
                    broken.push((i, s.def.break_chance_on_hit));
                }
            }
            for (i, chance) in broken.into_iter().rev() {
                if self.rng.chance(chance) {
                    let s = self.units[target].statuses.remove(i);
                    let id = s.def.id.clone();
                    self.say(|| format!("{id} breaks"));
                }
            }
        }
    }

    /// `dmg` of type `dtype` after the target's armour or resistance and its
    /// weakness to the type, with the share of the blow its resistance
    /// (beyond the usual rating) and weakness left: what shows as resisted.
    fn defend(
        &self,
        user: UnitId,
        target: UnitId,
        d: &Damage,
        dtype: DamageType,
        mut dmg: f32,
    ) -> (f32, f32) {
        let c = &self.rules.combat;
        let mut kept = 1.0;
        match c.damage_types[&dtype] {
            Defence::Armor => {
                let pierce = (d.armor_pierce + self.stat(user, Stat::ArmorPierce)).clamp(0.0, 1.0);
                let armor = self.units[target].sheet.armor
                    * (1.0 + self.stat(target, Stat::ArmorPct)).max(0.0)
                    * (1.0 - pierce);
                let al = self.units[user].sheet.level as f32;
                let mit = (armor / (armor + c.armor_c + c.armor_l * al)).min(c.armor_cap);
                dmg *= 1.0 - mit;
                dmg *= 1.0 + self.stat(target, Stat::PhysicalTakenPct);
            }
            Defence::Resist(ch) => {
                if !d.unresistable {
                    let r = self.resist(target, ch).max(0.0);
                    let al = self.units[user].sheet.level as f32;
                    let mit = |r: f32| (r / (r + c.resist_c + c.resist_l * al)).min(c.resist_cap);
                    dmg *= 1.0 - mit(r);
                    // Measured against the usual rating, which the cap keeps under 1.
                    kept *= (1.0 - mit(r)) / (1.0 - mit(self.units[target].sheet.usual_resist.max(0.0)));
                }
            }
        }
        let weakness = self.units[target]
            .sheet
            .weakness
            .get(&dtype)
            .copied()
            .unwrap_or(1.0);
        dmg *= weakness;
        kept *= weakness;
        (dmg, kept)
    }

    fn take_damage(
        &mut self,
        user: UnitId,
        target: UnitId,
        mut dmg: f32,
        ctx: Ctx,
        lifesteal: f32,
        crit: bool,
    ) {
        if self.transit_blocks(user, target) {
            return;
        }
        dmg *= self.bite(user, target);
        // Absorb shields first.
        let mut i = 0;
        while dmg > 0.0 && i < self.units[target].statuses.len() {
            let s = &mut self.units[target].statuses[i];
            if s.absorb_left > 0.0 {
                let a = s.absorb_left.min(dmg);
                s.absorb_left -= a;
                dmg -= a;
                if s.absorb_left <= 0.0 {
                    self.units[target].statuses.remove(i);
                    continue;
                }
            }
            i += 1;
        }
        dmg = self.spare_last(target, dmg);
        // Any damage ends a Mez or meditation.
        if dmg > 0.0 {
            self.units[target].meditating = false;
            self.units[target]
                .statuses
                .retain(|s| s.def.cc != Some(Cc::Mez));
        }
        let dealt = dmg.min(self.units[target].hp.max(0.0));
        self.units[target].hp -= dmg;
        self.units[user].metrics.damage_done += dealt as f64;
        self.units[target].metrics.damage_taken += dealt as f64;
        // Threat.
        // Hitting back by itself while a pet fights is no attack its owner chose.
        let reflex = ctx.auto && self.units[user].swings == Swings::Defend && self.pets_of(user).next().is_some();
        if !self.unnoticed(user) && !reflex {
            let threat = self.damage_threat(user, dealt, ctx.threat_mult);
            self.add_threat(target, user, threat);
        }
        if self.units[target].target.is_none()
            && self.units[target].engaged
            && !self.unnoticed(user)
        {
            self.set_target(target, user);
        }
        let (tn, un) = (
            self.units[target].sheet.name.clone(),
            self.units[user].sheet.name.clone(),
        );
        self.say(|| {
            format!(
                "{un} hits {tn} for {dealt:.0}{}",
                if crit { " (crit)" } else { "" }
            )
        });
        if lifesteal > 0.0 && dealt > 0.0 {
            self.heal(
                user,
                user,
                dealt * lifesteal,
                Ctx {
                    threat_mult: 0.0,
                    ..ctx
                },
                false,
            );
        }
        // Low health procs.
        if self.units[target].alive {
            self.fire_procs(target, user, Trigger::OnLowHp, ctx);
        }
        if self.units[target].hp <= 0.0 && self.units[target].alive {
            let owner = self.pet_owner(target);
            self.mark_dead(target);
            self.mourn(target);
            let now = self.t;
            self.units[user].events.insert(EV_KILL, now);
            self.say(|| format!("{tn} dies"));
            self.emit(|_| FightEvent::Died {
                unit: target,
                killer: user,
            });
            self.blame_pet_owner(owner, user);
            let credited = self.pet_owner(user).unwrap_or(user);
            if self.foes(target, credited) {
                self.fire_procs(credited, target, Trigger::OnKill, ctx);
            }
        }
    }

    /// What of `harm` reaches `id`: in a last stand nothing takes the last point of health.
    fn spare_last(&self, id: UnitId, harm: f32) -> f32 {
        // God mode (cheat): the blow lands and does nothing.
        if self.units[id].unhurt {
            return 0.0;
        }
        if self.has_tag(id, DEATHLESS) { harm.min((self.units[id].hp - 1.0).max(0.0)) } else { harm }
    }

    /// `holder` has sworn a duel (a status tagged [`DUEL`]) with somebody else than `by`:
    /// its blows do nothing. The oath ends with the last foe who is bound by it.
    fn duel_keeps_out(&mut self, holder: UnitId, by: UnitId) -> bool {
        if holder == by || !self.has_tag(holder, DUEL) {
            return false;
        }
        let bound = |s: &Status| s.source == holder && s.def.tags.iter().any(|t| t == DUEL_FOE);
        if self.units[by].statuses.iter().any(bound) {
            return false;
        }
        let stands = self.alive_units.iter().any(|&u| self.units[u].statuses.iter().any(bound));
        if !stands {
            self.end_tagged(holder, &[DUEL]);
            return false;
        }
        self.emit_immune(by, holder, DUEL);
        true
    }

    fn damage_threat(&self, user: UnitId, damage: f32, factor: f32) -> f32 {
        let mult = self.units[user].sheet.threat_mult
            * factor
            * (1.0 + self.stat(user, Stat::ThreatPct)).max(0.0);
        damage * self.rules.combat.threat_damage * mult
    }

    /// A pet's killer notices who sent it (Arnd, 2026-12-20): a little
    /// threat on the owner (`combat.threat_pet_death`), and the owner becomes
    /// its target when nobody else it fights is still standing. Aggro Off and
    /// a closed passage hide the owner as they do for any other threat.
    fn blame_pet_owner(&mut self, owner: Option<UnitId>, killer: UnitId) {
        let amount = self.rules.combat.threat_pet_death;
        let Some(owner) = owner.filter(|o| *o != killer && amount > 0.0) else {
            return;
        };
        self.aggro_with_threat(killer, owner, amount);
    }

    /// Both pet death and release honour Aggro Off and closed passages.
    /// Replace the notice point with the real amount, keeping prior threat.
    fn aggro_with_threat(&mut self, killer: UnitId, owner: UnitId, amount: f32) {
        if self.transit_blocks(killer, owner) {
            return;
        }
        let before = self.units[killer].threat.on(owner);
        self.aggro(killer, owner);
        if self.units[killer].threat.on(owner) > 0.0 {
            self.record_threat(killer, owner, ThreatChange::Set(before + amount));
        }
    }

    fn add_threat(&mut self, target: UnitId, who: UnitId, amount: f32) {
        if self.transit_blocks(who, target) {
            return;
        }
        self.record_threat(target, who, ThreatChange::Add(amount));
    }

    fn heal(&mut self, user: UnitId, rec: UnitId, amount: f32, ctx: Ctx, can_crit: bool) {
        if self.transit_blocks(user, rec) {
            return;
        }
        if !self.units[rec].alive || amount <= 0.0 {
            return;
        }
        let c = &self.rules.combat;
        let mut v = self.healed(user, rec, amount);
        let mut crit = false;
        if can_crit
            && !ctx.periodic
            && self
                .rng
                .chance(self.units[user].sheet.spell_crit + self.attr_bonus(user, Derived::Crit))
        {
            v *= c.heal_crit_mult;
            crit = true;
        }
        let max = self.max_hp(rec);
        let eff = v.min(max - self.units[rec].hp).max(0.0);
        self.units[rec].hp += eff;
        if ctx.threat_mult > 0.0 || eff > 0.0 {
            self.emit(|f| FightEvent::Healed {
                user,
                target: rec,
                amount: eff,
                crit,
                cause: f.cause(),
            });
        }
        self.units[user].metrics.healing_done += eff as f64;
        self.units[user].metrics.overheal += (v - eff) as f64;
        // Healing threat lands on every enemy that is fighting the healed unit.
        let th = eff * c.threat_heal * ctx.threat_mult;
        if th > 0.0 && !self.unnoticed(user) {
            let watchers: Vec<UnitId> = self.combat_refs.iter().copied().collect();
            for m in watchers {
                if self.foes(m, user)
                    && self.units[m].alive
                    && self.units[m].threat.on(rec) > 0.0
                {
                    self.add_threat(m, user, th);
                }
            }
        }
    }

    fn fire_procs(&mut self, holder: UnitId, other: UnitId, trigger: Trigger, ctx: Ctx) {
        self.fire_procs_of(holder, other, trigger, None, ctx);
    }

    /// `school`: the kind of damage of the hit that fires them.
    fn fire_procs_of(
        &mut self,
        holder: UnitId,
        other: UnitId,
        trigger: Trigger,
        school: Option<DamageType>,
        ctx: Ctx,
    ) {
        if ctx.depth >= 2 || !self.units[holder].alive {
            return;
        }
        let mut fire: Vec<(usize, Arc<StatusDef>)> = Vec::new();
        let hp_pct = self.units[holder].hp / self.max_hp(holder);
        for s in &self.units[holder].statuses {
            for (pi, p) in s.def.procs.iter().enumerate() {
                if p.trigger != trigger
                    || s.proc_ready[pi] > self.t
                    || (p.school.is_some() && p.school != school)
                {
                    continue;
                }
                if trigger == Trigger::OnLowHp && hp_pct >= p.hp_pct {
                    continue;
                }
                if let Some(w) = &p.when {
                    if !self.check(holder, Some(other), w) {
                        continue;
                    }
                }
                fire.push((pi, s.def.clone()));
            }
        }
        for (pi, def) in fire {
            let p = &def.procs[pi];
            if !self.rng.chance(p.chance) {
                continue;
            }
            // By id: an earlier proc may have ended a status before this one.
            let held = &mut self.units[holder].statuses;
            if let Some(s) = held.iter_mut().find(|s| s.def.id == def.id) {
                if s.proc_ready.len() > pi {
                    s.proc_ready[pi] = self.t + p.icd;
                }
            }
            *self.units[holder]
                .metrics
                .procs
                .entry(def.id.clone())
                .or_insert(0) += 1;
            let outer = if self.events.is_some() {
                self.cause.replace(Cause::Status(def.id.clone()))
            } else {
                None
            };
            let target = if self.foes(other, holder) {
                other
            } else {
                holder
            };
            let sub = Ctx {
                depth: ctx.depth + 1,
                spell: true,
                periodic: false,
                auto: false,
                threat_mult: 1.0,
            };
            self.land_proc(holder, target, p, sub);
            if self.events.is_some() {
                self.cause = outer;
            }
        }
    }

    /// What a proc does to its target and, when it reaches `around`, to the foes beside it.
    /// It wakes no mezzed foe and pulls nobody who is not fighting yet.
    fn land_proc(&mut self, holder: UnitId, target: UnitId, p: &Proc, ctx: Ctx) {
        let centre = self.units[target].pos;
        let cap = self.rules.combat.aoe.target_cap as usize;
        let near = (0..self.units.len()).filter(|&id| {
            p.around > 0.0
                && id != target
                && self.caught(holder, id, centre, p.around)
                && self.units[id].engaged
                && !self.has_cc(id, Cc::Mez)
        });
        let first = if p.trigger == Trigger::OnKill { Part::Caster } else { Part::Whole };
        let all: Vec<_> = [(target, first)].into_iter().chain(near.take(cap).map(|id| (id, Part::Area))).collect();
        for (id, part) in all {
            for fx in &p.effects {
                self.apply_effects(holder, id, &part.of(fx), ctx);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Time
    // -----------------------------------------------------------------------

    /// Advances the fight by one time step: casts, statuses, regeneration,
    /// decisions, movement and auto-attacks.
    pub fn step(&mut self) {
        let before = self.events.is_some().then(|| self.status_sets());
        self.t += self.dt;
        let active: Vec<UnitId> = self.alive_units.iter().copied().collect();
        for &id in &active {
            if !self.units[id].alive {
                continue;
            }
            self.finish_cast(id);
            self.tick_statuses(id);
            // The dead do not mend.
            if self.units[id].alive {
                self.regen(id);
            }
        }
        for &id in &active {
            if !self.units[id].alive {
                continue;
            }
            self.choose_target(id);
            self.update_close(id);
            if self.units[id].posture.is_some() {
                continue;
            }
            self.decide(id);
            self.breathe(id);
            self.move_unit(id);
            if let Some((lo, hi)) = self.bounds {
                self.units[id].pos[0] = self.units[id].pos[0].clamp(lo, hi);
            }
            self.auto_attack(id);
        }
        if self.bounds.is_some() {
            self.clamp_positions();
        }
        self.tick_ground();
        self.cause = None;
        if let Some(before) = before {
            self.statuses_gone(before);
        }
    }

    /// What lies on the ground works on whoever stands in it (`Effects::ground`).
    fn tick_ground(&mut self) {
        for d in self.ground_due() {
            for id in d.inside {
                self.cause = d.cause.clone();
                self.apply_effects(d.by, id, &d.fx.inside, GROUND);
            }
        }
    }

    fn status_sets(&self) -> Vec<(UnitId, Vec<String>)> {
        self.alive_units
            .iter()
            .copied()
            .filter(|&id| !self.units[id].statuses.is_empty())
            .map(|id| {
                (
                    id,
                    self.units[id]
                        .statuses
                        .iter()
                        .map(|s| s.def.id.clone())
                        .collect(),
                )
            })
            .collect()
    }

    /// StatusOff for every status that was there before and is not now.
    fn statuses_gone(&mut self, before: Vec<(UnitId, Vec<String>)>) {
        for (id, had) in before {
            for status in had {
                if !self.units[id].statuses.iter().any(|s| s.def.id == status) {
                    self.emit(|_| FightEvent::StatusOff { unit: id, status });
                }
            }
        }
    }

    fn finish_cast(&mut self, id: UnitId) {
        let Some(c) = &self.units[id].cast else {
            return;
        };
        if c.ends > self.t {
            return;
        }
        let c = self.units[id].cast.take().expect("checked above");
        self.units[id].metrics.casting_time += (c.ends - c.started) as f64;
        // A pet may be slain mid-cast. Stop before spending mana or
        // starting a cooldown, just as when an enemy target dies.
        let pet_lost = c.ability.requires_pet() && self.pet_of(id).is_none();
        // A targeted heal stays bound to the original ally for the cast.
        // Losing that ally must not redirect the heal or spend the cost.
        // The target has the entire wind-up to find cover. CastStopped
        // cancels the projectile before any of its hits enter the stage.
        let dodgeable = c.ability.dodgeable && c.ability.target == TargetKind::Enemy;
        let reason = if pet_lost {
            Some(CastStop::PetLost)
        } else if c.ability.caster_pulse().is_some() || c.target == id {
            None
        } else if !self.units[c.target].alive {
            Some(CastStop::TargetDead)
        } else if c.ability.target == TargetKind::Enemy && !self.can_target_foe(id, c.target) {
            Some(CastStop::InvalidTarget)
        } else if self.gap(id, c.target) > self.cast_range(id, &c.ability) + 1.0 {
            Some(CastStop::OutOfRange)
        } else if (dodgeable || c.ability.target == TargetKind::Ally) && !self.sees(id, c.target) {
            Some(CastStop::OutOfSight)
        } else if c.ability.target == TargetKind::Ally && !self.friends(id, c.target) {
            // A charm broke during the cast: the pet is a foe again.
            Some(CastStop::InvalidTarget)
        } else if self.transit_blocks(id, c.target) {
            Some(CastStop::InvalidTarget)
        } else if dodgeable && self.turned_round(id, &c.ability, c.target) {
            Some(CastStop::TurnedAway)
        } else if !self.can_pay(id, &c.ability) {
            // Songs or a foe drained the pool meanwhile.
            Some(CastStop::OutOfPower)
        } else {
            None
        };
        if let Some(reason) = reason {
            if dodgeable && !pet_lost && self.units[c.target].alive {
                self.start_cooldown(id, &c.ability);
            }
            let ability = c.ability.id.clone();
            self.emit(|_| FightEvent::CastStopped { unit: id, ability, reason });
            return;
        }
        self.finish(id, &c.ability, c.target);
    }

    fn tick_statuses(&mut self, id: UnitId) {
        let now = self.t;
        let mut due: Vec<usize> = Vec::new();
        for (i, s) in self.units[id].statuses.iter().enumerate() {
            if s.tick > 0.0 && s.next_tick <= now {
                due.push(i);
            }
        }
        for i in due {
            // An earlier tick may have ended a status (damage wakes a sleeper)
            // and moved the next ones up: never tick one that is not due.
            let Some(s) = self.units[id].statuses.get_mut(i).filter(|s| s.next_tick <= now)
            else {
                continue;
            };
            s.next_tick += s.tick;
            let (def, source, per_tick, stacks) =
                (s.def.clone(), s.source, s.per_tick, s.stacks as f32);
            if self.events.is_some() {
                self.cause = Some(Cause::Status(def.id.clone()));
            }
            match &def.periodic {
                Some(Periodic::Damage { dtype, .. }) => {
                    // Damage over time keeps ticking after its caster dies.
                    self.deal(source, id, per_tick * stacks, &auras::tick_damage(*dtype), TICK);
                }
                Some(Periodic::Heal { .. }) => {
                    self.heal(source, id, per_tick * stacks, TICK, false);
                }
                Some(Periodic::Resource { resource, .. }) => {
                    let v = per_tick * self.pool_max(id, *resource);
                    self.change_pool(id, *resource, v);
                }
                Some(Periodic::Pulse { effects, .. }) => {
                    // A pulse reaches a foe only when both are already in the
                    // fight and the foe is within a song's reach: a song never
                    // pulls. Without one, only what lands on friends happens.
                    let reach = self.rules.combat.songs.range;
                    // A friend is a pulse's mark only when the pulse does it
                    // no harm: a song's scorch is for the foe it burns.
                    let foe = |t: UnitId| self.foes(t, id);
                    let target = self.units[id].target.filter(|&t| {
                        self.units[t].alive
                            && if foe(t) {
                                self.units[t].engaged
                                    && self.units[id].engaged
                                    && self.distance(id, t) <= reach
                            } else {
                                effects.damage.is_none()
                            }
                    });
                    let friendly;
                    let (target, effects) = match target {
                        Some(t) => (t, effects.as_ref()),
                        None => {
                            friendly = without_target(effects);
                            (id, &friendly)
                        }
                    };
                    let ctx = Ctx {
                        spell: true,
                        threat_mult: 1.0,
                        depth: 1,
                        periodic: false,
                        auto: false,
                    };
                    self.apply_effects(id, target, effects, ctx_with_threat(ctx, effects));
                }
                None => {}
            }
            if !self.units[id].alive {
                return;
            }
        }
        self.check_controls(id);
        let before = self.units[id].statuses.len();
        self.units[id].statuses.retain(|s| s.ends > now);
        if before != self.units[id].statuses.len() {
            self.end_orphaned_train(id);
            self.say(|| "a status fades".to_string());
        }
        if self.units[id].charmed() && (self.pet_owner(id).is_none() || self.charm_remaining(id).is_none()) {
            self.free_charmed(id);
        }
    }

    /// Full immediately before upkeep counts as recovered. A sustained song
    /// always leaves the pool one payment below full at the end of the tick.
    fn regen(&mut self, id: UnitId) -> bool {
        let mut full = true;
        let dt = self.dt;
        let combat = self.units[id].engaged;
        let recovery = self.recovery_factor(id);
        let primary = self.regen_factor(id, true);
        let secondary = if self.units[id].sheet.pools.len() > 1 { self.regen_factor(id, false) } else { 0. };
        let u = &self.units[id];
        let in_fight = combat.then_some(u.sheet.level);
        // Flat regeneration (gear's "per 5 s"), per pool, read before the pools are borrowed.
        let mut flat = [0.0f32; 4];
        debug_assert!(u.sheet.pools.len() <= flat.len(), "more pools than flat regen slots");
        for (i, p) in u.sheet.pools.iter().take(flat.len()).enumerate() {
            flat[i] = self.stat(id, Stat::Regen(p.resource));
        }
        flat[0] += self.full_regen_bonus(id);
        // Read sheet and pools separately. Never clone the flow data per tick.
        let u = &mut self.units[id];
        for (i, p) in u.sheet.pools.iter().enumerate() {
            let max = u.sheet.pool_max[&p.resource];
            let rp = if i == 0 { primary } else { secondary };
            let rate = Recovery::new(p, max, rp, &self.rules.combat, in_fight, u.meditating);
            if let Some(cur) = u.pools.get_mut(&p.resource) {
                let mut v = (rate.per_second(*cur, max) + flat.get(i).copied().unwrap_or(0.0)) * dt;
                // A cast pays at release. Passive decay must not steal its
                // charges if combat ends mid-cast. Other drains still apply.
                if !combat && p.decay_rest > 0. {
                    let spending = u.cast.as_ref().is_some_and(|cast| {
                        cast.ability.costs.iter().any(|c| c.resource == p.resource)
                    });
                    if !spending {
                        v -= p.decay_rest * dt;
                    }
                }
                // On the primary pool only cap after songs and pets have
                // spent this tick's recovery, including at the break-even point.
                *cur = if i == 0 { (*cur + v).max(0.) } else { (*cur + v).clamp(0., max) };
                full &= !p.starts_full || *cur >= max;
            }
        }
        let max = self.cap_hp(id);
        // A training dummy (tag `no_regen`) keeps every point it lost.
        let mends = !self.units[id]
            .sheet
            .tags
            .iter()
            .any(|t| t == crate::sheet::NO_REGEN);
        // Flat health per second from gear and buffs, in a fight and out of it.
        let steady = if mends && self.units[id].alive {
            self.stat(id, Stat::Regen(Resource::Hp)).max(0.) * dt
        } else {
            0.
        };
        if !combat && mends {
            let med = self.units[id].meditating;
            let pct =
                rest_hp_pct(&self.rules.combat, med) * rest_hp_boost(|st| self.stat(id, st), med);
            let v = pct * max * dt * recovery + steady;
            self.units[id].hp = (self.units[id].hp + v).min(max);
            full &= self.units[id].hp >= max;
        } else if combat && self.units[id].alive {
            // A class power (Iron Constitution), so difficulty recovery does not slow it.
            let v = self.stat(id, Stat::HpRegenCombat).max(0.) * max * dt + steady;
            if v > 0. {
                self.units[id].hp = (self.units[id].hp + v).min(max);
            }
        }
        self.pay_upkeep(id);
        self.pay_pet_upkeep(id);
        let u = &mut self.units[id];
        if let Some(p) = u.sheet.pools.first() {
            if let Some(cur) = u.pools.get_mut(&p.resource) {
                let max = u.sheet.pool_max[&p.resource];
                *cur = cur.min(max);
                full &= !p.starts_full || *cur >= max;
            }
        }
        full
    }

    /// Upkeep per second of a status (songs) on unit `id`.
    fn upkeep_of(&self, id: UnitId, c: &Cost) -> f32 {
        let mult = (1.0 + self.stat(id, Stat::SongUpkeepPct)).max(0.0);
        let level = self.units[id].sheet.level;
        (c.from_pool(self.pool_max(id, c.resource)) + c.base_amount(level)) * mult
    }

    /// Pays this step's upkeep of the unit's statuses. When a pool cannot pay,
    /// the newest status with an upkeep from it ends, until the rest can be paid.
    fn pay_upkeep(&mut self, id: UnitId) {
        let dt = self.dt;
        loop {
            let mut need: BTreeMap<Resource, f32> = BTreeMap::new();
            for s in &self.units[id].statuses {
                if let Some(c) = &s.def.upkeep {
                    *need.entry(c.resource).or_insert(0.0) += self.upkeep_of(id, c) * dt;
                }
            }
            let short = need
                .iter()
                .find(|(r, v)| **v > self.available(id, **r) + 1e-6)
                .map(|(r, _)| *r);
            let Some(r) = short else {
                for (r, v) in need {
                    if r == Resource::Hp {
                        self.units[id].hp -= v;
                    } else if let Some(p) = self.units[id].pools.get_mut(&r) {
                        *p = (*p - v).max(0.0);
                    }
                }
                return;
            };
            let newest = self.units[id]
                .statuses
                .iter()
                .enumerate()
                .filter(|(_, s)| s.def.upkeep.as_ref().is_some_and(|c| c.resource == r))
                .max_by(|a, b| a.1.applied_at.total_cmp(&b.1.applied_at))
                .map(|(i, _)| i);
            let Some(i) = newest else { return };
            let gone = self.units[id].statuses.remove(i);
            let name = self.units[id].sheet.name.clone();
            self.say(|| format!("{name} runs dry: {} ends", gone.def.id));
        }
    }

    fn threats(&self, id: UnitId) -> impl Iterator<Item = (UnitId, f32)> + '_ {
        self.units[id]
            .threat
            .iter()
            .filter(move |&(t, th)| th > 0.0 && self.can_target_foe(id, t))
    }

    pub fn has_opponent(&self, id: UnitId) -> bool {
        self.selected_foe(id).is_some() || self.threats(id).next().is_some()
    }

    fn forget_opponent(&mut self, id: UnitId, other: UnitId) -> bool {
        let u = &mut self.units[id];
        u.threat.forget(other);
        if u.target != Some(other) {
            return false;
        }
        u.target = None;
        true
    }

    /// The host proved there is no route. Never reset a second player's
    /// encounter because the first escaped behind a closed door.
    pub fn lose_unreachable_target(&mut self, id: UnitId, calm: bool) -> bool {
        let Some(t) = self.units[id].target else {
            return false;
        };
        if !calm && !self.threats(id).any(|(other, _)| other != t) {
            return false;
        }
        self.forget_opponent(id, t);
        self.choose_target(id);
        true
    }

    fn choose_target(&mut self, id: UnitId) {
        if !self.units[id].engaged {
            return;
        }
        let u = &self.units[id];
        if u.side == Side::Players {
            if let Some(o) = u.owner {
                self.choose_pet_target(o, id);
                return;
            }
            if self.people.contains_key(&id) {
                self.person_turns(id);
                return;
            }
            // A player whose target died turns to the nearest living foe (an add);
            // a real player picks their own.
            if !u.controlled && u.target.is_some_and(|t| !self.units[t].alive) {
                let next = (0..self.units.len())
                    .filter(|o| self.units[*o].alive && self.foes(*o, id))
                    .min_by(|a, b| self.distance(id, *a).total_cmp(&self.distance(id, *b)));
                if let Some(n) = next {
                    self.set_target(id, n);
                }
            }
            return;
        }
        if self.t < u.idle_until {
            return;
        }
        if let Some(other) = self.turned_foe(id) {
            self.units[id].target = Some(other);
            return;
        }
        let c = &self.rules.combat;
        let cur = self.selected_foe(id);
        let mut best: Option<(UnitId, f32)> = None;
        for (o, th) in self.threats(id) {
            if best.is_none_or(|b| th > b.1) {
                best = Some((o, th));
            }
        }
        let new = match (cur, best) {
            (None, Some((b, _))) => Some(b),
            (Some(c0), Some((b, bt))) if b != c0 => {
                let flip = if self.gap(id, b) <= u.sheet.reach + 0.5 {
                    c.threat_flip_melee
                } else {
                    c.threat_flip_ranged
                };
                if bt > u.threat.on(c0) * flip || u.threat.on(c0) <= 0.0 {
                    Some(b)
                } else {
                    Some(c0)
                }
            }
            (cur, None) => {
                // Only a single-encounter simulation may assume any player is
                // involved after Feign. In the world, the host rechecks notice
                // range and standing after a mob loses its last real threat.
                if cur.is_none() && self.space.is_none() {
                    let p = (0..self.units.len()).find(|o| {
                        self.units[*o].alive
                            && self.units[*o].side == Side::Players
                            && self.units[*o].owner.is_none()
                            && !self.unnoticed(*o)
                    });
                    if let Some(p) = p {
                        self.record_threat(id, p, ThreatChange::Notice);
                    }
                    p
                } else {
                    cur
                }
            }
            (cur, _) => cur,
        };
        self.units[id].target = new;
        if new.is_some() && self.units[id].side == Side::Mobs {
            self.combat_refs.insert(id);
        }
    }

    /// One rotation gate for rules actors and guests choosing an intent.
    fn rotation_allows(&self, id: UnitId, step: &RotationStep) -> bool {
        let u = &self.units[id];
        // A ranged guest can join an existing fight from outside melee reach.
        // Inspecting a target or following a leader past an idle mob is safe.
        let assisting = u.controlled
            && u.auto_attacking()
            && self.selected_foe(id).is_some_and(|t| self.units[t].engaged);
        (u.engaged
            || assisting
            || u.sheet
                .abilities
                .iter()
                .any(|a| a.id == step.ability && a.target != TargetKind::Enemy))
            && step.when.iter().all(|c| self.check(id, u.target, c))
            && !self.kiting_forbids_cast(id, &step.ability)
            && !self.wastes_a_hold(id, &step.ability)
    }

    /// The first usable entry on a guest's copy of its own class rotation.
    /// No state change. The host still checks and applies the resulting intent.
    pub fn suggested_ability(&self, id: UnitId) -> Option<&str> {
        self.suggested_ability_if(id, |_| true)
    }

    /// Following a leader can end a sustained effect, never start one.
    /// Keep the decision in the same class rotation as solo combat.
    pub fn suggested_upkeep_release(&self, id: UnitId) -> Option<&str> {
        let u = self.units.get(id)?;
        if u.engaged || !u.statuses.iter().any(|s| s.def.upkeep.is_some()) {
            return None;
        }
        self.suggested_ability_if(id, |a| {
            self.switch_is_on(id, &a.effects)
                && a.effects.statuses.iter().any(|s| s.upkeep.is_some())
        })
    }

    /// Skip tactics inappropriate to the party's circumstances but keep
    /// the rotation, requirements and visibility checks in the rules.
    pub fn suggested_ability_if(
        &self,
        id: UnitId,
        allow: impl Fn(&Ability) -> bool,
    ) -> Option<&str> {
        let u = self.units.get(id)?;
        if !u.alive || u.casting() || self.disabled(id) {
            return None;
        }
        let mut visible = None;
        u.sheet.rotation.iter().find_map(|step| {
            if !self.rotation_allows(id, step) {
                return None;
            }
            let a = u.sheet.abilities.iter().find(|a| a.id == step.ability)?;
            if !allow(a) {
                return None;
            }
            self.can_use(id, a, None, &mut visible)
                .ok()
                .map(|_| a.id.as_str())
        })
    }

    fn decide(&mut self, id: UnitId) {
        // Whoever is played by a person does what comes to their mind; all
        // others go by their rotation, step by step.
        let played = self.people.contains_key(&id).then(|| self.person_wishes(id));
        if played.is_none() && !self.rotation_runs(id) {
            return;
        }
        let steps = self.units[id].sheet.rotation.clone();
        for i in 0..played.as_ref().map_or(steps.len(), Vec::len) {
            let wish = match &played {
                Some(wishes) => Some((wishes[i].0.as_str(), wishes[i].1)),
                None => self.step_wish(id, &steps[i]),
            };
            let Some((ability, target)) = wish else { continue };
            match self.use_ability(id, ability, target) {
                Ok(_) => return,
                Err(Refused::Unsupported(why)) => {
                    self.units[id]
                        .metrics
                        .refused
                        .entry(format!("{ability} (unsupported: {why})"))
                        .and_modify(|n| *n += 1)
                        .or_insert(1);
                }
                Err(_) => {}
            }
        }
    }

    /// Whether `id` goes by its rotation now.
    fn rotation_runs(&self, id: UnitId) -> bool {
        let u = &self.units[id];
        let waits = u.side == Side::Mobs && (!u.engaged || self.t < u.idle_until);
        u.cast.is_none() && !self.disabled(id) && !u.controlled && !waits
    }

    /// What a step of the rotation asks for now: its ability, and at whom.
    fn step_wish<'s>(&self, id: UnitId, step: &'s RotationStep) -> Option<(&'s str, Option<UnitId>)> {
        // What is not ready is not thought about: a condition may look round
        // for friends.
        if self.units[id].cooldown_left(&step.ability, self.t) > 1e-4 || !self.rotation_allows(id, step) {
            return None;
        }
        let target = self.aimed_at(id, step.aim);
        (target.is_some() || step.aim == Aim::Foe).then_some((step.ability.as_str(), target))
    }

    /// Whether `id` kites `t`: its behaviour kites, and `t` is hard enough
    /// (`Behaviour::kite_from_delta`).
    fn kites(&self, id: UnitId, t: UnitId) -> bool {
        let b = &self.units[id].sheet.behaviour;
        if !b.kite {
            return false;
        }
        let Some(from) = b.kite_from_delta else {
            return true;
        };
        let ts = &self.units[t].sheet;
        let delta = ts.level as i32 - self.units[id].sheet.level as i32;
        delta >= from
            || ts
                .rank
                .is_some_and(|r| r != Rank::Standard && r != Rank::Minion)
    }

    /// A kiter does not start a cast its chaser would interrupt by arriving:
    /// it keeps running and uses instants instead.
    fn kiting_forbids_cast(&self, id: UnitId, ability: &str) -> bool {
        if self.people.contains_key(&id) {
            return self.person_must_move(id, ability);
        }
        let u = &self.units[id];
        let Some(t) = u.target else {
            return false;
        };
        if !self.kites(id, t) {
            return false;
        }
        let Some(ab) = u.sheet.abilities.iter().find(|a| a.id == ability) else {
            return false;
        };
        if ab.cast <= 0.0 || ab.cast_while_moving {
            return false;
        }
        let Some(t) = u.target.filter(|t| self.units[*t].alive) else {
            return false;
        };
        if self.units[t].target != Some(id)
            || !self.can_move(t)
            || self.disabled(t)
            || self.has_cc(t, Cc::Fear)
        {
            return false;
        }
        let (my_speed, its_speed) = (self.speed(id), self.speed(t));
        if its_speed >= my_speed * 0.95 || its_speed <= 0.0 {
            return false;
        }
        if let Some((lo, hi)) = self.bounds {
            let away = (self.units[id].pos[0] - self.units[t].pos[0]).signum();
            let p = self.units[id].pos[0];
            if (away < 0.0 && p <= lo + 0.5) || (away > 0.0 && p >= hi - 0.5) {
                return false;
            }
        }
        let cast = ab.cast / (1.0 + self.haste(id, Stat::SpellHaste));
        let arrives = (self.gap(id, t) - self.units[t].sheet.reach).max(0.0) / its_speed;
        arrives < cast + 0.3
    }

    /// Forced flight overrides steering until fear ends. Engine carries
    /// controlled players through collision, the simulation moves the rest.
    pub fn fear_velocity(&self, id: UnitId) -> Option<Pos> {
        let src = self.units[id]
            .statuses
            .iter()
            .find(|s| s.def.cc == Some(Cc::Fear))
            .map(|s| s.source)?;
        if !self.can_move(id) || src >= self.units.len() {
            return Some([0.; 3]);
        }
        let speed = self.speed(id);
        Some(self.toward(src, id).map(|d| d * speed))
    }

    fn move_unit(&mut self, id: UnitId) {
        if self.units[id].controlled {
            return;
        }
        if let Some(v) = self.fear_velocity(id) {
            self.shift(id, v, self.dt);
            return;
        }
        if self.person_moves(id) || !self.can_follow(id) {
            return;
        }
        let speed = self.speed(id) * self.dt;
        if !self.units[id].engaged
            && (self.units[id].side == Side::Mobs || self.units[id].owner.is_some())
        {
            return;
        }
        if self.units[id].side == Side::Mobs && self.t < self.units[id].idle_until {
            return;
        }
        let Some(t) = self.units[id].target.filter(|t| self.units[*t].alive) else {
            return;
        };
        self.pet_dives(id);
        let d = self.distance(id, t);
        let b = &self.units[id].sheet.behaviour;
        let mut want = b.preferred_range.max(0.5);
        // Near enough but behind something: it comes on until it sees.
        if d <= want && !self.sees(id, t) {
            want = 0.5;
        }
        let dir = self.toward(id, t);
        let impaired = !self.can_move(t)
            || self.has_cc(t, Cc::Fear)
            || self.disabled(t)
            || self.speed(t) < self.speed(id) * 0.8;
        if self.kites(id, t) && impaired && d < want - 0.5 {
            self.shift(id, dir, -speed.min(want - d));
        } else if d > want {
            // Over or under its foe it stops: past it, it would shake to and fro.
            let (a, b) = (self.units[id].pos, self.units[t].pos);
            self.shift(id, dir, speed.min(d - want + 0.1).min(solvane_base::flat::dist(a, b)));
        }
    }

    fn auto_attack(&mut self, id: UnitId) {
        let Some(t) = self.selected_foe(id) else {
            return;
        };
        // A deliberate swing starts a fight even if one side is already busy.
        let u = &self.units[id];
        if (!u.engaged || !self.units[t].engaged)
            && u.controlled
            && u.swings == Swings::On
            && u.cast.is_none()
        {
            let reach = self.arms(id).reach;
            if self.gap(id, t) <= reach + 0.05 && self.sees(id, t) {
                self.aggro(t, id);
            }
        }
        let u = &self.units[id];
        // An automatic defensive swing must not wake a sleeper. Deliberate
        // attacks can still break control.
        if u.swings == Swings::Defend && self.has_cc(t, Cc::Mez) {
            return;
        }
        if u.swings == Swings::Defend
            && !self.holds_family_threat(t, id)
            && !self.unnoticed(id)
        {
            return;
        }
        if !u.engaged || !u.auto_attacking() || u.cast.is_some() || self.disabled(id) || self.runs(id) {
            return;
        }
        if self.units[id].side == Side::Mobs && self.t < self.units[id].idle_until {
            return;
        }
        if self.units[id].swing_ready > self.t {
            return;
        }
        let arms = self.arms(id);
        if self.gap(id, t) > arms.reach + 0.05 {
            return;
        }
        if !self.sees(id, t) {
            return;
        }
        let delay = arms.delay / (1.0 + self.haste(id, Stat::MeleeHaste));
        self.units[id].swing_ready = self.t + delay.max(0.2);
        self.units[id].metrics.swings += 1;
        self.emit(|_| FightEvent::Swing {
            unit: id,
            target: t,
        });
        self.cause = None;
        let d = Damage {
            amount: Amount {
                weapon: 1.0,
                ..Default::default()
            },
            dtype: arms.dtype,
            use_pet_damage_type: false,
            hits: 1,
            unresistable: false,
            armor_pierce: 0.0,
            bonus: vec![],
            lifesteal: 0.0,
            crit_chance: 0.0,
        };
        let ctx = Ctx {
            spell: false,
            threat_mult: 1.0,
            depth: 0,
            periodic: false,
            auto: true,
        };
        self.hit(id, t, &d, ctx);
    }
}

/// An effects record that does nothing (no pull for an empty record).
fn fx_is_empty(fx: &Effects) -> bool {
    fx.damage.is_none()
        && fx.heal.is_none()
        && fx.statuses.is_empty()
        && fx.resources.is_empty()
        && fx.threat.is_none()
        && !fx.interrupt
        && fx.movement.is_none()
        && fx.cleanse.is_none()
        && fx.ground.is_none()
}

fn ctx_with_threat(ctx: Ctx, fx: &Effects) -> Ctx {
    match &fx.threat {
        Some(t) if t.mult > 0.0 => Ctx {
            threat_mult: t.mult,
            ..ctx
        },
        _ => ctx,
    }
}

/// What of a pulse's effects can happen without a target: everything that
/// lands on the user or its friends.
/// The part of an area ability that lands on each foe it catches: the
/// user's own share (a heal on the user, a pool gain, a summon, cooldowns,
/// a charge) comes once, with the main target.
fn area_part(fx: &Effects) -> Effects {
    Effects {
        damage: fx.damage.clone(),
        heal: fx.heal.clone().filter(|h| h.on == Who::Target),
        statuses: fx
            .statuses
            .iter()
            .filter(|s| s.on == Who::Target)
            .cloned()
            .collect(),
        resources: fx
            .resources
            .iter()
            .filter(|r| r.on == Who::Target)
            .cloned()
            .collect(),
        threat: fx.threat.clone(),
        interrupt: fx.interrupt,
        movement: fx.movement.as_ref().map(|m| MovementFx {
            self_move: 0.0,
            behind_target: false,
            ..m.clone()
        }),
        cleanse: fx.cleanse.clone().filter(|c| c.on == Who::Target),
        quiet: fx.quiet,
        school: fx.school,
        ..Effects::default()
    }
}

/// Everything but [`area_part`]: what a self-centred area ability does to its user.
fn caster_part(fx: &Effects) -> Effects {
    let mut f = without_target(fx);
    f.damage = None;
    f
}

/// Which share of an ability lands ([`Fight::land_part`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Whole,
    Area,
    Caster,
}

impl Part {
    fn of(self, fx: &Effects) -> Cow<'_, Effects> {
        match self {
            Part::Whole => Cow::Borrowed(fx),
            Part::Area => Cow::Owned(area_part(fx)),
            Part::Caster => Cow::Owned(caster_part(fx)),
        }
    }
}

fn without_target(fx: &Effects) -> Effects {
    let mut f = fx.clone();
    f.damage = None;
    f.movement = None;
    f.threat = None;
    f.interrupt = false;
    f.statuses.retain(|s| s.on != Who::Target);
    f.resources.retain(|r| r.on != Who::Target);
    if f.heal.as_ref().is_some_and(|h| h.on == Who::Target) {
        f.heal = None;
    }
    if f.cleanse.as_ref().is_some_and(|c| c.on == Who::Target) {
        f.cleanse = None;
    }
    f
}

#[cfg(test)]
mod flow_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_base::flat;

    #[test]
    fn bell_checks_each_player_at_the_toll() {
        // The pier shelters the negative side of the landing.
        struct Landing;
        impl Space for Landing {
            fn distance(&self, a: Pos, b: Pos) -> f32 {
                flat::dist([a[0], a[1]], [b[0], b[1]])
            }
            fn sees(&self, _: Pos, to: Pos) -> bool {
                to[0] >= 0.
            }
        }
        let r = crate::test_rules();
        let sheet = r.boss_sheet("lady_isolde", "normal").unwrap();
        let mut f = Fight::new(&r, 13, r.combat.tick);
        f.set_space(Landing);
        f.enable_events();
        let boss = f.add_unit(sheet.clone(), Side::Mobs, 0.);
        let mark = f.add_unit(sheet.clone(), Side::Players, 1.);
        let near = f.add_unit(sheet.clone(), Side::Players, 2.);
        let edge = f.add_unit(sheet.clone(), Side::Players, 15.);
        let far = f.add_unit(sheet.clone(), Side::Players, 15.01);
        let below = f.add_unit_at(sheet.clone(), Side::Players, [1., -4.5, 0.]);
        let friend = f.add_unit(sheet.clone(), Side::Mobs, 3.);
        let dead = f.add_unit(sheet.clone(), Side::Players, 4.);
        f.lay_dead(dead);
        let quiet = f.add_unit(sheet, Side::Players, 5.);
        f.set_aggro_off(quiet, true);
        let bell = "tolling_bell";
        assert_eq!(
            f.use_ability(boss, bell, Some(quiet)),
            Err(Refused::NoTarget)
        );
        assert_eq!(f.use_ability(boss, bell, Some(below)), Err(Refused::Range));
        assert_eq!(f.use_ability(boss, bell, Some(far)), Err(Refused::Range));
        assert_eq!(f.use_ability(boss, bell, Some(mark)), Ok(Used::Casting));
        let (ab, _, _, duration) = f.unit(boss).cast_bar(f.time()).unwrap();
        assert_eq!(ab.caster_pulse().unwrap().radius, 15.);
        assert_eq!(duration, 2.5);
        f.set_pos(mark, [-1., 0., 0.]);
        f.t = duration - 0.1;
        f.finish_cast(boss);
        assert!(f.unit(boss).casting() && f.fear_velocity(near).is_none());
        f.t = duration;
        f.finish_cast(boss);
        let events = f.take_events();
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, FightEvent::Used { .. }))
                .count(),
            1
        );
        for id in [near, edge] {
            assert!(f.fear_velocity(id).unwrap()[0] > 0.);
            assert_eq!(f.status_remaining(id, "bell_dread"), Some(4.));
        }
        for id in [mark, far, below, friend, boss, dead, quiet] {
            assert!(f.fear_velocity(id).is_none());
        }
        assert_eq!(f.unit(boss).cooldown_left(bell, f.time()), 24.);
        assert_eq!(
            f.use_ability(boss, bell, Some(near)),
            Err(Refused::Cooldown)
        );
        f.reset(boss);
        assert!(f.fear_velocity(near).is_none());
        f.use_ability(boss, bell, Some(near)).unwrap();
        f.reset(boss);
        f.t += duration;
        f.finish_cast(boss);
        assert!(!f.unit(boss).casting() && f.fear_velocity(near).is_none());
        assert_eq!(f.unit(boss).cooldown_left(bell, f.time()), 0.);

        // The same cast with ordinary AoE metadata stays single-target.
        let mut ordinary = r.boss_sheet("lady_isolde", "normal").unwrap();
        let ab = Arc::make_mut(
            ordinary
                .abilities
                .iter_mut()
                .find(|a| a.id == bell)
                .unwrap(),
        );
        ab.aoe = Some(serde_json::from_str(r#"{"radius":15}"#).unwrap());
        ab.range = 15.;
        let other = f.add_unit(ordinary, Side::Mobs, 0.);
        f.use_ability(other, bell, Some(near)).unwrap();
        f.t += duration;
        f.finish_cast(other);
        assert!(f.fear_velocity(near).is_some());
        assert!(f.fear_velocity(edge).is_none());
    }

    #[test]
    fn ironmaw_shows_the_cleave_and_lets_the_target_escape() {
        let r = crate::test_rules();
        let sheet = r.boss_sheet("war_chief_ironmaw", "normal").unwrap();
        for escape in [false, true] {
            let mut f = Fight::new(&r, 7, 0.05);
            f.enable_events();
            let boss = f.add_unit(sheet.clone(), Side::Mobs, 0.0);
            let player = f.add_unit(sheet.clone(), Side::Players, 1.0);
            f.use_ability(boss, "concord_cleave", Some(player)).unwrap();
            let (ability, target, elapsed, seconds) = f.unit(boss).cast_bar(f.time()).unwrap();
            assert_eq!(ability.name, "Concord Cleave");
            assert_eq!(target, player);
            assert_eq!(elapsed, 0.0);
            assert!(seconds >= 1.5);
            f.t += seconds / 2.0;
            f.finish_cast(boss);
            assert!(f.unit(boss).casting());
            if escape {
                f.set_pos(player, [12.0, 0.0, 0.0]);
            }
            f.t += seconds / 2.0;
            f.finish_cast(boss);
            assert!(!f.unit(boss).casting());
            let events = f.take_events();
            assert_eq!(
                events.iter().any(|e| matches!(e, FightEvent::Used {
                    unit, ability, .. } if *unit == boss && ability == "concord_cleave"
                )),
                !escape
            );
            assert_eq!(
                events.iter().any(|e| matches!(e,
                    FightEvent::CastStopped { unit, .. } if *unit == boss
                )),
                escape
            );
        }
    }

    #[test]
    fn allied_casts_bind_a_living_friend_and_keep_the_solo_fallback() {
        let r = crate::test_rules();
        let mut f = Fight::new(&r, 7, 0.05);
        f.set_space(Line);
        let gear = crate::GearSpec {
            ilvl: 1,
            rarity: crate::data::Rarity::Uncommon,
        };
        let mut sheet = r
            .player_sheet("cleric", "human", 4, gear, "normal")
            .unwrap();
        let mend = sheet
            .abilities
            .iter_mut()
            .find(|a| a.id == "sacred_mend")
            .unwrap();
        let spell = Arc::make_mut(mend);
        spell.target = TargetKind::Ally;
        spell.effects.heal.as_mut().unwrap().on = Who::Target;
        spell.range = 20.0;
        spell.cooldown = 0.0;
        let healer = f.add_unit(sheet.clone(), Side::Players, 0.0);
        let friend = f.add_unit(sheet.clone(), Side::Players, 2.0);
        let foe = f.add_unit(sheet, Side::Mobs, 1.0);
        for id in [healer, friend, foe] {
            f.harm(id, 20.0, Cause::Swing);
        }
        let health = [healer, friend, foe].map(|id| f.unit(id).hp());
        let preview = |f: &Fight| {
            f.ability_states_on(healer, Some(friend))
                .find(|(a, _)| a.id == "sacred_mend")
                .unwrap()
                .1
                .usable
        };
        assert!(preview(&f));
        assert_eq!(
            f.use_ability(healer, "solar_bolt", Some(friend)),
            Err(Refused::NoTarget)
        );
        f.use_ability(healer, "sacred_mend", Some(friend)).unwrap();
        f.set_target(healer, foe);
        f.set_time(5.0);
        f.finish_cast(healer);
        assert!(f.unit(friend).hp() > health[1]);
        assert_eq!(f.unit(healer).hp(), health[0]);
        let mana = f.unit(healer).pool(Resource::Mana);
        f.use_ability(healer, "sacred_mend", Some(friend)).unwrap();
        f.set_pos(friend, [25.0, 0.0, 0.0]);
        f.set_time(10.0);
        f.finish_cast(healer);
        assert_eq!(f.unit(healer).pool(Resource::Mana), mana);
        assert!(!preview(&f));
        assert_eq!(
            f.use_ability(healer, "sacred_mend", Some(friend)),
            Err(Refused::Range)
        );
        f.lay_dead(friend);
        assert_eq!(
            f.use_ability(healer, "sacred_mend", Some(friend)),
            Err(Refused::NoTarget)
        );
        f.use_ability(healer, "sacred_mend", None).unwrap();
        f.set_time(15.0);
        f.finish_cast(healer);
        assert!(f.unit(healer).hp() > health[0]);
        assert_eq!(f.unit(foe).hp(), health[2]);
    }

    #[test]
    fn teaching_a_spell_early_can_preserve_its_later_mana_cost() {
        let r = crate::test_rules();
        let mut f = Fight::new(&r, 7, 0.05);
        let gear = crate::GearSpec {
            ilvl: 1,
            rarity: crate::data::Rarity::Uncommon,
        };
        let sheet = r
            .player_sheet("magician", "elf", 16, gear, "normal")
            .unwrap();
        let user = f.add_unit(sheet, Side::Players, 0.0);
        let mut spell = f.unit(user).sheet().abilities[0].as_ref().clone();
        let cost = Cost {
            resource: Resource::Mana,
            amount: 10.0,
            pct_of_max: 0.0,
            starter_amount: None,
            pct_of_base: 0.0,
            base_pool: None,
        };
        spell.level = 8;
        spell.mana_cost_level = None;
        let original = f.cost_value(user, &spell, &cost);
        spell.level = 1;
        assert!(f.cost_value(user, &spell, &cost) > original);
        spell.mana_cost_level = Some(8);
        assert_eq!(f.cost_value(user, &spell, &cost), original);
        assert_eq!(r.combat.cost_at(&spell, &cost, 16).amount, original);
        assert_eq!(r.combat.cost_at(&spell, &cost, 8), cost);
        let edge = Cost {
            resource: Resource::Edge,
            amount: 3.0,
            pct_of_max: 0.1,
            starter_amount: None,
            pct_of_base: 0.0,
            base_pool: None,
        };
        assert_eq!(r.combat.cost_at(&spell, &edge, 16), edge);

        let mut discounted = Cost {
            starter_amount: Some(5.0),
            ..cost.clone()
        };
        for level in [1, 2, 8, 14, 15, 60] {
            let base = r.combat.cost_at(&spell, &cost, level).amount;
            let ratio = r.combat.cost_at(&spell, &discounted, level).amount / base;
            let expected = 0.5 + 0.5 * (level - 1).min(14) as f32 / 14.0;
            assert!((ratio - expected).abs() < 1e-5);
        }
        discounted.scale_by(2.0);
        assert_eq!(
            r.combat.cost_at(&spell, &discounted, 1),
            r.combat.cost_at(&spell, &cost, 1)
        );
        assert_eq!(
            r.combat.cost_at(&spell, &discounted, 16).amount,
            original * 2.0
        );
    }

    #[test]
    fn saved_summon_stays_with_its_owner_until_replaced_or_killed() {
        let r = crate::test_rules();
        let mut f = Fight::new(&r, 7, 0.05);
        let gear = crate::GearSpec {
            ilvl: 1,
            rarity: crate::data::Rarity::Uncommon,
        };
        let mage = |level| {
            r.player_sheet("magician", "elf", level, gear, "normal")
                .unwrap()
        };
        let owner = f.add_unit(mage(1), Side::Players, 0.0);
        let foe = f.add_unit(mage(1), Side::Mobs, 8.0);
        assert!(f.restore_pet(owner, "spirit_wolf").is_err());
        let p = f.restore_pet(owner, "earth_elemental").unwrap();
        assert!(f.restore_pet(owner, "earth_elemental").is_err());
        f.set_target(owner, foe);
        f.move_unit(p);
        assert_eq!(f.unit(p).pos(), f.unit(owner).pos());
        f.harm(p, f.max_hp(p) * 0.25, Cause::Swing);
        f.set_sheet(owner, mage(2));
        assert_eq!(f.unit(p).sheet().level, 2);
        assert!((f.unit(p).hp() / f.max_hp(p) - 0.75).abs() < 1e-5);
        f.aggro(foe, p);
        f.calm();
        assert!(f.unit(owner).engaged());
        let next = f.summon(owner, "earth_elemental").unwrap();
        assert!(!f.unit(p).alive() && !f.unit(p).engaged());
        assert_ne!(f.unit(foe).target(), Some(p));
        assert_eq!(f.pet_of(owner), Some(next));
        f.harm(owner, f.max_hp(owner), Cause::Swing);
        assert!(!f.unit(next).alive());
        assert_eq!(f.pet_of(owner), None);
        assert!(f.restore_pet(owner, "earth_elemental").is_err());
    }

    #[test]
    fn aggro_off_drops_a_summon_without_resetting_the_other_players_fight() {
        let r = crate::test_rules();
        let mut f = Fight::new(&r, 7, 0.05);
        f.set_space(Line);
        let sheet = r.pet_sheet("earth_elemental", 1).unwrap();
        let owner = f.add_unit(sheet.clone(), Side::Players, 1.);
        let pet = f.summon(owner, "earth_elemental").unwrap();
        let ally = f.add_unit(sheet, Side::Players, 2.);
        let corvus = r.boss_sheet("apothecary_general_corvus", "normal").unwrap();
        let mut mist = corvus
            .abilities
            .iter()
            .find(|a| a.id == "blight_mist")
            .unwrap()
            .effects
            .statuses[0]
            .clone();
        mist.unresistable = true;
        let boss = f.add_unit(corvus, Side::Mobs, 0.);
        for target in [pet, owner, ally] {
            f.aggro(boss, target);
        }
        assert_eq!(f.unit(boss).target(), Some(pet));
        f.apply_status(boss, owner, &mist, test_ctx());
        let full = f.unit(owner).hp();
        f.set_aggro_off(owner, true);
        assert!(f.unit(boss).engaged());
        assert_eq!(f.unit(boss).target(), Some(ally));
        assert_eq!(f.unit(boss).threat_on(owner), 0.);
        assert_eq!(f.unit(boss).threat_on(pet), 0.);
        let tick = f.units[owner]
            .statuses
            .iter()
            .find(|s| s.def.id == mist.id)
            .unwrap()
            .next_tick;
        f.t = tick;
        f.tick_statuses(owner);
        assert_eq!(f.unit(owner).hp(), full);
        f.set_aggro_off(owner, false);
        f.t += tick;
        f.tick_statuses(owner);
        assert!(f.unit(owner).hp() < full);
    }

    #[test]
    fn a_guard_losing_its_foe_never_inherits_a_strangers_fight() {
        let r = crate::test_rules();
        let mut f = Fight::new(&r, 7, 0.05);
        f.set_space(Line);
        let sheet = r.pet_sheet("earth_elemental", 1).unwrap();
        let stranger = f.add_unit(sheet.clone(), Side::Players, 1.0);
        let other = f.add_unit(sheet.clone(), Side::Mobs, 2.0);
        let guard = f.add_unit(sheet.clone(), Side::Mobs, 0.0);
        let bandit = f.add_unit(sheet.clone(), Side::Mobs, 0.5);
        f.set_team(guard, 1);
        f.set_team(bandit, 2);
        f.set_feud(1, 2, true);
        f.aggro(other, stranger);
        f.aggro(guard, bandit);
        assert_eq!(f.unit(guard).target(), Some(bandit));
        f.lay_dead(bandit);
        f.choose_target(guard);
        assert_eq!(f.unit(guard).target(), None);
        assert_eq!(f.unit(guard).threat_on(stranger), 0.0);

        // A real threat survives someone else's successful Feign Death.
        let puller = f.add_unit(sheet.clone(), Side::Players, 0.5);
        let helper = f.add_unit(sheet, Side::Players, 1.0);
        f.aggro(guard, puller);
        f.aggro(guard, helper);
        let wipe = ThreatFx {
            wipe: true,
            ..Default::default()
        };
        f.apply_threat_fx(puller, guard, &wipe);
        f.choose_target(guard);
        assert_eq!(f.unit(guard).target(), None);
        f.set_time(r.combat.reacquire + 0.1);
        f.choose_target(guard);
        assert_eq!(f.unit(guard).target(), Some(helper));
        assert_eq!(f.unit(guard).threat_on(puller), 0.0);
    }

    #[test]
    fn switching_targets_mid_fight_never_turns_a_summon_on_its_party() {
        let r = crate::test_rules();
        let mut f = Fight::new(&r, 7, 0.05);
        f.enable_events();
        let gear = crate::GearSpec {
            ilvl: 1,
            rarity: crate::data::Rarity::Uncommon,
        };
        let mage = r
            .player_sheet("magician", "elf", 1, gear, "normal")
            .unwrap();
        f.set_space(Line);
        let guard = f.add_unit(mage.clone(), Side::Mobs, 0.6);
        let owner = f.add_unit(mage.clone(), Side::Players, 0.0);
        let friend = f.add_unit(mage.clone(), Side::Players, 0.5);
        let enemy = f.add_unit(mage, Side::Mobs, 0.5);
        f.set_controlled(owner, true);
        f.set_auto_attack(owner, true);
        f.set_target(owner, friend);
        f.summon(owner, "earth_elemental").unwrap();
        let pet = f.pet_of(owner).unwrap();
        assert_eq!(f.unit(pet).target(), None);
        f.set_target(owner, enemy);
        f.aggro(enemy, owner);
        assert!(f.unit(pet).engaged());
        for ally in [friend, pet, owner] {
            f.set_target(owner, ally);
            f.choose_target(pet);
            assert_eq!(f.unit(owner).target(), Some(ally));
            assert!(!f.pet_can_attack(owner));
            assert!(!f.command_pet(owner, PetCommand::Attack));
            assert_eq!(f.unit(pet).target(), Some(enemy));
            f.auto_attack(owner);
            f.auto_attack(pet);
        }
        f.set_auto_attack(owner, false);
        f.set_target(owner, guard);
        assert_eq!(f.unit(pet).target(), Some(enemy));
        f.choose_target(pet);
        f.auto_attack(pet);
        assert_eq!(f.unit(pet).target(), Some(enemy));
        assert!(!f.unit(guard).engaged());
        let events = f.take_events();
        assert!(events.iter().any(|e| matches!(
            e, FightEvent::Swing { unit, target } if *unit == pet && *target == enemy
        )));
        assert!(!events.iter().any(|e| matches!(
            e, FightEvent::Swing { target, .. } | FightEvent::Hit { target, .. } if *target != enemy
        )));
        f.set_auto_attack(owner, true);
        f.auto_attack(owner);
        f.choose_target(pet);
        assert!(f.unit(guard).engaged());
        assert_eq!(f.unit(pet).target(), Some(enemy));
        assert!(f.command_pet(owner, PetCommand::Attack));
        assert_eq!(f.unit(pet).target(), Some(guard));
    }

    #[test]
    fn step_with_many_dead_units_tracks_status_expiry_cleanly() {
        let r = crate::test_rules();
        let mut f = Fight::new(r, 7, 0.05);
        f.enable_events();
        f.set_bounds(-50.0, 50.0);
        let sheet = r.pet_sheet("earth_elemental", 1).unwrap();
        let live = f.add_unit(sheet.clone(), Side::Players, 80.0);
        let mut dead_sheet = sheet;
        dead_sheet.name.clear();
        dead_sheet.abilities.clear();
        dead_sheet.rotation.clear();
        dead_sheet.tags.clear();
        for _ in 0..5_000 {
            let u = f.add_unit(dead_sheet.clone(), Side::Mobs, 10.0);
            f.lay_dead(u);
        }
        f.give_status(
            live,
            &StatusDef {
                id: "short_mark".into(),
                duration: 0.10,
                cc: None,
                on: Who::Caster,
                toggle: false,
                tags: vec![],
                mods: vec![],
                periodic: None,
                absorb: None,
                upkeep: None,
                procs: vec![],
                group: None,
                max_stacks: 1,
                break_chance_on_hit: 0.0,
                charm_break_mult: 1.0,
                resist: None,
                unresistable: true,
                form: None,
                pastime: None,
            },
        );
        let _ = f.take_events();
        assert!(f.status_remaining(live, "short_mark").is_some());
        f.step();
        assert_eq!(f.unit(live).pos()[0], 50.0, "bounds clamp still applies");
        assert!(f.status_remaining(live, "short_mark").is_some());
        f.step();
        f.step();
        assert!(f.status_remaining(live, "short_mark").is_none());
        let events = f.take_events();
        assert!(events.iter().any(|e| matches!(
            e,
            FightEvent::StatusOff { unit, status } if *unit == live && status == "short_mark"
        )));
    }
}
