// A star from its calendar day to its last piece of metal, on a flat land
// (included by `host_overland.rs`, whose test land this uses).
use super::*;
use crate::host::net::{NetTick, Publisher};
use crate::host::OpenGround;
use solvane_rules::happenings::Kind;
use std::time::{Duration, Instant};

const ME: [f32; 3] = [0.0, 0.0, 0.0];

/// Streams until the event a worker looks for is there.
fn until_found(s: &mut OverlandStreamer, h: &mut Host) {
    let since = Instant::now();
    while h.events().now.is_none() {
        s.sync(h, usize::MAX).unwrap();
        assert!(since.elapsed() < Duration::from_secs(20), "no place was found for the star");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn falling_star() -> (OverlandStreamer, Arc<Continent>, Host, f64) {
    let (mut s, land) = test_streamer(0.0);
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    h.join("Ava", ME, 0.0);
    h.set_clock(1000.0);
    s.call_event(Kind::FallenStar);
    until_found(&mut s, &mut h);
    let starts = h.events().now.as_ref().unwrap().starts_s;
    (s, land, h, starts)
}

#[test]
#[ignore = "slow: waits for the worker that looks for a place"]
fn a_star_falls_leaves_its_crater_and_goes_when_its_time_is_over() {
    let (mut s, land, mut h, starts) = falling_star();
    let star = &rules().events.star;
    let now = h.events().now.clone().unwrap();
    let far = flat::dist(ME, now.at);
    assert!((star.from_m[0] * 0.7..=star.from_m[1]).contains(&far), "{far} m away");
    // Nothing is there while it is still in the sky.
    assert!(h.event_arrived().is_none() && h.cache_pile(&now.id()).is_none());
    let warden = |h: &Host| h.camps.iter().any(|c| c.id == now.id());
    assert!(!warden(&h) && !s.events.looking(), "its warden is there before it");
    let before = land.height(now.at[0], now.at[2]);
    h.set_clock(starts + star.falls_s);
    s.sync(&mut h, usize::MAX).unwrap();
    assert_eq!(h.event_arrived(), Some(&now));
    let crater = now.crater(star).unwrap();
    let deep = before - land.height(now.at[0], now.at[2]);
    assert!((deep - crater.depth_m).abs() < 0.3, "{deep} m deep");
    let pile = h.cache_pile(&now.id()).unwrap().len();
    assert!((3..=5).contains(&pile), "{pile} things");
    let since = Instant::now();
    while !warden(&h) {
        s.sync(&mut h, usize::MAX).unwrap();
        assert!(since.elapsed() < Duration::from_secs(20), "its warden never comes");
        std::thread::sleep(Duration::from_millis(2));
    }
    // Its time is over and nobody is by: the metal goes, the crater stays.
    h.set_clock(now.ends_s + 1.0);
    s.sync(&mut h, usize::MAX).unwrap();
    assert!(h.events().now.is_none() && h.cache_pile(&now.id()).is_none());
    assert_eq!(h.events().craters, [crater]);
}

#[test]
#[ignore = "slow: waits for the worker that looks for a place"]
fn a_star_is_the_same_for_a_guest_and_after_a_reload() {
    let (mut s, _, mut h, starts) = falling_star();
    let id = h.events().now.as_ref().unwrap().id();
    let guest = h.join("Bea", ME, 0.0);
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, starts);
    let mut mirror = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, guest).unwrap();
    h.set_clock(starts + rules().events.star.falls_s);
    s.sync(&mut h, usize::MAX).unwrap();
    let tick: NetTick = net.tick(&h, &[], starts + 6.0);
    mirror.apply_tick(&tick, guest).unwrap();
    assert_eq!(mirror.events(), h.events());
    assert_eq!(mirror.cache_pile(&id).map(|p| p.len()), h.cache_pile(&id).map(|p| p.len()));
    assert!(mirror.cache_pile(&id).is_some());

    let saved = h.world_save(WorldSave::new("Downs", "test", 0), starts + 6.0, 0, "test");
    let mut again = Host::new(rules(), OpenGround, "Downs", vec![]);
    again.restore_world(&WorldSave::from_json(&saved.to_json(), "test").unwrap());
    assert_eq!(again.events(), h.events());
    assert!(again.cache_pile(&id).is_some());
}

#[test]
#[ignore = "slow: waits for the worker that looks for a place"]
fn the_calendar_brings_a_day_one_event_and_no_more() {
    let (mut s, _) = test_streamer(0.0);
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    h.join("Ava", ME, 0.0);
    let day = rules().world.clock.day_s;
    // A star needs nothing but open land; the other kinds find no place here.
    let of_day = |d| rules().events.of_day(&rules().world, d).filter(|due| due.kind == Kind::FallenStar);
    let due = (0..40).find_map(of_day).unwrap();
    h.set_clock(due.day as f64 * day);
    s.sync(&mut h, usize::MAX).unwrap();
    assert!(!s.events.looking(), "nothing is due at dawn");
    h.set_clock(due.starts_s);
    until_found(&mut s, &mut h);
    let now = h.events().now.clone().unwrap();
    assert_eq!(h.events().had, Some(due.day));
    h.set_clock(now.starts_s + 6.0);
    s.sync(&mut h, usize::MAX).unwrap();
    h.set_clock(now.ends_s + 1.0);
    // Its warden may still be on the way: that does not bring the star back.
    let since = Instant::now();
    loop {
        s.sync(&mut h, usize::MAX).unwrap();
        assert!(h.events().now.is_none(), "the star is back");
        if !s.events.looking() {
            break;
        }
        assert!(since.elapsed() < Duration::from_secs(20), "it looks on and on");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
#[ignore = "slow: waits for the worker that looks for a place"]
fn an_event_that_is_called_takes_the_place_of_the_one_under_way() {
    let (mut s, _, mut h, starts) = falling_star();
    let first = h.events().now.as_ref().unwrap().id();
    h.set_clock(starts + rules().events.star.falls_s);
    s.sync(&mut h, usize::MAX).unwrap();
    assert!(h.cache_pile(&first).is_some());
    // No ship can come here: the star stays, and whoever asked is told.
    let since = Instant::now();
    s.call_event(Kind::MerchantShip);
    while s.take_event_nowhere() != Some(Kind::MerchantShip) {
        s.sync(&mut h, usize::MAX).unwrap();
        assert!(since.elapsed() < Duration::from_secs(20), "nobody was told");
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(h.events().now.as_ref().map(|now| now.id()), Some(first.clone()));
    // A glade of moonflowers can open, with its petals from the first moment.
    s.call_event(Kind::MoonNight);
    while h.events().now.as_ref().is_some_and(|now| now.id() == first) {
        s.sync(&mut h, usize::MAX).unwrap();
        assert!(since.elapsed() < Duration::from_secs(20), "no place was found for a glade");
        std::thread::sleep(Duration::from_millis(2));
    }
    let glade = h.events().now.as_ref().unwrap().id();
    assert!(h.cache_pile(&glade).is_some() && h.cache_pile(&first).is_none());
}
