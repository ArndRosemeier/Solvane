use crate::encounters::crew::Nest;
use crate::encounters::Camp;
use crate::host::{Event, Host, LifeLook, OpenGround, UnitId, TICK_HZ};
use crate::host::crew::CrewWord;

/// A hall with one who fights, a bell 8 m off, and two camps of the next hall.
fn works() -> (Host, UnitId, UnitId) {
    hall("alarm_bell")
}

fn hall(source: &str) -> (Host, UnitId, UnitId) {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Works", vec![]);
    let bell: Nest = serde_json::from_value(serde_json::json!({
        "id": "bell", "name": "Alarm bell", "source": source, "level": 5, "at": [0, 0, 8], "wakes_m": 14, "broods": [], "rings": ["next", "after"]
    })).unwrap();
    let camp = |id: &str, z: f32| -> Camp {
        serde_json::from_value(serde_json::json!({"id": id, "name": id, "at": [0, z], "y": 0, "mobs": [{"creature": "redjaw_scout", "level": 5}]})).unwrap()
    };
    let hall = [camp("hall", 0.), camp("next", 60.), camp("after", 70.), bell.camp().unwrap()];
    for c in hall {
        let looks = vec![LifeLook { can: vec![], walk_mps: 1.5 }; c.mobs.len()];
        h.register_sleepy_camp(Camp { sleeps: true, ..c }, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
    let who = h.join("Ava", [0., 0., -2.], 0.);
    let foe = h.player(who).unwrap().unit;
    h.fight.set_unhurt(foe, true);
    run(&mut h, 0.6);
    let first = of(&h, "hall");
    h.fight.aggro(first, foe);
    (h, first, foe)
}

fn of(h: &Host, camp: &str) -> UnitId {
    *h.camp_mobs[&h.camp_ids[camp]].first().unwrap()
}

fn run(h: &mut Host, s: f32) {
    (0..(s * TICK_HZ) as usize).for_each(|_| h.tick());
}

fn said(h: &mut Host, what: CrewWord) -> usize {
    h.take_events().iter().filter(|e| matches!(e.event, Event::CrewSays { word, .. } if word == what)).count()
}

#[test]
fn a_bell_winds_up_and_then_calls_one_camp_at_a_time() {
    let (mut h, _, _) = works();
    let warns = h.rules.mobs.sources.kinds["alarm_bell"].warns_s;
    run(&mut h, warns - 1.5);
    assert!(!h.fight.unit(of(&h, "next")).engaged(), "it only winds itself up yet");
    run(&mut h, 3.);
    assert_eq!(said(&mut h, CrewWord::Hatches), 1, "it rings");
    assert!(h.fight.unit(of(&h, "next")).engaged());
    assert!(!h.fight.unit(of(&h, "after")).engaged(), "one camp each time");
}

#[test]
fn a_broken_bell_calls_nobody() {
    let (mut h, _, _) = works();
    let bell = of(&h, "bell");
    h.cheat_wound(bell, 0.);
    run(&mut h, 9.);
    assert_eq!(said(&mut h, CrewWord::Hatches), 0);
    assert!(!h.fight.unit(of(&h, "next")).engaged());
}

#[test]
fn it_calms_down_when_the_fight_is_over() {
    let (mut h, first, _) = works();
    run(&mut h, 2.);
    h.cheat_wound(first, 0.);
    run(&mut h, 9.);
    assert_eq!(said(&mut h, CrewWord::Hatches), 0);
    assert!(!h.fight.unit(of(&h, "next")).engaged());
}

#[test]
fn a_great_anvil_is_silent_while_somebody_stands_at_it() {
    let (mut h, _, foe) = hall("great_anvil");
    let warns = h.rules.mobs.sources.kinds["great_anvil"].warns_s;
    let who = h.players.iter().find(|(_, p)| p.unit == foe).map(|(id, _)| *id).unwrap();
    run(&mut h, 2.);
    h.put_player(who, [0., 0., 6.], 0.);
    run(&mut h, warns + 2.);
    assert_eq!(said(&mut h, CrewWord::Hatches), 0, "held in time");
    assert!(!h.fight.unit(of(&h, "next")).engaged());
    h.put_player(who, [0., 0., -2.], 0.);
    run(&mut h, warns + 2.);
    assert_eq!(said(&mut h, CrewWord::Hatches), 1, "left alone it rings");
}
