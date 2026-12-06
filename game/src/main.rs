//! Solvane (M0): walk the Suncoast Downs.
//!
//! One frame, in order:
//! 1. intents: the keys (or, in verify runs and with `SOLVANE_DEMO=1`, the
//!    demo bot on the 20 Hz rules tick) become intents, applied by the host;
//! 2. the host's move order is carried out by Engine's character controller;
//! 3. Engine reports where the player went (`Host::report_motion`);
//! 4. the host's events drive sound;
//! 5. the camera follows; the HUD draws the view model.
//!
//! Run: `cargo run --release -p solvane_game`. Verify:
//! `python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 900`.
//!
//! The player is the MetaHuman Lorenzo from the private PrivateAssets repo
//! (`metahuman/solvane/`, next to this repo or where `PRIVATE_ASSETS`
//! points). Without it, the Actors stand-in from `calibration/assets/`.

use engine::prelude::*;
use solvane_areas::Area;
use solvane_game::bot::{angle_diff, DemoBot};
use solvane_game::host::{Event, Host, Motion, Speeds, TICK_HZ};
use solvane_game::intent::{Intent, PlayerId};
use solvane_game::look::{LightFile, RegionLight};
use solvane_game::{hud, land, view};
use solvane_rules::Rules;
use std::path::PathBuf;
use std::sync::Arc;

const WIDTH: u32 = 1376;
const HEIGHT: u32 = 768;
const FOV_Y: f32 = 50.0;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

/// The player's model: the MetaHuman, else the stand-in. Returns the model
/// and what it is, for the report.
fn load_character() -> EngineResult<(Arc<AnimatedModel>, &'static str)> {
    let private = setting("PRIVATE_ASSETS")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("../../PrivateAssets"))
        .join("metahuman/solvane");
    let file = setting("SOLVANE_CHARACTER").unwrap_or_else(|| "lorenzo.glb".into());
    let (dir, file, what) = if private.join(&file).exists() {
        (private, file, "metahuman")
    } else {
        eprintln!("solvane: no {} in {}; using the stand-in character", file, private.display());
        (root().join("../calibration/assets"), "character.glb".to_string(), "stand-in")
    };
    let mut model = AnimatedModel::load_with(dir.join(&file), &dir, &EngineLimits::default())?;
    if what == "metahuman" {
        // Engine's character looks: light through the skin, soft hair
        // cards with strand highlights, a sheen on the cloth.
        model.set_look("skin", SurfaceLook::skin());
        for hair in ["hair", "eyelashes"] {
            model.set_look(hair, SurfaceLook::hair());
        }
        for cloth in ["shirt", "shorts"] {
            model.set_look(cloth, SurfaceLook::cloth([0.25, 0.25, 0.25]));
        }
    }
    Ok((Arc::new(model), what))
}

/// How fast the clips move the character (m/s), so their speed is matched.
const WALK_CLIP: f32 = 1.4;
const JOG_CLIP: f32 = 3.2;

fn graph(model: &AnimatedModel) -> AnimGraph {
    let half = |clip: &str| model.find_clip(clip).map_or(0.5, |c| c.duration * 0.5);
    AnimGraph::new("idle")
        .state(AnimState::looped("idle", "idle"))
        .state(AnimState::looped("walk", "walk").match_speed("speed", WALK_CLIP))
        .state(AnimState::looped("jog", "jog").match_speed("speed", JOG_CLIP))
        .blend(0.18)
        .transition("idle", "walk", When::above("speed", 0.3))
        .transition("idle", "jog", When::above("speed", 3.0))
        .transition("walk", "jog", When::above("speed", 2.6))
        .transition("jog", "walk", When::below("speed", 2.3))
        .transition("walk", "idle", When::below("speed", 0.2))
        .transition("jog", "idle", When::below("speed", 0.2))
        .event("walk", 0.0, "footstep")
        .event("walk", half("walk"), "footstep")
        .event("jog", 0.0, "footstep")
        .event("jog", half("jog"), "footstep")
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

    fn place(&self, world: &mut World, area: &Area, me: EntityId, feet: Vec3) {
        let (y, p) = (self.yaw.to_radians(), self.pitch.to_radians());
        let forward = Vec3::new(y.sin() * p.cos(), p.sin(), y.cos() * p.cos());
        // The pivot sits above the head, so the player stands low in the frame.
        let pivot = feet + Vec3::Y * 2.15;
        let room = world
            .cast_sphere_ignoring(pivot, -forward, 0.25, self.distance, me)
            .map_or(self.distance, |hit| (hit.distance - 0.1).max(0.6));
        let mut eye = pivot - forward * room;
        eye.y = eye.y.max(area.height(eye.x, eye.z) + 0.5);
        world.look_first_person(eye, self.yaw, self.pitch);
    }
}

/// The region's light and air (`data/looks/light.json`) on Engine.
fn apply_light(world: &mut World, l: &RegionLight, hour: f32) -> EngineResult<()> {
    // SOLVANE_AIR=off shows the analytic sky, for before/after shots.
    let air = l.atmosphere.as_ref().filter(|_| std::env::var("SOLVANE_AIR").map_or(true, |v| v != "off"));
    let fog = if air.is_some() { 0.0 } else { l.air };
    let weather = SkyWeather { cover: l.clouds.cover, density: l.clouds.density, fog, ..SkyWeather::CLEAR };
    world.set_physical_sky(Some(PhysicalSky::at_hour(hour).with_weather(weather)));
    world.set_atmosphere(air.map(|a| {
        let mut air = Atmosphere::earth().haze(a.haze).distance_scale(a.distance_scale);
        if let Some(h) = a.haze_height_m {
            air = air.haze_height(h);
        }
        if let Some([r, g, b]) = a.ground {
            air = air.ground_albedo(rgb(r, g, b));
        }
        air
    }))?;
    let shapes = l.cloud_shapes.as_ref().filter(|_| std::env::var("SOLVANE_CLOUDS").map_or(true, |v| v != "flat"));
    world.set_volumetric_clouds(shapes.map(|c| {
        VolumetricClouds::cumulus()
            .bottom(c.bottom_m)
            .thickness(c.thickness_m)
            .size(c.size_m)
            .detail(c.detail)
            .steps(c.steps)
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
    world.set_ambient_occlusion(Some(AmbientOcclusion::new(l.ambient_occlusion.radius_m, l.ambient_occlusion.intensity)?));
    Ok(())
}

/// Points every `step` metres along the first road, from its point nearest
/// `from`, for `length` metres (towards the road's end).
fn road_route(area: &Area, from: [f32; 2], length: f32, step: f32) -> Vec<[f32; 2]> {
    let Some(road) = area.map.roads.first() else { return vec![] };
    let pts = &road.points;
    let seg = |i: usize, p: [f32; 2]| {
        let (a, b) = (pts[i], pts[i + 1]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
        let q = [a[0] + dx * t, a[1] + dz * t];
        ((q[0] - p[0]).hypot(q[1] - p[1]), t)
    };
    let Some((mut i, mut t)) = (0..pts.len().saturating_sub(1))
        .map(|i| (i, seg(i, from)))
        .min_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
        .map(|(i, (_, t))| (i, t))
    else {
        return vec![];
    };
    let mut out = vec![];
    let mut walked = 0.0;
    while walked < length && i + 1 < pts.len() {
        let (a, b) = (pts[i], pts[i + 1]);
        let seg_len = (b[0] - a[0]).hypot(b[1] - a[1]);
        t += step / seg_len;
        if t > 1.0 {
            t = 0.0;
            i += 1;
            continue;
        }
        walked += step;
        out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }
    out
}

fn main() -> EngineResult<()> {
    let rules = Rules::load(root().join("../data")).map_err(bad)?;
    let area = Arc::new(Area::load(&land::areas_dir(), "suncoast_patch").map_err(bad)?);
    let (model, character) = load_character()?;
    let speeds = Speeds::from_rules(&rules);
    let mut host = Host::new(speeds, area.region_name(), area.sites()).with_continent(area.map.continent.clone());
    let demo = setting("SOLVANE_DEMO").map_or_else(|| std::env::var_os("ENGINE_VERIFY").is_some(), |v| v != "0");
    let light = LightFile::load(&root().join("../data/looks/light.json")).map_err(bad)?;
    let light = light.region(&area.biome.id).map_err(bad)?.clone();
    let hour = setting("SOLVANE_HOUR").and_then(|h| h.parse::<f32>().ok()).unwrap_or(light.hour);
    let mut start = area.map.start.clone().ok_or_else(|| bad("the map has no start"))?;
    // Stand on the middle of the road, if the start is by one.
    if let Some((d, w, q)) = area.road(start.at[0], start.at[1]) {
        if d < w {
            start.at = q;
        }
    }
    // The demo walk: 66 m along the road, then face the way the start does.
    let mut bot = DemoBot::new(road_route(&area, start.at, 66.0, 22.0), start.yaw_deg);

    let settings = Settings::default().window(WIDTH, HEIGHT).vsync(false).quality(Quality::High);
    let mut me: Option<(PlayerId, EntityId)> = None;
    let mut controls = Controls::default();
    let mut cam = Cam { orbit: 0.0, pitch: -9.0, distance: 6.2, yaw: start.yaw_deg };
    let mut drawn_yaw = start.yaw_deg;
    let step_dirt = Sound::stock(Stock::KnockSoft, 0);
    let step_stone = Sound::stock(Stock::KnockHard, 0);
    let mut steps = 0u32;
    let (mut was_airborne, mut moved_m, mut last_feet) = (false, 0.0f32, None::<Vec3>);
    let mut states_seen = std::collections::BTreeSet::new();
    let mut arrived = 0u32;
    Engine::run_with_settings("Solvane", settings, move |world, frame| {
        if frame.first {
            world.set_view_distance(4000.0)?;
            apply_light(world, &light, hour)?;
            world.set_eye_adaptation(Some(EyeAdaptation::default()));
            world.set_weathering(Weathering::new(0.6, 0.7)?.edge_width(0.05)?);
            world.set_camera_lens(FOV_Y, 0.1);
            world.set_sim_rate(Some(TICK_HZ))?;
            let stats = land::spawn_land(world, &area, true)?;
            world.report("piece_meshes", stats.piece_meshes);
            let feet = Vec3::new(start.at[0], area.height(start.at[0], start.at[1]) + 0.05, start.at[1]);
            let who = host.join("Lorenzo", feet.to_array(), start.yaw_deg);
            let body = world.spawn_animated_shared(model.clone(), Place::new(feet.x, feet.y, feet.z).with_yaw_deg(start.yaw_deg))?;
            world.set_anim_graph(body, graph(&model))?;
            world.set_foot_ik(body, Some(FootIk::default()))?;
            me = Some((who, body));
            world.play_sound(&Sound::stock(Stock::WindLoop, 0), PlaySound::ambient().looped().volume(0.2).fade_in(3.0));
            // The ground streams in around the camera: aim it first, load
            // the ground there, then let the character stand on it.
            cam.place(world, &area, body, feet);
            world.prepare_stream(30.0);
            world.add_character(body, Character::default())?;
            world.report("character", character);
        }
        let Some((who, body)) = me else { return Ok(()) };

        // 1. Intents: the bot on the rules tick, or the keys once a frame.
        for _ in 0..frame.sim.steps {
            world.begin_sim_step();
            host.tick();
            if demo {
                if let Some(p) = host.player(who).cloned() {
                    for i in bot.step(host.time_s(), frame.sim.dt, &p) {
                        host.apply_intent(who, i);
                    }
                }
            }
        }
        if !demo {
            let yaw = host.player(who).map_or(0.0, |p| p.yaw_deg);
            for i in controls.intents(&frame.input, frame.dt, yaw, &mut cam) {
                host.apply_intent(who, i);
            }
            let scroll = frame.ui.ctx().input(|i| i.smooth_scroll_delta.y);
            cam.distance = (cam.distance * (-scroll * 0.003).exp()).clamp(2.0, 14.0);
        }

        // 2. Engine carries out the host's move order.
        let order = host.move_order(who).ok_or_else(|| bad("the player left"))?;
        world.walk(body, Vec3::from_array(order.velocity))?;
        if let Some(up) = order.jump_mps {
            world.jump(body, up)?;
        }
        // The body turns smoothly towards the facing (fast, but not a snap).
        let turn = angle_diff(order.yaw_deg, drawn_yaw);
        drawn_yaw += turn.clamp(-720.0 * frame.dt, 720.0 * frame.dt);
        let feet = world.world_transform(body)?.w_axis.truncate();
        world.set_place(body, Place::new(feet.x, feet.y, feet.z).with_yaw_deg(drawn_yaw))?;

        // 3. ... and reports back.
        let state = world.character(body).unwrap_or_default();
        host.report_motion(who, Motion { feet: feet.to_array(), grounded: state.grounded, velocity: state.velocity.to_array() });
        let speed = Vec3::new(state.velocity.x, 0.0, state.velocity.z).length();
        world.set_anim_value(body, "speed", if state.grounded { speed } else { speed.max(0.5) })?;

        // 4. The event stream: sound now; animation, VFX and the log from M1.
        for e in host.take_events() {
            match e.event {
                Event::Landed { fall_m, .. } if fall_m > 0.2 => {
                    world.play_sound(&step_dirt, PlaySound::at(feet).volume(0.5).pitch(0.8));
                }
                Event::Arrived { .. } => arrived += 1,
                _ => {}
            }
        }
        for e in world.take_anim_events() {
            if e.name == "footstep" && state.grounded {
                steps += 1;
                let on_road = area.road(feet.x, feet.z).is_some_and(|(d, w, _)| d < w * 0.5);
                let (sound, volume) = if on_road { (&step_stone, 0.12) } else { (&step_dirt, 0.18) };
                let pitch = 0.9 + (steps % 5) as f32 * 0.05;
                world.play_sound(sound, PlaySound::at(feet).volume(volume).pitch(pitch));
            }
        }

        // 5. Camera and HUD.
        cam.follow(drawn_yaw, frame.dt, speed > 0.5);
        cam.place(world, &area, body, feet);
        if let Some(v) = view::hud(&host, who) {
            hud::draw(frame.ui.ctx(), &v, host.time_s());
        }

        // Self-checks for verify runs.
        let ground = area.height(feet.x, feet.z);
        world.check("the player stays on the land", feet.y > ground - 0.6);
        if let Some(last) = last_feet {
            moved_m += Vec3::new(feet.x - last.x, 0.0, feet.z - last.z).length();
        }
        last_feet = Some(feet);
        was_airborne |= !state.grounded && feet.y > ground + 0.3;
        if let Some(s) = world.anim_state(body) {
            states_seen.insert(s.to_string());
        }
        if demo && bot.done() {
            world.check("the bot walked its route (40 m or more)", moved_m > 40.0);
            world.check("a jump left the ground", was_airborne);
            world.check("walking and running play their clips", states_seen.contains("jog") && states_seen.contains("walk"));
            world.check("footsteps sound", steps > 10);
        }
        world.report("feet", format!("{:.1} {:.1} {:.1}", feet.x, feet.y, feet.z));
        world.report("speed", speed);
        world.report("moved_m", moved_m);
        world.report("anim_state", world.anim_state(body).unwrap_or("").to_string());
        world.report("intents", host.log().len());
        world.report("site", host.player(who).and_then(|p| p.site.clone()).unwrap_or_default());
        world.report("sites_arrived", arrived);
        world.report("footsteps", steps);
        world.report("bot_done", bot.done());
        Ok(())
    })
}
