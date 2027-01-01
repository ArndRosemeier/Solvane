//! Keeping pets, and previewing the same bill on a spell card.
use super::{Ability, Cc, Fight, Recovery, Resource, Stat, UnitId};
use crate::data::Pastime;

#[derive(Default, Clone, Copy, PartialEq)]
struct Group {
    major: usize,
    minor: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct PetBill {
    pub resource: Resource,
    pub major: usize,
    pub minor: usize,
    pub per_second: f32,
}

impl crate::Rules {
    /// Display the baseline fractions used by price_group, without a live fight.
    pub fn pet_shares(&self, caster: Option<&crate::Sheet>) -> (f32, f32, f32) {
        let prices = &self.combat.pet_upkeep;
        let first = caster.and_then(|s| s.pools.first()?.upkeep.as_ref())
            .map_or(prices.default_first, |(_, first)| *first);
        (first, prices.additional, prices.minor)
    }
}

impl Fight<'_> {
    fn group(&self, owner: UnitId) -> Group {
        let mut group = Group::default();
        for pet in self.pets_of(owner) {
            if self.units[pet].minion() {
                group.minor += usize::from(self.stays_for_good(owner, pet));
            } else {
                group.major += 1;
            }
        }
        group
    }

    /// A train that leaves by itself after its time costs nothing to keep: the
    /// rest after it is its price. One that stays until sent away is paid for.
    fn stays_for_good(&self, owner: UnitId, minion: UnitId) -> bool {
        let train = self.units[minion].pet_kind().and_then(crate::Rules::train_status);
        (self.units[owner].statuses.iter()).any(|s| s.def.toggle && Some(s.def.id.as_str()) == train)
    }

    fn price_group(&self, owner: UnitId, group: Group) -> Option<PetBill> {
        let u = &self.units[owner];
        let pool = u.sheet.pools.first()?;
        let (reference, _) = pool.upkeep.as_ref()?;
        let (first, additional, minor) = self.rules.pet_shares(Some(&u.sheet));
        let majors = match group.major {
            0 => 0.,
            n => first + (n - 1) as f32 * additional,
        };
        let share = majors + group.minor as f32 * minor;
        let max = reference.at(u.sheet.level);
        let full = Recovery::new(
            pool,
            max,
            self.recovery_factor(owner),
            &self.rules.combat,
            u.engaged.then_some(u.sheet.level),
            false,
        )
        .per_second(max, max);
        Some(PetBill {
            resource: pool.resource,
            major: group.major,
            minor: group.minor,
            per_second: full * share,
        })
    }

    pub fn pet_bill(&self, owner: UnitId) -> Option<PetBill> {
        let group = self.group(owner);
        if group == Group::default() {
            return None;
        }
        self.price_group(owner, group)
    }

    pub(super) fn pay_pet_upkeep(&mut self, owner: UnitId) {
        while let Some(bill) = self.pet_bill(owner) {
            let cost = bill.per_second * self.dt;
            if self.available(owner, bill.resource) + 1e-6 >= cost {
                self.change_pool(owner, bill.resource, -cost);
                return;
            }
            // Normal dismissal resolves charm hostility and final-minion bonuses.
            let Some(newest) = self.pets_of(owner).next_back() else {
                break;
            };
            if !self.release_one(owner, newest) {
                break;
            }
        }
    }

    /// Assuming success now, before other actors, buff changes or cast time.
    /// Returns the new total bill and the pool's net points/s after payment.
    pub fn pet_forecast(&self, owner: UnitId, ab: &Ability) -> Option<(PetBill, f32, f32)> {
        let mut group = self.group(owner);
        let before = group;
        let fx = &ab.effects;
        let off = self.switch_is_on(owner, fx);
        let mut affected = false;
        if let Some(kind) = &fx.summon {
            group.major += usize::from(self.pet_replaced_by(owner, kind).is_none());
            affected = true;
        }
        for status in &fx.statuses {
            if status.cc == Some(Cc::Charm) {
                group.major = group.major.max(1);
                affected = true;
            }
            if let Some(look) = status.pastime.as_deref() {
                group.minor = match look {
                    Pastime::Train { count, .. } if !off && status.toggle => *count as usize,
                    _ => 0,
                };
                affected |= before.minor + group.minor > 0;
            }
        }
        if !affected {
            return None;
        }
        let bill = self.price_group(owner, group)?;
        let u = &self.units[owner];
        let g = self.recovery_rates(owner).pool?;
        let spent = if off {
            0.
        } else {
            ab.costs
                .iter()
                .filter(|c| c.resource == g.resource)
                .map(|c| self.cost_value(owner, ab, c))
                .sum()
        };
        let rate = Recovery::new(
            &u.sheet.pools[0],
            g.max,
            self.regen_factor(owner, true),
            &self.rules.combat,
            u.engaged.then_some(u.sheet.level),
            u.meditating,
        );
        let delta =
            rate.per_second((g.current - spent).max(0.), g.max) - rate.per_second(g.current, g.max);
        Some((
            bill,
            spent,
            g.per_second + delta + self.price_group(owner, before)?.per_second - bill.per_second,
        ))
    }

    /// What `Stat::PrimaryRegenFull` adds to the primary pool, per second: a
    /// share of what the pool recovers by itself when full, in a fight, standing
    /// or sitting as the unit is now.
    pub(super) fn full_regen_bonus(&self, id: UnitId) -> f32 {
        let share = self.stat(id, Stat::PrimaryRegenFull);
        let u = &self.units[id];
        let Some(pool) = u.sheet.pools.first().filter(|_| share != 0.) else {
            return 0.;
        };
        let max = self.pool_max(id, pool.resource);
        let fight = u.engaged.then_some(u.sheet.level);
        let plain = self.recovery_factor(id);
        let rate = Recovery::new(pool, max, plain, &self.rules.combat, fight, u.meditating);
        share * rate.per_second(max, max)
    }

    pub(super) fn regen_factor(&self, id: UnitId, primary: bool) -> f32 {
        let bonus = if primary {
            self.stat(id, Stat::PrimaryRegenPct)
        } else {
            0.
        };
        (1. + self.units[id].sheet.regen_pct + self.stat(id, Stat::RegenPct) + bonus).max(0.)
            * self.recovery_factor(id)
    }
}
