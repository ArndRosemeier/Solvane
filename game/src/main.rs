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

mod companions;
mod harbour_check;
mod hollow_check;
mod keep_check;
mod memory_log;
mod pets;
mod spell_check;
use engine::prelude::*;
use engine::ui_skin::ButtonKind;
use solvane_areas::continent::Continent;
use solvane_areas::destinations::{Destinations, Starts};
use solvane_areas::Area;
use solvane_game::bard_music::{BardMusic, Heard};
use solvane_game::bodies::{self, Con, CreatureModels, PlayerRig};
use solvane_game::bot::{angle_diff, FightBot};
use solvane_game::character::Base;
use solvane_game::cheat_ui::{CheatPick, CheatUi, CheatView};
use solvane_game::clips::style_key;
use solvane_game::clips::ClipBook;
use solvane_game::combat_hud::{CombatHud, HudInput};
use solvane_game::coop::{self as net, GuestSide, HostSide, HubConfig, Notice};
use solvane_game::encounters::{CreatureLooks, EncountersFile};
use solvane_game::front::{self, Front, FrontOut, Open, Step};
use solvane_game::fx::{Bodies, Body, SpellFx, Stage, Timing, BOLT_MPS};
use solvane_game::gate::{Gate, GatePick};
use solvane_game::held::Held;
use solvane_game::host::{Event, Host, Motion, TICK_HZ};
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
use solvane_rules::fight::{Cause, FightEvent};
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
    let y = yaw_deg.to_radians();
    let (out, right) = (
        Vec3::new(y.sin(), 0.0, y.cos()),
        Vec3::new(y.cos(), 0.0, -y.sin()),
    );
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
    engine::env::text(name)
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
        if m.wild.is_none() || m.gone || bodies.units.contains_key(&m.unit) {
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

/// The unit a click at `cursor` lands on (pixels from the top left of a
/// `size` view, `ppp` pixels to an egui point): the body under it unless a
/// wall or a hill stands between, else the nameplate under it.
fn click_pick(
    world: &World,
    size: Vec2,
    ppp: f32,
    cursor: Vec2,
    targets: &[Pickable],
    bodies: &Bodies,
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
        || click_nameplate(world, size, ppp, cursor, targets, bodies, eye),
        |unit, at, allowance| {
            let own = bodies.get(unit).map(|b| b.entity);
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
    bodies: &Bodies,
    eye: Vec3,
) -> Option<Picked> {
    let plates: Vec<Plate> = targets
        .iter()
        .filter_map(|t| {
            let label = world.get::<Label>(bodies.get(t.unit)?.entity)?;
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

/// The fight keys (as bound in Settings): Tab targets the next foe, 1..8 (the bar shown)
/// use the abilities on the arc, the auto-attack key (` by default) toggles auto-attack,
/// Escape (when no window took it) clears the target.
fn combat_intents(
    input: &Input,
    escape_for_game: bool,
    bar: &[Option<String>],
    auto_attack: bool,
    keys: &Keys,
) -> (Vec<Intent>, Vec<bool>) {
    let mut out = vec![];
    if input.pressed(keys.get(Action::NextTarget)) {
        out.push(Intent::TabTarget);
    }
    // 1..8 by default (Settings, Controls): the slots of the bar shown.
    let abilities = keys.abilities();
    let mut held = vec![false; bar.len()];
    for (i, k) in abilities.iter().enumerate().take(bar.len()) {
        let Some(id) = &bar[i] else { continue };
        held[i] = input.down(*k);
        if input.pressed(*k) {
            out.push(Intent::UseAbility(id.clone()));
        }
    }
    let esc = escape_for_game;
    if input.pressed(keys.get(Action::AutoAttack)) {
        out.push(Intent::AutoAttack(!auto_attack));
    }
    if esc {
        out.push(Intent::Target(None));
    }
    (out, held)
}

/// When blows land, for the stage: swing clips and spell flight.
struct Blows<'a> {
    host: &'a Host,
    fx: &'a SpellFx,
    rifts: &'a Rifts,
    bodies: &'a Bodies,
    swing: BTreeMap<UnitId, f32>,
}

impl Timing for Blows<'_> {
    fn swing_hit_s(&self, unit: UnitId) -> f32 {
        self.swing.get(&unit).copied().unwrap_or(0.35)
    }

    fn ability_hit_s(&self, unit: UnitId, ability: &str, distance_m: f32) -> f32 {
        let a = self
            .host
            .fight()
            .unit(unit)
            .sheet()
            .abilities
            .iter()
            .find(|a| a.id == ability);
        let flight_m = a.map_or(distance_m, |a| {
            self.rifts.flight_distance(
                self.host.fight(),
                unit,
                a,
                distance_m,
                self.bodies.get(unit).map(|body| body.height_m),
            )
        });
        if let Some(s) = a.and_then(|a| self.fx.travel_s(self.host.fight(), unit, a, flight_m)) {
            return s.min(2.5);
        }
        match a {
            Some(a) if a.target == solvane_rules::data::TargetKind::Caster => 0.0,
            Some(a) if a.range > 6.0 || a.spell => (flight_m / BOLT_MPS).min(1.5),
            _ => self.swing_hit_s(unit),
        }
    }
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
    feet: Vec3,
    stride: MobStride,
    /// What a humanoid holds (weapon meshes on its hands).
    held: Vec<EntityId>,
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
        // In deep water: Space rises, C dives (the host uses it only afloat).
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
        let mut lift = 2.15;
        if let Some(s) = self.surface {
            lift += (s + SWIM_PIVOT_M - feet.y - lift) * self.swim;
            lift += (1.2 - lift) * self.under;
        }
        lift += (1.6 - lift) * self.wall;
        let pivot = feet + Vec3::Y * lift;
        // A roof overhead (a ceiling, a cave): come close.
        let roofed = world.cast_ray_ignoring(pivot, Vec3::Y, 9.0, me).is_some();
        let to = if roofed { 1.0 } else { 0.0 };
        self.indoors += (to - self.indoors) * (1.0 - (-dt * 4.0).exp());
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
        .filter(|_| std::env::var("SOLVANE_AIR").map_or(true, |v| v != "off"));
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
        .filter(|_| std::env::var("SOLVANE_CLOUDS").map_or(true, |v| v != "flat"));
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
/// Under a roof (`roofed` 0..1, the camera's) the night grade mostly gives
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
    Host,
    Join(String),
}

/// The co-op session in play (alpha M6, `coop.rs`).
enum Session {
    Solo,
    Hosting(Box<HostSide>),
    Guest(Box<GuestSide>),
}

impl Session {
    fn active(&self) -> bool {
        !matches!(self, Session::Solo)
    }

    fn guest(&self) -> bool {
        matches!(self, Session::Guest(_))
    }

    /// What this screen's player wants: applied by the host, or sent to it.
    fn act(&mut self, host: &mut Host, who: PlayerId, intent: Intent) {
        match self {
            Session::Guest(g) => g.act(host, intent),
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
/// session over), with a line to show there. The game then drops the play,
/// resets the world (`World::reset`) and opens the title room again, in this
/// same process.
#[derive(Clone, Default)]
struct ToMenu(Rc<RefCell<Option<Option<String>>>>);

impl ToMenu {
    fn ask(&self, notice: Option<String>) {
        *self.0.borrow_mut() = Some(notice);
    }

    fn take(&self) -> Option<Option<String>> {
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
                    face: Default::default(),
                    skin_tone: 0.0,
                    hair: String::new(),
                    beard: String::new(),
                    hair_colour: "#5a3c26".into(),
                    skin_colour: String::new(),
                    eye_colour: "#4a6b8a".into(),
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
    let mut garments: BTreeSet<String> = looks.armour.base_outfit.iter().cloned().collect();
    for w in looks.armour.weights.values() {
        garments.extend(w.slots.values().flatten().cloned());
    }
    let garments: Vec<String> = garments.into_iter().collect();
    let mut missing = solvane_game::character::missing_assets(&root(), &garments, clips_on());
    missing.extend(solvane_game::livestock::missing_files(&root()));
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

/// A town was drawn: its folk follow (an error if the town has no plan).
fn folk_come(
    folk: &mut Folk,
    towns: &solvane_game::towns::NearTowns,
    id: &str,
) -> EngineResult<()> {
    let planned = towns
        .planned_of(id)
        .ok_or_else(|| bad(format!("the town {id} was drawn without a plan")))?;
    folk.town_drawn(id, planned).map_err(bad)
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
        active: Vec::new(),
        named: Vec::new(),
        starter: false,
        window: None,
        watch: Some(TownWatch {
            centre: [w.centre[0] as f32, w.centre[1] as f32],
            radius: w.radius as f32,
        }),
        perches: Vec::new(),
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
        // (Engine prints these only for a frame that hitched.)
        if ms >= 0.5 {
            world.hitch_span(name, ms, "");
        }
    }
}

/// Humanoid camps this near a player are dressed ahead of waking (m).
const HUMANOID_PREPARE_M: f32 = 600.0;

/// Start-up timing before the world shows: each step of 50 ms or more goes
/// to stderr with its time, so a slow start names its cause.
fn startup_mark(step: &str) {
    use std::sync::Mutex;
    use std::time::Instant;
    static LAST: Mutex<Option<(Instant, Instant)>> = Mutex::new(None);
    let now = Instant::now();
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let (first, prev) = last.unwrap_or((now, now));
    let ms = (now - prev).as_secs_f64() * 1000.0;
    if ms >= 50.0 {
        eprintln!(
            "solvane: start-up {step} {ms:.0} ms (at {:.1} s)",
            (now - first).as_secs_f64()
        );
    }
    *last = Some((first, now));
}

fn main() -> EngineResult<()> {
    startup_mark("begin");
    // The rules live as long as the game (the fight borrows them).
    let rules: &'static Rules =
        Box::leak(Box::new(Rules::load(root().join("../data")).map_err(bad)?));
    check_assets()?;
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check-install")) {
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
        return Ok(());
    }
    startup_mark("rules and assets");
    // The player's settings (Settings screen; options.json beside the saves).
    // Test runs play on the defaults and keep nothing (SOLVANE_OPTIONS=<file>
    // gives them a file).
    let test_run = engine::env::verify_run() || setting("SOLVANE_DEMO").is_some();
    let prefs = Rc::new(RefCell::new(
        Prefs::load(options::path(&default_save_root(), test_run)).map_err(bad)?,
    ));
    if let Some(p) = prefs.borrow().path() {
        println!("solvane: settings in {}", p.display());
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
    let front_demo = matches!(demo.as_deref(), Some("front" | "menu"));
    // SOLVANE_DEMO=title: the title screen, a plate picked by key at 8 s and
    // New Character chosen at 12 s (verify shots of the opening and the way
    // out); SOLVANE_TITLE_PICK=continue shoots the shatter instead,
    // =settings opens the Settings screen over the room.
    let title_demo = demo.as_deref() == Some("title");
    let direct = (engine::env::verify_run() || demo.is_some()) && !front_demo && !title_demo;
    let mut front = if direct {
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
    // The title screen comes first whenever the front end does, except in
    // the scripted front end demo.
    let light = LightFile::load(&root().join("../data/looks/light.json")).map_err(bad)?;
    // The front end stands in an alcove of the title's room: the room lives
    // on behind it (in the scripted front end demo too).
    let mut in_front = front_demo;
    let mut title = match front.as_mut() {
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
                if setting("SOLVANE_TITLE_PICK").as_deref() != Some("none") {
                    t.script(vec![(8.0, None), (12.0, Some(pick))]);
                }
                t.cat_awake();
            }
            Some(t)
        }
        _ => None,
    };
    let mut play: Option<Play> = None;
    // The play asks for the menu here; `returning` is the way back.
    let to_menu = ToMenu::default();
    let mut returning: Option<Returning> = None;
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
    let coop = match setting("SOLVANE_COOP") {
        None => Coop::Solo,
        Some(v) if v == "host" => Coop::Host,
        Some(v) => match v.split_once(':') {
            Some(("join", code)) => Coop::Join(code.trim().to_string()),
            Some(("join-file", path)) => Coop::Join(wait_for_code(path)?),
            _ => {
                return Err(bad(format!(
                    "SOLVANE_COOP={v}: use host, join:<code> or join-file:<path>"
                )))
            }
        },
    };
    if let Some(name) = setting("SOLVANE_PLAY") {
        let saves = SaveDir::new(default_save_root(), rules);
        let c = saves
            .load_character(&solvane_rules::save::slug(&name), version())
            .map_err(bad)?;
        front = None;
        play = Some(start_play(
            rules,
            Some(c),
            false,
            coop.clone(),
            prefs.clone(),
            None,
            to_menu.clone(),
        )?);
    } else if direct {
        play = Some(start_play(
            rules,
            None,
            false,
            coop.clone(),
            prefs.clone(),
            None,
            to_menu.clone(),
        )?);
    }
    startup_mark("play");
    let mut entering: Option<(CharacterSave, Coop, u32)> = None;
    // The play of a character entering from the front end, made ready on a thread.
    let mut loading_play: Option<std::thread::JoinHandle<EngineResult<PlayPrep>>> = None;
    let mute = muted()?;
    // The front end has the theme; the world's own music takes over inside.
    let mut front_music = Soundtrack::load(&root(), now_s() ^ 0x5EED).map_err(bad)?;
    // The song of the way in (data/soundtrack.json `travel`): from the turn
    // to the passage through the loading, handed to the world, which ends it.
    let mut travel: Option<TravelSong> = None;
    // The longest the title room's passage took to draw (ms).
    let mut way_ms = 0.0f32;
    Engine::run_with_settings("Solvane", settings, move |world, frame| {
        if frame.first {
            // Test runs are silent (the front end and the world alike).
            world.audio_mut().set_muted(mute);
            if mute {
                println!("solvane: muted (a test run; SOLVANE_MUTE=0 to hear it)");
            }
            // Escape is the game's: it clears the target or opens the game menu.
            world.set_escape_quits(false);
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
        }
        // The player's display and graphics settings, and Ctrl+Enter's full screen kept.
        prefs.borrow_mut().keep_in_step(world)?;
        if let Some(p) = play.as_mut() {
            let r = p(world, frame);
            prefs.borrow().overlay(world, frame, &options_skin);
            r?;
            // Back to the menu, in this process: the play and everything it
            // holds go, the world starts afresh, and the title room and the
            // front end are made ready on a thread under the loading screen.
            if let Some(notice) = to_menu.take() {
                play = None;
                world.reset();
                world.check(
                    "the world is empty after the reset",
                    world.entity_count() == 0,
                );
                solvane_game::glog!(
                    "solvane: back to the menu (world reset {})",
                    world.generation()
                );
                world.show_loading(solvane_game::loading::screen(
                    &options_skin,
                    "Back to the hall...",
                ));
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
                returning = Some(Returning { load, notice });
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
            // The play being made ready on its thread: the loading view
            // shows and the travel song plays meanwhile.
            if let Some(load) = loading_play.take() {
                if let Some(t) = travel.as_mut() {
                    t.set_level(prefs.borrow().opts.sound.soundtrack);
                    t.update(world, true, false, frame.dt)?;
                }
                if !load.is_finished() {
                    loading_play = Some(load);
                    return Ok(());
                }
                let prep = load
                    .join()
                    .map_err(|_| bad("the thread that loads the play panicked"))??;
                play = Some(prep(prefs.clone(), travel.take(), to_menu.clone())?);
                plays += 1;
                world.report("plays_entered", plays);
                return Ok(());
            }
            let Some(f) = front.as_mut() else {
                return Ok(());
            };
            // Into the world: the loading screen goes up, the next frame starts
            // the thread that makes the play ready.
            if let Some((c, how, n)) = entering.as_mut() {
                // The travel song begins with the turn to the passage; the
                // theme fades under it.
                if travel.is_none() {
                    let level = prefs.borrow().opts.sound.soundtrack;
                    let t = TravelSong::begin(&root(), now_s() ^ 0x7A7E1, level).map_err(bad)?;
                    front_music.stop(world, t.theme_fade_s());
                    travel = Some(t);
                }
                if let Some(t) = travel.as_mut() {
                    t.set_level(prefs.borrow().opts.sound.soundtrack);
                    t.update(world, true, false, frame.dt)?;
                    world.report("music_travel", t.playing().map_or("over", |t| &t.id));
                }
                // First the title room's camera turns to the passage in its
                // wall and flies in; the loading view goes on from inside.
                if *n == 0 {
                    if let Some(t) = title.as_mut() {
                        t.dive(world, frame.time);
                        if !t.dive_frame(world, frame, &light)? {
                            return Ok(());
                        }
                    }
                }
                *n += 1;
                if *n == 1 {
                    let text = match how {
                        Coop::Join(code) => format!("{} joins the world {code}...", c.name),
                        _ => enter_text(&c.name),
                    };
                    f.show_loading(world, &text);
                }
                if *n >= 2 {
                    let (c, how) = (c.clone(), how.clone());
                    entering = None;
                    f.leave(world);
                    if let Some(mut t) = title.take() {
                        t.leave(world);
                        solvane_game::loading::forget_way();
                    }
                    front_music.stop(world, 4.0);
                    // Playing before this thread loads the world (the
                    // loading view and the sound have threads of their own).
                    if let Some(t) = travel.as_mut() {
                        t.wait_open(world)?;
                    }
                    startup_mark("title and front end");
                    // The play is made ready on a thread (seconds: the
                    // continent, the start town's plan, the creature models)
                    // while this one keeps the window answering under the
                    // loading view; it is finished here once ready.
                    let load = engine::parallel::spawn_background("play load", move || {
                        prepare_play(rules, Some(c), front_demo, how)
                    })
                    .map_err(|e| bad(format!("play load thread: {e}")))?;
                    loading_play = Some(load);
                }
                return Ok(());
            }
            if entering.is_none() {
                front_music.update(world, &soundtrack::Now::menu(), frame.dt)?;
            }
            if let Some(t) = title.as_mut() {
                if in_front {
                    t.ambient(world, frame, &light)?;
                } else {
                    // The front end's chamber is built (and its figure dressed)
                    // while the title shows, so the glide finds it ready.
                    f.prepare(world, frame.time)?;
                    // The Settings plate opens the Settings screen over the
                    // room; the plates wait under it.
                    let settings_open = prefs.borrow().ui.open;
                    t.set_listening(!settings_open);
                    let out = t.frame(world, frame, &light)?;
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
                                entering = Some((c, Coop::Solo, 0));
                                None
                            }
                            None => Some(Open::Create),
                        },
                        TitleOut::Characters => Some(Open::List),
                        TitleOut::Join => Some(Open::Join),
                        TitleOut::NewCharacter | TitleOut::Stay => Some(Open::Create),
                    };
                    match open {
                        // The room stays; the camera turns from the orrery to the dais.
                        Some(at) => {
                            f.open(at);
                            f.glide_from(world, frame.time);
                            in_front = true;
                        }
                        // Into the world: the room stays for the way in (the
                        // passage in its wall); Quit leaves it.
                        None => {
                            if out == TitleOut::Quit {
                                t.leave(world);
                                title = None;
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
                FrontOut::Play(c) => entering = Some((*c, Coop::Solo, 0)),
                FrontOut::Join(c, code) => entering = Some((*c, Coop::Join(code), 0)),
            }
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
        r
    })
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

/// The world with `character` in it (the default paladin when `None`).
/// `front_demo`: a scripted run checks the save and leaves.
/// The town a play is likely to start in, to plan it early: the place of
/// `SOLVANE_START`, or a new character's home town (`starts.json`). `None`
/// for a saved character (it stands where it was) and a guest.
fn start_town_hint(
    area: &Area,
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
    let here = area.map.continent.as_deref().unwrap_or("veridia");
    if c.place.as_ref().is_some_and(|p| p.map == here) {
        return None;
    }
    let starts = Starts::load(&root().join("../data"), &here.to_lowercase()).ok()?;
    starts.of(&c.people).ok()?.place.clone()
}

/// The play made ready off the main thread, finished on it with what only
/// the main thread holds (the player's settings, the travel song).
type PlayPrep =
    Box<dyn FnOnce(Rc<RefCell<Prefs>>, Option<TravelSong>, ToMenu) -> EngineResult<Play> + Send>;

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
    prepare_play(rules, character, front_demo, coop)?(prefs, travel, to_menu)
}

/// Everything the play reads and builds before its first frame: the
/// continent, the world's life, the start town's plan, the creature models,
/// the saves. Arnd (2026-12-07): no hitches; a character entering from the
/// front end makes it ready on a thread (`PlayLoad`), so the window keeps
/// answering for the seconds it takes (Valenport's plan alone takes 8 s on
/// the laptop, past Windows' 5 s "Not Responding").
fn prepare_play(
    rules: &'static Rules,
    character: Option<CharacterSave>,
    front_demo: bool,
    coop: Coop,
) -> EngineResult<PlayPrep> {
    // SOLVANE_DEMO=coop: a friend joins from this same process and fights
    // beside the bot; coop-guest: this screen is the guest of a host world
    // that runs in this process without a screen.
    let coop_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "coop");
    let guest_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "coop-guest");
    let faction_demo = setting("SOLVANE_DEMO").as_deref() == Some("factions");
    let forest_start =
        faction_demo && setting("SOLVANE_FACTION_RACE").is_some_and(|p| p != "human");
    let character = if guest_demo {
        Some(demo_character(rules, "Wren", "human", "paladin", 10)?)
    } else if faction_demo {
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
    let joining = matches!(coop, Coop::Join(_)) || guest_demo;
    let area = land::game_area()?;
    // The continent the patch is set into (world plan W1): the land beyond it.
    let continent_id = area
        .map
        .continent
        .as_deref()
        .unwrap_or("veridia")
        .to_lowercase();
    // The land the game plays on: the patch set into its continent, the
    // dungeons carved into it (data/dungeons: the Gnollcrag Warrens).
    let base_continent = land::game_continent(&root().join("../data"), area.clone(), 8.0)?;
    startup_mark("continent");
    let pockets_plan = Arc::new(
        solvane_areas::pockets::PocketPlan::load(
            &root().join("../data"),
            &continent_id,
            &base_continent,
        )
        .map_err(bad)?,
    );
    let mut looks =
        CreatureLooks::load(&root().join("../data/looks/creatures.json")).map_err(bad)?;
    // Humanoid mobs (bandits, raiders, patrols): MetaHuman people dressed
    // by faction and rank, registered as creature looks (humanoids.rs).
    let humanoid_spec =
        solvane_game::humanoids::HumanoidSpec::load(&root().join("../data")).map_err(bad)?;
    humanoid_spec.register(&mut looks);
    let encounters = EncountersFile::load(&root().join("../data/encounters.json")).map_err(bad)?;
    let mut camps = encounters
        .camps("suncoast_patch", rules, &looks)
        .map_err(bad)?;
    use solvane_game::dungeon::{keep, veyn};
    camps.extend(encounters.camps(keep::SITE, rules, &looks).map_err(bad)?);
    // Every dungeon's camps (encounters.json maps by dungeon id).
    for w in &base_continent.dungeons {
        camps.extend(encounters.dungeon_camps(w, rules, &looks).map_err(bad)?);
    }
    // The world's life (W4): plan habitat pockets and camps on the un-shaped
    // continent first, then compile HabitatPocketPlan + camp pads and attach
    // it so Host, travel nodes, camps, LandLoader, Ambient, and Wildlife all
    // share the exact same shaped Continent.
    let unshaped = Arc::new(base_continent.with_pockets(pockets_plan.clone()));
    let world_life = {
        let life_land = solvane_game::ambient::CritterLand {
            area: area.clone(),
            continent: unshaped.clone(),
        };
        solvane_game::life_camps::camps(&root().join("../data"), &life_land, rules, &looks)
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
    let continent = Arc::new(unshaped.with_habitat_pockets(habitat_plan.clone()));
    let veyn_plan = veyn::Plan::prepare(&continent)?;
    let veyn_rules = veyn_plan.rules();
    camps.extend(veyn_rules.patrol(&encounters, rules, &looks).map_err(bad)?);
    let mut veyn_plan = Some(veyn_plan);
    let mut cloister = None;
    // The map's towns (planned when first needed, drawn when the player comes
    // near). The start town is planned on a thread from here on, while the
    // creature models load: the start spot needs its plan, and planning a
    // city takes seconds (Valenport 8 s on the laptop).
    let map_towns = Arc::new(solvane_game::towns::MapTowns::new(continent.clone()));
    if let Some(id) = start_town_hint(&area, character.as_ref(), joining) {
        let towns = map_towns.clone();
        engine::parallel::spawn_background("start town plan", move || {
            towns.plan_of(&id);
        })
        .map_err(|e| bad(format!("start town plan thread: {e}")))?;
    }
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
    let keep_plan = keep::Plan::prepare(&continent)?;
    let keep_rules = keep_plan.rules();
    let mut keep_plan = Some(keep_plan);
    keep_rules.install(&mut host).map_err(bad)?;
    veyn_rules.install(&mut host).map_err(bad)?;
    let mut gatehouse = None;
    let delve_plan = solvane_game::dungeon::delves::DelveSetPlan::prepare(
        &continent,
        &root().join("assets/props"),
    )?;
    let delve_rules = delve_plan.rules();
    let mut delve_plan = Some(delve_plan);
    delve_rules.install(&mut host).map_err(bad)?;
    let mut delve_set = None;
    // Way-Spires and Star-Circles: the travel nodes the portal spells go to.
    let portal_looks =
        PortalLooks::load(&root().join("../data/looks/portals.json")).map_err(bad)?;
    host.set_travel_nodes(portals::travel_nodes(
        &continent.map,
        rules,
        &portal_looks,
        |x, z| continent.height(x, z),
    ));
    let mut doorways = Portals::load(portal_looks, &root().join("assets/fx"))?;
    // The dungeons' mouths: doorways that stand for good.
    for w in &continent.dungeons {
        for (near, far, size) in solvane_game::dungeon::gate_ends(w) {
            host.add_gate(near, far, size);
        }
    }
    // How each dungeon looks inside (data/looks/dungeons/<id>.json).
    let mut dungeon_looks = continent
        .dungeons
        .iter()
        .map(|w| {
            solvane_game::dungeon::DungeonLooks::for_warren(
                &root().join("../data/looks/dungeons"),
                w,
            )
        })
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
    let dungeon_looks = dungeon_looks;
    // ... and what stands in it: the prop models, made ready here.
    let mut dungeon_props = solvane_game::dungeon::DungeonProps::load_all(
        &dungeon_looks,
        &root().join("assets/props"),
    )?;
    // The wonders (data/wonders.json): jellies, veins, wisps, glow-worms,
    // built on a worker while the land loads, handed over behind the
    // loading screen with the dungeons (wonders.rs).
    let wonders_file =
        solvane_game::wonders::WondersFile::load(&root().join("../data")).map_err(bad)?;
    let wonders_job = {
        let file = wonders_file.clone();
        let built = keep_rules.clone();
        let warrens = continent.dungeons.clone();
        let props_dir = root().join("assets/props");
        engine::parallel::spawn_background("wonders", move || {
            solvane_game::wonders::prepare_with_props(&file, &warrens, Some(&props_dir))?
                .with_built_site(&file, &built)
        })
        .map_err(|e| bad(format!("wonders thread: {e}")))?
    };
    let mut wonders_job = Some(wonders_job);
    let mut wonders: Option<solvane_game::wonders::Wonders> = None;
    let portal_stone = Stone::load(&land::textures_dir())?;
    let creatures: Vec<String> = camps
        .iter()
        .flat_map(|c| c.mobs.iter().map(|m| m.creature.clone()))
        .filter(|c| !humanoid_spec.has(c))
        .collect();
    let demo_camp = camps.iter().find(|c| c.id == DEMO_CAMP).map(|c| c.at);
    // The in-process host of the guest demo gets the same camps.
    // (With SOLVANE_COOP the demos use the real server and another process.)
    let in_process = matches!(coop, Coop::Solo);
    let demo_host_camps = (guest_demo && in_process).then(|| camps.clone());
    let camp_sites: Vec<(String, [f32; 2])> = camps.iter().map(|c| (c.id.clone(), c.at)).collect();
    // Camps that are places (fire, lean-tos, tents, watch posts): planned on the
    // shaped land here, built in the world once LandLoader finishes.
    let camp_plans = Arc::new(solvane_game::camps::plans(&camps, |x, z| {
        continent.height(x, z)
    }));
    // Solo and guest hosts store the same supported home for respawns.
    let camp_ground = {
        let towns = map_towns.clone();
        move |x, z, y| towns.camp_floor(x, z, y)
    };
    if !joining {
        solvane_game::camps::spawn(
            &mut host,
            camps,
            &looks,
            |x, z| continent.height(x, z),
            &camp_ground,
        )
        .map_err(bad)?;
    }
    // The party can change classes by joining. Share existing creature rigs
    // and prepare them during loading, never on a summon frame.
    let mut visible_creatures = creatures.clone();
    visible_creatures.extend(rules.mobs.pets.iter().map(|p| p.id.clone()));
    let mut creature_models = CreatureModels::load(
        &root().join("assets/creatures"),
        &root().join("../assets"),
        looks,
        &visible_creatures,
    )?;
    startup_mark("creature models");
    // Sleeping groups out to 700 m as cheap far bodies (meshes simplified
    // on their own thread, handed over one a frame).
    let mut far_life =
        solvane_game::far_life::FarLife::start(&creature_models, &creatures).map_err(bad)?;
    // Butterflies, songbirds, midges, fireflies and moths round the player.
    let mut ambient =
        solvane_game::ambient::Ambient::new(area.clone(), continent.clone(), 0x0501_7A2E)?;
    // Deer, boar, foxes, rabbits and pheasants in the open land (data/wildlife.json).
    let mut wildlife = solvane_game::wildlife::Wildlife::load(
        &root(),
        area.clone(),
        continent.clone(),
        0x3117_D11F,
    )?;
    wildlife.check(rules)?;
    // The front-end demo plays no bot: it only enters, saves and loads back.
    let demo =
        !front_demo && setting("SOLVANE_DEMO").map_or_else(engine::env::verify_run, |v| v != "0");
    let pet_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "pet");
    let spell_demo = setting("SOLVANE_DEMO").as_deref() == Some("spells");
    let summon_demo = pet_demo || setting("SOLVANE_DEMO").is_some_and(|v| v == "summon");
    let mut summoning = summon_demo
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
    let demo_to = if gate_demo {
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
    let portal_demo = portal_demo || gate_demo;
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
    let portal_from_behind = setting("SOLVANE_PORTAL_SIDE").is_some_and(|v| v == "back");
    // SOLVANE_DEMO=inn with SOLVANE_START=<town>:inn (or another open
    // house): walk in through the door, no fight.
    let inn_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "inn");
    let mut inn_step = 0u8;
    let mut inn_elapsed = 0.0;
    // SOLVANE_DEMO=quests: before a quest giver, hail, take the quest, the journal (quest_check.rs).
    let quest_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "quests");
    // SOLVANE_DEMO=watch (with SOLVANE_START=<town>): before the first guard
    // of the town's watch as soon as the watch stands (a look at the guards).
    let watch_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "watch");
    let mut watch_stood: Option<f32> = None;
    let mut faction_opened = false;
    let mut walk_step = 0;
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
    let mut land_gap_told = false;
    // SOLVANE_DEMO=augments: the augment book opens, Searing goes on the
    // first ability, the old-and-new page, then the timed change (augment_ui.rs).
    let aug_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "augments");
    let mut aug_demo_from: Option<f32> = None;
    let mut aug_demo_set = false;
    // SOLVANE_DEMO=bars: the action bars window opens, the last ability is
    // dragged onto bar I's last slot, bar II is shown, it closes (bar_ui.rs).
    let bars_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "bars");
    let mut bars_demo_from: Option<f32> = None;
    let mut quest_check = solvane_game::quest_check::QuestCheck::default();
    // SOLVANE_DEMO=trade: before a vendor, open the wares, buy, sell, buy back (trade_check.rs).
    let trade_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "trade");
    let mut trade_check = solvane_game::trade_check::TradeCheck::default();
    // SOLVANE_DEMO=services: innkeeper, grave-keeper, banker, hall master (services_check.rs).
    let services_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "services");
    let mut services_check = solvane_game::services_check::ServicesCheck::default();
    // SOLVANE_DEMO=tree or fence: walk at the nearest trunk or fence (solids_check.rs).
    // Times the player was found inside a solid and put beside it.
    let mut stepped_out = 0u32;
    let mut solids_check =
        solvane_game::solids_check::SolidsCheck::from_setting(setting("SOLVANE_DEMO").as_deref());
    let solids_demo = solids_check.is_some();
    // SOLVANE_DEMO=death: fall, release, walk back to the stone (death_check.rs).
    let mut death_check =
        solvane_game::death_check::DeathCheck::from_setting(setting("SOLVANE_DEMO").as_deref());
    let death_demo = death_check.is_some();
    // SOLVANE_DEMO=recovery: low pools, stand, then sit (recovery_check.rs).
    let mut recovery_check = solvane_game::recovery_check::RecoveryCheck::from_setting(
        setting("SOLVANE_DEMO").as_deref(),
    );
    let recovery_demo = recovery_check.is_some();
    // SOLVANE_DEMO=swim: walk into deep water, swim, dive, come back (swim_check.rs).
    let mut swim_check =
        solvane_game::swim_check::SwimCheck::from_setting(setting("SOLVANE_DEMO").as_deref());
    let swim_demo = swim_check.is_some();
    // SOLVANE_DEMO=climb: walk into the nearest tall wall, climb, come down (climb_check.rs).
    let mut climb_check =
        solvane_game::climb_check::ClimbCheck::from_setting(setting("SOLVANE_DEMO").as_deref());
    let climb_demo = climb_check.is_some();
    let mut hud_check = solvane_game::hud_check::HudCheck::default();
    let mut hud_ms = 0.0f32;
    if items_demo {
        // A loot seed whose first kill drops a rare mace: the weapon in the
        // hand changes when it is worn (the hunt goes on if it does not).
        host.set_loot_seed(88);
    }
    // SOLVANE_XP_RATE=50: every XP gain times 50, to see level-ups quickly
    // (a test knob; the curve in progression.json is the game).
    if let Some(r) = setting("SOLVANE_XP_RATE").and_then(|r| r.parse::<f32>().ok()) {
        host.set_xp_rate(r);
    }
    let light = LightFile::load(&root().join("../data/looks/light.json")).map_err(bad)?;
    let moons = light.moons.clone();
    let region_airs = light.air.clone();
    let region_waters = light.water.clone();
    let region_grades = light.grade_shift.clone();
    let region_mists = light.mist.clone();
    let mut region_mist = solvane_game::look::MistFollow::default();
    let mut glade_fog = solvane_game::habitat_pockets::GladeFogFollow::default();
    let light = light.region(&area.biome.id).map_err(bad)?.clone();
    // The air follows the camera from region to region (SOLVANE_AIR=off: none).
    let mut air_follow = light
        .atmosphere
        .clone()
        .filter(|_| std::env::var("SOLVANE_AIR").map_or(true, |v| v != "off"))
        .map(solvane_game::look::AirFollow::new);
    let hour = setting("SOLVANE_HOUR")
        .and_then(|h| h.parse::<f32>().ok())
        .unwrap_or(light.hour);
    // The world clock moves the sky (72 minutes a day); SOLVANE_CLOCK=stop holds it.
    let sky_speed = SkyClock::speed_from(setting("SOLVANE_CLOCK").as_deref()).map_err(bad)?;
    // M4: the world's named people and their quests (host), standing at their
    // posts in their towns (townsfolk.rs), talking and the journal (quest_ui.rs).
    let world_dir = root().join("../data/world").join(
        area.map
            .continent
            .as_deref()
            .unwrap_or("veridia")
            .to_lowercase(),
    );
    let mut weather_file =
        solvane_game::weather::WeatherFile::load(&world_dir.join("weather.json")).map_err(bad)?;
    weather_file.resolve_places(&continent.map).map_err(bad)?;
    let weather_override = solvane_game::weather::WeatherOverride::from_env().map_err(bad)?;
    let mut weather_sys = solvane_game::weather::WeatherSystem::new(weather_file, weather_override);
    let quest_book = Arc::new(QuestBook::load(world_dir.join("quests.json"), rules).map_err(bad)?);
    host.set_quests(quest_book.clone());
    host.set_quest_places(
        solvane_game::host::quest_places(&continent.map, &quest_book).map_err(bad)?,
    );
    // Every town's market: its region's level band, and whether it is a capital.
    host.set_markets(
        (continent.map.places.iter())
            .filter(|p| p.culture.is_some())
            .filter_map(|p| {
                let r = continent.map.regions.iter().find(|r| r.id == p.region)?;
                Some((
                    p.id.clone(),
                    solvane_rules::trade::Market {
                        levels: r.levels,
                        capital: p.size.as_deref() == Some("capital"),
                    },
                ))
            })
            .collect(),
    );
    let mut folk = Folk::new(
        &root(),
        FolkSpec::load(&root()).map_err(bad)?,
        quest_book.clone(),
    )
    .map_err(bad)?;
    let mut quest_ui = QuestUi::new(
        &root().join("ui"),
        rules,
        (continent.map.places.iter())
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect(),
    )?;
    // Death: the fallen player's panel and the gravestones in the world
    // (death_ui.rs, gravestone.rs; the rules in host_death.rs).
    let death_ui = solvane_game::death_ui::DeathUi::new(&root().join("ui"))?;
    let mut gravestones = solvane_game::gravestone::Gravestones::default();
    // The Wonders of Veridia book (U, wonders_ui.rs).
    let mut wonders_ui = solvane_game::wonders_ui::WondersUi::new(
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
    let mut aug_ui = solvane_game::augment_ui::AugmentUi::new(&root().join("ui"), rules)?;
    let mut bar_ui = solvane_game::bar_ui::BarUi::new(&root().join("ui"))?;
    // The action bar the HUD shows (0 or 1; Z switches by default).
    let mut bar_shown = 0usize;
    let mut talk_near: Option<String> = None;
    let mut start = area
        .map
        .start
        .clone()
        .ok_or_else(|| bad("the map has no start"))?;
    // Where characters are put down (gate.rs): a new character's home town
    // (starts.json) and the GM gate's destinations (destinations.json).
    let continent_id = continent.map.id.to_lowercase();
    let spots = Arc::new(solvane_game::gate::Land::new(
        continent.clone(),
        map_towns.clone(),
        &encounters,
    ));
    let data_dir = root().join("../data");
    let starts = Starts::load(&data_dir, &continent_id).map_err(bad)?;
    let destinations = Destinations::load(&data_dir, &continent_id).map_err(bad)?;
    let mut wrong = starts.problems(&continent.map, rules.races.keys().map(String::as_str));
    wrong.extend(destinations.problems(&continent.map));
    if !wrong.is_empty() {
        return Err(bad(wrong.join("; ")));
    }
    let mut gate = Gate::new(destinations, spots.clone());
    // SOLVANE_START=<place id> (valenport, grom_vash, ...): start there
    // instead, on the nearest road, facing along it.
    // SOLVANE_START=<town>:inn (or :temple, :smithy, :bakery, :hall): five
    // metres before the door of the town's first such house, facing it.
    // SOLVANE_START=<town>:market: in the market, as a new character.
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
                start.yaw_deg = (way[1][0] - way[0][0])
                    .atan2(way[1][1] - way[0][1])
                    .to_degrees();
            }
            // A town: start out on that road past its wall, facing the gate,
            // not in the market among the stalls.
            if let Some(r) = place.footprint_m {
                let reach = r + 30.0;
                let far = |q: &[f32; 2]| (q[0] - place.at[0]).hypot(q[1] - place.at[1]);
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
                    start.yaw_deg = dx.atan2(dz).to_degrees();
                }
            }
        }
        if house.as_deref() == Some("market") {
            // The town's market, where most peoples' characters begin.
            let town = map_towns
                .plan_of(&id)
                .ok_or_else(|| bad(format!("SOLVANE_START: {id} is not a town")))?;
            let (at, yaw) = solvane_game::gate::market_spot(&town.plan).map_err(bad)?;
            start.at = [at[0] as f32, at[1] as f32];
            start.yaw_deg = yaw;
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
                    "SOLVANE_START={id}:{other}: use market, inn, temple, smithy, bakery or hall"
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
            start.yaw_deg = (-away.x).atan2(-away.y).to_degrees();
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
        for id in awake {
            if let Some(c) = host.camps().iter().position(|c| c.id == id) {
                host.keep_awake(c);
            }
        }
    }
    if (pet_demo || spell_demo) && setting("SOLVANE_START").is_none() {
        // Follow the Valenport road instead of running into its stone wall.
        start.yaw_deg = 83.0;
    }
    // SOLVANE_AT=<x>,<z>[,<yaw>]: start at that spot of the map, for a shot
    // of something that stands there (a camp, a doorway). With
    // <x>,<y>,<z>,<yaw> the start is a dungeon's floor near that height.
    let mut start_floor = None;
    if let Some(v) = setting("SOLVANE_AT") {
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
                    solvane_game::dungeon::camp_floor(&continent, x, z, y)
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
        start.at = [at.x, at.y];
        start.yaw_deg = (site.x - at.x).atan2(site.y - at.y).to_degrees();
    }
    // A new character begins in its people's town (starts.json); a saved
    // one stands where it was, and SOLVANE_START and SOLVANE_WILD put the
    // start elsewhere for development. (A guest arrives in the host's world.)
    let new_here = character.as_ref().is_some_and(|c| {
        let here = area.map.continent.as_deref().unwrap_or("veridia");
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
        if home.spot.as_deref() == Some("gate") {
            start_pitch = -1.;
        }
        solvane_game::glog!(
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
    let mut hollow_walk = (setting("SOLVANE_DEMO").as_deref() == Some("hollow"))
        .then(|| hollow_check::Walk::new(&continent))
        .transpose()?;
    if let Some(walk) = &hollow_walk {
        start.at = [walk.from.x, walk.from.z];
        start.yaw_deg = walk.yaw;
        start_floor = None;
    }
    let mut harbour_walk = (setting("SOLVANE_DEMO").as_deref() == Some("harbour"))
        .then(|| harbour_check::Walk::new(&map_towns))
        .transpose()?;
    if let Some(walk) = &harbour_walk {
        (start.at, start.yaw_deg) = walk.start();
        start_floor = None;
    }
    let veyn_walk = setting("SOLVANE_DEMO").as_deref() == Some("veyn");
    let mut keep_walk = (veyn_walk || setting("SOLVANE_DEMO").as_deref() == Some("keep"))
        .then(|| keep_check::Walk::new(&continent))
        .transpose()?;
    if let Some(walk) = &keep_walk {
        start.at = walk.start();
        start.yaw_deg = walk.yaw();
        start_floor = None;
    }
    startup_mark("start spot");
    let feet0 = Vec3::new(
        start.at[0],
        start_floor.unwrap_or_else(|| continent.height(start.at[0], start.at[1])) + 0.05,
        start.at[1],
    );
    // A saved character stands where it was (on this map), else at the start.
    let saves = SaveDir::new(default_save_root(), rules);
    // The whole continent is one walkable map: a place on it is a place in Veridia.
    let map_id = area
        .map
        .continent
        .clone()
        .unwrap_or_else(|| "veridia".into());
    let mut world_save = match &character {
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
        .filter(|p| p.map == map_id)
    {
        // (In a dungeon: on its floor, not on the hill above.)
        feet0 = Vec3::new(p.feet[0], map_towns.restore_floor(p.feet) + 0.05, p.feet[2]);
        start.yaw_deg = p.yaw_deg;
    }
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
        solvane_game::glog!(
            "solvane: world {} restored ({laid} mobs still dead)",
            world_save.name
        );
    }
    // SOLVANE_GM=1: the GM switch is on from the start (the cheat menu,
    // Ctrl+Shift+F12, has it too): the game master's powers (data/gm.json) are on the bar.
    if !joining && (gate_demo || setting("SOLVANE_GM").is_some_and(|v| v != "0")) {
        host.apply_intent(who, Intent::Gm(true));
    }
    // A camp shot watches the camp go about its life: the waiting player
    // walks past unnoticed (the cheat Aggro Off), so nothing near comes for it.
    if !joining && (camp_shot.is_some() || hollow_walk.is_some() || keep_walk.is_some()) {
        host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(true)));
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
    let mut face_weights = match (&character, &base) {
        (Some(c), Some(b)) => solvane_game::character::face_weights(b, &c.look),
        _ => vec![],
    };
    let height_m = character.as_ref().map_or(1.8, |c| c.look.height_m);
    // The size the body is drawn at (a Racial Illusion's people may differ;
    // the walker keeps `scale`).
    let mut drawn_scale = scale;
    let mut character = character;
    let mut played_s = character.as_ref().map_or(0.0, |c| c.played_s);
    let mut clock_s = world_save.clock_s;
    // A new world (and SOLVANE_HOUR) starts at the region's hour; a saved one goes on.
    if clock_s <= 0.0 || setting("SOLVANE_HOUR").is_some() {
        clock_s = rules.world.world_s_at(0, hour as f64);
    }
    let mut since_save = 0.0f32;
    let mut saved_at: Option<f32> = None;
    let mut paused = false;
    let menu_skin = UiSkin::load(root().join("ui/skin.json"))?;
    let mut front_check = 0u32;
    // SOLVANE_DEMO=menu: when this play's first frame ran (game time).
    let mut entered_at: Option<f32> = None;
    let (mut who, mut my_unit, kit, mut slot_ids) = match &character {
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
    let style = rules.class(&kit.class).map_err(bad)?.weapon.style;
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
    let mut portal_menu: Option<String> = None;
    // Illusion spells ask which people to look like before they are cast.
    let illusion_spells: BTreeSet<String> =
        (rules.class(&kit.class).map_err(bad)?.abilities.iter())
            .filter(|a| a.effects.illusion)
            .map(|a| a.id.clone())
            .collect();
    let mut illusion_menu: Option<String> = None;
    // The top bar: a button per window (top_bar.rs); its icons are checked here.
    let top_bar = TopBar::new(&root().join("ui"))?;
    // The cheat menu (Ctrl+Shift+F12, cheat_ui.rs): every testing power.
    let mut memory_log = memory_log::MemoryLog::default();
    let mut cheat_ui = CheatUi::new(std::path::PathBuf::from(HITCH_LOG));
    // Its Library: the named items, mobs and abilities, from the rules as loaded.
    let library = solvane_game::library::Library::build(rules);
    // SOLVANE_CHEAT_SHOT=player|world|logs: the menu open on that page (pictures).
    if let Some(page) = setting("SOLVANE_CHEAT_SHOT") {
        cheat_ui.show(&page).map_err(bad)?;
        cheat_ui.stats = true;
    }
    // The Gate picked in the cheat menu opens once the GM powers are on the bar.
    let mut cheat_gate = false;
    let mut cheat_stats: (f32, Vec<String>) = (-1.0, vec![]);
    // A co-op guest's own switches (its copy of the fight does not hear them back).
    let (mut guest_aggro_off, mut guest_god) = (false, false);
    // Settings opened from the top bar or its key go back to play when done
    // (from the game menu they go back to the menu).
    let mut settings_from_bar = false;
    let (mut crossed, mut crossed_at, mut portal_step) = (0u32, None::<f32>, 0u32);
    let mut grounded_after_crossing = 0.0f32;
    // Where the player came out of the doorway, and how far it went on.
    let (mut came_out, mut on_from_door_m) = (None::<Vec3>, 0.0f32);
    let book = ClipBook::load(root().join("../data/looks/clips.json")).map_err(bad)?;
    // The whole kit, not only what is learned now: abilities that come with
    // a later level find their clips baked.
    // (And the GM's powers: any character can be made a game master.)
    let mut abilities: Vec<_> = rules.class(&kit.class).map_err(bad)?.abilities.clone();
    abilities.extend(rules.gm.abilities.iter().cloned());
    let mut rig: PlayerRig = bodies::player_rig_as(
        &root(),
        &book,
        style,
        &abilities,
        base.as_ref().zip(character.as_ref().map(|c| &c.look)),
    )?;
    solvane_game::glog!(
        "solvane: player {} with {} combat clips baked in {:.1} s",
        rig.kind,
        rig.baked,
        rig.bake_s
    );
    // A Racial Illusion draws the body of another people (illusion_body.rs).
    let mut illusion_body = character.as_ref().map(|c| {
        solvane_game::illusion_body::IllusionBody::new(
            root(),
            book.clone(),
            style,
            abilities.clone(),
            c.people.clone(),
            c.look.clone(),
        )
    });
    let mut field_guide = solvane_game::field_guide::FieldGuide::default();
    let mut combat_hud = CombatHud::load(
        &root().join("ui"),
        &creature_models.looks,
        rules.ui.target_debuffs.clone(),
    )?;
    let item_looks = Some(
        solvane_game::items_look::ItemLooks::load(root().join("../data/looks/items.json"))
            .map_err(bad)?,
    );
    combat_hud.items = item_looks.clone();
    let mut humanoids = {
        let items =
            solvane_game::items_look::ItemLooks::load(root().join("../data/looks/items.json"))
                .map_err(bad)?;
        humanoid_spec.check(rules, &items).map_err(bad)?;
        solvane_game::humanoids::Humanoids::new(&root(), humanoid_spec, book.clone(), items, rules)
    };
    // Items (M2): weapons in hand from what is worn, the inventory screen and the loot window.
    let mut in_hand = item_looks.clone().map(|l| Held::new(&root(), l));
    let mut hinges = solvane_game::doors::Doors::new()?;
    let mut belt_lantern = solvane_game::lantern::BeltLantern::new()?;
    let lights_ab = light_ab()?;
    // Armour and clothes: the worn items as garments on the player (when the wardrobe export is there).
    let outfit_looks = item_looks.clone();
    let mut wardrobe = rig.wardrobe();
    let mut inv_ui = InventoryUi::new(&root().join("ui"), item_looks.clone(), rules)?;
    // Vendors' trading window (trade_ui.rs): the talk key by a vendor opens it.
    let mut trade_ui =
        solvane_game::trade_ui::TradeUi::new(&root().join("ui"), item_looks.clone())?;
    // Innkeepers' and grave-keepers' window (service_ui.rs): the talk key by them opens it.
    let mut service_ui = solvane_game::service_ui::ServiceUi::new(&root().join("ui"), rules)?;
    let bank_book = quest_book.clone();
    let is_banker = move |id: &str| {
        bank_book
            .person(id)
            .is_some_and(|p| p.serves.as_deref() == Some("banker"))
    };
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
    let mut pocket_world: Option<solvane_game::pockets::PocketWorld> = None;
    let mut pocket_inspect = solvane_game::pockets::PocketInspectUi::new(&root().join("ui"))?;
    let mut map_ui = MapUi::new(
        &root().join("../assets"),
        &continent.map.id,
        UiSkin::load(root().join("ui/skin.json"))?,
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
        start.at,
    ));
    let map_shot = setting("SOLVANE_MAP");
    let mut loot_click = LootClick::default();
    // The player's face: blinks, and a wince when hit (morph targets of the Actors player).
    let mut face = solvane_game::face::Face::default();
    let mut lens_on = false;
    let style_holds = book.holds.get(style_key(style)).copied();
    let mut items_check = ItemsCheck::default();
    let player_model = rig
        .file
        .strip_suffix(".glb")
        .filter(|_| character.is_none());
    combat_hud.set_player_portrait(player_model, &kit.race);
    // Damage and healing numbers rising from whoever was hit (data/ui.json:
    // on by default); SOLVANE_NUMBERS=off hides them, =on shows them.
    let feedback = &rules.ui.damage_feedback;
    let mut numbers = Numbers::new(
        &feedback.numbers,
        match setting("SOLVANE_NUMBERS").as_deref() {
            Some("off") => false,
            Some("on") => true,
            _ => feedback.floating_numbers == "on",
        },
    );
    let mut numbers_seen = 0usize;
    // The sign on the targeted unit: ring under its feet, chevron over its name.
    let mut target_marks: Option<solvane_game::target_mark::TargetMarks> = None;
    let mut target_marks_seen = 0usize;
    // A left click on a unit targets it (a held left button turns the camera).
    let mut click = pick::Click::default();
    let (mut clicks_tried, mut clicks_right) = (0usize, 0usize);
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
    let mut walk = WalkMap::from_area(&area, [b[0], b[1], b[2], b[3]], 0.5);
    solvane_game::camps::block(&mut walk, &camp_plans);
    solvane_game::pockets::block(&mut walk, &pockets_plan);
    let walk = Arc::new(walk);
    host.set_walk_map(walk, Some(map_towns.clone()));
    // The bot keeps a wider berth than mobs (its turns are not exact).
    let mut berth = WalkMap::from_area(&area, [b[0], b[1], b[2], b[3]], 0.9);
    solvane_game::camps::block(&mut berth, &camp_plans);
    solvane_game::pockets::block(&mut berth, &pockets_plan);
    let route = berth
        .path(start.at, stop_at, 400_000)
        .unwrap_or_else(|| vec![stop_at]);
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

    // Co-op (alpha M6): the session, and for the co-op demos a peer in this process.
    let mut relay = net::Relay::new();
    let make = {
        let keep_rules = keep_rules.clone();
        let veyn_rules = veyn_rules.clone();
        let delve_rules = delve_rules.clone();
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
                keep_rules.install(&mut h)?;
                veyn_rules.install(&mut h)?;
                delve_rules.install(&mut h)?;
                Ok(h.with_world_map(world_map.clone()))
            })
        }
    };
    let stand_in = {
        let map_towns = map_towns.clone();
        let area = area.clone();
        let continent = continent.clone();
        let world_map = world_map.clone();
        let sites = sites.clone();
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
    };
    let my_name = character
        .as_ref()
        .map_or_else(|| "Lorenzo".to_string(), |c| c.name.clone());
    let options = |name: &str| net::host_options(rules, version(), front::WORLD, name);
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
            &mut folk,
            &world_dir,
            companion,
        )?,
        None => companions::Roster::default(),
    };
    let mut local_friend = if in_process && (coop_demo || companion) {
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
    let mut continuing = if !companion && in_process && !demo && !front_demo {
        character
            .as_ref()
            .map(|hero| roster.resume(hero, rules.session.party.max_players))
            .unwrap_or_default()
    } else {
        vec![]
    };
    companion |= !continuing.is_empty();
    let mut party_ui = solvane_game::party_ui::PartyUi::default();
    let mut pet_ui = solvane_game::pet_ui::PetUi::default();
    let mut companion_ui = solvane_game::companion_ui::CompanionUi::default();
    // A choice made on the HUD that goes through the game menu's handling.
    let mut hud_pick: Option<MenuPick> = None;
    let code_file = setting("SOLVANE_COOP_CODE_FILE");
    // Other players' bodies.
    let mut others = Others::new(
        &root(),
        book.clone(),
        item_looks.ok_or_else(|| bad("no item looks"))?,
    );
    let (mut friends_joined, mut coop_code) = (0u32, None::<String>);
    // What the in-process friend of the co-op demo saw: blows and kills.
    let mut friend_seen = (0u32, 0u32);
    let mut other_drawn = false;
    let mut over: Option<String> = None;

    let mut body: Option<EntityId> = None;
    let mut mob_bodies: BTreeMap<UnitId, MobBody> = BTreeMap::new();
    let mut pets = pets::Pets::load(&root().join("../data/looks/summons.json"))?;
    // Whether the first mob off the land was reported (verify runs).
    let mut mob_gap_told = false;
    // Bodies whose skeleton has no head joint (no look-at for them).
    let mut headless = BTreeSet::new();
    let mut most_looking = 0usize;
    let mut stage = Stage::default();
    let mut spell_fx =
        SpellFx::load(&root().join("../data/fx.json"), &root().join("assets/fx")).map_err(bad)?;
    let mut spells = spell_demo
        .then(|| spell_check::Review::load(&mut host, who, &continent, &spell_fx))
        .transpose()?;
    // While a spell is cast, a rift at the caster shows its plane (data/planes.json).
    let mut rifts = Rifts::load(&root().join("../data/planes.json")).map_err(bad)?;
    // Every sound that is not music (systems/SOUNDS.md): the fight, steps, the HUD,
    // animals and the air of a place, from data/sounds.json. A book that names a
    // set, a family or a weapon it has no sound for stops the game here.
    let mut sounds = Sounds::load(&root())?;
    let wrong = (sounds.book()).problems(rules, Some(&solvane_game::sounds::sounds_dir(&root())));
    if !wrong.is_empty() {
        return Err(bad(format!("data/sounds.json:\n  {}", wrong.join("\n  "))));
    }
    let mut ui_open = false;
    // A bard who keeps songs up is heard: one improvised piece per bard (systems/MUSIC.md).
    let mut bard_music =
        BardMusic::load(&root().join("../data/music.json"), now_s() as u32).map_err(bad)?;
    // Recorded pieces play quietly under the game, by land, hour, town and fight
    // (systems/SOUNDTRACK.md); they make room for the bard.
    let mut soundtrack = Soundtrack::load(&root(), now_s()).map_err(bad)?;
    (soundtrack.rules())
        .check_world(&continent.map, &rules.world)
        .map_err(bad)?;
    let mut controls = Controls::default();
    let mut cam = Cam {
        orbit: 0.0,
        pitch: start_pitch,
        distance: 6.2,
        yaw: start.yaw_deg,
        indoors: 0.0,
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
    let tour_start = played_s;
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
    let mut drawn_yaw = start.yaw_deg;
    // A body put down far away waits for the ground there (game/src/arrival.rs).
    let mut arrival = solvane_game::arrival::Arrival::default();
    let mut ground_waits = 0u32;
    let mut steps = 0u32;
    let (mut was_airborne, mut moved_m, mut last_feet) = (false, 0.0f32, None::<Vec3>);
    let mut states_seen = BTreeSet::new();
    let mut mob_states_seen = BTreeSet::new();
    let mut camp_acts_seen: BTreeSet<&'static str> = BTreeSet::new();
    // Frames a patrol's walker walked, and those it stood in mid-walk (each
    // restarts its walk clip: legs that jitter instead of a stride).
    let (mut patrol_walk_frames, mut patrol_walk_stalls) = (0u32, 0u32);
    // Where a patrol in front of the camera was first seen (it walks on).
    let mut patrol_seen_at: Option<Vec2> = None;
    let mut clash_seen = false;
    let mut camp_fires: Vec<Vec3> = vec![];
    let mut arrived = 0u32;
    let (mut swing_n, mut flinch_n, mut casting) = (0usize, 0usize, None::<String>);
    let (mut hits_seen, mut kills, mut player_died) = (0u32, 0u32, false);
    let mut player_kills = 0u32;
    let mut levels_gained = 0u32;
    let mut fight_started: Option<f32> = None;
    let mut fight_s = 0.0f32;
    let mut done_at: Option<f32> = None;
    // The map's towns, drawn whole when the player comes near.
    let mut towns = solvane_game::towns::NearTowns::new(map_towns.clone())
        .with_livestock(solvane_game::livestock::Livestock::load(&root())?)
        .with_cats(solvane_game::town_cats::TownCats::load(
            &root(),
            continent.clone(),
        )?);
    let mut first = true;
    // In a fight last frame (the travel song is told before this frame's is known).
    let mut last_fight = false;
    let mut outdoor_shadows = None;
    // Loading, a step per frame under the loading view (loading.rs): the
    // land (LandLoader), then the ground around the start, then the view fades.
    let mut land_loader: Option<land::LandLoader> = None;
    let mut towns_near_start: Option<u32> = None;
    // Towns taken out of the world again while playing (everyone went far).
    let mut towns_left = 0u32;
    let towns_arrive = setting("SOLVANE_TOWNS").as_deref() == Some("arrive");
    let mut ground_since: Option<f32> = None;
    let enter_text = enter_text(character.as_ref().map_or("Lorenzo", |c| c.name.as_str()));
    // Work per frame while loading. The loading screen has its own thread,
    // so this only keeps the window answering (events, the progress bar);
    // verify runs (fixed 1/60 s frames, slow software GPU) take bigger steps.
    let load_budget =
        std::time::Duration::from_millis(if engine::env::verify_run() { 400 } else { 100 });
    startup_mark("the rest of the play");
    Ok(Box::new(
        move |prefs: Rc<RefCell<Prefs>>,
              mut travel: Option<TravelSong>,
              to_menu: ToMenu|
              -> EngineResult<Play> {
            // The link to the hub lives on the main thread (its transport is not Send).
            let mut peer: Option<Peer> = None;
            let add_local = |peer: &mut Option<Peer>,
                             relay: &net::Relay,
                             code: &str,
                             c: CharacterSave,
                             copy: Host| {
                let bg =
                    net::BotGuest::join(net::memory_hub(relay, &c.name), code, version(), c, copy);
                if let Peer::Guests(group) = peer.get_or_insert_with(|| Peer::Guests(Vec::new())) {
                    group.push(bg);
                }
            };
            let mut session = if let Some(camps) = demo_host_camps {
                // The host's world runs here without a screen; this screen joins it.
                let mut h = stand_in().with_continent(area.map.continent.clone());
                keep_rules.install(&mut h).map_err(bad)?;
                veyn_rules.install(&mut h).map_err(bad)?;
                delve_rules.install(&mut h).map_err(bad)?;
                h.set_travel_nodes(host.travel_nodes().to_vec());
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
                match &coop {
                    Coop::Solo => Session::Solo,
                    Coop::Host => {
                        let cfg = HubConfig::load(&root()).map_err(bad)?;
                        Session::Hosting(Box::new(HostSide::open(
                            cfg.connect(&my_name),
                            options(&my_name),
                            &mut host,
                        )))
                    }
                    Coop::Join(code) => {
                        let cfg = HubConfig::load(&root()).map_err(bad)?;
                        let c = character
                            .clone()
                            .ok_or_else(|| bad("joining a friend needs a made character"))?;
                        Session::Guest(Box::new(GuestSide::join(
                            cfg.connect(&my_name),
                            code,
                            version(),
                            c,
                        )))
                    }
                }
            };
            Ok(Box::new(move |world: &mut World, frame: &Frame| {
                let mut parts = Parts::start();
                if std::mem::take(&mut first) {
                    world.set_view_distance(4000.0)?;
                    apply_light(world, &light, hour)?;
                    let init_wx =
                        weather_sys.sample(&continent, hour, start.at[0], start.at[1], false);
                    if let Some(mut sky) = world.physical_sky() {
                        sky.weather = init_wx.sky_weather(air_follow.is_some(), light.air);
                        world.set_physical_sky(Some(sky));
                    }
                    world.set_rain_breaches_rain(init_wx.outdoor_rain);
                    world.set_wind(init_wx.wind)?;
                    world.set_moons(moons.iter().map(moon_spec).collect())?;
                    world.set_eye_adaptation(Some(EyeAdaptation::default()));
                    if lights_ab.no_air_glow {
                        world.set_air_glow(0.0)?;
                    }
                    world.set_weathering(Weathering::new(0.6, 0.7)?.edge_width(0.05)?);
                    world.set_camera_lens(FOV_Y, 0.1);
                    world.set_sim_rate(Some(TICK_HZ))?;
                    sounds.mix(world, &prefs.borrow().opts.sound);
                    // The cats' crowds (a far model per coat) are made here, under
                    // the loading screen, not when the first town is drawn.
                    towns.prepare_animals(world)?;
                    land_loader = Some(
                        land::LandLoader::new(
                            area.clone(),
                            Some(continent.clone()),
                            Some(towns.map()),
                            true,
                        )
                        .with_camps(Arc::new(solvane_game::camps::CampGrounds::new(&camp_plans)))
                        .with_pockets(pockets_plan.clone())
                        .with_habitat_pockets(habitat_plan.clone()),
                    );
                    // Up already when the front end sent us; a direct start shows it here.
                    if !world.loading_shown() {
                        world.show_loading(solvane_game::loading::screen(
                            &menu_skin,
                            enter_text.clone(),
                        ));
                    }
                }
                // The travel song plays on under the loading and lingers after it.
                if let Some(t) = travel.as_mut() {
                    t.set_level(prefs.borrow().opts.sound.soundtrack);
                    t.update(world, world.loading_shown(), last_fight, frame.dt)?;
                    world.report("music_travel", t.playing().map_or("over", |t| &t.id));
                }
                // Co-op: the session's news first (a guest's world arrives here, also
                // while loading), then a peer in this process (the co-op demos).
                let mut notices = vec![];
                match &mut session {
                    Session::Hosting(hs) => {
                        let lead = who;
                        notices.extend(hs.poll(&mut host, |h, w| {
                            if let Some(at) = roster.pending_at() {
                                return at;
                            }
                            let p = h.player(lead).expect("the host plays");
                            // Guests stand beside the host, left and right in turn.
                            let side = if w.0 % 2 == 1 { 1.0 } else { -1.0 };
                            let off = 2.2 * w.0.div_ceil(2) as f32 * side;
                            let y = p.yaw_deg.to_radians();
                            let (x, z) = (p.feet[0] - y.cos() * off, p.feet[2] + y.sin() * off);
                            (
                                [x, map_towns.ground_under([x, p.feet[1], z]) + 0.05, z],
                                p.yaw_deg,
                            )
                        }));
                    }
                    Session::Guest(g) => {
                        notices.extend(g.poll(&mut host, &make));
                        if let Some(c) = g.clock_s.take() {
                            clock_s = c;
                        }
                    }
                    Session::Solo => {}
                }
                match peer.as_mut() {
                    Some(Peer::Host(hh)) => {
                        let steps = frame.sim.steps;
                        for n in hh.step(steps, frame.dt, clock_s, |x, z| continent.height(x, z)) {
                            solvane_game::glog!("solvane: in-process host: {n:?}");
                        }
                    }
                    Some(Peer::Guests(_)) if companion && paused && rules.session.pause.solo => {}
                    Some(Peer::Guests(group)) => {
                        for bg in group.iter_mut() {
                            for n in bg.walk(
                                frame.dt,
                                |from, velocity, dt| {
                                    let (mut at, _) = land::walk_body(
                                        world,
                                        Vec3::from_array(from),
                                        velocity,
                                        dt,
                                        land::BODY_RADIUS_M,
                                    );
                                    at.y = map_towns.body_y([at.x, from[1], at.z], 1.7);
                                    if (at.y - from[1]).abs() > 0.65 {
                                        from
                                    } else {
                                        at.to_array()
                                    }
                                },
                                &make,
                            ) {
                                solvane_game::glog!("solvane: in-process friend: {n:?}");
                            }
                            world.report("friend_mirror", bg.world().is_mirror());
                            world.report("friend_hits_seen", bg.hits_seen);
                            world.report("friend_kills_seen", bg.kills_seen);
                            friend_seen = (bg.hits_seen, bg.kills_seen);
                        }
                    }
                    None => {}
                }
                for n in notices {
                    match n {
                        Notice::Opened { code } => {
                            if !companion {
                                combat_hud.say(
                                    format!("Friends can join your world with the code {code}"),
                                    "gold",
                                );
                            }
                            if let Some(f) = code_file.as_ref().filter(|_| !companion) {
                                if let Err(e) = std::fs::write(f, &code) {
                                    return Err(bad(format!("SOLVANE_COOP_CODE_FILE {f}: {e}")));
                                }
                            }
                            for c in continuing.drain(..) {
                                let copy = Host::new(
                                    rules,
                                    solvane_game::host::OpenGround,
                                    "Joining",
                                    vec![],
                                );
                                add_local(&mut peer, &relay, &code, c, copy);
                            }
                            if let Some((c, copy)) = local_friend.take() {
                                add_local(&mut peer, &relay, &code, c, copy);
                            }
                            solvane_game::glog!(
                                "solvane: the world is open to friends, code {code}"
                            );
                            coop_code = Some(code);
                        }
                        Notice::Failed { reason } => {
                            roster.cancel_pending();
                            solvane_game::glog!("solvane: co-op: {reason}");
                            combat_hud.say(reason, "bad");
                        }
                        Notice::Joined { name, who: seat } => {
                            roster.joined(&mut host, seat, &name);
                            friends_joined += 1;
                            combat_hud.say(format!("{name} joins the world"), "gold");
                        }
                        Notice::Left { name, .. } => {
                            combat_hud.say(format!("{name} went home"), "quiet");
                        }
                        Notice::Welcome { who: me } => {
                            let p = host
                                .player(me)
                                .ok_or_else(|| bad("the host's world has no place for us"))?;
                            who = me;
                            my_unit = p.unit;
                            feet0 = Vec3::from_array(p.feet);
                            start.yaw_deg = p.yaw_deg;
                            cam.yaw = p.yaw_deg;
                            drawn_yaw = p.yaw_deg;
                            solvane_game::glog!("solvane: in the host's world as player {}", me.0);
                        }
                        Notice::HostClosing { seconds } => combat_hud.say(
                            format!("The host is leaving: you go home in {seconds:.0} s"),
                            "bad",
                        ),
                        Notice::Over { reason } => {
                            solvane_game::glog!("solvane: co-op over: {reason}");
                            over = Some(reason);
                        }
                    }
                }
                // The host is gone (or never let us in): our character is saved as
                // our copy of the host's world has it, and we go home.
                if let Some(reason) = over.take() {
                    if let (Some(c), true) = (character.as_ref(), host.is_mirror()) {
                        if let Some(new) = host.character_save(
                            who,
                            c,
                            front::WORLD,
                            &map_id,
                            played_s,
                            now_s(),
                            version(),
                        ) {
                            let mut new = new;
                            new.chart = charting.save();
                            saves.save_character(&new).map_err(|e| bad(e.0))?;
                            character = Some(new);
                        }
                    }
                    if let Session::Guest(g) = &mut session {
                        g.leave();
                    }
                    if engine::env::verify_run() {
                        return Err(bad(format!("co-op: {reason}")));
                    }
                    to_menu.ask(Some(format!("Back from co-op: {reason}.")));
                    return Ok(());
                }
                if let Some(l) = land_loader.as_mut() {
                    let Some(stats) = l.step(world, load_budget)? else {
                        world.set_loading_progress(0.85 * l.progress());
                        return Ok(());
                    };
                    let pocket_assets = l.take_pocket_assets();
                    let camp_props = l.take_camp_props();
                    solvane_game::dungeon::DungeonProps::bind_pockets(
                        &mut dungeon_props,
                        pocket_assets.as_ref(),
                        camp_props.as_ref(),
                    )?;
                    land_loader = None;
                    world.report("piece_meshes", stats.piece_meshes);
                    let pw = solvane_game::pockets::PocketWorld::spawn(
                        world,
                        pockets_plan.clone(),
                        pocket_assets.as_ref(),
                        &|x, z| continent.height(x, z),
                    )?;
                    for (kind, at) in &pw.audio_emitters {
                        sounds.add_emitter(kind, *at);
                    }
                    pocket_world = Some(pw);
                    // The mob camps (bivouacs, bandit hides, waycamps, watch posts)
                    // built from background-prepared props (zero main-thread decoding).
                    let dressed = solvane_game::camps::dress_with_props(
                        world,
                        &camp_plans,
                        &|x, z| continent.height(x as f32, z as f32) as f64,
                        camp_props.as_ref(),
                    )?;
                    world.report("camp_fires", dressed.fires.len());
                    for f in &dressed.fires {
                        sounds.add_emitter("campfire", *f);
                    }
                    camp_fires = dressed.fires;
                    towns_near_start = Some(0);
                }
                parts.mark(world, "session");
                // A guest waits for the host's world before its ground loads.
                if session.guest() && !host.is_mirror() && over.is_none() {
                    world.set_loading_progress(0.85);
                    return Ok(());
                }
                // Every town near the start before the world shows (no pop-in on
                // the first frames), as many per frame as the budget allows.
                if let Some(drawn) = towns_near_start.as_mut() {
                    // SOLVANE_TOWNS=arrive: none behind the loading screen, so the
                    // start's town comes in the way a town does that one walks up to.
                    // Else built on the towns' thread and handed over in big slices,
                    // the loading screen moving between them.
                    if !towns_arrive {
                        let (came, done) = towns.draw_near(world, feet0, load_budget)?;
                        for id in came {
                            solvane_game::glog!("solvane: drew the town {id}");
                            folk_come(&mut folk, &towns, &id)?;
                            if let Some(p) = towns.planned_of(&id) {
                                sounds.town_drawn(&p.plan, towns.fires_inside(&id), &|x, z| {
                                    continent.height(x, z)
                                });
                            }
                            *drawn += 1;
                        }
                        if !done {
                            world.set_loading_progress(0.85);
                            return Ok(());
                        }
                    }
                    world.report("towns_near_start", *drawn);
                    towns_near_start = None;
                    let built = portals::spawn_monuments(
                        world,
                        doorways.looks(),
                        &portal_stone,
                        host.travel_nodes(),
                        |x, z| continent.height(x, z),
                    )?;
                    world.report("travel_nodes", built);
                    // The planes' pocket worlds and the rifts onto them, behind the loading screen.
                    rifts.build(world)?;
                    for node in host.travel_nodes() {
                        let (x, z) = (node.at[0], node.at[1]);
                        sounds.add_emitter(
                            "travel_node",
                            Vec3::new(x, continent.height(x, z) + 1.5, z),
                        );
                    }
                    if let Some(plan) = veyn_plan.take() {
                        cloister = Some(plan.spawn(world, &host)?);
                    }
                    if let Some(plan) = keep_plan.take() {
                        for fire in plan.fires() {
                            sounds.add_emitter("campfire", fire);
                        }
                        gatehouse = Some(plan.spawn(world, &host)?);
                    }
                    if let Some(plan) = delve_plan.take() {
                        delve_set = Some(plan.spawn(world, &host)?);
                    }
                    // The dungeons' own lights, dressing and still pools (the rock is the land's).
                    let (mut lamps, mut props) = (0, 0);
                    for ((w, looks), models) in (continent.dungeons.iter())
                        .zip(&dungeon_looks)
                        .zip(&dungeon_props)
                    {
                        let suppressed = wonders_file.suppressed_chambers_for(w.id());
                        let shown = solvane_game::dungeon::spawn_dungeon(
                            world,
                            w,
                            looks,
                            models,
                            &|x, z| continent.height(x, z),
                            &suppressed,
                        )?;
                        hinges.install(world, w)?;
                        lamps += shown.lamps.len();
                        props += shown.props;
                        // Torches hiss, braziers and fires crackle where they burn.
                        for (kind, at) in shown.fires {
                            sounds.add_emitter(kind, at);
                        }
                    }
                    world.report("planned_camps", planned_camp_count);
                    world.report("planned_pockets", planned_pocket_count);
                    world.report("planned_clashes", planned_clash_count);
                    world.report("dungeon_lamps", lamps);
                    world.report("dungeon_props", props);
                    if let Some(job) = wonders_job.take() {
                        let prepared = job
                            .join()
                            .map_err(|_| bad("the wonders thread panicked"))?
                            .map_err(bad)?;
                        let w = solvane_game::wonders::Wonders::spawn(
                            world,
                            prepared,
                            continent.dungeons.clone(),
                        )?;
                        for (kind, at) in w.sound_emitters() {
                            sounds.add_emitter(kind, *at);
                        }
                        charting.add_places(w.map_places());
                        world.report("wonders", w.sites.len());
                        wonders = Some(w);
                    }
                    let b = world.spawn_animated_shared(
                        rig.model.clone(),
                        Place::new(feet0.x, feet0.y, feet0.z)
                            .with_yaw_deg(start.yaw_deg)
                            .with_scale(scale),
                    )?;
                    for (m, w) in &face_weights {
                        world.set_morph_weight(b, m, *w)?;
                    }
                    world.set_anim_graph(b, rig.graph())?;
                    world.set_foot_ik(b, Some(FootIk::default()))?;
                    body = Some(b);
                    combat_hud.warm_combat(frame)?;
                    solvane_game::pet_ui::PetUi::preload(&frame.ui.skin(&menu_skin, frame.time))?;
                    // The ground streams in around the camera: aim it first, load
                    // the ground there, then let the character stand on it.
                    cam.place(world, b, feet0, 0.0);
                    ground_since = Some(frame.time);
                }
                if let (Some(since), Some(b)) = (ground_since, body) {
                    let ready = world.prepare_stream(load_budget.as_secs_f32());
                    // The short sounds are decoded by now, or nearly (a worker
                    // thread does it while the land loads).
                    if sounds.loading()?.is_some() {
                        return Ok(());
                    }
                    // The player's outfit: dressed on a thread while the land loads
                    // (reading the garments and dressing took 260 ms in the first
                    // frame after the loading screen).
                    if let (Some(w), Some(l), Some(inv)) = (
                        wardrobe.as_mut(),
                        outfit_looks.as_ref(),
                        host.inventory(who),
                    ) {
                        if w.sync(world, b, rules, l, inv)? {
                            for (m, wt) in &face_weights {
                                let _ = world.set_morph_weight(b, m, *wt);
                            }
                        }
                        if w.busy() {
                            return Ok(());
                        }
                    }
                    // A stream that is never ready (far from any ground) still lets
                    // the game start after 30 s, as before.
                    if !ready && frame.time - since < 30.0 {
                        let k = ((frame.time - since) / 3.0).min(0.95);
                        world.set_loading_progress(0.85 + 0.15 * k);
                        return Ok(());
                    }
                    ground_since = None;
                    world.add_character(b, walker(scale))?;
                    world.report("character", rig.kind);
                    world.report("combat_clips", rig.baked);
                    world.report("clip_bake_s", rig.bake_s);
                    world.report("ground_ready", ready);
                    // The loading screen fades away over the world.
                    world.set_loading_progress(1.0);
                    let stats = world.loading_stats();
                    world.report("loading_frames", stats.frames);
                    world.report("loading_longest_gap_s", stats.longest_gap_s);
                    world.hide_loading(solvane_game::loading::FADE_S);
                }
                let Some(me) = body else { return Ok(()) };
                let now = frame.time;
                if let Some(review) = &mut spells {
                    review.begin_frame(frame.dt);
                }

                parts.mark(world, "land and towns loading");
                // 1. Intents: the bot on the rules tick, or the keys once a frame.
                // Escape with nothing targeted opens the game menu; a solo game pauses
                // under it (session.json pause), co-op never does.
                // Escape goes to the topmost window first (it closes itself: loot,
                // trade, a player trade, books, the map, the cheat menu ...); only
                // an Escape no window took is the game's.
                let party = !demo && session.active() && host.in_party();
                let (targeting, meditation) = view::combat(&host, who)
                    .map_or((false, false), |v| {
                        (v.target.is_some(), v.meditation.is_some())
                    });
                let show_chat = !demo
                    && (party || meditation)
                    && !paused
                    && !inv_ui.open
                    && !map_ui.open
                    && !cheat_ui.open;
                let chatting = party_ui.keys(
                    frame,
                    show_chat && host.player(who).is_some_and(|p| p.dead_since.is_none()),
                );
                let esc = !chatting && frame.ui.escape_for_game();
                // Ctrl+Shift+F12 opens the cheat menu.
                if !demo && !chatting {
                    cheat_ui.keys(frame);
                }
                if character.is_some() && esc && (paused || !targeting) {
                    if roster.open {
                        roster.open = false;
                    } else {
                        paused = !paused;
                    }
                }
                // A local companion pauses with its player. Remote friends never pause.
                let frozen = paused && rules.session.pause.solo && (!session.active() || companion);
                let sim_steps = if frozen { 0 } else { frame.sim.steps };
                if !frozen {
                    played_s += frame.dt as f64;
                    clock_s += frame.dt as f64 * sky_speed;
                    since_save += frame.dt;
                }
                // Camps live by the hour of the day (who sleeps, who keeps watch).
                host.set_hour(SkyClock::sky_of(&rules.world, clock_s).0);
                // Vendors restock by the world's day (host_trade.rs).
                host.set_clock(clock_s);
                for _ in 0..sim_steps {
                    world.begin_sim_step();
                    host.tick();
                    for (id, name) in host.take_fallen_companions() {
                        let delay = rules.session.party.companion_return_s;
                        roster.fallen(&name, played_s, delay);
                        if let Some(Peer::Guests(group)) = peer.as_mut() {
                            group.retain_mut(|bg| {
                                if bg.side.me() == Some(id) || bg.name == name {
                                    bg.side.leave();
                                    false
                                } else {
                                    true
                                }
                            });
                        }
                        combat_hud.say(
                            format!(
                                "{name} fell and will return home in {} minutes.",
                                delay / 60
                            ),
                            "bad",
                        );
                        if matches!(&peer, Some(Peer::Guests(group)) if group.is_empty()) {
                            if let Session::Hosting(hs) = &mut session {
                                hs.leave();
                            }
                            peer = None;
                            session = Session::Solo;
                            host.stop_publishing();
                            relay = net::Relay::new();
                            coop_code = None;
                            companion = false;
                        }
                    }
                    if let Session::Hosting(hs) = &mut session {
                        if let Err(e) = hs.publish(&mut host, clock_s) {
                            combat_hud.say(format!("Friends could not be told: {e}"), "bad");
                        }
                    }
                    if let Some(script) = summoning.as_mut() {
                        script.step(&mut host, who, &mut session)?;
                    }
                    if let Some(review) = &mut spells {
                        review.step(&mut host, who, &mut session);
                    }
                    if demo
                        && hollow_walk.is_none()
                        && harbour_walk.is_none()
                        && keep_walk.is_none()
                        && !spell_demo
                        && !summon_demo
                        && !items_demo
                        && !hud_demo
                        && !portal_demo
                        && !quest_demo
                        && !watch_demo
                        && !faction_demo
                        && !trade_demo
                        && !services_demo
                        && !aug_demo
                        && !bars_demo
                        && !inn_demo
                        && camp_shot.is_none()
                        && !solids_demo
                        && !swim_demo
                        && !climb_demo
                        && !death_demo
                        && !recovery_demo
                    {
                        if let (Some(p), Some(v)) =
                            (host.player(who).cloned(), view::combat(&host, who))
                        {
                            let at = v
                                .target
                                .as_ref()
                                .and_then(|t| host.mob(t.unit))
                                .map(|m| m.feet);
                            for i in bot.step(host.time_s(), frame.sim.dt, &p, &v, at) {
                                session.act(&mut host, who, i);
                            }
                        }
                    }
                }
                // F8 skips an hour of the world clock: dusk and night without waiting.
                if frame
                    .ui
                    .ctx()
                    .input(|i| i.key_pressed(engine::egui::Key::F8))
                {
                    clock_s = SkyClock::hour_later(&rules.world, clock_s);
                }
                // The day and hour are on the minimap's plaque (world_map.rs).
                // Co-op: the code friends join with, and who is here.
                let chat_hint = if party { "   Enter to chat" } else { "" };
                let coop_line = match &session {
                    Session::Hosting(_) if companion => Some(format!("Local party{chat_hint}")),
                    Session::Hosting(hs) => hs.code().map(|c| {
                        let n = hs.guests().len();
                        let max = rules.session.party.max_players.saturating_sub(1);
                        format!("Co-op code {c}   {n} of {max} friends here{chat_hint}")
                    }),
                    Session::Guest(_) => Some(format!("Guest in a friend's world{chat_hint}")),
                    Session::Solo => None,
                };
                if let Some(line) = coop_line {
                    frame
                        .ui
                        .text_styled(Anchor::Top, line, 14.0, rgb(150, 210, 255));
                }
                if let Session::Hosting(hs) = &session {
                    world.report("coop_guests", hs.guests().len());
                    let kb_s = hs.bytes_out() as f32 / 1024.0 / host.time_s().max(1.0);
                    world.report("coop_kb_per_s", format!("{kb_s:.2}"));
                    let parts: Vec<String> = hs
                        .bytes_by_part()
                        .iter()
                        .map(|(k, b)| format!("{k} {:.1}", *b as f32 / 1024.0))
                        .collect();
                    world.report("coop_kb_by_part", parts.join(", "));
                }
                world.report("coop_code", coop_code.clone().unwrap_or_default());
                world.report("friends_joined", friends_joined);
                if let Some(ref mut site) = gatehouse {
                    site.sync(world, &host)?;
                }
                if let Some(ref mut delves) = delve_set {
                    delves.sync(world, &host)?;
                }
                parts.mark(world, "intents and rules");
                if let Some(ref mut site) = cloister {
                    site.sync(world, &host, frame.dt)?;
                }
                parts.mark(world, "Saint Veyn");
                // The sky and regional weather follow the world clock.
                if let Some(mut sky) = world.physical_sky() {
                    let (hour, day) = SkyClock::sky_of(&rules.world, clock_s);
                    sky.hour = hour;
                    sky.day = day;
                    world.set_physical_sky(Some(sky));
                    let eye = world.camera().eye();
                    let forward = (world.camera().target() - eye).normalize_or(Vec3::Z);
                    let in_dungeon = continent.dungeon_at(eye.x, eye.z).is_some_and(|w| {
                        w.open(eye.to_array()) > 0.0 && continent.height(eye.x, eye.z) - eye.y > 4.0
                    });
                    let sheltered = cam.indoors > 0.5 || in_dungeon;
                    let world_time_hours = day * 24.0 + hour;
                    let wx = weather_sys.update(
                        world,
                        &continent,
                        world_time_hours,
                        eye,
                        forward,
                        sheltered,
                        air_follow.is_some(),
                        light.air,
                        frame.dt,
                    )?;
                    if let Some(msg) = wx.notice {
                        combat_hud.say(msg.into(), "quiet");
                    }
                    world.report("weather", wx.state.report_label());
                    world.report("weather_rain", wx.state.sky.rain);
                    world.report("weather_outdoor_rain", wx.state.outdoor_rain);
                    world.report(
                        "weather_spot",
                        wx.state.active_spot.as_deref().unwrap_or("none"),
                    );
                    world.report("weather_lightning", world.lightning_level());
                    world.report("weather_lightning_peak", weather_sys.peak_lightning_level());
                    world.report("weather_lightning_strikes", weather_sys.lightning_strikes());
                    world.report("weather_wetness", world.wetness());
                    world.report("weather_star_ash", wx.state.star_ash_intensity);
                    world.report("weather_meteors", wx.active_meteors as u32);
                    parts.mark(world, "weather");
                    world.report("sky_hour", hour);
                    let l = world.light().clone();
                    world.report(
                        "sky_light",
                        format!(
                            "{:.3} {:.3} {:.3} amb {:.3}",
                            l.color.x, l.color.y, l.color.z, l.ambient
                        ),
                    );
                    world.report("sky_exposure", world.bloom().exposure());
                    world.report("eye_stops", world.eye_adaptation_stops());
                    for (i, v) in sky.moon_views(world.moons()).iter().enumerate() {
                        let d = v.moon.dir;
                        let bearing = d.x.atan2(-d.z).to_degrees().rem_euclid(360.0);
                        world.report(
                            format!("moon_{i}"),
                            format!("el {:.0} bearing {:.0}", d.y.asin().to_degrees(), bearing),
                        );
                    }
                    {
                        let eye = world.camera().eye();
                        let parts: Vec<(&str, f32)> = continent
                            .regions_at(eye.x, eye.z)
                            .into_iter()
                            .map(|(r, w)| (continent.map.regions[r].biome.as_str(), w))
                            .collect();
                        // A region's own light (a fen's cold grey), gone indoors.
                        let outdoors = 1.0 - cam.indoors.clamp(0.0, 1.0);
                        let shift = solvane_game::look::GradeShift::mix(
                            parts
                                .iter()
                                .map(|(id, w)| (region_grades.get(*id), *w * outdoors))
                                .chain([(None, cam.indoors.clamp(0.0, 1.0))]),
                        );
                        apply_grade(world, &light, cam.indoors, &shift)?;
                        let pocket_water = pocket_world
                            .as_ref()
                            .and_then(|pw| pw.plan().water_tint_at(eye.x, eye.z));
                        solvane_game::look::WaterTint::follow_with_override(
                            world,
                            &region_waters,
                            parts.iter().copied(),
                            pocket_water,
                        );
                        region_mist.follow(world, &continent, &region_mists, eye)?;
                        glade_fog.follow(world, &continent, eye)?;
                    }
                    if let (Some(follow), Some(base)) =
                        (air_follow.as_mut(), light.atmosphere.as_ref())
                    {
                        let base_want = air_at(&continent, &region_airs, base, eye.x, eye.z);
                        let pocket_want = pocket_world
                            .as_ref()
                            .map_or(base_want.clone(), |pw| pw.pocket_air_blend(&base_want, eye));
                        let want = wx.state.modulate_air(&pocket_want);
                        if let Some(a) = follow.step(&want, frame.dt) {
                            world.set_atmosphere(Some(atmosphere(a)))?;
                        }
                    }
                }
                // The player's settings this frame: keys, mouse, levels, numbers.
                let (keys, look_speed, invert_y, levels) = {
                    let p = prefs.borrow();
                    let c = &p.opts.controls;
                    numbers.on = match setting("SOLVANE_NUMBERS").as_deref() {
                        Some("off") => false,
                        Some("on") => true,
                        _ => p.opts.interface.combat_numbers,
                    };
                    (c.keys(), c.look_speed, c.invert_y, p.opts.sound.clone())
                };
                sounds.mix(world, &levels);
                soundtrack.set_level(levels.soundtrack);
                bard_music.set_level(levels.bard);
                if !demo && !paused && !chatting {
                    let me_xz = world.world_transform(me)?.w_axis.truncate();
                    map_ui.keys(frame, [me_xz.x, me_xz.z], keys.get(Action::Map));
                    inv_ui.keys(
                        &frame.input,
                        keys.get(Action::Inventory),
                        keys.get(Action::Bags),
                    );
                    aug_ui.keys(&frame.input, keys.get(Action::Augments));
                    bar_ui.keys(&frame.input, keys.get(Action::ActionBars), bar_shown);
                    if frame.input.pressed(keys.get(Action::SwitchBar)) && !bar_ui.open {
                        bar_shown = (bar_shown + 1) % bars::BARS;
                    }
                    if character.is_some()
                        && frame.input.pressed(keys.get(Action::Settings))
                        && !frame.ui.ctx().wants_keyboard_input()
                    {
                        paused = true;
                        settings_from_bar = true;
                        prefs.borrow_mut().ui.show();
                    }
                    let recruit = talk_near.as_deref().and_then(|id| roster.at(id));
                    if let Some(i) = recruit {
                        if frame.input.pressed(keys.get(Action::Talk))
                            && !frame.ui.ctx().wants_keyboard_input()
                            && !inv_ui.open
                            && !map_ui.open
                            && !quest_ui.open()
                            && trade_ui.open().is_none()
                            && service_ui.open().is_none()
                            && (matches!(session, Session::Solo) || companion)
                        {
                            roster.show(i);
                            paused = true;
                        }
                    }
                    // The talk key by a vendor opens their wares; by anyone else, a talk.
                    // (Talking with a vendor, from their window's Talk button, the
                    // key belongs to the talk.)
                    let talking = quest_ui.talking_to().is_some()
                        && quest_ui.talking_to() == talk_near.as_deref();
                    let vendor_near = (talk_near.as_deref())
                        .filter(|id| quest_book.person(id).is_some_and(|p| p.trade.is_some()))
                        .filter(|_| !talking);
                    if trade_ui.keys(
                        &frame.input,
                        frame.ui.ctx(),
                        vendor_near,
                        keys.get(Action::Talk),
                    ) && trade_ui.open().is_some()
                    {
                        inv_ui.open = false;
                        quest_ui.close_talk();
                    }
                    // By an innkeeper or a grave-keeper, their services.
                    let service_near = (talk_near.as_deref())
                        .filter(|id| quest_book.person(id).is_some_and(|p| p.serves.is_some()))
                        .filter(|id| !is_banker(id));
                    // By a banker, the vaults.
                    let banker_near = (talk_near.as_deref()).filter(|id| is_banker(id));
                    if trade_ui.bank_keys(
                        &frame.input,
                        frame.ui.ctx(),
                        banker_near,
                        keys.get(Action::Talk),
                    ) && trade_ui.bank_open().is_some()
                    {
                        quest_ui.close_talk();
                        service_ui.close();
                    }
                    if service_ui.keys(
                        &frame.input,
                        frame.ui.ctx(),
                        service_near,
                        keys.get(Action::Talk),
                    ) && service_ui.open().is_some()
                    {
                        inv_ui.open = false;
                        trade_ui.close();
                        quest_ui.close_talk();
                    }
                    // A fixed mechanism takes priority over a player trade or pocket inscription.
                    let fixture = talk_near.is_none() && host.near_mechanism(who).is_some();
                    if fixture
                        && !inv_ui.open
                        && !map_ui.open
                        && !quest_ui.open()
                        && trade_ui.open().is_none()
                        && trade_ui.bank_open().is_none()
                        && service_ui.open().is_none()
                        && host.exchange(who).is_none()
                        && frame.input.pressed(keys.get(Action::Talk))
                        && !frame.ui.ctx().wants_keyboard_input()
                    {
                        if let Some(id) = host.near_mechanism(who).map(str::to_owned) {
                            let intent = Intent::Interact(id);
                            if let Some(c) = character
                                .as_mut()
                                .filter(|_| !demo && !front_demo && !hide_hud)
                            {
                                solvane_game::field_guide::FieldGuide::action(
                                    &mut c.guide,
                                    &intent,
                                );
                            }
                            session.act(&mut host, who, intent);
                        }
                    }
                    let player_near = (talk_near.is_none() && !fixture)
                        .then(|| player_near(&host, who))
                        .flatten();
                    if let Some(i) = trade_ui.exchange_keys(
                        &frame.input,
                        frame.ui.ctx(),
                        player_near,
                        host.exchange(who).is_some(),
                        keys.get(Action::Talk),
                    ) {
                        session.act(&mut host, who, i);
                    }
                    let speak_near = talk_near
                        .as_deref()
                        .filter(|id| roster.at(id).is_none())
                        .filter(|_| {
                            (vendor_near.is_none()
                                && service_near.is_none()
                                && banker_near.is_none())
                                || talking
                        });
                    wonders_ui.keys(&frame.input, frame.ui.ctx(), keys.get(Action::Wonders));
                    for i in quest_ui.keys(
                        &frame.input,
                        speak_near,
                        keys.get(Action::Journal),
                        keys.get(Action::Talk),
                    ) {
                        session.act(&mut host, who, i);
                    }
                    if !inv_ui.open && !map_ui.open && !quest_ui.open() {
                        let inspect_near = pocket_world
                            .as_ref()
                            .and_then(|pw| pw.inspect_near([me_xz.x, me_xz.z]));
                        pocket_inspect.update(
                            &frame.input,
                            frame.ui.ctx(),
                            [me_xz.x, me_xz.z],
                            inspect_near,
                            talk_near.is_some() || fixture,
                            keys.get(Action::Talk),
                            now,
                        );
                    } else {
                        pocket_inspect.close();
                    }
                }
                let auto_attack = host.fight().unit(my_unit).auto_attacking();
                // The bar grows as levels bring abilities.
                let sheet = host.fight().unit(my_unit).sheet();
                if sheet.abilities.len() != slot_ids.len() {
                    slot_ids = sheet.abilities.iter().map(|a| a.id.clone()).collect();
                }
                let mut held = vec![];
                // The bar shown: its eight abilities (the player arranges them, N).
                let bar_ids: Vec<Option<String>> =
                    host.player(who).map_or(vec![None; bars::SLOTS], |p| {
                        p.kit.bars.slots[bar_shown].to_vec()
                    });
                // Where a left click landed this frame (resolved once the bodies are known).
                let mut click_at: Option<Vec2> = None;
                if !demo && !paused {
                    // Still send key releases if the player opened chat while moving.
                    let empty = chatting.then(Input::default);
                    let input = empty.as_ref().unwrap_or(&frame.input);
                    let yaw = host.player(who).map_or(0.0, |p| p.yaw_deg);
                    for i in controls
                        .intents(input, frame.dt, yaw, &mut cam, &keys, look_speed, invert_y)
                    {
                        session.act(&mut host, who, i);
                    }
                    click_at = click.update(
                        input.mouse_clicked(MouseButton::Left),
                        input.mouse_down(MouseButton::Left),
                        input.mouse_down(MouseButton::Right),
                        input.cursor(),
                        frame.dt,
                    );
                    let (fight_keys, h) = combat_intents(input, esc, &bar_ids, auto_attack, &keys);
                    held = h;
                    // While the bars are being arranged, their keys cast nothing.
                    let fight_keys: Vec<Intent> = fight_keys
                        .into_iter()
                        .filter(|i| !(bar_ui.open && matches!(i, Intent::UseAbility(_))))
                        .collect();
                    for i in fight_keys {
                        match i {
                            // A portal spell: first the place it goes to.
                            Intent::UseAbility(id) if portal_spells.contains(&id) => {
                                portal_menu = Some(id)
                            }
                            Intent::UseAbility(id) if illusion_spells.contains(&id) => {
                                illusion_menu = Some(id)
                            }
                            i => session.act(&mut host, who, i),
                        }
                    }
                    // The wheel zooms only when no list, map or window is under the pointer.
                    let scroll = frame.ui.wheel_for_game();
                    cam.distance = (cam.distance * (-scroll * 0.003).exp()).clamp(2.0, 14.0);
                }

                parts.mark(world, "sky and ability bar");
                // 2. Engine carries out the host's move orders: the player...
                let order = host.move_order(who).ok_or_else(|| bad("the player left"))?;
                if let Some(to) = order.teleport {
                    // (Beside the trunk or rock, should the way end inside one.)
                    let to = world
                        .free_place(Vec3::from_array(to), land::BODY_RADIUS_M)
                        .to_array();
                    world.set_place(
                        me,
                        Place::new(to[0], to[1] + 0.05, to[2])
                            .with_yaw_deg(order.yaw_deg)
                            .with_scale(drawn_scale),
                    )?;
                    // Far away (got up at home after dying): its ground may not be
                    // loaded yet, and a character there would fall through the world.
                    let at = Vec3::from_array(to);
                    let ground = solvane_game::arrival::ground_loaded(world, at);
                    if !ground {
                        ground_waits += 1;
                        solvane_game::glog!(
                            "solvane: put down at {:.0} {:.0}: waiting for the ground there",
                            at.x,
                            at.z
                        );
                    }
                    arrival.put(world, me, at, ground, walker(scale))?;
                }
                if let Some(at) = arrival.held_at() {
                    let ground = solvane_game::arrival::ground_loaded(world, at);
                    arrival.tick(world, me, ground, frame.dt)?;
                }
                world.report("waits for the ground after being put down", ground_waits);
                if !arrival.waiting() {
                    world.walk(me, Vec3::from_array(order.velocity))?;
                    if let Some(up) = order.jump_mps {
                        world.jump(me, up)?;
                    }
                }
                // The body turns smoothly towards the facing (fast, but not a snap).
                let turn = angle_diff(order.yaw_deg, drawn_yaw);
                drawn_yaw += turn.clamp(-720.0 * frame.dt, 720.0 * frame.dt);
                let mut feet = world.world_transform(me)?.w_axis.truncate();
                // Never inside a trunk, a rock or a fence (one that streamed in
                // round the player): out beside it.
                if world.solid_blocks(feet, 0.05) {
                    feet = world.free_place(feet, land::BODY_RADIUS_M);
                    stepped_out += 1;
                }
                world.report("stepped out of solids", stepped_out);
                // Through an open doorway: Engine moves the walker (chest high, so the
                // sill does not catch the feet) and turns it as the far end faces.
                let mut chest = feet + Vec3::Y;
                let mut turned = drawn_yaw;
                if !arrival.waiting() && world.travel(&mut chest, &mut turned).is_some() {
                    let turn = angle_diff(turned, drawn_yaw);
                    // Out of the far end a step clear of its plane (one space: Engine
                    // sets no step back), still moving as before, turned with the door.
                    let y = turned.to_radians();
                    let moving =
                        Quat::from_rotation_y(turn.to_radians()) * Vec3::from_array(order.velocity);
                    let away = Vec3::new(moving.x, 0.0, moving.z)
                        .try_normalize()
                        .unwrap_or(Vec3::new(y.sin(), 0.0, y.cos()));
                    feet = chest - Vec3::Y + away * 0.5;
                    feet.y -= gate_sink;
                    // The far end may stand on a slope (Beacon Hill): coming out
                    // uphill, or from lower ground at the near end, the feet can be
                    // inside the hillside, and a character there never stands or
                    // moves (Arnd, 2026-12-10). Out on top of it.
                    feet = solvane_game::arrival::out_of_the_ground(
                        world,
                        me,
                        feet,
                        map_towns.ground_under(feet.to_array()),
                    );
                    world.walk(me, moving)?;
                    drawn_yaw = turned;
                    cam.yaw += turn;
                    session.act(
                        &mut host,
                        who,
                        Intent::Face {
                            yaw_deg: order.yaw_deg + turn,
                        },
                    );
                    last_feet = None;
                    crossed += 1;
                    crossed_at = Some(now);
                    sounds.portal_step(world, feet + Vec3::Y)?;
                    solvane_game::glog!(
                        "solvane: through a doorway to {:.0} {:.0}",
                        feet.x,
                        feet.z
                    );
                }
                // Inside a dungeon the eye opens up less than outside (its looks
                // file), so the dark between two fires stays dark.
                let carved = continent
                    .dungeons
                    .iter()
                    .zip(&dungeon_looks)
                    .find(|(w, _)| w.open((feet + Vec3::Y).to_array()) > 0.);
                let inside = carved
                    .filter(|_| continent.height(feet.x, feet.z) - feet.y > 6.0)
                    .map(|(w, looks)| (w.is_walk_in(), looks.eye_brighter_stops));
                // A belt lantern and one local fire suffice in a small enclosed cave.
                // Do not pay for distant town lamp shadows through the roof.
                if matches!(inside, Some((true, _))) {
                    if outdoor_shadows.is_none() {
                        let budget = world.lamp_shadow_budget();
                        outdoor_shadows = Some(budget);
                        world.set_lamp_shadow_budget(budget.min(2));
                    }
                } else if let Some(budget) = outdoor_shadows.take() {
                    world.set_lamp_shadow_budget(budget);
                }
                if let (Some((_, cap)), Some(eye)) = (inside, world.eye_adaptation()) {
                    let (darker, brighter) = eye.range_stops();
                    let eye = eye.range(-darker, brighter.min(cap))?;
                    let dark = if lights_ab.dark_eye {
                        -1.0
                    } else {
                        eye.compensation_stops()
                    };
                    world.set_eye_adaptation(Some(eye.compensation(dark)?));
                }
                parts.mark(world, "moving");
                memory_log.sample(world, now, feet, || memory_log::TownMemory {
                    pressure: towns.vram_pressure(),
                    posts: folk.givers().len(),
                    actors: folk.givers().iter().filter(|g| g.entity.is_some()).count(),
                });
                parts.mark(world, "memory sample");
                // (A town at the far end of a portal is seen through it: it comes in the same way.)
                let mut near_towns = vec![feet];
                near_towns.extend(doorways.far_eyes());
                if let Some(id) = towns.update(world, &near_towns)? {
                    let a = towns.arrivals();
                    solvane_game::glog!(
                "solvane: the town {id} came in over {} frames, by {now:.1} s (worst slice {:.1} ms; lights, livestock, cats, smoke {:.1?} ms)",
                a.frames, a.worst_slice_ms, a.last_steps_ms
            );
                    folk_come(&mut folk, &towns, &id)?;
                    if let Some(p) = towns.planned_of(&id) {
                        sounds.town_drawn(&p.plan, towns.fires_inside(&id), &|x, z| {
                            continent.height(x, z)
                        });
                    }
                }
                // Towns everyone has gone far from leave the world, their folk and
                // sounds with them (they come back when someone returns).
                for id in towns.take_gone() {
                    solvane_game::glog!("solvane: the town {id} left the world, by {now:.1} s");
                    folk.town_gone(world, &id);
                    if let Some(p) = towns.planned_of(&id) {
                        sounds.town_gone(world, &p.plan);
                    }
                    towns_left += 1;
                }
                parts.mark(world, "town arrivals");
                hinges.update(world, &towns, &host, frame.dt)?;
                parts.mark(world, "hinged doors");
                world.report("towns that left the world", towns_left);
                world.report("towns in the world", towns.drawn() as u32);
                {
                    let a = towns.arrivals();
                    world.report("towns that came in while playing", a.towns);
                    world.report("frames that took a slice of a town", a.frames);
                    world.report("worst town slice (ms)", format!("{:.1}", a.worst_slice_ms));
                    world.report(
                        "town last steps: lights, livestock, cats, smoke (ms)",
                        format!("{:.1?}", a.last_steps_ms),
                    );
                    if towns_arrive && now > 4.6 {
                        world.check("the start's town came in while the game ran", a.towns >= 1);
                    }
                }
                parts.mark(world, "towns");
                // The GM gate's destinations, as they are worked out.
                gate.poll(&mut host, &wildlife).map_err(bad)?;
                parts.mark(world, "gate");
                // The towns' people with a function at their posts, where the host can find them.
                {
                    near_towns.push(world.camera().eye());
                    roster.sync(
                        &mut folk,
                        played_s,
                        matches!(session, Session::Solo) || companion,
                    );
                    folk.tick(world, &near_towns, towns.vram_pressure(), &|x, z| {
                        continent.height(x, z)
                    })?;
                    // A drawn town's watch: its guards join the host's world once
                    // (a guest's host has them already) and sleep while nobody is near.
                    for w in folk.take_watches() {
                        if session.guest() || host.is_mirror() {
                            continue;
                        }
                        let camp = watch_camp(rules, &w).map_err(bad)?;
                        solvane_game::camps::spawn(
                            &mut host,
                            vec![camp],
                            &creature_models.looks,
                            |x, z| continent.height(x, z),
                            &camp_ground,
                        )
                        .map_err(bad)?;
                    }
                    parts.mark(world, "townsfolk");
                    for g in folk.givers().iter().filter(|g| roster.at(&g.id).is_none()) {
                        host.set_quest_person(&g.id, g.feet.to_array());
                    }
                    talk_near = folk
                        .givers()
                        .iter()
                        .filter(|g| g.entity.is_some() || roster.at(&g.id).is_none())
                        .map(|g| {
                            (
                                solvane_game::host::interaction_distance(
                                    g.feet.to_array(),
                                    feet.to_array(),
                                ),
                                g,
                            )
                        })
                        .filter(|(d, _)| *d <= solvane_game::host::TALK_M)
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                        .map(|(_, g)| g.id.clone());
                    world.report("quest_givers", folk.givers().len());
                    let (guards, up) = (host.mobs())
                        .filter(|m| host.camps().get(m.camp).is_some_and(|c| c.watch.is_some()))
                        .fold((0u32, 0u32), |(n, up), m| (n + 1, up + u32::from(!m.gone)));
                    world.report("watch_guards", format!("{up} up of {guards}"));
                    if watch_demo || faction_demo {
                        // The nearest guard: a short step, on land already streamed in.
                        let first = (host.mobs())
                            .filter(|m| !m.gone)
                            .filter(|m| host.camps().get(m.camp).is_some_and(|c| c.watch.is_some()))
                            .min_by(|a, b| {
                                let d = |m: &solvane_game::host::Mob| {
                                    Vec3::from_array(m.home).distance(feet)
                                };
                                d(a).total_cmp(&d(b))
                            })
                            .map(|m| (m.home, m.home_yaw));
                        // Its fellow at the same post (within 8 m), if it has one:
                        // the player stands before the pair, so both are in view.
                        let home = first.map(|(home, _)| {
                            let mate = (host.mobs())
                                .filter(|m| !m.gone && m.home != home)
                                .filter(|m| {
                                    host.camps().get(m.camp).is_some_and(|c| c.watch.is_some())
                                })
                                .map(|m| m.home)
                                .find(|h| {
                                    Vec3::from_array(*h).distance(Vec3::from_array(home)) < 8.0
                                });
                            mate.map_or(home, |h| {
                                [(home[0] + h[0]) / 2.0, home[1], (home[2] + h[2]) / 2.0]
                            })
                        });
                        if let (None, Some((_, yaw)), Some(home)) = (watch_stood, first, home) {
                            // In front of the post, facing it.
                            let r = yaw.to_radians();
                            let distance = if faction_demo { 3.0 } else { 8.0 };
                            let (x, z) =
                                (home[0] + r.sin() * distance, home[2] + r.cos() * distance);
                            let at = [x, continent.height(x, z) + 0.05, z];
                            if !forest_start {
                                world.report(
                                    "watch_player_put",
                                    format!("{x:.1} {:.1} {z:.1}", at[1]),
                                );
                                host.put_player(who, at, yaw + 180.0);
                            }
                            // A shot of the watch standing: the player is not one
                            // of theirs everywhere (an Iron Tusk guard rightly cuts
                            // down a stranger), so the watch looks past the camera.
                            if watch_demo {
                                host.apply_intent(
                                    who,
                                    solvane_game::intent::Intent::Cheat(
                                        solvane_game::intent::Cheat::AggroOff(true),
                                    ),
                                );
                            }
                            watch_stood = Some(now);
                        }
                        world.check(
                            "a town's watch stands within a minute",
                            now < 60.0 || watch_stood.is_some(),
                        );
                    }
                    world.report(
                        "folk_towns",
                        folk.towns().into_iter().collect::<Vec<_>>().join(" "),
                    );
                    for (people, s) in &folk.dressed_s {
                        world.report(format!("folk_dressed_s {people}"), format!("{s:.1}"));
                    }
                }
                let (hour, _) = SkyClock::sky_of(&rules.world, clock_s);
                let daylight = solvane_game::town_cats::daylight(hour);
                towns.tick_landmarks(world, if frozen { 0. } else { frame.dt })?;
                towns.tick_animals(world, frame.dt, feet, daylight)?;
                solvane_game::towns::set_window_daylight(world, daylight)?;
                parts.mark(world, "townsfolk");
                // The host's machine runs the herds (round its own player; animals
                // near any player are in the fight); a guest draws the host's.
                let wild = if session.guest() {
                    wildlife.update_guest(world, &host, frame.dt)?
                } else {
                    let others: Vec<&solvane_game::host::Avatar> = host
                        .players()
                        .filter(|(w, _)| *w != who)
                        .map(|(_, p)| p)
                        .collect();
                    let mut all = vec![feet];
                    all.extend(others.iter().map(|p| Vec3::from_array(p.feet)));
                    // Who walks past unnoticed (the cheat Aggro Off).
                    let unseen = |unit| host.fight().unnoticed(unit);
                    let mut unnoticed = vec![host.player(who).is_some_and(|p| unseen(p.unit))];
                    unnoticed.extend(others.iter().map(|p| unseen(p.unit)));
                    wildlife.update(world, &mut host, &all, &unnoticed, frame.dt)?
                };
                world.report("wild groups", wild.groups as u32);
                world.report("wild animals", wild.animals as u32);
                world.report("wild units", wild.units as u32);
                world.report("wild alarms", wild.alarms as u32);
                world.report("wild dead", wild.dead as u32);
                parts.mark(world, "wildlife");
                {
                    let movers: Vec<Vec3> = std::iter::once(feet)
                        .chain(mob_bodies.values().map(|b| b.feet))
                        .chain(wildlife.movers())
                        .collect();
                    let hour = SkyClock::sky_of(&rules.world, clock_s).0;
                    let small = ambient.update(world, feet, hour, &movers, frame.dt)?;
                    world.report("butterflies", small.butterflies as u32);
                    world.report(
                        "songbirds",
                        (small.birds_on_ground + small.birds_flying) as u32,
                    );
                    world.report("bird takeoffs", small.takeoffs as u32);
                    world.report("fireflies", small.firefly_patches as u32);
                    world.report("moths", small.moths as u32);
                }
                parts.mark(world, "small life");
                if let Some(pw) = pocket_world.as_mut() {
                    pw.update(
                        world,
                        world.camera().eye(),
                        hour,
                        weather_sys.last_state().star_ash_intensity,
                        frame.dt,
                    )?;
                }
                parts.mark(world, "pockets");
                // Wonders: their living lights near the player, and whether one
                // came into sight (map, the book, a little experience).
                if let Some(w) = wonders.as_mut() {
                    // Every player, and the camera (as if feet a metre under it):
                    // nothing drifts into the view from up close.
                    let movers: Vec<Vec3> = host
                        .players()
                        .map(|(_, p)| Vec3::from_array(p.feet))
                        .chain(std::iter::once(world.camera().eye() - Vec3::Y))
                        .collect();
                    w.update(world, feet, &movers, frame.dt)?;
                    let stats = w.stats();
                    world.report("wonder_lights_awake", stats.drifters as u32);
                    world.report("wonder_lamps", stats.lamps as u32);
                    let known = host
                        .player(who)
                        .map(|p| p.kit.discovered.clone())
                        .unwrap_or_default();
                    let seen: Vec<_> = w
                        .in_sight(feet + Vec3::Y * 1.6, &known)
                        .into_iter()
                        .cloned()
                        .collect();
                    for site in seen {
                        charting.mark_found(&site.id, [site.centre.x, site.centre.z], 12.0);
                        if host.discover_with_xp(who, &site.id, &site.name, site.xp) {
                            wonders_ui.show(&site.id);
                            combat_hud.say(
                                format!(
                                    "A wonder: {} ({}). Written into your Wonders book ({}).",
                                    site.name, site.kind_name, wonders_ui.key
                                ),
                                "gold",
                            );
                        }
                    }
                    let found = w.sites.iter().filter(|s| known.contains(&s.id)).count();
                    world.report("wonders_found", found as u32);
                }
                parts.mark(world, "wonders");
                // The air of the place (its bed, birds, a forge near) and who calls.
                {
                    use engine::critters::Habitat;
                    let (town, room) = sounds.town_at(feet);
                    let habitat = ambient.habitat(feet.x, feet.z);
                    let land = solvane_game::sounds::wild_land(
                        habitat == Habitat::Water,
                        matches!(habitat, Habitat::Wood | Habitat::WoodEdge),
                        continent.lake_distance(feet.x, feet.z),
                        continent.coast_distance(feet.x, feet.z),
                    );
                    let roofed = cam.indoors > 0.5;
                    let place = solvane_game::sounds::Place {
                        hour,
                        roofed,
                        town,
                        room: room.filter(|_| roofed),
                        land,
                    };
                    sounds.update(world, feet, &place, frame.dt)?;
                    if sounds.calls_due(frame.dt) {
                        let callers = solvane_game::sounds::callers(
                            &host,
                            &towns,
                            &wildlife,
                            sounds.book(),
                            feet,
                            &|x, z| continent.height(x, z),
                        );
                        sounds.calls(world, feet, &callers)?;
                    }
                    let st = sounds.stats;
                    world.report("sounds_played", st.played);
                    world.report("sound_beds", st.beds);
                    world.report("sound_calls", st.calls + st.spots);
                    world.report("sounds_of_the_fight", st.fight);
                    world.report("sound_sources", st.sources);
                    world.report("muted", world.audio().muted());
                }
                parts.mark(world, "sounds");
                if let Some(l) = towns.livestock() {
                    let (herds, animals) = l.herds().counts();
                    world.report("herds", herds);
                    world.report("farm animals", animals);
                }
                if let Some(c) = towns.cats() {
                    let all: Vec<CatView> = c.cats().cats().collect();
                    world.report("cats", all.len());
                    let perched = all.iter().filter(|v| v.perched.is_some()).count();
                    let asleep = (all.iter())
                        .filter(|v| v.activity == CatActivity::Sleeping)
                        .count();
                    world.report("cats perched", perched);
                    world.report("cats asleep", asleep);
                    let mut coats: Vec<&str> = all.iter().map(|v| c.coat(v)).collect();
                    coats.sort_unstable();
                    world.report("cat coats", coats.join(" "));
                    let on_land = all.iter().all(|v| v.at.is_finite());
                    world.check("cats stand on the land", on_land);
                }
                world.set_place(
                    me,
                    Place::new(feet.x, feet.y, feet.z)
                        .with_yaw_deg(drawn_yaw)
                        .with_scale(drawn_scale),
                )?;

                parts.mark(world, "animals");
                humanoids.tick(&mut creature_models)?;
                // Humanoid camps a player draws near are dressed on a thread well
                // before they wake (220 m), so waking them costs the frame nothing.
                if frame.first
                    || (frame.time * 2.0).floor() != ((frame.time - frame.dt) * 2.0).floor()
                {
                    let near: Vec<[f32; 3]> = host.players().map(|(_, a)| a.feet).collect();
                    for (c, camp) in host.camps().iter().enumerate() {
                        let at = host
                            .patrol(c)
                            .map_or([camp.at[0], 0.0, camp.at[1]], |p| p.at);
                        if near
                            .iter()
                            .any(|p| (p[0] - at[0]).hypot(p[2] - at[2]) < HUMANOID_PREPARE_M)
                        {
                            for m in &camp.mobs {
                                humanoids.prepare(&m.creature)?;
                            }
                        }
                    }
                }
                world.report("humanoid_looks", humanoids.made);
                let (awake, sleepy) = host.camps_awake();
                world.report("world_camps_awake", format!("{awake} of {sleepy}"));
                // Named rares up in the world now (host_named.rs).
                world.report("named_up", host.named_up().join(", "));
                // ... and the mobs, on the land (they never fall through it).
                let mut mobs_held = 0u32;
                let viewer_level = host.player(who).map_or(kit.level, |p| p.kit.level);
                let units: Vec<UnitId> = host.mobs().map(|m| m.unit).collect();
                for u in units {
                    let Some(m) = host.mob(u).cloned() else {
                        continue;
                    };
                    if m.wild.is_some() {
                        // Wild animals are drawn by the wildlife (their herds).
                        continue;
                    }
                    if m.gone {
                        if let Some(mut b) = mob_bodies.remove(&u) {
                            for h in b.held {
                                world.despawn(h);
                            }
                            b.fx.remove(world);
                            world.despawn(b.entity);
                        }
                        continue;
                    }
                    // A humanoid waits for its faction's looks to be dressed.
                    if !mob_bodies.contains_key(&u)
                        && !humanoids.want(&m.creature, &mut creature_models)?
                    {
                        continue;
                    }
                    if let std::collections::btree_map::Entry::Vacant(slot) = mob_bodies.entry(u) {
                        let models = creature_models.looks.models_of(&m.creature).map_err(bad)?;
                        let model = models[m.variant % models.len()].clone();
                        let cm = &creature_models.models[&model];
                        // On the land, on a dungeon's floor or afloat, as when it moves.
                        let at =
                            Vec3::new(m.feet[0], map_towns.body_y(m.feet, cm.height_m), m.feet[2]);
                        let e = world.spawn_animated_shared(
                            cm.model.clone(),
                            Place::new(at.x, at.y, at.z)
                                .with_yaw_deg(m.yaw_deg)
                                .with_scale(cm.scale),
                        )?;
                        let graph = creature_models.mob_graph(&model, &m, host.fight().unit(u));
                        world.set_anim_graph(e, graph)?;
                        let held = humanoids.outfit(world, e, &model)?;
                        slot.insert(MobBody {
                            con: None,
                            entity: e,
                            model,
                            feet: at,
                            stride: MobStride::default(),
                            held,
                            fx: Default::default(),
                        });
                    }
                    // A visible mob can outlive a level change or a co-op rejoin.
                    let body = mob_bodies.get_mut(&u).expect("spawned above");
                    let con = Con::between(rules, viewer_level, m.level);
                    if body.con != Some(con) {
                        let cm = &creature_models.models[&body.model];
                        world.set_label(
                            body.entity,
                            Label::new(m.name.clone())
                                .size(14.0)
                                .color(con.color())
                                .above(cm.height_m + 0.35)
                                .max_distance(45.0),
                        )?;
                        body.con = Some(con);
                    }
                    let play_dt = if frozen { 0.0 } else { frame.dt };
                    // A guest's mobs run where the host says they are.
                    let o = if host.is_mirror() {
                        let at = mob_bodies.get(&u).expect("spawned above").feet.to_array();
                        host.follow_order(u, at, frame.dt)
                    } else {
                        host.mob_order(u, play_dt)
                    };
                    let Some(o) = o else {
                        continue;
                    };
                    let mb = mob_bodies.get_mut(&u).expect("spawned above");
                    // Round trunks, rocks, fences and walls (a guest's mobs go
                    // where the host's already went).
                    let step = Vec3::new(o.velocity[0], 0.0, o.velocity[2]) * frame.dt;
                    let (mut f, held) = match o.teleport {
                        Some(t) => (Vec3::from_array(t) + step, false),
                        None if host.is_mirror() => (mb.feet + step, false),
                        None => land::walk_body(
                            world,
                            mb.feet,
                            o.velocity,
                            frame.dt,
                            land::BODY_RADIUS_M,
                        ),
                    };
                    mobs_held += held as u32;
                    // A mob that stands still keeps its ground.
                    if f.x != mb.feet.x || f.z != mb.feet.z || o.teleport.is_some() {
                        // On the ground; in deep water it swims after you, back and head out.
                        let tall = creature_models.models[&mb.model].height_m;
                        f.y = map_towns.body_y(f.to_array(), tall);
                    }
                    let speed =
                        mb.stride
                            .advance(f - mb.feet, play_dt, o.velocity, o.teleport.is_some());
                    mb.feet = f;
                    let scale = creature_models.models[&mb.model].scale;
                    world.set_place(
                        mb.entity,
                        Place::new(f.x, f.y, f.z)
                            .with_yaw_deg(o.yaw_deg)
                            .with_scale(scale),
                    )?;
                    if !host.is_mirror() {
                        host.report_mob(u, f.to_array(), held);
                    }
                    world.set_anim_value(mb.entity, "speed", speed)?;
                    let unit = host.fight().unit(u);
                    let alive = unit.alive();
                    world.set_anim_flag(mb.entity, "dead", !alive)?;
                    let look = &creature_models.looks.models[&mb.model];
                    mb.fx.update(
                        world,
                        mb.entity,
                        creature_models.looks.volumes_of(&m.creature, &mb.model),
                        f,
                        o.yaw_deg,
                        look.scale,
                        alive,
                        frame.time,
                        frame.dt,
                        u as u32,
                    )?;
                    // What it is doing in its camp (sitting, sleeping, on watch).
                    creature_models.show_act(world, mb.entity, &mb.model, o.act)?;
                    if let Some(a) = &look.awakening {
                        a.show(world, mb.entity, &m, unit)?;
                    }
                    if !o.act.is_idle() {
                        camp_acts_seen.insert(o.act.id());
                    }
                    let on_patrol = host.mob(u).is_some_and(|m| host.patrol(m.camp).is_some());
                    if on_patrol && o.act == solvane_rules::world_rules::LifeAct::Walk && alive {
                        patrol_walk_frames += 1;
                        patrol_walk_stalls += (speed < 0.3) as u32;
                    }
                    // Nobody walks through a cook fire.
                    if host.fight().unit(u).alive() {
                        world.check(
                            "mobs keep out of the camp fires",
                            camp_fires.iter().all(|c| c.distance(f) > 0.6),
                        );
                    }
                    if let Some(s) = world.anim_state(mb.entity) {
                        mob_states_seen.insert(s.to_string());
                        if look.awakening.is_some() {
                            if let Some(walk) = &mut keep_walk {
                                walk.sentry_states.insert(s.to_string());
                            }
                        }
                    }
                }

                parts.mark(world, "mobs");
                let pet_dt = if frozen { 0.0 } else { frame.dt };
                if let Some(line) =
                    pets.draw(world, &host, &creature_models, &map_towns, pet_dt, my_unit)?
                {
                    combat_hud.say(line, "gold");
                }
                if let Some(script) = summoning.as_mut() {
                    script.check(world, &host, my_unit, &pets);
                }
                parts.mark(world, "pets");
                world.report("mobs held by solids", mobs_held);
                far_life.tick(
                    world,
                    &host,
                    &creature_models,
                    &continent,
                    feet.to_array(),
                    frame.time,
                )?;
                world.report("far_bodies", far_life.shown() as u32);
                world.report("far_meshes", far_life.crowds() as u32);
                parts.mark(world, "far bodies");

                // ... and the other players (co-op), where the world last saw them.
                if session.active() || others.count() > 0 {
                    others.update(world, rules, &host, who, frame.dt)?;
                    world.report("other_players_drawn", others.count());
                    world.report("other_players_made", others.made);
                }

                parts.mark(world, "other players");
                // 3. ... and reports back.
                let mut state = world.character(me).unwrap_or_default();
                // On a wall is out of the water (Engine keeps the last swim report).
                if state.climbing || state.mantling {
                    state.swimming = false;
                    state.head_under = false;
                }
                host.guest_breath(frame.dt);
                host.report_motion(
                    who,
                    Motion {
                        feet: feet.to_array(),
                        grounded: state.grounded,
                        velocity: state.velocity.to_array(),
                        swimming: state.swimming,
                        under: state.head_under,
                        climb: solvane_game::host::Climbing {
                            climbing: state.climbing,
                            mantling: state.mantling,
                            wall_yaw_deg: solvane_game::host::yaw_into_wall(
                                state.wall_normal.x,
                                state.wall_normal.z,
                            ),
                        },
                    },
                );
                match &mut session {
                    // A guest says where it went; the host's other players are where they say.
                    Session::Guest(g) => g.report(&host, now),
                    Session::Hosting(_) => {
                        let guests: Vec<PlayerId> = host
                            .players()
                            .map(|(w, _)| w)
                            .filter(|w| *w != who)
                            .collect();
                        for w in guests {
                            let _ = host.move_order(w);
                        }
                    }
                    Session::Solo => {}
                }
                let speed = Vec3::new(state.velocity.x, 0.0, state.velocity.z).length();
                let back = host.player(who).is_some_and(|p| p.forward < 0.0);
                let me_unit = host.fight().unit(my_unit);
                let (in_fight, dead) = (me_unit.engaged(), !me_unit.alive());
                let me_meditating = me_unit.meditating();
                if faction_demo {
                    world.check(
                        "the starter remains alive and out of combat",
                        !in_fight && !dead,
                    );
                    let id = if forest_start {
                        "oakhaven_militia"
                    } else {
                        "valenport_guard"
                    };
                    world.report("starter_standing", host.standing_of(who, id));
                    if let Some(t) = watch_stood {
                        let nearest = host
                            .mobs()
                            .filter(|m| {
                                m.faction.as_deref() == Some(id)
                                    && !m.gone
                                    && host.fight().unit(m.unit).alive()
                                    && host.camps().get(m.camp).is_some_and(|c| c.watch.is_some())
                            })
                            .map(|m| Vec3::from_array(m.feet).distance(feet))
                            .fold(9999.0_f32, f32::min);
                        world.report("nearest_watch_m", nearest);
                        world.check(
                            "the starter meets the live watch",
                            now < t + 2.0 || nearest < if forest_start { 50.0 } else { 6.0 },
                        );
                        world.report("watch_seconds", now - t);
                        if let Some((stairs, merchant, (from, to, yaw))) = approach {
                            let elapsed = now - t;
                            if walk_step == 0 && elapsed >= 3.0 {
                                if stairs {
                                    host.put_player(who, from.to_array(), yaw);
                                }
                                walk_step = 1;
                            }
                            if walk_step == 1 && elapsed >= 4.0 && !arrival.waiting() {
                                host.apply_intent(
                                    who,
                                    Intent::Move {
                                        forward: 1.0,
                                        right: 0.0,
                                    },
                                );
                                walk_step = 2;
                            }
                            let remaining = (to - feet).dot((to - from).normalize());
                            if walk_step == 2 && remaining < 0.25 {
                                host.apply_intent(
                                    who,
                                    Intent::Move {
                                        forward: 0.0,
                                        right: 0.0,
                                    },
                                );
                                walk_step = 3;
                            }
                            if let Some(keeper) = merchant.filter(|_| walk_step == 3) {
                                let stock = host
                                    .counter(who, keeper)
                                    .ok()
                                    .and_then(|_| host.stall(keeper))
                                    .map_or(0, |s| s.wares.len());
                                world.report("pineward_stock", stock);
                                world.check(
                                    "the resident can trade inside the tree house",
                                    elapsed < 12.0
                                        || (stock > 0 && talk_near.as_deref() == Some(keeper)),
                                );
                            }
                            world.report("pineward_remaining_m", remaining);
                            world.report("pineward_height_error_m", feet.y - to.y);
                            world.check(
                                "the starter reaches the end of the Pineward route",
                                elapsed < 12.0_f32.max(5.0 + from.distance(to) / 4.0)
                                    || (walk_step == 3 && feet.distance(to) < 1.0),
                            );
                        } else if !landscape && !faction_opened && now > t + 6.0 {
                            quest_ui.show_faction(id);
                            faction_opened = true;
                        }
                    }
                }
                if let Some(walk) = &mut keep_walk {
                    if !arrival.waiting() {
                        walk.step(world, &mut host, who, frame.dt);
                    }
                }
                if let Some(walk) = &mut harbour_walk {
                    if !arrival.waiting() {
                        walk.step(world, &mut host, who, frame.dt);
                    }
                }
                if let Some(walk) = &mut hollow_walk {
                    if !arrival.waiting() {
                        walk.step(world, &mut host, who, frame.dt);
                    }
                }
                last_fight = in_fight;
                rig.drive(
                    world,
                    me,
                    if state.grounded {
                        speed
                    } else {
                        speed.max(0.5)
                    },
                    back,
                    in_fight,
                    dead,
                    bodies::Afloat {
                        swimming: state.swimming,
                        under: state.head_under,
                    },
                    bodies::OnWall::of(&state),
                    me_meditating,
                )?;

                parts.mark(world, "reports");
                // 4. Events: clips start now; the rest goes on stage and shows
                // when the blow lands.
                let events = host.take_events();
                let guiding = !demo && !front_demo && !hide_hud;
                let mut guide = solvane_game::field_guide::Context::default();
                for e in &events {
                    if let Some(c) = character.as_mut().filter(|_| guiding) {
                        field_guide.event(&mut c.guide, &e.event, who, my_unit, |id| {
                            host.mob(id).is_some()
                        });
                    }
                    loot_click.on_event(e, who);
                    party_ui.on_event(&e.event, now);
                    if let Some(c) = swim_check.as_mut() {
                        c.saw(&e.event, who);
                    }
                    if let Some(c) = death_check.as_mut() {
                        c.saw(&e.event, who);
                    }
                    doorways.on_event(world, &e.event, now)?;
                    quest_ui.on_event(&e.event, who, &quest_book, now);
                    trade_ui.on_event(&e.event, who, now);
                    trade_ui.on_exchange_event(&e.event, who, now);
                    if let Some((line, style)) =
                        solvane_game::trade_ui::exchange_line(&e.event, who, |p| {
                            host.player(p).map_or("Someone".into(), |a| a.name.clone())
                        })
                    {
                        combat_hud.say(line, style);
                    }
                    trade_check.saw(&e.event, who);
                    services_check.saw(&e.event, who);
                    // A room at an inn, rented alone: the night passes.
                    if let Event::Served {
                        who: w,
                        morning: true,
                        ..
                    } = &e.event
                    {
                        if *w == who && !session.active() {
                            clock_s = SkyClock::next_hour(
                                &rules.world,
                                clock_s,
                                rules.services.room.wake_hour as f64,
                            );
                        }
                    }
                    if let Some(p) = host.player(who) {
                        aug_ui.on_event(&e.event, who, &p.inventory.owner.class, now);
                        let sheet = host.fight().unit(p.unit).sheet();
                        let names = |id: &str| {
                            (sheet.abilities.iter())
                                .find(|a| a.id == id)
                                .map_or(id.to_string(), |a| a.name.clone())
                        };
                        bar_ui.on_event(&e.event, who, &names, now);
                    }
                }
                for e in &events {
                    let Event::Fight(fe) = &e.event else { continue };
                    others.on_fight_event(world, fe)?;
                    match fe {
                        FightEvent::Swing { unit, .. } if *unit == my_unit => {
                            if !rig.swings.is_empty() && speed < 0.9 {
                                world.anim_trigger(me, &rig.swings[swing_n % rig.swings.len()])?;
                                swing_n += 1;
                            }
                        }
                        FightEvent::CastStarted { unit, ability, .. } if *unit == my_unit => {
                            if let Some(t) = rig.abilities.get(ability) {
                                world.anim_trigger(me, t)?;
                            }
                            casting = Some(ability.clone());
                        }
                        FightEvent::Used { unit, ability, .. } if *unit == my_unit => {
                            if casting.take().as_deref() != Some(ability.as_str()) {
                                if let Some(t) = rig.abilities.get(ability) {
                                    world.anim_trigger(me, t)?;
                                }
                            }
                        }
                        FightEvent::CastStopped { unit, .. } if *unit == my_unit => casting = None,
                        FightEvent::Swing { unit, .. } | FightEvent::Used { unit, .. } => {
                            if let Some(b) = mob_bodies.get(unit) {
                                world.anim_trigger(b.entity, "attack")?;
                            } else {
                                pets.attack(world, *unit)?;
                            }
                        }
                        FightEvent::Engaged { .. } => {
                            fight_started.get_or_insert(now);
                        }
                        _ => {}
                    }
                }
                let mut swing_times: BTreeMap<UnitId, f32> = mob_bodies
                    .iter()
                    .map(|(u, b)| (*u, creature_models.models[&b.model].hit_s))
                    .collect();
                let mut bodies = Bodies::default();
                pets.add_to(&mut bodies, &mut swing_times, &creature_models);
                swing_times.insert(my_unit, rig.swing_hit_s);
                bodies.units.insert(
                    my_unit,
                    Body {
                        entity: me,
                        alive: !dead,
                        height_m,
                    },
                );
                for (u, e, h) in others.units() {
                    bodies.units.insert(
                        u,
                        Body {
                            entity: e,
                            alive: host.fight().unit(u).alive(),
                            height_m: h,
                        },
                    );
                }
                for (u, b) in &mob_bodies {
                    let alive = host.fight().unit(*u).alive();
                    bodies.units.insert(
                        *u,
                        Body {
                            entity: b.entity,
                            alive,
                            height_m: creature_models.models[&b.model].height_m,
                        },
                    );
                }
                stage.push(
                    events,
                    now,
                    &Blows {
                        host: &host,
                        fx: &spell_fx,
                        rifts: &rifts,
                        bodies: &bodies,
                        swing: swing_times,
                    },
                );

                // A click on a unit: the living become the target; a dead mob is
                // `clicked_corpse` (looting it is the items' side).
                let view_px = Vec2::new(frame.width as f32, frame.height as f32);
                let ppp = frame.ui.ctx().pixels_per_point();
                let mut clicked_corpse: Option<UnitId> = None;
                if let Some(at) = click_at {
                    let targets = click_targets(world, &host, &bodies, &wildlife, my_unit);
                    if let Some(p) = click_pick(world, view_px, ppp, at, &targets, &bodies, me) {
                        if p.alive || host.mob(p.unit).is_none() {
                            session.act(&mut host, who, Intent::Target(Some(p.unit as u32)));
                        } else {
                            // loot: dead unit clicked
                            clicked_corpse = Some(p.unit);
                        }
                    }
                }
                // The items demo clicks its kill the way the mouse does: at the body on
                // the screen, through the same pick.
                if let Some(kill) = items_check.take_click() {
                    let targets = click_targets(world, &host, &bodies, &wildlife, my_unit);
                    let at = targets.iter().find(|p| p.unit == kill).and_then(|p| {
                        world.screen_point(p.feet + Vec3::Y * 0.15, view_px.x, view_px.y)
                    });
                    clicked_corpse = at
                        .and_then(|at| click_pick(world, view_px, ppp, at, &targets, &bodies, me))
                        .filter(|p| !p.alive)
                        .map(|p| p.unit);
                    world.report("demo corpse click", format!("{kill} -> {clicked_corpse:?}"));
                }
                // The demo clicks too: now and then on the chest of the bot's target,
                // which must pick that unit.
                if demo && ((frame.time * 60.0) as u64).is_multiple_of(20) {
                    let target = host.fight().unit(my_unit).target();
                    if let Some(t) = target.filter(|t| host.fight().unit(*t).alive()) {
                        let targets = click_targets(world, &host, &bodies, &wildlife, my_unit);
                        let chest = targets
                            .iter()
                            .find(|p| p.unit == t)
                            .map(|p| p.feet + Vec3::Y * p.height_m * 0.6);
                        let on_screen = chest
                            .filter(|c| c.distance(world.camera().eye()) < CLICK_RANGE_M - 5.0)
                            .and_then(|c| world.screen_point(c, view_px.x, view_px.y))
                            .filter(|p| {
                                p.x > 0.0 && p.y > 0.0 && p.x < view_px.x && p.y < view_px.y
                            });
                        if let Some(at) = on_screen {
                            clicks_tried += 1;
                            let got = click_pick(world, view_px, ppp, at, &targets, &bodies, me);
                            if got.map(|p| p.unit) == Some(t) {
                                clicks_right += 1;
                            }
                        }
                    }
                }
                let looking = solvane_game::bodies::look_at_targets(
                    world,
                    host.fight(),
                    &bodies,
                    &mut headless,
                );
                most_looking = most_looking.max(looking);
                // Where each unit's body is, for the sounds of this frame's events.
                let heard_at: BTreeMap<UnitId, Vec3> = (bodies.units.iter())
                    .filter_map(|(u, b)| {
                        let m = world.world_transform(b.entity).ok()?;
                        Some((*u, m.w_axis.truncate() + Vec3::Y * b.height_m * 0.6))
                    })
                    .collect();
                for e in stage.due(now) {
                    if let Some((line, tone)) = view::log_line(&host, who, &e) {
                        combat_hud.say(line, tone.style());
                    }
                    sounds.on_event(world, &e, &host, who, &|u| {
                        (heard_at.get(&u).copied())
                            .or_else(|| wildlife.body_feet(u).map(|f| f + Vec3::Y * 0.5))
                    })?;
                    match &e {
                        Event::Arrived { .. } => arrived += 1,
                        Event::Cheated { who: w, said } if *w == who => {
                            cheat_ui.said = said.clone()
                        }
                        Event::LevelUp { who: w, .. } if *w == who => {
                            levels_gained += 1;
                            if let Some(b) = bodies.get(my_unit) {
                                spell_fx.moment(world, "level_up", b);
                            }
                        }
                        Event::Fight(fe) => {
                            let played = spell_fx.played;
                            spell_fx.on_event(world, fe, &bodies, host.fight(), &mut rifts, now);
                            if let Some(review) = &mut spells {
                                review.event(world, fe, spell_fx.played > played);
                            }
                            bard_music.on_event(fe);
                            wildlife.on_fight_event(world, fe)?;
                            match fe {
                                FightEvent::Hit {
                                    target,
                                    amount,
                                    crit,
                                    user,
                                    cause,
                                    ..
                                } => {
                                    hits_seen += 1;
                                    let at = bodies.get(*target).map_or(feet, |b| {
                                        world
                                            .world_transform(b.entity)
                                            .map_or(feet, |m| m.w_axis.truncate())
                                            + Vec3::Y * b.height_m * 0.7
                                    });
                                    ambient.startle(at, 14.0);
                                    if *user == my_unit || *target == my_unit {
                                        let own = *target == my_unit;
                                        let head =
                                            head_of(world, &host, &bodies, &wildlife, *target, own);
                                        let kind = if *target == my_unit {
                                            NumberKind::Taken
                                        } else {
                                            NumberKind::Dealt
                                        };
                                        let cause = cause_name(&host, cause);
                                        numbers
                                            .push(*target, own, head, *amount, &cause, kind, *crit);
                                    }
                                    // A flinch for a heavy blow, added over any stance.
                                    let max = host.fight().max_hp(my_unit);
                                    if *target == my_unit && !dead {
                                        face.hurt(0.35 + 6.0 * amount / max.max(1.0));
                                    }
                                    if *target == my_unit
                                        && (*crit || *amount > max * 0.06)
                                        && !rig.flinches.is_empty()
                                        && !dead
                                    {
                                        world.anim_trigger(
                                            me,
                                            &rig.flinches[flinch_n % rig.flinches.len()],
                                        )?;
                                        flinch_n += 1;
                                    }
                                }
                                FightEvent::Healed {
                                    user,
                                    target,
                                    amount,
                                    crit,
                                    cause,
                                } if *user == my_unit || *target == my_unit => {
                                    let own = *target == my_unit;
                                    let head =
                                        head_of(world, &host, &bodies, &wildlife, *target, own);
                                    let cause = cause_name(&host, cause);
                                    numbers.push(
                                        *target,
                                        own,
                                        head,
                                        *amount,
                                        &cause,
                                        NumberKind::Heal,
                                        *crit,
                                    );
                                }
                                FightEvent::Died { unit, killer } => {
                                    if *unit == my_unit {
                                        player_died = true;
                                    } else {
                                        kills += 1;
                                        // (Not one mob of another faction killed.)
                                        if host.mob(*killer).is_none() {
                                            player_kills += 1;
                                        }
                                        if let Some(b) = bodies.get(*unit) {
                                            world.remove_label(b.entity);
                                        }
                                    }
                                }
                                FightEvent::Disengaged { unit } if *unit == my_unit => {
                                    if let Some(t0) = fight_started.take() {
                                        fight_s = now - t0;
                                    }
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
                let heard: Vec<Heard> = host
                    .players()
                    .map(|(id, p)| Heard {
                        unit: p.unit,
                        inventory: &p.inventory,
                        body: bodies.get(p.unit).map(|b| b.entity),
                        own: id == who,
                    })
                    .collect();
                bard_music.update(world, host.fight(), &heard, frame.dt);
                world.report("bard_weaves", bard_music.weaves());
                {
                    let region = &continent.map.regions[continent.region_index(feet.x, feet.z)].id;
                    let now = soundtrack::Now {
                        spot: Spot::at(
                            soundtrack.rules(),
                            &continent.map,
                            region,
                            feet,
                            cam.indoors > 0.5,
                        ),
                        phase: rules.world.time_of(clock_s).1,
                        fight: in_fight,
                        dead,
                        // A bard's weave is the music while it plays, and so is
                        // the travel song while it lingers.
                        live_music: f32::max(
                            if bard_music.weaves() > 0 { 1.0 } else { 0.0 },
                            travel.as_ref().map_or(0.0, TravelSong::heard),
                        ),
                    };
                    soundtrack.update(world, &now, frame.dt)?;
                    world.report("music", soundtrack.playing().map_or("silence", |t| &t.id));
                    world.report("music_battle", soundtrack.in_battle());
                }
                for e in world.take_anim_events() {
                    if e.name == "stroke" && e.entity == me {
                        sounds.stroke(world, feet + Vec3::Y * 1.3, 1.0)?;
                        if let Some(c) = swim_check.as_mut() {
                            c.stroke();
                        }
                    }
                    if e.name == "footstep" && state.grounded && e.entity == me {
                        steps += 1;
                        let on_road = match continent.patch_at(feet.x, feet.z) {
                            Some(_) => area
                                .road(feet.x, feet.z)
                                .is_some_and(|(d, w, _)| d < w * 0.5),
                            None => continent
                                .road_at(feet.x, feet.z)
                                .is_some_and(|r| r.distance < r.width_m * 0.5),
                        };
                        // What the foot comes down on: a floor, water, a street, a
                        // road, else the land's own cover.
                        use engine::critters::Habitat;
                        let paint = towns.map().paint(feet.x, feet.z);
                        let wet = (continent.water_level(feet.x, feet.z))
                            .is_some_and(|l| l > feet.y + 0.03);
                        let ground = if cam.indoors > 0.5 && sounds.town_at(feet).1.is_some() {
                            "wood"
                        } else if cam.indoors > 0.5 {
                            "stone"
                        } else if wet {
                            "water"
                        } else if paint.as_ref().is_some_and(|p| p.paved > 0.5) {
                            "stone"
                        } else if paint.as_ref().is_some_and(|p| p.gravel > 0.5) || on_road {
                            "gravel"
                        } else if paint.as_ref().is_some_and(|p| p.earth > 0.5) {
                            "dirt"
                        } else {
                            match ambient.habitat(feet.x, feet.z) {
                                Habitat::Wood => "leaves",
                                Habitat::Bare => "dirt",
                                _ if continent.coast_distance(feet.x, feet.z).abs() < 12.0 => {
                                    "sand"
                                }
                                _ => "grass",
                            }
                        };
                        let armour = {
                            use solvane_game::sounds::Cast;
                            let cast = solvane_game::sounds::HostCast {
                                host: &host,
                                book: sounds.book(),
                            };
                            cast.voice(my_unit).map_or("none".to_string(), |v| v.armour)
                        };
                        sounds.step(world, feet, ground, &armour, 1.0)?;
                    }
                }

                // The HUD's own sounds: a click on it, a window opening or closing.
                {
                    let ctx = frame.ui.ctx();
                    // raw pointer: only a sound, for a click the UI took.
                    if ctx.input(|i| i.pointer.primary_clicked()) && frame.ui.pointer_over_ui() {
                        sounds.ui(world, "click")?;
                    }
                    // Any window (inventory, books, map, trade, menus ...): one sound
                    // when the first opens and when the last closes.
                    let open = frame.ui.windows_open() > 0 || paused;
                    if open != ui_open {
                        sounds.ui(world, if open { "open" } else { "close" })?;
                        ui_open = open;
                    }
                }

                rifts.update(world, now, host.fight())?;
                parts.mark(world, "events, effects, music");
                // A Racial Illusion began or faded: the other people's body (or
                // the player's own again), made on a thread, takes over whole.
                if let Some(ib) = illusion_body.as_mut() {
                    let want = host.player(who).and_then(|p| p.kit.illusion.clone());
                    if let Some(made) = ib.update(want.as_deref())? {
                        rig = made.rig;
                        drawn_scale = made.scale;
                        face_weights = made.face;
                        world.set_animated_model(me, rig.model.clone())?;
                        world.set_anim_graph(me, rig.graph())?;
                        world.set_foot_ik(me, Some(FootIk::default()))?;
                        // Garments are fitted to a body: dressed again on this one.
                        wardrobe = rig.wardrobe();
                        for (m, w) in &face_weights {
                            let _ = world.set_morph_weight(me, m, *w);
                        }
                    }
                }
                // 5. Camera and HUD (the inventory screen turns the camera to face the player).
                if let (Some(w), Some(l), Some(inv)) = (
                    wardrobe.as_mut(),
                    outfit_looks.as_ref(),
                    host.inventory(who),
                ) {
                    if w.sync(world, me, rules, l, inv)? {
                        // A new model: its face sliders again.
                        for (m, w) in &face_weights {
                            let _ = world.set_morph_weight(me, m, *w);
                        }
                    }
                }
                face.update(world, me, frame.dt)?;
                {
                    // The belt lantern: lit under the rock and at night, or by its key.
                    let feet = world.world_transform(me)?.w_axis.truncate();
                    let under_rock = continent.dungeon_at(feet.x, feet.z).is_some()
                        && feet.y < continent.height(feet.x, feet.z) - 1.0;
                    let toggle = !paused
                        && !chatting
                        && !frame.ui.ctx().wants_keyboard_input()
                        && frame.input.pressed(keys.get(Action::Lantern));
                    let hour = SkyClock::sky_of(&rules.world, clock_s).0;
                    guide.changed_light = toggle;
                    if !lights_ab.no_lantern {
                        belt_lantern.update(world, me, under_rock, hour, toggle, frame.dt)?;
                    }
                    world.report("belt_lantern", belt_lantern.lit());
                }
                if let (Some(h), Some(player)) = (in_hand.as_mut(), host.player(who)) {
                    h.sync(world, me, &rig.model, &host, player, style_holds.as_ref())?;
                }
                // SOLVANE_VIEW=turn,pitch holds the camera turned and tilted (sky shots).
                if let Some((turn, pitch)) = shot_view {
                    cam.orbit = turn;
                    cam.pitch = pitch;
                }
                if let Some(script) = summoning
                    .as_ref()
                    .filter(|_| pet_demo && shot_view.is_none())
                {
                    cam.orbit = script.orbit();
                    cam.pitch = -16.0;
                }
                if let Some(turn) = quest_check
                    .cam_orbit()
                    .filter(|_| quest_demo && shot_view.is_none())
                {
                    cam.orbit = turn;
                }
                if let Some(turn) = trade_check
                    .cam_orbit()
                    .filter(|_| trade_demo && shot_view.is_none())
                {
                    cam.orbit = turn;
                }
                cam.follow(drawn_yaw, frame.dt, speed > 0.5);
                if inv_ui.open != lens_on {
                    // Behind the inventory screen the world goes soft and the player stays sharp
                    // (the doll camera stands 3.2 m off); the near side blurs too, so a corpse
                    // between camera and player does not take the eye.
                    lens_on = inv_ui.open;
                    world.set_depth_of_field(lens_on.then(|| {
                        DepthOfField::at(solvane_game::items_check::DOLL_CAM_M)
                            .range(0.7)
                            .falloff(1.5)
                            .max_blur(14.0)
                    }))?;
                }
                if face_shot {
                    ItemsCheck::face_cam(world, feet, drawn_yaw, 1.64);
                } else if inv_ui.open {
                    items_check.doll_cam(world, me, feet, drawn_yaw);
                } else {
                    cam.body(feet.y, &state, frame.dt);
                    cam.place(world, me, feet, frame.dt);
                    world.report("camera under a roof", format!("{:.2}", cam.indoors));
                }
                if let Some(review) = &mut spells {
                    review.view(world, &bodies, shot_view.is_none())?;
                }
                // No doorway face between the camera and its player.
                doorways.clear_view(world, feet + Vec3::Y)?;
                // SOLVANE_HERD: a shot of the n-th planted herd (nearest first; of one stock when
                // named), from 7 m off on the player's side and 2.6 m up, aimed at its middle animal.
                if let (Some((stock, n)), Some(l)) = (shot_herd.as_ref(), towns.livestock()) {
                    let n = *n;
                    let herds = l.herds();
                    let mut near: Vec<(f32, Vec3)> = herds
                        .herd_ids()
                        .filter(|&id| {
                            stock.as_ref().is_none_or(|s| {
                                herds
                                    .animals(id)
                                    .any(|a| l.stock_of(a.kind).is_some_and(|k| k.key() == s))
                            })
                        })
                        .filter_map(|id| {
                            // The animal nearest the herd's middle: the camera frames it and its
                            // neighbours.
                            let at: Vec<Vec2> = herds.animals(id).map(|a| a.at).collect();
                            let mid = at.iter().copied().sum::<Vec2>() / at.len().max(1) as f32;
                            let one = at
                                .iter()
                                .copied()
                                .min_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid)))?;
                            let y = continent.height(one.x, one.y);
                            Some((
                                one.distance(Vec2::new(feet.x, feet.z)),
                                Vec3::new(one.x, y, one.y),
                            ))
                        })
                        .collect();
                    near.sort_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some(&(_, mid)) = near.get(n % near.len().max(1)) {
                        let side = (feet - mid).with_y(0.0).normalize_or(Vec3::X);
                        let eye = mid + side * 7.0;
                        let eye = eye.with_y(continent.height(eye.x, eye.z).max(mid.y) + 2.6);
                        world.look_at_up(eye, mid + Vec3::Y * 0.6, Vec3::Y);
                    }
                }
                if let (Some((up, n)), Some(c)) = (shot_cat, towns.cats()) {
                    let mut near: Vec<CatView> = (c.cats().cats())
                        .filter(|v| !up || v.perched.is_some())
                        .collect();
                    let d = |v: &CatView| (v.at - feet).with_y(0.0).length();
                    near.sort_by(|a, b| d(a).total_cmp(&d(b)));
                    if let Some(v) = near.get(n % near.len().max(1)) {
                        let side = (feet - v.at).with_y(0.0).normalize_or(Vec3::X);
                        let eye = v.at + side * 2.4;
                        let eye = eye.with_y(continent.height(eye.x, eye.z).max(v.at.y) + 1.1);
                        world.look_at_up(eye, v.at + Vec3::Y * 0.2, Vec3::Y);
                        let what =
                            format!("{} {:?} perched {:?}", c.coat(v), v.activity, v.perched);
                        // What it did second by second, to read beside the shots.
                        world.report(format!("shot cat @{:02}s", now as u32), what.clone());
                        world.report("shot cat", what);
                    }
                }
                if let Some((kind, n)) = &shot_wild {
                    let mut near: Vec<(f32, Vec3)> = wildlife
                        .groups()
                        .into_iter()
                        .filter(|(k, _)| kind.as_ref().is_none_or(|w| w == k))
                        .map(|(_, mid)| ((mid - feet).with_y(0.0).length(), mid))
                        .collect();
                    near.sort_by(|a, b| a.0.total_cmp(&b.0));
                    world.report("wild shot groups", near.len() as u32);
                    if let Some(&(_, mid)) = near.get(n % near.len().max(1)) {
                        let side = (feet - mid).with_y(0.0).normalize_or(Vec3::X);
                        let eye = mid + side * 24.0;
                        let eye = eye.with_y(continent.height(eye.x, eye.z).max(mid.y) + 3.0);
                        world.look_at_up(eye, mid + Vec3::Y * 0.6, Vec3::Y);
                    }
                }
                if let Some((site, off, id)) = &camp_shot {
                    let off = *off;
                    // A camp that is no place (a pack, a patrol) is shot where its
                    // mobs are now: the middle of the living ones.
                    let ci = host.camps().iter().position(|c| &c.id == id);
                    let placed = ci.is_some_and(|c| host.camps()[c].site.is_some());
                    let living: Vec<Vec2> = host
                        .mobs()
                        .filter(|m| Some(m.camp) == ci && !m.gone)
                        .map(|m| Vec2::new(m.feet[0], m.feet[2]))
                        .collect();
                    // Asleep and far, the middle of its far bodies.
                    let far_at: Vec<Vec2> = host
                        .mobs()
                        .filter(|m| Some(m.camp) == ci && far_life.shows(m.unit))
                        .map(|m| {
                            let p = solvane_game::far_life::spot(&host, m.unit).0;
                            Vec2::new(p[0], p[2])
                        })
                        .collect();
                    let camp = if !living.is_empty() && !placed {
                        living.iter().copied().sum::<Vec2>() / living.len() as f32
                    } else if !far_at.is_empty() && !placed {
                        far_at.iter().copied().sum::<Vec2>() / far_at.len() as f32
                    } else {
                        *site
                    };
                    // (Out of its hours, a planned camp rightly stays asleep.)
                    let out = ci.is_none_or(|c| host.camps()[c].out(host.hour(), host.time_s()));
                    let player_off = (feet - Vec3::new(camp.x, feet.y, camp.y)).length();
                    // (A camp the shot keeps awake never sleeps.)
                    let sleepy =
                        ci.is_some_and(|c| host.camps()[c].sleeps && host.may_sleep(c)) && out;
                    if sleepy && played_s > 5.0 && player_off < solvane_game::host::sleep::WAKE_M {
                        world.check("the camp in front of the camera woke", !living.is_empty());
                    }
                    // Shot from afar (past 300 m): it sleeps and shows as far bodies.
                    if sleepy
                        && played_s > 15.0
                        && player_off > solvane_game::host::sleep::WAKE_M + 20.0
                        && player_off < solvane_game::far_life::FAR_M - 50.0
                    {
                        let far = host
                            .mobs()
                            .filter(|m| Some(m.camp) == ci && far_life.shows(m.unit))
                            .count();
                        world.report("far bodies of the shot camp", far as u32);
                        world.check("the far camp shows far bodies", far > 0);
                    }
                    let fire = Vec3::new(camp.x, continent.height(camp.x, camp.y), camp.y);
                    let eye = fire + off.with_y(0.0);
                    let eye = eye.with_y(continent.height(eye.x, eye.z).max(fire.y) + off.y);
                    world.look_at_up(eye, fire + Vec3::Y * 0.9, Vec3::Y);
                    // Who of the camp does what, and where (from its fire).
                    let people: Vec<String> = host
                        .mobs()
                        .filter(|m| {
                            !m.gone
                                && (Some(m.camp) == ci || m.life.is_some())
                                && (Vec2::new(m.feet[0], m.feet[2]) - camp).length() < 30.0
                        })
                        .map(|m| {
                            format!(
                                "{} {} at {:.1},{:.1}",
                                m.creature,
                                m.act.id(),
                                m.feet[0] - camp.x,
                                m.feet[2] - camp.y
                            )
                        })
                        .collect();
                    world.report("camp_people", people.join("; "));
                    // The camp went about its life in front of the camera.
                    // A patrol walks its round: the camera goes with it, so say how
                    // far it got.
                    if let Some(walk) = ci.and_then(|c| host.patrol(c)) {
                        let head = Vec2::new(walk.at[0], walk.at[2]);
                        let first = *patrol_seen_at.get_or_insert(head);
                        let moved = (head - first).length();
                        world.report("patrol_moved_m", format!("{moved:.1}"));
                        world.report(
                            "patrol_walk_stalls",
                            format!("{patrol_walk_stalls} of {patrol_walk_frames} frames"),
                        );
                        if patrol_walk_frames > 300 {
                            world.check(
                                "patrol walkers keep their stride",
                                patrol_walk_stalls * 50 <= patrol_walk_frames,
                            );
                        }
                        if played_s > 25.0 && !living.is_empty() {
                            world.check("the patrol walks its round", moved > 5.0);
                        }
                    }
                    world.report(
                        "camp_acts_seen",
                        camp_acts_seen.iter().copied().collect::<Vec<_>>().join(" "),
                    );
                    if played_s > 25.0 {
                        world.check(
                            "the camp's people do more than stand",
                            camp_acts_seen.len() >= 2,
                        );
                        // (A fight between factions' mobs is their own.)
                        world.check(
                            "nobody of the camp was pulled",
                            host.player(who)
                                .is_none_or(|p| !host.fight().unit(p.unit).engaged()),
                        );
                        let clash = host.mobs().any(|m| {
                            host.fight()
                                .unit(m.unit)
                                .target()
                                .is_some_and(|t| host.mob(t).is_some())
                        });
                        clash_seen |= clash;
                        world.report("faction_fight_seen", clash_seen);
                    }
                }
                if !tour.is_empty() && (!veyn_walk || played_s - tour_start < tour.len() as f64) {
                    let i = ((played_s - tour_start) as usize).min(tour.len() - 1);
                    let (eye, focus) = tour[i];
                    world.look_at_up(eye, focus, Vec3::Y);
                }
                parts.mark(world, "camera, outfit, face");
                // The sign on whoever the player (and the party) targets.
                {
                    if target_marks.is_none() {
                        target_marks = Some(solvane_game::target_mark::TargetMarks::new(world)?);
                    }
                    let tm = target_marks.as_mut().expect("made above");
                    let cfg = &rules.ui.target_marker;
                    let marks = solvane_game::target_mark::marked(&host, who);
                    let spots = if marks.is_empty() {
                        vec![]
                    } else {
                        click_targets(world, &host, &bodies, &wildlife, my_unit)
                    };
                    tm.update(world, cfg, &marks, &spots, &bodies)?;
                    if !inv_ui.open && !hide_hud {
                        tm.draw_loose(frame, world, cfg);
                    }
                    target_marks_seen = target_marks_seen.max(tm.shown);
                    if demo {
                        world.report("target marks shown", target_marks_seen);
                    }
                    if hud_demo && frame.time > 9.0 {
                        // Own target and the companion's: two rings (hud_check.rs).
                        world.check(
                            "the target and the party's target wear rings",
                            target_marks_seen >= 2,
                        );
                    }
                }
                parts.mark(world, "target marks");
                // The numbers rising from whoever was hit or healed, under the HUD.
                if !frozen {
                    numbers.tick(frame.dt);
                }
                if !inv_ui.open && !hide_hud {
                    numbers_seen = numbers_seen.max(combat_hud.numbers(frame, world, &numbers));
                }
                // The HUD (moon-glass skin). The inventory screen has the whole frame: no HUD under it.
                // The chart grows round every player; the map's art arrives from its thread.
                let players: Vec<(u8, [f32; 2])> = host
                    .players()
                    .map(|(p, a)| (p.0, [a.feet[0], a.feet[2]]))
                    .collect();
                for (id, name) in charting.update_found(&players) {
                    combat_hud.say(format!("{name} is added to your map."), "gold");
                    let xp = solvane_game::pockets::discovery_xp_for(&pockets_plan, &id);
                    if xp > 0.0 {
                        host.discover_with_xp(who, &id, &name, xp);
                    }
                }
                map_ui.upload(frame.ui.ctx());
                if let Some(z) = map_shot.as_deref().filter(|_| !map_ui.open) {
                    map_ui.set_open(true, now, [feet.x, feet.z]);
                    map_ui.zoom_to(z.parse().unwrap_or(1.0));
                }
                world.report("chart_cells", charting.chart.seen_count());
                world.report("chart_places", charting.chart.places.len());
                if let Some(v) = view::combat(&host, who)
                    .filter(|_| !inv_ui.open && !hide_hud && !map_ui.open && !cheat_ui.open)
                {
                    let walk = view::hud(&host, who);
                    let party = view::party(&host, who);
                    let target_model = v.target.as_ref().and_then(|t| {
                        mob_bodies
                            .get(&t.unit)
                            .map(|b| b.model.as_str())
                            .or_else(|| pets.model(t.unit))
                            .or_else(|| {
                                host.mob(t.unit)?.wild.as_ref()?;
                                wildlife.unit_model(t.unit).map(|(model, _)| model)
                            })
                    });
                    let hud_t0 = std::time::Instant::now();
                    // Each socket of the bar shown, as an index into the view's abilities.
                    let bar_at: Vec<Option<usize>> = bar_ids
                        .iter()
                        .map(|id| {
                            id.as_ref()
                                .and_then(|id| v.slots.iter().position(|s| &s.ability == id))
                        })
                        .collect();
                    let bar_keys: Vec<&str> = keys.abilities().iter().map(|k| k.as_str()).collect();
                    guide.foe = v.target.as_ref().is_some_and(|t| t.foe && !t.dead);
                    guide.power = v.power;
                    guide.meditating = v.meditation == Some(true);
                    guide.pet = v.pet.is_some();
                    // Fallen companions keep a dimmed seat until they are back home.
                    let away: Vec<solvane_game::combat_hud::AwayView> = roster
                        .away(played_s)
                        .into_iter()
                        .map(|(c, left)| solvane_game::combat_hud::AwayView {
                            name: c.name.clone(),
                            subtitle: format!(
                                "{} {}",
                                rules
                                    .class(&c.class)
                                    .map_or(c.class.as_str(), |k| k.name.as_str()),
                                c.level
                            ),
                            people: c.people.clone(),
                            returns_in_s: left,
                        })
                        .collect();
                    if companion_ui
                        .open()
                        .is_some_and(|u| !party.iter().any(|m| m.companion && m.unit == u))
                    {
                        companion_ui.close();
                    }
                    let out = combat_hud.draw(
                        frame,
                        &HudInput {
                            combat: &v,
                            walk: walk.as_ref(),
                            party: &party,
                            away: &away,
                            companion_open: companion_ui.open(),
                            class_id: &kit.class,
                            held: &held,
                            bar: &bar_at,
                            keys: &bar_keys,
                            bar_no: bar_shown,
                            switch_key: keys.get(Action::SwitchBar).as_str(),
                            auto_key: keys.get(Action::AutoAttack).as_str(),
                            sit_key: keys.get(Action::Sit).as_str(),
                            target_model,
                            target_people: target_model.and_then(|m| humanoids.people_of(m)),
                        },
                    );
                    let sit_key = frame.input.pressed(keys.get(Action::Sit))
                        && !frame.ui.ctx().wants_keyboard_input();
                    if (out.meditate || sit_key) && !paused && !chatting {
                        session.act(&mut host, who, Intent::Meditate);
                    }
                    if v.pet.is_some() && !paused {
                        let mut ui = frame.ui.skin(&menu_skin, frame.time).design_height(900.0);
                        for intent in pet_ui.draw(&mut ui, &host, who) {
                            if intent == Intent::Pet(solvane_rules::fight::PetCommand::Dismiss) {
                                // It vanishes here rather than playing its death.
                                if let Some(pet) =
                                    host.player(who).and_then(|p| host.fight().pet_of(p.unit))
                                {
                                    pets.dismiss(pet);
                                }
                            }
                            session.act(&mut host, who, intent);
                        }
                    }
                    // A companion's orders panel, opened from its party frame.
                    if let Some(u) = out.companion {
                        companion_ui.toggle(u);
                    }
                    // SOLVANE_DEMO=hud: open the first companion's orders for the shot.
                    if hud_demo && hud_check.orders_due(now) {
                        if let Some(m) = party.iter().find(|m| m.companion) {
                            companion_ui.toggle(m.unit);
                        }
                    }
                    if hud_demo {
                        world.report("companion_orders_open", companion_ui.open().is_some());
                        world.check(
                            "companion frames offer orders",
                            !hud_check.joined() || party.iter().any(|m| m.companion),
                        );
                    }
                    if let Some((row, m)) = party
                        .iter()
                        .enumerate()
                        .find(|(_, m)| Some(m.unit) == companion_ui.open())
                    {
                        let ui = frame.ui.skin(&menu_skin, frame.time).design_height(900.0);
                        let order = match &peer {
                            Some(Peer::Guests(group)) => group
                                .iter()
                                .find(|bg| bg.name == m.name)
                                .map(|bg| bg.order()),
                            _ => None,
                        };
                        let falls = roster
                            .falls(&m.name, rules.session.party.companion_return_s)
                            .unwrap_or_default();
                        let blocked = if paused {
                            Some("Resume the game first.")
                        } else if !host.party_calm() {
                            Some("Finish the fight first.")
                        } else {
                            None
                        };
                        let card = solvane_game::companion_ui::CompanionCard {
                            unit: m.unit,
                            name: &m.name,
                            subtitle: &m.subtitle,
                            order,
                            falls: [&falls[0], &falls[1]],
                            part_blocked: blocked,
                        };
                        match companion_ui.draw(&ui, row, &card) {
                            Some(solvane_game::companion_ui::CompanionPick::Order(o)) => {
                                session.act(
                                    &mut host,
                                    who,
                                    Intent::PartyChat(format!("{}, {}", m.name, o.phrase())),
                                );
                            }
                            Some(solvane_game::companion_ui::CompanionPick::Part) => {
                                hud_pick = Some(MenuPick::Part(m.name.clone()));
                            }
                            None => {}
                        }
                    }
                    // The HUD's own CPU time (building the egui shapes; a running
                    // average, so first-use picture loads fade out), for the perf floor.
                    hud_ms += (hud_t0.elapsed().as_secs_f32() * 1000.0 - hud_ms) * 0.05;
                    world.report("hud_cpu_ms_avg", format!("{hud_ms:.2}"));
                    if out.switch_bar {
                        bar_shown = (bar_shown + 1) % bars::BARS;
                    }
                    if out.auto_attack {
                        session.act(&mut host, who, Intent::AutoAttack(!v.auto_attack));
                    }
                    if let Some(id) = out
                        .ability
                        .and_then(|i| bar_ids.get(i))
                        .and_then(|o| o.as_ref())
                    {
                        if portal_spells.contains(id) {
                            portal_menu = Some(id.clone());
                        } else if illusion_spells.contains(id) {
                            illusion_menu = Some(id.clone());
                        } else {
                            session.act(&mut host, who, Intent::UseAbility(id.clone()));
                        }
                    }
                    if let Some(u) = out.target {
                        session.act(&mut host, who, Intent::Target(Some(u as u32)));
                    }
                    if out.bags {
                        inv_ui.open = true;
                    }
                }
                if show_chat && !paused {
                    if let Some(intent) = party_ui.draw(frame, &menu_skin, party) {
                        session.act(&mut host, who, intent);
                    }
                }
                // The minimap over the HUD, or the map screen instead of it.
                if !inv_ui.open && !hide_hud {
                    let floor = if map_ui.open {
                        None
                    } else {
                        let room = veyn_rules.inside(feet)
                            || world.room_at(feet + Vec3::Y).is_some()
                            || (cam.indoors > 0.5 && sounds.town_at(feet).1.is_some());
                        solvane_game::world_map::Floor::at(
                            &host,
                            feet.to_array(),
                            carved.map(|(w, _)| w),
                            room,
                        )
                    };
                    let party: Vec<[f32; 2]> = host
                        .players()
                        .filter(|(p, a)| {
                            *p != who && floor.as_ref().is_none_or(|f| f.shows(a.feet))
                        })
                        .map(|(_, a)| [a.feet[0], a.feet[2]])
                        .collect();
                    let foes: Vec<[f32; 2]> = host
                        .mobs()
                        .filter(|m| !m.gone && m.dead_since.is_none())
                        .filter(|m| (m.feet[0] - feet.x).hypot(m.feet[2] - feet.z) < 520.0)
                        .filter(|m| floor.as_ref().map_or(!m.underground, |f| f.shows(m.feet)))
                        .map(|m| [m.feet[0], m.feet[2]])
                        .collect();
                    let people: Vec<MapPerson> = (folk.givers().iter())
                        .filter(|g| (g.feet.x - feet.x).hypot(g.feet.z - feet.z) < 520.0)
                        .filter(|g| floor.as_ref().is_none_or(|f| f.shows(g.feet.to_array())))
                        .filter_map(|g| {
                            MapPerson::new(&quest_book, &g.id, [g.feet.x, g.feet.z], my_hall)
                        })
                        .collect();
                    let walk = view::hud(&host, who);
                    let mv = MapView {
                        people: &people,
                        me: [feet.x, feet.z],
                        yaw_deg: drawn_yaw,
                        party: &party,
                        foes: &foes,
                        region: walk.as_ref().map_or("", |w| w.region.as_str()),
                        site: walk.as_ref().and_then(|w| w.site.as_deref()),
                        hour: SkyClock::sky_of(&rules.world, clock_s).0,
                        day: SkyClock::sky_of(&rules.world, clock_s).1 as u32 + 1,
                    };
                    if map_ui.open {
                        map_ui.screen(frame, &charting, &mv);
                        if map_shot.is_some() && now > 0.5 {
                            world.check("the world map shows its land", map_ui.tiles_shown() > 0);
                        }
                    } else if view::combat(&host, who).is_some() {
                        map_ui.minimap(frame, &charting, &mv, floor.as_ref());
                    }
                    world.report("map_tiles_shown", map_ui.tiles_shown());
                    world.report("map_attractions", map_ui.attractions.len());
                }

                parts.mark(world, "hud");
                // Doorways open, turn and close; a portal spell asks where to go.
                doorways.update(world, now)?;
                // The Gate picked in the cheat menu, once the GM powers are on the bar.
                if cheat_gate {
                    if let Some(id) = (slot_ids.iter()).find(|id| gate_spells.contains(*id)) {
                        portal_menu = Some(id.clone());
                        cheat_gate = false;
                    }
                }
                // G opens the GM's Gate, like its place on the bar.
                if !demo
                    && !paused
                    && !chatting
                    && portal_menu.is_none()
                    && frame.ui.windows_open() == 0
                {
                    let typing = frame.ui.ctx().wants_keyboard_input();
                    let gate_on = (slot_ids.iter()).find(|id| gate_spells.contains(*id));
                    if let (Some(id), true, false) =
                        (gate_on, frame.input.pressed(keys.get(Action::Gate)), typing)
                    {
                        portal_menu = Some(id.clone());
                    }
                }
                if let Some(ab) = portal_menu.clone().filter(|ab| gate_spells.contains(ab)) {
                    // The GM gate: the list of places ready to test.
                    if !slot_ids.contains(&ab) {
                        portal_menu = None;
                    } else {
                        let reachable: Vec<String> = (host.portal_choices(who, &ab).iter())
                            .map(|n| n.id.clone())
                            .collect();
                        let title = (rules.gm.abilities.iter())
                            .find(|a| a.id == ab)
                            .map_or("Gate", |a| a.name.as_str());
                        let key = top_bar::key_name(keys.get(Action::Gate));
                        let title = top_bar::titled(title, &key);
                        match gate.menu(frame, &menu_skin, now, &title, &reachable) {
                            Some(GatePick::Go(to)) => {
                                session.act(&mut host, who, Intent::Portal { ability: ab, to });
                                portal_menu = None;
                            }
                            Some(GatePick::Cancel) => portal_menu = None,
                            None => {}
                        }
                    }
                } else if let Some(ab) = portal_menu.clone() {
                    let choices: Vec<(String, String)> = host
                        .portal_choices(who, &ab)
                        .iter()
                        .map(|n| (n.id.clone(), n.name.clone()))
                        .collect();
                    if choices.is_empty() {
                        combat_hud.say(
                            "No place this spell can reach: touch a node of its network first"
                                .into(),
                            "bad",
                        );
                        portal_menu = None;
                    } else {
                        let title = rules
                            .class(&kit.class)
                            .ok()
                            .and_then(|c| c.abilities.iter().find(|a| a.id == ab))
                            .map_or(ab.clone(), |a| {
                                a.name.split(" / ").next().unwrap_or(&a.name).to_string()
                            });
                        let names: Vec<&str> = choices.iter().map(|(_, n)| n.as_str()).collect();
                        match place_menu(frame, &menu_skin, now, &title, &names) {
                            Some(Some(i)) => {
                                session.act(
                                    &mut host,
                                    who,
                                    Intent::Portal {
                                        ability: ab,
                                        to: choices[i].0.clone(),
                                    },
                                );
                                portal_menu = None;
                            }
                            Some(None) => portal_menu = None,
                            None => {}
                        }
                    }
                }
                // An illusion spell: the people to look like.
                if let Some(ab) = illusion_menu.clone() {
                    let peoples: Vec<(String, String)> = (rules.races.values())
                        .filter(|r| r.id != kit.race)
                        .map(|r| (r.id.clone(), r.name.clone()))
                        .collect();
                    let names: Vec<&str> = peoples.iter().map(|(_, n)| n.as_str()).collect();
                    match people_menu(frame, &menu_skin, now, "Look like", &names) {
                        Some(Some(i)) => {
                            let people = peoples[i].0.clone();
                            session.act(
                                &mut host,
                                who,
                                Intent::Illusion {
                                    ability: ab,
                                    people,
                                },
                            );
                            illusion_menu = None;
                        }
                        Some(None) => illusion_menu = None,
                        None => {}
                    }
                }
                if let Some(c) = climb_check.as_mut() {
                    let ground = |x: f32, z: f32| continent.height(x, z);
                    for i in c.step(world, &mut host, who, me, feet, &ground, now) {
                        host.apply_intent(who, i);
                    }
                    c.check(world);
                }
                if let Some(c) = swim_check.as_mut() {
                    for i in c.step(&mut host, who, feet, &*continent, now) {
                        host.apply_intent(who, i);
                    }
                    c.check(world);
                }
                if let Some(c) = death_check.as_mut() {
                    for i in c.step(&mut host, who, feet, now) {
                        host.apply_intent(who, i);
                    }
                    c.check(world);
                }
                if let Some(c) = recovery_check.as_mut() {
                    for i in c.step(&host, who, now) {
                        session.act(&mut host, who, i);
                    }
                    c.check(world);
                }
                if let Some(c) = solids_check.as_mut() {
                    let ground = |x: f32, z: f32| continent.height(x, z);
                    for i in c.step(world, &mut host, who, feet, &ground, now) {
                        host.apply_intent(who, i);
                    }
                    c.check(world, feet);
                }
                if let (true, Some(way)) = (inn_demo, way_in.as_ref()) {
                    // 2 s in: walk straight at the door, up its steps and inside;
                    // stop two and a half metres in (the tables start beyond).
                    let past = (feet - Vec3::from_array(way.door)).dot(Vec3::from_array(way.into));
                    // The simulation clock includes the loading view. Only count
                    // walkable frames, otherwise a slow load spends the whole run.
                    if !arrival.waiting() {
                        inn_elapsed += frame.dt;
                    }
                    if inn_step == 0 && inn_elapsed > 2.0 {
                        host.apply_intent(
                            who,
                            Intent::Move {
                                forward: 1.0,
                                right: 0.0,
                            },
                        );
                        inn_step = 1;
                    }
                    if inn_step == 1 && (past > 2.5 || inn_elapsed > 9.0) {
                        host.apply_intent(
                            who,
                            Intent::Move {
                                forward: 0.0,
                                right: 0.0,
                            },
                        );
                        inn_step = 2;
                    }
                    world.report("walked in (m past the door)", format!("{past:.2}"));
                    world.report(
                        "feet over the floor inside (m)",
                        format!("{:.2}", feet.y - way.door[1]),
                    );
                    if inn_step == 2 {
                        world.check("the player walked in through the door", past > 1.5);
                        world.check(
                            "the player stands on the floor inside",
                            (feet.y - way.door[1]).abs() < 0.2,
                        );
                    }
                }
                if portal_demo {
                    // 3 s in: cast to the spire; once the doorway stands open, walk
                    // through it and on a few steps.
                    // (The Gate's destination is there once it has been worked out.)
                    let known = host.travel_nodes().iter().any(|n| n.id == demo_to);
                    // The Gate's list is up from second 1 to 3 (for a picture of it).
                    if gate_demo && portal_step == 0 {
                        portal_menu = (now > 1.0 && now <= 3.0).then(|| demo_spell.to_string());
                    }
                    // From behind: first turn to where the way round the doorway
                    // will be free (it opens ahead of the caster, and a field wall
                    // may run there).
                    if portal_from_behind && portal_step == 0 && now > 2.0 {
                        let free = [180.0, 90.0, 270.0, 135.0, 225.0, 45.0, 315.0, 0.0]
                            .into_iter()
                            .map(|turn| order.yaw_deg + turn)
                            .find(|yaw: &f32| {
                                let y = yaw.to_radians();
                                let at = feet
                                    + Vec3::new(y.sin(), 0.0, y.cos())
                                        * solvane_game::host::DOOR_AHEAD_M;
                                way_is_free(
                                    world,
                                    &continent,
                                    me,
                                    feet,
                                    &round_doorway(at, yaw + 180.0),
                                )
                            });
                        world.check("a free way round the doorway", free.is_some());
                        if let Some(yaw_deg) = free {
                            session.act(&mut host, who, Intent::Face { yaw_deg });
                        }
                        portal_step = 20;
                    }
                    let start = if portal_from_behind { 20 } else { 0 };
                    if portal_step == start && now > 3.0 && known {
                        session.act(
                            &mut host,
                            who,
                            Intent::Portal {
                                ability: demo_spell.into(),
                                to: demo_to.clone(),
                            },
                        );
                        portal_step = 1;
                    }
                    let open_s = if gate_demo { 60.0 } else { 30.0 };
                    // (Not a dungeon's mouth, which stands for good.)
                    let open_since = (host.doorways().iter())
                        .find(|d| d.to.as_deref() == Some(demo_to.as_str()))
                        .map(|d| d.until.unwrap_or(0.0) - open_s);
                    // Round the doorway first (beside it, then behind it), then in
                    // through its back face.
                    let near = (host.doorways().iter())
                        .find(|d| d.to.as_deref() == Some(demo_to.as_str()))
                        .map(|d| d.near.clone());
                    if let (10..=12, Some(near)) = (portal_step, &near) {
                        let way = round_doorway(Vec3::from_array(near.at), near.yaw_deg);
                        let to = way[portal_step as usize - 10];
                        let d = Vec3::new(to.x - feet.x, 0.0, to.z - feet.z);
                        if crossed > 0 {
                            portal_step = 2;
                        } else if portal_step < 12 && d.length() < 0.5 {
                            portal_step += 1;
                            // Round it at a run, in through its back at a walk.
                            if portal_step == 12 {
                                session.act(&mut host, who, Intent::Walk(true));
                            }
                        } else if angle_diff(d.x.atan2(d.z).to_degrees(), order.yaw_deg).abs() > 1.0
                        {
                            session.act(
                                &mut host,
                                who,
                                Intent::Face {
                                    yaw_deg: d.x.atan2(d.z).to_degrees(),
                                },
                            );
                        }
                    }
                    if portal_step == 1 && open_since.is_some_and(|t| host.time_s() > t + 1.5) {
                        // (The Gate at a run, as one plays.)
                        session.act(
                            &mut host,
                            who,
                            Intent::Walk(!portal_from_behind && !gate_demo),
                        );
                        session.act(
                            &mut host,
                            who,
                            Intent::Move {
                                forward: 1.0,
                                right: 0.0,
                            },
                        );
                        portal_step = if portal_from_behind { 10 } else { 2 };
                    }
                    if portal_step == 2 && crossed_at.is_some_and(|t| now > t + 4.0) {
                        session.act(
                            &mut host,
                            who,
                            Intent::Move {
                                forward: 0.0,
                                right: 0.0,
                            },
                        );
                        portal_step = 3;
                    }
                    if crossed > 0 && state.grounded {
                        grounded_after_crossing += frame.dt;
                    }
                    if crossed > 0 {
                        let out = *came_out.get_or_insert(feet);
                        on_from_door_m = on_from_door_m
                            .max(Vec3::new(feet.x - out.x, 0.0, feet.z - out.z).length());
                        world.report(
                    "after the crossing: feet, ground, grounded, climbing, mantling, metres on",
                    format!(
                        "{:.2} {:.2} {:.2}, {:.2}, {}, {}, {}, {:.1}",
                        feet.x,
                        feet.y,
                        feet.z,
                        ground_at(&continent, feet),
                        state.grounded,
                        state.climbing,
                        state.mantling,
                        on_from_door_m
                    ),
                );
                    }
                    let spire = host.travel_nodes().iter().find(|n| n.id == demo_to);
                    if let (Some(t), Some(n)) = (crossed_at, spire) {
                        if now > t + 4.5 {
                            world.check("a portal doorway opened", doorways.opened >= 1);
                            world.check("the player walked through the doorway", crossed >= 1);
                            if portal_from_behind {
                                // In from behind comes out behind the far end.
                                let y = n.door_yaw.to_radians();
                                let out = Vec3::new(y.sin(), 0.0, y.cos());
                                world.check(
                                    "in from behind the doorway, out behind its far end",
                                    (feet - Vec3::from_array(n.door)).dot(out) < -0.5,
                                );
                            }
                            // (Where it came out: it has walked on since.)
                            let out = came_out.unwrap_or(feet);
                            let d = Vec3::new(n.door[0], 0.0, n.door[2])
                                .distance(Vec3::new(out.x, 0.0, out.z));
                            world.check(
                                if gate_demo {
                                    "the player came out at the Gate's destination"
                                } else {
                                    "the player came out at the West Way-Spire"
                                },
                                d < 15.0,
                            );
                            // Arnd (2026-12-10): out of the Gate onto Beacon Hill's
                            // slope the character could not move at all.
                            world.check(
                                "the player walked on from the far end of the doorway",
                                on_from_door_m > 2.0,
                            );
                            world.check(
                                "solid ground under the player at the far end",
                                grounded_after_crossing > 1.0
                                    && feet.y > ground_at(&continent, feet) - 0.6,
                            );
                        }
                    }
                    if now > 30.0 {
                        world.check(
                            "the portal opened and was crossed by second 30",
                            crossed >= 1,
                        );
                    }
                    if gate_demo {
                        let not_ready: Vec<String> = (gate.destinations().destinations.iter())
                            .zip(gate.ready())
                            .filter_map(|(d, r)| match r {
                                solvane_game::gate::Ready::No(why) => {
                                    Some(format!("{}: {why}", d.id))
                                }
                                _ => None,
                            })
                            .collect();
                        if now > 20.0 {
                            world.check(
                                "the Gate is on the game master's bar",
                                slot_ids.iter().any(|s| s == "gm_gate"),
                            );
                            world.check(
                                "every destination of the Gate was worked out",
                                gate.waiting() == 0,
                            );
                            world.check(
                                "every destination of the Gate is ready",
                                not_ready.is_empty(),
                            );
                        }
                        world.report("gate_waiting", gate.waiting());
                        world.report("gate_not_ready", not_ready.join("; "));
                    }
                    world.report("portal_step", portal_step);
                }
                world.report("doorways_opened", doorways.opened);
                world.report("doorways_open", doorways.open_count());
                world.report("doorway_crossings", crossed);
                world.report("far_views", world.far_views().len());

                // Loot: a click on a body (`clicked_corpse`, from the world pick) opens its loot
                // window, and bodies with loot for this player glint.
                if let Some(unit) = clicked_corpse {
                    if let Clicked::Said(line) = loot_click.corpse(&host, who, unit) {
                        combat_hud.say(line, view::Tone::Quiet.style());
                    }
                }
                loot_click.tick(&host, who);
                loot_click.glints(world, &host, who)?;
                world.report("loot glints", loot_click.glinting());
                if let Some(v) = item_view::inventory(&host, who, loot_click.open()) {
                    if guiding {
                        for card in v.cells.iter().filter_map(|(_, card)| card.as_ref()) {
                            guide.rune |= card.learn;
                            guide.scroll |= card.scribe;
                            guide.upgrade |= card.upgrade && !card.learn;
                        }
                    }
                    for i in inv_ui.draw(frame, &v) {
                        if let Some(c) = character.as_mut().filter(|_| guiding) {
                            solvane_game::field_guide::FieldGuide::action(&mut c.guide, &i);
                        }
                        session.act(&mut host, who, i);
                    }
                    if inv_ui.loot_closed {
                        loot_click.close();
                    }
                }
                // The trading window: shut when its vendor is out of reach (or the
                // player died); otherwise their table laid out and drawn.
                let talking = quest_ui.talking_to().is_some()
                    && quest_ui.talking_to() == talk_near.as_deref();
                let vendor_near = (talk_near.as_deref())
                    .filter(|id| quest_book.person(id).is_some_and(|p| p.trade.is_some()))
                    .filter(|_| !talking)
                    .map(str::to_string);
                // A trade with another player: the asking card, or the open table
                // (which shuts a vendor's window and the bags).
                let exchange = item_view::exchange(&host, who);
                if let Some(xv) = &exchange {
                    if xv.open {
                        trade_ui.close();
                        inv_ui.open = false;
                    }
                    world.report("exchange open", xv.open);
                    for i in trade_ui.draw_exchange(frame, xv) {
                        session.act(&mut host, who, i);
                    }
                }
                let exchanging = exchange.as_ref().is_some_and(|x| x.open);
                if let Some(v) = trade_ui.open().map(str::to_string) {
                    if let Err(why) = host.counter(who, &v) {
                        trade_ui.close();
                        combat_hud.say(why, view::Tone::Quiet.style());
                    } else {
                        host.stall(&v);
                        if let Some(tv) = item_view::trade(&host, who, &v) {
                            world.report("trade wares", tv.wares.len());
                            for i in trade_ui.draw(frame, &tv) {
                                session.act(&mut host, who, i);
                            }
                        }
                    }
                } else if let (Some(v), false, None) =
                    (vendor_near.as_deref(), inv_ui.open, &exchange)
                {
                    if let Some(p) = quest_book.person(v) {
                        trade_ui.hint(frame, &p.name);
                    }
                } else if let (Some(p), None, false) = (
                    (talk_near.is_none() && host.near_mechanism(who).is_none())
                        .then(|| player_near(&host, who))
                        .flatten(),
                    &exchange,
                    inv_ui.open,
                ) {
                    if let Some(a) = host.player(p) {
                        guide.exchange = !companion;
                        trade_ui.exchange_hint(frame, &a.name);
                    }
                }
                // A service person's window: shut out of reach (or dead), else their desk.
                let service_near = (talk_near.as_deref())
                    .filter(|id| quest_book.person(id).is_some_and(|p| p.serves.is_some()))
                    .map(str::to_string);
                // A banker's vaults: shut out of reach, else drawn.
                let banker_near = service_near.clone().filter(|id| is_banker(id));
                let service_near = service_near.filter(|id| !is_banker(id));
                if let Some(b) = trade_ui.bank_open().map(str::to_string) {
                    match (host.bank_counter(who, &b), item_view::bank(&host, who, &b)) {
                        (Ok(_), Some(bv)) => {
                            inv_ui.open = false;
                            world.report("bank cells", bv.vault.len());
                            for i in trade_ui.draw_bank(frame, &bv) {
                                session.act(&mut host, who, i);
                            }
                        }
                        (Err(why), _) => {
                            trade_ui.close_bank();
                            combat_hud.say(why, view::Tone::Quiet.style());
                        }
                        (Ok(_), None) => trade_ui.close_bank(),
                    }
                } else if let (Some(b), false, None) =
                    (banker_near.as_deref(), inv_ui.open, &exchange)
                {
                    if let Some(p) = quest_book.person(b) {
                        trade_ui.bank_hint(frame, &p.name);
                    }
                }
                if let Some(v) = service_ui.open().map(str::to_string) {
                    match host.desk(who, &v) {
                        Err(why) => {
                            service_ui.close();
                            combat_hud.say(why, view::Tone::Quiet.style());
                        }
                        Ok(desk) => {
                            world.report("service offers", desk.offers.len());
                            let sheet = host
                                .player(who)
                                .map(|p| host.fight().unit(p.unit).sheet().clone());
                            if let Some(i) = service_ui.draw(frame, &desk, sheet.as_ref()) {
                                session.act(&mut host, who, i);
                            }
                        }
                    }
                } else if let (Some(v), false, None, None) = (
                    service_near.as_deref(),
                    inv_ui.open,
                    &exchange,
                    trade_ui.open(),
                ) {
                    if let Some(p) = quest_book.person(v) {
                        let kind = (p.serves.as_deref()).and_then(|k| rules.service(k).ok());
                        service_ui.hint(frame, &p.name, kind.map_or("", |k| k.name.as_str()));
                    }
                }
                if let (Some(p), Some(w)) =
                    (host.player(who).filter(|_| !inv_ui.open), wonders.as_ref())
                {
                    wonders_ui.draw(frame, &w.sites, &p.kit.discovered);
                }
                gravestones.sync(world, &host, who)?;
                if let Some(i) = death_ui.draw(frame, &host, who) {
                    session.act(&mut host, who, i);
                }
                if !inv_ui.open
                    && trade_ui.open().is_none()
                    && trade_ui.bank_open().is_none()
                    && service_ui.open().is_none()
                    && !exchanging
                    && host.player(who).is_some()
                {
                    let speak_near = talk_near
                        .as_deref()
                        .filter(|id| roster.at(id).is_none())
                        .filter(|_| {
                            (vendor_near.is_none()
                                && service_near.is_none()
                                && banker_near.is_none())
                                || talking
                        });
                    for i in quest_ui.draw(frame, &quest_book, &host, who, speak_near) {
                        session.act(&mut host, who, i);
                    }
                    if !map_ui.open && !quest_ui.open() && !hide_hud {
                        let inspect_near = pocket_world
                            .as_ref()
                            .and_then(|pw| pw.inspect_near([feet.x, feet.z]));
                        let hint = talk_near
                            .is_none()
                            .then(|| host.mechanism_hint(who))
                            .flatten();
                        if let Some(i) = talk_near.as_deref().and_then(|id| roster.at(id)) {
                            trade_ui.action_hint(
                                frame,
                                keys.get(Action::Talk).as_str(),
                                &roster.hint(i),
                            );
                        } else if let Some(action) = hint {
                            guide.mechanism = true;
                            trade_ui.action_hint(frame, keys.get(Action::Talk).as_str(), action);
                        }
                        pocket_inspect.draw(
                            frame,
                            inspect_near,
                            talk_near.is_some() || hint.is_some(),
                        );
                    }
                }
                if let Some(p) = host.player(who).filter(|_| !inv_ui.open) {
                    let t = host.time_s();
                    let v = solvane_game::augment_ui::BookView {
                        class: &p.inventory.owner.class,
                        level: p.kit.level,
                        picks: &p.kit.augments,
                        learned: &p.kit.learned_augments,
                        busy: (p.respec.as_ref())
                            .map(|r| (r.ability.as_str(), (r.done_at - t).max(0.0), r.seconds)),
                        fighting: host.fight().unit(p.unit).engaged(),
                        sheet: Some(host.fight().unit(p.unit).sheet()),
                    };
                    let mut intents = aug_ui.draw(frame, &v);
                    if !aug_ui.open {
                        let sheet = host.fight().unit(p.unit).sheet();
                        let icons: Vec<Option<String>> = (sheet.abilities.iter())
                            .map(|a| combat_hud.icon(&kit.class, &a.id))
                            .collect();
                        let slot_keys: Vec<&str> =
                            keys.abilities().iter().map(|k| k.as_str()).collect();
                        let bv = solvane_game::bar_ui::BarView {
                            rules: host.rules(),
                            level: sheet.level,
                            abilities: &sheet.abilities,
                            icons: &icons,
                            bars: &p.kit.bars,
                            fighting: v.fighting,
                            key: keys.get(Action::ActionBars).as_str(),
                            slot_keys: &slot_keys,
                        };
                        if bars_demo {
                            let from = *bars_demo_from.get_or_insert(now);
                            intents.extend(bar_ui.demo(now - from, &bv, now));
                            if now - from > 3.5 {
                                world.check(
                                    "the demo's last ability is on bar I's last slot",
                                    bv.bars.get(0, bars::SLOTS - 1)
                                        == sheet.abilities.last().map(|a| a.id.as_str()),
                                );
                            }
                            if (4.0..6.0).contains(&(now - from)) {
                                bar_shown = bar_ui.edit_bar;
                            }
                        }
                        intents.extend(bar_ui.draw(frame, &bv));
                    }
                    if aug_demo {
                        let from = *aug_demo_from.get_or_insert(now);
                        let first = abilities_first(rules, v.class);
                        // Priced augments are learned from runes first (0.325): a
                        // Searing rune goes into the bags and is learned from there.
                        let rune_at = (host.inventory(who).into_iter())
                            .flat_map(|inv| inv.cells())
                            .find_map(|(loc, s)| match s.map(|s| &s.thing) {
                                Some(solvane_rules::inventory::Thing::Goods(g))
                                    if rules.rune_augment(g).is_some_and(|d| d.id == "searing") =>
                                {
                                    Some(loc)
                                }
                                _ => None,
                            });
                        let known = v.learned.contains("searing");
                        if !known && rune_at.is_none() && now - from < 1.5 {
                            intents.push(Intent::Cheat(Cheat::Rune("searing".into())));
                        } else if let (false, Some(at)) = (known, rune_at) {
                            intents.push(Intent::LearnAugment { from: at });
                        }
                        if now - from > 1.9 {
                            world.check("the demo learned Searing from its rune by 2 s", known);
                        }
                        intents.extend(aug_ui.demo(now - from, &first, "searing"));
                        aug_demo_set |= v.busy.is_some();
                        world.check(
                            "the augment change started by 8 s",
                            aug_demo_set || now - from < 8.0,
                        );
                        if now - from > 7.2 {
                            world.check(
                        "the demo's pet window shows the Earth Elemental's stats and attacks",
                        aug_ui.pet_shown().is_some_and(|p| !p.stats.is_empty() && !p.attacks.is_empty()),
                    );
                        }
                    }
                    for i in intents {
                        session.act(&mut host, who, i);
                    }
                }
                // The guide only observes the existing local views. Its progress goes
                // into the same character snapshot as autosave, exit and guest leave.
                if let (Some(c), Some(p)) =
                    (character.as_mut().filter(|_| guiding), host.player(who))
                {
                    let (dx, dy) = frame.input.look_delta(look_speed);
                    guide.level = p.kit.level;
                    guide.dead = p.dead_since.is_some();
                    guide.fighting = host.fight().unit(p.unit).engaged();
                    guide.swimming = state.swimming;
                    guide.climbing = state.climbing;
                    guide.moving =
                        p.speed_mps > 0.3 && (p.forward != 0. || p.right != 0. || p.auto_run);
                    guide.looking = !paused
                        && (dx != 0. || dy != 0.)
                        && (frame.input.mouse_down(MouseButton::Left)
                            || frame.input.mouse_down(MouseButton::Right));
                    guide.lantern = belt_lantern.lit();
                    guide.near = talk_near
                        .as_deref()
                        .is_some_and(|id| roster.at(id).is_none())
                        && service_near.is_none()
                        && banker_near.is_none();
                    guide.vendor = vendor_near.is_some();
                    guide.bank = banker_near.is_some();
                    guide.inn = service_near
                        .as_deref()
                        .and_then(|id| quest_book.person(id))
                        .is_some_and(|person| person.serves.as_deref() == Some("innkeeper"));
                    guide.party = party;
                    guide.local_party = companion;
                    guide.can_recruit = in_process && !party && p.kit.level > 1;
                    guide.chatting = chatting;
                    guide.loot = loot_click.glinting() > 0;
                    guide.loot_open = loot_click.open().is_some();
                    guide.map = map_ui.open;
                    guide.journal = quest_ui.journal;
                    guide.factions = quest_ui.showing_factions();
                    guide.talking = quest_ui.talking_to().is_some();
                    guide.trading = trade_ui.open().is_some();
                    guide.banking = trade_ui.bank_open().is_some();
                    guide.bars = bar_ui.open;
                    guide.augments = aug_ui.open;
                    guide.wonders = wonders_ui.open;
                    guide.settings = prefs.borrow().ui.open;
                    guide.portal = !p.kit.attuned.is_empty()
                        && slot_ids
                            .iter()
                            .any(|id| portal_spells.contains(id) && !gate_spells.contains(id));
                    guide.grave = p.kit.gravestone.is_some();
                    guide.quests = !p.kit.quests.active.is_empty() || !p.kit.quests.done.is_empty();
                    guide.train = !p.kit.untrained.is_empty();
                    guide.discovered = !p.kit.discovered.is_empty();
                    guide.blocked = paused
                        || chatting
                        || inv_ui.open
                        || guide.loot_open
                        || guide.map
                        || guide.bars
                        || guide.augments
                        || guide.wonders
                        || guide.trading
                        || guide.banking
                        || quest_ui.open()
                        || cheat_ui.open
                        || exchange.is_some()
                        || service_ui.open().is_some()
                        || portal_menu.is_some()
                        || frame.ui.windows_open() > usize::from(field_guide.reviewing());
                    field_guide.draw(
                        frame,
                        &menu_skin,
                        &mut c.guide,
                        &guide,
                        &keys,
                        rules,
                        &p.kit.class,
                    );
                }
                // The top bar over the HUD and the windows: a button per window, lit
                // while it is open. A click opens that window (and shuts the others)
                // or shuts it again.
                {
                    let gate_id = slot_ids
                        .iter()
                        .find(|id| gate_spells.contains(*id))
                        .cloned();
                    let settings_open = prefs.borrow().ui.open;
                    let mut shown = vec![
                        (Window::Inventory, inv_ui.open),
                        (Window::Journal, quest_ui.journal),
                        (Window::Wonders, wonders_ui.open),
                        (Window::Map, map_ui.open),
                        (Window::Augments, aug_ui.open),
                        (Window::ActionBars, bar_ui.open),
                    ];
                    if character.is_some() {
                        shown.push((Window::Settings, paused && settings_open));
                    }
                    if gate_id.is_some() {
                        let open = portal_menu
                            .as_ref()
                            .is_some_and(|p| gate_spells.contains(p));
                        shown.push((Window::Gate, open));
                    }
                    if character.is_some() {
                        shown.push((Window::Menu, paused && !settings_open));
                    }
                    if let Some(w) = (!landscape)
                        .then(|| top_bar.draw(frame, &menu_skin, &keys, &shown))
                        .flatten()
                    {
                        let was_open = shown.iter().any(|(s, open)| *s == w && *open);
                        inv_ui.open = false;
                        quest_ui.journal = false;
                        wonders_ui.open = false;
                        map_ui.set_open(false, now, [feet.x, feet.z]);
                        aug_ui.set_open(false);
                        bar_ui.open = false;
                        if portal_menu
                            .as_ref()
                            .is_some_and(|p| gate_spells.contains(p))
                        {
                            portal_menu = None;
                        }
                        prefs.borrow_mut().ui.open = false;
                        paused = false;
                        settings_from_bar = false;
                        if !was_open {
                            match w {
                                Window::Inventory => inv_ui.open = true,
                                Window::Journal => quest_ui.journal = true,
                                Window::Wonders => wonders_ui.open = true,
                                Window::Map => map_ui.set_open(true, now, [feet.x, feet.z]),
                                Window::Augments => aug_ui.set_open(true),
                                Window::ActionBars => bar_ui.toggle(bar_shown),
                                Window::Settings => {
                                    paused = true;
                                    settings_from_bar = true;
                                    prefs.borrow_mut().ui.show();
                                }
                                Window::Gate => portal_menu = gate_id,
                                Window::Menu => paused = true,
                            }
                        }
                    }
                    world.report("top_bar_buttons", shown.len());
                }
                // The cheat menu (Ctrl+Shift+F12): drawn over everything, carried
                // out here; rule changes go to the host as intents.
                if cheat_ui.open || cheat_ui.stats {
                    // The numbers, twice a second (the census walks the world).
                    if now - cheat_stats.0 >= 0.5 || now < cheat_stats.0 {
                        cheat_stats = (now, solvane_game::cheat_ui::stats_lines(world, frame));
                    }
                }
                // (Not over the open menu: its Logs page has the same numbers.)
                if cheat_ui.stats && !cheat_ui.open {
                    for l in &cheat_stats.1 {
                        frame
                            .ui
                            .text_styled(Anchor::Right, l.as_str(), 13.0, rgb(230, 230, 230));
                    }
                }
                if cheat_ui.open {
                    let me_now = host.player(who);
                    let my_unit = me_now.map(|p| p.unit);
                    let target = my_unit
                        .and_then(|u| host.fight().unit(u).target())
                        .filter(|t| host.fight().unit(*t).alive())
                        .map(|t| host.unit_name(t).to_string());
                    let gate_key = top_bar::key_name(keys.get(Action::Gate));
                    let (hour, _) = SkyClock::sky_of(&rules.world, clock_s);
                    let v = CheatView {
                        gm: me_now.is_some_and(|p| p.kit.gm),
                        aggro_off: guest_aggro_off
                            || my_unit.is_some_and(|u| host.fight().aggro_off(u)),
                        god: guest_god || my_unit.is_some_and(|u| host.fight().unhurt(u)),
                        level: me_now.map_or(1, |p| p.kit.level),
                        level_cap: rules.progression.level_cap,
                        target,
                        clock: SkyClock::label(&rules.world, clock_s),
                        hour,
                        weather: weather_sys.override_kind(),
                        feet: me_now.map_or([0.0; 3], |p| p.feet),
                        messages: &combat_hud.log,
                        stats: &cheat_stats.1,
                        library: &library,
                        gate_key: &gate_key,
                        owns_world: !matches!(session, Session::Guest(_)),
                    };
                    let pick = cheat_ui.draw(frame, &menu_skin, now, &v);
                    let gm_on = v.gm;
                    let yaw = me_now.map_or(0.0, |p| p.yaw_deg);
                    match pick {
                        Some(CheatPick::Cheat(c)) => {
                            if session.guest() {
                                match c {
                                    Cheat::AggroOff(on) => guest_aggro_off = on,
                                    Cheat::God(on) => guest_god = on,
                                    _ => {}
                                }
                            }
                            session.act(&mut host, who, Intent::Cheat(c))
                        }
                        Some(CheatPick::Gm(on)) => {
                            session.act(&mut host, who, Intent::Gm(on));
                            cheat_ui.said =
                                format!("GM powers on the bar: {}", if on { "on" } else { "off" });
                        }
                        Some(CheatPick::Gate) => {
                            if !gm_on {
                                session.act(&mut host, who, Intent::Gm(true));
                            }
                            cheat_gate = true;
                            cheat_ui.open = false;
                        }
                        Some(CheatPick::Windstride) => {
                            if !gm_on {
                                session.act(&mut host, who, Intent::Gm(true));
                            }
                            session.act(&mut host, who, Intent::UseAbility("gm_windstride".into()));
                            cheat_ui.said = "Windstride".into();
                        }
                        Some(CheatPick::Hour(h)) => {
                            let day = (clock_s / rules.world.clock.day_s).floor().max(0.0) as u64;
                            clock_s = rules.world.world_s_at(day, h as f64);
                            cheat_ui.said =
                                format!("The time is {}", SkyClock::label(&rules.world, clock_s));
                        }
                        Some(CheatPick::HourLater) => {
                            clock_s = SkyClock::hour_later(&rules.world, clock_s);
                            cheat_ui.said =
                                format!("The time is {}", SkyClock::label(&rules.world, clock_s));
                        }
                        Some(CheatPick::Weather(w)) => {
                            weather_sys.set_override(w);
                            cheat_ui.said = format!(
                                "Weather: {}",
                                w.map_or("the regions' own", |w| w.as_str())
                            );
                        }
                        Some(CheatPick::Teleport { x, z }) => {
                            let b = continent.map.bounds;
                            if x < b[0] || z < b[1] || x > b[2] || z > b[3] {
                                cheat_ui.said = format!("{x:.0}, {z:.0} is off the map");
                            } else {
                                let feet = [x, continent.height(x, z), z];
                                session.act(
                                    &mut host,
                                    who,
                                    Intent::Cheat(Cheat::PutAt { feet, yaw_deg: yaw }),
                                );
                            }
                        }
                        Some(CheatPick::RevealMap) => {
                            charting.reveal_all();
                            cheat_ui.said = "The whole map is charted".into();
                        }
                        Some(CheatPick::Stats(on)) => {
                            cheat_ui.said =
                                format!("Stats overlay: {}", if on { "on" } else { "off" });
                        }
                        None => {}
                    }
                }
                if quest_demo {
                    for i in quest_check.step(&mut host, who, &folk, &mut quest_ui, now) {
                        session.act(&mut host, who, i);
                    }
                    quest_check.check(world, now);
                }
                if trade_demo {
                    for i in trade_check.step(world, &mut host, who, &folk, &mut trade_ui, now) {
                        session.act(&mut host, who, i);
                    }
                    trade_check.check(world, now);
                }
                if services_demo {
                    for i in services_check.step(
                        world,
                        &mut host,
                        who,
                        &folk,
                        &mut service_ui,
                        &mut trade_ui,
                        now,
                    ) {
                        session.act(&mut host, who, i);
                    }
                    services_check.check(world, now);
                }
                let mut bot_done = bot.phase() == solvane_game::bot::FightPhase::Done;
                if hud_demo {
                    for i in hud_check.step(&mut host, who, &slot_ids, now) {
                        session.act(&mut host, who, i);
                    }
                    hud_check.check(world, &host, who, now);
                }
                if items_demo {
                    let (intents, done) = items_check.hunt(&mut host, who, now);
                    for i in intents {
                        session.act(&mut host, who, i);
                    }
                    bot_done = done;
                }
                if demo {
                    for i in
                        items_check.demo(&host, who, &mut inv_ui, bot_done, loot_click.open(), now)
                    {
                        session.act(&mut host, who, i);
                    }
                }
                world.report("face morphs", face.has_faces());
                items_check.check(
                    world,
                    &host,
                    who,
                    in_hand.as_ref().map_or(0, Held::count),
                    demo && bot_done,
                );

                parts.mark(world, "doorways and screens");
                // Self-checks for verify runs.
                let ground = continent.height(feet.x, feet.z);
                // (Not while SOLVANE_HERD, a cat shot or a far camp shot holds the camera
                // far off: the land streams round the camera there, not the player.)
                if shot_herd.is_none() && shot_cat.is_none() && !camp_eye_away {
                    // (On it, or under it in a dungeon's air.)
                    let on_land = feet.y > ground - 0.6 || carved.is_some();
                    if !on_land && !land_gap_told {
                        // Where it first went wrong, for the verify report.
                        land_gap_told = true;
                        world.report(
                            "land_gap_first",
                            format!(
                                "feet {:.1} {:.1} {:.1}, ground {ground:.1}",
                                feet.x, feet.y, feet.z
                            ),
                        );
                    }
                    world.check("the player stays on the land", on_land);
                }
                if let Some(last) = last_feet {
                    moved_m += Vec3::new(feet.x - last.x, 0.0, feet.z - last.z).length();
                }
                last_feet = Some(feet);
                was_airborne |= !state.grounded && feet.y > ground + 0.3;
                for layer in [solvane_game::bodies::UPPER, solvane_game::bodies::FLINCH] {
                    if world.layer_weight(me, layer)? > 0.5 {
                        states_seen.insert(format!("layer:{layer}"));
                    }
                }
                if let Some(s) = world.anim_state(me) {
                    states_seen.insert(s.to_string());
                }
                for (u, b) in &mob_bodies {
                    let p = world.world_transform(b.entity)?.w_axis.truncate();
                    // Where the land, a dungeon's floor or the water holds it (the
                    // height the mob loop puts it at).
                    let tall = creature_models.models[&b.model].height_m;
                    let want = map_towns.body_y(p.to_array(), tall);
                    let on_land = (p.y - want).abs() < 0.3;
                    if !on_land && !mob_gap_told {
                        // The first one that went wrong, for the verify report.
                        mob_gap_told = true;
                        let m = host.mob(*u);
                        world.report(
                    "mob_land_gap_first",
                    format!(
                        "{} at {:.1} {:.1} {:.1}, belongs at {want:.1} (land {:.1}, water {:?}), alive {}",
                        m.map_or("?", |m| m.creature.as_str()),
                        p.x,
                        p.y,
                        p.z,
                        continent.height(p.x, p.z),
                        continent.water_level(p.x, p.z),
                        host.fight().unit(*u).alive()
                    ),
                );
                    }
                    world.check("mobs stand on the land", on_land);
                }
                if bot.phase() == solvane_game::bot::FightPhase::Done {
                    done_at.get_or_insert(now);
                }
                // A second after the bot is done, when the last blow has been shown.
                if demo && done_at.is_some_and(|t| now > t + 1.0) {
                    world.check("the bot walked to the camp (40 m or more)", moved_m > 40.0);
                    world.check("a jump left the ground", was_airborne);
                    world.check(
                        "walking and running play their clips",
                        states_seen.contains("run") && states_seen.contains("walk"),
                    );
                    world.check("footsteps sound", steps > 10);
                    world.check(
                        "the bot pulled with its opener",
                        bot.used.first().map(String::as_str) == bot.opener.as_deref(),
                    );
                    world.check("the gnoll died", kills >= 1);
                    world.check("the player lived", !player_died);
                    world.check("blows landed", hits_seen > 5);
                    world.check("the fight was heard", sounds.stats.fight > 10);
                    world.check("the place has its air", sounds.stats.beds >= 1);
                    world.check(
                        "the gnoll attacked and died on screen",
                        mob_states_seen.contains("attack") && mob_states_seen.contains("death"),
                    );
                    if rig.baked > 0 {
                        world.check("the player swung", states_seen.contains("layer:upper"));
                        world.check("fighters looked at their targets", most_looking >= 1);
                        world.check(
                            "the player fought from a fighting stance",
                            states_seen.contains("ready")
                                || states_seen.contains("fwalk")
                                || states_seen.contains("frun"),
                        );
                    }
                    world.check("the combat log has lines", combat_hud.log.len() >= 5);
                    world.check(
                        "damage numbers rose from the fighters",
                        numbers.shown > 5 && numbers_seen >= 1,
                    );
                    world.check(
                        "a click on the target picks it",
                        clicks_tried >= 3 && clicks_right * 10 >= clicks_tried * 7,
                    );
                    world.report("numbers shown", numbers.shown);
                    world.report(
                        "clicks on the target",
                        format!("{clicks_right} of {clicks_tried}"),
                    );
                }
                // With another process as the guest, the host stays a while longer,
                // so the guest's own checks run before its host is gone.
                let linger = if coop_demo && !in_process { 8.0 } else { 1.0 };
                if (coop_demo || guest_demo) && done_at.is_some_and(|t| now > t + linger) {
                    // (Seen at any time: a guest in another process may be home again by now.)
                    world.check("the other player is drawn", other_drawn);
                    if coop_demo {
                        world.check("a friend joined", friends_joined >= 1);
                        if in_process {
                            world.check("the friend received the world", matches!(&peer, Some(Peer::Guests(group)) if group.iter().any(|g| g.world().is_mirror())));
                            world.check("the friend saw the blows", friend_seen.0 > 5);
                            world.check("the friend saw the kill", friend_seen.1 >= 1);
                        }
                    } else {
                        world.check(
                            "the guest plays in the host's world",
                            host.is_mirror() && who != PlayerId(0),
                        );
                    }
                    // Loading takes a varying number of frames: a co-op verify run
                    // asks for plenty and ends here, once its checks have run.
                    if engine::env::verify_run() {
                        world.request_exit();
                    }
                }
                other_drawn |= others.count() >= 1;
                world.report("others_drawn", others.count());
                world.report("feet", format!("{:.1} {:.1} {:.1}", feet.x, feet.y, feet.z));
                world.report("spell_effects_played", spell_fx.played);
                world.report("rifts_opened", rifts.opened);
                world.report("rift_open_frames", rifts.open_frames);
                world.report("speed", speed);
                world.report("moved_m", moved_m);
                world.report("anim_state", world.anim_state(me).unwrap_or("").to_string());
                world.report(
                    "anim_states_seen",
                    states_seen.iter().cloned().collect::<Vec<_>>().join(" "),
                );
                world.report(
                    "mob_states_seen",
                    mob_states_seen
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" "),
                );
                world.report("intents", host.log().len());
                world.report(
                    "site",
                    host.player(who)
                        .and_then(|p| p.site.clone())
                        .unwrap_or_default(),
                );
                world.report("sites_arrived", arrived);
                world.report("footsteps", steps);
                world.report("bot_phase", format!("{:?}", bot.phase()));
                world.report("bot_used", bot.used.join(" "));
                world.report("hits_seen", hits_seen);
                world.report("kills", kills);
                if let Some(p) = host.player(who) {
                    world.report("level", p.kit.level);
                    world.report(
                        "xp",
                        format!("{:.0} / {:.0}", p.kit.xp, rules.xp_to_next(p.kit.level)),
                    );
                    world.report("xp_debt", format!("{:.0}", p.kit.debt));
                    world.report("levels_gained", levels_gained);
                    if player_kills > 0 && demo {
                        world.check("kills gave experience", p.kit.xp > 0.0 || levels_gained > 0);
                    }
                }
                world.report("fight_s", fight_s);
                world.report("player_hp", host.fight().unit(my_unit).hp());
                world.report("most_looking_at_targets", most_looking);
                world.report("in_combat", in_fight);
                world.report(
                    "log_tail",
                    combat_hud
                        .log
                        .iter()
                        .rev()
                        .take(6)
                        .map(|(l, _)| l.clone())
                        .collect::<Vec<_>>()
                        .join(" | "),
                );
                // The game menu and saves (alpha M5).
                if character.is_some() {
                    // Only intercept close once this character is in the world and can be saved.
                    world.set_handle_close(!demo && !front_demo);
                    let request = automatic_save(
                        world.take_close_requested(),
                        since_save,
                        rules.session.save.autosave_seconds,
                    );
                    let autosave = matches!(request, Some(MenuPick::Save));
                    // A pick from the HUD (parting with a companion) takes the menu's path.
                    let request = request.or(hud_pick.take());
                    let mut save_now = false;
                    let mut leave = None;
                    if paused || request.is_some() {
                        let line = match &session {
                            Session::Solo => None,
                            Session::Hosting(_) if companion => Some(format!(
                                "Local party  ·  {} travelling",
                                host.players().count()
                            )),
                            Session::Hosting(hs) => Some(match hs.code() {
                                Some(c) => format!("Friends join with the code {c}"),
                                None => "Opening the world to friends...".to_string(),
                            }),
                            Session::Guest(_) => {
                                Some("You are a guest in a friend's world".to_string())
                            }
                        };
                        let invite = matches!(session, Session::Solo);
                        let local_ready =
                            (invite && in_process) || (companion && coop_code.is_some());
                        // Settings open over the menu; Done (or Escape) comes back to it.
                        let pick = if request.is_some() {
                            request
                        } else if roster.open {
                            roster.draw(frame, &menu_skin, now, &host, folk.givers(), played_s)
                        } else if prefs.borrow().ui.open {
                            prefs.borrow_mut().screen(world, frame, &menu_skin)?;
                            // Opened from the top bar or its key: done goes back to play.
                            if settings_from_bar && !prefs.borrow().ui.open {
                                settings_from_bar = false;
                                paused = false;
                            }
                            None
                        } else {
                            game_menu(
                                frame,
                                &menu_skin,
                                now,
                                host.calm(),
                                saved_at,
                                invite,
                                line.as_deref(),
                                rules,
                                &host,
                            )
                        };
                        match pick {
                            Some(MenuPick::Recruit) if local_ready => {
                                if let Ok(c) = roster.recruit(
                                    &host,
                                    folk.givers(),
                                    played_s,
                                    rules.session.party.max_players,
                                ) {
                                    let copy = Host::new(
                                        rules,
                                        solvane_game::host::OpenGround,
                                        "Joining",
                                        vec![],
                                    );
                                    if let Some(code) = coop_code.as_deref().filter(|_| companion) {
                                        add_local(&mut peer, &relay, code, c, copy);
                                    } else {
                                        companion = true;
                                        local_friend = Some((c, copy));
                                        session = Session::Hosting(Box::new(HostSide::open(
                                            net::memory_hub(&relay, &my_name),
                                            options(&my_name),
                                            &mut host,
                                        )));
                                    }
                                    paused = false;
                                }
                            }
                            Some(MenuPick::Part(name)) if host.party_calm() => {
                                match roster.save(&host, &map_id, played_s) {
                                    Ok(()) => {
                                        if let Some(Peer::Guests(group)) = peer.as_mut() {
                                            group.retain_mut(|bg| {
                                                if bg.name != name {
                                                    return true;
                                                }
                                                if let Some(id) = bg.side.me() {
                                                    host.leave(id);
                                                }
                                                bg.side.leave();
                                                false
                                            });
                                        }
                                        roster.part_one(&name);
                                        companion_ui.close();
                                        // The last one gone: back to playing alone.
                                        if !matches!(&peer, Some(Peer::Guests(group)) if !group.is_empty())
                                        {
                                            peer = None;
                                            if let Session::Hosting(hs) = &mut session {
                                                hs.leave();
                                            }
                                            session = Session::Solo;
                                            host.stop_publishing();
                                            relay = net::Relay::new();
                                            local_friend = None;
                                            coop_code = None;
                                            companion = false;
                                            roster.part();
                                        }
                                        save_now = true;
                                        combat_hud.say(format!("{name} heads home."), "gold");
                                    }
                                    Err(e) => {
                                        combat_hud
                                            .say(format!("{name} could not save: {}", e.0), "bad");
                                    }
                                }
                            }
                            Some(MenuPick::Recruit) => roster.open = false,
                            Some(MenuPick::Part(name)) => {
                                combat_hud.say(
                                    format!("Finish the fight before {name} can leave."),
                                    "bad",
                                );
                            }
                            Some(MenuPick::Difficulty(mode)) => {
                                host.choose_difficulty(mode);
                            }
                            Some(MenuPick::Settings) => prefs.borrow_mut().ui.show(),
                            Some(MenuPick::Invite) => {
                                match HubConfig::load(&root()) {
                                    Ok(cfg) => {
                                        session = Session::Hosting(Box::new(HostSide::open(
                                            cfg.connect(&my_name),
                                            options(&my_name),
                                            &mut host,
                                        )));
                                        combat_hud
                                            .say("Opening your world to friends...".into(), "gold");
                                    }
                                    Err(e) => {
                                        combat_hud.say(format!("Co-op is not set up: {e}"), "bad")
                                    }
                                }
                                paused = false;
                            }
                            Some(MenuPick::Resume) => paused = false,
                            Some(MenuPick::Save) => save_now = true,
                            Some(MenuPick::ToMenu) => {
                                save_now = true;
                                leave = Some(true);
                            }
                            Some(MenuPick::Quit) => {
                                save_now = true;
                                leave = Some(false);
                            }
                            None => {}
                        }
                    }
                    // SOLVANE_DEMO=front: save once the world has run a few seconds.
                    if front_demo && now > 8.0 && front_check == 0 {
                        save_now = true;
                        front_check = 1;
                    }
                    // SOLVANE_DEMO=menu: then Save and quit to menu, once.
                    // Both plays report what the world and the GPU hold 25 s after
                    // entering (the second must not hold more: nothing of the first
                    // is left), and the first leaves for the menu at 30 s.
                    if front_demo && setting("SOLVANE_DEMO").as_deref() == Some("menu") {
                        let since = now - *entered_at.get_or_insert(now);
                        let trips = MENU_TRIPS.load(std::sync::atomic::Ordering::Relaxed);
                        if since > 25.0 && front_check == 2 {
                            world.report(
                                format!("census_play{}", trips + 1),
                                world.resource_census().to_string(),
                            );
                            front_check = 3;
                        }
                        if since > 30.0 && front_check == 3 && trips == 0 {
                            front_check = 4;
                            save_now = true;
                            leave = Some(true);
                        }
                    }
                    if save_now {
                        let c = character.as_ref().expect("checked above");
                        match host.character_save(
                            who,
                            c,
                            front::WORLD,
                            &map_id,
                            played_s,
                            now_s(),
                            version(),
                        ) {
                            Some(mut new) => {
                                new.chart = charting.save();
                                if in_process
                                    && !demo
                                    && !front_demo
                                    && (companion || matches!(session, Session::Solo))
                                {
                                    roster.record(&mut new);
                                }
                                // A guest saves its character; the world is the host's.
                                let guest = session.guest();
                                // The Heirloom Chest first: a crash between the two keeps
                                // a thing twice rather than losing it.
                                let chest = match host.heirloom_of(who).filter(|_| !guest) {
                                    Some(cells) => saves.save_heirloom(&cells).map(|_| ()),
                                    None => Ok(()),
                                };
                                let primary = chest
                                    .and_then(|_| saves.save_character(&new))
                                    .and_then(|_| {
                                        if guest {
                                            return Ok(());
                                        }
                                        world_save = host.world_save(
                                            world_save.clone(),
                                            clock_s,
                                            now_s(),
                                            version(),
                                        );
                                        saves.save_world(&world_save).map(|_| ())
                                    });
                                // A broken companion folder cannot prevent the hero and world
                                // from saving. Keep playing on any error and retry next interval.
                                let wrote = roster
                                    .finish_save(primary, &host, &map_id, played_s, &mut leave);
                                since_save = 0.0;
                                match wrote {
                                    Ok(_) => {
                                        saved_at = Some(now);
                                        if !autosave {
                                            combat_hud.say("Saved.".into(), "gold");
                                        }
                                    }
                                    Err(e) => {
                                        saved_at = None;
                                        paused = false;
                                        combat_hud.say(format!("Save incomplete: {}", e.0), "bad");
                                    }
                                }
                                character = Some(new);
                            }
                            None => {
                                leave = None;
                                since_save = 0.0;
                                paused = false;
                                combat_hud
                                    .say("Nothing to save: the character left.".into(), "bad");
                            }
                        }
                    }
                    if front_demo && front_check == 1 {
                        front_check = 2;
                        let c = character.as_ref().expect("checked above");
                        let stem = solvane_rules::save::slug(&c.name);
                        let back = saves.load_character(&stem, version());
                        world.check(
                            "the made character saves and loads back the same",
                            back.as_ref().is_ok_and(|b| b == c),
                        );
                        // What differs, when it does: the fields by name.
                        match &back {
                            Ok(b) if b != c => world.report("front_save_diff", save_diff(c, b)),
                            Err(e) => world.report("front_save_diff", e.0.clone()),
                            Ok(_) => {}
                        }
                        world.check(
                            "the made character is an orc shaman",
                            c.people == "orc" && c.class == "shaman",
                        );
                        world.check(
                            "the saved place is where the character stands",
                            c.place.as_ref().is_some_and(|p| {
                                Vec3::from_array(p.feet).distance(feet) < 1.0 && p.map == map_id
                            }),
                        );
                        world.report("front_demo_character", c.name.clone());
                        world.report(
                            "front_demo_save",
                            saves.character_path(&stem).display().to_string(),
                        );
                    }
                    // Leaving: friends are told (they save and go home), a guest leaves the host.
                    if leave.is_some() {
                        match &mut session {
                            Session::Hosting(hs) => {
                                hs.close();
                                hs.leave();
                            }
                            Session::Guest(g) => g.leave(),
                            Session::Solo => {}
                        }
                    }
                    match leave {
                        // Back to the menu: the game drops this play, resets the
                        // world and opens the title room again (main's ToMenu).
                        Some(true) => to_menu.ask(None),
                        Some(false) => world.request_exit(),
                        None => {}
                    }
                    world.report("paused", paused);
                    world.report("played_s", played_s);
                }
                Ok(())
            }))
        },
    ))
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
    Invite,
    Resume,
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

/// The game menu (Escape): a narrow glass panel over the dimmed world.
/// `invite`: offer to open the world to friends; `coop`: a line about the
/// co-op session (the code friends join with).
fn game_menu(
    frame: &Frame,
    skin: &UiSkin,
    now: f32,
    calm: bool,
    saved_at: Option<f32>,
    invite: bool,
    coop: Option<&str>,
    rules: &Rules,
    host: &Host,
) -> Option<MenuPick> {
    use engine::egui::{pos2, vec2, Align2, Rect};
    let ui = frame.ui.skin(skin, now).design_height(900.0);
    let s = ui.size();
    let panel = Rect::from_center_size(pos2(s.x * 0.5, s.y * 0.5), vec2(340.0, 648.0));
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
        .button("gm_save", b(2.0), "Save", ButtonKind::Normal, calm)
        .clicked
    {
        pick = Some(MenuPick::Save);
    }
    if ui
        .button(
            "gm_menu",
            b(3.0),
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
            b(4.0),
            "Save and quit game",
            ButtonKind::Danger,
            true,
        )
        .clicked
    {
        pick = Some(MenuPick::Quit);
    }
    if invite
        && ui
            .button(
                "gm_invite",
                b(5.0),
                "Invite friends",
                ButtonKind::Normal,
                true,
            )
            .clicked
    {
        pick = Some(MenuPick::Invite);
    }
    if let Some(line) = coop {
        ui.label(
            pos2(panel.center().x, b(5.0).center().y),
            Align2::CENTER_CENTER,
            line,
            "body",
        );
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
        .map(|(id, p)| ((p.feet[0] - me.feet[0]).hypot(p.feet[2] - me.feet[2]), id))
        .filter(|(d, _)| *d <= solvane_game::host::TRADE_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}
