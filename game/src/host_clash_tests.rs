use super::super::tests::{of, step};
use super::super::super::{Host, Kit, LifeLook, OpenGround, PlayerId};
use crate::encounters::MapEncounters;
use crate::host::Publisher;
use crate::host::sides::SideId;
use solvane_areas::overland_cells::Population;
use solvane_rules::{save::WorldSave, test_rules as rules, UnitId};

/// Two homes 60 m apart with three people each, and the ground between them.
const PLACE: &str = r#"{
  "sides": [{"name": "bandits", "camps": ["thieves"]}, {"name": "yeomen", "camps": ["yeomen"]}],
  "clashes": [{"at": [30, 0, 0]}],
  "camps": [
    {"id": "thieves", "name": "a", "at": [0, 0], "y": 0, "mobs": [
      {"creature": "cliff_bandit_cutthroat", "level": 9}, {"creature": "cliff_bandit_cutthroat", "level": 9, "at": [0, 3]}, {"creature": "cliff_bandit_cutthroat", "level": 9, "at": [0, 6]}]},
    {"id": "yeomen", "name": "b", "at": [60, 0], "y": 0, "mobs": [
      {"creature": "valenport_yeoman", "level": 9}, {"creature": "valenport_yeoman", "level": 9, "at": [0, 3]}, {"creature": "valenport_yeoman", "level": 9, "at": [0, 6]}]}
  ]
}"#;
/// Near enough to hear the ground, too far off for anybody to mind.
const LISTENS: [f32; 3] = [30.0, 0.0, 42.0];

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
#[ignore = "slow: plays a clash of two camps, near 100 ms"]
fn two_of_each_side_meet_where_a_player_hears_it_and_the_rest_stays_home() {
    let (mut h, me) = place();
    let far = [30.0, 0.0, 100.0];
    h.put_player(me, far, 0.0);
    step(&mut h, me, far, 60);
    assert!(h.quarrels[0].meeting.is_none(), "nobody hears it");
    let mut most = [0; 2];
    for _ in 0..90 {
        step(&mut h, me, LISTENS, 20);
        let now = fighters(&h);
        most = [most[0].max(now[0]), most[1].max(now[1])];
        if h.quarrels[0].fallen != [0, 0] {
            break;
        }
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
    step(&mut h, me, LISTENS, 280);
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
    h.quarrels[0].meeting.as_mut().unwrap().until = 0.0;
    step(&mut h, me, LISTENS, 320);
    let m = h.mob(thief).unwrap();
    assert!(h.quarrels[0].meeting.is_none() && solvane_base::flat::dist(m.feet, m.home) < 1.5);
}

#[test]
fn a_clash_needs_sides_and_takes_three_at_most() {
    let read = |text: &str| serde_json::from_str::<MapEncounters>(text).unwrap().take_sides("mill").map(|_| ()).unwrap_err();
    assert!(read(r#"{"clashes": [{"at": [0, 0, 0]}], "camps": []}"#).contains("need two"));
    assert!(read(&PLACE.replace(r#""at": [30, 0, 0]"#, r#""at": [30, 0, 0], "size": 4"#)).contains("one to three"));
    let far = PLACE.replace("[30, 0, 0]", "[120, 0, 0]");
    let far = serde_json::from_str::<MapEncounters>(&far).unwrap().take_sides("mill").unwrap();
    assert!(far.check_clashes(&rules()).unwrap_err().contains("all homes of one side"));
}

#[test]
#[ignore = "slow: a whole clash, twice"]
fn a_guest_sees_the_clash_and_a_save_in_the_middle_of_it_keeps_the_losses() {
    let (mut h, me) = place();
    step(&mut h, me, LISTENS, 2);
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, 0.0);
    let mut guest = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
    let sides = ["thieves", "yeomen"].map(|id| camp(&h, id));
    let count = |h: &Host, is: fn(&solvane_rules::Unit) -> bool| sides.each_ref().map(|s| s.iter().filter(|u| is(h.fight.unit(**u))).count());
    let mut seen = false;
    for _ in 0..90 {
        step(&mut h, me, LISTENS, 20);
        guest.apply_tick(&net.tick(&h, &[], 0.0), me).unwrap();
        seen |= count(&guest, |u| u.engaged()) == [2, 2];
        if h.quarrels[0].fallen != [0, 0] {
            break;
        }
    }
    assert!(seen, "the guest sees two of each fight");
    let fallen = h.quarrels[0].fallen;
    assert_eq!(count(&guest, |u| !u.alive()), count(&h, |u| !u.alive()));
    assert!(h.quarrels[0].meeting.is_some(), "the save is made while they fight");

    let save = WorldSave::from_json(&h.world_save(WorldSave::new("w", "test", 0), 0.0, 1, "test").to_json(), "test").unwrap();
    let (mut again, me) = place();
    again.restore_world(&save);
    step(&mut again, me, LISTENS, 600);
    let now = again.quarrels[0].fallen;
    assert!(now[0] >= fallen[0] && now[1] >= fallen[1], "{fallen:?} are not forgotten: {now:?}");
    assert!(again.players[&me].dead_since.is_none());
}

/// Two dens 90 m apart, each with a home, one pair at every density and one
/// more from normal on.
fn dens(density: Population) -> (Host, PlayerId) {
    let crew = |id: &str, creature: &str, x: f32, toward: f32| {
        let two = format!(r#"[{{"creature": "{creature}", "level": 9}}, {{"creature": "{creature}", "level": 9, "at": [1.5, 1.5]}}]"#);
        let (near, far) = (x + 4.0 * toward, x + 20.0 * toward);
        format!(
            r#"{{"id": "{id}", "name": "{id}", "home": {{"at": [{x}, 0, 0], "mobs": {two}}}, "at_loss": {{"do": "hold"}}, "pairs": [
              {{"id": "first", "round": [[{near}, 0, 0], [{far}, 0, -12]], "pause_s": [2, 2], "rest_s": 20, "mobs": {two}}},
              {{"id": "second", "from": "normal", "round": [[{near}, 0, 4], [{far}, 0, 12]], "pause_s": [2, 2], "rest_s": 20, "mobs": {two}}}]}}"#
        )
    };
    let (thieves, yeomen) = (crew("thieves", "cliff_bandit_cutthroat", 0.0, 1.0), crew("yeomen", "valenport_yeoman", 90.0, -1.0));
    let place = format!(
        r#"{{"sides": [{{"name": "bandits", "camps": ["thieves"]}}, {{"name": "yeomen", "camps": ["yeomen"]}}],
            "clashes": [{{"at": [45, 0, 0]}}], "camps": [], "crews": [{thieves}, {yeomen}]}}"#
    );
    let place = serde_json::from_str::<MapEncounters>(&place).unwrap().take_sides("mill").unwrap();
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    h.set_crew_density(density);
    h.add_crews(&place.crews);
    let me = h.join_as("Ava", Kit::new("warrior", "human", 40), LISTENS, 0.0).unwrap();
    for mut camp in place.camps {
        camp.sleeps = true;
        let looks = vec![LifeLook { can: vec![], walk_mps: 1.4 }; camp.mobs.len()];
        h.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
    (h, me)
}

#[test]
#[ignore = "slow: 90 s of two dens at each density"]
fn pairs_of_two_dens_clash_at_every_density_and_their_homes_stay_kept() {
    for density in [Population::Low, Population::Normal, Population::High] {
        let (mut h, me) = dens(density);
        let side = |h: &Host, side: SideId| -> Vec<UnitId> { h.mobs.values().filter(|m| h.side_of(m.unit) == Some(side)).map(|m| m.unit).collect() };
        let homes: Vec<UnitId> = ["thieves", "yeomen"].iter().flat_map(|id| camp(&h, id)).collect();
        let mut most = [0; 2];
        for _ in 0..90 {
            step(&mut h, me, LISTENS, 20);
            let now = [0, 1].map(|s| side(&h, s).into_iter().filter(|u| h.fight.unit(*u).engaged()).count());
            most = [most[0].max(now[0]), most[1].max(now[1])];
            assert!(homes.iter().all(|u| !h.fight.unit(*u).engaged()), "{density:?}: those at home stay out of it");
        }
        assert_eq!(most, [2, 2], "{density:?}");
        let fallen = h.quarrels[0].fallen;
        assert!(fallen != [0, 0] && fallen.iter().all(|n| *n <= 2), "{density:?}: {fallen:?}");
        let mine = &h.players[&me];
        assert!(mine.dead_since.is_none() && !h.fight.unit(mine.unit).engaged(), "{density:?}: the player is left alone");
    }
}
