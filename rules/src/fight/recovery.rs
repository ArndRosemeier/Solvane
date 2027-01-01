//! How fast a unit recovers right now: the HUD's recovery gauges.
//!
//! Worked out from the fight's state, never measured, so a co-op guest's
//! mirror (which never steps) shows the same numbers as the host. It sums what
//! [`Fight::regen`] gives (the slow-when-low curve, sitting, difficulty,
//! combat rates, decay), the upkeep of the unit's own songs, healing and pool
//! statuses on it, and the pulses of songs and auras that reach it, and keeps
//! each part apart so the HUD can say why.

use super::{rest_hp_boost, rest_hp_pct, Fight, Recovery, UnitId};
use crate::data::{Effects, Periodic, Resource, Stat, Who};

/// The two gauges: health and the main pool (mana, endurance).
#[derive(Clone, Debug, PartialEq)]
pub struct RecoveryRates {
    pub hp: Gauge,
    pub pool: Option<Gauge>,
}

/// One pool's recovery now.
#[derive(Clone, Debug, PartialEq)]
pub struct Gauge {
    pub resource: Resource,
    pub current: f32,
    pub max: f32,
    /// Points per second now, every part summed (negative: it drains).
    pub per_second: f32,
    /// Points per second standing out of combat with the pool full,
    /// unbuffed, alone: what "normal" means.
    pub normal: f32,
    /// The best it can do now: points per second with the pool full and
    /// everything else as it is (sitting, combat, songs, heals, upkeep).
    /// The slow-when-low curve is the only thing between `per_second` and
    /// this; health has no curve, so for it the two are the same.
    pub peak: f32,
    /// The natural rate's share of what it would be with the pool full:
    /// the slow-when-low curve (1 for health, which has none).
    pub curve: f32,
    pub in_combat: bool,
    /// Sitting speeds this pool up (out of combat only).
    pub sitting: bool,
    /// How much sitting multiplies the natural rate at rest.
    pub sit_mult: f32,
    /// Statuses on the unit that change its natural rate (by id).
    pub boosts: Vec<String>,
    pub parts: Vec<Part>,
    /// Seconds to full at these rates; None when it never fills.
    pub seconds_to_full: Option<f32>,
    /// Estimate at current modifiers. Stops at the first unpaid tick.
    pub seconds_to_empty: Option<f32>,
}

/// One reason the pool changes, in points per second.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub source: Source,
    pub per_second: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// The unit's own recovery (curve, sitting, combat and boosts included).
    Natural,
    /// The pool's own decay out of combat (rage, edge).
    Decay,
    /// A song or power of the unit's own paying its upkeep (status id).
    Upkeep(String),
    Pets { major: usize, minor: usize },
    /// A heal or pool status on the unit (status id, who put it there).
    Status(String, UnitId),
    /// A song or aura pulse that reaches the unit (status id, its holder).
    Pulse(String, UnitId),
    /// Flat points per second from worn gear and buffs (`Stat::Regen`).
    Steady,
}

impl Gauge {
    /// The rate against the best it can do now (1 = as fast as it gets
    /// with these buffs, sitting and combat; less while the pool is low).
    pub fn of_peak(&self) -> f32 {
        if self.peak > 0.0 {
            (self.per_second / self.peak).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The rate against normal (1 = standing, rested, unbuffed, full).
    pub fn ratio(&self) -> f32 {
        if self.normal > 0.0 {
            self.per_second / self.normal
        } else if self.per_second > 0.0 {
            1.0
        } else {
            0.0
        }
    }

    /// 0..1 full.
    pub fn fraction(&self) -> f32 {
        (self.current / self.max.max(1e-6)).clamp(0.0, 1.0)
    }

    fn add(&mut self, source: Source, per_second: f32) {
        if per_second != 0.0 {
            self.per_second += per_second;
            self.parts.push(Part { source, per_second });
        }
    }
}

impl Fight<'_> {
    /// How fast `id` recovers health and its main pool right now, and why.
    pub fn recovery_rates(&self, id: UnitId) -> RecoveryRates {
        let u = &self.units[id];
        let alive = u.alive;
        let combat = u.engaged;
        let med = u.meditating;
        let recovery = self.recovery_factor(id);
        let c = &self.rules.combat;
        let boosts_for = |stats: &[Stat]| -> Vec<String> {
            u.statuses
                .iter()
                .filter(|s| s.def.mods.iter().any(|m| stats.contains(&m.stat)))
                .map(|s| s.def.id.clone())
                .collect()
        };

        let max_hp = self.max_hp(id);
        let mut hp = Gauge {
            resource: Resource::Hp,
            current: u.hp.max(0.0),
            max: max_hp,
            per_second: 0.0,
            normal: rest_hp_pct(c, false) * max_hp * recovery,
            peak: 0.0,
            curve: 1.0,
            in_combat: combat,
            sitting: med && !combat,
            sit_mult: c.flow.meditation_mult,
            boosts: boosts_for(&[Stat::HpRegenPct, Stat::SitHpPct, Stat::HpRegenCombat]),
            parts: Vec::new(),
            seconds_to_full: None,
            seconds_to_empty: None,
        };
        if alive {
            let natural = if combat {
                self.stat(id, Stat::HpRegenCombat).max(0.0) * max_hp
            } else {
                rest_hp_pct(c, med) * rest_hp_boost(|st| self.stat(id, st), med) * max_hp * recovery
            };
            hp.add(Source::Natural, natural);
        }

        // The natural curve of the main pool; the constant parts are added after.
        let mut curve = None;
        let mut pool = u
            .sheet
            .pools
            .first()
            .filter(|p| p.resource != Resource::Hp)
            .map(|p| {
                let r = p.resource;
                let max = self.pool_max(id, r);
                let cur = u.pool(r);
                let rp = self.regen_factor(id, true);
                let rate = Recovery::new(p, max, rp, c, combat.then_some(u.sheet.level), med);
                let plain = (1.0 + u.sheet.regen_pct).max(0.0) * recovery;
                let normal = Recovery::new(p, max, plain, c, None, false).per_second(max, max);
                let full_rate = rate.per_second(max, max);
                let mut g = Gauge {
                    resource: r,
                    current: cur,
                    max,
                    per_second: 0.0,
                    normal,
                    peak: 0.0,
                    curve: if full_rate > 0.0 {
                        rate.per_second(cur, max) / full_rate
                    } else {
                        1.0
                    },
                    in_combat: combat,
                    sitting: med && !combat && p.starts_full,
                    sit_mult: c.flow.meditation_mult,
                    boosts: boosts_for(&[Stat::RegenPct, Stat::PrimaryRegenPct]),
                    parts: Vec::new(),
                    seconds_to_full: None,
                    seconds_to_empty: None,
                };
                if alive {
                    g.add(Source::Natural, rate.per_second(cur, max));
                    if !combat && p.decay_rest > 0.0 {
                        g.add(Source::Decay, -p.decay_rest);
                    }
                    curve = Some(rate);
                }
                g
            });

        if alive {
            self.own_parts(id, &mut hp, pool.as_mut());
            let mut add = |r: Resource, source: Source, v: f32| {
                if r == Resource::Hp {
                    hp.add(source, v);
                } else if let Some(g) = pool.as_mut().filter(|g| g.resource == r) {
                    g.add(source, v);
                }
            };
            // Heal-over-time and pool statuses on the unit.
            for s in &u.statuses {
                let stacks = s.stacks as f32;
                let from = Source::Status(s.def.id.clone(), s.source);
                match &s.def.periodic {
                    Some(Periodic::Heal { total, tick }) if *tick > 0.0 => {
                        let n = (s.def.duration / tick).round().max(1.0);
                        let per_tick = self.amount(s.source, id, total, true) / n;
                        let v = self.healed(s.source, id, per_tick) * stacks / tick;
                        add(Resource::Hp, from, v);
                    }
                    Some(Periodic::Resource {
                        resource,
                        per_tick_pct,
                        tick,
                    }) if *tick > 0.0 => {
                        let v = per_tick_pct * stacks * self.pool_max(id, *resource) / tick;
                        add(*resource, from, v);
                    }
                    _ => {}
                }
            }
            // Songs and auras of anyone (the unit included) whose pulse reaches it.
            for h in 0..self.units.len() {
                if !self.units[h].alive {
                    continue;
                }
                for s in &self.units[h].statuses {
                    let Some(Periodic::Pulse { effects, tick }) = &s.def.periodic else {
                        continue;
                    };
                    if *tick <= 0.0 {
                        continue;
                    }
                    for (r, v) in self.pulse_gain(h, id, effects) {
                        add(r, Source::Pulse(s.def.id.clone(), h), v / tick);
                    }
                }
            }
        }

        hp.peak = hp.per_second;
        hp.seconds_to_full = linear_to_full(&hp);
        if let Some(g) = pool.as_mut() {
            finish_pool(g, curve.as_ref());
        }
        RecoveryRates { hp, pool }
    }

    /// The unit's own steady parts: flat regeneration from gear and buffs
    /// (health and the main pool), and the upkeep its songs cost every second.
    fn own_parts(&self, id: UnitId, hp: &mut Gauge, mut pool: Option<&mut Gauge>) {
        let main = pool.as_ref().map(|g| g.resource);
        let mut add = |r: Resource, source: Source, v: f32| {
            if r == Resource::Hp {
                hp.add(source, v);
            } else if let Some(g) = pool.as_deref_mut().filter(|g| g.resource == r) {
                g.add(source, v);
            }
        };
        add(Resource::Hp, Source::Steady, self.stat(id, Stat::Regen(Resource::Hp)).max(0.0));
        if let Some(b) = self.pet_bill(id) {
            add(b.resource, Source::Pets { major: b.major, minor: b.minor }, -b.per_second);
        }
        if let Some(r) = main {
            add(r, Source::Steady, self.stat(id, Stat::Regen(r)));
            let gives = |s: &&super::Status| s.def.mods.iter().any(|m| m.stat == Stat::PrimaryRegenFull);
            if let Some(s) = self.units[id].statuses.iter().find(gives) {
                add(r, Source::Status(s.def.id.clone(), s.source), self.full_regen_bonus(id));
            }
        }
        for s in &self.units[id].statuses {
            if let Some(cost) = &s.def.upkeep {
                let v = -self.upkeep_of(id, cost);
                add(cost.resource, Source::Upkeep(s.def.id.clone()), v);
            }
        }
    }

    /// What one pulse of `fx` from `holder` gives `id`: (resource, points).
    fn pulse_gain(&self, holder: UnitId, id: UnitId, fx: &Effects) -> Vec<(Resource, f32)> {
        // Who::Target follows the holder's choice of target each tick; only
        // the effects that land on the caster, its pet or its group count.
        let reaches = |on: Who| on != Who::Target && self.who(holder, holder, on).contains(&id);
        let mut out = Vec::new();
        if let Some(h) = fx.heal.as_ref().filter(|h| reaches(h.on)) {
            let v = self.amount(holder, id, &h.amount, true);
            out.push((Resource::Hp, self.healed(holder, id, v)));
        }
        for r in fx.resources.iter().filter(|r| reaches(r.on)) {
            out.push((
                r.resource,
                r.amount + r.pct_of_max * self.pool_max(id, r.resource),
            ));
        }
        out
    }

    /// Healing `amount` from `user` lands on `rec` as this much (no crits).
    pub(super) fn healed(&self, user: UnitId, rec: UnitId, amount: f32) -> f32 {
        amount
            * self.units[user].sheet.power.healing
            * (1.0 + self.stat(user, Stat::HealingDonePct) + self.stat(rec, Stat::HealingTakenPct))
                .max(0.0)
    }
}

fn linear_to_full(g: &Gauge) -> Option<f32> {
    if g.current >= g.max {
        Some(0.0)
    } else if g.per_second > 0.0 {
        Some((g.max - g.current) / g.per_second)
    } else {
        None
    }
}

impl Recovery {
    /// Like `seconds_left`, with a constant `extra` per second on top (songs,
    /// upkeep): infinite when the pool stops short of full.
    pub(super) fn seconds_left_with(&self, extra: f32, current: f32, max: f32) -> f32 {
        if current >= max {
            return 0.0;
        }
        let shifted = Recovery {
            base: self.base + extra,
            gain: self.gain,
        };
        if shifted.base > 0.0 {
            return shifted.seconds_left(current, max);
        }
        // The rate is not positive at an empty pool: it fills only from above
        // the point where the curve crosses zero.
        if self.gain <= 0.0 || shifted.base + self.gain <= 0.0 {
            return f32::INFINITY;
        }
        let zero = (-shifted.base / self.gain).sqrt() * max;
        if current <= zero {
            return f32::INFINITY;
        }
        // Coarse sums are good enough for a tooltip.
        let steps = 64;
        let h = (max - current) / steps as f32;
        (0..steps)
            .map(|i| {
                let x = current + h * (i as f32 + 0.5);
                h / shifted.per_second(x, max).max(1e-6)
            })
            .sum()
    }
}

fn finish_pool(g: &mut Gauge, curve: Option<&Recovery>) {
    let natural: f32 = g
        .parts
        .iter()
        .filter(|p| p.source == Source::Natural)
        .map(|p| p.per_second)
        .sum();
    let at_full = curve
        .map_or(natural, |r| r.per_second(g.max, g.max));
    g.peak = g.per_second - natural + at_full;
    if let Some(rate) = curve.filter(|_| g.per_second < 0. && g.max > 0.) {
        // Integrate the accelerating drain, max/(loss - gain*x*x).
        let x = g.fraction();
        let loss = rate.gain * x * x - g.per_second;
        let seconds = if rate.gain > 0. {
            g.max * (x * (rate.gain / loss).sqrt()).atanh() / (loss * rate.gain).sqrt()
        } else {
            g.current / loss
        };
        g.seconds_to_empty = seconds.is_finite().then_some(seconds);
    }
    g.seconds_to_full = match curve {
        // The curve integrated, with the constant parts on its base.
        Some(rate) if g.current < g.max => {
            let s = rate.seconds_left_with(g.per_second - natural, g.current, g.max);
            s.is_finite().then_some(s)
        }
        _ => linear_to_full(g),
    };
}
