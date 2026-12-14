//! Class utilities as spells a player casts (CLS-04): Spirit of the Wolf,
//! Invisibility, Gate, Conjure Rations... Each castable utility becomes an
//! [`Ability`] on the sheet, so it is used, priced, shown on the bars and
//! mirrored to guests exactly like a combat ability. Utilities are out of
//! combat only and the 1v1 simulator never casts them (it puts their buffs
//! up before every pull instead, `duel.rs`).

use crate::data::{Ability, ClassDef, Condition, Effects, Resource, TargetKind, UtilityDef, Who};
use crate::load::{LoadError, Rules};
use crate::sheet::Sheet;
use std::sync::Arc;

/// Why the simulator refuses a utility.
pub const SIM_REFUSAL: &str = "a class utility: out of combat only";

/// Range of a utility cast on a party member (Translocate), m.
pub const ALLY_RANGE_M: f32 = 30.0;

/// The spell form of `ut` for `class`, or `None` while the game has nothing
/// that carries it out (tracking lists, summoned mounts, diplomacy).
pub fn utility_ability(class: &ClassDef, ut: &UtilityDef) -> Option<Ability> {
    let mut effects = Effects::default();
    let mut target = TargetKind::Caster;
    match ut.kind.as_str() {
        "buff" | "summon_food" => {
            let mut st = ut.status.clone()?;
            st.on = if ut.party { Who::Party } else { Who::Caster };
            effects.statuses.push(st);
        }
        "travel" if ut.uses.as_deref() == Some("bind") => {
            effects.bind_travel = true;
            if ut.party {
                target = TargetKind::Ally;
            }
        }
        _ => return None,
    }
    let spell = class.pools.iter().any(|p| p.resource == Resource::Mana);
    Some(Ability {
        id: ut.id.clone(),
        name: ut.name.clone(),
        level: ut.level,
        mana_cost_level: None,
        costs: vec![],
        cast: ut.cast,
        cooldown: 0.0,
        range: if target == TargetKind::Ally {
            ALLY_RANGE_M
        } else {
            0.0
        },
        target,
        cast_while_moving: false,
        dodgeable: false,
        spell,
        requires: vec![Condition::OutOfCombat],
        effects,
        aoe: None,
        sim_unsupported: Some(SIM_REFUSAL.into()),
        note: ut.note.clone(),
    })
}

impl Rules {
    /// Adds `class`'s utilities up to `level` that `castable` accepts to the
    /// sheet, after its abilities. A utility sharing an id with an ability
    /// the class already has (the Rogue's Hide) is that ability.
    pub fn add_utilities(
        &self,
        sheet: &mut Sheet,
        class: &str,
        level: u32,
        castable: impl Fn(&UtilityDef) -> bool,
    ) -> Result<(), LoadError> {
        let cl = self.class(class)?;
        for ut in cl.utilities.iter().filter(|u| u.level <= level) {
            let taken = cl.abilities.iter().any(|a| a.id == ut.id)
                || sheet.abilities.iter().any(|a| a.id == ut.id);
            if taken || !castable(ut) {
                continue;
            }
            if let Some(a) = utility_ability(cl, ut) {
                sheet.abilities.push(Arc::new(a));
            }
        }
        Ok(())
    }
}
