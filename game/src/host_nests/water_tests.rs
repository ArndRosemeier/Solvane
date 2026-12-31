use super::*;
use crate::encounters::crew::Nest;
use crate::encounters::{Camp, EncountersFile, MapEncounters};
use crate::host::{Event, LifeLook, OpenGround};
use solvane_areas::dungeon::{Warren, WarrenFile};
use std::sync::Arc;

/// A hall with a canal in the middle, which stands 1 m over the floor from second 70 to 100 of
/// each hundred.
fn hall() -> Arc<Warren> {
    let file = serde_json::json!({
        "id": "quay", "name": "Quay", "place": "nowhere", "seed": 1, "note": "",
        "site": {"yard": {"at": [0, 40, 60], "radius_m": 2, "wall_steep": 2}, "gorge": {"from": [0, 40, 56], "to": [0, 40, 60], "width_m": [3, 3], "wall_steep": 2}},
        "build": {"room": {"plan": "box", "roof": "flat"}},
        "wings": [{"name": "Quay", "levels": [5, 5], "pieces": ["street", "bed"]}],
        "pieces": [
            {"id": "street", "kind": "chamber", "at": [0, 0, 0], "size": [14, 8, 14], "pillars": []},
            {"id": "bed", "kind": "chamber", "at": [0, -6, 0], "size": [5, 12, 14], "pillars": []}
        ],
        "pools": [{"id": "canal", "at": [0, 0], "radius_m": 14, "level": -1}],
        "high_water": {"pools": ["canal"], "up_m": 2, "every_s": 100, "lasts_s": 30, "turns_s": 5, "warns_s": 6,
            "wings": ["Quay"], "says": "It comes.", "over": "It goes."}
    });
    Arc::new(Warren::new(serde_json::from_value::<WarrenFile>(file).unwrap()).unwrap())
}

#[test]
fn whoever_lies_on_the_quay_gets_up_with_the_water_and_lies_down_after_it() {
    let nest: Nest = serde_json::from_value(serde_json::json!({
        "id": "quay_1", "name": "Watch", "source": "silt_sleeper", "level": 5, "at": [9, 0, 0], "wakes_m": 30, "gets_up": true, "by_water": true,
        "broods": [[{"creature": "redjaw_scout", "level": 5, "at": [0, 0.85]}]]
    }))
    .unwrap();
    let w = hall();
    let mut book: EncountersFile = serde_json::from_str("{}").unwrap();
    book.maps.insert(w.id().into(), MapEncounters { camps: vec![nest.camp().unwrap()], ..Default::default() });
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, w.id(), vec![]);
    h.dungeons = crate::host::comeback::Dungeons::of(&[w.clone()], &book);
    let camp = Camp { sleeps: true, ..nest.camp().unwrap() };
    let looks = vec![LifeLook { can: vec![], walk_mps: 1.5 }; camp.mobs.len()];
    h.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.)).unwrap();
    let who = h.join("Ava", [7., 0., 0.], 0.);
    let me = h.player(who).unwrap().unit;
    h.fight.set_unhurt(me, true);
    let up = |h: &Host| {
        let c = h.camp_ids["quay_1"];
        let mut all: Vec<_> = h.camp_mobs[&c].iter().filter(|u| h.fight.unit(**u).alive() && !h.mobs[*u].gone()).map(|u| h.mobs[u].variant).collect();
        all.sort();
        all
    };
    // To the second `t`, and what the visitor was told on the way.
    let to = |h: &mut Host, t: f32| {
        while h.time_s() < t {
            h.tick();
        }
        let told = h.take_events().into_iter().filter_map(|e| match e.event {
            Event::WaterTurns { says, .. } => Some(says),
            _ => None,
        });
        told.collect::<Vec<_>>()
    };
    assert_eq!((to(&mut h, 4.), up(&h)), (vec![], vec![0]), "one walks past it dry-shod");
    // (Nothing happens until the bell.)
    h.tick = (62. * crate::host::TICK_HZ) as u64;
    assert_eq!((to(&mut h, 66.), up(&h)), (vec!["It comes.".to_string()], vec![0]));
    // It keeps its watch, and need not have seen the visitor, who stands a floor higher.
    h.put_player(who, [9., 25., 0.], 0.);
    to(&mut h, 82.);
    assert_eq!(up(&h), [1]);
    let watch = h.mobs.awake().iter().copied().find(|u| h.mobs[u].variant == 1).unwrap();
    assert!(!h.fight.unit(watch).engaged());
    assert_eq!((to(&mut h, 102.), up(&h)), (vec!["It goes.".to_string()], vec![0]));
    // Struck down while it lies there, it does not get up.
    let lies = h.mobs.awake().iter().copied().find(|u| h.mobs[u].variant == 0).unwrap();
    h.cheat_wound(lies, 0.);
    h.tick = (180. * crate::host::TICK_HZ) as u64;
    to(&mut h, 184.);
    assert_eq!(up(&h), [0; 0]);
}
