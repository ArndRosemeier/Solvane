//! How creatures swim, all in step: on the spot, along, a blow, down after a
//! diver and up again. `BESTIARY_ACT=swim`; the camera stays beside them,
//! half in the water (`BESTIARY_PITCH`, `BESTIARY_YAW`, `BESTIARY_DIST`).
use super::{bad, num};
use engine::prelude::*;
use engine::water::StillWater;
use solvane_game::bodies::{moves::Doing, swims::{Afloat, FEET_UNDER}, CreatureModels};

/// The surface, and the bottom (clear of the world's own ground at 0).
const LEVEL: f32 = 12.0;
const BOTTOM: f32 = 4.0;
const HALF_M: f32 = 30.0;
/// Seconds at which each part begins.
const ALONG: f32 = 0.9;
const BLOW: f32 = 2.1;
const DOWN: f32 = 3.2;
const UP: f32 = 4.4;
const END: f32 = 5.6;

/// Velocity along the way and up (m/s) at `t`.
fn way(t: f32) -> (f32, f32) {
    match t {
        t if (ALONG..BLOW).contains(&t) => (2.5, 0.0),
        t if (DOWN..UP).contains(&t) => (1.5, -2.0),
        t if (UP..END).contains(&t) => (1.5, 2.0),
        _ => (0.0, 0.0),
    }
}

pub fn film(models: CreatureModels, ids: &[String]) -> EngineResult<()> {
    let ids = ids.to_vec();
    let mut row: Vec<(String, f32)> = vec![];
    let mut x = 0.0;
    for id in &ids {
        let model = models.looks.models_of(id).map_err(bad)?[0].clone();
        let w = num("BESTIARY_GAP", (models.models[&model].height_m * 1.3).max(1.6));
        row.push((model, x + w * 0.5));
        x += w;
    }
    let width = x;
    let mut cast: Vec<(EntityId, Vec3, Afloat)> = vec![];
    let mut struck = false;
    Engine::run_with_settings("bestiary", Settings::default().vsync(false), move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(num("BESTIARY_HOUR", 15.5))));
            let size = (HALF_M * 2.0, 0.2, HALF_M * 2.0);
            let bottom = world.spawn(Shape::box_at((0.0, 0.0, 0.0), size, rgb(170, 150, 118))?);
            world.set_place(bottom, Place::new(0.0, BOTTOM - 0.1, 0.0))?;
            let half = Vec2::splat(HALF_M);
            world.add_still_water(StillWater::fill(LEVEL, -half, half, 0.5, |_, _| Some(BOTTOM))?)?;
            for (i, (model, x)) in row.iter().enumerate() {
                let m = &models.models[model];
                let at = Vec3::new(x - width * 0.5, LEVEL - m.height_m * FEET_UNDER, -4.0);
                let e = world.spawn_animated_shared(m.model.clone(), Place::new(at.x, at.y, at.z).with_scale(m.scale))?;
                world.set_anim_graph(e, models.graph(model))?;
                world.set_label(e, Label::new(ids[i].clone()).size(13.0).above(m.height_m + 0.3))?;
                cast.push((e, at, Afloat::default()));
            }
        }
        let (t, dt) = (frame.time, frame.dt);
        let (along, up) = way(t);
        let blow = t >= BLOW && !struck;
        struck |= blow;
        for ((e, at, afloat), (model, _)) in cast.iter_mut().zip(&row) {
            let m = &models.models[model];
            let v = Vec3::new(0.0, up, along);
            *at += v * dt;
            let mps = afloat.follow(v, true, dt);
            world.set_place(*e, Place::new(at.x, at.y, at.z).with_pitch_deg(afloat.pitch_deg()).with_scale(m.scale))?;
            world.set_anim_value(*e, "speed", mps / m.scale)?;
            models.show_doing(world, *e, model, Doing { fighting: true, afloat: true, ..Doing::default() })?;
            if blow {
                world.anim_trigger(*e, "attack")?;
            }
        }
        let z = cast.first().map_or(0.0, |c| c.1.z);
        let middle = Vec3::new(0.0, LEVEL - 0.5 + (cast[0].1.y - (LEVEL - models.models[&row[0].0].height_m * FEET_UNDER)) * 0.5, z);
        world.look_orbit(middle, num("BESTIARY_DIST", width * 0.6 + 2.0), num("BESTIARY_YAW", 50.0), num("BESTIARY_PITCH", 14.0));
        Ok(())
    })
}
