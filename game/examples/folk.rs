//! People of the quest book by themselves on a paved floor, as the game
//! dresses and moves them: what somebody does at their post (`gesture` in
//! `data/townsfolk.json`), without a town or the land.
//!
//! `FOLK=th_baker,th_usher,...` stands them side by side (default: the ghosts
//! of the Palace of the Thirteenth Hour); `th_baker=kitchen chop` plays another
//! clip instead. `FOLK_LIST=1` prints the names of all clips there are.
//! `FOLK_DONE=th_supper` are quests the onlooker has done. `FOLK_TALK=2,5`
//! talks to them all from the second second to the fifth. `FOLK_CLOCK` is the
//! second the world's clock begins with.
//!
//! The camera looks at one after another, each for `FOLK_HOLD` frames (60),
//! from `FOLK_NEAR` metres (3.4), `FOLK_YAW` degrees to the side of their front
//! (25), `FOLK_UP` metres high (1.6) at `FOLK_AT` metres (1.0). `FOLK_ROW=1`
//! shows them all in one row, `FOLK_APART` metres from each other (7).
//! `FOLK_SOLID=1` gives ghosts a body one can judge. `FOLK_FOLLOW=1` goes along with
//! whoever swims about. `FOLK_SKIP` lets so many steps pass between two pictures. `FOLK_JOINTS=1` prints where their joints are.
//!
//! `FOLK_EVENING=<second>` shows the last evening of Thornwall instead
//! (`data/looks/last_evening.json`) from that second of its round, `FOLK_FROM` and
//! `FOLK_TO` are the camera and what it looks at (across, up, in; the tables lie along
//! the first of them), a picture every `FOLK_STEP_S` seconds. With `FOLK_HALL=1` they
//! sit in the estate's own house (`dungeon/thornwall.rs`) instead of at two plain tables, by night.
//! `FOLK_FROM` and `FOLK_TO` then may hold several, divided by `;`: one after another.
//!
//! Shoot: `calibration/townsfolk/README.md`.
use engine::prelude::*;
use solvane_game::dungeon::{last_evening::LastEvening, thornwall};
use solvane_game::land;
use solvane_game::townsfolk::gesture::{clip_names, Onlooker};
use solvane_game::townsfolk::{Folk, FolkSpec};
use solvane_rules::quests::{QuestBook, QuestLog};
use solvane_rules::Rules;
use std::sync::Arc;

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn number(name: &str, otherwise: f32) -> EngineResult<f32> {
    setting(name).map_or(Ok(otherwise), |v| v.trim().parse().map_err(|e| bad(format!("{name}={v}: {e}"))))
}

/// Points of a setting: `x,y,z;x,y,z`.
fn points(name: &str, otherwise: [f32; 3]) -> EngineResult<Vec<Vec3>> {
    let Some(v) = setting(name) else { return Ok(vec![otherwise.into()]) };
    let one = |v: &str| {
        let n = v.split(',').map(|n| n.trim().parse::<f32>().map_err(bad)).collect::<EngineResult<Vec<_>>>()?;
        <[f32; 3]>::try_from(n).map(Vec3::from).map_err(|_| bad(format!("{name}: use x,y,z")))
    };
    v.split(';').map(one).collect()
}

/// Two tables and their benches as the great hall's, on a bare floor.
fn plain_tables(world: &mut World) -> EngineResult<()> {
    let mut floor = Shape::box_at((0.0, -0.25, 0.0), (80.0, 0.5, 80.0), rgb(255, 255, 255))?;
    TextureLayer::load(solvane_game::land::textures_dir().join("mossy_flags"), 3.0)?.apply_triplanar(&mut floor)?;
    world.spawn(floor);
    for u in [7.65, 3.65] {
        world.spawn(Shape::box_at((u, 0.78, 0.0), (3.65, 0.1, 1.32), rgb(94, 70, 52))?);
        for v in [-1.22, 1.22] {
            world.spawn(Shape::box_at((u, 0.44, v), (3.65, 0.08, 0.36), rgb(94, 70, 52))?);
        }
    }
    Ok(())
}

/// The house on its terrace, and nothing else of the land.
fn estate() -> EngineResult<thornwall::Plan> {
    let data = land::areas_dir().parent().ok_or_else(|| bad("no data folder"))?.to_owned();
    thornwall::Plan::prepare(&land::game_continent(&data, land::game_area()?, 16.0)?)
}

/// The household of Thornwall at its tables.
fn evening(game: &std::path::Path, second: f32) -> EngineResult<()> {
    let spec = FolkSpec::load(game).map_err(bad)?;
    let rules = Rules::load(game.join("../data")).map_err(bad)?;
    let mut house = setting("FOLK_HALL").map(|_| estate()).transpose()?;
    let site = house.as_ref().map(thornwall::Plan::rules);
    let at = move |p: [f32; 3]| site.as_ref().map_or(Vec3::new(p[0], p[1] - 2.0, p[2] - 110.0), |s| s.point(p));
    let mut evening = LastEvening::new(game, &spec, &rules, &at).map_err(bad)?;
    let eyes: Vec<Vec3> = points("FOLK_FROM", [5.0, 5.2, 103.5])?.into_iter().map(|p| at(p.into())).collect();
    let looks: Vec<Vec3> = points("FOLK_TO", [6.0, 2.8, 110.0])?.into_iter().map(|p| at(p.into())).collect();
    let (hour, step_s) = (if house.is_some() { 22.0 } else { 18.4 }, number("FOLK_STEP_S", 0.0)?);
    let settings = Settings::default().window(1100, 640).quality(Quality::High).vsync(false);
    let (mut now_s, mut n) = (f64::from(second), 0);
    Engine::run_with_settings("last evening", settings, move |world, frame| {
        world.look_at_up(eyes[n % eyes.len()], looks[n % looks.len()], Vec3::Y);
        n += 1;
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            match house.take() {
                Some(house) => house.spawn(world)?,
                None => plain_tables(world)?,
            }
            // Everybody is there, and it is the second asked for, before the first picture.
            let mut clock_s = 0.0f64;
            while !evening.plays() || (clock_s - now_s).rem_euclid(48.0) > 0.06 {
                clock_s += 0.05;
                world.tick_animations(0.05);
                evening.step(world, 23.0, &Onlooker { dt: 0.05, now_s: clock_s, ..Onlooker::default() })?;
                if !evening.plays() {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
            }
        }
        let steps = (step_s / frame.dt.max(1e-3)).round().max(1.0) as usize;
        for step in 0..steps {
            if step > 0 {
                world.tick_animations(frame.dt);
            }
            now_s += f64::from(frame.dt);
            let feet = eyes[n % eyes.len()] - Vec3::Y * 1.7;
            evening.step(world, 23.0, &Onlooker { dt: frame.dt, now_s, feet: Some(feet), ..Onlooker::default() })?;
        }
        Ok(())
    })
}

fn main() -> EngineResult<()> {
    let game = solvane_game::game_root();
    if let Some(second) = setting("FOLK_EVENING") {
        return evening(&game, second.trim().parse().map_err(bad)?);
    }
    if setting("FOLK_LIST").is_some() {
        println!("{}", clip_names(&game).map_err(bad)?.join("\n"));
        return Ok(());
    }
    let mut spec = FolkSpec::load(&game).map_err(bad)?;
    if setting("FOLK_SOLID").is_some() {
        spec.givers.values_mut().for_each(|look| look.ghost = None);
    }
    let apart = number("FOLK_APART", 7.0)?;
    let mut who = vec![];
    for one in setting("FOLK").as_deref().unwrap_or(&ghosts(&spec)).split(',') {
        let (id, clip) = one.split_once('=').map_or((one, None), |(id, clip)| (id, Some(clip)));
        let look = spec.givers.get_mut(id).ok_or_else(|| bad(format!("nobody is called {id}")))?;
        if let Some(clip) = clip {
            let plain = serde_json::json!({ "clip": clip, "listens": clip });
            look.gesture = Some(serde_json::from_value(plain).map_err(bad)?);
        }
        let x = (who.len() as f32) * apart;
        who.push((id.to_string(), Vec3::new(x, 0.0, 0.0), 0.0));
    }
    let rules = Rules::load(game.join("../data")).map_err(bad)?;
    let book = QuestBook::load(game.join("../data/world/veridia/quests.json"), &rules).map_err(bad)?;
    let mut folk = Folk::new(&game, spec, Arc::new(book)).map_err(bad)?;
    folk.stand("folk", &who).map_err(bad)?;
    let mut log = QuestLog::default();
    log.done.extend(setting("FOLK_DONE").iter().flat_map(|ids| ids.split(',')).map(String::from));
    let talk = setting("FOLK_TALK").map(|v| {
        let (from, to) = v.split_once(',').ok_or_else(|| bad("FOLK_TALK: use from,to"))?;
        Ok::<_, EngineError>(from.trim().parse::<f64>().map_err(bad)?..to.trim().parse::<f64>().map_err(bad)?)
    });
    let talk = talk.transpose()?;
    let (hold, near, yaw, up, at, clock) =
        (number("FOLK_HOLD", 60.0)?, number("FOLK_NEAR", 3.4)?, number("FOLK_YAW", 25.0)?, number("FOLK_UP", 1.6)?, number("FOLK_AT", 1.0)?, number("FOLK_CLOCK", 0.0)?);
    let skip = number("FOLK_SKIP", 0.0)? as usize;
    let joints = setting("FOLK_JOINTS").is_some();
    let follow = setting("FOLK_FOLLOW").is_some();
    let row = setting("FOLK_ROW").is_some();
    let settings = Settings::default().window(640, 560).quality(Quality::High).vsync(false);
    let (mut frames, mut now_s) = (0usize, 0.0f64);
    Engine::run_with_settings("folk", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(15.5)));
            let mut floor = Shape::box_at((0.0, -0.25, 0.0), (400.0, 0.5, 80.0), rgb(255, 255, 255))?;
            TextureLayer::load(solvane_game::land::textures_dir().join("mossy_flags"), 3.0)?.apply_triplanar(&mut floor)?;
            world.spawn(floor);
            // Everybody is there before the first picture.
            let eyes: Vec<Vec3> = who.iter().map(|(_, at, _)| *at).collect();
            while !eyes.iter().all(|e| folk.ready_near(*e)) {
                folk.tick(world, &eyes, false, &|_, _| 0.0)?;
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        let i = (frames / hold as usize).min(who.len() - 1);
        frames += 1;
        // (In front of the one the camera is on, a little aside.)
        let post = who[i].1;
        for step in 0..=skip {
            if step > 0 {
                world.tick_animations(frame.dt);
            }
            now_s += f64::from(frame.dt);
            let talks = talk.as_ref().is_some_and(|t| t.contains(&now_s));
            let see = Onlooker {
                dt: frame.dt,
                now_s: f64::from(clock) + now_s,
                feet: talks.then_some(post + Vec3::new(1.2, 0.0, 2.2)),
                talks_to: talks.then_some(who[i].0.as_str()),
                quests: Some(&log),
                unseen: false,
            };
            folk.perform(world, &see)?;
        }
        // (Where the body is, for whoever swims about.)
        let seen = folk.givers().iter().find(|g| g.id == who[i].0).map(|g| g.seen);
        let person = seen.filter(|_| follow).unwrap_or(post);
        if joints && frames == 3 {
            for g in folk.givers() {
                let Some(body) = g.entity else { continue };
                let at = |n: &str| world.bone_transform(body, n).map(|m| m.w_axis.truncate() - g.feet);
                for n in ["pelvis", "head", "upperarm_r", "hand_r", "middle_01_r", "upperarm_l", "hand_l", "middle_01_l", "ball_l"] {
                    println!("{} {n} {:.3}", g.id, at(n).unwrap_or(Vec3::NAN));
                }
            }
        }
        let (sin, cos) = yaw.to_radians().sin_cos();
        if row {
            let mid = Vec3::X * (who.len() as f32 - 1.0) * 0.5 * apart;
            let back = who.len() as f32 * apart * 0.6 + 2.0;
            world.look_at_up(mid + Vec3::new(0.0, up, back), mid + Vec3::Y * at, Vec3::Y);
        } else {
            world.look_at_up(person + Vec3::new(sin * near, up, cos * near), person + Vec3::Y * at, Vec3::Y);
        }
        Ok(())
    })
}

fn ghosts(spec: &FolkSpec) -> String {
    let all = spec.givers.iter().filter(|(_, look)| look.gesture.is_some());
    all.map(|(id, _)| id.as_str()).collect::<Vec<_>>().join(",")
}
