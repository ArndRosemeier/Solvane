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
//! Shoot: `calibration/townsfolk/README.md`.
use engine::prelude::*;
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

fn main() -> EngineResult<()> {
    let game = solvane_game::game_root();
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
