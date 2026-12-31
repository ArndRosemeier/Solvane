use super::super::{Host, Kit, Motion, OpenGround, PlayerId, TICK_HZ};
use crate::encounters::MapEncounters;
use crate::host::{Event, Publisher, Stance};
use solvane_rules::quests::QuestBook;
use solvane_rules::{save::WorldSave, test_rules as rules, UnitId};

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
    serde_json::from_str::<MapEncounters>(&text).unwrap().take_sides("mill").unwrap()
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

pub(super) fn of(h: &Host, camp: &str) -> UnitId {
    let c = h.camp_ids[camp];
    h.mobs.values().find(|m| m.camp == c).unwrap().unit
}

pub(in super::super) fn step(h: &mut Host, me: PlayerId, feet: [f32; 3], ticks: usize) {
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
    assert_eq!(h.side_fall(thief, yeoman), 0.0);
    assert_eq!(h.stance(yeoman, me), Stance::Hostile, "nobody thanks the player for it");
    h.fight.aggro(thief, mine);
    assert_eq!(h.side_fall(thief, yeoman), 1.0, "half of it was the player's");
    let stranger = of(&h, "strangers");
    assert_eq!(h.side_fall(stranger, yeoman), 1.0, "nothing changes for the others");
}

fn slay(h: &mut Host, me: PlayerId, unit: UnitId) {
    let mine = h.players[&me].unit;
    h.fight.aggro(unit, mine);
    h.reward_kill(unit, mine);
}

fn stances(h: &Host, me: PlayerId) -> [Stance; 2] {
    ["more_thieves", "yeomen"].map(|camp| h.stance(of(h, camp), me))
}

#[test]
fn one_kill_calms_the_other_side_and_killing_on_both_makes_both_hate_you() {
    use Stance::{Calm, Hostile};
    let at = [8.0, 0.0, 60.0];
    let (mut h, me) = host_at(at);
    step(&mut h, me, at, 2);
    assert_eq!(stances(&h, me), [Hostile, Hostile]);
    let (thief, hunter) = (of(&h, "thieves"), of(&h, "hunters"));
    slay(&mut h, me, thief);
    assert_eq!(stances(&h, me), [Hostile, Calm]);
    assert_eq!(h.stance(of(&h, "chief"), me), Calm, "their chief too");
    // It lets the player stand beside it.
    h.fight.lay_dead(thief);
    let beside = [16.0, 0.0, 7.0];
    step(&mut h, me, beside, 60);
    assert!(!h.fight.unit(hunter).engaged(), "a calm one does not attack");
    let told: Vec<_> = h.take_events().into_iter().filter(|e| matches!(e.event, Event::Sides { .. })).collect();
    assert_eq!(told.len(), 1);
    slay(&mut h, me, hunter);
    assert_eq!(stances(&h, me), [Hostile, Hostile]);
    let another = of(&h, "more_thieves");
    slay(&mut h, me, another);
    assert_eq!(stances(&h, me), [Hostile, Hostile], "bad outweighs good");
}

#[test]
fn a_place_forgets_once_everybody_has_been_away_for_a_while() {
    let at = [8.0, 0.0, 60.0];
    let (mut h, me) = host_at(at);
    step(&mut h, me, at, 2);
    let thief = of(&h, "thieves");
    slay(&mut h, me, thief);
    let calm = |h: &Host| h.quarrels[0].lost == [true, false];
    let second = |h: &mut Host, now: f32| {
        h.tick = h.tick.next_multiple_of(TICK_HZ as u64);
        h.side_tick(now);
    };
    let forget = rules().ai.respawn.dungeon_absent;
    let start = h.time_s();
    second(&mut h, start + forget * 3.0);
    assert!(calm(&h), "not while somebody is there");
    h.put_player(me, [900.0, 0.0, 0.0], 0.0);
    second(&mut h, start + forget * 3.5);
    assert!(calm(&h), "one may die and walk back");
    second(&mut h, start + forget * 4.5);
    assert!(!calm(&h));
}

#[test]
fn guests_and_saves_know_the_sides_and_what_they_think() {
    let at = [8.0, 0.0, 60.0];
    let (mut h, me) = host_at(at);
    step(&mut h, me, at, 2);
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, 0.0);
    let mut guest = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
    for (camp, side) in [("thieves", Some(0)), ("yeomen", Some(1)), ("strangers", None)] {
        let unit = of(&h, camp);
        assert_eq!((h.side_of(unit), guest.side_of(unit)), (side, side), "{camp}");
    }
    let yeoman = of(&h, "yeomen");
    assert_eq!(guest.stance(yeoman, me), Stance::Hostile);
    let thief = of(&h, "thieves");
    slay(&mut h, me, thief);
    guest.apply_tick(&net.tick(&h, &[], 0.0), me).unwrap();
    assert_eq!(guest.stance(yeoman, me), Stance::Calm);
    let late = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &Publisher::new().snapshot(&h, 0.0), me).unwrap();
    assert_eq!(late.stance(yeoman, me), Stance::Calm);

    let save = h.world_save(WorldSave::new("w", "test", 0), 0.0, 1, "test");
    let save = WorldSave::from_json(&save.to_json(), "test").unwrap();
    let (mut again, me) = host_at(at);
    again.restore_world(&save);
    step(&mut again, me, at, 2);
    assert_eq!(stances(&again, me), [Stance::Hostile, Stance::Calm]);
    // The world is loaded before its camps are.
    let mut early = Host::new(rules(), OpenGround, "Downs", vec![]);
    early.restore_world(&save);
    assert_eq!(early.sides_to_keep(), save.sides);
}

#[test]
fn a_side_that_lost_enough_is_let_be_until_the_place_forgets() {
    let near = [8.0, 0.0, 38.0];
    let (mut h, me) = host_at(near);
    step(&mut h, me, near, 2);
    let (thief, friend, yeoman) = (of(&h, "thieves"), of(&h, "more_thieves"), of(&h, "yeomen"));
    assert!(h.fight.foes(thief, yeoman) && h.fight.unit(yeoman).engaged());
    let most = rules().ai.factions.sides.may_lose;
    for _ in 0..most {
        assert!(h.fight.foes(friend, yeoman));
        assert_eq!(h.side_fall(thief, yeoman), 0.0);
    }
    assert!(!h.fight.foes(friend, yeoman), "enough of them fell");
    step(&mut h, me, near, 20);
    for unit in [thief, friend, yeoman] {
        assert!(!h.fight.unit(unit).engaged(), "whoever fights lets go");
    }
    step(&mut h, me, near, 100);
    assert!(!h.fight.unit(yeoman).engaged(), "and nobody begins again");
    assert_eq!(h.stance(yeoman, me), Stance::Hostile, "to the player nothing changes");

    let save = WorldSave::from_json(&h.world_save(WorldSave::new("w", "test", 0), 0.0, 1, "test").to_json(), "test").unwrap();
    let (mut again, me) = host_at(near);
    again.restore_world(&save);
    step(&mut again, me, near, 60);
    assert!(!again.fight.unit(of(&again, "yeomen")).engaged(), "a saved world remembers");

    h.put_player(me, [900.0, 0.0, 0.0], 0.0);
    h.tick = h.tick.next_multiple_of(TICK_HZ as u64);
    let later = h.time_s() + rules().ai.respawn.dungeon_absent + 1.0;
    h.side_tick(later);
    assert!(h.fight.foes(friend, yeoman));
}

#[test]
fn a_file_with_muddled_sides_is_refused() {
    let read = |sides: &str| {
        let text = format!(r#"{{"sides": {sides}, "camps": [{{"id": "a", "name": "a", "at": [0, 0], "mobs": []}}]}}"#);
        serde_json::from_str::<MapEncounters>(&text).unwrap().take_sides("mill").map(|_| ()).unwrap_err()
    };
    assert!(read(r#"[{"name": "x", "camps": ["a"]}, {"name": "y", "camps": ["b"]}]"#).contains("no camp b"));
    assert!(read(r#"[{"name": "x", "camps": ["a"]}, {"name": "y", "camps": ["a"]}]"#).contains("twice"));
    assert!(read(r#"[{"name": "x", "camps": ["a"], "apart": ["c"]}, {"name": "y", "camps": ["a"]}]"#).contains("none of theirs"));
}

#[test]
fn a_trader_between_two_sides_comes_through_and_still_sells() {
    let at = [8.0, 0.0, 3.0];
    let (mut h, me) = host_at([8.0, 0.0, 38.0]);
    let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules()).unwrap();
    let trader = book.all_people().find(|p| p.independent_merchant()).unwrap().id.clone();
    h.set_quests(std::sync::Arc::new(book));
    h.set_quest_person(&trader, at);
    step(&mut h, me, [8.0, 0.0, 38.0], 200);
    assert!(h.fight.unit(of(&h, "thieves")).threats().next().is_some(), "they fight around the trader");
    assert_eq!(h.quest_person(&trader), Some(at));
    // One goes there in the middle of it.
    h.put_player(me, at, 0.0);
    assert!(h.counter(me, &trader).is_ok());
}
