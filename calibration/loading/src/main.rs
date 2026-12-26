//! LOADING_PORTAL=sylvaris shows the gate for one second, then its flight.
//! Add LOADING_ORBIT=6 to orbit both faces in six seconds without crossing.
//! The loading view on its own, for shots: the passage the game shows
//! while the world loads (`solvane_game::loading`), painted every frame on
//! the main thread so verify shots see it as a player does.
//!
//! `python <Engine>/tools/verify.py loading_view --manifest-path Cargo.toml
//! --frames 200 --shots 60,120 --width 1376 --height 768`
//! (`LOADING_T0=<s>` starts the flight that many seconds in;
//! `LOADING_ARRIVE=<s>` starts the arrival then, over a stand-in world:
//! a sunlit field with a few houses, where the game shows the real one;
//! the words go through every phase of the loading, 4 s each, or stay at the
//! `LOADING_PHASE=<n>`th, from 0.)

use engine::prelude::*;

fn env_f(name: &str) -> Option<f32> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

fn main() -> EngineResult<()> {
    // From the game's folder, as the game runs (asset paths stay inside it).
    let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game");
    std::env::set_current_dir(&game)?;
    let skin = UiSkin::load("ui/skin.json")?;
    let t0 = env_f("LOADING_T0").unwrap_or(0.0);
    let arrive = env_f("LOADING_ARRIVE");
    let phase = env_f("LOADING_PHASE");
    let orbit = env_f("LOADING_ORBIT").filter(|s| *s > 0. && s.is_finite());
    let portal = std::env::var("LOADING_PORTAL").ok();
    let looks = solvane_game::portals::PortalLooks::load(std::path::Path::new(
        "../data/looks/portals.json",
    ))
    .map_err(EngineError::InvalidValue)?;
    let shader = solvane_game::portals::flight_shader()?;
    let settings = Settings::default().window(1376, 768).vsync(false);
    let (mut way_max, mut way_sum, mut way_n) = (0.0f32, 0.0f32, 0.0f32);
    Engine::run_with_settings("loading view", settings, move |world, frame| {
        if frame.first {
            world.set_whats_new_button(false);
            world.set_physical_sky(Some(PhysicalSky::at_hour(16.0)));
            let ground = world.spawn(Shape::box_at(
                (0.0, -0.1, 0.0),
                (400.0, 0.2, 400.0),
                rgb(96, 128, 70),
            )?);
            world.set_place(ground, Place::new(0.0, 0.0, 0.0))?;
            for (i, (x, z)) in [(-6.0, 18.0), (5.0, 24.0), (-14.0, 30.0), (12.0, 40.0)]
                .iter()
                .enumerate()
            {
                let h = world.spawn(Shape::box_at(
                    (0.0, 2.0, 0.0),
                    (5.0, 4.0, 6.0),
                    rgb(200, 186, 160),
                )?);
                world.set_place(h, Place::new(*x, 0.0, *z).with_yaw_deg(i as f32 * 23.0))?;
                let r = world.spawn(Shape::box_at(
                    (0.0, 4.6, 0.0),
                    (5.6, 1.2, 6.6),
                    rgb(120, 60, 44),
                )?);
                world.set_place(r, Place::new(*x, 0.0, *z).with_yaw_deg(i as f32 * 23.0))?;
            }
        }
        world.look_first_person(Vec3::new(0.0, 1.8, 0.0), 0.0, -2.0);
        let p = (frame.time / 8.0).min(1.0);
        let fade = if portal.is_some() {
            solvane_game::portals::REVEAL_S
        } else {
            solvane_game::loading::FADE_S
        };
        let alpha = match arrive {
            Some(at) => 1.0 - ((frame.time - at) / fade).clamp(0.0, 1.0),
            None => 1.0,
        };
        // LOADING_WAY=1: the passage as the title room's mouth shows it,
        // from a room camera 6 m before the mouth, a little off its middle
        // (the main thread's cost per frame is reported).
        if let Some(key) = &portal {
            let t = t0 + frame.time;
            let flight = if let Some(period) = orbit {
                let angle = std::f32::consts::TAU * t / period;
                let centre = Vec3::new(0., looks.doorway.height_m * 0.5, 4.);
                let offset = Vec3::new(
                    4.5 * angle.sin(),
                    0.65 * (2. * angle).sin(),
                    -4.5 * angle.cos(),
                );
                world.look_at_up(centre + offset, centre, Vec3::Y);
                -1.
            } else {
                t - 1.
            };
            looks.preview(world, frame, &shader, key, flight, 1. - alpha)?;
        } else if std::env::var_os("LOADING_WAY").is_some() {
            let t = std::time::Instant::now();
            solvane_game::loading::way_in(
                &frame.ui,
                &skin,
                if std::env::var("LOADING_WAY").as_deref() == Ok("cut") {
                    // As the way in ends: the loading screen's own eye and lens.
                    let z = solvane_game::loading::Z_CUT
                        + (t0 + frame.time) * solvane_game::loading::SPEED;
                    solvane_game::loading::WayCam {
                        eye: Vec3::new(0.0, 0.0, z),
                        target: Vec3::new(0.0, 0.0, z + 10.0),
                        fov_deg: solvane_game::loading::cut_fov_deg(
                            frame.width as f32,
                            frame.height as f32,
                        ),
                    }
                } else {
                    solvane_game::loading::WayCam {
                        eye: Vec3::new(0.8, 0.5, -6.0),
                        target: Vec3::new(0.0, 0.0, 10.0),
                        fov_deg: 60.0,
                    }
                },
                t0 + frame.time,
            );
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            if frame.time > 0.5 {
                way_max = way_max.max(ms);
                way_sum += ms;
                way_n += 1.0;
                world.report("way_in_ms_max", way_max);
                world.report("way_in_ms_mean", way_sum / way_n);
            }
        } else {
            let phases = solvane_game::loading::Phase::ALL;
            let n = phase.unwrap_or(frame.time / 4.0) as usize;
            solvane_game::loading::tell(phases[n % phases.len()]);
            let t = std::time::Instant::now();
            solvane_game::loading::preview(
                &frame.ui,
                &skin,
                t0 + frame.time,
                p,
                alpha,
                "Entering Oakhaven",
            );
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            if frame.time > 0.5 {
                way_max = way_max.max(ms);
                way_sum += ms;
                way_n += 1.0;
                world.report("paint_ms_max", way_max);
                world.report("paint_ms_mean", way_sum / way_n);
            }
        }
        world.report("time", frame.time);
        Ok(())
    })
}
