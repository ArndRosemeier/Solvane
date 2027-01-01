//! Bodies taken on by a status (`StatusDef::form`): a druid in bear form.
//! While a unit holds a status with a form, its own body goes unseen (with
//! what it holds) and a body of that creature stands in its place, turned
//! as it is turned, walking and running as fast as it moves and striking
//! when it strikes. It works for any unit with a body: the player, other
//! players, companions and mobs. Nothing here knows any ability or status:
//! the form is named by the status's data alone.

mod parade;

use crate::element_body::Summons;
use crate::element_mobs::{Now, WildElement};
use crate::fx_bodies::FxBody;

use crate::bodies::CreatureModels;
use crate::fx::Bodies;
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::data::Pastime;
use solvane_rules::fight::{Fight, FightEvent};
use solvane_rules::{Rules, UnitId};
use std::collections::BTreeMap;

/// Every creature a status of any class or of an enchanted item can turn its holder into, to be
/// loaded with the other creature models before play.
pub fn creatures(rules: &Rules) -> Vec<String> {
    let procs = rules.loot.aspects.iter().flat_map(|a| a.status.procs.iter());
    let enchantments = procs.flat_map(|p| p.effects.iter()).flat_map(|fx| fx.statuses.iter());
    let mut v: Vec<String> = rules
        .classes
        .keys()
        .flat_map(|c| rules.class_spells(c))
        .flat_map(|a| a.effects.statuses.iter())
        .chain(enchantments)
        .filter_map(|s| {
            s.form.clone().or_else(|| {
                // Train bodies are drawn as pets but loaded with the same class art.
                match s.pastime.as_deref()? {
                    Pastime::Train { creature, .. } | Pastime::Orbit { creature, .. } => Some(creature.clone()),
                    Pastime::Costume { .. } => None,
                }
            })
        })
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
    let Some(u) = fight.units().get(unit).filter(|u| u.alive()) else {
        return 1.0;
    };
    u.statuses(fight.time())
        .find_map(|(s, ..)| match s.pastime.as_deref() {
            Some(Pastime::Costume { scale }) => Some(*scale),
            _ => None,
        })
        .unwrap_or(1.0)
}

/// A creature body standing in for a unit's own.
struct Worn {
    own: EntityId,
    body: Figure,
}

/// One presentation path for a borrowed body and every orbiting figure.
/// The animated mesh alone is a placeholder for wisps and living elements.
struct Figure {
    creature: String,
    model: String,
    entity: EntityId,
    last: Option<(Vec3, f32)>,
    fx: FxBody,
    element: Option<WildElement>,
}

#[derive(Clone, Copy)]
struct Art<'a> {
    models: &'a CreatureModels,
    elements: &'a Summons,
    now: f32,
}

impl Figure {
    fn new(
        world: &mut World,
        models: &CreatureModels,
        creature: &str,
        feet: Vec3,
        orbit: bool,
    ) -> EngineResult<Self> {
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
        let entity =
            world.spawn_animated_shared(cm.model.clone(), Place::new(feet.x, feet.y, feet.z))?;
        world.set_anim_graph(entity, models.graph(&model))?;
        let element = WildElement::of(world, &models.looks.models[&model], entity)?;
        Ok(Self {
            creature: creature.to_owned(),
            model,
            entity,
            last: None,
            fx: FxBody::default(),
            element: if orbit { element.map(WildElement::aloft) } else { element },
        })
    }

    fn show(
        &mut self,
        world: &mut World,
        art: Art,
        feet: Vec3,
        yaw: f32,
        size: f32,
        seed: u32,
    ) -> EngineResult<()> {
        let Art {
            models,
            elements,
            now,
        } = art;
        let cm = &models.models[&self.model];
        let scale = cm.scale * size;
        let (was, then) = self.last.replace((feet, now)).unwrap_or((feet, now));
        let dt = (now - then).max(0.0);
        let speed = if dt > 0.0 {
            flat::dist(was, feet) / dt
        } else {
            0.0
        };
        let place = Place::new(feet.x, feet.y, feet.z)
            .with_yaw_deg(yaw)
            .with_scale(scale);
        world.set_place(self.entity, place)?;
        world.set_anim_value(self.entity, "speed", (speed / scale).min(cm.run_mps))?;
        let medium = models.looks.medium_of(&self.creature, &self.model);
        self.fx.update(
            world,
            self.entity,
            medium,
            feet,
            yaw,
            scale,
            true,
            now,
            dt,
            seed,
        )?;
        if let Some(element) = &mut self.element {
            let frame = Now {
                feet,
                yaw_deg: yaw,
                height_m: cm.height_m * size,
                near: crate::fx::viewer_m(world, feet) < crate::element_body::NEAR_M,
                standing: true,
                hit_s: cm.hit_s,
                dt,
                seed,
            };
            element.update(world, elements, self.entity, &frame)?;
        }
        Ok(())
    }

    fn remove(&mut self, world: &mut World) {
        self.fx.remove(world);
        if let Some(element) = &mut self.element {
            element.remove(world);
        }
        world.despawn(self.entity);
    }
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
        elements: &Summons,
        now: f32,
    ) -> EngineResult<()> {
        let art = Art {
            models,
            elements,
            now,
        };
        // A form that ended, or a body that went (a player left, a mob was
        // laid to rest), gives the unit its own body back.
        let ended: Vec<UnitId> = (self.worn.iter())
            .filter(|(u, w)| {
                bodies.get(**u).is_none_or(|b| b.entity != w.own)
                    || form_of(fight, **u) != Some(w.body.creature.as_str())
            })
            .map(|(u, _)| *u)
            .collect();
        for u in ended {
            let mut w = self.worn.remove(&u).expect("listed above");
            w.body.remove(world);
            if bodies.get(u).is_some_and(|b| b.entity == w.own) {
                world.set_unseen(w.own, false)?;
            }
        }
        for (&unit, body) in &bodies.units {
            let Some(creature) = form_of(fight, unit) else {
                continue;
            };
            let Some((feet, yaw)) = feet_and_yaw(world, body.entity) else {
                continue;
            };
            if let std::collections::btree_map::Entry::Vacant(slot) = self.worn.entry(unit) {
                let figure = Figure::new(world, models, creature, feet, false)?;
                slot.insert(Worn {
                    body: figure,
                    own: body.entity,
                });
            }
            let w = self.worn.get_mut(&unit).expect("put on above");
            w.body.show(
                world,
                art,
                feet,
                yaw,
                costume_scale(fight, unit),
                unit as u32,
            )?;
            if !world.is_unseen(w.own) {
                world.set_unseen(w.own, true)?;
            }
            world.set_anim_flag(w.body.entity, "fighting", fight.unit(unit).engaged())?;
        }
        self.parades.update(world, bodies, fight, art)
    }

    /// A unit in a form strikes with the creature's own attack.
    pub fn on_event(&mut self, world: &mut World, event: &FightEvent) -> EngineResult<()> {
        let unit = match event {
            FightEvent::Swing { unit, .. } | FightEvent::Used { unit, .. } => *unit,
            FightEvent::Died { unit, .. } => {
                if let Some(w) = self.worn.get(unit) {
                    world.set_anim_flag(w.body.entity, "dead", true)?;
                }
                return Ok(());
            }
            _ => return Ok(()),
        };
        if let Some(w) = self.worn.get(&unit) {
            world.anim_trigger(w.body.entity, "attack")?;
        }
        Ok(())
    }

    /// Takes every stand-in away (leaving the world).
    pub fn clear(&mut self, world: &mut World) {
        self.parades.clear(world);
        for (_, mut w) in std::mem::take(&mut self.worn) {
            w.body.remove(world);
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
            assert!(
                model.walk_mps > 0.0 && model.run_mps > model.walk_mps,
                "{c}"
            );
        }
        // A druid's bear form names one (the ability sweep found none).
        let druid = rules.class_spells("druid");
        assert!(druid
            .flat_map(|a| a.effects.statuses.iter())
            .any(|s| s.form.is_some() && s.mods.iter().any(|m| m.value > 0.0)));
    }
}
