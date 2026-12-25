//! What the sea leaves on Salvage Beach, by itself: the finds as the game
//! lays them on a quick mesh of the real land, with the sea and its surf.
//!
//! `STRAND_VIEWS=x,y,z>x,y,z;...` are cameras (eye, then what it looks at) in
//! metres from the place on the map, with y over the sand under the eye and
//! under the target. Each is held for `STRAND_HOLD` frames (12).
//! `STRAND_HOUR` sets the clock (16.5).
//!
//! Shoot: `calibration/strand/README.md`.
use engine::prelude::*;
use engine::water::{HeightMapTerrain, Sea, Surf, Swell, Water, WaterLook, WaterRegion};
use solvane_areas::{continent::Continent, monuments::MonumentPlan};

const DEFAULT: &str = "0,1.8,40>-14,0.5,60;-20,5,60>5,0,0;4,2,-20>4,0.6,-34";
/// Half the side of the shore that is laid out, m.
const HALF: f32 = 110.;

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn point(raw: &str) -> EngineResult<Vec3> {
    let n: Vec<f32> = raw
        .split(',')
        .map(|n| n.trim().parse().map_err(bad))
        .collect::<EngineResult<_>>()?;
    match n[..] {
        [x, y, z] => Ok(Vec3::new(x, y, z)),
        _ => Err(bad(format!("{raw:?}: use x,y,z"))),
    }
}

/// The shore as one mesh, sand below and turf above, `step` metres a cell.
fn ground(c: &Continent, mid: Vec2, half: f32, step: f32) -> EngineResult<Mesh> {
    let n = (half * 2. / step) as usize;
    let mut m = Mesh::new();
    let mut ids = Vec::with_capacity((n + 1) * (n + 1));
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (
                mid.x - half + i as f32 * step,
                mid.y - half + j as f32 * step,
            );
            let y = c.height(x, z);
            let id = m.add_point(Vec3::new(x, y, z))?;
            let sand = c.beach(x, z, y, 0.);
            m.set_point_color(id, rgb(96, 118, 58).lerp(rgb(255, 250, 240), sand))?;
            ids.push(id);
        }
    }
    for j in 0..n {
        for i in 0..n {
            let k = j * (n + 1) + i;
            m.add_quad(ids[k], ids[k + n + 1], ids[k + n + 2], ids[k + 1])?;
        }
    }
    let sand = TextureLayer::load(solvane_game::land::textures_dir().join("beach_sand"), 2.6)?;
    sand.apply_triplanar(&mut m)?;
    Ok(m)
}

fn main() -> EngineResult<()> {
    let data = solvane_game::game_root().join("../data");
    let land = solvane_game::land::game_continent(&data, solvane_game::land::game_area()?, 8.)?;
    let place = land
        .map
        .places
        .iter()
        .find(|p| p.id == "salvage_beach")
        .ok_or_else(|| bad("no Salvage Beach"))?;
    let mid = Vec2::from(place.at);
    let on_sand = |p: Vec3| {
        let (x, z) = (mid.x + p.x, mid.y + p.z);
        Vec3::new(
            x,
            land.height(x, z).max(land.map.frame.sea_level_m) + p.y,
            z,
        )
    };
    let mut plan = MonumentPlan::load(&data, &land.map.id, &land).map_err(|e| bad(e.0))?;
    plan.monuments.retain(|m| m.place == place.id);
    let looks = solvane_game::land::Looks::load(&solvane_game::land::textures_dir())?;
    let built = solvane_game::monuments::build(&plan, &looks, &|_| f32::NEG_INFINITY)?;
    let salvage: Vec<(Mesh, Place)> = built.into_iter().flat_map(|m| m.meshes).collect();
    let views: Vec<(Vec3, Vec3)> = setting("STRAND_VIEWS")
        .unwrap_or_else(|| DEFAULT.into())
        .split(';')
        .map(|v| {
            let (eye, at) = v
                .split_once('>')
                .ok_or_else(|| bad(format!("{v:?}: use eye>target")))?;
            Ok((on_sand(point(eye)?), on_sand(point(at)?)))
        })
        .collect::<EngineResult<_>>()?;
    let hold: usize = setting("STRAND_HOLD").map_or(Ok(12), |v| v.parse().map_err(bad))?;
    let hour: f32 = setting("STRAND_HOUR").map_or(Ok(16.5), |v| v.parse().map_err(bad))?;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false);
    let mut n = 0;
    Engine::run_with_settings("strand", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(2000.)?;
            world.spawn(ground(&land, mid, HALF, 1.)?);
            let laid = solvane_game::land::strand::spawn(world, &land, mid - HALF, mid + HALF)?;
            world.report("finds", laid as u32);
            for (mesh, at) in &salvage {
                let id = world.spawn(mesh.clone());
                world.set_place(id, *at)?;
            }
            let bed = HeightMapTerrain(|x, z| land.height(x, z));
            let mut water = Water::new(
                WaterRegion::new(mid - HALF, mid + HALF, 1., -60., 60.),
                &bed,
            )
            .with_look(WaterLook::ocean());
            let sea = land.map.frame.sea_level_m;
            water.flood_sea(sea);
            water.set_sea(Some(
                Sea::calm(sea)
                    .with_swell(Swell {
                        height: 0.5,
                        period: 7.,
                        direction_deg: 250.,
                    })
                    .with_surf(Surf {
                        height: 0.85,
                        period: 7.,
                    }),
            ));
            world.set_water(Some(water));
        }
        let (eye, at) = views[(n / hold.max(1)).min(views.len() - 1)];
        world.look_at_up(eye, at, Vec3::Y);
        n += 1;
        Ok(())
    })
}
