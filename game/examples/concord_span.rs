//! The Concord Span by itself over its own channel: the bridge as the game
//! builds it, on a quick mesh of the real land, without streaming a town.
//!
//! `CONCORD_VIEWS=x,y,z>x,y,z;...` are cameras (eye, then what it looks at)
//! in metres from the bridge's northern foot, with y over the sea. Each is
//! held for `CONCORD_HOLD` frames (12). `CONCORD_HOUR` sets the clock (16.5).
//!
//! Shoot: `calibration/concord_span/README.md`.
use engine::prelude::*;
use engine::water::{HeightMapTerrain, Sea, Swell, Water, WaterLook, WaterRegion};
use solvane_areas::continent::Continent;

const DEFAULT: &str = "-130,14,300>0,34,240;-1,33.7,118>0,38,190;0,33.7,40>0,40,200";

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

fn views(raw: &str) -> EngineResult<Vec<(Vec3, Vec3)>> {
    raw.split(';')
        .map(|v| {
            let (eye, at) = v
                .split_once('>')
                .ok_or_else(|| bad(format!("{v:?}: use eye>target")))?;
            Ok((point(eye)?, point(at)?))
        })
        .collect()
}

/// The land and the sea bed round the bridge as one coloured mesh.
fn ground(c: &Continent, mid: Vec2, half: Vec2, step: f32) -> EngineResult<Mesh> {
    let sea = c.map.frame.sea_level_m;
    let (nx, nz) = ((half.x * 2. / step) as usize, (half.y * 2. / step) as usize);
    let mut m = Mesh::new();
    let mut ids = Vec::with_capacity((nx + 1) * (nz + 1));
    for j in 0..=nz {
        for i in 0..=nx {
            let (x, z) = (
                mid.x - half.x + i as f32 * step,
                mid.y - half.y + j as f32 * step,
            );
            let y = c.height(x, z);
            let id = m.add_point(Vec3::new(x, y, z))?;
            let dye = if y < sea + 2. {
                rgb(206, 186, 148)
            } else {
                rgb(112, 128, 82)
            };
            m.set_point_color(id, dye)?;
            ids.push(id);
        }
    }
    for j in 0..nz {
        for i in 0..nx {
            let k = j * (nx + 1) + i;
            m.add_quad(ids[k], ids[k + nx + 1], ids[k + nx + 2], ids[k + 1])?;
        }
    }
    Ok(m)
}

fn main() -> EngineResult<()> {
    let data = solvane_game::game_root().join("../data");
    let land = solvane_game::land::game_continent(&data, solvane_game::land::game_area()?, 8.)?;
    let views = views(&setting("CONCORD_VIEWS").unwrap_or_else(|| DEFAULT.into()))?;
    let hold: usize = setting("CONCORD_HOLD").map_or(Ok(12), |v| v.parse().map_err(bad))?;
    let hour: f32 = setting("CONCORD_HOUR").map_or(Ok(16.5), |v| v.parse().map_err(bad))?;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false);
    let mut foot = Vec3::ZERO;
    let mut n = 0;
    Engine::run_with_settings("concord_span", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(4000.)?;
            foot = solvane_game::towns::spawn_concord(world, &land)?;
            let sea = land.map.frame.sea_level_m;
            let mid = Vec2::new(foot.x, foot.z + 340.);
            world.spawn(ground(&land, mid, Vec2::new(700., 900.), 8.)?);
            let bed = HeightMapTerrain(|x, z| land.height(x, z));
            let half = Vec2::new(192., 384.);
            let mut water = Water::new(
                WaterRegion::new(mid - half, mid + half, 2., -60., 120.),
                &bed,
            )
            .with_look(WaterLook::ocean());
            water.flood_sea(sea);
            water.set_sea(Some(Sea::calm(sea).with_swell(Swell {
                height: 0.5,
                period: 7.,
                direction_deg: 250.,
            })));
            world.set_water(Some(water));
            foot.y = sea;
        }
        let (eye, at) = views[(n / hold.max(1)).min(views.len() - 1)];
        world.look_at_up(foot + eye, foot + at, Vec3::Y);
        n += 1;
        Ok(())
    })
}
