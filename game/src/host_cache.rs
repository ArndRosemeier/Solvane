//! Equipment and scripted finds share the existing world fixture latch.
//! The host prepares contents once, before accepting any interaction.
//! Players take from a cache like from a corpse: one thing or all that fits.
use super::{interaction_distance, Action, Event, Host, Mechanism, Mechanisms, PlayerId, Pos, Refused};
use crate::host::{items::take_loot, named::camp_seed, spawner::camp_cell};
use engine::glam::Vec3;
use solvane_rules::inventory::Thing;
use solvane_rules::save::DoorStand;
use std::collections::BTreeMap;

/// A cache that nobody filled gets one piece of loot for the level of its place. What was put
/// into one by hand (a quest's thing, an event's finds) stays as it is.
pub(super) fn prepare_rewards(
    host: &Host,
    m: &mut Mechanism,
    site_level: Option<u32>,
) -> Result<(), String> {
    let Action::Cache { rewards, great, .. } = &mut m.action else {
        return Ok(());
    };
    if rewards.is_empty() {
        let (level, id) = host.world_map.as_ref().map_or((1, ""), |map| {
            let region = map.region_at([m.at[0], m.at[2]]);
            (region.levels[0].max(1), map.region_continent(region))
        });
        let gear = host
            .rules
            .loot(
                &solvane_rules::LootSource::Treasure {
                    level: site_level.unwrap_or(level),
                    region: id,
                    great: *great,
                },
                camp_seed(&m.id),
            )
            .and_then(|d| d.one())
            .map_err(|e| format!("treasure {}: {e}", m.id))?;
        rewards.push(Thing::Gear(Box::new(gear)));
    }
    Ok(())
}

/// The opened-fixture mark of the thing at `index` taken from cache `id`.
/// Marks ride the world's opened list, so a half-emptied chest is saved,
/// reloaded and sent to guests like any other latch. The cache's own id
/// joins the list once it is empty: its lid opens and its sense fades.
fn taken_mark(id: &str, index: usize) -> String {
    format!("{id}#{index}")
}

impl Host {
    /// Worlds from before save format 11 remember what was taken out of a cache that held a
    /// keepsake (0) and gear (1). Without the gear such a cache is empty now.
    pub(in crate::host) fn settle_half_taken(&mut self, ids: &[String]) {
        let single = |id: &str| matches!(self.mechanisms.by_id.get(id).map(|m| &m.action), Some(Action::Cache { rewards, .. }) if rewards.len() == 1);
        let empty: Vec<String> = ids.iter().filter(|id| single(id) && self.mechanism_open(&taken_mark(id, 1))).cloned().collect();
        self.restore_fixtures(&empty);
    }

    /// What cache `id` still holds, each thing with its place in the cache;
    /// `None` when `id` is no cache or nothing is left in it.
    pub fn cache_pile(&self, id: &str) -> Option<Vec<(usize, &Thing)>> {
        let m = self.mechanisms.by_id.get(id)?;
        let Action::Cache { rewards, .. } = &m.action else {
            return None;
        };
        if self.mechanism_open(id) {
            return None;
        }
        // (A cache with a single thing leaves no mark for a part of it: see `settle_half_taken`.)
        let whole = rewards.len() == 1;
        let left: Vec<(usize, &Thing)> = (rewards.iter().enumerate())
            .filter(|(i, _)| whole || !self.mechanism_open(&taken_mark(id, *i)))
            .collect();
        (!left.is_empty()).then_some(left)
    }

    /// The cache's name in a sentence ("chest", "reliquary").
    pub fn cache_noun(&self, id: &str) -> Option<&str> {
        match &self.mechanisms.by_id.get(id)?.action {
            Action::Cache { .. } if self.is_secret(id) => Some("hiding place"),
            Action::Cache { label, .. } => Some(["Open ", "Dig up "].iter().find_map(|verb| label.strip_prefix(verb)).unwrap_or(label)),
            _ => None,
        }
    }

    /// Whether `who` may look into cache `id` now: in reach, in sight, ready
    /// (a drained reliquary) and not emptied; the distance to its handle.
    pub fn cache_reach(&self, who: PlayerId, id: &str) -> Result<f32, Refused> {
        let m = self.mechanisms.by_id.get(id).ok_or(Refused::UnknownPlace)?;
        if !matches!(m.action, Action::Cache { .. }) {
            return Err(Refused::CantNow);
        }
        self.reach_fixture(who, m)
    }

    /// How far `who` stands from the handle of cache `id`, metres.
    pub fn cache_distance(&self, who: PlayerId, id: &str) -> Option<f32> {
        let feet = self.players.get(&who)?.feet;
        let m = self.mechanisms.by_id.get(id)?;
        Some(interaction_distance(feet, m.handle(feet)))
    }

    /// An emptied cache within `who`'s reach, so a key press at it can say
    /// there is nothing left (the prompt shows only for full ones).
    pub fn emptied_cache_near(&self, who: PlayerId) -> Option<&str> {
        let feet = self.players.get(&who)?.feet;
        let reach = crate::host::LOOT_RANGE_M;
        (self.mechanisms.near(feet, reach + Mechanism::HALF_DEPTH + 0.05))
            .filter(|m| matches!(m.action, Action::Cache { .. }) && self.mechanism_open(&m.id))
            .find(|m| interaction_distance(feet, m.handle(feet)) <= reach)
            .map(|m| m.id.as_str())
    }

    /// Other things lie in the cache `id` from now on.
    pub(in crate::host) fn fill_cache(&mut self, id: &str, goods: Vec<Thing>) {
        if let Some(Action::Cache { rewards, .. }) = self.mechanisms.by_id.get_mut(id).map(|m| &mut m.action) {
            *rewards = goods;
        }
    }

    /// The marks that say what was taken out of the cache `id`, as far as any were made.
    pub(in crate::host) fn cache_marks(&self, id: &str) -> Vec<String> {
        let n = match self.mechanisms.by_id.get(id).map(|m| &m.action) {
            Some(Action::Cache { rewards, .. }) => rewards.len(),
            _ => 0,
        };
        let all = std::iter::once(id.to_owned()).chain((0..n).map(|i| taken_mark(id, i)));
        all.filter(|mark| self.mechanism_open(mark)).collect()
    }

    /// `who` takes from cache `id`: the thing at `index`, or everything that
    /// fits. A full pack leaves what did not fit in the cache, for anyone.
    pub(crate) fn loot_cache(&mut self, who: PlayerId, id: &str, index: Option<usize>) {
        if self.mirror {
            return;
        }
        let Some(left) = self.cache_pile(id) else {
            return self.emit(Event::Refused {
                who,
                why: Refused::NothingToLoot,
            });
        };
        if let Err(why) = self.cache_reach(who, id) {
            return self.emit(Event::Refused { who, why });
        }
        if self.players.get(&who).is_some_and(|p| p.exchange.is_some()) {
            return self.emit(Event::Refused {
                who,
                why: Refused::CantNow,
            });
        }
        let picks: Vec<(usize, Thing)> = (left.iter())
            .filter(|(i, _)| index.is_none_or(|k| k == *i))
            .map(|(i, t)| (*i, (*t).clone()))
            .collect();
        let remaining = left.len();
        let p = self.players.get_mut(&who).expect("reachable player");
        let (mut names, mut marks, mut refusal) = (vec![], vec![], None);
        for (i, thing) in picks {
            match take_loot(self.rules, &mut p.inventory, thing.clone(), 1) {
                Ok(()) => {
                    names.push(thing.name().to_string());
                    marks.push(taken_mark(id, i));
                }
                Err(why) => refusal = Some(why),
            }
        }
        if marks.len() == remaining {
            marks = vec![id.to_owned()];
        }
        if !names.is_empty() {
            self.restore_fixtures(&marks);
            // One that was filled again is empty again.
            for id in marks.iter().filter(|id| !self.mechanism_open(id)).cloned().collect::<Vec<_>>() {
                self.set_stand(&id, DoorStand::Open);
            }
            self.emit(Event::CacheLooted {
                who,
                name: names.join(", "),
                fixture: id.to_owned(),
            });
        }
        if let Some(why) = refusal {
            self.emit(Event::ItemRefused { who, why });
        }
        self.quest_items(who);
    }
}

/// Index permanent handles once, including wild chests. Both the prompt
/// and equipment's proximity signal need only inspect neighbouring cells.
#[derive(Default)]
pub(super) struct HandleIndex {
    cells: BTreeMap<(i32, i32), Vec<String>>,
    // The lever and the barred return it operates may be far apart.
    leaves: Vec<String>,
}

impl HandleIndex {
    pub(super) fn insert(&mut self, m: &Mechanism) {
        if m.leaf().is_some() {
            self.leaves.push(m.id.clone());
        }
        self.cells
            .entry(camp_cell(m.at[0], m.at[2]))
            .or_default()
            .push(m.id.clone());
    }

    /// Of a fixture with no leaf: doors and bars are never taken down.
    pub(super) fn remove(&mut self, m: &Mechanism) {
        let cell = camp_cell(m.at[0], m.at[2]);
        if let Some(ids) = self.cells.get_mut(&cell) {
            ids.retain(|id| *id != m.id);
        }
    }
}

impl Mechanisms {
    pub(super) fn leaves(&self) -> impl Iterator<Item = &Mechanism> {
        self.handles.leaves.iter().map(|id| &self.by_id[id])
    }

    pub(super) fn near(&self, [x, _, z]: Pos, radius: f32) -> impl Iterator<Item = &Mechanism> {
        let (left, top) = camp_cell(x - radius, z - radius);
        let (right, bottom) = camp_cell(x + radius, z + radius);
        self.handles
            .cells
            .range((left, top)..=(right, bottom))
            .filter(move |((_, z), _)| (top..=bottom).contains(z))
            .flat_map(|(_, ids)| ids)
            .map(|id| &self.by_id[id])
    }
}

impl Host {
    /// Nearest unclaimed enchanted cache in 3D, even behind cover. No
    /// location or contents are exposed, only the distance for a visual cue.
    pub fn treasure_distance(&self, feet: Pos, radius: f32) -> Option<f32> {
        if !radius.is_finite() || radius <= 0. || !Vec3::from(feet).is_finite() {
            return None;
        }
        self.mechanisms
            .near(feet, radius)
            .filter(|m| {
                matches!(&m.action, Action::Cache { after_drain, .. }
                if !*after_drain || self.sluice().revealed())
            })
            .filter(|m| {
                (self.cache_pile(&m.id)).is_some_and(|left| left.iter().any(|(_, r)| r.gear().is_some()))
            })
            .map(|m| Vec3::from(feet).distance_squared(Vec3::from(m.at)))
            .filter(|&d| d <= radius * radius)
            .min_by(f32::total_cmp)
            .map(f32::sqrt)
    }
}
