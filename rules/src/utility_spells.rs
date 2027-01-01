//! Class utilities as spells a player casts (CLS-04): Spirit of the Wolf,
//! Invisibility, Gate, Conjure Rations... Each castable utility becomes an
//! [`Ability`] on the sheet, so it is used, priced, shown on the bars and
//! mirrored to guests exactly like a combat ability. Utilities are out of
//! combat only (but for trains, whose members fight) and the 1v1 simulator never casts them (it puts their buffs
//! up before every pull instead, `duel.rs`).

use crate::data::{Ability, ClassDef, Condition, CooldownFx, Effects, Pastime, Resource, TargetKind, UtilityDef, Who};
use crate::load::{LoadError, Rules};
use crate::sheet::Sheet;
use std::sync::Arc;

impl Effects {
    /// The appearance to frame in a preview, if the cast changes the visible body or entourage.
    pub fn appearance(&self) -> Option<&crate::data::Pastime> {
        self.statuses.iter().find_map(|s| s.pastime.as_deref())
    }

    /// Calls followers that fight.
    pub fn calls_train(&self) -> bool {
        matches!(self.appearance(), Some(Pastime::Train { .. }))
    }
}

/// Why the simulator refuses a utility.
pub const SIM_REFUSAL: &str = "a class utility: the simulator never casts one";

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
            effects.switch = st.toggle;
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
    effects.persistent_cooldown = ut.cooldown > 0.;
    let requires = if effects.calls_train() { vec![] } else { vec![Condition::OutOfCombat] };
    let spell = class.pools.iter().any(|p| p.resource == Resource::Mana);
    Some(Ability {
        id: ut.id.clone(),
        name: ut.name.clone(),
        level: ut.level,
        keeps_augment_point: true,
        mana_cost_level: None,
        costs: vec![],
        cast: ut.cast,
        cooldown: ut.cooldown,
        range: if target == TargetKind::Ally {
            ALLY_RANGE_M
        } else {
            0.0
        },
        min_range: 0.0,
        target,
        pet_first: false,
        cast_while_moving: false,
        dodgeable: false,
        spell,
        sung: false,
        requires,
        effects,
        aoe: None,
        sim_unsupported: Some(SIM_REFUSAL.into()),
        _design_note: String::new(),
        description: ut.description.clone(),
    })
}

/// The `world.json` utility tags the game carries out. A buff utility whose
/// tags are all here (run speed needs none) is castable; the rest stay out
/// until the game has what they act on (falls, traps, sight of the unseen,
/// sizes, looks).
pub const WORKING_TAGS: &[&str] = &include!("../../data/utility_tags.json");

/// Whether the game carries a class utility out, so a player can learn and cast it.
pub fn castable(ut: &UtilityDef) -> bool {
    match ut.kind.as_str() {
        "summon_food" => true,
        "travel" => ut.uses.as_deref() == Some("bind"),
        "buff" => ut
            .status
            .as_ref()
            .is_some_and(|s| s.tags.iter().all(|t| WORKING_TAGS.contains(&t.as_str()))),
        _ => false,
    }
}

/// `class`'s castable utilities as abilities. A utility sharing an id with
/// one of the class's abilities (the Rogue's Hide) is that ability.
pub fn castable_spells(class: &ClassDef) -> Vec<Ability> {
    let mut spells: Vec<_> = (class.utilities.iter())
        .filter(|u| castable(u) && !class.abilities.iter().any(|a| a.id == u.id))
        .filter_map(|u| utility_ability(class, u))
        .collect();
    share_the_rest(&mut spells);
    spells
}

/// Calling one train of a class puts its other trains to rest as well, or a
/// class with several would have one after another.
fn share_the_rest(spells: &mut [Ability]) {
    let resting: Vec<_> = (spells.iter())
        .filter(|a| a.cooldown > 0. && a.effects.calls_train())
        .map(|a| (a.id.clone(), a.cooldown))
        .collect();
    for a in spells.iter_mut().filter(|a| resting.iter().any(|(id, _)| *id == a.id)) {
        a.effects.cooldowns = (resting.iter().filter(|(id, _)| *id != a.id))
            .map(|(id, _)| CooldownFx { ability: id.clone(), reduce: -a.cooldown })
            .collect();
    }
}

impl Rules {
    /// Everything `class` learns from its hall master or a scroll: its
    /// abilities, then its castable utilities. The one list that level-ups,
    /// lessons, scrolls and the sheet read.
    pub fn class_spells<'a>(&'a self, class: &str) -> impl Iterator<Item = &'a Ability> + 'a {
        (self.classes.get(class).into_iter())
            .flat_map(|c| c.abilities.iter().chain(&c.utility_spells))
    }

    /// The complete, unmodified class list for browsing. Keep data order within a level.
    pub fn powers_by_level(&self, class: &str) -> Vec<&Ability> {
        let mut powers: Vec<_> = self.class_spells(class).collect();
        powers.sort_by_key(|a| a.level);
        powers
    }

    /// Adds `class`'s castable utilities up to `level` to the sheet, after
    /// its abilities (the game's sheet; the simulator puts their buffs up
    /// as passives instead, `duel.rs`).
    pub fn add_utilities(
        &self,
        sheet: &mut Sheet,
        class: &str,
        level: u32,
    ) -> Result<(), LoadError> {
        let cl = self.class(class)?;
        for a in cl.utility_spells.iter().filter(|a| a.level <= level) {
            if !sheet.abilities.iter().any(|b| b.id == a.id) {
                sheet.abilities.push(Arc::new(a.clone()));
            }
        }
        Ok(())
    }
}
