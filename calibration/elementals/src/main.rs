//! Calibration scene: the fire, air and water summons, bodies of their
//! element (`solvane_game::element_body`, looks in
//! `data/looks/summons.json`), on grass in afternoon light. Each rises,
//! waits, glides to and fro and strikes now and then, as a pet does in a
//! fight; nothing loops.
//!
//! `ELEMENTALS=fire,air,water` (which bodies, right to left from the front),
//! `ELEMENTALS_LEVEL` (caster level, default 1: the size),
//! `ELEMENTALS_YAW` (0: from the front)/`ELEMENTALS_PITCH`/`ELEMENTALS_DIST` move the camera
//! (it drifts slowly round by itself), `ELEMENTALS_HOUR` (default 16).
//! `ELEMENTALS_SYNC=1` locks the camera and feet, then strikes together at
//! 2 s and every 3 s thereafter. Use `ELEMENTALS_FACE` to turn the lineup.
use engine::prelude::*;
use solvane_game::element_body::{Drive, ElementBody, Summons};
use std::path::PathBuf;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../game");

fn main() -> EngineResult<()> {
    let root = PathBuf::from(GAME);
    let summons = Summons::load(&root.join("../data/looks/summons.json"))?;
    let figures: Vec<String> = std::env::var("ELEMENTALS")
        .unwrap_or_else(|_| "fire,air,water".into())
        .split(',')
        .map(str::to_string)
        .collect();
    for f in &figures {
        if !summons.bodies.contains_key(f) {
            return Err(EngineError::InvalidValue(format!(
                "no body {f} in summons.json"
            )));
        }
    }
    let num = |k: &str, d: f32| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let sync = num("ELEMENTALS_SYNC", 0.) > 0.;
    let face = num("ELEMENTALS_FACE", 0.);
    let level = num("ELEMENTALS_LEVEL", 1.0) as u32;
    let size = summons.size.at(level);
    let spacing = 3.4 * size;
    let width = spacing * (figures.len() as f32 - 1.0);
    let (yaw, pitch, hour) = (
        num("ELEMENTALS_YAW", -12.0),
        num("ELEMENTALS_PITCH", 9.0),
        num("ELEMENTALS_HOUR", 16.0),
    );
    let dist = num("ELEMENTALS_DIST", width * 0.75 + 5.0 * size);
    let mut bodies: Vec<ElementBody> = figures.iter().map(|_| ElementBody::default()).collect();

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
            let feet = home + glide;
            let (next, period) = if sync {
                (2., 3.)
            } else {
                (4.5 + i as f32 * 0.8, 2.9 + i as f32 * 0.45)
            };
            let phase = (t - next) % period;
            let hit_s = 0.45;
            let strike_s = (t >= next && phase < 2.2 * hit_s).then_some(phase);
            bodies[i].update(
                world,
                &summons.bodies[f],
                &Drive {
                    feet,
                    yaw_deg: 180.0 + face + (k * 0.9).sin() * 12.0 * ease,
                    size,
                    alive: true,
                    strike_s,
                    hit_s,
                    time: t,
                    dt,
                    seed: 11 + i as u32 * 7,
                },
            )?;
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
            bodies.iter().all(|b| b.pose().is_some()) || t < 0.1,
        );
        Ok(())
    })
}
