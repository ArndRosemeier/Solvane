use super::*;
use crate::host::{Kit, OpenGround, Publisher};
use crate::intent::Intent;
use solvane_areas::life::trails::TrailStep;
use solvane_areas::world::WorldMap;
use solvane_rules::save::WorldSave;
use solvane_rules::test_rules as rules;

const HERE: [Pos; 2] = [[-2000.0, 0.0, 3300.0], [-2100.0, 0.0, 3420.0]];
const DAY_S: f64 = 4320.0;

fn trail(maker: &str, leads: Lead) -> Trail {
    Trail {
        id: "crate".into(),
        note: String::new(),
        maker: maker.into(),
        who: (maker == "people").then(|| "smugglers".into()),
        count: [3, 3],
        prints: vec![Print::Boot, Print::Drag],
        signs: vec![],
        cunning: TrailCunning::Step(TrailStep::Sharp),
        to: HERE.map(|[x, _, z]| [x, z]).to_vec(),
        length_m: None,
        fills_h: None,
        light: None,
        leads,
    }
}

fn book(maker: &str, leads: Lead, ends: &[Pos]) -> TrailBook {
    let trail = Trail { to: ends.iter().map(|&[x, _, z]| [x, z]).collect(), ..trail(maker, leads) };
    let (title, tags) = super::maker(&trail, rules()).unwrap();
    let asks = rules().trail_asks(rules().perception.tracks.sharp, 10);
    let rules = TrailRules { every_h: 16.0, lies_h: 10.0, ..TrailRules::default() };
    let known = KnownTrail { region: "downs".into(), trail, level: 10, asks, tags, title, ends: ends.to_vec() };
    TrailBook { seed: 7, rules, trails: vec![known] }
}

fn land() -> Host {
    let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]).with_world_map(Arc::new(map));
    h.know_trails(book("people", Lead::Buried("Smugglers' crate".into()), &HERE)).unwrap();
    h
}

/// The first hour from now in which it lies there.
fn when_it_lies(h: &mut Host) {
    let known = h.trails().clone();
    let known = &known.trails[0];
    while h.trail_now(known).is_none_or(|r| r.age > 0.3) {
        h.set_clock(h.clock_s() + DAY_S / 48.0);
    }
}

#[test]
fn what_was_dug_up_stays_so_for_a_guest_and_in_a_save() {
    let mut h = land();
    when_it_lies(&mut h);
    let trails = h.trails().clone();
    let known = &trails.trails[0];
    let end = h.trail_now(known).unwrap().end;
    let me = h.join("Bo", HERE[end], 0.0);
    assert_eq!(h.mechanism_hint(me), Some("Dig up Smugglers' crate"));
    h.apply_intent(me, Intent::Interact(known.buried_id(end)));
    assert!(h.dug_up(known, end) && !h.dug_up(known, 1 - end));
    assert_eq!(h.trail_now(known).unwrap().end, 1 - end, "it leads to the other one now");

    let anew = || book("people", Lead::Buried("Smugglers' crate".into()), &HERE);
    let snap = Publisher::new().snapshot(&h, 0.0);
    let mut guest = Host::from_snapshot(h.rules, OpenGround, "Downs", vec![], None, &snap, me).unwrap().with_world_map(h.world_map.clone().unwrap());
    guest.know_trails(anew()).unwrap();
    assert!(guest.dug_up(known, end));
    assert_eq!(guest.trail_now(known), h.trail_now(known));

    let saved = h.world_save(WorldSave::new("Downs", "test", 0), h.clock_s(), 0, "test");
    let mut again = land();
    again.restore_world(&WorldSave::from_json(&saved.to_json(), "test").unwrap());
    assert_eq!(again.trail_now(known), h.trail_now(known));
}

#[test]
fn what_was_dug_up_is_buried_again_once_nobody_is_near() {
    let anew = || {
        let mut b = book("people", Lead::Buried("Smugglers' crate".into()), &HERE);
        b.trails[0].trail.fills_h = Some(72.0);
        b
    };
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]).with_world_map(land().world_map.clone().unwrap());
    h.know_trails(anew()).unwrap();
    h.set_clock(100.0);
    let known = &h.trails().clone().trails[0];
    let me = h.join("Bo", HERE[0], 0.0);
    let (id, bag) = (known.buried_id(0), |h: &Host| h.player(me).unwrap().inventory.clone());
    let empty = bag(&h);
    h.apply_intent(me, Intent::Interact(id.clone()));
    let once = bag(&h);
    assert!(h.dug_up(known, 0) && once != empty);

    // Three days on: not under the eyes of whoever stands there, and then with something else.
    h.set_clock(100.0 + 3.0 * DAY_S);
    assert!(h.dug_up(known, 0));
    h.put_player(me, HERE[1], 0.0);
    h.set_clock(101.0 + 3.0 * DAY_S);
    assert!(!h.dug_up(known, 0));
    let snap = Publisher::new().snapshot(&h, 0.0);
    let mut guest = Host::from_snapshot(h.rules, OpenGround, "Downs", vec![], None, &snap, me).unwrap().with_world_map(h.world_map.clone().unwrap());
    guest.know_trails(anew()).unwrap();
    guest.set_clock(h.clock_s());
    assert!(!guest.dug_up(known, 0));
    let goods = |h: &Host| h.cache_pile(&id).unwrap().iter().map(|(_, t)| t.name().to_string()).collect::<Vec<_>>();
    assert_eq!(goods(&guest), goods(&h));

    h.put_player(me, HERE[0], 0.0);
    h.apply_intent(me, Intent::Interact(id.clone()));
    assert!(h.dug_up(known, 0) && bag(&h) != once, "dug up a second time");

    // A save made now holds it empty, and the next filling still comes.
    let saved = h.world_save(WorldSave::new("Downs", "test", 0), h.clock_s(), 0, "test");
    let mut later = Host::new(rules(), OpenGround, "Downs", vec![]).with_world_map(h.world_map.clone().unwrap());
    later.know_trails(anew()).unwrap();
    later.restore_world(&WorldSave::from_json(&saved.to_json(), "test").unwrap());
    assert!(later.dug_up(known, 0));
    later.set_clock(102.0 + 6.0 * DAY_S);
    assert!(!later.dug_up(known, 0));
}

#[test]
fn each_sees_a_trail_with_their_own_eyes() {
    let mut h = land();
    let thief = h.join_as("Tam", Kit::new("rogue", "human", 10), HERE[0], 0.0).unwrap();
    let paladin = h.join_as("Una", Kit::new("paladin", "human", 10), HERE[0], 0.0).unwrap();
    let book = h.trails().clone();
    assert!(h.sees_trail(thief, &book.trails[0]));
    let theirs = h.cunning(paladin);
    assert!(!h.sees_trail(paladin, &book.trails[0]), "beside a thief, and still blind for it: {theirs:?}, asks {}", book.trails[0].asks);
}

#[test]
fn a_print_tells_who_how_many_which_way_and_how_fresh() {
    let people = book("people", Lead::Place("a ledge".into()), &HERE);
    let round = Round { n: 1, end: 0, age: 0.3, count: 3 };
    assert_eq!(
        reading(&people.trails[0], &round, 0.0),
        "Tracks of smugglers. Three of them, dragging something heavy, heading south. A few hours old."
    );
    let beast = book("sailcloth", Lead::Named("sailcloth".into()), &HERE);
    assert!(reading(&beast.trails[0], &Round { count: 1, age: 0.0, ..round }, 90.0).starts_with("Tracks of Sailcloth. One, alone"));
}

/// A beast at the end is there while its trail is, and gone with it.
#[test]
#[ignore = "slow: waits for the worker that brings the beast"]
fn the_beast_comes_and_goes_with_its_trail() {
    let (mut s, _) = super::super::overland::tests::test_streamer(0.0);
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    h.know_trails(book("sailcloth", Lead::Named("sailcloth".into()), &[[0.0, 0.0, 0.0]])).unwrap();
    let me = h.join("Ava", [500.0, 0.0, 0.0], 0.0);
    when_it_lies(&mut h);
    let there = |h: &Host| h.mobs().any(|m| m.creature == "sailcloth");
    s.sync(&mut h, usize::MAX).unwrap();
    assert!(!h.camps.iter().any(|c| c.id.starts_with(CAMP_PREFIX)), "nobody is near enough");
    h.put_player(me, [180.0, 0.0, 0.0], 0.0);
    let since = std::time::Instant::now();
    while !there(&h) {
        s.sync(&mut h, usize::MAX).unwrap();
        h.tick();
        assert!(since.elapsed().as_secs() < 20, "it never comes");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    // The trail is over: whoever stood off finds nobody any more.
    h.set_clock(h.clock_s() + DAY_S * 10.0 / 24.0);
    assert!(h.trail_now(&h.trails().trails[0]).is_none());
    for _ in 0..200 {
        s.sync(&mut h, usize::MAX).unwrap();
        h.tick();
    }
    assert!(!there(&h) && !h.camps.iter().any(|c| c.id.starts_with(CAMP_PREFIX)));
}
