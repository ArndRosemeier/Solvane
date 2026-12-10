//! Calibration scene: bestiary creatures (`data/looks/creatures.json`)
//! standing in a row on dry ground, drawn as the game draws mobs
//! (`CreatureModels`, and `fx_bodies` for the grave-wisp's veil and the
//! dust devil's column).
//!
//! `BESTIARY=<id>,<id>,...` (default the creatures of the pockets spec),
//! `BESTIARY_ACT=attack` strikes every 1.6 s, `death` falls at 0.5 s,
//! `walk` walks in place; `BESTIARY_HOUR` (default 15.5; 21 for dusk),
//! `BESTIARY_YAW`/`BESTIARY_PITCH`/`BESTIARY_DIST` move the camera.
use engine::prelude::*;
use solvane_game::bodies::CreatureModels;
use solvane_game::encounters::CreatureLooks;
use solvane_game::fx_bodies::FxBody;
use std::path::PathBuf;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../game");
const DEFAULT: &str = "canyon_scorpion,giant_scorpion,canyon_drake_hatchling,stone_basilisk,manticore,cyclops_brute,hill_giant,ivory_skeleton,bog_stained_skeleton,sun_bleached_skeleton,goblin_scavenger,forest_sprite,snapping_turtle,grave_wisp,dust_devil";

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

fn main() -> EngineResult<()> {
    let root = PathBuf::from(GAME);
    let ids: Vec<String> = std::env::var("BESTIARY")
        .unwrap_or_else(|_| DEFAULT.into())
        .split(',')
        .map(str::to_string)
        .collect();
    let act = std::env::var("BESTIARY_ACT").unwrap_or_default();
    let num = |k: &str, d: f32| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let (yaw, pitch, hour) = (
        num("BESTIARY_YAW", 0.0),
        num("BESTIARY_PITCH", 8.0),
        num("BESTIARY_HOUR", 15.5),
    );
    let looks = CreatureLooks::load(&root.join("../data/looks/creatures.json")).map_err(bad)?;
    let models = CreatureModels::load(
        &root.join("assets/creatures"),
        &root.join("../assets"),
        looks,
        &ids,
    )?;
    // Lay them out by their size, side by side.
    let mut row: Vec<(String, f32)> = vec![];
    let mut x = 0.0;
    for id in &ids {
        let model = models.looks.models_of(id).map_err(bad)?[0].clone();
        let w = (models.models[&model].height_m * 0.6).clamp(0.9, 3.5);
        row.push((model, x + w * 0.5));
        x += w;
    }
    let width = x;
    let dist = num("BESTIARY_DIST", width * 0.55 + 3.0);
    let mut bodies: Vec<(EntityId, String, Vec3, FxBody)> = vec![];
    let settings = Settings::default().vsync(false);
    Engine::run_with_settings("bestiary", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            let ground = world.spawn(Shape::box_at(
                (0.0, 0.0, 0.0),
                (width + 40.0, 0.2, 60.0),
                rgb(150, 112, 84),
            )?);
            world.set_place(ground, Place::new(0.0, -0.1, 0.0))?;
            for (i, (model, x)) in row.iter().enumerate() {
                let m = &models.models[model];
                let at = Vec3::new(x - width * 0.5, 0.0, 0.0);
                let e = world.spawn_animated_shared(
                    m.model.clone(),
                    Place::new(at.x, at.y, at.z)
                        .with_yaw_deg(0.0)
                        .with_scale(m.scale),
                )?;
                world.set_anim_graph(e, models.graph(model))?;
                world.set_label(
                    e,
                    Label::new(ids[i].clone())
                        .size(13.0)
                        .above(m.height_m + 0.3),
                )?;
                bodies.push((e, model.clone(), at, FxBody::default()));
            }
            world.report("creatures", bodies.len());
        }
        for (i, (e, model, at, fx)) in bodies.iter_mut().enumerate() {
            let dead = act == "death" && frame.time > 0.5;
            match act.as_str() {
                "attack" if (frame.time % 1.6) < frame.dt => world.anim_trigger(*e, "attack")?,
                "walk" => {
                    world.set_anim_value(*e, "speed", models.models[model.as_str()].walk_mps)?
                }
                _ => world.set_anim_value(*e, "speed", 0.0)?,
            }
            world.set_anim_flag(*e, "dead", dead)?;
            let look = &models.looks.models[model.as_str()];
            fx.update(
                world,
                *e,
                &look.volumes,
                *at,
                0.0,
                look.scale,
                !dead,
                frame.time,
                frame.dt,
                i as u32,
            )?;
        }
        world.look_orbit(Vec3::new(0.0, 1.2, 0.0), dist, yaw, pitch);
        Ok(())
    })
}
