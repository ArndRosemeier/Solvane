use super::*;
use crate::encounters::Camp;
use crate::host::net::Publisher;
use crate::host::{Kit, OpenGround};

const PIT: &str = "test_pit";
const SNARE: &str = "test_snare";
const AT: Pos = [0., 0., 0.];
const LOOP: Pos = [20., 0., 0.];

fn trap(id: &str, is: Hides, at: Pos) -> Trap {
    Trap { id: id.into(), is, at, yaw_deg: 0., moths: None, camp: "robbers".into() }
}

/// A pit at the origin and a snare 20 m east; its owners, three of them, 60 m south, and a pack of
/// dogs 20 m north.
fn place() -> Host {
    let camp = |id: &str, creature: &str, z: f32, n: usize| -> Camp {
        let mobs: Vec<_> = (0..n).map(|i| serde_json::json!({"creature": creature, "level": 4, "at": [2 * i, 0]})).collect();
        serde_json::from_value(serde_json::json!({"id": id, "name": id, "at": [0, z], "mobs": mobs})).unwrap()
    };
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
    for t in [trap(PIT, Hides::Pit, AT), trap(SNARE, Hides::Snare, LOOP)] {
        h.install_mechanism(Mechanism::hidden(&t.id, t.at, t.is, "Open it", "Trap")).unwrap();
        h.install_trap(t);
    }
    h.spawn_camps(vec![camp("robbers", "wharf_rat", 60., 3), camp("dogs", "feral_dog", -40., 2)], |_, _, _| Ok(0.)).unwrap();
    h
}

fn join(h: &mut Host, name: &str, at: Pos) -> (PlayerId, UnitId) {
    let who = h.join_as(name, Kit::new("warrior", "human", 5), at, 0.).unwrap();
    (who, h.players[&who].unit)
}

fn stands(h: &mut Host, who: PlayerId, at: Pos, s: f32) {
    for _ in 0..(s * TICK_HZ as f32) as u32 {
        h.put_player(who, at, 0.);
        h.tick();
    }
}

fn of(h: &Host, camp: &str) -> Vec<UnitId> {
    h.camp_mobs[&h.camp_ids[camp]].iter().copied().collect()
}

#[test]
fn whoever_falls_in_is_hurt_a_little_once_and_two_of_the_owners_come() {
    let mut h = place();
    let (who, unit) = join(&mut h, "Ada", [0., 0., 6.]);
    stands(&mut h, who, [0., 0., 6.], 1.);
    assert!(!h.mechanism_open(PIT));
    let full = h.fight.unit(unit).hp();
    h.traps_tick(1.);
    h.put_player(who, [0.5, 0., 0.5], 0.);
    h.traps_tick(1.);
    assert!(h.mechanism_open(PIT));
    let lost = full - h.fight.unit(unit).hp();
    let harm = h.fight.max_hp(unit) * h.rules.ai.traps.harm;
    assert!((lost - harm).abs() < 1., "{lost} of {harm}");
    let mut coming: Vec<UnitId> = of(&h, "robbers").into_iter().filter(|u| h.fight.unit(*u).engaged()).collect();
    coming.sort();
    assert_eq!(coming.len(), h.rules.ai.traps.come, "a pair, never the camp");
    assert!(of(&h, "dogs").iter().all(|u| !h.fight.unit(*u).engaged()), "nobody else minds");
    // Down there, and up again: it is open, and hurts nobody any more.
    let left = h.fight.unit(unit).hp();
    for at in [[0., -2.5, 0.], [0., 0., 3.], [0., 0., 0.], [0., -2.5, 0.]] {
        h.put_player(who, at, 0.);
        h.traps_tick(1.1);
    }
    assert_eq!(h.fight.unit(unit).hp(), left);
}

#[test]
fn nobody_dies_of_a_fall_and_whoever_jumps_is_over_it() {
    let mut h = place();
    let (who, unit) = join(&mut h, "Ada", [0., 0., 6.]);
    h.put_player(who, [0., 0.6, 0.], 0.);
    h.traps_tick(1.);
    assert!(!h.mechanism_open(PIT), "jumped over it");
    h.fight.keep_wounds(unit, 0.05);
    h.put_player(who, AT, 0.);
    h.traps_tick(1.);
    assert!(h.mechanism_open(PIT) && h.fight.unit(unit).alive());
}

#[test]
fn a_hand_that_pulls_the_cover_away_wakes_nobody() {
    let mut h = place();
    let (who, unit) = join(&mut h, "Ada", [0., 0., 2.2]);
    let full = h.fight.unit(unit).hp();
    h.apply_intent(who, crate::intent::Intent::Interact(PIT.into()));
    h.traps_tick(1.);
    assert!(h.mechanism_open(PIT));
    assert_eq!(h.fight.unit(unit).hp(), full);
    assert!(of(&h, "robbers").iter().all(|u| !h.fight.unit(*u).engaged()));
}

#[test]
fn a_snare_holds_the_foot_for_a_moment_and_costs_nothing() {
    let mut h = place();
    let (who, unit) = join(&mut h, "Ada", [20., 0., 6.]);
    let full = h.fight.unit(unit).hp();
    h.put_player(who, [20.2, 0., 0.], 0.);
    h.traps_tick(1.);
    assert!(h.mechanism_open(SNARE) && h.fight.has_tag(unit, "snared_foot"));
    assert_eq!(h.fight.unit(unit).hp(), full);
    let held = h.rules.ai.traps.snare.duration;
    stands(&mut h, who, [20.2, 0., 0.], held + 0.5);
    assert!(!h.fight.has_tag(unit, "snared_foot"));
}

#[test]
fn an_enemy_who_runs_across_it_falls_in_and_its_owner_walks_round() {
    let mut h = place();
    let (who, unit) = join(&mut h, "Ada", [0., 0., 12.]);
    let [dog, robber] = [of(&h, "dogs")[0], of(&h, "robbers")[0]];
    for u in [dog, robber] {
        h.mobs.get_mut(&u).unwrap().feet = [0., 0., -8.];
        h.fight.set_pos(u, [0., 0., -8.]);
    }
    // The owner goes round it and never over it.
    let mut feet = [0., 0., -8.];
    for _ in 0..200 {
        let m = h.mobs.get_mut(&robber).unwrap();
        m.feet = feet;
        let to = h.round_pits(&h.mobs[&robber], [0., 0., 12.]);
        let [x, _, z] = flat::ahead(feet, flat::yaw_to(feet, to), 0.25);
        feet = [x, 0., z];
        assert!(flat::dist(feet, AT) > RADIUS_M + 0.3, "{feet:?}");
    }
    assert!(feet[2] > 10., "it got there: {feet:?}");
    // The dog knows of nothing.
    let to = h.round_pits(&h.mobs[&dog], [0., 0., 12.]);
    assert_eq!(to, [0., 0., 12.]);
    h.fight.aggro(dog, unit);
    h.mobs.get_mut(&dog).unwrap().feet = AT;
    let full = h.fight.unit(dog).hp();
    h.put_player(who, [0., 0., 12.], 0.);
    h.traps_tick(5.);
    assert!(h.mechanism_open(PIT) && h.fight.has_tag(dog, "in_a_pit"));
    assert!(h.fight.unit(dog).hp() < full && h.fight.unit(dog).alive());
}

#[test]
fn it_is_laid_out_again_only_once_nobody_is_near() {
    let mut h = place();
    let (who, _) = join(&mut h, "Ada", [0., 0., 2.2]);
    h.apply_intent(who, crate::intent::Intent::Interact(PIT.into()));
    stands(&mut h, who, [0., 0., 100.], 2.);
    assert!(h.mechanism_open(PIT));
    stands(&mut h, who, [0., 0., 140.], 2.);
    assert!(!h.mechanism_open(PIT));
}

#[test]
fn a_guest_and_a_save_know_which_are_open() {
    let mut h = place();
    let (who, _) = join(&mut h, "Ada", [0., 0., 2.2]);
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, 0.);
    let mut guest = Host::from_snapshot(solvane_rules::test_rules(), OpenGround, "Downs", vec![], None, &snap, who).unwrap();
    h.apply_intent(who, crate::intent::Intent::Interact(PIT.into()));
    h.tick();
    let events = h.take_net_events();
    guest.apply_tick(&net.tick(&h, &events, 0.), who).unwrap();
    assert!(guest.mechanism_open(PIT) && !guest.mechanism_open(SNARE));
    let save = h.world_save(solvane_rules::save::WorldSave::new("w", "test", 0), 0., 0, "test");
    let mut again = place();
    again.restore_world(&serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap());
    assert!(again.mechanism_open(PIT) && !again.mechanism_open(SNARE));
}

const WEB: &str = "test_web";
const HANGS: Pos = [-40., 0., 0.];

/// [`place`] with a web 40 m west, across the way south, and its moths 10 m north of it.
fn with_a_web() -> Host {
    let mut h = place();
    let web = Trap { moths: Some([-40., 0., -10.]), ..trap(WEB, Hides::Web, HANGS) };
    h.install_mechanism(Mechanism::hidden(WEB, HANGS, Hides::Web, "Cut it", "Web")).unwrap();
    h.install_mechanism(Mechanism::hidden(&moths_of(WEB), web.moths.unwrap(), Hides::Web, "Scare them", "Moths")).unwrap();
    h.install_secret(solvane_areas::dungeon::Secret {
        id: WEB.into(), is: Hides::Web, within: None, at: HANGS, yaw_deg: 0., wide_m: 0., distance_m: 4., clues: vec![], rock_m: [0.; 3], opened_by: None,
    });
    h.install_trap(web);
    h
}

#[test]
fn a_web_holds_whoever_walks_into_it_and_nobody_beside_it() {
    let mut h = with_a_web();
    let (who, unit) = join(&mut h, "Ada", [-38.5, 0., 4.]);
    for beside in [[-38.5, 0., 0.], [-40., 0., 0.8]] {
        h.put_player(who, beside, 0.);
        h.traps_tick(1.);
        assert!(!h.mechanism_open(WEB), "{beside:?}");
    }
    let full = h.fight.unit(unit).hp();
    h.put_player(who, [-41., 0.3, 0.1], 0.);
    h.traps_tick(1.);
    assert!(h.mechanism_open(WEB) && h.fight.has_tag(unit, "webbed"));
    assert_eq!(h.fight.unit(unit).hp(), full);
    assert_eq!(of(&h, "robbers").iter().filter(|u| h.fight.unit(**u).engaged()).count(), h.rules.ai.traps.come);
}

#[test]
fn moths_that_fly_up_show_the_web_to_everybody_until_they_come_back() {
    let mut h = with_a_web();
    let (who, _) = join(&mut h, "Ada", [-40., 0., -30.]);
    stands(&mut h, who, [-40., 0., -20.], 1.);
    assert!(h.hides(who, WEB) && !h.dusted(WEB));
    // They fly up before one is at the web.
    stands(&mut h, who, [-40., 0., -15.], 1.);
    assert!(h.dusted(WEB) && !h.hides(who, WEB) && !h.noticed(who, WEB));
    let dust = h.rules.ai.traps.dust_s;
    stands(&mut h, who, [-40., 0., -15.], dust + 2.);
    assert!(h.dusted(WEB), "not while somebody stands there");
    stands(&mut h, who, [-40., 0., -20.], 2.);
    assert!(!h.dusted(WEB) && h.hides(who, WEB));
}

#[test]
fn a_hand_scares_the_moths_up_and_a_guest_and_a_save_know_it() {
    let mut h = with_a_web();
    let (who, _) = join(&mut h, "Ada", [-40., 0., -20.]);
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, 0.);
    let mut guest = Host::from_snapshot(solvane_rules::test_rules(), OpenGround, "Downs", vec![], None, &snap, who).unwrap();
    assert!(h.spring(&moths_of(WEB)));
    h.tick();
    let events = h.take_net_events();
    guest.apply_tick(&net.tick(&h, &events, 0.), who).unwrap();
    assert!(guest.dusted(WEB) && !guest.mechanism_open(WEB));
    let save = h.world_save(solvane_rules::save::WorldSave::new("w", "test", 0), 0., 0, "test");
    let mut again = with_a_web();
    again.restore_world(&serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap());
    let (who, _) = join(&mut again, "Ada", [-40., 0., -20.]);
    assert!(again.dusted(WEB));
    let dust = again.rules.ai.traps.dust_s;
    stands(&mut again, who, [-40., 0., -20.], dust + 3.);
    assert!(!again.dusted(WEB), "whoever loads a save sees them come back too");
}
