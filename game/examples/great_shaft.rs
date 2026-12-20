//! Inspect the actual installed machine from the five cameras in dungeon data.
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_game::dungeon::{hoist::Shaft, DungeonLooks};
fn main() -> EngineResult<()> {
    let dir = solvane_game::game_root().join("../data");
    let id = "sunken_forge_of_bel_khaz";
    let w = Warren::load(&dir.join("dungeons"), id)
        .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    let look = DungeonLooks::load(&dir.join("looks/dungeons"), id)?;
    let mut shaft = Shaft::new(&w, look.hoist.as_ref().unwrap())?;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false);
    let mut n = 0;
    let tour = std::env::var_os("SOLVANE_SHAFT_TOUR").is_some();
    let mut time = 0.;
    Engine::run_with_settings("Great Shaft", settings, move |world, frame| {
        if frame.first {
            world.set_sun((-0.35, 0.68, 0.9), 0.18);
            world.set_camera_lens(68., 0.04);
            shaft.draw_now(world)?;
        }
        let dt = if tour { frame.dt } else { 0.08 };
        time += dt;
        let name = if tour {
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
        shaft.advance(world, dt, false)?;
        world.look_at_up(
            Vec3::from_array(camera.eye),
            Vec3::from_array(camera.look),
            Vec3::Y,
        );
        n += 1;
        Ok(())
    })
}
