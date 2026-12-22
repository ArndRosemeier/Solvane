//! Things an ability plants in the world for a while (`Effects::object`):
//! a war banner, a thunder totem. The ability's data names the kind and how
//! long it stands; `data/looks/objects.json` gives each kind its model and
//! where it stands beside the one who plants it. The models are read before
//! play; planting one only places parts already prepared.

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
}

impl ObjectLooks {
    pub fn load(path: &Path) -> Result<Self, String> {
        crate::data_file::read_json(path)
    }
}

struct Planted {
    parts: Vec<EntityId>,
    until: f32,
}

/// The models of every kind, and what stands now.
pub struct Objects {
    looks: ObjectLooks,
    models: BTreeMap<String, Vec<PreparedMesh>>,
    planted: Vec<Planted>,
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
        Ok(Self {
            looks,
            models,
            planted: Vec::new(),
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
        let FightEvent::Used {
            unit,
            ability,
            target,
            ..
        } = event
        else {
            return Ok(());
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
        let mut spawned = Vec::with_capacity(parts.len());
        for part in parts {
            let e = world.spawn_prepared(part.clone());
            world.set_place(e, place)?;
            spawned.push(e);
        }
        self.planted.push(Planted {
            parts: spawned,
            until: now + object.duration,
        });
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
        self.planted.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::Rules;
    use std::path::PathBuf;

    #[test]
    fn every_planted_object_has_a_model_and_the_banner_and_totem_are_planted() {
        let game = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let looks = ObjectLooks::load(&game.join("../data/looks/objects.json")).unwrap();
        for (kind, look) in &looks.objects {
            let file = game.join("assets/props").join(&look.file);
            assert!(file.is_file(), "{kind}: {} is missing", file.display());
            assert!(look.scale > 0.0, "{kind}");
        }
        let rules = Rules::load(game.join("../data")).unwrap();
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
