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
//! The player is the MetaHuman Lorenzo from the private PrivateAssets repo
//! (`metahuman/solvane/`, next to this repo or where `PRIVATE_ASSETS`
//! points), with combat clips baked from its Mixamo library
//! (`mixamo/clips/`). Without them, the Actors stand-in from
//! `calibration/assets/` with its own few clips.

use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use solvane_game::bodies::{self, con_color, CreatureModels, PlayerRig};
use solvane_game::bot::{angle_diff, FightBot};
use solvane_game::clips::ClipBook;
use solvane_game::combat_hud::{CombatHud, HudInput};
use solvane_game::encounters::{CreatureLooks, EncountersFile};
use solvane_game::fx::{Bodies, Body, SpellFx, Stage, Timing, BOLT_MPS};
use solvane_game::host::{Event, Host, Motion, TICK_HZ};
use solvane_game::intent::Intent;
use solvane_game::look::{LightFile, RegionLight};
use solvane_game::nav::WalkMap;
use solvane_game::space::LandSpace;
use solvane_game::clips::style_key;
use solvane_game::held::Held;
use solvane_game::inventory_ui::InventoryUi;
use solvane_game::items_check::ItemsCheck;
use solvane_game::{item_view, land, view};
use solvane_rules::fight::FightEvent;
use solvane_rules::{Rules, UnitId};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

const WIDTH: u32 = 1376;
const HEIGHT: u32 = 768;
const FOV_Y: f32 = 50.0;
/// The camp the demo bot fights at.
const DEMO_CAMP: &str = "redjaw_lookout";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

/// The fight keys: Tab targets the next foe, 1..0 use the abilities on the
/// arc, ` (backtick) toggles auto-attack, Escape clears the target
/// (`data/ui.json` controls). Engine's keys lack ` and Escape, so those
/// come from egui.
fn combat_intents(
    input: &Input,
    ctx: &engine::egui::Context,
    slots: &[String],
    auto_attack: bool,
) -> (Vec<Intent>, Vec<bool>) {
    let mut out = vec![];
    if input.pressed(Key::Tab) {
        out.push(Intent::TabTarget);
    }
    const DIGITS: [Key; 10] = [
        Key::Digit1,
        Key::Digit2,
        Key::Digit3,
        Key::Digit4,
        Key::Digit5,
        Key::Digit6,
        Key::Digit7,
        Key::Digit8,
        Key::Digit9,
        Key::Digit0,
    ];
    let mut held = vec![false; slots.len()];
    for (i, k) in DIGITS.iter().enumerate().take(slots.len()) {
        held[i] = input.down(*k);
        if input.pressed(*k) {
            out.push(Intent::UseAbility(slots[i].clone()));
        }
    }
    let (tick, esc) = ctx.input(|i| {
        (
            i.key_pressed(engine::egui::Key::Backtick),
            i.key_pressed(engine::egui::Key::Escape),
        )
    });
    if tick {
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
        if let Some(s) = a.and_then(|a| self.fx.travel_s(a, distance_m)) {
            return s.min(2.5);
        }
        match a {
            Some(a) if a.target == solvane_rules::data::TargetKind::Caster => 0.0,
            Some(a) if a.range > 6.0 || a.spell => (distance_m / BOLT_MPS).min(1.5),
            _ => self.swing_hit_s(unit),
        }
    }
}

/// One mob's body in Engine.
struct MobBody {
    entity: EntityId,
    model: String,
    feet: Vec3,
}

/// The keys and the mouse, turned into intents. Sends only what changed.
#[derive(Default)]
struct Controls {
    sent: Option<(f32, f32)>,
    walk: bool,
    auto_run: bool,
}

impl Controls {
    fn intents(&mut self, input: &Input, dt: f32, yaw: f32, cam: &mut Cam) -> Vec<Intent> {
        let mut out = vec![];
        let look = input.mouse_down(MouseButton::Right);
        let orbit = input.mouse_down(MouseButton::Left);
        let (dx, dy) = input.look_delta(0.15);
        // A/D turn; with the right mouse held they step aside instead.
        let ad = input.axis(Key::A, Key::D);
        let mut new_yaw = yaw;
        let mut right = input.axis(Key::Q, Key::E);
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
        let mut forward = input.axis(Key::S, Key::W) + input.axis(Key::Down, Key::Up);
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
        let walk = input.down(Key::Shift);
        if walk != self.walk {
            out.push(Intent::Walk(walk));
            self.walk = walk;
        }
        if input.pressed(Key::R) {
            self.auto_run = !self.auto_run;
            out.push(Intent::AutoRun(self.auto_run));
        }
        if input.pressed(Key::Space) {
            out.push(Intent::Jump);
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
}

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

    fn place(&self, world: &mut World, land: &Continent, me: EntityId, feet: Vec3) {
        let (y, p) = (self.yaw.to_radians(), self.pitch.to_radians());
        let forward = Vec3::new(y.sin() * p.cos(), p.sin(), y.cos() * p.cos());
        // The pivot sits above the head, so the player stands low in the frame.
        let pivot = feet + Vec3::Y * 2.15;
        let room = world
            .cast_sphere_ignoring(pivot, -forward, 0.25, self.distance, me)
            .map_or(self.distance, |hit| (hit.distance - 0.1).max(0.6));
        let mut eye = pivot - forward * room;
        eye.y = eye.y.max(land.height(eye.x, eye.z) + 0.5);
        world.look_first_person(eye, self.yaw, self.pitch);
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
    world.set_atmosphere(air.map(|a| {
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
    }))?;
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
    let g = &l.grade;
    world.set_color_grade(ColorGrade {
        exposure: g.exposure,
        contrast: g.contrast,
        saturation: g.saturation,
        temperature: g.temperature,
        tint: 0.0,
        shadows: Vec3::from_array(g.shadows),
        highlights: Vec3::from_array(g.highlights),
        vignette: g.vignette,
    })?;
    world.set_ambient_occlusion(Some(AmbientOcclusion::new(
        l.ambient_occlusion.radius_m,
        l.ambient_occlusion.intensity,
    )?));
    Ok(())
}

fn main() -> EngineResult<()> {
    // The rules live as long as the game (the fight borrows them).
    let rules: &'static Rules =
        Box::leak(Box::new(Rules::load(root().join("../data")).map_err(bad)?));
    let area = Arc::new(Area::load(&land::areas_dir(), "suncoast_patch").map_err(bad)?);
    // The continent the patch is set into (world plan W1): the land beyond it.
    let continent = Arc::new(Continent::new(
        // (The map names it "Veridia"; its folder is lower case, which matters off Windows.)
        WorldMap::load(
            &root().join("../data"),
            &area.map.continent.as_deref().unwrap_or("veridia").to_lowercase(),
        )
        .map_err(bad)?,
        Some(area.clone()),
        8.0,
    ));
    let mut host = Host::new(
        rules,
        LandSpace { area: area.clone() },
        area.region_name(),
        area.sites(),
    )
    .with_continent(area.map.continent.clone());
    let looks = CreatureLooks::load(&root().join("../data/looks/creatures.json")).map_err(bad)?;
    let camps = EncountersFile::load(&root().join("../data/encounters.json"))
        .map_err(bad)?
        .camps("suncoast_patch", rules, &looks)
        .map_err(bad)?;
    let creatures: Vec<String> = camps
        .iter()
        .flat_map(|c| c.mobs.iter().map(|m| m.creature.clone()))
        .collect();
    let demo_camp = camps.iter().find(|c| c.id == DEMO_CAMP).map(|c| c.at);
    host.spawn_camps(camps, |x, z| area.height(x, z))
        .map_err(bad)?;
    let creature_models =
        CreatureModels::load(&root().join("assets/creatures"), looks, &creatures)?;
    let demo = setting("SOLVANE_DEMO")
        .map_or_else(|| std::env::var_os("ENGINE_VERIFY").is_some(), |v| v != "0");
    // SOLVANE_DEMO=items: no walk and no long fight, only the items pass
    // (a one-hit gnoll in front of the player, its loot, the inventory screen).
    let items_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "items");
    // SOLVANE_DEMO=hud: companions and three Redjaws for the HUD (hud_check.rs).
    let hud_demo = setting("SOLVANE_DEMO").is_some_and(|v| v == "hud");
    let mut hud_check = solvane_game::hud_check::HudCheck::default();
    let mut hud_ms = 0.0f32;
    if items_demo {
        // A loot seed whose first kill drops a rare mace: the weapon in the
        // hand changes when it is worn (the hunt goes on if it does not).
        host.set_loot_seed(88);
    }
    let light = LightFile::load(&root().join("../data/looks/light.json")).map_err(bad)?;
    let light = light.region(&area.biome.id).map_err(bad)?.clone();
    let hour = setting("SOLVANE_HOUR")
        .and_then(|h| h.parse::<f32>().ok())
        .unwrap_or(light.hour);
    let mut start = area
        .map
        .start
        .clone()
        .ok_or_else(|| bad("the map has no start"))?;
    // SOLVANE_START=<place id> (valenport, grom_vash, ...): start there
    // instead, on the nearest road, facing along it.
    if let Some(id) = setting("SOLVANE_START") {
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
                start.yaw_deg = (way[1][0] - way[0][0]).atan2(way[1][1] - way[0][1]).to_degrees();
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
                        [s[0][0] + (s[1][0] - s[0][0]) * t, s[0][1] + (s[1][1] - s[0][1]) * t]
                    })
                });
                if let Some(q) = cross {
                    start.at = q;
                    let (dx, dz) = (place.at[0] - q[0], place.at[1] - q[1]);
                    start.yaw_deg = dx.atan2(dz).to_degrees();
                }
            }
        }
    }
    // Stand on the middle of the road, if the start is by one.
    if let Some((d, w, q)) = area.road(start.at[0], start.at[1]) {
        if d < w && continent.patch_at(start.at[0], start.at[1]).is_some() {
            start.at = q;
        }
    }
    let feet0 = Vec3::new(
        start.at[0],
        continent.height(start.at[0], start.at[1]) + 0.05,
        start.at[1],
    );
    let who = host.join("Lorenzo", feet0.to_array(), start.yaw_deg);
    let my_unit = host
        .player(who)
        .map(|p| p.unit)
        .ok_or_else(|| bad("no player"))?;
    let kit = host
        .player(who)
        .map(|p| p.kit.clone())
        .ok_or_else(|| bad("no player"))?;
    let abilities = host.fight().unit(my_unit).sheet().abilities.clone();
    let slot_ids: Vec<String> = abilities.iter().map(|a| a.id.clone()).collect();
    let style = rules.class(&kit.class).map_err(bad)?.weapon.style;
    let book = ClipBook::load(root().join("../data/looks/clips.json")).map_err(bad)?;
    let abilities: Vec<_> = abilities.iter().map(|a| (**a).clone()).collect();
    let rig: PlayerRig = bodies::player_rig(&root(), &book, style, &abilities)?;
    eprintln!(
        "solvane: player {} with {} combat clips baked in {:.1} s",
        rig.kind, rig.baked, rig.bake_s
    );
    let mut combat_hud = CombatHud::load(&root().join("ui"))?;
    let item_looks =
        solvane_game::items_look::ItemLooks::load(root().join("../data/looks/items.json")).ok();
    combat_hud.items = item_looks.clone();
    // Items (M2): weapons in hand from what is worn, the inventory screen and the loot window.
    let mut in_hand = item_looks.clone().map(|l| Held::new(&root(), l));
    // Armour and clothes: the worn items as garments on the player (when the wardrobe export is there).
    let outfit_looks = item_looks.clone();
    let mut wardrobe = rig
        .garments
        .as_ref()
        .map(|d| solvane_game::outfit::Wardrobe::new(d, rig.model.clone()));
    let mut inv_ui = InventoryUi::new(&root().join("ui"), item_looks)?;
    // The player's face: blinks, and a wince when hit (morph targets of the Actors player).
    let mut face = solvane_game::face::Face::default();
    let mut lens_on = false;
    let style_holds = book.holds.get(style_key(style)).copied();
    let mut items_check = ItemsCheck::default();
    // The player's painted portrait: one made from this model's face, else its people's.
    let made = match rig.file.as_str() {
        "lorenzo.glb" => Some("img/po_lorenzo.webp".to_string()),
        f => f
            .strip_suffix(".glb")
            .map(|n| format!("img/portraits/player/{n}.webp")),
    };
    combat_hud.portrait = made
        .filter(|p| root().join("ui").join(p).exists())
        .unwrap_or_else(|| solvane_game::combat_hud::portrait_for(&root().join("ui"), &kit.race));
    // Floating numbers: off by default (data/ui.json); SOLVANE_NUMBERS=subtle.
    let numbers = setting("SOLVANE_NUMBERS").is_some_and(|v| v == "subtle");
    // SOLVANE_SHOT=face: the camera on the player's face and no HUD, for painting portraits.
    let face_shot = setting("SOLVANE_SHOT").is_some_and(|v| v == "face");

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
    let walk = Arc::new(WalkMap::from_area(&area, [b[0], b[1], b[2], b[3]], 0.5));
    host.set_walk_map(walk.clone());
    // The bot keeps a wider berth than mobs (its turns are not exact).
    let berth = WalkMap::from_area(&area, [b[0], b[1], b[2], b[3]], 0.9);
    let route = berth
        .path(start.at, stop_at, 400_000)
        .unwrap_or_else(|| vec![stop_at]);
    let mut bot = FightBot::new(route, camp);
    let has = |id: &str| slot_ids.iter().any(|s| s == id);
    bot.opener = has("flash_of_dawn").then(|| "flash_of_dawn".to_string());
    bot.strike = has("sun_lance_smite").then(|| "sun_lance_smite".to_string());
    bot.heals = ["hearth_light_mend_zeal", "hearth_light_mend"]
        .iter()
        .filter(|h| has(h))
        .map(|h| h.to_string())
        .collect();

    let settings = Settings::default()
        .window(WIDTH, HEIGHT)
        .vsync(false)
        .quality(Quality::High);
    let mut body: Option<EntityId> = None;
    let mut mob_bodies: BTreeMap<UnitId, MobBody> = BTreeMap::new();
    // Bodies whose skeleton has no head joint (no look-at for them).
    let mut headless = BTreeSet::new();
    let mut most_looking = 0usize;
    let mut stage = Stage::default();
    let mut spell_fx =
        SpellFx::load(&root().join("../data/fx.json"), &root().join("assets/fx")).map_err(bad)?;
    let mut controls = Controls::default();
    let mut cam = Cam {
        orbit: 0.0,
        pitch: -9.0,
        distance: 6.2,
        yaw: start.yaw_deg,
    };
    let mut drawn_yaw = start.yaw_deg;
    let step_dirt = Sound::stock(Stock::KnockSoft, 0);
    let step_stone = Sound::stock(Stock::KnockHard, 0);
    let mut steps = 0u32;
    let (mut was_airborne, mut moved_m, mut last_feet) = (false, 0.0f32, None::<Vec3>);
    let mut states_seen = BTreeSet::new();
    let mut mob_states_seen = BTreeSet::new();
    let mut arrived = 0u32;
    let (mut swing_n, mut flinch_n, mut casting) = (0usize, 0usize, None::<String>);
    let (mut hits_seen, mut kills, mut player_died) = (0u32, 0u32, false);
    let mut fight_started: Option<f32> = None;
    let mut fight_s = 0.0f32;
    let mut done_at: Option<f32> = None;
    // The map's towns, drawn whole when the player comes near.
    let mut towns = solvane_game::towns::NearTowns::new(continent.clone());
    Engine::run_with_settings("Solvane", settings, move |world, frame| {
        if frame.first {
            world.set_view_distance(4000.0)?;
            apply_light(world, &light, hour)?;
            world.set_eye_adaptation(Some(EyeAdaptation::default()));
            world.set_weathering(Weathering::new(0.6, 0.7)?.edge_width(0.05)?);
            world.set_camera_lens(FOV_Y, 0.1);
            world.set_sim_rate(Some(TICK_HZ))?;
            let stats = land::spawn_land(world, &area, Some(&continent), true)?;
            world.report("piece_meshes", stats.piece_meshes);
            // Every town near the start at once (no pop-in on the first frames).
            let mut drawn = 0;
            while let Some(id) = towns.update(world, feet0)? {
                eprintln!("solvane: drew the town {id}");
                drawn += 1;
            }
            world.report("towns_near_start", drawn);
            let b = world.spawn_animated_shared(
                rig.model.clone(),
                Place::new(feet0.x, feet0.y, feet0.z).with_yaw_deg(start.yaw_deg),
            )?;
            world.set_anim_graph(b, rig.graph())?;
            world.set_foot_ik(b, Some(FootIk::default()))?;
            body = Some(b);
            world.play_sound(
                &Sound::stock(Stock::WindLoop, 0),
                PlaySound::ambient().looped().volume(0.2).fade_in(3.0),
            );
            // The ground streams in around the camera: aim it first, load
            // the ground there, then let the character stand on it.
            cam.place(world, &continent, b, feet0);
            world.prepare_stream(30.0);
            world.add_character(b, Character::default())?;
            world.report("character", rig.kind);
            world.report("combat_clips", rig.baked);
            world.report("clip_bake_s", rig.bake_s);
        }
        let Some(me) = body else { return Ok(()) };
        let now = frame.time;

        // 1. Intents: the bot on the rules tick, or the keys once a frame.
        for _ in 0..frame.sim.steps {
            world.begin_sim_step();
            host.tick();
            if demo && !items_demo && !hud_demo {
                if let (Some(p), Some(v)) = (host.player(who).cloned(), view::combat(&host, who)) {
                    let at = v
                        .target
                        .as_ref()
                        .and_then(|t| host.mob(t.unit))
                        .map(|m| m.feet);
                    for i in bot.step(host.time_s(), frame.sim.dt, &p, &v, at) {
                        host.apply_intent(who, i);
                    }
                }
            }
        }
        if !demo {
            inv_ui.keys(&frame.input);
        }
        let auto_attack = host.fight().unit(my_unit).auto_attacking();
        let mut held = vec![];
        if !demo {
            let yaw = host.player(who).map_or(0.0, |p| p.yaw_deg);
            for i in controls.intents(&frame.input, frame.dt, yaw, &mut cam) {
                host.apply_intent(who, i);
            }
            let (fight_keys, h) =
                combat_intents(&frame.input, frame.ui.ctx(), &slot_ids, auto_attack);
            held = h;
            for i in fight_keys {
                host.apply_intent(who, i);
            }
            let scroll = frame.ui.ctx().input(|i| i.smooth_scroll_delta.y);
            cam.distance = (cam.distance * (-scroll * 0.003).exp()).clamp(2.0, 14.0);
        }

        // 2. Engine carries out the host's move orders: the player...
        let order = host.move_order(who).ok_or_else(|| bad("the player left"))?;
        if let Some(to) = order.teleport {
            world.set_place(
                me,
                Place::new(to[0], to[1] + 0.05, to[2]).with_yaw_deg(order.yaw_deg),
            )?;
        }
        world.walk(me, Vec3::from_array(order.velocity))?;
        if let Some(up) = order.jump_mps {
            world.jump(me, up)?;
        }
        // The body turns smoothly towards the facing (fast, but not a snap).
        let turn = angle_diff(order.yaw_deg, drawn_yaw);
        drawn_yaw += turn.clamp(-720.0 * frame.dt, 720.0 * frame.dt);
        let feet = world.world_transform(me)?.w_axis.truncate();
        if let Some(id) = towns.update(world, feet)? {
            eprintln!("solvane: drew the town {id}");
        }
        world.set_place(
            me,
            Place::new(feet.x, feet.y, feet.z).with_yaw_deg(drawn_yaw),
        )?;

        // ... and the mobs, on the land (they never fall through it).
        let units: Vec<UnitId> = host.mobs().map(|m| m.unit).collect();
        for u in units {
            let Some(m) = host.mob(u).cloned() else {
                continue;
            };
            if m.gone {
                if let Some(b) = mob_bodies.remove(&u) {
                    world.despawn(b.entity);
                }
                continue;
            }
            if let std::collections::btree_map::Entry::Vacant(slot) = mob_bodies.entry(u) {
                let models = creature_models.looks.models_of(&m.creature).map_err(bad)?;
                let model = models[m.variant % models.len()].clone();
                let cm = &creature_models.models[&model];
                let at = Vec3::new(m.feet[0], area.height(m.feet[0], m.feet[2]), m.feet[2]);
                let e = world.spawn_animated_shared(
                    cm.model.clone(),
                    Place::new(at.x, at.y, at.z)
                        .with_yaw_deg(m.yaw_deg)
                        .with_scale(cm.scale),
                )?;
                world.set_anim_graph(e, creature_models.graph(&model))?;
                let con = rules
                    .delta_row(m.level as i32 - kit.level as i32)
                    .con
                    .clone();
                world.set_label(
                    e,
                    Label::new(m.name.clone())
                        .size(14.0)
                        .color(con_color(&con))
                        .above(cm.height_m + 0.35)
                        .max_distance(45.0),
                )?;
                slot.insert(MobBody {
                    entity: e,
                    model,
                    feet: at,
                });
            }
            let Some(o) = host.mob_order(u, frame.dt) else {
                continue;
            };
            let mb = mob_bodies.get_mut(&u).expect("spawned above");
            let mut f = o.teleport.map_or(mb.feet, Vec3::from_array);
            f.x += o.velocity[0] * frame.dt;
            f.z += o.velocity[2] * frame.dt;
            f.y = area.height(f.x, f.z);
            mb.feet = f;
            let scale = creature_models.models[&mb.model].scale;
            world.set_place(
                mb.entity,
                Place::new(f.x, f.y, f.z)
                    .with_yaw_deg(o.yaw_deg)
                    .with_scale(scale),
            )?;
            host.report_mob(u, f.to_array());
            let speed = o.velocity[0].hypot(o.velocity[2]);
            world.set_anim_value(mb.entity, "speed", speed)?;
            world.set_anim_flag(mb.entity, "dead", !host.fight().unit(u).alive())?;
            if let Some(s) = world.anim_state(mb.entity) {
                mob_states_seen.insert(s.to_string());
            }
        }

        // 3. ... and reports back.
        let state = world.character(me).unwrap_or_default();
        host.report_motion(
            who,
            Motion {
                feet: feet.to_array(),
                grounded: state.grounded,
                velocity: state.velocity.to_array(),
            },
        );
        let speed = Vec3::new(state.velocity.x, 0.0, state.velocity.z).length();
        let back = host.player(who).is_some_and(|p| p.forward < 0.0);
        let me_unit = host.fight().unit(my_unit);
        let (in_fight, dead) = (me_unit.engaged(), !me_unit.alive());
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
        )?;

        // 4. Events: clips start now; the rest goes on stage and shows
        // when the blow lands.
        let events = host.take_events();
        for e in &events {
            let Event::Fight(fe) = &e.event else { continue };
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
        swing_times.insert(my_unit, rig.swing_hit_s);
        stage.push(
            events,
            now,
            &Blows {
                host: &host,
                fx: &spell_fx,
                swing: swing_times,
            },
        );

        let mut bodies = Bodies::default();
        bodies.units.insert(
            my_unit,
            Body {
                entity: me,
                alive: !dead,
                height_m: 1.8,
            },
        );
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
        let looking = solvane_game::bodies::look_at_targets(world, host.fight(), &bodies, &mut headless);
        most_looking = most_looking.max(looking);
        for e in stage.due(now) {
            if let Some((line, tone)) = view::log_line(&host, who, &e) {
                combat_hud.say(line, tone.style());
            }
            match &e {
                Event::Landed { fall_m, .. } if *fall_m > 0.2 => {
                    world.play_sound(&step_dirt, PlaySound::at(feet).volume(0.5).pitch(0.8));
                }
                Event::Arrived { .. } => arrived += 1,
                Event::Fight(fe) => {
                    spell_fx.on_event(world, fe, &bodies, host.fight());
                    match fe {
                        FightEvent::Hit {
                            target,
                            amount,
                            crit,
                            user,
                            ..
                        } => {
                            hits_seen += 1;
                            let at = bodies.get(*target).map_or(feet, |b| {
                                world
                                    .world_transform(b.entity)
                                    .map_or(feet, |m| m.w_axis.truncate())
                                    + Vec3::Y * b.height_m * 0.7
                            });
                            let pitch = if *crit {
                                0.7
                            } else {
                                0.95 + (hits_seen % 4) as f32 * 0.05
                            };
                            world.play_sound(
                                &step_stone,
                                PlaySound::at(at)
                                    .volume(if *crit { 0.55 } else { 0.35 })
                                    .pitch(pitch),
                            );
                            if numbers && (*user == my_unit || *target == my_unit) {
                                let c = if *crit {
                                    rgb(236, 213, 154)
                                } else {
                                    rgb(240, 240, 240)
                                };
                                world.float_text(
                                    at + Vec3::Y * 0.3,
                                    format!("{}", amount.round() as i64),
                                    c,
                                );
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
                        FightEvent::Died { unit, .. } => {
                            if *unit == my_unit {
                                player_died = true;
                            } else {
                                kills += 1;
                                if let Some(b) = bodies.get(*unit) {
                                    world.remove_label(b.entity);
                                }
                                let at = bodies
                                    .get(*unit)
                                    .and_then(|b| world.world_transform(b.entity).ok())
                                    .map_or(feet, |m| m.w_axis.truncate());
                                world.play_sound(
                                    &step_dirt,
                                    PlaySound::at(at).volume(0.6).pitch(0.6),
                                );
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
        for e in world.take_anim_events() {
            if e.name == "footstep" && state.grounded && e.entity == me {
                steps += 1;
                let on_road = match continent.patch_at(feet.x, feet.z) {
                    Some(_) => area.road(feet.x, feet.z).is_some_and(|(d, w, _)| d < w * 0.5),
                    None => continent.road_at(feet.x, feet.z).is_some_and(|r| r.distance < r.width_m * 0.5),
                };
                let (sound, volume) = if on_road {
                    (&step_stone, 0.12)
                } else {
                    (&step_dirt, 0.18)
                };
                let pitch = 0.9 + (steps % 5) as f32 * 0.05;
                world.play_sound(sound, PlaySound::at(feet).volume(volume).pitch(pitch));
            }
        }

        // 5. Camera and HUD (the inventory screen turns the camera to face the player).
        if let (Some(w), Some(l), Some(inv)) =
            (wardrobe.as_mut(), outfit_looks.as_ref(), host.inventory(who))
        {
            w.sync(world, me, rules, l, inv)?;
        }
        face.update(world, me, frame.dt)?;
        if let (Some(h), Some(inv)) = (in_hand.as_mut(), host.inventory(who)) {
            h.sync(world, me, &rig.model, rules, inv, style_holds.as_ref())?;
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
            items_check.doll_cam(world, &area, feet, drawn_yaw);
        } else {
            cam.place(world, &continent, me, feet);
        }
        // The HUD (moon-glass skin). The inventory screen has the whole frame: no HUD under it.
        if let Some(v) = view::combat(&host, who).filter(|_| !inv_ui.open && !face_shot) {
            let walk = view::hud(&host, who);
            let party = view::party(&host, who);
            let target_model = v
                .target
                .as_ref()
                .and_then(|t| mob_bodies.get(&t.unit))
                .map(|b| b.model.as_str());
            let hud_t0 = std::time::Instant::now();
            let out = combat_hud.draw(
                frame,
                &HudInput {
                    combat: &v,
                    walk: walk.as_ref(),
                    party: &party,
                    class_id: &kit.class,
                    held: &held,
                    target_model,
                    time_s: host.time_s(),
                },
            );
            // The HUD's own CPU time (building the egui shapes; a running
            // average, so first-use picture loads fade out), for the perf floor.
            hud_ms += (hud_t0.elapsed().as_secs_f32() * 1000.0 - hud_ms) * 0.05;
            world.report("hud_cpu_ms_avg", format!("{hud_ms:.2}"));
            if let Some(id) = out.ability.and_then(|i| slot_ids.get(i)) {
                host.apply_intent(who, Intent::UseAbility(id.clone()));
            }
            if let Some(u) = out.target {
                host.apply_intent(who, Intent::Target(Some(u as u32)));
            }
            if out.bags {
                inv_ui.open = true;
            }
        }

        if let Some(v) = item_view::inventory(&host, who) {
            for i in inv_ui.draw(frame, &v) {
                host.apply_intent(who, i);
            }
        }
        let mut bot_done = bot.phase() == solvane_game::bot::FightPhase::Done;
        if hud_demo {
            for i in hud_check.step(&mut host, who, &slot_ids, now) {
                host.apply_intent(who, i);
            }
            hud_check.check(world, &host, who, now);
        }
        if items_demo {
            let (intents, done) = items_check.hunt(&mut host, who, now);
            for i in intents {
                host.apply_intent(who, i);
            }
            bot_done = done;
        }
        if demo {
            for i in items_check.demo(&host, who, &mut inv_ui, bot_done, now) {
                host.apply_intent(who, i);
            }
        }
        world.report("face morphs", face.has_faces());
        items_check.check(world, &host, who, in_hand.as_ref().map_or(0, Held::count), demo && bot_done);

        // Self-checks for verify runs.
        let ground = continent.height(feet.x, feet.z);
        world.check("the player stays on the land", feet.y > ground - 0.6);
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
        for b in mob_bodies.values() {
            let p = world.world_transform(b.entity)?.w_axis.truncate();
            world.check(
                "mobs stand on the land",
                (p.y - area.height(p.x, p.z)).abs() < 0.3,
            );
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
        }
        world.report("feet", format!("{:.1} {:.1} {:.1}", feet.x, feet.y, feet.z));
        world.report("spell_effects_played", spell_fx.played);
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
        Ok(())
    })
}
