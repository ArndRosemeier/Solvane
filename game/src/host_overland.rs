//! Host-only on-demand overland cell streamer (`128 m × 128 m`) for Issue #705 Phase 3.
//!
//! Evaluates [`OverlandGuidelines`] cells within [`CELL_LOAD_M`] of the union of
//! all living connected players (singleplayer and co-op), registers their sleepy
//! camps via [`Host::register_sleepy_camp`], and evicts dematerialized cells once
//! every living player is past [`CELL_UNLOAD_M`] via [`Host::evict_sleepy_camp`].
//!
//! Guests never run `OverlandStreamer`; they receive replicated awake mobs via
//! `host_net.rs`.

use super::{Host, LifeLook};
use crate::camps::life_look_for;
use crate::encounters::CreatureLooks;
use crate::life_camps::camp_from_planned;
use solvane_areas::continent::Continent;
use solvane_areas::life::LifeLand;
use solvane_areas::overland_cells::{
    overland_cell, overland_cell_center, OverlandGuidelines, OVERLAND_CELL_M,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Radius (m) around any living player within which overland cells stream in
/// (covers `far_life::FAR_M = 700 m` so silhouettes populate seamlessly).
pub const CELL_LOAD_M: f32 = 768.0;

/// Hysteresis eviction radius (m): once every living player is further than
/// this from a loaded cell's centre and all its camps are asleep, evict them.
pub const CELL_UNLOAD_M: f32 = 960.0;

/// Safe-arrival guard (m): when a cell loads for the first time while a player
/// is already inside it (login or teleport), skip camps whose centre falls
/// within this radius of any living player so packs never pop on top of them.
pub const SAFE_ARRIVAL_M: f32 = 45.0;

/// Maximum newly evaluated overland cells per frame during live play so
/// teleports never hitch the main thread.
pub const MAX_CELLS_PER_TICK: usize = 6;

/// Canonical host-side driver for 128 m overland guideline cell streaming.
pub struct OverlandStreamer {
    guidelines: Arc<OverlandGuidelines>,
    continent: Arc<Continent>,
    land: Arc<dyn LifeLand + Send + Sync>,
    looks: CreatureLooks,
    /// Loaded overland cell -> camp indices currently registered on `Host`.
    /// Mutate only via `OverlandStreamer::sync_with_players`.
    loaded: BTreeMap<(i32, i32), Vec<usize>>,
}

impl OverlandStreamer {
    pub fn new(
        guidelines: Arc<OverlandGuidelines>,
        continent: Arc<Continent>,
        land: Arc<dyn LifeLand + Send + Sync>,
        looks: CreatureLooks,
    ) -> Self {
        Self {
            guidelines,
            continent,
            land,
            looks,
            loaded: BTreeMap::new(),
        }
    }

    /// Number of overland cells currently loaded (including empty water/town cells).
    pub fn loaded_cells(&self) -> usize {
        self.loaded.len()
    }

    /// Number of overland camp specs currently registered in `Host`.
    pub fn loaded_camps(&self) -> usize {
        self.loaded.values().map(Vec::len).sum()
    }

    /// Synchronously fills the full [`CELL_LOAD_M`] ring around `centers`
    /// (used once during startup behind the loading screen).
    pub fn fill_around(
        &mut self,
        host: &mut Host,
        centers: &[[f32; 3]],
        floor: &dyn Fn(f32, f32, Option<f32>) -> Result<f32, String>,
    ) -> Result<usize, String> {
        self.sync_with_players(host, centers, floor, usize::MAX)
    }

    /// Streams overland cells in/out around all living players currently in `host`
    /// (singleplayer and co-op union), loading at most `max_new_cells` new cells.
    pub fn sync(
        &mut self,
        host: &mut Host,
        floor: &dyn Fn(f32, f32, Option<f32>) -> Result<f32, String>,
        max_new_cells: usize,
    ) -> Result<usize, String> {
        if host.is_mirror() {
            return Ok(0);
        }
        let players: Vec<[f32; 3]> = host
            .players()
            .filter(|(_, p)| p.dead_since.is_none())
            .map(|(_, p)| p.feet)
            .collect();
        if players.is_empty() {
            return Ok(0);
        }
        self.sync_with_players(host, &players, floor, max_new_cells)
    }

    fn sync_with_players(
        &mut self,
        host: &mut Host,
        players: &[[f32; 3]],
        floor: &dyn Fn(f32, f32, Option<f32>) -> Result<f32, String>,
        max_new_cells: usize,
    ) -> Result<usize, String> {
        if players.is_empty() {
            return Ok(0);
        }
        self.evict_distant_cells(host, players);
        if max_new_cells == 0 {
            return Ok(0);
        }
        let todo = self.missing_cells_nearest_first(players, max_new_cells);
        let mut added = 0usize;
        for (cx, cz) in todo {
            added += self.load_cell(host, cx, cz, players, floor)?;
        }
        Ok(added)
    }

    fn evict_distant_cells(&mut self, host: &mut Host, players: &[[f32; 3]]) {
        let unload_sq = CELL_UNLOAD_M * CELL_UNLOAD_M;
        let far_cells: Vec<(i32, i32)> = self
            .loaded
            .keys()
            .copied()
            .filter(|&(cx, cz)| min_dist_sq(overland_cell_center(cx, cz), players) > unload_sq)
            .collect();
        for cell in far_cells {
            let Some(mut camps) = self.loaded.remove(&cell) else {
                continue;
            };
            camps.retain(|&c| !host.evict_sleepy_camp(c));
            if !camps.is_empty() {
                self.loaded.insert(cell, camps);
            }
        }
    }

    fn missing_cells_nearest_first(
        &self,
        players: &[[f32; 3]],
        limit: usize,
    ) -> Vec<(i32, i32)> {
        let load_sq = CELL_LOAD_M * CELL_LOAD_M;
        let r = (CELL_LOAD_M / OVERLAND_CELL_M).ceil() as i32;
        let mut seen = BTreeSet::new();
        let mut pending: Vec<(f32, (i32, i32))> = Vec::new();
        for p in players {
            let (pcx, pcz) = overland_cell(p[0], p[2]);
            for dx in -r..=r {
                for dz in -r..=r {
                    let cell = (pcx + dx, pcz + dz);
                    if self.loaded.contains_key(&cell) || !seen.insert(cell) {
                        continue;
                    }
                    let d2 = min_dist_sq(overland_cell_center(cell.0, cell.1), players);
                    if d2 <= load_sq {
                        pending.push((d2, cell));
                    }
                }
            }
        }
        pending.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        pending
            .into_iter()
            .take(limit)
            .map(|(_, cell)| cell)
            .collect()
    }

    fn load_cell(
        &mut self,
        host: &mut Host,
        cx: i32,
        cz: i32,
        players: &[[f32; 3]],
        floor: &dyn Fn(f32, f32, Option<f32>) -> Result<f32, String>,
    ) -> Result<usize, String> {
        let rules = host.rules();
        let levels = |id: &str| rules.creature(id).ok().map(|c| c.levels);
        let enemies = |a: &str, b: &str| {
            rules
                .faction(a)
                .is_ok_and(|f| f.enemies.iter().any(|e| e == b))
        };
        let planned = self.guidelines.eval_cell(
            cx,
            cz,
            &self.continent,
            self.land.as_ref(),
            &levels,
            &enemies,
        );
        let safe_sq = SAFE_ARRIVAL_M * SAFE_ARRIVAL_M;
        let mut registered = Vec::with_capacity(planned.len());
        for p in planned {
            if min_dist_sq(p.at, players) < safe_sq {
                continue;
            }
            let camp = camp_from_planned(p, &self.continent, self.guidelines.life(), rules);
            let mob_looks: Vec<LifeLook> = camp
                .mobs
                .iter()
                .enumerate()
                .map(|(v, m)| life_look_for(&self.looks, &m.creature, v))
                .collect::<Result<_, _>>()?;
            let c = host.register_sleepy_camp(camp, None, mob_looks, floor)?;
            registered.push(c);
        }
        let count = registered.len();
        self.loaded.insert((cx, cz), registered);
        Ok(count)
    }
}

#[inline]
fn min_dist_sq(at: [f32; 2], players: &[[f32; 3]]) -> f32 {
    players
        .iter()
        .map(|p| {
            let dx = at[0] - p[0];
            let dz = at[1] - p[2];
            dx * dx + dz * dz
        })
        .fold(f32::INFINITY, f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::OpenGround;
    use solvane_areas::life::{CampRecipe, LevelField, Levels, LifeData, LifeLine, MobRecipe, RegionLife};
    use solvane_areas::overland_cells::FixedCampMask;
    use solvane_areas::places::Clump;
    use solvane_areas::world::WorldMap;
    use solvane_rules::save::WorldSave;
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    struct OpenMeadow;
    impl LifeLand for OpenMeadow {
        fn habitat(&self, _x: f32, _z: f32) -> Option<&'static str> {
            Some("meadow")
        }
    }

    fn rules() -> &'static Rules {
        crate::dungeon::host_rules()
    }

    fn looks() -> &'static CreatureLooks {
        static L: OnceLock<CreatureLooks> = OnceLock::new();
        L.get_or_init(|| {
            let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
            CreatureLooks::load(&data.join("looks/creatures.json")).unwrap()
        })
    }

    fn test_streamer(per_km2: f32) -> (OverlandStreamer, Arc<Continent>) {
        let map: WorldMap = serde_json::from_str(
            r##"{
            "id": "test", "seed": 7, "bounds": [-4000,-4000,4000,4000],
            "frame": {"x":"east","z":"south","sea_level_m":0},
            "land": {"blend_m":100,"relief_scale_m":200,"relief_octaves":2,
                     "shore_m":40,"cliff_shore_m":20},
            "coast": [[-3600,-3600],[3600,-3600],[3600,3600],[-3600,3600]],
            "islands": [],
            "regions": [{"id":"downs","name":"Downs","levels":[1,15],"biome":"meadow",
                "outline":[[[-3600,-3600],[3600,-3600],[3600,3600],[-3600,3600]]],
                "base_m":14,"relief_m":0,"cliffs":false,"colour":"#669944","alpha":true}],
            "ridges":[], "lakes":[], "roads":[], "maps":[], "rivers":[], "places":[]
            }"##,
        )
        .unwrap();
        let continent = Arc::new(Continent::new(map, None, 64.0));
        let mut life = LifeData::default();
        life.recipes.insert(
            "wolf_pack".into(),
            CampRecipe {
                note: String::new(),
                id: "wolf_pack".into(),
                name: "Wolf Pack".into(),
                site: None,
                patrol: None,
                mobs: vec![MobRecipe {
                    creature: "grey_timber_wolf".into(),
                    count: [2, 2],
                    role: None,
                    level: 0,
                }],
                faction: None,
                spread_m: 4.0,
            },
        );
        life.habitats.insert(
            "wolf_pack".into(),
            serde_json::from_str(
                r#"{"homes":{"meadow":1.0},"way":"pack","territory_m":50.0}"#,
            )
            .unwrap(),
        );
        life.regions.insert(
            "downs".into(),
            RegionLife {
                note: String::new(),
                levels: Levels::default(),
                pockets: BTreeMap::new(),
                life: vec![LifeLine {
                    recipe: "wolf_pack".into(),
                    per_km2,
                }],
                clump: Clump {
                    wavelength_m: 450.0,
                    swing: [0.8, 1.2],
                },
                at_places: vec![],
                bog: false,
            },
        );
        let field = LevelField::new(&continent.map, &life);
        let guide = Arc::new(OverlandGuidelines::new(
            0x1F_E5EE_D004,
            life,
            field,
            FixedCampMask::default(),
        ));
        let streamer = OverlandStreamer::new(
            guide,
            continent.clone(),
            Arc::new(OpenMeadow),
            looks().clone(),
        );
        (streamer, continent)
    }

    fn flat_floor(_: f32, _: f32, _: Option<f32>) -> Result<f32, String> {
        Ok(0.0)
    }

    #[test]
    #[ignore = "slow: builds and streams a whole host, about 100-125 ms"]
    fn overland_stream_materialize_dematerialize_evict_and_return_stays_bounded() {
        let (mut streamer, _) = test_streamer(24.0);
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = host.join("Ava", [0.0, 0.0, 0.0], 0.0);

        streamer.sync(&mut host, &flat_floor, usize::MAX).unwrap();
        host.tick();
        let initial_active = host.camps_active_count();
        assert!(initial_active > 0, "expected nearby overland camps around (0,0)");
        assert!(host.mobs().count() > 0, "expected inner overland camps to materialize");
        let initial_cells = streamer.loaded_cells();

        // Walk 2,400 m east in 600 m steps; distant cells dematerialize and evict,
        // and slot recycling keeps both camps_active_count and Fight::units bounded!
        let mut peak_active = initial_active;
        let mut peak_slots = host.camps().len();
        let mut peak_units = host.fight().units().len();
        for step in 1..=4 {
            let x = step as f32 * 600.0;
            host.put_player(me, [x, 0.0, 0.0], 0.0);
            host.tick();
            streamer.sync(&mut host, &flat_floor, usize::MAX).unwrap();
            host.tick();
            peak_active = peak_active.max(host.camps_active_count());
            peak_slots = peak_slots.max(host.camps().len());
            peak_units = peak_units.max(host.fight().units().len());
        }
        assert!(
            host.camps_active_count() <= initial_active * 2 + 10,
            "active camps grew unbounded: {} vs initial {}",
            host.camps_active_count(),
            initial_active
        );
        // Hysteresis disk of radius CELL_UNLOAD_M (960 m) holds at most pi * 7.5^2 ~= 177 cells.
        assert!(
            streamer.loaded_cells() <= 185,
            "loaded cells must stay bounded by hysteresis disk: {} (initial {initial_cells})",
            streamer.loaded_cells()
        );
        assert!(
            peak_slots <= peak_active + 40,
            "evicted camp slots must be recycled instead of growing Vec<Camp> unboundedly: slots={peak_slots}, peak_active={peak_active}"
        );
        assert!(
            peak_units < 120,
            "Fight::units must remain tightly bounded via slot recycling: {peak_units}"
        );
        // Origin cells must be evicted at x = 2,400 m, and cleanly re-stream on return.
        assert!(
            !host.camps().iter().any(|c| !c.id.is_empty() && c.at[0].hypot(c.at[1]) < 300.0),
            "origin cells must be evicted after walking 2,400 m east"
        );
        host.put_player(me, [0.0, 0.0, 0.0], 0.0);
        host.tick();
        streamer.sync(&mut host, &flat_floor, usize::MAX).unwrap();
        host.tick();
        assert!(
            host.camps().iter().any(|c| !c.id.is_empty() && c.at[0].hypot(c.at[1]) < 300.0),
            "returning to origin must stream origin cells back in"
        );
    }

    #[test]
    #[ignore = "slow: builds and streams a whole host, about 100-125 ms"]
    fn overland_tombstone_survives_full_cell_eviction_and_world_save_restore() {
        let (mut streamer, _) = test_streamer(32.0);
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = host.join("Ava", [0.0, 0.0, 0.0], 0.0);
        streamer.sync(&mut host, &flat_floor, usize::MAX).unwrap();
        host.tick();

        // Pick a live overland mob, kill it, and clear its corpse so the camp can sleep & evict.
        let (target_unit, camp_id, camp_at, slot) = {
            let m = host
                .mobs()
                .find(|m| host.camps()[m.camp].id.starts_with("cell_"))
                .expect("at least one materialized overland mob");
            let camp = &host.camps()[m.camp];
            (m.unit, camp.id.clone(), camp.at, m.variant)
        };
        let hp = host.fight().unit(target_unit).hp();
        host.fight_mut_for_test()
            .harm(target_unit, hp + 50.0, solvane_rules::Cause::Swing);
        host.tick();
        host.corpses.remove(&target_unit);

        // Move 2,000 m away -> camp dematerializes AND the cell fully evicts!
        host.put_player(me, [2000.0, 0.0, 0.0], 0.0);
        host.tick();
        streamer.sync(&mut host, &flat_floor, usize::MAX).unwrap();
        assert!(
            !host.camps().iter().any(|c| c.id == camp_id),
            "camp {camp_id} must be fully evicted once player is 2,000 m away"
        );

        // Save world while the overland cell is evicted; tombstone must be preserved.
        let save = host.world_save(WorldSave::new("t", "t", 0), 0.0, 0, "t");
        assert!(
            save.dead.iter().any(|d| d.camp == camp_id && d.slot == slot),
            "WorldSave must retain evicted overland tombstone ({camp_id}, {slot})"
        );

        // Restore into a fresh Host BEFORE any overland cell is loaded.
        let (mut streamer2, _) = test_streamer(32.0);
        let mut host2 = Host::new(rules(), OpenGround, "Downs", vec![]);
        assert_eq!(host2.restore_world(&save), save.dead.len());

        // Approach on foot from outside SAFE_ARRIVAL_M so the cell streams in cleanly,
        // then walk within WAKE_M: the killed slot stays dead, while its twin spawns!
        let me2 = host2.join("Ava", [camp_at[0] + 120.0, 0.0, camp_at[1]], 0.0);
        streamer2.sync(&mut host2, &flat_floor, usize::MAX).unwrap();
        host2.tick();
        let c_idx = host2
            .camps()
            .iter()
            .position(|c| c.id == camp_id)
            .expect("returning player streams camp back in");
        assert!(
            host2.camp_slot_dead(c_idx, slot),
            "killed overland slot must stay dead after eviction + save/restore"
        );
        assert!(
            !host2
                .mobs()
                .any(|m| m.camp == c_idx && m.variant == slot && !m.gone),
            "killed slot must not materialize before its timer expires"
        );
        assert!(
            host2
                .mobs()
                .any(|m| m.camp == c_idx && m.variant != slot && !m.gone),
            "surviving packmate must materialize normally"
        );
        let _ = me2;
    }

    #[test]
    fn coop_two_player_bubble_union_loads_and_evicts_independently() {
        let (mut streamer, _) = test_streamer(24.0);
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        let _host_p = host.join("Host", [0.0, 0.0, 0.0], 0.0);
        let guest_p = host.join("Guest", [2000.0, 0.0, 0.0], 0.0);

        streamer.sync(&mut host, &flat_floor, usize::MAX).unwrap();
        host.tick();
        let near_host = |at: [f32; 2]| at[0].hypot(at[1]) < CELL_LOAD_M + 128.0;
        let near_guest = |at: [f32; 2]| (at[0] - 2000.0).hypot(at[1]) < CELL_LOAD_M + 128.0;
        assert!(
            host.camps().iter().any(|c| !c.id.is_empty() && near_host(c.at)),
            "cells must load around host at (0, 0)"
        );
        assert!(
            host.camps().iter().any(|c| !c.id.is_empty() && near_guest(c.at)),
            "cells must load around guest at (2000, 0)"
        );
        let both_active = host.camps_active_count();

        // Guest teleports back to Host at (0, 0): Guest's distant (2000, 0) cells
        // dematerialize and evict cleanly while Host's bubble stays untouched!
        host.put_player(guest_p, [20.0, 0.0, 0.0], 0.0);
        host.tick();
        streamer.sync(&mut host, &flat_floor, usize::MAX).unwrap();
        assert!(
            !host.camps().iter().any(|c| !c.id.is_empty() && near_guest(c.at)),
            "cells around (2000, 0) must evict once guest leaves"
        );
        assert!(
            host.camps().iter().any(|c| !c.id.is_empty() && near_host(c.at)),
            "host's bubble around (0, 0) must stay loaded"
        );
        assert!(host.camps_active_count() < both_active);
    }

    #[test]
    fn safe_arrival_guard_skips_hostile_packs_on_top_of_teleporting_player() {
        let (streamer_probe, continent) = test_streamer(48.0);
        let levels = |id: &str| rules().creature(id).ok().map(|c| c.levels);
        let enemies = |_: &str, _: &str| false;

        // Find an actual overland camp coordinate that cell (4, 4) would spawn.
        let camp_pos = (0..10)
            .flat_map(|cx| (0..10).map(move |cz| (cx, cz)))
            .find_map(|(cx, cz)| {
                streamer_probe
                    .guidelines
                    .eval_cell(cx, cz, &continent, &OpenMeadow, &levels, &enemies)
                    .into_iter()
                    .next()
                    .map(|c| (c.id, c.at))
            })
            .expect("expected at least one overland camp");

        // Teleport a player directly onto that camp's coordinate on initial arrival.
        let (mut streamer, _) = test_streamer(48.0);
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        let _me = host.join("Ava", [camp_pos.1[0], 0.0, camp_pos.1[1]], 0.0);
        streamer.sync(&mut host, &flat_floor, usize::MAX).unwrap();
        host.tick();

        assert!(
            !host.camps().iter().any(|c| c.id == camp_pos.0),
            "safe-arrival guard must skip camp {} directly on top of teleported player",
            camp_pos.0
        );
        for c in host.camps().iter().filter(|c| !c.id.is_empty()) {
            let d = (c.at[0] - camp_pos.1[0]).hypot(c.at[1] - camp_pos.1[1]);
            assert!(
                d >= SAFE_ARRIVAL_M,
                "no overland camp may pop within {SAFE_ARRIVAL_M} m on arrival (found {} at {d:.1} m)",
                c.id
            );
        }
    }
}
