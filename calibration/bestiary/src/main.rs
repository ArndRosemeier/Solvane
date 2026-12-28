//! Calibration scene: bestiary creatures (`data/looks/creatures.json`)
//! standing in a row on dry ground, drawn as the game draws mobs
//! (`CreatureModels`, and `fx_bodies` for the grave-wisp's veil and the
//! dust devil's column).
//!
//! `BESTIARY=<id>,<id>,...` (default the creatures of the pockets spec),
//! `BESTIARY_ACT=attack` strikes every 1.6 s, `death` falls at 0.5 s, `cast`, `release` and `aloft` show those clips,
//! `walk` walks in place; `BESTIARY_HOUR` (default 15.5; 21 for dusk),
//! `BESTIARY_YAW`/`BESTIARY_PITCH`/`BESTIARY_DIST` move the camera.
//! `BESTIARY_TOUR=<n>` visits them one by one instead, `n` frames each and
//! each filling the picture (`BESTIARY_DIST` then counts in body sizes):
//! shoot frame `n * k` for the k-th (`verify.py --shots`).
//! `BESTIARY_FILES=<file>.glb,...` (paths from the repository) shows bare
//! models instead, farm and wild animals or one not in the game yet, always
//! as a tour, playing `BESTIARY_CLIP` (default the file's idle).
//!
//! `BESTIARY_ACT=story` films how they move, all in step: stand, walk round a
//! bend, run round another, stop before a foe, fight (blows given and taken),
//! fall. The camera goes along (`BESTIARY_GAP` metres between them). It shows
//! the bodies through the same calls the game makes. `BESTIARY_ACT=deaths`
//! strikes them dead from ahead, behind, the right and the left. See `story.rs`.
//! `BESTIARY_ACT=swim` has them swim, strike and dive in deep water (`swim.rs`).
//! `BESTIARY_ARMS=<level>` puts the weapons in their hands that mobs of that level carry.
mod arms;
mod story;
mod swim;

use engine::prelude::*;
use solvane_game::bodies::{model_extent, moves::Doing, CreatureModels};
use solvane_game::character::load_model;
use solvane_game::element_body::Summons;
use solvane_game::element_mobs::{Now, WildElement};
use solvane_game::encounters::CreatureLooks;
use solvane_game::fx_bodies::{FxBody, Medium};
use std::path::PathBuf;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../game");
const DEFAULT: &str = "canyon_scorpion,giant_scorpion,canyon_drake_hatchling,stone_basilisk,manticore,cyclops_brute,hill_giant,ivory_skeleton,bog_stained_skeleton,sun_bleached_skeleton,goblin_scavenger,forest_sprite,snapping_turtle,grave_wisp,dust_devil";

/// Metres from one creature to the next on a tour.
const TOUR_GAP_M: f32 = 30.0;

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

fn num(key: &str, default: f32) -> f32 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Looks at a model standing at `place` so that it fills the picture.
fn look_at_model(world: &mut World, model: &AnimatedModel, scale: f32, place: Vec3) {
    let (tall, half) = model_extent(model);
    let size = (tall.max(half * 2.0) * scale).max(0.2);
    world.look_orbit(
        place + Vec3::Y * (tall * scale * 0.5),
        size * num("BESTIARY_DIST", 1.5),
        num("BESTIARY_YAW", 0.0),
        num("BESTIARY_PITCH", 8.0),
    );
}

fn ground(world: &mut World, width: f32) -> EngineResult<()> {
    world.set_physical_sky(Some(PhysicalSky::at_hour(num("BESTIARY_HOUR", 15.5))));
    let ground = world.spawn(Shape::box_at(
        (0.0, 0.0, 0.0),
        (width * 2.0 + 40.0, 0.2, 60.0),
        rgb(150, 112, 84),
    )?);
    world.set_place(ground, Place::new(0.0, -0.1, 0.0))
}

/// `BESTIARY_FILES`: bare models, one after the other.
fn show_files(files: &str) -> EngineResult<()> {
    let repo = PathBuf::from(GAME).join("..");
    let models = files
        .split(',')
        .map(|f| Ok(std::sync::Arc::new(load_model(&repo.join(f), &repo)?)))
        .collect::<EngineResult<Vec<_>>>()?;
    let clip = std::env::var("BESTIARY_CLIP").ok();
    let each = num("BESTIARY_TOUR", 8.0).max(1.0) as usize;
    let mut frames = 0usize;
    let place = |i: usize| Vec3::new(i as f32 * TOUR_GAP_M, 0.0, 0.0);
    Engine::run_with_settings("bestiary", Settings::default().vsync(false), move |world, frame| {
        if frame.first {
            ground(world, models.len() as f32 * TOUR_GAP_M)?;
            for (i, m) in models.iter().enumerate() {
                let at = place(i);
                let e = world.spawn_animated_shared(m.clone(), Place::new(at.x, at.y, at.z))?;
                let idle = m.clips.iter().find(|c| c.name.to_lowercase().starts_with("idle"));
                if let Some(name) = clip.as_ref().or(idle.or(m.clips.first()).map(|c| &c.name)) {
                    world.play_animation(e, name)?;
                }
            }
            world.report("creatures", models.len());
        }
        let at = (frames.saturating_sub(1) / each).min(models.len() - 1);
        look_at_model(world, &models[at], 1.0, place(at));
        frames += 1;
        Ok(())
    })
}

fn main() -> EngineResult<()> {
    if let Ok(files) = std::env::var("BESTIARY_FILES") {
        return show_files(&files);
    }
    let root = PathBuf::from(GAME);
    let ids: Vec<String> = std::env::var("BESTIARY")
        .unwrap_or_else(|_| DEFAULT.into())
        .split(',')
        .map(str::to_string)
        .collect();
    let act = std::env::var("BESTIARY_ACT").unwrap_or_default();
    let (yaw, pitch) = (num("BESTIARY_YAW", 0.0), num("BESTIARY_PITCH", 8.0));
    let looks = CreatureLooks::load(&root.join("../data/looks/creatures.json")).map_err(bad)?;
    let models = CreatureModels::load(
        &root.join("assets/creatures"),
        &root.join("../assets"),
        looks,
        &ids,
    )?;
    if act == "story" || act == "deaths" {
        return story::film(models, &ids, act == "deaths");
    }
    if act == "swim" {
        return swim::film(models, &ids);
    }
    // Lay them out by their size, side by side.
    let mut row: Vec<(String, f32)> = vec![];
    let mut x = 0.0;
    for id in &ids {
        let model = models.looks.models_of(id).map_err(bad)?[0].clone();
        let w = (models.models[&model].height_m * 0.6).clamp(0.9, 3.5);
        row.push((model, x + w * 0.5));
        x += w;
    }
    // On a tour nobody stands in a neighbour's picture.
    let tour = num("BESTIARY_TOUR", 0.0) as usize;
    if tour > 0 {
        x = 0.0;
        for (_, at) in &mut row {
            *at = x;
            x += TOUR_GAP_M;
        }
    }
    let width = x;
    let dist = num("BESTIARY_DIST", width * 0.55 + 3.0);
    let mut bodies: Vec<(EntityId, String, Vec3, FxBody, Option<WildElement>)> = vec![];
    let summons = Summons::load(&solvane_base::repo::data().join("looks/summons.json"))?;
    let mut frames = 0usize;
    let settings = Settings::default().vsync(false);
    Engine::run_with_settings("bestiary", settings, move |world, frame| {
        if frame.first {
            ground(world, width)?;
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
                let element = WildElement::of(world, &models.looks.models[model.as_str()], e)?;
                bodies.push((e, model.clone(), at, FxBody::default(), element));
            }
            world.report("creatures", bodies.len());
        }
        for (i, (e, model, at, fx, element)) in bodies.iter_mut().enumerate() {
            let dead = act == "death" && frame.time > 0.5;
            match act.as_str() {
                "attack" if (frame.time % 1.6) < frame.dt => world.anim_trigger(*e, "attack")?,
                "walk" => {
                    world.set_anim_value(*e, "speed", models.models[model.as_str()].walk_mps)?
                }
                _ => world.set_anim_value(*e, "speed", 0.0)?,
            }
            world.set_anim_flag(*e, "dead", dead)?;
            // `cast` draws breath (or holds the weapon high), `release` lets go every
            // two seconds, `aloft` flies.
            if act == "release" && (frame.time % 2.0) < frame.dt {
                world.anim_trigger(*e, "release")?;
            }
            let doing = Doing { casting: act == "cast", aloft: act == "aloft", ..Doing::default() };
            models.show_doing(world, *e, model, doing)?;
            let look = &models.looks.models[model.as_str()];
            fx.update(
                world,
                *e,
                Medium {
                    volumes: &look.volumes,
                    ghost: look.ghost.as_ref(),
                },
                *at,
                0.0,
                look.scale,
                !dead,
                frame.time,
                frame.dt,
                i as u32,
            )?;
            if let Some(element) = element {
                let m = &models.models[model.as_str()];
                let now = Now { feet: *at, yaw_deg: 0.0, height_m: m.height_m, standing: !dead, hit_s: m.hit_s, near: true, dt: frame.dt, seed: i as u32 };
                element.update(world, &summons, *e, &now)?;
            }
        }
        if tour == 0 {
            world.look_orbit(Vec3::new(0.0, 1.2, 0.0), dist, yaw, pitch);
        } else {
            let at = (frames.saturating_sub(1) / tour).min(bodies.len() - 1);
            let (_, model, place, ..) = &bodies[at];
            let m = &models.models[model.as_str()];
            look_at_model(world, &m.model, m.scale, *place);
            frames += 1;
        }
        Ok(())
    })
}
