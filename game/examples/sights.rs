//! One landmark by itself on a paved square: the steam clock, the ore mine
//! and their kin as the game builds them, with their moving parts, lamps and
//! fire, without a town or a streamed land round them.
//!
//! `SIGHT=<name>` picks it ([`solvane_game::towns::Sight`]). `SIGHT_VIEWS=x,y,z>x,y,z;...`
//! are cameras (eye, then what it looks at) in metres from its foot, each
//! held for `SIGHT_HOLD` frames (12). `SIGHT_HOUR` sets the clock (10.15),
//! `SIGHT_STEP` the seconds from frame to frame (1/60), `SIGHT_SECONDS` how
//! long the world has run (what the geyser and the merry-go-round go by).
//! `SIGHT_GONG=1` strikes the war gong as the run begins, `SIGHT_KNOCK=<dance 0 to 2>`
//! knocks at the palace's cupboard.
//! `SIGHT_DONE=th_supper,...` are quests the onlooker has done, `SIGHT_LEAD=x,y,z`
//! is where the errand they follow leads; they stand under the camera
//! (`SIGHT=thirteenth_hour`).
//! `SIGHT_WALK=1` moves the camera evenly from each view to the next over
//! `SIGHT_HOLD` frames instead of cutting. `SIGHT_ONLOOKER=x,y,z;...`
//! says for each view where the onlooker's feet are, when they are not under
//! the camera (they walk along with it).
//! `SIGHT_PLAN=<town>` prints that town's plan as JSON instead: its market,
//! streets, houses, fixtures and where its people stand.
//! `SIGHT_GROUND=x,z,reach,step` prints the height of the drawn ground round a
//! place of the world, row by row northwards to southwards, to find level ground.
//!
//! `SIGHT=way_spire` forges a Loom-Key in a Way-Spire from the first frame on.
//! `SIGHT=gravestones` shows the stones set up where a player fell.
//! `SIGHT=fallen_sand` (`fallen_chalk`) shows every loose block, slab and piece
//! of that stone.
//! `SIGHT=solkara` shows Solkara's great stair and its lava on a quick mesh of
//! the real land round `SIGHT_ROUND=x,z` (-1285,4360). Views are places of the
//! world then, with y over the ground under them.
//!
//! Shoot: `calibration/sights/README.md`.
use engine::prelude::*;
use solvane_game::fx::SpellFx;
use solvane_game::host::TravelNode;
use solvane_game::portals::{spawn_monuments, PortalLooks, Stone};
use solvane_areas::continent::Continent;
use solvane_game::towns::{MapTowns, Moment, Onlooker, Sight};
use solvane_rules::data::TravelNetwork;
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

/// The land and the sea round `mid`, a metre a cell.
fn spawn_land(world: &mut World, land: &Continent, mid: Vec2) -> EngineResult<()> {
    const HALF: usize = 95;
    let n = HALF * 2;
    let mut m = Mesh::new();
    let mut ids = vec![];
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (mid.x - HALF as f32 + i as f32, mid.y - HALF as f32 + j as f32);
            let id = m.add_point(Vec3::new(x, land.drawn_height(x, z), z))?;
            m.set_point_color(id, rgb(150, 176, 110))?;
            ids.push(id);
        }
    }
    for k in (0..n * (n + 1)).filter(|k| k % (n + 1) < n) {
        m.add_quad(ids[k], ids[k + n + 1], ids[k + n + 2], ids[k + 1])?;
    }
    let set = solvane_game::land::textures_dir().join("mossy_flags");
    TextureLayer::load(set, 3.)?.apply_triplanar(&mut m)?;
    world.spawn(m);
    let sea = land.map.frame.sea_level_m - 0.25;
    world.spawn(Shape::box_at((mid.x, sea, mid.y), (900., 0.5, 900.), rgb(38, 92, 110))?);
    Ok(())
}

/// A Way-Spire on the square, and the effects to forge a Loom-Key in it with.
fn way_spire(world: &mut World) -> EngineResult<SpellFx> {
    let game = solvane_game::game_root();
    let looks = PortalLooks::load(&game.join("../data/looks/portals.json")).map_err(bad)?;
    let stone = Stone::load(&solvane_game::land::textures_dir())?;
    let node = TravelNode {
        id: "way_spire".into(),
        name: "Way-Spire".into(),
        network: TravelNetwork::WaySpires,
        at: [0., 0.],
        door: [0., 0., 18.],
        door_yaw: 180.,
        broken: false,
    };
    spawn_monuments(world, &looks, &stone, &[node], |_, _| 0.)?;
    SpellFx::load(&game.join("../data/fx.json"), &game.join("assets/fx")).map_err(bad)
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
    let knock: Option<u32> = setting("SIGHT_KNOCK").map(|v| v.parse().map_err(bad)).transpose()?;
    let step: f32 = setting("SIGHT_STEP").map_or(Ok(1. / 60.), |v| v.parse().map_err(bad))?;
    let settings = Settings::default().window(1280, 720).quality(Quality::High).vsync(false).fixed_dt(step);
    let palace = name == "thirteenth_hour";
    let land = (name == "solkara" || palace).then(|| {
        let data = solvane_game::game_root().join("../data");
        solvane_game::land::game_continent(&data, solvane_game::land::game_area()?, 8.)
    });
    let land = land.transpose()?;
    let round = point(&format!("{},0", setting("SIGHT_ROUND").unwrap_or_else(|| "-1285,4360".into())))?;
    let over = |p: Vec3| match &land {
        Some(_) if palace => p,
        Some(land) => p.with_y(land.drawn_height(p.x, p.z).max(land.map.frame.sea_level_m) + p.y),
        None => p,
    };
    let views: Vec<_> = views.into_iter().map(|(eye, at)| (over(eye), over(at))).collect();
    let mut log = solvane_rules::quests::QuestLog::default();
    log.done.extend(setting("SIGHT_DONE").iter().flat_map(|ids| ids.split(',')).map(String::from));
    let lead = setting("SIGHT_LEAD").map(|raw| point(&raw)).transpose()?;
    let walk = setting("SIGHT_WALK").is_some();
    let onlooker = setting("SIGHT_ONLOOKER").map(|raw| raw.split(';').map(point).collect::<EngineResult<Vec<_>>>()).transpose()?;
    if onlooker.as_ref().is_some_and(|feet| feet.len() != views.len()) {
        return Err(bad("SIGHT_ONLOOKER: one x,y,z for each view"));
    }
    // The camera and the onlooker's feet in frame `n`.
    let stands = move |n: usize| {
        let last = views.len() - 1;
        let k = (n / hold.max(1)).min(last);
        let on = if walk && k < last { (n % hold.max(1)) as f32 / hold.max(1) as f32 } else { 0. };
        let of = |k: usize| (views[k].0, views[k].1, onlooker.as_ref().map_or(views[k].0 - Vec3::Y * 1.7, |feet| feet[k]));
        let (a, b) = (of(k), of((k + 1).min(last)));
        (a.0.lerp(b.0, on), a.1.lerp(b.1, on), a.2.lerp(b.2, on))
    };
    let mut sight = None;
    let mut origin = Vec3::ZERO;
    let mut spire = None;
    let mut n = 0;
    Engine::run_with_settings("sights", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour as f32)));
            world.set_view_distance(600.)?;
            sight = Some(if let Some(land) = &land {
                if palace {
                    let (house, foot) = Sight::thirteenth_hour(world, land)?;
                    origin = foot;
                    house
                } else {
                    spawn_land(world, land, Vec2::new(round.x, round.y))?;
                    Sight::solkara(world, land)?
                }
            } else {
                world.spawn(paving()?);
                if name == "way_spire" {
                    spire = Some(way_spire(world)?);
                    return Ok(());
                }
                if name == "gravestones" {
                    return solvane_game::gravestone::row(world);
                }
                if let Some(stone) = name.strip_prefix("fallen_") {
                    return solvane_game::land::fallen_rows(world, stone);
                }
                Sight::spawn(world, &name, Place::default())?
            });
        }
        if let Some(fx) = &mut spire {
            fx.spire(world, Some(Vec3::ZERO));
        }
        clock_s += f64::from(frame.dt);
        let mut now = Moment::of(&rules.world, clock_s);
        if let Some(from) = from {
            now.seconds = from + clock_s - start_s;
        }
        if gong {
            now.gong = Some((clock_s - start_s) as f32);
        }
        now.cupboard = knock.map(|which| ((clock_s - start_s) as f32, which));
        let daylight = solvane_game::town_cats::daylight(now.hours as f32);
        if let Some(sight) = &mut sight {
            let who = Onlooker { feet: Some(origin + stands(n).2), lead: lead.map(|p| origin + p), quests: Some(&log) };
            for (name, at) in sight.tick_for(world, frame.dt, daylight, now, who)? {
                println!("{:8.2} s: {name} at {:.1}", now.seconds, at - origin);
            }
        }
        let (eye, at, _) = stands(n);
        world.look_at_up(origin + eye, origin + at, Vec3::Y);
        n += 1;
        Ok(())
    })
}
