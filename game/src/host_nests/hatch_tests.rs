use crate::encounters::crew::Nest;
use crate::encounters::Camp;
use crate::host::{Host, LifeLook, OpenGround, UnitId, TICK_HZ};

/// A guard, a hatch with two menders 8 m off, and a visitor beside both.
fn works() -> (Host, UnitId, UnitId) {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Works", vec![]);
    let hatch: Nest = serde_json::from_value(serde_json::json!({
        "id": "hatch", "name": "Hatch", "source": "mend_hatch", "level": 22, "at": [0, 0, 8], "wakes_m": 14,
        "broods": [[{"creature": "uw_heart_mender", "level": 22}], [{"creature": "uw_heart_mender", "level": 22}]]
    })).unwrap();
    let guard: Camp = serde_json::from_value(serde_json::json!({"id": "guard", "name": "guard", "at": [0, 0], "y": 0, "mobs": [{"creature": "uw_relief_valve", "level": 22, "yaw_deg": 180}]})).unwrap();
    for c in [guard, hatch.camp().unwrap()] {
        let looks = vec![LifeLook { can: vec![], walk_mps: 1.5 }; c.mobs.len()];
        h.register_sleepy_camp(Camp { sleeps: true, ..c }, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
    let who = h.join("Ava", [0., 0., 5.], 0.);
    let foe = h.player(who).unwrap().unit;
    h.fight.set_unhurt(foe, true);
    run(&mut h, 0.6);
    let guard = h.camp_mobs[&h.camp_ids["guard"]][0];
    (h, guard, foe)
}

fn run(h: &mut Host, s: f32) {
    (0..(s * TICK_HZ) as usize).for_each(|_| h.tick());
}

fn menders(h: &Host) -> Vec<UnitId> {
    let units = &h.camp_mobs[&h.camp_ids["hatch"]];
    units.iter().copied().filter(|u| !h.mobs[u].source && h.fight.unit(*u).alive()).collect()
}

#[test]
fn a_hatch_waits_for_a_fight_and_lets_out_one_at_a_time() {
    let (mut h, guard, foe) = works();
    h.fight.disengage(guard);
    h.cheat_wound(guard, 0.);
    run(&mut h, 8.);
    assert!(menders(&h).is_empty(), "nobody fights, so nobody comes");
    let (mut h, guard, foe2) = works();
    assert_eq!(foe, foe2);
    h.fight.aggro(guard, foe);
    run(&mut h, 7.);
    assert_eq!(menders(&h).len(), 1);
    run(&mut h, 14.);
    assert_eq!(menders(&h).len(), 1, "the next waits for the first to fall");
    h.cheat_wound(menders(&h)[0], 0.);
    run(&mut h, 7.);
    assert_eq!(menders(&h).len(), 1, "and comes then");
    // The guard falls: whoever is left fights on, and nobody comes after it.
    h.cheat_wound(guard, 0.);
    h.cheat_wound(menders(&h)[0], 0.);
    run(&mut h, 20.);
    assert!(menders(&h).is_empty());
}
