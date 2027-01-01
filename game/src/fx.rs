//! How the fight is shown: the moment each event is presented, and the
//! spell effects.
//!
//! The rules settle a blow the instant a swing or an ability goes off. The
//! eye wants the blow when the weapon lands and the bolt when it arrives,
//! so the [`Stage`] holds impact events back: a swing's hit until the
//! swing clip's blow, a spell's hit until its bolt has flown from the tear to the target
//! ([`SpellFx::travel_s`], else [`BOLT_MPS`]). Everything that shows an
//! impact (the log, sounds, flinches, numbers, effects) reads the staged
//! stream; the HUD's bars read the rules.
//!
//! [`SpellFx`] is what spells look and sound like: `data/fx.json` says
//! which timelines (`game/assets/fx/`, Engine's `Fx` JSON) a delivery and
//! its resolved effects show. [`SpellFx::on_event`] plays them in stage order.

mod breath;
use crate::host::{Event, Stamped};
use crate::rifts::Rifts;
use engine::prelude::*;
use serde::Deserialize;
use solvane_rules::data::{
    Ability, Cc, DamageType, Effects, Periodic, Proc, Stat, StatMod, StatusDef, TargetKind, Trigger,
    Who,
};
use solvane_rules::fight::{Cause, Fight, FightEvent};
use solvane_rules::UnitId;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// How fast spells fly when nothing else says (m/s).
pub const BOLT_MPS: f32 = 25.0;

/// One unit's body, for effects: its entity, whether it is alive, and how
/// tall it stands (metres; the chest is about 0.7 of it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub entity: EntityId,
    pub alive: bool,
    pub height_m: f32,
}

/// Every unit's body this frame.
#[derive(Default)]
pub struct Bodies {
    // Mutate only via Bodies::creature, alongside the body for this frame.
    mouths: BTreeMap<UnitId, breath::Outlet>,
    pub units: BTreeMap<UnitId, Body>,
}

impl Bodies {
    pub fn get(&self, unit: UnitId) -> Option<Body> {
        self.units.get(&unit).copied()
    }
}

/// A cast has one origin and flight clock. Further effects are read from
/// the actual Hit, Healed and status events, including procs and augments.
/// FX, rifts and audio share this selection. No ability names belong here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Delivery<'a> {
    Summon(&'a str),
    /// A wave from the caster that hits everyone exposed around it, by its
    /// damage type or else its school.
    Pulse(Option<DamageType>),
    /// A weapon blow from a bow in the user's hands, by its damage type.
    Shot(DamageType),
    Damage(DamageType, bool),
    Periodic(DamageType),
    Heal(Who),
    Gust,
    /// Hostile magic without damage, by its school if it names one.
    Hex(Option<DamageType>),
    Ward,
}

fn lance(fight: &Fight, user: UnitId, a: &Ability) -> bool {
    fight
        .units()
        .get(user)
        .is_some_and(|u| is_lance(a, u.sheet().reach))
}

impl Delivery<'_> {
    pub(crate) fn element(self) -> Option<DamageType> {
        match self {
            Self::Damage(t, _) | Self::Periodic(t) | Self::Shot(t) => Some(t),
            Self::Pulse(t) | Self::Hex(t) => t,
            Self::Gust => Some(DamageType::Lightning),
            _ => None,
        }
    }
}

/// A skill aimed at a foe beyond arm's reach, by someone with a bow in
/// hand: it is loosed from the bow (an arrow flies, the string is drawn),
/// whatever it does on landing.
pub fn is_shot(a: &Ability, bow: bool) -> bool {
    bow && !a.spell && a.target == TargetKind::Enemy && a.range > 0.0
}

/// A magical blow struck from afar without a bow and without going to the
/// foe (a sonic lance): it flies as its damage type, like a bolt. Its reach
/// is at least twice arm's length (`clips.json` asks for the same,
/// `range_min`). A weapon's own damage (slash, pierce, blunt) is no lance.
pub fn is_lance(a: &Ability, reach_m: f32) -> bool {
    let magic = |t: DamageType| {
        !matches!(
            t,
            DamageType::Slash | DamageType::Pierce | DamageType::Blunt
        )
    };
    !a.spell
        && a.target == TargetKind::Enemy
        && a.effects.damage.as_ref().is_some_and(|d| magic(d.dtype))
        && a.range >= 2.0 * reach_m
        && a.effects
            .movement
            .as_ref()
            .is_none_or(|m| m.self_move <= 0.0)
}

/// Whom an ability's look lands on: the caster for its own wards, pulses
/// and summons, its pet for a heal on the pet, else the unit aimed at.
fn main_target(fight: &Fight, user: UnitId, a: &Ability, aimed: UnitId) -> UnitId {
    match delivery(fight, user, a) {
        Delivery::Heal(Who::Pet) => fight.cared_pet(user).unwrap_or(user),
        Delivery::Heal(Who::Caster | Who::Allies | Who::Party) | Delivery::Summon(_) => user,
        _ if a.target == TargetKind::Caster || a.caster_pulse().is_some() => user,
        _ => aimed,
    }
}

pub(crate) fn delivery<'a>(fight: &Fight, user: UnitId, a: &'a Ability) -> Delivery<'a> {
    let fx = &a.effects;
    if let Some(kind) = &fx.summon {
        return Delivery::Summon(kind);
    }
    if a.caster_pulse().is_some() {
        let t = fx.damage.as_ref().map(|d| fight.damage_type(user, d));
        return Delivery::Pulse(t.or(fx.school));
    }
    let sheet = fight.units().get(user).map(|u| u.sheet());
    let bow = sheet.is_some_and(|s| s.ranged_weapon) && !fight.fights_close(user);
    if is_shot(a, bow) {
        let weapon = sheet.map_or(DamageType::Pierce, |s| s.weapon_type);
        return Delivery::Shot(fx.damage.as_ref().map_or(weapon, |d| fight.damage_type(user, d)));
    }
    if let Some(d) = &fx.damage {
        return Delivery::Damage(fight.damage_type(user, d), d.use_pet_damage_type);
    }
    if a.target == TargetKind::Enemy {
        for s in &fx.statuses {
            if s.on == Who::Target {
                if let Some(Periodic::Damage { dtype, .. }) = s.periodic {
                    return Delivery::Periodic(dtype);
                }
            }
        }
        if fx.interrupt && fx.movement.as_ref().is_some_and(|m| m.knockback > 0.) {
            return Delivery::Gust;
        }
    }
    if let Some(h) = &fx.heal {
        return Delivery::Heal(h.on);
    }
    if a.target == TargetKind::Enemy {
        Delivery::Hex(fx.school)
    } else {
        Delivery::Ward
    }
}

/// A look for a status that changes a stat past a threshold.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModLook {
    /// The stat's name in the data (`attr` and `resist` for every one).
    pub stat: String,
    #[serde(default)]
    pub above: Option<f32>,
    #[serde(default)]
    pub below: Option<f32>,
    /// Empty: the change shows nothing, on purpose.
    pub look: String,
}

impl ModLook {
    pub(crate) fn meets(&self, m: &StatMod) -> bool {
        stat_name(m.stat) == self.stat
            && self.above.is_none_or(|a| m.value > a)
            && self.below.is_none_or(|b| m.value < b)
    }
}

/// A look for a status whose proc fires on a trigger with a kind of effect.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ProcLook {
    pub trigger: Trigger,
    /// A damage type, `heal`, `resources` or `any`.
    pub kind: String,
    /// Empty: the proc shows nothing, on purpose.
    pub look: String,
}

impl ProcLook {
    fn meets(&self, p: &Proc) -> bool {
        p.trigger == self.trigger
            && (self.kind == "any"
                || p.effects.iter().any(|e| effect_kind(e).as_deref() == Some(self.kind.as_str())))
    }
}

/// What an effect does, as the table names it: its damage type, `heal`
/// or `resources`.
fn effect_kind(e: &Effects) -> Option<String> {
    if let Some(d) = &e.damage {
        return Some(damage_key(d.dtype));
    }
    if e.heal.is_some() {
        return Some("heal".into());
    }
    (!e.resources.is_empty()).then(|| "resources".into())
}

/// Every stat's name in the data.
const STATS: [&str; 39] = [
    "attr", "max_hp_pct", "armor_pct", "damage_done_pct", "damage_taken_pct",
    "physical_taken_pct", "melee_haste", "spell_haste", "move_speed_pct", "resist",
    "resist_all", "crit_chance", "crit_damage", "attack_power", "spell_power",
    "healing_power", "healing_done_pct", "healing_taken_pct", "regen_pct", "hp_regen_pct",
    "sit_hp_pct", "hp_regen_combat", "dodge", "parry", "block", "threat_pct", "armor_pierce",
    "song_upkeep_pct", "regen", "lifesteal", "periodic_damage_pct", "bane_damage_pct",
    "pet_power_pct", "block_value", "poise", "stealth", "detection", "primary_regen_pct",
    "primary_regen_full",
];

fn stat_name(s: Stat) -> &'static str {
    let i = match s {
        Stat::Attr(_) => 0,
        Stat::MaxHpPct => 1,
        Stat::ArmorPct => 2,
        Stat::DamageDonePct => 3,
        Stat::DamageTakenPct => 4,
        Stat::PhysicalTakenPct => 5,
        Stat::MeleeHaste => 6,
        Stat::SpellHaste => 7,
        Stat::MoveSpeedPct => 8,
        Stat::Resist(_) => 9,
        Stat::ResistAll => 10,
        Stat::CritChance => 11,
        Stat::CritDamage => 12,
        Stat::AttackPower => 13,
        Stat::SpellPower => 14,
        Stat::HealingPower => 15,
        Stat::HealingDonePct => 16,
        Stat::HealingTakenPct => 17,
        Stat::RegenPct => 18,
        Stat::HpRegenPct => 19,
        Stat::SitHpPct => 20,
        Stat::HpRegenCombat => 21,
        Stat::Dodge => 22,
        Stat::Parry => 23,
        Stat::Block => 24,
        Stat::ThreatPct => 25,
        Stat::ArmorPierce => 26,
        Stat::SongUpkeepPct => 27,
        Stat::Regen(_) => 28,
        Stat::Lifesteal => 29,
        Stat::PeriodicDamagePct => 30,
        Stat::BaneDamagePct => 31,
        Stat::PetPowerPct => 32,
        Stat::BlockValue => 33,
        Stat::Poise => 34,
        Stat::Stealth => 35,
        Stat::Detection => 36,
        Stat::PrimaryRegenPct => 37,
        Stat::PrimaryRegenFull => 38,
    };
    STATS[i]
}

/// How the look of everything that lasts settles (Arnd, 2026-12-29: what is
/// more or less permanent has to be subtle). One rule for every look there is
/// and will be, by how long it stays: a rune, worn gear, a toggle, a buff of
/// half an hour, or a short one renewed again and again.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lasting {
    /// A status given for longer than this lasts; so does a look that has
    /// been up without a break for longer.
    pub from_s: f32,
    /// How long it shows in full at first, and how long it takes to settle.
    pub moment_s: f32,
    pub settle_s: f32,
    /// What is left of it by day, shared by all that have settled on a body.
    pub hint: f32,
    /// Tags whose looks stay in full, since they warn of something.
    pub kept: Vec<String>,
}

impl Lasting {
    fn kept(&self, s: &StatusDef) -> bool {
        s.cc.is_some() || s.tags.iter().any(|t| self.kept.contains(t))
    }

    /// Whether `s` is given to last.
    fn lasts(&self, s: &StatusDef) -> bool {
        !self.kept(s) && (s.toggle || s.duration > self.from_s)
    }

    /// How far a look has settled, 0 to 1, `age_s` after it came.
    fn settled(&self, stay: Stay, age_s: f32) -> f32 {
        let from = match stay {
            Stay::Lasts => self.moment_s,
            Stay::Short => self.from_s,
            Stay::Kept => return 0.,
        };
        engine::ease::smoothstep(from, from + self.settle_s, age_s)
    }

    /// How strongly a look shows that has `settled` so far, on a body where
    /// all looks together have settled by `on_body`, with the picture showing
    /// light `gain` times as bright as by day.
    pub fn strength(&self, settled: f32, on_body: f32, gain: f32) -> f32 {
        let hint = self.hint / on_body.max(1.) / gain.max(1.);
        1. + (hint - 1.) * settled
    }
}

/// How long the status behind a look is there for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stay {
    Short,
    Lasts,
    Kept,
}

/// `data/fx.json`: which effect each ability and status shows.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FxTable {
    breath: BTreeMap<DamageType, Vec<crate::fx_bodies::VolumeLook>>,
    #[serde(default)]
    pub note: String,
    /// Ability unlock levels mapped onto effect power (first to second).
    pub levels: [u32; 2],
    pub power: [f32; 2],
    /// Cast by summoned kind, including summons with no ground effect.
    #[serde(default)]
    pub summons: BTreeMap<String, String>,
    /// A wave from the caster by its damage type or school.
    #[serde(default)]
    pub caster_pulses: BTreeMap<DamageType, String>,
    #[serde(default)]
    pub periodic_damage: BTreeMap<DamageType, String>,
    pub gust: String,
    /// One ground effect per summoned kind, played on first appearance.
    #[serde(default)]
    pub arrivals: BTreeMap<String, String>,
    /// A damaging spell's effect by its damage type.
    pub damage: BTreeMap<DamageType, String>,
    /// A bow's shot by its damage type (a missile in flight); other types
    /// fall back to `damage`.
    #[serde(default)]
    pub shots: BTreeMap<DamageType, String>,
    /// Pet-infused attacks can have a different material from ordinary
    /// damage of that type, e.g. a water jet instead of frost.
    #[serde(default)]
    pub pet_damage: BTreeMap<DamageType, String>,
    /// A healing spell.
    pub heal: String,
    /// A spell at a foe that does no direct damage (curses, crowd control).
    pub hex: String,
    /// Friendly magic that lifts afflictions and leaves no status of its
    /// own to show (a cleanse), on its recipient.
    #[serde(default)]
    pub cleanse: String,
    pub afflictions: BTreeMap<DamageType, String>,
    pub regeneration: String,
    /// Aura by status tag: the first tag in this list that the status has.
    pub tags: Vec<(String, String)>,
    /// A timed pulse round its holder (a consecrated circle), by the
    /// pulse's damage type or `heal`. Songs pulse too and show by their tag.
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    /// What lies on the ground, by kind (`Effects::ground`): a timeline drawn
    /// for a patch of 1 m; its cast phase is the delay in which one steps out.
    #[serde(default)]
    pub ground: BTreeMap<String, String>,
    /// A status's stat changes: the first rule one of its changes meets.
    #[serde(default)]
    pub mods: Vec<ModLook>,
    /// A status's procs: the first rule one of its procs meets.
    #[serde(default)]
    pub procs: Vec<ProcLook>,
    /// Aura of a status that absorbs damage (a ward).
    pub shield: String,
    /// A pulse on the body for each tick of damage over time, by damage
    /// type, and `heal` for healing over time.
    #[serde(default)]
    pub ticks: BTreeMap<String, String>,
    /// One-shot effects on a body, including level-up and enchanted contact.
    #[serde(default)]
    pub moments: BTreeMap<String, String>,
    /// What enemies come out of, by `mobs.json` `sources`.
    pub sources: BTreeMap<String, SourceFx>,
    /// How a look that stays settles to a hint.
    pub lasting: Lasting,
}

/// A nest, a grave or a loose wall: once a second before something comes out of it, and
/// as it does.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SourceFx {
    pub stirs: String,
    pub opens: String,
}

impl FxTable {
    pub fn load(path: &Path) -> Result<Self, String> {
        let t: Self = solvane_base::files::read_json(path)?;
        t.check().map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(t)
    }

    /// Every effect name the table uses.
    pub fn names(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self
            .summons
            .values()
            .chain(self.caster_pulses.values())
            .chain(self.shots.values())
            .chain(self.fields.values())
            .chain(self.ground.values())
            .chain(self.mods.iter().map(|r| &r.look))
            .chain(self.procs.iter().map(|r| &r.look))
            .chain(self.periodic_damage.values())
            .chain(self.afflictions.values())
            .chain([&self.gust, &self.regeneration])
            .chain(self.arrivals.values())
            .chain(self.pet_damage.values())
            .chain(self.damage.values())
            .chain(self.tags.iter().map(|(_, n)| n))
            .chain(self.ticks.values())
            .chain(self.moments.values())
            .chain(self.sources.values().flat_map(|s| [&s.stirs, &s.opens]))
            .chain([&self.heal, &self.hex, &self.shield, &self.cleanse])
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// The effect an ability shows when it goes off, if any.
    pub fn spell(&self, fight: &Fight, user: UnitId, a: &Ability) -> Option<&str> {
        let name = match delivery(fight, user, a) {
            Delivery::Shot(t) => self.shots.get(&t).or_else(|| self.damage.get(&t))?,
            // A physical shockwave also needs a warning around its source.
            Delivery::Pulse(t) => self.caster_pulses.get(&t?)?,
            // A blow in hand shows on the weapon, not as a spell.
            _ if !a.spell && !lance(fight, user, a) => return None,
            Delivery::Summon(kind) => self.summons.get(kind)?,
            Delivery::Damage(t, pet) => {
                let specific = if pet { self.pet_damage.get(&t) } else { None };
                specific.or_else(|| self.damage.get(&t))?
            }
            Delivery::Periodic(t) => self
                .periodic_damage
                .get(&t)
                .or_else(|| self.damage.get(&t))?,
            Delivery::Gust => &self.gust,
            Delivery::Heal(_) => &self.heal,
            Delivery::Hex(Some(t)) => self.damage.get(&t)?,
            Delivery::Hex(None) => &self.hex,
            Delivery::Ward if a.effects.cleanse.is_some() => &self.cleanse,
            Delivery::Ward => return None,
        };
        (!name.is_empty()).then_some(name.as_str())
    }

    /// Independent visual channels. Identical names share one live handle.
    fn auras(&self, s: &StatusDef) -> impl Iterator<Item = &str> {
        // Worn gear's stats and a class trait are part of the body, not a spell on it.
        let shown = !s.tags.iter().any(|t| t == solvane_rules::gear::PASSIVE_TAG);
        let control = s.cc.map(|cc| match cc {
            Cc::Root => "root",
            Cc::Stun => "stun",
            Cc::Mez => "mez",
            Cc::Silence => "silence",
            Cc::Fear => "fear",
            Cc::Charm => "charm",
            Cc::Turn => "turn",
        });
        let periodic = match s.periodic {
            Some(Periodic::Damage { dtype, .. }) => self.afflictions.get(&dtype),
            Some(Periodic::Heal { .. }) => Some(&self.regeneration),
            _ => None,
        };
        let tag = self
            .tags
            .iter()
            .find(|(t, _)| {
                if let Some(cc) = control {
                    return t == cc;
                }
                s.tags.contains(t)
                    && !(periodic.is_some()
                        && matches!(t.as_str(), "dot" | "hot" | "disease" | "poison" | "bleed"))
            })
            .map(|(_, n)| n);
        // A song is up most of the time: its tag's look stands for all of it,
        // so its changes and procs add no look of their own (Arnd 2026-12-20:
        // a bard glowed the whole time it played).
        let song = s.toggle && s.tags.iter().any(|t| t == "song");
        [
            tag,
            periodic,
            self.field(s),
            s.absorb.as_ref().map(|_| &self.shield),
            self.mod_look(s).filter(|_| !song),
            self.proc_look(s).filter(|_| !song),
        ]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .filter(move |n| shown && !n.is_empty())
    }

    /// A timed pulse round its holder, unless it is a song (a toggle).
    fn field(&self, s: &StatusDef) -> Option<&String> {
        let Some(Periodic::Pulse { effects, .. }) = &s.periodic else {
            return None;
        };
        if s.toggle {
            return None;
        }
        self.fields.get(&effect_kind(effects)?)
    }

    fn mod_look(&self, s: &StatusDef) -> Option<&String> {
        let rule = self.mods.iter().find(|r| s.mods.iter().any(|m| r.meets(m)))?;
        Some(&rule.look)
    }

    fn proc_look(&self, s: &StatusDef) -> Option<&String> {
        let rule = (self.procs.iter()).find(|r| s.procs.iter().any(|p| r.meets(p)))?;
        Some(&rule.look)
    }

    /// Every rule names a stat, a trigger and a kind that exist.
    pub fn check(&self) -> Result<(), String> {
        for r in &self.mods {
            if !STATS.contains(&r.stat.as_str()) {
                return Err(format!("mods: unknown stat {:?}", r.stat));
            }
            if r.above.is_none() && r.below.is_none() {
                return Err(format!("mods: {:?} needs above or below", r.stat));
            }
        }
        let kinds = ["any", "heal", "resources"];
        for r in &self.procs {
            let damage = serde_json::from_value::<DamageType>(r.kind.clone().into()).is_ok();
            if !damage && !kinds.contains(&r.kind.as_str()) {
                return Err(format!("procs: unknown kind {:?}", r.kind));
            }
        }
        for k in self.fields.keys() {
            if k != "heal" && serde_json::from_value::<DamageType>(k.clone().into()).is_err() {
                return Err(format!("fields: unknown kind {k:?}"));
            }
        }
        let l = &self.lasting;
        if !(l.from_s > l.moment_s && l.moment_s >= 0. && l.settle_s > 0. && (0. ..=1.).contains(&l.hint)) {
            return Err(format!("lasting: {l:?} makes no sense"));
        }
        Ok(())
    }

    fn stay(&self, s: &StatusDef) -> Stay {
        if self.lasting.kept(s) {
            Stay::Kept
        } else if self.lasting.lasts(s) {
            Stay::Lasts
        } else {
            Stay::Short
        }
    }

    // A delayed StatusOn must still exist when the spell arrives. Reading
    // the recipient also covers proc and item effects absent from spellbooks.
    fn active_auras<'a>(
        &'a self,
        fight: &'a Fight<'_>,
        unit: UnitId,
    ) -> impl Iterator<Item = (&'a StatusDef, &'a str)> {
        fight
            .units()
            .get(unit)
            .filter(|u| u.alive())
            .into_iter()
            .flat_map(move |u| u.statuses(fight.time()))
            .flat_map(|(def, _, _, _)| self.auras(def).map(move |name| (def, name)))
    }

    /// One flight covers a single direct recipient. Proc, area and
    /// secondary results need their own small contact cue where they land.
    fn pulse(&self, fight: &Fight, event: &FightEvent) -> Option<(UnitId, &str)> {
        let source = |user: UnitId, id: &str| fight.units().get(user)?.ability(id);
        match event {
            FightEvent::Hit {
                user,
                target,
                amount,
                dtype,
                cause,
                ..
            } if *amount > 0. => {
                match cause {
                    Cause::Swing => return None,
                    Cause::Status(_) => (),
                    Cause::Ability(id) => {
                        let a = source(*user, id)?;
                        if a.aoe.is_none()
                            && matches!(delivery(fight, *user, a),
                            Delivery::Damage(t, _) if t == *dtype)
                        {
                            return None;
                        }
                    }
                }
                Some((*target, self.tick(*dtype)?))
            }
            FightEvent::Healed {
                user,
                target,
                amount,
                cause,
                ..
            } if *amount > 0. => {
                if let Cause::Ability(id) = cause {
                    let a = source(*user, id)?;
                    if a.spell
                        && a.aoe.is_none()
                        && matches!(
                            delivery(fight, *user, a),
                            Delivery::Heal(Who::Caster | Who::Pet | Who::Target)
                        )
                    {
                        return None;
                    }
                }
                Some((*target, self.heal_tick()?))
            }
            _ => None,
        }
    }

    /// The pulse for one tick of damage over time of `dtype`.
    pub fn tick(&self, dtype: solvane_rules::data::DamageType) -> Option<&str> {
        self.ticks
            .get(&damage_key(dtype))
            .map(String::as_str)
            .filter(|n| !n.is_empty())
    }

    /// The pulse for one tick of healing over time.
    pub fn heal_tick(&self) -> Option<&str> {
        self.ticks
            .get("heal")
            .map(String::as_str)
            .filter(|n| !n.is_empty())
    }

    /// Effect power for an ability that unlocks at `level`.
    pub fn power(&self, level: u32) -> f32 {
        let [l0, l1] = self.levels;
        let t = (level.saturating_sub(l0)) as f32 / (l1.saturating_sub(l0).max(1)) as f32;
        self.power[0] + (self.power[1] - self.power[0]) * t.clamp(0.0, 1.0)
    }
}

pub(crate) fn damage_key(t: solvane_rules::data::DamageType) -> String {
    serde_json::to_value(t)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Metres from `p` to the nearer of the eyes that look at the world: the
/// camera, and a window's own camera (the ability dialog's dojo,
/// `World::set_screen_view`). Near-only detail is made for either.
pub fn viewer_m(world: &World, p: Vec3) -> f32 {
    let eye = world.camera().eye().distance(p);
    world
        .screen_view()
        .map_or(eye, |v| eye.min(v.eye.distance(p)))
}

/// The spell effects: the table, the loaded effects and what is playing.
/// How long after an area ability its recipients may still show up (their
/// blows are held until the look lands).
const SPREAD_S: f32 = 4.0;

/// An area ability's look on its way to everyone it reaches.
struct Spread {
    /// Where the look first lands; it spreads out from there.
    from: UnitId,
    look: String,
    power: f32,
    /// The statuses it gives, to know its recipients by.
    statuses: Vec<String>,
    until: f32,
    reached: std::collections::BTreeSet<UnitId>,
}

/// A status's look on a body.
struct Aura {
    play: FxHandle,
    since: f32,
    /// What Engine was last told ([`SpellFx::settle`]).
    strength: f32,
}

pub struct SpellFx {
    // Mutate only via breath::Streams.
    streams: breath::Streams,
    pub table: FxTable,
    effects: BTreeMap<String, Fx>,
    /// Casts under way, by (caster, ability): stopped if the cast is.
    casting: BTreeMap<(UnitId, String), FxHandle>,
    /// One instance per (unit, visual, how long it stays), retired on expiry
    /// or unit removal. A short status shows in full beside a settled one.
    auras: BTreeMap<(UnitId, String, Stay), Aura>,
    /// Area abilities just used, by (user, ability): their look spreads to
    /// each recipient.
    spreads: BTreeMap<(UnitId, String), Spread>,
    /// What lies on the ground, by its number in the fight.
    ground: BTreeMap<u32, FxHandle>,
    /// Effects started (for verify reports).
    pub played: u32,
    /// The named space they play in (the dojo's); none: the world's.
    space: Option<SpaceId>,
    /// Mutate only via SpellFx::spire: whether the one that sings was shown.
    spire_shown: bool,
}

impl SpellFx {
    /// Loads `table` and every effect it names from `dir`.
    pub fn load(table: &Path, dir: &Path) -> Result<Self, String> {
        let table = FxTable::load(table)?;
        let mut effects = BTreeMap::new();
        for name in table.names() {
            let fx = Fx::load(dir.join(format!("{name}.json"))).map_err(|e| e.to_string())?;
            effects.insert(name.to_string(), fx);
        }
        Ok(Self {
            table,
            effects,
            streams: Default::default(),
            casting: BTreeMap::new(),
            auras: BTreeMap::new(),
            spreads: BTreeMap::new(),
            ground: BTreeMap::new(),
            played: 0,
            space: None,
            spire_shown: false,
        })
    }

    /// The same effects for a named space (the ability dialog's dojo): a
    /// copy of the loaded table, nothing playing.
    pub fn for_space(&self, space: SpaceId) -> Self {
        Self {
            table: self.table.clone(),
            effects: self.effects.clone(),
            streams: Default::default(),
            casting: BTreeMap::new(),
            auras: BTreeMap::new(),
            spreads: BTreeMap::new(),
            ground: BTreeMap::new(),
            played: 0,
            space: Some(space),
            spire_shown: false,
        }
    }

    /// The look of `status`, newly on `unit`: one instance per look.
    fn aura_on(&mut self, world: &mut World, unit: UnitId, status: &str, bodies: &Bodies, fight: &Fight, now: f32) {
        let Some(body) = bodies.get(unit).filter(|b| b.alive) else {
            return;
        };
        let play = self.placed(FxPlay::on(body.entity).height(body.height_m.max(0.3)));
        for (def, name) in self.table.active_auras(fight, unit) {
            if def.id != status {
                continue;
            }
            let key = (unit, name.to_owned(), self.table.stay(def));
            if let std::collections::btree_map::Entry::Vacant(slot) = self.auras.entry(key) {
                if let Some(h) = self
                    .effects
                    .get(name)
                    .and_then(|fx| world.play_fx(fx, play.clone()).ok())
                {
                    self.played += 1;
                    slot.insert(Aura { play: h, since: now, strength: 1. });
                }
            }
        }
    }

    /// Every cast and aura of this set stopped (the dojo when it closes).
    pub fn stop_all(&mut self, world: &mut World) {
        self.streams.clear(world);
        for (_, h) in std::mem::take(&mut self.casting) {
            world.stop_fx(h);
        }
        for (_, a) in std::mem::take(&mut self.auras) {
            world.stop_fx(a.play);
        }
        self.spreads.clear();
    }

    /// Lets the looks that last settle to a hint ([`Lasting`]). Every frame,
    /// on the clock of [`Self::on_event`].
    pub fn settle(&mut self, world: &mut World, now: f32) -> EngineResult<()> {
        self.streams.tick(world, now)?;
        let rule = &self.table.lasting;
        let mut on_body: BTreeMap<UnitId, f32> = BTreeMap::new();
        for ((unit, _, stay), a) in &self.auras {
            *on_body.entry(*unit).or_default() += rule.settled(*stay, now - a.since);
        }
        let gain = world.light_gain();
        for ((unit, _, stay), a) in &mut self.auras {
            let strength = rule.strength(rule.settled(*stay, now - a.since), on_body[unit], gain);
            // The eye adapts a little every frame; only a step one could see counts.
            if (strength - a.strength).abs() > 0.03 * a.strength {
                a.strength = strength;
                world.set_fx_strength(a.play, strength)?;
            }
        }
        Ok(())
    }

    /// `play` in this set's space.
    fn placed(&self, play: FxPlay) -> FxPlay {
        match self.space {
            Some(s) => play.in_space(s),
            None => play,
        }
    }

    /// Inspect a ready timeline without loading another copy during play.
    pub fn effect(&self, name: &str) -> Option<&Fx> {
        self.effects.get(name)
    }

    /// Seconds from `ability` going off at `distance_m` to its impact, when
    /// its effect flies.
    pub fn travel_s(
        &self,
        fight: &Fight,
        user: UnitId,
        ability: &Ability,
        distance_m: f32,
    ) -> Option<f32> {
        let fx = self.effects.get(self.table.spell(fight, user, ability)?)?;
        Some(fx.travel_time(distance_m))
    }

    fn play(&mut self, world: &mut World, name: &str, play: FxPlay) -> Option<FxHandle> {
        let fx = self.effects.get(name)?;
        let h = world.play_fx(fx, self.placed(play)).ok()?;
        self.played += 1;
        Some(h)
    }

    /// Anchor the disturbance to the summoning site. It must stay behind
    /// when the new pet takes off or gets replaced.
    pub fn arrival(
        &mut self,
        world: &mut World,
        kind: &str,
        feet: Vec3,
        height: f32,
        seed: u32,
    ) -> bool {
        let Some(name) = self.table.arrivals.get(kind).cloned() else {
            return false;
        };
        if viewer_m(world, feet) > crate::element_body::NEAR_M {
            return false;
        }
        // FxPlay points are chest positions. Recipes use target_feet and
        // linear power_size, written for a level-one body.
        let chest = feet + Vec3::Y * (0.6 * height);
        let play = FxPlay::points(chest, chest)
            .height(height)
            .power((height / 1.2).clamp(0.5, 2.))
            .seed(seed);
        self.play(world, &name, play).is_some()
    }

    /// Patch `id` lies on the ground from now on, harmless for `delay` seconds.
    fn lay(&mut self, world: &mut World, id: u32, kind: &str, at: Vec3, radius: f32, delay: f32) {
        let Some(name) = self.table.ground.get(kind).cloned() else {
            return;
        };
        // A play's points are chests, 0.6 of its height over the feet.
        let chest = at + Vec3::Y * 0.6;
        let play = FxPlay::points(chest, chest).height(1.).cast_time(delay).power(radius).seed(id);
        if let Some(h) = self.play(world, &name, play) {
            self.ground.insert(id, h);
        }
    }

    /// A moment (`data/fx.json` moments: `level_up`) on `body`; false when
    /// the table names none.
    pub fn moment(&mut self, world: &mut World, key: &str, body: Body) -> bool {
        let Some(name) = self.table.moments.get(key).cloned() else {
            return false;
        };
        self.on_body(world, &name, body)
    }

    /// Something big is on its way up through the open ground at `feet`, or breaks out of it.
    pub fn from_below(&mut self, world: &mut World, opens: bool, feet: Vec3) -> bool {
        let Some(name) = self.table.moments.get(if opens { "ground_opens" } else { "ground_knocks" }).cloned() else {
            return false;
        };
        // A play's points are chests, 0.6 of its height over the feet.
        let chest = feet + Vec3::Y * 0.6;
        self.play(world, &name, FxPlay::points(chest, chest).height(1.)).is_some()
    }

    /// Something stirs in or comes out of a `source` (`data/fx.json` sources).
    pub fn source(&mut self, world: &mut World, source: &str, opens: bool, body: Body) -> bool {
        let Some(name) = self.table.sources.get(source).map(|s| if opens { &s.opens } else { &s.stirs }).cloned() else {
            return false;
        };
        self.on_body(world, &name, body)
    }

    fn on_body(&mut self, world: &mut World, name: &str, body: Body) -> bool {
        let play = FxPlay::on(body.entity).height(body.height_m.max(0.3));
        self.play(world, name, play).is_some()
    }

    /// The Way-Spire a Loom-Key is being forged in (`foot`, the middle of its
    /// plinth on the ground), shown once for each time it sings.
    pub fn spire(&mut self, world: &mut World, foot: Option<Vec3>) {
        const NEAR_M: f32 = 250.;
        let Some(foot) = foot else {
            self.spire_shown = false;
            return;
        };
        if self.spire_shown || viewer_m(world, foot) > NEAR_M {
            return;
        }
        let Some(name) = self.table.moments.get("loom_key_forged").cloned() else {
            return;
        };
        // A play's points are chests, 0.6 of its height over the feet.
        let chest = foot + Vec3::Y * 0.6;
        self.spire_shown = self.play(world, &name, FxPlay::points(chest, chest).height(1.)).is_some();
    }

    /// Pet dismissal can remove a unit without a death event.
    pub fn remove_unit(&mut self, world: &mut World, unit: UnitId) {
        self.streams.stop(world, unit);
        self.casting.retain(|(u, _), h| {
            if *u == unit {
                world.stop_fx(*h);
            }
            *u != unit
        });
        self.auras.retain(|(u, ..), a| {
            if *u == unit {
                world.stop_fx(a.play);
            }
            *u != unit
        });
    }

    /// A cast begins or an ability goes off: its look flies from the user.
    fn on_use(
        &mut self,
        world: &mut World,
        event: &FightEvent,
        bodies: &Bodies,
        fight: &Fight,
        rifts: &mut Rifts,
        now: f32,
    ) {
        let (FightEvent::CastStarted {
            unit,
            ability: id,
            target,
            ..
        }
        | FightEvent::Used {
            unit,
            ability: id,
            target,
            ..
        }) = event
        else {
            return;
        };
        let between = |from: Body, to: Body| {
            FxPlay::between(from.entity, to.entity).height(from.height_m.max(0.3))
        };
        if matches!(event, FightEvent::Used { .. }) {
            self.note_area(fight, *unit, id, *target, now);
        }
        let seconds = if let FightEvent::CastStarted { seconds, .. } = event {
            *seconds
        } else {
            rifts.finish(*unit, Some(id), now, true);
            // A cast already playing launches by itself.
            if self.casting.remove(&(*unit, id.clone())).is_some() {
                return;
            }
            0.0
        };
        let (Some(a), Some(from)) = (
            fight.units().get(*unit).and_then(|u| u.ability(id)),
            bodies.get(*unit),
        ) else {
            return;
        };
        // A pulse can be triggered by an enemy who then leaves sight.
        // Its target layers stay on the caster, even without that body.
        let to = bodies.get(main_target(fight, *unit, a, *target));
        if let (Some(target), Some((outlet, layers))) =
            (to, bodies.breath(&self.table, fight, *unit, a))
        {
            self.streams.begin(world, *unit, id, outlet, layers, from, target, now, seconds);
            self.played += 1;
            return;
        }
        // Wards have no flight timeline but still open their plane.
        // Instants emit only Used. They need the same launch point.
        let play = between(from, to.unwrap_or(from))
            .cast_time(seconds)
            .power(self.table.power(a.level));
        let play = rifts.open(world, fight, *unit, a, now, play);
        let (Some(_), Some(name)) = (to, self.table.spell(fight, *unit, a).map(str::to_string))
        else {
            return;
        };
        if let Some(h) = self.play(world, &name, play) {
            if seconds > 0.0 {
                if let Some(old) = self.casting.insert((*unit, id.clone()), h) {
                    world.stop_fx(old);
                }
            }
        }
    }

    /// An area ability went off: its look will spread from where it lands
    /// to everyone else it reaches, as their hits, heals and statuses come.
    fn note_area(&mut self, fight: &Fight, user: UnitId, id: &str, target: UnitId, now: f32) {
        self.spreads.retain(|_, s| s.until > now);
        let Some(a) = fight.units().get(user).and_then(|u| u.ability(id)) else {
            return;
        };
        let Some(look) = a.aoe.as_ref().and(self.table.spell(fight, user, a)) else {
            return;
        };
        let spread = Spread {
            from: main_target(fight, user, a, target),
            look: look.to_string(),
            power: self.table.power(a.level),
            statuses: a.effects.statuses.iter().map(|s| s.id.clone()).collect(),
            until: now + SPREAD_S,
            reached: Default::default(),
        };
        self.spreads.insert((user, id.to_string()), spread);
    }

    /// Plays an area ability's look on one more of the units it reached.
    /// True if `event` was such a recipient (its own small cue is then not
    /// needed).
    fn spread_on(&mut self, world: &mut World, event: &FightEvent, bodies: &Bodies) -> bool {
        let (user, recipient, cause) = match event {
            FightEvent::Hit {
                user,
                target,
                cause,
                ..
            }
            | FightEvent::Healed {
                user,
                target,
                cause,
                ..
            } => (*user, *target, Some(cause)),
            FightEvent::StatusOn { unit, from, .. } => (*from, *unit, None),
            _ => return false,
        };
        let found = self.spreads.iter_mut().find(|((u, id), s)| {
            *u == user
                && match (cause, event) {
                    (Some(Cause::Ability(c)), _) => c == id,
                    (None, FightEvent::StatusOn { status, .. }) => s.statuses.contains(status),
                    _ => false,
                }
        });
        let Some((_, s)) = found else {
            return false;
        };
        // The user's own share (a status on the caster) is no recipient.
        if recipient == s.from || recipient == user {
            return false;
        }
        if !s.reached.insert(recipient) {
            return true;
        }
        let (Some(from), Some(to)) = (bodies.get(s.from), bodies.get(recipient)) else {
            return true;
        };
        let play = FxPlay::between(from.entity, to.entity)
            .height(to.height_m.max(0.3))
            .power(s.power);
        let look = s.look.clone();
        self.play(world, &look, play);
        true
    }

    /// Effects for one staged event.
    pub fn on_event(
        &mut self,
        world: &mut World,
        event: &FightEvent,
        bodies: &Bodies,
        fight: &Fight,
        rifts: &mut Rifts,
        now: f32,
    ) {
        match event {
            FightEvent::CastStarted { .. } | FightEvent::Used { .. } => {
                self.on_use(world, event, bodies, fight, rifts, now);
            }
            FightEvent::CastStopped { unit, ability: id, .. }
            | FightEvent::Interrupted {
                unit, ability: id, ..
            } => {
                self.streams.interrupt(world, *unit, id);
                rifts.finish(*unit, Some(id), now, false);
                if let Some(h) = self.casting.remove(&(*unit, id.clone())) {
                    world.stop_fx(h);
                }
            }
            FightEvent::StatusOn { unit, status, .. } => {
                self.spread_on(world, event, bodies);
                self.aura_on(world, *unit, status, bodies, fight, now);
            }
            // The stage already held this hit until contact. Mobs and
            // summoned spirits can also count as magical for immunity.
            FightEvent::Hit {
                user,
                target,
                amount,
                cause: Cause::Swing,
                ..
            } if *amount > 0. => {
                if let (Some(wielder), Some(body)) = (fight.units().get(*user), bodies.get(*target))
                {
                    let gear = wielder.sheet();
                    if gear.is_player_side
                        && !gear.is_mob
                        && wielder.pet_kind().is_none()
                        && gear.magic_weapon
                    {
                        self.moment(world, "enchanted_hit", body);
                    }
                }
            }
            FightEvent::Hit { .. } | FightEvent::Healed { .. } => {
                if self.spread_on(world, event, bodies) {
                    return;
                }
                if let Some((target, name)) = self.table.pulse(fight, event) {
                    if let Some(body) = bodies.get(target) {
                        let play = FxPlay::on(body.entity).height(body.height_m.max(0.3));
                        self.play(world, &name.to_owned(), play);
                    }
                }
            }
            FightEvent::Died { unit, .. } => {
                rifts.finish(*unit, None, now, false);
                self.remove_unit(world, *unit);
            }
            FightEvent::GroundLaid { id, kind, at, radius, delay, .. } => {
                self.lay(world, *id, kind, Vec3::from_array(*at), *radius, *delay);
            }
            FightEvent::GroundGone { id } => {
                if let Some(h) = self.ground.remove(id) {
                    world.stop_fx(h);
                }
            }
            FightEvent::StatusOff { unit, .. } => {
                // A visual can outlive any one of the statuses sharing it.
                self.auras.retain(|(u, name, stay), a| {
                    let keep = u != unit
                        || self
                            .table
                            .active_auras(fight, *unit)
                            .any(|(def, n)| n == name && self.table.stay(def) == *stay);
                    if !keep {
                        world.stop_fx(a.play);
                    }
                    keep
                });
            }
            _ => {}
        }
    }
}

/// Holds impact events until they should be seen. Mutate only via Stage::push and Stage::due.
#[derive(Default)]
pub struct Stage {
    queue: Vec<(f32, u64, Event)>,
    serial: u64,
    /// Units that were already dead when a frame last asked ([`Stage::down`]).
    dead: BTreeSet<UnitId>,
}

/// What the stage needs to know about a unit to time its blows.
/// When blows land, for the stage: swing clips and spell flight.
pub struct Blows<'a> {
    pub host: &'a crate::host::Host,
    pub fx: &'a SpellFx,
    pub rifts: &'a crate::rifts::Rifts,
    pub bodies: &'a Bodies,
    pub swing: BTreeMap<UnitId, f32>,
}

impl Timing for Blows<'_> {
    fn swing_hit_s(&self, unit: UnitId) -> f32 {
        self.swing.get(&unit).copied().unwrap_or(0.35)
    }

    fn ability_hit_s(&self, unit: UnitId, ability: &str, distance_m: f32) -> f32 {
        let a = self.host.fight().unit(unit).ability(ability);
        if a.is_some_and(|a| {
            self.bodies.breath(&self.fx.table, self.host.fight(), unit, a).is_some()
        }) {
            return breath::FLIGHT;
        }
        let flight_m = a.map_or(distance_m, |a| {
            self.rifts.flight_distance(
                self.host.fight(),
                unit,
                a,
                distance_m,
                self.bodies.get(unit).map(|body| body.height_m),
            )
        });
        if let Some(s) = a.and_then(|a| self.fx.travel_s(self.host.fight(), unit, a, flight_m)) {
            return s.min(2.5);
        }
        match a {
            Some(a) if a.target == solvane_rules::data::TargetKind::Caster => 0.0,
            Some(a) if a.range > 6.0 || a.spell => (flight_m / BOLT_MPS).min(1.5),
            _ => self.swing_hit_s(unit),
        }
    }
}

pub trait Timing {
    /// Seconds from the start of `unit`'s swing to the blow.
    fn swing_hit_s(&self, unit: UnitId) -> f32;
    /// Seconds from `unit` using `ability` at `distance_m` to the impact.
    fn ability_hit_s(&self, unit: UnitId, ability: &str, distance_m: f32) -> f32;
}

impl Stage {
    /// Takes this tick's events at `now` (seconds).
    pub fn push(&mut self, events: Vec<Stamped>, now: f32, timing: &impl Timing) {
        // The delay for each (user, cause) set by the swing or use before it.
        let mut delays: BTreeMap<(UnitId, String), f32> = BTreeMap::new();
        // XP for a kill shows with the death, a level-up with the XP that brought it.
        let mut deaths: BTreeMap<UnitId, f32> = BTreeMap::new();
        // Fight emits removals at the end of the tick. A broken aura
        // belongs to the target of that tick's blow, never to a bystander.
        let mut hits = BTreeMap::new();
        let mut last_xp = 0.0f32;
        for s in events {
            let delay = match &s.event {
                Event::Fight(fe) => match fe {
                    FightEvent::Swing { unit, .. } => {
                        delays.insert((*unit, String::new()), timing.swing_hit_s(*unit));
                        0.0
                    }
                    FightEvent::Used {
                        unit,
                        ability,
                        distance,
                        ..
                    } => {
                        delays.insert(
                            (*unit, ability.clone()),
                            timing.ability_hit_s(*unit, ability, *distance),
                        );
                        0.0
                    }
                    FightEvent::Hit {
                        user,
                        cause,
                        target,
                        amount,
                        ..
                    } => {
                        let delay = delay_of(&delays, *user, cause);
                        if *amount > 0. {
                            hits.entry((s.tick, *target)).or_insert(delay);
                        }
                        delay
                    }
                    FightEvent::StatusOff { unit, .. } => {
                        hits.get(&(s.tick, *unit)).copied().unwrap_or_default()
                    }
                    FightEvent::Missed { user, cause, .. }
                    | FightEvent::Healed { user, cause, .. } => delay_of(&delays, *user, cause),
                    FightEvent::StatusOn { from, .. } => {
                        // A status an ability puts on lands with its blow.
                        delays
                            .iter()
                            .filter(|((u, k), _)| *u == *from && !k.is_empty())
                            .map(|(_, d)| *d)
                            .fold(0.0, f32::max)
                    }
                    // A death waits for the blow that killed.
                    FightEvent::Died { unit, killer } => {
                        let d = delays
                            .iter()
                            .filter(|((u, _), _)| u == killer)
                            .map(|(_, d)| *d)
                            .fold(0.0, f32::max);
                        deaths.insert(*unit, d);
                        d
                    }
                    _ => 0.0,
                },
                Event::Xp { from, .. } => {
                    last_xp = match from {
                        crate::host::XpFrom::Kill { unit } => {
                            deaths.get(unit).copied().unwrap_or(0.0)
                        }
                        _ => 0.0,
                    };
                    last_xp
                }
                Event::LevelUp { .. } => last_xp,
                _ => 0.0,
            };
            self.serial += 1;
            self.queue.push((now + delay, self.serial, s.event));
        }
    }

    /// The events due by `now`, in the order they are seen.
    pub fn due(&mut self, now: f32) -> Vec<Event> {
        self.queue
            .sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let n = self.queue.iter().take_while(|(t, ..)| *t <= now).count();
        self.queue.drain(..n).map(|(.., e)| e).collect()
    }

    /// Whether `unit` lies dead for whoever watches. The fight counts it dead
    /// at once, but the blow that killed it is still on its way, and until that
    /// lands the body stands. Ask every frame: bodies are moved before the
    /// frame's events come on stage, so in its first frame a dead unit stands.
    pub fn down(&mut self, unit: UnitId, alive: bool) -> bool {
        if alive {
            self.dead.remove(&unit);
            return false;
        }
        let died = |e: &Event| matches!(e, Event::Fight(FightEvent::Died { unit: u, .. }) if *u == unit);
        !self.dead.insert(unit) && !self.queue.iter().any(|(.., e)| died(e))
    }

    pub fn pending(&self) -> usize {
        self.queue.len()
    }
}

fn delay_of(delays: &BTreeMap<(UnitId, String), f32>, user: UnitId, cause: &Cause) -> f32 {
    let key = match cause {
        Cause::Swing => String::new(),
        Cause::Ability(a) => a.clone(),
        Cause::Status(_) => return 0.0,
    };
    delays.get(&(user, key)).copied().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::data::Periodic;
    use solvane_rules::fight::MissKind;
    use solvane_rules::Rules;
    

    fn table() -> FxTable {
        FxTable::load(&solvane_base::repo::data().join("fx.json")).unwrap()
    }

    #[test]
    fn every_spell_and_status_shows_an_effect_that_exists() {
        let t = table();
        for name in t.names() {
            let path = solvane_base::repo::game().join(format!("assets/fx/{name}.json"));
            assert!(
                path.exists(),
                "data/fx.json names {name}, but {} is missing",
                path.display()
            );
        }
        let rules = solvane_rules::test_rules();
        let planes = crate::rifts::PlanesTable::load(&solvane_base::repo::data().join("planes.json")).unwrap();
        // Cover the editor's vocabulary, even types no current class uses.
        for dtype in rules.combat.damage_types.keys() {
            assert!(t.damage.contains_key(dtype), "no delivery for {dtype:?}");
            assert!(t.afflictions.contains_key(dtype), "no aura for {dtype:?}");
            assert!(t.tick(*dtype).is_some(), "no pulse for {dtype:?}");
            assert!(
                planes.damage.contains_key(&damage_key(*dtype)),
                "no plane for {dtype:?}"
            );
        }
        // Everything that lies on the ground can be seen, burning oil too.
        for a in rules.mob_trades.trades.iter().flat_map(|t| &t.abilities) {
            let mut lies = a.effects.ground.as_deref();
            while let Some(g) = lies {
                assert!(t.ground.contains_key(&g.kind), "{}: nobody sees the {}", a.id, g.kind);
                lies = g.lit.as_deref();
            }
        }
        let mut fight = Fight::new(&rules, 1, 0.05);
        let caster = fight.add_unit(
            rules.pet_sheet("earth_elemental", 1).unwrap(),
            solvane_rules::Side::Players,
            0.0,
        );
        let mut statuses = 0;
        let mut unseen = Vec::new();
        for class in rules.classes.keys() {
            for a in rules.class_spells(class) {
                if a.spell && (a.target == TargetKind::Enemy || a.effects.summon.is_some()) {
                    assert!(
                        t.spell(&fight, caster, a).is_some(),
                        "{class} {} has no effect",
                        a.id
                    );
                }
                // A cleanse with nothing of its own to show still flashes.
                if a.spell && a.effects.cleanse.is_some() && a.effects.statuses.is_empty() {
                    assert!(
                        t.spell(&fight, caster, a).is_some(),
                        "{class} {} lifts afflictions unseen",
                        a.id
                    );
                }
                for s in &a.effects.statuses {
                    // Damage over time pulses on the body each tick.
                    if let Some(Periodic::Damage { dtype, .. }) = &s.periodic {
                        assert!(t.tick(*dtype).is_some(), "no tick pulse for {dtype:?}");
                    }
                    if matches!(s.periodic, Some(Periodic::Heal { .. })) {
                        assert!(t.heal_tick().is_some(), "no tick pulse for healing");
                    }
                    // Every status an ability puts on a body shows on it:
                    // songs, disciplines and forms as much as stuns, by
                    // what it does. A rule with an empty look keeps a kind
                    // quiet on purpose; a bare marker (a window for a
                    // follow-up) does nothing to show.
                    let ruled = t.mods.iter().any(|r| s.mods.iter().any(|m| r.meets(m)))
                        || t.procs.iter().any(|r| s.procs.iter().any(|p| r.meets(p)));
                    let marker = s.tags.is_empty()
                        && s.mods.is_empty()
                        && s.procs.is_empty()
                        && s.cc.is_none()
                        && s.periodic.is_none()
                        && s.absorb.is_none();
                    // Pastimes show their own bodies or costumes in Forms.
                    if t.auras(s).next().is_some() || ruled || marker || s.pastime.is_some() {
                        statuses += 1;
                    } else {
                        unseen.push(format!("{class} {} ({})", a.id, s.id));
                    }
                }
            }
        }
        assert!(unseen.is_empty(), "statuses with no aura: {unseen:#?}");
        assert!(statuses > 100);
        // Later spells are stronger.
        assert_eq!(t.power(1), t.power[0]);
        assert!(t.power(60) > t.power(20) && t.power(20) > t.power(1));
    }

    #[test]
    fn unknown_ability_combines_damage_heal_and_real_augments_on_their_recipients() {
        use solvane_rules::{data::Rarity, sheet::GearSpec, Side};
        let rules = solvane_rules::test_rules();
        let mut sheet = rules
            .player_sheet(
                "magician",
                "elf",
                30,
                GearSpec {
                    ilvl: 30,
                    rarity: Rarity::Uncommon,
                },
                "normal",
            )
            .unwrap();
        let id = "unlisted_trial";
        let a = std::sync::Arc::make_mut(
            sheet
                .abilities
                .iter_mut()
                .find(|a| a.id == "elemental_bolt")
                .unwrap(),
        );
        a.id = id.into();
        a.effects.heal =
            Some(serde_json::from_str(r#"{"on":"self","amount":{"spell":1.0}}"#).unwrap());
        a.effects.damage.as_mut().unwrap().unresistable = true;
        let picks = ["burning", "frostbitten", "warding"]
            .map(String::from)
            .to_vec();
        rules
            .apply_augments(
                &mut sheet,
                "magician",
                &[(id.to_owned(), picks)].into_iter().collect(),
            )
            .unwrap();
        // A hypothetical fourth augment adds an independent direct hit.
        // Resolve it through the real rules instead of fabricating an event.
        sheet.augments.get_mut(id).unwrap().push(
            serde_json::from_str(
                r#"{"damage":{"type":"cold","amount":{"spell":0.1},"unresistable":true}}"#,
            )
            .unwrap(),
        );
        let mut f = Fight::new(&rules, 1, 0.05);
        let caster = f.add_unit(sheet, Side::Players, 0.);
        let foe = f.add_unit(
            rules.pet_sheet("earth_elemental", 32).unwrap(),
            Side::Mobs,
            6.,
        );
        for u in [caster, foe] {
            f.set_controlled(u, true);
            f.set_auto_attack(u, false);
        }
        let t = table();
        let a = f.unit(caster).ability(id).unwrap();
        assert_eq!(t.spell(&f, caster, a), Some("fire_bolt"));
        f.harm(caster, 0.4 * f.max_hp(caster), Cause::Swing);
        f.enable_events();
        f.use_ability(caster, id, Some(foe)).unwrap();
        for _ in 0..80 {
            if !f.unit(caster).casting() {
                break;
            }
            f.step();
        }
        let events = f.take_events();
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, FightEvent::Used { .. }))
                .count(),
            1
        );
        assert!(events.iter().any(
            |e| matches!(e, FightEvent::Hit{target,dtype:DamageType::Fire,..} if *target == foe)
        ));
        assert_eq!(
            events
                .iter()
                .filter_map(|e| t.pulse(&f, e))
                .collect::<Vec<_>>(),
            [(caster, "tick_light"), (foe, "tick_frost")]
        );
        let visible = |f: &Fight, unit| {
            t.active_auras(f, unit)
                .map(|(_, name)| name.to_owned())
                .collect::<std::collections::BTreeSet<_>>()
        };
        assert_eq!(
            visible(&f, foe),
            ["aura_chill".into(), "aura_mantle".into()].into(),
            "{events:?}"
        );
        assert_eq!(visible(&f, caster), ["aura_ward".into()].into());
        assert!(f.end_tagged(foe, &["burning"]));
        assert_eq!(visible(&f, foe), ["aura_chill".into()].into());
        assert_eq!(visible(&f, caster), ["aura_ward".into()].into());
    }

    fn class_sheet(rules: &Rules, class: &str) -> solvane_rules::sheet::Sheet {
        use solvane_rules::{data::Rarity, sheet::GearSpec};
        let gear = GearSpec {
            ilvl: 60,
            rarity: Rarity::Uncommon,
        };
        let people = rules.races.keys().next().unwrap().clone();
        rules
            .player_sheet(class, &people, 60, gear, "normal")
            .unwrap()
    }

    #[test]
    fn an_area_spell_spreads_its_look_to_everyone_it_reaches_but_its_caster() {
        use solvane_rules::Side;
        let rules = solvane_rules::test_rules();
        let mut sheet = class_sheet(&rules, "druid");
        // Renamed, so nothing hangs on its id.
        let a = sheet
            .abilities
            .iter_mut()
            .find(|a| a.id == "harmony_of_the_wild")
            .unwrap();
        let a = std::sync::Arc::make_mut(a);
        a.id = "unlisted_area".into();
        let status = a.effects.statuses[0].id.clone();
        let mut f = Fight::new(&rules, 1, 0.05);
        let caster = f.add_unit(sheet, Side::Players, 0.);
        let foes: Vec<UnitId> = (0..3)
            .map(|i| {
                let s = rules.pet_sheet("earth_elemental", 30).unwrap();
                f.add_unit(s, Side::Mobs, 9. + i as f32)
            })
            .collect();
        let mut world = World::new();
        let mut bodies = Bodies::default();
        for u in std::iter::once(caster).chain(foes.iter().copied()) {
            let mesh = Shape::box_at((0., 0.9, 0.), (0.6, 1.8, 0.6), rgb(200, 200, 200)).unwrap();
            let body = Body {
                entity: world.spawn(mesh),
                alive: true,
                height_m: 1.8,
            };
            bodies.units.insert(u, body);
        }
        let mut fx =
            SpellFx::load(&solvane_base::repo::data().join("fx.json"), &solvane_base::repo::game().join("assets/fx")).unwrap();
        let mut rifts = Rifts::load(&solvane_base::repo::data().join("planes.json")).unwrap();
        let mut send = |fx: &mut SpellFx, world: &mut World, e: FightEvent| {
            fx.on_event(world, &e, &bodies, &f, &mut rifts, 1.0);
        };
        let used = FightEvent::Used {
            unit: caster,
            ability: "unlisted_area".into(),
            target: foes[0],
            distance: 9.,
        };
        send(&mut fx, &mut world, used);
        assert_eq!(fx.played, 1, "the look flies to the foe aimed at");
        let on = |unit| FightEvent::StatusOn {
            unit,
            status: status.clone(),
            from: caster,
        };
        // The fight holds no status, so no aura plays: only the spread.
        for (unit, played) in [
            (foes[0], 1),
            (foes[1], 2),
            (foes[2], 3),
            (foes[1], 3),
            (caster, 3),
        ] {
            send(&mut fx, &mut world, on(unit));
            assert_eq!(fx.played, played, "status on {unit:?}");
        }
    }

    #[test]
    fn a_magic_blow_from_afar_flies_like_a_bolt_and_a_blade_in_hand_does_not() {
        use solvane_rules::Side;
        let rules = solvane_rules::test_rules();
        let mut f = Fight::new(&rules, 1, 0.05);
        let bard = f.add_unit(class_sheet(&rules, "bard"), Side::Players, 0.);
        let t = table();
        let reach = f.unit(bard).sheet().reach;
        let book = crate::clips::ClipBook::load(solvane_base::repo::data().join("looks/clips.json")).unwrap();
        let mut lances = 0;
        for class in rules.classes.keys() {
            for a in rules.class_spells(class) {
                if !is_lance(a, reach) {
                    continue;
                }
                lances += 1;
                let mut a = a.clone();
                a.id = "unlisted".into();
                assert!(
                    t.spell(&f, bard, &a).is_some(),
                    "{class}: a lance shows no look"
                );
                assert_eq!(book.ability_slot(&a), Some("cast.bolt"), "{class}");
                // Thrown at arm's reach, the same blow is struck in hand.
                a.range = reach;
                assert!(!is_lance(&a, reach));
                assert_eq!(t.spell(&f, bard, &a), None, "{class}");
            }
        }
        assert!(lances > 0, "no class has a magic blow from afar to check");
    }

    #[test]
    fn one_status_can_show_control_periodic_damage_and_absorption() {
        let t = table();
        let status: StatusDef = serde_json::from_str(
            r#"{
            "id":"unlisted", "duration":9, "cc":"stun", "absorb":{"max_hp_pct":0.1},
            "periodic":{"kind":"damage", "type":"fire", "total":{"spell":1}}
        }"#,
        )
        .unwrap();
        assert_eq!(
            t.auras(&status).collect::<Vec<_>>(),
            ["aura_stun", "aura_mantle", "aura_ward"]
        );
    }

    #[test]
    fn what_lasts_settles_to_one_hint_and_what_is_short_shows_in_full() {
        let t = table();
        let rule = &t.lasting;
        let status = |more: serde_json::Value| -> StatusDef {
            let mut v = serde_json::json!({"id": "unlisted", "duration": 9});
            v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            serde_json::from_value(v).unwrap()
        };
        let toggle = t.stay(&status(serde_json::json!({"toggle": true})));
        assert_eq!(toggle, Stay::Lasts);
        assert_eq!(t.stay(&status(serde_json::json!({"duration": 1800}))), Stay::Lasts);
        assert_eq!(t.stay(&status(serde_json::json!({}))), Stay::Short);
        // A warning and a hold on somebody say something all the time.
        for warns in [
            serde_json::json!({"duration": 600, "tags": ["enrage"]}),
            serde_json::json!({"duration": 600, "cc": "root"}),
        ] {
            assert_eq!(rule.settled(t.stay(&status(warns)), 500.), 0.);
        }
        let one = |stay, age, gain| {
            let s = rule.settled(stay, age);
            rule.strength(s, s, gain)
        };
        let about = |a: f32, b: f32| assert!((a - b).abs() < 1e-6, "{a} is not {b}");
        about(one(toggle, rule.moment_s, 1.), 1.);
        about(one(toggle, 60., 1.), rule.hint);
        about(one(Stay::Short, 30., 1.), 1.);
        about(one(Stay::Short, rule.from_s + rule.settle_s, 1.), rule.hint);
        // In the dark the picture is lighter, not the hint; three share one.
        about(one(toggle, 60., 8.) * 8., rule.hint);
        about(rule.strength(1., 3., 1.) * 3., rule.hint);
    }

    #[test]
    fn renaming_an_ability_keeps_its_delivery_and_plane() {
        let t = table();
        let planes = crate::rifts::PlanesTable::load(&solvane_base::repo::data().join("planes.json")).unwrap();
        let rules = solvane_rules::test_rules();
        let mut f = Fight::new(&rules, 1, 0.05);
        let user = f.add_unit(
            rules.pet_sheet("earth_elemental", 1).unwrap(),
            solvane_rules::Side::Players,
            0.,
        );
        for (original, visual, plane) in [
            ("summon_water_elemental", "call_water", "tide"),
            ("gale_snap", "wind_burst", "gale"),
            ("ember_swarm", "ember_flight", "flame"),
        ] {
            let mut a = rules.classes["magician"]
                .abilities
                .iter()
                .find(|a| a.id == original)
                .unwrap()
                .clone();
            a.id = "unlisted".into();
            assert_eq!(t.spell(&f, user, &a), Some(visual));
            assert_eq!(planes.plane_of(&f, user, &a), Some(plane));
        }
    }

    #[test]
    fn summons_charge_at_the_source_and_break_ground_only_on_arrival() {
        use engine::fx::{FxAnchor, FxPhase};
        let t = table();
        let file = |name: &str| -> Fx {
            let path = solvane_base::repo::game().join(format!("assets/fx/{name}.json"));
            let fx: Fx = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            fx.validate().unwrap();
            fx
        };
        for element in ["earth", "air", "water", "fire"] {
            let charge = file(&t.summons[&format!("{element}_elemental")]);
            assert_eq!(charge.travel_time(8.), 0.);
            // In the hand and as a circle under the caster, never at the place it will rise.
            assert!(charge.layers.iter().all(|l| l.phase == FxPhase::Cast
                && matches!(l.at, FxAnchor::CasterHand | FxAnchor::CasterFeet)));
            let rise = file(&t.arrivals[&format!("{element}_elemental")]);
            assert!(rise
                .layers
                .iter()
                .all(|l| l.phase == FxPhase::Impact && l.at == FxAnchor::TargetFeet));
            assert!(rise.layers.iter().any(|l| l.orbit.is_some()));
        }
        assert!(!t.arrivals.contains_key("spirit_wolf"));
    }

    #[test]
    fn aura_lifetime_uses_the_recipient_even_for_simultaneous_effects() {
        let t = table();
        let rules = solvane_rules::test_rules();
        let mut f = Fight::new(&rules, 1, 0.05);
        let unit = f.add_unit(
            rules.pet_sheet("earth_elemental", 1).unwrap(),
            solvane_rules::Side::Players,
            0.,
        );
        for (id, duration) in [("mist", 0.1), ("sting", 0.3)] {
            let def: StatusDef = serde_json::from_value(serde_json::json!({
                "id": id, "tags": ["poison"], "duration": duration
            }))
            .unwrap();
            f.give_status(unit, &def);
        }
        let visible = |f: &Fight| {
            t.active_auras(f, unit)
                .map(|(_, name)| name.to_string())
                .collect::<std::collections::BTreeSet<_>>()
        };
        let first = visible(&f);
        assert_eq!(first.len(), 1);
        for _ in 0..4 {
            f.step();
        }
        assert_eq!(visible(&f), first);
        assert!(t.active_auras(&f, unit).all(|(def, _)| def.id != "mist"));
        for _ in 0..4 {
            f.step();
        }
        assert!(visible(&f).is_empty());
    }

    /// Every effect file parses and its sounds decode (slow: decodes the mp3s).
    #[test]
    #[ignore = "slow"]
    fn every_effect_file_loads() {
        let fx = SpellFx::load(&solvane_base::repo::data().join("fx.json"), &solvane_base::repo::game().join("assets/fx")).unwrap();
        assert_eq!(fx.effects.len(), fx.table.names().len());
        assert!(fx.effect("tick_enchanted").is_some());
    }

    struct T;
    impl Timing for T {
        fn swing_hit_s(&self, _: UnitId) -> f32 {
            0.4
        }
        fn ability_hit_s(&self, _: UnitId, _: &str, d: f32) -> f32 {
            d / BOLT_MPS
        }
    }

    fn st(e: FightEvent) -> Stamped {
        Stamped {
            tick: 0,
            event: Event::Fight(e),
        }
    }

    #[test]
    fn a_body_stands_until_the_blow_that_killed_it_lands() {
        let mut stage = Stage::default();
        let bolt = |d| FightEvent::Used { unit: 0, ability: "bolt".into(), target: 1, distance: d };
        assert!(!stage.down(1, true));
        // The fight has it dead; this frame's events are not on stage yet.
        assert!(!stage.down(1, false), "dropped before the news of its death");
        stage.push(vec![st(bolt(20.)), st(FightEvent::Died { unit: 1, killer: 0 })], 10., &T);
        stage.due(10.);
        assert!(!stage.down(1, false), "dropped while the bolt flew");
        assert!(stage.due(10. + 20. / BOLT_MPS + 0.01).len() == 1);
        assert!(stage.down(1, false));
        // Up again, and a unit that was dead before anyone looked.
        assert!(!stage.down(1, true) && !stage.down(1, false));
        assert!(!stage.down(2, false) && stage.down(2, false));
    }

    #[test]
    fn breaking_aura_waits_for_the_visually_staged_hit_on_its_owner() {
        let mut stage = Stage::default();
        let off = |unit| {
            st(FightEvent::StatusOff {
                unit,
                status: "mesmerized".into(),
            })
        };
        stage.push(
            vec![
                st(FightEvent::Used {
                    unit: 0,
                    ability: "bolt".into(),
                    target: 1,
                    distance: 20.,
                }),
                st(FightEvent::Hit {
                    user: 0,
                    target: 1,
                    amount: 4.,
                    crit: false,
                    blocked: false,
                    cause: Cause::Ability("bolt".into()),
                    dtype: solvane_rules::data::DamageType::Slash,
                    resisted: 0.0,
                }),
                off(1),
                off(2),
            ],
            10.,
            &T,
        );
        assert!(matches!(
            stage.due(10.)[..],
            [
                Event::Fight(FightEvent::Used { .. }),
                Event::Fight(FightEvent::StatusOff { unit: 2, .. })
            ]
        ));
        assert!(stage.due(10.7).is_empty());
        assert!(matches!(
            stage.due(10.8)[..],
            [
                Event::Fight(FightEvent::Hit { .. }),
                Event::Fight(FightEvent::StatusOff { unit: 1, .. })
            ]
        ));
    }

    #[test]
    fn caster_pulses_warn_then_ripple_without_a_bolt_or_second_sound() {
        let t = table();
        let rules = solvane_rules::test_rules();
        let mut f = Fight::new(&rules, 1, 0.05);
        let user = f.add_unit(
            rules.pet_sheet("earth_elemental", 1).unwrap(),
            solvane_rules::Side::Mobs,
            0.,
        );
        let bosses = rules.bestiary.bosses.iter();
        for a in bosses.flat_map(|b| &b.abilities) {
            if let Delivery::Pulse(Some(_)) = delivery(&f, user, a) {
                let name = t.spell(&f, user, a).unwrap_or_else(|| panic!("{} has no pulse", a.id));
                check_pulse_fx(name);
            }
        }
    }

    fn check_pulse_fx(name: &str) {
        use engine::fx::{FxAnchor, FxPhase, FxWhat};
        let fx: Fx = serde_json::from_slice(
            &std::fs::read(solvane_base::repo::game().join(format!("assets/fx/{name}.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(fx.travel_time(15.0), 0.0);
        assert!(fx.layers.iter().all(|l| {
            matches!(l.at, FxAnchor::Target | FxAnchor::TargetFeet)
                && !matches!(&l.what, FxWhat::Sound(_))
        }));
        assert!(fx.layers.iter().any(|l| {
            l.phase == FxPhase::Cast
                && l.delay == 0.0
                && l.duration.is_none()
                && matches!(&l.what, FxWhat::Sigil(_))
        }));
        assert!(fx.layers.iter().any(|l| {
            l.phase == FxPhase::Impact
                && matches!(&l.what, FxWhat::Sigil(s) if s.radius[1] > s.radius[0])
        }));
    }

    #[test]
    fn repeated_magic_keeps_faces_clear_and_does_not_stack_lamps() {
        use engine::fx::{FxAnchor, FxPhase, FxSigilShape, FxSilhouette, FxWhat};
        let power = table().power(u32::MAX);
        assert!(power < 2.);
        for entry in std::fs::read_dir(solvane_base::repo::game().join("assets/fx")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            // Parsing the timeline doesn't decode any audio.
            let fx: Fx = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            fx.validate()
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let name = path.file_stem().unwrap().to_str().unwrap();
            let mut animated = false;
            let mut trail = false;
            let mut particles = 0;
            for layer in &fx.layers {
                if let FxWhat::Volume(v) = &layer.what {
                    if layer.orbit.is_some() {
                        assert!(
                            v.radius.iter().all(|&r| r <= 0.7),
                            "{name} sweeps a volume wider than the body"
                        );
                    }
                }
                if let FxWhat::Particles(p) = &layer.what {
                    animated |= matches!(p.silhouette, FxSilhouette::Animated(_));
                    if layer.phase == FxPhase::Travel && p.rate > 0. {
                        assert!(p.trail, "{name} should space emissions along the flight");
                        assert_eq!(layer.at, FxAnchor::Projectile, "{name}");
                        trail = true;
                    }
                    // Count every burst and a full lifetime of each stream,
                    // allowing Engine's 15% lifetime variation at peak power.
                    particles += (p.burst as f32 * power).round() as u32
                        + (p.rate * power * p.lifetime * 1.15).ceil() as u32;
                }
                let repeated = name.starts_with("tick_")
                    || (name.starts_with("aura_") && layer.phase == FxPhase::Status);
                assert!(
                    !matches!(&layer.what, FxWhat::Sigil(s) if s.shape == FxSigilShape::Lattice),
                    "{name} obscures the character"
                );
                if matches!(name, "aura_mez" | "aura_stun" | "aura_silence") {
                    assert_eq!(layer.at, FxAnchor::TargetTop, "{name} must clear the face");
                }
                if repeated {
                    assert!(
                        !matches!(&layer.what, FxWhat::Light(_) | FxWhat::Volume(_)),
                        "{name} adds a persistent or repeated volume or light"
                    );
                }
                // A status that is a light source (Phantom Lantern): one
                // lamp and no volume, on the player who cast it.
                if name.starts_with("light_") {
                    assert!(
                        !matches!(&layer.what, FxWhat::Volume(_)),
                        "{name} adds a persistent volume"
                    );
                }
            }
            if name.starts_with("light_") {
                let lamps = (fx.layers.iter())
                    .filter(|l| matches!(&l.what, FxWhat::Light(_)))
                    .count();
                assert_eq!(lamps, 1, "{name} is exactly one light");
            }
            if fx.speed.is_some_and(|speed| speed > 0.) {
                assert!(
                    animated && trail,
                    "{name} needs an animated projectile trail"
                );
                assert!(particles <= 64, "{name} estimates {particles} particles");
            }
        }
    }

    #[test]
    fn blows_wait_for_the_swing_and_bolts_for_their_flight() {
        let (a, b): (UnitId, UnitId) = (0, 1);
        let mut stage = Stage::default();
        stage.push(
            vec![
                st(FightEvent::Swing { unit: a, target: b }),
                st(FightEvent::Hit {
                    user: a,
                    target: b,
                    amount: 5.0,
                    crit: false,
                    blocked: false,
                    cause: Cause::Swing,
                    dtype: solvane_rules::data::DamageType::Slash,
                    resisted: 0.0,
                }),
                st(FightEvent::Used {
                    unit: b,
                    ability: "bolt".into(),
                    target: a,
                    distance: 20.0,
                }),
                st(FightEvent::Missed {
                    user: b,
                    target: a,
                    kind: MissKind::Resist,
                    cause: Cause::Ability("bolt".into()),
                    status: None,
                }),
            ],
            10.0,
            &T,
        );
        let now: Vec<_> = stage.due(10.0);
        assert_eq!(now.len(), 2, "the swing and the use show at once");
        assert!(stage.due(10.39).is_empty());
        assert!(matches!(
            stage.due(10.4)[..],
            [Event::Fight(FightEvent::Hit { .. })]
        ));
        assert!(stage.due(10.7).is_empty());
        assert!(matches!(
            stage.due(10.8)[..],
            [Event::Fight(FightEvent::Missed { .. })]
        ));
        assert_eq!(stage.pending(), 0);
    }
}
