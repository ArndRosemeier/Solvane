//! Inspect the three readings of the dock against the actual dungeon carve.
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_game::dungeon::{spawn_dungeon, DungeonLooks, DungeonProps};

fn main() -> EngineResult<()> {
    let dir = solvane_game::game_root().join("../data");
    let id = "cinderwick_under_vaults";
    let w = Warren::load(&dir.join("dungeons"), id)
        .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    let look = DungeonLooks::load(&dir.join("looks/dungeons"), id)?;
    let props = DungeonProps::load(&look, &solvane_game::game_root().join("assets/props"))?;
    let mut terrain = VoxelTerrain::new(engine::advanced::Volume::new(1.0));
    terrain.generate(
        Vec3::new(-1322., -62., 3381.),
        Vec3::new(-1164., 4., 3549.),
        |p| w.carve(p.to_array(), 240. - p.y),
    );
    let mut stone = terrain.volume().extract_mesh(rgb(169, 166, 164));
    let path = solvane_game::land::textures_dir().join("basalt_face");
    let mut layer = TextureLayer::load(path, 4.)?;
    layer.limit_texture_size(512);
    layer.apply_triplanar(&mut stone)?;
    let mut rock = Some(stone.prepare());
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false);
    let mut rotors = vec![];
    let mut n: usize = 0;
    Engine::run_with_settings("Cinderwick", settings, move |world, frame| {
        if frame.first {
            world.set_sun((-0.35, 0.68, 0.9), 0.18);
            world.set_camera_lens(70., 0.04);
            if let Some(terrain) = rock.take() {
                world.place_prepared(terrain, Place::new(0., 0., 0.))?;
            }
            rotors =
                spawn_dungeon(world, &w, &look, &props, &|_, _| 240., &Default::default())?.rotors;
        }
        let camera = &look.views[["shaft", "loft", "keel", "deck"][(n / 6) % 4]];
        world.look_at_up(
            Vec3::from_array(camera.eye),
            Vec3::from_array(camera.look),
            Vec3::Y,
        );
        for rotor in &mut rotors {
            rotor.sync(world, Vec3::from_array(camera.eye), n as f32 * 0.1, false)?;
        }
        n += 1;
        Ok(())
    })
}
