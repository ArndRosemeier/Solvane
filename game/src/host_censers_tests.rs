use super::*;
use crate::encounters::crew::Nest;
use crate::encounters::Camp;
use crate::host::{Event, LifeLook, OpenGround};

fn stand(h: &mut Host, camp: Camp) -> Vec<UnitId> {
    let id = camp.id.clone();
    let looks = vec![LifeLook { can: vec![], walk_mps: 1.5 }; camp.mobs.len()];
    h.register_sleepy_camp(Camp { sleeps: true, ..camp }, None, looks, |_, _, _| Ok(0.0)).unwrap();
    (0..TICK_HZ as usize / 2).for_each(|_| h.tick());
    h.camp_mobs[&h.camp_ids[&id]].clone()
}

/// The dead in the smoke are stronger and get up once more; outside of it, or once the censer
/// lies on its side, they are what they are. Its coals burn for whoever knocked it over.
#[test]
fn the_dead_live_off_the_smoke_until_somebody_knocks_the_censer_over() {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Crypt", vec![]);
    let who = h.join("Ava", [0., 0., 14.], 0.);
    let me = h.player(who).unwrap().unit;
    h.fight.set_unhurt(me, true);
    let nest: Nest = serde_json::from_value(serde_json::json!({"id": "pot", "name": "Censer", "source": "censer", "level": 20, "at": [0, 0, 0], "wakes_m": 6, "broods": []})).unwrap();
    let pot = stand(&mut h, nest.camp().unwrap())[0];
    let camp = serde_json::json!({"id": "dead", "name": "The dead", "at": [0, 0], "y": 0, "mobs": [
        {"creature": "roadside_skeleton", "level": 20, "at": [3, 0]}, {"creature": "roadside_skeleton", "level": 20, "at": [-9, 0]}]});
    let dead = stand(&mut h, serde_json::from_value(camp).unwrap());
    let run = |h: &mut Host, s: f32| (0..(s * TICK_HZ) as usize).for_each(|_| h.tick());
    let strong = |h: &Host, u: UnitId| h.fight.status_remaining(u, "censer_smoke").is_some();
    let rises_s = h.rules.ai.nests.rises_s;
    run(&mut h, 0.6);
    assert_eq!([strong(&h, dead[0]), strong(&h, dead[1])], [true, false]);
    for &u in &dead {
        h.cheat_wound(u, 0.0);
    }
    run(&mut h, rises_s + 0.6);
    assert_eq!([h.fight.unit(dead[0]).alive(), h.fight.unit(dead[1]).alive()], [true, false], "only the smoke raises them");
    h.take_events();
    h.cheat_wound(pot, 0.0);
    run(&mut h, 2.0);
    assert!(h.take_events().iter().any(|e| matches!(e.event, Event::CrewSays { by, word: CrewWord::Hatches } if by == pot)));
    h.censer_falls(pot, me); // a wound by cheat has nobody who dealt it
    assert!(h.censers().next().is_none() && !h.fight.ground().is_empty() && !strong(&h, dead[0]));
    h.cheat_wound(dead[0], 0.0);
    run(&mut h, rises_s + 1.0);
    assert!(!h.fight.unit(dead[0]).alive());
}
