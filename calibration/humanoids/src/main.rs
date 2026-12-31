//! Calibration scene: one faction's humanoid mobs (`data/looks/humanoids.json`)
//! standing in a row on a green, as the game dresses them
//! (`game/src/humanoids.rs`), with their weapons in hand.
//!
//! `HUMANOIDS_FACTION=<factions.json id>` (default `cliff_bandits`).
//! `HUMANOIDS_ACT=attack` swings every second; `fight` stands on guard;
//! `death` falls; a camp-life
//! act (`sit`, `talk`, `watch`, ...) plays that act; default stands idle.
//! `HUMANOIDS_HOUR=<0..24>` sets the time of day (what burns shows at night);
//! `HUMANOIDS_SPEED=<m/s>` has them walk or run on the spot.
//! `HUMANOIDS_VIEW=close` goes near the first three; `walk` goes along the
//! row, three to a picture, first before them and then behind (a new
//! picture every 10 frames: `ENGINE_VERIFY_SHOTS=10,20,30,...`).
use engine::prelude::*;
use solvane_game::bodies::CreatureModels;
use solvane_game::encounters::CreatureLooks;
use solvane_game::fx_bodies::{FxBody, Medium, VolumeLook};
use solvane_game::items_look::ItemLooks;
use solvane_game::humanoids::{dress_faction, HumanoidSpec};
use solvane_rules::world_rules::LifeAct;
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::path::PathBuf;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../game");

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

fn main() -> EngineResult<()> {
    let root = PathBuf::from(GAME);
    let faction = std::env::var("HUMANOIDS_FACTION").unwrap_or_else(|_| "cliff_bandits".into());
    let act = std::env::var("HUMANOIDS_ACT").unwrap_or_default();
    let view = std::env::var("HUMANOIDS_VIEW").unwrap_or_default();
    let (close, walk) = (view == "close", view == "walk");
    let mut frames = 0;
    let num = |k: &str, d: f32| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let pace = num("HUMANOIDS_SPEED", 0.0);
    let (yaw, pitch) = (num("HUMANOIDS_YAW", 90.0), num("HUMANOIDS_PITCH", 6.0));
    let rules: &'static Rules =
        Box::leak(Box::new(Rules::load(root.join("../data")).map_err(bad)?));
    let spec = HumanoidSpec::load(&root.join("../data")).map_err(bad)?;
    let mut looks = CreatureLooks::load(&root.join("../data/looks/creatures.json")).map_err(bad)?;
    spec.register(&mut looks);
    let dressed = dress_faction(&root, rules, &faction).map_err(bad)?;
    let mut models = CreatureModels {
        models: BTreeMap::new(),
        looks,
    };
    let mut extra = vec![];
    let items = ItemLooks::load(root.join("../data/looks/items.json")).map_err(bad)?;
    let mut looks_burning: Vec<(Vec<VolumeLook>, FxBody)> = vec![];
    let hour = num("HUMANOIDS_HOUR", 15.5);
    for (id, l) in dressed {
        let flames = l.flames(&items);
        extra.push((id.clone(), l.face, l.held));
        looks_burning.push((flames, FxBody::default()));
        models.models.insert(id, l.model);
    }
    let mut bodies: Vec<(EntityId, String)> = vec![];
    let n = extra.len();
    let settings = Settings::default().vsync(false);
    Engine::run_with_settings("humanoids", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            let ground = world.spawn(Shape::box_at(
                (0.0, 0.0, 0.0),
                (80.0, 0.2, 80.0),
                rgb(96, 118, 74),
            )?);
            world.set_place(ground, Place::new(0.0, -0.1, 0.0))?;
            let spacing = 1.3;
            for (i, (id, face, held)) in extra.iter().enumerate() {
                let m = &models.models[id];
                let x = (i as f32 - (n as f32 - 1.0) * 0.5) * spacing;
                let e = world.spawn_animated_shared(
                    m.model.clone(),
                    Place::new(x, 0.0, 0.0)
                        .with_yaw_deg(0.0)
                        .with_scale(m.scale),
                )?;
                world.set_anim_graph(e, models.graph(id))?;
                world.set_foot_ik(e, Some(FootIk::default()))?;
                for (k, v) in face {
                    world.set_morph_weight(e, k, *v)?;
                }
                for h in held {
                    for mesh in &h.meshes {
                        let w = world.spawn(mesh.clone());
                        world.attach_to_bone(w, e, &h.bone, h.local)?;
                    }
                }
                world.set_label(e, Label::new(id.clone()).size(13.0).above(m.height_m + 0.3))?;
                bodies.push((e, id.clone()));
            }
            world.report("looks", n);
        }
        for (i, ((e, _), (flames, fx))) in bodies.iter().zip(&mut looks_burning).enumerate() {
            let feet = world.world_transform(*e)?.w_axis.truncate();
            let medium = Medium { volumes: flames, ghost: None };
            fx.update(world, *e, medium, feet, 0.0, 1.0, true, frame.time, frame.dt, i as u32)?;
        }
        for (e, id) in &bodies {
            world.set_anim_value(*e, "speed", pace)?;
            match act.as_str() {
                "fight" => world.set_anim_flag(*e, "fighting", true)?,
                "attack" => {
                    if (frame.time % 1.6) < frame.dt {
                        world.anim_trigger(*e, "attack")?;
                    }
                }
                "death" => world.set_anim_flag(*e, "dead", frame.time > 0.5)?,
                "" => {}
                a => {
                    let act = LifeAct::ALL
                        .iter()
                        .copied()
                        .find(|x| x.id() == a)
                        .ok_or_else(|| bad(format!("unknown act {a}")))?;
                    models.show_act(world, *e, id, act)?;
                }
            }
        }
        let width = n as f32 * 1.3;
        if walk {
            let (at, trios) = (frames / 10, n.div_ceil(3));
            let x0 = -(n as f32 - 1.0) * 0.65 + 1.3 * (1 + 3 * (at % trios)) as f32;
            let turn = if at < trios { yaw } else { yaw + 180.0 };
            world.look_orbit(Vec3::new(x0, 1.0, 0.0), 3.4, turn, pitch);
            frames += 1;
        } else if close {
            let x0 = -(n as f32 - 1.0) * 0.65 + 1.3;
            world.look_orbit(Vec3::new(x0, 1.1, 0.0), 4.2, yaw + 15.0, pitch);
        } else {
            world.look_orbit(Vec3::new(0.0, 1.0, 0.0), width * 0.5 + 2.0, yaw, pitch);
        }
        Ok(())
    })
}
