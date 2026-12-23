//! Inspect both root walks and the undersides against the actual dungeon carve.
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_game::dungeon::{spawn_dungeon, DungeonLooks, DungeonProps};

fn main() -> EngineResult<()> {
    let dir = solvane_game::game_root().join("../data");
    let id = "root_maw_abyss";
    let w = Warren::load(&dir.join("dungeons"), id)
        .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    let look = DungeonLooks::for_warren(&dir.join("looks/dungeons"), &w)?;
    let props = DungeonProps::load(&look, &solvane_game::game_root().join("assets/props"))?;
    let mut terrain = VoxelTerrain::new(engine::advanced::Volume::new(1.0));
    terrain.generate(
        Vec3::new(8818., 129., 1336.),
        Vec3::new(8963., 205., 1425.),
        |p| w.carve(p.to_array(), 240. - p.y),
    );
    let mut stone = terrain.volume().extract_mesh(rgb(169, 166, 164));
    let path = solvane_game::land::textures_dir().join("bedded_limestone");
    let mut layer = TextureLayer::load(path, 4.)?;
    layer.limit_texture_size(512);
    layer.apply_triplanar(&mut stone)?;
    let mut rock = Some(stone.prepare());
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false);
    let mut n: usize = 0;
    Engine::run_with_settings("Root-Maw", settings, move |world, frame| {
        if frame.first {
            world.set_sun((-0.35, 0.68, 0.9), 0.18);
            world.set_camera_lens(70., 0.04);
            if let Some(terrain) = rock.take() {
                world.place_prepared(terrain, Place::new(0., 0., 0.))?;
            }
            spawn_dungeon(world, &w, &look, &props, &|_, _| 240., &Default::default())?;
        }
        let camera = &look.views[["crown", "hollow", "below"][(n / 6) % 3]];
        world.look_at_up(
            Vec3::from_array(camera.eye),
            Vec3::from_array(camera.look),
            Vec3::Y,
        );
        n += 1;
        Ok(())
    })
}
