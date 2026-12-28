//! Calibration scene: off the top of a ladder of the Underways and down it
//! again from above. The game's own ladder, latch, walker and player rig
//! (`game/src/dungeon/ladder.rs`), in a deck of plain stone.
//!
//! `LADDER_PEOPLE=<people>-<f|m>,...` who climbs, one after another (default
//! `human-m`). `LADDER_PIN=<entrance>` which hatch (default
//! `underways_market`). `LADDER_YAW=<degrees>` from where one looks: 0 from
//! before the climber, 90 from their left (default 120). `LADDER_NEAR=<m>`.
//! `LADDER_PETS=<creature>,...` shows pets on it instead (`pets.rs`).
//! Each climbs out, waits, and goes back down: [`ROUND`] frames. The scene
//! reports the frames at which each step begins and ends.
mod pets;

use engine::env;
use engine::prelude::*;
use solvane_areas::dungeon::{TownEntry, Warren};
use solvane_game::bodies::{player_rig_as, Afloat, Arms, OnWall, PlayerRig};
use solvane_game::character::Base;
use solvane_game::clips::ClipBook;
use solvane_game::dungeon::ladder::Ladder;
use solvane_game::items_look::ItemLooks;
use solvane_game::outfit::kit;
use solvane_rules::save::Body;
use solvane_rules::Rules;
use std::sync::Arc;

/// Frames (of a sixtieth) one climber takes: up, a rest, and down again.
const ROUND: u32 = 540;
/// Frames of climbing up, and of standing about on the deck.
const UP: u32 = 270;
const REST: u32 = 40;
/// How far under the deck a climber begins (m).
const BELOW_M: f32 = 3.6;

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

/// One who climbs: the moves, the dressed body, how large it is.
struct Climber {
    who: String,
    rig: PlayerRig,
    body: Arc<AnimatedModel>,
    scale: f32,
    height_m: f32,
}

fn climber(rules: &Rules, looks: &ItemLooks, book: &ClipBook, who: &str) -> EngineResult<Climber> {
    let root = solvane_base::repo::game();
    let bases = Base::all(root)?;
    let base = bases.get(who).ok_or_else(|| bad(format!("no base {who}")))?;
    let look = solvane_game::townsfolk::rolled_look(base, if who.ends_with("-f") { Body::F } else { Body::M }, 7, None);
    let rig = player_rig_as(root, book, &Arms::of(rules, book, "rogue")?, &[], Some((base, &look)))?;
    let body = match rig.wardrobe() {
        Some(mut w) => Arc::new(w.dress(&kit(looks, "leather", 2)?)?),
        None => rig.model.clone(),
    };
    Ok(Climber { who: who.into(), rig, body, scale: base.scale(&look), height_m: look.height_m })
}

/// The deck round the hatch, `m` metres wide on each side of it.
fn deck(world: &mut World, e: &TownEntry, m: f32) -> EngineResult<()> {
    let (w, d) = (e.width_m * 0.5, e.depth_m * 0.5);
    let top = e.at[1];
    for (x, z, half) in [(0., d + m, [w + 2. * m, m]), (0., -d - m, [w + 2. * m, m]), (w + m, 0., [m, d]), (-w - m, 0., [m, d])] {
        let [wx, wz] = e.world_xz(x, z);
        let half = Vec3::new(half[0], 0.2, half[1]);
        let at = Place::new(wx, top - 0.2, wz).with_yaw_deg(e.yaw_deg);
        world.add_collider_box(at, half)?;
        let slab = world.spawn(Shape::box_at((0., 0., 0.), half * 2., rgb(126, 122, 112))?);
        world.set_place(slab, at)?;
    }
    Ok(())
}

fn main() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let rules = Rules::load(data).map_err(bad)?;
    let looks = ItemLooks::load(data.join("looks/items.json")).map_err(bad)?;
    let book = ClipBook::load(data.join("looks/clips.json")).map_err(bad)?;
    let file: String = solvane_base::files::read_json::<serde_json::Value>(&data.join("dungeons/underways.json")).map_err(bad)?.to_string();
    let warren = Warren::new(serde_json::from_str(&file).map_err(bad)?).map_err(bad)?;
    let pin = env::text("LADDER_PIN").unwrap_or_else(|| "underways_market".into());
    let entry = warren.town_entries().iter().find(|e| e.pin == pin).ok_or_else(|| bad(format!("no entrance {pin}")))?.clone();
    if let Some(ids) = env::text("LADDER_PETS") {
        return pets::film(&ids, warren, entry);
    }
    let people = env::text("LADDER_PEOPLE").unwrap_or_else(|| "human-m".into());
    let climbers = people.split(',').map(|who| climber(&rules, &looks, &book, who.trim())).collect::<EngineResult<Vec<_>>>()?;
    let (yaw, near) = (env::number::<f32>("LADDER_YAW").unwrap_or(120.), env::number::<f32>("LADDER_NEAR").unwrap_or(6.5));
    let mut ladder: Option<Ladder> = None;
    let mut walker: Option<EntityId> = None;
    let mut at = 0u32;
    let (mut was, mut steps) = (None, vec![]);
    let mut facing = entry.yaw_deg;
    let settings = Settings::default().vsync(false).quality(Quality::Low);
    Engine::run_with_settings("ladder", settings, move |world, frame| {
        let e = &entry;
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(11.)));
            world.set_camera_lens(32., 0.05);
            deck(world, e, 5.)?;
            ladder = Some(Ladder::alone(world, &warren, e)?);
            world.report("frames", ROUND * climbers.len() as u32);
        }
        let (c, within) = (&climbers[(at / ROUND) as usize % climbers.len()], at % ROUND);
        if within == 0 {
            if let Some(old) = walker.take() {
                world.despawn(old);
            }
            let [x, z] = e.world_xz(0., e.depth_m * 0.5 - 0.72);
            let feet = Place::new(x, e.at[1] - BELOW_M, z).with_yaw_deg(e.yaw_deg).with_scale(c.scale);
            let body = world.spawn_animated_shared(c.body.clone(), feet)?;
            world.set_anim_graph(body, c.rig.graph())?;
            world.add_character(body, Character::default().climbs())?;
            facing = e.yaw_deg;
            walker = Some(body);
        }
        let (Some(body), Some(ladder)) = (walker, ladder.as_mut()) else { return Ok(()) };
        // Up and out, a rest, then straight back to the hatch.
        let (toward, mps) = match within {
            t if t < UP => (e.yaw_deg, 1.8),
            t if t < UP + REST => (e.yaw_deg, 0.),
            _ => (e.yaw_deg + 180., if within < ROUND - 60 { 2.5 } else { 0. }),
        };
        let on = ladder.climb(world, body, toward, mps, c.height_m, frame.dt)?;
        let step = on.and_then(|l| l.step);
        if step != was {
            steps.push(format!("{} {:?} at {at}", c.who, step));
            world.report("steps", steps.join(", "));
            was = step;
        }
        let mut state = world.character(body).unwrap_or_default();
        if let Some(l) = on {
            state.climbing = l.step.is_none();
            state.mantling = l.step.is_some();
            state.wall_normal = l.normal;
        }
        let look = if on.is_some() { e.yaw_deg } else { toward };
        facing += engine::angle::turn_deg(facing, look).clamp(-720. * frame.dt, 720. * frame.dt);
        let feet = world.world_transform(body)?.w_axis.truncate();
        world.set_place(body, Place::new(feet.x, feet.y, feet.z).with_yaw_deg(facing).with_scale(c.scale))?;
        let speed = if on.is_some() { 0.5 } else { state.velocity.with_y(0.).length() };
        c.rig.drive(world, body, speed, false, false, false, Afloat::default(), OnWall::of(&state).stepping(step), solvane_game::bodies::aloft::Aloft::default(), false)?;
        let [x, z] = e.world_xz(0., e.depth_m * 0.5 - 0.1);
        world.look_orbit(Vec3::new(x, e.at[1] + 0.55, z), near, e.yaw_deg + 180. - yaw, 12.);
        at += 1;
        Ok(())
    })
}
