//! Model residency follows the host's streaming ring. Mirrors have no camp
//! index and request the actual variants in their replicated awake list.
use crate::bodies::{CreatureModel, CreatureModels};
use crate::encounters::CreatureLooks;
use crate::host::Host;
use crate::humanoids::HumanoidSpec;
use engine::parallel::Job;
use engine::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const MAX_READS: usize = 3;
const GRACE_S: f32 = 12.;

#[derive(Default)]
struct Demand {
    immediate: BTreeSet<String>,
    nearby: BTreeSet<String>,
    surface: BTreeSet<String>,
}

/// Adds a name that is mostly there already (hundreds of mobs, a few dozen
/// models), without making a copy of it to find that out.
fn note(names: &mut BTreeSet<String>, id: &str) {
    if !names.contains(id) {
        names.insert(id.into());
    }
}

impl Demand {
    fn survey(host: &Host, looks: &CreatureLooks, people: &HumanoidSpec) -> Self {
        let mut d = Self::default();
        for m in host.awake_mobs().iter().filter_map(|&u| host.mob(u)) {
            if m.gone() || m.wild.is_some() || people.has(&m.creature) {
                continue;
            }
            if let Ok(id) = looks.model_for(&m.creature, m.variant) {
                note(&mut d.immediate, id);
            }
        }
        for camp in host.camps() {
            for (slot, m) in camp.mobs.iter().enumerate() {
                if people.has(&m.creature) {
                    continue;
                }
                if let Ok(id) = looks.model_for(&m.creature, slot) {
                    note(&mut d.nearby, id);
                    if camp.y.is_none() && looks.medium_of(&m.creature, id).ghost.is_none() {
                        note(&mut d.surface, id);
                    }
                }
            }
        }
        d
    }
    fn contains(&self, id: &str) -> bool {
        self.immediate.contains(id) || self.nearby.contains(id)
    }
}

/// Mutate only through update. Initial models (forms, pets, training dummy)
/// and faction wardrobes have separate owners and are never retired here.
pub(super) struct Residency {
    looks: Arc<CreatureLooks>,
    root: PathBuf,
    reads: BTreeMap<String, Job<Result<CreatureModel, String>>>,
    last_used: BTreeMap<String, f32>,
    demand: Demand,
    next_survey: f32,
}

impl Residency {
    pub fn new(models: &CreatureModels, root: &Path) -> Self {
        Self {
            looks: Arc::new(models.looks.clone()),
            root: root.into(),
            reads: BTreeMap::new(),
            last_used: BTreeMap::new(),
            demand: Demand::default(),
            next_survey: 0.,
        }
    }

    pub fn surface(&self) -> &BTreeSet<String> {
        &self.demand.surface
    }

    pub fn update<'a>(
        &mut self,
        host: &Host,
        models: &mut CreatureModels,
        people: &HumanoidSpec,
        bodies: impl Iterator<Item = &'a str>,
        time: f32,
        loading: bool,
    ) -> EngineResult<bool> {
        if loading || time >= self.next_survey {
            self.next_survey = time + 0.25;
            self.demand = Demand::survey(host, &self.looks, people);
            for id in bodies {
                if let Some(t) = self.last_used.get_mut(id) {
                    *t = time;
                }
            }
            self.last_used.retain(|id, t| {
                if self.demand.contains(id) {
                    *t = time;
                }
                if time - *t > GRACE_S {
                    models.models.remove(id);
                    return false;
                }
                true
            });
        }
        let done: Vec<_> = self
            .reads
            .iter()
            .filter_map(|(id, job)| job.poll().map(|r| (id.clone(), r)))
            .collect();
        for (id, result) in done {
            self.reads.remove(&id);
            if self.demand.contains(&id) {
                let model = result
                    .and_then(|m| m)
                    .map_err(|e| super::bad(format!("creature {id}: {e}")))?;
                self.last_used.insert(id.clone(), time);
                models.models.insert(id, model);
            }
        }
        let mut waiting = false;
        for id in self.demand.immediate.iter().chain(&self.demand.nearby) {
            if models.models.contains_key(id) {
                continue;
            }
            waiting = true;
            if self.reads.len() >= MAX_READS {
                break;
            }
            if self.reads.contains_key(id) {
                continue;
            }
            let key = id.clone();
            let root = self.root.clone();
            let looks = self.looks.clone();
            let read = Job::start("nearby creature", move || {
                CreatureModels::load_one(
                    &root.join("assets/creatures"),
                    &root.join("../assets"),
                    &looks,
                    &key,
                )
                .map_err(|e| e.to_string())
            })
            .map_err(super::bad)?;
            self.reads.insert(id.clone(), read);
        }
        Ok(waiting)
    }
}
