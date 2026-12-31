use super::*;
use crate::encounters::Camp;
use crate::host::net::Publisher;
use crate::host::{Event, Kit, LifeLook, OpenGround, PlayerId, TICK_HZ};
use solvane_areas::overland_cells::Population;

fn camp(id: &str, x: f32, mobs: serde_json::Value) -> Camp {
    let c = serde_json::json!({"id": id, "name": "Loom", "at": [x, 0], "y": 0, "mobs": mobs});
    Camp { sleeps: true, ..serde_json::from_value(c).unwrap() }
}

fn one(id: &str, x: f32) -> Camp {
    camp(id, x, serde_json::json!([{"creature": "tunnel_weaver", "level": 3, "hangs": 4}]))
}

/// The visitor stands 15 m off.
fn cave(density: Population, camps: Vec<Camp>) -> (Host, PlayerId) {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Cave", vec![]);
    h.set_crew_density(density);
    for c in camps {
        let looks = vec![LifeLook { can: vec![], walk_mps: 1.5 }; c.mobs.len()];
        h.register_sleepy_camp(c, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
    let who = h.join_as("Ava", Kit::new("warrior", "human", 3), [15., 0., 0.], 0.).unwrap();
    h.fight.set_unhurt(h.player(who).unwrap().unit, true);
    run(&mut h, 1.0);
    (h, who)
}

/// Every mob goes where the host sends it.
fn run(h: &mut Host, s: f32) {
    for _ in 0..(s * TICK_HZ) as usize {
        h.tick();
        let units: Vec<UnitId> = h.awake_mobs().iter().copied().collect();
        for u in units {
            if let Some(o) = h.mob_order(u, 1. / TICK_HZ) {
                let f = h.mobs[&u].feet;
                h.report_mob(u, [f[0] + o.velocity[0] / TICK_HZ, 0., f[2] + o.velocity[2] / TICK_HZ], false);
            }
        }
    }
}

fn mob<'a>(h: &'a Host, camp: &str) -> &'a Mob {
    &h.mobs[&h.camp_mobs[&h.camp_ids[camp]][0]]
}

#[test]
fn it_drops_for_whoever_comes_near_strikes_later_and_climbs_up_again() {
    let (mut h, who) = cave(Population::Low, vec![one("loom", 0.)]);
    let unit = mob(&h, "loom").unit;
    h.put_player(who, [5., 0., 0.], 0.);
    run(&mut h, 2.);
    assert!(mob(&h, "loom").hangs_up() && !h.fight.unit(unit).engaged(), "a lurker lets one come nearer than others do");
    h.put_player(who, [3., 0., 0.], 0.);
    run(&mut h, 0.2);
    assert!(!mob(&h, "loom").hangs_up() && h.fight.unit(unit).engaged());
    assert!(h.take_events().iter().any(|e| matches!(e.event, Event::CrewSays { by, word: CrewWord::Drops } if by == unit)));
    run(&mut h, 0.8);
    assert!(flat::dist(mob(&h, "loom").feet, [0.; 3]) < 0.1, "it is still on its way down");
    let hits = |h: &mut Host| h.take_events().iter().filter(|e| matches!(&e.event, Event::Fight(solvane_rules::fight::FightEvent::Hit { user, .. }) if *user == unit)).count();
    assert_eq!(hits(&mut h), 0, "nobody is hit out of nowhere");
    run(&mut h, 4.);
    assert!(hits(&mut h) > 0, "then it strikes");
    h.put_player(who, [9., 0., 0.], 0.);
    run(&mut h, 3.);
    assert!(mob(&h, "loom").feet[0] > 2., "then it comes: {:?}", mob(&h, "loom").feet);
    // With nobody left to fight it goes home, and up when nobody stands near.
    let foe = h.player(who).unwrap().unit;
    h.fight.set_aggro_off(foe, true);
    run(&mut h, 12.);
    assert!(!mob(&h, "loom").hangs_up(), "somebody stands there");
    h.put_player(who, [22., 0., 0.], 0.);
    run(&mut h, 20.);
    assert!(mob(&h, "loom").hangs_up(), "{:?}", mob(&h, "loom"));
}

#[test]
fn a_shot_brings_it_down_and_only_two_come_at_once() {
    let line = ["a", "b", "c", "d"].iter().enumerate().map(|(i, id)| one(id, i as f32)).collect();
    let (mut h, who) = cave(Population::Low, line);
    let foe = h.player(who).unwrap().unit;
    let a = mob(&h, "a").unit;
    h.fight.aggro(a, foe);
    run(&mut h, 0.2);
    let up = |h: &Host| ["a", "b", "c", "d"].iter().filter(|id| mob(h, id).hangs_up()).count();
    assert_eq!(up(&h), 3, "its neighbours of other camps stay where they are");
    h.put_player(who, [1.5, 0., 0.], 0.);
    run(&mut h, 3.);
    assert_eq!(up(&h), 2, "two of them are enough for one visitor");
}

#[test]
fn it_is_hidden_until_noticed_and_guests_see_it_drop() {
    let (mut h, who) = cave(Population::Low, vec![one("loom", 0.)]);
    let unit = mob(&h, "loom").unit;
    h.journal.keep_for_guests(true);
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, 0.);
    let mut guest = Host::from_snapshot(solvane_rules::test_rules(), OpenGround, "Cave", vec![], None, &snap, who).unwrap();
    assert!(h.waits_unnoticed(who, mob(&h, "loom")) && guest.mobs[&unit].hangs_up());
    h.put_player(who, [3., 0., 0.], 0.);
    run(&mut h, 0.3);
    assert!(!h.waits_unnoticed(who, mob(&h, "loom")));
    let events = h.take_events();
    guest.apply_tick(&net.tick(&h, &events, 0.), who).unwrap();
    assert!(!guest.mobs[&unit].hangs_up());
}

#[test]
fn the_monster_density_decides_how_many_hang_there() {
    let some = || camp("loom", 0., serde_json::json!([
        {"creature": "tunnel_weaver", "level": 3, "hangs": 4},
        {"creature": "tunnel_weaver", "level": 3, "hangs": 4, "at": [2, 0], "from": "high"}
    ]));
    let count = |d| cave(d, vec![some()]).0.camp_mobs.values().flatten().count();
    assert_eq!((count(Population::Low), count(Population::Normal), count(Population::High)), (1, 1, 2));
}

#[test]
fn a_statue_wakes_for_whoever_comes_near_and_is_stone_again_in_its_place() {
    let guard = serde_json::json!([{"creature": "lens_ward", "level": 10, "statue": 4, "yaw_deg": 70}]);
    let (mut h, who) = cave(Population::Low, vec![camp("hall", 0., guard)]);
    let unit = mob(&h, "hall").unit;
    assert!(h.waits_unnoticed(who, mob(&h, "hall")));
    h.put_player(who, [6., 0., 0.], 0.);
    run(&mut h, 2.);
    assert!(mob(&h, "hall").hangs_up() && !h.fight.unit(unit).engaged());
    h.put_player(who, [3., 0., 0.], 0.);
    run(&mut h, 0.2);
    assert!(!mob(&h, "hall").hangs_up() && h.fight.unit(unit).engaged());
    assert!(h.take_events().iter().any(|e| matches!(e.event, Event::CrewSays { by, word: CrewWord::Wakes } if by == unit)));
    h.put_player(who, [9., 0., 0.], 0.);
    run(&mut h, 1.);
    assert!(flat::dist(mob(&h, "hall").feet, [0.; 3]) < 0.1, "it is not awake yet");
    run(&mut h, 3.);
    assert!(mob(&h, "hall").feet[0] > 1., "then it comes");
    let foe = h.player(who).unwrap().unit;
    h.fight.set_aggro_off(foe, true);
    h.put_player(who, [30., 0., 0.], 0.);
    run(&mut h, 25.);
    let m = mob(&h, "hall");
    assert!(m.hangs_up() && flat::dist(m.feet, m.home) < HOME_M && (m.yaw_deg - 70.).abs() < 1., "{m:?}");
}

#[test]
fn one_with_further_roofs_breaks_off_twice_with_its_wounds_and_fights_to_the_end_at_the_last() {
    let then = serde_json::json!([{"at": [40, 0], "y": 0, "near": 5}, {"at": [80, 0], "y": 0, "near": 5}]);
    let saar = serde_json::json!([{"creature": "saar_the_lamplighter", "level": 12, "hangs": {"near": 7, "then": then}}]);
    let (mut h, who) = cave(Population::Low, vec![camp("lens", 0., saar)]);
    let unit = mob(&h, "lens").unit;
    let max = h.fight.max_hp(unit);
    for (place, x) in [(1, 0.), (2, 40.)] {
        h.put_player(who, [x + 3., 0., 0.], 0.);
        run(&mut h, 3.);
        assert!(h.fight.unit(unit).engaged() && !mob(&h, "lens").hangs_up());
        let share = 1. - place as f32 / 3.;
        h.fight.keep_wounds(unit, share + 0.02);
        run(&mut h, 0.3);
        assert!(h.fight.unit(unit).engaged(), "it has some blood to lose here yet");
        h.fight.keep_wounds(unit, share - 0.01);
        h.take_events();
        run(&mut h, 0.2);
        assert!(!h.fight.unit(unit).engaged() && mob(&h, "lens").returning, "it breaks off");
        assert!(h.take_events().iter().any(|e| matches!(e.event, Event::CrewSays { by, word: CrewWord::FliesOn } if by == unit)));
        h.put_player(who, [x + 3., 0., 200.], 0.);
        run(&mut h, 40.);
        let m = mob(&h, "lens");
        assert!(m.hangs_up() && flat::dist(m.feet, [x + 40., 0., 0.]) < HOME_M, "it waits at the next: {:?}", m.feet);
        let hp = h.fight.unit(unit).hp();
        assert!(hp <= max * (share + 0.01), "with the wounds it has: {hp} of {max}, not {share}");
    }
    h.put_player(who, [83., 0., 0.], 0.);
    run(&mut h, 3.);
    h.fight.keep_wounds(unit, 0.01);
    run(&mut h, 1.);
    assert!(h.fight.unit(unit).engaged(), "there is nowhere left to go");
}

/// Two lie in wait beside a road; the visitor comes along it.
#[test]
fn whoever_lies_in_wait_springs_up_late_and_can_be_struck_first() {
    let two = serde_json::json!([
        {"creature": "cliff_bandit_cutthroat", "level": 4, "at": [0, 0], "lies": 6},
        {"creature": "cliff_bandit_bowman", "level": 4, "at": [4, 0], "lies": 6}]);
    let c = serde_json::json!({"id": "road", "name": "Ambush", "at": [0, 0], "mobs": two});
    let (mut h, who) = cave(Population::Normal, vec![Camp { sleeps: true, ..serde_json::from_value(c).unwrap() }]);
    let units: Vec<UnitId> = h.camp_mobs[&h.camp_ids["road"]].clone();
    let up = |h: &Host| units.iter().filter(|u| !h.mobs[u].hangs_up()).count();
    let me = h.player(who).unwrap().unit;
    // From farther off than they spring at, one can know of them already.
    let eyes = h.group_eyes(who).unwrap();
    h.put_player(who, [-7.5, 0., 0.], 0.);
    run(&mut h, 1.);
    assert_eq!(up(&h), 0, "they wait");
    assert!(h.notices(who, &eyes, units[0], 1.8).0.is_some(), "their boots are seen");
    // The first blow is the visitor's.
    h.fight.harm_from(Some(me), units[0], 1., solvane_rules::Cause::Status("test".into()));
    h.fight.aggro(units[0], me);
    run(&mut h, 0.4);
    let m = &h.mobs[&units[0]];
    assert!(!m.hangs_up(), "it has sprung up");
    assert!(flat::dist(m.feet, m.home) < 0.1, "it is not on its feet yet");
    assert!(h.take_events().iter().any(|e| matches!(e.event, Event::CrewSays { by, word: CrewWord::Springs } if by == units[0])));
    // Nobody there any more: back behind their cover.
    h.fight.reset(units[0]);
    h.fight.reset(units[1]);
    h.put_player(who, [-60., 0., 0.], 0.);
    run(&mut h, 20.);
    assert_eq!(up(&h), 0);
    assert!(h.somebody_lurks([20., 0., 0.]) && !h.somebody_lurks([70., 0., 0.]));
    // Whoever walks on gets both, and never more than these two.
    h.put_player(who, [-4., 0., 0.], 0.);
    run(&mut h, 1.);
    assert!(up(&h) >= 1);
}
