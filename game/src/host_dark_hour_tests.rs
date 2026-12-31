use super::*;
use crate::encounters::{Camp, EncountersFile, MapEncounters};
use crate::host::{Kit, LifeLook, OpenGround};
use solvane_areas::dungeon::{PieceKind, Warren, WarrenFile};
use std::sync::Arc;

/// The guards of a place are stronger while its light has turned, but not in a spared room, and
/// whoever is there is told when it comes and when it is over.
#[test]
fn who_lives_there_is_stronger_until_the_light_is_as_it_was() {
    let rules = solvane_rules::test_rules();
    let mut file: WarrenFile = serde_json::from_str(include_str!("../../data/dungeons/hollow_sun.json")).unwrap();
    let hour = serde_json::json!({"every_s": 200, "lasts_s": 30, "warns_s": 6, "wings": ["The Water Clock"], "spared": ["dripstone"],
        "color": [255, 40, 20], "says": "It turns.", "over": "It is over."});
    file.dark_hour = Some(serde_json::from_value(hour).unwrap());
    let w = Arc::new(Warren::new(file).unwrap());
    let room = |id: &str| match w.file().pieces.iter().find(|p| p.id == id).map(|p| &p.kind) {
        Some(PieceKind::Chamber { at, .. }) => *at,
        _ => panic!("no room {id}"),
    };
    let camp = |id: &str, [x, y, z]: [f32; 3]| {
        let c = serde_json::json!({"id": id, "name": id, "at": [x, z], "y": y, "mobs": [{"creature": "ivory_skeleton", "level": 14, "at": [0, 0]}]});
        Camp { sleeps: true, ..serde_json::from_value(c).unwrap() }
    };
    let (hall, quiet) = (room("water_clock"), room("dripstone"));
    let camps = vec![camp("hall", hall), camp("quiet", quiet)];
    let mut book: EncountersFile = serde_json::from_str("{}").unwrap();
    book.maps.insert(w.id().into(), MapEncounters { camps: camps.clone(), ..Default::default() });
    let mut h = Host::new(rules, OpenGround, w.id(), vec![]);
    h.dungeons = crate::host::comeback::Dungeons::of(&[w.clone()], &book);
    for c in camps {
        let y = c.y.unwrap();
        h.register_sleepy_camp(c, None, vec![LifeLook { can: vec![], walk_mps: 1.5 }], move |_, _, _| Ok(y)).unwrap();
    }
    let who = h.join_as("Ava", Kit::new("warrior", "human", 3), hall, 0.).unwrap();
    h.join_as("Bo", Kit::new("warrior", "human", 3), quiet, 0.).unwrap();
    (0..TICK_HZ as usize).for_each(|_| h.tick());
    let units: Vec<UnitId> = ["hall", "quiet"].map(|c| h.camp_mobs[&h.camp_ids[c]][0]).to_vec();
    assert!(units.iter().all(|u| h.mobs.awake().contains(u)));
    let id = &rules.ai.dark_hour.stronger.id;
    let strong = |h: &Host| [0, 1].map(|i| h.fight.status_remaining(units[i], id).is_some());
    let at = |h: &mut Host, now: f32| {
        h.tick = 0;
        h.dark_hour_tick(now);
        h.take_events().into_iter().find_map(|e| match e.event {
            Event::LightTurns { who: w, says, .. } if w == who => Some(says),
            _ => None,
        })
    };
    assert_eq!((at(&mut h, 20.), strong(&h)), (None, [false; 2]));
    assert_eq!((at(&mut h, 166.).as_deref(), strong(&h)), (Some("It turns."), [false; 2]));
    assert_eq!((at(&mut h, 172.), strong(&h)), (None, [true, false]), "the lamp of the quiet room keeps it out");
    // One that is drawn into the white light loses it.
    h.mobs.get_mut(&units[0]).unwrap().feet = quiet;
    assert_eq!((at(&mut h, 180.), strong(&h)), (None, [false; 2]));
    assert_eq!(at(&mut h, 201.).as_deref(), Some("It is over."));
}
