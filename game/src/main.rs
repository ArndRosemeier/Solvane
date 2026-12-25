//! Solvane (M1): walk the Suncoast Downs and fight what lives there.
//!
//! One frame, in order:
//! 1. intents: the keys (or, in verify runs and with `SOLVANE_DEMO=1`, the
//!    fighting demo bot on the 20 Hz rules tick) become intents, applied by
//!    the host, which also runs the fight;
//! 2. the host's move orders are carried out: the player by Engine's
//!    character controller, the mobs on the land's height;
//! 3. Engine reports where everyone went (`report_motion`, `report_mob`);
//! 4. the host's events start clips at once (swings, casts) and go on stage
//!    ([`fx::Stage`]), which shows each blow when it lands: the log, sounds,
//!    flinches, spell effects ([`fx::SpellFx`]);
//! 5. the camera follows; the HUD draws the view models.
//!
//! Run: `cargo run --release -p solvane_game`. Verify:
//! `python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 2700`.
//!
//! The player is an Actors-made MetaHuman from `assets/metahuman/` in this
//! repo (the people bases, their hair and garments), with combat clips baked
//! from the Mixamo library in PrivateAssets (`mixamo/clips/`). There is no
//! stand-in: the game refuses to start while any of them is missing, with the
//! list of missing files (see `systems/ASSETS.md`).

mod ahead;
mod checkpoint;
mod companions;
#[cfg(test)]
mod event_survey;
mod harbour_check;
mod hollow_check;
mod keep_check;
mod memory_log;
mod pets;
mod play_loop;
#[cfg(test)]
mod population_report;
mod server_mode;
mod spell_check;
use engine::prelude::*;
use engine::ui_skin::ButtonKind;
use solvane_areas::continent::Continent;
use solvane_areas::destinations::{Destinations, Starts};
use solvane_areas::overland_cells::Population;
use solvane_base::flat;
use solvane_game::bard_music::{BardMusic, Heard};
use solvane_game::bodies::{self, Con, CreatureModels, PlayerRig};
use solvane_game::bot::{angle_diff, FightBot};
use solvane_game::character::Base;
use solvane_game::cheat_ui::{CheatPick, CheatUi, CheatView};
use solvane_game::clips::ClipBook;
use solvane_game::combat_hud::{CombatHud, HudInput};
use solvane_game::coop::{self as net, GuestSide, HostSide, HubConfig, Notice};
use solvane_game::direct::DirectGuest;
use solvane_game::dungeon::{keep, thornwall, veyn};
use solvane_game::encounters::{CreatureLooks, EncountersFile};
use solvane_game::front::{self, Front, FrontOut, Open, Step};
use solvane_game::fx::{Blows, Bodies, Body, SpellFx, Stage};
use solvane_game::gate::{Gate, GatePick};
use solvane_game::held::Held;
use solvane_game::host::{Books, Event, Host, Motion, PictureGate, TICK_HZ};
use solvane_game::intent::{Cheat, Intent, PlayerId};
use solvane_game::inventory_ui::InventoryUi;
use solvane_game::items_check::ItemsCheck;
use solvane_game::look::{LightFile, RegionLight};
use solvane_game::loot_click::{Clicked, LootClick};
use solvane_game::nav::WalkMap;
use solvane_game::numbers::{NumberKind, Numbers};
use solvane_game::options::{self, Action, Keys, Levels};
use solvane_game::options_ui::Prefs;
use solvane_game::pick::{self, Pickable, Picked, Plate};
use solvane_game::portals::{self, PortalLooks, Portals, Stone};
use solvane_game::quest_ui::QuestUi;
use solvane_game::remote::Others;
use solvane_game::rifts::Rifts;
use solvane_game::sky_clock::{moon_spec, SkyClock};
use solvane_game::sounds::Sounds;
use solvane_game::soundtrack::{self, Soundtrack, Spot, TravelSong};
use solvane_game::space::LandSpace;
use solvane_game::title::{Title, TitleOut};
use solvane_game::top_bar::{self, TopBar, Window};
use solvane_game::townsfolk::{Folk, FolkSpec};
use solvane_game::wildlife::Wildlife;
use solvane_game::world_map::{Charting, MapPerson, MapUi, MapView};
use solvane_game::{item_view, land, view};
use solvane_rules::bars;
use solvane_rules::fight::{Cause, FightEvent, MissKind};
use solvane_rules::quests::QuestBook;
use solvane_rules::save::{default_save_root, now_s, CharacterSave, SaveDir, WorldSave};
use solvane_rules::{Rules, UnitId};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

const WIDTH: u32 = 1376;
const HEIGHT: u32 = 768;
const FOV_Y: f32 = 50.0;
/// The class's first ability (the augment demo puts Searing on it).
fn abilities_first(rules: &Rules, class: &str) -> String {
    solvane_game::augment_ui::abilities(rules, class, 1)
        .first()
        .map_or(String::new(), |a| a.id.clone())
}

/// Where `SOLVANE_DEMO=portal` opens its doorway to.
const PORTAL_DEMO_TO: &str = "west_way_spire";

/// How the player walks: Engine's character, at the player's size.
/// The player's character controller: sized to the body; it floats and
/// swims in deep water (Engine's `Swim`, sized to the same height) and
/// climbs walls and cliffs it walks into (Engine's `Climb`, its pull-ups
/// timed to the clips: `bodies::MANTLE_S`).
fn walker(scale: f32) -> Character {
    Character {
        height: Character::default().height * scale,
        ..Character::default()
    }
    .swims()
    .climb(Climb {
        mantle_s: bodies::MANTLE_S,
        ..Climb::default()
    })
}

fn ground_at(land: &Continent, p: Vec3) -> f32 {
    // (Under the land, in a dungeon: its floor.)
    solvane_game::dungeon::ground_under(land, p.x, p.z, p.y)
}

/// The way round a doorway and in from behind (the portal demo): beside
/// it, behind it, and a point through it.
fn round_doorway(at: Vec3, yaw_deg: f32) -> [Vec3; 3] {
    let [sin, cos] = flat::toward(yaw_deg);
    let (out, right) = (Vec3::new(sin, 0.0, cos), Vec3::new(cos, 0.0, -sin));
    [at + right * 3.4 + out * 0.5, at - out * 5.0, at + out * 3.0]
}

/// Whether a walker gets from `from` along `way` with nothing in it: no
/// wall, trunk or rock, no step in the ground.
fn way_is_free(world: &World, land: &Continent, me: EntityId, from: Vec3, way: &[Vec3]) -> bool {
    let on_ground = |p: Vec3| Vec3::new(p.x, ground_at(land, p), p.z);
    let mut a = on_ground(from);
    for &b in way {
        let b = on_ground(Vec3::new(b.x, a.y, b.z));
        let steps = (a.distance(b) / 0.4).ceil().max(1.0) as usize;
        let mut last = a.y;
        for k in 0..=steps {
            let p = on_ground(a.lerp(b, k as f32 / steps as f32));
            if (p.y - last).abs() > 0.35 || world.solid_blocks(p, 0.5) {
                return false;
            }
            last = p.y;
        }
        let (c, d) = (a + Vec3::Y * 1.1, b + Vec3::Y * 1.1);
        if world
            .cast_sphere_ignoring(c, (d - c).normalize_or_zero(), 0.35, c.distance(d), me)
            .is_some()
        {
            return false;
        }
        a = b;
    }
    true
}

/// The camp the demo bot fights at.
const DEMO_CAMP: &str = "redjaw_lookout";

use solvane_game::game_root as root;

fn setting(name: &str) -> Option<String> {
    engine::env::text(name).or_else(|| sweep_default(name))
}

/// The ability sweep's own defaults, under any switch that is set: noon
/// with the clock held, on an open meadow. The PC run of 0.674 grew dark
/// from the paladin on, and a wall at the default start hid the dummies' feet.
fn sweep_default(name: &str) -> Option<String> {
    if engine::env::text("SOLVANE_DEMO").as_deref() != Some("abilities") {
        return None;
    }
    let v = match name {
        "SOLVANE_HOUR" => "12",
        "SOLVANE_CLOCK" => "stop",
        "SOLVANE_START" => "whispering_meadow_star_circle",
        _ => return None,
    };
    Some(v.to_string())
}

/// Whether this run is silent. Arnd (2026-12-08): test runs start mute.
/// A demo (`SOLVANE_DEMO`) or verify run is mute, a played game is not;
/// `SOLVANE_MUTE=1` mutes any run and `SOLVANE_MUTE=0` lets a test run be
/// heard. Everything still plays (music, the bard, every sound), unheard.
fn muted() -> EngineResult<bool> {
    match setting("SOLVANE_MUTE").as_deref() {
        Some("1") => Ok(true),
        Some("0") => Ok(false),
        Some(other) => Err(bad(format!(
            "SOLVANE_MUTE is `{other}`: use 1 (mute) or 0 (heard)"
        ))),
        None => Ok(engine::env::verify_run() || setting("SOLVANE_DEMO").is_some()),
    }
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

/// Lighting comparisons for shots (issue #374): `SOLVANE_LIGHT_AB` holds
/// any of `nolantern` (the belt lantern stays out), `neutralgrade` (Engine's
/// plain grade instead of the region's), `noairglow` (lamps light no air),
/// `dimfires` (dungeon fires at half strength and 0.6 of their reach) and
/// `darkeye` (the eye one stop darker inside a dungeon), comma separated. Unset: the game as it is.
#[derive(Clone, Copy, Default)]
struct LightAb {
    no_lantern: bool,
    neutral_grade: bool,
    no_air_glow: bool,
    dim_fires: bool,
    dark_eye: bool,
}

fn light_ab() -> EngineResult<LightAb> {
    let mut ab = LightAb::default();
    let Some(list) = setting("SOLVANE_LIGHT_AB") else {
        return Ok(ab);
    };
    for word in list.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        match word {
            "nolantern" => ab.no_lantern = true,
            "neutralgrade" => ab.neutral_grade = true,
            "noairglow" => ab.no_air_glow = true,
            "dimfires" => ab.dim_fires = true,
            "darkeye" => ab.dark_eye = true,
            other => {
                return Err(bad(format!(
                    "SOLVANE_LIGHT_AB has `{other}`: use nolantern, neutralgrade, noairglow, dimfires, darkeye"
                )))
            }
        }
    }
    Ok(ab)
}

/// Where the numbers for `unit` start: where its name stands (0.35 m over
/// its head; the HUD lifts them over the text), on the player's `own` body
/// the chest. Its body, else a wild animal still in its herd, else where
/// the fight has it.
fn head_of(
    world: &World,
    host: &Host,
    bodies: &Bodies,
    wildlife: &Wildlife,
    unit: UnitId,
    own: bool,
) -> Vec3 {
    let up = |h: f32| if own { h * 0.85 } else { h + 0.35 };
    let body = bodies.get(unit).and_then(|b| {
        let m = world.world_transform(b.entity).ok()?;
        Some(m.w_axis.truncate() + Vec3::Y * up(b.height_m))
    });
    body.unwrap_or_else(|| {
        let h = wildlife.unit_size(unit).map_or(1.0, |s| s.0);
        let feet = wildlife
            .body_feet(unit)
            .unwrap_or(Vec3::from_array(host.fight().unit(unit).pos()));
        feet + Vec3::Y * up(h)
    })
}

/// The full name of what dealt a blow or a heal ("Sun-Lance Smite",
/// "Attack" for a weapon swing); the numbers shorten it.
fn cause_name(host: &Host, cause: &Cause) -> String {
    match cause {
        Cause::Swing => "Attack".into(),
        Cause::Ability(id) | Cause::Status(id) => view::ability_or_status_name(host, id),
    }
}

/// The floating number for a fight event of the player's own fight: a hit
/// with what resistance took off it, a heal, or a word over whoever a blow
/// or spell did nothing to because of what they are (resisted whole,
/// immune, a spirit that mundane weapons pass through; Arnd, 2026-12-19: so
/// it doesn't look like a bug). Plain misses, dodges and parries show nothing.
fn fight_number(
    numbers: &mut Numbers,
    world: &World,
    host: &Host,
    seen: (&Bodies, &Wildlife),
    me: UnitId,
    e: &FightEvent,
) {
    let (user, target, cause) = match e {
        FightEvent::Hit {
            user,
            target,
            cause,
            ..
        }
        | FightEvent::Healed {
            user,
            target,
            cause,
            ..
        }
        | FightEvent::Missed {
            user,
            target,
            cause,
            ..
        } => (*user, *target, cause),
        _ => return,
    };
    if user != me && target != me {
        return;
    }
    let own = target == me;
    let head = head_of(world, host, seen.0, seen.1, target, own);
    let kind = if own {
        NumberKind::Taken
    } else {
        NumberKind::Dealt
    };
    match e {
        FightEvent::Hit {
            amount,
            crit,
            resisted,
            ..
        } => {
            let cause = cause_name(host, cause);
            numbers.push(target, own, head, *amount, *resisted, &cause, kind, *crit);
        }
        FightEvent::Healed { amount, crit, .. } => {
            let cause = cause_name(host, cause);
            numbers.push(
                target,
                own,
                head,
                *amount,
                0.0,
                &cause,
                NumberKind::Heal,
                *crit,
            );
        }
        FightEvent::Missed {
            kind: miss, status, ..
        } => {
            let word = match miss {
                MissKind::Resist => "Resisted",
                MissKind::Immune => "Immune",
                MissKind::InterruptHardened => "Interrupt resisted",
                MissKind::PassesThrough => "Needs magic",
                MissKind::Miss | MissKind::Dodge | MissKind::Parry => return,
            };
            // A status that missed names itself: the blow that brought it may have landed.
            let cause = match status {
                Some(id) => view::ability_or_status_name(host, id),
                None => cause_name(host, cause),
            };
            numbers.push_word(target, own, head, word, &cause, kind);
        }
        _ => {}
    }
}

/// A click reaches this far, metres (past it only Tab picks, at `TAB_RANGE_M`).
const CLICK_RANGE_M: f32 = 80.0;

/// What a click can land on this frame: the other players, the camp mobs
/// (their bodies too while they lie dead, for looting) and the wild animals
/// near the player. Not the player.
fn click_targets(
    world: &World,
    host: &Host,
    bodies: &Bodies,
    wildlife: &Wildlife,
    my_unit: UnitId,
) -> Vec<Pickable> {
    let mut v = vec![];
    for (u, b) in &bodies.units {
        let Ok(m) = world.world_transform(b.entity) else {
            continue;
        };
        if *u != my_unit {
            v.push(Pickable {
                unit: *u,
                feet: m.w_axis.truncate(),
                height_m: b.height_m,
                radius_m: (b.height_m * 0.22).clamp(0.3, 0.8),
                alive: b.alive,
            });
        }
    }
    for m in host.mobs() {
        if m.wild.is_none() || m.gone() || bodies.units.contains_key(&m.unit) {
            continue;
        }
        let (h, half) = wildlife.unit_size(m.unit).unwrap_or((0.8, 0.4));
        v.push(Pickable {
            unit: m.unit,
            feet: wildlife
                .body_feet(m.unit)
                .unwrap_or(Vec3::from_array(m.feet)),
            height_m: h,
            radius_m: half.clamp(0.25, (h * 0.5).max(0.25)),
            alive: host.fight().unit(m.unit).alive(),
        });
    }
    v
}

/// The named people of the towns near (quest givers, keepers, recruits)
/// a click can land on, by their place in `Folk::givers`.
fn person_targets(world: &World, folk: &solvane_game::townsfolk::Folk) -> Vec<Pickable> {
    (folk.givers().iter().enumerate())
        .filter_map(|(i, g)| {
            let feet = world.world_transform(g.entity?).ok()?.w_axis.truncate();
            Some(Pickable {
                unit: i,
                feet,
                height_m: 1.8,
                radius_m: 0.45,
                alive: true,
            })
        })
        .collect()
}

/// The unit a click at `cursor` lands on (pixels from the top left of a
/// `size` view, `ppp` pixels to an egui point): the body under it unless a
/// wall or a hill stands between, else the nameplate under it. `entity_of`
/// names a target's body (its label and its own collider).
fn click_pick(
    world: &World,
    size: Vec2,
    ppp: f32,
    cursor: Vec2,
    targets: &[Pickable],
    entity_of: impl Fn(UnitId) -> Option<EntityId>,
    me: EntityId,
) -> Option<Picked> {
    let (eye, dir) = world
        .camera()
        .ray_through(cursor.x, cursor.y, size.x, size.y);
    pick::click(
        eye,
        dir,
        CLICK_RANGE_M,
        targets,
        || click_nameplate(world, size, ppp, cursor, targets, &entity_of, eye),
        |unit, at, allowance| {
            let own = entity_of(unit);
            let delta = at - eye;
            let distance = delta.length();
            distance <= allowance
                || !world
                    .cast_ray_ignoring(eye, delta / distance, distance, me)
                    .is_some_and(|wall| wall.distance < distance - allowance && wall.entity != own)
        },
    )
}

// Engine draws a body's label above it, smaller far away (world_labels.rs).
fn click_nameplate(
    world: &World,
    size: Vec2,
    ppp: f32,
    cursor: Vec2,
    targets: &[Pickable],
    entity_of: &impl Fn(UnitId) -> Option<EntityId>,
    eye: Vec3,
) -> Option<Picked> {
    let plates: Vec<Plate> = targets
        .iter()
        .filter_map(|t| {
            let label = world.get::<Label>(entity_of(t.unit)?)?;
            let at = t.feet + Vec3::Y * label.above;
            let distance = at.distance(eye);
            let p = world.screen_point(at, size.x, size.y)?;
            let px = label.size * (12.0 / distance.max(1.0)).clamp(0.7, 1.0) * ppp;
            (distance <= label.max_distance).then(|| Plate {
                unit: t.unit,
                at: Vec2::new(p.x, p.y - px * 0.55),
                half: Vec2::new(
                    label.text.chars().count() as f32 * px * 0.27 + 4.0,
                    px * 0.7,
                ),
                distance,
            })
        })
        .collect();
    let unit = pick::plate(cursor, &plates)?;
    let t = targets.iter().find(|t| t.unit == unit)?;
    Some(Picked {
        unit,
        alive: t.alive,
        distance: t.feet.distance(eye),
    })
}

/// The stride follows net horizontal motion, so alternating slide
/// corrections cancel. Mutate only via MobStride::advance.
#[derive(Default)]
struct MobStride(Vec3);

impl MobStride {
    fn advance(&mut self, step: Vec3, dt: f32, order: [f32; 3], teleported: bool) -> f32 {
        let pace = order[0].hypot(order[2]);
        if teleported || dt <= 0. || pace == 0. {
            self.0 = Vec3::ZERO;
            return 0.;
        }
        // A collision can push farther than the requested movement.
        // Neither the push nor a change in floor height is a long stride.
        let moved = Vec3::new(step.x, 0., step.z);
        let velocity = (moved / dt).clamp_length_max(pace);
        self.0 = self.0.lerp(velocity, dt / (0.10 + dt));
        self.0.length().min(pace)
    }
}

#[test]
fn mob_stride_rejects_jitter_and_pushes_but_tracks_walk_and_run() {
    let mut stride = MobStride::default();
    let dt = 1. / 60.;
    let walk = [0.806, 0., 0.];
    for i in 0..60 {
        let step = Vec3::new(0., 0.3, if i % 2 == 0 { 0.02 } else { -0.02 });
        assert!(stride.advance(step, dt, walk, false) < 0.2);
    }
    for pace in [0.806, 3.373] {
        let order = [pace, 0., 0.];
        let step = Vec3::X * (pace * dt);
        for _ in 0..60 {
            stride.advance(step, dt, order, false);
        }
        assert!((stride.advance(step, dt, order, false) - pace).abs() < 0.01);
        assert!(stride.advance(Vec3::X, dt, order, false) <= pace);
    }
    assert_eq!(stride.advance(Vec3::X, dt, walk, true), 0.);
    assert_eq!(stride.advance(Vec3::X, dt, [0.; 3], false), 0.);
}

/// One mob's body in Engine.
struct MobBody {
    con: Option<Con>,
    entity: EntityId,
    model: String,
    /// `(camp, variant, creature, veteran, arms)` so a `UnitId` recycled within a
    /// single frame cleanly despawns the old visual before spawning the new one.
    identity: (usize, usize, String, Option<u64>, Option<u64>),
    feet: Vec3,
    stride: MobStride,
    /// What a humanoid holds (weapon meshes on its hands).
    held: Vec<EntityId>,
    /// A weapon still on its way into its hand.
    coming: Option<solvane_game::mob_arms::Coming>,
    /// Its medium, for a creature drawn as effect volumes (grave-wisp, dust devil).
    fx: solvane_game::fx_bodies::FxBody,
}

/// The keys and the mouse, turned into intents. Sends only what changed.
#[derive(Default)]
struct Controls {
    sent: Option<(f32, f32)>,
    walk: bool,
    auto_run: bool,
    rise: f32,
}

impl Controls {
    /// `keys`, `look_speed` (degrees per mouse count) and `invert_y` come
    /// from Settings.
    fn intents(
        &mut self,
        input: &Input,
        dt: f32,
        yaw: f32,
        cam: &mut Cam,
        keys: &Keys,
        look_speed: f32,
        invert_y: bool,
    ) -> Vec<Intent> {
        let mut out = vec![];
        let k = |a: Action| keys.get(a);
        let look = input.mouse_down(MouseButton::Right);
        let orbit = input.mouse_down(MouseButton::Left);
        let (dx, dy) = input.look_delta(look_speed);
        let dy = if invert_y { -dy } else { dy };
        // A/D turn; with the right mouse held they step aside instead.
        let ad = input.axis(k(Action::TurnLeft), k(Action::TurnRight));
        let mut new_yaw = yaw;
        let mut right = input.axis(k(Action::StepLeft), k(Action::StepRight));
        if look {
            right = (right + ad).clamp(-1.0, 1.0);
            new_yaw += dx;
            cam.pitch = (cam.pitch + dy).clamp(-60.0, 35.0);
        } else {
            new_yaw -= ad * 150.0 * dt;
            if orbit {
                cam.orbit += dx;
                cam.pitch = (cam.pitch + dy).clamp(-60.0, 35.0);
            }
        }
        if angle_diff(new_yaw, yaw).abs() > 0.01 {
            out.push(Intent::Face { yaw_deg: new_yaw });
        }
        // The arrow keys walk too, unless Settings gave them to something else.
        let arrows = !Action::all()
            .into_iter()
            .any(|a| matches!(keys.get(a), Key::Up | Key::Down));
        let mut forward = input.axis(k(Action::Back), k(Action::Forward));
        if arrows {
            forward += input.axis(Key::Down, Key::Up);
        }
        if look && orbit {
            forward = 1.0; // both buttons run forward
        }
        let forward = forward.clamp(-1.0, 1.0);
        if self.sent != Some((forward, right)) {
            out.push(Intent::Move { forward, right });
            self.sent = Some((forward, right));
            if forward != 0.0 {
                self.auto_run = false;
            }
        }
        let walk = input.down(k(Action::Walk));
        if walk != self.walk {
            out.push(Intent::Walk(walk));
            self.walk = walk;
        }
        if input.pressed(k(Action::AutoRun)) {
            self.auto_run = !self.auto_run;
            out.push(Intent::AutoRun(self.auto_run));
        }
        if input.pressed(k(Action::Jump)) {
            out.push(Intent::Jump);
        }
        // Held rise is shared by swimming and Ascension Wells.
        let rise = f32::from(input.down(k(Action::Jump))) - f32::from(input.down(k(Action::Dive)));
        if rise != self.rise {
            out.push(Intent::Rise(rise));
            self.rise = rise;
        }
        out
    }
}

/// The follow camera: behind the player and a little above, the player in
/// the lower middle of the frame (game concept g1), pulled in at walls.
struct Cam {
    /// Extra turn around the player (left-mouse drag); eases back as you run.
    orbit: f32,
    /// Degrees, negative looks down.
    pitch: f32,
    distance: f32,
    /// The smoothed yaw the camera looks along.
    yaw: f32,
    /// 0 under the sky, 1 under a roof (eased): indoors the camera comes
    /// close, so it stands in the room with the player and not out in the
    /// street looking in through the door.
    indoors: f32,
    /// The local roof probe controls framing. Colour also follows the
    /// mountain above the eye, even when the ceiling is out of reach.
    near_roof: bool,
    grade_cover: f32,
    /// Smoothed change in eye height when mounting and dismounting.
    saddle: f32,
    /// 0 on land, 1 swimming (eased): the camera comes down and close,
    /// just over the water, so the swimmer fills the frame.
    swim: f32,
    /// 0 above, 1 with the head under (eased): the camera follows the
    /// diver under the surface.
    under: f32,
    /// 0 on the ground, 1 on a wall (eased): the camera comes in and looks
    /// up the wall a little.
    wall: f32,
    /// The water surface at the player this frame, when in water.
    surface: Option<f32>,
}

/// How far behind the player the camera stays under a roof, m.
const INDOOR_CAM_M: f32 = 3.2;
/// How far behind a swimmer the camera stays, m.
const SWIM_CAM_M: f32 = 4.0;
/// The swimmer's pivot above the water, m (the head is at the surface).
const SWIM_PIVOT_M: f32 = 0.6;
/// How far behind a climber the camera stays, m.
const CLIMB_CAM_M: f32 = 4.4;
/// The eye keeps this far off the surface on either side, so the waterline
/// never cuts through the view.
const WATERLINE_GAP_M: f32 = 0.3;

impl Cam {
    /// Ease towards the player's facing (`dt` seconds on); the orbit eases
    /// back while the player moves.
    fn follow(&mut self, yaw: f32, dt: f32, moving: bool) {
        if moving {
            self.orbit *= (-dt * 2.5).exp();
        }
        let want = yaw + self.orbit;
        self.yaw += angle_diff(want, self.yaw) * (1.0 - (-dt * 6.0).exp());
    }

    /// The player's water and wall this frame (`feet` y, Engine's state).
    fn body(&mut self, feet_y: f32, state: &CharacterState, dt: f32) {
        let ease = |v: &mut f32, to: bool| {
            *v += (f32::from(u8::from(to)) - *v) * (1.0 - (-dt * 3.0).exp());
        };
        let holding = state.climbing || state.mantling;
        ease(&mut self.swim, state.swimming && !holding);
        ease(&mut self.under, state.head_under && !holding);
        ease(&mut self.wall, state.climbing);
        self.surface = (state.water_depth > 0.0 && !holding).then(|| feet_y + state.water_depth);
    }

    fn place(&mut self, world: &mut World, me: EntityId, feet: Vec3, dt: f32) {
        // Swimming the view flattens out over the water; under it, it looks
        // down on the diver a little; on a wall it looks up the wall.
        let mut pitch = self.pitch + (-4.0 - self.pitch) * self.swim;
        pitch += (-14.0 - pitch) * self.under;
        pitch += (6.0 - pitch) * self.wall;
        let (y, p) = (self.yaw.to_radians(), pitch.to_radians());
        let forward = Vec3::new(y.sin() * p.cos(), p.sin(), y.cos() * p.cos());
        // The pivot sits above the head, so the player stands low in the frame.
        // A swimmer's head is at the surface: the pivot comes down to just over
        // it, and under it to the diver's back; a climber's to the shoulders.
        let mut lift = 2.15 + self.saddle;
        if let Some(s) = self.surface {
            lift += (s + SWIM_PIVOT_M - feet.y - lift) * self.swim;
            lift += (1.2 - lift) * self.under;
        }
        lift += (1.6 - lift) * self.wall;
        let pivot = feet + Vec3::Y * lift;
        // A roof overhead (a ceiling, a cave): come close.
        self.near_roof = world.cast_ray_ignoring(pivot, Vec3::Y, 9.0, me).is_some();
        self.indoors = solvane_game::camera::ease_cover(self.indoors, self.near_roof, dt);
        // A low lintel can force the camera right against the head.
        // Frame at shoulder height indoors. Keep the roof probe above
        // the head so the change in framing cannot toggle the probe.
        let pivot = pivot - Vec3::Y * (0.68 * self.indoors * (1. - self.swim) * (1. - self.wall));
        let mut want =
            self.distance + (self.distance.min(INDOOR_CAM_M) - self.distance) * self.indoors;
        want += (want.min(SWIM_CAM_M) - want) * self.swim.max(self.under);
        want += (want.min(CLIMB_CAM_M) - want) * self.wall;
        let mut eye = solvane_game::camera::eye(world, me, pivot, -forward * want);
        // In water the eye is clearly over the surface, or, once the head
        // has gone under, clearly below it (Engine draws the view from under
        // the water there).
        if let Some(s) = self.surface {
            eye.y = if self.under > 0.5 {
                eye.y.min(s - WATERLINE_GAP_M)
            } else {
                eye.y.max(s + WATERLINE_GAP_M)
            };
        }
        world.look_first_person(eye, self.yaw, pitch);
    }
}

/// The region's light and air (`data/looks/light.json`) on Engine.
fn apply_light(world: &mut World, l: &RegionLight, hour: f32) -> EngineResult<()> {
    // SOLVANE_AIR=off shows the analytic sky, for before/after shots.
    let air = l
        .atmosphere
        .as_ref()
        .filter(|_| engine::env::flag("SOLVANE_AIR", true));
    let fog = if air.is_some() { 0.0 } else { l.air };
    let weather = SkyWeather {
        cover: l.clouds.cover,
        density: l.clouds.density,
        fog,
        ..SkyWeather::CLEAR
    };
    world.set_physical_sky(Some(PhysicalSky::at_hour(hour).with_weather(weather)));
    world.set_atmosphere(air.map(atmosphere))?;
    let shapes = l
        .cloud_shapes
        .as_ref()
        .filter(|_| engine::env::text("SOLVANE_CLOUDS").as_deref() != Some("flat"));
    world.set_volumetric_clouds(shapes.map(|c| {
        let clouds = VolumetricClouds::cumulus()
            .bottom(c.bottom_m)
            .thickness(c.thickness_m)
            .size(c.size_m)
            .detail(c.detail)
            .steps(c.steps);
        match c.wind_mps {
            Some([x, z]) => clouds.wind(x, z),
            None => clouds,
        }
    }))?;
    apply_grade(world, l, 0.0, &solvane_game::look::GradeShift::NONE)?;
    world.set_ambient_occlusion(Some(AmbientOcclusion::new(
        l.ambient_occlusion.radius_m,
        l.ambient_occlusion.intensity,
    )?));
    Ok(())
}

/// Engine's atmosphere for an air from `data/looks/light.json`.
fn atmosphere(a: &solvane_game::look::Air) -> Atmosphere {
    let mut air = Atmosphere::earth()
        .haze(a.haze)
        .distance_scale(a.distance_scale);
    if let Some(h) = a.haze_height_m {
        air = air.haze_height(h);
    }
    if let Some([r, g, b]) = a.ground {
        air = air.ground_albedo(rgb(r, g, b));
    }
    air
}

/// The air where the camera is: the continent's regions round it, each
/// with its own air (`light.json` `air`) or the start's (`base`).
fn air_at(
    c: &Continent,
    airs: &std::collections::BTreeMap<String, solvane_game::look::Air>,
    base: &solvane_game::look::Air,
    x: f32,
    z: f32,
) -> solvane_game::look::Air {
    let parts = c
        .regions_at(x, z)
        .map(|(r, w)| (airs.get(&c.map.regions[r].biome).unwrap_or(base), w));
    solvane_game::look::Air::mix(parts).unwrap_or_else(|| base.clone())
}

/// The region's colour grade, blended towards its night grade as the sun
/// goes down (`data/looks/light.json` `grade.night`). Called every frame.
/// Under a roof or rock cover (`roofed` 0..1) the night grade mostly gives
/// way: a lamp-lit room at night is warm and readable, not moonlit grey.
fn apply_grade(
    world: &mut World,
    l: &RegionLight,
    roofed: f32,
    shift: &solvane_game::look::GradeShift,
) -> EngineResult<()> {
    let night = world.physical_sky().map_or(0.0, |s| s.lighting().night)
        * (1.0 - ROOFED_NIGHT_LIFT * roofed.clamp(0.0, 1.0));
    let g = l.grade.at_night(night).shifted(shift);
    // The eye opens up less at night, so the night grade stays dark.
    if world.eye_adaptation().is_some() {
        let eye = EyeAdaptation::default().range(1.0, l.grade.eye_brighter_at_night(night))?;
        world.set_eye_adaptation(Some(eye));
    }
    if light_ab()?.neutral_grade {
        return world.set_color_grade(ColorGrade::default());
    }
    world.set_color_grade(ColorGrade {
        exposure: g.exposure,
        contrast: g.contrast,
        saturation: g.saturation,
        temperature: g.temperature,
        tint: 0.0,
        shadows: Vec3::from_array(g.shadows),
        highlights: Vec3::from_array(g.highlights),
        vignette: g.vignette,
        colors: g.color_mix(),
    })
}

/// How much of the night grade a room under a roof takes away (1: all).
const ROOFED_NIGHT_LIFT: f32 = 0.8;

/// The game's version (the `VERSION` file), written into every save.
const VERSION: &str = include_str!("../../VERSION");

fn version() -> &'static str {
    VERSION.trim()
}

/// The play loop: one per-frame closure, made when a character enters the world.
type Play = Box<dyn FnMut(&mut World, &Frame) -> EngineResult<()>>;

/// How the world is entered: alone (friends may be invited later), opened
/// to friends at once, or as a friend's guest with their world's code.
#[derive(Clone, Debug, PartialEq)]
enum Coop {
    Solo,
    /// Opened at once over gamehub's relay (the co-op demos' recipe).
    Host,
    /// A friend's world over gamehub's relay, by code (the co-op demos' recipe).
    Join(String),
    /// Opened at once over the game server (`SOLVANE_COOP=serve`).
    Serve,
    /// A friend's world over its game server: the lobby code, and the
    /// addresses it gave on the host's own network (Join game).
    Visit {
        code: String,
        direct: Vec<String>,
    },
}

/// The co-op session in play (alpha M6, `coop.rs`).
enum Session {
    Solo,
    /// Over gamehub's relay: local companions and the co-op demos.
    Hosting(Box<HostSide>),
    Guest(Box<GuestSide>),
    /// This world open to others over the game server (`PlayLoop::game_server`).
    Serving,
    /// In a friend's world over its game server.
    Visiting(Box<DirectGuest>),
}

impl Session {
    fn active(&self) -> bool {
        !matches!(self, Session::Solo)
    }

    fn guest(&self) -> bool {
        matches!(self, Session::Guest(_) | Session::Visiting(_))
    }

    /// What this screen's player wants: applied by the host, or sent to it.
    fn act(&mut self, host: &mut Host, who: PlayerId, intent: Intent) {
        match self {
            Session::Guest(g) => g.act(host, intent),
            Session::Visiting(g) => g.act(host, intent),
            _ => host.apply_intent(who, intent),
        }
    }
}

/// A friend or a host in this same process, for verify runs (`SOLVANE_DEMO=coop`, `coop-guest`).
enum Peer {
    Guests(Vec<net::BotGuest>),
    Host(Box<net::HeadlessHost>),
}

/// The play asks to go back to the menu (Save and quit to menu, a co-op
/// session over), with a line to show there, or to play on in another world
/// (Join game, Leave game). The game then drops the play, resets the world
/// (`World::reset`) and opens the title room again, or loads the other world
/// with the saved character, in this same process.
#[derive(Clone, Default)]
struct ToMenu(Rc<RefCell<Option<Back>>>);

/// Where the play goes when it ends.
enum Back {
    /// The title room, with a line to show there.
    Menu(Option<String>),
    /// Straight into another world with this (saved) character: a friend's
    /// game, or home again from one.
    Play(Box<CharacterSave>, Coop, String),
}

impl ToMenu {
    fn ask(&self, notice: Option<String>) {
        *self.0.borrow_mut() = Some(Back::Menu(notice));
    }

    /// Play on as `character` in another world (`how`), `text` on the loading screen.
    fn switch(&self, character: CharacterSave, how: Coop, text: String) {
        *self.0.borrow_mut() = Some(Back::Play(Box::new(character), how, text));
    }

    fn take(&self) -> Option<Back> {
        self.0.borrow_mut().take()
    }
}

/// Trips back to the menu so far (`SOLVANE_DEMO=menu` goes once).
static MENU_TRIPS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Back from the world: the title room and the front end being made ready
/// on a thread under the loading screen, with the line to show.
struct Returning {
    load: std::thread::JoinHandle<EngineResult<(Title, Front)>>,
    notice: Option<String>,
}

/// A made character for the co-op demos (the in-process friend, or this
/// screen's player as a guest): a human of `class` at `level`.
fn demo_character(
    rules: &'static Rules,
    name: &str,
    people: &str,
    class: &str,
    level: u32,
) -> EngineResult<CharacterSave> {
    demo_character_with_faith(rules, name, people, class, level, None)
}

fn demo_character_with_faith(
    rules: &'static Rules,
    name: &str,
    people: &str,
    class: &str,
    level: u32,
    faith: Option<&str>,
) -> EngineResult<CharacterSave> {
    use solvane_rules::save::{Body, Look, NewCharacter};
    let [low, high] = rules
        .character
        .races
        .get(people)
        .ok_or_else(|| bad(format!("Unknown people {people}")))?
        .height_m;
    let deity = match faith {
        Some(id) => Some(id.to_owned()),
        None => rules
            .deities_of(people, class)
            .map_err(bad)?
            .first()
            .cloned()
            .flatten(),
    };
    let mut c = rules
        .new_character(
            &NewCharacter {
                name: name.into(),
                people: people.into(),
                class: class.into(),
                deity,
                look: Look {
                    body: Body::F,
                    height_m: 1.72_f32.clamp(low, high),
                    face_seed: 3,
                    persona: Default::default(),
                    face: Default::default(),
                    skin_tone: 0.0,
                    hair: String::new(),
                    beard: String::new(),
                    hair_colour: Some(engine::srgb::Srgb([0x5a, 0x3c, 0x26])),
                    skin_colour: None,
                    brows: String::new(),
                    complexion: String::new(),
                    eye_colour: Some(engine::srgb::Srgb([0x4a, 0x6b, 0x8a])),
                },
                world: front::WORLD.into(),
                seed: 11,
            },
            version(),
            now_s(),
        )
        .map_err(|e| bad(e.0))?;
    if level != c.level {
        c.inventory = solvane_game::host::starting_inventory(rules, class, level, PlayerId(1), 11)
            .map_err(bad)?;
        c.level = level;
    }
    Ok(c)
}

/// Every asset file the game needs is there, or the game does not start:
/// one error with the whole list (no stand-ins).
fn check_assets() -> EngineResult<()> {
    let looks = solvane_game::items_look::ItemLooks::load(root().join("../data/looks/items.json"))
        .map_err(bad)?;
    let garments = looks.armour.garment_ids();
    let mut missing = solvane_game::character::missing_assets(&root(), &garments, clips_on());
    missing.extend(solvane_game::livestock::missing_files(&root()));
    missing.extend(solvane_game::dojo_room::missing_files(&root()));
    missing.extend(solvane_game::town_cats::missing_files(&root()));
    missing.extend(solvane_game::wildlife::missing_files(&root()));
    missing.extend(solvane_game::sounds::missing_files(&root()));
    missing.extend(solvane_game::soundtrack::missing_files(&root()));
    missing.extend(solvane_game::loading::missing_files(&root()));
    missing.extend(solvane_game::pockets::missing_files(&root()));
    missing.extend(solvane_game::habitat_pockets::missing_files(&root()));
    missing.extend(solvane_game::dungeon_props::missing_files(&root()));
    let folk = FolkSpec::load(&root()).map_err(bad)?;
    missing.extend(solvane_game::townsfolk::missing_files(&root(), &folk));
    if missing.is_empty() {
        return Ok(());
    }
    let shown: Vec<String> = missing
        .iter()
        .take(40)
        .map(|p| format!("  {}", p.display()))
        .collect();
    let more = missing.len().saturating_sub(shown.len());
    Err(bad(format!(
        "{} asset files are missing (see systems/ASSETS.md for where they come from):\n{}{}",
        missing.len(),
        shown.join("\n"),
        if more > 0 {
            format!("\n  ... and {more} more")
        } else {
            String::new()
        }
    )))
}

/// The combat clip library is needed unless `SOLVANE_CLIPS=off` (test runs
/// on machines without PrivateAssets; the player then fights without clips).
fn clips_on() -> bool {
    setting("SOLVANE_CLIPS").as_deref() != Some("off")
}

/// Both the loading screen and streamed arrivals use the same prepared plan.
fn town_arrived(
    folk: &mut Folk,
    sounds: &mut Sounds,
    towns: &solvane_game::towns::NearTowns,
    id: &str,
) -> EngineResult<()> {
    let planned = towns
        .planned_of(id)
        .ok_or_else(|| bad(format!("the town {id} was drawn without a plan")))?;
    folk.town_drawn(id, planned.clone(), towns.map().world_map())
        .map_err(bad)?;
    sounds.town_drawn(&planned, towns.fires_inside(id), towns.voices_of(id));
    Ok(())
}

/// The camp of a town's watch: its guards at their posts, at the level
/// the bestiary gives them, asleep while no player is near.
fn watch_camp(
    rules: &Rules,
    w: &solvane_game::townsfolk::NewWatch,
) -> Result<solvane_game::encounters::Camp, String> {
    use solvane_game::encounters::{Camp, CampMob, TownWatch};
    let level = rules
        .creature(&w.creature)
        .map_err(|e| e.to_string())?
        .levels[0];
    // The camp stands where its first guard does (a camp shot looks there).
    let first = w.posts.first().map_or([0.0, 0.0], |p| p.0);
    Ok(Camp {
        id: format!("watch_{}", w.town),
        name: format!("The watch of {}", w.town),
        at: [first[0] as f32, first[1] as f32],
        site: None,
        y: None,
        patrol: None,
        sleeps: true,
        front: None,
        active: Vec::new(),
        named: Vec::new(),
        starter: false,
        window: None,
        watch: Some(TownWatch {
            centre: [w.centre[0] as f32, w.centre[1] as f32],
            radius: w.radius as f32,
        }),
        perches: Vec::new(),
        roam: Vec::new(),
        mobs: (w.posts.iter())
            .map(|(at, yaw)| CampMob {
                creature: w.creature.clone(),
                level,
                at: [(at[0] - first[0]) as f32, (at[1] - first[1]) as f32],
                yaw_deg: engine::townsfolk::plan_yaw_deg(*yaw),
                role: "guard".into(),
                perch_y: None,
            })
            .collect(),
    })
}

/// Where the frames that took too long are listed (in the folder the game runs from).
const HITCH_LOG: &str = "hitch.log";

/// What each part of the game's own update cost this frame, for Engine's
/// hitch log: a slow frame names the part that was slow. The main thread
/// stays clear of heavy work, and this is how an offender is found.
struct Parts {
    since: std::time::Instant,
}

impl Parts {
    fn start() -> Parts {
        Parts {
            since: std::time::Instant::now(),
        }
    }

    /// The time since the last mark belongs to `name`.
    fn mark(&mut self, world: &mut World, name: &'static str) {
        let now = std::time::Instant::now();
        let ms = (now - self.since).as_secs_f32() * 1000.0;
        self.since = now;
        // (Engine prints those of 0.5 ms or more for a frame that hitched;
        // its CPU trace, ENGINE_CPU_TRACE=1, averages them all.)
        if ms >= 0.02 {
            world.hitch_span(name, ms, "");
        }
    }
}

/// Humanoid camps this near a player are dressed ahead of waking (m).
const HUMANOID_PREPARE_M: f32 = 600.0;

/// Start-up timing before the world shows: each step of 50 ms or more is
/// noted with its time (the cheat menu's log; the console with
/// `SOLVANE_VERBOSE=1`), so a slow start names its cause.
fn startup_mark(step: &str) {
    use std::sync::Mutex;
    use std::time::Instant;
    static LAST: Mutex<Option<(Instant, Instant)>> = Mutex::new(None);
    let now = Instant::now();
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let (first, prev) = last.unwrap_or((now, now));
    let ms = (now - prev).as_secs_f64() * 1000.0;
    if ms >= 50.0 {
        solvane_game::gnote!(
            "solvane: start-up {step} {ms:.0} ms (at {:.1} s)",
            (now - first).as_secs_f64()
        );
    }
    *last = Some((first, now));
}

/// `solvane --check-install`: the player build's files are all there.
fn check_install() -> EngineResult<()> {
    solvane_game::manual::check().map_err(bad)?;
    UiSkin::load(root().join("ui/skin.json"))?;
    for dir in [
        land::textures_dir(),
        land::areas_dir(),
        solvane_game::pockets::props_dir(),
    ] {
        if !dir.is_dir() {
            return Err(bad(format!("Missing directory {}", dir.display())));
        }
    }
    println!("Solvane installation verified in {}", root().display());
    Ok(())
}

/// The system's allocator, with a report in the log when memory runs out
/// (see `memory_watch`).
#[global_allocator]
static ALLOCATOR: solvane_game::memory_watch::Guarded = solvane_game::memory_watch::Guarded;

/// The runs without a window, by the first argument: `--server` (what
/// `solvane-server` starts: the world open to players, server_mode.rs; it
/// draws nothing, so it needs none of the models, garments and clips the
/// asset check looks for) and `--check-install`. `None`: the game.
fn windowless(rules: &'static Rules) -> Option<EngineResult<()>> {
    let first = std::env::args_os().nth(1);
    if first.as_deref() == Some(std::ffi::OsStr::new("--server")) {
        let args: Vec<String> = std::env::args().skip(2).collect();
        return Some(server_mode::run(rules, &args));
    }
    if let Err(e) = solvane_game::options::install_bindings(rules)
        .map_err(bad)
        .and_then(|()| check_assets())
    {
        return Some(Err(e));
    }
    (first.as_deref() == Some(std::ffi::OsStr::new("--check-install"))).then(check_install)
}

fn main() -> EngineResult<()> {
    solvane_game::memory_watch::start();
    startup_mark("begin");
    // The rules live as long as the game (the fight borrows them).
    let rules: &'static Rules =
        Box::leak(Box::new(Rules::load(root().join("../data")).map_err(bad)?));
    if let Some(done) = windowless(rules) {
        return done;
    }
    startup_mark("rules and assets");
    let FrontEndSetup {
        front_demo,
        mut front,
        title_demo,
        prefs,
        direct,
        settings,
        options_skin,
        demo,
        options_shot,
    } = front_end_setup(rules)?;
    // The title screen comes first whenever the front end does, except in
    // the scripted front end demo.
    let light = LightFile::load(&root().join("../data/looks/light.json")).map_err(bad)?;
    // The front end stands in an alcove of the title's room: the room lives
    // on behind it (in the scripted front end demo too).
    let mut in_front = front_demo;
    let mut title = open_title(&mut front, front_demo, &light, title_demo)?;
    let mut play: Option<Play> = None;
    // The play asks for the menu here; `returning` is the way back.
    let to_menu = ToMenu::default();
    let mut returning: Option<Returning> = None;
    let mut switching: Option<engine::parallel::Job<EngineResult<PlayPrep>>> = None;
    // Plays entered from the front end (two in SOLVANE_DEMO=menu).
    let mut plays = 0u32;
    // Back from the world: frames the title room has run under the loading screen.
    let mut reveal: Option<u32> = None;
    // When the title room last came up, and whether its census was reported.
    let mut menu_since = 0.0f32;
    let mut menu_told = false;
    // SOLVANE_COOP=host opens the world to friends at once; join:<code>
    // joins a friend's (with SOLVANE_PLAY's character), join-file:<path>
    // reads the code from a file (two-process tests: the host writes it,
    // SOLVANE_COOP_CODE_FILE).
    start_direct_play(rules, &mut front, &mut play, &prefs, &to_menu, direct)?;
    startup_mark("play");
    let mut entering: Option<WorldEntry> = None;
    let mut ahead: Option<ahead::Ahead> = None;
    let mute = muted()?;
    // The front end has the theme; the world's own music takes over inside.
    let mut front_music = Soundtrack::load(&root(), now_s() ^ 0x5EED).map_err(bad)?;
    // The song of the way in (data/soundtrack.json `travel`): from the turn
    // to the passage through the loading, handed to the world, which ends it.
    let mut travel: Option<TravelSong> = None;
    // The longest the title room's passage took to draw (ms).
    let mut way_ms = 0.0f32;
    let mut screenshots = solvane_game::screenshots::Screenshots::new(&root())?; // F10, Shift+F10
    let mut not_playing = solvane_game::close_button::CloseButton::default();
    Engine::run_with_settings("Solvane", settings, move |world, frame| {
        if frame.first {
            first_frame(world, mute)?;
        }
        solvane_game::memory_watch::census_now_and_then(world, frame.time, frame.dt);
        // The player's display and graphics settings, and Ctrl+Enter's full screen kept.
        prefs.borrow_mut().keep_in_step(world)?;
        screenshots.frame(world, frame, &options_skin)?;
        if let Some(p) = play.as_mut() {
            let r = p(world, frame);
            prefs.borrow().overlay(world, frame, &options_skin);
            r?;
            // Back to the menu, in this process: the play and everything it
            // holds go, the world starts afresh, and the title room and the
            // front end are made ready on a thread under the loading screen.
            if let Some(back) = to_menu.take() {
                play = None;
                world.reset();
                world.check(
                    "the world is empty after the reset",
                    world.entity_count() == 0,
                );
                match back {
                    Back::Menu(notice) => {
                        returning = Some(back_to_menu(
                            world,
                            &mut front,
                            notice,
                            &options_skin,
                            rules,
                        )?)
                    }
                    Back::Play(c, how, text) => {
                        switching = Some(switch_world(
                            world,
                            *c,
                            how,
                            &text,
                            &options_skin,
                            rules,
                            prefs.borrow().opts.population,
                        )?)
                    }
                }
            }
            return Ok(());
        }
        // Outside play nothing needs saving: the close button quits at once,
        // also after a play that took it over went back to the menu.
        not_playing.not_playing(world);
        // Into another world (Join game, Leave game): the play comes once it is made.
        if let Some(job) = switching.as_mut() {
            if let Some(result) = job.poll() {
                switching = None;
                let prep = result.map_err(bad)??;
                play = Some(prep(prefs.clone(), None, to_menu.clone())?);
            }
            return Ok(());
        }
        // The title room and the front end come back once ready.
        if let Some(r) = returning.take() {
            if !r.load.is_finished() {
                returning = Some(r);
                return Ok(());
            }
            let (mut t, mut f) = r
                .load
                .join()
                .map_err(|_| bad("the thread that loads the menu panicked"))??;
            let trips = MENU_TRIPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            world.report("menu_trips", trips);
            // SOLVANE_DEMO=menu: Continue with the character just saved.
            if demo.as_deref() == Some("menu") {
                t.script(vec![(12.0, Some(TitleOut::Continue))]);
            }
            f.set_notice(r.notice);
            f.set_room(t.room_turn());
            entering = None;
            in_front = false;
            travel = None;
            front_music = Soundtrack::load(&root(), now_s() ^ 0x5EED).map_err(bad)?;
            front = Some(f);
            title = Some(t);
            // The loading screen stays up while the title room builds and
            // its materials compile (seconds on the main thread's first
            // frames, as at start); `reveal` lifts it once that is done.
            reveal = Some(0);
            menu_since = frame.time;
            menu_told = false;
            return Ok(());
        }
        {
            // The front end has the theme only: master and music levels.
            let p = prefs.borrow();
            world
                .audio_mut()
                .set_master_volume(Levels::gain(p.opts.sound.master));
            front_music.set_level(p.opts.sound.soundtrack);
            p.overlay(world, frame, &options_skin);
        }
        // The front end and the title room; then the passage behind the
        // room's mouth, seen from the camera as this frame left it.
        let r = (|| -> EngineResult<()> {
            front_frame(
                world,
                frame,
                &mut front,
                &mut entering,
                &mut ahead,
                &mut travel,
                &prefs,
                &mut front_music,
                &mut title,
                &light,
                &mut play,
                &to_menu,
                &mut plays,
                &mut in_front,
                &options_shot,
                &options_skin,
                rules,
                front_demo,
            )?;
            Ok(())
        })();
        if let Some(n) = reveal {
            reveal = if n >= 2 && world.materials_ready() {
                world.hide_loading(0.8);
                None
            } else {
                Some(n + 1)
            };
        }
        title_room_reports(
            world,
            frame,
            &play,
            &title,
            &reveal,
            &mut menu_told,
            menu_since,
            &demo,
            &front,
            &mut way_ms,
        )?;
        r
    })
}

/// While the title room shows: the SOLVANE_DEMO=menu census, and the passage in its wall drawn under the loading screen.
fn title_room_reports(
    world: &mut World,
    frame: &Frame,
    play: &Option<Play>,
    title: &Option<Title>,
    reveal: &Option<u32>,
    menu_told_io: &mut bool,
    menu_since: f32,
    demo: &Option<String>,
    front: &Option<Front>,
    way_ms_io: &mut f32,
) -> EngineResult<()> {
    let mut menu_told = *menu_told_io;
    let mut way_ms = *way_ms_io;
    // SOLVANE_DEMO=menu: what the world and the GPU hold in the title
    // room, at start and after the trip (the same, if nothing leaked).
    if play.is_none()
        && title.is_some()
        && reveal.is_none()
        && !menu_told
        && frame.time - menu_since > 8.0
        && demo.as_deref() == Some("menu")
    {
        menu_told = true;
        let trips = MENU_TRIPS.load(std::sync::atomic::Ordering::Relaxed);
        world.report(
            format!("census_menu{trips}"),
            world.resource_census().to_string(),
        );
    }
    if play.is_none() {
        if let (Some(t), Some(f)) = (title.as_ref(), front.as_ref()) {
            let t0 = std::time::Instant::now();
            solvane_game::loading::warm(&frame.ui, f.skin(), frame.time);
            solvane_game::loading::way_in(&frame.ui, f.skin(), t.way_camera(world), frame.time);
            // Its cost on the main thread (verify runs read it back).
            let ms = t0.elapsed().as_secs_f32() * 1000.0;
            if ms > way_ms && engine::env::verify_run() {
                eprintln!("solvane: the passage in the wall took {ms:.2} ms");
            }
            way_ms = way_ms.max(ms);
            world.report("way_in_ms_max", way_ms);
        }
    }
    *menu_told_io = menu_told;
    *way_ms_io = way_ms;
    Ok(())
}

/// What `front_end_setup` hands on to the rest of the setup.
struct FrontEndSetup {
    front_demo: bool,
    front: Option<Front>,
    title_demo: bool,
    prefs: Rc<RefCell<Prefs>>,
    direct: bool,
    settings: Settings,
    options_skin: UiSkin,
    demo: Option<String>,
    options_shot: Option<String>,
}

/// The player's settings, the demo switches and the front end (scripted in SOLVANE_DEMO=front).
fn front_end_setup(rules: &'static Rules) -> EngineResult<FrontEndSetup> {
    // The player's settings (Settings screen; options.json beside the saves).
    // Test runs play on the defaults and keep nothing (SOLVANE_OPTIONS=<file>
    // gives them a file).
    let test_run = engine::env::verify_run() || setting("SOLVANE_DEMO").is_some();
    let prefs = Rc::new(RefCell::new(
        Prefs::load(options::path(&default_save_root(), test_run)).map_err(bad)?,
    ));
    if let Some(p) = prefs.borrow().path() {
        solvane_game::gnote!("solvane: settings in {}", p.display());
    }
    // SOLVANE_OPTIONS_SHOT=<page>: the Settings screen opens on that page
    // (Display, Graphics, Sound, Controls, Interface), for verify shots;
    // =all turns to the next page every 3 s.
    let options_shot = setting("SOLVANE_OPTIONS_SHOT");
    if let Some(page) = &options_shot {
        prefs.borrow_mut().ui.show_page(page);
    }
    let settings = prefs.borrow().opts.startup(
        Settings::default()
            .window(WIDTH, HEIGHT)
            .vsync(false)
            .quality(Quality::High),
    );
    let options_skin = UiSkin::load(root().join("ui/skin.json"))?;
    // Verify runs and the demos go straight into the world with the default
    // character; SOLVANE_DEMO=front scripts the front end instead (create a
    // character, enter the world, save). SOLVANE_PLAY=<name> enters with a
    // saved character.
    let demo = setting("SOLVANE_DEMO");
    // SOLVANE_DEMO=menu: the front end demo, then Save and quit to menu
    // after the save, Continue from the title room and the same character
    // in the world again (all in this process; see MENU_TRIPS).
    // SOLVANE_DEMO=newcomer: the same way in, then play as a person's (newcomer_check.rs).
    let front_demo = matches!(demo.as_deref(), Some("front" | "menu" | "newcomer"));
    // SOLVANE_DEMO=title: the title screen, a plate picked by key at 8 s and
    // New Character chosen at 12 s (verify shots of the opening and the way
    // out); SOLVANE_TITLE_PICK=continue shoots the shatter instead,
    // =settings opens the Settings screen over the room.
    let title_demo = demo.as_deref() == Some("title");
    let direct = (engine::env::verify_run() || demo.is_some()) && !front_demo && !title_demo;
    let front = if direct {
        None
    } else {
        let mut f = Front::new(&root(), rules, version())?;
        if front_demo {
            let name: String = format!(
                "Grakka{}",
                ["a", "o", "u", "ash", "ul"][(now_s() % 5) as usize]
            );
            // SOLVANE_FRONT_SHOT=<people>[,<people>...]: creation shows each
            // people for 3 s and never begins (calibration shots of the room).
            let overview = setting("SOLVANE_FRONT_OVERVIEW");
            let steps = match setting("SOLVANE_FRONT_SHOT") {
                // SOLVANE_FRONT_OVERVIEW=<class>[:<level>[:<ability>[:pet]]]:
                // creation opens the class overview and never begins.
                None if overview.is_some() => {
                    let o = overview.unwrap_or_default();
                    let mut it = o.split(':');
                    let class = it.next().unwrap_or("necromancer").to_string();
                    let level = it.next().and_then(|l| l.parse().ok()).unwrap_or(20);
                    let ability = it.next().map(str::to_string);
                    let pet = it.next() == Some("pet");
                    vec![
                        (0.5, Step::NewCharacter),
                        (
                            1.0,
                            Step::People(setting("SOLVANE_FRONT_PEOPLE").unwrap_or("human".into())),
                        ),
                        (1.5, Step::Class(class)),
                        (2.5, Step::Overview(level, ability, pet)),
                    ]
                }
                Some(list) => {
                    let mut steps = vec![(0.5, Step::NewCharacter)];
                    for (i, p) in list.split(',').enumerate() {
                        steps.push((1.0 + 3.0 * i as f32, Step::preview(p)?));
                    }
                    steps
                }
                // SOLVANE_FRONT_PEOPLE / SOLVANE_FRONT_CLASS: who is made
                // (an orc shaman, else; a human starts at Valenport).
                None => vec![
                    (0.5, Step::NewCharacter),
                    (
                        1.0,
                        Step::People(setting("SOLVANE_FRONT_PEOPLE").unwrap_or("orc".into())),
                    ),
                    (
                        1.5,
                        Step::Class(setting("SOLVANE_FRONT_CLASS").unwrap_or("shaman".into())),
                    ),
                    (2.0, Step::RandomFace),
                    (2.5, Step::Name(name)),
                    (3.0, Step::Begin),
                ],
            };
            f.script(steps, 7);
        }
        Some(f)
    };
    Ok(FrontEndSetup {
        front_demo,
        front,
        title_demo,
        prefs,
        direct,
        settings,
        options_skin,
        demo,
        options_shot,
    })
}

/// The title room behind the front end (scripted in SOLVANE_DEMO=title).
fn open_title(
    front: &mut Option<Front>,
    front_demo: bool,
    light: &LightFile,
    title_demo: bool,
) -> EngineResult<Option<Title>> {
    let title = match front.as_mut() {
        Some(f) if front_demo => {
            let t = Title::new(&root(), &light, false)?;
            f.set_room(t.room_turn());
            Some(t)
        }
        Some(f) => {
            let mut t = Title::new(&root(), &light, f.has_characters() || title_demo)?;
            f.set_room(t.room_turn());
            if title_demo {
                let pick = match setting("SOLVANE_TITLE_PICK").as_deref() {
                    Some("continue") => TitleOut::Continue,
                    Some("settings") => TitleOut::Settings,
                    _ => TitleOut::NewCharacter,
                };
                // SOLVANE_TITLE_PICK=none: no pick, the room plays on
                // (to shoot the griffin's whole flight).
                // SOLVANE_TITLE_PICK=lever: no pick; the density lever is
                // thrown to High at 6.5 s and to Low at 8 s (shots of a throw).
                match setting("SOLVANE_TITLE_PICK").as_deref() {
                    Some("none") => {}
                    // SOLVANE_TITLE_PICK=drum: the XP drum rolls up to x2 from
                    // 6.5 s, down to x0.2 from 9 s.
                    Some("drum") => t.script_drum(vec![
                        (6.5, 1),
                        (7.0, 1),
                        (9.0, -1),
                        (9.5, -1),
                        (10.0, -1),
                        (10.5, -1),
                        (11.2, -1),
                    ]),
                    Some("lever") => {
                        t.script_lever(vec![(6.5, Population::High), (8.0, Population::Low)])
                    }
                    _ => t.script(vec![(8.0, None), (12.0, Some(pick))]),
                }
                t.cat_awake();
            }
            Some(t)
        }
        _ => None,
    };
    Ok(title)
}

/// Back to the menu after the world reset: the title room and the front end
/// are made ready on a thread under the loading screen.
fn back_to_menu(
    world: &mut World,
    front: &mut Option<Front>,
    notice: Option<String>,
    skin: &UiSkin,
    rules: &'static Rules,
) -> EngineResult<Returning> {
    solvane_game::gnote!(
        "solvane: back to the menu (world reset {})",
        world.generation()
    );
    world.show_loading(solvane_game::loading::screen(skin, "Back to the hall..."));
    let kept = front.take();
    let load = engine::parallel::spawn_background("menu load", move || {
        let mut f = match kept {
            Some(f) => f,
            None => Front::new(&root(), rules, version())?,
        };
        f.back();
        let t = Title::new(&root(), &light_file()?, f.has_characters())?;
        Ok((t, f))
    })
    .map_err(|e| bad(format!("menu load thread: {e}")))?;
    Ok(Returning { load, notice })
}

/// Into another world after the world reset (Join game, Leave game): the
/// saved character's play is made on a worker under the loading screen.
fn switch_world(
    world: &mut World,
    character: CharacterSave,
    how: Coop,
    text: &str,
    skin: &UiSkin,
    rules: &'static Rules,
    population: Population,
) -> EngineResult<engine::parallel::Job<EngineResult<PlayPrep>>> {
    solvane_game::gnote!("solvane: {text} (world reset {})", world.generation());
    world.show_loading(solvane_game::loading::screen(skin, text));
    Ok(engine::parallel::Job::start("play load", move || {
        prepare_play(rules, Some(character), false, how, population, None)
    })?)
}

/// SOLVANE_COOP and SOLVANE_PLAY: open or join a world, and go straight into it with a saved or the default character.
fn start_direct_play(
    rules: &'static Rules,
    front: &mut Option<Front>,
    play: &mut Option<Play>,
    prefs: &Rc<RefCell<Prefs>>,
    to_menu: &ToMenu,
    direct: bool,
) -> EngineResult<()> {
    let coop = match setting("SOLVANE_COOP") {
        None => Coop::Solo,
        Some(v) if v == "host" => Coop::Host,
        Some(v) if v == "serve" => Coop::Serve,
        Some(v) => match v.split_once(':') {
            Some(("join", code)) => Coop::Join(code.trim().to_string()),
            Some(("join-file", path)) => Coop::Join(wait_for_code(path)?),
            Some(("visit", code)) => Coop::Visit { code: code.trim().to_string(), direct: vec![] },
            Some(("visit-file", path)) => Coop::Visit { code: wait_for_code(path)?, direct: vec![] },
            Some(("visit-addr", addr)) => Coop::Visit { code: String::new(), direct: vec![addr.trim().to_string()] },
            _ => {
                return Err(bad(format!(
                    "SOLVANE_COOP={v}: use host, join:<code>, join-file:<path>, serve, visit:<code>, visit-file:<path> or visit-addr:<ip:port>"
                )))
            }
        },
    };
    if let Some(name) = setting("SOLVANE_PLAY") {
        let saves = SaveDir::new(default_save_root(), rules);
        let c = saves
            .load_character(&solvane_rules::save::slug(&name), version())
            .map_err(bad)?;
        *front = None;
        *play = Some(start_play(
            rules,
            Some(c),
            false,
            coop.clone(),
            prefs.clone(),
            None,
            to_menu.clone(),
        )?);
    } else if direct {
        *play = Some(start_play(
            rules,
            None,
            false,
            coop.clone(),
            prefs.clone(),
            None,
            to_menu.clone(),
        )?);
    }
    Ok(())
}

/// The first frame: the mute switch, Escape for the game, the changelog and a fresh hitch log.
fn first_frame(world: &mut World, mute: bool) -> EngineResult<()> {
    // Test runs are silent (the front end and the world alike).
    world.audio_mut().set_muted(mute);
    if mute {
        println!("solvane: muted (a test run; SOLVANE_MUTE=0 to hear it)");
    }
    // Escape is the game's: it clears the target or opens the game menu.
    world.set_escape_quits(false);
    // Meshes leave RAM once the graphics card has them (bodies are added
    // in the frame a mesh is spawned, before that). A town kept 8 GB of
    // copies, and player PCs with 32 GB ran out of memory (2026-12-18).
    world.set_cpu_meshes(solvane_game::look_sweep::cpu_meshes());
    // "What's new" lists Solvane's own changes first, Engine's below.
    world.set_game_changelog("Solvane", include_str!("../../CHANGELOG.md"));
    // The guard on the main thread: every frame of 25 ms or more is
    // written here with the step that took the time (the game's own
    // parts by name, see `Parts`), and whether the main thread
    // worked or waited. The file holds this session's hitches.
    let log = std::path::PathBuf::from(HITCH_LOG);
    match std::fs::remove_file(&log) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(EngineError::Io(e)),
    }
    world.set_hitch_ms(25.0);
    world.set_hitch_log(Some(log));
    Ok(())
}

/// One frame of the front end: the way into the world while it loads, the title room and its plates, and the character screens.
fn front_frame(
    world: &mut World,
    frame: &Frame,
    front: &mut Option<Front>,
    entering: &mut Option<WorldEntry>,
    ahead: &mut Option<ahead::Ahead>,
    travel: &mut Option<TravelSong>,
    prefs: &Rc<RefCell<Prefs>>,
    front_music: &mut Soundtrack,
    title: &mut Option<Title>,
    light: &LightFile,
    play: &mut Option<Play>,
    to_menu: &ToMenu,
    plays: &mut u32,
    in_front: &mut bool,
    options_shot: &Option<String>,
    options_skin: &UiSkin,
    rules: &'static Rules,
    front_demo: bool,
) -> EngineResult<()> {
    let Some(f) = front.as_mut() else {
        return Ok(());
    };
    if let Some(entry) = entering.as_mut() {
        // The travel song begins with the turn to the passage; the
        // theme fades under it.
        if travel.is_none() {
            let level = prefs.borrow().opts.sound.soundtrack;
            let t = front_music.travel_song(now_s() ^ 0x7A7E1, level);
            front_music.stop(world, t.theme_fade_s());
            *travel = Some(t);
        }
        if let Some(t) = travel.as_mut() {
            t.set_level(prefs.borrow().opts.sound.soundtrack);
            t.update(world, true, false, frame.dt)?;
            world.report("music_travel", t.playing().map_or("over", |t| &t.id));
        }
        // Even a fast load must finish the camera move and show the
        // loading view before the front end releases the room.
        match entry.phase {
            EntryPhase::Passage => {
                if let Some(t) = title.as_mut() {
                    t.dive(world, frame.time);
                    if !t.dive_frame(world, frame, &light)? {
                        return Ok(());
                    }
                }
                f.show_loading(world, &entry.text);
                entry.phase = EntryPhase::LeaveRoom;
            }
            EntryPhase::LeaveRoom => {
                f.leave(world);
                if let Some(mut t) = title.take() {
                    t.leave(world);
                    solvane_game::loading::forget_way();
                }
                front_music.stop(world, 4.0);
                entry.phase = EntryPhase::Loading;
            }
            EntryPhase::Loading => {
                if let Some(result) = entry.job.poll() {
                    let prep = result.map_err(bad)??;
                    *entering = None;
                    *play = Some(prep(prefs.clone(), travel.take(), to_menu.clone())?);
                    *plays += 1;
                    world.report("plays_entered", plays);
                }
            }
        }
        return Ok(());
    }
    // Whoever is chosen enters the same world: it is made meanwhile.
    if ahead.is_none() {
        *ahead = Some(ahead::Ahead::start(rules)?);
    }
    front_music.update(world, &soundtrack::Now::menu(), frame.dt)?;
    if let Some(t) = title.as_mut() {
        if *in_front {
            t.ambient(world, frame, &light)?;
        } else {
            // The front end's chamber is built (and its figure dressed)
            // while the title shows, so the glide finds it ready.
            f.prepare(world, frame.time)?;
            // The Settings plate opens the Settings screen over the
            // room; the plates wait under it.
            let settings_open = prefs.borrow().ui.open;
            t.set_listening(!settings_open);
            dials_from_prefs(t, &prefs.borrow());
            let out = t.frame(world, frame, &light)?;
            dials_to_prefs(t, &mut prefs.borrow_mut());
            if settings_open {
                if options_shot.as_deref() == Some("all") {
                    let pages = solvane_game::options_ui::PAGES;
                    let page = pages[(frame.time / 3.0) as usize % pages.len()];
                    prefs.borrow_mut().ui.show_page(page);
                }
                prefs.borrow_mut().screen(world, frame, &options_skin)?;
            }
            if out == TitleOut::Settings {
                prefs.borrow_mut().ui.show();
                return Ok(());
            }
            if out == TitleOut::Stay {
                return Ok(());
            }
            let open = match out {
                TitleOut::Settings => return Ok(()),
                TitleOut::Quit => {
                    world.request_exit();
                    None
                }
                TitleOut::Continue => match f.newest() {
                    Some(c) => {
                        *entering = Some(WorldEntry::start(
                            rules,
                            c,
                            front_demo,
                            Coop::Solo,
                            prefs.borrow().opts.population,
                            ahead.take(),
                        )?);
                        None
                    }
                    None => Some(Open::Create),
                },
                TitleOut::Characters => Some(Open::List),
                TitleOut::NewCharacter | TitleOut::Stay => Some(Open::Create),
            };
            match open {
                // The room stays; the camera turns from the orrery to the dais.
                Some(at) => {
                    f.open(at);
                    f.glide_from(world, frame.time);
                    *in_front = true;
                }
                // Into the world: the room stays for the way in (the
                // passage in its wall); Quit leaves it.
                None => {
                    if out == TitleOut::Quit {
                        t.leave(world);
                        *title = None;
                        solvane_game::loading::forget_way();
                    }
                }
            }
            return Ok(());
        }
    }
    match f.frame(world, frame)? {
        FrontOut::Stay => {}
        FrontOut::Quit => world.request_exit(),
        FrontOut::Play(c) => {
            *entering = Some(WorldEntry::start(
                rules,
                *c,
                front_demo,
                Coop::Solo,
                prefs.borrow().opts.population,
                ahead.take(),
            )?);
        }
    }
    Ok(())
}

/// The fields of two character saves that differ, with both values
/// (shortened): for the front demo's save check.
fn save_diff(a: &CharacterSave, b: &CharacterSave) -> String {
    let (Ok(serde_json::Value::Object(ja)), Ok(serde_json::Value::Object(jb))) =
        (serde_json::to_value(a), serde_json::to_value(b))
    else {
        return "the saves do not serialise as objects".into();
    };
    let short = |v: Option<&serde_json::Value>| {
        let t = v.map_or("-".to_string(), |v| v.to_string());
        t.chars().take(160).collect::<String>()
    };
    let fields = ja
        .keys()
        .chain(jb.keys().filter(|k| !ja.contains_key(*k)))
        .filter(|k| ja.get(*k) != jb.get(*k))
        .map(|k| {
            format!(
                "{k}: in memory {} / loaded {}",
                short(ja.get(k)),
                short(jb.get(k))
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    if !fields.is_empty() {
        return fields;
    }
    // Equal as JSON but not as values (a NaN reads back as null): where
    // their debug text first differs.
    let (da, db) = (format!("{a:?}"), format!("{b:?}"));
    let at = da
        .bytes()
        .zip(db.bytes())
        .take_while(|(x, y)| x == y)
        .count();
    let from = da[..at].char_indices().rev().nth(120).map_or(0, |(i, _)| i);
    format!(
        "same as JSON; debug text differs at {at}: in memory ...{} / loaded ...{}",
        da[from..].chars().take(200).collect::<String>(),
        db[from..].chars().take(200).collect::<String>()
    )
}

/// The light file of the title room (and the world's skies).
fn light_file() -> EngineResult<LightFile> {
    LightFile::load(&root().join("../data/looks/light.json")).map_err(bad)
}

/// A friend's world code from a file the host writes (two-process tests),
/// waiting up to two minutes for it.
fn wait_for_code(path: &str) -> EngineResult<String> {
    let t = std::time::Instant::now();
    loop {
        if let Ok(code) = std::fs::read_to_string(path) {
            if !code.trim().is_empty() {
                return Ok(code.trim().to_string());
            }
        }
        if t.elapsed().as_secs() > 120 {
            return Err(bad(format!("no world code in {path} after two minutes")));
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// The line under the loading tunnel.
fn enter_text(name: &str) -> String {
    format!("{name} enters {}...", front::WORLD)
}

/// The client and the dedicated server select the same arrival table.
fn opening_starts(continent: &str) -> EngineResult<Starts> {
    Starts::load(&root().join("../data"), continent).map_err(bad)
}

/// Plan the likely town early, from the place in
/// `SOLVANE_START`, or a new character's start town (`starts.json`). `None`
/// for a saved character (it stands where it was) and a guest.
fn start_town_hint(
    here: &str,
    starts: &Starts,
    character: Option<&CharacterSave>,
    joining: bool,
) -> Option<String> {
    if joining {
        return None;
    }
    if let Some(v) = setting("SOLVANE_START") {
        return Some(v.split(':').next().unwrap_or(&v).trim().to_string());
    }
    if setting("SOLVANE_WILD").is_some() {
        return None;
    }
    let c = character?;
    if c.place.as_ref().is_some_and(|p| p.map == here) {
        return None;
    }
    starts.of(&c.people).ok()?.place.clone()
}

/// The play made ready off the main thread, finished on it with what only
/// the main thread holds (the player's settings, the travel song).
type PlayPrep =
    Box<dyn FnOnce(Rc<RefCell<Prefs>>, Option<TravelSong>, ToMenu) -> EngineResult<Play> + Send>;

/// Enter, Continue and Join all commit to the character at the start of
/// the passage. Only CPU preparation may run alongside the title scene.
struct WorldEntry {
    text: String,
    phase: EntryPhase,
    job: engine::parallel::Job<EngineResult<PlayPrep>>,
}

enum EntryPhase {
    Passage,
    LeaveRoom,
    Loading,
}

impl WorldEntry {
    fn start(
        rules: &'static Rules,
        character: CharacterSave,
        front_demo: bool,
        how: Coop,
        population: Population,
        ahead: Option<ahead::Ahead>,
    ) -> EngineResult<Self> {
        let text = match &how {
            Coop::Join(code) | Coop::Visit { code, .. } => {
                format!("{} joins the world {code}...", character.name)
            }
            _ => enter_text(&character.name),
        };
        startup_mark("title and front end");
        let job = engine::parallel::Job::start("play load", move || {
            // The newcomer comes in as the front demo does and then plays for real.
            let front_demo = front_demo && !solvane_game::newcomer_check::wanted();
            prepare_play(rules, Some(character), front_demo, how, population, ahead)
        })?;
        Ok(Self {
            text,
            phase: EntryPhase::Passage,
            job,
        })
    }
}

/// A direct start (demos, SOLVANE_PLAY): made ready here, before the window.
fn start_play(
    rules: &'static Rules,
    character: Option<CharacterSave>,
    front_demo: bool,
    coop: Coop,
    prefs: Rc<RefCell<Prefs>>,
    travel: Option<TravelSong>,
    to_menu: ToMenu,
) -> EngineResult<Play> {
    let population = prefs.borrow().opts.population;
    prepare_play(rules, character, front_demo, coop, population, None)?(prefs, travel, to_menu)
}

/// What a world hosted here multiplies XP by: the title's drum, or
/// SOLVANE_XP_RATE=50 to see level-ups quickly (a test knob).
fn world_xp_rate(prefs: &Prefs) -> f32 {
    let knob = setting("SOLVANE_XP_RATE").and_then(|r| r.parse().ok());
    knob.unwrap_or_else(|| prefs.opts.xp_rate.times())
}

/// The room's two switches show what is saved ...
fn dials_from_prefs(t: &mut Title, prefs: &Prefs) {
    t.sync_population(prefs.opts.population);
    t.sync_xp_rate(prefs.opts.xp_rate);
}

/// ... and a turn of either is saved.
fn dials_to_prefs(t: &mut Title, prefs: &mut Prefs) {
    if let Some(value) = t.take_population() {
        prefs.set_population(value);
    }
    if let Some(value) = t.take_xp_rate() {
        prefs.set_xp_rate(value);
    }
}

/// All host variants install the same physical mechanisms before restoring progress.
/// Mutate only via WorldSites::install.
#[derive(Clone)]
struct WorldSites {
    underways: Option<Arc<solvane_areas::dungeon::Warren>>,
    entries: Vec<solvane_areas::dungeon::TownEntry>,
    keep: solvane_game::dungeon::keep::SiteRules,
    abbey: solvane_game::dungeon::veyn::SiteRules,
    estate: solvane_game::dungeon::thornwall::SiteRules,
    delves: solvane_game::dungeon::delves::DelveRules,
    dial: Option<[f32; 3]>,
    gong: Option<[f32; 3]>,
    book: Option<[f32; 3]>,
    coast: solvane_game::shallows::Expedition,
    stations: Arc<Vec<solvane_game::embassies::Station>>,
    opening: [f32; 2],
    /// Where each picture under the Grand Athenaeum leads, and its compass.
    pictures: Option<(Arc<Vec<PictureGate>>, [f32; 3])>,
}

impl WorldSites {
    fn install(&self, host: &mut Host) -> Result<(), String> {
        self.keep.install(host)?;
        self.abbey.install(host)?;
        self.estate.install(host)?;
        self.delves.install(host)?;
        host.install_town_entries(&self.entries)?;
        if let Some(w) = &self.underways {
            host.install_underways(w)?;
        }
        if let Some(at) = self.dial {
            host.install_tide_dial(at)?;
        }
        if let Some(at) = self.gong {
            host.install_war_gong(at)?;
        }
        if let Some(at) = self.book {
            host.install_waterproof_book(at)?;
        }
        self.coast.install(host)?;
        if let Some((gates, compass)) = &self.pictures {
            host.install_pictures(gates, *compass)?;
        }
        // Guests get the host's permanent doors with their snapshot.
        if !host.is_mirror() {
            host.install_embassies(&self.stations, self.opening)?;
        }
        Ok(())
    }
}

/// The ways out of the pictures under the Grand Athenaeum, where there is one.
fn athenaeum_pictures(
    continent: &Arc<Continent>,
    towns: &Arc<solvane_game::towns::MapTowns>,
) -> Result<Option<(Arc<Vec<PictureGate>>, [f32; 3])>, String> {
    let Some(hall) = continent.cellars() else {
        return Ok(None);
    };
    let gallery =
        solvane_areas::cellars::Gallery::load(&root().join("../data"), &continent.map.id)?;
    let paintings =
        solvane_areas::cellars::Painting::load_all(&root().join("../data"), &continent.map.id)?;
    let land = solvane_game::gate::Land {
        continent: continent.clone(),
        towns: towns.clone(),
        camps: Default::default(),
    };
    let gates = solvane_game::host::picture_gates(hall, &gallery, &paintings, &land)?;
    Ok(Some((Arc::new(gates), hall.compass())))
}

fn stand_in_host(
    rules: &'static Rules,
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    area: &Arc<solvane_areas::Area>,
    continent: &Arc<Continent>,
    world_map: &Arc<solvane_areas::world::WorldMap>,
    sites: &[solvane_areas::Site],
) -> Box<dyn Fn() -> Host + Send> {
    Box::new({
        let map_towns = map_towns.clone();
        let area = area.clone();
        let continent = continent.clone();
        let world_map = world_map.clone();
        let sites = sites.to_vec();
        move || {
            Host::new(
                rules,
                LandSpace {
                    area: area.clone(),
                    continent: Some(continent.clone()),
                }
                .with_towns(map_towns.clone()),
                area.region_name(),
                sites.clone(),
            )
            .with_world_map(world_map.clone())
        }
    })
}

/// Everything the play reads and builds before its first frame: the
/// continent, the world's life, the start town's plan, the creature models,
/// the saves. Arnd (2026-12-07): no hitches; a character entering from the
/// front end makes it ready on a thread (`WorldEntry`), so the window keeps
/// answering for the seconds it takes (Valenport's plan alone takes 8 s on
/// the laptop, past Windows' 5 s "Not Responding").
fn prepare_play(
    rules: &'static Rules,
    character: Option<CharacterSave>,
    front_demo: bool,
    coop: Coop,
    population: Population,
    ahead: Option<ahead::Ahead>,
) -> EngineResult<PlayPrep> {
    let (stage, creatures) = ahead::Ahead::or_start(ahead, rules)?;
    let ahead::Stage {
        land,
        map_towns,
        loader,
        dungeon_props,
        wonders_file,
        wonders_job,
        dressing_job,
    } = stage;
    let (character, joining) = who_enters(rules, character, &coop)?;
    let Land {
        built,
        continent,
        map_id,
        area,
        veyn_rules,
        thornwall_rules,
        camps,
        humanoid_spec,
        life_field,
        overland_guidelines,
        guest_demo,
        looks,
        passage_demo,
        forest_start,
        continent_id,
        encounters,
        planned_clashes,
        pockets_plan,
        coop_demo,
        cloister,
        faction_demo,
        planned_camp_count,
        planned_clash_count,
        planned_pocket_count,
        thornwall_plan,
        veyn_plan,
    } = land;
    let Places {
        shafts,
        world_sites,
        camp_plans,
        dungeon_looks,
        mut host,
        starts,
        world_map,
        sites,
        delve_plan,
        delve_set,
        doorways,
        gatehouse,
        keep_plan,
    } = prepare_places(
        &map_towns,
        &continent,
        built,
        &map_id,
        &character,
        joining,
        &area,
        rules,
        &veyn_rules,
        &thornwall_rules,
    )?;
    let Life {
        camp_floors,
        camp_sites,
        wildlife,
        creature_models,
        peril,
        gm_source,
        demo_camp,
        camp_plans,
        in_process,
        demo_host_camps,
        camp_ground,
        ambient,
        far_life,
        mut overland,
        land_job,
        portal_stone,
        wonders,
    } = prepare_life(
        &encounters,
        &continent,
        camp_plans,
        camps,
        &life_field,
        &overland_guidelines,
        rules,
        &coop,
        guest_demo,
        loader,
        &map_towns,
        joining,
        &mut host,
        looks,
        creatures,
        &area,
    )?;
    overland
        .iter_mut()
        .for_each(|stream| stream.set_population(population));
    let Demos {
        items_demo,
        pet_demo,
        spell_demo,
        inn_demo,
        summon_demo,
        summoning,
        portal_demo,
        gate_demo,
        demo,
        approach,
        demo_spell,
        demo_to,
        faction_opened,
        gate_sink,
        hud_demo,
        inn_elapsed,
        inn_step,
        land_gap_told,
        portal_from_behind,
        quest_demo,
        walk_step,
        watch_demo,
        watch_stood,
    } = demo_flags(front_demo, rules, passage_demo, forest_start, &map_towns)?;
    let LateDemos {
        light,
        veil_demo,
        bars_demo,
        aug_demo,
        aug_demo_from,
        aug_demo_rune,
        aug_demo_set,
        bars_demo_from,
        climb_check,
        climb_demo,
        death_check,
        death_demo,
        glade_fog,
        hud_check,
        hud_ms,
        moons,
        quest_check,
        recovery_check,
        recovery_demo,
        region_airs,
        region_grades,
        region_mist,
        region_mists,
        region_snow,
        region_waters,
        services_check,
        services_demo,
        solids_check,
        solids_demo,
        stepped_out,
        swim_check,
        swim_demo,
        trade_check,
        trade_demo,
        veil_check,
        sweep,
        dialog_demo,
    } = demo_flags_late(items_demo, &mut host, &area)?;
    let WorldBooks {
        mut start,
        hour,
        books,
        quest_book,
        mut folk,
        world_dir,
        air_follow,
        aug_ui,
        bar_shown,
        bar_ui,
        death_ui,
        event_check,
        events_show,
        volcanoes,
        gravestones,
        quest_ui,
        sky_speed,
        talk_near,
        weather_sys,
        wonders_ui,
    } = prepare_world_books(
        &light,
        &continent_id,
        &continent,
        rules,
        &mut host,
        &wonders_file,
        &area,
    )?;
    let GateAndStart {
        way_in,
        spots,
        gate,
        gate_floor,
    } = gate_and_start(
        &continent,
        &map_towns,
        &encounters,
        &camp_floors,
        &continent_id,
        &starts,
        rules,
        &mut start,
    )?;
    let ShotStarts {
        mut start_floor,
        camp_shot,
        camp_eye_away,
    } = shot_starts(
        &map_towns,
        &camp_sites,
        &mut start,
        &planned_clashes,
        &mut host,
        &mut overland,
        pet_demo,
        spell_demo,
        inn_demo,
        &way_in,
        &wildlife,
        gate_floor,
    )?;
    let StartPlace {
        feet0,
        saves,
        world_save,
        hollow_walk,
        keep_walk,
        start_pitch,
        harbour_walk,
        veyn_walk,
    } = place_start(
        &character,
        &map_id,
        joining,
        &starts,
        &spots,
        &mut start,
        &area,
        &continent,
        &mut start_floor,
        &map_towns,
        rules,
    )?;
    let CharacterPrep {
        who,
        base,
        played_s,
        clock_s,
        drawn_scale,
        face_weights,
        front_check,
        height_m,
        menu_skin,
        paused,
        saved_at,
        scale,
        since_save,
        towns,
        towns_arrive,
        writer,
        character,
    } = prepare_character(
        &mut host,
        character,
        joining,
        feet0,
        &start,
        summon_demo,
        &summoning,
        sweep
            .as_ref()
            .map(|s| s.first_kit())
            .or_else(|| {
                dialog_demo
                    .as_ref()
                    .map(|d| solvane_game::host::Kit::new(d.class.as_str(), "human", d.level))
            })
            .or(film_kit()?),
        veil_demo,
        spell_demo,
        portal_demo,
        gate_demo,
        bars_demo,
        items_demo,
        rules,
        &saves,
        &world_save,
        &camp_shot,
        &hollow_walk,
        &keep_walk,
        &map_towns,
        &continent,
        hour,
        &mut overland,
    )?;
    let PlayerUi {
        book,
        rig,
        mut combat_hud,
        kit,
        slot_ids,
        items,
        belt_lantern,
        came_out,
        cheat_gate,
        cheat_stats,
        cheat_ui,
        crossed,
        crossed_at,
        entered_at,
        field_guide,
        gate_spells,
        grounded_after_crossing,
        guest_aggro_off,
        guest_god,
        hinges,
        humanoids,
        mob_arms,
        illusion_body,
        illusion_menu,
        illusion_spells,
        in_hand,
        inv_ui,
        is_banker,
        library,
        lights_ab,
        my_hall,
        my_unit,
        on_from_door_m,
        outfit_looks,
        passage_duration,
        portal_menu,
        portal_spells,
        portal_step,
        service_ui,
        settings_from_bar,
        trade_ui,
        wardrobe,
        who,
        top_bar,
        memory_log,
    } = prepare_player_ui(
        &character,
        joining,
        who,
        &host,
        rules,
        &base,
        &creature_models,
        humanoid_spec,
        &quest_book,
    )?;
    let MapAndBot {
        bot,
        charting,
        click,
        clicks_right,
        clicks_tried,
        face,
        face_shot,
        hide_hud,
        items_check,
        known,
        landscape,
        lens_on,
        loot_click,
        map_shot,
        map_ui,
        numbers,
        numbers_seen,
        persona,
        pocket_inspect,
        pocket_world,
        target_marks,
        target_marks_seen,
    } = prepare_map_and_bot(
        &continent,
        &pockets_plan,
        &character,
        peril,
        gm_source,
        &map_towns,
        feet0,
        &rig,
        &mut combat_hud,
        &kit,
        rules,
        &demo_camp,
        &start,
        &area,
        &camp_plans,
        &mut host,
        demo,
        joining,
        &slot_ids,
    )?;

    let CoopStart { relay, make } = start_coop(
        &host,
        &books,
        &world_sites,
        &map_towns,
        &area,
        &continent,
        &world_map,
        &sites,
        rules,
    )?;
    let stand_in = stand_in_host(rules, &map_towns, &area, &continent, &world_map, &sites);
    let PartyAndHud {
        my_name,
        local_friend,
        continuing,
        bard_music,
        body,
        cam,
        code_file,
        companion,
        companion_ui,
        controls,
        coop_code,
        friend_seen,
        friends_joined,
        headless,
        hud_pick,
        mob_bodies,
        mob_gap_told,
        mob_units,
        most_looking,
        other_drawn,
        others,
        over,
        party_ui,
        pet_ui,
        rifts,
        roster,
        session_start_played_s,
        shot_view,
        sounds,
        spell_fx,
        spells,
        stage,
        tour,
        ui_open,
        options,
        pets,
        soundtrack,
        ability_dialog,
        dojo,
    } = prepare_party_and_hud(
        &character,
        rules,
        in_process,
        demo,
        front_demo,
        &saves,
        &quest_book,
        &mut folk,
        &world_dir,
        coop_demo,
        &mut host,
        who,
        book,
        items,
        spell_demo,
        &continent,
        start_pitch,
        &start,
        played_s,
        &stand_in,
    )?;
    let RunState {
        arrival,
        arrived,
        art_ready,
        camp_acts_seen,
        camp_fires,
        casting,
        cave_cursor,
        cave_lamps,
        cave_props,
        clash_seen,
        done_at,
        drawn_yaw,
        entry,
        fight_s,
        fight_started,
        first,
        flinch_n,
        ground_waits,
        hits_seen,
        hud_warm,
        kills,
        last_feet,
        last_fight,
        levels_gained,
        load_budget,
        mob_states_seen,
        moved_m,
        outdoor_shadows,
        patrol_seen_at,
        patrol_walk_frames,
        patrol_walk_stalls,
        pending_camps,
        player_died,
        player_kills,
        prepared_caves,
        shot_cat,
        shot_herd,
        shot_wild,
        states_seen,
        steps,
        swing_n,
        towns_left,
        towns_near_start,
        was_airborne,
        enter_text,
    } = start_run_state(&start, &character)?;
    startup_mark("the rest of the play");
    Ok(Box::new(
        move |prefs: Rc<RefCell<Prefs>>,
              travel: Option<TravelSong>,
              to_menu: ToMenu|
              -> EngineResult<Play> {
            host.set_xp_rate(world_xp_rate(&prefs.borrow()));
            // The link to the hub lives on the main thread (its transport is not Send).
            let mut peer: Option<Peer> = None;
            let add_local = local_guests();
            let session = if let Some(camps) = demo_host_camps {
                // The host's world runs here without a screen; this screen joins it.
                let mut h = stand_in().with_continent(area.map.continent.clone());
                world_sites.install(&mut h).map_err(bad)?;
                h.set_travel_nodes(host.travel_nodes().to_vec())
                    .map_err(bad)?;
                h.set_books(&books);
                solvane_game::camps::spawn(
                    &mut h,
                    camps,
                    &creature_models.looks,
                    |x, z| continent.height(x, z),
                    &camp_ground,
                )
                .map_err(bad)?;
                for w in &continent.dungeons {
                    for (near, far, size) in solvane_game::dungeon::gate_ends(w) {
                        h.add_gate(near, far, size);
                    }
                }
                h.join("Hostling", feet0.to_array(), start.yaw_deg);
                let side = HostSide::open(
                    net::memory_hub(&relay, "Hostling"),
                    options("Hostling"),
                    &mut h,
                );
                let mut hh = net::HeadlessHost { host: h, side };
                let ground = |x: f32, z: f32| continent.height(x, z);
                let code = (0..5)
                    .find_map(|_| {
                        hh.step(0, 0.0, clock_s, ground)
                            .into_iter()
                            .find_map(|n| match n {
                                Notice::Opened { code } => Some(code),
                                _ => None,
                            })
                    })
                    .ok_or_else(|| bad("the in-process host did not open its world"))?;
                peer = Some(Peer::Host(Box::new(hh)));
                let c = character
                    .clone()
                    .expect("the guest demo makes its character");
                Session::Guest(Box::new(GuestSide::join(
                    net::memory_hub(&relay, &my_name),
                    &code,
                    version(),
                    c,
                )))
            } else if local_friend.is_some() || !continuing.is_empty() {
                Session::Hosting(Box::new(HostSide::open(
                    net::memory_hub(&relay, &my_name),
                    options(&my_name),
                    &mut host,
                )))
            } else {
                coop_session(&coop, &character, &my_name, &mut host, &*options)?
            };
            let game_server = game_server_for(&session, &mut host, &my_name, &*options, rules)?;
            let mut play = play_loop::PlayLoop {
                quest_ui: quest_ui.with_looks(&root().join("ui"), outfit_looks.clone()),
                add_local,
                air_follow,
                ambient,
                approach,
                area,
                arrival,
                arrived,
                art_ready,
                aug_demo,
                aug_demo_from,
                aug_demo_rune,
                aug_demo_set,
                aug_ui,
                bar_shown,
                bar_ui,
                bard_music,
                bars_demo,
                bars_demo_from,
                belt_lantern,
                body,
                bot,
                cam,
                came_out,
                camp_acts_seen,
                camp_eye_away,
                camp_fires,
                camp_plans,
                camp_shot,
                casting,
                cave_cursor,
                cave_lamps,
                cave_props,
                character,
                charting,
                cheat_gate,
                cheat_stats,
                cheat_ui,
                clash_seen,
                click,
                clicks_right,
                clicks_tried,
                climb_check,
                climb_demo,
                clock_s,
                close: Default::default(),
                cloister,
                code_file,
                combat_hud,
                companion,
                companion_ui,
                continent,
                continuing,
                controls,
                coop_code,
                coop_demo,
                coop_menu: Default::default(),
                game_server,
                creature_models,
                forms: Default::default(),
                objects: planted_objects()?,
                crossed,
                crossed_at,
                death_check,
                death_demo,
                death_ui,
                delve_plan,
                ladders: vec![],
                rotors: vec![],
                spills: vec![],
                embers: vec![],
                reveal: None,
                grille: None,
                slime: None,
                shafts,
                delve_set,
                demo,
                demo_spell,
                demo_to,
                done_at,
                doorways,
                drawn_scale,
                drawn_yaw,
                dressing_job,
                dungeon_looks,
                dungeon_props,
                enter_text,
                entered_at,
                entry,
                face,
                face_shot,
                face_weights,
                faction_demo,
                faction_opened,
                far_life,
                feet0,
                field_guide,
                fight_s,
                fight_started,
                first,
                flinch_n,
                folk,
                forest_start,
                friend_seen,
                friends_joined,
                front_check,
                front_demo,
                gate,
                gate_demo,
                gate_sink,
                gate_spells,
                gatehouse,
                glade_fog,
                event_check,
                events_show,
                volcanoes,
                gravestones,
                ground_waits,
                out_of_rock: 0,
                grounded_after_crossing,
                guest_aggro_off,
                guest_demo,
                guest_god,
                harbour_walk,
                headless,
                height_m,
                hide_hud,
                hinges,
                hits_seen,
                hollow_walk,
                host,
                hour,
                hud_check,
                hud_demo,
                hud_ms,
                hud_pick,
                hud_warm,
                humanoids,
                mob_arms,
                illusion_body,
                illusion_menu,
                illusion_spells,
                in_hand,
                in_process,
                inn_demo,
                inn_elapsed,
                inn_step,
                inv_ui,
                is_banker,
                items_check,
                items_demo,
                keep_plan,
                keep_walk,
                kills,
                kit,
                known,
                land_gap_told,
                land_loader: land_job,
                landscape,
                last_feet,
                last_fight,
                lens_on,
                levels_gained,
                library,
                light,
                lights_ab,
                load_budget,
                local_friend,
                loot_click,
                make,
                map_id,
                map_shot,
                map_towns,
                map_ui,
                memory_log,
                menu_skin,
                mob_bodies,
                mob_gap_told,
                mob_states_seen,
                mob_units,
                moons,
                most_looking,
                moved_m,
                my_hall,
                my_name,
                my_unit,
                numbers,
                numbers_seen,
                on_from_door_m,
                options,
                other_drawn,
                others,
                outdoor_shadows,
                outfit_looks,
                over,
                overland,
                party_ui,
                passage_demo,
                passage_duration,
                patrol_seen_at,
                patrol_walk_frames,
                patrol_walk_stalls,
                paused,
                peer,
                pending_camps,
                persona,
                pet_demo,
                pet_ui,
                pets,
                planned_camp_count,
                planned_clash_count,
                planned_pocket_count,
                played_s,
                player_died,
                player_kills,
                pocket_inspect,
                pocket_world,
                pockets_plan,
                portal_demo,
                portal_from_behind,
                portal_menu,
                portal_spells,
                portal_step,
                portal_stone,
                prefs,
                prepared_caves,
                quest_book,
                quest_check,
                quest_demo,
                recovery_check,
                recovery_demo,
                region_airs,
                region_grades,
                region_mist,
                region_mists,
                region_snow,
                region_waters,
                relay,
                rifts,
                rig,
                roster,
                rules,
                saved_at,
                saves,
                scale,
                service_ui,
                services_check,
                services_demo,
                session,
                session_start_played_s,
                settings_from_bar,
                shot_cat,
                shot_herd,
                shot_view,
                shot_wild,
                since_save,
                sky_speed,
                slot_ids,
                solids_check,
                solids_demo,
                sounds,
                soundtrack,
                spell_demo,
                spell_fx,
                spells,
                stage,
                start,
                states_seen,
                stepped_out,
                steps,
                summon_demo,
                summoning,
                swim_check,
                swim_demo,
                swing_n,
                talk_click: Default::default(),
                talk_near,
                target_marks,
                target_marks_seen,
                thornwall_plan,
                to_menu,
                top_bar,
                tour,
                towns,
                towns_arrive,
                towns_left,
                towns_near_start,
                trade_check,
                trade_demo,
                trade_ui,
                travel,
                ui_open,
                sweep,
                veil_check,
                veil_demo,
                veyn_plan,
                veyn_rules,
                veyn_walk,
                walk_step,
                wardrobe,
                was_airborne,
                watch_demo,
                watch_stood,
                way_in,
                weather_sys,
                who,
                wildlife,
                wonders,
                wonders_job,
                wonders_ui,
                world_save,
                writer,
                ability_dialog,
                dojo,
                dialog_demo,
                look_sweep: look_sweep()?,
                film: solvane_game::film::Film::from_settings().map_err(bad)?,
                newcomer: solvane_game::newcomer_check::NewcomerCheck::from_setting(),
            };
            Ok(Box::new(move |world: &mut World, frame: &Frame| {
                play.frame(world, frame)
            }))
        },
    ))
}

/// Adds a friend who plays in this process: a guest of the world `code`.
fn local_guests() -> Box<dyn Fn(&mut Option<Peer>, &net::Relay, &str, CharacterSave, Host)> {
    Box::new(|peer, relay, code, c, copy| {
        let bg = net::BotGuest::join(net::memory_hub(relay, &c.name), code, version(), c, copy);
        if let Peer::Guests(group) = peer.get_or_insert_with(|| Peer::Guests(Vec::new())) {
            group.push(bg);
        }
    })
}

/// SOLVANE_DEMO=film: who the player is in it.
fn film_kit() -> EngineResult<Option<solvane_game::host::Kit>> {
    Ok(solvane_game::film::Film::from_settings()
        .map_err(bad)?
        .and_then(|f| f.kit()))
}

/// SOLVANE_DEMO=look: the sweep over the world's places.
fn look_sweep() -> EngineResult<Option<solvane_game::look_sweep::LookSweep>> {
    solvane_game::look_sweep::LookSweep::from_settings().map_err(bad)
}

/// The models of what abilities plant (`Effects::object`), read before play.
fn planted_objects() -> EngineResult<solvane_game::objects::Objects> {
    let table = root().join("../data/looks/objects.json");
    solvane_game::objects::Objects::load(&table, &root().join("assets/props"))
}

/// The session for how the world was entered (outside the co-op demos).
fn coop_session(
    coop: &Coop,
    character: &Option<CharacterSave>,
    my_name: &str,
    host: &mut Host,
    options: &dyn Fn(&str) -> solvane_coop::HostOptions,
) -> EngineResult<Session> {
    let made = || {
        character
            .clone()
            .ok_or_else(|| bad("joining a friend needs a made character"))
    };
    Ok(match coop {
        Coop::Solo => Session::Solo,
        Coop::Host => {
            let cfg = HubConfig::load(&root()).map_err(bad)?;
            Session::Hosting(Box::new(HostSide::open(
                cfg.connect(my_name),
                options(my_name),
                host,
            )))
        }
        Coop::Join(code) => {
            let cfg = HubConfig::load(&root()).map_err(bad)?;
            Session::Guest(Box::new(GuestSide::join(
                cfg.connect(my_name),
                code,
                version(),
                made()?,
            )))
        }
        // Opened with the play's game server (`game_server_for`).
        Coop::Serve => Session::Serving,
        Coop::Visit { code, direct } => {
            let cfg = HubConfig::load(&root()).map_err(bad)?;
            Session::Visiting(Box::new(
                DirectGuest::find(&cfg, code, direct, version(), made()?).map_err(bad)?,
            ))
        }
    })
}

/// The play's game server, open to others when the session serves.
fn game_server_for(
    session: &Session,
    host: &mut Host,
    my_name: &str,
    options: &dyn Fn(&str) -> solvane_coop::HostOptions,
    rules: &'static Rules,
) -> EngineResult<solvane_game::game_server::GameServer> {
    let mut gs = solvane_game::game_server::GameServer::new(
        version(),
        rules.session.party.max_players as usize,
    );
    if matches!(session, Session::Serving) {
        let cfg = HubConfig::load(&root()).map_err(bad)?;
        gs.open(host, &cfg, cfg.connect(my_name), options(my_name))
            .map_err(bad)?;
    }
    Ok(gs)
}

/// What `prepare_land` hands on to the rest of the setup.
struct Land {
    built: BuiltSites,
    continent: Arc<Continent>,
    map_id: String,
    area: Arc<solvane_areas::Area>,
    veyn_rules: solvane_game::dungeon::veyn::SiteRules,
    thornwall_rules: solvane_game::dungeon::thornwall::SiteRules,
    camps: Vec<solvane_game::encounters::Camp>,
    humanoid_spec: solvane_game::humanoids::HumanoidSpec,
    life_field: solvane_areas::life::LevelField,
    overland_guidelines: Arc<solvane_areas::overland_cells::OverlandGuidelines>,
    guest_demo: bool,
    looks: CreatureLooks,
    passage_demo: bool,
    forest_start: bool,
    continent_id: String,
    encounters: EncountersFile,
    planned_clashes: Vec<solvane_areas::life::Clash>,
    pockets_plan: Arc<solvane_areas::pockets::PocketPlan>,
    coop_demo: bool,
    cloister: Option<solvane_game::dungeon::veyn::Yard>,
    faction_demo: bool,
    planned_camp_count: usize,
    planned_clash_count: usize,
    planned_pocket_count: usize,
    thornwall_plan: Option<solvane_game::dungeon::thornwall::Plan>,
    veyn_plan: Option<solvane_game::dungeon::veyn::Plan>,
}

/// The built sites and dungeons as the host and the drawing need them.
struct BuiltSites {
    keep_plan: keep::Plan,
    camp_plans: Arc<Vec<solvane_game::camps::CampPlan>>,
    delve_plan: solvane_game::dungeon::delves::DelveSetPlan,
    dungeon_looks: Vec<solvane_game::dungeon::DungeonLooks>,
}

/// The four built sites that need nothing but the finished continent.
struct BuiltPlans {
    veyn: veyn::Plan,
    thornwall: thornwall::Plan,
    keep: keep::Plan,
    delves: solvane_game::dungeon::delves::DelveSetPlan,
}

/// Lays the stones of the built sites, side by side: each takes a second or two.
fn built_plans(continent: &Arc<Continent>) -> EngineResult<BuiltPlans> {
    fn begin<T: Send + 'static>(
        name: &str,
        continent: &Arc<Continent>,
        plan: fn(&Continent) -> EngineResult<T>,
    ) -> EngineResult<engine::parallel::Job<EngineResult<T>>> {
        let continent = continent.clone();
        engine::parallel::Job::start(name, move || plan(&continent)).map_err(bad)
    }
    let veyn = begin("veyn plan", continent, |c| veyn::Plan::prepare(c))?;
    let thornwall = begin("thornwall plan", continent, |c| thornwall::Plan::prepare(c))?;
    let keep = begin("keep plan", continent, |c| keep::Plan::prepare(c))?;
    let delves = begin("delve plans", continent, |c| {
        solvane_game::dungeon::delves::DelveSetPlan::prepare(c, &root().join("assets/props"))
    })?;
    Ok(BuiltPlans {
        veyn: veyn.wait().map_err(bad)??,
        thornwall: thornwall.wait().map_err(bad)??,
        keep: keep.wait().map_err(bad)??,
        delves: delves.wait().map_err(bad)??,
    })
}

/// Who enters: the chosen character or the demo's own, and whether into a
/// world that belongs to someone else.
fn who_enters(
    rules: &'static Rules,
    character: Option<CharacterSave>,
    coop: &Coop,
) -> EngineResult<(Option<CharacterSave>, bool)> {
    let guest_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "coop-guest");
    let character = if setting("SOLVANE_DEMO").is_some_and(|v| v == "passage") {
        if setting("SOLVANE_SAVES").is_none() {
            return Err(bad(
                "Set SOLVANE_SAVES to a scratch directory for the passage demo",
            ));
        }
        Some(demo_character(rules, "Brin", "goblin", "warrior", 1)?)
    } else if guest_demo {
        Some(demo_character(rules, "Wren", "human", "paladin", 10)?)
    } else if setting("SOLVANE_DEMO").as_deref() == Some("factions") {
        if setting("SOLVANE_SAVES").is_none() {
            return Err(bad(
                "Set SOLVANE_SAVES to a scratch directory for the factions demo",
            ));
        }
        let people = setting("SOLVANE_FACTION_RACE").unwrap_or_else(|| "human".into());
        let (class, faith) = match people.as_str() {
            "human" => ("necromancer", Some("morvath")),
            "elf" | "sylvan" => ("ranger", None),
            _ => return Err(bad("SOLVANE_FACTION_RACE expects human, elf or sylvan")),
        };
        Some(demo_character_with_faith(
            rules, "Liora", &people, class, 1, faith,
        )?)
    } else {
        character
    };
    // A guest's world is the host's: it arrives over the wire.
    let joining = matches!(coop, Coop::Join(_) | Coop::Visit { .. }) || guest_demo;
    Ok((character, joining))
}

/// How every creature looks. Humanoid mobs (bandits, raiders, patrols) are
/// MetaHuman people dressed by faction and rank, registered as creature
/// looks (humanoids.rs).
fn creature_looks() -> EngineResult<(CreatureLooks, solvane_game::humanoids::HumanoidSpec)> {
    let mut looks =
        CreatureLooks::load(&root().join("../data/looks/creatures.json")).map_err(bad)?;
    let humanoid_spec =
        solvane_game::humanoids::HumanoidSpec::load(&root().join("../data")).map_err(bad)?;
    humanoid_spec.register(&mut looks);
    Ok((looks, humanoid_spec))
}

/// The co-op demo flags, the continent and the land, humanoid mobs, every dungeon's camps and the world's life:
/// the same for everyone who enters ([`ahead`]).
fn prepare_land(rules: &'static Rules) -> EngineResult<Land> {
    // SOLVANE_DEMO=coop: a friend joins from this same process and fights
    // beside the bot; coop-guest: this screen is the guest of a host world
    // that runs in this process without a screen.
    let coop_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "coop");
    let guest_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "coop-guest");
    let faction_demo = setting("SOLVANE_DEMO").as_deref() == Some("factions");
    let forest_start =
        faction_demo && setting("SOLVANE_FACTION_RACE").is_some_and(|p| p != "human");
    let passage_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "passage");
    let area = land::game_area()?;
    // The continent the patch is set into (world plan W1): the land beyond it.
    let map_id = land::patch_continent(&area)?.to_owned();
    let continent_id = map_id.to_lowercase();
    // The land the game plays on: the patch set into its continent, the
    // dungeons carved into it (data/dungeons: the Gnollcrag Warrens).
    // (Shaped over the background threads: the title room may be showing.)
    let base_continent = engine::parallel::on_background_threads(|| {
        land::game_continent(&root().join("../data"), area.clone(), 8.0)
    })?;
    startup_mark("continent");
    let pockets_plan = Arc::new(
        solvane_areas::pockets::PocketPlan::load(
            &root().join("../data"),
            &continent_id,
            &base_continent,
        )
        .map_err(bad)?,
    );
    let (looks, humanoid_spec) = creature_looks()?;
    let encounters = EncountersFile::load(&root().join("../data/encounters.json")).map_err(bad)?;
    let mut camps = encounters.sources(&area.map.id);
    if continent_id == "veridia" && base_continent.map.places.iter().any(|p| p.id == keep::SITE) {
        camps.extend(encounters.sources(keep::SITE));
    }
    // Authored locations are already in the file. Generated sites need only
    // geometry pins until their first visitor approaches.
    for w in &base_continent.dungeons {
        if w.delve().is_none() && w.hollow().is_none() {
            camps.extend(encounters.sources(w.id()));
        }
    }
    // The world's life (W4): plan habitat pockets and camps on the un-shaped
    // continent first, then compile HabitatPocketPlan + camp pads and attach
    // it so Host, travel nodes, camps, LandLoader, Ambient, and Wildlife all
    // share the exact same shaped Continent.
    let unshaped = Arc::new(base_continent.with_pockets(pockets_plan.clone()));
    let (world_life, life_data) = {
        let life_land = solvane_game::ambient::CritterLand {
            area: area.clone(),
            continent: unshaped.clone(),
        };
        engine::parallel::on_background_threads(|| {
            solvane_game::life_camps::fixed_camps(
                &root().join("../data"),
                &life_land,
                rules,
                &looks,
            )
        })
        .map_err(bad)?
    };
    startup_mark("world life");
    let planned_camp_count = world_life.camps.len();
    let planned_pocket_count = world_life.pockets.len();
    let planned_clash_count = world_life.clashes.len();
    let planned_clashes = world_life.clashes.clone();
    camps.extend(world_life.camps);
    // (Humanoids are dressed when their faction first wakes, not loaded here.)
    let camp_pads = solvane_game::life_camps::camp_pads(&camps);
    let unshaped = Arc::try_unwrap(unshaped)
        .ok()
        .expect("sole owner of continent before attaching habitat pockets");
    let habitat_plan = Arc::new(solvane_areas::places::HabitatPocketPlan::compile(
        &unshaped,
        &world_life.pockets,
        &world_life.kinds,
        &camp_pads,
    ));
    let continent = Arc::new(unshaped.with_habitat_pockets(habitat_plan));
    // Perches were planned on the un-shaped land: stand them on the rocks laid there.
    for camp in &mut camps {
        solvane_game::life_camps::settle_camp_perches(&continent, camp).map_err(bad)?;
    }
    let BuiltPlans {
        veyn: veyn_plan,
        thornwall: thornwall_plan,
        keep: keep_plan,
        delves: mut delve_plan,
    } = built_plans(&continent)?;
    let veyn_rules = veyn_plan.rules();
    camps.extend(veyn_rules.population_sources(&encounters));
    let veyn_plan = Some(veyn_plan);
    let cloister = None;
    let thornwall_rules = thornwall_plan.rules();
    camps.extend(thornwall_rules.population_sources(&encounters));
    let fronts = continent_fronts(
        &continent,
        rules,
        &root().join("../data/world").join(&continent_id),
    )?;
    camps.extend(
        fronts
            .iter()
            .enumerate()
            .flat_map(|(n, f)| solvane_game::host::front::camps(n, f)),
    );
    let thornwall_plan = Some(thornwall_plan);
    let overland_guidelines =
        build_overland_guidelines(&continent, &camps, rules, life_data, &world_life.field);
    solvane_game::gnote!(
        "solvane: prepared {} fixed camps ({planned_camp_count} planned fixed, {planned_pocket_count} habitat pockets); overland cells stream on demand",
        camps.len()
    );
    // All world camps (planned and authored) sleep while no player is near;
    // camp shots and clash demos call `host.keep_awake` for their targets.
    for camp in &mut camps {
        camp.sleeps = true;
    }
    // One set of real tent, lookout and fire positions for treasure and actors.
    let camp_plans = Arc::new(solvane_game::camps::world_plans(
        &camps, &fronts, &continent,
    ));
    delve_plan
        .add_treasure(
            &continent,
            &overland_guidelines,
            &camps,
            &camp_plans,
            rules,
            &root().join("../data/world/treasure.json"),
        )
        .map_err(bad)?;
    // How each dungeon looks inside (data/looks/dungeons/<id>.json).
    let looks_dir = root().join("../data/looks/dungeons");
    let mut dungeon_looks = continent
        .dungeons
        .iter()
        .map(|w| solvane_game::dungeon::DungeonLooks::for_warren(&looks_dir, w))
        .collect::<EngineResult<Vec<_>>>()?;
    if light_ab()?.dim_fires {
        for l in &mut dungeon_looks {
            for f in [
                &mut l.lights.torch,
                &mut l.lights.brazier,
                &mut l.lights.fire,
            ] {
                f.strength *= 0.5;
                f.reach_m *= 0.6;
            }
        }
    }
    let built = BuiltSites {
        keep_plan,
        camp_plans,
        delve_plan,
        dungeon_looks,
    };
    Ok(Land {
        built,
        continent,
        map_id,
        area,
        veyn_rules,
        thornwall_rules,
        camps,
        humanoid_spec,
        life_field: world_life.field,
        overland_guidelines,
        guest_demo,
        looks,
        passage_demo,
        forest_start,
        continent_id,
        encounters,
        planned_clashes,
        pockets_plan,
        coop_demo,
        cloister,
        faction_demo,
        planned_camp_count,
        planned_clash_count,
        planned_pocket_count,
        thornwall_plan,
        veyn_plan,
    })
}

fn build_overland_guidelines(
    continent: &Continent,
    camps: &[solvane_game::encounters::Camp],
    rules: &Rules,
    mut life_data: solvane_areas::life::LifeData,
    field: &solvane_areas::life::LevelField,
) -> Arc<solvane_areas::overland_cells::OverlandGuidelines> {
    // Most packs inherit allegiance from the bestiary. Compare them on
    // the same terms as fixed camps, keeping any explicit recipe override.
    let allegiance = |id: &str| rules.creature(id).ok().and_then(|d| d.faction.clone());
    for recipe in life_data.recipes.values_mut().filter(|r| r.is_overland()) {
        if recipe.faction.is_none() {
            recipe.faction = solvane_game::life_camps::one_allegiance(
                recipe.mobs.iter().map(|m| allegiance(&m.creature)),
            );
        }
    }
    let rooms = continent
        .dungeons
        .iter()
        .flat_map(|w| EncountersFile::room_pins(w))
        .map(|(_, [x, _, z])| solvane_areas::overland_cells::FixedPin {
            at: [x, z],
            is_site: false,
            faction: None,
        });
    let fixed_mask = solvane_areas::overland_cells::FixedCampMask::new(
        camps
            .iter()
            .map(|c| {
                let faction = c.mobs.iter().find_map(|m| allegiance(&m.creature));
                solvane_areas::overland_cells::FixedPin {
                    at: c.at,
                    is_site: c.site.is_some(),
                    faction,
                }
            })
            .chain(rooms),
    );
    Arc::new(solvane_areas::overland_cells::OverlandGuidelines::new(
        solvane_game::life_camps::SEED,
        life_data,
        field.clone(),
        fixed_mask,
    ))
}

/// What `prepare_places` hands on to the rest of the setup.
struct Places {
    shafts: Vec<solvane_game::dungeon::hoist::Shaft>,
    camp_plans: Arc<Vec<solvane_game::camps::CampPlan>>,
    world_sites: WorldSites,
    dungeon_looks: Vec<solvane_game::dungeon::DungeonLooks>,
    host: Host,
    starts: Starts,
    world_map: Arc<solvane_areas::world::WorldMap>,
    sites: Vec<solvane_areas::Site>,
    delve_plan: Option<solvane_game::dungeon::delves::DelveSetPlan>,
    delve_set: Option<solvane_game::dungeon::delves::DelveSet>,
    doorways: Portals,
    gatehouse: Option<solvane_game::dungeon::keep::Gatehouse>,
    keep_plan: Option<solvane_game::dungeon::keep::Plan>,
}

/// The map's towns, regions and arrival places, travel nodes, dungeon mouths and their looks.
fn prepare_places(
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    continent: &Arc<Continent>,
    built: BuiltSites,
    map_id: &String,
    character: &Option<CharacterSave>,
    joining: bool,
    area: &Arc<solvane_areas::Area>,
    rules: &'static Rules,
    veyn_rules: &solvane_game::dungeon::veyn::SiteRules,
    thornwall_rules: &solvane_game::dungeon::thornwall::SiteRules,
) -> EngineResult<Places> {
    let starts = opening_starts(&continent.map.id)?;
    // The faction demo specifically visits the Valenport and Pineward watches.
    let starts = if setting("SOLVANE_DEMO").as_deref() == Some("factions") {
        starts.regional()
    } else {
        starts
    };
    // The start town is planned on a thread from here on, while the
    // creature models load: the start spot needs its plan.
    if let Some(id) = start_town_hint(&map_id, &starts, character.as_ref(), joining) {
        let towns = map_towns.clone();
        engine::parallel::spawn_background("start town plan", move || {
            towns.plan_of(&id);
        })
        .map_err(|e| bad(format!("start town plan thread: {e}")))?;
    }
    let WorldHost {
        shafts,
        dungeon_looks,
        host,
        world_map,
        sites,
        keep_plan,
        camp_plans,
        delve_plan,
        world_sites,
        portal_looks,
    } = world_host(
        map_towns,
        continent,
        built,
        area,
        rules,
        veyn_rules,
        thornwall_rules,
    )?;
    let gatehouse = None;
    let delve_set = None;
    let doorways = Portals::load(portal_looks, &root().join("assets/fx"))?;
    Ok(Places {
        shafts,
        world_sites,
        camp_plans,
        dungeon_looks,
        host,
        starts,
        world_map,
        sites,
        delve_plan,
        delve_set,
        doorways,
        gatehouse,
        keep_plan,
    })
}

/// The world as the rules see it, built the same way by the game and by the
/// standalone server: the host with its towns, sites, travel nodes and
/// dungeon gates, and the plans the rest of the setup draws on.
struct WorldHost {
    shafts: Vec<solvane_game::dungeon::hoist::Shaft>,
    dungeon_looks: Vec<solvane_game::dungeon::DungeonLooks>,
    host: Host,
    world_map: Arc<solvane_areas::world::WorldMap>,
    sites: Vec<solvane_areas::Site>,
    keep_plan: Option<solvane_game::dungeon::keep::Plan>,
    camp_plans: Arc<Vec<solvane_game::camps::CampPlan>>,
    delve_plan: Option<solvane_game::dungeon::delves::DelveSetPlan>,
    world_sites: WorldSites,
    portal_looks: PortalLooks,
}

#[allow(clippy::too_many_arguments)]
fn world_host(
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    continent: &Arc<Continent>,
    built: BuiltSites,
    area: &Arc<solvane_areas::Area>,
    rules: &'static Rules,
    veyn_rules: &solvane_game::dungeon::veyn::SiteRules,
    thornwall_rules: &solvane_game::dungeon::thornwall::SiteRules,
) -> EngineResult<WorldHost> {
    // Which region a player stands in, and the towns one arrives at.
    let world_map = Arc::new(continent.map.clone());
    // The places one arrives at: the area's, and the dungeons (by their name
    // on the minimap while inside, not the region's).
    let sites = {
        let mut s = area.sites();
        s.extend(continent.dungeons.iter().map(|w| w.arrival_site()));
        s
    };
    let mut host = Host::new(
        rules,
        LandSpace {
            area: area.clone(),
            continent: Some(continent.clone()),
        }
        .with_towns(map_towns.clone()),
        area.region_name(),
        sites.clone(),
    )
    .with_continent(area.map.continent.clone())
    .with_world_map(world_map.clone());
    let BuiltSites {
        keep_plan,
        camp_plans,
        delve_plan,
        dungeon_looks,
    } = built;
    let keep_rules = keep_plan.rules();
    let keep_plan = Some(keep_plan);
    let delve_rules = delve_plan.rules();
    let delve_plan = Some(delve_plan);
    let portal_looks =
        PortalLooks::load(&root().join("../data/looks/portals.json")).map_err(bad)?;
    let world_sites = WorldSites {
        underways: continent
            .dungeons
            .iter()
            .find(|w| w.id() == solvane_game::dungeon::underways::ID)
            .cloned(),
        entries: continent
            .dungeons
            .iter()
            .flat_map(|w| w.town_entries().iter().cloned())
            .collect(),
        stations: Arc::new(solvane_game::embassies::stations(continent)),
        opening: [portal_looks.doorway.width_m, portal_looks.doorway.height_m],
        keep: keep_rules,
        abbey: veyn_rules.clone(),
        estate: thornwall_rules.clone(),
        delves: delve_rules,
        dial: map_towns.concord_dial(),
        gong: map_towns.war_gong(),
        book: solvane_game::shallows::book(continent),
        coast: solvane_game::shallows::Expedition::survey(continent).map_err(bad)?,
        pictures: athenaeum_pictures(continent, map_towns).map_err(bad)?,
    };
    world_sites.install(&mut host).map_err(bad)?;
    // Way-Spires and Star-Circles: the travel nodes the portal spells go to.
    host.set_travel_nodes(portals::travel_nodes(
        &continent.map,
        rules,
        &portal_looks,
        |x, z| continent.height(x, z),
    ))
    .map_err(bad)?;
    // The dungeons' mouths: doorways that stand for good.
    for w in &continent.dungeons {
        for (near, far, size) in solvane_game::dungeon::gate_ends(w) {
            host.add_gate(near, far, size);
        }
    }
    let shafts = continent
        .dungeons
        .iter()
        .zip(&dungeon_looks)
        .filter_map(|(w, look)| {
            look.hoist
                .as_ref()
                .map(|_| solvane_game::dungeon::hoist::Shaft::new(w, look))
        })
        .collect::<EngineResult<Vec<_>>>()?;
    for shaft in &shafts {
        shaft.register(&mut host);
    }
    Ok(WorldHost {
        shafts,
        dungeon_looks,
        host,
        world_map,
        sites,
        keep_plan,
        camp_plans,
        delve_plan,
        world_sites,
        portal_looks,
    })
}

/// What `prepare_life` hands on to the rest of the setup.
struct Life {
    camp_floors: Vec<(String, [f32; 2], Option<f32>)>,
    camp_sites: Vec<(String, [f32; 2])>,
    wildlife: Wildlife,
    creature_models: CreatureModels,
    peril: solvane_game::world_map::Peril,
    gm_source: solvane_game::world_map::GmSource,
    demo_camp: Option<[f32; 2]>,
    camp_plans: Arc<Vec<solvane_game::camps::CampPlan>>,
    in_process: bool,
    demo_host_camps: Option<Vec<solvane_game::encounters::Camp>>,
    camp_ground: Box<dyn Fn(f32, f32, Option<f32>) -> Result<f32, String> + Send>,
    ambient: solvane_game::ambient::Ambient,
    far_life: solvane_game::far_life::FarLife,
    overland: Option<solvane_game::host::overland::OverlandStreamer>,
    land_job: Option<solvane_game::land::LandLoader>,
    portal_stone: Stone,
    wonders: Option<solvane_game::wonders::Wonders>,
}

/// The camps and their floors, the home stone, creature rigs, far sleepers, critters and wildlife.
#[allow(clippy::too_many_arguments)]
fn prepare_life(
    encounters: &EncountersFile,
    continent: &Arc<Continent>,
    camp_plans: Arc<Vec<solvane_game::camps::CampPlan>>,
    camps: Vec<solvane_game::encounters::Camp>,
    life_field: &solvane_areas::life::LevelField,
    overland_guidelines: &Arc<solvane_areas::overland_cells::OverlandGuidelines>,
    rules: &'static Rules,
    coop: &Coop,
    guest_demo: bool,
    land_loader: land::LandLoader,
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    joining: bool,
    host: &mut Host,
    looks: CreatureLooks,
    creatures: engine::parallel::Job<EngineResult<CreatureModels>>,
    area: &Arc<solvane_areas::Area>,
) -> EngineResult<Life> {
    let wonders: Option<solvane_game::wonders::Wonders> = None;
    let portal_stone = Stone::load(&land::textures_dir())?;
    // Use the final outdoor plans before the host takes ownership. This
    // runs in play preparation, never as part of opening or moving the map.
    let peril = solvane_game::world_map::Peril::survey(&continent, life_field, &camps, rules);
    // The GM map layers' sources (the land is only sampled when a GM looks).
    let gm_source =
        solvane_game::world_map::GmSource::new(continent, area, life_field, &camps, rules);
    let demo_camp = camps.iter().find(|c| c.id == DEMO_CAMP).map(|c| c.at);
    // The in-process host of the guest demo gets the same camps.
    // (With SOLVANE_COOP the demos use the real server and another process.)
    let in_process = matches!(coop, Coop::Solo);
    let demo_host_camps = (guest_demo && in_process).then(|| camps.clone());
    let rooms = continent
        .dungeons
        .iter()
        .flat_map(|w| EncountersFile::room_pins(w))
        .map(|(id, [x, y, z])| (id, [x, z], Some(y)));
    let camp_floors: Vec<_> = camps
        .iter()
        .map(|c| (c.id.clone(), c.at, c.y))
        .chain(rooms)
        .collect();
    let camp_sites = camp_floors
        .iter()
        .map(|(id, at, _)| (id.clone(), *at))
        .collect();
    let land_job =
        Some(land_loader.with_camps(Arc::new(solvane_game::camps::CampGrounds::new(&camp_plans))));
    // Solo and guest hosts store the same supported home for respawns.
    let camp_ground: Box<dyn Fn(f32, f32, Option<f32>) -> Result<f32, String> + Send> = Box::new({
        let towns = map_towns.clone();
        move |x, z, y| towns.camp_floor(x, z, y)
    });
    let overland = (!joining).then(|| {
        let life_land = Arc::new(solvane_game::ambient::CritterLand {
            area: area.clone(),
            continent: continent.clone(),
        });
        solvane_game::host::overland::OverlandStreamer::new(
            overland_guidelines.clone(),
            continent.clone(),
            life_land,
            looks,
            rules,
            {
                let towns = map_towns.clone();
                move |x, z, y| towns.camp_floor(x, z, y)
            },
        )
        .with_encounters(host, camps, encounters)
    });
    let creature_models = creatures.wait().map_err(bad)??;
    startup_mark("creature models");
    // Sleeping groups out to 700 m as cheap far bodies (meshes simplified
    // on their own thread, handed over one a frame).
    let far_life = solvane_game::far_life::FarLife::start(&creature_models, &root());
    // Butterflies, songbirds, midges, fireflies and moths round the player.
    let ambient =
        solvane_game::ambient::Ambient::new(area.clone(), continent.clone(), 0x0501_7A2E)?;
    // Deer, boar, foxes, rabbits and pheasants in the open land (data/wildlife.json).
    let wildlife = solvane_game::wildlife::Wildlife::load(
        &root(),
        area.clone(),
        continent.clone(),
        0x3117_D11F,
    )?;
    wildlife.check_rules(rules)?;
    Ok(Life {
        camp_floors,
        camp_sites,
        wildlife,
        creature_models,
        peril,
        gm_source,
        demo_camp,
        camp_plans,
        in_process,
        demo_host_camps,
        camp_ground,
        ambient,
        far_life,
        overland,
        land_job,
        portal_stone,
        wonders,
    })
}

/// What `demo_flags` hands on to the rest of the setup.
struct Demos {
    items_demo: bool,
    pet_demo: bool,
    spell_demo: bool,
    inn_demo: bool,
    summon_demo: bool,
    summoning: Option<pets::SummonDemo>,
    portal_demo: bool,
    gate_demo: bool,
    demo: bool,
    approach: Option<(bool, Option<&'static str>, (Vec3, Vec3, f32))>,
    demo_spell: &'static str,
    demo_to: String,
    faction_opened: bool,
    gate_sink: f32,
    hud_demo: bool,
    inn_elapsed: f32,
    inn_step: u8,
    land_gap_told: bool,
    portal_from_behind: bool,
    quest_demo: bool,
    walk_step: i32,
    watch_demo: bool,
    watch_stood: Option<f32>,
}

/// Which demo runs: the front end, items, HUD, portal, Gate, inn, quests, watch.
fn demo_flags(
    front_demo: bool,
    rules: &'static Rules,
    passage_demo: bool,
    forest_start: bool,
    map_towns: &Arc<solvane_game::towns::MapTowns>,
) -> EngineResult<Demos> {
    // The front-end demo plays no bot: it only enters, saves and loads back.
    // A newcomer's play is a person's: no bot, and the guide and the tour run.
    let demo = !front_demo
        && !solvane_game::newcomer_check::wanted()
        && setting("SOLVANE_DEMO").map_or_else(engine::env::verify_run, |v| v != "0");
    let pet_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "pet");
    let spell_demo = setting("SOLVANE_DEMO").as_deref() == Some("spells");
    let summon_demo = pet_demo || setting("SOLVANE_DEMO").is_some_and(|v| v == "summon");
    let summoning = summon_demo
        .then(|| pets::SummonDemo::from_settings(rules, pet_demo))
        .transpose()?;
    // SOLVANE_DEMO=items: no walk and no long fight, only the items pass
    // (a one-hit gnoll in front of the player, its loot, the inventory screen).
    let items_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "items");
    // SOLVANE_DEMO=hud: companions and three Redjaws for the HUD (hud_check.rs).
    let hud_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "hud");
    // SOLVANE_DEMO=portal: a wizard who has touched the West Way-Spire opens
    // a portal to it and walks through (no fight).
    let portal_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "portal");
    // SOLVANE_DEMO=gate: a game master opens the Gate to a destination of
    // destinations.json (SOLVANE_GATE_TO, else Oakhaven's market) and walks
    // through: the portal demo with the GM's power.
    let gate_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "gate");
    let demo_to = if passage_demo {
        "valenport_way_spire".to_owned()
    } else if gate_demo {
        solvane_game::host::gate_node_id(
            &setting("SOLVANE_GATE_TO").unwrap_or_else(|| "oakhaven".into()),
        )
    } else {
        PORTAL_DEMO_TO.to_string()
    };
    let demo_spell = if gate_demo {
        "gm_gate"
    } else {
        "way_spire_portal"
    };
    let portal_demo = portal_demo || gate_demo || passage_demo;
    // SOLVANE_GATE_SINK=<m>: the gate demo comes out of the far door that
    // deep in the ground, as Arnd did on Beacon Hill's slope (2026-12-10).
    let gate_sink: f32 = setting("SOLVANE_GATE_SINK")
        .map(|v| {
            v.parse()
                .map_err(|_| bad(format!("SOLVANE_GATE_SINK={v}: give metres")))
        })
        .transpose()?
        .unwrap_or(0.0);
    // SOLVANE_PORTAL_SIDE=back: the portal demo walks round its doorway and
    // goes in from behind (a spell's doorway has two faces).
    let portal_from_behind =
        !passage_demo && setting("SOLVANE_PORTAL_SIDE").is_some_and(|v| v == "back");
    // SOLVANE_DEMO=inn with SOLVANE_START=<town>:inn (or another open
    // house): walk in through the door, no fight.
    let inn_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "inn");
    let inn_step = 0u8;
    let inn_elapsed = 0.0;
    // SOLVANE_DEMO=quests: before a quest giver, hail, take the quest, the journal (quest_check.rs).
    let quest_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "quests");
    // SOLVANE_DEMO=watch (with SOLVANE_START=<town>): before the first guard
    // of the town's watch as soon as the watch stands (a look at the guards).
    let watch_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "watch");
    let watch_stood: Option<f32> = None;
    let faction_opened = false;
    let walk_step = 0;
    let approach = match setting("SOLVANE_FACTION_WALK").as_deref() {
        Some(kind @ ("stairs" | "inside" | "road" | "ascent" | "bough" | "sky")) if forest_start => {
            Some((
                kind != "road",
                match kind {
                    "inside" => Some("rowan_spindle"),
                    "ascent" => Some("aelwen_wickstead"),
                    "bough" => Some("sedge_softstep"),
                    _ => None,
                },
                map_towns
                    .pineward_walk(kind)
                    .ok_or_else(|| bad("missing Pineward"))?,
            ))
        }
        Some(_) => {
            return Err(bad(
                "SOLVANE_FACTION_WALK expects stairs, inside, road, ascent, bough or sky and a woodland starter",
            ))
        }
        None => None,
    };
    let land_gap_told = false;
    Ok(Demos {
        items_demo,
        pet_demo,
        spell_demo,
        inn_demo,
        summon_demo,
        summoning,
        portal_demo,
        gate_demo,
        demo,
        approach,
        demo_spell,
        demo_to,
        faction_opened,
        gate_sink,
        hud_demo,
        inn_elapsed,
        inn_step,
        land_gap_told,
        portal_from_behind,
        quest_demo,
        walk_step,
        watch_demo,
        watch_stood,
    })
}

/// What `demo_flags_late` hands on to the rest of the setup.
struct LateDemos {
    light: RegionLight,
    veil_demo: bool,
    bars_demo: bool,
    aug_demo: bool,
    aug_demo_from: Option<f32>,
    aug_demo_rune: Option<String>,
    aug_demo_set: bool,
    bars_demo_from: Option<f32>,
    climb_check: Option<solvane_game::climb_check::ClimbCheck>,
    climb_demo: bool,
    death_check: Option<solvane_game::death_check::DeathCheck>,
    death_demo: bool,
    glade_fog: solvane_game::habitat_pockets::GladeFogFollow,
    hud_check: solvane_game::hud_check::HudCheck,
    hud_ms: f32,
    moons: Vec<solvane_game::look::MoonLook>,
    quest_check: solvane_game::quest_check::QuestCheck,
    recovery_check: Option<solvane_game::recovery_check::RecoveryCheck>,
    recovery_demo: bool,
    region_airs: BTreeMap<String, solvane_game::look::Air>,
    region_grades: BTreeMap<String, solvane_game::look::GradeShift>,
    region_mist: solvane_game::look::MistFollow,
    region_snow: solvane_game::look::SnowFollow,
    region_mists: BTreeMap<String, solvane_game::look::Mist>,
    region_waters: BTreeMap<String, solvane_game::look::WaterTint>,
    services_check: solvane_game::services_check::ServicesCheck,
    services_demo: bool,
    solids_check: Option<solvane_game::solids_check::SolidsCheck>,
    solids_demo: bool,
    stepped_out: u32,
    swim_check: Option<solvane_game::swim_check::SwimCheck>,
    swim_demo: bool,
    trade_check: solvane_game::trade_check::TradeCheck,
    trade_demo: bool,
    veil_check: Option<solvane_game::veil_check::VeilCheck>,
    sweep: Option<solvane_game::ability_sweep::Sweep>,
    dialog_demo: Option<solvane_game::ability_dialog::DialogDemo>,
}

/// Which demo runs, second half: augments, bars, trade, services, solids, death, recovery, veil, swim, climb, the XP rate.
fn demo_flags_late(
    items_demo: bool,
    host: &mut Host,
    area: &Arc<solvane_areas::Area>,
) -> EngineResult<LateDemos> {
    // SOLVANE_DEMO=augments: the augment book opens, Searing goes on the
    // first ability, the old-and-new page, then the timed change (augment_ui.rs).
    let aug_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "augments");
    let aug_demo_from: Option<f32> = None;
    let aug_demo_set = false;
    let aug_demo_rune: Option<String> = None;
    // SOLVANE_DEMO=bars: the action bars window opens, the last ability is
    // dragged onto bar I's last slot, bar II is shown, it closes (bar_ui.rs).
    let bars_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "bars");
    let bars_demo_from: Option<f32> = None;
    let quest_check = solvane_game::quest_check::QuestCheck::default();
    // SOLVANE_DEMO=trade: before a vendor, open the wares, buy, sell, buy back (trade_check.rs).
    let trade_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "trade");
    let trade_check = solvane_game::trade_check::TradeCheck::default();
    // SOLVANE_DEMO=services: innkeeper, grave-keeper, banker, hall master (services_check.rs).
    let services_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "services");
    let services_check = solvane_game::services_check::ServicesCheck::default();
    // SOLVANE_DEMO=tree or fence: walk at the nearest trunk or fence (solids_check.rs).
    // Times the player was found inside a solid and put beside it.
    let stepped_out = 0u32;
    let solids_check =
        solvane_game::solids_check::SolidsCheck::from_setting(setting("SOLVANE_DEMO").as_deref());
    let solids_demo = solids_check.is_some();
    // SOLVANE_DEMO=death: fall, release, walk back to the stone (death_check.rs).
    let death_check =
        solvane_game::death_check::DeathCheck::from_setting(setting("SOLVANE_DEMO").as_deref());
    let death_demo = death_check.is_some();
    // SOLVANE_DEMO=recovery: low pools, stand, then sit (recovery_check.rs).
    let recovery_check = solvane_game::recovery_check::RecoveryCheck::from_setting(
        setting("SOLVANE_DEMO").as_deref(),
    );
    let recovery_demo = recovery_check.is_some();
    // SOLVANE_DEMO=veil: cast Invisibility, see the veil, end it by its buff (veil_check.rs).
    let veil_check =
        solvane_game::veil_check::VeilCheck::from_setting(setting("SOLVANE_DEMO").as_deref());
    let veil_demo = veil_check.is_some();
    // SOLVANE_DEMO=abilities: every ability of every class on training dummies (ability_sweep.rs).
    let sweep = solvane_game::ability_sweep::Sweep::from_settings(host.rules()).map_err(bad)?;
    // SOLVANE_DEMO=dialog: the ability dialog on chosen abilities, a picture of each (ability_dialog.rs).
    let dialog_demo = solvane_game::ability_dialog::DialogDemo::from_settings().map_err(bad)?;
    // SOLVANE_DEMO=swim: walk into deep water, swim, dive, come back (swim_check.rs).
    let swim_check =
        solvane_game::swim_check::SwimCheck::from_setting(setting("SOLVANE_DEMO").as_deref());
    let swim_demo = swim_check.is_some();
    // SOLVANE_DEMO=climb: walk into the nearest tall wall, climb, come down (climb_check.rs).
    let climb_check =
        solvane_game::climb_check::ClimbCheck::from_setting(setting("SOLVANE_DEMO").as_deref());
    let climb_demo = climb_check.is_some();
    let hud_check = solvane_game::hud_check::HudCheck::default();
    let hud_ms = 0.0f32;
    if items_demo {
        // A loot seed whose first kill drops a rare mace: the weapon in the
        // hand changes when it is worn (the hunt goes on if it does not).
        host.set_loot_seed(88);
    }
    let light = LightFile::load(&root().join("../data/looks/light.json")).map_err(bad)?;
    let moons = light.moons.clone();
    let region_airs = light.air.clone();
    let region_waters = light.water.clone();
    let region_grades = light.grade_shift.clone();
    let region_mists = light.mist.clone();
    let region_mist = solvane_game::look::MistFollow::default();
    let region_snow = solvane_game::look::SnowFollow::new(light.snow.clone());
    let glade_fog = solvane_game::habitat_pockets::GladeFogFollow::default();
    let light = light.region(&area.biome.id).map_err(bad)?.clone();
    Ok(LateDemos {
        light,
        veil_demo,
        bars_demo,
        aug_demo,
        aug_demo_from,
        aug_demo_rune,
        aug_demo_set,
        bars_demo_from,
        climb_check,
        climb_demo,
        death_check,
        death_demo,
        glade_fog,
        hud_check,
        hud_ms,
        moons,
        quest_check,
        recovery_check,
        recovery_demo,
        region_airs,
        region_grades,
        region_mist,
        region_mists,
        region_snow,
        region_waters,
        services_check,
        services_demo,
        solids_check,
        solids_demo,
        stepped_out,
        swim_check,
        swim_demo,
        trade_check,
        trade_demo,
        veil_check,
        sweep,
        dialog_demo,
    })
}

/// What `prepare_world_books` hands on to the rest of the setup.
struct WorldBooks {
    start: solvane_areas::data::Start,
    hour: f32,
    books: Books,
    quest_book: Arc<QuestBook>,
    folk: Folk,
    world_dir: std::path::PathBuf,
    air_follow: Option<solvane_game::look::AirFollow>,
    aug_ui: solvane_game::augment_ui::AugmentUi,
    bar_shown: usize,
    bar_ui: solvane_game::bar_ui::BarUi,
    death_ui: solvane_game::death_ui::DeathUi,
    event_check: Option<solvane_game::events::check::EventCheck>,
    events_show: solvane_game::events::EventShow,
    volcanoes: solvane_game::volcano::VolcanoShow,
    gravestones: solvane_game::gravestone::Gravestones,
    quest_ui: QuestUi,
    sky_speed: f64,
    talk_near: Option<String>,
    weather_sys: solvane_game::weather::WeatherSystem,
    wonders_ui: solvane_game::wonders_ui::WondersUi,
}

/// The air, the world clock, quests and markets, death, and the books the player opens.
fn prepare_world_books(
    light: &RegionLight,
    continent_id: &String,
    continent: &Arc<Continent>,
    rules: &'static Rules,
    host: &mut Host,
    wonders_file: &solvane_game::wonders::WondersFile,
    area: &Arc<solvane_areas::Area>,
) -> EngineResult<WorldBooks> {
    // The air follows the camera from region to region (SOLVANE_AIR=off: none).
    let air_follow = light
        .atmosphere
        .clone()
        .filter(|_| engine::env::flag("SOLVANE_AIR", true))
        .map(solvane_game::look::AirFollow::new);
    let hour = setting("SOLVANE_HOUR")
        .and_then(|h| h.parse::<f32>().ok())
        .unwrap_or(light.hour);
    // The world clock moves the sky (72 minutes a day); SOLVANE_CLOCK=stop holds it.
    let sky_speed = SkyClock::speed_from(setting("SOLVANE_CLOCK").as_deref()).map_err(bad)?;
    // M4: the world's named people and their quests (host), standing at their
    // posts in their towns (townsfolk.rs), talking and the journal (quest_ui.rs).
    let world_dir = root().join("../data/world").join(&continent_id);
    let mut weather_file =
        solvane_game::weather::WeatherFile::load(&world_dir.join("weather.json")).map_err(bad)?;
    weather_file.resolve_places(&continent.map).map_err(bad)?;
    let weather_override = solvane_game::weather::WeatherOverride::from_env().map_err(bad)?;
    let weather_sys = solvane_game::weather::WeatherSystem::new(weather_file, weather_override);
    let books = world_books(host, continent, rules, &world_dir)?;
    let quest_book = books.quests.clone();
    let folk = Folk::new(
        &root(),
        FolkSpec::load(&root()).map_err(bad)?,
        quest_book.clone(),
    )
    .map_err(bad)?;
    let quest_ui = QuestUi::new(
        &root().join("ui"),
        rules,
        (continent.map.places.iter())
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect(),
    )?;
    // Death: the fallen player's panel and the gravestones in the world
    // (death_ui.rs, gravestone.rs; the rules in host_death.rs).
    let death_ui = solvane_game::death_ui::DeathUi::new(&root().join("ui"))?;
    let gravestones = solvane_game::gravestone::Gravestones::default();
    // SOLVANE_DEMO=event: a world event now (events/check.rs).
    let event_check = solvane_game::events::check::EventCheck::from_settings(
        setting("SOLVANE_DEMO").as_deref(),
        setting("SOLVANE_EVENT").as_deref(),
    )
    .map_err(bad)?;
    let events_show = solvane_game::events::EventShow::new(continent.clone());
    let volcanoes = solvane_game::volcano::VolcanoShow::new(continent.clone());
    // The Wonders of Veridia book (U, wonders_ui.rs).
    let wonders_ui = solvane_game::wonders_ui::WondersUi::new(
        &root().join("ui"),
        wonders_file.kinds.keys().cloned(),
        (continent.map.places.iter())
            .map(|p| (p.id.clone(), p.name.clone()))
            .chain(continent.dungeons.iter().map(|w| {
                let name = continent
                    .map
                    .places
                    .iter()
                    .find(|p| p.id == w.id())
                    .map_or_else(|| w.file().name.clone(), |p| p.name.clone());
                (w.id().to_string(), name)
            }))
            .collect(),
    )?;
    // The augment book (K, augment_ui.rs).
    let aug_ui = solvane_game::augment_ui::AugmentUi::new(&root().join("ui"), rules)?;
    let bar_ui = solvane_game::bar_ui::BarUi::new(&root().join("ui"))?;
    // The action bar the HUD shows (0 or 1; Z switches by default).
    let bar_shown = 0usize;
    let talk_near: Option<String> = None;
    let start = area
        .map
        .start
        .clone()
        .ok_or_else(|| bad("the map has no start"))?;
    Ok(WorldBooks {
        start,
        hour,
        books,
        quest_book,
        folk,
        world_dir,
        air_follow,
        aug_ui,
        bar_shown,
        bar_ui,
        death_ui,
        event_check,
        events_show,
        volcanoes,
        gravestones,
        quest_ui,
        sky_speed,
        talk_near,
        weather_sys,
        wonders_ui,
    })
}

/// The world's named people's quests, the passages and the towns' markets,
/// on the host (the game and the standalone server alike).
fn world_books(
    host: &mut Host,
    continent: &Arc<Continent>,
    rules: &'static Rules,
    world_dir: &std::path::Path,
) -> EngineResult<Books> {
    let quest_book = Arc::new(QuestBook::load(world_dir.join("quests.json"), rules).map_err(bad)?);
    let books =
        Books::of(&continent.map, quest_book, |x, z| continent.height(x, z)).map_err(bad)?;
    let books = books.with_fronts(continent_fronts(continent, rules, world_dir)?);
    host.set_books(&books);
    host.validate_passages().map_err(bad)?;
    Ok(books)
}

/// The world's war fronts.
fn continent_fronts(
    continent: &Continent,
    rules: &Rules,
    world_dir: &std::path::Path,
) -> EngineResult<Arc<Vec<solvane_areas::fronts::Front>>> {
    let fronts = solvane_areas::fronts::Front::load_all(world_dir, &continent.map).map_err(bad)?;
    for side in fronts.iter().flat_map(|f| &f.sides) {
        rules.check_gate(&side.takes).map_err(bad)?;
    }
    Ok(Arc::new(fronts))
}

/// What `gate_and_start` hands on to the rest of the setup.
struct GateAndStart {
    gate_floor: Option<f32>,
    way_in: Option<solvane_game::towns::WayIn>,
    spots: Arc<solvane_game::gate::Land>,
    gate: Gate,
}

/// Where characters are put down: the Gate's destinations and SOLVANE_START.
fn gate_and_start(
    continent: &Arc<Continent>,
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    encounters: &EncountersFile,
    camp_floors: &Vec<(String, [f32; 2], Option<f32>)>,
    continent_id: &String,
    starts: &Starts,
    rules: &'static Rules,
    start: &mut solvane_areas::data::Start,
) -> EngineResult<GateAndStart> {
    // Where characters are put down (gate.rs): a new character's start town
    // (starts.json) and the GM gate's destinations (destinations.json).
    let spots = Arc::new(
        solvane_game::gate::Land::new(continent.clone(), map_towns.clone(), &encounters)
            .with_camps(camp_floors.iter().map(|(id, at, y)| (id.as_str(), *at, *y))),
    );
    let data_dir = root().join("../data");
    let destinations = Destinations::load(&data_dir, &continent_id).map_err(bad)?;
    let mut wrong = starts.problems(&continent.map, rules.races.keys().map(String::as_str));
    wrong.extend(destinations.problems(&continent.map));
    if !wrong.is_empty() {
        return Err(bad(wrong.join("; ")));
    }
    // Every hollow, delve and pocket joins the file's lines (gate.rs).
    let destinations = solvane_game::gate::with_found(
        destinations,
        &continent,
        encounters,
        &rules.bestiary.bosses,
    );
    let gate = Gate::new(destinations, spots.clone());
    solvane_game::look_sweep::check_names(continent, &gate).map_err(bad)?;
    solvane_game::film::check(continent, &gate).map_err(bad)?;
    // SOLVANE_START=<place id> (valenport, grom_vash, ...): start there
    // instead, on the nearest road, facing along it.
    // SOLVANE_START=<town>:inn (or :temple, :smithy, :bakery, :hall): five
    // metres before the door of the town's first such house, facing it.
    // SOLVANE_START=<town>:market: in the market, as a new character.
    let mut gate_floor = None;
    let mut way_in: Option<solvane_game::towns::WayIn> = None;
    if let Some(v) = setting("SOLVANE_START") {
        let (id, house) = match v.split_once(':') {
            Some((id, house)) => (id.trim().to_string(), Some(house.trim().to_string())),
            None => (v.clone(), None),
        };
        let place = continent
            .map
            .places
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| bad(format!("SOLVANE_START: no place {id} on the map")))?;
        start.at = place.at;
        if let Some(way) = continent.route(place.at, [0.0, 0.0]) {
            if way.len() > 1 {
                start.at = way[0];
                start.yaw_deg = flat::yaw_to(way[0], way[1]);
            }
            // A town: start out on that road past its wall, facing the gate,
            // not in the market among the stalls.
            if let Some(r) = place.footprint_m {
                let reach = r + 30.0;
                let far = |q: &[f32; 2]| flat::dist(q, place.at);
                // Where the road first crosses the circle `reach` round the town.
                let cross = way.windows(2).find_map(|s| {
                    let (a, b) = (far(&s[0]), far(&s[1]));
                    (a <= reach && b > reach).then(|| {
                        let t = (reach - a) / (b - a);
                        [
                            s[0][0] + (s[1][0] - s[0][0]) * t,
                            s[0][1] + (s[1][1] - s[0][1]) * t,
                        ]
                    })
                });
                if let Some(q) = cross {
                    start.at = q;
                    let (dx, dz) = (place.at[0] - q[0], place.at[1] - q[1]);
                    start.yaw_deg = flat::yaw_of([dx, dz]);
                }
            }
        }
        if house
            .as_deref()
            .is_some_and(|s| s == "market" || solvane_areas::destinations::Spot::raised(s))
        {
            let end = spots
                .start(&solvane_areas::destinations::Spot {
                    place: Some(id),
                    spot: house,
                    ..Default::default()
                })
                .map_err(bad)?;
            start.at = [end.at[0], end.at[2]];
            start.yaw_deg = end.yaw_deg;
            gate_floor = Some(end.at[1]);
        } else if let Some(house) = house {
            use engine::settlement::town::BuildingKind as K;
            let kind = match house.as_str() {
                "inn" => K::Inn,
                "temple" => K::Temple,
                "smithy" => K::Smithy,
                "bakery" => K::Bakery,
                "hall" => K::Hall,
                other => {
                    return Err(bad(format!(
                    "SOLVANE_START={id}:{other}: use market, canopy, venue:<id>, inn, temple, smithy, bakery or hall"
                )))
                }
            };
            let town = map_towns
                .plan_of(&id)
                .ok_or_else(|| bad(format!("SOLVANE_START: {id} is not a town")))?;
            let way = solvane_game::towns::way_in(&town.plan, kind, 5.0)
                .ok_or_else(|| bad(format!("SOLVANE_START: {id} has no open {house}")))?;
            start.at = [way.start[0], way.start[2]];
            start.yaw_deg = way.yaw_deg;
            way_in = Some(way);
        }
    }
    Ok(GateAndStart {
        way_in,
        spots,
        gate,
        gate_floor,
    })
}

/// What `shot_starts` hands on to the rest of the setup.
struct ShotStarts {
    start_floor: Option<f32>,
    camp_shot: Option<(Vec2, Vec3, String)>,
    camp_eye_away: bool,
}

/// Starts for shots: by a camp (SOLVANE_CAMP), at a spot (SOLVANE_AT), by a wild group (SOLVANE_WILD).
fn shot_starts(
    map_towns: &solvane_game::towns::MapTowns,
    camp_sites: &Vec<(String, [f32; 2])>,
    start: &mut solvane_areas::data::Start,
    planned_clashes: &Vec<solvane_areas::life::Clash>,
    host: &mut Host,
    overland: &mut Option<solvane_game::host::overland::OverlandStreamer>,
    pet_demo: bool,
    spell_demo: bool,
    inn_demo: bool,
    way_in: &Option<solvane_game::towns::WayIn>,
    wildlife: &Wildlife,
    gate_floor: Option<f32>,
) -> EngineResult<ShotStarts> {
    // SOLVANE_CAMP=<camp id>[:<bearing>,<metres>,<height>]: a shot of that
    // mob camp (encounters.json) from `metres` off on that compass bearing
    // (yaw degrees: 0 from the south, 90 from the east), `height` above the
    // ground. The player waits 30 m behind the camera, out of the camp's
    // sight, and no bot plays: the camp goes about its life.
    // With a camera distance of its own the camera stands far from the
    // player, and the land streams round the camera, not the player.
    let camp_eye_away = setting("SOLVANE_CAMP").is_some_and(|v| v.split(',').count() >= 4);
    let camp_shot: Option<(Vec2, Vec3, String)> = match setting("SOLVANE_CAMP") {
        None => None,
        Some(v) => {
            let (id, view) = match v.split_once(':') {
                Some((id, view)) => (id.trim(), view),
                None => (v.trim(), "200,13,3.2"),
            };
            let n: Vec<f32> = view
                .split(',')
                .filter_map(|t| t.trim().parse().ok())
                .collect();
            // A fourth number puts the camera that near instead, the player
            // staying `metres` + 30 off (a close look at far bodies).
            let (Some(site), [bearing, dist, height, ..]) =
                (camp_sites.iter().find(|c| c.0 == id), n.as_slice())
            else {
                return Err(bad(format!(
                    "SOLVANE_CAMP={v:?}: use <camp id>[:<bearing>,<metres>,<height>[,<camera metres>]], camps: {}",
                    camp_sites
                        .iter()
                        .map(|c| c.0.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )));
            };
            let at = Vec2::from(site.1);
            let away = Vec2::new(bearing.to_radians().sin(), bearing.to_radians().cos());
            let stand = at + away * (dist + 30.0);
            start.at = stand.to_array();
            start.yaw_deg = flat::yaw_of(-away);
            let eye = n.get(3).copied().unwrap_or(*dist);
            Some((
                at,
                Vec3::new(away.x * eye, *height, away.y * eye),
                id.to_string(),
            ))
        }
    };
    // A shot of a camp keeps it awake wherever it walks, and the patrols it
    // is planned to meet, so their fight happens in front of the camera.
    if let Some((_, _, id)) = &camp_shot {
        let mut awake = vec![id.clone()];
        for c in planned_clashes.iter().filter(|c| c.camps.contains(id)) {
            awake.extend(c.camps.iter().cloned());
        }
        if let Some(stream) = overland {
            stream.pin_shot(host, &awake).map_err(bad)?;
        }
    }
    if (pet_demo || spell_demo) && setting("SOLVANE_START").is_none() {
        // Follow the Valenport road instead of running into its stone wall.
        start.yaw_deg = 83.0;
    }
    // SOLVANE_AT=<x>,<z>[,<yaw>]: start at that spot of the map, for a shot
    // of something that stands there (a camp, a doorway). With
    // <x>,<y>,<z>,<yaw> the start is a dungeon's floor near that height.
    let mut start_floor = if camp_shot.is_none() {
        gate_floor
    } else {
        None
    };
    if let Some(v) = setting("SOLVANE_AT") {
        start_floor = None;
        let n: Vec<f32> = v
            .split(',')
            .map(|s| s.trim().parse::<f32>())
            .collect::<Result<_, _>>()
            .map_err(|e| bad(format!("SOLVANE_AT={v}: {e}")))?;
        match n[..] {
            [x, z] => start.at = [x, z],
            [x, z, yaw] => {
                start.at = [x, z];
                start.yaw_deg = yaw;
            }
            [x, y, z, yaw] => {
                start.at = [x, z];
                start.yaw_deg = yaw;
                start_floor = Some(
                    map_towns
                        .camp_floor(x, z, Some(y))
                        .map_err(|e| bad(format!("SOLVANE_AT={v}: {e}")))?,
                );
            }
            _ => {
                return Err(bad(format!(
                    "SOLVANE_AT={v}: use x,z or x,z,yaw or x,y,z,yaw"
                )))
            }
        }
    }
    if inn_demo && way_in.is_none() {
        return Err(bad("SOLVANE_DEMO=inn needs SOLVANE_START=<town>:inn"));
    }
    // SOLVANE_WILD=<kind>[:n]: start 45 m from the nearest group of that
    // kind, facing it, so the shot below finds one (it is an error if
    // none lives within 4 km).
    if let Some(kind) = setting("SOLVANE_WILD")
        .map(|v| v.split(':').next().unwrap_or_default().trim().to_string())
        .filter(|k| !k.is_empty() && k.parse::<usize>().is_err())
    {
        let from = Vec2::new(start.at[0], start.at[1]);
        let site = wildlife.find(&kind, from, 4000.0)?.ok_or_else(|| {
            bad(format!(
                "SOLVANE_WILD={kind}: no group within 4 km of the start"
            ))
        })?;
        let back = (from - site).normalize_or(Vec2::X);
        let at = site + back * 45.0;
        start_floor = None;
        start.at = [at.x, at.y];
        start.yaw_deg = flat::yaw_to(at, site);
    }
    Ok(ShotStarts {
        start_floor,
        camp_shot,
        camp_eye_away,
    })
}

/// What `place_start` hands on to the rest of the setup.
struct StartPlace {
    feet0: Vec3,
    saves: SaveDir,
    world_save: WorldSave,
    hollow_walk: Option<hollow_check::Walk>,
    keep_walk: Option<keep_check::Walk>,
    start_pitch: f32,
    harbour_walk: Option<harbour_check::Walk>,
    veyn_walk: bool,
}

/// Where the player starts: the shared market, the road, or where a saved character stood.
fn place_start(
    character: &Option<CharacterSave>,
    map_id: &String,
    joining: bool,
    starts: &Starts,
    spots: &Arc<solvane_game::gate::Land>,
    start: &mut solvane_areas::data::Start,
    area: &Arc<solvane_areas::Area>,
    continent: &Arc<Continent>,
    start_floor: &mut Option<f32>,
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    rules: &'static Rules,
) -> EngineResult<StartPlace> {
    // A new character begins in the shared market (starts.json); a saved
    // one stands where it was, and SOLVANE_START and SOLVANE_WILD put the
    // start elsewhere for development. (A guest arrives in the host's world.)
    let new_here = character.as_ref().is_some_and(|c| {
        let here = map_id.as_str();
        !c.place.as_ref().is_some_and(|p| p.map == here)
    });
    let mut start_pitch = -9.;
    if new_here
        && !joining
        && setting("SOLVANE_START").is_none()
        && setting("SOLVANE_WILD").is_none()
    {
        let people = &character.as_ref().expect("new_here").people;
        let home = starts.of(people).map_err(bad)?;
        // (Plans the town: behind the loading screen.)
        let end = spots.start(home).map_err(|e| {
            bad(format!(
                "starts.json: the start of the people {people}: {e}"
            ))
        })?;
        start.at = [end.at[0], end.at[2]];
        start.yaw_deg = end.yaw_deg;
        if home
            .spot
            .as_deref()
            .is_some_and(solvane_areas::destinations::Spot::raised)
        {
            *start_floor = Some(end.at[1]);
        }
        if home.spot.as_deref() == Some("gate") {
            start_pitch = -1.;
        }
        solvane_game::gnote!(
            "solvane: a new {people} begins in {}",
            home.place.as_deref().unwrap_or("the world")
        );
    }
    // Stand on the middle of the road, if the start is by one.
    if let Some((d, w, q)) = area.road(start.at[0], start.at[1]) {
        if d < w && continent.patch_at(start.at[0], start.at[1]).is_some() {
            start.at = q;
        }
    }
    let hollow_walk = (setting("SOLVANE_DEMO").as_deref() == Some("hollow"))
        .then(|| hollow_check::Walk::new(&continent))
        .transpose()?;
    if let Some(walk) = &hollow_walk {
        start.at = [walk.from.x, walk.from.z];
        start.yaw_deg = walk.yaw;
        *start_floor = None;
    }
    let harbour_walk = (setting("SOLVANE_DEMO").as_deref() == Some("harbour"))
        .then(|| harbour_check::Walk::new(&map_towns))
        .transpose()?;
    if let Some(walk) = &harbour_walk {
        (start.at, start.yaw_deg) = walk.start();
        *start_floor = None;
    }
    let veyn_walk = setting("SOLVANE_DEMO").as_deref() == Some("veyn");
    let keep_walk = (veyn_walk || setting("SOLVANE_DEMO").as_deref() == Some("keep"))
        .then(|| keep_check::Walk::new(&continent))
        .transpose()?;
    if let Some(walk) = &keep_walk {
        start.at = walk.start();
        start.yaw_deg = walk.yaw();
        *start_floor = None;
    }
    startup_mark("start spot");
    let feet0 = Vec3::new(
        start.at[0],
        start_floor.unwrap_or_else(|| continent.height(start.at[0], start.at[1])) + 0.05,
        start.at[1],
    );
    // A saved character stands where it was (on this map), else at the start.
    let saves = SaveDir::new(default_save_root(), rules);
    let world_save = match &character {
        Some(_) if !joining => saves
            .load_world(front::WORLD, version())
            .map_err(bad)?
            .unwrap_or_else(|| WorldSave::new(front::WORLD, version(), now_s())),
        _ => WorldSave::new(front::WORLD, version(), now_s()),
    };
    let mut feet0 = feet0;
    if let Some(p) = character
        .as_ref()
        .and_then(|c| c.place.as_ref())
        .filter(|p| p.map == *map_id)
    {
        // (In a dungeon: on its floor, not on the hill above.)
        feet0 = Vec3::new(p.feet[0], map_towns.restore_floor(p.feet) + 0.05, p.feet[2]);
        start.yaw_deg = p.yaw_deg;
    }
    let feet0 = Vec3::from_array(map_towns.safe_arrival(feet0.to_array()));
    Ok(StartPlace {
        feet0,
        saves,
        world_save,
        hollow_walk,
        keep_walk,
        start_pitch,
        harbour_walk,
        veyn_walk,
    })
}

/// What `prepare_character` hands on to the rest of the setup.
struct CharacterPrep {
    who: PlayerId,
    base: Option<Base>,
    played_s: f64,
    clock_s: f64,
    drawn_scale: f32,
    face_weights: Vec<(String, f32)>,
    front_check: u32,
    height_m: f32,
    menu_skin: UiSkin,
    paused: bool,
    saved_at: Option<f32>,
    scale: f32,
    since_save: f32,
    towns: solvane_game::towns::NearTowns,
    towns_arrive: bool,
    writer: checkpoint::Writer,
    character: Option<CharacterSave>,
}

/// The player's character as it enters: gravestones, the bank, the GM switch, its look and size, the world's hour, saving.
#[allow(clippy::too_many_arguments)]
fn prepare_character(
    host: &mut Host,
    character: Option<CharacterSave>,
    joining: bool,
    feet0: Vec3,
    start: &solvane_areas::data::Start,
    summon_demo: bool,
    summoning: &Option<pets::SummonDemo>,
    sweep_kit: Option<solvane_game::host::Kit>,
    veil_demo: bool,
    spell_demo: bool,
    portal_demo: bool,
    gate_demo: bool,
    bars_demo: bool,
    items_demo: bool,
    rules: &'static Rules,
    saves: &SaveDir,
    world_save: &WorldSave,
    camp_shot: &Option<(Vec2, Vec3, String)>,
    hollow_walk: &Option<hollow_check::Walk>,
    keep_walk: &Option<keep_check::Walk>,
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    continent: &Arc<Continent>,
    hour: f32,
    overland: &mut Option<solvane_game::host::overland::OverlandStreamer>,
) -> EngineResult<CharacterPrep> {
    // Gravestones remember whose world they stand in (host_death.rs).
    host.set_world(format!(
        "{}@{}",
        front::WORLD,
        character.as_ref().map_or("Lorenzo", |c| c.name.as_str())
    ));
    let who = match &character {
        // A guest's player arrives with the host's world.
        _ if joining => PlayerId(0),
        Some(c) => host
            .join_saved(c, feet0.to_array(), start.yaw_deg)
            .map_err(bad)?,
        None if summon_demo => host
            .join_as(
                "Lorenzo",
                summoning.as_ref().expect("summon demo").kit.clone(),
                feet0.to_array(),
                start.yaw_deg,
            )
            .map_err(bad)?,
        None if sweep_kit.is_some() => host
            .join_as(
                "Tester",
                sweep_kit.clone().expect("ability sweep"),
                feet0.to_array(),
                start.yaw_deg,
            )
            .map_err(bad)?,
        None if veil_demo => host
            .join_as(
                "Lorenzo",
                solvane_game::host::Kit::new(
                    solvane_game::veil_check::CLASS,
                    "human",
                    solvane_game::veil_check::LEVEL,
                ),
                feet0.to_array(),
                start.yaw_deg,
            )
            .map_err(bad)?,
        None if spell_demo => host
            .join_as(
                "Lorenzo",
                solvane_game::host::Kit::new("enchanter", "elf", 1),
                feet0.to_array(),
                start.yaw_deg,
            )
            .map_err(bad)?,
        None if portal_demo && !gate_demo => {
            let mut kit = solvane_game::host::Kit::new("wizard", "human", 40);
            kit.attuned.insert(PORTAL_DEMO_TO.to_string());
            host.join_as("Lorenzo", kit, feet0.to_array(), start.yaw_deg)
                .map_err(bad)?
        }
        // The bars demo: a level 60 paladin, with more abilities than one bar holds.
        None if bars_demo => {
            let kit = solvane_game::host::Kit::new("paladin", "human", 60);
            host.join_as("Lorenzo", kit, feet0.to_array(), start.yaw_deg)
                .map_err(bad)?
        }
        None => host.join("Lorenzo", feet0.to_array(), start.yaw_deg),
    };
    // The items demo carries a bag found on a body, so its screen shows a bag
    // window open beside the satchel.
    if items_demo && !joining {
        let level = host.player(who).map_or(1, |p| p.kit.level);
        let bag = rules
            .loot_bag(solvane_rules::data::Rarity::Rare, level)
            .map_err(|e| bad(e.0))?;
        host.grant_bag(who, bag);
    }
    // This machine's Heirloom Chest, for its own player only (host_bank.rs).
    if character.is_some() && !joining {
        host.set_heirloom(who, saves.load_heirloom().map_err(|e| bad(e.0))?);
    }
    if character.is_some() && !joining {
        let laid = host.restore_world(&world_save);
        // Where stars came down is part of the land before any of it is made.
        solvane_game::events::lay_craters(continent, host)?;
        solvane_game::gnote!(
            "solvane: world {} restored ({laid} mobs still dead)",
            world_save.name
        );
    }
    if let Some(ov) = overland.as_mut() {
        let added = ov.fill_around(host, &[feet0.to_array()]).map_err(bad)?;
        solvane_game::gnote!(
            "solvane: population bubble filled around start ({} cells, {added} camps)",
            ov.loaded_cells()
        );
    }
    // SOLVANE_GM=1: the GM switch is on from the start (the cheat menu,
    // Ctrl+Shift+F12, has it too): the game master's powers (data/gm.json) are on the bar.
    if !joining && (gate_demo || setting("SOLVANE_GM").is_some_and(|v| v != "0")) {
        host.apply_intent(who, Intent::Gm(true));
    }
    // A camp shot or a camera tour watches life go on: the waiting player goes
    // unnoticed (the cheat Aggro Off), so nothing near comes for it.
    let watching = camp_shot.is_some() || setting("SOLVANE_TOUR").is_some();
    if !joining && (watching || hollow_walk.is_some() || keep_walk.is_some()) {
        host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(true)));
    }
    // The saved location can be far from the character's home. Start the
    // nearest town here, alongside rig baking. Guests wait for Welcome.
    let towns_arrive = setting("SOLVANE_TOWNS").as_deref() == Some("arrive");
    let mut towns = solvane_game::towns::NearTowns::new(map_towns.clone())
        .with_livestock(solvane_game::livestock::Livestock::load(&root())?)
        .with_cats(solvane_game::town_cats::TownCats::load(
            &root(),
            continent.clone(),
        )?);
    if !joining && !towns_arrive {
        towns.prepare_start(feet0)?;
    }
    // The character's look: its people's base, face sliders and height.
    let base = character
        .as_ref()
        .map(|c| Base::find(&root(), &c.people, c.look.body))
        .transpose()?;
    let scale = match (&character, &base) {
        (Some(c), Some(b)) => b.scale(&c.look),
        _ => 1.0,
    };
    let face_weights = match (&character, &base) {
        (Some(c), Some(b)) => solvane_game::character::face_weights(b, &c.look),
        _ => vec![],
    };
    let height_m = character.as_ref().map_or(1.8, |c| c.look.height_m);
    // The size the body is drawn at (a Racial Illusion's people may differ;
    // the walker keeps `scale`).
    let drawn_scale = scale;
    let character = character;
    let played_s = character.as_ref().map_or(0.0, |c| c.played_s);
    let mut clock_s = world_save.clock_s;
    // A new world (and SOLVANE_HOUR) starts at the region's hour; a saved one goes on.
    if clock_s <= 0.0 || setting("SOLVANE_HOUR").is_some() {
        clock_s = rules.world.world_s_at(0, hour as f64);
    }
    let writer = checkpoint::Writer::new(saves.clone()).map_err(bad)?;
    let since_save = 0.0f32;
    let saved_at: Option<f32> = None;
    let paused = false;
    let menu_skin = UiSkin::load(root().join("ui/skin.json"))?;
    let front_check = 0u32;
    Ok(CharacterPrep {
        who,
        base,
        played_s,
        clock_s,
        drawn_scale,
        face_weights,
        front_check,
        height_m,
        menu_skin,
        paused,
        saved_at,
        scale,
        since_save,
        towns,
        towns_arrive,
        writer,
        character,
    })
}

/// What `prepare_player_ui` hands on to the rest of the setup.
struct PlayerUi {
    book: ClipBook,
    rig: PlayerRig,
    combat_hud: CombatHud,
    kit: solvane_game::host::Kit,
    slot_ids: Vec<String>,
    items: solvane_game::items_look::ItemLooks,
    belt_lantern: solvane_game::lantern::BeltLantern,
    came_out: Option<Vec3>,
    cheat_gate: bool,
    cheat_stats: (f32, Vec<String>),
    cheat_ui: CheatUi,
    crossed: u32,
    crossed_at: Option<f32>,
    entered_at: Option<f32>,
    field_guide: solvane_game::field_guide::FieldGuide,
    gate_spells: BTreeSet<String>,
    grounded_after_crossing: f32,
    guest_aggro_off: bool,
    guest_god: bool,
    hinges: solvane_game::doors::Doors,
    humanoids: solvane_game::humanoids::Humanoids,
    mob_arms: solvane_game::mob_arms::MobArms,
    illusion_body: Option<solvane_game::illusion_body::IllusionBody>,
    illusion_menu: Option<String>,
    illusion_spells: BTreeSet<String>,
    in_hand: Option<Held>,
    inv_ui: InventoryUi,
    is_banker: Box<dyn Fn(&str) -> bool + Send>,
    library: solvane_game::library::Library,
    lights_ab: LightAb,
    my_hall: Option<&'static str>,
    my_unit: UnitId,
    on_from_door_m: f32,
    outfit_looks: Option<solvane_game::items_look::ItemLooks>,
    passage_duration: Option<f32>,
    portal_menu: Option<String>,
    portal_spells: BTreeSet<String>,
    portal_step: u32,
    service_ui: solvane_game::service_ui::ServiceUi,
    settings_from_bar: bool,
    trade_ui: solvane_game::trade_ui::TradeUi,
    wardrobe: Option<solvane_game::outfit::Wardrobe>,
    who: PlayerId,
    top_bar: TopBar,
    memory_log: memory_log::MemoryLog,
}

/// The abilities whose clips the player's body bakes: the whole kit, not
/// only what is learned now, so abilities that come with a later level find
/// their clips (and the GM's powers: any character can be made a game master).
fn rig_abilities(rules: &Rules, class: &str) -> EngineResult<Vec<solvane_rules::data::Ability>> {
    let mut abilities: Vec<_> = rules.class(class).map_err(bad)?.abilities.clone();
    abilities.extend(rules.gm.abilities.iter().cloned());
    // The ability sweep's tester takes up every class in turn: every class's
    // clips are baked, or casts after the first class play none (PC run, 0.674).
    if setting("SOLVANE_DEMO").as_deref() == Some("abilities") {
        for class in rules.classes.values() {
            for a in &class.abilities {
                if !abilities.iter().any(|b| b.id == a.id) {
                    abilities.push(a.clone());
                }
            }
        }
    }
    Ok(abilities)
}

/// The player's windows: spell pickers, the top bar, the Gate, the illusion body, items, trading.
fn prepare_player_ui(
    character: &Option<CharacterSave>,
    joining: bool,
    who: PlayerId,
    host: &Host,
    rules: &'static Rules,
    base: &Option<Base>,
    creature_models: &CreatureModels,
    humanoid_spec: solvane_game::humanoids::HumanoidSpec,
    quest_book: &Arc<QuestBook>,
) -> EngineResult<PlayerUi> {
    // SOLVANE_DEMO=menu: when this play's first frame ran (game time).
    let entered_at: Option<f32> = None;
    let (who, my_unit, kit, slot_ids) = match &character {
        // Known once the host's world is here.
        Some(c) if joining => (
            who,
            0,
            solvane_game::host::Kit::new(c.class.clone(), c.people.clone(), c.level),
            vec![],
        ),
        _ => {
            let p = host.player(who).ok_or_else(|| bad("no player"))?;
            let slots: Vec<String> = host
                .fight()
                .unit(p.unit)
                .sheet()
                .abilities
                .iter()
                .map(|a| a.id.clone())
                .collect();
            (who, p.unit, p.kit.clone(), slots)
        }
    };
    let my_hall = rules.hall_of(&kit.class).map(|(id, _)| id);
    // Portal spells ask where to go before they are cast.
    // (The GM gate is one: its places are the destinations ready to test.)
    let portal_spells: BTreeSet<String> = rules
        .class(&kit.class)
        .map_err(bad)?
        .abilities
        .iter()
        .chain(&rules.gm.abilities)
        .filter(|a| a.effects.portal.is_some())
        .map(|a| a.id.clone())
        .collect();
    let gate_spells: BTreeSet<String> = (rules.gm.abilities.iter())
        .filter(|a| {
            (a.effects.portal.as_ref())
                .is_some_and(|p| p.network == solvane_rules::data::TravelNetwork::Destinations)
        })
        .map(|a| a.id.clone())
        .collect();
    let portal_menu: Option<String> = None;
    // Illusion spells ask which people to look like before they are cast.
    let illusion_spells: BTreeSet<String> =
        (rules.class(&kit.class).map_err(bad)?.abilities.iter())
            .filter(|a| a.effects.illusion)
            .map(|a| a.id.clone())
            .collect();
    let illusion_menu: Option<String> = None;
    // The top bar: a button per window (top_bar.rs); its icons are checked here.
    let top_bar = TopBar::new(&root().join("ui"))?;
    // The cheat menu (Ctrl+Shift+F12, cheat_ui.rs): every testing power.
    let memory_log = memory_log::MemoryLog::default();
    let mut cheat_ui = CheatUi::new(std::path::PathBuf::from(HITCH_LOG));
    // Its Library: the named items, mobs and abilities, from the rules as loaded.
    let library = solvane_game::library::Library::build(rules);
    // SOLVANE_CHEAT_SHOT=player|world|logs: the menu open on that page (pictures).
    if let Some(page) = setting("SOLVANE_CHEAT_SHOT") {
        cheat_ui.show(&page).map_err(bad)?;
        cheat_ui.stats = true;
    }
    // The Gate picked in the cheat menu opens once the GM powers are on the bar.
    let cheat_gate = false;
    let cheat_stats: (f32, Vec<String>) = (-1.0, vec![]);
    // A co-op guest's own switches (its copy of the fight does not hear them back).
    let (guest_aggro_off, guest_god) = (false, false);
    // Settings opened from the top bar or its key go back to play when done
    // (from the game menu they go back to the menu).
    let settings_from_bar = false;
    let passage_duration = None;
    let (crossed, crossed_at, portal_step) = (0u32, None::<f32>, 0u32);
    let grounded_after_crossing = 0.0f32;
    // Where the player came out of the doorway, and how far it went on.
    let (came_out, on_from_door_m) = (None::<Vec3>, 0.0f32);
    let book = ClipBook::load(root().join("../data/looks/clips.json")).map_err(bad)?;
    let abilities = rig_abilities(rules, &kit.class)?;
    let arms = bodies::Arms::of(rules, &book, &kit.class)?;
    let rig: PlayerRig = bodies::player_rig_as(
        &root(),
        &book,
        &arms,
        &abilities,
        base.as_ref().zip(character.as_ref().map(|c| &c.look)),
    )?;
    solvane_game::gnote!(
        "solvane: player {} with {} combat clips baked in {:.1} s",
        rig.kind,
        rig.baked,
        rig.bake_s
    );
    // A Racial Illusion draws the body of another people (illusion_body.rs).
    let illusion_body = character.as_ref().map(|c| {
        solvane_game::illusion_body::IllusionBody::new(
            root(),
            book.clone(),
            arms,
            abilities.clone(),
            c.people.clone(),
            c.look.clone(),
        )
    });
    let field_guide = solvane_game::field_guide::FieldGuide::default();
    let mut combat_hud = CombatHud::load(
        &root().join("ui"),
        &creature_models.looks,
        rules.ui.target_debuffs.clone(),
    )?;
    let items = solvane_game::items_look::ItemLooks::load(root().join("../data/looks/items.json"))
        .map_err(bad)?;
    humanoid_spec.check(rules, &items).map_err(bad)?;
    let humanoids = solvane_game::humanoids::Humanoids::new(
        &root(),
        humanoid_spec,
        book.clone(),
        items.clone(),
        rules,
    );
    let mob_arms = solvane_game::mob_arms::MobArms::new(&root(), items.clone());
    let item_looks = Some(items.clone());
    combat_hud.index_icons(&items, rules);
    // Items (M2): weapons in hand from what is worn, the inventory screen and the loot window.
    let in_hand = item_looks.clone().map(|l| Held::new(&root(), l).local());
    let hinges = solvane_game::doors::Doors::new()?;
    let belt_lantern = solvane_game::lantern::BeltLantern::new()?;
    let lights_ab = light_ab()?;
    // Armour and clothes: the worn items as garments on the player (when the wardrobe export is there).
    let outfit_looks = item_looks.clone();
    let mut wardrobe = rig.wardrobe();
    // Start fitting from the restored inventory. sync rechecks the request
    // before applying it, including a change received while loading.
    if !joining {
        if let (Some(w), Some(inv)) = (wardrobe.as_mut(), host.inventory(who)) {
            w.begin(rules, &items, inv)?;
        }
    }
    let inv_ui = InventoryUi::new(&root().join("ui"), item_looks.clone(), rules)?;
    // Vendors' trading window (trade_ui.rs): the talk key by a vendor opens it.
    let trade_ui = solvane_game::trade_ui::TradeUi::new(&root().join("ui"), item_looks.clone())?;
    // Innkeepers' and grave-keepers' window (service_ui.rs): the talk key by them opens it.
    let service_ui = solvane_game::service_ui::ServiceUi::new(&root().join("ui"))?;
    let bank_book = quest_book.clone();
    let is_banker: Box<dyn Fn(&str) -> bool + Send> = Box::new(move |id: &str| {
        bank_book
            .person(id)
            .is_some_and(|p| p.serves.as_deref() == Some("banker"))
    });
    Ok(PlayerUi {
        book,
        rig,
        combat_hud,
        kit,
        slot_ids,
        items,
        belt_lantern,
        came_out,
        cheat_gate,
        cheat_stats,
        cheat_ui,
        crossed,
        crossed_at,
        entered_at,
        field_guide,
        gate_spells,
        grounded_after_crossing,
        guest_aggro_off,
        guest_god,
        hinges,
        humanoids,
        mob_arms,
        illusion_body,
        illusion_menu,
        illusion_spells,
        in_hand,
        inv_ui,
        is_banker,
        library,
        lights_ab,
        my_hall,
        my_unit,
        on_from_door_m,
        outfit_looks,
        passage_duration,
        portal_menu,
        portal_spells,
        portal_step,
        service_ui,
        settings_from_bar,
        trade_ui,
        wardrobe,
        who,
        top_bar,
        memory_log,
    })
}

/// What `prepare_map_and_bot` hands on to the rest of the setup.
struct MapAndBot {
    bot: FightBot,
    charting: Charting,
    click: solvane_game::pick::Click,
    clicks_right: usize,
    clicks_tried: usize,
    face: solvane_game::face::Face,
    face_shot: bool,
    hide_hud: bool,
    items_check: ItemsCheck,
    known: Vec<String>,
    landscape: bool,
    lens_on: bool,
    loot_click: LootClick,
    map_shot: Option<String>,
    map_ui: MapUi,
    numbers: Numbers,
    numbers_seen: usize,
    persona: solvane_rules::save::Persona,
    pocket_inspect: solvane_game::pockets::PocketInspectUi,
    pocket_world: Option<solvane_game::pockets::PocketWorld>,
    target_marks: Option<solvane_game::target_mark::TargetMarks>,
    target_marks_seen: usize,
}

/// The world map and minimap, damage numbers, the target sign, and the demo bot's walk.
fn prepare_map_and_bot(
    continent: &Arc<Continent>,
    pockets_plan: &Arc<solvane_areas::pockets::PocketPlan>,
    character: &Option<CharacterSave>,
    peril: solvane_game::world_map::Peril,
    gm_source: solvane_game::world_map::GmSource,
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    feet0: Vec3,
    rig: &PlayerRig,
    combat_hud: &mut CombatHud,
    kit: &solvane_game::host::Kit,
    rules: &'static Rules,
    demo_camp: &Option<[f32; 2]>,
    start: &solvane_areas::data::Start,
    area: &Arc<solvane_areas::Area>,
    camp_plans: &Arc<Vec<solvane_game::camps::CampPlan>>,
    host: &mut Host,
    demo: bool,
    joining: bool,
    slot_ids: &Vec<String>,
) -> EngineResult<MapAndBot> {
    // The world map (M) and the minimap: the land as far as the character
    // has charted it (systems/MAP.md). SOLVANE_MAP=open opens the map at
    // the start (shots), =<zoom> opens it that close (1..6).
    let mut charting = Charting::new(&continent.map, &root().join("../data")).map_err(bad)?;
    charting.add_places(solvane_game::pockets::pocket_map_places(&pockets_plan));
    charting.add_places(solvane_game::attractions::hollow_map_places(
        &continent.dungeons,
    ));
    if let Some(c) = &character {
        charting.load(&c.chart);
    }
    let pocket_world: Option<solvane_game::pockets::PocketWorld> = None;
    let pocket_inspect = solvane_game::pockets::PocketInspectUi::new(&root().join("ui"))?;
    let mut map_ui = MapUi::new(
        &root().join("../assets"),
        &continent.map.id,
        UiSkin::load(root().join("ui/skin.json"))?,
        peril,
        gm_source,
        &charting.places,
    )
    .map_err(bad)?;
    // Dungeons and pockets the minimap points to from beyond its rim.
    map_ui.attractions =
        solvane_game::attractions::Attractions::new(&continent.dungeons, &charting.places);
    // The towns' inns, smithies, temples and markets for the maps, found
    // on a thread of their own from the same plans the towns are drawn from.
    map_ui.uses = Some(solvane_game::town_uses::TownUses::start(
        map_towns.clone(),
        continent
            .map
            .places
            .iter()
            .map(|p| (p.id.clone(), p.at))
            .collect(),
        [feet0.x, feet0.z],
    ));
    let map_shot = setting("SOLVANE_MAP");
    let loot_click = LootClick::default();
    // Keep the saved disposition across wardrobe changes and racial illusions.
    let persona = character
        .as_ref()
        .map(|c| c.look.persona)
        .unwrap_or_default();
    let face = solvane_game::face::Face::new(character.as_ref().map_or(0, |c| c.look.face_seed));
    let lens_on = false;
    let items_check = ItemsCheck::default();
    let player_model = rig
        .file
        .strip_suffix(".glb")
        .filter(|_| character.is_none());
    combat_hud.set_player_portrait(player_model, &kit.race);
    // Damage and healing numbers rising from whoever was hit (data/ui.json:
    // on by default); SOLVANE_NUMBERS=off hides them, =on shows them.
    let feedback = &rules.ui.damage_feedback;
    let numbers = Numbers::new(
        &feedback.numbers,
        match setting("SOLVANE_NUMBERS").as_deref() {
            Some("off") => false,
            Some("on") => true,
            _ => feedback.floating_numbers == "on",
        },
    );
    let numbers_seen = 0usize;
    // The sign on the targeted unit: ring under its feet, chevron over its name.
    let target_marks: Option<solvane_game::target_mark::TargetMarks> = None;
    let target_marks_seen = 0usize;
    // A left click on a unit targets it (a held left button turns the camera).
    let click = pick::Click::default();
    let (clicks_tried, clicks_right) = (0usize, 0usize);
    // SOLVANE_SHOT=face: the camera on the player's face and no HUD, for painting portraits.
    let face_shot = setting("SOLVANE_SHOT").is_some_and(|v| v == "face");
    let landscape = setting("SOLVANE_SHOT").is_some_and(|v| v == "landscape");
    let hide_hud = face_shot || landscape;

    // The demo: walk from the start towards the lookout, pull its gnoll
    // with Flash of Dawn, fight it with auto-attack and Sun-Lance Smite,
    // heal when low.
    let camp = demo_camp.unwrap_or([start.at[0], start.at[1] + 60.0]);
    let (dx, dz) = (camp[0] - start.at[0], camp[1] - start.at[1]);
    let len = dx.hypot(dz).max(1.0);
    let stop = (len - 20.0).max(0.0);
    let stop_at = [start.at[0] + dx / len * stop, start.at[1] + dz / len * stop];
    // Around the field walls, not into them.
    let b = area.map.bounds;
    let paths = |radius| {
        let mut walk = WalkMap::from_area(&area, b, radius);
        solvane_game::camps::block(&mut walk, &camp_plans);
        solvane_game::pockets::block(&mut walk, &pockets_plan);
        walk
    };
    host.set_walk_map(Arc::new(paths(0.5)), Some(map_towns.clone()));
    // Only the scripted demo bot needs a second navigation grid and path.
    let route = if demo {
        paths(0.9)
            .path(start.at, stop_at, 400_000)
            .unwrap_or_else(|| vec![stop_at])
    } else {
        Vec::new()
    };
    let mut bot = FightBot::new(route, camp);
    // A guest's bar comes with the host's world: its class's abilities of its level meanwhile.
    let known: Vec<String> = if joining {
        rules
            .class(&kit.class)
            .map_err(bad)?
            .abilities
            .iter()
            .filter(|a| a.level <= kit.level)
            .map(|a| a.id.clone())
            .collect()
    } else {
        slot_ids.clone()
    };
    let has = |id: &str| known.iter().any(|s| s == id);
    bot.opener = has("flash_of_dawn").then(|| "flash_of_dawn".to_string());
    bot.strike = has("sun_lance_smite").then(|| "sun_lance_smite".to_string());
    bot.heals = ["hearth_light_mend_zeal", "hearth_light_mend"]
        .iter()
        .filter(|h| has(h))
        .map(|h| h.to_string())
        .collect();
    Ok(MapAndBot {
        bot,
        charting,
        click,
        clicks_right,
        clicks_tried,
        face,
        face_shot,
        hide_hud,
        items_check,
        known,
        landscape,
        lens_on,
        loot_click,
        map_shot,
        map_ui,
        numbers,
        numbers_seen,
        persona,
        pocket_inspect,
        pocket_world,
        target_marks,
        target_marks_seen,
    })
}

/// What `start_coop` hands on to the rest of the setup.
struct CoopStart {
    relay: net::Relay,
    make: Box<dyn Fn(&solvane_game::host::WorldSnap, PlayerId) -> Result<Host, String> + Send>,
}

/// Co-op (alpha M6): the relay, and how a host world is made for a guest.
fn start_coop(
    host: &Host,
    books: &Books,
    world_sites: &WorldSites,
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    area: &Arc<solvane_areas::Area>,
    continent: &Arc<Continent>,
    world_map: &Arc<solvane_areas::world::WorldMap>,
    sites: &Vec<solvane_areas::Site>,
    rules: &'static Rules,
) -> EngineResult<CoopStart> {
    // Co-op (alpha M6): the session, and for the co-op demos a peer in this process.
    let relay = net::Relay::new();
    let make: Box<dyn Fn(&solvane_game::host::WorldSnap, PlayerId) -> Result<Host, String> + Send> =
        Box::new({
            let map_nodes = host.travel_nodes().to_vec();
            let books = books.clone();
            let world_sites = world_sites.clone();
            let map_towns = map_towns.clone();
            let area = area.clone();
            let continent = continent.clone();
            let world_map = world_map.clone();
            let sites = sites.clone();
            move |snap: &solvane_game::host::WorldSnap, me: PlayerId| {
                Host::from_snapshot(
                    rules,
                    LandSpace {
                        area: area.clone(),
                        continent: Some(continent.clone()),
                    }
                    .with_towns(map_towns.clone()),
                    area.region_name(),
                    sites.clone(),
                    area.map.continent.clone(),
                    snap,
                    me,
                )
                .and_then(|mut h| {
                    // A guest quotes the same desks from local data. Only the host accepts payment.
                    h.set_travel_nodes(map_nodes.clone())?;
                    h.set_books(&books);
                    let mut h = h.with_world_map(world_map.clone());
                    world_sites.install(&mut h)?;
                    Ok(h)
                })
            }
        });
    Ok(CoopStart { relay, make })
}

/// What `prepare_party_and_hud` hands on to the rest of the setup.
struct PartyAndHud {
    /// The ability dialog and its training dojo (right-click an ability).
    ability_dialog: solvane_game::ability_dialog::AbilityDialog,
    dojo: solvane_game::dojo::Dojo,
    my_name: String,
    local_friend: Option<(CharacterSave, Host)>,
    continuing: Vec<CharacterSave>,
    bard_music: BardMusic,
    body: Option<EntityId>,
    cam: Cam,
    code_file: Option<String>,
    companion: bool,
    companion_ui: solvane_game::companion_ui::CompanionUi,
    controls: Controls,
    coop_code: Option<String>,
    friend_seen: (u32, u32),
    friends_joined: u32,
    headless: BTreeSet<EntityId>,
    hud_pick: Option<MenuPick>,
    mob_bodies: BTreeMap<UnitId, MobBody>,
    mob_gap_told: bool,
    mob_units: Vec<UnitId>,
    most_looking: usize,
    other_drawn: bool,
    others: Others,
    over: Option<String>,
    party_ui: solvane_game::party_ui::PartyUi,
    pet_ui: solvane_game::pet_ui::PetUi,
    rifts: Rifts,
    roster: companions::Roster,
    session_start_played_s: f64,
    shot_view: Option<(f32, f32)>,
    sounds: Sounds,
    spell_fx: SpellFx,
    spells: Option<spell_check::Review>,
    stage: Stage,
    tour: Vec<(Vec3, Vec3)>,
    ui_open: bool,
    options: Box<dyn Fn(&str) -> solvane_coop::HostOptions + Send>,
    pets: pets::Pets,
    soundtrack: Soundtrack,
}

/// The party (roster, companions, a local friend), the HUD's parts, other players' bodies, spell rifts, bards' songs and comparison cameras.
fn prepare_party_and_hud(
    character: &Option<CharacterSave>,
    rules: &'static Rules,
    in_process: bool,
    demo: bool,
    front_demo: bool,
    saves: &SaveDir,
    quest_book: &Arc<QuestBook>,
    folk: &mut Folk,
    world_dir: &std::path::PathBuf,
    coop_demo: bool,
    host: &mut Host,
    who: PlayerId,
    book: ClipBook,
    items: solvane_game::items_look::ItemLooks,
    spell_demo: bool,
    continent: &Arc<Continent>,
    start_pitch: f32,
    start: &solvane_areas::data::Start,
    played_s: f64,
    stand_in: &Box<dyn Fn() -> Host + Send>,
) -> EngineResult<PartyAndHud> {
    let my_name = character
        .as_ref()
        .map_or_else(|| "Lorenzo".to_string(), |c| c.name.clone());
    let options: Box<dyn Fn(&str) -> solvane_coop::HostOptions + Send> =
        Box::new(|name: &str| net::host_options(rules, version(), front::WORLD, name));
    // Prepare solo candidates on the loading worker. A temporary demo
    // guest must not also appear in the roster under the same name.
    let mut companion = in_process
        && !demo
        && !front_demo
        && setting("SOLVANE_COMPANION").is_some_and(|v| v.eq_ignore_ascii_case("bram"));
    let mut roster = match character
        .as_ref()
        .filter(|_| in_process && !demo && !front_demo)
    {
        Some(hero) => companions::Roster::load(
            rules,
            &saves,
            hero,
            &quest_book,
            &mut *folk,
            &world_dir,
            companion,
        )?,
        None => companions::Roster::default(),
    };
    let local_friend = if in_process && (coop_demo || companion) {
        let level = if coop_demo {
            10
        } else {
            host.player(who).expect("host").kit.level
        };
        Some((
            demo_character(rules, "Bram", "human", "warrior", level)?,
            stand_in(),
        ))
    } else {
        None
    };
    let continuing = if !companion && in_process && !demo && !front_demo {
        character
            .as_ref()
            .map(|hero| roster.resume(hero, rules.session.party.max_players))
            .unwrap_or_default()
    } else {
        vec![]
    };
    companion |= !continuing.is_empty();
    let party_ui = solvane_game::party_ui::PartyUi::default();
    let pet_ui = solvane_game::pet_ui::PetUi::default();
    let companion_ui = solvane_game::companion_ui::CompanionUi::default();
    // A choice made on the HUD that goes through the game menu's handling.
    let hud_pick: Option<MenuPick> = None;
    let code_file = setting("SOLVANE_COOP_CODE_FILE");
    // Other players' bodies.
    let dojo = solvane_game::dojo::Dojo::new(&root(), book.clone(), items.clone())?;
    let others = Others::new(&root(), book.clone(), items);
    let (friends_joined, coop_code) = (0u32, None::<String>);
    // What the in-process friend of the co-op demo saw: blows and kills.
    let friend_seen = (0u32, 0u32);
    let other_drawn = false;
    let over: Option<String> = None;

    let body: Option<EntityId> = None;
    let mob_units = Vec::new();
    let mob_bodies: BTreeMap<UnitId, MobBody> = BTreeMap::new();
    let pets = pets::Pets::load(&root().join("../data/looks/summons.json"))?;
    // Whether the first mob off the land was reported (verify runs).
    let mob_gap_told = false;
    // Bodies whose skeleton has no head joint (no look-at for them).
    let headless = BTreeSet::new();
    let most_looking = 0usize;
    let stage = Stage::default();
    let spell_fx =
        SpellFx::load(&root().join("../data/fx.json"), &root().join("assets/fx")).map_err(bad)?;
    let spells = spell_demo
        .then(|| spell_check::Review::load(&mut *host, who, &continent, &spell_fx))
        .transpose()?;
    // While a spell is cast, a rift at the caster shows its plane (data/planes.json).
    let rifts = Rifts::load(&root().join("../data/planes.json")).map_err(bad)?;
    // Every sound that is not music (systems/SOUNDS.md): the fight, steps, the HUD,
    // animals and the air of a place, from data/sounds.json. A book that names a
    // set, a family or a weapon it has no sound for stops the game here.
    let sounds = Sounds::load(&root())?;
    let wrong = (sounds.book()).problems(rules, Some(&solvane_game::sounds::sounds_dir(&root())));
    if !wrong.is_empty() {
        return Err(bad(format!("data/sounds.json:\n  {}", wrong.join("\n  "))));
    }
    let ui_open = false;
    // A bard who keeps songs up is heard: one improvised piece per bard (systems/MUSIC.md).
    let bard_music =
        BardMusic::load(&root().join("../data/music.json"), now_s() as u32).map_err(bad)?;
    // Recorded pieces play quietly under the game, by land, hour, town and fight
    // (systems/SOUNDTRACK.md); they make room for the bard.
    let soundtrack = Soundtrack::load(&root(), now_s()).map_err(bad)?;
    (soundtrack.rules())
        .check_world(&continent.map, &rules.world)
        .map_err(bad)?;
    let controls = Controls::default();
    let cam = Cam {
        orbit: 0.0,
        pitch: start_pitch,
        distance: 6.2,
        yaw: start.yaw_deg,
        indoors: 0.0,
        near_roof: false,
        grade_cover: 0.,
        saddle: 0.0,
        swim: 0.0,
        under: 0.0,
        wall: 0.0,
        surface: None,
    };
    // A series of world-space camera pairs for repeatable comparisons.
    // Parse once, before the world starts, and leave the normal player path intact.
    let mut tour = Vec::new();
    if let Some(raw) = setting("SOLVANE_TOUR") {
        for shot in raw.split(';') {
            let invalid = || {
                bad(format!(
                    "SOLVANE_TOUR={shot:?}: use eye x,y,z and focus x,y,z"
                ))
            };
            let coords: Vec<f32> = shot
                .split(',')
                .map(|x| x.trim().parse::<f32>())
                .collect::<Result<_, _>>()
                .map_err(|_| invalid())?;
            let [x, y, z, a, b, c] = coords[..] else {
                return Err(invalid());
            };
            if !coords.iter().all(|n| n.is_finite()) || (x - a).hypot(z - c) < 0.01 {
                return Err(invalid());
            }
            tour.push((Vec3::new(x, y, z), Vec3::new(a, b, c)));
        }
    }
    let session_start_played_s = played_s;
    let shot_view = match setting("SOLVANE_VIEW") {
        None => None,
        Some(v) => Some(
            v.split_once(',')
                .and_then(|(a, b)| {
                    Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?))
                })
                .ok_or_else(|| bad(format!("SOLVANE_VIEW={v:?}: use turn,pitch in degrees")))?,
        ),
    };
    Ok(PartyAndHud {
        ability_dialog: Default::default(),
        dojo,
        my_name,
        local_friend,
        continuing,
        bard_music,
        body,
        cam,
        code_file,
        companion,
        companion_ui,
        controls,
        coop_code,
        friend_seen,
        friends_joined,
        headless,
        hud_pick,
        mob_bodies,
        mob_gap_told,
        mob_units,
        most_looking,
        other_drawn,
        others,
        over,
        party_ui,
        pet_ui,
        rifts,
        roster,
        session_start_played_s,
        shot_view,
        sounds,
        spell_fx,
        spells,
        stage,
        tour,
        ui_open,
        options,
        pets,
        soundtrack,
    })
}

/// What `start_run_state` hands on to the rest of the setup.
struct RunState {
    arrival: solvane_game::arrival::Arrival,
    arrived: u32,
    art_ready: bool,
    camp_acts_seen: BTreeSet<&'static str>,
    camp_fires: Vec<Vec3>,
    casting: solvane_game::ability_pose::AbilityPose,
    cave_cursor: usize,
    cave_lamps: usize,
    cave_props: usize,
    clash_seen: bool,
    done_at: Option<f32>,
    drawn_yaw: f32,
    entry: Option<solvane_game::arrival::Entry>,
    fight_s: f32,
    fight_started: Option<f32>,
    first: bool,
    flinch_n: usize,
    ground_waits: u32,
    hits_seen: u32,
    hud_warm: bool,
    kills: u32,
    last_feet: Option<Vec3>,
    last_fight: bool,
    levels_gained: u32,
    load_budget: std::time::Duration,
    mob_states_seen: BTreeSet<String>,
    moved_m: f32,
    outdoor_shadows: Option<usize>,
    patrol_seen_at: Option<Vec2>,
    patrol_walk_frames: u32,
    patrol_walk_stalls: u32,
    pending_camps: Option<Option<BTreeMap<&'static str, Vec<engine::mesh::PreparedMesh>>>>,
    player_died: bool,
    player_kills: u32,
    prepared_caves: Option<solvane_game::dungeon::DressingBatch>,
    shot_cat: Option<(bool, usize)>,
    shot_herd: Option<(Option<String>, usize)>,
    shot_wild: Option<(Option<String>, usize)>,
    states_seen: BTreeSet<String>,
    steps: u32,
    swing_n: usize,
    towns_left: u32,
    towns_near_start: Option<u32>,
    was_airborne: bool,
    enter_text: String,
}

/// The run's own state from its first frame: shots of herds, cats and wild groups, counters the checks read, loading steps.
fn start_run_state(
    start: &solvane_areas::data::Start,
    character: &Option<CharacterSave>,
) -> EngineResult<RunState> {
    // SOLVANE_HERD=<n> or <stock>[:<n>] (sheep, swine:1, ...): a shot of a planted herd.
    let shot_herd = match setting("SOLVANE_HERD") {
        None => None,
        Some(v) => {
            let (stock, n) = match v.split_once(':') {
                Some((s, n)) => (Some(s.trim().to_string()), n.trim()),
                None if v.trim().parse::<usize>().is_ok() => (None, v.trim()),
                None => (Some(v.trim().to_string()), "0"),
            };
            let n = n
                .parse::<usize>()
                .map_err(|_| bad(format!("SOLVANE_HERD={v:?}: use <n> or <stock>[:<n>]")))?;
            Some((stock, n))
        }
    };
    // SOLVANE_CAT=<n> or perched[:n]: a shot of the n-th nearest town cat (of
    // those up on a barrel, bench or post), 2.4 m off and 1.1 m up.
    let shot_cat: Option<(bool, usize)> = match setting("SOLVANE_CAT") {
        None => None,
        Some(v) => {
            let t = v.trim();
            let (up, n) = match t.strip_prefix("perched") {
                Some("") => (true, "0"),
                Some(rest) => (true, rest.strip_prefix(':').unwrap_or("?")),
                None => (false, t),
            };
            let n = n
                .parse::<usize>()
                .map_err(|_| bad(format!("SOLVANE_CAT={v:?}: use <n> or perched[:n]")))?;
            Some((up, n))
        }
    };
    // SOLVANE_WILD=<n> or <kind>[:n]: a shot of a wild group (nearest first).
    let shot_wild: Option<(Option<String>, usize)> = match setting("SOLVANE_WILD") {
        None => None,
        Some(v) => {
            let (kind, n) = match v.split_once(':') {
                Some((k, n)) => (Some(k.to_string()), n),
                None if v.trim().parse::<usize>().is_ok() => (None, v.as_str()),
                None => (Some(v.clone()), "0"),
            };
            let n = n
                .trim()
                .parse::<usize>()
                .map_err(|_| bad(format!("SOLVANE_WILD={v:?}: use <kind>[:n] or a number")))?;
            Some((kind, n))
        }
    };
    let drawn_yaw = start.yaw_deg;
    // A body put down far away waits for the ground there (game/src/arrival.rs).
    let arrival = solvane_game::arrival::Arrival::default();
    let ground_waits = 0u32;
    let steps = 0u32;
    let (was_airborne, moved_m, last_feet) = (false, 0.0f32, None::<Vec3>);
    let states_seen = BTreeSet::new();
    let mob_states_seen = BTreeSet::new();
    let camp_acts_seen: BTreeSet<&'static str> = BTreeSet::new();
    // Frames a patrol's walker walked, and those it stood in mid-walk (each
    // restarts its walk clip: legs that jitter instead of a stride).
    let (patrol_walk_frames, patrol_walk_stalls) = (0u32, 0u32);
    // Where a patrol in front of the camera was first seen (it walks on).
    let patrol_seen_at: Option<Vec2> = None;
    let clash_seen = false;
    let camp_fires: Vec<Vec3> = vec![];
    let arrived = 0u32;
    let (swing_n, flinch_n, casting) = (
        0usize,
        0usize,
        solvane_game::ability_pose::AbilityPose::default(),
    );
    let (hits_seen, kills, player_died) = (0u32, 0u32, false);
    let player_kills = 0u32;
    let levels_gained = 0u32;
    let fight_started: Option<f32> = None;
    let fight_s = 0.0f32;
    let done_at: Option<f32> = None;
    let first = true;
    // In a fight last frame (the travel song is told before this frame's is known).
    let last_fight = false;
    let outdoor_shadows = None;
    // Loading, a step per frame under the loading view (loading.rs): the
    // land (LandLoader), then the ground around the start, then the view fades.
    let towns_near_start: Option<u32> = None;
    let pending_camps = None;
    let prepared_caves = None;
    let cave_cursor = 0;
    let (cave_lamps, cave_props) = (0, 0);
    let art_ready = false;
    let hud_warm = false;
    // Towns taken out of the world again while playing (everyone went far).
    let towns_left = 0u32;
    let entry = None;
    let enter_text = enter_text(character.as_ref().map_or("Lorenzo", |c| c.name.as_str()));
    // Work per frame while loading. The loading screen has its own thread,
    // so this only keeps the window answering (events, the progress bar);
    // verify runs (fixed 1/60 s frames, slow software GPU) take bigger steps.
    let load_budget =
        std::time::Duration::from_millis(if engine::env::verify_run() { 400 } else { 100 });
    Ok(RunState {
        arrival,
        arrived,
        art_ready,
        camp_acts_seen,
        camp_fires,
        casting,
        cave_cursor,
        cave_lamps,
        cave_props,
        clash_seen,
        done_at,
        drawn_yaw,
        entry,
        fight_s,
        fight_started,
        first,
        flinch_n,
        ground_waits,
        hits_seen,
        hud_warm,
        kills,
        last_feet,
        last_fight,
        levels_gained,
        load_budget,
        mob_states_seen,
        moved_m,
        outdoor_shadows,
        patrol_seen_at,
        patrol_walk_frames,
        patrol_walk_stalls,
        pending_camps,
        player_died,
        player_kills,
        prepared_caves,
        shot_cat,
        shot_herd,
        shot_wild,
        states_seen,
        steps,
        swing_n,
        towns_left,
        towns_near_start,
        was_airborne,
        enter_text,
    })
}

/// Where a portal goes: a glass panel with one button per place, and
/// Cancel. `Some(Some(i))`: place `i`; `Some(None)`: cancelled.
/// The peoples a Racial Illusion can show, in two columns: the pick, `Some(None)`
/// for cancel, `None` while open.
fn people_menu(
    frame: &Frame,
    skin: &UiSkin,
    now: f32,
    title: &str,
    peoples: &[&str],
) -> Option<Option<usize>> {
    use engine::egui::{pos2, vec2, Rect};
    let ui = frame.ui.skin(skin, now).design_height(900.0);
    let s = ui.size();
    let rows = peoples.len().div_ceil(2) as f32;
    let h = 150.0 + (rows + 1.0) * 62.0;
    let panel = Rect::from_center_size(pos2(s.x * 0.5, s.y * 0.45), vec2(560.0, h));
    let closed = ui
        .window(engine::ui_skin::Window::titled("people_menu", panel, title).no_close_button())
        .closed;
    let b = |col: f32, row: f32| {
        Rect::from_min_size(
            pos2(
                panel.min.x + 30.0 + col * 255.0,
                panel.min.y + 80.0 + row * 62.0,
            ),
            vec2(240.0, 48.0),
        )
    };
    let mut pick = None;
    for (i, name) in peoples.iter().enumerate() {
        let at = b((i % 2) as f32, (i / 2) as f32);
        if ui
            .button(("ppl", i), at, name, ButtonKind::Primary, true)
            .clicked
        {
            pick = Some(Some(i));
        }
    }
    let cancel = Rect::from_min_size(
        pos2(panel.center().x - 120.0, panel.min.y + 80.0 + rows * 62.0),
        vec2(240.0, 48.0),
    );
    if ui
        .button("ppl_cancel", cancel, "Cancel", ButtonKind::Normal, true)
        .clicked
        || closed
    {
        pick = Some(None);
    }
    pick
}

fn place_menu(
    frame: &Frame,
    skin: &UiSkin,
    now: f32,
    title: &str,
    places: &[&str],
) -> Option<Option<usize>> {
    use engine::egui::{pos2, vec2, Rect};
    let ui = frame.ui.skin(skin, now).design_height(900.0);
    let s = ui.size();
    let h = 150.0 + places.len() as f32 * 62.0;
    let panel = Rect::from_center_size(pos2(s.x * 0.5, s.y * 0.42), vec2(380.0, h));
    let closed = ui
        .window(engine::ui_skin::Window::titled("place_menu", panel, title).no_close_button())
        .closed;
    let b = |k: f32| {
        Rect::from_min_size(
            pos2(panel.min.x + 40.0, panel.min.y + 80.0 + k * 62.0),
            vec2(300.0, 48.0),
        )
    };
    let mut pick = None;
    for (i, name) in places.iter().enumerate() {
        if ui
            .button(("pm", i), b(i as f32), name, ButtonKind::Primary, true)
            .clicked
        {
            pick = Some(Some(i));
        }
    }
    if ui
        .button(
            "pm_cancel",
            b(places.len() as f32),
            "Cancel",
            ButtonKind::Normal,
            true,
        )
        .clicked
        || closed
    {
        pick = Some(None);
    }
    pick
}

/// What the game menu's buttons say.
enum MenuPick {
    Difficulty(solvane_rules::data::Challenge),
    Recruit,
    /// Part ways with one companion (its orders panel on the HUD).
    Part(String),
    /// Host a game: name the world and list it (opens its window).
    HostGame,
    /// Join game: the list of open games (opens its window).
    JoinGame,
    /// Leave the friend's game and play on at home.
    LeaveGame,
    /// Host under this name (picked in Host a game).
    Hosted(String),
    /// Join the game with this code (picked in Join game).
    Joined {
        code: String,
        name: String,
        direct: Vec<String>,
    },
    Resume,
    Manual,
    Settings,
    Save,
    ToMenu,
    Quit,
}

/// Automatic saves use the same path as the menu. A fight anywhere in the
/// world must never suppress a checkpoint. Close wins if both are due.
fn automatic_save(close: bool, elapsed: f32, interval: f32) -> Option<MenuPick> {
    if close {
        Some(MenuPick::Quit)
    } else if elapsed >= interval {
        Some(MenuPick::Save)
    } else {
        None
    }
}

#[test]
fn closing_always_requests_save_and_quit_even_between_checkpoints() {
    assert!(automatic_save(false, 59.9, 60.).is_none());
    assert!(matches!(
        automatic_save(false, 60., 60.),
        Some(MenuPick::Save)
    ));
    for elapsed in [0., 1., 60., 61.] {
        assert!(matches!(
            automatic_save(true, elapsed, 60.),
            Some(MenuPick::Quit)
        ));
    }
}

/// What the game menu offers for playing together.
enum CoopLine {
    /// Playing alone: Host a game and Join game.
    Free,
    /// Hosting (or travelling with companions): a line or two about it.
    Busy(Vec<String>),
    /// A guest in a friend's game: a line, and Leave game.
    Guest(String),
}

/// The game menu's co-op rows (`first`, `second`): Host a game and Join game
/// when alone, otherwise a line about the session (and Leave game for a guest).
/// `calm`: out of combat (joining and leaving a game wait for it, as saving does).
fn coop_rows(
    ui: &SkinUi,
    coop: &CoopLine,
    calm: bool,
    first: engine::egui::Rect,
    second: engine::egui::Rect,
) -> Option<MenuPick> {
    use engine::egui::Align2;
    let (lines, button): (&[String], _) = match coop {
        CoopLine::Free => (
            &[],
            vec![
                ("gm_host", first, "Host a game", MenuPick::HostGame, true),
                ("gm_join", second, "Join game", MenuPick::JoinGame, calm),
            ],
        ),
        CoopLine::Busy(lines) => (lines, vec![]),
        CoopLine::Guest(line) => (
            std::slice::from_ref(line),
            vec![("gm_leave", second, "Leave game", MenuPick::LeaveGame, calm)],
        ),
    };
    for (line, at) in lines.iter().zip([first, second]) {
        ui.label(at.center(), Align2::CENTER_CENTER, line, "body");
    }
    let mut pick = None;
    for (id, at, text, choice, enabled) in button {
        if ui.button(id, at, text, ButtonKind::Normal, enabled).clicked {
            pick = Some(choice);
        }
    }
    pick
}

/// What the game menu says about playing together this moment.
fn coop_line(
    session: &Session,
    companion: bool,
    host: &Host,
    game_server: &solvane_game::game_server::GameServer,
) -> CoopLine {
    let n = host.players().count();
    match session {
        Session::Solo => CoopLine::Free,
        Session::Hosting(_) if companion => {
            CoopLine::Busy(vec![format!("Local party  ·  {n} travelling")])
        }
        Session::Hosting(hs) => {
            let (name, most) = hs.listed();
            let state = match hs.code() {
                Some(_) => format!("Hosting  ·  {n} of {most} players"),
                None => "Opening your game...".to_string(),
            };
            CoopLine::Busy(vec![state, name.to_string()])
        }
        Session::Guest(_) | Session::Visiting(_) => {
            CoopLine::Guest("You are in a friend's game".to_string())
        }
        Session::Serving => {
            let state = match game_server.code() {
                Some(_) => format!("Hosting  ·  {n} of {} players", rules_max(host)),
                None => "Opening your game...".to_string(),
            };
            CoopLine::Busy(vec![
                state,
                game_server.listed_name().unwrap_or_default().to_string(),
            ])
        }
    }
}

/// The most players a world takes, host included.
fn rules_max(host: &Host) -> u32 {
    host.rules().session.party.max_players
}

/// The game menu (Escape): a narrow glass panel over the dimmed world.
/// `coop`: Host a game and Join game, or what the session is.
fn game_menu(
    frame: &Frame,
    skin: &UiSkin,
    now: f32,
    calm: bool,
    saved_at: Option<f32>,
    coop: &CoopLine,
    rules: &Rules,
    host: &Host,
) -> Option<MenuPick> {
    use engine::egui::{pos2, vec2, Align2, Rect};
    let ui = frame.ui.skin(skin, now).design_height(900.0);
    let s = ui.size();
    let panel = Rect::from_center_size(pos2(s.x * 0.5, s.y * 0.5), vec2(340.0, 780.0));
    // Escape or the close button resume, like the Resume button.
    let closed = ui
        .window(engine::ui_skin::Window::titled("game_menu", panel, "Paused (Esc)").modal())
        .closed;
    let b = |k: f32| {
        Rect::from_min_size(
            pos2(panel.min.x + 40.0, panel.min.y + 80.0 + k * 66.0),
            vec2(260.0, 50.0),
        )
    };
    let mut pick = None;
    if closed
        || ui
            .button("gm_resume", b(0.0), "Resume", ButtonKind::Primary, true)
            .clicked
    {
        pick = Some(MenuPick::Resume);
    }
    if ui
        .button("gm_settings", b(1.0), "Settings", ButtonKind::Normal, true)
        .clicked
    {
        pick = Some(MenuPick::Settings);
    }
    if ui
        .button(
            "gm_manual",
            b(2.0),
            "Player manual",
            ButtonKind::Normal,
            true,
        )
        .clicked
    {
        pick = Some(MenuPick::Manual);
    }
    if ui
        .button("gm_save", b(3.0), "Save", ButtonKind::Normal, calm)
        .clicked
    {
        pick = Some(MenuPick::Save);
    }
    if ui
        .button(
            "gm_menu",
            b(4.0),
            "Save and quit to menu",
            ButtonKind::Normal,
            true,
        )
        .clicked
    {
        pick = Some(MenuPick::ToMenu);
    }
    if ui
        .button(
            "gm_quit",
            b(5.0),
            "Save and quit game",
            ButtonKind::Danger,
            true,
        )
        .clicked
    {
        pick = Some(MenuPick::Quit);
    }
    if let Some(p) = coop_rows(&ui, coop, calm, b(6.0), b(7.0)) {
        pick = Some(p);
    }
    let lock = if host.is_mirror() {
        Some("The host chooses difficulty")
    } else if !calm {
        Some("Finish combat to change difficulty")
    } else {
        None
    };
    let current = host.fight().difficulty();
    let mode = front::difficulty_choice(
        &ui,
        rules,
        pos2(panel.center().x, panel.max.y - 105.),
        current,
        lock,
    );
    if mode != current {
        pick = Some(MenuPick::Difficulty(mode));
    }
    let when = match saved_at {
        Some(t) if now - t < 60.0 => "Saved just now".to_string(),
        Some(t) => format!("Saved {} min ago", ((now - t) / 60.0).round() as i64),
        None if calm => "Not saved yet this session".to_string(),
        None => "Can't save in a fight".to_string(),
    };
    ui.label(
        pos2(panel.center().x, panel.max.y - 30.0),
        Align2::CENTER_CENTER,
        &when,
        "caption",
    );
    pick
}

/// The nearest other living player within trading reach of `who`.
fn player_near(host: &solvane_game::host::Host, who: PlayerId) -> Option<PlayerId> {
    let me = host.player(who)?;
    if me.dead_since.is_some() {
        return None;
    }
    (host.players())
        .filter(|(id, p)| *id != who && p.dead_since.is_none())
        .map(|(id, p)| (flat::dist(p.feet, me.feet), id))
        .filter(|(d, _)| *d <= solvane_game::host::TRADE_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

#[cfg(test)]
use solvane_rules::test_rules;

/// The start check of 0.797 looked for the new clothes in the wrong folder,
/// and the game stopped before its window opened.
#[test]
fn everything_the_start_check_asks_for_is_in_the_checkout() {
    check_assets().unwrap();
}

/// Arnd (2026-12-21): two harpies of Harpy Ledges stood inside the tor.
/// Every perched mob of the world's camps stands on the top of the stone.
#[test]
#[ignore = "slow: builds the world and the rocks of every perch"]
fn every_perched_mob_stands_on_the_top_of_its_rock() {
    let Land {
        continent, camps, ..
    } = prepare_land(test_rules()).unwrap();
    let mut checked = 0;
    for camp in camps.iter().filter(|c| !c.perches.is_empty()) {
        for (i, m) in camp.mobs.iter().enumerate() {
            let ([x, z], _) = camp.home(i);
            let feet = m.perch_y.expect("a perch camp's mobs are perched");
            let top = solvane_game::habitat_pockets::rock_top(&continent, x, z).unwrap();
            if let Some(top) = top {
                assert!(
                    (top - feet).abs() < 0.05,
                    "{} mob {i} at ({x:.1}, {z:.1}): feet {feet:.2}, rock top {top:.2}",
                    camp.id
                );
                checked += 1;
            }
        }
    }
    eprintln!("{checked} perched mobs stand on their rocks");
    assert!(checked > 0);
}

/// Catch a bad authored patrol or generator offline, even if the calibration
/// character never visited its continent. Exercise the same worker as play.
#[test]
#[ignore = "slow: builds the world and grounds every encounter"]
fn all_population_sources_resolve_on_real_floors() {
    use solvane_game::host::{overland::OverlandStreamer, OpenGround};
    let rules = test_rules();
    let Land {
        continent,
        area,
        camps,
        overland_guidelines,
        encounters,
        looks,
        ..
    } = prepare_land(rules).unwrap();
    let towns = solvane_game::towns::MapTowns::new(continent.clone());
    let mut host = Host::new(rules, OpenGround, "Population survey", vec![]);
    let mut ids: Vec<_> = camps.iter().map(|c| c.id.clone()).collect();
    ids.extend(
        continent
            .dungeons
            .iter()
            .flat_map(|w| EncountersFile::room_pins(w))
            .map(|(id, _)| id),
    );
    let land = solvane_game::ambient::CritterLand {
        area,
        continent: continent.clone(),
    };
    let mut stream = OverlandStreamer::new(
        overland_guidelines,
        continent,
        Arc::new(land),
        looks,
        rules,
        move |x, z, y| towns.camp_floor(x, z, y),
    )
    .with_encounters(&mut host, camps, &encounters);
    assert_eq!(host.camps_active_count(), 0);
    assert_eq!(host.awake_mobs().len(), 0);
    stream.pin_shot(&mut host, &ids).unwrap();
    assert_eq!(host.camps_active_count(), ids.len());
    eprintln!(
        "checked {} population sources, {} live mobs",
        ids.len(),
        host.awake_mobs().len()
    );
}

#[test]
fn the_night_grade_holds_from_a_low_tunnel_into_a_tall_vault() -> EngineResult<()> {
    use solvane_game::look::GradeShift;
    use solvane_game::weather::WeatherState;
    let light = light_file()?;
    let region = light.region("suncoast_downs").unwrap();
    let mut world = World::new();
    world.set_physical_sky(Some(PhysicalSky::at_hour(0.)));
    world.set_eye_adaptation(Some(EyeAdaptation::default()));
    let mut cover = 1.;
    let mut sample = |near, rock| -> EngineResult<_> {
        let wx = WeatherState {
            under_rock: rock,
            ..Default::default()
        };
        cover = wx.grade_cover(cover, near, 1. / 60.);
        let shift = GradeShift::mix([
            (
                light.grade_shift.get("cinderwick_the_brass_quays"),
                1. - cover,
            ),
            (None, cover),
        ]);
        apply_grade(&mut world, region, cover, &shift)?;
        let grade = world.color_grade();
        Ok((
            grade.temperature,
            grade.exposure,
            world.eye_adaptation().unwrap().range_stops(),
        ))
    };
    let tunnel = sample(true, true)?;
    for near in [false, true, false, true] {
        for _ in 0..90 {
            assert_eq!(sample(near, true)?, tunnel);
        }
    }
    assert_eq!(sample(true, false)?, tunnel);
    let threshold = sample(false, false)?;
    let mut outdoors = threshold;
    for _ in 0..180 {
        outdoors = sample(false, false)?;
    }
    assert!(tunnel.0 > threshold.0 && threshold.0 > outdoors.0);
    assert!(tunnel.1 > threshold.1 && threshold.1 > outdoors.1);
    eprintln!("Night grade under cover {tunnel:?}, outdoors {outdoors:?}");
    Ok(())
}

#[test]
#[ignore = "slow: build Veridia, world life, host and town entrances"]
fn underways_host_installs_six_distinct_arrivals() -> EngineResult<()> {
    let rules = test_rules();
    let land = prepare_land(rules)?;
    let towns = Arc::new(solvane_game::towns::MapTowns::new(land.continent.clone()));
    let mut world = world_host(
        &towns,
        &land.continent,
        land.built,
        &land.area,
        rules,
        &land.veyn_rules,
        &land.thornwall_rules,
    )?;
    world_books(
        &mut world.host,
        &land.continent,
        rules,
        &root().join("../data/world/veridia"),
    )?;
    let book = world.host.quests().expect("installed quest book");
    assert!(book.quest("great_cheese_robbery").is_some());
    assert!(book.quest("escaped_apprentice").is_some());
    assert!(book.has_talk("tiz_flux"));
    assert!(book.has_talk("pax_bell") && book.has_talk("cora_cork"));
    let camps = land.encounters.sources("underways");
    assert!(camps
        .iter()
        .any(|c| c.id == solvane_game::encounters::UNDERWAYS_GUARD));
    for camp in &camps {
        assert!(land.camps.iter().any(|c| c.id == camp.id));
        for i in 0..camp.mobs.len() {
            let ([x, z], y) = camp.home(i);
            let floor = towns.camp_floor(x, z, y).map_err(bad)?;
            assert!((floor - y.unwrap()).abs() < 0.5, "{}", camp.id);
        }
    }
    let entries = world.host.town_entries();
    assert_eq!(entries.len(), 6);
    let travel = Arc::new(solvane_game::gate::Land::new(
        land.continent.clone(),
        towns.clone(),
        &land.encounters,
    ));
    let starts = opening_starts(&land.map_id)?;
    let hero = demo_character(rules, "Rill", "elf", "magician", 1)?;
    assert_eq!(
        start_town_hint(&land.map_id, &starts, Some(&hero), false).as_deref(),
        Some("cinderwick")
    );
    let mut start = land.area.map.start.clone().unwrap();
    let placed = place_start(
        &Some(hero),
        &land.map_id,
        false,
        &starts,
        &travel,
        &mut start,
        &land.area,
        &land.continent,
        &mut None,
        &towns,
        rules,
    )?;
    let homes = server_mode::homes(rules, &land.continent, &towns, &land.encounters, &starts)?;
    let market = Vec3::from_array(homes["goblin"].0);
    assert!(
        placed.feet0.distance(market) < 0.5,
        "solo elf {:?}, server goblin {market:?}",
        placed.feet0
    );
    for (feet, _) in homes.values() {
        assert_eq!(*feet, market.to_array());
        assert!(!entries.iter().any(|e| e.contains(feet[0], feet[2])));
    }
    let pins = solvane_game::attractions::hollow_map_places(&land.continent.dungeons);
    for e in entries {
        let end = travel.entrance(&e.pin, None).map_err(bad)?;
        assert!(!e.contains(end.at[0], end.at[2]));
        let ground = land.continent.height(end.at[0], end.at[2]);
        assert_eq!(
            end.at[1],
            if e.building.is_some() {
                e.at[1]
            } else {
                ground
            }
        );
        assert_eq!(pins.iter().filter(|p| p.id == e.pin).count(), 1);
        assert_eq!(
            land.continent.dungeon_at(e.at[0], e.at[2]).unwrap().id(),
            "underways"
        );
    }
    Ok(())
}
