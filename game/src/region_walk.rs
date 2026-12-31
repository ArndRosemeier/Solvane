//! `solvane --region-walk <region>` (what `tools/region_walk.py` starts):
//! twelve walks of ten minutes through a region of the open land, along its
//! roads and straight across, by day and by night, and what they bring
//! (docs/overland/GROUNDWORK.md, order H).
//!
//! It is no second planner and no fight simulator. The world is the standalone
//! server's, with everything the host does in it: who is planned where, who is
//! out at this hour, who walks a round, who notices whom, who follows how far.
//! One player goes through it ([`walker`]) and [`page`] says what they met.

mod page;
mod routes;
mod tracks;
mod walker;

use super::*;
use routes::Route;
use solvane_game::dungeon_props::GlbFacts;
use solvane_game::standalone::{move_mobs, tell_time, ServerLoop};
use std::cell::RefCell;
use walker::{Walk, Walker, ME};

/// `data/region_walk.json`: how the walks go and what they should bring.
#[derive(serde::Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    #[serde(rename = "note")]
    _note: String,
    minutes: f32,
    #[serde(rename = "minutes_note")]
    _minutes_note: String,
    ways: usize,
    #[serde(rename = "ways_note")]
    _ways_note: String,
    way_m: [f32; 2],
    #[serde(rename = "way_note")]
    _way_note: String,
    hours: Hours,
    runs_s: f32,
    fight_s: f32,
    #[serde(rename = "chase_note")]
    _chase_note: String,
    wants: Wants,
    #[serde(rename = "wants_note")]
    _wants_note: String,
}

#[derive(serde::Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
struct Hours {
    day: f64,
    night: f64,
}

/// What a walk should bring; more or less than that is named on top of the page.
#[derive(serde::Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Wants {
    road_fights: usize,
    wild_fights: usize,
    at_once: usize,
    wild_groups: f32,
    alone_s: f32,
    hidden: usize,
    unseen: usize,
    new_next_day: f32,
}

const USAGE: &str = "solvane --region-walk <region>[,<region>...] [--density low|normal|high] [--class <class>] [--people <people>] [--level <n>] [--line]

Twelve walks through a region of the open land, and what they bring.
  <region>   the id of a region (data/world/veridia/regions/<id>.json), or its beginning
  --density  how many roam the wild (default: normal)
  --class    who walks (default: cleric, whose eyes are ordinary)
  --people   and of which people, for whom roads and camps are friends or not (default: human)
  --level    their level (default: the land's along the way)
  --line     one line for each region instead of its page";

struct Args {
    regions: Vec<String>,
    line: bool,
    density: Population,
    class: String,
    people: String,
    level: Option<u32>,
}

impl Args {
    fn parse(args: &[String]) -> Result<Option<Self>, String> {
        let mut out = Args { regions: vec![], line: false, density: Population::Normal, class: "cleric".into(), people: "human".into(), level: None };
        let mut it = args.iter();
        while let Some(a) = it.next() {
            let mut value = || it.next().cloned().ok_or_else(|| format!("{a} needs a value\n\n{USAGE}"));
            match a.as_str() {
                "--help" | "-h" => return Ok(None),
                "--density" => {
                    let v = value()?;
                    out.density = Population::named(&v).ok_or_else(|| format!("--density expects low, normal or high, not `{v}`"))?;
                }
                "--class" => out.class = value()?,
                "--people" => out.people = value()?,
                "--level" => {
                    let v = value()?;
                    out.level = Some(v.parse().map_err(|_| format!("--level expects a number, not `{v}`"))?);
                }
                "--line" => out.line = true,
                ids if out.regions.is_empty() && !ids.starts_with('-') => out.regions = ids.split(',').map(str::to_string).collect(),
                other => return Err(format!("Unknown argument `{other}`\n\n{USAGE}")),
            }
        }
        if out.regions.is_empty() { Err(format!("which region?\n\n{USAGE}")) } else { Ok(Some(out)) }
    }
}

pub(super) fn run(rules: &'static Rules, args: &[String]) -> EngineResult<()> {
    let Some(args) = Args::parse(args).map_err(bad)? else {
        println!("{USAGE}");
        return Ok(());
    };
    let numbers: Numbers = solvane_base::files::read_json(&root().join("../data/region_walk.json")).map_err(bad)?;
    let began = std::time::Instant::now();
    let saves = std::env::temp_dir().join(format!("solvane-region-walk-{}", std::process::id()));
    let mut world = server_mode::world_of_its_own(rules, saves.clone(), args.density)?;
    let built_s = began.elapsed().as_secs_f32();
    let mut save = soak::somebody(rules, "Walker", &args.people, &args.class)?;
    // Bought long ago; it lets nobody up below its level.
    save.mount = Some(solvane_game::host::riding::COB.into());
    let who = format!("{} {}, {} monsters", args.people, args.class, args.density.key());
    let heights = Heights::default();
    let land = world.continent.clone();
    if args.line {
        println!("{}", page::HEAD);
    }
    let mut failed = vec![];
    for id in &args.regions {
        let ri = land.map.regions.iter().position(|r| r.id == *id).or_else(|| land.map.regions.iter().position(|r| r.id.starts_with(id)));
        let Some(ri) = ri else {
            let known: Vec<&str> = land.map.regions.iter().map(|r| r.id.as_str()).collect();
            return Err(bad(format!("no region `{id}`; there are {}", known.join(", "))));
        };
        let region = &land.map.regions[ri];
        let walks = match through(&mut world, &numbers, &heights, ri, &save, args.level) {
            Ok(walks) => walks,
            // The other regions still get their line, and the run fails at its end.
            Err(e) if args.line => {
                println!("{:36}{e}", region.name);
                failed.push(region.id.clone());
                continue;
            }
            Err(e) => return Err(e),
        };
        if args.line {
            println!("{}", page::line(&region.name, region.levels, &numbers.wants, &walks));
        } else {
            println!("{}", page::page(&format!("{} (level {} to {})", region.name, region.levels[0], region.levels[1]), &who, &numbers, &walks));
            page::tracks(&walks, &tracks::of_region(&world.looped.host, &region.id)).iter().for_each(|line| println!("{line}"));
        }
    }
    println!("(The world took {built_s:.0} s, the walks {:.0} s.)", began.elapsed().as_secs_f32() - built_s);
    // (Nothing is saved; the folder is there only if something was.)
    if saves.exists() {
        std::fs::remove_dir_all(&saves).map_err(|e| bad(format!("{}: {e}", saves.display())))?;
    }
    if failed.is_empty() { Ok(()) } else { Err(bad(format!("no walk through {}", failed.join(", ")))) }
}

/// All walks through the region `ri`: the same ones on two days, then the
/// ways once more from the saddle, by day.
fn through(world: &mut server_mode::Built, numbers: &Numbers, heights: &Heights, ri: usize, save: &CharacterSave, level: Option<u32>) -> EngineResult<Vec<Walk>> {
    let walks = walk_all(world, numbers, heights, ri, save, level);
    world.looped.host.leave(ME);
    walks
}

fn walk_all(world: &mut server_mode::Built, numbers: &Numbers, heights: &Heights, ri: usize, save: &CharacterSave, level: Option<u32>) -> EngineResult<Vec<Walk>> {
    let land = world.continent.clone();
    let mut ways = routes::roads(&land, ri, numbers.ways, numbers.way_m);
    ways.extend(routes::wild(&land, ri, numbers.ways, numbers.way_m));
    let Some(first) = ways.first() else {
        return Err(bad(format!("{}: no way of {} m through it", land.map.regions[ri].id, numbers.way_m[0])));
    };
    let start = world.floor(first.line[0])?;
    world.looped.host.join_saved_as(ME, save, start, 0.0).map_err(bad)?;
    let riders = world.looped.host.rules().world.mounts.from_level;
    let mut walks = vec![];
    for (day, night, mounted) in [(0, false, false), (0, true, false), (1, false, false), (1, true, false), (2, false, true)] {
        for way in &ways {
            let level = level.unwrap_or_else(|| world.level_along(&way.line));
            if !mounted || level >= riders {
                walks.push(one(world, numbers, heights, way, Turn { day, night, mounted, level }).map_err(bad)?);
            }
        }
    }
    Ok(walks)
}

/// When and how a way is walked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    day: u32,
    night: bool,
    mounted: bool,
    level: u32,
}

/// One walk along `way`, from its first step to its last.
fn one(world: &mut server_mode::Built, numbers: &Numbers, heights: &Heights, way: &Route, turn: Turn) -> Result<Walk, String> {
    let hour = if turn.night { numbers.hours.night } else { numbers.hours.day };
    let ServerLoop { host, overland, ground, clock_s, sky_speed, .. } = &mut world.looped;
    let overland = overland.as_mut().ok_or("the world has no overland packs")?;
    *clock_s = host.rules().world.world_s_at(u64::from(turn.day) + 1, hour);
    tell_time(host, *clock_s);
    spend_time_away(host, overland, way.line[0])?;
    let towns = world.towns.clone();
    // A step off a ledge falls to the ground below, however far.
    let floor = move |x: f32, z: f32, y: Option<f32>| match y {
        Some(y) => Ok(towns.ground_under([x, y, z])),
        None => towns.camp_floor(x, z, None),
    };
    let tall = |creature: &str| heights.of(&world.looks, creature);
    let blank = Walk {
        route: way.name.clone(), road: way.road, line_from: way.line[0], turn, minutes: 0.0,
        groups: Default::default(), troubles: vec![], dangers: Default::default(), caught: 0, tracks: Default::default(), alone_s: 0.0, lost: None, fog: false,
    };
    let mut walker = Walker::new(host, &world.continent, &floor, &tall, numbers, way, blank)?;
    walker.lines = tracks::near(walker.host, &world.continent, &world.guidelines, &way.line);
    let dt = 1.0 / TICK_HZ;
    let most = (numbers.minutes * 60.0 * TICK_HZ) as u64;
    for n in 0..most {
        if n % TICK_HZ as u64 == 0 {
            overland.sync(walker.host, usize::MAX)?;
        }
        if !walker.go(dt)? {
            break;
        }
        tell_time(walker.host, *clock_s);
        walker.host.tick();
        move_mobs(walker.host, dt, &**ground);
        walker.look()?;
        *clock_s += f64::from(dt) * *sky_speed;
    }
    Ok(walker.done())
}

/// The time between two walks goes by with the walker far off, as for a player
/// who comes back the next day: nobody moves on in the land beside one.
fn spend_time_away(host: &mut Host, overland: &mut solvane_game::host::overland::OverlandStreamer, start: [f32; 2]) -> Result<(), String> {
    const FAR_M: f32 = 20_000.0;
    const SECONDS: usize = 3;
    host.put_player(ME, [start[0] + FAR_M, 0.0, start[1]], 0.0);
    for _ in 0..SECONDS {
        overland.sync(host, usize::MAX)?;
        (0..TICK_HZ as usize).for_each(|_| host.tick());
    }
    Ok(())
}

/// How tall each creature stands, as its model file says.
#[derive(Default)]
struct Heights(RefCell<BTreeMap<String, f32>>);

impl Heights {
    /// People have no model file of their own: their bodies are built.
    const PERSON_M: f32 = 1.8;

    fn of(&self, looks: &CreatureLooks, creature: &str) -> Result<f32, String> {
        if let Some(m) = self.0.borrow().get(creature) {
            return Ok(*m);
        }
        let mut tall = Self::PERSON_M;
        let id = looks.model_for(creature, 0).map_err(|e| e.to_string())?;
        if id != solvane_game::humanoids::model_id(creature, 0) {
            let model = &looks.models[id];
            let height = match model.height_m {
                Some(m) => m,
                None => GlbFacts::read(&model.path(id, &root().join("assets/creatures"), &root().join("../assets")))?.size()[1],
            };
            tall = height * model.scale;
        }
        self.0.borrow_mut().insert(creature.into(), tall);
        Ok(tall)
    }
}
