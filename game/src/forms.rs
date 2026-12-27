//! Bodies taken on by a status (`StatusDef::form`): a druid in bear form.
//! While a unit holds a status with a form, its own body goes unseen (with
//! what it holds) and a body of that creature stands in its place, turned
//! as it is turned, walking and running as fast as it moves and striking
//! when it strikes. It works for any unit with a body: the player, other
//! players, companions and mobs. Nothing here knows any ability or status:
//! the form is named by the status's data alone.

mod parade;

use crate::bodies::CreatureModels;
use solvane_rules::data::Pastime;
use crate::fx::Bodies;
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::fight::{Fight, FightEvent};
use solvane_rules::{Rules, UnitId};
use std::collections::BTreeMap;

/// Every creature a status of any class can turn its holder into, to be
/// loaded with the other creature models before play.
pub fn creatures(rules: &Rules) -> Vec<String> {
    let mut v: Vec<String> = rules
        .classes
        .keys()
        .flat_map(|c| rules.class_spells(c))
        .flat_map(|a| a.effects.statuses.iter())
        .filter_map(|s| s.form.clone().or_else(|| {
            s.pastime.as_deref().and_then(parade::cast).map(|p| p.0.to_owned())
        }))
        .collect();
    v.sort();
    v.dedup();
    v
}

/// The form `unit` holds now: the first of its live statuses that names one.
pub fn form_of<'a>(fight: &'a Fight<'_>, unit: UnitId) -> Option<&'a str> {
    let u = fight.units().get(unit).filter(|u| u.alive())?;
    u.statuses(fight.time())
        .filter_map(|(s, ..)| s.form.as_deref().map(|name| (s.pastime.is_some(), name)))
        .min_by_key(|(cosmetic, _)| *cosmetic)
        .map(|(_, name)| name)
}

/// A change in the drawn figure never changes collision, swimming or reach.
pub fn costume_scale(fight: &Fight, unit: UnitId) -> f32 {
    let Some(u) = fight.units().get(unit).filter(|u| u.alive()) else { return 1.0 };
    u.statuses(fight.time()).find_map(|(s, ..)| match s.pastime.as_deref() {
        Some(Pastime::Costume { scale }) => Some(*scale),
        _ => None,
    }).unwrap_or(1.0)
}

/// A creature body standing in for a unit's own.
struct Worn {
    creature: String,
    model: String,
    entity: EntityId,
    own: EntityId,
    last: Option<(Vec3, f32)>,
}

/// Every unit in a form, by unit.
#[derive(Default)]
pub struct Forms {
    worn: BTreeMap<UnitId, Worn>,
    parades: parade::Parades,
}

/// Where an entity's feet are and which way it faces (degrees).
fn feet_and_yaw(world: &World, e: EntityId) -> Option<(Vec3, f32)> {
    let m = world.world_transform(e).ok()?;
    let ahead = m.z_axis.truncate();
    Some((m.w_axis.truncate(), flat::yaw_of(ahead)))
}

impl Forms {
    /// True while `unit` is drawn as a creature.
    pub fn wears(&self, unit: UnitId) -> bool {
        self.worn.contains_key(&unit)
    }

    /// Puts on, keeps up and takes off the forms of every body this frame.
    pub fn update(
        &mut self,
        world: &mut World,
        bodies: &Bodies,
        fight: &Fight,
        models: &CreatureModels,
        now: f32,
    ) -> EngineResult<()> {
        // A form that ended, or a body that went (a player left, a mob was
        // laid to rest), gives the unit its own body back.
        let ended: Vec<UnitId> = (self.worn.iter())
            .filter(|(u, w)| {
                bodies.get(**u).is_none_or(|b| b.entity != w.own)
                    || form_of(fight, **u) != Some(w.creature.as_str())
            })
            .map(|(u, _)| *u)
            .collect();
        for u in ended {
            let w = self.worn.remove(&u).expect("listed above");
            world.despawn(w.entity);
            if bodies.get(u).is_some_and(|b| b.entity == w.own) {
                world.set_unseen(w.own, false)?;
            }
        }
        for (&unit, body) in &bodies.units {
            let Some(creature) = form_of(fight, unit) else {
                continue;
            };
            if !self.worn.contains_key(&unit) {
                let w = Self::put_on(world, models, creature, body.entity)?;
                self.worn.insert(unit, w);
            }
            let w = self.worn.get_mut(&unit).expect("put on above");
            Self::follow(world, models, w, now, costume_scale(fight, unit))?;
            world.set_anim_flag(w.entity, "fighting", fight.unit(unit).engaged())?;
        }
        self.parades.update(world, bodies, fight, models, now)
    }

    fn put_on(
        world: &mut World,
        models: &CreatureModels,
        creature: &str,
        own: EntityId,
    ) -> EngineResult<Worn> {
        let model = models
            .looks
            .models_of(creature)
            .map_err(|e| EngineError::InvalidValue(e.to_string()))?
            .first()
            .ok_or_else(|| EngineError::InvalidValue(format!("{creature} has no model")))?
            .clone();
        let cm = models.models.get(&model).ok_or_else(|| {
            EngineError::InvalidValue(format!("form {creature}: model {model} was not loaded"))
        })?;
        let (feet, yaw) = feet_and_yaw(world, own).unwrap_or((Vec3::ZERO, 0.0));
        let place = Place::new(feet.x, feet.y, feet.z)
            .with_yaw_deg(yaw)
            .with_scale(cm.scale);
        let entity = world.spawn_animated_shared(cm.model.clone(), place)?;
        world.set_anim_graph(entity, models.graph(&model))?;
        world.set_unseen(own, true)?;
        Ok(Worn {
            creature: creature.to_owned(),
            model,
            entity,
            own,
            last: None,
        })
    }

    /// The stand-in goes where the own body goes, as fast as it goes.
    fn follow(
        world: &mut World,
        models: &CreatureModels,
        w: &mut Worn,
        now: f32,
        size: f32,
    ) -> EngineResult<()> {
        let Some((feet, yaw)) = feet_and_yaw(world, w.own) else {
            return Ok(());
        };
        let speed = match w.last {
            Some((was, then)) if now > then => {
                let d = feet - was;
                Vec3::new(d.x, 0.0, d.z).length() / (now - then)
            }
            _ => 0.0,
        };
        w.last = Some((feet, now));
        let scale = models.models[&w.model].scale * size;
        let place = Place::new(feet.x, feet.y, feet.z)
            .with_yaw_deg(yaw)
            .with_scale(scale);
        world.set_place(w.entity, place)?;
        world.set_anim_value(w.entity, "speed", speed / scale)?;
        // The own body stays hidden whatever else shows it again.
        if !world.is_unseen(w.own) {
            world.set_unseen(w.own, true)?;
        }
        Ok(())
    }

    /// A unit in a form strikes with the creature's own attack.
    pub fn on_event(&mut self, world: &mut World, event: &FightEvent) -> EngineResult<()> {
        let unit = match event {
            FightEvent::Swing { unit, .. } | FightEvent::Used { unit, .. } => *unit,
            FightEvent::Died { unit, .. } => {
                if let Some(w) = self.worn.get(unit) {
                    world.set_anim_flag(w.entity, "dead", true)?;
                }
                return Ok(());
            }
            _ => return Ok(()),
        };
        if let Some(w) = self.worn.get(&unit) {
            world.anim_trigger(w.entity, "attack")?;
        }
        Ok(())
    }

    /// Takes every stand-in away (leaving the world).
    pub fn clear(&mut self, world: &mut World) {
        self.parades.clear(world);
        for (_, w) in std::mem::take(&mut self.worn) {
            world.despawn(w.entity);
            let _ = world.set_unseen(w.own, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    

    #[test]
    fn every_form_is_a_creature_with_a_body_and_the_bear_is_one() {
        let data = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let looks =
            crate::encounters::CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let forms = creatures(&rules);
        assert!(!forms.is_empty(), "no status gives a form");
        let game = solvane_base::repo::game();
        for c in &forms {
            let id = &looks.models_of(c).unwrap()[0];
            let model = &looks.models[id];
            let file = model.path(id, &game.join("assets/creatures"), &game.join("../assets"));
            assert!(file.is_file(), "form {c}: {} is missing", file.display());
            assert!(model.walk_mps > 0.0 && model.run_mps > model.walk_mps, "{c}");
        }
        // A druid's bear form names one (the ability sweep found none).
        let druid = rules.class_spells("druid");
        assert!(druid
            .flat_map(|a| a.effects.statuses.iter())
            .any(|s| s.form.is_some() && s.mods.iter().any(|m| m.value > 0.0)));
    }
}
