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
//! - `at: "ada_walk"`: the player walks the actual palace arch and six sides
//!   of Ada's room. Omit keys to keep the player's view. Supply keys to
//!   film from the world, relative to the threshold. Use 60 simulation Hz.
//! - `at`: a destination of the Gate's list, a chamber
//!   (`<dungeon>/<piece>`), `[x, z]` on the open ground or `[x, y, z]`. `yaw` turns the player (and the camera's frame) there.
//! - `keys`: the camera at evenly spaced times (or at `t` seconds), in
//!   metres right of, above and ahead of the place; with `follow` of the
//!   player as it moves. `under_land` lets the eye go below the ground.
//! - `still`: one picture for every key instead of a film.
//! - `act`: intents (`intent.rs`) at `t` seconds of the film; with a `t`
//!   below zero while the scene is still settling.
//! - `clock`: how fast the world's day runs (1; 0 stands, 60 for a time lapse).
//!   It begins at `hour` of `day` when the scene settles; `beat` moves it on
//!   to the next `[period, offset]` in seconds (`[540, -4]`: four seconds
//!   before the volcano erupts).
//! - `event`: calls that world event (`events.json`) and films it: the
//!   camera's frame is then what happens there (the herd, the stag, the
//!   whales), as it moves.
//! - `great`: calls that great thing (`great` in the region's file) and films
//!   it once it is near: a key's `look` is then an offset from the beast, and
//!   the player is there to be hunted.
//! - `front`: the camera's frame follows the thick of the fighting on the
//!   nearest war front, or its battle line while nobody fights there.
//! - `whom`: a part of a camp's id (`smugglers_`): the camera's frame goes
//!   with the nearest living one of such a camp, wherever they walk.

use crate::events::check::EventCheck;
use crate::gate::{Gate, Stand};
use crate::host::overland::OverlandStreamer;
use crate::host::{Host, Kit};
use crate::intent::{Cheat, Intent, PlayerId};
use crate::look_sweep::{self, Here};
use crate::weather::{WeatherOverride, WeatherSystem};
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
/// Skip a scene whose event has not come after this many seconds: the game
/// found no place for it.
const EVENT_WAIT_S: f32 = 45.0;
/// Pictures on their way to the disk: past this the game waits for them.
const PENDING: usize = 12;
/// The pause in every frame while a place loads, about the step of a frame.
const LOAD_PAUSE: std::time::Duration = std::time::Duration::from_millis(33);
/// The pause between two looks at the land while a settled scene waits for it.
const LAND_WAIT: std::time::Duration = std::time::Duration::from_millis(100);
const FOV_DEG: f32 = 55.0;

/// Whether a picture is on the disk to its last byte: the file is there long
/// before that, while its pixels still wait in memory.
fn whole_png(path: &std::path::Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let mut end = [0; 8];
    std::fs::File::open(path)
        .and_then(|mut f| {
            f.seek(SeekFrom::End(-8))?;
            f.read_exact(&mut end)
        })
        .is_ok_and(|()| end == *b"IEND\xae\x42\x60\x82")
}

/// A great beast is filmed from when it is this near, m.
const BEAST_M: f32 = 150.0;
/// Until it is this near (m), the host goes so many steps more in a frame.
const BEAST_FAR_M: f32 = 260.0;
const BEAST_TICKS: usize = 20;

/// Where the great beast is that crosses the land now.
fn beast(host: &Host, overland: Option<&mut OverlandStreamer>) -> Option<Vec3> {
    let (camps, _) = overland?.great_under_way();
    // Not one of the scene before, which goes as soon as nobody is close.
    host.mobs().find(|m| camps.contains(&m.camp) && host.camps().get(m.camp).is_some_and(|c| c.window.is_none()) && !m.gone()).map(|m| Vec3::from_array(m.feet))
}

/// Two soldiers this near each other (m) are at it.
const BLOWS_M: f32 = 5.0;
/// How far a fight pulls the camera's frame (m), and how briskly it follows (1/s).
const FIGHT_M: f32 = 7.0;
const FOLLOW_RATE: f32 = 1.3;

/// The thick of the fighting on the front nearest to `at`: the middle of those
/// who fight around `from`, so that the frame stays with one fight while it
/// lasts. Else the middle of the nearest other fight, else of the battle line.
fn thick_of_it(host: &Host, at: Vec3, from: Option<Vec3>) -> Option<[f32; 2]> {
    use engine::flat::dist;
    let (n, near) = (host.front_views().enumerate()).min_by(|(_, a), (_, b)| {
        dist(a.front.centre(), at).total_cmp(&dist(b.front.centre(), at))
    })?;
    let line = near.front.point(near.line, 0.0);
    let from = from.map_or(line, |v| [v.x, v.z]);
    let there: Vec<(usize, [f32; 3])> = (host.mobs())
        .filter(|m| m.dead_since.is_none())
        .filter_map(|m| {
            let post = host.camps().get(m.camp)?.front.as_ref()?;
            (post.front == n && m.variant < post.lanes.len()).then_some((post.side, m.feet))
        })
        .collect();
    let fights: Vec<[f32; 3]> = (there.iter())
        .filter(|(side, p)| there.iter().any(|(s, q)| s != side && dist(*p, *q) < BLOWS_M))
        .map(|(_, p)| *p)
        .collect();
    let Some(next) = (fights.iter()).min_by(|a, b| dist(**a, from).total_cmp(&dist(**b, from))) else {
        return Some(line);
    };
    let hub = if dist(*next, from) < FIGHT_M { from } else { [next[0], next[2]] };
    let (mut sum, mut x, mut z) = (0.0, 0.0, 0.0);
    for p in &fights {
        let pull = (-(dist(*p, hub) / FIGHT_M).powi(2)).exp();
        (sum, x, z) = (sum + pull, x + pull * p[0], z + pull * p[2]);
    }
    Some([x / sum, z / sum])
}

/// The feet of the living mob nearest to `at` whose camp's id holds `word`.
fn nearest_of(host: &Host, word: &str, at: Vec3) -> Option<Vec3> {
    (host.mobs().filter(|m| m.dead_since.is_none() && host.camps().get(m.camp).is_some_and(|c| c.id.contains(word))))
        .map(|m| Vec3::from_array(m.feet))
        .min_by(|a, b| engine::flat::dist(*a, at).total_cmp(&engine::flat::dist(*b, at)))
}

/// Whether everything the camera sees of the land has come in.
fn land_is_in(world: &World, here: &Here) -> bool {
    (world.stream()).is_none_or(|s| s.stats().jobs + s.stats().waiting == 0)
        && !world.land_pending()
        && here.missing.is_none()
}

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

#[derive(Clone, Copy, Debug, Deserialize)]
enum Walk {
    #[serde(rename = "ada_walk")]
    Ada,
}

impl Walk {
    fn site(self, gate: &Gate) -> Result<thirteenth_hour::ArchSite, String> {
        match self {
            Self::Ada => gate.land().towns.inverted_arch().ok_or_else(|| "no palace arch here".into()),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum Spot {
    Walk(Walk),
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
    day: Option<u64>,
    #[serde(default)]
    beat: Option<[f64; 2]>,
    #[serde(default)]
    weather: Option<String>,
    #[serde(default = "one")]
    clock: f64,
    #[serde(default)]
    event: Option<String>,
    #[serde(default)]
    great: Option<String>,
    #[serde(default)]
    seconds: f32,
    #[serde(default)]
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
    front: bool,
    #[serde(default)]
    whom: Option<String>,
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
        View {
            eye: self.eye.into(),
            look: self.look.into(),
            fov: self.fov.unwrap_or(FOV_DEG),
        }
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

    fn event(&self) -> Result<Option<EventCheck>, String> {
        self.event.as_deref().map(EventCheck::of).transpose()
    }

    /// The world's clock at the scene's day, hour and beat.
    fn set_clock(&self, host: &Host, clock_s: &mut f64) {
        let sky = &host.rules().world;
        if let Some(hour) = self.hour {
            let today = (*clock_s / sky.clock.day_s).max(0.0) as u64;
            *clock_s = sky.world_s_at(self.day.unwrap_or(today), hour);
        }
        if let Some([period, offset]) = self.beat {
            *clock_s = ((*clock_s - offset) / period).ceil() * period + offset;
        }
    }

    fn check(&self, place: &impl Fn(&Spot) -> Result<(Vec3, f32), String>) -> Result<(), String> {
        let wrong = |why: String| Err(format!("film scene {:?}: {why}", self.name));
        if self.name.is_empty() || self.name.contains(['/', '\\', '.']) {
            return wrong("needs a plain name".into());
        }
        if matches!(self.at, Spot::Walk(_)) {
            if self.still || self.yaw.is_some() || !self.act.is_empty()
                || self.event.is_some() || self.great.is_some() || self.front || self.follow || self.whom.is_some()
            {
                return wrong("a walk supplies its own controls and heading".into());
            }
        } else if self.keys.is_empty() {
            return wrong("needs at least one key".into());
        }
        if !self.still && self.seconds <= 0.0 {
            return wrong("needs seconds, or still".into());
        }
        if (1..self.keys.len()).any(|k| !self.still && self.time(k) <= self.time(k - 1)) {
            return wrong("the keys' times must rise".into());
        }
        WeatherOverride::from_setting(self.weather.as_deref())?;
        self.event()?;
        if self.beat.is_some_and(|[period, _]| period <= 0.0) {
            return wrong("a beat needs a period".into());
        }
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
    /// The optional wall clock replaces capture for a real-time timing pass.
    Film(u32, Option<std::time::Instant>),
    /// The still of this key, lit for so many frames.
    Still(usize, u32),
}

/// What of the game a film sets.
pub struct Stage<'a> {
    pub clock_s: &'a mut f64,
    pub sky_speed: &'a mut f64,
    pub hide_hud: &'a mut bool,
    pub weather: &'a mut WeatherSystem,
    pub overland: Option<&'a mut OverlandStreamer>,
}

pub struct Film {
    script: Script,
    out: PathBuf,
    next: usize,
    step: Step,
    /// Mutate only via Film::go, Film::hands and Film::end.
    walk: Option<thirteenth_hour::Tour>,
    /// Where this scene's player was put, and facing where.
    at: Vec3,
    yaw_deg: f32,
    acted: usize,
    hidden: bool,
    written: Vec<PathBuf>,
    event: Option<EventCheck>,
    /// How long the scene has waited for its event.
    event_wait_s: f32,
    /// Where the great beast is that this scene asked for.
    beast: Option<Vec3>,
    /// Frames the scene has waited for the land after it settled.
    land_waits: u32,
    /// Where the camera's frame is on a war front, and how fast it moves.
    fight: Option<(Vec3, Vec3)>,
}

fn asked() -> bool {
    engine::env::text("SOLVANE_DEMO").as_deref() == Some("film")
}

/// Where a scene plays: the player's feet and yaw.
fn place(continent: &Continent, gate: &Gate, at: &Spot) -> Result<(Vec3, f32), String> {
    match at {
        Spot::Ground([x, z]) => Ok((Vec3::new(*x, continent.drawn_height(*x, *z), *z), 0.0)),
        Spot::Walk(route) => Ok((route.site(gate)?.threshold(), thirteenth_hour::ArchSite::WAY_IN_DEG)),
        Spot::Exact(p) => Ok(((*p).into(), 0.0)),
        Spot::Place(id) if id.contains('/') => {
            look_sweep::room(continent, id).ok_or_else(|| format!("no chamber is called {id:?}"))
        }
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
    let Some(film) = Film::from_settings()? else {
        return Ok(());
    };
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
        if engine::env::flag("SOLVANE_FILM_BENCH", false) && engine::env::text("ENGINE_FIXED_DT").is_some() {
            return Err("SOLVANE_FILM_BENCH needs real time. Unset ENGINE_FIXED_DT.".into());
        }
        Ok(Some(Film {
            script,
            out: engine::env::path("SOLVANE_FILM_OUT").unwrap_or_else(|| "film".into()),
            next: 0,
            step: Step::Go,
            walk: None,
            at: Vec3::ZERO,
            yaw_deg: 0.0,
            acted: 0,
            hidden: false,
            written: vec![],
            event: None,
            event_wait_s: 0.0,
            beast: None,
            land_waits: 0,
            fight: None,
        }))
    }

    /// Who the player is in the film.
    pub fn kit(&self) -> Option<Kit> {
        let hero = self.script.hero.as_ref()?;
        Some(Kit::new(
            hero.class.as_str(),
            hero.people.as_str(),
            hero.level,
        ))
    }

    /// The same hands as the palace walk test. The play loop owns movement and gravity.
    pub fn hands(&mut self, stands: Quat, feet: Vec3) -> Option<thirteenth_hour::tour::Hands> {
        let Step::Film(frame, _) = self.step else { return None };
        let walk = self.walk.as_mut()?;
        let last = walk.next_stop();
        let hands = walk.hands(stands, feet).unwrap_or_default();
        if last != walk.next_stop() {
            println!("film walk {frame}: stop {} at {feet:?}, up {:?}", walk.next_stop(), stands * Vec3::Y);
        }
        Some(hands)
    }

    /// One frame, after the game's own camera.
    pub fn frame(
        &mut self,
        world: &mut World,
        frame: &Frame,
        host: &mut Host,
        who: PlayerId,
        here: &Here,
        stage: &mut Stage,
    ) -> EngineResult<()> {
        let Some(scene) = self.script.scenes.get(self.next).cloned() else {
            world.request_exit();
            return Ok(());
        };
        world.report("film_scene", scene.name.as_str());
        self.show_hero(world, here.me, scene.hero || matches!(scene.at, Spot::Walk(_)));
        if let (Some(event), Some(overland)) = (self.event.as_mut(), stage.overland.as_mut()) {
            event.step(world, host, who, overland, stage.clock_s, frame.dt);
            if let Some((at, yaw)) = EventCheck::subject(host, here.continent) {
                (self.at, self.yaw_deg) = (at, yaw);
            }
        }
        if scene.great.is_some() {
            self.beast = beast(host, stage.overland.as_deref_mut());
        }
        // (Not while the land comes in: a camera that walks would wait for it for ever.)
        if !matches!(self.step, Step::Go | Step::Load(..)) {
            if let Some(feet) = scene.whom.as_ref().and_then(|word| nearest_of(host, word, self.at)) {
                self.at = feet;
            }
        }
        if scene.front {
            self.follow_fight(host, here.continent, frame.dt);
        }
        match self.step {
            Step::Go => self.go(world, host, who, here, &scene, stage)?,
            Step::Load(k, waited) => {
                if let Some(key) = scene.keys.get(k) { self.look(world, here, &scene, key.view()); }
                let still = land_is_in(world, here);
                if !still {
                    // A frame counts a fixed step of game time however fast it was:
                    // waits in game time (the ground's, on arrival) must not run out early.
                    std::thread::sleep(LOAD_PAUSE);
                }
                // A view that was just turned to has not asked for its land yet.
                let done = (still && waited > 8) || waited >= GIVE_UP_FRAMES;
                if waited >= GIVE_UP_FRAMES {
                    println!(
                        "film: {} key {k} never came in: {:?}",
                        scene.name, here.missing
                    );
                }
                self.step = match (done, k) {
                    (false, _) => Step::Load(k, waited + 1),
                    (true, 0) => Step::Settle(scene.settle.unwrap_or(SETTLE_S)),
                    (true, _) => Step::Load(k - 1, 0),
                };
                if matches!(self.step, Step::Settle(_)) {
                    *stage.sky_speed = scene.clock;
                    scene.set_clock(host, stage.clock_s);
                    self.event = scene.event().map_err(EngineError::InvalidValue)?;
                    if let (Some(id), Some(overland)) = (&scene.great, stage.overland.as_mut()) {
                        host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(false)));
                        if overland.call_great(host, Some(id)).is_none() {
                            return Err(EngineError::InvalidValue(format!("film: no `{id}` lives here")));
                        }
                    }
                }
            }
            Step::Settle(left) => {
                self.act(host, who, &scene, -left);
                if let Some(key) = scene.keys.first() { self.look(world, here, &scene, key.view()); }
                // A stag has only arrived once it was followed all the way: seen is enough.
                let waits = self.event.is_some()
                    && host.event_arrived().is_none()
                    && host.stag().is_none()
                    || scene.great.is_some() && self.beast.is_none_or(|b| b.with_y(0.0).distance(self.at.with_y(0.0)) > BEAST_M);
                if waits {
                    self.event_wait_s += frame.dt;
                    // Something big comes from far off, and nobody films the way there.
                    let far = self.beast.is_none_or(|b| b.with_y(0.0).distance(self.at.with_y(0.0)) > BEAST_FAR_M);
                    let comes = scene.great.is_some() && stage.overland.as_mut().is_some_and(|o| !o.great_under_way().0.is_empty());
                    if far && comes {
                        (0..BEAST_TICKS).for_each(|_| host.tick());
                    }
                    if self.event_wait_s > EVENT_WAIT_S * if scene.great.is_some() { 4.0 } else { 1.0 } {
                        println!("film: {} never came: no place for its event", scene.name);
                        self.end(host, &scene);
                        return Ok(());
                    }
                }
                // An event picks its own place: the land there has to come in as well.
                let loads = left <= 0.0 && !waits && self.land_waits < GIVE_UP_FRAMES;
                if loads && !land_is_in(world, here) {
                    self.land_waits += 1;
                    if self.land_waits == GIVE_UP_FRAMES {
                        println!("film: {} never came in: {:?}", scene.name, here.missing);
                    }
                    // Hardly any game time passes meanwhile, so the event is still there.
                    std::thread::sleep(LAND_WAIT);
                    return Ok(());
                }
                self.step = match left > 0.0 || waits {
                    true if waits => Step::Settle(scene.settle.unwrap_or(SETTLE_S)),
                    true => Step::Settle(left - frame.dt),
                    false if scene.still => Step::Still(0, 0),
                    false => Step::Film(0, engine::env::flag("SOLVANE_FILM_BENCH", false).then(std::time::Instant::now)),
                };
            }
            Step::Film(n, clock) => {
                // In a timing pass, count complete presentation intervals.
                // Start with the first camera sample after settling.
                let start = clock.map(|at| if n == 0 { std::time::Instant::now() } else { at });
                let t = start.map_or(n as f32 * frame.dt, |at| at.elapsed().as_secs_f32());
                if start.is_some() && t >= scene.seconds {
                    println!("film bench {}: {n} frames in {t:.4} s, {:.2} fps", scene.name, n as f32 / t);
                    self.end(host, &scene);
                    return Ok(());
                }
                self.act(host, who, &scene, t);
                if !scene.keys.is_empty() { self.look(world, here, &scene, scene.view(t)); }
                self.step = Step::Film(n + 1, start);
                if start.is_none() {
                    self.picture(world, &scene, &format!("{}/{n:05}.png", scene.name));
                    if t + frame.dt >= scene.seconds {
                        self.end(host, &scene);
                    }
                }
            }
            Step::Still(k, lit) => {
                self.look(world, here, &scene, scene.keys[k].view());
                self.step = Step::Still(k, lit + 1);
                if lit + 1 == LIT_FRAMES {
                    self.picture(world, &scene, &format!("{}-{k}.png", scene.name));
                    self.step = Step::Still(k + 1, 0);
                    if k + 1 == scene.keys.len() {
                        self.end(host, &scene);
                    }
                }
            }
        }
        Ok(())
    }

    /// Moves the camera's frame after the fight: a soft spring, so that it
    /// starts and stops gently however suddenly the fight moves on.
    fn follow_fight(&mut self, host: &Host, land: &Continent, dt: f32) {
        let Some([x, z]) = thick_of_it(host, self.at, self.fight.map(|(at, _)| at)) else {
            return;
        };
        let goal = Vec3::new(x, land.drawn_height(x, z), z);
        let (at, speed) = self.fight.unwrap_or((goal, Vec3::ZERO));
        let speed = speed + ((goal - at) * FOLLOW_RATE - speed * 2.0) * (FOLLOW_RATE * dt);
        self.at = at + speed * dt;
        self.fight = Some((self.at, speed));
    }

    fn go(
        &mut self,
        world: &mut World,
        host: &mut Host,
        who: PlayerId,
        here: &Here,
        scene: &Scene,
        stage: &mut Stage,
    ) -> EngineResult<()> {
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
        host.apply_intent(
            who,
            Intent::Cheat(Cheat::PutAt {
                feet,
                yaw_deg: self.yaw_deg,
            }),
        );
        if let Spot::Walk(route) = scene.at {
            let site = route.site(here.gate).map_err(bad)?;
            use thirteenth_hour::Tour;
            self.walk = Some(Tour::visit(site));
        }
        self.step = Step::Load(scene.keys.len().saturating_sub(1), 0);
        println!("film: {} at {feet:?}, yaw {}", scene.name, self.yaw_deg);
        for (id, is, at, _) in host.traps_near(who, 60.) {
            println!("film: {is:?} {id} lies at {at:?}");
        }
        // The hour stands while the place comes in: the light is ready when it is.
        *stage.sky_speed = 0.0;
        *stage.hide_hud = !scene.hud;
        scene.set_clock(host, stage.clock_s);
        let weather = WeatherOverride::from_setting(scene.weather.as_deref()).map_err(bad)?;
        stage.weather.set_override(weather);
        self.event = None;
        self.event_wait_s = 0.0;
        self.beast = None;
        self.land_waits = 0;
        self.fight = None;
        Ok(())
    }

    fn end(&mut self, host: &Host, scene: &Scene) {
        // Whoever makes the film of them may take the pictures away now. The
        // last one is written only once this frame is over.
        self.wait_for_disk(1);
        for m in host.mobs().filter(|m| m.dead_since.is_none() && Vec3::from(m.feet).distance(self.at) < 80.) {
            println!("film: {} of level {} at {:.0?}, lantern {}, {}", m.name, m.level, m.feet, m.lantern,
                host.camps().get(m.camp).map_or("no camp", |c| c.id.as_str()));
        }
        println!("film: {} is done", scene.name);
        self.walk = None;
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
        let look = self.beast.map_or_else(|| to_world(view.look), |b| b + view.look);
        let mut eye = to_world(view.eye);
        if !scene.under_land {
            eye.y = eye
                .y
                .max(here.continent.drawn_height(eye.x, eye.z) + CLEAR_M);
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
        self.wait_for_disk(PENDING);
    }

    /// Holds the game until at most `pending` pictures are still on their way
    /// to the disk. A picture is 23 MB: they must never pile up in memory.
    fn wait_for_disk(&mut self, pending: usize) {
        let late = self.written.len().saturating_sub(pending);
        for path in self.written.drain(..late) {
            // Two minutes, then the disk is stuck.
            for _ in 0..24_000 {
                if whole_png(&path) {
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
    fn palace_walk_owns_the_controls_and_keeps_the_player_camera() {
        let mut walk = scene(r#"{"name":"room","at":"ada_walk","seconds":50}"#);
        let here = |_: &Spot| Ok((Vec3::ZERO, 0.));
        assert!(matches!(walk.at, Spot::Walk(Walk::Ada)));
        walk.check(&here).unwrap();
        walk.still = true;
        assert!(walk.check(&here).is_err());
        walk.still = false;
        walk.yaw = Some(45.);
        assert!(walk.check(&here).is_err());
        walk.yaw = None;
        walk.keys = scene(r#"{"name":"k","at":[0,0],"keys":[{"eye":[0,2,0],"look":[0,2,9]}]}"#).keys;
        walk.check(&here).unwrap();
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
        let ok =
            scene(r#"{"name":"a","at":"x","still":true,"keys":[{"eye":[0,1,0],"look":[0,1,5]}]}"#);
        assert!(ok.check(&here).is_ok());
        assert!(ok.check(&|_: &Spot| Err("nowhere".into())).is_err());
        for bad in [
            Scene {
                still: false,
                ..ok.clone()
            },
            Scene {
                keys: vec![],
                ..ok.clone()
            },
            Scene {
                name: "a/b".into(),
                ..ok.clone()
            },
            Scene {
                weather: Some("hail".into()),
                ..ok.clone()
            },
        ] {
            assert!(bad.check(&here).is_err());
        }
    }
}
