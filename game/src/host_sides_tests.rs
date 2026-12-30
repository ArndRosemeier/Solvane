use super::super::{Host, Kit, Motion, OpenGround, PlayerId, TICK_HZ};
use crate::encounters::MapEncounters;
use crate::host::{Publisher, Stance};
use solvane_rules::{test_rules as rules, UnitId};

/// A made-up place: two groups at home 16 m apart, a second camp of the first
/// side beside it, the second side's boss, and its hunters kept apart. The
/// bandits have a public faction that a human stands badly with, the yeomen
/// one that a human stands well with.
const PLACE: &str = r#"{
  "sides": [
    {"name": "bandits", "camps": ["thieves", "more_thieves"]},
    {"name": "yeomen", "camps": ["yeomen", "chief", "hunters"], "apart": ["hunters"]}
  ],
  "camps": [
    {"id": "thieves", "name": "a", "at": [0, 0], "y": 0, "mobs": [{"creature": "cliff_bandit_cutthroat", "level": 9}]},
    {"id": "more_thieves", "name": "b", "at": [-6, 0], "y": 0, "mobs": [{"creature": "redjaw_scout", "level": 9}]},
    {"id": "yeomen", "name": "c", "at": [16, 0], "y": 0, "mobs": [{"creature": "valenport_yeoman", "level": 9}]},
    {"id": "chief", "name": "d", "at": [18, 0], "y": 0, "mobs": [{"creature": "BOSS", "level": 0}]},
    {"id": "hunters", "name": "e", "at": [16, 4], "y": 0, "mobs": [{"creature": "valenport_yeoman", "level": 9}]},
    {"id": "strangers", "name": "f", "at": [8, 6], "y": 0, "mobs": [{"creature": "redjaw_scout", "level": 9}]}
  ]
}"#;

fn place() -> MapEncounters {
    let boss = rules().bestiary.bosses.first().unwrap();
    let text = PLACE.replace("BOSS", &boss.id).replace(r#""level": 0"#, &format!(r#""level": {}"#, boss.level));
    serde_json::from_str::<MapEncounters>(&text).unwrap().take_sides().unwrap()
}

fn host_at(feet: [f32; 3]) -> (Host, PlayerId) {
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    let me = h.join_as("Ava", Kit::new("warrior", "human", 40), feet, 0.0).unwrap();
    for mut camp in place().camps {
        camp.sleeps = true;
        let looks = vec![super::super::LifeLook { can: vec![], walk_mps: 1.4 }; camp.mobs.len()];
        h.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
    (h, me)
}

fn of(h: &Host, camp: &str) -> UnitId {
    let c = h.camp_ids[camp];
    h.mobs.values().find(|m| m.camp == c).unwrap().unit
}

fn step(h: &mut Host, me: PlayerId, feet: [f32; 3], ticks: usize) {
    for _ in 0..ticks {
        h.report_motion(me, Motion { feet, grounded: true, ..Default::default() });
        h.tick();
        let dt = 1.0 / TICK_HZ;
        let units: Vec<UnitId> = h.mobs.awake().iter().copied().collect();
        for u in units {
            if let Some(o) = h.mob_order(u, dt) {
                let f = o.teleport.unwrap_or(h.mob(u).unwrap().feet);
                h.report_mob(u, [f[0] + o.velocity[0] * dt, 0.0, f[2] + o.velocity[2] * dt], false);
            }
        }
    }
}

#[test]
fn two_sides_fight_where_a_player_hears_it_and_nobody_else_joins_in() {
    let far = [8.0, 0.0, 120.0];
    let (mut h, me) = host_at(far);
    step(&mut h, me, far, 40);
    let (thief, friend, yeoman) = (of(&h, "thieves"), of(&h, "more_thieves"), of(&h, "yeomen"));
    let fights = |h: &Host, u: UnitId| h.fight.unit(u).engaged();
    assert!(!fights(&h, thief) && !fights(&h, yeoman), "nobody is there to hear it");
    let near = [8.0, 0.0, 38.0];
    step(&mut h, me, near, 2);
    assert_eq!(h.fight.unit(thief).target(), Some(yeoman));
    assert_eq!(h.fight.unit(yeoman).target(), Some(thief));
    assert!(!h.fight.foes(thief, friend), "one side, whatever they are");
    step(&mut h, me, near, 200);
    assert!(h.fight.unit(friend).threats().all(|(u, _)| h.side_of(u) == Some(1)));
    for camp in ["chief", "hunters", "strangers"] {
        assert!(!fights(&h, of(&h, camp)), "{camp} let them be");
    }
}

#[test]
fn both_sides_attack_whoever_comes_and_no_standing_hangs_on_it() {
    let at = [8.0, 0.0, 60.0];
    let (mut h, me) = host_at(at);
    step(&mut h, me, at, 2);
    // Out in the land a human is a friend of the yeomanry.
    assert!(h.standing_of(me, "valenport_yeomanry") >= 750.0);
    for camp in ["thieves", "yeomen", "hunters", "chief"] {
        assert_eq!(h.stance(of(&h, camp), me), Stance::Hostile, "{camp}");
    }
    let hunter = of(&h, "hunters");
    h.fight.aggro(hunter, h.players[&me].unit);
    let before = h.standing_of(me, "valenport_yeomanry");
    h.reward_kill(hunter, h.players[&me].unit);
    assert_eq!(h.standing_of(me, "valenport_yeomanry"), before);
}

#[test]
fn a_foe_the_other_side_felled_pays_nothing() {
    let at = [8.0, 0.0, 60.0];
    let (mut h, me) = host_at(at);
    step(&mut h, me, at, 2);
    let (thief, yeoman, mine) = (of(&h, "thieves"), of(&h, "yeomen"), h.players[&me].unit);
    h.fight.aggro(thief, yeoman);
    assert_eq!(h.side_fall(thief), 0.0);
    h.fight.aggro(thief, mine);
    assert_eq!(h.side_fall(thief), 1.0, "half of it was the player's");
    assert_eq!(h.side_fall(of(&h, "strangers")), 1.0, "nothing changes for the others");
}

#[test]
fn a_guests_copy_knows_the_sides() {
    let at = [8.0, 0.0, 60.0];
    let (mut h, me) = host_at(at);
    step(&mut h, me, at, 2);
    let snap = Publisher::new().snapshot(&h, 0.0);
    let guest = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
    for (camp, side) in [("thieves", Some(0)), ("yeomen", Some(1)), ("strangers", None)] {
        let unit = of(&h, camp);
        assert_eq!((h.side_of(unit), guest.side_of(unit)), (side, side), "{camp}");
    }
    assert_eq!(guest.stance(of(&h, "yeomen"), me), Stance::Hostile);
}

#[test]
fn a_file_with_muddled_sides_is_refused() {
    let read = |sides: &str| {
        let text = format!(r#"{{"sides": {sides}, "camps": [{{"id": "a", "name": "a", "at": [0, 0], "mobs": []}}]}}"#);
        serde_json::from_str::<MapEncounters>(&text).unwrap().take_sides().map(|_| ()).unwrap_err()
    };
    assert!(read(r#"[{"name": "x", "camps": ["a"]}, {"name": "y", "camps": ["b"]}]"#).contains("no camp b"));
    assert!(read(r#"[{"name": "x", "camps": ["a"]}, {"name": "y", "camps": ["a"]}]"#).contains("twice"));
    assert!(read(r#"[{"name": "x", "camps": ["a"], "apart": ["c"]}, {"name": "y", "camps": ["a"]}]"#).contains("none of theirs"));
}
