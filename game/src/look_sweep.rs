//! `SOLVANE_DEMO=look`: the look sweep. The game goes from place to place
//! (towns, dungeon rooms, hollows, pockets, landmarks), and at each one
//! Engine's finders go over everything the player would see: faces that
//! flicker ([`World::find_z_fighting_with`]), things that hang in the air
//! ([`World::find_floating_with`]) and faces seen from behind, where they
//! are not drawn ([`World::find_seen_from_behind`]). It also takes pictures
//! from eye height, for somebody to look at.
//!
//! ```text
//! SOLVANE_DEMO=look SOLVANE_LOOK=towns,rooms:hollow_sun,saint_veyn cargo run -p solvane_game --bin solvane
//! python3 tools/look_sweep.py look-sweep
//! ```
//!
//! - `SOLVANE_LOOK`: what to visit, separated by commas: a group of the
//!   Gate's list (`towns`, `houses`, `dungeons`, `delves`, `pockets`,
//!   `land`, `travel`, `camps`), one destination's id, `rooms` (every
//!   chamber of every dungeon), `rooms:<dungeon>`, `wild` (a few spots of
//!   open land in every region), `wild:<region>`, `wild:<region>/<n>` for one of them, `at:<x>/<y>/<z>`, or
//!   `at:<x>/<z>` on the open ground there.
//! - `SOLVANE_LOOK_PART=2/5`: only the second fifth of them.
//! - `SOLVANE_LOOK_OUT`: the folder of `found.jsonl` (a line a place) and
//!   the pictures (default `look-sweep`).
//! - `SOLVANE_LOOK_FAR`: metres of land drawn (default 1500).
//! - `SOLVANE_LOOK_SHOTS`: pictures a place, round about (default 4).
//!
//! - `SOLVANE_LOOK_CLOSE`: findings of each kind shot from near by at a
//!   place (default 3; `...-hangs-1.png`, `...-flickers-1.png`, `...-behind-1.png`).
//! - `SOLVANE_LOOK_SHADING`: each picture once more (`...-shaded.png`) with
//!   Engine's debug shading, the sum of its flags. 64 paints what got an
//!   invalid colour (black in the game) green; `tools/look_sweep.py` counts it.
//!
//! It is a tool for a sweep now and then: a place takes seconds to minutes.

use crate::dungeon::ground_under;
use crate::gate::{Gate, Stand};
use crate::host::Host;
use crate::intent::{Cheat, Intent, PlayerId};
use crate::portals::TUNNEL;
use crate::towns::canopy::IVY;
use engine::behind::{self, Behind};
use engine::floating::Island;
use engine::prelude::*;
use engine::world::FloatScan;
use serde_json::{json, Value};
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::PieceKind;
use solvane_areas::world::Place;
use solvane_base::flat::dist;
use solvane_base::rng::{name_hash, Rng};
use std::io::Write;
use std::path::PathBuf;

/// Clashes smaller than this, m², nobody sees.
const SPECK: f64 = 0.003;

/// How far round the eye the finders look: outside (the voxel ground
/// surely reaches this far), and in a dungeon, whose rooms lie close.
const OUTSIDE_M: f32 = 110.0;
const ROOM_M: f32 = 45.0;
/// Frames a place gets to settle once its ground is there, and a picture
/// gets for its light.
const SETTLE_FRAMES: u32 = 12;
const SHOT_FRAMES: u32 = 5;
/// The same with debug shading, right after it: what was on the screen has faded.
const SHADED_FRAMES: u32 = SHOT_FRAMES + 10;
/// The picture's size while a place comes in.
const WAITING_SCALE: f32 = 0.5;
/// Give a place up after this many frames.
const GIVE_UP_FRAMES: u32 = 900;
/// Frames after which a place that is all there, but where the player does not
/// stand (nothing under its feet, so it fell), is looked at from where it is.
const FELL_FRAMES: u32 = 60;
/// Most triangles a scan takes in.
const MAX_TRIANGLES: usize = 16_000_000;
/// Spots of open land looked at in every region, how far they keep from each
/// other and from the edge of a place.
const WILDS: usize = 3;
const WILDS_APART_M: f32 = 400.0;
const WILDS_OFF_PLACES_M: f32 = 150.0;
/// Findings written down for a place, of each kind.
const KEEP: usize = 60;
const EYE_M: f32 = 1.9;
/// How far ahead the ground decides whether a picture looks up or down.
const SLOPE_M: f32 = 20.0;
/// How far one walks round a place to look for faces seen from behind, and
/// from how many spots.
const WALK_M: f32 = 40.0;
const EYES: usize = 60;
/// With fewer eyes than this, nothing found from behind means nothing.
const FEW_EYES: usize = 12;
/// The panes of a walk-in house, as Engine tints them.
const PANE: &str = "#d0dcd6";
/// What is nearer than this to something that stands does not look loose.
const HELD_M: f32 = 0.06;

/// How far the land is drawn on a sweep, and how far off things stand on
/// it: a place comes in much sooner, and what the finders look at is near.
const LAND_M: f32 = 1500.0;
const THINGS_M: f32 = 400.0;

fn asked() -> bool {
    engine::env::text("SOLVANE_DEMO").as_deref() == Some("look")
}

/// Whether meshes stay in RAM once the graphics card has them: only on a
/// sweep, whose finders read them all.
pub fn cpu_meshes() -> CpuMeshes {
    if asked() {
        CpuMeshes::Keep
    } else {
        CpuMeshes::Release
    }
}

/// The land a sweep loads: `SOLVANE_LOOK_FAR` metres of it (default 1500),
/// on every core, for nobody waits for a smooth frame. A film and the
/// `kill` demo take the same switch, to fit a town into a machine with little memory.
pub fn near_land(land: &mut engine::stream::StreamSettings) -> EngineResult<()> {
    let text = engine::env::text;
    let far = text("SOLVANE_LOOK_FAR");
    let film = matches!(text("SOLVANE_DEMO").as_deref(), Some("film" | "kill")) && far.is_some();
    if !asked() && !film {
        return Ok(());
    }
    land.view_distance = match far {
        None => LAND_M,
        Some(m) => (m.parse()).map_err(|_| {
            EngineError::InvalidValue(format!("SOLVANE_LOOK_FAR={m:?}: use metres"))
        })?,
    };
    land.content_distance = land.view_distance.min(THINGS_M);
    land.threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    land.install_budget_ms = 40.0;
    Ok(())
}

struct Stop {
    id: String,
    at: Vec3,
    yaw_deg: f32,
    radius: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Go,
    /// Waiting for the place, this many frames so far, and settled for.
    Settle(u32, u32),
    /// The picture being lit, and frames it has had.
    Shoot(u32, u32),
    /// The same for a picture of a finding.
    Close(usize, u32),
}

/// Something found, to be shot from near by.
struct Finding {
    at: Vec3,
    across: f32,
    /// Where it shows best from, when the finder knows.
    eye: Option<Vec3>,
    name: String,
}

pub struct LookSweep {
    wanted: Vec<String>,
    part: (usize, usize),
    out: PathBuf,
    shots: u32,
    stops: Option<Vec<Stop>>,
    total: usize,
    next: usize,
    step: Step,
    flickers: usize,
    hanging: usize,
    behind: usize,
    /// Findings of this place to shoot, how many a place, and where
    /// findings were shot (rooms of a dungeon see each other's).
    findings: Vec<Finding>,
    close: usize,
    shown: Vec<Vec3>,
    lamp: Option<LampId>,
    /// Each picture once more with this debug shading.
    shading: u32,
    /// Frames the player has been away from a place that is all there.
    away: u32,
}

/// What the frame knows of the place that a sweep needs to go on.
pub struct Here<'a> {
    pub continent: &'a Continent,
    pub gate: &'a Gate,
    /// What of the land and towns round the player is still on its way.
    pub missing: Option<String>,
    pub feet: Vec3,
    pub me: EntityId,
}

/// Stops the start at once when `SOLVANE_LOOK` names a place there is not,
/// not after the ten minutes that dressing the world takes without a GPU.
pub fn check_names(continent: &Continent, gate: &Gate) -> Result<(), String> {
    match LookSweep::from_settings()? {
        Some(sweep) => sweep.plan(continent, gate).map(drop),
        None => Ok(()),
    }
}

impl LookSweep {
    /// The sweep `SOLVANE_DEMO=look` asks for.
    pub fn from_settings() -> Result<Option<Self>, String> {
        let text = engine::env::text;
        if !asked() {
            return Ok(None);
        }
        let wanted = text("SOLVANE_LOOK")
            .ok_or("SOLVANE_DEMO=look needs SOLVANE_LOOK=<group, place id, rooms or at:x/y/z>,...")?
            .split(',')
            .map(|s| s.trim().to_owned())
            .collect();
        let part = match text("SOLVANE_LOOK_PART") {
            None => (1, 1),
            Some(p) => p
                .split_once('/')
                .and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))
                .filter(|&(a, b): &(usize, usize)| a >= 1 && a <= b)
                .ok_or_else(|| format!("SOLVANE_LOOK_PART={p:?}: use <part>/<of how many>"))?,
        };
        let number = |name: &str, usual: u32| match text(name) {
            None => Ok(usual),
            Some(n) => n.parse().map_err(|_| format!("{name}={n:?}: use a number")),
        };
        Ok(Some(LookSweep {
            wanted,
            part,
            out: text("SOLVANE_LOOK_OUT").map_or_else(|| "look-sweep".into(), PathBuf::from),
            shots: number("SOLVANE_LOOK_SHOTS", 4)?,
            stops: None,
            total: 0,
            next: 0,
            step: Step::Go,
            flickers: 0,
            hanging: 0,
            behind: 0,
            findings: vec![],
            close: number("SOLVANE_LOOK_CLOSE", 3)? as usize,
            shown: vec![],
            lamp: None,
            shading: number("SOLVANE_LOOK_SHADING", 0)?,
            away: 0,
        }))
    }

    /// The places the settings name, in the order they were named.
    fn plan(&self, continent: &Continent, gate: &Gate) -> Result<Vec<Stop>, String> {
        let list = gate.destinations();
        let mut stops: Vec<Stop> = vec![];
        for want in &self.wanted {
            let before = stops.len();
            if let Some(at) = want.strip_prefix("at:") {
                let p: Vec<f32> = at.split('/').filter_map(|v| v.parse().ok()).collect();
                let (x, y, z) = match p[..] {
                    [x, y, z] => (x, y, z),
                    [x, z] => (x, continent.drawn_height(x, z), z),
                    _ => return Err(format!("SOLVANE_LOOK {want:?}: use at:<x>/<y>/<z>, or at:<x>/<z> on the ground")),
                };
                stops.push(Stop {
                    id: want.clone(),
                    at: Vec3::new(x, y, z),
                    yaw_deg: 0.0,
                    radius: OUTSIDE_M,
                });
                continue;
            }
            if want == "rooms" || want.starts_with("rooms:") {
                let only = want.strip_prefix("rooms:");
                for w in
                    (continent.dungeons.iter()).filter(|w| only.is_none_or(|o| o == w.id()))
                {
                    stops.extend(rooms(w));
                }
            }
            if want == "wild" || want.starts_with("wild:") {
                stops.extend(wilds(continent, want.strip_prefix("wild:")));
            }
            for d in (list.destinations.iter()).filter(|d| d.group == *want || d.id == *want) {
                match gate.land().stand(&d.spot) {
                    Ok(Stand::At(end)) => stops.push(Stop {
                        id: d.id.clone(),
                        at: Vec3::from_array(end.at),
                        yaw_deg: end.yaw_deg,
                        radius: OUTSIDE_M,
                    }),
                    Ok(Stand::Herd(_)) => {}
                    Err(why) => println!("look sweep: {} left out: {why}", d.id),
                }
            }
            if stops.len() == before {
                return Err(format!("SOLVANE_LOOK: nothing is called {want:?}"));
            }
        }
        let (part, of) = self.part;
        let n = stops.len();
        Ok((stops.into_iter().enumerate())
            .filter(|(i, _)| i * of / n.max(1) == part - 1)
            .map(|(_, s)| s)
            .collect())
    }

    /// One frame, after the game's own camera.
    pub fn frame(
        &mut self,
        world: &mut World,
        host: &mut Host,
        who: PlayerId,
        here: &Here,
    ) -> EngineResult<()> {
        if self.stops.is_none() {
            host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(true)));
            std::fs::create_dir_all(&self.out).map_err(|e| self.bad(e))?;
            let stops = self.plan(here.continent, here.gate).map_err(EngineError::InvalidValue)?;
            println!("look sweep: {} places", stops.len());
            self.total = stops.len();
            self.stops = Some(stops);
            // Without a graphics card every frame is slow: pictures must
            // not show the coarser forms a slow machine falls back to.
            world.set_target_fps(None)?;
        }
        let stops = self.stops.take().expect("planned above");
        let done = match stops.get(self.next) {
            Some(stop) => self.visit(world, host, who, here, stop).map(|()| false),
            None => Ok(true),
        };
        self.stops = Some(stops);
        world.report("look_places", self.next as u32);
        world.report("look_flickering_spots", self.flickers as u32);
        world.report("look_hanging_things", self.hanging as u32);
        world.report("look_seen_from_behind", self.behind as u32);
        if done? {
            world.request_exit();
        }
        Ok(())
    }

    fn picture(&self, world: &mut World, name: &str) {
        world.take_screenshot(
            Screenshot::new(self.out.join(name))
                .without_ui()
                .in_background(),
        );
    }

    fn bad(&self, e: impl std::fmt::Display) -> EngineError {
        EngineError::InvalidValue(format!("{}: {e}", self.out.display()))
    }

    fn visit(
        &mut self,
        world: &mut World,
        host: &mut Host,
        who: PlayerId,
        here: &Here,
        stop: &Stop,
    ) -> EngineResult<()> {
        let eye = here.feet + Vec3::Y * EYE_M;
        // The camera stands in the player's head.
        let mut mine = vec![here.me];
        while let Some(id) = mine.pop() {
            // A pivot is not drawn: there is nothing of it to hide.
            let _ = world.set_unseen(id, true);
            mine.extend(world.children(id));
        }
        match self.step {
            Step::Go => {
                host.apply_intent(
                    who,
                    Intent::Cheat(Cheat::PutAt {
                        feet: stop.at.to_array(),
                        yaw_deg: stop.yaw_deg,
                    }),
                );
                // Nobody looks while the place comes in: leave the time to the loading.
                world.set_render_scale(WAITING_SCALE);
                self.step = Step::Settle(0, 0);
            }
            Step::Settle(waited, settled) => {
                look(world, eye, stop.yaw_deg);
                let near = here.feet.distance(stop.at) < 30.0;
                let still = world
                    .stream()
                    .is_none_or(|s| s.stats().jobs + s.stats().waiting == 0)
                    && !world.land_pending();
                let loaded = here.missing.is_none() && still;
                self.away = if loaded && !near { self.away + 1 } else { 0 };
                let settled = if loaded && near { settled + 1 } else { 0 };
                let fell = self.away >= FELL_FRAMES;
                if fell {
                    self.away = 0;
                    println!("look sweep: nobody can stand at {}, the player is at {:?}", stop.id, here.feet);
                }
                self.step = Step::Settle(waited + 1, settled);
                if waited % 50 == 49 {
                    println!("look sweep: {} is coming in ({waited} frames, waits for: {:?}, land still: {still}, there: {near})", stop.id, here.missing);
                }
                if settled >= SETTLE_FRAMES || fell || waited >= GIVE_UP_FRAMES {
                    self.scan(world, here, stop, settled >= SETTLE_FRAMES)?;
                    world.set_render_scale(1.0);
                    self.step = Step::Shoot(0, 0);
                }
            }
            Step::Shoot(k, _) if k >= self.shots => {
                world.set_debug_shading(0);
                self.step = Step::Close(0, 0);
            }
            Step::Shoot(k, lit) => {
                let yaw_deg = stop.yaw_deg + 360.0 * k as f32 / self.shots as f32;
                look_along(world, here.continent, eye, yaw_deg);
                let name = file_name(&stop.id);
                let frames = lit + 1;
                world.set_debug_shading(if frames > SHOT_FRAMES { self.shading } else { 0 });
                if frames == SHOT_FRAMES {
                    self.picture(world, &format!("{name}-{k}.png"));
                }
                self.step = if frames < SHOT_FRAMES || (self.shading != 0 && frames < SHADED_FRAMES) {
                    Step::Shoot(k, frames)
                } else {
                    if self.shading != 0 {
                        self.picture(world, &format!("{name}-{k}-shaded.png"));
                    }
                    Step::Shoot(k + 1, 0)
                };
            }
            Step::Close(k, _) if k >= self.findings.len() => {
                self.step = Step::Go;
                self.next += 1;
            }
            Step::Close(k, lit) => {
                let f = &self.findings[k];
                let eye = f.eye.unwrap_or_else(|| beside(world, f));
                world.look_at_up(eye, f.at, Vec3::Y);
                if lit == 0 {
                    // Caves are dark: a work light over the camera's shoulder.
                    self.lamp = Some(world.add_lamp(Lamp::point(
                        eye + Vec3::Y * 0.4,
                        rgb(255, 244, 225),
                        6.0,
                        14.0,
                    ))?);
                }
                self.step = Step::Close(k, lit + 1);
                if lit + 1 == SHOT_FRAMES {
                    self.picture(world, &format!("{}-{}.png", file_name(&stop.id), f.name));
                }
                if lit > SHOT_FRAMES {
                    if let Some(lamp) = self.lamp.take() {
                        world.remove_lamp(lamp);
                    }
                    self.step = Step::Close(k + 1, 0);
                }
            }
        }
        Ok(())
    }

    /// The findings of a place worth a picture: the largest not shot yet.
    fn pick(&mut self, hanging: &[&Island], spots: &[engine::zfight::Clash], backs: &[Behind]) {
        self.findings.clear();
        let hung = (hanging.iter())
            .map(|i| (i.centre(), (i.hi - i.lo).max_element(), "hangs", None))
            .collect::<Vec<_>>();
        let flat = (spots.iter())
            .map(|s| {
                let across = (s.area as f32).sqrt().max(0.5);
                (s.at.as_vec3(), across, "flickers", None)
            })
            .collect();
        let behind = (backs.iter())
            .map(|b| (b.at.as_vec3(), 1.0, "behind", Some(b.eye.as_vec3())))
            .collect();
        for all in [hung, flat, behind] {
            let most = self.close;
            let mut n = 0;
            for (at, across, what, eye) in all {
                if n == most {
                    break;
                }
                if self.shown.iter().any(|p| p.distance(at) < 3.0) {
                    continue;
                }
                n += 1;
                self.shown.push(at);
                self.findings.push(Finding {
                    at,
                    across,
                    eye,
                    name: format!("{what}-{n}"),
                });
            }
        }
    }

    /// Runs the finders where the player stands and writes a line.
    fn scan(&mut self, world: &World, here: &Here, stop: &Stop, ready: bool) -> EngineResult<()> {
        let scan = WorldScan {
            radius: Some(stop.radius),
            centre: Some(here.feet),
            max_triangles: MAX_TRIANGLES,
            ..WorldScan::default()
        };
        let z = world.find_z_fighting_with(&scan);
        // A clash inside the ground is not seen, nor one between two faces
        // of the same look, nor one as small as a coin.
        let ground = |p: Vec3| world.voxel_terrain().is_some_and(|t| t.is_solid(p));
        let gate = |s: &engine::zfight::Clash| s.sources.iter().any(|&n| z.source_name(n) == TUNNEL);
        let spots: Vec<_> = (z.spots(2.0).into_iter())
            .filter(|s| !s.same_look && s.area > SPECK && !gate(s))
            .filter(|s| !ground((s.at + s.normal * 0.05).as_vec3()))
            .collect();
        let f = world.find_floating_with(&FloatScan {
            world: scan,
            ..FloatScan::default()
        });
        // What the player carries hangs on the player.
        let mine = |i: &Island| i.centre().distance(here.feet + Vec3::Y) < 1.3;
        // A leaf a finger's breadth off its twig looks held by it.
        let held = |i: &Island| i.nearest.is_some_and(|m| m < HELD_M);
        // A strand of ivy is a row of cards that touch nothing.
        let ivy = |i: &Island| (i.sources.iter()).all(|s| f.source_name(*s).contains(IVY));
        let hanging: Vec<_> = (f.hanging()).filter(|i| !mine(i) && !held(i) && !ivy(i)).collect();
        let eyes = world.eyes_round(here.feet, EYE_M, WALK_M, EYES, 1);
        let b = world.find_seen_from_behind(&scan, &eyes, &behind::Options::default());
        // Open houses show their panes to the room only, so one can look in.
        let backs: Vec<Behind> = (b.found.iter().copied())
            .filter(|f| engine::zfight::hex(f.color) != PANE)
            .collect();
        self.pick(&hanging, &spots, &backs);
        let turned = world.find_inside_out(&scan);
        self.behind += backs.len();
        self.flickers += spots.len();
        self.hanging += hanging.len();
        let p = |v: Vec3| [v.x, v.y, v.z].map(|c| (c * 100.0).round() / 100.0);
        let notes: Vec<&String> = z.notes.iter().chain(&f.notes).collect();
        let line = json!({
            "place": stop.id,
            "ready": ready,
            "feet": p(here.feet),
            "ground": ground_under(here.continent, here.feet.x, here.feet.z, here.feet.y),
            "triangles": z.triangles,
            "bodies": f.bodies,
            "notes": notes,
            "flickering": spots.len(),
            "hanging": hanging.len(),
            "eyes": b.eyes,
            "behind": backs.len(),
            "inside_out": turned.shells.iter().take(KEEP).map(|s| json!({
                "at": p(s.centre()),
                "size": p(s.hi - s.lo),
                "of": turned.source_name(s.source),
            })).collect::<Vec<Value>>(),
            "backs": backs.iter().take(KEEP).map(|f| json!({
                "at": p(f.at.as_vec3()),
                "eye": p(f.eye.as_vec3()),
                "share": f.share,
                "eyes": f.eyes,
                "color": engine::zfight::hex(f.color),
                "of": b.source_name(f.source),
            })).collect::<Vec<Value>>(),
            "spots": spots.iter().take(KEEP).map(|s| json!({
                "at": p(s.at.as_vec3()),
                "facing": p(s.normal.as_vec3()),
                "area": s.area,
                "gap": s.gap,
                "colors": s.colors.map(engine::zfight::hex),
                "of": s.sources.map(|k| z.source_name(k)),
            })).collect::<Vec<Value>>(),
            "islands": hanging.iter().take(KEEP).map(|i| json!({
                "at": p(i.centre()),
                "size": p(i.hi - i.lo),
                "nearest": i.nearest,
                "drop": i.drop,
                "bodies": i.bodies,
                "triangles": i.triangles,
                "of": i.sources.iter().take(4).map(|k| f.source_name(*k)).collect::<Vec<_>>(),
            })).collect::<Vec<Value>>(),
        });
        println!(
            "look sweep {}/{}: {} · {} flickering spots, {} things hang in the air, {} are inside out, {} seen from behind by {} eyes{} ({:.1} s)",
            self.next + 1,
            self.total,
            stop.id,
            spots.len(),
            hanging.len(),
            turned.shells.len(),
            backs.len(),
            b.eyes,
            match (ready, b.eyes < FEW_EYES) {
                (false, _) => " · NEVER LOADED",
                (_, true) => " · TOO FEW EYES to tell what shows from behind",
                _ => "",
            },
            (z.elapsed + f.elapsed + b.elapsed).as_secs_f32(),
        );
        let path = self.out.join("found.jsonl");
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut file| writeln!(file, "{line}"))
            .map_err(|e| self.bad(e))
    }
}

/// Every chamber of a dungeon, on its floor.
fn rooms(w: &solvane_areas::dungeon::Warren) -> Vec<Stop> {
    (w.file().pieces.iter())
        .filter(|p| matches!(p.kind, PieceKind::Chamber { .. }))
        .filter_map(|p| {
            // The middle may be a pillar: then beside it.
            let ([x, y, z], yaw_deg) = [[0.0, 0.0], [0.4, 0.0], [0.0, 0.4], [-0.4, 0.0]]
                .into_iter()
                .find_map(|at| w.chamber_spot(&p.id, at).ok())?;
            Some(Stop {
                id: format!("{}/{}", w.id(), p.id),
                at: Vec3::new(x, y, z),
                yaw_deg,
                radius: ROOM_M,
            })
        })
        .collect()
}

/// Where one stands in the chamber `<dungeon>/<piece>`, and the way one faces.
pub fn room(continent: &Continent, id: &str) -> Option<(Vec3, f32)> {
    let (dungeon, _) = id.split_once('/')?;
    let warren = continent.dungeons.iter().find(|w| w.id() == dungeon)?;
    let stop = rooms(warren).into_iter().find(|s| s.id == id)?;
    Some((stop.at, stop.yaw_deg))
}

/// Spots of dry open land in every region (or in the one named), away from
/// its places and not on a cliff. The same ones on every run.
fn wilds(c: &Continent, only: Option<&str>) -> Vec<Stop> {
    let mut stops: Vec<Stop> = vec![];
    // `<region>/<n>` is one spot of it, to shoot the same view again.
    let (region, spot) = only.map_or((None, None), |o| match o.split_once('/') {
        Some((region, _)) => (Some(region), Some(format!("wild/{o}"))),
        None => (Some(o), None),
    });
    for r in (c.map.regions.iter()).filter(|r| region.is_none_or(|o| o == r.id)) {
        let mut rng = Rng::raw(name_hash(0, &r.id));
        let ([mut x0, mut z0], [mut x1, mut z1]) = ([f32::MAX; 2], [f32::MIN; 2]);
        for [x, z] in r.outline.iter().flatten() {
            (x0, z0, x1, z1) = (x0.min(*x), z0.min(*z), x1.max(*x), z1.max(*z));
        }
        let mut found = 0;
        for _ in 0..4000 {
            let (x, z) = (rng.range([x0, x1]), rng.range([z0, z1]));
            let yaw_deg = rng.range([0.0, 360.0]);
            let away = |p: &Place| {
                dist(p.at, [x, z]) > p.footprint_m.unwrap_or(0.0) + WILDS_OFF_PLACES_M
            };
            if c.map.region_at([x, z]).id == r.id
                && c.map.on_land([x, z])
                && c.map.places.iter().all(away)
                && stops.iter().all(|s| dist(s.at, [x, z]) > WILDS_APART_M)
                && c.water_level(x, z).is_none()
                && c.slope(x, z) < 0.45
            {
                found += 1;
                stops.push(Stop {
                    id: format!("wild/{}/{found}", r.id),
                    at: Vec3::new(x, c.height(x, z), z),
                    yaw_deg,
                    radius: OUTSIDE_M,
                });
            }
            if found == WILDS {
                break;
            }
        }
    }
    stops.retain(|s| spot.as_ref().is_none_or(|id| *id == s.id));
    stops
}

/// Where to see a finding from: the clearest of the ways round it, a
/// little above.
fn beside(world: &World, f: &Finding) -> Vec3 {
    let far = (f.across * 1.6).clamp(1.2, 14.0);
    let clear = |dir: Vec3| {
        world
            .cast_ray(f.at + dir * f.across * 0.55, dir, far)
            .map_or(far, |h| h.distance - 0.2)
    };
    (0..16)
        .map(|k| {
            let a = std::f32::consts::TAU * (k % 8) as f32 / 8.0;
            Vec3::new(a.sin(), if k < 8 { 0.25 } else { 0.8 }, a.cos()).normalize()
        })
        .map(|dir| (dir, clear(dir)))
        .reduce(|best, next| if next.1 > best.1 + 0.05 { next } else { best })
        .map_or(f.at, |(dir, m)| f.at + dir * (m.max(0.3) + f.across * 0.55))
}

fn look(world: &mut World, eye: Vec3, yaw_deg: f32) {
    // Ahead of the player's own face, looking a little down.
    let ahead = |far| Vec3::from(engine::flat::ahead(eye.to_array(), yaw_deg, far));
    world.look_at_up(ahead(0.5), ahead(10.0) - Vec3::Y * 1.0, Vec3::Y);
}

/// The same up or down the slope, so that rising ground does not fill the
/// picture and hide the place it is of.
fn look_along(world: &mut World, continent: &Continent, eye: Vec3, yaw_deg: f32) {
    let [x, _, z] = engine::flat::ahead(eye.to_array(), yaw_deg, SLOPE_M);
    let here = eye.y - EYE_M;
    let rise = (ground_under(continent, x, z, here) - here).clamp(-0.3 * SLOPE_M, 0.4 * SLOPE_M);
    let ahead = |far| Vec3::from(engine::flat::ahead(eye.to_array(), yaw_deg, far));
    let to = ahead(SLOPE_M) + Vec3::Y * (rise - 0.1 * SLOPE_M);
    world.look_at_up(ahead(0.5), to, Vec3::Y);
}

fn file_name(id: &str) -> String {
    id.replace(['/', ':'], "_")
}
