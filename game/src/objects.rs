//! Things an ability plants in the world for a while (`Effects::object`):
//! a war banner, a thunder totem. The ability's data names the kind and how
//! long it stands; `data/looks/objects.json` gives each kind its model and
//! where it stands beside the one who plants it. The models are read before
//! play; planting one only places parts already prepared. What an ability
//! lays on the ground (`Effects::ground`) can have a model too, a second one
//! for when it is over: a trap's open jaws and its shut ones.

use crate::fx::Bodies;
use engine::prelude::*;
use serde::Deserialize;
use solvane_base::flat;
use solvane_rules::data::ObjectAt;
use solvane_rules::fight::{Fight, FightEvent};
use std::collections::BTreeMap;
use std::path::Path;

/// How one kind of object looks.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ObjectLook {
    /// The model, under `game/assets/props`.
    pub file: String,
    #[serde(default = "one")]
    pub scale: f32,
    /// Where it stands from the feet of the one it is planted by, in metres
    /// to their right and ahead of them (so it does not stand inside them).
    #[serde(default)]
    pub offset: [f32; 2],
}

fn one() -> f32 {
    1.0
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ObjectLooks {
    #[serde(default)]
    pub note: String,
    pub objects: BTreeMap<String, ObjectLook>,
    /// By kind of ground (`Effects::ground`): most are an effect alone.
    #[serde(default)]
    pub ground: BTreeMap<String, GroundLook>,
}

/// A thing that lies on the ground as long as its patch is there.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GroundLook {
    pub lies: ObjectLook,
    /// What lies there once the patch is over, and for how many seconds.
    #[serde(default)]
    pub after: Option<(ObjectLook, f32)>,
}

impl ObjectLooks {
    pub fn load(path: &Path) -> Result<Self, String> {
        solvane_base::files::read_json(path)
    }
}

struct Planted {
    parts: Vec<EntityId>,
    until: f32,
}

/// A patch of ground with a model: its parts, its kind and where it lies.
struct Laid {
    parts: Vec<EntityId>,
    kind: String,
    at: Vec3,
}

/// The parts of one thing lying on the ground, ready to place.
struct Prepared {
    lies: Vec<PreparedMesh>,
    after: Vec<PreparedMesh>,
}

impl ObjectLook {
    /// Where it lies on the ground at `at`, each patch turned its own way.
    fn on_ground(&self, id: u32, at: Vec3) -> Place {
        Place::new(at.x + self.offset[0], at.y, at.z + self.offset[1])
            .with_yaw_deg((id % 8) as f32 * 45.0)
            .with_scale(self.scale)
    }
}

fn put(world: &mut World, parts: &[PreparedMesh], place: Place) -> EngineResult<Vec<EntityId>> {
    let mut spawned = Vec::with_capacity(parts.len());
    for part in parts {
        let e = world.spawn_prepared(part.clone());
        world.set_place(e, place)?;
        spawned.push(e);
    }
    Ok(spawned)
}

/// The models of every kind, and what stands now.
pub struct Objects {
    looks: ObjectLooks,
    models: BTreeMap<String, Vec<PreparedMesh>>,
    planted: Vec<Planted>,
    grounds: BTreeMap<String, Prepared>,
    laid: BTreeMap<u32, Laid>,
}

impl Objects {
    /// Reads the table and every model it names (before play).
    pub fn load(table: &Path, props: &Path) -> EngineResult<Self> {
        let looks = ObjectLooks::load(table).map_err(EngineError::InvalidValue)?;
        let mut models = BTreeMap::new();
        for (kind, look) in &looks.objects {
            let parts = crate::pockets::load_scene_prop(&props.join(&look.file), props, kind)?;
            models.insert(kind.clone(), parts);
        }
        let mut grounds = BTreeMap::new();
        for (kind, look) in &looks.ground {
            let read = |l: &ObjectLook| crate::pockets::load_scene_prop(&props.join(&l.file), props, kind);
            let after = look.after.as_ref().map_or(Ok(Vec::new()), |(l, _)| read(l))?;
            grounds.insert(kind.clone(), Prepared { lies: read(&look.lies)?, after });
        }
        Ok(Self {
            looks,
            models,
            planted: Vec::new(),
            grounds,
            laid: BTreeMap::new(),
        })
    }

    /// An ability that plants something goes off: it stands from now on.
    pub fn on_event(
        &mut self,
        world: &mut World,
        event: &FightEvent,
        bodies: &Bodies,
        fight: &Fight,
        now: f32,
    ) -> EngineResult<()> {
        let (unit, ability, target) = match event {
            FightEvent::Used { unit, ability, target, .. } => (unit, ability, target),
            FightEvent::GroundLaid { id, kind, at, .. } => return self.lay(world, *id, kind, Vec3::from_array(*at)),
            FightEvent::GroundGone { id } => return self.take_up(world, *id, now),
            _ => return Ok(()),
        };
        let Some(a) = fight.units().get(*unit).and_then(|u| u.ability(ability)) else {
            return Ok(());
        };
        let Some(object) = &a.effects.object else {
            return Ok(());
        };
        let (Some(look), Some(parts)) = (
            self.looks.objects.get(&object.kind),
            self.models.get(&object.kind),
        ) else {
            return Err(EngineError::InvalidValue(format!(
                "{}: no object {} in looks/objects.json",
                a.id, object.kind
            )));
        };
        let by = match object.at {
            ObjectAt::User => *unit,
            ObjectAt::Target => *target,
        };
        let Some(m) = bodies.get(by).and_then(|b| world.world_transform(b.entity).ok()) else {
            return Ok(());
        };
        let ahead = Vec3::new(m.z_axis.x, 0.0, m.z_axis.z).try_normalize().unwrap_or(Vec3::Z);
        let right = Vec3::new(ahead.z, 0.0, -ahead.x);
        let at = m.w_axis.truncate() + right * look.offset[0] + ahead * look.offset[1];
        let yaw = flat::yaw_of(ahead);
        let place = Place::new(at.x, at.y, at.z)
            .with_yaw_deg(yaw)
            .with_scale(look.scale);
        self.planted.push(Planted {
            parts: put(world, parts, place)?,
            until: now + object.duration,
        });
        Ok(())
    }

    /// A patch of ground begins: its model lies there, if its kind has one.
    fn lay(&mut self, world: &mut World, id: u32, kind: &str, at: Vec3) -> EngineResult<()> {
        let (Some(look), Some(models)) = (self.looks.ground.get(kind), self.grounds.get(kind)) else {
            return Ok(());
        };
        let parts = put(world, &models.lies, look.lies.on_ground(id, at))?;
        self.laid.insert(id, Laid { parts, kind: kind.to_owned(), at });
        Ok(())
    }

    /// The patch is over: what is left of its model lies there a little longer.
    fn take_up(&mut self, world: &mut World, id: u32, now: f32) -> EngineResult<()> {
        let Some(gone) = self.laid.remove(&id) else {
            return Ok(());
        };
        for e in &gone.parts {
            world.despawn(*e);
        }
        let after = self.looks.ground.get(&gone.kind).and_then(|l| l.after.as_ref());
        if let (Some((look, seconds)), Some(models)) = (after, self.grounds.get(&gone.kind)) {
            self.planted.push(Planted {
                parts: put(world, &models.after, look.on_ground(id, gone.at))?,
                until: now + seconds,
            });
        }
        Ok(())
    }

    /// Takes away what has stood its time.
    pub fn update(&mut self, world: &mut World, now: f32) {
        self.planted.retain(|p| {
            let keep = p.until > now;
            if !keep {
                for e in &p.parts {
                    world.despawn(*e);
                }
            }
            keep
        });
    }

    /// How many stand now (for verify reports).
    pub fn standing(&self) -> usize {
        self.planted.len() + self.laid.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    

    #[test]
    fn every_planted_object_has_a_model_and_the_banner_and_totem_are_planted() {
        let game = solvane_base::repo::game();
        let looks = ObjectLooks::load(&game.join("../data/looks/objects.json")).unwrap();
        let ground = looks.ground.iter().flat_map(|(kind, g)| {
            std::iter::once((kind, &g.lies)).chain(g.after.iter().map(move |(l, _)| (kind, l)))
        });
        for (kind, look) in looks.objects.iter().chain(ground) {
            let file = game.join("assets/props").join(&look.file);
            assert!(file.is_file(), "{kind}: {} is missing", file.display());
            assert!(look.scale > 0.0, "{kind}");
        }
        let rules = solvane_rules::test_rules();
        let mut planted = 0;
        for class in rules.classes.keys() {
            for a in rules.class_spells(class) {
                if let Some(o) = &a.effects.object {
                    assert!(looks.objects.contains_key(&o.kind), "{class}: {}", o.kind);
                    assert!(o.duration > 0.0, "{class}: {}", o.kind);
                    planted += 1;
                }
            }
        }
        // The warrior's banner and the shaman's totem (the ability sweep saw neither).
        assert!(planted >= 2);
    }
}
