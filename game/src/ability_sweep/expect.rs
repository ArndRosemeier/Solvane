//! What one ability should do on the bench, read from its effects, and the
//! verdict on what the events say it did (the ability sweep's checks).

use super::report::{Check, Verdict};
use super::{condition_kinds, friendly, portal_network, DUMMIES, WATCH_S};
use crate::host::{Event, Host};
use crate::intent::PlayerId;
use solvane_base::flat;
use solvane_rules::data::{Ability, Cc, Condition, Periodic, Resource, TargetKind, Who};
use solvane_rules::fight::{Cause, FightEvent, MissKind};
use solvane_rules::UnitId;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The status the bench puts on someone for a cleanse to take off.
pub const AFFLICTION: &str = "training_affliction";
/// How far off a hit or a heal may land from the foreseen amount and still
/// count as what the data says (the level and the attributes round a little).
const LOW: f32 = 0.85;
const HIGH: f32 = 1.2;

/// The bench's people.
#[derive(Clone, Copy)]
pub struct Bench {
    pub tester: PlayerId,
    pub warriors: [PlayerId; 2],
    pub dummies: [UnitId; 3],
}

/// How the ability is used.
#[derive(Clone, Debug)]
pub enum Fire {
    Use,
    /// A Racial Illusion: the people to look like.
    Illusion(String),
    /// A portal to the first node the tester may open one to.
    Portal,
}

/// The plan for one ability: the scene it needs, who it is aimed at and
/// who it should reach.
pub struct Expect {
    pub ability: Arc<Ability>,
    bench: Bench,
    tester_unit: UnitId,
    /// The unit the tester targets (none: nothing to aim at).
    pub target: Option<UnitId>,
    pub fire: Fire,
    pub fire_delay: f32,
    pub watch_s: f32,
    /// The scene: who is wounded (to what share), who falls, who stands far.
    pub wound: Vec<PlayerId>,
    pub wound_to: Vec<(PlayerId, f32)>,
    pub fell: Option<PlayerId>,
    /// The fallen one goes back to life at home, leaving a gravestone.
    pub release: bool,
    pub far: Option<PlayerId>,
    /// Units worn down to `WOUNDED` (a pet to mend).
    pub wound_units: Vec<UnitId>,
    /// Pools the ability fills, lowered first so the gain shows.
    pub drain: Vec<(UnitId, Resource)>,
    /// A refusal the bench expects (no lock to pick): not a failure.
    pub may_refuse: Option<&'static str>,
    pub release_pet: bool,
    pub kinds: Vec<(UnitId, Vec<String>)>,
    pub cleanse: Option<(UnitId, Vec<String>)>,
    pub dummy_low: Option<(UnitId, f32)>,
    pub calm: bool,
    pub provoke: Vec<UnitId>,
    /// Threat the dummies hold on the tester first (a drop to show).
    pub threat: f32,
    pub chant: Option<UnitId>,
    pub chanting: bool,
    pub attune: bool,
    /// Foes the hostile part should reach (the target, or those in the area).
    pub foes: Vec<UnitId>,
    /// What the bench could not arrange (said in the report).
    pub cannot: Vec<String>,
}

/// What the bench looked like the moment the ability was used.
#[derive(Default)]
pub struct Before {
    // A hit can turn the foe around or take it below a health threshold.
    damage_bonus: BTreeMap<UnitId, f32>,
    pools: BTreeMap<(UnitId, Resource), f32>,
    hp: BTreeMap<UnitId, f32>,
    threat: BTreeMap<UnitId, f32>,
    pet: Option<UnitId>,
    pos: BTreeMap<UnitId, [f32; 3]>,
    engaged: BTreeMap<UnitId, bool>,
    /// What statuses add to each stat the ability's statuses change.
    stats: BTreeMap<(UnitId, String), f32>,
}

/// Where the ability stands in its class's order: summons first, charms,
/// the world spells, portals last.
pub fn order(ab: &Ability) -> u8 {
    let fx = &ab.effects;
    if fx.summon.is_some() {
        0
    } else if fx.portal.is_some() {
        4
    } else if fx.resurrect.is_some()
        || fx.summon_remains.is_some()
        || fx.call_ally
        || fx.bind_travel
        || fx.conjure_weapon.is_some()
        || fx.illusion
        || fx.pick_lock
    {
        3
    } else if fx.statuses.iter().any(|s| s.cc == Some(Cc::Charm)) {
        2
    } else {
        1
    }
}

/// Whether the bench can make `c` hold.
pub fn can_arrange(c: &Condition) -> bool {
    !matches!(
        c,
        Condition::Recent { .. } | Condition::TargetLooksAway | Condition::HasAggro | Condition::Charmed
    )
}

/// Whether the ability does anything to a foe.
fn hostile(ab: &Ability) -> bool {
    let fx = &ab.effects;
    ab.target == TargetKind::Enemy
        || (ab.aoe.is_some()
            && (fx.damage.is_some() || fx.statuses.iter().any(|s| s.on == Who::Target)))
}

/// Metres from the first dummy the tester stands to use `ab`.
pub fn stand_off(host: &Host, b: &Bench, ab: &Ability) -> f32 {
    let far = DUMMIES[0].0;
    if friendly(ab) || order(ab) >= 3 {
        return far;
    }
    let mut d = if ab.target == TargetKind::Caster {
        match &ab.aoe {
            Some(a) if hostile(ab) => (a.radius * 0.4).clamp(1.2, 2.0),
            // What lies at the tester's feet has to reach the dummy.
            _ => match &ab.effects.ground {
                Some(g) => (g.radius * 0.6).clamp(1.2, 2.0),
                None => return far,
            },
        }
    } else if ab.range <= 0.0 {
        let unit = host.player(b.tester).map(|p| p.unit);
        let reach = unit.map_or(2.0, |u| host.fight().unit(u).sheet().reach);
        (reach * 0.7).clamp(1.0, 2.5)
    } else {
        (ab.range * 0.8).min(far)
    };
    if ab.min_range > 0.0 {
        d = d.max(ab.min_range + 1.5);
    }
    for c in &ab.requires {
        let mut list = vec![];
        condition_kinds(c, &mut list);
        for c in list {
            match c {
                Condition::DistanceAbove { m } => d = d.max(m + 1.0),
                Condition::DistanceBelow { m } => d = d.min((m - 0.5).max(1.0)),
                _ => {}
            }
        }
    }
    d
}

impl Expect {
    /// The plan for `ab` with the tester already standing where it uses it.
    pub fn plan(host: &Host, b: &Bench, ab: &Arc<Ability>) -> Expect {
        let unit = |w: PlayerId| host.player(w).map(|p| p.unit).unwrap_or(usize::MAX);
        let fx = &ab.effects;
        let mut e = Expect {
            ability: ab.clone(),
            bench: *b,
            tester_unit: unit(b.tester),
            target: None,
            fire: Fire::Use,
            fire_delay: 0.0,
            watch_s: WATCH_S,
            wound: vec![],
            wound_to: vec![],
            fell: None,
            release: false,
            far: None,
            wound_units: vec![],
            drain: vec![],
            may_refuse: None,
            release_pet: false,
            kinds: vec![],
            cleanse: None,
            dummy_low: None,
            calm: false,
            provoke: vec![],
            threat: 0.0,
            chant: None,
            chanting: false,
            attune: false,
            foes: vec![],
            cannot: vec![],
        };
        let [w0, w1] = b.warriors;
        let d0 = b.dummies[0];
        e.target = if fx.resurrect.is_some() || fx.summon_remains.is_some() {
            e.fell = Some(w1);
            e.release = fx.summon_remains.is_some();
            Some(unit(w1))
        } else if fx.call_ally {
            e.far = Some(w1);
            Some(unit(w1))
        } else if fx.bind_travel && ab.target != TargetKind::Caster {
            Some(unit(w1))
        } else if fx.bind_travel || fx.conjure_weapon.is_some() {
            Some(unit(w0))
        } else if friendly(ab) {
            // A gift of a pool goes to a friend who has it (the tester, when
            // the warriors have none).
            let lacks = |u: UnitId| {
                (fx.resources.iter())
                    .filter(|r| r.on == Who::Target)
                    .any(|r| {
                        !host
                            .fight()
                            .unit(u)
                            .sheet()
                            .pools
                            .iter()
                            .any(|p| p.resource == r.resource)
                    })
            };
            Some(if lacks(unit(w0)) {
                unit(b.tester)
            } else {
                unit(w0)
            })
        } else {
            Some(d0)
        };
        e.plan_scene(host, b);
        e.plan_requirements(host);
        e.plan_reach(host);
        e
    }

    /// Wounds before heals, a chant to interrupt, something to cleanse, a
    /// fight for an area spell, none for a friendly one.
    fn plan_scene(&mut self, host: &Host, b: &Bench) {
        let ab = self.ability.clone();
        let fx = &ab.effects;
        let aimed = self.aimed_player(host);
        let heals = |who: Who| -> Vec<PlayerId> {
            match who {
                Who::Target => aimed.into_iter().collect(),
                Who::Caster => vec![b.tester],
                Who::Party => vec![b.tester, b.warriors[0], b.warriors[1]],
                Who::Allies => b.warriors.to_vec(),
                Who::Pet => vec![],
            }
        };
        if let Some(h) = &fx.heal {
            self.wound.extend(heals(h.on));
            if h.on == Who::Pet {
                self.wound_units
                    .extend(host.fight().pet_of(self.tester_unit));
            }
        }
        if let Some(t) = &fx.threat {
            if t.wipe || t.drop_pct > 0.0 {
                self.provoke = b.dummies.to_vec();
                self.threat = 1000.0;
            }
        }
        for r in fx
            .resources
            .iter()
            .filter(|r| r.amount > 0.0 || r.pct_of_max > 0.0)
        {
            let on = match r.on {
                Who::Target => self.target.into_iter().collect(),
                Who::Caster => vec![self.tester_unit],
                _ => vec![],
            };
            self.drain.extend(on.into_iter().map(|u| (u, r.resource)));
        }
        if fx.pick_lock {
            self.may_refuse = Some("NoLock");
        }
        for s in &fx.statuses {
            if matches!(s.periodic, Some(Periodic::Heal { .. })) {
                self.wound.extend(heals(s.on));
            }
        }
        self.wound.sort();
        self.wound.dedup();
        if fx.interrupt {
            self.chant = Some(b.dummies[0]);
        }
        if let Some(c) = &fx.cleanse {
            let holder = match c.on {
                Who::Target => self.target,
                Who::Caster => Some(self.tester_unit),
                Who::Party | Who::Allies => host.player(b.warriors[0]).map(|p| p.unit),
                Who::Pet => host.fight().pet_of(self.tester_unit),
            };
            if let Some(h) = holder {
                self.cleanse = Some((h, c.tags.clone()));
            }
        }
        if let Some(a) = &ab.aoe {
            if hostile(&ab) && !a.unengaged && !fx.quiet {
                self.provoke = b.dummies.to_vec();
            }
        }
        if !hostile(&ab) {
            self.calm = true;
        }
        if fx.illusion {
            self.fire = Fire::Illusion("orc".into());
        }
        if portal_network(&ab).is_some() {
            self.fire = Fire::Portal;
            self.attune = true;
        }
        if fx.statuses.iter().any(|s| s.cc == Some(Cc::Charm)) {
            self.release_pet = true;
        }
        let tick = (fx.statuses.iter())
            .filter_map(|s| match &s.periodic {
                Some(Periodic::Damage { tick, .. } | Periodic::Heal { tick, .. }) => Some(*tick),
                _ => None,
            })
            .fold(0.0f32, f32::max);
        self.watch_s = (tick + 0.5).clamp(WATCH_S, 4.5);
    }

    /// The player the ability is aimed at, if it is a friend.
    fn aimed_player(&self, host: &Host) -> Option<PlayerId> {
        self.target.and_then(|u| host.player_of(u))
    }

    /// What the ability's own conditions ask of the scene.
    fn plan_requirements(&mut self, host: &Host) {
        let ab = self.ability.clone();
        let mut list = vec![];
        for c in &ab.requires {
            condition_kinds(c, &mut list);
        }
        let chant_s = host.rules().mobs.training_dummy.chant.cast;
        for c in list {
            match c {
                Condition::TargetHas { tag } => {
                    if let Some(t) = self.target {
                        self.kinds.push((t, vec![tag]));
                    }
                }
                Condition::SelfHas { tag } => self.kinds.push((self.tester_unit, vec![tag])),
                Condition::TargetHpBelow { pct } => {
                    if let Some(t) = self.target {
                        self.dummy_low = Some((t, pct * 0.8));
                    }
                }
                Condition::SelfHpBelow { pct } => {
                    self.wound_to.push((self.bench.tester, pct * 0.8))
                }
                Condition::PetAbsent => self.release_pet = true,
                Condition::OutOfCombat => self.calm = true,
                Condition::InCombat => self.provoke.push(self.bench.dummies[0]),
                Condition::TargetHasFriend { .. } => self.provoke.extend(&self.bench.dummies[..2]),
                Condition::TargetCasting => self.chant = Some(self.bench.dummies[0]),
                Condition::TargetCastEndsWithin { s } => {
                    self.chant = Some(self.bench.dummies[0]);
                    self.fire_delay = (chant_s - s * 0.5 - super::SETTLE_S).max(0.0);
                }
                c if !can_arrange(&c) => self.cannot.push(format!("{c:?}")),
                _ => {}
            }
        }
        // What lies on the ground leaves alone who is in no fight.
        if ab.effects.ground.is_some() {
            self.provoke.push(self.bench.dummies[0]);
        }
        if !self.wound_to.is_empty() {
            for (w, _) in &self.wound_to {
                self.wound.retain(|x| x != w);
            }
        }
    }

    /// The foes the hostile part should reach: the target, or every dummy
    /// in the area (up to its cap).
    fn plan_reach(&mut self, host: &Host) {
        let ab = self.ability.clone();
        if !hostile(&ab) {
            return;
        }
        let Some(a) = &ab.aoe else {
            if ab.target == TargetKind::Enemy {
                self.foes = self.target.into_iter().collect();
            }
            return;
        };
        let f = host.fight();
        let centre = if ab.target == TargetKind::Caster {
            self.tester_unit
        } else {
            self.target.unwrap_or(self.tester_unit)
        };
        let cap = match a.targets {
            0 => host.rules().combat.aoe.target_cap,
            n => n,
        } as usize;
        let mut near: Vec<(f32, UnitId)> = (self.bench.dummies.iter())
            .map(|&d| (f.distance(centre, d), d))
            .filter(|(r, _)| *r <= a.radius)
            .collect();
        near.sort_by(|x, y| x.0.total_cmp(&y.0));
        self.foes = near.into_iter().take(cap).map(|(_, d)| d).collect();
    }

    /// The units whose pools, health, threat and places are worth noting.
    fn watched(&self, host: &Host) -> Vec<UnitId> {
        let mut v = vec![self.tester_unit];
        v.extend(
            self.bench
                .warriors
                .iter()
                .filter_map(|w| host.player(*w).map(|p| p.unit)),
        );
        v.extend(self.bench.dummies);
        v.extend(host.fight().pet_of(self.tester_unit));
        v
    }

    /// The holders a status `on` should land on.
    fn holders(&self, host: &Host, on: Who) -> Vec<UnitId> {
        let f = host.fight();
        let pet = f.pet_of(self.tester_unit);
        let warriors: Vec<UnitId> = (self.bench.warriors.iter())
            .filter_map(|w| host.player(*w).map(|p| p.unit))
            .filter(|u| f.unit(*u).alive())
            .collect();
        match on {
            Who::Target if self.ability.target == TargetKind::Caster && self.foes.is_empty() => {
                vec![self.tester_unit]
            }
            Who::Target if hostile(&self.ability) => self.foes.clone(),
            Who::Target => self.target.into_iter().collect(),
            Who::Caster => vec![self.tester_unit],
            Who::Pet => pet.into_iter().collect(),
            Who::Party => [self.tester_unit]
                .into_iter()
                .chain(warriors)
                .chain(pet)
                .collect(),
            Who::Allies => warriors.into_iter().chain(pet).collect(),
        }
    }

    /// The names of those it was aimed at and should reach (the report).
    pub fn aimed(&self, host: &Host) -> Vec<String> {
        let mut v: Vec<UnitId> = self.target.into_iter().collect();
        for f in &self.foes {
            if !v.contains(f) {
                v.push(*f);
            }
        }
        v.iter().map(|u| host.unit_name(*u).to_string()).collect()
    }

    /// The scene notes for the report (what was set up).
    pub fn scene(&self, host: &Host) -> Vec<String> {
        let name = |u: UnitId| host.unit_name(u).to_string();
        let pname = |w: PlayerId| host.player(w).map_or("?".to_string(), |p| p.name.clone());
        let mut v = vec![];
        for w in &self.wound {
            v.push(format!(
                "{} wounded to {:.0}%",
                pname(*w),
                super::WOUNDED * 100.0
            ));
        }
        for (w, s) in &self.wound_to {
            v.push(format!("{} wounded to {:.0}%", pname(*w), s * 100.0));
        }
        if let Some(w) = self.fell {
            v.push(format!("{} fell first", pname(w)));
        }
        if self.release {
            v.push("and went home, leaving a gravestone".into());
        }
        for u in &self.wound_units {
            v.push(format!(
                "{} wounded to {:.0}%",
                name(*u),
                super::WOUNDED * 100.0
            ));
        }
        for (u, r) in &self.drain {
            v.push(format!("{} with {r:?} at 40%", name(*u)));
        }
        if let Some(w) = self.far {
            v.push(format!("{} stood 20 m away", pname(w)));
        }
        if self.chant.is_some() {
            v.push(format!("dummy chanting: {}", self.chanting));
        }
        if let Some((u, tags)) = &self.cleanse {
            v.push(format!("{} afflicted ({})", name(*u), tags.join(", ")));
        }
        for (u, tags) in &self.kinds {
            v.push(format!("{} counted as {}", name(*u), tags.join(", ")));
        }
        if let Some((u, s)) = self.dummy_low {
            v.push(format!("{} at {:.0}% health", name(u), s * 100.0));
        }
        if !self.provoke.is_empty() {
            v.push("dummies in the fight".into());
        }
        if self.calm {
            v.push("everyone out of combat".into());
        }
        for c in &self.cannot {
            v.push(format!("could not arrange {c}"));
        }
        v
    }
}

impl Before {
    /// The bench as it is now.
    pub fn take(host: &Host, e: &Expect) -> Before {
        let f = host.fight();
        let mut b = Before {
            pet: f.pet_of(e.tester_unit),
            ..Default::default()
        };
        if let Some(damage) = &e.ability.effects.damage {
            for &foe in &e.foes {
                let factor = damage.bonus.iter()
                    .filter(|b| f.check(e.tester_unit, Some(foe), &b.when))
                    .map(|b| b.mult)
                    .product();
                b.damage_bonus.insert(foe, factor);
            }
        }
        for u in e.watched(host) {
            let unit = f.unit(u);
            for p in &unit.sheet().pools {
                b.pools.insert((u, p.resource), unit.pool(p.resource));
            }
            b.hp.insert(u, unit.hp());
            b.pos.insert(u, unit.pos());
            b.engaged.insert(u, unit.engaged());
            b.threat.insert(u, unit.threat_on(e.tester_unit));
            for s in &e.ability.effects.statuses {
                for m in &s.mods {
                    b.stats
                        .insert((u, format!("{:?}", m.stat)), f.status_stat(u, m.stat));
                }
            }
        }
        b
    }
}

/// A check that passed, failed or could not be judged.
fn check(what: &str, expected: String, seen: String, verdict: Verdict) -> Check {
    Check {
        what: what.to_string(),
        expected,
        seen,
        verdict,
        chance: false,
    }
}

fn pass_if(ok: bool) -> Verdict {
    if ok {
        Verdict::Pass
    } else {
        Verdict::Fail
    }
}

impl Expect {
    /// Every check of the ability against what happened.
    pub fn judge(
        &self,
        host: &Host,
        before: &Before,
        at_use: &Before,
        events: &[Event],
    ) -> Vec<Check> {
        let fights: Vec<&FightEvent> = (events.iter())
            .filter_map(|e| match e {
                Event::Fight(f) => Some(f),
                _ => None,
            })
            .collect();
        let mut out = vec![];
        self.judge_damage(host, before, &fights, &mut out);
        self.judge_heal(host, before, &fights, &mut out);
        self.judge_statuses(host, before, at_use, &fights, &mut out);
        self.judge_control(host, before, &fights, &mut out);
        self.judge_pools(host, before, at_use, &mut out);
        self.judge_threat(host, before, &mut out);
        self.judge_world(host, events, &mut out);
        if out.is_empty() {
            out.push(check(
                "effect",
                "something the bench can see".into(),
                "the ability went off; nothing of it can be measured here".into(),
                Verdict::Unchecked,
            ));
        }
        out
    }

    fn mine(&self, cause: &Cause) -> bool {
        matches!(cause, Cause::Ability(id) if *id == self.ability.id)
    }

    /// Blows on each foe: landed, and as hard as the data says.
    fn judge_damage(&self, host: &Host, before: &Before, fights: &[&FightEvent], out: &mut Vec<Check>) {
        let Some(d) = &self.ability.effects.damage else {
            return;
        };
        let f = host.fight();
        let rules = host.rules();
        let resist = rules.mobs.training_dummy.resist;
        let power = f.unit(self.tester_unit).sheet().power.damage;
        for &foe in &self.foes {
            let name = host.unit_name(foe).to_string();
            let hits: Vec<(f32, bool)> = (fights.iter())
                .filter_map(|e| match e {
                    FightEvent::Hit {
                        user,
                        target,
                        amount,
                        crit,
                        cause,
                        ..
                    } if *user == self.tester_unit && *target == foe && self.mine(cause) => {
                        Some((*amount, *crit))
                    }
                    _ => None,
                })
                .collect();
            if engine::env::text("SWEEP_DEBUG").is_some_and(|v| v == self.ability.id) {
                for e in fights.iter() {
                    eprintln!("DBG {e:?}");
                }
            }
            let missed = fights.iter().any(|e| {
                matches!(e, FightEvent::Missed { user, target, cause, status: None, .. }
                    if *user == self.tester_unit && *target == foe && self.mine(cause))
            });
            let bonus = before.damage_bonus[&foe];
            let base = f.foresee(self.tester_unit, foe, &d.amount, false)
                * bonus
                * power
                * f.level_factor(self.tester_unit, foe)
                * (1.0 - resist);
            let what = format!("damage on {name}");
            let expected = format!("{} hit(s) of about {:.0} ({:?})", d.hits, base, d.dtype);
            if hits.is_empty() {
                let mut c = check(
                    &what,
                    expected,
                    if missed {
                        "missed or resisted"
                    } else {
                        "no hit"
                    }
                    .into(),
                    Verdict::Fail,
                );
                c.chance = missed;
                out.push(c);
                continue;
            }
            let crit_mult = rules.combat.crit_mult;
            let ratios: Vec<f32> = (hits.iter())
                .map(|(a, crit)| a / (base * if *crit { crit_mult } else { 1.0 }).max(0.01))
                .collect();
            let mean = ratios.iter().sum::<f32>() / ratios.len() as f32;
            let seen = (hits.iter())
                .map(|(a, c)| format!("{a:.0}{}", if *c { " crit" } else { "" }))
                .collect::<Vec<_>>()
                .join(", ");
            let ok = (LOW..=HIGH).contains(&mean);
            out.push(check(
                &what,
                expected,
                format!("{seen} ({:.0}% of foreseen)", mean * 100.0),
                pass_if(ok),
            ));
        }
    }

    /// Heals: whoever was wounded got health back, as much as the data says
    /// (or all they lacked).
    fn judge_heal(
        &self,
        host: &Host,
        before: &Before,
        fights: &[&FightEvent],
        out: &mut Vec<Check>,
    ) {
        let Some(h) = &self.ability.effects.heal else {
            return;
        };
        let f = host.fight();
        let power = f.unit(self.tester_unit).sheet().power.healing;
        for rec in self.holders(host, h.on) {
            let name = host.unit_name(rec).to_string();
            let missing = f.max_hp(rec) - before.hp.get(&rec).copied().unwrap_or(0.0);
            let healed: Vec<(f32, bool)> = (fights.iter())
                .filter_map(|e| match e {
                    FightEvent::Healed {
                        user,
                        target,
                        amount,
                        crit,
                        cause,
                    } if *user == self.tester_unit && *target == rec && self.mine(cause) => {
                        Some((*amount, *crit))
                    }
                    _ => None,
                })
                .collect();
            let base = f.foresee(self.tester_unit, rec, &h.amount, true) * power;
            let what = format!("heal on {name}");
            let expected = format!("about {base:.0} (lacked {missing:.0})");
            if missing < 1.0 {
                out.push(check(
                    &what,
                    expected,
                    "was not hurt".into(),
                    Verdict::Unchecked,
                ));
                continue;
            }
            let Some(&(amount, crit)) = healed.first() else {
                out.push(check(&what, expected, "no heal".into(), Verdict::Fail));
                continue;
            };
            let crit_mult = host.rules().combat.heal_crit_mult;
            let want = (base * if crit { crit_mult } else { 1.0 }).min(missing);
            let ratio = amount / want.max(0.01);
            let ok = (LOW..=HIGH).contains(&ratio) || amount >= missing * 0.97;
            let seen = format!(
                "{amount:.0}{} ({:.0}% of foreseen)",
                if crit { " crit" } else { "" },
                ratio * 100.0
            );
            out.push(check(&what, expected, seen, pass_if(ok)));
        }
    }

    /// Each status on each holder it should reach, and its ticks.
    fn judge_statuses(
        &self,
        host: &Host,
        before: &Before,
        at_use: &Before,
        fights: &[&FightEvent],
        out: &mut Vec<Check>,
    ) {
        for s in &self.ability.effects.statuses {
            for h in self.holders(host, s.on) {
                let name = host.unit_name(h).to_string();
                let on = fights.iter().any(|e| {
                    matches!(e, FightEvent::StatusOn { unit, status, .. } if *unit == h && *status == s.id)
                });
                let resisted = fights.iter().any(|e| {
                    matches!(e, FightEvent::Missed { target, status: Some(st), kind, .. }
                        if *target == h && *st == s.id && *kind != MissKind::Immune)
                });
                let what = format!("{} on {name}", s.id);
                let mut expected = format!("status for {:.0} s", s.duration);
                if s.cc == Some(Cc::Charm) {
                    expected = "Charm based on level difference".into();
                } else if let Some(cc) = s.cc {
                    expected = format!("{cc:?} for {:.0} s", s.duration);
                }
                if s.toggle {
                    expected = "toggled on".into();
                }
                let seen = if on {
                    "on"
                } else if resisted {
                    "resisted"
                } else {
                    "never landed"
                };
                let mut c = check(&what, expected, seen.into(), pass_if(on));
                c.chance = resisted && !on;
                out.push(c);
                if on {
                    self.judge_ticks(host, h, s, fights, out);
                    self.judge_mods(host, h, s, before, at_use, out);
                    if s.cc == Some(Cc::Charm) {
                        let charmed = host.fight().unit(h).charmed();
                        out.push(check(
                            &format!("charm of {name}"),
                            "fights for the tester".into(),
                            if charmed { "charmed" } else { "not charmed" }.into(),
                            pass_if(charmed),
                        ));
                    }
                }
            }
        }
    }

    /// Each stat a status changes moved by what its mods say (per level of
    /// its source too).
    fn judge_mods(
        &self,
        host: &Host,
        h: UnitId,
        s: &solvane_rules::data::StatusDef,
        before: &Before,
        at_use: &Before,
        out: &mut Vec<Check>,
    ) {
        let f = host.fight();
        let lv = f.unit(self.tester_unit).sheet().level.max(1) as f32 - 1.0;
        let mut want: BTreeMap<String, f32> = BTreeMap::new();
        for m in &s.mods {
            *want.entry(format!("{:?}", m.stat)).or_default() += m.value + m.per_level * lv;
        }
        for (stat, w) in want {
            let key = (h, stat.clone());
            let (Some(was), Some(now)) = (before.stats.get(&key), at_use.stats.get(&key)) else {
                continue;
            };
            let d = now - was;
            let ok = (d - w).abs() <= 0.01 + w.abs() * 0.01;
            out.push(check(
                &format!("{stat} of {} ({})", host.unit_name(h), s.id),
                format!("{w:+.2}"),
                format!("{d:+.2}"),
                pass_if(ok),
            ));
        }
    }

    /// A damage or heal over time ticked within the watch.
    fn judge_ticks(
        &self,
        host: &Host,
        h: UnitId,
        s: &solvane_rules::data::StatusDef,
        fights: &[&FightEvent],
        out: &mut Vec<Check>,
    ) {
        let by_status = |c: &Cause| matches!(c, Cause::Status(id) if *id == s.id);
        let (kind, tick, seen) = match &s.periodic {
            Some(Periodic::Damage { tick, .. }) => ("damage over time", *tick, fights.iter().any(|e| {
                matches!(e, FightEvent::Hit { target, cause, .. } if *target == h && by_status(cause))
            })),
            Some(Periodic::Heal { tick, .. }) => ("heal over time", *tick, fights.iter().any(|e| {
                matches!(e, FightEvent::Healed { target, cause, .. } if *target == h && by_status(cause))
            })),
            _ => return,
        };
        if tick > self.watch_s - 0.2 {
            return;
        }
        let name = host.unit_name(h);
        out.push(check(
            &format!("{kind} of {} on {name}", s.id),
            format!("a tick every {tick:.1} s"),
            if seen { "ticked" } else { "no tick" }.into(),
            pass_if(seen),
        ));
    }

    /// Interrupts, forced moves, cleanses, summons, calming.
    fn judge_control(
        &self,
        host: &Host,
        before: &Before,
        fights: &[&FightEvent],
        out: &mut Vec<Check>,
    ) {
        let fx = &self.ability.effects;
        let f = host.fight();
        if fx.interrupt {
            if let Some(d) = self.chant {
                let stopped = fights.iter().any(|e| match e {
                    FightEvent::Interrupted { unit, by, cause: Some(Cause::Ability(id)), .. } =>
                        *unit == d && *by == self.tester_unit && *id == self.ability.id,
                    _ => false,
                });
                let v = if self.chanting {
                    pass_if(stopped)
                } else {
                    Verdict::Unchecked
                };
                out.push(check(
                    "interrupt",
                    "the dummy's chant stops".into(),
                    if !self.chanting {
                        "the dummy could not chant"
                    } else if stopped {
                        "stopped"
                    } else {
                        "went on"
                    }
                    .into(),
                    v,
                ));
            }
        }
        if let Some(m) = &fx.movement {
            let moved = |u: UnitId| {
                let was = before.pos.get(&u).copied().unwrap_or(f.unit(u).pos());
                let now = f.unit(u).pos();
                let jumped = fights
                    .iter()
                    .any(|e| matches!(e, FightEvent::Moved { unit, .. } if *unit == u));
                jumped || flat::dist(now, was) > 0.8
            };
            if m.self_move != 0.0 || m.behind_target {
                let ok = moved(self.tester_unit);
                out.push(check(
                    "tester moves",
                    format!("{:.0} m or behind the target", m.self_move),
                    if ok { "moved" } else { "stayed" }.into(),
                    pass_if(ok),
                ));
            }
            if m.knockback != 0.0 || m.pull_target {
                for &foe in &self.foes {
                    let ok = moved(foe);
                    out.push(check(
                        &format!("{} moved", host.unit_name(foe)),
                        if m.pull_target {
                            "pulled in".into()
                        } else {
                            format!("knocked {:.0} m back", m.knockback)
                        },
                        if ok { "moved" } else { "stayed" }.into(),
                        pass_if(ok),
                    ));
                }
            }
        }
        if let Some((h, _)) = &self.cleanse {
            let gone = fights.iter().any(|e| {
                matches!(e, FightEvent::StatusOff { unit, status } if unit == h && status == AFFLICTION)
            });
            out.push(check(
                &format!("cleanse on {}", host.unit_name(*h)),
                "the affliction goes".into(),
                if gone { "gone" } else { "still there" }.into(),
                pass_if(gone),
            ));
        }
        if let Some(kind) = &fx.summon {
            let pet = f.pet_of(self.tester_unit);
            let new = pet.is_some() && (pet != before.pet || before.pet.is_none());
            let seen = pet.map_or("no pet".to_string(), |p| f.unit(p).sheet().name.clone());
            out.push(check(
                "summon",
                format!("a {kind}"),
                seen,
                pass_if(new || pet.is_some()),
            ));
        }
        if fx.quiet {
            for &foe in &self.foes {
                let was = before.engaged.get(&foe).copied().unwrap_or(false);
                let now = f.unit(foe).engaged();
                let v = if was {
                    Verdict::Unchecked
                } else {
                    pass_if(!now)
                };
                out.push(check(
                    &format!("{} stays calm", host.unit_name(foe)),
                    "no fight starts".into(),
                    if now { "in a fight" } else { "calm" }.into(),
                    v,
                ));
            }
        }
    }

    /// Pools the ability gives or takes.
    fn judge_pools(&self, host: &Host, before: &Before, at_use: &Before, out: &mut Vec<Check>) {
        let f = host.fight();
        for r in &self.ability.effects.resources {
            let holders = match r.on {
                Who::Target => self.target.into_iter().collect(),
                other => self.holders(host, other),
            };
            for h in holders {
                let Some(&was) = before.pools.get(&(h, r.resource)) else {
                    out.push(check(
                        &format!("{:?} of {}", r.resource, host.unit_name(h)),
                        "a change".into(),
                        "has no such pool".into(),
                        Verdict::Unchecked,
                    ));
                    continue;
                };
                let max = f.pool_limit(h, r.resource);
                let mut want = r.amount + r.pct_of_max * max;
                if h == self.tester_unit {
                    let level = host.player(self.bench.tester).map_or(1, |p| p.kit.level);
                    for c in self
                        .ability
                        .costs
                        .iter()
                        .filter(|c| c.resource == r.resource)
                    {
                        want -= host
                            .rules()
                            .combat
                            .cost_at(&self.ability, c, level)
                            .from_pool(max);
                    }
                }
                // Read the tick it went off (regeneration would refill it later).
                let now = at_use
                    .pools
                    .get(&(h, r.resource))
                    .copied()
                    .unwrap_or(f.unit(h).pool(r.resource));
                let delta = now - was;
                let full = want > 0.0 && was >= max - 0.5;
                let ok = full
                    || (want > 0.0 && delta > 0.0)
                    || (want < 0.0 && delta < 0.0)
                    || want == 0.0;
                let v = if full {
                    Verdict::Unchecked
                } else {
                    pass_if(ok)
                };
                out.push(check(
                    &format!("{:?} of {}", r.resource, host.unit_name(h)),
                    format!("{want:+.0}"),
                    format!("{was:.0} → {now:.0}"),
                    v,
                ));
            }
        }
    }

    /// Taunts, threat drops and wipes.
    fn judge_threat(&self, host: &Host, before: &Before, out: &mut Vec<Check>) {
        let Some(t) = &self.ability.effects.threat else {
            return;
        };
        let f = host.fight();
        let foes: Vec<UnitId> = if self.foes.is_empty() {
            self.bench.dummies.to_vec()
        } else {
            self.foes.clone()
        };
        for foe in foes {
            let name = host.unit_name(foe).to_string();
            let was = before.threat.get(&foe).copied().unwrap_or(0.0);
            let now = f.unit(foe).threat_on(self.tester_unit);
            let seen = format!("{was:.0} → {now:.0}");
            if t.taunt {
                out.push(check(
                    &format!("taunt of {name}"),
                    "the tester on top".into(),
                    seen.clone(),
                    pass_if(now > 0.0),
                ));
            }
            if t.wipe {
                let v = if was <= 0.0 {
                    Verdict::Unchecked
                } else {
                    pass_if(now <= 0.0)
                };
                let mut c = check(
                    &format!("threat wiped on {name}"),
                    "none left".into(),
                    seen.clone(),
                    v,
                );
                c.chance = v == Verdict::Fail && t.wipe_chance < 1.0;
                out.push(c);
            }
            if t.drop_pct > 0.0 && !t.wipe {
                let v = if was <= 0.0 {
                    Verdict::Unchecked
                } else {
                    pass_if(now < was)
                };
                out.push(check(
                    &format!("threat dropped on {name}"),
                    format!("-{:.0}%", t.drop_pct * 100.0),
                    seen.clone(),
                    v,
                ));
            }
            if t.flat > 0.0 && !t.taunt {
                out.push(check(
                    &format!("threat added on {name}"),
                    format!("+{:.0}", t.flat),
                    seen.clone(),
                    pass_if(now > was),
                ));
            }
        }
    }

    /// What the world carries out: raising, calling, sending home, gifts.
    fn judge_world(&self, host: &Host, events: &[Event], out: &mut Vec<Check>) {
        let fx = &self.ability.effects;
        let w1 = self.bench.warriors[1];
        // Self-aimed: the tester; else the friend aimed at (Conjure arms the
        // targeted friend, else its caster).
        let target_player = match self.ability.target {
            TargetKind::Caster if fx.bind_travel => Some(self.bench.tester),
            _ => self.aimed_player(host).or(Some(self.bench.tester)),
        };
        let any = |p: &dyn Fn(&Event) -> bool| events.iter().any(p);
        if fx.resurrect.is_some() {
            let ok = any(&|e| matches!(e, Event::Raised { who, .. } if *who == w1));
            out.push(check(
                "resurrection",
                "the fallen warrior gets up".into(),
                if ok { "raised" } else { "still down" }.into(),
                pass_if(ok),
            ));
        }
        if fx.call_ally {
            let ok = any(&|e| matches!(e, Event::Called { who, .. } if *who == w1));
            out.push(check(
                "call of the hero",
                "the far warrior comes".into(),
                if ok { "called" } else { "not called" }.into(),
                pass_if(ok),
            ));
        }
        if fx.summon_remains.is_some() {
            let ok = any(&|e| matches!(e, Event::RemainsSummoned { .. }));
            out.push(check(
                "summon remains",
                "a gravestone comes to the tester".into(),
                if ok { "brought" } else { "nothing" }.into(),
                pass_if(ok),
            ));
        }
        if fx.bind_travel {
            let ok =
                any(&|e| matches!(e, Event::SentHome { who, .. } if Some(*who) == target_player));
            out.push(check(
                "sent home",
                "the warrior goes to their bind point".into(),
                if ok { "sent" } else { "stayed" }.into(),
                pass_if(ok),
            ));
        }
        if fx.conjure_weapon.is_some() {
            let ok =
                any(&|e| matches!(e, Event::Conjured { who, .. } if Some(*who) == target_player));
            out.push(check(
                "conjured weapon",
                "a weapon in the target's bags".into(),
                if ok { "given" } else { "none" }.into(),
                pass_if(ok),
            ));
        }
        if fx.illusion {
            let ok = any(
                &|e| matches!(e, Event::Illusion { who, people: Some(_) } if *who == self.bench.tester),
            );
            out.push(check(
                "illusion",
                "the tester looks like an orc".into(),
                if ok { "looks like one" } else { "unchanged" }.into(),
                pass_if(ok),
            ));
        }
        if fx.portal.is_some() {
            let ok = any(&|e| matches!(e, Event::DoorOpened(_)));
            out.push(check(
                "portal",
                "a doorway opens".into(),
                if ok { "opened" } else { "none" }.into(),
                pass_if(ok),
            ));
        }
        if fx.pick_lock {
            out.push(check(
                "pick lock",
                "a keyed lock opens".into(),
                "no lock on the bench".into(),
                Verdict::Unchecked,
            ));
        }
    }
}

/// After a try: nothing to undo yet (the next scene puts everyone back).
pub fn tidy(_host: &mut Host, _e: &Expect) {}
