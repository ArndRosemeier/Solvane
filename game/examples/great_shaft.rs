//! Inspect the actual installed machine from the five cameras in dungeon data.
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_game::dungeon::{hoist::Shaft, DungeonLooks};
#[path = "great_shaft/lifecycle.rs"]
mod lifecycle;
const ROOMS: [&str; 5] = ["scales", "mill", "pressure", "furnace", "heart"];
fn main() -> EngineResult<()> {
    let dir = solvane_game::game_root().join("../data");
    let id = "sunken_forge_of_bel_khaz";
    let w = Warren::load(&dir.join("dungeons"), id)
        .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    let look = DungeonLooks::load(&dir.join("looks/dungeons"), id)?;
    let mut shaft = Shaft::new(&w, &look)?;
    if std::env::var_os("SOLVANE_SHAFT_PROBE").is_some() {
        return lifecycle::measure(shaft, &dir);
    }
    let wings = std::env::var_os("SOLVANE_FORGE_WINGS").is_some();
    let ride = !wings && std::env::var_os("SOLVANE_SHAFT_RIDE").is_some();
    let props = if wings {
        Some(solvane_game::dungeon::DungeonProps::load(
            &look,
            &solvane_game::game_root().join("assets/props"),
        )?)
    } else {
        None
    };
    // Carve just the camera neighbourhoods with the game's own density
    // field. Keep the shaft cutaway mode free of rock for inspection.
    let mut rock = if wings || ride {
        let mut terrain = VoxelTerrain::new(engine::advanced::Volume::new(1.0));
        if ride {
            // Include the sump floor and vault behind the two open turns.
            terrain.generate(
                shaft.origin - Vec3::new(42., 59., 42.),
                shaft.origin + Vec3::new(42., 35., 42.),
                |p| w.carve(p.to_array(), 160. - p.y),
            );
        }
        for name in ROOMS.into_iter().filter(|_| wings) {
            let camera = &look.views[name];
            let eye = Vec3::from_array(camera.eye);
            let target = Vec3::from_array(camera.look);
            let pad = Vec3::new(21., 6., 21.);
            terrain.generate(
                eye.min(target) - pad,
                eye.max(target) + pad + Vec3::Y * 26.,
                |p| w.carve(p.to_array(), 160. - p.y),
            );
        }
        // The small cutaway has no surface biome or ground paint tiles.
        // Apply the same cave stone to the extracted chambers directly.
        let mut stone = terrain.volume().extract_mesh(rgb(169, 166, 164));
        let path = solvane_game::land::textures_dir().join("bedded_limestone");
        let mut layer = TextureLayer::load(path, 4.)?;
        layer.limit_texture_size(512);
        layer.apply_triplanar(&mut stone)?;
        Some(stone.prepare())
    } else {
        None
    };
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false);
    let mut n: usize = 0;
    let lap_frames = std::env::var("SOLVANE_SHAFT_LAP_FRAMES")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|n| *n > 0);
    let tour = std::env::var_os("SOLVANE_SHAFT_TOUR").is_some();
    // Keep the same camera path for a stationary machinery comparison.
    let stationary = std::env::var_os("SOLVANE_SHAFT_STATIC").is_some();
    let mut time = 0.;
    Engine::run_with_settings("Great Shaft", settings, move |world, frame| {
        if frame.first {
            world.set_sun((-0.35, 0.68, 0.9), 0.18);
            world.set_camera_lens(68., 0.04);
            if let Some(terrain) = rock.take() {
                world.place_prepared(terrain, Place::new(0., 0., 0.))?;
            }
            if let Some(props) = &props {
                solvane_game::dungeon::spawn_dungeon(
                    world,
                    &w,
                    &look,
                    props,
                    &|_, _| 160.,
                    &Default::default(),
                )?;
            } else {
                shaft.draw_now(world)?;
            }
        }
        let dt = if ride || tour { frame.dt } else { 0.08 };
        let dt = match (ride, lap_frames) {
            (true, Some(frames)) => look.hoist.as_ref().unwrap().period() * 8. / frames as f32,
            _ => dt,
        };
        time += dt;
        let name = if wings {
            ROOMS[(n / 6).min(4)]
        } else if tour {
            match time % 16. {
                t if t < 3. => "crusher",
                t if t < 7.5 => "gantry",
                t if t < 12.5 => "inspection",
                _ => "crusher",
            }
        } else {
            ["gantry", "threshold", "inspection", "crusher", "turn"][(n / 6) % 5]
        };
        let camera = &look.views[name];
        if wings {
            shaft.calibrate_hammer(world, Vec3::from_array(camera.eye), dt)?;
        } else if !stationary || frame.first {
            shaft.advance(world, dt, false)?;
        }
        if ride {
            // Fixed head height on passenger cage zero. Follow the opposing
            // run on the descent, then look back towards the wheel and stairs.
            let drive = look.hoist.as_ref().unwrap();
            let deck = drive.sample(time).at(0);
            let eye = shaft.origin + deck + Vec3::Y * 1.75;
            let turn = (time / (drive.period() * 8.) * std::f32::consts::TAU).cos();
            let angle = (0.32 - deck.z * 0.21) + 0.45 * turn;
            let direction = Vec3::new(angle.cos(), -0.07 - turn * 0.13, angle.sin());
            world.look_at_up(eye, eye + direction, Vec3::Y);
        } else {
            world.look_at_up(
                Vec3::from_array(camera.eye),
                Vec3::from_array(camera.look),
                Vec3::Y,
            );
        }
        n += 1;
        Ok(())
    })
}
