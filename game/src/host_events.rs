//! World events as the host runs them ([`solvane_rules::happenings`]): the
//! calendar says when one is due, a worker finds a place for it near a
//! player, and from then on it is state ([`EventsState`]) that is saved and
//! sent to guests. What a player sees and hears of it follows from that
//! state and the clock alone (`game/src/events/`), so it needs no message.
//!
//! Nothing here may disturb: an event comes down on open land with nobody's
//! camp, road, town or story near it, and goes when nobody is by.
use super::mechanisms::Mechanism;
use super::population::Worker;
use super::spawner::Prepared;
use super::{Host, Pos};
use crate::encounters::Camp;
use engine::parallel::Job;
use solvane_areas::continent::Continent;
use solvane_areas::life::{ground_ok, rules, LifeLand};
use solvane_areas::overland_cells::OverlandGuidelines;
use solvane_base::crater::Crater;
use solvane_base::flat;
use solvane_rules::happenings::{Due, EventsState, Happening, Kind};
use solvane_rules::inventory::{Goods, Thing};
use solvane_rules::rng::Rng;
use solvane_rules::LootSource;
use std::sync::Arc;

/// From a place being found to the star showing in the sky, so that guests
/// have heard of it by then.
const LEAD_S: f64 = 4.0;
/// How long to wait before looking again when no place was found.
const RETRY_S: f64 = 20.0;
/// An event whose time is over waits for whoever is still this near.
const STAY_M: f32 = 120.0;
/// Its guardian stands this many radii from the middle of a crater: beyond
/// the thrown-up earth, on ground the star left as it was.
const GUARD_RADII: f32 = 2.0;
/// How far from other camps, story places and older craters a star falls.
const CAMP_GAP_M: f32 = 70.0;
const POCKET_GAP_M: f32 = 40.0;
/// Places tried before giving up for now.
const TRIES: usize = 300;

impl Host {
    pub fn events(&self) -> &EventsState {
        &self.events
    }

    /// The event under way, if the star (or whatever it is) has arrived.
    pub fn event_arrived(&self) -> Option<&Happening> {
        let now = self.events.now.as_ref()?;
        let crater = now.crater(&self.rules.events.star)?;
        self.events.craters.contains(&crater).then_some(now)
    }

    /// Put back what a save or the host says about events.
    pub(super) fn restore_events(&mut self, events: &EventsState) {
        if let Some(old) = &self.events.now {
            if events.now.as_ref() != Some(old) {
                let id = old.id();
                self.remove_cache(&id);
            }
        }
        self.events.clone_from(events);
        if let Some(now) = &self.events.now {
            // Its dead stay dead until its camp is back.
            self.cold_ids.insert(now.id());
        }
        if let Err(e) = self.fill_star() {
            crate::gnote!("events: {e}");
        }
    }

    /// The opened fixtures a save keeps: what was taken from an event that is
    /// over opens nothing any more.
    pub(super) fn fixtures_to_keep(&self) -> Vec<String> {
        let now = self.events.now.as_ref().map(Happening::id);
        (self.opened_fixtures().iter())
            .filter(|id| {
                let event = id.split('#').next().unwrap_or(id);
                !event.starts_with(Kind::FallenStar.id()) || now.as_deref() == Some(event)
            })
            .cloned()
            .collect()
    }

    /// Lay the star's metal and its find in the crater, on every seat alike.
    fn fill_star(&mut self) -> Result<(), String> {
        let Some(now) = self.event_arrived().cloned() else {
            return Ok(());
        };
        let id = now.id();
        if self.has_fixture(&id) {
            return Ok(());
        }
        let star = &self.rules.events.star;
        let crater = now.crater(star).ok_or("no star")?;
        let [x, y, z] = now.at;
        let mut rng = Rng::new(now.seed() ^ 0x3E7A);
        let [few, many] = star.metal.pieces;
        let pieces = few + (rng.next_u64() % u64::from(many - few + 1)) as u32;
        let coin = f64::from(self.rules.loot.coin.at(now.level as f32).max(1.0));
        let metal = Thing::Goods(Goods {
            id: "star_metal".into(),
            name: star.metal.name.clone(),
            kind: "material".into(),
            value: (coin * star.metal.of_level_coin).round().max(1.0) as u64,
            weight: 0.5,
        });
        let region = self.world_map.as_ref().map_or("", |map| map.region_continent(map.region_at([x, z])));
        let gear = (self.rules)
            .loot(&LootSource::Treasure { level: now.level, region }, now.seed())
            .and_then(|d| d.one())
            .map_err(|e| format!("{id}: {e}"))?;
        let mut rewards = vec![metal; pieces as usize];
        rewards.push(Thing::Gear(Box::new(gear)));
        self.install_mechanism(Mechanism::star(&id, [x, y - crater.depth_m, z], rewards))
    }

    /// The star has come down: from now on its crater is part of the land.
    fn star_lands(&mut self, now: &Happening, crater: Crater) -> Result<(), String> {
        let keep = self.rules.events.star.keep_craters;
        self.events.craters.push(crater);
        let over = self.events.craters.len().saturating_sub(keep);
        self.events.craters.drain(..over);
        debug_assert_eq!(self.event_arrived(), Some(now));
        self.fill_star()
    }

    fn event_over(&mut self) {
        if let Some(old) = self.events.now.take() {
            self.remove_cache(&old.id());
        }
    }
}

/// Finds places for events and brings what lives there. The host's alone
/// (and the game server's), beside the streamed camps.
pub(super) struct Planner {
    guide: Arc<OverlandGuidelines>,
    land: Arc<dyn LifeLand + Send + Sync>,
    worker: Arc<Worker>,
    job: Option<Job<Option<Found>>>,
    /// Not before this on the world clock.
    again_s: f64,
    /// The camps of this event and of those before that are not gone yet.
    camp: Option<(String, usize)>,
    leaving: Vec<usize>,
    called: Option<Kind>,
}

struct Found {
    due: Option<Due>,
    now: Happening,
    camp: Prepared,
}

impl Planner {
    pub fn new(
        guide: Arc<OverlandGuidelines>,
        land: Arc<dyn LifeLand + Send + Sync>,
        worker: Arc<Worker>,
    ) -> Self {
        Self {
            guide,
            land,
            worker,
            job: None,
            again_s: 0.0,
            camp: None,
            leaving: vec![],
            called: None,
        }
    }

    /// An event now, whatever the calendar says (the cheat menu, tests).
    pub fn call(&mut self, kind: Kind) {
        self.called = Some(kind);
        self.again_s = 0.0;
    }

    /// Whether a place is being looked for.
    #[cfg(test)]
    pub fn looking(&self) -> bool {
        self.job.is_some()
    }

    /// Once a frame.
    pub fn sync(&mut self, host: &mut Host, players: &[Pos]) -> Result<(), String> {
        self.leaving.retain(|&c| !host.evict_sleepy_camp(c));
        if let Some(found) = self.finished()? {
            self.begin(host, found);
        }
        if let Some(now) = host.events.now.clone() {
            return self.attend(host, &now, players);
        }
        let clock = host.clock_s();
        if self.job.is_some() || players.is_empty() || clock < self.again_s {
            return Ok(());
        }
        let due = match self.called {
            Some(kind) => Some((None, kind)),
            None => (host.rules.events.due(&host.rules.world, clock))
                .filter(|d| host.events.had.is_none_or(|had| had < d.day))
                .map(|d| (Some(d), d.kind)),
        };
        if let Some((due, kind)) = due {
            self.again_s = clock + RETRY_S;
            self.look(host, due, kind, players, clock)?;
        }
        Ok(())
    }

    fn finished(&mut self) -> Result<Option<Found>, String> {
        let Some(result) = self.job.as_ref().and_then(Job::poll) else {
            return Ok(None);
        };
        self.job = None;
        result.map_err(|e| e.to_string())
    }

    fn begin(&mut self, host: &mut Host, found: Found) {
        // One that is running (after a load) only gets its camp back.
        if host.events.now.is_none() {
            if let Some(due) = found.due {
                host.events.had = Some(due.day);
            }
            self.called = None;
            host.events.now = Some(found.now.clone());
        }
        if host.events.now.as_ref() != Some(&found.now) {
            return;
        }
        let id = found.now.id();
        self.camp = Some((id, host.install_camp(found.camp)));
    }

    /// An event under way: it arrives, it has its people, it ends.
    fn attend(&mut self, host: &mut Host, now: &Happening, players: &[Pos]) -> Result<(), String> {
        let clock = host.clock_s();
        let star = &host.rules.events.star;
        if let Some(crater) = now.crater(star) {
            if clock >= now.starts_s + star.falls_s && !host.events.craters.contains(&crater) {
                self.worker.continent.craters().add(crater)?;
                host.star_lands(now, crater)?;
            }
        }
        let near = players.iter().any(|&p| flat::dist(p, now.at) < STAY_M);
        // (A clock set back by a day ends it too.)
        if !near && (clock >= now.ends_s || clock < now.starts_s - 600.0) {
            if let Some((_, camp)) = self.camp.take() {
                self.leaving.push(camp);
            }
            host.event_over();
            return Ok(());
        }
        let has_camp = self.camp.as_ref().is_some_and(|(id, _)| *id == now.id());
        if !has_camp && self.job.is_none() {
            let (worker, now) = (self.worker.clone(), now.clone());
            self.job = Some(start(move || {
                let camp = guardian(&worker, &now)?;
                Ok(Some(Found { due: None, now, camp }))
            })?);
        }
        Ok(())
    }

    fn look(
        &mut self,
        host: &Host,
        due: Option<Due>,
        kind: Kind,
        players: &[Pos],
        clock: f64,
    ) -> Result<(), String> {
        let (guide, land, worker) = (self.guide.clone(), self.land.clone(), self.worker.clone());
        let rules = host.rules;
        // The ground between a front's camps is taken as well.
        let fronts = host.fronts.iter().flat_map(|f| [0.25, 0.5, 0.75].map(|share| f.point(share, 0.0)));
        let camps: Vec<[f32; 2]> = (host.camps.iter().filter(|c| c.y.is_none() && !c.mobs.is_empty()))
            .map(|c| c.at)
            .chain(fronts)
            .collect();
        let players = players.to_vec();
        let lasts = rules.events.kinds[&kind].lasts_s;
        self.job = Some(start(move || {
            let mut rng = Rng::new(clock.to_bits() ^ kind as u64);
            let site = Site { continent: &worker.continent, land: land.as_ref(), camps: &camps };
            let Some(at) = site.near(&players, rules, &mut rng) else {
                return Ok(None);
            };
            let level = guide.field().at(&worker.continent, [at[0], at[2]]).round();
            let [low, high] = rules.creature(&rules.events.star.guardian).map_err(|e| e.to_string())?.levels;
            let now = Happening {
                kind,
                at,
                starts_s: (clock + LEAD_S).ceil(),
                ends_s: (clock + LEAD_S).ceil() + lasts,
                level: (level.max(1.0) as u32).clamp(low, high),
            };
            let camp = guardian(&worker, &now)?;
            Ok(Some(Found { due, now, camp }))
        })?);
        Ok(())
    }
}

fn start(
    work: impl FnOnce() -> Result<Option<Found>, String> + Send + 'static,
) -> Result<Job<Option<Found>>, String> {
    Job::start("world event", move || {
        work().unwrap_or_else(|e| {
            crate::gnote!("events: {e}");
            None
        })
    })
    .map_err(|e| e.to_string())
}

/// What came down with a star: it stands beside the crater, facing it.
fn guardian(worker: &Worker, now: &Happening) -> Result<Prepared, String> {
    let star = &worker.rules.events.star;
    let crater = now.crater(star).ok_or("only a star has a guardian")?;
    let turn = Rng::new(now.seed() ^ 0x6A7D).range([0.0, 360.0]);
    let middle = [now.at[0], now.at[2]];
    let at = round(middle, turn, crater.radius_m * GUARD_RADII);
    let name = worker.rules.creature(&star.guardian).map_err(|e| e.to_string())?.name.clone();
    let mut camp = Camp::post(now.id(), name, at, star.guardian.clone(), now.level);
    camp.mobs[0].yaw_deg = flat::yaw_to(at, middle);
    worker.prepare(camp)
}

/// The place `far` metres from `from` at a heading.
fn round(from: [f32; 2], yaw_deg: f32, far: f32) -> [f32; 2] {
    let [x, z] = flat::toward(yaw_deg);
    [from[0] + x * far, from[1] + z * far]
}

/// Where a star may fall.
struct Site<'a> {
    continent: &'a Continent,
    land: &'a dyn LifeLand,
    camps: &'a [[f32; 2]],
}

impl Site<'_> {
    fn near(&self, players: &[Pos], rules: &solvane_rules::Rules, rng: &mut Rng) -> Option<Pos> {
        let [from, to] = rules.events.star.from_m;
        let reach = rules.events.star.radius_m[1];
        (0..TRIES).find_map(|_| {
            let p = players[(rng.next_u64() % players.len() as u64) as usize];
            let at = round([p[0], p[2]], rng.range([0.0, 360.0]), rng.range([from, to]));
            let clear = rules.events.allowed(at[0], at[1])
                && players.iter().all(|&p| flat::dist(p, at) >= from * 0.7)
                && self.clear(at, reach);
            clear.then(|| [at[0], self.continent.height(at[0], at[1]), at[1]])
        })
    }

    /// Open, dry, nearly level land with nothing on it that a crater of
    /// `reach` metres would swallow.
    fn clear(&self, at: [f32; 2], reach: f32) -> bool {
        let c = self.continent;
        if !ground_ok(c, at, None, rules::SLOPE)
            || self.camps.iter().any(|&p| flat::dist(p, at) < CAMP_GAP_M)
            || c.craters().iter().any(|k| flat::dist(k.at, at) < CAMP_GAP_M)
            || c.figure_lawn(at[0], at[1])
        {
            return false;
        }
        let pocket = |p: [f32; 2], r: f32| flat::dist(p, at) < r + POCKET_GAP_M;
        if c.pockets.as_ref().is_some_and(|k| k.pockets.iter().any(|k| pocket(k.spec.at, k.spec.radius_m)))
            || c.habitat_pockets.as_ref().is_some_and(|k| {
                let far = 160.0;
                (k.in_tile(at.map(|v| v - far), at.map(|v| v + far)).into_iter())
                    .any(|i| pocket(k.pockets[i].at, k.pockets[i].radius_m))
            })
        {
            return false;
        }
        let y = c.height(at[0], at[1]);
        [0.6f32, 1.2, 2.0, 2.8].iter().all(|r| {
            (0..8).all(|k| {
                let [x, z] = round(at, k as f32 * 45.0, reach * r);
                self.land.habitat(x, z) == Some("meadow")
                    && !c.figure_lawn(x, z)
                    && (c.height(x, z) - y).abs() < 1.0 + reach * r * 0.2
                    && c.rock_at(x, z).is_none()
            })
        })
    }
}
