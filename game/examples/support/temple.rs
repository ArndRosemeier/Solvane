use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_game::dungeon::{spawn_dungeon, DungeonLooks, DungeonProps};

pub fn survey(
    id: &'static str,
    views: &'static [&'static str],
    lo: [f32; 3],
    hi: [f32; 3],
    ground: f32,
    ambient: f32,
) -> EngineResult<()> {
    let dir = solvane_game::game_root().join("../data");
    let w = Warren::load(&dir.join("dungeons"), id)
        .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    let look = DungeonLooks::for_warren(&dir.join("looks/dungeons"), &w)?;
    let props = DungeonProps::load(&look, &solvane_game::game_root().join("assets/props"))?;
    let mut terrain = VoxelTerrain::new(engine::advanced::Volume::new(1.0));
    let height = |x, z| {
        w.file()
            .terraces
            .as_ref()
            .map_or(ground, |t| t.height(x, z, ground))
    };
    terrain.generate(Vec3::from_array(lo), Vec3::from_array(hi), |p| {
        w.carve(p.to_array(), height(p.x, p.z) - p.y)
    });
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
    Engine::run_with_settings(id, settings, move |world, frame| {
        if frame.first {
            let dir = if w.file().terraces.is_some() {
                (-0.88, 0.65, 0.48)
            } else {
                (-0.35, 0.68, 0.9)
            };
            world.set_sun(dir, ambient);
            world.set_camera_lens(70., 0.04);
            if let Some(terrain) = rock.take() {
                world.place_prepared(terrain, Place::new(0., 0., 0.))?;
            }
            rotors = spawn_dungeon(
                world,
                &w,
                &look,
                &props,
                &|x, z| {
                    w.file()
                        .terraces
                        .as_ref()
                        .map_or(ground, |t| t.height(x, z, ground))
                },
                &Default::default(),
            )?
            .rotors;
        }
        let camera = &look.views[views[(n / 6) % views.len()]];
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
