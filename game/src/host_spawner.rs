//! Lazy camp materialization, 128 m spatial cell index, recycled `UnitId` pool,
//! and tombstone respawn timers (Issue #705 Phase 2).
//!
//! Sleepy camps (`Camp::sleeps == true`) are registered as lightweight
//! [`CampSpec`] records without allocating any [`Mob`] or [`Fight`] unit at
//! the streaming boundary. When a player enters a camp's bubble, [`Host::materialize_camp`]
//! pops recycled slots from `Host::free_units` (only growing `Fight::units`
//! when the pool is empty). Once idle and out of range,
//! [`Host::dematerialize_camp`] records any finite respawn timers in
//! `Host::dead_timers`, unbinds spots/patrols/fixtures, parks the `Fight` unit
//! into an empty placeholder, and returns the `UnitId` to `Host::free_units`.

use super::named::{camp_seed, roll as named_roll, WAKE_ROLL_S};
use super::hangs::Hangs;
use super::sleep::WATCH_WAKE;
use super::{Event, Host, LifeLook, Mob, Spot};
use crate::encounters::Camp;
use solvane_base::flat;
use solvane_rules::world_rules::{LifeAct, SpotKind};
use solvane_rules::{Side, UnitId};
use std::collections::BTreeSet;

/// Spatial cell size (m) indexing sleepy camps for O(nearby) wake checks.
pub const CAMP_CELL_M: f32 = 128.0;

/// Grid cell coordinates of world `(x, z)` in [`CAMP_CELL_M`] steps.
#[inline]
pub(super) fn camp_cell(x: f32, z: f32) -> (i32, i32) {
    (
        (x / CAMP_CELL_M).floor() as i32,
        (z / CAMP_CELL_M).floor() as i32,
    )
}

/// Deterministic 64-bit hash for `(camp_id, slot)` independent of recycled `UnitId`.
pub(super) fn camp_slot_seed(id: &str, slot: usize) -> u64 {
    camp_seed(id) ^ (slot as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// Persistent named-rare / placeholder pair state for a lazy sleepy camp.
#[derive(Clone, Debug)]
pub(super) struct LazyNamedPair {
    pub named_slot: usize,
    pub placeholder_slot: usize,
    pub active_is_named: bool,
    pub last_roll_span: Option<u64>,
}

/// Grounded, validated spawn recipe for one lazy sleepy camp.
/// Mutate only via `host_spawner.rs`.
#[derive(Clone, Debug)]
pub(super) struct CampSpec {
    pub homes: Vec<[f32; 3]>,
    pub yaws: Vec<f32>,
    pub looks: Vec<LifeLook>,
    pub has_site_life: bool,
    pub has_perches: bool,
    pub named_pairs: Vec<LazyNamedPair>,
    /// The ground along each soldier's lane at a front (host_front.rs).
    pub marches: Vec<Vec<f32>>,
    pub indexed_cells: Vec<(i32, i32)>,
}

/// Pure output of a population worker. Installing this cannot fail halfway.
pub(super) struct Prepared {
    pub camp: Camp,
    spec: CampSpec,
    factions: BTreeSet<String>,
    patrol: Option<super::patrol::PatrolWalk>,
    spots: Vec<Spot>,
}

/// Move only this camp's exceptions. Ignore stale slots in an older save.
fn move_deadlines(
    from: &mut std::collections::BTreeMap<(String, usize), f32>,
    to: &mut std::collections::BTreeMap<(String, usize), f32>,
    camp: &Camp,
    now: f32,
) {
    if from.is_empty() {
        return;
    }
    let keys: Vec<_> = from
        .range((camp.id.clone(), 0)..=(camp.id.clone(), usize::MAX))
        .map(|(key, _)| key.clone())
        .collect();
    for key in keys {
        if let Some(at) = from.remove(&key) {
            if at > now && key.1 < camp.mobs.len() {
                to.insert(key, at);
            }
        }
    }
}

impl Host {
    /// Whether camp `c` uses lazy materialization (`CampSpec`).
    pub(super) fn is_lazy_camp(&self, c: usize) -> bool {
        self.camp_specs.contains_key(&c)
    }

    /// Whether slot `(c, variant)` belongs to a lazy named-rare pair.
    pub(super) fn is_lazy_named_slot(&self, c: usize, variant: usize) -> bool {
        self.camp_specs.get(&c).is_some_and(|spec| {
            spec.named_pairs
                .iter()
                .any(|p| p.named_slot == variant || p.placeholder_slot == variant)
        })
    }

    /// If `(c, variant)` is the named rare of a lazy pair, returns its placeholder slot.
    pub(super) fn lazy_named_placeholder(&self, c: usize, variant: usize) -> Option<usize> {
        self.camp_specs.get(&c).and_then(|spec| {
            spec.named_pairs
                .iter()
                .find(|p| p.named_slot == variant)
                .map(|p| p.placeholder_slot)
        })
    }

    /// If `(c, variant)` is the placeholder of a lazy pair, returns its named slot.
    pub(super) fn lazy_placeholder_named(&self, c: usize, variant: usize) -> Option<usize> {
        self.camp_specs.get(&c).and_then(|spec| {
            spec.named_pairs
                .iter()
                .find(|p| p.placeholder_slot == variant)
                .map(|p| p.named_slot)
        })
    }

    /// Indexes camp `c` into `self.camp_cells` for each unique cell in `cells`.
    pub(super) fn index_camp_cells(&mut self, c: usize, cells: Vec<(i32, i32)>) {
        let mut unique = Vec::new();
        for cell in cells {
            if !unique.contains(&cell) {
                unique.push(cell);
                let bucket = self.camp_cells.entry(cell).or_default();
                if !bucket.contains(&c) {
                    bucket.push(c);
                }
            }
        }
        if let Some(spec) = self.camp_specs.get_mut(&c) {
            spec.indexed_cells = unique;
        }
    }

    /// Updates the spatial cell of a patrol camp after it moves and goes to sleep.
    pub(super) fn refresh_patrol_cell(&mut self, c: usize) {
        let Some(at) = self.patrols.get(&c).filter(|_| self.camps[c].crew.is_none()).map(|p| p.at) else {
            return;
        };
        let cell = camp_cell(at[0], at[2]);
        let old = self
            .camp_specs
            .get(&c)
            .map(|s| s.indexed_cells.clone())
            .unwrap_or_default();
        if old.as_slice() == [cell] {
            return;
        }
        for prev in old {
            if let Some(bucket) = self.camp_cells.get_mut(&prev) {
                bucket.retain(|&id| id != c);
                if bucket.is_empty() {
                    self.camp_cells.remove(&prev);
                }
            }
        }
        self.index_camp_cells(c, vec![cell]);
    }

    /// Returns candidate sleepy camp indices: all currently awake camps plus
    /// every camp indexed in cells within `radius_m` of any living player.
    pub(super) fn camps_in_bubble(&self, players: &[[f32; 3]], radius_m: f32) -> BTreeSet<usize> {
        let mut out: BTreeSet<usize> = self.awake_camps.iter().copied().collect();
        if players.is_empty() || self.camp_cells.is_empty() {
            return out;
        }
        let r = (radius_m / CAMP_CELL_M).ceil() as i32;
        for p in players {
            let (cx, cz) = camp_cell(p[0], p[2]);
            for dx in -r..=r {
                for dz in -r..=r {
                    if let Some(bucket) = self.camp_cells.get(&(cx + dx, cz + dz)) {
                        out.extend(bucket.iter().copied());
                    }
                }
            }
        }
        out
    }

    /// Registers one sleepy camp lazily without allocating any `Mob` or `Fight` unit.
    pub fn register_sleepy_camp(
        &mut self,
        camp: Camp,
        spots: Option<Vec<Spot>>,
        looks: Vec<LifeLook>,
        floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
    ) -> Result<usize, String> {
        let prepared = Self::prepare_camp(self.rules, camp, spots, looks, floor)?;
        Ok(self.install_camp(prepared))
    }

    pub(super) fn prepare_camp(
        rules: &solvane_rules::Rules,
        mut camp: Camp,
        spots: Option<Vec<Spot>>,
        looks: Vec<LifeLook>,
        floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
    ) -> Result<Prepared, String> {
        let mut factions = BTreeSet::new();
        if looks.len() != camp.mobs.len() {
            return Err(format!(
                "camp {}: {} looks for {} mobs",
                camp.id,
                looks.len(),
                camp.mobs.len()
            ));
        }
        let patrol = camp
            .patrol
            .as_ref()
            .map(|p| Self::prepare_patrol(&camp, p, &floor, &looks))
            .transpose()?;
        let (mut homes, mut yaws) = (
            Vec::with_capacity(camp.mobs.len()),
            Vec::with_capacity(camp.mobs.len()),
        );
        for (i, m) in camp.mobs.iter().enumerate() {
            let ([x, z], near) = camp.home(i);
            let y = match m.perch_y {
                Some(py) => py,
                None => floor(x, z, near).map_err(|e| camp.floor_error(i, e))?,
            };
            let faction =
                Self::validate_camp_mob(rules, &camp.id, &m.creature, camp.is_watch())?;
            if let Some(f) = faction {
                factions.insert(f);
            }
            homes.push([x, y, z]);
            yaws.push(m.yaw_deg);
        }
        let named_pairs = Self::build_lazy_named_pairs(rules, &camp)?;
        for [x, y, z] in camp.crew.iter_mut().flat_map(|p| &mut p.posts) {
            *y = floor(*x, *z, Some(*y)).map_err(|e| format!("crew of {}: no floor at {x}, {z}: {e}", camp.id))?;
        }
        Self::ground_roam(rules, &mut camp, &floor);
        let marches = match &camp.front {
            Some(post) => super::front::marches(&post.lanes, &floor)?,
            None => Vec::new(),
        };

        let has_site_life = spots.is_some();
        let has_perches = !has_site_life && !camp.perches.is_empty();
        let spots = if let Some(site_spots) = spots {
            for m in &camp.mobs {
                if !rules.ai.camp_life.roles.contains_key(&m.role) {
                    return Err(format!(
                        "camp {}: ai.json camp_life has no role {} ({})",
                        camp.id, m.role, m.creature
                    ));
                }
            }
            site_spots
        } else if has_perches {
            let perch_spots: Vec<Spot> = camp
                .perches
                .iter()
                .map(|p| Spot::new(SpotKind::Perch, p.at, p.yaw_deg))
                .collect();
            for i in 0..homes.len() {
                let s = &perch_spots[i % perch_spots.len()];
                homes[i] = s.at;
                yaws[i] = s.yaw_deg;
            }
            perch_spots
        } else {
            Vec::new()
        };
        Ok(Prepared {
            camp,
            factions,
            patrol,
            spots,
            spec: CampSpec {
                homes,
                yaws,
                looks,
                has_site_life,
                has_perches,
                named_pairs,
                marches,
                indexed_cells: Vec::new(),
            },
        })
    }

    pub(super) fn install_camp(&mut self, ready: Prepared) -> usize {
        let Prepared {
            camp,
            factions,
            patrol,
            spots,
            mut spec,
        } = ready;
        for faction in factions {
            self.watch_team(&faction);
        }
        let now = self.time_s();
        move_deadlines(&mut self.cold_dead, &mut self.dead_timers, &camp, now);
        if let Some(pairs) = self.cold_named.remove(&camp.id) {
            spec.named_pairs = pairs;
        }
        // Older saves can use the named twin's slot instead of the placeholder.
        for pair in &mut spec.named_pairs {
            if let Some(t) = self.dead_timers.remove(&(camp.id.clone(), pair.named_slot)) {
                self.dead_timers
                    .insert((camp.id.clone(), pair.placeholder_slot), t);
            }
            if self
                .dead_timers
                .contains_key(&(camp.id.clone(), pair.placeholder_slot))
            {
                pair.active_is_named = false;
            }
        }
        let c = if let Some(reused) = self.free_camps.pop() {
            self.evicted_camps.remove(&reused);
            if let Some(g) = self.camp_gens.get_mut(reused) {
                *g = g.wrapping_add(1);
            }
            reused
        } else {
            self.camp_gens.push(0);
            self.camps.len()
        };
        if self.camp_spots.len() <= c && !spots.is_empty() {
            self.camp_spots.resize(c + 1, vec![]);
        }
        if c < self.camp_spots.len() {
            self.camp_spots[c] = spots;
        }
        let is_watch = camp.watch.is_some();
        let camp_at = camp.at;
        let camp_id = camp.id.clone();
        if c < self.camps.len() {
            self.camps[c] = camp;
        } else {
            self.camps.push(camp);
        }
        self.camp_ids.insert(camp_id, c);
        if let Some(patrol) = patrol {
            self.patrols.insert(c, patrol);
        }
        self.beat_installed(c);
        let cells = if is_watch {
            spec.homes.iter().map(|h| camp_cell(h[0], h[2])).collect()
        } else if let Some(p) = self.patrols.get(&c) {
            vec![camp_cell(p.at[0], p.at[2])]
        } else {
            vec![camp_cell(camp_at[0], camp_at[1])]
        };
        let cells = self.crew_cells(c).unwrap_or(cells);
        self.camp_specs.insert(c, spec);
        self.index_camp_cells(c, cells);
        self.crew_installed(c);
        self.captives_installed(c);
        self.set_camp_asleep(c, true);
        c
    }

    pub(super) fn can_evict_sleepy_camp(&self, c: usize) -> bool {
        self.camp_live(c)
            && self.is_lazy_camp(c)
            && self.camp_asleep(c)
            && self.camp_mobs.get(&c).is_none_or(Vec::is_empty)
    }

    /// Evicts a dematerialized lazy camp slot `c` and returns its index to
    /// `Host::free_camps` for reuse (Issue #705 Phase 3).
    ///
    /// Preserves any unexpired `dead_timers` keyed by `(camp.id, slot)`.
    /// Returns `false` if the camp is not live, not lazy, not asleep, or still
    /// holds any materialized mobs/corpses.
    pub fn evict_sleepy_camp(&mut self, c: usize) -> bool {
        if !self.can_evict_sleepy_camp(c) {
            return false;
        }
        if let Some(spec) = self.camp_specs.remove(&c) {
            // Keep only rare-roll exceptions through re-entry, never a patrol
            // cursor, a grounded home, appearance data or a live mob.
            if !spec.named_pairs.is_empty() {
                let initial = named_roll(camp_seed(&self.camps[c].id), 0)
                    < self.named_chance_for(self.camps[c].y.is_some());
                if spec
                    .named_pairs
                    .iter()
                    .any(|p| p.last_roll_span.is_some() || p.active_is_named != initial)
                {
                    self.cold_named
                        .insert(self.camps[c].id.clone(), spec.named_pairs);
                }
            }
            for cell in spec.indexed_cells {
                if let Some(bucket) = self.camp_cells.get_mut(&cell) {
                    bucket.retain(|&id| id != c);
                    if bucket.is_empty() {
                        self.camp_cells.remove(&cell);
                    }
                }
            }
        }
        self.sleepy.remove(&c);
        self.awake_camps.remove(&c);
        self.patrols.remove(&c);
        self.alarms.remove(&c);
        if c < self.camp_spots.len() {
            self.camp_spots[c].clear();
        }
        let now = self.time_s();
        move_deadlines(
            &mut self.dead_timers,
            &mut self.cold_dead,
            &self.camps[c],
            now,
        );
        let old_id = std::mem::take(&mut self.camps[c].id);
        if self.camp_ids.get(&old_id) == Some(&c) {
            self.camp_ids.remove(&old_id);
        }
        self.camps[c] = Camp::evicted();
        if let Some(g) = self.camp_gens.get_mut(c) {
            *g = g.wrapping_add(1);
        }
        self.evicted_camps.insert(c);
        self.free_camps.push(c);
        true
    }

    fn validate_camp_mob(
        rules: &solvane_rules::Rules,
        camp_id: &str,
        creature: &str,
        is_watch: bool,
    ) -> Result<Option<String>, String> {
        let faction = if let Ok(b) = rules.boss(creature) {
            b.faction.clone()
        } else if rules.mobs.sources.kinds.contains_key(creature) {
            None
        } else {
            rules
                .creature(creature)
                .map_err(|e| e.to_string())?
                .faction
                .clone()
        };
        if is_watch && faction.is_none() {
            return Err(format!(
                "camp {camp_id}: the watch's {creature} has no faction"
            ));
        }
        Ok(if is_watch { faction } else { None })
    }

    fn build_lazy_named_pairs(
        rules: &solvane_rules::Rules,
        camp: &Camp,
    ) -> Result<Vec<LazyNamedPair>, String> {
        let mut pairs: Vec<LazyNamedPair> = Vec::with_capacity(camp.named.len());
        let chance = Self::named_chance_in(rules, camp.y.is_some());
        for &[n, p] in &camp.named {
            if n >= camp.mobs.len() || p >= camp.mobs.len() {
                return Err(format!(
                    "camp {}: named [{n}, {p}] are not both its mobs",
                    camp.id
                ));
            }
            if n == p
                || pairs
                    .iter()
                    .any(|q| q.placeholder_slot == p || q.named_slot == p)
            {
                return Err(format!(
                    "camp {}: mob {p} cannot be a placeholder twice",
                    camp.id
                ));
            }
            let active_is_named = named_roll(camp_seed(&camp.id), 0) < chance;
            pairs.push(LazyNamedPair {
                named_slot: n,
                placeholder_slot: p,
                active_is_named,
                last_roll_span: None,
            });
        }
        Ok(pairs)
    }

    /// Respawn wait (s) for slot `slot` of camp `c` without needing a materialized `Mob`.
    pub(super) fn slot_respawn_wait(&self, c: usize, slot: usize) -> f32 {
        let r = &self.rules.ai.respawn;
        let Some(camp) = self.camps.get(c) else {
            return 360.0;
        };
        let Some(cm) = camp.mobs.get(slot) else {
            return 360.0;
        };
        let (rank, boss) = if let Ok(b) = self.rules.boss(&cm.creature) {
            (b.rank, true)
        } else if let Ok(def) = self.rules.creature(&cm.creature) {
            (def.rank, false)
        } else {
            return 360.0;
        };
        let underground = camp.y.is_some();
        if let Some(p) = camp.front.as_ref().filter(|p| slot < p.lanes.len()) {
            super::CORPSE_S + p.wave_s
        } else if camp.crosses {
            super::great::DEAD_S
        } else if boss {
            r.boss
        } else if underground {
            r.dungeon.get(&rank).copied().unwrap_or(1080.0)
        } else if camp.starter {
            r.starter
        } else {
            r.outdoor.get(&rank).copied().unwrap_or(360.0)
        }
    }

    /// Rolls wake-time named rare spawns for lazy camp `c` (at most once per
    /// `WAKE_ROLL_S`, skipping underground on span 0).
    fn lazy_named_wake(&mut self, c: usize) {
        let now = self.time_s();
        let span = (now / WAKE_ROLL_S).floor() as u64;
        let Some(camp) = self.camps.get(c) else {
            return;
        };
        let underground = camp.y.is_some();
        let camp_id = camp.id.clone();
        let chance = self.named_chance_for(underground);
        let mut dead: Vec<usize> = self
            .dead_timers
            .iter()
            .filter(|((cid, _), &t)| cid == &camp_id && t > now)
            .map(|((_, slot), _)| *slot)
            .collect();
        // A placeholder with unclaimed loot still occupies its named pair.
        dead.extend(
            self.camp_mobs
                .get(&c)
                .into_iter()
                .flatten()
                .filter_map(|u| self.mobs.get(u))
                .filter(|m| m.dead_since.is_some())
                .map(|m| m.variant),
        );
        let Some(spec) = self.camp_specs.get_mut(&c) else {
            return;
        };
        for pair in &mut spec.named_pairs {
            if pair.active_is_named || dead.contains(&pair.placeholder_slot) {
                continue;
            }
            if pair.last_roll_span == Some(span) {
                continue;
            }
            pair.last_roll_span = Some(span);
            if underground && span == 0 {
                continue;
            }
            let key = camp_slot_seed(&camp_id, pair.placeholder_slot) ^ 0x5eed;
            if named_roll(key, span + 1) < chance {
                pair.active_is_named = true;
            }
        }
    }

    /// Materializes every active, non-dead slot of lazy camp `c` using the
    /// recycled unit pool.
    pub(super) fn materialize_camp(&mut self, c: usize) {
        let now = self.time_s();
        let Some(camp) = self.camps.get(c) else {
            return;
        };
        let camp_id = camp.id.clone();
        let mob_count = camp.mobs.len();
        self.dead_timers
            .retain(|(cid, _), &mut due| cid != &camp_id || due > now);
        self.lazy_named_wake(c);
        let pairs = self
            .camp_specs
            .get(&c)
            .map(|s| s.named_pairs.clone())
            .unwrap_or_default();
        let mut slots = Vec::with_capacity(mob_count);
        for variant in 0..mob_count {
            if let Some(pair) = pairs
                .iter()
                .find(|p| p.named_slot == variant || p.placeholder_slot == variant)
            {
                let active = if pair.active_is_named {
                    pair.named_slot
                } else {
                    pair.placeholder_slot
                };
                if variant != active {
                    continue;
                }
                if self
                    .dead_timers
                    .contains_key(&(camp_id.clone(), pair.placeholder_slot))
                {
                    continue;
                }
            } else if self.dead_timers.contains_key(&(camp_id.clone(), variant)) {
                continue;
            }
            slots.push(variant);
        }
        for variant in slots {
            if !self.slot_is_materialized(c, variant) {
                self.materialize_slot(c, variant);
            }
        }
    }

    pub(super) fn slot_is_materialized(&self, c: usize, variant: usize) -> bool {
        self.camp_mobs.get(&c).is_some_and(|units| {
            units
                .iter()
                .any(|u| self.mobs.get(u).is_some_and(|m| m.variant == variant))
        })
    }

    /// Materializes one slot `(c, variant)` of a lazy camp into a recycled
    /// (or newly allocated) `UnitId`.
    pub(super) fn materialize_slot(&mut self, c: usize, variant: usize) -> Option<UnitId> {
        if !self.road_slot_out(c) || !self.mimic_out(c) || !self.crew_slot_out(c, variant) || !self.nest_slot_out(c, variant) || self.captives_away(c) {
            return None;
        }
        let cm = self.camps.get(c)?.mobs.get(variant)?.clone();
        if cm.from.is_some_and(|from| from > self.crew_density()) {
            return None;
        }
        let is_watch = self.camps[c].is_watch();
        let post = self.camps[c].side.clone();
        let side = self.side_at(post.as_ref());
        let underground = self.camps[c].y.is_some();
        let spec = self.camp_specs.get(&c)?;
        let (mut home, mut home_yaw) = (spec.homes[variant], spec.yaws[variant]);
        if let Some(p) = self.patrols.get(&c) {
            if let Some(offset) = p.slot_offset(variant) {
                home = p.place_of(offset);
                home_yaw = p.yaw_deg;
            }
        }
        let look = spec.looks[variant].clone();
        let has_site_life = spec.has_site_life;
        let has_perches = spec.has_perches;

        let (sheet, name, rank, faction, boss, seabed) =
            match self.build_mob_sheet(&cm.creature, cm.level) {
                Ok(made) => made,
                Err(e) => {
                    crate::glog!("solvane: camp {c} stands without {}: {e}", cm.creature);
                    return None;
                }
            };
        let level = sheet.level;
        let team = self.team_for(faction.as_deref(), is_watch, side);
        let unit = if let Some(u) = self.free_units.pop() {
            self.parked_slots.remove(&u);
            self.fight.recycle_unit(u, sheet, Side::Mobs, home);
            u
        } else {
            self.fight.add_unit_at(sheet, Side::Mobs, home)
        };
        self.fight.set_team(unit, team);
        self.mobs.insert(Mob {
            source: self.rules.mobs.sources.kinds.contains_key(&cm.creature),
            creature: cm.creature.clone(),
            name,
            level,
            rank,
            boss,
            seabed,
            underground,
            perched: cm.perch_y.is_some(),
            lantern: self.camps[c].lights_the_way(variant),
            hangs: Hangs::of(&cm),
            unit,
            camp: c,
            variant,
            home,
            home_yaw,
            feet: home,
            yaw_deg: home_yaw,
            returning: false,
            dead_since: None,
            gone: super::mobs::Gone::from_the_start(false),
            respawn_at: 0.0,
            hurt_at: -1e9,
            fight_from: home,
            speed_mps: 0.0,
            wild: None,
            act: LifeAct::Idle,
            life: None,
            faction,
            veteran: None,
            arms: None,
            aloft: false,
            wing: None,
            water: None,
            flung: false,
            girth_m: super::host_room::PERSON_M,
            aside: Default::default(),
            snag: Default::default(),
        });
        self.camp_mobs.entry(c).or_default().push(unit);
        self.fight.set_alarmed(unit, self.alarm_up(c));
        self.bind_fixture_actor(&cm.creature, unit);

        if let Some((at, yaw)) = self.patrol_bind_unit(c, variant, unit) {
            self.fight.set_pos(unit, at);
            if let Some(m) = self.mobs.get_mut(&unit) {
                m.home = at;
                m.home_yaw = yaw;
                m.feet = at;
                m.yaw_deg = yaw;
            }
        } else if has_site_life {
            // It stands where it spawned then, with no camp life.
            if let Err(e) = self.settle_mob_in_camp(c, unit, cm.role.clone(), look.clone()) {
                crate::glog!("solvane: {e}");
            }
        } else if has_perches {
            if let Some(spots) = self.camp_spots.get_mut(c) {
                if !spots.is_empty() {
                    let si = variant % spots.len();
                    if spots[si].by.is_none() {
                        spots[si].by = Some(unit);
                    }
                }
            }
        }

        self.walk_paces.insert(unit, look.walk_mps);
        if self.mobs[&unit].source {
            // The fight never moves it or picks anything for it to do.
            self.fight.set_controlled(unit, true);
        } else if let Err(e) = self.roll_veteran(unit, 0) {
            crate::glog!("solvane: veteran {unit}: {e}");
        }
        self.take_up_arms(unit);
        self.respawned.push(unit);
        self.emit(Event::MobSpawned { unit });
        self.lies_on_the_road(c, unit);
        Some(unit)
    }

    /// Loot stays accessible until fade, without keeping the living camp awake.
    pub(super) fn dematerialize_camp(&mut self, c: usize) {
        let units = self.camp_mobs.get(&c).cloned().unwrap_or_default();
        for u in units {
            if !self.corpses.contains_key(&u) {
                self.dematerialize_unit(c, u, true);
            }
        }
        self.refresh_patrol_cell(c);
    }

    /// Dematerializes one materialized unit `u` of lazy camp `c` back into
    /// `Host::free_units`, recording any finite respawn timer in `dead_timers`.
    pub(super) fn dematerialize_unit(&mut self, c: usize, u: UnitId, record_timer: bool) {
        let now = self.time_s();
        let was_visible = if let Some(m) = self.mobs.get(&u) {
            if record_timer && !self.road_dead(c) {
                if let Some(died) = m.dead_since {
                    let timer_slot = self
                        .lazy_named_placeholder(c, m.variant)
                        .unwrap_or(m.variant);
                    let respawn_at = if m.gone() {
                        m.respawn_at
                    } else {
                        died + self.slot_respawn_wait(c, timer_slot)
                    };
                    if respawn_at.is_finite() && respawn_at > now {
                        if let Some(spec) = self.camp_specs.get_mut(&c) {
                            if let Some(pair) = spec
                                .named_pairs
                                .iter_mut()
                                .find(|p| p.named_slot == m.variant)
                            {
                                pair.active_is_named = false;
                            }
                        }
                        if let Some(camp) = self.camps.get(c) {
                            if !camp.id.is_empty() {
                                self.dead_timers
                                    .insert((camp.id.clone(), timer_slot), respawn_at);
                            }
                        }
                    }
                }
            }
            !m.gone()
        } else {
            return;
        };
        self.release_camp_spot(c, u);
        self.patrol_unbind_unit(c, u);
        self.roams.remove(&u);
        self.walk_paces.remove(&u);
        self.routes.clear(u);
        self.dozing.remove(&u);
        self.held.remove(&u);
        self.corpses.remove(&u);
        self.warned.retain(|(mob, _), _| *mob != u);
        self.unbind_fixture_actor(u);
        for p in self.players.values() {
            if self.fight.unit(p.unit).target() == Some(u) {
                self.fight.clear_target(p.unit);
            }
        }
        self.mobs.remove(u);
        if let Some(list) = self.camp_mobs.get_mut(&c) {
            list.retain(|&id| id != u);
            if list.is_empty() {
                self.camp_mobs.remove(&c);
            }
        }
        self.park_unit(u);
        self.free_units.push(u);
        if was_visible {
            self.emit(Event::MobGone { unit: u });
        }
    }

    /// Handles a lazy camp's faded named rare (starts the placeholder's timer
    /// and parks the rare's slot). Returns true if handled as a lazy named rare.
    pub(super) fn lazy_named_faded(&mut self, u: UnitId, died: f32) -> bool {
        let Some(m) = self.mobs.get(&u) else {
            return false;
        };
        let (c, variant) = (m.camp, m.variant);
        let Some(p_slot) = self.lazy_named_placeholder(c, variant) else {
            return false;
        };
        let wait = self.slot_respawn_wait(c, p_slot);
        if let Some(spec) = self.camp_specs.get_mut(&c) {
            if let Some(pair) = spec
                .named_pairs
                .iter_mut()
                .find(|p| p.named_slot == variant)
            {
                pair.active_is_named = false;
            }
        }
        if let Some(camp) = self.camps.get(c) {
            if !camp.id.is_empty() {
                self.dead_timers
                    .insert((camp.id.clone(), p_slot), died + wait);
            }
        }
        // MobGone was already emitted when the corpse faded; park cleanly.
        self.dematerialize_unit(c, u, false);
        true
    }

    /// Handles a lazy camp placeholder whose respawn timer expired while awake:
    /// rolls for its named rare and swaps slots if the rare wins. Returns true
    /// if the named rare replaced the placeholder.
    pub(super) fn lazy_placeholder_turn(&mut self, u: UnitId) -> bool {
        let Some(m) = self.mobs.get(&u) else {
            return false;
        };
        let (c, variant, underground) = (m.camp, m.variant, m.underground);
        let Some(n_slot) = self.lazy_placeholder_named(c, variant) else {
            return false;
        };
        let chance = self.named_chance_for(underground);
        let key = camp_slot_seed(&self.camps[c].id, variant);
        if named_roll(key, self.tick) >= chance {
            return false;
        }
        if let Some(spec) = self.camp_specs.get_mut(&c) {
            if let Some(pair) = spec
                .named_pairs
                .iter_mut()
                .find(|p| p.placeholder_slot == variant)
            {
                pair.active_is_named = true;
            }
        }
        self.dematerialize_unit(c, u, false);
        self.materialize_slot(c, n_slot);
        true
    }

    /// Only resident camps participate. Cold deadlines are compared on arrival.
    pub(super) fn tick_dead_timers(&mut self, now: f32) {
        if self.dead_timers.is_empty() {
            return;
        }
        let due: Vec<(String, usize)> = self
            .dead_timers
            .iter()
            .filter(|(_, &at)| now >= at)
            .map(|((cid, slot), _)| (cid.clone(), *slot))
            .collect();
        if due.is_empty() {
            return;
        }
        let players: Vec<_> = self.population_players().map(|(_, p)| p.feet).collect();
        for (camp_id, slot) in due {
            self.dead_timers.remove(&(camp_id.clone(), slot));
            let Some(&c) = self.camp_ids.get(&camp_id) else {
                continue;
            };
            if self.camp_asleep(c) || !self.is_lazy_camp(c) {
                continue;
            }
            let is_watch = self.camps.get(c).is_some_and(|camp| camp.watch.is_some());
            if is_watch && self.may_sleep(c) {
                let home = self.camp_slot_home(c, slot).0;
                if !players.iter().any(|p| flat::dist(*p, home) < WATCH_WAKE) {
                    continue;
                }
            }
            let spawn_slot = if let Some(n_slot) = self.lazy_placeholder_named(c, slot) {
                let underground = self.camps[c].y.is_some();
                let chance = self.named_chance_for(underground);
                let key = camp_slot_seed(&self.camps[c].id, slot);
                let is_named = named_roll(key, self.tick) < chance;
                if let Some(spec) = self.camp_specs.get_mut(&c) {
                    if let Some(pair) = spec
                        .named_pairs
                        .iter_mut()
                        .find(|p| p.placeholder_slot == slot)
                    {
                        pair.active_is_named = is_named;
                    }
                }
                if is_named {
                    n_slot
                } else {
                    slot
                }
            } else {
                slot
            };
            if !self.slot_is_materialized(c, spawn_slot) {
                self.materialize_slot(c, spawn_slot);
            }
        }
    }

    /// Whether slot `(camp, variant)` is currently dead on a respawn timer.
    pub fn camp_slot_dead(&self, camp: usize, variant: usize) -> bool {
        let now = self.time_s();
        let key = self
            .lazy_named_placeholder(camp, variant)
            .unwrap_or(variant);
        if let Some(c) = self.camps.get(camp) {
            if !c.id.is_empty()
                && self
                    .dead_timers
                    .get(&(c.id.clone(), key))
                    .is_some_and(|&at| at > now)
            {
                return true;
            }
        }
        self.camp_mobs.get(&camp).is_some_and(|units| {
            units.iter().any(|u| {
                self.mobs.get(u).is_some_and(|m| {
                    m.variant == variant && m.dead_since.is_some() && !self.dozing.contains(u)
                })
            })
        })
    }

    /// Grounded home position and initial facing yaw for `(camp, variant)`.
    pub fn camp_slot_home(&self, camp: usize, variant: usize) -> ([f32; 3], f32) {
        if let Some(spec) = self.camp_specs.get(&camp) {
            if let (Some(&h), Some(&y)) = (spec.homes.get(variant), spec.yaws.get(variant)) {
                return (h, y);
            }
        }
        if let Some(units) = self.camp_mobs.get(&camp) {
            for u in units {
                if let Some(m) = self.mobs.get(u) {
                    if m.variant == variant {
                        return (m.home, m.home_yaw);
                    }
                }
            }
        }
        let Some(c) = self.camps.get(camp) else {
            return ([0.0; 3], 0.0);
        };
        let Some(m) = c.mobs.get(variant) else {
            return ([c.at[0], c.y.unwrap_or(0.0), c.at[1]], 0.0);
        };
        let ([x, z], near) = c.home(variant);
        ([x, near.unwrap_or(0.0), z], m.yaw_deg)
    }

    /// Whether `(camp, variant)` should be shown as a distant far body right now:
    /// asleep (not materialized or dozing), not dead, not the held half of a named pair.
    pub fn camp_slot_asleep_visible(&self, camp: usize, variant: usize) -> bool {
        if !self.camp_live(camp) {
            return false;
        }
        if let Some(spec) = self.camp_specs.get(&camp) {
            for pair in &spec.named_pairs {
                if pair.named_slot == variant && !pair.active_is_named {
                    return false;
                }
                if pair.placeholder_slot == variant && pair.active_is_named {
                    return false;
                }
            }
            if self.camp_slot_dead(camp, variant) {
                return false;
            }
            !self.slot_is_materialized(camp, variant)
        } else {
            self.camp_mobs.get(&camp).is_some_and(|units| {
                units.iter().any(|u| {
                    self.mobs.get(u).is_some_and(|m| {
                        m.variant == variant && self.dozing.contains(u) && !self.held.contains(u)
                    })
                })
            })
        }
    }
}
