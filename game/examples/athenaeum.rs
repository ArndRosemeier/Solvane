//! Isolate the real Cinderwick town batch. See calibration/athenaeum for camera order.
use engine::prelude::*;
use solvane_areas::embassies::{archive, ARCHIVE_BEARING};
use solvane_game::{
    land,
    towns::{cellar_light, MapTowns, Moment, NearTowns},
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
    let rules = solvane_rules::test_rules();
    let book =
        solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), &rules)
            .expect("Veridia dialogue");
    let spec = FolkSpec::load(&root).map_err(EngineError::InvalidValue)?;
    let mut folk = Folk::new(&root, spec, Arc::new(book)).map_err(EngineError::InvalidValue)?;
    let mut frame_no = 0;
    // ATHENAEUM_VIEW=cellars: the galleries under the hall, without Tivik.
    // ATHENAEUM_VIEW=seep: the last picture there, long enough for its snow to fly.
    let view = std::env::var("ATHENAEUM_VIEW").unwrap_or_default();
    // ATHENAEUM_VIEW=wake: up to that picture with a needle in the bags, as a
    // player comes to it. WAKE_S seconds for the walk (4).
    let wake = view == "wake";
    let cellars = view == "cellars" || view == "seep" || wake;
    let (first, hold) = match view.as_str() {
        "seep" => (111, 40),
        "cellars" => (100, 4),
        _ => (0, 4),
    };
    let walk_s: f32 = engine::env::number("WAKE_S").unwrap_or(4.);
    let below = solvane_areas::cellars::Gallery::load(&solvane_base::repo::data(), "veridia").map_err(EngineError::InvalidValue)?;
    let leaks = below.pictures.last().expect("pictures hang there").turn().to_degrees();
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
            if cellars {
                world.set_under_land_light(Some(cellar_light()))?;
            }
            folk.town_drawn("cinderwick", plan, towns.map().world_map())
                .map_err(EngineError::InvalidValue)?;
            // Calibration only. Do not spend the desk shots waiting for the wardrobe.
            while !cellars && !folk.ready_near(origin) {
                folk.tick(world, &[origin], false, &|x, z| world_map.height(x, z))?;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            world.check(
                "historian at desk",
                cellars || folk.givers()
                    .iter()
                    .any(|g| g.id == "tivik" && g.entity.is_some()),
            );
        }
        let i = frame_no / hold;
        let pos = |x, y, z| origin + turn.transform_vector3(Vec3::new(x, y, z));
        let polar =
            |r: f32, a: f32, y: f32| pos(r * a.to_radians().sin(), y, r * a.to_radians().cos());
        if frame_no == 16 {
            let talk = towns.consult_archive(world, "solkara")?;
            world.check("consultation", talk);
        }
        // The floor `f` storeys down; angles in degrees round from the door.
        let down = |f: f32| -6.2 * f;
        let (eye, target) = match i + first {
            100 => (pos(-10.6, 1.7, 4.2), pos(-7.2, 0.4, -3.)),
            101 => (polar(7.5, 212., -3.0), polar(9., 120., down(1.))),
            102 => (polar(12.6, 95., down(1.) + 1.7), polar(9.5, 10., down(1.) + 1.2)),
            103 => (polar(11., 205., down(1.) + 1.7), polar(16., 160., down(1.) + 2.6)),
            104 => (polar(11.4, 118., down(2.) + 1.7), polar(16.8, 118., down(2.) + 2.4)),
            105 => (polar(10.2, 300., down(2.) + 1.75), pos(2., down(4.), 1.)),
            106 => (polar(12.4, 20., down(3.) + 1.7), polar(10., 100., down(3.) + 1.4)),
            107 => (polar(8., 150., down(4.) + 1.7), polar(3., 320., down(4.) + 1.2)),
            108 => (polar(5.4, 215., down(4.) + 1.6), polar(2., 40., down(1.))),
            109 => (polar(14.6, 9., down(4.) + 1.7), polar(16.6, 9.5, down(4.) + 1.9)),
            110 => (polar(12.4, 250., down(4.) + 1.7), polar(12., 330., down(4.) + 1.6)),
            // The picture that leaks: from the walk, from the side, and while it blows.
            111 | 113.. => (polar(9.6, leaks + 14., down(4.) + 1.75), polar(16.8, leaks, down(4.) + 2.1)),
            112 => (polar(14.2, leaks + 13., down(4.) + 1.6), polar(16.4, leaks - 3., down(4.) + 0.8)),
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
        let seep = (i + first >= 113).then(|| (frame_no - (113 - first) * hold) as f32 / 60.);
        towns.tick_landmarks(world, 0.12, false, 0.6, None, Moment { hours: 14., seconds: 3. + frame_no as f64 * 0.1, gong: None, cupboard: None, seep })?;
        let (eye, target) = if wake {
            // Along the walk, then straight at the canvas; the eye behind.
            let s = engine::ease::smoothstep(0., 1., frame.time / walk_s);
            let (r, a) = (9.5 + 5.9 * s, leaks + 34. * (1. - s));
            towns.wake_pictures(world, Some(polar(r, a, down(4.) + 1.)))?;
            (polar(r - 3.6, a + 3., down(4.) + 2.4), polar(16.8, leaks + 3. * (1. - s), down(4.) + 2.6))
        } else {
            (eye, target)
        };
        world.look_at_up(eye, target, Vec3::Y);
        frame_no += 1;
        Ok(())
    })
}
