//! What the players see of nests, egg sacs, graves and loose walls (`host_nests.rs`) beyond
//! their bodies: the dust and the shaking before something comes out, and a body for one that
//! fills its place.

use crate::fx::{Bodies, SpellFx};
use crate::host::crew::CrewWord;
use crate::host::{Event, Host};
use engine::local_fog::{LocalFog, LocalFogId};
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

/// The smoke of the censers that burn (host_censers.rs), as wide as it works.
#[derive(Default)]
pub struct SmokePools(BTreeMap<UnitId, LocalFogId>);

impl SmokePools {
    /// Once a frame.
    pub fn update(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        let now: BTreeMap<UnitId, LocalFog> = host.censers().map(|(u, at, s)| (u, smoke_pool(Vec3::from_array(at), s.radius_m))).collect();
        self.0.retain(|unit, fog| {
            let burns = now.contains_key(unit);
            if !burns {
                world.local_fog_mut().remove(*fog);
            }
            burns
        });
        for (unit, fog) in now {
            if !self.0.contains_key(&unit) {
                self.0.insert(unit, world.local_fog_mut().spawn(fog)?);
            }
        }
        Ok(())
    }
}

/// Smoke that lies on the floor to the knee, in a round pool with an edge one can see.
pub fn smoke_pool(at: Vec3, radius_m: f32) -> LocalFog {
    LocalFog::smoke(at + Vec3::Y * 0.1, Vec3::new(radius_m * 2.0, 1.5, radius_m * 2.0))
        .ellipsoid()
        .color(rgb(206, 212, 222))
        .visibility(1.5)
        .falloff(0.5)
        .edge(0.25)
        .patchiness(0.45)
        .patch_size(1.6)
        .wind(Vec3::new(0.12, 0.05, 0.08))
        .seed((at.x * 7.0 + at.z * 13.0).abs() as u32)
}

/// It shakes while it stirs, and dust comes off it.
pub fn show(world: &mut World, e: &Event, host: &Host, bodies: &Bodies, fx: &mut SpellFx) -> EngineResult<()> {
    if let Event::GroundKnocks { at } = e {
        fx.from_below(world, false, Vec3::from_array(*at));
    }
    let Event::CrewSays { by, word } = e else { return Ok(()) };
    if *word == CrewWord::GetsUp {
        // A great beast (`comes_up`) lay in the bare ground, not in a thing.
        if let Some(m) = host.mob(*by).filter(|m| host.camps()[m.camp].crosses) {
            fx.from_below(world, true, Vec3::from_array(m.feet));
            return Ok(());
        }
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
