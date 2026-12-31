//! The light of a rite (`host_nests/rite.rs`): a green column that climbs out of the bowl as the
//! song goes on, to the roof or into the clouds. How high it stands is how far they are.

use crate::dungeon::rite_light;
use crate::host::Host;
use engine::prelude::*;
use solvane_rules::UnitId;
use std::collections::BTreeMap;

/// The drawn height follows the song with this lag (s).
const FOLLOWS_S: f32 = 1.6;
/// Lower than this share of its height nothing is drawn.
const GONE: f32 = 0.01;
const LIGHT: [u8; 3] = [96, 255, 168];

struct Column {
    body: EntityId,
    lamp: LampId,
    at: Vec3,
    height_m: f32,
    /// How much of it one sees now.
    stands: f32,
}

/// The lights that stand now.
#[derive(Default)]
pub struct RiteLights {
    columns: BTreeMap<UnitId, Column>,
    material: Option<CustomMaterialId>,
}

impl RiteLights {
    /// Once a frame.
    pub fn update(&mut self, world: &mut World, host: &Host, dt: f32) -> EngineResult<()> {
        let now: Vec<(UnitId, Vec3, f32, f32)> = host.rites().map(|(u, at, sung, high)| (u, Vec3::from_array(at), sung, high)).collect();
        self.show(world, &now, dt)
    }

    /// `now`: whose light, where, how much of the rite is sung, how high it is at the end.
    pub fn show(&mut self, world: &mut World, now: &[(UnitId, Vec3, f32, f32)], dt: f32) -> EngineResult<()> {
        for &(unit, at, _, height_m) in now {
            if !self.columns.contains_key(&unit) {
                let column = self.stand(world, at, height_m)?;
                self.columns.insert(unit, column);
            }
        }
        let share = 1.0 - (-dt / FOLLOWS_S).exp();
        let mut gone = vec![];
        for (unit, c) in &mut self.columns {
            let sung = now.iter().find(|n| n.0 == *unit).map_or(0.0, |n| n.2);
            c.stands += (sung - c.stands) * share;
            if sung == 0.0 && c.stands < GONE {
                world.despawn(c.body);
                world.remove_lamp(c.lamp);
                gone.push(*unit);
                continue;
            }
            world.set_place(c.body, column_at(c.at, c.height_m, c.stands))?;
            world.set_lamp(c.lamp, lamp_at(c.at, c.height_m, c.stands))?;
        }
        gone.iter().for_each(|u| drop(self.columns.remove(u)));
        Ok(())
    }

    fn stand(&mut self, world: &mut World, at: Vec3, height_m: f32) -> EngineResult<Column> {
        let material = match self.material {
            Some(m) => m,
            None => *self.material.insert(world.add_material(rite_light::material())?),
        };
        let body = world.place(rite_light::column()?, column_at(at, height_m, GONE))?;
        world.set_custom_material(body, material)?;
        world.set_casts_shadow(body, false)?;
        let lamp = world.add_lamp(lamp_at(at, height_m, GONE))?;
        Ok(Column { body, lamp, at, height_m, stands: GONE })
    }
}

/// Thin while it climbs, as wide as the bowl when it is done.
fn column_at(at: Vec3, height_m: f32, stands: f32) -> Place {
    let wide = 0.35 + 0.65 * stands;
    Place::new(at.x, at.y + rite_light::FROM_M, at.z).with_stretch(Vec3::new(wide, height_m * stands.max(GONE) / rite_light::DRAWN_M, wide))
}

fn lamp_at(at: Vec3, height_m: f32, stands: f32) -> Lamp {
    let up = rite_light::FROM_M + 0.6 + (height_m * stands * 0.4).min(5.0);
    Lamp::point(at + Vec3::Y * up, rgb(LIGHT[0], LIGHT[1], LIGHT[2]), 1.0 + 9.0 * stands, 8.0 + 14.0 * stands)
}
