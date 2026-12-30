//! What the statuses on a unit do to it right now, in numbers: the tooltips of
//! the HUD's buffs and debuffs.
//!
//! Worked out from the fight's state with the very functions a tick goes
//! through, so a co-op guest's mirror (which never steps) can answer too.

use super::{Fight, UnitId, TICK};
use crate::data::{Amount, Damage, DamageType, Periodic, Resource, StatusDef};

/// One status on a unit, as it works now.
#[derive(Clone, Debug)]
pub struct Aura<'a> {
    pub def: &'a StatusDef,
    pub source: UnitId,
    /// The giver's level: what `per_level` stats grow with.
    pub source_level: u32,
    pub stacks: u32,
    /// Seconds left; `None` for what has no end of its own.
    pub left: Option<f32>,
    pub tick: Option<Tick>,
    /// Damage it still absorbs (0 for what is no shield).
    pub absorb_left: f32,
    /// What it costs its holder every second.
    pub upkeep: Option<(Resource, f32)>,
}

/// What it does every few seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick {
    pub kind: TickKind,
    /// Points a tick, all stacks and both sides' stats counted (a pool can lose: negative).
    pub amount: f32,
    pub every_s: f32,
    /// Ticks still to come; `None` for what has no end of its own.
    pub to_come: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickKind {
    Damage(DamageType),
    Heal,
    Pool(Resource),
}

/// The blow a tick of damage over time is.
pub(super) fn tick_damage(dtype: DamageType) -> Damage {
    Damage {
        amount: Amount::default(),
        dtype,
        use_pet_damage_type: false,
        hits: 1,
        unresistable: false,
        armor_pierce: 0.0,
        bonus: vec![],
        lifesteal: 0.0,
        crit_chance: 0.0,
    }
}

impl Fight<'_> {
    /// Status `id` on unit `holder` as it works now; `None` when it is not on it.
    pub fn aura(&self, holder: UnitId, id: &str) -> Option<Aura<'_>> {
        let s = self.units.get(holder)?.statuses.iter().find(|s| s.def.id == id)?;
        let left = (s.ends - self.t).is_finite().then_some((s.ends - self.t).max(0.0));
        // A guest is not told what a tick is worth: it works it out.
        let (every_s, now) = self.tick_of(s.source, holder, &s.def);
        let per_tick = if s.per_tick == 0.0 { now } else { s.per_tick };
        let stacked = per_tick * s.stacks as f32;
        let tick = match &s.def.periodic {
            Some(Periodic::Damage { dtype, .. }) => {
                let base = stacked * self.units[s.source].sheet.power.damage;
                let (v, _) = self.lands(s.source, holder, &tick_damage(*dtype), *dtype, base, TICK);
                Some((TickKind::Damage(*dtype), v.max(0.0)))
            }
            Some(Periodic::Heal { .. }) => Some((TickKind::Heal, self.healed(s.source, holder, stacked))),
            Some(Periodic::Resource { resource, .. }) => {
                Some((TickKind::Pool(*resource), per_tick * self.pool_max(holder, *resource)))
            }
            Some(Periodic::Pulse { .. }) | None => None,
        };
        Some(Aura {
            def: &s.def,
            source: s.source,
            source_level: self.units[s.source].sheet.level,
            stacks: s.stacks,
            left,
            // (A tick falls due with the last moment of the status: a hair of slack.)
            tick: tick.map(|(kind, amount)| Tick {
                kind,
                amount,
                every_s,
                to_come: left.map(|l| ((l - 0.05).max(0.0) / every_s).ceil() as u32),
            }),
            absorb_left: s.absorb_left,
            upkeep: s.def.upkeep.as_ref().map(|c| (c.resource, self.upkeep_of(holder, c))),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::test_rules as rules;
    use crate::GearSpec;

    /// What the tooltip says a tick is worth is what the tick then does, on a guest's copy too.
    #[test]
    fn a_tick_is_worth_what_its_aura_says() {
        let r = rules();
        let gear = GearSpec { ilvl: 20, rarity: Rarity::Uncommon };
        let (druid, boar) = (0, 1);
        let fight = || {
            let mut f = Fight::new(r, 7, r.combat.tick);
            f.add_unit(r.player_sheet("druid", "human", 20, gear, "normal").unwrap(), Side::Players, 0.);
            f.add_unit(r.mob_sheet("beast", Rank::Standard, 22, "normal").unwrap(), Side::Mobs, 3.);
            f.set_controlled(druid, true);
            f.set_controlled(boar, true);
            f
        };
        let (mut f, mut guest) = (fight(), fight());
        let def = r.class_ability("druid", "moonfire").unwrap().effects.statuses[0].clone();
        f.apply_status(druid, boar, &def, TICK);
        f.enable_events();
        let told = f.aura(boar, &def.id).unwrap().tick.unwrap();
        assert!(told.amount > 0. && told.to_come == Some((def.duration / told.every_s).round() as u32));
        guest.apply_mirror(boar, &f.mirror(boar)).unwrap();
        let copy = guest.aura(boar, &def.id).unwrap().tick.unwrap();
        assert!((copy.amount - told.amount).abs() < 1e-3, "{copy:?} {told:?}");
        f.t += told.every_s;
        f.tick_statuses(boar);
        let hit = f.take_events().into_iter().find_map(|e| match e {
            FightEvent::Hit { target, amount, .. } if target == boar => Some(amount),
            _ => None,
        });
        assert!((hit.unwrap() - told.amount).abs() < 1e-3, "{hit:?} {told:?}");
        assert_eq!(f.aura(boar, &def.id).unwrap().tick.unwrap().to_come, told.to_come.map(|n| n - 1));
    }
}
