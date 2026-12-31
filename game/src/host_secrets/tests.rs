use super::*;
use crate::host::net::Publisher;
use crate::host::{Kit, OpenGround, TICK_HZ};
use crate::intent::Intent;
use solvane_areas::dungeon::{Clue, DoorLook};

const WALL: &str = "den/wall";

/// A false wall at z = 0 that looks along +z, and that can be shut again if `closes`.
fn with(closes: bool) -> Host {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
    let spec = DoorSpec {
        opens: DoorOpens::Hand { from: None, blows: 1 },
        open: "Lean on the wall".into(),
        says: "The wall turns on a pin".into(),
        look: DoorLook::Wall,
        close: if closes { "Push the wall shut".into() } else { String::new() },
        used_by: if closes { vec!["crew".into()] } else { vec![] },
        ..DoorSpec::keyed(String::new(), String::new())
    };
    h.install_mechanism(Mechanism::door(WALL, [0.; 3], 0., [2.8, 3.1], &spec, false).across(Some([5., 4.8]))).unwrap();
    h.install_secret(Secret { id: WALL.into(), at: [0.; 3], yaw_deg: 0., distance_m: 6., clues: vec![Clue::Footprints] });
    h
}

fn join(h: &mut Host, name: &str, at: Pos) -> PlayerId {
    h.join_as(name, Kit::new("warrior", "human", 5), at, 0.).unwrap()
}

fn stands(h: &mut Host, who: PlayerId, at: Pos, s: f32) {
    h.put_player(who, at, 0.);
    for _ in 0..(s * TICK_HZ) as u32 {
        h.tick += 1;
        h.secrets_tick();
    }
}

#[test]
fn it_is_noticed_from_its_distance_by_each_for_themselves_and_without_a_word() {
    let mut h = with(false);
    let (ada, bob) = (join(&mut h, "Ada", [0., 0., 25.]), join(&mut h, "Bob", [0., 0., 25.]));
    let far = h.notices_m(ada, 6., Apparent::Secret).unwrap();
    h.take_events();
    stands(&mut h, ada, [0., 0., far + 1.5], 1.);
    assert!(h.hides(ada, WALL) && h.near_mechanism(ada).is_none());
    stands(&mut h, ada, [0., 0., far], 1.);
    assert!(h.noticed(ada, WALL) && !h.hides(ada, WALL));
    assert!(h.hides(bob, WALL), "Bob saw nothing");
    assert!(h.take_events().is_empty(), "nobody is told");
    // The head turns to where the prints end.
    let unit = h.players[&ada].unit;
    assert!(h.glance(unit).is_some_and(|p| p[2] > 0.3 && p[1] < 0.2));
    assert!(h.glance(h.players[&bob].unit).is_none());
}

#[test]
fn whoever_leans_on_it_goes_through_whatever_they_have_noticed() {
    let mut h = with(false);
    let who = join(&mut h, "Ada", [0., 0., 25.]);
    // Past it, close by.
    stands(&mut h, who, [1., 0., 0.6], 0.25);
    stands(&mut h, who, [3., 0., 0.6], 1.);
    assert!(!h.mechanism_open(WALL));
    h.take_events();
    stands(&mut h, who, [0.4, 0., 0.65], 1.);
    assert!(h.mechanism_open(WALL));
    let told: Vec<Event> = h.take_events().into_iter().map(|s| s.event).collect();
    assert!(told.iter().any(|e| matches!(e, Event::DoorGave { words, .. } if words == "The wall turns on a pin")), "{told:?}");
    assert!(h.glance(h.players[&who].unit).is_none(), "nothing is hidden there any more");
}

/// Nobody has to notice anything: a click on the wall works too.
#[test]
fn a_click_by_somebody_who_saw_the_clue_themselves_opens_it() {
    let mut h = with(false);
    let who = join(&mut h, "Ada", [0., 0., 2.5]);
    assert!(h.hides(who, WALL) && h.mechanism_hint(who).is_none());
    h.apply_intent(who, Intent::Interact(WALL.into()));
    assert!(h.mechanism_open(WALL));
}

#[test]
fn a_wall_that_shuts_again_waits_until_one_steps_back() {
    let mut h = with(true);
    let who = join(&mut h, "Ada", [0., 0., 0.7]);
    stands(&mut h, who, [0., 0., 0.8], 1.);
    assert!(h.mechanism_open(WALL));
    stands(&mut h, who, [0., 0., 0.78], 0.3);
    h.apply_intent(who, Intent::Interact(WALL.into()));
    assert!(!h.mechanism_open(WALL));
    stands(&mut h, who, [0., 0., 0.78], 2.);
    assert!(!h.mechanism_open(WALL), "it turned to and fro");
    stands(&mut h, who, [0., 0., 2.], 0.5);
    stands(&mut h, who, [0., 0., 0.7], 1.);
    assert!(h.mechanism_open(WALL));
}

#[test]
fn a_guest_and_a_save_know_what_was_noticed_and_what_is_open() {
    let mut h = with(false);
    let who = join(&mut h, "Ada", [0., 0., 3.]);
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, 0.);
    let mut guest = Host::from_snapshot(solvane_rules::test_rules(), OpenGround, "Den", vec![], None, &snap, who).unwrap();
    assert!(!guest.noticed(who, WALL));
    stands(&mut h, who, [0., 0., 2.], 1.);
    h.tick();
    let events = h.take_net_events();
    guest.apply_tick(&net.tick(&h, &events, 0.), who).unwrap();
    assert!(guest.noticed(who, WALL));
    stands(&mut h, who, [0., 0., 0.7], 1.);
    let save = h.world_save(solvane_rules::save::WorldSave::new("w", "test", 0), 0., 0, "test");
    let mut again = with(false);
    again.restore_world(&serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap());
    assert!(again.mechanism_open(WALL));
}
