use super::*;
use crate::host::net::Publisher;
use crate::host::{Kit, OpenGround, TICK_HZ};
use crate::intent::Intent;
use solvane_areas::dungeon::{Clue, DoorLook, WIRE_UP_M};
use solvane_rules::inventory::{Goods, Thing};

const WALL: &str = "den/wall";

fn small(id: &str, is: Hides) -> Secret {
    Secret { id: id.into(), is, within: None, at: [0.; 3], yaw_deg: 0., wide_m: 4., distance_m: 6., clues: vec![], rock_m: [0.; 3], opened_by: None }
}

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
    h.install_secret(Secret { clues: vec![Clue::Footprints], ..small(WALL, Hides::Wall) });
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

/// An ordinary thing opens the wall for anybody who tries it, whatever they have noticed; every other
/// thing gives a little just the same and opens nothing.
#[test]
fn the_right_torch_opens_the_wall_and_any_other_only_turns() {
    use solvane_areas::dungeon::{Opener, Thing as Ordinary};
    let (torch, other) = ([4., 0., 3.], [-4., 0., 3.]);
    let mut h = with(false);
    let opened_by = Some(Opener { thing: Ordinary::Light, at: torch });
    h.install_secret(Secret { opened_by, ..small(WALL, Hides::Wall) });
    let ada = join(&mut h, "Ada", [0., 0., 12.]);
    let tries = |h: &mut Host, thing, at: Pos| {
        h.tick += u64::from(TICK_HZ as u32);
        h.take_events();
        h.apply_intent(ada, Intent::Try { thing, at });
        let events = h.take_events();
        let tried = events.iter().filter(|e| matches!(e.event, Event::Tried { who, .. } if who == ada)).count();
        (tried, h.mechanism_open(WALL))
    };
    assert_eq!(tries(&mut h, Ordinary::Light, torch), (0, false), "too far");
    h.put_player(ada, [0., 0., 3.], 0.);
    assert!(h.hides(ada, WALL));
    assert_eq!(tries(&mut h, Ordinary::Light, other), (1, false));
    assert_eq!(tries(&mut h, Ordinary::Barrel, torch), (1, false));
    assert_eq!(tries(&mut h, Ordinary::Light, [f32::NAN; 3]), (0, false));
    assert_eq!(tries(&mut h, Ordinary::Light, torch), (1, true));
    assert!(h.noticed(ada, WALL), "who opened it knows it");
    // It opens the wall and never shuts it: trying on is no way to lock a friend in.
    assert_eq!(tries(&mut h, Ordinary::Light, torch), (1, true));
    h.apply_intent(ada, Intent::Try { thing: Ordinary::Light, at: torch });
    assert!(!h.take_events().iter().any(|e| matches!(e.event, Event::Tried { .. })), "not twice at once");
}

#[test]
fn it_is_noticed_from_its_distance_by_each_for_themselves_and_without_a_word() {
    let mut h = with(false);
    let (ada, bob) = (join(&mut h, "Ada", [0., 0., 25.]), join(&mut h, "Bob", [0., 0., 25.]));
    let far = h.notices_m(ada, 6., Apparent::Unseen).unwrap();
    assert!(far < h.notices_m(ada, 6., Apparent::Secret).unwrap());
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

/// It looks like the wall round it: no click finds it, and no prompt tells of it.
#[test]
fn a_click_finds_it_only_once_it_was_noticed() {
    let mut h = with(false);
    let who = join(&mut h, "Ada", [0., 0., 2.5]);
    assert!(h.hides(who, WALL) && h.mechanism_hint(who).is_none());
    assert!(h.mechanism_at(who, [0.4, 1.5, 0.3]).is_none());
    h.apply_intent(who, Intent::Interact(WALL.into()));
    assert!(!h.mechanism_open(WALL));
    stands(&mut h, who, [0., 0., 1.4], 1.);
    h.put_player(who, [0., 0., 2.5], 0.);
    assert_eq!(h.mechanism_at(who, [0.4, 1.5, 0.3]), Some((WALL, true)));
    h.apply_intent(who, Intent::Interact(WALL.into()));
    assert!(h.mechanism_open(WALL));
}

/// The rock before it reaches far out into the room here, farther on one side.
#[test]
fn rock_before_it_is_leaned_on_and_worked_where_it_ends() {
    let rocky = || {
        let mut h = with(false);
        h.install_secret(Secret { rock_m: [1., 2., 3.6], clues: vec![Clue::Footprints], ..small(WALL, Hides::Wall) });
        h
    };
    let mut h = rocky();
    let who = join(&mut h, "Ada", [0., 0., 25.]);
    stands(&mut h, who, [0., 0., 3.1], 1.);
    assert!(!h.mechanism_open(WALL), "a step before it");
    assert!(h.noticed(who, WALL), "close enough to see");
    h.put_player(who, [1.2, 0., 5.5], 0.);
    assert_eq!(h.mechanism_at(who, [1.1, 1.5, 3.5]), Some((WALL, true)));
    stands(&mut h, who, [0., 0., 2.4], 1.);
    assert!(h.mechanism_open(WALL));
    let mut h = rocky();
    let who = join(&mut h, "Bob", [1.2, 0., 25.]);
    stands(&mut h, who, [1.2, 0., 4.], 1.);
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
    stands(&mut h, who, [0., 0., 1.6], 1.);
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

/// A den with one small thing hidden in it.
fn den(is: Hides, name: &str) -> Host {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
    h.install_mechanism(Mechanism::hidden("den/it", [0.; 3], is, "Try it", name)).unwrap();
    h.install_secret(small("den/it", is));
    h
}

fn walks(h: &mut Host, who: PlayerId, from: Pos, to: Pos) {
    for i in 0..=20 {
        let t = i as f32 / 20.;
        stands(h, who, std::array::from_fn(|k| from[k] + (to[k] - from[k]) * t), 1. / TICK_HZ);
    }
}

#[test]
fn a_loose_stone_gives_up_what_is_behind_it_once() {
    let mut h = den(Hides::Stone, "");
    let who = join(&mut h, "Ada", [0., 0., 25.]);
    assert!(h.near_mechanism(who).is_none());
    stands(&mut h, who, [0., 0., 1.4], 1.);
    assert_eq!((h.mechanism_hint(who), h.cache_noun("den/it")), (Some("Try it"), Some("hiding place")));
    h.apply_intent(who, Intent::Interact("den/it".into()));
    assert!(h.mechanism_open("den/it"));
    assert!(h.take_events().iter().any(|e| matches!(&e.event, Event::CacheLooted { fixture, .. } if fixture == "den/it")));
}

/// Shut in its chest nobody sees it; in the empty chest whoever reaches in once more finds it too.
#[test]
fn a_false_bottom_shows_once_its_chest_is_empty() {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
    let rope = Thing::Goods(Goods { id: "rope".into(), name: "Rope".into(), kind: "junk".into(), value: 1, weight: 1. });
    h.install_mechanism(Mechanism::chest("den/box", [0.; 3], rope)).unwrap();
    h.install_mechanism(Mechanism::hidden("den/it", [0.; 3], Hides::Bottom, "Lift the board", "")).unwrap();
    h.install_secret(Secret { within: Some("den/box".into()), ..small("den/it", Hides::Bottom) });
    let (ada, bob) = (join(&mut h, "Ada", [0., 0., 1.5]), join(&mut h, "Bob", [0., 0., 25.]));
    stands(&mut h, ada, [0., 0., 1.5], 1.);
    assert!(!h.noticed(ada, "den/it") && h.near_mechanism(ada) == Some("den/box"));
    h.apply_intent(ada, Intent::Interact("den/it".into()));
    assert!(!h.mechanism_open("den/it"), "through the shut lid");
    h.apply_intent(ada, Intent::Interact("den/box".into()));
    assert!(h.mechanism_open("den/box") && !h.mechanism_open("den/it"));
    stands(&mut h, ada, [0., 0., 1.5], 1.);
    assert_eq!(h.mechanism_hint(ada), Some("Lift the board"));
    // Bob has noticed nothing and tries the chest.
    h.put_player(bob, [0., 0., 2.], 0.);
    assert!(h.hides(bob, "den/it"));
    h.apply_intent(bob, Intent::Interact("den/box".into()));
    assert!(h.mechanism_open("den/it"));
}

#[test]
fn hidden_words_are_read_for_everybody() {
    let mut h = den(Hides::Writing, "Nobody paid.");
    let who = join(&mut h, "Ada", [0., 0., 2.]);
    h.apply_intent(who, Intent::Interact("den/it".into()));
    assert!(h.take_events().iter().any(|e| matches!(&e.event, Event::ProgressKeyFound { key_name, pulled: false, .. } if key_name == "Nobody paid.")));
}

#[test]
fn a_wire_goes_when_one_walks_through_it_and_not_when_one_jumps_over_it() {
    let trips = |up: f32, x: f32| {
        let mut h = den(Hides::Tripwire, "");
        let who = join(&mut h, "Ada", [x, 0., 2.]);
        // (Seeing it helps nobody who walks on.)
        stands(&mut h, who, [x, 0., 2.], 1.);
        assert!(h.noticed(who, "den/it"));
        walks(&mut h, who, [x, up, 2.], [x, up, -2.]);
        h.mechanism_open("den/it")
    };
    assert!(trips(0., 0.5));
    assert!(!trips(WIRE_UP_M + 0.1, 0.5), "over it");
    assert!(!trips(0., 2.6), "past its end");
}

/// Whoever is in earshot of the wire comes for whoever went through it, and for nobody who cut it.
#[test]
fn a_tripped_wire_wakes_the_camp_and_a_cut_one_does_not() {
    for cut in [false, true] {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
        h.install_mechanism(Mechanism::hidden("den/it", [0.; 3], Hides::Tripwire, "Cut the wire", "")).unwrap();
        h.install_secret(small("den/it", Hides::Tripwire));
        let who = join(&mut h, "Ada", [0., 0., 3.]);
        let scout = h.spawn_mob("redjaw_scout", 5, [0., 0., -14.], 180., 0, 0).unwrap();
        h.take_events();
        if cut {
            h.apply_intent(who, Intent::Interact("den/it".into()));
            assert!(h.mechanism_open("den/it"));
        }
        walks(&mut h, who, [0., 0., 1.], [0., 0., -1.]);
        assert_eq!(h.take_events().iter().any(|e| matches!(e.event, Event::AlarmRaised { .. })), !cut);
        assert_eq!(h.fight().unit(scout).engaged(), !cut);
    }
}
