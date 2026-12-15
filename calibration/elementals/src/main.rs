//! Calibration scene for the procedural summons and the animated earth
//! elemental. Add `earth` to ELEMENTALS to load the stone model.
//! `ELEMENTALS_RULER=1` fixes the framing and adds a 1.8 m post in 30 cm bands.
//! `ELEMENTALS=fire,air,water` (which bodies, right to left from the front),
//! `ELEMENTALS_LEVEL` (caster level, default 1: the size),
//! `ELEMENTALS_YAW` (0: from the front)/`ELEMENTALS_PITCH`/`ELEMENTALS_DIST` move the camera
//! (it drifts slowly round by itself), `ELEMENTALS_HOUR` (default 16).
//! `ELEMENTALS_SYNC=1` locks the camera and feet, then strikes together at
//! 2 s and every 3 s thereafter. Use `ELEMENTALS_FACE` to turn the lineup.
use engine::prelude::*;
use solvane_game::bodies::CreatureModels;
use solvane_game::element_body::{Drive, EarthFx, ElementBody, Summons};
use solvane_game::encounters::CreatureLooks;
use solvane_game::fx_bodies::FxBody;
use std::path::PathBuf;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../game");

fn main() -> EngineResult<()> {
    let root = PathBuf::from(GAME);
    let summons = Summons::load(&root.join("../data/looks/summons.json"))?;
    let mut arrival = if std::env::var("ELEMENTALS_ARRIVAL").as_deref() == Ok("1") {
        Some(
            solvane_game::fx::SpellFx::load(&root.join("../data/fx.json"), &root.join("assets/fx"))
                .map_err(EngineError::InvalidValue)?,
        )
    } else {
        None
    };
    let figures: Vec<String> = std::env::var("ELEMENTALS")
        .unwrap_or_else(|_| "fire,air,water".into())
        .split(',')
        .map(str::to_string)
        .collect();
    for f in &figures {
        if f != "earth" && !summons.bodies.contains_key(f) {
            return Err(EngineError::InvalidValue(format!(
                "no body {f} in summons.json"
            )));
        }
    }
    let earth = if figures.iter().any(|f| f == "earth") {
        let looks = CreatureLooks::load(&root.join("../data/looks/creatures.json"))
            .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
        let models = CreatureModels::load(
            &root.join("assets/creatures"),
            &root.join("../assets"),
            looks,
            &["earth_elemental".into()],
        )?;
        let id = models
            .looks
            .models_of("earth_elemental")
            .map_err(|e| EngineError::InvalidValue(e.to_string()))?[0]
            .clone();
        Some((models, id))
    } else {
        None
    };
    let num = |k: &str, d: f32| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let sync = num("ELEMENTALS_SYNC", 0.) > 0.;
    let face = num("ELEMENTALS_FACE", 0.);
    let level = num("ELEMENTALS_LEVEL", 1.0) as u32;
    let ruler = num("ELEMENTALS_RULER", 0.) > 0.;
    let height = summons.elemental_height_m.at(level);
    // Keep the ruler and camera independent of caster level for comparisons.
    let size = if ruler { 1.0 } else { height * 0.5 };
    let spacing = 3.4 * size;
    let width = spacing * (figures.len() as f32 - 1.0);
    let (yaw, pitch, hour) = (
        num("ELEMENTALS_YAW", -12.0),
        num("ELEMENTALS_PITCH", 9.0),
        num("ELEMENTALS_HOUR", 16.0),
    );
    let dist = num("ELEMENTALS_DIST", width * 0.75 + 5.0 * size);
    let mut bodies: Vec<ElementBody> = figures.iter().map(|_| ElementBody::default()).collect();

    let mut stone: Vec<Option<(EntityId, FxBody, EarthFx)>> =
        figures.iter().map(|_| None).collect();
    let settings = Settings::default().vsync(false);
    Engine::run_with_settings("elementals", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            let ground = world.spawn(Shape::box_at(
                (0.0, 0.0, 0.0),
                (width + 80.0, 0.2, 80.0),
                rgb(84, 104, 52),
            )?);
            world.set_place(ground, Place::new(0.0, -0.1, 0.0))?;
            if ruler {
                for j in 0..6 {
                    let color = if j % 2 == 0 {
                        rgb(52, 48, 41)
                    } else {
                        rgb(239, 223, 185)
                    };
                    let band =
                        world.spawn(Shape::box_at((0., 0.15, 0.), (0.12, 0.3, 0.12), color)?);
                    world.set_place(band, Place::new(width * 0.5 + 1.48, j as f32 * 0.3, 0.))?;
                }
            }
            // Something to see through them: stones and posts behind.
            for i in 0..9 {
                let x = (i as f32 - 4.0) * 2.1 * size;
                let h = 0.6 + 0.5 * ((i * 7 % 5) as f32);
                let post = world.spawn(Shape::box_at(
                    (0.0, h * 0.5, 0.0),
                    (0.35, h, 0.35),
                    [rgb(120, 110, 96), rgb(150, 70, 50), rgb(70, 90, 140)][i % 3],
                )?);
                world.set_place(
                    post,
                    Place::new(x, 0.0, 4.5 * size).with_yaw_deg(i as f32 * 17.0),
                )?;
            }
        }
        let t = frame.time;
        let dt = frame.dt;
        for (i, f) in figures.iter().enumerate() {
            let home = Vec3::new(i as f32 * spacing - width * 0.5, 0.0, 0.0);
            // Rest 3 s, then glide out and back along a slow, uneven path.
            let glide_t = if sync { 0. } else { (t - 3.).max(0.) };
            let k = glide_t * 0.21 + i as f32 * 1.3;
            let ease = engine::rng::smoothstep(0., 1.4, glide_t);
            let glide = Vec3::new((k * 1.7).sin() * 0.9, 0.0, k.sin() * 1.6) * size * ease;
            // Only the procedural bodies float. The stone rig strikes from rest.
            let feet = if f == "earth" { home } else { home + glide };
            let (next, period) = if sync {
                (2., 3.)
            } else {
                (4.5 + i as f32 * 0.8, 2.9 + i as f32 * 0.45)
            };
            let phase = (t - next) % period;
            let yaw_deg = 180.0 + face + (k * 0.9).sin() * 12.0 * ease;
            let seed = 11 + i as u32 * 7;
            if frame.first {
                if let Some(spells) = &mut arrival {
                    let started =
                        spells.arrival(world, &format!("{f}_elemental"), feet, height, seed);
                    world.check(format!("{f} arrives"), started);
                }
            }
            if f == "earth" {
                let (models, id) = earth.as_ref().expect("loaded the stone summon");
                let model = &models.models[id];
                let scale = summons.scale_at(level, true, model.height_m);
                let at = if arrival.is_some() {
                    EarthFx::emerge(feet, height, t)
                } else {
                    feet
                };
                let place = Place::new(at.x, at.y, at.z)
                    .with_yaw_deg(yaw_deg)
                    .with_scale(model.scale * scale);
                if stone[i].is_none() {
                    let e = world.spawn_animated_shared(model.model.clone(), place)?;
                    world.set_anim_graph(e, models.graph(id))?;
                    stone[i] = Some((e, FxBody::default(), EarthFx::default()));
                }
                let (e, fx, grit) = stone[i].as_mut().unwrap();
                world.set_place(*e, place)?;
                if t >= next && phase < dt {
                    world.anim_trigger(*e, "attack")?;
                }
                let contact = t >= next && phase >= model.hit_s && phase - model.hit_s < dt;
                grit.update(world, &summons.earth, feet, height, contact, dt)?;
                fx.update(
                    world,
                    *e,
                    models.looks.volumes_of("earth_elemental", id),
                    feet,
                    yaw_deg,
                    models.looks.models[id].scale * scale,
                    true,
                    t,
                    dt,
                    seed,
                )?;
                continue;
            }
            let hit_s = 0.45;
            let strike_s = (t >= next && phase < 2.2 * hit_s).then_some(phase);
            bodies[i].update(
                world,
                &summons.bodies[f],
                &Drive {
                    feet,
                    yaw_deg,
                    size: summons.scale_at(level, true, summons.bodies[f].height_m),
                    alive: true,
                    strike_s,
                    hit_s,
                    time: t,
                    dt,
                    seed,
                },
            )?;
        }
        if arrival.is_some() && t > 1.8 {
            world.check("summon timelines retired", world.fx_player().playing() == 0);
        }
        let target = Vec3::new(0.0, num("ELEMENTALS_LOOK_Y", 1.1) * size, 0.0);
        // Orbit yaw 270 puts the eye on -Z, in front of the bodies (they face -Z).
        world.look_orbit(
            target,
            dist,
            270.0 + yaw + if sync { 0. } else { t * 2.0 },
            pitch,
        );
        world.check(
            "the bodies are drawn",
            bodies
                .iter()
                .zip(&stone)
                .all(|(b, e)| e.is_some() || b.pose().is_some())
                || t < 0.1,
        );
        Ok(())
    })
}
