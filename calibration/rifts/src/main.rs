//! A caster opens rifts onto every plane in turn (data/planes.json), seen
//! from behind the caster as the game's camera sees a cast, with the target
//! standing beyond the rift.
//!
//! `RIFT_PLANE=<plane>` holds one plane open; otherwise each plane shows for
//! 3 s in the table's order (astral first at 0 s). `RIFT_OPACITY` overrides
//! how much of the pocket shows. `RIFT_POWER` (1 to 4,
//! default 2.5) sizes the rift. `RIFT_YAW` turns the camera round the caster
//! (degrees round the caster, `Camera::orbit`; default 258: behind and a little to the side).
use engine::prelude::*;
use solvane_game::fx::{Bodies, Body};
use solvane_game::rifts::Rifts;
use std::collections::BTreeMap;
use std::path::PathBuf;

const CASTER: usize = 1;
const TARGET: usize = 2;
const SHOW_S: f32 = 3.0;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn env_f32(name: &str, default: f32) -> f32 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn main() -> EngineResult<()> {
    let mut rifts =
        Rifts::load(&root().join("data/planes.json")).map_err(EngineError::InvalidValue)?;
    let planes: Vec<String> = match std::env::var("RIFT_PLANE") {
        Ok(p) => vec![p],
        Err(_) => rifts.table.planes.keys().cloned().collect(),
    };
    let power = env_f32("RIFT_POWER", 2.5);
    // RIFT_OPACITY: how much of the pocket an opening shows (data's by default).
    if let Ok(o) = std::env::var("RIFT_OPACITY") {
        let o: f32 = o
            .parse()
            .map_err(|_| EngineError::InvalidValue("RIFT_OPACITY".into()))?;
        rifts.table.opacity = [o, o];
    }
    let cam_yaw = env_f32("RIFT_YAW", 258.0);
    let mut bodies = Bodies::default();
    let mut shown: Option<usize> = None;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false);
    Engine::run_with_settings("rifts", settings, move |world, frame| {
        let caster_at = Vec3::ZERO;
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(15.0)));
            let ground = world.spawn(Shape::box_at(
                (0.0, 0.0, 0.0),
                (120.0, 0.2, 120.0),
                rgb(86, 118, 60),
            )?);
            world.set_place(ground, Place::new(0.0, -0.1, 0.0))?;
            let caster = world.spawn(Shape::cylinder(
                (0.0, 0.85, 0.0),
                Vec3::Y,
                0.32,
                1.7,
                12,
                rgb(46, 52, 64),
            )?);
            let head = world.spawn(Shape::ball((0.0, 1.85, 0.0), 0.16, rgb(200, 160, 130))?);
            world.set_parent(head, Some(caster))?;
            world.set_place(caster, Place::new(caster_at.x, 0.0, caster_at.z))?;
            // The target 9 m ahead (+Z), a gnoll-sized stand-in.
            let target = world.spawn(Shape::cylinder(
                (0.0, 0.95, 0.0),
                Vec3::Y,
                0.4,
                1.9,
                12,
                rgb(150, 70, 45),
            )?);
            world.set_place(target, Place::new(0.0, 0.0, 9.0))?;
            for (x, z) in [(-7.0f32, 14.0f32), (6.0, 18.0), (-3.0, 24.0), (9.0, 9.0)] {
                let tree = world.spawn(Shape::cylinder(
                    (0.0, 2.0, 0.0),
                    Vec3::Y,
                    0.25,
                    4.0,
                    8,
                    rgb(80, 60, 40),
                )?);
                world.set_place(tree, Place::new(x, 0.0, z))?;
                let crown = world.spawn(Shape::ball((0.0, 4.6, 0.0), 1.8, rgb(50, 90, 40))?);
                world.set_place(crown, Place::new(x, 0.0, z))?;
            }
            let units: BTreeMap<usize, Body> = [
                (
                    CASTER,
                    Body {
                        entity: caster,
                        alive: true,
                        height_m: 1.8,
                    },
                ),
                (
                    TARGET,
                    Body {
                        entity: target,
                        alive: true,
                        height_m: 1.9,
                    },
                ),
            ]
            .into();
            bodies.units = units;
            rifts.build(world)?;
        }
        let now = frame.time;
        let i = ((now / SHOW_S) as usize) % planes.len();
        let t = now - (now / SHOW_S).floor() * SHOW_S;
        if shown != Some(i) {
            rifts.open(CASTER, "cast", TARGET, &planes[i], power, now);
            shown = Some(i);
        }
        if planes.len() > 1 && t > SHOW_S - 0.6 {
            rifts.end(CASTER, None, now);
        }
        // The game's follow camera: behind the caster, a little high.
        world.look_orbit(caster_at + Vec3::new(0.0, 1.7, 0.0), 6.0, cam_yaw, 10.0);
        rifts.update(world, &bodies, now)?;
        world.report("plane", planes[i].clone());
        world.report("rifts_opened", rifts.opened);
        world.report("rift_open_frames", rifts.open_frames);
        if now > 2.0 {
            world.check("a rift stands open", rifts.open_frames > 10);
            let sight = world.occlusion_stats();
            world.report("doorways", sight.doorways);
        }
        Ok(())
    })
}
