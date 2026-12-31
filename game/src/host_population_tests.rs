use super::*;
use crate::encounters::{Camp, EncountersFile, Patrol};
use std::sync::atomic::{AtomicUsize, Ordering};

fn room(id: &str, x: f32) -> Camp {
    let wolf = "grey_timber_wolf";
    let level = rules().creature(wolf).unwrap().levels[0];
    let mut c = Camp::post(id.into(), id.into(), [x, 0.], wolf.into(), level);
    c.y = Some(-120.);
    c
}

fn setup(camps: Vec<Camp>) -> (Host, FixedPopulation, Arc<AtomicUsize>) {
    let (stream, _) = test_streamer(0.);
    // The planners of events and of what crosses the land, and the ends of trails, hold the worker too.
    drop((stream.events, stream.great, stream.trail_ends));
    let mut worker = Arc::try_unwrap(stream.worker).ok().unwrap();
    let probes = Arc::new(AtomicUsize::new(0));
    let calls = probes.clone();
    worker.floor = Arc::new(move |x, _, y| {
        calls.fetch_add(1, Ordering::Relaxed);
        if x == 13. {
            Err("no support".into())
        } else {
            Ok(y.unwrap_or_default())
        }
    });
    let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
    let book = serde_json::from_str::<EncountersFile>("{}").unwrap();
    let stream = FixedPopulation::new(&mut host, Arc::new(worker), camps, &book);
    (host, stream, probes)
}

#[test]
fn distant_and_deep_rooms_never_probe_or_register_until_visited() {
    let (mut h, mut s, calls) = setup(vec![room("deep", 0.), room("east", 2400.)]);
    let above = [0., 0., 0.];
    let near = [100., -120., 0.];
    let east = [2500., -120., 0.];
    let a = h.join("Ava", above, 0.);
    assert_eq!(s.sync(&mut h, &[above], usize::MAX).unwrap(), 0);
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    assert!(h.camps().is_empty());
    let b = h.join("Ben", east, 0.);
    h.put_player(a, near, 0.);
    assert_eq!(s.sync(&mut h, &[near, east], usize::MAX).unwrap(), 2);
    h.tick();
    assert_eq!(h.awake_mobs().len(), 2);
    h.leave(b);
    h.tick();
    s.sync(&mut h, &[near], usize::MAX).unwrap();
    assert_eq!(h.camps_active_count(), 1);
    assert_eq!(h.awake_mobs().len(), 1);
    h.leave(a);
    h.tick();
    s.sync(&mut h, &[], usize::MAX).unwrap();
    assert_eq!(h.camps_active_count(), 0);
    assert!(h.awake_mobs().is_empty());
    assert_eq!(calls.load(Ordering::Relaxed), 2);
}

#[test]
fn failed_route_is_atomic_and_does_not_block_neighbours() {
    let mut bad = room("bad", 10.);
    bad.patrol = Some(Patrol {
        route: vec![[0., 0.], [3., 0.]],
        floors: Some(vec![-120.; 2]),
        pause_s: [1., 2.],
    });
    let (mut h, mut s, calls) = setup(vec![bad, room("good", 40.)]);
    let players = [[10., -120., 0.]];
    assert_eq!(s.sync(&mut h, &players, usize::MAX).unwrap(), 1);
    assert_eq!(h.camps().len(), 1);
    assert_eq!(h.camps()[0].id, "good");
    assert_eq!(h.camp_ids.len(), 1);
    assert!(h.patrols.is_empty());
    assert_eq!(calls.load(Ordering::Relaxed), 3);
    assert_eq!(s.sync(&mut h, &players, usize::MAX).unwrap(), 0);
    assert_eq!(calls.load(Ordering::Relaxed), 3);
}

#[test]
fn cold_world_save_survives_slot_reuse_and_timer_expiry() {
    let (mut h, mut s, _) = setup(vec![room("deep", 0.), room("east", 2400.)]);
    let mut save = WorldSave::new("t", "t", 0);
    save.dead.push(solvane_rules::save::DeadMob {
        camp: "deep".into(),
        slot: 0,
        respawn_in_s: 60.,
    });
    assert_eq!(h.restore_world(&save), 1);
    let at = [90., -120., 0.];
    let me = h.join("Ava", at, 0.);
    s.sync(&mut h, &[at], usize::MAX).unwrap();
    h.tick();
    assert!(h.camp_slot_dead(0, 0));
    assert!(h.awake_mobs().is_empty());
    let far = [2500., -120., 0.];
    h.put_player(me, far, 0.);
    h.tick();
    s.sync(&mut h, &[far], usize::MAX).unwrap();
    assert_eq!(h.camps()[0].id, "east");
    assert!(!h.camp_slot_dead(0, 0));
    let saved = h.world_save(save, 0., 0, "t");
    assert_eq!(saved.dead[0].camp, "deep");
    assert!(h.dead_timers.is_empty());
    assert_eq!(h.cold_dead.len(), 1);
    h.cold_dead.values_mut().for_each(|t| *t = 0.);
    h.tick();
    assert!(h.dead_timers.is_empty());
    assert_eq!(h.cold_dead.len(), 1);
    h.put_player(me, at, 0.);
    h.tick();
    s.sync(&mut h, &[at], usize::MAX).unwrap();
    h.tick();
    assert_eq!(h.awake_mobs().len(), 1);
    assert_eq!(h.camps()[0].id, "deep");
    assert!(h.cold_dead.is_empty());
}

#[test]
fn teleport_discards_in_flight_room() {
    let (mut h, mut s, _) = setup(vec![room("deep", 0.)]);
    s.sync(&mut h, &[[0., -120., 0.]], 1).unwrap();
    assert!(h.camps().is_empty());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while s.pending() {
        s.sync(&mut h, &[], 1).unwrap();
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert!(h.camps().is_empty());
}

#[test]
fn the_last_observer_leaving_stops_a_returning_mob() {
    let (mut h, mut s, _) = setup(vec![room("deep", 0.)]);
    let at = [110., -120., 0.];
    let hero = h.join("Ava", at, 0.);
    let follower = h.join("Ben", at, 0.);
    h.mark_companion(follower);
    s.sync(&mut h, &[at], usize::MAX).unwrap();
    h.tick();
    let unit = *h.awake_mobs().iter().next().unwrap();
    h.mobs.get_mut(&unit).unwrap().returning = true;
    h.leave(hero);
    assert_eq!(h.population_players().count(), 0);
    h.sleep_tick();
    assert!(h.awake_mobs().is_empty());
    s.sync(&mut h, &[], usize::MAX).unwrap();
    assert_eq!(h.camps_active_count(), 0);
}

#[test]
fn distant_loot_keeps_only_the_corpse_until_fade() {
    let mut c = room("deep", 0.);
    c.mobs.push(c.mobs[0].clone());
    let (mut h, mut s, _) = setup(vec![c]);
    let at = [110., -120., 0.];
    let hero = h.join("Ava", at, 0.);
    s.sync(&mut h, &[at], usize::MAX).unwrap();
    h.tick();
    assert_eq!(h.awake_mobs().len(), 2);
    let unit = *h.awake_mobs().iter().next().unwrap();
    h.mobs.get_mut(&unit).unwrap().dead_since = Some(h.time_s());
    h.corpses.insert(
        unit,
        vec![crate::host::Corpse {
            owner: hero,
            things: vec![],
        }],
    );
    h.put_player(hero, [2000., 0., 0.], 0.);
    h.sleep_tick();
    assert!(h.camp_asleep(0));
    assert_eq!(h.camp_mobs[&0], vec![unit]);
    assert!(h.corpses.contains_key(&unit));
    h.corpses_and_respawns(h.time_s() + crate::host::CORPSE_LOOT_S + 1.);
    assert!(!h.corpses.contains_key(&unit));
    s.sync(&mut h, &[], usize::MAX).unwrap();
    assert_eq!(h.camps_active_count(), 0);
}

#[test]
fn a_chase_near_a_player_can_leave_its_home_bubble() {
    let (mut h, mut s, _) = setup(vec![room("deep", 0.)]);
    let at = [110., -120., 0.];
    let hero = h.join("Ava", at, 0.);
    s.sync(&mut h, &[at], usize::MAX).unwrap();
    h.tick();
    let unit = *h.awake_mobs().iter().next().unwrap();
    let far = [600., -120., 0.];
    h.put_player(hero, far, 0.);
    let mob = h.mobs.get_mut(&unit).unwrap();
    mob.returning = true;
    mob.feet = far;
    h.sleep_tick();
    s.sync(&mut h, &[far], usize::MAX).unwrap();
    assert!(h.mob(unit).is_some());
    h.leave(hero);
    h.sleep_tick();
    s.sync(&mut h, &[], usize::MAX).unwrap();
    assert_eq!(h.camps_active_count(), 0);
}

/// Only the real observers can wake the deep districts. The distant
/// window and its counterpart do not make a room link for population.
#[test]
#[ignore = "slow: stream all Underways rooms, split up and rejoin after a saved kill"]
fn underways_fights_stay_local_and_the_heart_keeps_its_dead() {
    use solvane_areas::dungeon::Warren;
    let data = solvane_base::repo::data();
    let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
    let w = Arc::new(Warren::load(&data.join("dungeons"), "underways").unwrap());
    let camps = book.dungeon_camps(&w, rules(), looks()).unwrap();
    let (stream, _) = test_streamer(0.);
    // The planners of events and of what crosses the land, and the ends of trails, hold the worker too.
    drop((stream.events, stream.great, stream.trail_ends));
    let mut worker = Arc::try_unwrap(stream.worker).ok().unwrap();
    let base = Arc::try_unwrap(worker.continent).ok().unwrap();
    let land = Arc::new(base.with_dungeons(vec![w.clone()]));
    worker.continent = land.clone();
    worker.floor = Arc::new(move |x, z, y| crate::dungeon::camp_floor(&land, x, z, y.unwrap()));
    let mut host = Host::new(rules(), OpenGround, "Veridia", vec![]);
    let mut fixed = FixedPopulation::new(&mut host, Arc::new(worker), camps.clone(), &book);
    let at = |c: &Camp| [c.at[0], c.y.unwrap(), c.at[1]];
    let mut peak = 0;
    for camp in &camps {
        // Start cold in each chamber. A previous visitor cannot keep a
        // neighbouring camp active and mask a missing registration.
        fixed.sync(&mut host, &[at(camp)], usize::MAX).unwrap();
        assert!(host.camps().iter().any(|c| c.id == camp.id), "{}", camp.id);
        peak = peak.max(host.camps_active_count());
        fixed.sync(&mut host, &[], usize::MAX).unwrap();
        assert_eq!(host.camps_active_count(), 0);
    }
    assert!(
        peak * 3 <= camps.len(),
        "{peak} of {} camps resident for one room",
        camps.len()
    );
    let id = "uw_pressure_regent";
    let lower = at(camps.iter().find(|c| c.id == id).unwrap());
    let upper = w.chamber_spot("end_stop", [0., 0.]).unwrap().0;
    let mut save = WorldSave::new("Veridia", "test", 0);
    save.dead.push(solvane_rules::save::DeadMob {
        camp: id.into(),
        slot: 0,
        respawn_in_s: 90.,
    });
    assert_eq!(host.restore_world(&save), 1);
    let _a = host.join("Ava", upper, 0.);
    fixed.sync(&mut host, &[upper], usize::MAX).unwrap();
    host.tick();
    assert!(host.camps().iter().all(|c| c.id != id));
    let b = host.join("Ben", lower, 0.);
    fixed.sync(&mut host, &[upper, lower], usize::MAX).unwrap();
    host.tick();
    let slot = host.camps().iter().position(|c| c.id == id).unwrap();
    assert!(host.camp_slot_dead(slot, 0));
    host.leave(b);
    host.tick();
    fixed.sync(&mut host, &[upper], usize::MAX).unwrap();
    assert!(host.camps().iter().all(|c| c.id != id));
    let saved = host.world_save(save, 0., 0, "test");
    assert_eq!(saved.dead.len(), 1);
    assert_eq!(saved.dead[0].camp, id);
    assert!(saved.dead[0].respawn_in_s > 89.);
}
