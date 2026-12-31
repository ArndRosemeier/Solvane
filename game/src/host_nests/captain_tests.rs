use super::*;
use crate::encounters::crew::Nest;
use crate::encounters::Camp;
use crate::host::{Event, LifeLook, OpenGround, PlayerId, TICK_HZ};

/// A captain, and two of his crew in graves beside him.
fn barrow(rises: bool) -> (Host, PlayerId) {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Barrow", vec![]);
    let captain: Camp = serde_json::from_value(serde_json::json!({
        "id": "captain", "name": "Captain", "at": [0, 0], "y": 0, "mobs": [{"creature": "redjaw_scout", "level": 5, "at": [0, 0]}]
    }))
    .unwrap();
    let grave = |id: &str, x: f32| {
        let n: Nest = serde_json::from_value(serde_json::json!({
            "id": id, "name": "Crew", "source": "ash_sleeper", "level": 5, "at": [x, 0, 2], "wakes_m": 15,
            "gets_up": true, "rises": rises, "captain": "captain", "broods": [[{"creature": "redjaw_scout", "level": 5}]]
        }))
        .unwrap();
        n.camp().unwrap()
    };
    for camp in [captain, grave("one", 3.0), grave("two", -3.0)] {
        let looks = vec![LifeLook { can: vec![], walk_mps: 1.5 }; camp.mobs.len()];
        h.register_sleepy_camp(Camp { sleeps: true, ..camp }, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
    let who = h.join("Ava", [40., 0., 0.], 0.);
    h.fight.set_unhurt(h.player(who).unwrap().unit, true);
    run(&mut h, 1.0);
    (h, who)
}

fn run(h: &mut Host, s: f32) {
    (0..(s * TICK_HZ) as usize).for_each(|_| h.tick());
}

/// Who stands or lies there, slot 0 being the one who still lies.
fn up(h: &Host, camp: &str) -> Vec<usize> {
    let units = h.camp_mobs.get(&h.camp_ids[camp]).into_iter().flatten();
    units.filter(|u| h.fight.unit(**u).alive() && !h.mobs[*u].gone()).map(|u| h.mobs[u].variant).collect()
}

fn slay(h: &mut Host, camp: &str, slot: usize) {
    let unit = *h.camp_mobs[&h.camp_ids[camp]].iter().find(|u| h.mobs[*u].variant == slot).unwrap();
    h.fight.harm(unit, 1.0e6, Cause::Status("test".into()));
    run(h, 0.6);
}

fn fight(h: &mut Host, who: PlayerId) {
    let foe = h.player(who).unwrap().unit;
    h.put_player(who, [0., 0., -3.], 0.);
    let captain = h.camp_mobs[&h.camp_ids["captain"]][0];
    h.fight.aggro(captain, foe);
}

/// Long enough for one to stir and get up.
const CALL_S: f32 = 5.0;

#[test]
fn a_captain_calls_one_after_the_other_and_they_fall_with_him() {
    let (mut h, who) = barrow(false);
    assert_eq!((up(&h, "one"), up(&h, "two")), (vec![0], vec![0]), "nobody gets up before he fights");
    fight(&mut h, who);
    h.take_events();
    run(&mut h, CALL_S);
    let said: Vec<_> = h.take_events().iter().filter_map(|e| match e.event { Event::CrewSays { word, .. } => Some(word), _ => None }).collect();
    assert_eq!(said.iter().filter(|w| **w == CrewWord::Pipes).count(), 1, "{said:?}");
    let (first, second) = if up(&h, "one") == [1] { ("one", "two") } else { ("two", "one") };
    assert_eq!((up(&h, first), up(&h, second)), (vec![1], vec![0]), "one at a time");
    slay(&mut h, first, 1);
    run(&mut h, CALL_S);
    assert_eq!(up(&h, second), [1], "the next one after him");
    slay(&mut h, "captain", 0);
    assert!(up(&h, first).is_empty() && up(&h, second).is_empty());
}

#[test]
fn whoever_lies_there_falls_with_the_captain_and_a_broken_one_never_gets_up() {
    let (mut h, who) = barrow(false);
    slay(&mut h, "one", 0);
    fight(&mut h, who);
    run(&mut h, CALL_S);
    assert_eq!((up(&h, "one"), up(&h, "two")), (vec![], vec![1]));
    let (mut h, who) = barrow(false);
    fight(&mut h, who);
    run(&mut h, 0.6);
    slay(&mut h, "captain", 0);
    run(&mut h, CALL_S);
    assert!(up(&h, "one").is_empty() && up(&h, "two").is_empty());
}

#[test]
fn the_fallen_get_up_once_more_while_he_stands() {
    let (mut h, who) = barrow(true);
    fight(&mut h, who);
    run(&mut h, CALL_S);
    let (first, second) = if up(&h, "one") == [1] { ("one", "two") } else { ("two", "one") };
    slay(&mut h, first, 1);
    let rises_s = h.rules.ai.nests.rises_s;
    run(&mut h, rises_s);
    assert_eq!((up(&h, first), up(&h, second)), (vec![1], vec![0]), "the same one again, not the next");
    slay(&mut h, first, 1);
    run(&mut h, CALL_S);
    assert_eq!((up(&h, first), up(&h, second)), (vec![], vec![1]));
}
