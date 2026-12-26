//! Inspect the actual installed machine from the five cameras in dungeon data.
use engine::ground_paint::MAX_GROUND_LAYERS;
use engine::grading::ColorGrade;
use engine::prelude::*;
use engine::stream::{StreamSettings, WorldGenerator, WorldStream};
use solvane_areas::dungeon::Warren;
use solvane_game::dungeon::{hoist::Shaft, DungeonLooks};
use solvane_areas::dungeon::HazardPhase;
use solvane_game::dungeon::delves::fissure::{Fissure, LiveFissure};
use solvane_game::look::{Grade, LightFile};
#[path = "great_shaft/lifecycle.rs"]
mod lifecycle;
/// The rooms shot with `SOLVANE_FORGE_WINGS`, six frames each, unless
/// `SOLVANE_FORGE_ROOMS` names others of the looks' views (with commas).
const ROOMS: &str = "scales,mill,pressure,furnace,heart";
/// A plain with the forge under it: the rooms as the streamed land draws them.
struct Hill(Warren);

impl WorldGenerator for Hill {
    fn height(&self, _: f32, _: f32) -> f32 {
        160.
    }
    fn density(&self, p: Vec3, ground: f32) -> f32 {
        self.0.carve(p.to_array(), ground - p.y)
    }
    fn carved_below(&self, min: Vec2, max: Vec2) -> Option<f32> {
        self.0.carved_below(min.into(), max.into())
    }
    fn paint(&self, _: f32, _: f32) -> [f32; MAX_GROUND_LAYERS] {
        std::array::from_fn(|i| f32::from(u8::from(i == 0)))
    }
}

fn land(w: &Warren) -> EngineResult<WorldStream> {
    let layers = linings(w)?;
    let near = StreamSettings { view_distance: 300., far_view_distance: 300., ..Default::default() };
    Ok(WorldStream::new(Hill(w.clone()), near)
        .with_terrain(move |t| t.with_ground_layers(Some(layers.clone()))))
}

/// The game's grade by day, and its eye as far open as this place lets it.
fn as_the_eye_sees(world: &mut World, look: &DungeonLooks, grade: &Grade) -> EngineResult<()> {
    let eye = EyeAdaptation::default().range(1., look.eye_brighter_stops)?;
    let settled = eye.compensation_stops() + look.eye_compensation_stops;
    world.set_eye_adaptation(Some(eye.compensation(settled)?));
    world.set_color_grade(ColorGrade {
        exposure: grade.exposure,
        contrast: grade.contrast,
        saturation: grade.saturation,
        temperature: grade.temperature,
        shadows: Vec3::from_array(grade.shadows),
        highlights: Vec3::from_array(grade.highlights),
        vignette: grade.vignette,
        colors: grade.color_mix(),
        ..ColorGrade::default()
    })
}

/// The game's own walls and floors for this place and its wings, by the boxes
/// of the warren (the last that holds a point wins).
fn linings(w: &Warren) -> EngineResult<GroundLayers> {
    let sets = [
        ("forge_basalt", 4.),
        ("forge_flags", 4.),
        ("clinker_wall", 3.),
        ("scorched_earth", 3.),
        ("boiler_plate", 3.5),
    ];
    let layers = (sets.iter())
        .map(|&(set, tile_m)| {
            let mut layer = TextureLayer::load(solvane_game::land::textures_dir().join(set), tile_m)?;
            layer.limit_texture_size(1024);
            Ok(layer)
        })
        .collect::<EngineResult<Vec<_>>>()?;
    let forge = UnderLand { walls: 0, floors: 1 };
    let mut layers = GroundLayers::new(layers)?.with_under_land(forge)?;
    for (name, min, max) in w.linings() {
        let under = match name {
            "ember_rift" | "cold_slag" => UnderLand { walls: 2, floors: 3 },
            "machine_iron" => UnderLand { walls: 4, floors: 1 },
            _ => forge,
        };
        layers = layers.with_under_land_within(under, min.into(), max.into())?;
    }
    Ok(layers)
}

/// The vents of the dungeon, as the game lays them.
fn burst_floors(world: &mut World, w: &Warren) -> EngineResult<Vec<LiveFissure>> {
    let stone = solvane_game::dungeon::delves::cut_stone()?;
    (w.fittings.hazards.iter())
        .map(|h| {
            let c = Vec3::from_array(h.center);
            let floor = |x: f32, z: f32| w.drawn_floor(x, c.y, z);
            Fissure::prepare(&h.id, c, h.radius_m, &floor, &stone)?.place(world, rgb(130, 123, 118))
        })
        .collect()
}

fn main() -> EngineResult<()> {
    let dir = solvane_game::game_root().join("../data");
    let id = "sunken_forge_of_bel_khaz";
    let w = Warren::load(&dir.join("dungeons"), id)
        .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    let look = DungeonLooks::for_warren(&dir.join("looks/dungeons"), &w)?;
    let light = LightFile::load(&dir.join("looks/light.json")).map_err(EngineError::InvalidValue)?;
    let grade = light.regions["suncoast_downs"].grade.clone();
    let mut shaft = Shaft::new(&w, &look)?;
    if engine::env::is_set("SOLVANE_SHAFT_PROBE") {
        return lifecycle::measure(shaft);
    }
    let wings = engine::env::flag("SOLVANE_FORGE_WINGS", false);
    let rooms = engine::env::text("SOLVANE_FORGE_ROOMS").unwrap_or_else(|| ROOMS.into());
    let rooms: Vec<String> = rooms.split(',').map(str::to_owned).collect();
    let ride = !wings && engine::env::flag("SOLVANE_SHAFT_RIDE", false);
    let props = if wings {
        Some(solvane_game::dungeon::DungeonProps::load(
            &look,
            &solvane_game::game_root().join("assets/props"),
        )?)
    } else {
        None
    };
    // Keep the shaft cutaway mode free of rock for inspection.
    let mut rock = if ride {
        let mut terrain = VoxelTerrain::new(engine::advanced::Volume::new(1.0));
        if ride {
            // Include the sump floor and vault behind the two open turns.
            terrain.generate(
                shaft.origin - Vec3::new(42., 59., 42.),
                shaft.origin + Vec3::new(42., 35., 42.),
                |p| w.carve(p.to_array(), 160. - p.y),
            );
        }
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
    let lap_frames = engine::env::number::<u32>("SOLVANE_SHAFT_LAP_FRAMES")
        .filter(|n| *n > 0);
    let tour = engine::env::flag("SOLVANE_SHAFT_TOUR", false);
    // Keep the same camera path for a stationary machinery comparison.
    let stationary = engine::env::flag("SOLVANE_SHAFT_STATIC", false);
    let mut time = 0.;
    let mut embers = vec![];
    let mut vents = vec![];
    Engine::run_with_settings("Great Shaft", settings, move |world, frame| {
        if frame.first {
            world.set_sun((-0.35, 0.68, 0.9), 0.18);
            if wings {
                // The rooms lie deep under the land, out of the sun.
                world.set_sun_color(Vec3::ZERO);
                as_the_eye_sees(world, &look, &grade)?;
            }
            world.set_camera_lens(68., 0.04);
            if let Some(terrain) = rock.take() {
                world.place_prepared(terrain, Place::new(0., 0., 0.))?;
            }
            if wings {
                world.set_stream(Some(land(&w)?))?;
                world.set_under_land_light(Some(look.gloom.light()))?;
            }
            if let Some(props) = &props {
                embers = solvane_game::dungeon::spawn_dungeon(
                    world,
                    &w,
                    &look,
                    props,
                    &|_, _| 160.,
                    &Default::default(),
                )?
                .embers;
                vents = burst_floors(world, &w)?;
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
            rooms[(n / 6).min(rooms.len() - 1)].as_str()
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
        if wings && n % 6 == 0 {
            world.prepare_stream(60.);
        }
        for e in &mut embers {
            e.sync(world)?;
        }
        // A picture each of a vent that smoulders, warns and burns.
        let phase = [HazardPhase::Active(0.4), HazardPhase::Dormant, HazardPhase::Warning(0.7)][(n / 6) % 3];
        for v in &mut vents {
            v.sync(world, phase, time)?;
        }
        n += 1;
        Ok(())
    })
}
