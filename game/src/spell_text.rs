//! Spell and ability descriptions in words, made from the rules data
//! (`data/classes/*.json`, `data/mobs.json` pets), so what a player reads is
//! what the game plays: nothing written by hand to keep up to date.
//!
//! [`ability_details`] says what one ability does, with real numbers when a
//! caster's sheet is given (the player's level and gear, before buffs);
//! [`pet_details`] says everything about a summon at its owner's level.
//! [`aura_lines`] says what a buff or debuff does to whoever has it now.
//! Engine-free: `spell_card.rs` draws them (augment book, trainer list).
//! Arnd 2026-12-12: "a detailed spell description ... if the spell summons a
//! pet, an (i) info button that opens a modal that details the pet".

use crate::augment_ui::resource_name;
use crate::host::{hiding, Hiding};
use solvane_base::words::{capital, spaced};
use solvane_rules::data::{
    Ability, Amount, Attr, Cc, Condition, Cost, DamageType, Effects, Event, Periodic, Proc,
    ResistChannel, Stat, StatMod, StatusDef, TargetKind, Trigger, Who,
};
use solvane_rules::sheet::Sheet;
use solvane_rules::Rules;
use std::collections::BTreeMap;

mod auras;
pub use auras::aura_lines;
use auras::is;

/// What one ability does, in words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AbilityDetails {
    pub id: String,
    pub name: String,
    /// "Spell, level 12" / "Skill, level 1".
    pub kind: String,
    /// Cast, cooldown, cost, range, target, area, needs: label and value.
    pub facts: Vec<(String, String)>,
    /// What it does, one sentence each, numbers at the caster's level.
    pub lines: Vec<String>,
    /// Optional player-facing advice from the ability definition.
    pub description: String,
    /// The pet it summons (`pets` in `mobs.json`).
    pub pet: Option<String>,
    /// The rules do nothing with it yet (no effects): the description says what it
    /// will do. Shown plainly, never hidden.
    pub planned: bool,
}

/// Everything about a summon at its owner's level.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PetDetails {
    pub id: String,
    pub name: String,
    /// "Undead, skeleton" and its level.
    pub kind: String,
    pub level: u32,
    /// Health, damage, attack speed...: label and value.
    pub stats: Vec<(String, String)>,
    /// Its own attacks and abilities: name, when it uses it, what it does.
    pub attacks: Vec<(String, Vec<String>)>,
    /// Always-on traits (auras, reactive bodies), threat, looks.
    pub specials: Vec<String>,
    /// The owner's abilities and masteries that work on this pet.
    pub owner: Vec<String>,
    /// What the pet augments on its summoning spell give, on the pet and
    /// on its owner while it is out, and what they cost.
    pub boons: Vec<String>,
    /// How pets behave in general: commands, death, logout, rest.
    pub rules: Vec<String>,
}

/// Whose numbers the words use.
struct Ctx<'a> {
    rules: &'a Rules,
    caster: Option<&'a Sheet>,
    names: BTreeMap<String, String>,
    /// The level costs and upkeeps are priced at (the caster's, or the
    /// ability's own without one).
    cost_level: u32,
    /// Numbers alone, without what they are made of (tooltips).
    brief: bool,
}

/// Display names of everything a status id may refer to (abilities share
/// ids with the statuses they put on).
fn names(rules: &Rules) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for c in rules.classes.values() {
        for a in &c.abilities {
            m.entry(a.id.clone()).or_insert_with(|| a.name.clone());
        }
    }
    for p in &rules.mobs.pets {
        m.entry(p.id.clone()).or_insert_with(|| p.name.clone());
        for a in &p.abilities {
            m.entry(a.id.clone()).or_insert_with(|| a.name.clone());
        }
    }
    m
}

/// What the wearer notices, then the same effects as on a buff card with their numbers.
/// Item cards use base amounts and readable tag names, without building a spell index per item.
pub(crate) fn enchantment_lines(rules: &Rules, aspect: &solvane_rules::items::AspectDef, level: u32) -> Vec<String> {
    let cx = Ctx { rules, caster: None, names: BTreeMap::new(), cost_level: level, brief: false };
    let mut lines = vec![aspect.description.clone()];
    let s = &aspect.status;
    if !(s.procs.is_empty() && s.mods.is_empty() && s.periodic.is_none()) {
        cx.status(s, &mut lines);
    }
    lines
}

/// "1.5", "12", "0.25" (no trailing zeros).
pub fn num(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn pct(v: f32) -> String {
    format!("{}%", num(v * 100.0))
}

/// "+12", "−30%": how much a stat moves.
fn signed(v: f32, flat: bool) -> String {
    let sign = if v >= 0.0 { "+" } else { "−" };
    format!("{sign}{}", if flat { num(v.abs()) } else { pct(v.abs()) })
}

fn secs(v: f32) -> String {
    if v >= 120.0 && (v % 60.0).abs() < 0.01 {
        format!("{} min", num(v / 60.0))
    } else {
        format!("{} s", num(v))
    }
}

/// How a line about a status that stays on begins.
fn lead(s: &StatusDef) -> Option<&'static str> {
    let has = |tag: &str| s.tags.iter().any(|t| t == tag);
    s.toggle.then(|| {
        if has("song") {
            "While the song plays"
        } else if s.is_enchantment() {
            "While you wear it"
        } else if has("form") {
            "While in this form"
        } else {
            "While it is on"
        }
    })
}

/// "slash", "lightning".
pub fn damage_name(t: DamageType) -> String {
    format!("{t:?}").to_lowercase()
}

/// How long hiding holds and what ends it. `walk_key` is the key to hold,
/// by its name.
pub fn hiding_ends(h: Hiding, walk_key: &str) -> String {
    let (holds, run) = if h.run_ends {
        (format!("Holds at a walk (hold {walk_key})"), "run, ")
    } else {
        ("Holds at any speed".to_string(), "")
    };
    format!("{holds}. Ends when you {run}attack, use most powers, enter combat, talk or interact")
}

fn channel(c: ResistChannel) -> String {
    format!("{c:?}").to_lowercase()
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| {
        f.to_lowercase().collect::<String>() + c.as_str()
    })
}

impl Ctx<'_> {
    fn name(&self, id: &str) -> String {
        self.names
            .get(id)
            .cloned()
            .unwrap_or_else(|| capital(&spaced(id)))
    }

    fn level(&self) -> Option<u32> {
        self.caster.map(|s| s.level)
    }

    /// "142 fire damage (180% spell power)" with a caster, else
    /// "180% spell power as fire damage"; `noun` may be empty.
    fn amount(&self, a: &Amount, heal: bool, noun: &str) -> String {
        let mut parts = vec![];
        if a.weapon != 0.0 {
            parts.push(format!("{} weapon damage", pct(a.weapon)));
        }
        if a.spell != 0.0 {
            parts.push(format!("{} spell power", pct(a.spell)));
        }
        if a.max_hp_pct != 0.0 {
            parts.push(format!("{} of max health", pct(a.max_hp_pct)));
        }
        if a.flat != 0.0 && (parts.is_empty() || self.caster.is_none()) {
            parts.push(num(a.flat));
        }
        let scaling = parts.join(" + ");
        match self.caster {
            // A share of the receiver's health has no number before a target.
            Some(s) if a.weapon != 0.0 || a.spell != 0.0 => {
                let v = self.rules.amount_for(s, a, heal, 0.0);
                if self.brief {
                    format!("{} {noun}", v.round()).trim_end().to_string()
                } else if noun.is_empty() {
                    format!("{} ({scaling})", v.round())
                } else {
                    format!("{} {noun} ({scaling})", v.round())
                }
            }
            _ if noun.is_empty() => scaling,
            _ => format!("{scaling} as {noun}"),
        }
    }

    fn who(&self, w: Who) -> &'static str {
        match w {
            Who::Target => "the target",
            Who::Caster => "you",
            Who::Pet => "your pet",
            Who::Party => "you and your group nearby",
            Who::Allies => "your allies nearby",
        }
    }

    fn tag(&self, tag: &str, me: bool) -> String {
        if let Some(n) = self.names.get(tag) {
            return if me {
                format!("{n} is up")
            } else {
                format!("under {n}")
            };
        }
        match tag {
            "dot" => "suffering damage over time".into(),
            "stun" => "stunned".into(),
            "root" => "rooted".into(),
            "snare" => "snared".into(),
            "mez" => "mesmerized".into(),
            "fear" => "feared".into(),
            "silence" => "silenced".into(),
            "stealth" => "hidden".into(),
            t => spaced(t),
        }
    }

    fn condition(&self, c: &Condition) -> String {
        use Condition::*;
        match c {
            TargetHpBelow { pct: p } => format!("the target is below {} health", pct(*p)),
            TargetHpAbove { pct: p } => format!("the target is above {} health", pct(*p)),
            SelfHpBelow { pct: p } => format!("you are below {} health", pct(*p)),
            SelfHpAbove { pct: p } => format!("you are above {} health", pct(*p)),
            SelfResourceAtLeast { resource, amount } => {
                format!(
                    "you have at least {} {}",
                    num(*amount),
                    resource_name(*resource)
                )
            }
            SelfResourcePctBelow { resource, pct: p } => {
                format!("your {} is below {}", resource_name(*resource), pct(*p))
            }
            SelfResourcePctAbove { resource, pct: p } => {
                format!("your {} is above {}", resource_name(*resource), pct(*p))
            }
            TargetHas { tag } => format!("the target is {}", self.tag(tag, false)),
            TargetLacks { tag } => format!("the target is not {}", self.tag(tag, false)),
            SelfHas { tag } => match self.names.get(tag) {
                Some(n) => format!("{n} is up"),
                None => format!("you are {}", self.tag(tag, true)),
            },
            SelfLacks { tag } => match self.names.get(tag) {
                Some(n) => format!("{n} is not up"),
                None => format!("you are not {}", self.tag(tag, true)),
            },
            DistanceAbove { m } => format!("the target is farther than {} m", num(*m)),
            DistanceBelow { m } => format!("the target is within {} m", num(*m)),
            PetPresent => "you have a living pet".into(),
            PetAbsent => "you have no pet".into(),
            PetHpBelow { pct: p } => format!("your pet is below {} health", pct(*p)),
            PetLacks { tag } => format!("your pet is not {}", self.tag(tag, false)),
            Recent { event, within } => {
                let e = match event {
                    Event::Parry => "parrying",
                    Event::Block => "blocking",
                    Event::Dodge => "dodging",
                    Event::Crit => "a critical hit",
                    Event::Kill => "a kill",
                    Event::Stunned => "stunning or interrupting your target",
                    Event::FriendDied => "a friend's death",
                };
                format!("within {} of {e}", secs(*within))
            }
            TargetLacksSoon { tag, s } => format!(
                "the target is not {} for longer than {}",
                self.tag(tag, false),
                secs(*s)
            ),
            TargetCasting => "the target is casting".into(),
            TargetCastEndsWithin { s } => format!("the target's cast ends within {}", secs(*s)),
            TargetLooksAway => "the target is fighting someone else".into(),
            HasAggro => "your target is attacking you".into(),
            InCombat => "in combat".into(),
            OutOfCombat => "out of combat".into(),
            Charmed => "while charmed".into(),
            Uncharmed => "while nobody holds it charmed".into(),
            FriendHurt { pct: p } => format!("a friend nearby is below {} health", pct(*p)),
            Alone => "no friend is near".into(),
            NotAlone => "a friend is near".into(),
            FriendFallen { m } => format!("a fallen friend lies within {} m", num(*m)),
            TargetFaces => "the target is looking at you".into(),
            TargetTurnsBack => "you are behind the target".into(),
            TargetHasFriend { m } => format!("a friend of the target fights within {} m of it", num(*m)),
            AlarmUp => "the alarm is up".into(),
            AlarmDown => "the alarm is not up".into(),
            Any { of } => of
                .iter()
                .map(|c| self.condition(c))
                .collect::<Vec<_>>()
                .join(" or "),
            All { of } => of
                .iter()
                .map(|c| self.condition(c))
                .collect::<Vec<_>>()
                .join(" and "),
        }
    }

    fn stat_name(&self, s: Stat) -> (String, bool) {
        use Stat::*;
        // (name, shown as a flat number rather than a percent)
        let (n, flat) = match s {
            Attr(a) => (
                match a {
                    self::Attr::Str => "Strength",
                    self::Attr::Dex => "Cunning",
                    self::Attr::Res => "Resonance",
                }
                .to_string(),
                true,
            ),
            MaxHpPct => ("max health".into(), false),
            ArmorPct => ("armour".into(), false),
            DamageDonePct => ("damage done".into(), false),
            DamageTakenPct => ("damage taken".into(), false),
            PhysicalTakenPct => ("physical damage taken".into(), false),
            MeleeHaste => ("attack speed".into(), false),
            SpellHaste => ("casting speed".into(), false),
            MoveSpeedPct => ("run speed".into(), false),
            Resist(c) => (format!("{} resist", channel(c)), true),
            ResistAll => ("all resists".into(), true),
            CritChance => ("critical chance".into(), false),
            CritDamage => ("critical damage".into(), false),
            AttackPower => ("attack power".into(), true),
            SpellPower => ("spell power".into(), true),
            HealingPower => ("healing power".into(), true),
            HealingDonePct => ("healing done".into(), false),
            HealingTakenPct => ("healing taken".into(), false),
            PrimaryRegenFull => ("full power regeneration on top, however low it is".into(), false),
            PrimaryRegenPct => ("primary power regeneration".into(), false),
            RegenPct => ("regeneration".into(), false),
            HpRegenPct => ("health recovery out of a fight".into(), false),
            SitHpPct => ("health recovery while sitting".into(), false),
            HpRegenCombat => ("max health regained per second in a fight".into(), false),
            Dodge => ("dodge".into(), false),
            Parry => ("parry".into(), false),
            Block => ("block".into(), false),
            ThreatPct => ("threat".into(), false),
            ArmorPierce => ("armour ignored".into(), false),
            SongUpkeepPct => ("song upkeep".into(), false),
            Regen(r) => (format!("{} per second", crate::augment_ui::resource_name(r)), true),
            Lifesteal => ("weapon damage returned as health".into(), false),
            PeriodicDamagePct => ("damage over time".into(), false),
            BaneDamagePct => ("damage to the undead and the Blighted".into(), false),
            PetPowerPct => ("pet power".into(), false),
            BlockValue => ("damage stopped by a block".into(), true),
            Poise => ("chance to shrug off stuns and knockbacks".into(), false),
            Stealth => ("stealth".into(), true),
            Detection => ("metres of map charted round you".into(), true),
        };
        (n, flat)
    }

    fn stat_mod(&self, m: &StatMod) -> String {
        let (name, flat) = self.stat_name(m.stat);
        let fmt = |v: f32| signed(v, flat);
        let v = m.value + m.per_level * (self.level().unwrap_or(1).max(1) - 1) as f32;
        let mut s = format!("{name} {}", fmt(v));
        if m.per_level != 0.0 {
            let at60 = m.value + m.per_level * 59.0;
            s.push_str(&format!(" (grows with level, {} at 60)", fmt(at60)));
        }
        s
    }

    fn cc(&self, c: Cc) -> &'static str {
        match c {
            Cc::Stun => "Stuns",
            Cc::Root => "Roots",
            Cc::Mez => "Mesmerizes",
            Cc::Fear => "Fears",
            Cc::Silence => "Silences",
            Cc::Charm => "Charms",
            Cc::Turn => "Turns",
        }
    }

    fn cc_why(&self, c: Cc) -> &'static str {
        match c {
            Cc::Stun => "cannot act or move",
            Cc::Root => "cannot move, can still act",
            Cc::Mez => "cannot act or move, any damage wakes it",
            Cc::Fear => "runs away and does not act",
            Cc::Silence => "cannot cast spells",
            Cc::Charm => "fights for you until the charm breaks",
            Cc::Turn => "fights the nearest of its friends, who fights back",
        }
    }

    fn triggered(&self, p: &Proc) -> String {
        let trig = match p.trigger {
            Trigger::OnHit => "On each hit".to_string(),
            Trigger::OnCrit => "On a critical hit".to_string(),
            Trigger::OnStruck => "When struck in melee".to_string(),
            Trigger::OnParry => "On a parry".to_string(),
            Trigger::OnDodge => "On a dodge".to_string(),
            Trigger::OnBlock => "On a block".to_string(),
            Trigger::OnLowHp => format!("When below {} health", pct(p.hp_pct)),
            Trigger::OnCast => "After each spell cast".to_string(),
            Trigger::OnInterrupt => "On interrupting a cast".to_string(),
            Trigger::OnKill => "When a foe falls to you".to_string(),
        };
        let mut extra = vec![];
        if p.chance < 1.0 {
            extra.push(format!("{} chance", pct(p.chance)));
        }
        if p.icd > 0.0 {
            extra.push(format!("at most once every {}", secs(p.icd)));
        }
        if let Some(w) = &p.when {
            extra.push(format!("only while {}", self.condition(w)));
        }
        if let Some(d) = p.school {
            extra.push(format!("{} damage only", damage_name(d)));
        }
        let extra = if extra.is_empty() {
            String::new()
        } else {
            format!(" ({})", extra.join(", "))
        };
        let mut inner = vec![];
        for fx in &p.effects {
            self.effects(fx, &mut inner);
        }
        if p.around > 0.0 {
            inner.push(format!("Reaches every foe within {} m", num(p.around)));
        }
        let inner: Vec<String> = inner.iter().map(|l| lower_first(l)).collect();
        format!("{trig}{extra}: {}", inner.join("; "))
    }

    /// "Costs 0.95 mana every second while it is up", priced at `cost_level`.
    fn upkeep(&self, u: &Cost) -> Option<String> {
        let mut c = vec![];
        let flat = u.amount + u.base_amount(self.cost_level);
        if flat > 0.0 {
            c.push(format!("{} {}", num(flat), resource_name(u.resource)));
        }
        if u.pct_of_max > 0.0 {
            c.push(format!(
                "{} of max {}",
                pct(u.pct_of_max),
                resource_name(u.resource)
            ));
        }
        (!c.is_empty()).then(|| format!("Costs {} every second while it is up", c.join(" + ")))
    }

    fn charm_rules(&self, out: &mut Vec<String>) {
        let cc = &self.rules.combat.cc;
        out.push(format!(
            "Up to {} at your level. Cunning reduces the risk of a break.",
            secs(cc.control_at(0).charm_seconds)
        ));
        let now = self.level().map_or(String::new(), |l| {
            format!(" (now level {})", cc.permanent_charm_level(l))
        });
        out.push(format!(
            "Permanent on creatures up to {}% of your level{now}. Ends on dismissal, death or logout.",
            cc.permanent_charm_pct
        ));
        out.push(format!(
            "On release, the creature turns on you with the threat of {} average weapon hits.",
            num(cc.charm_threat_hits)
        ));
        let ranks: Vec<_> = self.rules.mobs.ranks.iter()
            .filter(|(_, rule)| rule.immune.contains(&Cc::Charm))
            .map(|(&rank, _)| self.rules.ui.rank_names.of(rank).word.as_str())
            .collect();
        if !ranks.is_empty() {
            out.push(format!("Immune ranks · {}", ranks.join(", ")));
        }
    }

    fn control_breaks(&self, c: Cc, out: &mut Vec<String>) {
        if !matches!(c, Cc::Charm | Cc::Mez) {
            return;
        }
        let cc = &self.rules.combat.cc;
        let risk = |gap| {
            let band = cc.control_at(gap);
            pct(if c == Cc::Charm { band.charm_break } else { band.mez_break })
        };
        out.push(format!(
            "Base break chance every {} · +3 levels {} · +5 levels {}",
            secs(cc.control_check), risk(3), risk(5)
        ));
    }

    fn summon(&self, e: &Effects, out: &mut Vec<String>) {
        if let Some(p) = &e.summon {
            let name = self
                .rules
                .pet(p)
                .map_or(capital(&spaced(p)), |d| d.name.clone());
            out.push(format!("Summons your {name} to fight at your side"));
            self.major_upkeep(out);
        }
    }

    fn major_upkeep(&self, out: &mut Vec<String>) {
        let (first, extra, _) = self.rules.pet_shares(self.caster);
        let mut line = if self.caster.is_some() {
            format!("The first major pet costs {} of full natural recovery", pct(first))
        } else {
            "The first major pet costs a class share of full natural recovery".into()
        };
        let tag = &self.rules.mobs.pet_rules.collective_owner_tag;
        if self.caster.is_some_and(|s| s.tags.contains(tag)) {
            line.push_str(&format!(". Each additional element costs another {}", pct(extra)));
        }
        out.push(line);
    }

    /// The followers a spell calls, how long they stay and what they cost.
    fn train(&self, s: &StatusDef, dur: &str, out: &mut Vec<String>) {
        let Some(solvane_rules::data::Pastime::Train { count, threat, .. }) = s.pastime.as_deref() else { return };
        let level = self.rules.mobs.pet_rules.minion_level_pct;
        let one = *count == 1;
        let who = if one { "minion" } else { "minions" };
        out.push(format!("Calls {count} {who} at {level}% of your level to defend you{dur}"));
        out.push(if s.toggle {
            let (_, _, share) = self.rules.pet_shares(self.caster);
            format!("Each costs {} of full natural recovery", pct(share))
        } else {
            format!("{} no power to keep", if one { "It costs" } else { "They cost" })
        });
        if *threat > 1. {
            out.push("Enemies would rather fight it than you".into());
        }
        out.push("The effect ends when the last one leaves".into());
    }

    /// What the fight makes of a status by its tags (`fight.rs`).
    fn oaths(&self, s: &StatusDef, dur: &str, out: &mut Vec<String>) {
        if is(s, "deathless") {
            out.push(format!("No blow can take your last point of health{dur}"));
        }
        if is(s, "duel") {
            out.push(format!("Only the enemy you swear it against can hurt you{dur}"));
            out.push("The duel ends when that enemy falls".into());
        }
    }

    /// What its use does to the rest of other abilities.
    fn rests(&self, e: &Effects, out: &mut Vec<String>) {
        for c in &e.cooldowns {
            let n = self.name(&c.ability);
            if c.reduce < 0.0 {
                out.push(format!("Puts {n} on a {} cooldown too", secs(-c.reduce)));
            } else if c.reduce >= 300.0 {
                out.push(format!("Resets {n}'s cooldown"));
            } else if c.reduce > 0.0 {
                out.push(format!("Takes {} off {n}'s cooldown", secs(c.reduce)));
            }
        }
    }

    fn status(&self, s: &StatusDef, out: &mut Vec<String>) {
        let who = self.who(s.on);
        let dur = if !s.toggle && s.duration > 0.0 {
            format!(" for {}", secs(s.duration))
        } else {
            String::new()
        };
        let lead = lead(s);
        let start = out.len();
        self.train(s, &dur, out);
        self.oaths(s, &dur, out);
        if is(s, "duel_foe") {
            return; // the other half of the oath says it
        }
        if let Some(c) = s.cc {
            let mut l = format!("{} {who}{dur} ({})", self.cc(c), self.cc_why(c));
            if s.break_chance_on_hit > 0.0 {
                l.push_str(&format!(
                    "; each hit has a {} chance to break it",
                    pct(s.break_chance_on_hit)
                ));
            }
            out.push(l);
            self.control_breaks(c, out);
            if c == Cc::Charm {
                self.charm_rules(out);
                self.major_upkeep(out);
            }
        }
        if !s.mods.is_empty() {
            let mods: Vec<String> = s.mods.iter().map(|m| self.stat_mod(m)).collect();
            let mods = mods.join(", ");
            out.push(match (lead, s.on) {
                (Some(l), Who::Caster) => format!("{l}: {mods}"),
                // The item puts it on its wearer, whatever it says.
                (Some(l), _) if s.is_enchantment() => format!("{l}: {mods}"),
                (Some(l), _) => format!("{l}, {who} get {mods}"),
                (None, _) if s.cc.is_some() => format!("Also {mods}"),
                (None, Who::Target) => format!("The target gets {mods}{dur}"),
                (None, _) => format!("Gives {who} {mods}{dur}"),
            });
        }
        if let Some(a) = &s.absorb {
            let amt = if a.weapon == 0.0 && a.spell == 0.0 && a.flat == 0.0 && a.max_hp_pct != 0.0 {
                let whose = if s.on == Who::Caster { "your" } else { "its" };
                format!("{} of {whose} max health in damage", pct(a.max_hp_pct))
            } else {
                format!("{} damage", self.amount(a, true, ""))
            };
            out.push(format!("Shields {who}{dur}: it absorbs up to {amt}"));
        }
        match &s.periodic {
            Some(Periodic::Damage { total, dtype, tick }) => {
                let over = if s.duration > 0.0 && !s.toggle {
                    format!("over {}", secs(s.duration))
                } else {
                    format!("every {} while it lasts", secs(*tick))
                };
                let noun = format!("{} damage", damage_name(*dtype));
                out.push(format!(
                    "Deals {} {over}, in ticks every {}",
                    self.amount(total, false, &noun),
                    secs(*tick)
                ));
            }
            Some(Periodic::Heal { total, tick }) => {
                let over = if s.duration > 0.0 && !s.toggle {
                    format!("over {}", secs(s.duration))
                } else {
                    "while it lasts".to_string()
                };
                out.push(format!(
                    "Heals {who} for {} {over}, every {}",
                    self.amount(total, true, ""),
                    secs(*tick)
                ));
            }
            Some(Periodic::Resource {
                resource,
                per_tick_pct,
                tick,
            }) => {
                let verb = if *per_tick_pct >= 0.0 {
                    "Restores"
                } else {
                    "Drains"
                };
                let whose = match s.on {
                    Who::Caster => "your".to_string(),
                    Who::Target => "the target's".to_string(),
                    Who::Pet => "your pet's".to_string(),
                    _ => format!("{who}'s"),
                };
                out.push(format!(
                    "{verb} {} of {whose} {} every {}",
                    pct(per_tick_pct.abs()),
                    resource_name(*resource),
                    secs(*tick)
                ));
            }
            Some(Periodic::Pulse { effects, tick }) => {
                let mut inner = vec![];
                self.effects(effects, &mut inner);
                let head = match lead {
                    Some(l) => format!("{l}, every {}", secs(*tick)),
                    None => format!("Every {}{dur}", secs(*tick)),
                };
                let inner: Vec<String> = inner.iter().map(|l| lower_first(l)).collect();
                out.push(format!("{head}: {}", inner.join("; ")));
            }
            None => {}
        }
        out.extend(s.upkeep.as_ref().and_then(|u| self.upkeep(u)));
        out.extend(s.procs.iter().map(|p| self.triggered(p)));
        if let Some(h) = hiding(s) {
            let from = if h.from_dead_only { "the undead do" } else { "enemies do" };
            out.push(format!("Hides {who}{dur}: {from} not notice you"));
            out.push(hiding_ends(h, "the Walk key"));
        }
        if out.len() == start && s.pastime.is_none() {
            if s.tags.iter().any(|t| t == "pacified") {
                let social = &self.rules.ai.social;
                out.push(format!(
                    "Calms {who}{dur}: it calls its kin into a fight, or answers their call, only within {} m (else its whole camp, or kin within {} m)",
                    num(social.link_radius * social.pacified_link),
                    num(social.link_radius)
                ));
            } else {
                let n = self.name(&s.id);
                out.push(match lead {
                    Some(l) => format!("{l}, {n} is on {who}"),
                    None => format!("Puts {n} on {who}{dur}"),
                });
            }
        }
        if s.on == Who::Target && !s.unresistable {
            if let Some(ch) = s.resist {
                if let Some(l) = out.get_mut(start) {
                    l.push_str(&format!(" (can be resisted by {} resist)", channel(ch)));
                }
            }
        }
        if s.max_stacks > 1 {
            out.push(format!("Stacks up to {} times", s.max_stacks));
        }
    }

    /// What lies on the ground, what it does and what it turns into.
    fn ground(&self, g: &solvane_rules::data::GroundFx, out: &mut Vec<String>) {
        let mut inside = vec![];
        self.effects(&g.inside, &mut inside);
        let wait = if g.delay > 0.0 { format!(" after {}", secs(g.delay)) } else { String::new() };
        if g.springs {
            out.push(format!(
                "Lies on the ground for up to {}, ready{wait}. The first foe within {} m springs it: {}",
                secs(g.duration),
                num(g.radius),
                inside.join("; ")
            ));
            return;
        }
        out.push(format!(
            "Lies on the ground, {} m wide, for {}{wait}. Each second, to every foe who stands in it: {}",
            num(g.radius * 2.0),
            secs(g.duration),
            if inside.is_empty() { "nothing".into() } else { inside.join("; ") }
        ));
        if let (Some(by), Some(lit)) = (g.lit_by, &g.lit) {
            out.push(format!("{} damage sets it alight, for whoever lights it", capital(&damage_name(by))));
            self.ground(lit, out);
        }
    }

    /// Raising the fallen, and what the trades of enemies brought (`mob_trades.json`).
    fn rarer_effects(&self, e: &Effects, out: &mut Vec<String>) {
        if e.persistent_cooldown {
            out.push("Cooldown continues through death and while offline".into());
        }
        if e.preserve_stealth {
            out.push("Using this power does not break stealth".into());
        }
        if let Some(r) = &e.resurrect {
            out.push(format!(
                "Raises a fallen player within {} m where they lie, with {} health, and takes {} of their Ashen debt away",
                num(r.range),
                pct(r.health),
                pct(r.debt_back)
            ));
        }
        if let Some(g) = &e.ground {
            self.ground(g, out);
        }
        if e.alarm {
            out.push("Raises the alarm: the whole den comes for the target".into());
        }
        if let Some(r) = &e.raise_fallen {
            out.push(format!("The nearest fallen friend within {} m gets up again with {} health, once", num(r.range), pct(r.health)));
        }
    }

    fn effects(&self, e: &Effects, out: &mut Vec<String>) {
        if let Some(d) = &e.damage {
            let ty = if d.use_pet_damage_type {
                format!(
                    "damage of your pet's kind ({} without a pet)",
                    damage_name(d.dtype)
                )
            } else {
                format!("{} damage", damage_name(d.dtype))
            };
            let mut l = format!("Deals {}", self.amount(&d.amount, false, &ty));
            if d.hits > 1 {
                l.push_str(&format!(" {} times, each hit rolling on its own", d.hits));
            }
            let mut extra = vec![];
            if d.lifesteal > 0.0 {
                extra.push(format!("heals you for {} of it", pct(d.lifesteal)));
            }
            if d.unresistable {
                extra.push("cannot be resisted".to_string());
            }
            if d.armor_pierce > 0.0 {
                extra.push(format!("ignores {} of armour", pct(d.armor_pierce)));
            }
            if d.crit_chance > 0.0 {
                extra.push(format!("+{} critical chance", pct(d.crit_chance)));
            }
            for b in &d.bonus {
                if b.crit {
                    extra.push(format!("always critical when {}", self.condition(&b.when)));
                }
                if (b.mult - 1.0).abs() > 1e-4 {
                    extra.push(format!(
                        "{} more when {}",
                        pct(b.mult - 1.0),
                        self.condition(&b.when)
                    ));
                }
            }
            if !extra.is_empty() {
                l.push_str(&format!("; {}", extra.join(", ")));
            }
            out.push(l);
        }
        if let Some(h) = &e.heal {
            let mut l = format!(
                "Heals {} for {}",
                self.who(h.on),
                self.amount(&h.amount, true, "")
            );
            if h.no_threat {
                l.push_str(", making no threat");
            }
            out.push(l);
        }
        for s in &e.statuses {
            self.status(s, out);
        }
        for r in &e.resources {
            let name = resource_name(r.resource);
            let v = if r.pct_of_max != 0.0 {
                format!("{} of max {name}", pct(r.pct_of_max.abs()))
            } else {
                format!("{} {name}", num(r.amount.abs()))
            };
            let take = r.amount < 0.0 || r.pct_of_max < 0.0;
            out.push(match (r.on, take) {
                (Who::Caster, false) => format!("You gain {v}"),
                (Who::Caster, true) => format!("You spend {v}"),
                (w, false) => format!("Gives {} {v}", self.who(w)),
                (w, true) => format!("Takes {v} from {}", self.who(w)),
            });
        }
        if let Some(t) = &e.threat {
            if t.taunt {
                out.push("Taunts: the target turns on you".into());
            }
            if t.flat > 0.0 {
                out.push(format!("Adds {} threat", num(t.flat)));
            }
            if t.mult > 0.0 && (t.mult - 1.0).abs() > 1e-4 {
                out.push(format!("Makes {}× the usual threat", num(t.mult)));
            }
            if t.drop_pct > 0.0 {
                out.push(format!(
                    "Sheds {} of your threat on the target",
                    pct(t.drop_pct)
                ));
            }
            if t.wipe {
                let ch = if t.wipe_chance > 0.0 && t.wipe_chance < 1.0 {
                    format!(" ({} chance to work)", pct(t.wipe_chance))
                } else {
                    String::new()
                };
                out.push(format!("Wipes you from every enemy's mind{ch}"));
            }
        }
        if e.interrupt {
            out.push("Interrupts the target's cast".into());
        }
        if let Some(m) = &e.movement {
            if m.self_move > 0.0 {
                out.push(format!("You leap {} m toward the target", num(m.self_move)));
            } else if m.self_move < 0.0 {
                out.push(format!("You leap {} m back", num(-m.self_move)));
            }
            if m.behind_target {
                out.push("You step behind the target".into());
            }
            if m.pull_target {
                out.push("Pulls the target to you".into());
            }
            if m.knockback > 0.0 {
                out.push(format!("Knocks the target back {} m", num(m.knockback)));
            }
        }
        if let Some(c) = &e.cleanse {
            let n = c.limit.map_or("all".to_string(), |n| n.to_string());
            let tags: Vec<String> = c.tags.iter().map(|t| spaced(t)).collect();
            out.push(format!(
                "Removes {n} {} effects from {}",
                tags.join(" / "),
                self.who(c.on)
            ));
        }
        self.summon(e, out);
        self.rests(e, out);
        if !e.end_statuses.is_empty() {
            let v: Vec<String> = e.end_statuses.iter().map(|s| self.name(s)).collect();
            out.push(format!("Ends {}", v.join(", ")));
        }
        if let Some(p) = &e.portal {
            use solvane_rules::data::TravelNetwork::*;
            let net = match p.network {
                WaySpires => "a Way-Spire you have attuned",
                StarCircles => "a Star-Circle you have attuned",
                Destinations => "a test destination",
            };
            out.push(format!(
                "Opens a doorway to {net} for {}: whoever walks through comes out there",
                secs(p.open_s)
            ));
        }
        self.rarer_effects(e, out);
        if e.call_ally {
            out.push("Calls the party member you target, wherever they are in this world, to your side".into());
        }
        if let Some(r) = e.summon_remains {
            out.push(format!(
                "Brings a gravestone within {} m to your feet: your target's, else your own, else the nearest",
                num(r)
            ));
        }
        if e.pick_lock {
            out.push("Opens a locked door within reach without its key".into());
        }
        if let Some(r) = e.conjure_weapon {
            out.push(format!("Conjures a {} Magic weapon of the fighting style of the party member you target (or your own) at your level into their bags. It hurts spectral undead, cannot be sold, banked or traded, and fades when they leave the world", format!("{r:?}").to_lowercase()));
        }
        if e.illusion {
            out.push("You choose a people and look like one of them while it lasts: every faction sees you as that people, and the alliance's goodwill lifts a poor standing as far as Indifferent".into());
        }
        if e.bind_travel {
            out.push("Sends whoever it is cast on home to their own bind point".into());
        }
        if e.quiet {
            out.push("Starts no fight: the foe stays calm".into());
        }
        if e.switch {
            out.push("Use it again to switch it off".into());
        }
    }
}

pub(crate) fn costs(rules: &Rules, ab: &Ability, level: u32) -> String {
    let v: Vec<String> = ab
        .costs
        .iter()
        .map(|c| {
            let c = rules.combat.cost_at(ab, c, level);
            let name = resource_name(c.resource);
            match (c.amount > 0.0, c.pct_of_max > 0.0) {
                (true, true) => format!("{} + {} {name}", num(c.amount), pct(c.pct_of_max)),
                (false, true) => format!("{} of max {name}", pct(c.pct_of_max)),
                _ => format!("{} {name}", num(c.amount)),
            }
        })
        .collect();
    if v.is_empty() {
        "free".into()
    } else {
        v.join(", ")
    }
}

/// What `ab` does, in words. With `caster` (the user's sheet), damage,
/// healing and growing numbers are worked out at its level and gear.
pub fn ability_details(rules: &Rules, ab: &Ability, caster: Option<&Sheet>) -> AbilityDetails {
    let cx = Ctx {
        rules,
        caster,
        names: names(rules),
        cost_level: caster.map_or(ab.level, |s| s.level.max(ab.level)),
        brief: false,
    };
    let mut facts: Vec<(String, String)> = vec![];
    let cast = if ab.cast > 0.0 {
        let mut c = secs(ab.cast);
        if ab.cast_while_moving {
            c.push_str(", can move while casting");
        }
        c
    } else {
        "instant".into()
    };
    facts.push(("Cast".into(), cast));
    if ab.cooldown > 0.0 {
        let shared = ab.effects.cooldowns.iter().any(|c| c.reduce < 0.0);
        let s = if shared {
            format!("{} (shared)", secs(ab.cooldown))
        } else {
            secs(ab.cooldown)
        };
        facts.push(("Cooldown".into(), s));
    }
    let level = cx.cost_level;
    facts.push(("Cost".into(), costs(rules, ab, level)));
    let target = match ab.target {
        TargetKind::Enemy => "an enemy",
        TargetKind::Ally if ab.pet_first => "a friend, or your pet, or yourself",
        TargetKind::Ally => "a friend, or yourself",
        TargetKind::Caster if ab.requires_pet() => "your pet",
        TargetKind::Caster => "yourself",
    };
    facts.push(("Target".into(), target.into()));
    if ab.target != TargetKind::Caster {
        let r = if ab.range > 0.0 {
            format!("{} m", num(ab.range))
        } else {
            "melee".into()
        };
        facts.push(("Range".into(), r));
    }
    if let Some(a) = &ab.aoe {
        let cap = if a.targets > 0 {
            a.targets
        } else {
            rules.combat.aoe.target_cap
        };
        let mut s = format!("{} m around, up to {cap} foes", num(a.radius));
        if a.hits_mezzed {
            s.push_str(", wakes mesmerized foes");
        } else {
            s.push_str(", spares mesmerized foes");
        }
        if a.unengaged {
            s.push_str(", also foes not yet fighting");
        } else if ab.caster_pulse().is_none() {
            s.push_str(", others only if already fighting");
        }
        facts.push(("Area".into(), s));
    }
    if !ab.requires.is_empty() {
        let v: Vec<String> = ab.requires.iter().map(|c| cx.condition(c)).collect();
        facts.push(("Only when".into(), v.join(", and ")));
    }
    let mut lines = vec![];
    cx.effects(&ab.effects, &mut lines);
    if ab.target == TargetKind::Caster && ab.aoe.is_some() {
        // A self-centred area spell lands on every foe it catches, not on you.
        for l in &mut lines {
            *l = l.replace("the target", "each foe caught");
        }
    }
    let planned = ab.effects == Effects::default();
    if ab.spell && !planned {
        lines.push(if ab.target == TargetKind::Enemy {
            "A spell: silence stops it, and the target may resist it".into()
        } else {
            "A spell: silence stops it".into()
        });
    }
    let kind = format!(
        "{}, level {}",
        if ab.spell { "Spell" } else { "Skill" },
        ab.level
    );
    AbilityDetails {
        id: ab.id.clone(),
        name: ab.name.clone(),
        kind,
        facts,
        lines,
        description: ab.description.clone(),
        pet: ab.effects.summon.clone(),
        planned,
    }
}

/// Everything about pet `pet` for an owner of `level` (`class`: the
/// owner's, for the abilities and masteries that work on it).
pub fn pet_details(
    rules: &Rules,
    pet: &str,
    level: u32,
    class: Option<&str>,
    boon: Option<&solvane_rules::augments::PetBoon>,
) -> Option<PetDetails> {
    let def = rules.pet(pet).ok()?;
    let sheet = rules.pet_sheet(pet, level.max(1)).ok()?;
    let (caster, names, cost_level) = (Some(&sheet), names(rules), sheet.level);
    let cx = Ctx { rules, caster, names, cost_level, brief: false };
    let cv = &rules.mobs.curves;
    let hit = rules.avg_weapon_hit(&sheet);
    let mut stats = vec![
        ("Health".to_string(), format!("{}", sheet.max_hp.round())),
        (
            "Melee".to_string(),
            format!(
                "{} {} damage a hit, one every {} ({} per second)",
                hit.round(),
                damage_name(sheet.weapon_type),
                secs(sheet.delay),
                num((sheet.weapon_dps * 10.0).round() / 10.0)
            ),
        ),
        (
            "Armour".to_string(),
            format!(
                "about {} less physical damage from foes of its level",
                pct(cv.mitigation)
            ),
        ),
        ("Dodge".to_string(), pct(sheet.dodge)),
        ("Critical".to_string(), pct(sheet.crit)),
        (
            "Run speed".to_string(),
            format!("{} m/s, keeps up with you", num(sheet.move_speed)),
        ),
        ("Reach".to_string(), format!("{} m", num(sheet.reach))),
        (
            "Strength".to_string(),
            format!(
                "{} of a standard foe of your level in health, {} in damage",
                pct(sheet.max_hp / cv.hp.at(sheet.level as f32)),
                pct(sheet.weapon_dps / cv.dps.at(sheet.level as f32))
            ),
        ),
    ];
    if sheet.magic_weapon {
        stats.push((
            "Magic".to_string(),
            "its blows count as magic (they hurt spirits)".into(),
        ));
    }
    let mut attacks = vec![];
    for a in &def.abilities {
        let when: Vec<String> = def
            .rotation
            .iter()
            .filter(|r| r.ability == a.id)
            .flat_map(|r| r.when.iter().map(|c| cx.condition(c)))
            .collect();
        let mut lines = vec![];
        let mut head = vec![];
        if a.level > 1 {
            head.push(format!("from your level {}", a.level));
        }
        if a.cooldown > 0.0 {
            head.push(format!("every {}", secs(a.cooldown)));
        }
        if a.range > 0.0 {
            head.push(format!("{} m", num(a.range)));
        }
        if !when.is_empty() {
            head.push(format!("when {}", when.join(" or ")));
        }
        if !head.is_empty() {
            lines.push(capital(&head.join(", ")));
        }
        cx.effects(&a.effects, &mut lines);
        attacks.push((a.name.clone(), lines));
    }
    let mut specials = vec![];
    for p in &def.passives {
        let mut v = vec![];
        cx.status(p, &mut v);
        // A pet's always-on status reads "While it is on, ...": it is always on.
        for l in v {
            specials.push(
                l.replace("While it is on: ", "Always: ")
                    .replace("While it is on, ", "Always, "),
            );
        }
    }
    if def.threat_mult > 1.0 {
        specials.push(format!(
            "Holds the enemy's attention: makes {}× the threat of its damage, so foes stay on it",
            num(def.threat_mult)
        ));
    }
    if !def.palettes.is_empty() {
        specials.push(format!(
            "Its look changes as you grow: {} looks, from level {}",
            def.palettes.len(),
            def.palettes[0].level
        ));
    }
    let mut owner = vec![];
    if let Some(c) = class.and_then(|c| rules.class(c).ok()) {
        for a in &c.abilities {
            let on_pet = a.requires_pet()
                || a.effects.heal.as_ref().is_some_and(|h| h.on == Who::Pet)
                || a.effects.statuses.iter().any(|s| s.on == Who::Pet);
            if on_pet && a.effects.summon.is_none() {
                let mut v = vec![];
                cx_owner(rules, a, &mut v);
                owner.push(format!("{} (level {}): {}", a.name, a.level, v.join("; ")));
            }
        }
        for m in c.masteries.iter().filter(|m| m.role == "pet") {
            for t in &m.tiers {
                owner.push(format!("{} mastery, level {}: {}", m.name, t.level, t.text));
            }
        }
    }
    let mut boons = vec![];
    if let Some(b) = boon {
        for (list, whose) in [
            (&b.pet, "On your pet"),
            (&b.owner, "On you while it is out"),
        ] {
            for st in list.iter() {
                let mut v = vec![];
                cx.status(st, &mut v);
                for l in v {
                    let l = l
                        .replace("While it is on: ", "")
                        .replace("While it is on, ", "");
                    boons.push(format!("{whose}: {}", lower_first(&l)));
                }
            }
        }
    }
    let pr = &rules.mobs.pet_rules;
    let mut prules = vec![
        "Orders on the pet bar: Attack my target, Stay here, Follow; stances Aggressive, Defensive, Passive".to_string(),
    ];
    for (k, label) in [
        ("owner_death", "If you die"),
        ("pet_death", "If it dies"),
        ("logout", "When you leave the game"),
        ("rest", "Resting"),
        ("zoning", "Travel"),
    ] {
        if let Some(v) = pr.persistence.get(k) {
            prules.push(format!("{label}: {v}"));
        }
    }
    let tags: Vec<String> = def.tags.iter().map(|t| capital(t)).collect();
    Some(PetDetails {
        id: def.id.clone(),
        name: def.name.clone(),
        kind: if tags.is_empty() {
            "Pet".into()
        } else {
            tags.join(", ")
        },
        level: sheet.level,
        stats,
        attacks,
        specials,
        owner,
        boons,
        rules: prules,
    })
}

/// The effect sentences of an owner's ability that works on the pet (no
/// caster numbers: the owner's sheet is not at hand here).
fn cx_owner(rules: &Rules, a: &Ability, out: &mut Vec<String>) {
    let cx = Ctx {
        rules,
        caster: None,
        names: names(rules),
        cost_level: a.level,
        brief: false,
    };
    let mut v = vec![];
    cx.effects(&a.effects, &mut v);
    out.extend(v.iter().map(|l| lower_first(l)));
}

/// The three attributes of a sheet: label and value (character sheets).
pub fn attribute_lines(s: &Sheet) -> Vec<(String, String)> {
    [
        (Attr::Str, "Strength"),
        (Attr::Dex, "Cunning"),
        (Attr::Res, "Resonance"),
    ]
    .into_iter()
    .map(|(a, n)| {
        (
            n.to_string(),
            format!("{:.0}", s.attrs.get(&a).copied().unwrap_or(0.0)),
        )
    })
    .collect()
}

/// A sheet's fighting numbers (health `max_hp`, armour, damage, chances):
/// label and value. Shared by the inventory's character sheet and the
/// class overview, so both read the same.
pub fn sheet_lines(rules: &Rules, s: &Sheet, max_hp: f32) -> Vec<(String, String)> {
    let c = &rules.combat;
    let mitigation = s.armor / (s.armor + c.armor_c + c.armor_l * s.level as f32);
    let mut out = vec![];
    out.push(("Health".into(), format!("{max_hp:.0}")));
    out.push((
        "Armour".into(),
        format!("{:.0} ({:.0}%)", s.armor, mitigation * 100.0),
    ));
    out.push(("Weapon DPS".into(), format!("{:.1}", s.weapon_dps)));
    if s.attack_power > 0.0 {
        out.push(("Attack power".into(), format!("{:.0}", s.attack_power)));
    }
    if s.spell_power > 0.0 {
        out.push(("Spell power".into(), format!("{:.0}", s.spell_power)));
    }
    out.push(("Critical".into(), format!("{:.1}%", s.crit * 100.0)));
    out.push(("Dodge".into(), format!("{:.1}%", s.dodge * 100.0)));
    if s.parry > 0.0 {
        out.push(("Parry".into(), format!("{:.1}%", s.parry * 100.0)));
    }
    if s.block > 0.0 {
        out.push(("Block".into(), format!("{:.1}%", s.block * 100.0)));
    }
    if s.climb > 0.0 {
        out.push(("Climbing".into(), format!("{:.0}%", s.climb * 100.0)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    

    use solvane_rules::test_rules as rules;

    #[test]
    fn an_enchantments_card_speaks_of_its_wearer_first_in_words_then_in_numbers() {
        let r = solvane_rules::test_rules();
        for a in &r.loot.aspects {
            let lines = enchantment_lines(r, a, 30);
            assert_eq!(lines[0], a.description);
            let s = &a.status;
            let numbers = !(s.mods.is_empty() && s.procs.is_empty() && s.periodic.is_none());
            assert_eq!(lines.len() > 1, numbers, "{}", a.id);
            assert!(s.mods.is_empty() || lines[1].starts_with("While you wear it: "), "{}", lines[1]);
        }
    }

    #[test]
    fn reserve_cards_show_the_window_the_cost_and_stealth() {
        let r = rules();
        let card = ability_details(r, r.class_ability("rogue", "knifes_edge").unwrap(), None);
        assert!(card.facts.contains(&("Cooldown".into(), "10 min".into())));
        assert!(card.facts.contains(&("Cost".into(), "free".into())));
        let lines = card.lines.join(" ");
        for phrase in ["15 s", "full power regeneration on top, however low it is +80%", "offline", "does not break stealth"] {
            assert!(lines.contains(phrase), "{lines}");
        }
    }

    #[test]
    fn charm_cards_show_the_protected_ranks() {
        let r = rules();
        for class in ["enchanter", "bard", "druid", "necromancer"] {
            let charm = r.class_spells(class)
                .find(|a| a.effects.statuses.iter().any(|s| s.cc == Some(Cc::Charm))).unwrap();
            let card = ability_details(r, charm, None);
            assert!(card.lines.iter().any(|l| l.contains("Veteran, Boss, Sovereign")));
            assert!(card.lines.iter().any(|l| l.contains("Permanent on creatures up to 80% of your level")));
            assert!(card.lines.iter().any(|l| l.contains("60 s at your level")));
        }
    }

    #[test]
    #[ignore = "slow: loads every rules file"]
    fn every_class_ability_and_pet_has_words() {
        let r = rules();
        for c in r.classes.values() {
            let gear = solvane_rules::sheet::GearSpec {
                ilvl: 30,
                rarity: solvane_rules::data::Rarity::Uncommon,
            };
            let sheet = r.player_sheet(&c.id, "human", 30, gear, "normal").ok();
            for a in r.class_spells(&c.id) {
                let d = ability_details(r, a, sheet.as_ref());
                if engine::env::flag("SPELL_TEXT_DUMP", false) {
                    println!("== {} / {} ({})\n  {:?}", c.id, d.name, d.kind, d.facts);
                    for l in &d.lines {
                        println!("  - {l}");
                    }
                }
                assert!(
                    (!d.planned && !d.lines.is_empty()) || (d.planned && !d.description.is_empty()),
                    "{}: {} says nothing",
                    c.id,
                    a.id
                );
                for l in &d.lines {
                    assert!(!l.contains("Some(") && !l.contains("NaN"), "{}: {l}", a.id);
                }
                if let Some(p) = &d.pet {
                    let pd = pet_details(r, p, 30, Some(&c.id), None).expect("pet");
                    if engine::env::flag("SPELL_TEXT_DUMP", false) {
                        println!("{pd:#?}");
                    }
                    assert!(!pd.stats.is_empty(), "{p}");
                }
            }
        }
    }
}
