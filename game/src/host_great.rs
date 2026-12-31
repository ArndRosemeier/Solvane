//! Something big, now and then (`great` in a region file,
//! [`solvane_areas::life::great`]). When a day of the region somebody is in has
//! something, a worker looks for its way past them: from one side of the wild
//! to another, off the farms, the towns and everything of a place. It walks
//! that way once, whether anybody is near or not, and is gone.
//!
//! It is an ordinary camp on the move, so guests, fights and loot need
//! nothing of their own. Nothing is saved but its dead: a world that is loaded
//! again on the same day looks for a way anew.

use super::herd_way::{by_field, crowded, field, off_pockets, Country, Passing, STRIDE_M};
use super::population::Worker;
use super::spawner::Prepared;
use super::{Host, Pos};
use crate::encounters::{Camp, CampMob, Patrol};
use engine::parallel::Job;
use solvane_areas::life::great::{Drawn, Sight};
use solvane_areas::life::{open_walk, LifeData, LifeLand};
use solvane_areas::overland_cells::OverlandGuidelines;
use solvane_areas::places::out_at;
use solvane_areas::world::Place;
use solvane_base::flat;
use solvane_base::rng::name_hash;
use solvane_rules::happenings::Way;
use solvane_rules::rng::Rng;
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The draw of a world. (A world has no seed of its own yet: the land is the same for all.)
const SEED: u64 = 0x64EA_7BEA;
/// How long to wait before looking again when no way was found (world clock).
const RETRY_S: f64 = 20.0;
/// How near it passes whom it comes by (m), and how far from everybody it sets
/// out: a share of the shortest way it may have here (330 m of 900).
const PASSES_M: [f32; 2] = [60.0, 170.0];
const STARTS_AT: f32 = 0.3667;
/// It crosses a road, and does not follow one: what a step beside one costs.
const ON_ROAD: f32 = 5.0;
const BY_ROAD_M: f32 = 14.0;
/// It goes round a wood unless there is no other way.
const IN_WOOD: f32 = 5.0;
/// So far from the last houses of a settlement (m). Right outside a start town it is farther ([`way`]).
const TOWN_GAP_M: f32 = 100.0;
/// Never nearer than the first of these to a camp or a pocket, and gladly past the second (m).
const CAMP_GAP_M: [f32; 2] = [12.0, 40.0];
const POCKET_GAP_M: [f32; 2] = [8.0, 30.0];
/// It stops now and then to look round (s).
const PAUSE_S: [f32; 2] = [3.0, 9.0];
/// What was killed of it stays dead longer than it is on its way (s).
pub(super) const DEAD_S: f32 = 7200.0;

impl Host {
    /// Camp `c` sets out: it walks its way once, and on while it sleeps.
    fn sets_out(&mut self, c: usize) {
        if let Some(p) = self.patrols.get_mut(&c) {
            (p.once, p.walks_unseen) = (true, true);
        }
    }

    /// It is at the end of its way, or nobody of it is left.
    fn has_crossed(&self, c: usize) -> bool {
        let Some(p) = self.patrols.get(&c) else { return true };
        let last = p.to + 1 == p.route.len() && p.pause_until.is_infinite();
        let fallen = !p.file.is_empty() && p.file.iter().all(|(u, _)| !self.fight.unit(*u).alive());
        last || fallen
    }

    /// Its time is over: it goes as soon as nobody is close.
    pub(super) fn never_again(&mut self, c: usize) {
        self.camps[c].window = Some([f32::MAX, 0.0, 0.0]);
    }
}

/// Draws and sends them. The host's alone, beside the streamed camps.
pub(super) struct Planner {
    guide: Arc<OverlandGuidelines>,
    land: Arc<dyn LifeLand + Send + Sync>,
    worker: Arc<Worker>,
    job: Option<(Asked, Job<Option<Prepared>>)>,
    /// By region: the camp that is on its way there.
    under_way: BTreeMap<usize, usize>,
    /// By region: the last day that has had its own.
    had: BTreeMap<usize, u64>,
    again_s: f64,
    called: bool,
    /// The last look found no way.
    nowhere: bool,
}

#[derive(Clone, Copy)]
struct Asked {
    region: usize,
    day: u64,
}

impl Planner {
    pub fn new(guide: Arc<OverlandGuidelines>, land: Arc<dyn LifeLand + Send + Sync>, worker: Arc<Worker>) -> Self {
        let (under_way, had) = Default::default();
        Self { guide, land, worker, job: None, under_way, had, again_s: 0.0, called: false, nowhere: false }
    }

    /// The next thing of the region somebody is in, whatever the day has (the
    /// cheat menu, tests). `false`: nobody is in a region that has any.
    pub fn call(&mut self, players: &[Pos]) -> bool {
        let life = self.guide.life();
        let any = players.iter().any(|&[x, _, z]| great_of(life, &self.worker, self.region(x, z)).is_some());
        (self.called, self.again_s) = (any, 0.0);
        any
    }

    /// `true` once after a look that found no way.
    pub fn take_nowhere(&mut self) -> bool {
        std::mem::take(&mut self.nowhere)
    }

    /// Who is on their way: camps.
    pub fn under_way(&self) -> impl Iterator<Item = usize> + '_ {
        self.under_way.values().copied()
    }

    /// Whether something big could walk at `at`, for a map of a region's room.
    pub fn ground(&self, host: &Host, at: [f32; 2]) -> Result<(), Shut> {
        let camps = camps_of(host);
        let country = Country { continent: &self.worker.continent, land: self.land.as_ref(), camps: &camps, events: &self.worker.rules.events };
        toll(&country, at).map(|_| ())
    }

    fn region(&self, x: f32, z: f32) -> usize {
        self.worker.continent.region_index(x, z)
    }

    /// Once a frame.
    pub fn sync(&mut self, host: &mut Host, players: &[Pos]) -> Result<(), String> {
        self.under_way.retain(|_, &mut c| {
            if host.has_crossed(c) {
                host.never_again(c);
            }
            host.camps[c].window.is_none() || !host.evict_sleepy_camp(c)
        });
        if let Some((asked, found)) = self.job.as_ref().and_then(|(asked, job)| Some((*asked, job.poll()?))) {
            self.job = None;
            let found = found.map_err(|e| e.to_string())?;
            self.nowhere = found.is_none();
            if let Some(camp) = found {
                let c = host.install_camp(camp);
                host.sets_out(c);
                self.under_way.insert(asked.region, c);
                self.had.insert(asked.region, asked.day);
                self.called = false;
            }
        }
        let clock = host.clock_s();
        if self.job.is_some() || players.is_empty() || clock < self.again_s {
            return Ok(());
        }
        let regions: BTreeMap<usize, Pos> = players.iter().map(|&p| (self.region(p[0], p[2]), p)).collect();
        let day = host.rules.world.time_of(clock).0;
        for (region, at) in regions.into_iter().filter(|(r, _)| !self.under_way.contains_key(r)) {
            let Some(sight) = self.due(host, region, at, day) else { continue };
            let sight = sight.clone();
            self.again_s = clock + RETRY_S;
            self.look(host, Asked { region, day }, sight, players)?;
            break;
        }
        Ok(())
    }

    /// What is to come through a region now, if anything is: somebody is in it `at` this place.
    fn due(&self, host: &Host, region: usize, at: Pos, day: u64) -> Option<&Sight> {
        let great = great_of(self.guide.life(), &self.worker, region)?;
        let id = &self.worker.continent.map.regions[region].id;
        if self.called {
            return (day..).find_map(|d| great.of_day(SEED, id, d)).map(|d| d.sight);
        }
        let Drawn { sight, hour, .. } = great.of_day(SEED, id, day)?;
        let from = host.rules.world.world_s_at(day, f64::from(hour));
        let now = host.clock_s() >= from && out_at(&sight.times, host.hour(), host.sky_at(at));
        (now && self.had.get(&region) != Some(&day)).then_some(sight)
    }

    fn look(&mut self, host: &Host, asked: Asked, sight: Sight, players: &[Pos]) -> Result<(), String> {
        let (guide, land, worker) = (self.guide.clone(), self.land.clone(), self.worker.clone());
        let camps = camps_of(host);
        let near = |&&[x, _, z]: &&Pos| self.region(x, z) == asked.region;
        let (players, theirs): (Vec<Pos>, Vec<Pos>) = (players.to_vec(), players.iter().filter(near).copied().collect());
        let seed = name_hash(SEED ^ asked.day, &sight.id);
        let way_m = great_of(guide.life(), &worker, asked.region).ok_or("no such region")?.way_m;
        // Every look tries other headings.
        let mut rng = Rng::new(seed ^ host.clock_s().to_bits());
        let mut work = move || {
            let country = Country { continent: &worker.continent, land: land.as_ref(), camps: &camps, events: &worker.rules.events };
            let Some(way) = way(&country, guide.life(), (asked.region, way_m), &theirs, &players, &mut rng) else { return Ok(None) };
            let level = guide.field().at(&worker.continent, way[0]).round().max(1.0) as u32;
            let id = format!("great/{}/{}", worker.continent.map.regions[asked.region].id, asked.day);
            worker.prepare(party(worker.rules, id, &sight, way, level, &mut rng)?).map(Some)
        };
        let job = Job::start("something big", move || {
            work().unwrap_or_else(|e: String| {
                crate::gnote!("great: {e}");
                None
            })
        });
        self.job = Some((asked, job.map_err(|e| e.to_string())?));
        Ok(())
    }
}

/// Where somebody has a camp in the open.
fn camps_of(host: &Host) -> Vec<[f32; 2]> {
    host.camps.iter().filter(|c| c.y.is_none() && !c.mobs.is_empty()).map(|c| c.at).collect()
}

fn great_of<'a>(life: &'a LifeData, worker: &Worker, region: usize) -> Option<&'a solvane_areas::life::great::Great> {
    life.regions.get(&worker.continent.map.regions[region].id)?.great.as_ref()
}

/// Its way past one of `theirs`, who are in the region, and far from all `players` where it sets
/// out. It keeps to the region, and off the ground right outside a start town.
fn way(country: &Country, life: &LifeData, (region, way_m): (usize, [f32; 2]), theirs: &[Pos], players: &[Pos], rng: &mut Rng) -> Option<Vec<[f32; 2]>> {
    let c = country.continent;
    let mild: Vec<([f32; 2], f32)> = (c.map.places.iter())
        .filter(|p| life.starters.towns.contains_key(&p.id))
        .map(|p| (p.at, p.footprint_m.unwrap_or(0.0) + life.starters.inner_m + life.starters.bands[0].to_m))
        .collect();
    let wild = |p: [f32; 2]| c.region_index(p[0], p[1]) == region && mild.iter().all(|&(at, r)| flat::dist(at, p) > r);
    let toll = |p: [f32; 2]| if wild(p) { toll(country, p).unwrap_or(f32::INFINITY) } else { f32::INFINITY };
    let off_fields = |line: &Way| (0..=(line.long() / STRIDE_M) as usize).all(|s| !field(c, line.at(s as f32 * STRIDE_M)));
    let passing = Passing { way_m, passes_m: PASSES_M, strung_m: 0.0, starts_m: way_m[0] * STARTS_AT, open_to: &wild, toll: &toll, clear: &off_fields };
    country.passing(theirs, players, rng, &passing)
}

/// What it costs something big to walk over `p`, or what shuts the ground there. It is no herd: it
/// goes through a wood where it must, and closer by the camps.
fn toll(country: &Country, p: [f32; 2]) -> Result<f32, Shut> {
    let c = country.continent;
    let [x, z] = p;
    let by_town = |s: &&Place| s.kind == "settlement" && flat::dist(s.at, p) < s.footprint_m.unwrap_or(0.0) + TOWN_GAP_M;
    if by_field(c, p) || c.map.places.iter().any(|s| by_town(&s)) {
        return Err(Shut::Worked);
    }
    if !country.events.allowed(x, z) {
        return Err(Shut::Kept);
    }
    let road = c.road_at(x, z);
    let cover = match country.land.habitat(x, z) {
        Some("meadow") => 0.0,
        Some("wood_edge") => 2.0,
        Some("wood") => IN_WOOD,
        _ if road.is_some_and(|r| r.distance < r.width_m + 4.0) => 0.5,
        _ => return Err(Shut::Rough),
    };
    if c.rock_at(x, z).is_some() || !open_walk(c, p, None) {
        return Err(Shut::Rough);
    }
    let camp = country.camps.iter().map(|&q| flat::dist(p, q)).fold(f32::INFINITY, f32::min);
    let (by_camp, by_pocket) = (crowded(camp, CAMP_GAP_M), crowded(off_pockets(c, p), POCKET_GAP_M));
    if by_camp.is_infinite() {
        return Err(Shut::Camp);
    }
    if by_pocket.is_infinite() {
        return Err(Shut::Place);
    }
    let by_road = road.is_some_and(|r| r.distance < r.width_m * 0.5 + BY_ROAD_M);
    Ok(cover + c.slope(x, z) * 5.0 + by_camp + by_pocket + if by_road { ON_ROAD } else { 0.0 })
}

/// What shuts the ground to something big.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shut {
    /// Right outside a settlement, or a field.
    Worked,
    /// Kept clear by hand (`events.json` `clear`).
    Kept,
    /// Water, rock, a slope too steep.
    Rough,
    Camp,
    /// A pocket: a place somebody made.
    Place,
}

/// Those who come: one alone, or a band two and two behind their first.
fn party(rules: &Rules, id: String, sight: &Sight, way: Vec<[f32; 2]>, level: u32, rng: &mut Rng) -> Result<Camp, String> {
    let at = way[0];
    let known = |who: &String| match rules.boss(who) {
        Ok(b) => Ok((b.name.clone(), b.level)),
        Err(_) => rules.creature(who).map(|c| (c.name.clone(), level.clamp(c.levels[0], c.levels[1]))).map_err(|e| e.to_string()),
    };
    let (name, first) = known(&sight.who[0])?;
    let mut camp = Camp::post(id, name, at, sight.who[0].clone(), first);
    for (i, who) in sight.who.iter().enumerate().skip(1) {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let behind = sight.apart_m * (i as f32 * 0.5 + rng.range([-0.2, 0.2]));
        let at = [side * sight.apart_m * rng.range([0.4, 0.8]), behind];
        camp.mobs.push(CampMob { creature: who.clone(), level: known(who)?.1, at, ..camp.mobs[0].clone() });
    }
    let route = way.iter().map(|p| [p[0] - at[0], p[1] - at[1]]).collect();
    camp.patrol = Some(Patrol { route, pause_s: PAUSE_S, floors: None });
    camp.crosses = true;
    Ok(camp)
}

#[cfg(test)]
#[path = "host_great/tests.rs"]
mod tests;
