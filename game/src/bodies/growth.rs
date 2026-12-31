//! What has grown on a creature that lay still for a hundred years: trees and bushes that
//! hang on one of its bones and go where it goes (`looks/creatures.json`, `grows`). They
//! are Engine's own plants, grown on a background thread the first time such a body is seen.

use crate::held::{place_of, rest, Shelf};
use engine::mesh::PreparedMesh;
use engine::prelude::*;
use engine::vegetation::{fern_model, shrub_model, tree_model};
use serde::Deserialize;

/// The plants on a body.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    /// The bone they stand on.
    pub bone: String,
    pub plants: Vec<Plant>,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Plant {
    pub what: What,
    /// Which one of its kind.
    #[serde(default)]
    pub variant: u32,
    /// Its foot (m) on the model as it was made, before any scale.
    pub at: [f32; 3],
    /// How tall it is there (m).
    pub tall_m: f32,
    #[serde(default)]
    pub yaw_deg: f32,
    /// How far it leans to its own front (degrees).
    #[serde(default)]
    pub lean_deg: f32,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum What {
    StonePine,
    Olive,
    Shrub,
    Fern,
}

/// One plant as it was grown, with its height (m).
type Grown = (PreparedMesh, f32);

/// The plants that grow on bodies, each kind grown once.
#[derive(Default)]
pub struct Growths {
    shelf: Shelf<(What, u32), Grown>,
}

impl Growths {
    /// Sets the plants of `growth` on `body` as soon as they are grown, and adds them to
    /// `held`, which goes with the body. `growing` is true until they stand.
    pub fn grow(&mut self, world: &mut World, body: EntityId, model: &AnimatedModel, growth: &Growth, growing: &mut bool, held: &mut Vec<EntityId>) -> EngineResult<()> {
        if !*growing {
            return Ok(());
        }
        let mut here = true;
        for p in &growth.plants {
            let key = (p.what, p.variant);
            here &= self.shelf.settled(&key, move || grown(key).map_err(|e| e.to_string()))?;
        }
        if !here {
            return Ok(());
        }
        *growing = false;
        let bone = rest(model, &growth.bone).ok_or_else(|| EngineError::InvalidValue(format!("plants grow on the bone {}, which the body lacks", growth.bone)))?;
        for p in &growth.plants {
            let Some(plant) = self.shelf.get(&(p.what, p.variant)) else { continue };
            let e = world.spawn_prepared(plant.0.clone());
            world.attach_to_bone(e, body, &growth.bone, place_of(bone.inverse() * p.stands(plant.1)))?;
            world.set_passable(e, true)?;
            held.push(e);
        }
        Ok(())
    }
}

impl Plant {
    /// Where it stands on the model, if it is `height` m tall as it was grown.
    fn stands(&self, height: f32) -> Mat4 {
        let turn = Quat::from_rotation_y(self.yaw_deg.to_radians()) * Quat::from_rotation_x(self.lean_deg.to_radians());
        Mat4::from_scale_rotation_translation(Vec3::splat(self.tall_m / height), turn, Vec3::from_array(self.at))
    }
}

/// Not the finest leaves: a plant on a back is small, and a body is soon past.
fn grown((what, variant): (What, u32)) -> EngineResult<Grown> {
    let m = match what {
        What::StonePine => tree_model(TreeSpecies::StonePine, variant),
        What::Olive => tree_model(TreeSpecies::Olive, variant),
        What::Shrub => shrub_model(variant),
        What::Fern => fern_model(variant),
    }?;
    Ok((m.mid.prepare(), m.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plant_keeps_its_foot_and_gets_its_height() {
        let p = Plant { what: What::StonePine, variant: 0, at: [1., 5., -1.], tall_m: 4., yaw_deg: 70., lean_deg: 0. };
        let stands = p.stands(16.);
        assert!(stands.transform_point3(Vec3::ZERO).abs_diff_eq(Vec3::new(1., 5., -1.), 1e-4));
        assert!(stands.transform_point3(Vec3::Y * 16.).abs_diff_eq(Vec3::new(1., 9., -1.), 1e-4));
    }
}
