use crate::encounters::crew::Nest;
use crate::encounters::Camp;
use crate::host::{Host, LifeLook, OpenGround, UnitId, TICK_HZ};

/// A visitor 25 m from a bowl over which one priest sings.
fn temple() -> (Host, UnitId) {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Temple", vec![]);
    let bowl: Nest = serde_json::from_value(serde_json::json!({
        "id": "bowl", "name": "Libation bowl", "source": "libation_bowl", "level": 5, "at": [0, 0, 27], "wakes_m": 40,
        "rite": {"by": "priests", "light_m": 12}, "broods": [[{"creature": "redjaw_scout", "level": 5}]]
    })).unwrap();
    let priests: Camp = serde_json::from_value(serde_json::json!({"id": "priests", "name": "Priests", "at": [0, 30], "y": 0,
        "mobs": [{"creature": "redjaw_scout", "level": 5, "yaw_deg": 180}]})).unwrap();
    for c in [priests, bowl.camp().unwrap()] {
        let looks = vec![LifeLook { can: vec![], walk_mps: 1.5 }; c.mobs.len()];
        h.register_sleepy_camp(Camp { sleeps: true, ..c }, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
    let who = h.join("Ava", [0., 0., 0.], 0.);
    let me = h.player(who).unwrap().unit;
    h.fight.set_unhurt(me, true);
    (h, me)
}

fn first(h: &Host, camp: &str) -> UnitId {
    *h.camp_mobs[&h.camp_ids[camp]].first().unwrap()
}

fn run(h: &mut Host, s: f32) {
    (0..(s * TICK_HZ) as usize).for_each(|_| h.tick());
}

/// How many have come through.
fn through(h: &Host) -> usize {
    h.camp_mobs[&h.camp_ids["bowl"]].iter().filter(|u| h.mobs[u].variant != 0).count()
}

#[test]
fn a_rite_that_nobody_disturbs_brings_something_through() {
    let (mut h, me) = temple();
    let whole = h.rules.ai.nests.rite_s;
    run(&mut h, whole * 0.5);
    let sung = h.rites().next().expect("a light stands over the bowl").2;
    assert!((0.4..=0.7).contains(&sung), "{sung}");
    assert_eq!(through(&h), 0);
    run(&mut h, whole * 0.5 + 2.);
    assert_eq!(through(&h), 1);
    let out = h.camp_mobs[&h.camp_ids["bowl"]].iter().copied().find(|u| h.mobs[u].variant != 0).unwrap();
    assert_eq!(h.fight.unit(out).target(), Some(me), "it comes for whoever is there");
}

#[test]
fn a_blow_on_the_priest_ends_the_rite() {
    let (mut h, me) = temple();
    run(&mut h, 20.);
    let priest = first(&h, "priests");
    h.fight.aggro(priest, me);
    let (sinks_s, whole) = (h.rules.ai.nests.rite.duration, h.rules.ai.nests.rite_s);
    run(&mut h, sinks_s + 1.);
    assert!(h.rites().next().is_none(), "the light has sunk");
    h.cheat_wound(priest, 0.);
    run(&mut h, whole);
    assert_eq!(through(&h), 0);
}

#[test]
fn whoever_spills_the_bowl_has_the_priest_to_deal_with() {
    let (mut h, me) = temple();
    run(&mut h, 5.);
    let bowl = first(&h, "bowl");
    h.fight.aggro(bowl, me);
    h.rite_spilt(bowl, me);
    assert_eq!(h.fight.unit(first(&h, "priests")).target(), Some(me));
}
