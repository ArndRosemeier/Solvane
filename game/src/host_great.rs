//! Something big, now and then (`great` in a region file,
//! [`solvane_areas::life::great`]). When a day of the region somebody is in has
//! something, a worker looks for its way past them: from one side of the wild
//! to another, off the farms, the towns and everything of a place. It walks
//! that way once, whether anybody is near or not, and is gone.
//!
//! What flies over goes a straight way high in the air instead (host_overflight.rs has what it
//! does up there). Its way leads so that its shadow passes over somebody first.
//!
//! Two that fight, and what comes up out of the ground: host_great/meets.rs.
//!
//! It is an ordinary camp on the move, so guests, fights and loot need
//! nothing of their own. Nothing is saved but its dead: a world that is loaded
//! again on the same day looks for a way anew.

use super::herd_way::{by_field, crowded, field, off_pockets, Country, Passing, SEEN_M, STRIDE_M};
use super::population::Worker;
use super::spawner::Prepared;
use super::{Host, Pos};
use crate::encounters::{Camp, CampMob, Patrol};
use crate::intent::PlayerId;
use engine::parallel::Job;
use engine::prelude::{PhysicalSky, Vec3};
use solvane_areas::life::great::{Drawn, Round, Sight, What};
use solvane_areas::continent::Continent;
use solvane_areas::life::{open_walk, LifeData, LifeLand};
use solvane_areas::overland_cells::OverlandGuidelines;
use solvane_areas::places::out_at;
use solvane_areas::world::Place;
use solvane_base::flat::{self, Frame};
use solvane_base::rng::name_hash;
use solvane_rules::happenings::Way;
use solvane_rules::rng::Rng;
use solvane_rules::Rules;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[path = "host_great/meets.rs"]
mod meets;

/// Its camp's id begins so; then come the region and the day.
pub(super) const CAMP_PREFIX: &str = "great/";
/// The id of the other side in a fight ends so.
const FOES: &str = "/foes";

/// The draw of a world. (A world has no seed of its own yet: the land is the same for all.)
const SEED: u64 = 0x64EA_7BEA;
/// How long to wait before looking again when no way was found (world clock).
const RETRY_S: f64 = 20.0;
/// How long its way is, how near it passes whom it comes by, and how far from
/// everybody it sets out (m).
const WAY_M: [f32; 2] = [900.0, 1500.0];
const PASSES_M: [f32; 2] = [60.0, 170.0];
/// Two that fight do so nearer by, and never farther off than the second (m).
const FIGHTS_M: [f32; 2] = [45.0, 95.0];
const FIGHTS_WITHIN_M: f32 = 150.0;
const STARTS_M: f32 = 330.0;
/// In rough land no way is that long: then a shorter one, that begins nearer, but still out of sight.
const ROUGH_WAY_M: [f32; 2] = [560.0, 900.0];
const ROUGH_STARTS_M: f32 = 265.0;
const ROUGH_LOOKS: usize = 3;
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
/// How high over the ground something flies, how long its way is, how far to the side its shadow
/// passes somebody, and how far from everybody it sets out (m).
const HIGH_M: f32 = 45.0;
const FLIES_M: f32 = 1700.0;
const SHADOW_BY_M: f32 = 20.0;
const FLIES_FROM_M: [f32; 2] = [650.0, 850.0];
/// Its height is set at so many metres of its way, looks as far round for high ground, and
/// changes no faster than this (rise per metre).
const LEG_M: f32 = 40.0;
const RISES: f32 = 0.4;
/// A low sun throws the shadow far to the side: no farther counts (m).
const SHADOW_OFF_M: f32 = 80.0;
/// So far from the last houses of a settlement it flies (m).
const TOWN_FLIES_M: f32 = 90.0;
const FLY_TRIES: usize = 80;
/// Whoever stands so far below the land's own height is in a cave (m).
const UNDER_M: f32 = 2.5;
/// One in the air is seen from afar: it is awake while somebody is within the first of these, and
/// sleeps again past the second (m).
const AIR_SEEN_M: [f32; 2] = [750.0, 850.0];
/// How often to look who is under cover from it (s).
const COVER_S: f32 = 0.25;
/// What was killed of it stays dead longer than it is on its way (s).
pub(super) const DEAD_S: f32 = 7200.0;

impl Host {
    /// Camp `c` sets out: it walks its way once, and on while it sleeps.
    pub(super) fn sets_out(&mut self, c: usize) {
        if let Some(p) = self.patrols.get_mut(&c) {
            (p.once, p.walks_unseen) = (true, true);
            let flies = &self.camps[c].flies;
            if !flies.is_empty() {
                p.walk_mps = super::overflight::CRUISE_MPS;
                p.route.iter_mut().zip(flies).for_each(|(at, y)| at[1] = *y);
                p.at[1] = p.route[0][1];
            }
        }
    }

    /// It is at the end of its way, or nobody of it is left.
    fn has_crossed(&self, c: usize) -> bool {
        let Some(p) = self.patrols.get(&c) else { return true };
        let last = p.to + 1 == p.route.len() && p.pause_until.is_infinite();
        let fallen = !p.file.is_empty() && p.file.iter().all(|(u, _)| !self.fight.unit(*u).alive());
        last || fallen
    }

    /// Whether somebody of camp `id`, or of whom it fights, lies dead.
    fn has_dead(&self, id: &str) -> bool {
        self.dead_timers.keys().chain(self.cold_dead.keys()).any(|(camp, _)| camp.strip_prefix(id).is_some_and(|rest| rest.is_empty() || rest == FOES))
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
    job: Option<(Asked, Job<Vec<Prepared>>)>,
    /// It is on its way up through the ground.
    rising: Option<meets::Rising>,
    /// By region: the camps that are on their way there.
    under_way: BTreeMap<usize, Vec<usize>>,
    /// By region: the last day that has had its own.
    had: BTreeMap<usize, u64>,
    again_s: f64,
    /// The one somebody asked for (its id), and how many were asked for so far.
    called: Option<String>,
    calls: usize,
    /// The last look found no way.
    nowhere: bool,
    cover_again_s: f32,
}

#[derive(Clone, Copy)]
struct Asked {
    region: usize,
    day: u64,
    what: What,
}

impl Planner {
    pub fn new(guide: Arc<OverlandGuidelines>, land: Arc<dyn LifeLand + Send + Sync>, worker: Arc<Worker>) -> Self {
        let (under_way, had) = Default::default();
        Self { guide, land, worker, job: None, rising: None, under_way, had, again_s: 0.0, called: None, calls: 0, nowhere: false, cover_again_s: 0.0 }
    }

    /// Something of the region somebody is in, whatever the day has: `which`, or one after the
    /// other (the cheat menu, films, tests). Its id, or `None`: there is no such thing here.
    pub fn call(&mut self, players: &[Pos], which: Option<&str>) -> Option<String> {
        let life = self.guide.life();
        let this = &*self;
        let here = |&at: &Pos| {
            let all = great_of(life, &this.worker, this.region(at[0], at[2])).map_or(&[][..], |g| &g.may);
            all.iter().filter(move |s| this.comes_to(s, at) && which.is_none_or(|id| s.id == id))
        };
        let may: Vec<&String> = players.iter().flat_map(here).map(|s| &s.id).collect();
        let id = may.get(self.calls % may.len().max(1)).map(|id| (*id).clone());
        (self.called, self.again_s) = (id.clone(), 0.0);
        // What was looked for or on its way up is not wanted any more.
        (self.job, self.rising) = (None, None);
        self.calls += 1;
        id
    }

    /// Whether it may come to somebody `at` this place.
    fn comes_to(&self, sight: &Sight, at: Pos) -> bool {
        sight.round.as_ref().is_none_or(|r| self.near(r, at))
    }

    /// `true` once after a look that found no way.
    pub fn take_nowhere(&mut self) -> bool {
        std::mem::take(&mut self.nowhere)
    }

    /// Who is on their way: camps.
    pub fn under_way(&self) -> impl Iterator<Item = usize> + '_ {
        self.under_way.values().flatten().copied()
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
        self.under_way.retain(|_, all| {
            all.retain(|&c| on_its_way(host, c));
            !all.is_empty()
        });
        if let Some((asked, found)) = self.job.as_ref().and_then(|(asked, job)| Some((*asked, job.poll()?))) {
            self.job = None;
            let found = found.map_err(|e| e.to_string())?;
            self.nowhere = found.is_empty();
            if asked.what == What::ComesUp {
                let ground = |x: f32, z: f32| self.worker.continent.height(x, z);
                self.rising = meets::Rising::new(asked, found, ground, host.time_s());
            } else if !found.is_empty() {
                self.arrive(host, asked, found);
            }
        }
        if self.rising.as_mut().is_some_and(|r| r.is_up(host)) {
            if let Some(meets::Rising { asked, camps, .. }) = self.rising.take() {
                self.arrive(host, asked, camps).into_iter().for_each(|c| host.digs_out(c));
            }
        }
        self.over_heads(host);
        let clock = host.clock_s();
        if self.job.is_some() || self.rising.is_some() || players.is_empty() || clock < self.again_s {
            return Ok(());
        }
        let regions: BTreeMap<usize, Pos> = players.iter().map(|&p| (self.region(p[0], p[2]), p)).collect();
        let day = host.rules.world.time_of(clock).0;
        for (region, at) in regions.into_iter().filter(|(r, _)| !self.under_way.contains_key(r)) {
            let Some(sight) = self.due(host, region, at, day) else { continue };
            let sight = sight.clone();
            self.again_s = clock + RETRY_S;
            self.look(host, Asked { region, day, what: sight.what }, sight, players)?;
            break;
        }
        Ok(())
    }

    /// They set out: their camps.
    fn arrive(&mut self, host: &mut Host, asked: Asked, found: Vec<Prepared>) -> Vec<usize> {
        let all: Vec<usize> = found.into_iter().map(|camp| host.install_camp(camp)).collect();
        all.iter().for_each(|&c| host.sets_out(c));
        // At one pace, so that those who are to meet do so halfway.
        let pace = all.iter().filter_map(|c| host.patrols.get(c)).map(|p| p.walk_mps).fold(f32::INFINITY, f32::min);
        for c in &all {
            if let Some(p) = host.patrols.get_mut(c) {
                p.walk_mps = pace;
            }
        }
        self.under_way.insert(asked.region, all.clone());
        self.had.insert(asked.region, asked.day);
        self.called = None;
        all
    }

    /// Whatever flies is awake while it can be seen, and the host knows who is under cover from it.
    fn over_heads(&mut self, host: &mut Host) {
        let fly: Vec<usize> = self.under_way().filter(|&c| !host.camps[c].flies.is_empty()).collect();
        let now = host.time_s();
        if fly.is_empty() || now < self.cover_again_s {
            return;
        }
        self.cover_again_s = now + COVER_S;
        let players: Vec<(PlayerId, Pos)> = host.population_players().map(|(who, p)| (who, p.feet)).collect();
        for c in fly {
            let Some(at) = host.patrols.get(&c).map(|p| p.at) else { continue };
            let off = players.iter().map(|(_, p)| flat::dist(*p, at)).fold(f32::INFINITY, f32::min);
            if off < AIR_SEEN_M[0] && host.camps[c].window.is_none() {
                host.keep_awake(c);
            } else if off > AIR_SEEN_M[1] && !host.may_sleep(c) {
                host.let_camps_sleep([c]);
            }
        }
        let covered: BTreeSet<PlayerId> = players.iter().filter(|(_, at)| self.covered(*at)).map(|(who, _)| *who).collect();
        host.set_covered(covered);
    }

    /// Whether something in the air cannot see whoever stands `at`: the crowns of a wood, a roof, a
    /// town's houses or the land itself are over them.
    fn covered(&self, [x, y, z]: Pos) -> bool {
        let c = &self.worker.continent;
        let in_town = |p: &Place| p.kind == "settlement" && flat::dist(p.at, [x, z]) < p.footprint_m.unwrap_or(0.0) + TOWN_FLIES_M;
        y < c.height(x, z) - UNDER_M
            || c.rock_overhead(x, y, z)
            || self.land.habitat(x, z) == Some("wood")
            || c.map.places.iter().any(in_town)
    }

    /// What is to come through a region now, if anything is: somebody is in it `at` this place.
    fn due(&self, host: &Host, region: usize, at: Pos, day: u64) -> Option<&Sight> {
        let great = great_of(self.guide.life(), &self.worker, region)?;
        let id = &self.worker.continent.map.regions[region].id;
        if let Some(called) = &self.called {
            return great.may.iter().find(|s| s.id == *called && self.comes_to(s, at));
        }
        let Drawn { sight, hour, .. } = great.of_day(SEED, id, day)?;
        let from = host.rules.world.world_s_at(day, f64::from(hour));
        let now = host.clock_s() >= from && out_at(&sight.times, host.hour(), host.sky_at(at));
        // Somebody of it fell before the world was loaded.
        let fell = host.has_dead(&camp_id(id, day));
        (now && !fell && self.comes_to(sight, at) && self.had.get(&region) != Some(&day)).then_some(sight)
    }

    fn near(&self, round: &Round, at: Pos) -> bool {
        self.worker.continent.map.places.iter().any(|p| p.id == round.place && flat::dist(p.at, at) < round.m)
    }

    fn look(&mut self, host: &Host, asked: Asked, sight: Sight, players: &[Pos]) -> Result<(), String> {
        let (guide, land, worker) = (self.guide.clone(), self.land.clone(), self.worker.clone());
        let camps = camps_of(host);
        let near = |&&at: &&Pos| self.region(at[0], at[2]) == asked.region && self.comes_to(&sight, at);
        let (players, theirs): (Vec<Pos>, Vec<Pos>) = (players.to_vec(), players.iter().filter(near).copied().collect());
        let seed = name_hash(SEED ^ asked.day, &sight.id);
        // Every look tries other headings.
        let mut rng = Rng::new(seed ^ host.clock_s().to_bits());
        // One that was asked for is another than the day's own, dead or alive.
        let extra = self.called.as_ref().map_or(String::new(), |_| format!("/called{}", self.calls));
        let sun = PhysicalSky::at_hour(host.hour()).sun();
        let mut work = move || {
            let id = camp_id(&worker.continent.map.regions[asked.region].id, asked.day) + &extra;
            let camp = |id: String, who: &[String], way: Vec<[f32; 2]>| {
                let level = guide.field().at(&worker.continent, way[0]).round().max(1.0) as u32;
                party(worker.rules, id, (who, sight.apart_m), way, level, &mut Rng::new(seed))
            };
            if sight.what == What::FliesOver {
                let way = over(&worker.continent, guide.life(), &theirs, &players, sun, &mut rng);
                let Some((way, flies)) = way else { return Ok(vec![]) };
                return Ok(vec![worker.prepare(Camp { flies, ..camp(id, &sight.who, way)? })?]);
            }
            let country = Country { continent: &worker.continent, land: land.as_ref(), camps: &camps, events: &worker.rules.events };
            let Some(way) = way(&country, guide.life(), (asked.region, sight.what), &theirs, &players, &mut rng) else { return Ok(vec![]) };
            match sight.what {
                What::Fights => {
                    let there = meets::even(&way, &theirs);
                    let back = there.iter().rev().copied().collect();
                    let (mut one, mut other) = (camp(id.clone(), &sight.who, there)?, camp(format!("{id}{FOES}"), &sight.foes, back)?);
                    meets::against(&mut one, &mut other);
                    [one, other].into_iter().map(|c| worker.prepare(c)).collect()
                }
                What::Crosses | What::FliesOver | What::ComesUp => Ok(vec![worker.prepare(camp(id, &sight.who, way)?)?]),
            }
        };
        let job = Job::start("something big", move || {
            work().unwrap_or_else(|e: String| {
                crate::gnote!("great: {e}");
                vec![]
            })
        });
        self.job = Some((asked, job.map_err(|e| e.to_string())?));
        Ok(())
    }
}

fn camp_id(region: &str, day: u64) -> String {
    format!("{CAMP_PREFIX}{region}/{day}")
}

/// Whether camp `c` is still about. Its time is over at the end of its way, and then it goes as soon
/// as nobody is close.
fn on_its_way(host: &mut Host, c: usize) -> bool {
    if host.has_crossed(c) {
        host.never_again(c);
    }
    // One in the air was kept awake: now it may go like any other.
    if host.camps[c].window.is_some() && !host.may_sleep(c) {
        host.let_camps_sleep([c]);
    }
    host.camps[c].window.is_none() || !host.evict_sleepy_camp(c)
}

/// Where somebody has a camp in the open.
fn camps_of(host: &Host) -> Vec<[f32; 2]> {
    host.camps.iter().filter(|c| c.y.is_none() && !c.mobs.is_empty()).map(|c| c.at).collect()
}

fn great_of<'a>(life: &'a LifeData, worker: &Worker, region: usize) -> Option<&'a solvane_areas::life::great::Great> {
    life.regions.get(&worker.continent.map.regions[region].id)?.great.as_ref()
}

/// The ground right outside each start town: its middle and how far it reaches.
fn mild(c: &Continent, life: &LifeData) -> Vec<([f32; 2], f32)> {
    let starts = c.map.places.iter().filter(|p| life.starters.towns.contains_key(&p.id));
    starts.map(|p| (p.at, p.footprint_m.unwrap_or(0.0) + life.starters.inner_m + life.starters.bands[0].to_m)).collect()
}

/// A straight way through the air whose shadow passes over one of `theirs`, and how high it lies at
/// each of its points. It sets out far from all `players`, and keeps off the towns and the ground
/// right outside a start town.
fn over(c: &Continent, life: &LifeData, theirs: &[Pos], players: &[Pos], sun: Vec3, rng: &mut Rng) -> Option<(Vec<[f32; 2]>, Vec<f32>)> {
    let mut shut = mild(c, life);
    shut.extend((c.map.places.iter()).filter(|p| p.kind == "settlement").map(|p| (p.at, p.footprint_m.unwrap_or(0.0) + TOWN_FLIES_M)));
    // From its shadow on the ground to the body over it: toward the sun.
    let aside = if sun.y > 0.05 { (sun * (HIGH_M / sun.y)).with_y(0.0).clamp_length_max(SHADOW_OFF_M) } else { Vec3::ZERO };
    let legs = (FLIES_M / LEG_M) as usize;
    (0..FLY_TRIES).find_map(|_| {
        let p = theirs[(rng.next_u64() % theirs.len() as u64) as usize];
        let frame = Frame::new([p[0] + aside.x, p[2] + aside.z], rng.range([0.0, 360.0]));
        let (side, before) = (rng.range([-SHADOW_BY_M, SHADOW_BY_M]), rng.range(FLIES_FROM_M));
        let way: Vec<[f32; 2]> = (0..=legs).map(|i| frame.to_world([side, i as f32 * LEG_M - before])).collect();
        let far = players.iter().all(|q| flat::dist(*q, way[0]) > FLIES_FROM_M[0] * 0.7);
        let clear = way.iter().all(|p| shut.iter().all(|(at, r)| flat::dist(*at, *p) > *r));
        (far && clear).then(|| {
            let high = heights(&way, |x, z| c.height(x, z));
            (way, high)
        })
    })
}

/// How high a way through the air lies: well over all ground near it, up and down in long bows.
fn heights(way: &[[f32; 2]], ground: impl Fn(f32, f32) -> f32) -> Vec<f32> {
    let round = [[0.0, 0.0], [LEG_M, 0.0], [-LEG_M, 0.0], [0.0, LEG_M], [0.0, -LEG_M]].map(|d| d.map(|m| m * 0.5));
    let top = |p: &[f32; 2]| round.iter().map(|d| ground(p[0] + d[0], p[1] + d[1])).fold(0.0, f32::max) + HIGH_M;
    let mut high: Vec<f32> = way.iter().map(top).collect();
    for i in 1..high.len() {
        high[i] = high[i].max(high[i - 1] - LEG_M * RISES);
    }
    for i in (1..high.len()).rev() {
        high[i - 1] = high[i - 1].max(high[i] - LEG_M * RISES);
    }
    high
}

/// Its way past one of `theirs`, who are in the region, and far from all `players` where it sets
/// out (what comes up does so near them). It keeps to the region, and off the ground right outside a start town.
fn way(country: &Country, life: &LifeData, (region, what): (usize, What), theirs: &[Pos], players: &[Pos], rng: &mut Rng) -> Option<Vec<[f32; 2]>> {
    let c = country.continent;
    let mild = mild(c, life);
    let wild = |p: [f32; 2]| c.region_index(p[0], p[1]) == region && mild.iter().all(|&(at, r)| flat::dist(at, p) > r);
    let toll = |p: [f32; 2]| if wild(p) { toll(country, p).unwrap_or(f32::INFINITY) } else { f32::INFINITY };
    let off_fields = |line: &Way| (0..=(line.long() / STRIDE_M) as usize).all(|s| !field(c, line.at(s as f32 * STRIDE_M)));
    let (passes_m, seen_m) = if what == What::Fights { (FIGHTS_M, FIGHTS_WITHIN_M) } else { (PASSES_M, SEEN_M) };
    let passing = Passing { way_m: WAY_M, passes_m, seen_m, strung_m: 0.0, starts_m: STARTS_M, open_to: &wild, toll: &toll, clear: &off_fields };
    if what == What::ComesUp {
        return country.off_from(theirs, players, meets::UP_M, rng, &Passing { way_m: meets::GOES_ON_M, ..passing });
    }
    let long = country.passing(theirs, players, rng, &passing);
    let rough = Passing { way_m: ROUGH_WAY_M, starts_m: ROUGH_STARTS_M, ..passing };
    long.or_else(|| (0..ROUGH_LOOKS).find_map(|_| country.passing(theirs, players, rng, &rough)))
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

/// Those who come: one alone, or a band two and two behind their first, so far apart (m).
fn party(rules: &Rules, id: String, (who, apart_m): (&[String], f32), way: Vec<[f32; 2]>, level: u32, rng: &mut Rng) -> Result<Camp, String> {
    let at = way[0];
    let known = |who: &String| match rules.boss(who) {
        Ok(b) => Ok((b.name.clone(), b.level)),
        Err(_) => rules.creature(who).map(|c| (c.name.clone(), level.clamp(c.levels[0], c.levels[1]))).map_err(|e| e.to_string()),
    };
    let (name, first) = known(&who[0])?;
    let mut camp = Camp::post(id, name, at, who[0].clone(), first);
    for (i, who) in who.iter().enumerate().skip(1) {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let behind = apart_m * (i as f32 * 0.5 + rng.range([-0.2, 0.2]));
        let at = [side * apart_m * rng.range([0.4, 0.8]), behind];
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
