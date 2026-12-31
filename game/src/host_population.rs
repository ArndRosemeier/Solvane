//! Cold world population. Index immutable encounter sources, never host slots.
//! Mutate residency only in FixedPopulation::sync, alongside the overland cells.
use super::overland::{CELL_LOAD_M, CELL_UNLOAD_M};
use super::sleep::{camp_dist, SLEEP_M};
use super::spawner::{camp_cell, Prepared, CAMP_CELL_M};
use super::Host;
use crate::camps::{life_look_for, plan, spots};
use crate::encounters::{check_camp, Camp, CreatureLooks, EncountersFile};
use engine::parallel::Job;
use solvane_areas::continent::Continent;
use solvane_rules::Rules;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[path = "host_population/rooms.rs"]
pub(super) mod rooms;

type Floor = dyn Fn(f32, f32, Option<f32>) -> Result<f32, String> + Send + Sync;
type Batch = Vec<(usize, Result<Prepared, String>)>;

/// Workers have read-only world data. They cannot publish a half-grounded camp.
pub(super) struct Worker {
    pub continent: Arc<Continent>,
    pub looks: Arc<CreatureLooks>,
    pub rules: &'static Rules,
    pub floor: Arc<Floor>,
}

impl Worker {
    pub fn prepare(&self, mut camp: Camp) -> Result<Prepared, String> {
        camp.sleeps = true;
        let spots = plan(&camp, &|x, z| {
            self.continent.height(x as f32, z as f32) as f64
        })
        .as_ref()
        .map(spots);
        let looks = camp
            .mobs
            .iter()
            .enumerate()
            .map(|(i, m)| life_look_for(&self.looks, &m.creature, i))
            .collect::<Result<_, _>>()?;
        Host::prepare_camp(self.rules, camp, spots, looks, &*self.floor)
    }
}

enum Source {
    Fixed(Box<Camp>),
    Room {
        dungeon: usize,
        id: String,
        at: [f32; 3],
    },
}

impl Source {
    fn id(&self) -> &str {
        match self {
            Self::Fixed(c) => &c.id,
            Self::Room { id, .. } => id,
        }
    }

    fn underground(&self) -> bool {
        matches!(self, Self::Room { .. }) || matches!(self,Self::Fixed(c) if c.y.is_some())
    }

    // A watch can span a city. Patrol offsets are formation slots, not posts.
    fn anchors(&self, mut add: impl FnMut([f32; 3])) {
        match self {
            Self::Room { at, .. } => add(*at),
            Self::Fixed(c) if c.watch.is_some() => {
                for m in &c.mobs {
                    add([c.at[0] + m.at[0], 0., c.at[1] + m.at[1]]);
                }
            }
            Self::Fixed(c) if c.crew.is_some() => c.crew.iter().flat_map(|p| &p.posts).for_each(|at| add(*at)),
            Self::Fixed(c) => {
                add([c.at[0], c.y.unwrap_or_default(), c.at[1]]);
                // Road guards can be anywhere on their part of the road.
                c.beat.iter().flat_map(|b| &b.line).for_each(|p| add([p[0], 0., p[1]]));
                if let Some(p) = &c.patrol {
                    if let Some(q) = p.route.first() {
                        let y = p.floors.as_ref().and_then(|f| f.first().copied()).or(c.y);
                        add([c.at[0] + q[0], y.unwrap_or_default(), c.at[1] + q[1]]);
                    }
                }
            }
        }
    }

    fn distance(&self, players: &[[f32; 3]]) -> f32 {
        let mut d = f32::INFINITY;
        self.anchors(|at| {
            for &player in players {
                d = d.min(camp_dist(player, at, self.underground()));
            }
        });
        d
    }

    // Underground camps never need the 700 m surface silhouette ring.
    fn radius(&self, keeping: bool) -> f32 {
        match (self.underground(), keeping) {
            (true, false) => SLEEP_M,
            (true, true) => SLEEP_M + CAMP_CELL_M,
            (false, false) => CELL_LOAD_M,
            (false, true) => CELL_UNLOAD_M,
        }
    }
}

struct Catalog {
    sources: Vec<Source>,
    recipes: EncountersFile,
    cells: BTreeMap<(i32, i32), Vec<usize>>,
}

impl Catalog {
    fn add(&mut self, host: &mut Host, s: Source) {
        if !host.cold_ids.insert(s.id().to_owned()) {
            crate::gnote!("population: duplicate camp {} ignored", s.id());
            return;
        }
        let i = self.sources.len();
        s.anchors(|p| {
            let bucket = self.cells.entry(camp_cell(p[0], p[2])).or_default();
            if bucket.last() != Some(&i) {
                bucket.push(i);
            }
        });
        self.sources.push(s);
    }

    fn prepare(&self, worker: &Worker, todo: Vec<usize>) -> Batch {
        // Several chambers in the same visit share one deterministic site roll.
        let mut sites = BTreeMap::new();
        todo.into_iter()
            .map(|index| {
                let camp = match &self.sources[index] {
                    Source::Fixed(c) => check_camp(c, worker.rules, &worker.looks)
                        .map(|_| (**c).clone())
                        .map_err(|e| e.to_string()),
                    Source::Room { dungeon, id, .. } => {
                        let rooms = sites.entry(*dungeon).or_insert_with(|| {
                            let w = &worker.continent.dungeons[*dungeon];
                            self.recipes
                                .dungeon_camps(w, worker.rules, &worker.looks)
                                .map_err(|e| e.to_string())
                        });
                        match rooms {
                            Ok(rooms) => rooms
                                .iter()
                                .position(|c| &c.id == id)
                                .map(|i| rooms.swap_remove(i))
                                .ok_or_else(|| format!("missing room {id}")),
                            Err(e) => Err(e.clone()),
                        }
                    }
                };
                (index, camp.and_then(|c| worker.prepare(c)))
            })
            .collect()
    }
}

pub(super) struct FixedPopulation {
    catalog: Arc<Catalog>,
    worker: Arc<Worker>,
    pub incoming: Vec<Camp>,
    resident: BTreeMap<usize, usize>,
    failed: BTreeSet<usize>,
    job: Option<Job<Batch>>,
}

impl FixedPopulation {
    #[cfg(test)]
    pub fn pending(&self) -> bool {
        self.job.is_some()
    }
    pub fn new(
        host: &mut Host,
        worker: Arc<Worker>,
        camps: Vec<Camp>,
        encounters: &EncountersFile,
    ) -> Self {
        host.rooms = Arc::new(rooms::Rooms::build(&worker.continent.dungeons, encounters));
        host.dungeons = super::comeback::Dungeons::of(&worker.continent.dungeons, encounters);
        host.add_crews(encounters.maps.values().flat_map(|m| &m.crews));
        let mut sources: Vec<_> = camps
            .into_iter()
            .map(|c| Source::Fixed(Box::new(c)))
            .collect();
        for (dungeon, w) in worker.continent.dungeons.iter().enumerate() {
            for (id, at) in EncountersFile::room_pins(w) {
                sources.push(Source::Room { dungeon, id, at });
            }
        }
        let mut catalog = Catalog {
            sources: Vec::new(),
            recipes: encounters.recipes_only(),
            cells: BTreeMap::new(),
        };
        for s in sources {
            catalog.add(host, s);
        }
        Self {
            catalog: Arc::new(catalog),
            incoming: Vec::new(),
            worker,
            resident: BTreeMap::new(),
            failed: BTreeSet::new(),
            job: None,
        }
    }

    pub fn pin_shot(&mut self, host: &mut Host, ids: &[String]) -> Result<(), String> {
        let todo = self
            .catalog
            .sources
            .iter()
            .enumerate()
            .filter(|(i, s)| !self.resident.contains_key(i) && ids.iter().any(|id| id == s.id()))
            .map(|(i, _)| i)
            .collect();
        for (i, camp) in self.catalog.prepare(&self.worker, todo) {
            let slot = host.install_camp(camp?);
            self.resident.insert(i, slot);
            host.keep_awake(slot);
        }
        Ok(())
    }

    fn nearest(
        &self,
        players: &[[f32; 3]],
        limit: usize,
        visible: &rooms::Visible<'_>,
    ) -> Vec<usize> {
        let r = (CELL_LOAD_M / CAMP_CELL_M).ceil() as i32;
        let mut seen = BTreeSet::new();
        let mut todo = Vec::new();
        for p in players {
            let (cx, cz) = camp_cell(p[0], p[2]);
            for x in cx - r..=cx + r {
                for (_, indices) in self.catalog.cells.range((x, cz - r)..=(x, cz + r)) {
                    for &i in indices {
                        if self.resident.contains_key(&i)
                            || self.failed.contains(&i)
                            || !seen.insert(i)
                        {
                            continue;
                        }
                        let s = &self.catalog.sources[i];
                        if !visible.allows(s.id()) {
                            continue;
                        }
                        let d = s.distance(players);
                        if d <= s.radius(false) {
                            todo.push((d, i));
                        }
                    }
                }
            }
        }
        todo.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        todo.into_iter().take(limit).map(|(_, i)| i).collect()
    }

    pub fn sync(
        &mut self,
        host: &mut Host,
        players: &[[f32; 3]],
        limit: usize,
    ) -> Result<usize, String> {
        // A newly drawn town supplies its actual gate posts just once. Append
        // between jobs, avoiding a clone of the entire world index.
        if !self.incoming.is_empty() {
            if let Some(catalog) = Arc::get_mut(&mut self.catalog) {
                for camp in self.incoming.drain(..) {
                    catalog.add(host, Source::Fixed(Box::new(camp)));
                }
            }
        }
        let room_index = host.rooms.clone();
        let visible = room_index.visible(players);
        self.resident.retain(|&i, slot| {
            let s = &self.catalog.sources[i];
            !host.can_evict_sleepy_camp(*slot)
                || (visible.allows(s.id()) && s.distance(players) <= s.radius(true))
                || !host.evict_sleepy_camp(*slot)
        });
        let batch = if let Some(job) = &self.job {
            let Some(batch) = job.poll() else {
                return Ok(0);
            };
            self.job = None;
            batch?
        } else {
            let todo = self.nearest(players, limit, &visible);
            if todo.is_empty() {
                return Ok(0);
            }
            let catalog = self.catalog.clone();
            let worker = self.worker.clone();
            let work = move || catalog.prepare(&worker, todo);
            if limit != usize::MAX {
                self.job = Some(Job::start("nearby encounters", work).map_err(|e| e.to_string())?);
                return Ok(0);
            }
            work()
        };
        let mut added = 0;
        for (i, result) in batch {
            let s = &self.catalog.sources[i];
            if !visible.allows(s.id()) || s.distance(players) > s.radius(false) {
                continue;
            }
            match result {
                Ok(ready) => {
                    self.resident.insert(i, host.install_camp(ready));
                    added += 1;
                }
                Err(e) => {
                    self.failed.insert(i);
                    crate::gnote!("population: skipped camp {}: {e}", s.id());
                }
            }
        }
        Ok(added)
    }
}
