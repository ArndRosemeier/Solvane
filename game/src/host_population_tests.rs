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
    let book = serde_json::from_str::<EncountersFile>(r#"{"maps":{}}"#).unwrap();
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
    assert_eq!(calls.load(Ordering::Relaxed), 4);
    assert_eq!(s.sync(&mut h, &players, usize::MAX).unwrap(), 0);
    assert_eq!(calls.load(Ordering::Relaxed), 4);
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
    h.dead_timers.values_mut().for_each(|t| *t = 0.);
    h.tick();
    assert!(h.dead_timers.is_empty());
    h.put_player(me, at, 0.);
    h.tick();
    s.sync(&mut h, &[at], usize::MAX).unwrap();
    h.tick();
    assert_eq!(h.awake_mobs().len(), 1);
    assert_eq!(h.camps()[0].id, "deep");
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
