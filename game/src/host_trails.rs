//! The trails of the open land as the host runs them (`areas/src/life/trails.rs`
//! says who made one and works out its hours and its way; docs/overland/trails.md).
//!
//! Which trail lies there now, and who can see it, follows from the clock and
//! the character, so host and guests work it out alike and nothing of it is sent.
//! What is buried at an end is a cache like any other: who has dug it up is in
//! the world's opened fixtures. A beast or a lair at an end is there while its
//! trail is, and only the host brings it ([`Ends`]).
use super::mechanisms::Mechanism;
use super::population::Worker;
use super::spawner::Prepared;
use super::{Host, PlayerId, Pos};
use crate::encounters::Camp;
use crate::life_camps::camp_from_planned;
use engine::parallel::Job;
use solvane_areas::continent::Continent;
use solvane_areas::life::land_level;
use solvane_areas::life::trails::{Lead, Print, Round, Trail, TrailCunning, TrailRules, TrailStep};
use solvane_areas::noise::hash3;
use solvane_areas::overland_cells::OverlandGuidelines;
use solvane_base::flat;
use solvane_rules::inventory::Thing;
use solvane_rules::save::DoorStand;
use solvane_rules::{LootSource, Rules};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Camps at the ends of trails are named so, and stay dead across a save.
pub(super) const CAMP_PREFIX: &str = "trail/";
/// What a trail leads to is brought when somebody is this near, and is gone
/// for good beyond the second (m).
const NEAR_M: f32 = 420.0;
const FAR_M: f32 = 600.0;
/// Nobody appears so near to a player (m).
const TOO_NEAR_M: f32 = 60.0;
/// Nobody this near (m) sees something buried again.
const UNSEEN_M: f32 = 150.0;
/// A camp whose window opens so seldom (s), and then for no time, is out no more.
const ONCE_S: f32 = 1.0e7;

/// A trail and what the game knows of it.
#[derive(Debug)]
pub struct KnownTrail {
    pub region: String,
    pub trail: Trail,
    /// The level of the land at its first end.
    pub level: u32,
    /// The cunning it takes to see it.
    pub asks: f32,
    /// Its maker's tags, for the gifts of trackers.
    tags: Vec<String>,
    /// Whose tracks these are, as the reader says it ("Tracks of smugglers").
    pub title: String,
    /// Its ends, on the ground.
    pub ends: Vec<Pos>,
}

impl KnownTrail {
    /// Its end's name among the world's fixtures.
    pub fn buried_id(&self, end: usize) -> String {
        format!("buried/{}/{}/{end}", self.region, self.trail.id)
    }

    fn camp_id(&self, n: u64) -> String {
        format!("{CAMP_PREFIX}{}/{}/{n}", self.region, self.trail.id)
    }
}

/// All trails of the land, the same on every seat.
#[derive(Debug, Default)]
pub struct TrailBook {
    pub seed: u64,
    pub rules: TrailRules,
    pub trails: Vec<KnownTrail>,
}

impl TrailBook {
    pub fn new(guide: &OverlandGuidelines, c: &Continent, rules: &Rules) -> Result<Self, String> {
        let steps = &rules.perception.tracks;
        let trails = guide.life().all_trails().map(|(region, trail)| {
            let level = land_level(guide.field(), c, trail.to[0]);
            let share = |step| match step {
                TrailStep::Easy => steps.easy,
                TrailStep::Sharp => steps.sharp,
                TrailStep::Rare => steps.rare,
            };
            let asks = match trail.cunning {
                TrailCunning::Step(step) => rules.trail_asks(share(step), level),
                TrailCunning::Number(n) => n,
            };
            let (title, tags) = maker(trail, rules)?;
            let ends = trail.to.iter().map(|&[x, z]| [x, c.drawn_height(x, z), z]).collect();
            Ok(KnownTrail { region: region.into(), trail: trail.clone(), level, asks, tags, title, ends })
        });
        let trails = trails.collect::<Result<_, String>>()?;
        Ok(Self { seed: c.map.seed, rules: guide.life().trails.clone(), trails })
    }
}

/// Whose tracks they are, in the reader's words, and the maker's tags.
fn maker(trail: &Trail, rules: &Rules) -> Result<(String, Vec<String>), String> {
    let e = |e: solvane_rules::LoadError| e.to_string();
    let tags = |family: &str| rules.mobs.families.iter().find(|f| f.id == family).map(|f| f.tags.clone()).unwrap_or_default();
    let (name, tags) = match (rules.creature(&trail.maker), rules.boss(&trail.maker)) {
        (Ok(c), _) => (format!("{} tracks", c.name), tags(&c.family)),
        (_, Ok(b)) => (format!("Tracks of {}", b.name), tags(&b.family)),
        _ if trail.maker == "people" => (String::new(), vec!["humanoid".into()]),
        (Err(why), _) => return Err(e(why)),
    };
    let title = trail.who.as_ref().map_or(name, |who| format!("Tracks of {who}"));
    Ok((title, tags))
}

/// What a print tells whoever can read it.
pub fn reading(known: &KnownTrail, round: &Round, yaw_deg: f32) -> String {
    let many = match round.count {
        1 => "One, alone".to_owned(),
        2 => "Two of them".into(),
        3 => "Three of them".into(),
        4 => "Four of them".into(),
        _ => "A whole band".into(),
    };
    let dragged = if known.trail.prints.contains(&Print::Drag) { ", dragging something heavy" } else { "" };
    let old = match round.age {
        a if a < 0.2 => "Quite fresh",
        a if a < 0.55 => "A few hours old",
        a if a < 0.85 => "Half a day old",
        _ => "Almost gone",
    };
    format!("{}. {many}{dragged}, heading {}. {old}.", known.title, crate::pockets::cardinal_name(yaw_deg))
}

/// Which filling of a trail's buried things it is, by the trail's place in the book, and what
/// waits to be filled until nobody is near.
#[derive(Debug, Default)]
pub(super) struct Stores {
    nth: BTreeMap<usize, u64>,
    due: BTreeMap<String, Pos>,
}

impl Host {
    /// Make the land's trails known, and lay what is buried at their ends. On
    /// every seat, before a save or the host's state is put on it.
    pub fn know_trails(&mut self, book: TrailBook) -> Result<(), String> {
        for known in &book.trails {
            let Lead::Buried(what) = &known.trail.leads else { continue };
            for (end, at) in known.ends.iter().enumerate() {
                let id = known.buried_id(end);
                let goods = self.buried_goods(&id, known, *at, (&book, 0))?;
                self.install_mechanism(Mechanism::find(&id, *at, format!("Dig up {what}"), goods))?;
            }
        }
        self.trails = Arc::new(book);
        Ok(())
    }

    /// The harder a trail is to see, the more lies at its end.
    fn buried_goods(&self, id: &str, known: &KnownTrail, [x, _, z]: Pos, (book, n): (&TrailBook, u64)) -> Result<Vec<Thing>, String> {
        let map = self.world_map.as_ref().ok_or("trails need the map of the world")?;
        let region = map.region_continent(map.region_at([x, z]));
        let rare = known.asks >= self.rules.trail_asks(self.rules.perception.tracks.rare, known.level);
        let source = LootSource::Treasure { level: known.level, region, great: false };
        (0..if rare { 2 } else { 1 })
            .map(|piece| {
                let seed = hash3(book.seed ^ piece ^ (n << 8), x as i64, z as i64);
                let item = self.rules.loot(&source, seed).and_then(|d| d.one()).map_err(|e| format!("{id}: {e}"))?;
                Ok(Thing::Gear(Box::new(item)))
            })
            .collect()
    }

    /// Something new is buried where a trail's `fills_h` says so. What it is follows from the
    /// clock, on every seat alike; only the host fills what was dug up, once nobody is near.
    pub(super) fn stores_fill(&mut self) {
        let book = self.trails.clone();
        let hour_s = f64::from(self.rules.world.clock.day_s) / 24.0;
        for (i, known) in book.trails.iter().enumerate() {
            let Some(every_h) = known.trail.fills_h else { continue };
            let n = (self.clock_s / (every_h * hour_s)) as u64;
            let was = self.stores.nth.insert(i, n);
            if was == Some(n) {
                continue;
            }
            for (end, &at) in known.ends.iter().enumerate() {
                let id = known.buried_id(end);
                let goods = self.buried_goods(&id, known, at, (&book, n)).expect("the first time it was the same kind of loot");
                self.fill_cache(&id, goods);
                // (Not at the start of a session: then its time is still to come.)
                if was.is_some() && !self.mirror {
                    self.stores.due.insert(id, at);
                }
            }
        }
        if self.stores.due.is_empty() {
            return;
        }
        let feet: Vec<Pos> = self.players.values().map(|p| p.feet).collect();
        let (due, wait): (BTreeMap<_, _>, BTreeMap<_, _>) = std::mem::take(&mut self.stores.due).into_iter()
            .partition(|(_, at)| feet.iter().all(|f| flat::dist(*f, *at) > UNSEEN_M));
        self.stores.due = wait;
        for id in due.keys() {
            for mark in self.cache_marks(id) {
                self.set_stand(&mark, DoorStand::Shut);
            }
        }
    }

    pub fn trails(&self) -> &Arc<TrailBook> {
        &self.trails
    }

    /// The trail as it lies on the land now, if it does. One that leads to
    /// something buried passes over what was dug up, and is no more when all was.
    pub fn trail_now(&self, known: &KnownTrail) -> Option<Round> {
        let day_s = f64::from(self.rules.world.clock.day_s);
        let mut round = known.trail.round(&self.trails.rules, self.trails.seed, self.clock_s, day_s)?;
        if let Lead::Buried(_) = known.trail.leads {
            let all = known.ends.len();
            round.end = (0..all).map(|i| (round.end + i) % all).find(|&end| !self.dug_up(known, end))?;
        }
        Some(round)
    }

    /// Whether what was buried at this end has been taken.
    pub fn dug_up(&self, known: &KnownTrail, end: usize) -> bool {
        self.mechanism_open(&known.buried_id(end))
    }

    /// Whether `who` has the cunning for this trail. Each sees for themselves,
    /// in a group too. A light is there for everybody.
    pub fn sees_trail(&self, who: PlayerId, known: &KnownTrail) -> bool {
        if known.trail.light.is_some() {
            return true;
        }
        let (Some(p), Some(cunning)) = (self.players.get(&who), self.cunning(who)) else { return false };
        let brings = self.rules.tracker(&p.kit.class, &p.kit.race, p.kit.level, cunning, &known.tags);
        brings.expect("a player's class and people are in the rules") >= known.asks
    }
}

/// Brings who waits at the ends of trails, near players, and takes them away
/// when their trail is gone. The host's alone, beside the streamed camps.
pub(super) struct Ends {
    guide: Arc<OverlandGuidelines>,
    worker: Arc<Worker>,
    /// By the camp's id; `None` while a thread makes it, or where none could be made.
    there: BTreeMap<String, Option<usize>>,
    job: Option<(String, Job<Option<Prepared>>)>,
    leaving: Vec<usize>,
}

impl Ends {
    pub fn new(guide: Arc<OverlandGuidelines>, worker: Arc<Worker>) -> Self {
        Self { guide, worker, there: BTreeMap::new(), job: None, leaving: vec![] }
    }

    /// Once a frame.
    pub fn sync(&mut self, host: &mut Host, players: &[Pos]) -> Result<(), String> {
        self.leaving.retain(|&c| !host.evict_sleepy_camp(c));
        if let Some(made) = self.job.as_ref().and_then(|(_, job)| job.poll()) {
            let (id, _) = self.job.take().expect("just polled");
            if let Some(camp) = made.map_err(|e| e.to_string())? {
                self.there.insert(id, Some(host.install_camp(camp)));
            }
        }
        let book = host.trails.clone();
        let near = |at: Pos| players.iter().map(|&p| flat::dist(p, at)).fold(f32::INFINITY, f32::min);
        let mut wanted = vec![];
        for known in &book.trails {
            if matches!(known.trail.leads, Lead::Buried(_) | Lead::Place(_)) {
                continue;
            }
            let Some(round) = host.trail_now(known) else { continue };
            let (id, far) = (known.camp_id(round.n), near(known.ends[round.end]));
            if far > FAR_M {
                continue;
            }
            if !self.there.contains_key(&id) && self.job.is_none() && (TOO_NEAR_M..NEAR_M).contains(&far) {
                self.there.insert(id.clone(), None);
                self.job = Some((id.clone(), self.make(host, known, round, id.clone())?));
            }
            wanted.push(id);
        }
        // (One that is still being made goes when it is there.)
        let making = self.job.as_ref().map(|(id, _)| id.as_str());
        let leaving = &mut self.leaving;
        self.there.retain(|id, camp| {
            let stays = wanted.contains(id) || making == Some(id);
            if let (false, Some(c)) = (stays, *camp) {
                // Its hours are over: it goes when nobody is about to see it.
                host.camps[c].window = Some([ONCE_S, 0.0, 0.0]);
                leaving.push(c);
            }
            stays
        });
        Ok(())
    }

    fn make(&self, host: &Host, known: &KnownTrail, round: Round, id: String) -> Result<Job<Option<Prepared>>, String> {
        let (guide, worker) = (self.guide.clone(), self.worker.clone());
        let [x, _, z] = known.ends[round.end];
        let (leads, seed) = (known.trail.leads.clone(), hash3(host.trails.seed, x as i64 ^ round.n as i64, z as i64));
        let work = move || -> Result<Prepared, String> {
            let mut camp = match &leads {
                Lead::Named(beast) => {
                    let b = worker.rules.boss(beast).map_err(|e| e.to_string())?;
                    Camp::post(id.clone(), b.name.clone(), [x, z], beast.clone(), b.level)
                }
                Lead::Lair(recipe) => {
                    let levels = |id: &str| worker.rules.creature(id).ok().map(|c| c.levels);
                    let planned = guide.life().lair(&worker.continent, guide.field(), &levels, recipe, [x, z], seed);
                    let planned = planned.ok_or_else(|| format!("{recipe} does not fit the land at {x}, {z}"))?;
                    camp_from_planned(planned, &worker.continent, guide.life(), guide.field(), worker.rules)?
                }
                Lead::Buried(_) | Lead::Place(_) => return Err("nobody waits there".into()),
            };
            camp.id = id.clone();
            worker.prepare(camp)
        };
        Job::start("a trail's end", move || {
            work().map_err(|e| crate::gnote!("trails: {e}")).ok()
        })
        .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
#[path = "host_trails_tests.rs"]
mod tests;
