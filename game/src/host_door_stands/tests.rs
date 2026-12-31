use super::*;
use crate::host::net::Publisher;
use crate::host::{Kit, OpenGround};
use crate::intent::Intent;
use solvane_areas::dungeon::{DoorBar, DoorLook};

const DOOR: &str = "den";

/// A door whose bar lies behind it (-z). `opens`, and whether the bar lies across it at first.
fn spec(opens: DoorOpens, down: bool) -> DoorSpec {
    DoorSpec {
        opens,
        open: "Push the door open".into(),
        shut: "It is locked".into(),
        says: "The hinges have been oiled".into(),
        look: DoorLook::Planks,
        close: "Shut the door".into(),
        bar: Some(DoorBar { side: DoorSide::Behind, outside: "Throw yourself against it".into(), lay: String::new(), down, blows: 3 }),
        ..DoorSpec::keyed("unused".into(), "key".into())
    }
}

fn by_hand() -> DoorOpens {
    DoorOpens::Hand { from: None, blows: 1 }
}

fn with(spec: &DoorSpec) -> Host {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
    h.install_mechanism(Mechanism::door(DOOR, [0.; 3], 0., [2.8, 3.2], spec, false).across(Some([6., 5.]))).unwrap();
    h
}

const OUT: Pos = [0., 0., 1.4];
const IN: Pos = [0., 0., -1.4];

fn work(h: &mut Host, who: PlayerId, at: Pos) -> Vec<Event> {
    h.put_player(who, at, 0.);
    h.take_events();
    h.apply_intent(who, Intent::Interact(DOOR.into()));
    h.take_events().into_iter().map(|e| e.event).collect()
}

fn blocked(h: &Host) -> bool {
    h.shut_between([0., 1., 1.], [0., 1., -1.])
}

#[test]
fn a_door_is_shut_again_and_says_its_words_once() {
    let mut h = with(&spec(by_hand(), false));
    let who = h.join("Ada", OUT, 180.);
    assert!(blocked(&h));
    assert!(work(&mut h, who, OUT).iter().any(|e| matches!(e, Event::DoorGave { .. })));
    assert!(h.mechanism_open(DOOR) && !blocked(&h));
    assert_eq!(h.mechanism_hint(who), Some("Shut the door"));
    assert!(work(&mut h, who, OUT).iter().any(|e| matches!(e, Event::DoorSwung { open: false, barred: false, .. })));
    assert!(!h.mechanism_open(DOOR) && blocked(&h));
    assert_eq!(h.mechanism_hint(who), Some("Push the door open"));
    let again = work(&mut h, who, OUT);
    assert!(again.iter().any(|e| matches!(e, Event::DoorSwung { open: true, .. })));
    assert!(!again.iter().any(|e| matches!(e, Event::DoorGave { .. })), "the party has read its words");
}

#[test]
fn it_never_falls_shut_on_anybody() {
    let mut h = with(&spec(by_hand(), false));
    let who = h.join("Ada", OUT, 180.);
    work(&mut h, who, OUT);
    let other = h.join("Bea", [0.3, 0., -0.2], 0.);
    let refused = Event::Refused { who, why: Refused::DoorwayBlocked };
    assert!(work(&mut h, who, OUT).contains(&refused));
    assert!(h.mechanism_open(DOOR));
    h.put_player(other, [0.3, 0., -2.], 0.);
    work(&mut h, who, OUT);
    assert!(!h.mechanism_open(DOOR));
}

#[test]
fn whoever_shuts_it_from_inside_lays_the_bar_and_only_they_lift_it() {
    let mut h = with(&spec(by_hand(), false));
    let who = h.join("Ada", IN, 0.);
    work(&mut h, who, IN);
    work(&mut h, who, IN);
    assert_eq!(h.door_stand(DOOR), Some(DoorStand::Barred));
    h.put_player(who, OUT, 180.);
    assert_eq!(h.mechanism_hint(who), Some("Throw yourself against it"));
    assert!(h.lock_near(who).is_none(), "no lock opens a bar");
    h.put_player(who, IN, 0.);
    assert_eq!(h.mechanism_hint(who), Some("Push the door open"));
    work(&mut h, who, IN);
    assert!(h.mechanism_open(DOOR));
}

/// A bar shuts nobody out for ever: it breaks, and then the door has none.
#[test]
fn blows_from_outside_break_the_bar_for_good() {
    let mut h = with(&spec(by_hand(), true));
    let who = h.join("Ada", OUT, 180.);
    assert_eq!(h.door_stand(DOOR), Some(DoorStand::Barred));
    let mut struck = 0;
    for _ in 0..100 {
        struck += work(&mut h, who, OUT).iter().filter(|e| matches!(e, Event::DoorStruck { .. })).count();
        if h.mechanism_open(DOOR) {
            break;
        }
        assert!(blocked(&h));
        h.tick();
    }
    assert_eq!(struck, 3, "it takes its time over every blow");
    assert!(h.mechanism_open(DOOR) && !h.has_bar(DOOR));
    work(&mut h, who, IN);
    assert_eq!(h.door_stand(DOOR), Some(DoorStand::Shut), "there is nothing left to bar it with");
}

/// Whoever lives there can bar a door that no player ever opened, and take that back.
#[test]
fn an_unopened_door_is_barred_and_still_opens_in_its_own_way() {
    let mut h = with(&spec(by_hand(), false));
    let who = h.join("Ada", IN, 0.);
    assert!(h.swing_door(DOOR, DoorStand::Barred, None));
    assert!(h.opened_fixtures().is_empty());
    assert!(work(&mut h, who, IN).iter().any(|e| matches!(e, Event::DoorGave { .. })));
    assert!(h.mechanism_open(DOOR) && !blocked(&h));
}

#[test]
fn a_locked_door_wants_its_key_each_time_but_not_from_the_side_of_its_bar() {
    let mut h = with(&spec(DoorOpens::Key { source: "ring".into(), name: "key".into() }, false));
    h.install_mechanism(Mechanism::key_source("ring", [30., 0., 0.], "Take", "key")).unwrap();
    let who = h.join("Ada", OUT, 180.);
    assert!(work(&mut h, who, OUT).iter().any(|e| matches!(e, Event::DoorShut { .. })));
    assert!(work(&mut h, who, IN).iter().any(|e| matches!(e, Event::DoorGave { .. })), "nobody is locked in");
    h.swing_door(DOOR, DoorStand::Shut, None);
    assert!(work(&mut h, who, OUT).iter().any(|e| matches!(e, Event::DoorShut { .. })));
    assert!(h.lock_near(who).is_some());
    h.restore_fixtures(&["ring".into()]);
    work(&mut h, who, OUT);
    assert!(h.mechanism_open(DOOR));
}

#[test]
fn guests_and_saves_see_the_door_as_it_stands() {
    let spec = spec(by_hand(), false);
    let mut h = with(&spec);
    let who = h.join_as("Ada", Kit::new("warrior", "human", 1), OUT, 0.).unwrap();
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, 0.);
    let copy = |snap: &crate::host::net::WorldSnap| {
        let mut g = Host::from_snapshot(solvane_rules::test_rules(), OpenGround, "Den", vec![], None, snap, who).unwrap();
        g.install_mechanism(Mechanism::door(DOOR, [0.; 3], 0., [2.8, 3.2], &spec, false)).unwrap();
        g
    };
    let mut guest = copy(&snap);
    for (at, stand) in [(OUT, DoorStand::Open), (IN, DoorStand::Barred), (IN, DoorStand::Open), (OUT, DoorStand::Shut)] {
        work(&mut h, who, at);
        assert_eq!(h.door_stand(DOOR), Some(stand));
        h.tick();
        let events = h.take_net_events();
        guest.apply_tick(&net.tick(&h, &events, 0.), who).unwrap();
        assert_eq!(guest.door_stand(DOOR), Some(stand));
        assert_eq!(blocked(&guest), stand != DoorStand::Open);
        let late = copy(&net.snapshot(&h, 0.));
        assert_eq!(late.door_stand(DOOR), Some(stand));
        let save = h.world_save(solvane_rules::save::WorldSave::new("w", "test", 0), 0., 0, "test");
        let mut again = with(&spec);
        again.restore_world(&serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap());
        assert_eq!(again.door_stand(DOOR), Some(stand), "in the save");
        assert_eq!(blocked(&again), stand != DoorStand::Open);
    }
    assert!(net.tick(&h, &[], 0.).door_stands.is_none(), "sent only when one moved");
}

/// A world saved before doors could be shut has them only in the list.
#[test]
fn a_door_opened_in_an_old_save_is_open() {
    let mut h = with(&spec(by_hand(), true));
    h.restore_fixtures(&[DOOR.into()]);
    assert_eq!(h.door_stand(DOOR), Some(DoorStand::Open));
    assert!(!blocked(&h));
}
