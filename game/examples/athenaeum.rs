//! Isolate the real Cinderwick town batch. See calibration/athenaeum for camera order.
use engine::prelude::*;
use solvane_areas::embassies::{archive, ARCHIVE_BEARING};
use solvane_game::{
    land,
    towns::{MapTowns, NearTowns},
    townsfolk::{Folk, FolkSpec},
};
use std::sync::Arc;
fn main() -> EngineResult<()> {
    let area = land::game_area()?;
    let data = solvane_game::game_root().join("../data");
    let world_map = Arc::new(land::continent(&data, "veridia", Some(area), 8.)?);
    let centre = world_map.orrery().expect("Veridia has a Circle of Nations");
    let turn = Mat4::from_rotation_y(ARCHIVE_BEARING.to_radians());
    let origin = Vec3::from_array(archive(centre)) + Vec3::Y * 0.14;
    let mut towns = NearTowns::new(Arc::new(MapTowns::new(world_map.clone())));
    let root = solvane_game::game_root();
    let rules = solvane_rules::Rules::load(&data).expect("game rules");
    let book =
        solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), &rules)
            .expect("Veridia dialogue");
    let spec = FolkSpec::load(&root).map_err(EngineError::InvalidValue)?;
    let mut folk = Folk::new(&root, spec, Arc::new(book)).map_err(EngineError::InvalidValue)?;
    let mut frame_no = 0;
    let settings = Settings::default()
        .window(1200, 675)
        .quality(Quality::High)
        .vsync(false);
    Engine::run_with_settings("The Grand Athenaeum", settings, move |world, frame| {
        if frame.first {
            let at = Vec3::from_array(centre);
            world.set_sun((-0.35, 0.68, 0.9), 0.56);
            world.set_camera_lens(65., 0.04);
            let name = towns.draw_now(world, at)?;
            eprintln!("town {name:?}");
            world.check("drawn Cinderwick", name.as_deref() == Some("cinderwick"));
            let plan = towns.planned_of("cinderwick").expect("drawn Cinderwick");
            folk.town_drawn("cinderwick", plan, towns.map().world_map())
                .map_err(EngineError::InvalidValue)?;
            // Calibration only. Do not spend the desk shots waiting for the wardrobe.
            while !folk.ready_near(origin) {
                folk.tick(world, &[origin], false, &|x, z| world_map.height(x, z))?;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            world.check(
                "historian at desk",
                folk.givers()
                    .iter()
                    .any(|g| g.id == "tivik" && g.entity.is_some()),
            );
        }
        let i = frame_no / 4;
        let pos = |x, y, z| origin + turn.transform_vector3(Vec3::new(x, y, z));
        let polar =
            |r: f32, a: f32, y: f32| pos(r * a.to_radians().sin(), y, r * a.to_radians().cos());
        if frame_no == 16 {
            let talk = towns.consult_archive(world, "solkara")?;
            world.check("consultation", talk);
        }
        let (eye, target) = match i {
            0 => (pos(0., 1.65, 60.), pos(0., 10., 0.)),
            1 => (pos(0.7, 1.65, 14.2), pos(0., 5., 0.)),
            2 => (polar(11.25, 19., 14.14), polar(12., 102., 14.3)),
            3 => (pos(0., 1.65, 4.7), pos(0., 1.2, 1.)),
            4 => (pos(0., 1.76, 3.35), pos(0., 1.21, 2.14)),
            5 => (polar(11.7, 26., 1.7), polar(16., 30., 2.55)),
            6 => (polar(10., 163., 7.92), pos(3., 9., 0.)),
            7 => (pos(0., 1.72, -4.8), pos(0., 3.2, 15.)),
            8 => (polar(13., 35., 14.1), polar(16., 35., 15.)),
            9 => (pos(0., 1.7, 7.), pos(0., 17., 0.)),
            10 => (polar(15., 17.3, 1.7), polar(16.6, 17.3, 1.85)),
            _ => (pos(1.6, 1.6, 30.), pos(0., 7.4, 10.)),
        };
        towns.tick_landmarks(world, 0.12, false, 0.6, None)?;
        world.look_at_up(eye, target, Vec3::Y);
        frame_no += 1;
        Ok(())
    })
}
