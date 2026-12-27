//! Calibration scene: how players carry their weapons. A row of people, each
//! with another weapon in hand, moved by the game's own player rig
//! (`game/src/bodies.rs`) out of a fight and in one.
//!
//! `CARRY=<class>:<main>[+<off>],...` who holds what (item bases of
//! `data/items.json`); the default is one of every way of carrying.
//! `CARRY_ACTS=<act>,...` of `stand`, `walk`, `run`, `ready` (a fight,
//! standing), `fight_walk`, `fight_run`, `back` (default the first three);
//! in the water `tread`, `swim`, `dive` and the same with `fight_` before
//! them; `climb`; in the air `jump`, `walk_jump`, `run_jump`, `fight_jump`,
//! `fight_run_jump` and `fall` (off a roof), once from each side.
//! `CARRY_YAWS=<degrees>,...` from where one looks (0 from before them, 90
//! from their left; default `30,180,270`). `CARRY_PEOPLE=<people>-<f|m>`.
//! `CARRY_NEAR=<metres>` how far the camera stands.
//! Each act is shown for [`HOLD`] frames from each side, in turn: the scene
//! reports how many frames that takes, and the frames to shoot.
use engine::env;
use engine::prelude::*;
use solvane_game::bodies::{aloft::Aloft, player_rig_as, Afloat, Arms, OnWall, PlayerRig};
use solvane_game::character::Base;
use solvane_game::clips::ClipBook;
use solvane_game::held::{read_model, stow::{hands_busy, Rack}, worn_grip};
use solvane_game::items_look::ItemLooks;
use solvane_game::outfit::kit;
use solvane_rules::inventory::{MAIN_HAND, OFF_HAND};
use solvane_rules::items::BaseDef;
use solvane_rules::save::Body;
use solvane_rules::Rules;
use std::sync::Arc;

const EVERY_WAY: &str = "druid:quarterstaff,wizard:staff,warrior:spear,shadowknight:polearm,necromancer:scythe,\
    bard:longsword_1h,warrior:axe_1h+kite_shield,shadowknight:greatsword,warrior:maul,rogue:dagger+dagger,\
    ranger:longbow,ranger:crossbow,wizard:wand,monk:tonfa";
const SPACING_M: f32 = 1.35;
const LENS_DEG: f32 = 20.0;
/// Frames an act is shown from one side. The first of a new act is longer,
/// so that the change into it is over.
const HOLD: u32 = 12;
const SETTLE: u32 = 40;
/// Frames an act in the air is shown from one side, when it leaves the ground
/// and how often it is shot.
const AIR_HOLD: u32 = 126;
const AIR_FROM: u32 = 6;
const AIR_SHOT: u32 = 10;
/// How fast a jump leaves the ground, and how high the roof is.
const JUMP_MPS: f32 = 4.85;
const ROOF_M: f32 = 6.0;

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

/// What an act is to the rig.
#[derive(Clone, Copy, Default)]
struct Act {
    mps: f32,
    back: bool,
    fight: bool,
    water: Afloat,
    wall: OnWall,
    /// Off the ground: how fast it leaves it, and from how high.
    leap: Option<(f32, f32)>,
}

impl Act {
    /// How high the feet are `frame` frames into a side's turn, and what the
    /// rig hears of it.
    fn height(&self, frame: u32) -> (f32, Aloft) {
        let Some((up, from)) = self.leap else { return (0.0, Aloft::default()) };
        let Some(t) = frame.checked_sub(AIR_FROM).map(|f| f as f32 / 60.0) else { return (from, Aloft::default()) };
        let y = from + up * t - 0.5 * 9.81 * t * t;
        if y > 0.0 || t == 0.0 {
            (y, Aloft { off_ground: true, rise_mps: up - 9.81 * t })
        } else {
            (0.0, Aloft::default())
        }
    }
}

fn act(name: &str) -> EngineResult<Act> {
    let water = |mps, under, fight| Act { mps, fight, water: Afloat { swimming: true, under }, ..Act::default() };
    let (mps, back, fight) = match name {
        "tread" => return Ok(water(0.0, false, false)),
        "swim" => return Ok(water(1.5, false, false)),
        "dive" => return Ok(water(1.5, true, false)),
        "fight_tread" => return Ok(water(0.0, false, true)),
        "fight_swim" => return Ok(water(1.5, false, true)),
        "fight_dive" => return Ok(water(1.5, true, true)),
        "climb" => {
            let wall = OnWall { climbing: true, up_mps: 0.6, ..OnWall::default() };
            return Ok(Act { wall, ..Act::default() });
        }
        "jump" | "walk_jump" | "run_jump" | "fight_jump" | "fight_run_jump" | "fall" => {
            let mps = if name.contains("run") { 5.5 } else if name.contains("walk") { 1.5 } else { 0.0 };
            let leap = Some(if name == "fall" { (0.0, ROOF_M) } else { (JUMP_MPS, 0.0) });
            return Ok(Act { mps, fight: name.starts_with("fight"), leap, ..Act::default() });
        }
        "stand" => (0.0, false, false),
        "walk" => (1.5, false, false),
        "run" => (5.5, false, false),
        "ready" => (0.0, false, true),
        "fight_walk" => (1.5, false, true),
        "fight_run" => (5.5, false, true),
        "back" => (1.5, true, true),
        _ => return Err(bad(format!("no act {name}"))),
    };
    Ok(Act { mps, back, fight, ..Act::default() })
}

/// A part, and its bone and place there: in the hand, and stowed.
type Part = ([(&'static str, Place); 2], Mesh);

/// One of the row: the moves, the dressed body and what is in its hands.
struct Bearer {
    label: String,
    main: Option<BaseDef>,
    rig: PlayerRig,
    body: Arc<AnimatedModel>,
    held: Vec<Part>,
}

fn bearer(rules: &Rules, looks: &ItemLooks, book: &ClipBook, base: &Base, who: &str) -> EngineResult<Bearer> {
    let root = solvane_base::repo::game();
    let (class, items) = who.trim().split_once(':').ok_or_else(|| bad(format!("{who}: <class>:<item>")))?;
    let arms = Arms::of(rules, book, class)?;
    let look = solvane_game::townsfolk::rolled_look(base, Body::M, 7, None);
    let rig = player_rig_as(root, book, &arms, &[], Some((base, &look)))?;
    let body = match rig.wardrobe() {
        Some(mut w) => Arc::new(w.dress(&kit(looks, "leather", 2)?)?),
        None => rig.model.clone(),
    };
    let mut main = None;
    let mut held = vec![];
    let mut rack = Rack::of(&body);
    for (slot, id) in [MAIN_HAND, OFF_HAND].into_iter().zip(items.split('+')) {
        let item = rules.base(id).map_err(bad)?;
        if slot == MAIN_HAND {
            main = Some(item.clone());
        }
        let slot = if item.slot == solvane_rules::items::Slot::Ranged {
            solvane_rules::inventory::paperdoll_index(item.slot)
        } else {
            slot
        };
        let file = looks.held_model(id, 3).ok_or_else(|| bad(format!("no model of {id}")))?;
        let m = read_model(root, &file).map_err(bad)?;
        let holds = book.holds_in(&book.way(arms.style, main.as_ref().map(|b| book.kind_of(b)))).unwrap_or_default();
        let (bone, at) = worn_grip(&rig.model, &m.marks, slot, item.kind == "shield", &holds)
            .ok_or_else(|| bad(format!("{id} does not fit the hand")))?;
        let hand = (bone, at);
        let away = looks.stow(rules, id).and_then(|s| rack.put(&m, s, slot != OFF_HAND)).unwrap_or(hand);
        held.extend(m.parts.into_iter().map(|p| ([hand, away], p)));
    }
    Ok(Bearer { label: format!("{class}: {items}"), main, rig, body, held })
}

fn main() -> EngineResult<()> {
    let began = std::time::Instant::now();
    let data = solvane_base::repo::data();
    let rules = Rules::load(data).map_err(bad)?;
    let looks = ItemLooks::load(data.join("looks/items.json")).map_err(bad)?;
    let book = ClipBook::load(data.join("looks/clips.json")).map_err(bad)?;
    let people = env::text("CARRY_PEOPLE").unwrap_or_else(|| "human-m".into());
    let bases = Base::all(solvane_base::repo::game())?;
    let base = bases.get(&people).ok_or_else(|| bad(format!("no base {people}")))?;
    let row = env::text("CARRY").unwrap_or_else(|| EVERY_WAY.into());
    let mut row: Vec<Bearer> = (row.split(','))
        .map(|who| bearer(&rules, &looks, &book, base, who))
        .collect::<EngineResult<_>>()?;
    let acts = env::text("CARRY_ACTS").unwrap_or_else(|| "stand,walk,run".into());
    let acts = acts.split(',').map(act).collect::<EngineResult<Vec<_>>>()?;
    let yaws = env::text("CARRY_YAWS").unwrap_or_else(|| "30,180,270".into());
    let yaws = yaws.split(',').map(|y| y.trim().parse::<f32>().map_err(bad)).collect::<EngineResult<Vec<_>>>()?;
    let width = row.len() as f32 * SPACING_M;
    let near = env::number::<f32>("CARRY_NEAR");
    let flies = acts.iter().any(|a| a.leap.is_some());
    let hold = if flies { AIR_HOLD } else { HOLD };
    let of_act = SETTLE + hold * yaws.len() as u32;
    let mut bodies: Vec<EntityId> = vec![];
    let mut parts: Vec<Vec<EntityId>> = vec![];
    let mut at = 0u32;
    let loaded = began.elapsed().as_secs_f32();
    let settings = Settings::default().vsync(false).quality(Quality::Low);
    Engine::run_with_settings("carry", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(15.5)));
            world.set_camera_lens(LENS_DEG, 0.05);
            world.spawn(Shape::box_at((0.0, -0.1, 0.0), (80.0, 0.2, 80.0), rgb(126, 122, 112))?);
            for (i, b) in row.iter_mut().enumerate() {
                let x = (i as f32 + 0.5) * SPACING_M - width * 0.5;
                let body = world.spawn_animated_shared(b.body.clone(), Place::new(x, 0.0, 0.0))?;
                b.rig.take_up(world, body, b.main.as_ref())?;
                world.set_anim_graph(body, b.rig.graph())?;
                parts.push(b.held.iter().map(|(_, part)| world.spawn(part.clone())).collect());
                world.set_label(body, Label::new(b.label.clone()).size(13.0).above(2.3))?;
                bodies.push(body);
            }
            world.report("loaded_in_s", loaded);
            world.report("frames", of_act * acts.len() as u32);
            let sides = (0..acts.len() as u32).flat_map(|a| (1..=yaws.len() as u32).map(move |y| a * of_act + SETTLE + y * hold));
            let shots = sides.flat_map(|end| if flies { (end - hold..end).step_by(AIR_SHOT as usize).collect() } else { vec![end - 2] });
            world.report("shots", shots.map(|s| s.to_string()).collect::<Vec<_>>().join(","));
        }
        let (now, within) = ((at / of_act) as usize % acts.len(), at % of_act);
        let Act { mps, back, fight, water, wall, .. } = acts[now];
        let (up_m, air) = acts[now].height(within.saturating_sub(SETTLE) % hold);
        for ((body, b), parts) in bodies.iter().zip(&row).zip(&parts) {
            b.rig.drive(world, *body, mps, back, fight, false, water, wall, air, false)?;
            if within == 0 {
                let away = usize::from(hands_busy(water, wall, fight));
                for ((places, _), part) in b.held.iter().zip(parts) {
                    let (bone, at) = places[away];
                    world.attach_to_bone(*part, *body, bone, at)?;
                }
            }
        }
        let yaw = yaws[(within.saturating_sub(SETTLE) / hold) as usize];
        // (Seen from the side, each turns where they stand, so none hides the next.)
        for (i, body) in bodies.iter().enumerate() {
            let x = (i as f32 + 0.5) * SPACING_M - width * 0.5;
            world.set_place(*body, Place::new(x, up_m, 0.0).with_yaw_deg(-yaw))?;
        }
        // The whole row, and the tip of a halberd.
        let top_m = if flies { 4.0 } else { 2.6 };
        let (half, aspect) = ((LENS_DEG * 0.5).to_radians().tan(), frame.aspect);
        let near = near.unwrap_or((width * 0.5 / (half * aspect)).max(top_m * 0.5 / half) + 0.6);
        world.look_orbit(Vec3::new(0.0, top_m * 0.5 - 0.15, 0.0), near, 90.0, 4.0);
        at += 1;
        Ok(())
    })
}
