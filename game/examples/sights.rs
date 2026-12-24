//! One landmark by itself on a paved square: the steam clock, the ore mine
//! and their kin as the game builds them, with their moving parts, lamps and
//! fire, without a town or a streamed land round them.
//!
//! `SIGHT=<name>` picks it ([`solvane_game::towns::Sight`]). `SIGHT_VIEWS=x,y,z>x,y,z;...`
//! are cameras (eye, then what it looks at) in metres from its foot, each
//! held for `SIGHT_HOLD` frames (12). `SIGHT_HOUR` sets the clock (10.15),
//! `SIGHT_STEP` the seconds from frame to frame (1/60), `SIGHT_SECONDS` how
//! long the world has run (what the geyser and the merry-go-round go by).
//! `SIGHT_GONG=1` strikes the war gong as the run begins.
//! `SIGHT_PLAN=<town>` prints that town's plan as JSON instead: its market,
//! streets, houses, fixtures and where its people stand.
//! `SIGHT_GROUND=x,z,reach,step` prints the height of the drawn ground round a
//! place of the world, row by row northwards to southwards, to find level ground.
//!
//! Shoot: `calibration/sights/README.md`.
use engine::prelude::*;
use solvane_game::towns::{MapTowns, Moment, Sight};
use solvane_rules::Rules;
use std::sync::Arc;

const DEFAULT: &str = "0,1.7,14>0,4.5,0;-9,1.7,9>0,4,0;3,1.7,6>0,3,0;-14,9,-14>0,4,0";

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn point(raw: &str) -> EngineResult<Vec3> {
    let n: Vec<f32> = raw.split(',').map(|n| n.trim().parse().map_err(bad)).collect::<EngineResult<_>>()?;
    match n[..] {
        [x, y, z] => Ok(Vec3::new(x, y, z)),
        _ => Err(bad(format!("{raw:?}: use x,y,z"))),
    }
}

fn views(raw: &str) -> EngineResult<Vec<(Vec3, Vec3)>> {
    raw.split(';')
        .map(|v| {
            let (eye, at) = v.split_once('>').ok_or_else(|| bad(format!("{v:?}: use eye>target")))?;
            Ok((point(eye)?, point(at)?))
        })
        .collect()
}

fn plan(town: &str) -> EngineResult<()> {
    let data = solvane_game::game_root().join("../data");
    let land = Arc::new(solvane_game::land::game_continent(&data, solvane_game::land::game_area()?, 8.)?);
    let towns = MapTowns::new(land.clone());
    let planned = towns.plan_of(town).ok_or_else(|| bad(format!("no town {town}")))?;
    let p = &planned.plan;
    let rules = Rules::load(data.clone()).map_err(bad)?;
    let book = solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), &rules).map_err(bad)?;
    let posts = solvane_game::townsfolk::town_posts(p, &book, town, &land.map).map_err(bad)?;
    let height = |x: f64, z: f64| land.height(x as f32, z as f32);
    let out = serde_json::json!({
        "centre": p.centre, "ground_y": height(p.centre[0], p.centre[1]), "market": p.market, "outline": p.outline,
        "arrival": solvane_game::gate::market_spot(p).ok(),
        "streets": p.streets.iter().map(|s| (format!("{:?}", s.kind), s.pts.clone())).collect::<Vec<_>>(),
        "houses": p.buildings.iter().map(|b| (format!("{:?}", b.kind), b.poly.clone())).collect::<Vec<_>>(),
        "fixtures": p.fixtures.iter().filter(|f| f.building.is_none())
            .map(|f| (format!("{:?}", f.kind), f.x, f.z)).collect::<Vec<_>>(),
        "pieces": p.fortress.iter().flat_map(|f| &f.pieces).map(|c| (format!("{:?}", c.kind), c.x, c.z)).collect::<Vec<_>>(),
        "people": posts.iter().map(|(who, at)| (who.id.clone(), at.spot)).collect::<Vec<_>>(),
    });
    println!("{out}");
    Ok(())
}

fn ground(raw: &str) -> EngineResult<()> {
    let n: Vec<f32> = raw.split(',').map(|n| n.trim().parse().map_err(bad)).collect::<EngineResult<_>>()?;
    let [x, z, reach, step] = n[..] else { return Err(bad("SIGHT_GROUND: use x,z,reach,step")) };
    let data = solvane_game::game_root().join("../data");
    let land = solvane_game::land::game_continent(&data, solvane_game::land::game_area()?, 8.)?;
    let k = (reach / step.max(0.1)) as i32;
    for j in -k..=k {
        let row: Vec<String> = (-k..=k).map(|i| format!("{:7.1}", land.drawn_height(x + i as f32 * step, z + j as f32 * step))).collect();
        println!("{:8.0} {}", z + j as f32 * step, row.join(""));
    }
    Ok(())
}

fn paving() -> EngineResult<Mesh> {
    let mut m = Shape::box_at((0., -0.25, 0.), (400., 0.5, 600.), rgb(255, 255, 255))?;
    let set = solvane_game::land::textures_dir().join("mossy_flags");
    TextureLayer::load(set, 3.)?.apply_triplanar(&mut m)?;
    Ok(m)
}

fn main() -> EngineResult<()> {
    if let Some(town) = setting("SIGHT_PLAN") {
        return plan(&town);
    }
    if let Some(at) = setting("SIGHT_GROUND") {
        return ground(&at);
    }
    let name = setting("SIGHT").ok_or_else(|| bad("set SIGHT to a landmark's name"))?;
    let views = views(&setting("SIGHT_VIEWS").unwrap_or_else(|| DEFAULT.into()))?;
    let hold: usize = setting("SIGHT_HOLD").map_or(Ok(12), |v| v.parse().map_err(bad))?;
    let hour: f64 = setting("SIGHT_HOUR").map_or(Ok(10.15), |v| v.parse().map_err(bad))?;
    let rules = Rules::load(solvane_game::game_root().join("../data")).map_err(bad)?;
    let start_s = rules.world.world_s_at(3, hour);
    let mut clock_s = start_s;
    let from: Option<f64> = setting("SIGHT_SECONDS").map(|v| v.parse().map_err(bad)).transpose()?;
    let gong = setting("SIGHT_GONG").is_some();
    let step: f32 = setting("SIGHT_STEP").map_or(Ok(1. / 60.), |v| v.parse().map_err(bad))?;
    let settings = Settings::default().window(1280, 720).quality(Quality::High).vsync(false).fixed_dt(step);
    let mut sight = None;
    let mut n = 0;
    Engine::run_with_settings("sights", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour as f32)));
            world.set_view_distance(600.)?;
            world.spawn(paving()?);
            sight = Some(Sight::spawn(world, &name, Place::default())?);
        }
        clock_s += f64::from(frame.dt);
        let mut now = Moment::of(&rules.world, clock_s);
        if let Some(from) = from {
            now.seconds = from + clock_s - start_s;
        }
        if gong {
            now.gong = Some((clock_s - start_s) as f32);
        }
        let daylight = solvane_game::town_cats::daylight(now.hours as f32);
        if let Some(sight) = &mut sight {
            sight.tick(world, frame.dt, daylight, now)?;
        }
        let (eye, at) = views[(n / hold.max(1)).min(views.len() - 1)];
        world.look_at_up(eye, at, Vec3::Y);
        n += 1;
        Ok(())
    })
}
