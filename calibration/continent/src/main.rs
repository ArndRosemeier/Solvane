//! Calibration scene: the continent of Veridia, made from its macro map
//! (`data/world/veridia/map.json`) with the Suncoast patch set in (world plan
//! W1). The same land code the game walks on (`solvane_game::land`).
//!
//! Views (`CONT_VIEW`):
//! - `fly` (default): along the roads from `CONT_FROM` (valenport) to
//!   `CONT_TO` (grom_vash) at `CONT_SPEED` m/s (40), `CONT_HEIGHT` m over the
//!   road (8), looking ahead. Every frame goes into
//!   `target/continent/frames.csv` (time, place, region, real frame time),
//!   and the run reports the frame-time spread per region. It ends at the goal.
//! - `tour`: `CONT_STOPS` (6) stops spread along that way, `CONT_STOP_FRAMES`
//!   (15) frames each, for shots of every stretch in one verify run.
//! - `place`: from `CONT_FROM`'s road, looking at the place (`CONT_TO`).
//! - `CONT_EYE` / `CONT_LOOK` = "x,z,height above ground": any camera.
//!
//! Run: `cargo run --release -p continent`; a frame log on a real GPU:
//! `cargo run --release -p continent` and read `target/continent/frames.csv`.
use engine::glam::Vec2;
use engine::prelude::*;
use solvane_areas::Area;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

const WIDTH: u32 = 1376;
const HEIGHT: u32 = 768;
const FOV_Y: f32 = 55.0;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn num(name: &str, or: f32) -> f32 {
    setting(name).and_then(|v| v.parse().ok()).unwrap_or(or)
}

fn yaw_pitch(from: Vec3, to: Vec3) -> (f32, f32) {
    let d = to - from;
    (
        d.x.atan2(d.z).to_degrees(),
        d.y.atan2(Vec2::new(d.x, d.z).length()).to_degrees(),
    )
}

/// A point `s` metres along a polyline, clamped to its ends.
fn along(way: &[[f32; 2]], s: f32) -> [f32; 2] {
    let mut left = s.max(0.0);
    for w in way.windows(2) {
        let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        if left <= l {
            let t = if l > 0.0 { left / l } else { 0.0 };
            return [
                w[0][0] + (w[1][0] - w[0][0]) * t,
                w[0][1] + (w[1][1] - w[0][1]) * t,
            ];
        }
        left -= l;
    }
    *way.last().unwrap_or(&[0.0, 0.0])
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

fn main() -> EngineResult<()> {
    let data = root().join("../../data");
    let area = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").map_err(bad)?);
    let base_c = solvane_game::land::continent(&data, "veridia", Some(area.clone()), 8.0)?;
    let pockets_plan = Arc::new(
        solvane_areas::pockets::PocketPlan::load(&data, "veridia", &base_c).map_err(bad)?,
    );
    let c = Arc::new(base_c.with_pockets(pockets_plan.clone()));
    let view = setting("CONT_VIEW").unwrap_or_else(|| "fly".into());
    let from_id = setting("CONT_FROM").unwrap_or_else(|| "valenport".into());
    let to_id = setting("CONT_TO").unwrap_or_else(|| "grom_vash".into());
    let at = |id: &str| {
        c.map
            .places
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.at)
            .or_else(|| pockets_plan.find(id).map(|p| p.spec.at))
            .ok_or_else(|| bad(format!("no place or pocket {id}")))
    };
    let (from, to) = (at(&from_id)?, at(&to_id)?);
    let way = c
        .route(from, to)
        .ok_or_else(|| bad(format!("no road from {from_id} to {to_id}")))?;
    let length: f32 = way
        .windows(2)
        .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
        .sum();
    let (speed, height) = (num("CONT_SPEED", 40.0), num("CONT_HEIGHT", 8.0));
    let hour = num("CONT_HOUR", 15.5);
    let settings = Settings::default()
        .window(WIDTH, HEIGHT)
        .vsync(false)
        .quality(Quality::High);
    let out = root().join("../../target/continent");
    std::fs::create_dir_all(&out).ok();
    let mut log = std::fs::File::create(out.join("frames.csv")).map_err(bad)?;
    writeln!(log, "t_s,x,z,region,frame_ms").ok();
    let mut flown = 0.0f32;
    let mut last = Instant::now();
    let mut per_region: BTreeMap<String, Vec<f32>> = BTreeMap::new();
    let mut last_eye: Option<Vec3> = None;
    let mut frame_no = 0u64;
    // The towns on the map, drawn when the camera comes near (the game's loader).
    let mut towns = solvane_game::towns::NearTowns::new(std::sync::Arc::new(
        solvane_game::towns::MapTowns::new(c.clone()),
    ));
    let mut towns_drawn = 0usize;
    let mut pocket_world: Option<solvane_game::pockets::PocketWorld> = None;
    // The game's air (data/looks/light.json): the start region's, and each
    // continent region's own, following the camera. CONT_AIR=off: none.
    let light = solvane_game::look::LightFile::load(&root().join("../../data/looks/light.json"))
        .map_err(bad)?;
    let weather_file =
        solvane_game::weather::WeatherFile::load(&data.join("world/veridia/weather.json"))
            .map_err(bad)?;
    let weather_override = solvane_game::weather::WeatherOverride::from_env().map_err(bad)?;
    let mut weather_sys =
        solvane_game::weather::WeatherSystem::new(weather_file, weather_override);
    let suncoast_light = light.region("suncoast_downs").map_err(bad)?.clone();
    let base_air = suncoast_light
        .atmosphere
        .clone()
        .filter(|_| std::env::var("CONT_AIR").map_or(true, |v| v != "off"));
    let mut air_follow: Option<solvane_game::look::AirFollow> = None;
    let mut mist = solvane_game::look::MistFollow::default();
    let night_w = solvane_game::weather::sky_day_night(hour).0;
    let grade = suncoast_light.grade.at_night(night_w);
    let eye_brighter = suncoast_light.grade.eye_brighter_at_night(night_w);
    let moons: Vec<MoonSpec> = light
        .moons
        .iter()
        .map(solvane_game::sky_clock::moon_spec)
        .collect();
    Engine::run_with_settings(
        "Solvane calibration: Veridia",
        settings,
        move |world, frame| {
            if frame.first {
                let init_wx = weather_sys.sample(&c, hour, from[0], from[1], false);
                world.set_moons(moons.clone())?;
                world.set_physical_sky(Some(
                    PhysicalSky::at_hour(hour)
                        .with_weather(init_wx.sky_weather(base_air.is_some(), 0.0)),
                ));
                world.set_wind(init_wx.wind)?;
                world.set_eye_adaptation(Some(
                    EyeAdaptation::default().range(1.0, eye_brighter)?,
                ));
                // The game's day/night grade, so shots look as the game does.
                if base_air.is_some() {
                    world.set_color_grade(ColorGrade {
                        exposure: grade.exposure,
                        contrast: grade.contrast,
                        saturation: grade.saturation,
                        temperature: grade.temperature,
                        tint: 0.0,
                        shadows: Vec3::from_array(grade.shadows),
                        highlights: Vec3::from_array(grade.highlights),
                        vignette: grade.vignette,
                        colors: grade.color_mix(),
                    })?;
                }
                world.set_view_distance(6000.0)?;
                world.set_camera_lens(FOV_Y, 0.1);
                let mut loader = solvane_game::land::LandLoader::new(
                    area.clone(),
                    Some(c.clone()),
                    Some(towns.map()),
                    false,
                )
                .with_pockets(pockets_plan.clone());
                let meshes = loop {
                    if let Some(stats) = loader.step(world, std::time::Duration::from_secs(3600))? {
                        break stats.piece_meshes;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(2));
                };
                pocket_world = Some(solvane_game::pockets::PocketWorld::spawn(
                    world,
                    pockets_plan.clone(),
                    &|x, z| c.height(x, z),
                )?);
                world.report("piece_meshes", meshes);
                world.report("route_m", length);
                world.report(
                    "bridges",
                    c.roads.iter().map(|r| r.bridges.len()).sum::<usize>(),
                );
            }
            let ms = last.elapsed().as_secs_f32() * 1000.0;
            frame_no += 1;
            last = Instant::now();
            let ground = |p: [f32; 2]| c.height(p[0], p[1]);
            let (eye, look) = match view.as_str() {
                "fly" | "tour" => {
                    if view == "tour" {
                        // CONT_STOPS stops spread along the way, CONT_STOP_FRAMES frames each.
                        let stops = num("CONT_STOPS", 6.0).max(1.0);
                        let k = (frame_no as f32 / num("CONT_STOP_FRAMES", 15.0))
                            .floor()
                            .min(stops - 1.0);
                        flown = length * (k + 0.5) / stops;
                    } else if !frame.first {
                        flown += speed * frame.dt;
                    }
                    let p = along(&way, flown);
                    let q = along(&way, flown + 80.0);
                    let eye = Vec3::new(p[0], ground(p).max(0.0) + height, p[1]);
                    let look = Vec3::new(q[0], ground(q).max(0.0) + height * 0.6, q[1]);
                    (eye, look)
                }
                _ => {
                    let three = |name: &str| {
                        setting(name).and_then(|s| {
                            let n: Vec<f32> =
                                s.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                            (n.len() == 3).then(|| [n[0], n[1], n[2]])
                        })
                    };
                    let e = three("CONT_EYE").unwrap_or_else(|| {
                        if let Some(pk) = pockets_plan.find(&to_id) {
                            let (r_frac, h_eye) = match pk.spec.kind {
                                solvane_areas::pockets::PocketKind::CrownScar => (0.72, 4.5),
                                solvane_areas::pockets::PocketKind::UpdraftMonoliths => (0.95, 4.6),
                                _ => (0.88, 4.2),
                            };
                            let cam_pt = pk.world_xz(0.0, pk.spec.radius_m * r_frac);
                            [cam_pt[0], cam_pt[1], h_eye]
                        } else {
                            [way[0][0], way[0][1], 12.0]
                        }
                    });
                    let l = three("CONT_LOOK").unwrap_or_else(|| {
                        if let Some(pk) = pockets_plan.find(&to_id) {
                            let y_look = match pk.spec.kind {
                                solvane_areas::pockets::PocketKind::CrownScar => 2.2,
                                solvane_areas::pockets::PocketKind::UpdraftMonoliths => 3.2,
                                _ => 2.0,
                            };
                            [to[0], to[1], y_look]
                        } else {
                            [to[0], to[1], 2.5]
                        }
                    });
                    (
                        Vec3::new(e[0], ground([e[0], e[1]]).max(0.0) + e[2], e[1]),
                        Vec3::new(l[0], ground([l[0], l[1]]).max(0.0) + l[2], l[1]),
                    )
                }
            };
            let (yaw, pitch) = yaw_pitch(eye, look);
            world.look_first_person(eye, yaw, pitch);
            let forward = (look - eye).normalize_or(Vec3::Z);
            let wx = weather_sys.update(
                world,
                &c,
                hour,
                eye,
                forward,
                false,
                base_air.is_some(),
                0.0,
                frame.dt,
            )?;
            world.report("weather", wx.state.report_label());
            world.report("weather_rain", wx.state.sky.rain);
            world.report("weather_wetness", world.wetness());
            world.report("weather_star_ash", wx.state.star_ash_intensity);
            world.report("weather_meteors", wx.active_meteors as u32);
            if let Some(pw) = pocket_world.as_mut() {
                pw.update(world, eye, hour, wx.state.star_ash_intensity, frame.dt)?;
            }
            solvane_game::look::WaterTint::follow(
                world,
                &light.water,
                c.regions_at(eye.x, eye.z)
                    .into_iter()
                    .map(|(r, w)| (c.map.regions[r].biome.as_str(), w)),
            );
            // The region's own light (a fen's cold grey) and mist, as the game.
            if base_air.is_some() {
                let shift = solvane_game::look::GradeShift::mix(
                    c.regions_at(eye.x, eye.z)
                        .into_iter()
                        .map(|(r, w)| (light.grade_shift.get(&c.map.regions[r].biome), w)),
                );
                let g = grade.shifted(&shift);
                world.set_color_grade(ColorGrade {
                    exposure: g.exposure,
                    contrast: g.contrast,
                    saturation: g.saturation,
                    temperature: g.temperature,
                    tint: 0.0,
                    shadows: Vec3::from_array(g.shadows),
                    highlights: Vec3::from_array(g.highlights),
                    vignette: g.vignette,
                    colors: g.color_mix(),
                })?;
            }
            mist.follow(world, &c, &light.mist, eye)?;
            if let Some(base) = &base_air {
                let parts = c
                    .regions_at(eye.x, eye.z)
                    .map(|(r, w)| (light.air.get(&c.map.regions[r].biome).unwrap_or(base), w));
                let region_want =
                    solvane_game::look::Air::mix(parts).unwrap_or_else(|| base.clone());
                let pocket_want = pocket_world
                    .as_ref()
                    .map_or(region_want.clone(), |pw| pw.pocket_air_blend(&region_want, eye));
                let want = wx.state.modulate_air(&pocket_want);
                // A jump between tour stops (or the first frame) shows the new air at once.
                let jumped = last_eye.is_none_or(|l| l.distance(eye) > 50.0);
                if jumped {
                    air_follow = Some(solvane_game::look::AirFollow::new(want.clone()));
                    world.set_atmosphere(Some(atmosphere(&want)))?;
                } else if let Some(a) = air_follow.as_mut().and_then(|f| f.step(&want, frame.dt)) {
                    world.set_atmosphere(Some(atmosphere(a)))?;
                }
            }
            if towns.draw_now(world, eye)?.is_some() {
                towns_drawn += 1;
            }
            world.report("towns_drawn", towns_drawn);
            if last_eye.is_none_or(|l| (l - eye).length() > 200.0) {
                world.prepare_stream(50.0);
            }
            last_eye = Some(eye);

            let region = c.map.regions[c.region_index(eye.x, eye.z)].id.clone();
            writeln!(
                log,
                "{:.3},{:.1},{:.1},{},{:.2}",
                frame.time, eye.x, eye.z, region, ms
            )
            .ok();
            if !frame.first {
                per_region.entry(region.clone()).or_default().push(ms);
            }
            world.report("region", &region);
            world.report("flown_m", flown);
            world.check("camera above the ground", eye.y > ground([eye.x, eye.z]));
            if view == "fly" && flown >= length {
                for (r, v) in per_region.iter_mut() {
                    v.sort_by(f32::total_cmp);
                    let pick = |q: f32| v[((v.len() - 1) as f32 * q) as usize];
                    world.report(format!("ms_{r}_median"), pick(0.5));
                    world.report(format!("ms_{r}_p95"), pick(0.95));
                }
                world.request_exit();
            }
            Ok(())
        },
    )
}

/// Engine's atmosphere for an air from `data/looks/light.json` (as the game makes it).
fn atmosphere(a: &solvane_game::look::Air) -> Atmosphere {
    let mut air = Atmosphere::earth()
        .haze(a.haze)
        .distance_scale(a.distance_scale);
    if let Some(h) = a.haze_height_m {
        air = air.haze_height(h);
    }
    if let Some([r, g, b]) = a.ground {
        air = air.ground_albedo(rgb(r, g, b));
    }
    air
}
