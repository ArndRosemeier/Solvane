//! How creatures move through a short story, for judging animation: every
//! creature does the same at the same time, so one film compares them.
use super::{bad, ground, num};
use engine::prelude::*;
use solvane_game::bodies::CreatureModels;

/// One creature in the film.
struct Actor {
    entity: EntityId,
    model: String,
    /// Its place in the row, across the way they walk (metres).
    lane: f32,
}

/// Seconds at which each part begins.
const WALK: f32 = 2.4;
const RUN: f32 = 5.4;
const STOP: f32 = 7.8;
const BLOWS: [f32; 4] = [8.6, 10.2, 11.8, 13.4];
/// Blows taken: when, and from where (degrees round the body, 0 in front).
const HITS: [(f32, f32); 3] = [(9.6, 0.0), (11.2, 70.0), (12.8, -60.0)];
const FALL: f32 = 14.8;

/// The other film: struck dead from ahead, from behind and from either side,
/// and up again in between.
const DEATHS_FROM: [f32; 4] = [0.0, 180.0, 90.0, -90.0];
const DEATH_EVERY: f32 = 3.6;
const LIES: f32 = 3.1;

/// What happens at `t` in the film of deaths: the blow (from where) that lands
/// in this frame of `dt` seconds, and whether they are dead.
fn dying(t: f32, dt: f32) -> (Option<f32>, bool) {
    let k = (t / DEATH_EVERY) as usize;
    let since = t - k as f32 * DEATH_EVERY - 0.4;
    let Some(from) = DEATHS_FROM.get(k).filter(|_| since >= 0.0) else {
        return (None, false);
    };
    ((since < dt).then_some(*from), since < LIES)
}

/// Heading (degrees) and how far along each gait is (0 standing, 1 walk, 2 run).
fn way(t: f32) -> (f32, f32) {
    let bend = |from: f32, to: f32, deg: f32| ((t - from) / (to - from)).clamp(0.0, 1.0) * deg;
    let yaw = bend(3.4, 4.6, 80.0) + bend(6.0, 6.9, -140.0) + bend(STOP, STOP + 0.5, 60.0);
    let gait = match t {
        t if t < WALK => 0.0,
        t if t < RUN => 1.0,
        t if t < STOP => 2.0,
        _ => 0.0,
    };
    (yaw, gait)
}

/// The story, or (`deaths`) how they die.
///
/// `BESTIARY_ARMS=<level>`: each with the weapon a mob of that level carries.
pub fn film(models: CreatureModels, ids: &[String], deaths: bool) -> EngineResult<()> {
    let mut armoury = super::arms::Armoury::open()?;
    let mut actors: Vec<(String, f32)> = vec![];
    let widest = |m: &str| models.models[m].height_m;
    let mut x = 0.0;
    for id in ids {
        let model = models.looks.models_of(id).map_err(bad)?[0].clone();
        let w = num("BESTIARY_GAP", (widest(&model) * 1.2).max(1.4));
        actors.push((model, x + w * 0.5));
        x += w;
    }
    let width = x;
    let mut cast: Vec<Actor> = vec![];
    let mut at = Vec3::ZERO;
    // The pace they share: the slowest walk, or the row would come apart.
    let pace = |g: f32| {
        let of = |f: &dyn Fn(&str) -> f32| {
            actors.iter().map(|(m, _)| f(m)).sum::<f32>() / actors.len() as f32
        };
        match g {
            g if g < 0.5 => 0.0,
            g if g < 1.5 => of(&|m| models.models[m].walk_mps),
            _ => of(&|m| models.models[m].run_mps),
        }
    };
    let paces = [pace(0.0), pace(1.0), pace(2.0)];
    let ids = ids.to_vec();
    Engine::run_with_settings(
        "bestiary",
        Settings::default().vsync(false),
        move |world, frame| {
            if frame.first {
                ground(world, 80.0)?;
                for (i, (model, lane)) in actors.iter().enumerate() {
                    let m = &models.models[model];
                    let (body, graph, weapon) = armoury.body(&models, &ids[i], model, i)?;
                    let e = world.spawn_animated_shared(
                        body,
                        Place::new(lane - width * 0.5, 0.0, 0.0).with_scale(m.scale),
                    )?;
                    world.set_anim_graph(e, graph)?;
                    armoury.hang(world, e, weapon)?;
                    cast.push(Actor {
                        entity: e,
                        model: model.clone(),
                        lane: lane - width * 0.5,
                    });
                }
            }
            // They stand about for a while first (BESTIARY_STAND seconds).
            let t = (frame.time - num("BESTIARY_STAND", 0.0)).max(0.0);
            let now = |when: f32| t >= when && t - frame.dt < when;
            let (yaw, gait) = if deaths { (0.0, 0.0) } else { way(t) };
            let (blow, dead) = dying(t, frame.dt);
            let speed = paces[gait as usize];
            let dir = Vec3::new(yaw.to_radians().sin(), 0.0, yaw.to_radians().cos());
            at += dir * speed * frame.dt;
            for a in &cast {
                let m = &models.models[&a.model];
                let place = at + Vec3::X * a.lane;
                world.set_place(
                    a.entity,
                    Place::new(place.x, 0.0, place.z)
                        .with_yaw_deg(yaw)
                        .with_scale(m.scale),
                )?;
                world.set_anim_value(a.entity, "speed", speed / m.scale)?;
                world.set_anim_flag(a.entity, "fighting", !deaths && t > STOP)?;
                if !deaths && BLOWS.into_iter().any(now) {
                    world.anim_trigger(a.entity, "attack")?;
                }
                let struck = HITS.into_iter().find(|h| now(h.0)).map(|h| h.1);
                if let Some(from) = if deaths { blow } else { struck } {
                    let side = yaw + from;
                    let out = Vec3::new(side.to_radians().sin(), 0.0, side.to_radians().cos());
                    let hit = place + out * (m.height_m * 0.2) + Vec3::Y * (m.height_m * 0.7);
                    world.strike(a.entity, hit, -out, 0.8)?;
                }
                world.set_anim_flag(a.entity, "dead", if deaths { dead } else { t > FALL })?;
            }
            let tall = cast
                .iter()
                .map(|a| models.models[&a.model].height_m)
                .fold(0.5, f32::max);
            world.look_orbit(
                at + Vec3::Y * (tall * 0.5),
                num("BESTIARY_DIST", (width * 0.4).max(tall * 1.15) + 0.4),
                num("BESTIARY_YAW", 65.0),
                num("BESTIARY_PITCH", 10.0),
            );
            Ok(())
        },
    )
}
