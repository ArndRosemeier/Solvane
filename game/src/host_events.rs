//! World events as the host runs them ([`solvane_rules::happenings`]): the
//! calendar says when one is due, a worker finds a place for it near a
//! player, and from then on it is state ([`EventsState`]) that is saved and
//! sent to guests. What a player sees and hears of it follows from that
//! state and the clock alone (`game/src/events/`), so it needs no message.
//!
//! Nothing here may disturb: an event comes down on open land with nobody's
//! camp, road, town or story near it, and goes when nobody is by.
use super::herd_way::Country;
use super::mechanisms::Mechanism;
use super::population::Worker;
use super::spawner::Prepared;
use super::{Host, Pos};
use crate::encounters::Camp;
use engine::parallel::Job;
use solvane_areas::continent::Continent;
use solvane_areas::life::{ground_ok, rules, LifeLand};
use solvane_areas::overland_cells::OverlandGuidelines;
use solvane_areas::places::on_any_farmland;
use solvane_base::crater::Crater;
use solvane_base::flat;
use solvane_base::tide::Ebb;
use solvane_rules::happenings::{Due, EventsState, Happening, Herd, Kind, Landing, Leg, Shore};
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
/// What lives in a cave under the sea sits this far before the chest.
const DWELLERS_M: [f32; 2] = [8.0, 14.0];
/// How far beside a herd's way its hunters lie.
const EDGE_M: [f32; 2] = [38.0, 60.0];
/// How far from other camps, story places and older craters a star falls.
const CAMP_GAP_M: f32 = 70.0;
const POCKET_GAP_M: f32 = 40.0;
/// Places tried before giving up for now.
const TRIES: usize = 300;

impl Host {
    pub fn events(&self) -> &EventsState {
        &self.events
    }

    /// The event under way, if there is something to find by now: a star has
    /// to come down first.
    pub fn event_arrived(&self) -> Option<&Happening> {
        let now = self.events.now.as_ref()?;
        if now.kind == Kind::WhiteStag {
            // Its hoard lies open to whoever has followed it all the way.
            return Some(now).filter(|n| n.leg.to >= self.rules.events.stag.legs);
        }
        match now.crater(&self.rules.events.star) {
            Some(crater) => self.events.craters.contains(&crater).then_some(now),
            None => Some(now),
        }
    }

    /// The herd on its way, if there is one.
    pub fn herd(&self) -> Option<Herd> {
        self.rules.events.herd(self.events.now.as_ref()?)
    }

    /// The pod of whales on its way, if there is one.
    pub fn pod(&self) -> Option<solvane_rules::happenings::Pod> {
        self.rules.events.pod(self.events.now.as_ref()?)
    }

    /// Where the white stag is, how it is headed and how fast it goes:
    /// nowhere once it has left its hoard to whoever followed.
    pub fn stag(&self) -> Option<([f32; 2], f32, f32)> {
        let now = self
            .events
            .now
            .as_ref()
            .filter(|n| n.kind == Kind::WhiteStag)?;
        let def = &self.rules.events.stag;
        let (along, mps) = def.stride(now.leg, self.clock_s());
        let way = def.way(now);
        (along < def.way_m() - 1.0).then(|| (way.at(along), way.yaw(along), mps))
    }

    /// Where the captain of a merchant ship stands and which way they look,
    /// while they sell.
    pub fn captain(&self) -> Option<(Pos, f32)> {
        let now = self
            .events
            .now
            .as_ref()
            .filter(|n| n.kind == Kind::MerchantShip)?;
        let ship = &self.rules.events.ship;
        ship.sells(now, self.clock_s())
            .then(|| Some((now.at, ship.landing(now)?.stall[2])))?
    }

    /// The captain can be spoken to at the stall, and nowhere else: on every
    /// seat alike, by the clock.
    pub(super) fn keep_captain(&mut self) {
        let id = &self.rules.events.ship.captain;
        let stands = self.captain().map(|(at, _)| at);
        if self.quest_person(id) == stands {
            return;
        }
        match stands {
            Some(feet) if self.quests().is_some_and(|book| book.person(id).is_some()) => {
                self.set_quest_person(id, feet)
            }
            _ => self.quest_person_gone(id),
        }
    }

    /// How bright the wonders of the land shine just now, 1 as ever.
    pub fn wonder_shine(&self) -> f32 {
        let of = &self.rules.events.moons;
        let night = self
            .events
            .now
            .as_ref()
            .filter(|n| n.kind == Kind::MoonNight);
        night.map_or(1.0, |n| {
            1.0 + (of.wonders - 1.0) * of.open(n.starts_s, n.ends_s, self.clock_s())
        })
    }

    /// How low the sea is just now, and where.
    pub fn ebb(&self) -> Ebb {
        self.rules
            .events
            .ebb(self.events.now.as_ref(), self.clock_s())
    }

    /// Put back what a save or the host says about events.
    pub(super) fn restore_events(&mut self, events: &EventsState) {
        if let Some(old) = &self.events.now {
            let id = old.id();
            if events.now.as_ref().map(Happening::id).as_ref() != Some(&id) {
                self.remove_cache(&id);
            }
        }
        self.events.clone_from(events);
        if let Some(now) = &self.events.now {
            // Its dead stay dead until its camp is back.
            self.cold_ids.insert(now.id());
        }
        if let Err(e) = self.lay_finds() {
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
                !Kind::ALL.iter().any(|k| event.starts_with(k.id()))
                    || now.as_deref() == Some(event)
            })
            .cloned()
            .collect()
    }

    /// Lay what an event leaves to be found, on every seat alike: the star's
    /// metal in its crater, the chest in a cave the sea has bared.
    fn lay_finds(&mut self) -> Result<(), String> {
        let Some(now) = self.event_arrived().cloned() else {
            return Ok(());
        };
        let id = now.id();
        if self.has_fixture(&id) {
            return Ok(());
        }
        let events = &self.rules.events;
        let [x, y, z] = now.at;
        let (goods, foot) = match now.kind {
            Kind::FallenStar => {
                let crater = now.crater(&events.star).ok_or("no star")?;
                (&events.star.metal, y - crater.depth_m)
            }
            Kind::LowTide => (&events.tide.pearls, y),
            // Its hunters carry what they carry, and whales carry nothing.
            // A merchant wants money for it.
            Kind::Migration | Kind::WhalePassage | Kind::MerchantShip => return Ok(()),
            Kind::MoonNight => (&events.moons.petals, y),
            Kind::WhiteStag => (&events.stag.hoard, y),
        };
        let mut rng = Rng::new(now.seed() ^ 0x3E7A);
        let [few, many] = goods.pieces;
        let pieces = few + (rng.next_u64() % u64::from(many - few + 1)) as u32;
        let coin = f64::from(self.rules.loot.coin.at(now.level as f32).max(1.0));
        let piece = Thing::Goods(Goods {
            id: goods.id.clone(),
            name: goods.name.clone(),
            kind: "material".into(),
            value: (coin * goods.of_level_coin).round().max(1.0) as u64,
            weight: 0.5,
        });
        let mut rewards = vec![piece; pieces as usize];
        // Nobody keeps the flowers, and nobody has hidden anything there.
        if now.kind != Kind::MoonNight {
            let region = self
                .world_map
                .as_ref()
                .map_or("", |map| map.region_continent(map.region_at([x, z])));
            let gear = (self.rules)
                .loot(
                    &LootSource::Treasure {
                        level: now.level,
                        region,
                    },
                    now.seed(),
                )
                .and_then(|d| d.one())
                .map_err(|e| format!("{id}: {e}"))?;
            rewards.push(Thing::Gear(Box::new(gear)));
        }
        let label = match now.kind {
            Kind::FallenStar => "Open star shell",
            Kind::MoonNight => "Pick moon petals",
            Kind::WhiteStag => "Open old hoard",
            Kind::LowTide | Kind::Migration | Kind::WhalePassage | Kind::MerchantShip => {
                "Open chest"
            }
        };
        self.install_mechanism(Mechanism::find(&id, [x, foot, z], label, rewards))
    }

    /// The star has come down: from now on its crater is part of the land.
    fn star_lands(&mut self, now: &Happening, crater: Crater) -> Result<(), String> {
        let keep = self.rules.events.star.keep_craters;
        self.events.craters.push(crater);
        let over = self.events.craters.len().saturating_sub(keep);
        self.events.craters.drain(..over);
        debug_assert_eq!(self.event_arrived(), Some(now));
        self.lay_finds()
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
    camp: Option<(String, Option<usize>)>,
    leaving: Vec<usize>,
    called: Option<Kind>,
    /// What a place is being looked for because it was called, not for the calendar.
    for_call: Option<Kind>,
    /// It was called, and no place for it lies near enough.
    nowhere: Option<Kind>,
}

struct Found {
    due: Option<Due>,
    now: Happening,
    /// It is under way already, and only gets its people.
    runs: bool,
    /// Who is there, if anyone is.
    camp: Option<Prepared>,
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
            for_call: None,
            nowhere: None,
        }
    }

    /// An event as soon as a place for it is found, whatever the calendar says
    /// and in place of one that is under way (the cheat menu, tests).
    pub fn call(&mut self, kind: Kind) {
        self.called = Some(kind);
        self.again_s = 0.0;
    }

    /// The event that was called if no place for it was found just now. It is
    /// looked for again and again, so that it comes when somebody gets near one.
    pub fn take_nowhere(&mut self) -> Option<Kind> {
        self.nowhere.take()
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
            self.begin(host, found)?;
        }
        if let Some(now) = host.events.now.clone() {
            self.attend(host, &now, players)?;
            if self.called.is_none() {
                return Ok(());
            }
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
            self.for_call = due.is_none().then_some(kind);
            self.look(host, due, kind, players, clock)?;
        }
        Ok(())
    }

    fn finished(&mut self) -> Result<Option<Found>, String> {
        let Some(result) = self.job.as_ref().and_then(Job::poll) else {
            return Ok(None);
        };
        self.job = None;
        let found = result.map_err(|e| e.to_string())?;
        let asked = self.for_call.take().filter(|_| found.is_none());
        if asked.is_some() && asked == self.called {
            self.nowhere = asked;
        }
        Ok(found)
    }

    fn begin(&mut self, host: &mut Host, found: Found) -> Result<(), String> {
        let is_new = host
            .events
            .now
            .as_ref()
            .is_none_or(|now| now.id() != found.now.id());
        if found.runs && is_new {
            // It was over before its people were ready.
            return Ok(());
        }
        if is_new && self.called == Some(found.now.kind) {
            self.called = None;
            if host.events.now.is_some() {
                self.over(host);
            }
        }
        // One that is running (a star that has landed, any after a load) only gets its people.
        if host.events.now.is_none() {
            if let Some(due) = found.due {
                host.events.had = Some(due.day);
            }
            host.events.now = Some(found.now.clone());
            // (A star brings its metal when it lands, the stag shows its hoard.)
            if matches!(found.now.kind, Kind::LowTide | Kind::MoonNight) {
                host.lay_finds()?;
            }
        }
        let id = found.now.id();
        let is_now = host.events.now.as_ref().map(Happening::id).as_ref() == Some(&id);
        if is_now && has_come(host, &found.now) {
            self.camp = Some((id, found.camp.map(|camp| host.install_camp(camp))));
        }
        Ok(())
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
        self.worker.continent.tide().set(host.ebb());
        self.follow(host, now, players)?;
        // The sea comes back and a herd goes on in their own time, whoever is there.
        let waits = matches!(now.kind, Kind::FallenStar | Kind::WhiteStag);
        let near = waits && players.iter().any(|&p| flat::dist(p, now.at) < STAY_M);
        // (A clock set back by a day ends it too.)
        if !near && (clock >= now.ends_s || clock < now.starts_s - 600.0) {
            self.over(host);
            return Ok(());
        }
        let has_camp = self.camp.as_ref().is_some_and(|(id, _)| *id == now.id());
        if !has_camp && self.job.is_none() && has_come(host, now) {
            let (worker, now) = (self.worker.clone(), now.clone());
            self.job = Some(start(move || {
                let camp = keepers(&worker, &now)?;
                Ok(Some(Found {
                    due: None,
                    now,
                    runs: true,
                    camp,
                }))
            })?);
        }
        Ok(())
    }

    /// It ends: its people go, and the sea is as high as ever.
    fn over(&mut self, host: &mut Host) {
        if let Some((_, camp)) = self.camp.take() {
            self.leaving.extend(camp);
        }
        host.event_over();
        self.worker.continent.tide().set(Ebb::default());
    }

    /// The stag goes on when somebody comes near while it stands, and its
    /// hoard is there to be found once it heads for it.
    fn follow(&self, host: &mut Host, now: &Happening, players: &[Pos]) -> Result<(), String> {
        let Some((at, _, mps)) = host.stag().filter(|_| host.clock_s() >= now.starts_s) else {
            return Ok(());
        };
        let near = players
            .iter()
            .any(|&p| flat::dist(p, at) < host.rules.events.stag.shy_m);
        if near && mps == 0.0 {
            let leg = Leg {
                to: now.leg.to + 1,
                left_s: host.clock_s(),
            };
            if let Some(now) = &mut host.events.now {
                now.leg = leg;
            }
            host.lay_finds()?;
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
        let fronts = host
            .fronts
            .iter()
            .flat_map(|f| [0.25, 0.5, 0.75].map(|share| f.point(share, 0.0)));
        let camps: Vec<[f32; 2]> = (host
            .camps
            .iter()
            .filter(|c| c.y.is_none() && !c.mobs.is_empty()))
        .map(|c| c.at)
        .chain(fronts)
        .collect();
        let players = players.to_vec();
        let lasts = rules.events.kinds[&kind].lasts_s;
        self.job = Some(start(move || {
            let mut rng = Rng::new(clock.to_bits() ^ kind as u64);
            let mut way = vec![];
            let (at, [low, high]) = match kind {
                Kind::FallenStar => {
                    let site = Site {
                        continent: &worker.continent,
                        land: land.as_ref(),
                        camps: &camps,
                        off_farms: true,
                    };
                    let of = rules
                        .creature(&rules.events.star.guardian)
                        .map_err(|e| e.to_string())?
                        .levels;
                    let star = &rules.events.star;
                    (
                        site.near(&players, star.from_m, star.radius_m[1], rules, &mut rng),
                        of,
                    )
                }
                Kind::WhiteStag => {
                    let c = &worker.continent;
                    let country = Country {
                        continent: c,
                        land: land.as_ref(),
                        camps: &camps,
                        events: &rules.events,
                    };
                    let found = country.stag_way(&players, &mut rng);
                    let at = found.map(|(line, [x, z])| {
                        way = line;
                        [x, c.height(x, z), z]
                    });
                    (at, [1, rules.progression.level_cap])
                }
                Kind::MoonNight => {
                    let site = Site {
                        continent: &worker.continent,
                        land: land.as_ref(),
                        camps: &camps,
                        off_farms: false,
                    };
                    let glade = &rules.events.moons;
                    (
                        site.near(&players, glade.from_m, glade.radius_m, rules, &mut rng),
                        [1, rules.progression.level_cap],
                    )
                }
                Kind::MerchantShip => {
                    let found = landing_near(&worker, &players, &mut rng);
                    way = found
                        .as_ref()
                        .map(|(_, way)| way.clone())
                        .unwrap_or_default();
                    (found.map(|(at, _)| at), [1, rules.progression.level_cap])
                }
                Kind::LowTide => (
                    shore_near(&worker, &players),
                    [1, rules.progression.level_cap],
                ),
                Kind::WhalePassage => {
                    let c = &worker.continent;
                    let country = Country {
                        continent: c,
                        land: land.as_ref(),
                        camps: &camps,
                        events: &rules.events,
                    };
                    way = country.pod_way(&players, &mut rng).unwrap_or_default();
                    let from = way.first().map(|&[x, z]| [x, c.map.frame.sea_level_m, z]);
                    (from, [1, rules.progression.level_cap])
                }
                Kind::Migration => {
                    let c = &worker.continent;
                    let country = Country {
                        continent: c,
                        land: land.as_ref(),
                        camps: &camps,
                        events: &rules.events,
                    };
                    way = country.way(&players, &mut rng).unwrap_or_default();
                    let from = way.first().map(|&[x, z]| [x, c.height(x, z), z]);
                    (from, [1, rules.progression.level_cap])
                }
            };
            let Some(at) = at else {
                return Ok(None);
            };
            let level = guide.field().at(&worker.continent, [at[0], at[2]]).round();
            let now = Happening {
                kind,
                at,
                way,
                leg: Leg::default(),
                starts_s: (clock + LEAD_S).ceil(),
                ends_s: (clock + LEAD_S).ceil() + lasts,
                level: (level.max(1.0) as u32).clamp(low, high),
            };
            let camp = if kind == Kind::FallenStar {
                None
            } else {
                keepers(&worker, &now)?
            };
            Ok(Some(Found {
                due,
                now,
                runs: false,
                camp,
            }))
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

/// Whoever keeps an event comes with it: a star's warden with the star.
fn has_come(host: &Host, now: &Happening) -> bool {
    now.kind != Kind::FallenStar || host.event_arrived().is_some()
}

/// Who is at an event.
fn keepers(worker: &Worker, now: &Happening) -> Result<Option<Prepared>, String> {
    match now.kind {
        Kind::FallenStar => guardian(worker, now).map(Some),
        Kind::LowTide => shore_dwellers(worker, now).map(Some),
        Kind::Migration => hunters(worker, now).map(Some),
        Kind::MoonNight | Kind::WhiteStag | Kind::WhalePassage | Kind::MerchantShip => Ok(None),
    }
}

/// The bed of the nearest shore the sea can leave, with a player near enough
/// to go and see.
fn shore_near(worker: &Worker, players: &[Pos]) -> Option<Pos> {
    let tide = &worker.rules.events.tide;
    let near = |s: &Shore| {
        let to = |&p: &Pos| flat::dist(p, [s.cave[0], s.cave[1]]);
        players.iter().map(to).fold(f32::INFINITY, f32::min)
    };
    let shore = (tide.shores.iter()).min_by(|a, b| near(a).total_cmp(&near(b)))?;
    let [x, z, _] = shore.cave;
    (near(shore) <= tide.within_m).then(|| [x, worker.continent.drawn_height(x, z), z])
}

/// One of the strands a merchant ship can lie off with a player near enough to
/// go there, and its way to it and from it.
fn landing_near(worker: &Worker, players: &[Pos], rng: &mut Rng) -> Option<(Pos, Vec<[f32; 2]>)> {
    let ship = &worker.rules.events.ship;
    let stall = |l: &Landing| [l.stall[0], l.stall[1]];
    let near = |l: &&Landing| {
        players
            .iter()
            .any(|&p| flat::dist(p, stall(l)) <= ship.within_m)
    };
    let open: Vec<&Landing> = ship.landings.iter().filter(near).collect();
    let landing = open.get((rng.next_u64() % open.len().max(1) as u64) as usize)?;
    let [x, z] = stall(landing);
    let way = super::ship_way::sea_way(&worker.continent, landing)?;
    Some(([x, worker.continent.drawn_height(x, z), z], way))
}

/// What lives in a cave under the sea, spread before its mouth.
fn shore_dwellers(worker: &Worker, now: &Happening) -> Result<Prepared, String> {
    let shore = worker
        .rules
        .events
        .shore(now)
        .ok_or("no shore lies there")?;
    let [x, z, out] = shore.cave;
    let mut rng = Rng::new(now.seed() ^ 0xC7AB);
    let spread = |i: usize| (i as f32 - (shore.keepers.len() - 1) as f32 * 0.5) * 34.0;
    let mut mobs = shore.keepers.iter().enumerate().map(|(i, k)| {
        let at = round([x, z], out + spread(i), rng.range(DWELLERS_M));
        let name = worker
            .rules
            .creature(k)
            .map_err(|e| e.to_string())?
            .name
            .clone();
        Ok::<_, String>((name, at, k.clone()))
    });
    let (name, at, first) = mobs.next().ok_or("nobody lives there")??;
    let mut camp = Camp::post(now.id(), name, at, first, now.level);
    for other in mobs {
        let (_, [ox, oz], creature) = other?;
        let mut mob = camp.mobs[0].clone();
        mob.creature = creature;
        mob.at = [ox - at[0], oz - at[1]];
        camp.mobs.push(mob);
    }
    for mob in &mut camp.mobs {
        mob.yaw_deg = out;
    }
    worker.prepare(camp)
}

/// Who follows a herd: a pack lying beside its way, about where it passes
/// the player it came for.
fn hunters(worker: &Worker, now: &Happening) -> Result<Prepared, String> {
    let events = &worker.rules.events;
    let herd = events.herd(now).ok_or("no herd is on its way")?;
    let of = events
        .herd
        .hunters_at(now.level)
        .ok_or("nobody hunts a herd there")?;
    let mut rng = Rng::new(now.seed() ^ 0x8017);
    let long = herd.way.long();
    let ground = &worker.continent;
    let at = (0..TRIES).find_map(|_| {
        let side = rng.range(EDGE_M).copysign(rng.f32() - 0.5);
        let at = herd.way.beside(long * rng.range([0.35, 0.75]), side);
        ground_ok(ground, at, None, rules::WALK_SLOPE).then_some(at)
    });
    let at = at.ok_or("no room beside the herd's way")?;
    let name = worker
        .rules
        .creature(&of.creature)
        .map_err(|e| e.to_string())?
        .name
        .clone();
    let mut camp = Camp::post(now.id(), name, at, of.creature.clone(), now.level);
    for i in 1..of.pack {
        let mut mob = camp.mobs[0].clone();
        mob.at = round([0.0; 2], i as f32 * 137.0, rng.range([3.0, 6.0]));
        mob.yaw_deg = rng.range([0.0, 360.0]);
        camp.mobs.push(mob);
    }
    worker.prepare(camp)
}

/// What came down with a star: it stands beside the crater, facing it.
fn guardian(worker: &Worker, now: &Happening) -> Result<Prepared, String> {
    let star = &worker.rules.events.star;
    let crater = now.crater(star).ok_or("only a star has a guardian")?;
    let turn = Rng::new(now.seed() ^ 0x6A7D).range([0.0, 360.0]);
    let middle = [now.at[0], now.at[2]];
    let at = round(middle, turn, crater.radius_m * GUARD_RADII);
    let name = worker
        .rules
        .creature(&star.guardian)
        .map_err(|e| e.to_string())?
        .name
        .clone();
    let mut camp = Camp::post(now.id(), name, at, star.guardian.clone(), now.level);
    camp.mobs[0].yaw_deg = flat::yaw_to(at, middle);
    worker.prepare(camp)
}

/// The place `far` metres from `from` at a heading.
fn round(from: [f32; 2], yaw_deg: f32, far: f32) -> [f32; 2] {
    let [x, z] = flat::toward(yaw_deg);
    [from[0] + x * far, from[1] + z * far]
}

/// Where a star may fall, or a glade may open.
struct Site<'a> {
    continent: &'a Continent,
    land: &'a dyn LifeLand,
    camps: &'a [[f32; 2]],
    /// Not on anybody's field either, nor where a town may have some.
    off_farms: bool,
}

impl Site<'_> {
    fn near(
        &self,
        players: &[Pos],
        [from, to]: [f32; 2],
        reach: f32,
        rules: &solvane_rules::Rules,
        rng: &mut Rng,
    ) -> Option<Pos> {
        (0..TRIES).find_map(|i| {
            let p = players[(rng.next_u64() % players.len() as u64) as usize];
            // Farther and farther out where there is no room close by.
            let to = to * (1.0 + i as f32 / TRIES as f32);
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
            || c.craters()
                .iter()
                .any(|k| flat::dist(k.at, at) < CAMP_GAP_M)
            || c.figure_lawn(at[0], at[1])
        {
            return false;
        }
        let pocket = |p: [f32; 2], r: f32| flat::dist(p, at) < r + POCKET_GAP_M;
        if c.pockets
            .as_ref()
            .is_some_and(|k| k.pockets.iter().any(|k| pocket(k.spec.at, k.spec.radius_m)))
            || c.habitat_pockets.as_ref().is_some_and(|k| {
                let far = 160.0;
                (k.in_tile(at.map(|v| v - far), at.map(|v| v + far))
                    .into_iter())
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
                    && !(self.off_farms && on_any_farmland(c, [x, z], 0.0))
                    && !c.figure_lawn(x, z)
                    && (c.height(x, z) - y).abs() < 1.0 + reach * r * 0.2
                    && c.rock_at(x, z).is_none()
            })
        })
    }
}
