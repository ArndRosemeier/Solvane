//! `SOLVANE_DEMO=film`: films the game for the web page. A script (JSON)
//! names scenes: where to go, at what hour and in what weather, how the
//! camera moves, and what the player does meanwhile. Every frame of a scene
//! is written as a picture, so a film is smooth however slow the machine is.
//!
//! ```text
//! SOLVANE_DEMO=film SOLVANE_FILM=films/towns.json SOLVANE_FILM_OUT=film \
//!   ENGINE_FIXED_DT=0.0333333 ENGINE_WIDTH=2560 ENGINE_HEIGHT=1440 solvane
//! ffmpeg -framerate 30 -i film/<scene>/%05d.png <scene>.mp4
//! ```
//!
//! ```json
//! { "hero": { "class": "paladin", "people": "human", "level": 60 },
//!   "scenes": [
//!     { "name": "market", "at": "oakhaven", "hour": 17.5, "weather": "clear",
//!       "seconds": 8,
//!       "keys": [ { "eye": [0, 3, -12], "look": [0, 2, 10] },
//!                 { "eye": [6, 9, 4], "look": [0, 2, 30], "fov": 40 } ] },
//!     { "name": "keep", "at": [120, -340], "yaw": 90, "still": true,
//!       "keys": [ { "eye": [0, 2, 0], "look": [0, 3, 10] } ] } ] }
//! ```
//!
//! - `at`: a destination of the Gate's list, `[x, z]` on the open ground or
//!   `[x, y, z]`. `yaw` turns the player (and the camera's frame) there.
//! - `keys`: the camera at evenly spaced times (or at `t` seconds), in
//!   metres right of, above and ahead of the place; with `follow` of the
//!   player as it moves. `under_land` lets the eye go below the ground.
//! - `still`: one picture for every key instead of a film.
//! - `act`: intents (`intent.rs`) at `t` seconds of the film; with a `t`
//!   below zero while the scene is still settling.
//! - `clock`: how fast the world's day runs (1; 0 stands, 60 for a time lapse).

use crate::gate::{Gate, Stand};
use crate::host::{Host, Kit};
use crate::intent::{Cheat, Intent, PlayerId};
use crate::look_sweep::Here;
use crate::weather::WeatherOverride;
use engine::flat::Frame as Heading;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::continent::Continent;
use std::path::PathBuf;

/// The camera keeps this far above open ground.
const CLEAR_M: f32 = 0.6;
/// Seconds a scene runs before its film, once everything is there.
const SETTLE_S: f32 = 2.0;
/// Frames a still's light gets.
const LIT_FRAMES: u32 = 24;
/// Give a view up after this many frames of loading, and film it as it is.
const GIVE_UP_FRAMES: u32 = 2400;
/// Pictures on their way to the disk: past this the game waits for them.
const PENDING: usize = 12;
const FOV_DEG: f32 = 55.0;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Script {
    #[serde(default)]
    hero: Option<Hero>,
    scenes: Vec<Scene>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hero {
    class: String,
    people: String,
    level: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum Spot {
    Place(String),
    Ground([f32; 2]),
    Exact([f32; 3]),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scene {
    name: String,
    at: Spot,
    #[serde(default)]
    yaw: Option<f32>,
    #[serde(default)]
    hour: Option<f64>,
    #[serde(default)]
    weather: Option<String>,
    #[serde(default = "one")]
    clock: f64,
    #[serde(default)]
    seconds: f32,
    keys: Vec<Key>,
    #[serde(default)]
    act: Vec<Act>,
    #[serde(default)]
    settle: Option<f32>,
    #[serde(default)]
    still: bool,
    #[serde(default)]
    follow: bool,
    #[serde(default)]
    under_land: bool,
    /// The player's body is in the picture.
    #[serde(default)]
    hero: bool,
    #[serde(default)]
    hud: bool,
}

fn one() -> f64 {
    1.0
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Key {
    #[serde(default)]
    t: Option<f32>,
    eye: [f32; 3],
    look: [f32; 3],
    #[serde(default)]
    fov: Option<f32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Act {
    t: f32,
    intent: Intent,
}

/// The camera at one moment: eye, focus and lens.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    eye: Vec3,
    look: Vec3,
    fov: f32,
}

impl Key {
    fn view(&self) -> View {
        View { eye: self.eye.into(), look: self.look.into(), fov: self.fov.unwrap_or(FOV_DEG) }
    }
}

impl Scene {
    /// The time of a key: its own, or evenly spaced over the film.
    fn time(&self, k: usize) -> f32 {
        let even = self.seconds * k as f32 / (self.keys.len().max(2) - 1) as f32;
        self.keys[k].t.unwrap_or(even)
    }

    /// The camera `t` seconds into the film: a smooth curve through the keys
    /// that starts and ends at rest.
    fn view(&self, t: f32) -> View {
        let last = self.keys.len() - 1;
        let Some(k) = (0..last).find(|&k| t < self.time(k + 1)) else {
            return self.keys[last].view();
        };
        let (from, to) = (self.time(k), self.time(k + 1));
        let s = ((t - from) / (to - from)).clamp(0.0, 1.0);
        // The way the camera moves at a key: from the one before to the one after.
        let slope = |i: usize, of: &dyn Fn(View) -> Vec3| {
            if i == 0 || i == last {
                return Vec3::ZERO;
            }
            let span = self.time(i + 1) - self.time(i - 1);
            (of(self.keys[i + 1].view()) - of(self.keys[i - 1].view())) / span
        };
        let curve = |of: &dyn Fn(View) -> Vec3| {
            let (a, b) = (of(self.keys[k].view()), of(self.keys[k + 1].view()));
            let (va, vb) = (slope(k, of) * (to - from), slope(k + 1, of) * (to - from));
            let (s2, s3) = (s * s, s * s * s);
            a * (2.0 * s3 - 3.0 * s2 + 1.0)
                + va * (s3 - 2.0 * s2 + s)
                + b * (3.0 * s2 - 2.0 * s3)
                + vb * (s3 - s2)
        };
        View {
            eye: curve(&|v| v.eye),
            look: curve(&|v| v.look),
            fov: curve(&|v| Vec3::splat(v.fov)).x,
        }
    }

    fn check(&self, place: &impl Fn(&Spot) -> Result<(Vec3, f32), String>) -> Result<(), String> {
        let wrong = |why: String| Err(format!("film scene {:?}: {why}", self.name));
        if self.keys.is_empty() || self.name.is_empty() || self.name.contains(['/', '\\', '.']) {
            return wrong("needs a plain name and at least one key".into());
        }
        if !self.still && self.seconds <= 0.0 {
            return wrong("needs seconds, or still".into());
        }
        if (1..self.keys.len()).any(|k| !self.still && self.time(k) <= self.time(k - 1)) {
            return wrong("the keys' times must rise".into());
        }
        WeatherOverride::from_setting(self.weather.as_deref())?;
        place(&self.at).map(drop).or_else(wrong)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Go,
    /// Loading what this key sees (the last one first), for so many frames.
    Load(usize, u32),
    /// All there: seconds until the film begins.
    Settle(f32),
    Film(u32),
    /// The still of this key, lit for so many frames.
    Still(usize, u32),
}

/// What the world's clock, weather and HUD must be from now on.
pub struct Stage {
    pub hour: Option<f64>,
    pub weather: Option<WeatherOverride>,
    pub clock: f64,
    pub hud: bool,
}

pub struct Film {
    script: Script,
    out: PathBuf,
    next: usize,
    step: Step,
    /// Where this scene's player was put, and facing where.
    at: Vec3,
    yaw_deg: f32,
    acted: usize,
    hidden: bool,
    written: Vec<PathBuf>,
}

fn asked() -> bool {
    engine::env::text("SOLVANE_DEMO").as_deref() == Some("film")
}

/// Where a scene plays: the player's feet and yaw.
fn place(continent: &Continent, gate: &Gate, at: &Spot) -> Result<(Vec3, f32), String> {
    match at {
        Spot::Ground([x, z]) => Ok((Vec3::new(*x, continent.drawn_height(*x, *z), *z), 0.0)),
        Spot::Exact(p) => Ok(((*p).into(), 0.0)),
        Spot::Place(id) => {
            let all = &gate.destinations().destinations;
            let d = (all.iter().find(|d| d.id == *id))
                .ok_or_else(|| format!("no destination is called {id:?}"))?;
            match gate.land().stand(&d.spot)? {
                Stand::At(end) => Ok((end.at.into(), end.yaw_deg)),
                Stand::Herd(_) => Err(format!("{id:?} is a herd")),
            }
        }
    }
}

/// Stops the start at once when the script names a place there is not.
pub fn check(continent: &Continent, gate: &Gate) -> Result<(), String> {
    let Some(film) = Film::from_settings()? else { return Ok(()) };
    let find = |at: &Spot| place(continent, gate, at);
    film.script.scenes.iter().try_for_each(|s| s.check(&find))
}

impl Film {
    pub fn from_settings() -> Result<Option<Self>, String> {
        if !asked() {
            return Ok(None);
        }
        let path = engine::env::path("SOLVANE_FILM")
            .ok_or("SOLVANE_DEMO=film needs SOLVANE_FILM=<script.json>")?;
        let script = solvane_base::files::read_json(&path)?;
        Ok(Some(Film {
            script,
            out: engine::env::path("SOLVANE_FILM_OUT").unwrap_or_else(|| "film".into()),
            next: 0,
            step: Step::Go,
            at: Vec3::ZERO,
            yaw_deg: 0.0,
            acted: 0,
            hidden: false,
            written: vec![],
        }))
    }

    /// Who the player is in the film.
    pub fn kit(&self) -> Option<Kit> {
        let hero = self.script.hero.as_ref()?;
        Some(Kit::new(hero.class.as_str(), hero.people.as_str(), hero.level))
    }

    /// One frame, after the game's own camera. Says what the clock, the
    /// weather and the HUD must be when a scene begins.
    pub fn frame(
        &mut self,
        world: &mut World,
        frame: &Frame,
        host: &mut Host,
        who: PlayerId,
        here: &Here,
    ) -> EngineResult<Option<Stage>> {
        let Some(scene) = self.script.scenes.get(self.next).cloned() else {
            world.request_exit();
            return Ok(None);
        };
        world.report("film_scene", scene.name.as_str());
        self.show_hero(world, here.me, scene.hero);
        match self.step {
            Step::Go => return self.go(world, host, who, here, &scene).map(Some),
            Step::Load(k, waited) => {
                self.look(world, here, &scene, scene.keys[k].view());
                let still = (world.stream())
                    .is_none_or(|s| s.stats().jobs + s.stats().waiting == 0)
                    && !world.land_pending()
                    && here.missing.is_none();
                // A view that was just turned to has not asked for its land yet.
                let done = (still && waited > 8) || waited >= GIVE_UP_FRAMES;
                if waited >= GIVE_UP_FRAMES {
                    println!("film: {} key {k} never came in: {:?}", scene.name, here.missing);
                }
                self.step = match (done, k) {
                    (false, _) => Step::Load(k, waited + 1),
                    (true, 0) => Step::Settle(scene.settle.unwrap_or(SETTLE_S)),
                    (true, _) => Step::Load(k - 1, 0),
                };
            }
            Step::Settle(left) => {
                self.act(host, who, &scene, -left);
                self.look(world, here, &scene, scene.keys[0].view());
                self.step = match left > 0.0 {
                    true => Step::Settle(left - frame.dt),
                    false if scene.still => Step::Still(0, 0),
                    false => Step::Film(0),
                };
            }
            Step::Film(n) => {
                let t = n as f32 * frame.dt;
                self.act(host, who, &scene, t);
                self.look(world, here, &scene, scene.view(t));
                self.picture(world, &scene, &format!("{}/{n:05}.png", scene.name));
                self.step = Step::Film(n + 1);
                if t + frame.dt >= scene.seconds {
                    self.end(&scene);
                }
            }
            Step::Still(k, lit) => {
                self.look(world, here, &scene, scene.keys[k].view());
                self.step = Step::Still(k, lit + 1);
                if lit + 1 == LIT_FRAMES {
                    self.picture(world, &scene, &format!("{}-{k}.png", scene.name));
                    self.step = Step::Still(k + 1, 0);
                    if k + 1 == scene.keys.len() {
                        self.end(&scene);
                    }
                }
            }
        }
        Ok(None)
    }

    fn go(
        &mut self,
        world: &mut World,
        host: &mut Host,
        who: PlayerId,
        here: &Here,
        scene: &Scene,
    ) -> EngineResult<Stage> {
        let bad = EngineError::InvalidValue;
        if self.next == 0 {
            // A slow machine must not fall back to coarser forms.
            world.set_target_fps(None)?;
            world.set_render_scale(1.0);
            host.apply_intent(who, Intent::Cheat(Cheat::God(true)));
            host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(true)));
        }
        let (at, yaw) = place(here.continent, here.gate, &scene.at).map_err(bad)?;
        (self.at, self.yaw_deg) = (at, scene.yaw.unwrap_or(yaw));
        self.acted = 0;
        let feet = at.to_array();
        host.apply_intent(who, Intent::Cheat(Cheat::PutAt { feet, yaw_deg: self.yaw_deg }));
        self.step = Step::Load(scene.keys.len() - 1, 0);
        println!("film: {} at {feet:?}, yaw {}", scene.name, self.yaw_deg);
        Ok(Stage {
            hour: scene.hour,
            weather: WeatherOverride::from_setting(scene.weather.as_deref()).map_err(bad)?,
            clock: scene.clock,
            hud: scene.hud,
        })
    }

    fn end(&mut self, scene: &Scene) {
        println!("film: {} is done", scene.name);
        self.next += 1;
        self.step = Step::Go;
    }

    /// The camera, from the scene's frame into the world.
    fn look(&self, world: &mut World, here: &Here, scene: &Scene, view: View) {
        let from = if scene.follow { here.feet } else { self.at };
        let heading = Heading::new(from, self.yaw_deg);
        let to_world = |p: Vec3| -> Vec3 {
            // A thing's own +X is on its left.
            let [x, z] = heading.to_world([-p.x, p.z]);
            Vec3::new(x, from.y + p.y, z)
        };
        let (mut eye, look) = (to_world(view.eye), to_world(view.look));
        if !scene.under_land {
            eye.y = eye.y.max(here.continent.drawn_height(eye.x, eye.z) + CLEAR_M);
        }
        world.set_camera_lens(view.fov, world.camera().near());
        world.look_at_up(eye, look, Vec3::Y);
    }

    fn act(&mut self, host: &mut Host, who: PlayerId, scene: &Scene, t: f32) {
        while let Some(a) = scene.act.get(self.acted).filter(|a| a.t <= t) {
            host.apply_intent(who, a.intent.clone());
            self.acted += 1;
        }
    }

    fn show_hero(&mut self, world: &mut World, me: EntityId, shown: bool) {
        if shown && !self.hidden {
            return;
        }
        let mut mine = vec![me];
        while let Some(id) = mine.pop() {
            // A pivot is not drawn: there is nothing of it to hide.
            let _ = world.set_unseen(id, !shown);
            mine.extend(world.children(id));
        }
        self.hidden = !shown;
    }

    /// Takes the frame's picture, and lets the disk keep up.
    fn picture(&mut self, world: &mut World, scene: &Scene, name: &str) {
        let path = self.out.join(name);
        let shot = Screenshot::new(&path).in_background();
        world.take_screenshot(if scene.hud { shot } else { shot.without_ui() });
        self.written.push(path);
        let late = self.written.len().saturating_sub(PENDING);
        for path in self.written.drain(..late) {
            for _ in 0..400 {
                if path.exists() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(json: &str) -> Scene {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn the_camera_goes_through_its_keys_and_rests_at_both_ends() {
        let s = scene(
            r#"{"name":"a","at":[0,0],"seconds":4,"keys":[
                {"eye":[0,2,0],"look":[0,2,9]},
                {"eye":[8,2,0],"look":[0,2,9],"fov":40},
                {"eye":[8,6,0],"look":[0,2,9]}]}"#,
        );
        assert_eq!(s.view(0.0), s.keys[0].view());
        assert!(s.view(2.0).eye.distance(Vec3::new(8.0, 2.0, 0.0)) < 1e-4);
        assert!((s.view(2.0).fov - 40.0).abs() < 1e-4);
        assert_eq!(s.view(9.0), s.keys[2].view());
        let slow = s.view(0.05).eye.distance(s.view(0.0).eye);
        let fast = s.view(1.05).eye.distance(s.view(1.0).eye);
        assert!(slow < fast * 0.2, "{slow} {fast}");
    }

    #[test]
    fn a_scene_that_cannot_be_filmed_is_refused() {
        let here = |_: &Spot| Ok((Vec3::ZERO, 0.0));
        let ok = scene(r#"{"name":"a","at":"x","still":true,"keys":[{"eye":[0,1,0],"look":[0,1,5]}]}"#);
        assert!(ok.check(&here).is_ok());
        assert!(ok.check(&|_: &Spot| Err("nowhere".into())).is_err());
        for bad in [
            Scene { still: false, ..ok.clone() },
            Scene { keys: vec![], ..ok.clone() },
            Scene { name: "a/b".into(), ..ok.clone() },
            Scene { weather: Some("hail".into()), ..ok.clone() },
        ] {
            assert!(bad.check(&here).is_err());
        }
    }
}
