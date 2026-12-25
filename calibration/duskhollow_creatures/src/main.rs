//! Study scene for issue #375: Duskhollow Keep's courtyard creatures at
//! player distance, at night in rain and torchlight, drawn as the game
//! draws mobs (`CreatureModels`, `FxBody`).
//!
//! The view is a player's: the camera stands behind and above where a
//! player with a torch would stand, looking into a gateway. On the left
//! pier (screen left; +x is the screen's left here) a gargoyle waits as a statue (its clip stopped, tinted like the
//! pier's stone, no eyes lit); a second gargoyle has woken in front of the
//! right pier (its idle plays, its eyes burn: a glow and a small lamp on
//! the head bone). Bog-stained men-at-arms
//! patrol between the piers, one keeps watch.
//!
//! `STUDY_DIST` metres from the player to the piers (default 14),
//! `STUDY_TORCH` 0 leaves the player's torch out (braziers only),
//! `STUDY_RAIN` 0..1 (default 0.9), `STUDY_HOUR` (default 1.5),
//! `STUDY_STATUE` the statue's model (default `creature_slate_gargoyle`),
//! `STUDY_GUARD` the men-at-arms' model (default `creature_risen_skeleton_bog`).
use engine::prelude::*;
use solvane_game::bodies::CreatureModels;
use solvane_game::encounters::CreatureLooks;
use solvane_game::fx_bodies::{FxBody, VolumeLook};
use std::path::PathBuf;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../game");
/// The woken gargoyle's eyes: one small glow just ahead of the head joint.
const EYES: &str = r#"[{"look": "glow", "bone": "head", "at": [0, 0.06, 0.13], "radius": 0.06,
  "color": [255, 128, 48], "density": 2.0, "heat": 30.0, "flow": [0, 0.1, 0]}]"#;

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

fn num(k: &str, d: f32) -> f32 {
    std::env::var(k)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(d)
}

struct Mob {
    id: EntityId,
    model: String,
    at: Vec3,
    yaw: f32,
    role: Role,
    fx: FxBody,
    /// The woken gargoyle's eye light: a small lamp riding its head bone.
    lamp: Option<LampId>,
}

#[derive(PartialEq)]
enum Role {
    Statue,
    Woken,
    Patrol(f32),
    Watch,
}

fn main() -> EngineResult<()> {
    let root = PathBuf::from(GAME);
    let d = num("STUDY_DIST", 14.0);
    let torch = num("STUDY_TORCH", 1.0) > 0.5;
    let rain = num("STUDY_RAIN", 0.9);
    let hour = num("STUDY_HOUR", 1.5);
    let statue = std::env::var("STUDY_STATUE").unwrap_or("creature_slate_gargoyle".into());
    let guard = std::env::var("STUDY_GUARD").unwrap_or("creature_risen_skeleton_bog".into());
    let eyes: Vec<VolumeLook> = serde_json::from_str(EYES).map_err(bad)?;
    let looks = CreatureLooks::load(&root.join("../data/looks/creatures.json")).map_err(bad)?;
    let ids = vec!["stone_gargoyle".to_string(), "vane_man_at_arms".to_string()];
    let models = CreatureModels::load(
        &root.join("assets/creatures"),
        &root.join("../assets"),
        looks,
        &ids,
    )?;
    for m in [&statue, &guard] {
        if !models.models.contains_key(m.as_str()) {
            return Err(bad(format!(
                "{m} is not a model of stone_gargoyle or vane_man_at_arms"
            )));
        }
    }
    let mut mobs: Vec<Mob> = vec![];
    let settings = Settings::default().vsync(false);
    Engine::run_with_settings("duskhollow creatures", settings, move |world, frame| {
        let stone = rgb(74, 74, 70);
        if frame.first {
            let weather = SkyWeather {
                cover: 1.0,
                density: 0.9,
                dark: 0.8,
                sun: 0.0,
                fog: 0.2,
                rain,
            };
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour).with_weather(weather)));
            world.set_wetness(Some(rain.min(1.0)))?;
            // Cobbles, the gatehouse wall with its dark gateway, two piers.
            let ground = world.spawn(Shape::box_at(
                (0.0, 0.0, 0.0),
                (60.0, 0.2, 90.0),
                rgb(58, 56, 52),
            )?);
            world.set_place(ground, Place::new(0.0, -0.1, d))?;
            for x in [-7.5f32, 7.5] {
                let wall = world.spawn(Shape::box_at((0.0, 0.0, 0.0), (11.0, 7.0, 1.6), stone)?);
                world.set_place(wall, Place::new(x, 3.5, d + 4.0))?;
            }
            // A dark inner court behind the gateway, so nothing stands against the sky.
            let back = world.spawn(Shape::box_at((0.0, 0.0, 0.0), (30.0, 9.0, 1.0), stone)?);
            world.set_place(back, Place::new(0.0, 4.5, d + 14.0))?;
            let lintel = world.spawn(Shape::box_at((0.0, 0.0, 0.0), (4.0, 2.0, 1.6), stone)?);
            world.set_place(lintel, Place::new(0.0, 6.0, d + 4.0))?;
            for x in [-3.2f32, 3.2] {
                let pier = world.spawn(Shape::box_at((0.0, 0.0, 0.0), (1.4, 2.4, 1.4), stone)?);
                world.set_place(pier, Place::new(x, 1.2, d))?;
                // A brazier's fire in front of each pier.
                world.add_lamp(Lamp::fire(Vec3::new(x * 1.3, 1.1, d - 1.2)))?;
                let bowl = world.spawn(Shape::cylinder(
                    (0.0, 0.0, 0.0),
                    Vec3::Y,
                    0.35,
                    0.9,
                    10,
                    rgb(40, 34, 30),
                )?);
                world.set_place(bowl, Place::new(x * 1.3, 0.45, d - 1.2))?;
            }
            if torch {
                // The player's torch, at hand height a step ahead of the camera.
                world.add_lamp(Lamp::fire(Vec3::new(0.45, 1.45, 0.4)).flicker(0.3))?;
            }
            let mut add = |world: &mut World,
                           model: &str,
                           at: Vec3,
                           yaw: f32,
                           role: Role|
             -> EngineResult<()> {
                let m = &models.models[model];
                let mut place = Place::new(at.x, at.y, at.z)
                    .with_yaw_deg(yaw)
                    .with_scale(m.scale);
                if role == Role::Statue {
                    place = place.with_tint(rgb(150, 150, 146));
                }
                let id = world.spawn_animated_shared(m.model.clone(), place)?;
                world.set_anim_graph(id, models.graph(model))?;
                mobs.push(Mob {
                    id,
                    model: model.to_string(),
                    at,
                    yaw,
                    role,
                    fx: FxBody::default(),
                    lamp: None,
                });
                Ok(())
            };
            add(world, &statue, Vec3::new(3.2, 2.4, d), 180.0, Role::Statue)?;
            add(
                world,
                &statue,
                Vec3::new(-3.6, 0.0, d - 2.2),
                160.0,
                Role::Woken,
            )?;
            add(
                world,
                &guard,
                Vec3::new(0.0, 0.0, d + 1.6),
                90.0,
                Role::Patrol(0.0),
            )?;
            add(
                world,
                &guard,
                Vec3::new(0.0, 0.0, d + 2.6),
                -90.0,
                Role::Patrol(0.5),
            )?;
            add(
                world,
                &guard,
                Vec3::new(1.6, 0.0, d - 1.0),
                200.0,
                Role::Watch,
            )?;
            world.report("mobs", mobs.len());
        }
        for (i, mob) in mobs.iter_mut().enumerate() {
            let m = &models.models[mob.model.as_str()];
            match mob.role {
                Role::Statue => {
                    world.set_anim_value(mob.id, "speed", 0.0)?;
                    if frame.time > 0.2 {
                        world.set_animation_speed(mob.id, 0.0)?;
                    }
                }
                Role::Woken | Role::Watch => world.set_anim_value(mob.id, "speed", 0.0)?,
                Role::Patrol(phase) => {
                    // Back and forth across the gateway, 2.4 m each way.
                    let span = 2.4;
                    let period = 2.0 * span / m.walk_mps;
                    let t = (frame.time / period + phase).fract();
                    let (x, yaw) = if t < 0.5 {
                        (-span * 0.5 + span * 2.0 * t, 90.0)
                    } else {
                        (span * 0.5 - span * 2.0 * (t - 0.5), -90.0)
                    };
                    mob.at.x = x;
                    mob.yaw = yaw;
                    world.set_place(
                        mob.id,
                        Place::new(x, 0.0, mob.at.z)
                            .with_yaw_deg(yaw)
                            .with_scale(m.scale),
                    )?;
                    world.set_anim_value(mob.id, "speed", m.walk_mps)?;
                }
            }
            if mob.role == Role::Woken {
                // The eyes light the snout and brow from 12 cm ahead of the head joint.
                let head = world.bone_transform(mob.id, "head")?;
                let eye = head.transform_point3(Vec3::ZERO)
                    + Place::new(0.0, 0.0, 0.0)
                        .with_yaw_deg(mob.yaw)
                        .to_matrix()
                        .transform_vector3(Vec3::new(0.0, 0.1, 0.22));
                match mob.lamp {
                    Some(l) => world.set_lamp_position(l, eye)?,
                    None => {
                        mob.lamp =
                            Some(world.add_lamp(Lamp::point(eye, rgb(255, 110, 40), 0.5, 0.7))?)
                    }
                }
                mob.fx.update(
                    world, mob.id, solvane_game::fx_bodies::Medium { volumes: &eyes, ghost: None }, mob.at, mob.yaw, m.scale, true, frame.time, frame.dt,
                    i as u32,
                )?;
            }
        }
        world.look_first_person(Vec3::new(0.0, 2.4, -3.2), 0.0, -4.0);
        world.report("distance_m", d);
        Ok(())
    })
}
