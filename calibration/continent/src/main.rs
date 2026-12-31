//! Calibration scene: the continent of Veridia, made from its macro map
//! (`data/world/veridia/map.json`) with the Suncoast patch set in (world plan
//! W1). The same land code the game walks on (`solvane_game::land`).
//!
//! `CONT_FIRES="x,z"` lists the camps with a fire near there; `CONT_VENTS=9,11` draws the open land's vents
//! at those seconds of their clock, one for each shot.
//!
//! Views (`CONT_VIEW`):
//! - `fly` (default): along the roads from `CONT_FROM` (valenport) to
//!   `CONT_TO` (grom_vash) at `CONT_SPEED` m/s (40), `CONT_HEIGHT` m over the
//!   road (8), looking ahead. Every frame goes into
//!   `target/continent/frames.csv` (time, place, region, real frame time),
//!   and the run reports the frame-time spread per region. It ends at the goal.
//! - `tour`: `CONT_STOPS` (6) stops spread along that way, `CONT_STOP_FRAMES`
//!   (15) frames each, for shots of every stretch in one verify run.
//! - Volcanoes are awake in every view; `CONT_CLOCK` is the world's second at the start.
//! - `dive`: like `shot_list` with ambient life and the dive sites. See docs/TESTING.md.
//! - `window`: six views through a chalk arch on the Suncoast road.
//! - `window_ride`: stream continuously through the same breach at CONT_SPEED.
//! - `place`: from `CONT_FROM`'s road, looking at the place (`CONT_TO`).
//! - `trail`: along a trail of the open land (`CONT_TRAIL=<region>/<id>`), CONT_HERO_FRAMES
//!   frames a view: three places of its way from behind and from close by, and its end twice.
//! - `folk`: camps with who lives there (`CONT_FOLK=<start of a camp's id>,...`), see `folk.rs`.
//! - `CONT_EYE` / `CONT_LOOK` = "x,z,height above ground": any camera.
//! - `CONT_EBB`: how far the sea has gone out (m), 2.2 at low water by the Emerald Reef.
//! - `CONT_FAR`: metres of view distance (6000; a look sweep of the game draws 1500).
//!
//! Run: `cargo run --release -p continent`; a frame log on a real GPU:
//! `cargo run --release -p continent` and read `target/continent/frames.csv`.
mod folk;
mod vents;

use engine::flat;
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
/// The lens, degrees from top to bottom (`CONT_FOV` sets another: 14 in a
/// small window has the pixels of a 4K screen).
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
        flat::yaw_of(d),
        d.y.atan2(Vec2::new(d.x, d.z).length()).to_degrees(),
    )
}

/// A point `s` metres along a polyline, clamped to its ends.
fn along(way: &[[f32; 2]], s: f32) -> [f32; 2] {
    let mut left = s.max(0.0);
    for w in way.windows(2) {
        let l = flat::dist(w[1], w[0]);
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

// The camera follows the same bearing as the breach. Use elevated
// viewpoints for the distant silhouette, then rider height for clearance.
const WINDOW_XZ: [f32; 2] = [-767., -241.];
const BEARING: f32 = 0.205;
fn window_camera(frame: u64, ground: impl Fn([f32; 2]) -> f32) -> (Vec3, Vec3) {
    let stops = [
        (-1120., -95., 154., 0., 56.),
        (-419., 62., 32., 0., 60.),
        (-187., 0., 2.4, 0., 62.),
        (-81., -6., 2.4, 0., 31.),
        (-12., 3., 2.4, 33., 40.),
        (212., 4., 2.4, 0., 49.),
    ];
    let i =
        (((frame - 1) as f32 / num("CONT_STOP_FRAMES", 12.).max(1.)) as usize).min(stops.len() - 1);
    let (dist, offset, height, ahead, aim) = stops[i];
    let dir = Vec2::from_angle(BEARING);
    let origin = Vec2::from_array(WINDOW_XZ);
    let p = origin + dir * dist + dir.perp() * offset;
    let look = origin + dir * ahead;
    (
        Vec3::new(p.x, ground(p.to_array()).max(0.) + height, p.y),
        Vec3::new(look.x, ground(WINDOW_XZ) + aim, look.y),
    )
}

const RIDE_LENGTH: f32 = 640.;
fn ride_camera(flown: f32, ground: impl Fn([f32; 2]) -> f32) -> (Vec3, Vec3) {
    let dir = Vec2::from_angle(BEARING);
    let at = |s: f32, h: f32| {
        let v = Vec2::from_array(WINDOW_XZ) + dir * (s - 402.);
        Vec3::new(v.x, ground(v.to_array()).max(0.) + h, v.y)
    };
    (at(flown, 2.4), at(flown + 64., 15.))
}

/// Probe the actual streamed voxels once they surround the lower path.
fn check_window(world: &mut World, centre: Vec3, grade: impl Fn([f32; 2]) -> f32) {
    let terrain = world.voxel_terrain().expect("prepared land");
    let eye = centre + Vec3::Y * 2.4;
    let ground = terrain.raycast(eye, -Vec3::Y, 8.);
    let ceiling = terrain.raycast(eye, Vec3::Y, 150.);
    let top = terrain.raycast(centre + Vec3::Y * 170., -Vec3::Y, 170.);
    let passage = (-35..=35).all(|i| {
        let v = Vec2::from_angle(BEARING) * i as f32;
        !terrain.is_solid(centre + Vec3::new(v.x, 20., v.y))
    });
    // Sample both wheel tracks and the centre of the six-metre causeway
    // every metre. A clear line through the middle could miss a blocked
    // verge. Compare the observed support against the original grade.
    let axis = Vec2::from_angle(BEARING);
    let route = (-104..=104).all(|s| {
        [-2.8, 0., 2.8].into_iter().all(|side| {
            let at = Vec2::from_array(WINDOW_XZ) + axis * s as f32 + axis.perp() * side;
            let y = grade(at.to_array());
            let feet = Vec3::new(at.x, y, at.y);
            let floor = terrain.raycast(feet + Vec3::Y * 4., -Vec3::Y, 5.);
            floor.is_some_and(|p| (p.y - y).abs() < 0.4)
        })
    });
    let valid = match (ground, ceiling, top) {
        (Some(g), Some(c), Some(t)) => {
            world.report("window_floor_m", g.y);
            world.report("window_ceiling_m", c.y);
            world.report("window_top_m", t.y);
            (g.y - centre.y).abs() < 1. && c.y > g.y + 35. && t.y > c.y + 8.
        }
        _ => false,
    };
    world.check("road, roof and upper path in the same voxel column", valid);
    world.check("the window stays open through the headland", passage);
    world.check(
        "road grade and four metres of clearance across the causeway",
        route,
    );
}

/// `CONT_FIRES="x,z"`: the camps with a fire within 2 km of there, the nearest first, and no picture.
fn list_fires(near: &str, camps: &[solvane_game::encounters::Camp]) -> EngineResult<()> {
    let at: Vec<f32> = near.split(',').filter_map(|t| t.trim().parse().ok()).collect();
    let [x, z] = at[..] else { return Err(bad("CONT_FIRES: x,z")) };
    let mut fires: Vec<_> = camps.iter().filter(|c| c.has_a_fire()).map(|c| (flat::dist(c.at, [x, z]), c)).collect();
    fires.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (far, c) in fires.iter().take_while(|f| f.0 < 2000.0) {
        println!("{far:5.0} m  {:?}  {}", c.at, c.id);
    }
    Ok(())
}

/// Which view of a trail a frame shows.
fn trail_view(frame: u64, views: usize) -> usize {
    ((frame.saturating_sub(1) / num("CONT_HERO_FRAMES", 40.0).max(1.0) as u64) as usize).min(views - 1)
}

fn main() -> EngineResult<()> {
    let data = root().join("../../data");
    let area = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").map_err(bad)?);
    let view = setting("CONT_VIEW").unwrap_or_else(|| "fly".into());
    let base_c = if ["dive", "folk", "shot_list", "trail", "pocket_tour"].contains(&view.as_str()) {
        solvane_game::land::game_continent(&data, area.clone(), 8.0)?
    } else {
        solvane_game::land::continent(&data, "veridia", Some(area.clone()), 8.0)?
    };
    let pockets_plan =
        Arc::new(solvane_areas::pockets::PocketPlan::load(&data, "veridia", &base_c).map_err(bad)?);
    let unshaped = Arc::new(base_c.with_pockets(pockets_plan.clone()));
    let world_life =
        solvane_game::life_camps::plan_for_continent(&data, area.clone(), unshaped.clone())
            .map_err(bad)?;
    let mut camps = world_life.camps;
    // In `habitat_tour`, also add showcase `bandit_hide`, `waycamp`, and stone
    // `watch_post` sites (when no recipe places them yet) so all 4 camp stages
    // are visually calibrated on real Veridia terrain.
    if view == "habitat_tour" {
        add_showcase_camp_stages(&unshaped, &world_life.pockets, &mut camps);
    }
    let camp_pads = solvane_game::life_camps::camp_pads(&camps);
    let unshaped = Arc::try_unwrap(unshaped)
        .ok()
        .expect("sole owner of continent before attaching habitat pockets");
    let habitat_plan = Arc::new(solvane_areas::places::HabitatPocketPlan::compile(
        &unshaped,
        &world_life.pockets,
        &world_life.kinds,
        &camp_pads,
    ));
    let c = Arc::new(unshaped.with_habitat_pockets(habitat_plan.clone()));
    let fronts = solvane_areas::fronts::Front::load_all(&data.join("world/veridia"), &c.map).map_err(bad)?;
    let life = solvane_areas::life::LifeData::load(&data, &c.map).map_err(bad)?;
    let camp_plans = Arc::new(solvane_game::camps::world_plans(&camps, &fronts, &c));
    if let Some(p) = setting("CONT_FIRES") {
        return list_fires(&p, &camps);
    }
    let habitat_stops: Vec<(String, [f32; 2], f32, f32)> = if view == "habitat_tour" {
        build_habitat_tour_stops(&habitat_plan, &camps)
    } else {
        Vec::new()
    };
    if setting("CONT_DUMP_CAMERAS").is_some() {
        let ground = |p: [f32; 2]| c.height(p[0], p[1]);
        for pk in pockets_plan.pockets.iter().filter(|p| p.spec.discoverable) {
            let cy = ground(pk.spec.at);
            println!(
                "=== {} ({:?}) at={:?} center_y={:.2} actual_cy={:.2} water_center={:?} ===",
                pk.spec.id,
                pk.spec.kind,
                pk.spec.at,
                pk.center_y,
                cy,
                pockets_plan.water_level(pk.spec.at[0], pk.spec.at[1])
            );
            for stop in 0..3 {
                let (eye, look) = pocket_camera(pk, stop, &ground);
                let (yaw, pitch) = yaw_pitch(eye, look);
                let mut min_clear = f32::INFINITY;
                let mut worst_t = 0.0f32;
                for k in 1..20 {
                    let t = k as f32 / 20.0;
                    let p = eye.lerp(look, t);
                    let cl = p.y - ground([p.x, p.z]);
                    if cl < min_clear {
                        min_clear = cl;
                        worst_t = t;
                    }
                }
                println!(
                    "  stop {stop}: eye=({:.1},{:.1},{:.1}) g_eye={:.1} look=({:.1},{:.1},{:.1}) g_look={:.1} yaw={:.1} pitch={:.1} min_ray_clear={:.2}m@{:.2}",
                    eye.x, eye.y, eye.z, ground([eye.x, eye.z]),
                    look.x, look.y, look.z, ground([look.x, look.z]),
                    yaw, pitch, min_clear, worst_t
                );
            }
        }
        return Ok(());
    }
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
    let length: f32 = way.windows(2).map(|w| flat::dist(w[1], w[0])).sum();
    let (speed, height) = (num("CONT_SPEED", 40.0), num("CONT_HEIGHT", 8.0));
    let hour = num("CONT_HOUR", 15.5);
    let quality = match setting("CONT_QUALITY")
        .as_deref()
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("low") => Quality::Low,
        Some("medium") => Quality::Medium,
        Some("ultra") => Quality::Ultra,
        _ => Quality::High,
    };
    let mut trail = (view == "trail")
        .then(|| {
            let of = setting("CONT_TRAIL").unwrap_or_else(|| "cinderwick_the_brass_quays/cove_crate".into());
            solvane_game::trails::scene::TrailScene::new(&data, &c, &of).map_err(bad)
        })
        .transpose()?;
    let mut folk = (view == "folk").then(|| folk::Folk::load(&data, &camps)).transpose()?;
    let settings = Settings::default()
        .window(WIDTH, HEIGHT)
        .vsync(false)
        // CONT_STEP=0.1: long frames, so that steam and smoke have time to rise.
        .fixed_dt(num("CONT_STEP", 1.0 / 60.0));
    let settings = settings.quality(quality);
    let out = root().join("../../target/continent");
    std::fs::create_dir_all(&out).ok();
    let mut log = std::fs::File::create(out.join("frames.csv")).map_err(bad)?;
    writeln!(log, "t_s,x,z,region,frame_ms").ok();
    let mut flown = 0.0f32;
    let mut last = Instant::now();
    let mut per_region: BTreeMap<String, Vec<f32>> = BTreeMap::new();
    let mut last_eye: Option<Vec3> = None;
    let carries_lantern = setting("CONT_LANTERN").is_some_and(|v| v == "1");
    let mut shot_lantern: Option<LampId> = None;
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
    let mut weather_file =
        solvane_game::weather::WeatherFile::load(&data.join("world/veridia/weather.json"))
            .map_err(bad)?;
    weather_file.resolve_places(&c.map).map_err(bad)?;
    let weather_override = solvane_game::weather::WeatherOverride::from_env().map_err(bad)?;
    let mut weather_sys = solvane_game::weather::WeatherSystem::new(weather_file, weather_override);
    let suncoast_light = light.region("suncoast_downs").map_err(bad)?.clone();
    let base_air = suncoast_light
        .atmosphere
        .clone()
        .filter(|_| std::env::var("CONT_AIR").map_or(true, |v| v != "off"));
    let mut air_follow: Option<solvane_game::look::AirFollow> = None;
    let mut mist = solvane_game::look::MistFollow::default();
    let mut burning = solvane_game::camps::burning::Burning::default();
    let mut vents = vents::Vents::load(&data, &life, &area, &c)?;
    let mut snow = solvane_game::look::SnowFollow::new(light.snow.clone());
    let mut glade_fog = solvane_game::habitat_pockets::GladeFogFollow::default();
    let night_w = solvane_game::weather::sky_day_night(hour).0;
    let grade = suncoast_light.grade.at_night(night_w);
    let eye_brighter = suncoast_light.grade.eye_brighter_at_night(night_w);
    let moons: Vec<MoonSpec> = light
        .moons
        .iter()
        .map(solvane_game::sky_clock::moon_spec)
        .collect();
    let mut ambient = (view == "dive")
        .then(|| solvane_game::ambient::Ambient::new(area.clone(), c.clone(), 0x0501_7A2E))
        .transpose()?;
    // Volcanoes live by the world's clock: CONT_CLOCK is its second at the start.
    let mut volcanoes = solvane_game::volcano::VolcanoShow::new(c.clone());
    let mut clock_s = f64::from(num("CONT_CLOCK", 300.0));
    Engine::run_with_settings(
        "Solvane calibration: Veridia",
        settings,
        move |world, frame| {
            if frame.first {
                let start = Vec3::new(from[0], c.height(from[0], from[1]) + height, from[1]);
                let init_wx = weather_sys.sample(&c, hour, start, false);
                world.set_moons(moons.clone())?;
                world.set_physical_sky(Some(
                    PhysicalSky::at_hour(hour)
                        .with_weather(init_wx.sky_weather(base_air.is_some(), 0.0)),
                ));
                world.set_wind(init_wx.wind)?;
                world.set_eye_adaptation(Some(EyeAdaptation::default().range(1.0, eye_brighter)?));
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
                world.set_view_distance(if view == "habitat_tour" {
                    1400.0
                } else {
                    num("CONT_FAR", 6000.0)
                })?;
                world.set_camera_lens(num("CONT_FOV", FOV_Y), 0.1);
                let mut loader = solvane_game::land::LandLoader::new(
                    area.clone(),
                    Some(c.clone()),
                    Some(towns.map()),
                    false,
                    solvane_game::land::Wares::gather(true)?,
                )
                .with_camps(Arc::new(solvane_game::camps::CampGrounds::new(&camp_plans).with_vents(&life, &c.map)))
                .with_pockets(pockets_plan.clone())
                .with_habitat_pockets(habitat_plan.clone());
                if matches!(view.as_str(), "window" | "window_ride") {
                    let [x, z] = WINDOW_XZ;
                    let centre = Vec3::new(x, c.height(x, z), z);
                    let window = solvane_game::land::ChalkWindow::new(centre, BEARING, 1., 873);
                    loader = loader.with_chalk_window(window);
                }
                if view == "habitat_tour" {
                    loader = loader.with_content_distance(420.0);
                }
                let meshes = loop {
                    if let Some(stats) = loader.step(world, std::time::Duration::from_secs(3600))? {
                        break stats.piece_meshes;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(2));
                };
                let pocket_assets = loader.take_pocket_assets();
                let camp_props = loader.take_camp_props();
                pocket_world = Some(solvane_game::pockets::PocketWorld::spawn(
                    world,
                    pockets_plan.clone(),
                    pocket_assets.as_ref(),
                    &|x, z| c.drawn_height(x, z),
                )?);
                let dressed = solvane_game::camps::dress_with_props(
                    world,
                    &camp_plans,
                    &|x, z| c.height(x as f32, z as f32) as f64,
                    &c,
                    camp_props.as_ref(),
                )?;
                world.report("piece_meshes", meshes);
                world.report("habitat_pockets", habitat_plan.pockets.len());
                world.report("camp_fires", dressed.fires.len());
                burning = dressed.burning;
                world.report("route_m", length);
                world.report(
                    "bridges",
                    c.roads.iter().map(|r| r.bridges.len()).sum::<usize>(),
                );
            }
            let ms = last.elapsed().as_secs_f32() * 1000.0;
            frame_no += 1;
            last = Instant::now();
            // How far the sea has gone out (m).
            world.set_tide(-num("CONT_EBB", 0.));
            let ground = |p: [f32; 2]| c.height(p[0], p[1]);
            let (eye, look) = match view.as_str() {
                "window" => window_camera(frame_no, ground),
                "folk" => {
                    let folk = folk.as_mut().ok_or_else(|| bad("CONT_FOLK"))?;
                    if frame.first {
                        folk.spawn(world, &ground)?;
                    }
                    folk.shine(world, frame.time)?;
                    folk.view(&c, frame_no, &ground)
                }
                "trail" => {
                    let views = trail.as_ref().map_or(&[][..], |t| &t.views);
                    views[trail_view(frame_no, views.len())]
                }
                "window_ride" => {
                    if !frame.first {
                        flown += speed.max(1.) * frame.dt;
                    }
                    ride_camera(flown, ground)
                }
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
                "habitat_tour" => {
                    let per = num("CONT_STOP_FRAMES", 15.0).max(1.0) as u64;
                    let idx = ((frame_no.saturating_sub(1)) / per) as usize;
                    let idx = idx.min(habitat_stops.len().saturating_sub(1));
                    let (ref label, at, dist_m, yaw_deg) = habitat_stops[idx];
                    world.report("habitat_stop", label.as_str());
                    let (sn, cs) = yaw_deg.to_radians().sin_cos();
                    let ex = at[0] + sn * dist_m;
                    let ez = at[1] + cs * dist_m;
                    let elev = setting("CONT_EYE_HEIGHT")
                        .and_then(|s| s.parse::<f32>().ok())
                        .unwrap_or_else(|| (dist_m * 0.24).clamp(2.8, 7.5));
                    let eye = Vec3::new(ex, ground([ex, ez]).max(0.0) + elev, ez);
                    let look = Vec3::new(at[0], ground(at).max(0.0) + 1.4, at[1]);
                    (eye, look)
                }
                "shot_list" | "dive" => {
                    // Cameras one after another, CONT_HERO_FRAMES frames each:
                    // CONT_SHOTS="ex,ez,eye_m,lx,lz,look_m;..." (world x and z,
                    // heights over the ground there), for monuments and set views.
                    let shots: Vec<Vec<f32>> = setting("CONT_SHOTS")
                        .unwrap_or_default()
                        .split(';')
                        .map(|c| c.split(',').filter_map(|t| t.trim().parse().ok()).collect())
                        .filter(|v: &Vec<f32>| v.len() == 6)
                        .collect();
                    if shots.is_empty() {
                        return Err(bad("CONT_SHOTS: ex,ez,eye_m,lx,lz,look_m;..."));
                    }
                    let hero_f = num("CONT_HERO_FRAMES", 40.0).max(1.0) as u64;
                    let v = &shots[((frame_no.saturating_sub(1)) / hero_f) as usize % shots.len()];
                    let eye = Vec3::new(v[0], ground([v[0], v[1]]).max(0.0) + v[2], v[1]);
                    let look = Vec3::new(v[3], ground([v[3], v[4]]).max(0.0) + v[5], v[4]);
                    (eye, look)
                }
                "pocket_tour" if setting("CONT_POCKETS").is_some() => {
                    // Several pockets in one run: each hero view for CONT_HERO_FRAMES
                    // frames (shoot the last frame of each), so one start serves many.
                    let ids: Vec<String> = setting("CONT_POCKETS")
                        .unwrap_or_default()
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    let hero_f = num("CONT_HERO_FRAMES", 40.0).max(1.0) as u64;
                    let k = ((frame_no.saturating_sub(1)) / hero_f) as usize;
                    let pid = &ids[k.min(ids.len() - 1)];
                    let pk = pockets_plan
                        .find(pid)
                        .ok_or_else(|| bad(format!("no pocket {pid}")))?;
                    // CONT_HERO_STOP picks another stop (3: walking height, close).
                    pocket_camera(pk, num("CONT_HERO_STOP", 0.0) as usize, &ground)
                }
                "pocket_tour" => {
                    let pid = setting("CONT_POCKET").unwrap_or_else(|| to_id.clone());
                    let pk = pockets_plan
                        .find(&pid)
                        .ok_or_else(|| bad(format!("no pocket {pid}")))?;
                    let hero_f = num("CONT_HERO_FRAMES", 115.0).max(1.0) as u64;
                    let walk_f = num("CONT_WALK_FRAMES", 20.0).max(1.0) as u64;
                    let stop = if frame_no <= hero_f {
                        0
                    } else if frame_no <= hero_f + walk_f {
                        1
                    } else {
                        2
                    };
                    pocket_camera(pk, stop, &ground)
                }
                _ => {
                    let three = |name: &str| {
                        setting(name).and_then(|s| {
                            let n: Vec<f32> =
                                s.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                            (n.len() == 3).then(|| [n[0], n[1], n[2]])
                        })
                    };
                    if three("CONT_EYE").is_none() && three("CONT_LOOK").is_none() {
                        if let Some(pk) = pockets_plan.find(&to_id) {
                            pocket_camera(pk, 0, &ground)
                        } else {
                            let e = [way[0][0], way[0][1], 12.0];
                            let l = [to[0], to[1], 2.5];
                            (
                                Vec3::new(e[0], ground([e[0], e[1]]).max(0.0) + e[2], e[1]),
                                Vec3::new(l[0], ground([l[0], l[1]]).max(0.0) + l[2], l[1]),
                            )
                        }
                    } else {
                        let e = three("CONT_EYE").unwrap_or([way[0][0], way[0][1], 12.0]);
                        let l = three("CONT_LOOK").unwrap_or([to[0], to[1], 2.5]);
                        (
                            Vec3::new(e[0], ground([e[0], e[1]]).max(0.0) + e[2], e[1]),
                            Vec3::new(l[0], ground([l[0], l[1]]).max(0.0) + l[2], l[1]),
                        )
                    }
                }
            };
            let (yaw, pitch) = yaw_pitch(eye, look);
            world.look_first_person(eye, yaw, pitch);
            // CONT_LANTERN=1: the player's lantern at the camera's hip, for
            // shots under a roof (a tunnel is as dark here as in the game).
            if carries_lantern {
                let at = eye - Vec3::Y * 0.7;
                match shot_lantern {
                    Some(lamp) => world.set_lamp_position(lamp, at)?,
                    None => shot_lantern = Some(world.add_lamp(solvane_game::lantern::light(at))?),
                }
            }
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
            world.report("weather_outdoor_rain", wx.state.outdoor_rain);
            world.report(
                "weather_spot",
                wx.state.active_spot.as_deref().unwrap_or("none"),
            );
            world.report("weather_lightning", world.lightning_level());
            world.report("weather_lightning_peak", weather_sys.peak_lightning_level());
            world.report("weather_lightning_strikes", weather_sys.lightning_strikes());
            world.report("weather_wetness", world.wetness());
            world.report("weather_star_ash", wx.state.star_ash_intensity);
            world.report("weather_meteors", wx.active_meteors as u32);
            if let Some(pw) = pocket_world.as_mut() {
                pw.update(world, eye, hour, wx.state.star_ash_intensity, frame.dt)?;
            }
            let pocket_water = pockets_plan.water_tint_at(eye.x, eye.z).or_else(|| c.sea_water(eye.x, eye.z));
            solvane_game::look::WaterTint::follow_with_override(
                world,
                &light.water,
                c.regions_at(eye.x, eye.z)
                    .into_iter()
                    .map(|(r, w)| (c.map.regions[r].biome.as_str(), w)),
                pocket_water,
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
            // Inside a buried city, its own light, as the game gives it.
            let gloom = solvane_game::towns::hold_light(&c, eye - Vec3::Y);
            if gloom != world.under_land_light() {
                world.set_under_land_light(gloom)?;
            }
            mist.follow(world, &c, &light.mist, eye)?;
            snow.follow(world, &c, eye)?;
            glade_fog.follow(world, &c, eye)?;
            if let Some(base) = &base_air {
                let parts = c
                    .regions_at(eye.x, eye.z)
                    .map(|(r, w)| (light.air.get(&c.map.regions[r].biome).unwrap_or(base), w));
                let region_want =
                    solvane_game::look::Air::mix(parts).unwrap_or_else(|| base.clone());
                let pocket_want = pocket_world.as_ref().map_or(region_want.clone(), |pw| {
                    pw.pocket_air_blend(&region_want, eye)
                });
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
            if view != "habitat_tour" && towns.draw_now(world, eye)?.is_some() {
                towns_drawn += 1;
            }
            world.report("towns_drawn", towns_drawn);
            clock_s += f64::from(frame.dt);
            volcanoes.update(world, None, clock_s)?;
            burning.follow(world, solvane_game::lantern::night(hour), frame.dt)?;
            if let Some(vents) = &mut vents {
                vents.show(world, frame_no, frame.dt)?;
            }
            if let Some(life) = &mut ambient {
                life.update(world, eye - Vec3::Y * 1.35, hour, &[], frame.dt)?;
            }
            let jump = match view.as_str() {
                "window" => 1.,
                "dive" => 22.,
                "trail" => 40.,
                "folk" => 10.,
                _ => 200.,
            };
            if last_eye.is_none_or(|l| (l - eye).length() > jump) {
                let wait_s = match view.as_str() {
                    "habitat_tour" => 120.,
                    "dive" => 140.,
                    _ => 50.,
                };
                world.prepare_stream(wait_s);
                if view == "window" {
                    let [x, z] = WINDOW_XZ;
                    let centre = Vec3::new(x, c.height(x, z), z);
                    if (eye - centre).length() < 25. {
                        check_window(world, centre, ground);
                    }
                }
            }
            last_eye = Some(eye);
            if let Some(trail) = &mut trail {
                let k = trail_view(frame_no, trail.views.len());
                trail.update(world, k)?;
            }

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
            if (view == "fly" && flown >= length)
                || (view == "window_ride" && flown >= RIDE_LENGTH)
            {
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

/// Hero (stop 0) and two player-eye-height everyday views (stops 1 & 2, 2.5 m above ground)
/// for each Veridia micro-recipe pocket.
fn pocket_camera(
    pk: &solvane_areas::pockets::PlannedPocket,
    stop: usize,
    ground: &dyn Fn([f32; 2]) -> f32,
) -> (Vec3, Vec3) {
    use solvane_areas::pockets::PocketKind;
    let r = pk.spec.radius_m;
    let a = pk.spec.aspect.max(1.0);
    let (e_loc, e_h, l_loc, l_h): ([f32; 2], f32, [f32; 2], f32) = match (pk.spec.kind, stop) {
        // 1. The Crown-Scar: rim crest hero framing warning post + crater lake + shard, plus 2 eye-height shore walks.
        (PocketKind::CrownScar, 0) => ([r * 0.02, r * 0.72], 4.2, [0.0, -r * 0.05], 2.0),
        (PocketKind::CrownScar, 1) => ([-r * 0.68, -r * 0.30], 2.5, [0.0, 0.0], 1.8),
        (PocketKind::CrownScar, _) => ([r * 0.56, r * 0.36], 2.5, [-r * 0.10, r * 0.16], 1.8),
        // 2. Ochre Springs: foreground footbridge/cairn/lantern + cascading pools, plus 2 eye-height rim walks.
        (PocketKind::SteamingTerraces, 0) => ([-r * 0.18, r * 0.94], 5.2, [0.0, -r * 0.08], 1.6),
        (PocketKind::SteamingTerraces, 1) => {
            ([r * 0.64, r * 0.24], 2.5, [-r * 0.12, -r * 0.12], 1.6)
        }
        (PocketKind::SteamingTerraces, _) => {
            ([-r * 0.56, -r * 0.44], 2.5, [r * 0.10, r * 0.20], 1.8)
        }
        // 3. The Pale-Rot Hollow: rim hero framing mossy cart + bleached snags + hollow floor, plus 2 walks.
        // Inside the 14 m tree clearing (clear_trees_m), so no camera sits in a rim tree.
        (PocketKind::PaleRotGrove, 0) => ([0.0, r * 0.56], 3.8, [0.0, -r * 0.10], 2.0),
        (PocketKind::PaleRotGrove, 1) => ([-r * 0.38, -r * 0.16], 2.5, [r * 0.16, r * 0.22], 1.6),
        (PocketKind::PaleRotGrove, _) => ([r * 0.30, r * 0.34], 2.5, [-r * 0.18, -r * 0.18], 1.6),
        // 4. The Sheared Ring: entry stairs + lantern + full column ring, plus 2 eye-height walks.
        (PocketKind::UpdraftMonoliths, 0) => ([-1.2, 22.0], 3.5, [0.0, 0.0], 4.2),
        (PocketKind::UpdraftMonoliths, 1) => ([14.2, 4.0], 2.5, [-2.5, -2.0], 3.6),
        (PocketKind::UpdraftMonoliths, _) => ([-13.8, 5.5], 2.5, [2.0, -2.0], 3.5),
        // 5. The Star-Glass Thicket: side-lit NW rim framing cairn + alkali pan + glass trees + mesas, plus 2 walks.
        (PocketKind::GlassOrchard, 0) => ([-r * 0.42, -r * 0.84], 4.2, [r * 0.14, r * 0.14], 2.0),
        (PocketKind::GlassOrchard, 1) => ([r * 0.58, r * 0.36], 2.5, [-r * 0.15, -r * 0.10], 2.2),
        (PocketKind::GlassOrchard, _) => ([r * 0.48, -r * 0.56], 2.5, [-r * 0.16, r * 0.16], 2.0),
        // 6. The Cinder Swath: uphill warning post + downhill burn swath + fireweed margins, plus 2 walks.
        (PocketKind::WildfireScar, 0) => ([r * 0.08, -r * a * 0.72], 3.8, [0.0, r * a * 0.24], 2.2),
        (PocketKind::WildfireScar, 1) => (
            [-r * 0.58, -r * a * 0.22],
            2.5,
            [r * 0.15, r * a * 0.25],
            2.0,
        ),
        (PocketKind::WildfireScar, _) => (
            [r * 0.56, r * a * 0.34],
            2.5,
            [-r * 0.10, -r * a * 0.28],
            2.2,
        ),
        // Composed story pockets: a wider view from outside the dressing.
        // Big ones are seen from 30 m at most, so the landmark still reads.
        // CONT_HERO_K moves the hero camera in or out (times the radius), for
        // pockets in dense woods or hollows the default view cannot see into.
        (PocketKind::Composed, 0) => {
            let k = std::env::var("CONT_HERO_K")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.35);
            ([0.0, r.min(22.0) * k], 4.5, [0.0, 0.0], 1.5)
        }
        // Walking height, close, looking at the ground near the centre.
        (PocketKind::Composed, 3) => ([r.min(22.0) * 0.3, r.min(22.0) * 0.3], 1.7, [0.0, 0.0], 0.2),
        (PocketKind::Composed, 1) => (
            [r.min(22.0) * 1.1, -r.min(22.0) * 0.4],
            2.5,
            [0.0, 0.0],
            1.5,
        ),
        (PocketKind::Composed, _) => (
            [-r.min(22.0) * 1.1, -r.min(22.0) * 0.3],
            2.5,
            [0.0, 0.0],
            1.5,
        ),
    };
    let e_xz = pk.world_xz(e_loc[0], e_loc[1]);
    let l_xz = pk.world_xz(l_loc[0], l_loc[1]);
    let ey = ground(e_xz).max(0.0) + e_h;
    let ly = ground(l_xz).max(0.0) + l_h;
    (
        Vec3::new(e_xz[0], ey, e_xz[1]),
        Vec3::new(l_xz[0], ly, l_xz[1]),
    )
}
/// Ensure showcase `bandit_hide`, `waycamp`, and stone `watch_post` sites exist
/// during `CONT_VIEW=habitat_tour` so every camp stage can be shot on real
/// Veridia ground even before every faction recipe opts into them.
fn add_showcase_camp_stages(
    c: &solvane_areas::continent::Continent,
    pockets: &[solvane_areas::places::PlacedPocket],
    camps: &mut Vec<solvane_game::encounters::Camp>,
) {
    use solvane_game::encounters::{Camp, CampSite};
    let has_bandit = camps
        .iter()
        .any(|c| matches!(c.site, Some(CampSite::BanditHide { .. })));
    if !has_bandit {
        if let Some(pk) = pockets
            .iter()
            .find(|p| p.kind == "copse" || p.kind == "thicket")
        {
            camps.push(Camp::stage("showcase_bandit_hide", "Bandit Hide", pk.at, CampSite::BanditHide {
                    seed: 7001,
                    shelters: 2,
                    yaw_deg: 20.0,
                    faction: Some("red_briar_highwaymen".into()),
                }));
        }
    }
    let has_waycamp = camps
        .iter()
        .any(|c| matches!(c.site, Some(CampSite::Waycamp { .. })));
    if !has_waycamp {
        // Place a clean roadside waycamp along a gentle meadow stretch in Brambleford/Downs.
        if let Some(pk) = pockets
            .iter()
            .find(|p| p.kind == "glade" || p.kind == "wall_stub")
        {
            let at = [pk.at[0] + pk.radius_m + 24.0, pk.at[1] + 12.0];
            if c.map.on_land(at) {
                camps.push(Camp::stage("showcase_waycamp", "Patrol Waycamp", at, CampSite::Waycamp {
                        seed: 7002,
                        shelters: 2,
                        yaw_deg: 35.0,
                        faction: Some("valenport_yeomanry".into()),
                    }));
            }
        }
    }
    let has_stone_watch = camps.iter().any(|c| {
        matches!(
            &c.site,
            Some(CampSite::WatchPost { faction, .. })
                if !faction.as_deref().is_some_and(|f| f.contains("redjaw"))
        )
    });
    if !has_stone_watch {
        if let Some(pk) = pockets
            .iter()
            .find(|p| p.kind == "tor" || p.kind == "cairn")
        {
            let at = [pk.at[0] + pk.radius_m + 42.0, pk.at[1] - 18.0];
            if c.map.on_land(at) {
                camps.push(Camp::stage("showcase_stone_watch", "Hill Watch Post", at, CampSite::WatchPost {
                        seed: 7003,
                        yaw_deg: 15.0,
                        faction: Some("valenport_yeomanry".into()),
                        region: Some("suncoast_downs".into()),
                    }));
            }
        }
    }
}

/// Build camera stops `(label, target_xz, dist_m, cam_yaw_deg)` for
/// `CONT_VIEW=habitat_tour`. Set `CONT_HABITAT_KINDS` to a comma-separated
/// subset of kinds/stages (or omit for a default representative tour).
fn build_habitat_tour_stops(
    plan: &solvane_areas::places::HabitatPocketPlan,
    camps: &[solvane_game::encounters::Camp],
) -> Vec<(String, [f32; 2], f32, f32)> {
    use solvane_game::encounters::CampSite;
    let default_list = "barrow,tor,wall_stub,pond,spring,waterhole,fallen_giant,glade,acacia_island,gully,cairn,watch_post,bandit_hide,waycamp";
    let list = setting("CONT_HABITAT_KINDS").unwrap_or_else(|| default_list.into());
    let mut out = Vec::new();
    for raw in list.split(',') {
        let key = raw.trim();
        if key.is_empty() {
            continue;
        }
        match key {
            "watch_post" => {
                if let Some(c) = camps.iter().find(|c| {
                    matches!(
                        &c.site,
                        Some(CampSite::WatchPost { faction, .. })
                            if faction.as_deref().is_none_or(|f| f.contains("redjaw"))
                    )
                }) {
                    let yaw = match &c.site {
                        Some(CampSite::WatchPost { yaw_deg, .. }) => *yaw_deg + 25.0,
                        _ => 25.0,
                    };
                    out.push((format!("watch_post:{}", c.id), c.at, 13.0, yaw));
                }
            }
            "stone_watch" => {
                if let Some(c) = camps.iter().find(|c| c.id == "showcase_stone_watch") {
                    out.push(("stone_watch".into(), c.at, 12.0, 35.0));
                }
            }
            "bandit_hide" => {
                if let Some(c) = camps
                    .iter()
                    .find(|c| matches!(c.site, Some(CampSite::BanditHide { .. })))
                {
                    out.push((format!("bandit_hide:{}", c.id), c.at, 12.5, 42.0));
                }
            }
            "waycamp" => {
                if let Some(c) = camps
                    .iter()
                    .find(|c| matches!(c.site, Some(CampSite::Waycamp { .. })))
                {
                    out.push((format!("waycamp:{}", c.id), c.at, 14.5, 50.0));
                }
            }
            "bivouac" => {
                if let Some(c) = camps
                    .iter()
                    .find(|c| matches!(c.site, Some(CampSite::Bivouac { .. })))
                {
                    out.push((format!("bivouac:{}", c.id), c.at, 17.0, 35.0));
                }
            }
            "den" => {
                if let Some(pk) = plan.pockets.iter().find(|p| p.den) {
                    if let Some((dp, dyaw)) = pk.den_anchor() {
                        out.push((format!("den:{}", pk.id), dp, 9.5, dyaw + 20.0));
                    }
                }
            }
            kind => {
                // Prefer pockets with `den == true`, and for `tor` prefer one without
                // an overlapping camp scaffold so `tor_den` showcases a pure rocky tor.
                let has_camp = |pk: &solvane_areas::places::ResolvedHabitatPocket| {
                    camps
                        .iter()
                        .any(|c| flat::dist(c.at, pk.at) < pk.radius_m + 22.0)
                };
                let pk = plan
                    .pockets
                    .iter()
                    .find(|p| p.kind == kind && p.den && (kind != "tor" || !has_camp(p)))
                    .or_else(|| plan.pockets.iter().find(|p| p.kind == kind && p.den))
                    .or_else(|| plan.pockets.iter().find(|p| p.kind == kind));
                if let Some(pk) = pk {
                    let dist = match kind {
                        "cairn" | "spring" => (pk.radius_m * 1.9).clamp(9.0, 15.0),
                        "gully" => (pk.radius_m * 0.62).clamp(18.0, 30.0),
                        "dry_wash" => (pk.radius_m * 0.48).clamp(14.0, 22.0),
                        "barrow" => (pk.radius_m * 1.55).clamp(15.0, 24.0),
                        "fallen_giant" => (pk.radius_m * 1.18).clamp(11.5, 17.5),
                        "boulder_field" => (pk.radius_m * 1.38).clamp(17.0, 26.0),
                        _ => (pk.radius_m * 1.35).clamp(13.0, 26.0),
                    };
                    // Frame barrow doorway (+Z), spring runnel (+Z), dry_wash channel (+Z),
                    // and fallen_giant side-3/4 (+62 deg) cleanly at player walking height.
                    let yaw_off = match kind {
                        "fallen_giant" => 62.0,
                        "boulder_field" => 52.0,
                        "dry_wash" => 8.0,
                        _ => 24.0,
                    };
                    let yaw = (pk.yaw_deg + yaw_off).rem_euclid(360.0);
                    out.push((format!("{kind}:{}", pk.id), pk.at, dist, yaw));
                }
            }
        }
    }
    if out.is_empty() {
        out.push(("fallback".into(), [0.0, 0.0], 18.0, 30.0));
    }
    out
}
