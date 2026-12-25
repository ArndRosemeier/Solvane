//! One stretch of a war front by itself: its two camps, the ground they fight
//! over and its works, on the real shape of the land, without the soldiers
//! and everything else that grows and lives there. Ready in a minute, where
//! the game takes a quarter of an hour.
//!
//! `FRONT=<id>` picks it (`fronts.json`). `FRONT_VIEWS=x,h,z>x,h,z;...` are
//! cameras (eye, then what it looks at): x and z in metres from the first
//! camp (`0`), the second (`1`), the middle (`m`) or work number n (`wn`),
//! named before a colon (`0:4,2,18>0,1.5,0`), turned so that +z is ahead of
//! it, and h above the ground there. Each is held for `FRONT_HOLD` frames (12).
//!
//! Shoot: `calibration/war_front/README.md`.
use engine::prelude::*;
use solvane_areas::fronts::Front;
use solvane_base::flat;

/// How far the ground is drawn from the middle, and how finely (m).
const REACH_M: f32 = 560.0;
const STEP_M: f32 = 4.0;

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

/// `raw` as a point of the world: see the module's head.
fn point(raw: &str, own: flat::Frame<f32>, height: &dyn Fn(f32, f32) -> f32) -> EngineResult<Vec3> {
    let n: Vec<f32> = raw
        .split(',')
        .map(|n| n.trim().parse().map_err(bad))
        .collect::<EngineResult<_>>()?;
    let [x, h, z] = n[..] else {
        return Err(bad(format!("{raw:?}: use x,h,z")));
    };
    let [x, z] = own.to_world([x, z]);
    Ok(Vec3::new(x, height(x, z) + h, z))
}

fn frame_of(front: &Front, name: &str) -> EngineResult<flat::Frame<f32>> {
    let ahead = flat::yaw_to(front.at[0], front.at[1]);
    Ok(match name {
        "0" => flat::Frame::new(front.at[0], ahead),
        "1" => flat::Frame::new(front.at[1], ahead + 180.0),
        "m" => flat::Frame::new(front.centre(), ahead),
        _ => {
            let work = name
                .strip_prefix('w')
                .and_then(|n| n.parse().ok())
                .and_then(|n: usize| front.works.get(n));
            let work = work.ok_or_else(|| bad(format!("{name:?}: use 0, 1, m or w<number>")))?;
            flat::Frame::new(work.at, work.yaw)
        }
    })
}

fn views(
    raw: &str,
    front: &Front,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<Vec<(Vec3, Vec3)>> {
    raw.split(';')
        .map(|v| {
            let (name, v) = v
                .split_once(':')
                .ok_or_else(|| bad(format!("{v:?}: use where:eye>target")))?;
            let (eye, at) = v
                .split_once('>')
                .ok_or_else(|| bad(format!("{v:?}: use eye>target")))?;
            let own = frame_of(front, name)?;
            Ok((point(eye, own, height)?, point(at, own, height)?))
        })
        .collect()
}

/// The land round the front, in one cloth.
fn ground(
    middle: [f32; 2],
    height: &(dyn Fn(f32, f32) -> f32 + Sync),
    set: &str,
) -> EngineResult<Mesh> {
    let k = (REACH_M / STEP_M) as usize * 2 + 1;
    let at = |i: usize| i as f32 * STEP_M - REACH_M;
    let mut m = Mesh::new();
    let mut points = Vec::with_capacity(k * k);
    for (i, j) in (0..k).flat_map(|j| (0..k).map(move |i| (i, j))) {
        let [x, z] = [middle[0] + at(i), middle[1] + at(j)];
        points.push(m.add_point((x, height(x, z), z))?);
    }
    for (i, j) in (0..k - 1).flat_map(|j| (0..k - 1).map(move |i| (i, j))) {
        let p = |i: usize, j: usize| points[j * k + i];
        m.add_quad(p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j))?;
    }
    TextureLayer::load(solvane_game::land::textures_dir().join(set), 3.)?
        .apply_triplanar(&mut m)?;
    Ok(m)
}

fn main() -> EngineResult<()> {
    let data = solvane_game::game_root().join("../data");
    // Lent to the closure for as long as the program runs.
    let land = &*Box::leak(Box::new(solvane_game::land::game_continent(
        &data,
        solvane_game::land::game_area()?,
        8.,
    )?));
    let id = setting("FRONT").ok_or_else(|| bad("set FRONT to a stretch of fronts.json"))?;
    let fronts = Front::load_all(&data.join("world/veridia"), &land.map).map_err(bad)?;
    let front = fronts
        .into_iter()
        .find(|f| f.id == id)
        .ok_or_else(|| bad(format!("no front {id}")))?;
    let height = move |x: f32, z: f32| land.drawn_height(x, z);
    let raw = setting("FRONT_VIEWS")
        .unwrap_or_else(|| "0:10,4,34>0,1,0;1:10,4,34>0,1,0;m:50,14,0>0,0,0".into());
    let views = views(&raw, &front, &height)?;
    // The same cameras for the whole game.
    let tour: Vec<_> = views
        .iter()
        .map(|(e, t)| {
            format!(
                "{:.1},{:.1},{:.1},{:.1},{:.1},{:.1}",
                e.x, e.y, e.z, t.x, t.y, t.z
            )
        })
        .collect();
    println!("SOLVANE_TOUR={}", tour.join(";"));
    let hold: usize = setting("FRONT_HOLD").map_or(Ok(12), |v| v.parse().map_err(bad))?;
    let set = match front.war.as_str() {
        "downs_war" => "clover_meadow",
        "marches_war" => "ash_floor",
        "coast_war" => "sea_heath",
        "frozen_war" => "snow",
        _ => "steppe_litter",
    };
    let set = setting("FRONT_GROUND").unwrap_or_else(|| set.into());
    let plans = solvane_game::camps::front_plans(&front, &land.map, &height);
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false);
    let mut n = 0;
    Engine::run_with_settings("war front", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(16.5)));
            world.set_view_distance(1200.)?;
            world.spawn(ground(front.centre(), &height, &set)?);
            let ground = |x: f64, z: f64| f64::from(height(x as f32, z as f32));
            solvane_game::camps::dress(world, &plans, &ground, land)?;
        }
        let (eye, at) = views[(n / hold.max(1)).min(views.len() - 1)];
        world.look_at_up(eye, at, Vec3::Y);
        n += 1;
        Ok(())
    })
}
