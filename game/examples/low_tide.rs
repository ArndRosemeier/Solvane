//! A bed the lowest tide leaves, by itself: the cave, the old ship and the
//! chest as the game builds them, on a quick mesh of the real shore, with the
//! sea drawn back or in.
//!
//! `TIDE_SHORE=<id of data/events.json>` (the first), `TIDE_OUT=0|1` (1: the
//! sea is out), `TIDE_OPEN=0|1` (0: the chest is shut), `TIDE_HOUR` (9.5).
//! `TIDE_VIEWS=x,y,z>x,y,z;...`: the camera and what it looks at in the cave's
//! own metres: across, up from the ground there, and out towards the beach.
//! Each is held for `TIDE_HOLD` frames (12).
//!
//! Shoot: `calibration/world_events/README.md`.
use engine::prelude::*;
use engine::water::{HeightMapTerrain, Sea, Surf, Swell, Water, WaterLook, WaterRegion};
use solvane_areas::continent::Continent;
use solvane_game::events::shore;

const DEFAULT: &str = "10,1.8,44>-6,1,0;0.5,1.7,13>0,1,-2;0.4,1.7,4>0,0.4,-1;-14,1.7,20>-24,1.5,0;30,9,60>-8,0,-6";
/// Half the side of the shore that is laid out, m.
const HALF: f32 = 110.0;

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn number(name: &str, or: f32) -> EngineResult<f32> {
    setting(name).map_or(Ok(or), |v| v.parse().map_err(bad))
}

fn point(raw: &str) -> EngineResult<Vec3> {
    let n: Vec<f32> = raw.split(',').map(|n| n.trim().parse().map_err(bad)).collect::<EngineResult<_>>()?;
    match n[..] {
        [x, y, z] => Ok(Vec3::new(x, y, z)),
        _ => Err(bad(format!("{raw:?}: use x,y,z"))),
    }
}

/// The shore as one mesh: turf above, sand below, dark where the sea has been.
fn ground(c: &Continent, mid: Vec2, step: f32) -> EngineResult<Mesh> {
    let n = (HALF * 2.0 / step) as usize;
    let sea = c.map.frame.sea_level_m;
    let mut m = Mesh::new();
    let mut ids = Vec::with_capacity((n + 1) * (n + 1));
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (mid.x - HALF + i as f32 * step, mid.y - HALF + j as f32 * step);
            let y = c.drawn_height(x, z);
            let id = m.add_point(Vec3::new(x, y, z))?;
            let dry = rgb(96, 118, 58).lerp(rgb(255, 250, 240), c.beach(x, z, y, 0.0));
            let wet = solvane_base::ease::smoothstep(0.4, -0.2, y - sea);
            m.set_point_color(id, dry.lerp(rgb(150, 138, 120), wet))?;
            ids.push(id);
        }
    }
    for j in 0..n {
        for i in 0..n {
            let k = j * (n + 1) + i;
            m.add_quad(ids[k], ids[k + n + 1], ids[k + n + 2], ids[k + 1])?;
        }
    }
    TextureLayer::load(solvane_game::land::textures_dir().join("beach_sand"), 2.6)?.apply_triplanar(&mut m)?;
    Ok(m)
}

fn main() -> EngineResult<()> {
    let data = solvane_game::game_root().join("../data");
    let rules = solvane_rules::Rules::load(&data).map_err(bad)?;
    let land = solvane_game::land::game_continent(&data, solvane_game::land::game_area()?, 8.0)?;
    let tide = &rules.events.tide;
    let id = setting("TIDE_SHORE").unwrap_or_else(|| tide.shores[0].id.clone());
    let bared = tide.shores.iter().find(|s| s.id == id).ok_or_else(|| bad(format!("no shore `{id}`")))?.clone();
    let [x, z, yaw] = bared.cave;
    let mid = Vec2::new(x, z);
    let out = Vec2::from(solvane_base::flat::toward(yaw));
    let over = |p: Vec3| {
        let at = mid + Vec2::new(out.y, -out.x) * p.x + out * p.z;
        Vec3::new(at.x, land.drawn_height(at.x, at.y) + p.y, at.y)
    };
    let views: Vec<(Vec3, Vec3)> = setting("TIDE_VIEWS")
        .unwrap_or_else(|| DEFAULT.into())
        .split(';')
        .map(|v| {
            let (eye, to) = v.split_once('>').ok_or_else(|| bad(format!("{v:?}: use eye>target")))?;
            Ok((over(point(eye)?), over(point(to)?)))
        })
        .collect::<EngineResult<_>>()?;
    let hold = number("TIDE_HOLD", 12.0)? as usize;
    let hour = number("TIDE_HOUR", 9.5)?;
    let open = number("TIDE_OPEN", 0.0)? as usize;
    let sea = land.map.frame.sea_level_m - number("TIDE_OUT", 1.0)? * tide.drops_m;
    let foot = over(Vec3::ZERO);
    let mut n = 0;
    let settings = Settings::default().window(1280, 720).quality(Quality::High).vsync(false).audio(false);
    Engine::run_with_settings("lowest tide", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(2000.0)?;
            world.spawn(ground(&land, mid, 1.0)?);
            solvane_game::land::strand::spawn(world, &land, mid - HALF, mid + HALF)?;
            let built = shore::build(&land, &bared)?;
            for (mesh, place, _) in built.parts {
                world.place_prepared(mesh, place)?;
            }
            engine::living_lights::LivingLights::new().add_ceiling(world, built.lights)?;
            world.add_lamp(built.lamp)?;
            for (mesh, places) in shore::chest(foot, yaw)? {
                world.place_prepared(mesh, places[open.min(1)])?;
            }
            let bed = HeightMapTerrain(|x, z| land.drawn_height(x, z));
            let mut water = Water::new(WaterRegion::new(mid - HALF, mid + HALF, 1.0, -60.0, 60.0), &bed)
                .with_look(WaterLook::ocean());
            water.flood_sea(sea);
            water.set_sea(Some(
                Sea::calm(sea)
                    .with_swell(Swell { height: 0.5, period: 7.0, direction_deg: 250.0 })
                    .with_surf(Surf { height: 0.6, period: 7.0 }),
            ));
            world.set_water(Some(water));
        }
        let (eye, to) = views[(n / hold.max(1)).min(views.len() - 1)];
        world.look_at_up(eye, to, Vec3::Y);
        n += 1;
        Ok(())
    })
}
