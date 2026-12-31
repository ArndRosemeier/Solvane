//! What the players see of nests, egg sacs, graves and loose walls (`host_nests.rs`) beyond
//! their bodies: the dust and the shaking before something comes out, and a body for one that
//! fills its place.

use crate::fx::{Bodies, SpellFx};
use crate::host::crew::CrewWord;
use crate::host::{Event, Host};
use engine::prelude::*;
use engine::settlement::solids::SolidBox;
use solvane_rules::UnitId;
use std::collections::BTreeMap;

/// The bodies of those that stand in the way.
#[derive(Default)]
pub struct NestWalls(BTreeMap<UnitId, ColliderBox>);

impl NestWalls {
    /// Once a frame, before the players walk.
    pub fn update(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        let now: BTreeMap<UnitId, SolidBox> = host.nest_walls().collect();
        self.0.retain(|unit, body| {
            let stands = now.contains_key(unit);
            if !stands {
                world.remove_collider_box(*body);
            }
            stands
        });
        for (unit, b) in now {
            if !self.0.contains_key(&unit) {
                let [x, y, z] = b.center.map(|m| m as f32);
                let at = Place::new(x, y, z).with_yaw_deg(b.yaw_deg as f32);
                self.0.insert(unit, world.add_collider_box(at, Vec3::from_array(b.half.map(|m| m as f32)))?);
            }
        }
        Ok(())
    }
}

/// It shakes while it stirs, and dust comes off it.
pub fn show(world: &mut World, e: &Event, host: &Host, bodies: &Bodies, fx: &mut SpellFx) -> EngineResult<()> {
    let Event::CrewSays { by, word } = e else { return Ok(()) };
    if *word == CrewWord::GetsUp {
        // Whoever comes up throws off what lay on it: the thing itself is gone by now.
        let lay = host.mob(*by).and_then(|m| host.camps()[m.camp].mobs.first());
        if let Some((thing, body)) = lay.zip(bodies.get(*by)) {
            fx.source(world, &thing.creature, true, body);
        }
        return Ok(());
    }
    let opens = match word {
        CrewWord::Stirs | CrewWord::Strains => false,
        CrewWord::Hatches => true,
        _ => return Ok(()),
    };
    let Some((m, body)) = host.mob(*by).filter(|m| m.source).zip(bodies.get(*by)) else { return Ok(()) };
    if !opens {
        world.anim_trigger(body.entity, "attack")?;
    }
    fx.source(world, &m.creature, opens, body);
    Ok(())
}
