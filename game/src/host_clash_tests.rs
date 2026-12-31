use super::super::tests::{of, step};
use super::super::super::{Host, Kit, LifeLook, OpenGround, PlayerId};
use crate::encounters::MapEncounters;
use solvane_rules::{test_rules as rules, UnitId};

/// Two homes 80 m apart with three people each, and the ground between them.
const PLACE: &str = r#"{
  "sides": [{"name": "bandits", "camps": ["thieves"]}, {"name": "yeomen", "camps": ["yeomen"]}],
  "clashes": [{"at": [40, 0, 0]}],
  "camps": [
    {"id": "thieves", "name": "a", "at": [0, 0], "y": 0, "mobs": [
      {"creature": "cliff_bandit_cutthroat", "level": 9}, {"creature": "cliff_bandit_cutthroat", "level": 9, "at": [0, 3]}, {"creature": "cliff_bandit_cutthroat", "level": 9, "at": [0, 6]}]},
    {"id": "yeomen", "name": "b", "at": [80, 0], "y": 0, "mobs": [
      {"creature": "valenport_yeoman", "level": 9}, {"creature": "valenport_yeoman", "level": 9, "at": [0, 3]}, {"creature": "valenport_yeoman", "level": 9, "at": [0, 6]}]}
  ]
}"#;
/// Near enough to hear the ground, too far off for anybody to mind.
const LISTENS: [f32; 3] = [40.0, 0.0, 42.0];

fn place() -> (Host, PlayerId) {
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    let me = h.join_as("Ava", Kit::new("warrior", "human", 40), LISTENS, 0.0).unwrap();
    for mut camp in serde_json::from_str::<MapEncounters>(PLACE).unwrap().take_sides("mill").unwrap().camps {
        camp.sleeps = true;
        let looks = vec![LifeLook { can: vec![], walk_mps: 1.4 }; camp.mobs.len()];
        h.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
    (h, me)
}

fn camp(h: &Host, id: &str) -> Vec<UnitId> {
    let c = h.camp_ids[id];
    h.mobs.values().filter(|m| m.camp == c).map(|m| m.unit).collect()
}

fn fighters(h: &Host) -> [usize; 2] {
    ["thieves", "yeomen"].map(|id| camp(h, id).into_iter().filter(|u| h.fight.unit(*u).engaged()).count())
}

#[test]
fn two_of_each_side_meet_where_a_player_hears_it_and_the_rest_stays_home() {
    let (mut h, me) = place();
    let far = [40.0, 0.0, 100.0];
    h.put_player(me, far, 0.0);
    step(&mut h, me, far, 60);
    assert!(h.quarrels[0].meeting.is_none(), "nobody hears it");
    let mut most = [0; 2];
    for _ in 0..90 {
        step(&mut h, me, LISTENS, 20);
        let now = fighters(&h);
        most = [most[0].max(now[0]), most[1].max(now[1])];
    }
    assert_eq!(most, [2, 2]);
    let dead = |id: &str| camp(&h, id).into_iter().filter(|u| !h.fight.unit(*u).alive()).count() as u32;
    let fell = [dead("thieves"), dead("yeomen")];
    assert!(fell[0] + fell[1] > 0, "somebody falls: {:?}", camp(&h, "thieves").into_iter().chain(camp(&h, "yeomen")).map(|u| (h.mob(u).unwrap().feet, h.fight.unit(u).hp(), h.fight.unit(u).engaged())).collect::<Vec<_>>());
    assert_eq!(h.quarrels[0].fallen, fell);
    let mine = &h.players[&me];
    assert!(mine.dead_since.is_none() && !h.fight.unit(mine.unit).engaged(), "whoever only listens is left alone");
}

#[test]
fn after_enough_losses_they_only_stare_at_each_other_and_go_home() {
    let (mut h, me) = place();
    step(&mut h, me, LISTENS, 2);
    h.quarrels[0].fallen = [h.quarrels[0].may_lose[0], 0];
    h.settle(0);
    h.quarrels[0].next_clash = 0.0;
    step(&mut h, me, LISTENS, 500);
    let meeting = h.quarrels[0].meeting.clone().expect("they come all the same");
    assert_eq!(meeting.who.len(), 4);
    assert_eq!(fighters(&h), [0, 0]);
    for (unit, to) in &meeting.who {
        let m = h.mob(*unit).unwrap();
        assert!(solvane_base::flat::dist(m.feet, *to) < 1.0, "there by now");
        let ahead = solvane_base::flat::yaw_to(m.feet, meeting.at);
        assert!(crate::bot::angle_diff(ahead, m.yaw_deg).abs() < 5.0, "and looks across");
    }
    let thief = of(&h, "thieves");
    step(&mut h, me, LISTENS, 1300);
    let m = h.mob(thief).unwrap();
    assert!(h.quarrels[0].meeting.is_none() && solvane_base::flat::dist(m.feet, m.home) < 1.5);
}

#[test]
fn a_clash_needs_sides_and_takes_three_at_most() {
    let read = |text: &str| serde_json::from_str::<MapEncounters>(text).unwrap().take_sides("mill").map(|_| ()).unwrap_err();
    assert!(read(r#"{"clashes": [{"at": [0, 0, 0]}], "camps": []}"#).contains("need two"));
    assert!(read(&PLACE.replace(r#""at": [40, 0, 0]"#, r#""at": [40, 0, 0], "size": 4"#)).contains("one to three"));
}
