use super::*;
use crate::camps;
use crate::encounters::{Camp, CampMob, CreatureLooks};
use crate::host::{Kit, OpenGround, Publisher, TICK_HZ};
use crate::intent::Intent;
use solvane_areas::dungeon::{DoorBar, DoorHandle, DoorLook, KeyCarrier, Pull};

const DOOR: &str = "den";
const OUT: Pos = [0., 0., 1.4];

/// A door at z = 0 whose bar lies behind it (-z), used by the camp `crew`.
fn spec(opens: DoorOpens, barred: bool) -> DoorSpec {
    DoorSpec {
        opens,
        open: "Push the door open".into(),
        shut: "It is locked".into(),
        says: "The hinges have been oiled".into(),
        look: DoorLook::Planks,
        close: "Shut the door".into(),
        bar: Some(DoorBar { side: DoorSide::Behind, outside: "Throw yourself against it".into(), lay: String::new(), down: barred, blows: 3 }),
        used_by: vec!["crew".into()],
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

/// The camp `id` with its mobs standing at `at`.
fn camp(h: &mut Host, id: &str, at: &[[f32; 2]]) -> Vec<UnitId> {
    static LOOKS: std::sync::OnceLock<CreatureLooks> = std::sync::OnceLock::new();
    let looks = LOOKS.get_or_init(|| CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap());
    let mut c = Camp::evicted();
    c.id = id.into();
    c.name = id.into();
    c.y = Some(0.);
    c.mobs = at
        .iter()
        .map(|&at| CampMob { creature: "redjaw_scout".into(), level: 5, at, yaw_deg: 0., role: "folk".into(), perch_y: None, hangs: None, statue: None, lies: None, from: None })
        .collect();
    camps::spawn(h, vec![c], looks, |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
    let c = h.camp_ids[id];
    h.camp_mobs[&c].clone()
}

/// For `s` seconds `unit` wants to walk by `v` (m/s), as a patrol does.
fn walk(h: &mut Host, unit: UnitId, v: Pos, s: f32) {
    let dt = 1. / TICK_HZ;
    for _ in 0..(s * TICK_HZ) as u32 {
        let order = crate::host::MobOrder { velocity: v, yaw_deg: 0., teleport: None, act: crate::host::LifeAct::Idle, slip: None };
        let [vx, _, vz] = h.stopped_by_gate(unit, order, dt).velocity;
        let m = h.mobs.get_mut(&unit).unwrap();
        m.speed_mps = vx.hypot(vz);
        m.feet = [m.feet[0] + vx * dt, 0., m.feet[2] + vz * dt];
        let feet = m.feet;
        h.fight.set_pos(unit, feet);
        h.tick += 1;
        h.door_users_tick();
    }
}

fn z(h: &Host, unit: UnitId) -> f32 {
    h.mobs[&unit].feet[2]
}

#[test]
fn they_go_through_their_door_and_shut_it_behind_them() {
    let mut h = with(&spec(by_hand(), false));
    let [mine, other] = [camp(&mut h, "crew", &[[0., -4.]])[0], camp(&mut h, "strangers", &[[0., 4.]])[0]];
    assert!(h.may_pass(mine, [0., 0., -1.], [0., 0., 1.]) && !h.may_pass(other, [0., 0., 1.], [0., 0., -1.]));
    walk(&mut h, other, [0., 0., -2.], 4.);
    assert!(z(&h, other) > 0. && !h.mechanism_open(DOOR), "it is not their door");
    h.mobs.get_mut(&other).unwrap().feet = [30., 0., 30.];
    h.take_events();
    walk(&mut h, mine, [0., 0., 2.], 3.6);
    assert!(z(&h, mine) > 1. && h.mechanism_open(DOOR), "{}", z(&h, mine));
    assert!(h.opened_fixtures().is_empty(), "its words wait for a player");
    walk(&mut h, mine, [0., 0., 2.], 3.);
    assert_eq!(h.door_stand(DOOR), Some(DoorStand::Shut));
    let swung: Vec<bool> = h.take_events().iter().filter_map(|e| match e.event {
        Event::DoorSwung { open, by: Some(by), .. } if by == mine => Some(open),
        _ => None,
    }).collect();
    assert_eq!(swung, [true, false]);
}

#[test]
fn whoever_stays_inside_lifts_the_bar_and_puts_it_back() {
    let mut h = with(&spec(by_hand(), true));
    let crew = camp(&mut h, "crew", &[[0., -2.], [3., -6.]]);
    walk(&mut h, crew[0], [0., 0., 2.], 6.);
    assert!(z(&h, crew[0]) > 4.);
    assert_eq!(h.door_stand(DOOR), Some(DoorStand::Barred), "the other one laid it again");
    walk(&mut h, crew[0], [0., 0., -2.], 7.);
    assert!(z(&h, crew[0]) < -2., "one inside heard the knock");
    // With nobody in there a bar holds for them too.
    h.mobs.get_mut(&crew[0]).unwrap().feet = [0., 0., 3.];
    h.mobs.get_mut(&crew[1]).unwrap().feet = [3., 0., -40.];
    h.swing_door(DOOR, DoorStand::Barred, None);
    walk(&mut h, crew[0], [0., 0., -2.], 4.);
    assert!(z(&h, crew[0]) > 0. && !h.mechanism_open(DOOR));
}

#[test]
fn nobody_shuts_a_door_while_they_fight_over_it() {
    let mut h = with(&spec(by_hand(), false));
    let who = h.join("Ada", [0., 0., 9.], 180.);
    let me = h.player(who).unwrap().unit;
    let mine = camp(&mut h, "crew", &[[0., -2.]])[0];
    h.fight.aggro(mine, me);
    walk(&mut h, mine, [0., 0., 2.], 3.);
    let there = h.mobs[&mine].feet;
    walk(&mut h, mine, [0.; 3], 3.);
    assert!(there[2] > 0.5 && h.mechanism_open(DOOR));
    h.fight.reset(mine);
    walk(&mut h, mine, [0.; 3], 3.);
    assert!(!h.mechanism_open(DOOR));
}

/// The key lies with the body for everybody who fought, and whoever takes it has it for all.
#[test]
fn a_key_on_a_belt_is_found_on_the_body() {
    let key = DoorOpens::Key { source: "den_key".into(), name: "tarred key".into() };
    let mut h = with(&DoorSpec { carried_by: vec![KeyCarrier { camp: "crew".into(), mob: 1 }], ..spec(key, false) });
    let crew = camp(&mut h, "crew", &[[0., 4.], [1., 4.]]);
    let who = h.join_as("Ada", Kit::new("warrior", "human", 5), [0., 0., 3.], 0.).unwrap();
    let friend = h.join_as("Bea", Kit::new("cleric", "human", 5), [0., 0., 3.], 0.).unwrap();
    let me = h.player(who).unwrap().unit;
    h.put_player(who, OUT, 180.);
    assert!(h.lock_near(who).is_some(), "a lock with a key can be picked");
    h.put_player(who, [0., 0., 3.], 0.);
    assert!(h.belt_key(crew[0]).is_none() && h.belt_key(crew[1]).is_some());
    for unit in crew.iter().copied() {
        h.reward_kill(unit, me);
    }
    let keys = |h: &Host| h.corpses().flat_map(|(_, c)| &c.things).filter(|(t, _)| door_key(t).is_some()).count();
    assert_eq!(keys(&h), 2, "one for each of the two who were there");
    assert!(crate::host::items::lies_s(&h.corpses[&crew[1]]) > crate::host::CORPSE_LOOT_S);

    let save = h.world_save(solvane_rules::save::WorldSave::new("w", "test", 0), 0., 0, "test");
    let mut again = with(&spec(by_hand(), false));
    again.restore_world(&save);
    assert!(again.mechanism_open("den_key"), "a world closed over the body never loses it");
    assert!(!h.mechanism_open("den_key"));
    h.enable_net_events();
    let mut net = Publisher::new();
    let mut guest = Host::from_snapshot(solvane_rules::test_rules(), OpenGround, "Den", vec![], None, &net.snapshot(&h, 0.), friend).unwrap();
    h.take_events();
    h.apply_intent(friend, Intent::Loot { corpse: crew[1] as u32, index: None });
    assert!(h.mechanism_open("den_key") && keys(&h) == 0 && h.belt_key(crew[1]).is_none());
    let found = |e: &Event| matches!(e, Event::ProgressKeyFound { fixture_id, .. } if fixture_id == "den_key");
    h.tick();
    let events = h.take_net_events();
    assert_eq!(events.iter().filter(|e| found(&e.event)).count(), 1);
    guest.apply_tick(&net.tick(&h, &events, 0.), friend).unwrap();
    assert!(guest.mechanism_open("den_key"));
    let bag = |h: &Host| h.inventory(friend).unwrap().cells().into_iter().filter(|(_, s)| s.is_some_and(|s| door_key(&s.thing).is_some())).count();
    assert_eq!(bag(&h), 0);
    h.put_player(who, OUT, 180.);
    h.apply_intent(who, Intent::Interact(DOOR.into()));
    assert!(h.mechanism_open(DOOR));
}

#[test]
fn a_winch_works_its_gate_both_ways_from_beside_it() {
    let handle = DoorHandle { at: [2.2, 0., 1.5], yaw: 0., pull: Pull::Wheel };
    let gate = DoorSpec { bar: None, used_by: vec![], handle: Some(handle), shut: "A winch beside it holds it down".into(), ..spec(by_hand(), false) };
    let mut h = with(&gate);
    let who = h.join("Ada", [-0.9, 0., -0.6], 180.);
    assert_eq!(h.mechanism_hint(who), Some("A winch beside it holds it down"));
    for open in [true, false, true] {
        h.put_player(who, [2.2, 0., 2.], 180.);
        assert_eq!(h.mechanism_hint(who), Some(if open { "Push the door open" } else { "Shut the door" }));
        h.apply_intent(who, Intent::Interact(DOOR.into()));
        assert_eq!(h.mechanism_open(DOOR), open);
    }
    h.swing_door(DOOR, DoorStand::Shut, None);
    h.put_player(who, [0., 0., -1.], 0.);
    h.apply_intent(who, Intent::Interact(DOOR.into()));
    assert!(!h.mechanism_open(DOOR), "nobody reaches a winch through its gate");
}

#[test]
fn blows_on_a_bar_are_heard() {
    let mut h = with(&spec(by_hand(), true));
    let who = h.join("Ada", OUT, 180.);
    let mine = camp(&mut h, "crew", &[[0., -12.]])[0];
    assert!(!h.fight().unit(mine).engaged());
    h.apply_intent(who, Intent::Interact(DOOR.into()));
    assert!(h.alarm_up(h.camp_ids["crew"]) && h.fight().unit(mine).engaged());
}

#[test]
fn a_crew_bars_its_door_under_an_alarm_and_lifts_the_bar_after_it() {
    let mut h = with(&spec(by_hand(), false));
    let mine = camp(&mut h, "crew_pair", &[[0., -3.]])[0];
    let part = crate::encounters::crew::CrewPart { crew: "crew".into(), pair: None, from: vec![], posts: vec![], haul: None };
    let c = h.camp_ids["crew_pair"];
    h.camps[c].crew = Some(part);
    assert!(h.may_pass(mine, [0., 0., -1.], [0., 0., 1.]), "the crew's id stands for its groups");
    h.crew_bars_doors("crew", true);
    assert_eq!(h.door_stand(DOOR), Some(DoorStand::Barred));
    // Its own people still get out, and the next look bars it behind them only if somebody is inside.
    walk(&mut h, mine, [0., 0., 2.], 4.);
    assert!(z(&h, mine) > 1.);
    h.crew_bars_doors("crew", true);
    assert_ne!(h.door_stand(DOOR), Some(DoorStand::Barred), "nobody is inside to lay it");
    h.mobs.get_mut(&mine).unwrap().speed_mps = 0.;
    camp(&mut h, "crew", &[[0., -4.]]);
    h.crew_bars_doors("crew", true);
    assert_eq!(h.door_stand(DOOR), Some(DoorStand::Barred));
    h.crew_bars_doors("crew", false);
    assert_eq!(h.door_stand(DOOR), Some(DoorStand::Shut));
}

/// In the maps of a cave a door lies open for those who live behind it, and for nobody else.
#[test]
#[ignore = "slow: maps a whole cave, near 100 ms"]
fn only_its_users_find_a_way_through_their_shut_door() {
    use crate::nav::WayBetween;
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
    h.install_mechanism(Mechanism::door(DOOR, [44., 0., 14.5], 90., [2.8, 3.2], &spec(by_hand(), false), false)).unwrap();
    h.share_cave_ways(crate::nav::caves::tests::den());
    let mine = camp(&mut h, "crew", &[[2., 14.]])[0];
    let other = camp(&mut h, "strangers", &[[3., 14.]])[0];
    let (from, to) = ([2., 0., 14.], [62., 0., 2.]);
    assert!(matches!(h.way_for(mine, from, to), WayBetween::Metres(_)));
    assert_eq!(h.way_for(other, from, to), WayBetween::Shut);
    assert_eq!(h.way_between(from, to), WayBetween::Shut);
    h.swing_door(DOOR, DoorStand::Open, None);
    assert!(matches!(h.way_for(other, from, to), WayBetween::Metres(_)));
    h.swing_door(DOOR, DoorStand::Shut, None);
    assert_eq!(h.way_for(other, from, to), WayBetween::Shut);
    assert!(matches!(h.way_for(mine, from, to), WayBetween::Metres(_)));
}
