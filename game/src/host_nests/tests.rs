use super::*;
use crate::encounters::crew::Nest;
use crate::encounters::Camp;
use crate::host::net::Publisher;
use crate::host::{Event, LifeLook, OpenGround, PlayerId};
use solvane_areas::overland_cells::Population;

fn nest(extra: serde_json::Value) -> Nest {
    let mut n = serde_json::json!({
        "id": "sac", "name": "Spiders", "source": "egg_sac", "level": 5, "at": [0, 0, 0], "wakes_m": 6,
        "broods": [[{"creature": "redjaw_scout", "level": 5, "at": [1, 0]}, {"creature": "redjaw_scout", "level": 5, "at": [-1, 0]}],
                   [{"creature": "redjaw_scout", "level": 5}, {"creature": "redjaw_scout", "level": 5}]]
    });
    n.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    serde_json::from_value(n).unwrap()
}

fn install(h: &mut Host, nest: &Nest) {
    let camp = Camp { sleeps: true, ..nest.camp().unwrap() };
    let looks = vec![LifeLook { can: vec![], walk_mps: 1.5 }; camp.mobs.len()];
    h.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.0)).unwrap();
}

/// The visitor stands 15 m off: the nest is awake, and nobody has come out.
fn cave(density: Population, nest: &Nest) -> (Host, PlayerId) {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Cave", vec![]);
    h.set_crew_density(density);
    install(&mut h, nest);
    let who = h.join("Ava", [15., 0., 0.], 0.);
    h.fight.set_unhurt(h.player(who).unwrap().unit, true);
    run(&mut h, 1.0);
    (h, who)
}

fn run(h: &mut Host, s: f32) {
    (0..(s * TICK_HZ) as usize).for_each(|_| h.tick());
}

fn wait(h: &mut Host, s: f32) {
    h.tick += (s * TICK_HZ) as u64;
    run(h, 0.6);
}

/// It has stirred long enough.
fn warned(h: &mut Host) {
    run(h, 4.2);
}

/// The slots of the nest that stand, the thing itself first.
fn up(h: &Host) -> Vec<usize> {
    let c = h.camp_ids["sac"];
    let mut all: Vec<_> = h.camp_mobs.get(&c).into_iter().flatten().filter(|u| h.fight.unit(**u).alive() && !h.mobs[*u].gone()).map(|u| h.mobs[u].variant).collect();
    all.sort();
    all
}

fn unit(h: &Host, slot: usize) -> UnitId {
    *h.camp_mobs[&h.camp_ids["sac"]].iter().find(|u| h.mobs[*u].variant == slot).unwrap()
}

fn slay(h: &mut Host, slots: &[usize]) {
    for s in slots {
        h.cheat_wound(unit(h, *s), 0.0);
    }
    run(h, 0.1);
}

#[test]
fn it_opens_for_whoever_comes_near_and_never_sends_more_than_three() {
    let (mut h, who) = cave(Population::Low, &nest(serde_json::json!({})));
    wait(&mut h, 60.);
    assert_eq!(up(&h), [0], "nobody is near");
    h.put_player(who, [5., 0., 0.], 0.);
    warned(&mut h);
    assert_eq!(up(&h), [0, 1, 2]);
    let foe = h.player(who).unwrap().unit;
    assert!([1, 2].iter().all(|s| h.fight.unit(unit(&h, *s)).target() == Some(foe)));
    assert!(h.take_events().iter().any(|e| matches!(e.event, Event::CrewSays { word: CrewWord::Hatches, .. })));
    wait(&mut h, 30.);
    assert_eq!(up(&h), [0, 1, 2], "two more would be four");
    slay(&mut h, &[1, 2]);
    wait(&mut h, 30.);
    warned(&mut h);
    assert_eq!(up(&h), [0, 3, 4]);
    slay(&mut h, &[3, 4]);
    wait(&mut h, 60.);
    assert_eq!(up(&h), [0], "it is empty");
}

#[test]
fn destroyed_from_afar_it_stays_empty_and_pays_nothing() {
    let (mut h, who) = cave(Population::Low, &nest(serde_json::json!({})));
    let foe = h.player(who).unwrap().unit;
    let sac = unit(&h, 0);
    let (whole, xp) = (h.fight.unit(sac).hp(), h.player(who).unwrap().kit.xp);
    h.fight.aggro(sac, foe);
    h.cheat_wound(sac, 0.5);
    run(&mut h, 2.0);
    assert_eq!((up(&h), h.mobs[&sac].feet), (vec![0], [0.; 3]), "it only stands there");
    assert_eq!(h.fight.unit(foe).target(), None);
    wait(&mut h, solvane_rules::test_rules().ai.nests.mends_s);
    assert_eq!((h.fight.unit(sac).hp(), h.fight.unit(sac).engaged()), (whole, false), "left alone it is whole again");
    h.fight.aggro(sac, foe);
    slay(&mut h, &[0]);
    h.put_player(who, [3., 0., 0.], 0.);
    wait(&mut h, 30.);
    assert_eq!(up(&h), [0; 0]);
    assert_eq!(h.player(who).unwrap().kit.xp, xp);
    assert!(h.corpses.is_empty());
}

#[test]
fn density_decides_whether_it_is_there_and_a_noise_wakes_it() {
    let high = nest(serde_json::json!({"from": "high"}));
    assert_eq!(up(&cave(Population::Normal, &high).0), [0; 0]);
    let (mut h, who) = cave(Population::High, &high);
    assert_eq!(up(&h), [0]);
    let foe = h.player(who).unwrap().unit;
    assert!(h.raise_alarm([15., 0., 0.], foe));
    run(&mut h, 0.6);
    assert_eq!(up(&h), [0], "it warns first");
    warned(&mut h);
    assert_eq!(up(&h), [0, 1, 2]);
    assert!(!h.raise_alarm([300., 0., 0.], foe));
}

#[test]
fn the_dead_rise_once_as_long_as_their_bones_are_whole() {
    let bones = nest(serde_json::json!({"source": "bone_heap", "rises": true}));
    let (mut h, who) = cave(Population::Low, &bones);
    h.put_player(who, [5., 0., 0.], 0.);
    warned(&mut h);
    slay(&mut h, &[1]);
    let first = unit(&h, 1);
    h.tick += (solvane_rules::test_rules().ai.nests.rises_s * TICK_HZ) as u64;
    // Looked at in the tick in which it gets up: it mends a little with every second.
    let up_at = (0..TICK_HZ as usize).find(|_| {
        h.tick();
        h.fight.unit(first).alive()
    });
    assert!(up_at.is_some(), "it never got up");
    let half = h.fight.max_hp(first) * h.rules.ai.nests.rises_health;
    assert!((h.fight.unit(first).hp() - half).abs() < 1.0 + half * 0.1);
    run(&mut h, 0.1);
    assert!(h.mobs[&first].dead_since.is_none());
    slay(&mut h, &[1]);
    wait(&mut h, solvane_rules::test_rules().ai.nests.rises_s);
    assert!(!h.fight.unit(first).alive(), "only once");
    slay(&mut h, &[0, 2]);
    let second = unit(&h, 2);
    wait(&mut h, 2.0 * solvane_rules::test_rules().ai.nests.rises_s);
    assert!(!h.fight.unit(second).alive(), "its bones are broken");
}

#[test]
fn a_save_keeps_the_dead_and_the_others_are_inside_again() {
    let n = nest(serde_json::json!({}));
    let (mut h, who) = cave(Population::Low, &n);
    h.put_player(who, [5., 0., 0.], 0.);
    warned(&mut h);
    slay(&mut h, &[1]);
    let save = h.world_save(solvane_rules::save::WorldSave::new("w", "w", 0), 0., 0, "t");
    let mut again = Host::new(solvane_rules::test_rules(), OpenGround, "Cave", vec![]);
    install(&mut again, &n);
    again.restore_world(&save);
    let who = again.join("Ava", [15., 0., 0.], 0.);
    run(&mut again, 1.0);
    assert_eq!(up(&again), [0]);
    again.put_player(who, [5., 0., 0.], 0.);
    warned(&mut again);
    assert_eq!(up(&again), [0, 2], "one of the first two is dead");
}

#[test]
fn a_guest_sees_what_comes_out() {
    let (mut h, who) = cave(Population::Low, &nest(serde_json::json!({})));
    h.journal.keep_for_guests(true);
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, 0.);
    let mut guest = Host::from_snapshot(solvane_rules::test_rules(), OpenGround, "Cave", vec![], None, &snap, who).unwrap();
    let sac = unit(&h, 0);
    assert!(guest.mobs[&sac].source && guest.mobs[&sac].name == "Egg sac");
    h.put_player(who, [5., 0., 0.], 0.);
    warned(&mut h);
    let events = h.take_net_events();
    guest.apply_tick(&net.tick(&h, &events, 0.), who).unwrap();
    let out = [1, 2].map(|s| unit(&h, s));
    assert!(out.iter().all(|u| guest.mobs.get(u).is_some_and(|m| !m.gone())));
    assert!(guest.take_events().iter().any(|e| matches!(e.event, Event::CrewSays { by, word: CrewWord::Hatches } if by == sac)));
}

#[test]
fn who_lies_there_gets_up_in_its_place_and_lies_down_again_when_nobody_is_left() {
    let lies = serde_json::json!({"source": "ash_sleeper", "gets_up": true, "broods": [[{"creature": "redjaw_scout", "level": 5}]]});
    let (mut h, who) = cave(Population::Low, &nest(lies.clone()));
    assert_eq!(up(&h), [0]);
    h.put_player(who, [5., 0., 0.], 0.);
    run(&mut h, 1.0);
    assert_eq!(up(&h), [0], "it stirs first");
    run(&mut h, 1.8);
    assert_eq!(up(&h), [1], "nothing is left of what lay there");
    assert!(h.fight.has_tag(unit(&h, 1), "stun"), "it needs a moment to get up");
    run(&mut h, 2.);
    assert!(!h.fight.has_tag(unit(&h, 1), "stun"));
    // Struck down where it lies, it never gets up.
    let (mut h, who) = cave(Population::Low, &nest(lies));
    slay(&mut h, &[0]);
    h.put_player(who, [5., 0., 0.], 0.);
    warned(&mut h);
    assert_eq!(up(&h), [] as [usize; 0]);
}

#[test]
fn a_blow_from_afar_wakes_a_sleeper_and_its_wound_stays() {
    let lies = serde_json::json!({"source": "heather_mound", "gets_up": true, "broods": [[{"creature": "redjaw_scout", "level": 5}]]});
    let (mut h, who) = cave(Population::Low, &nest(lies));
    let (mound, foe) = (unit(&h, 0), h.player(who).unwrap().unit);
    h.fight.aggro(mound, foe);
    h.cheat_wound(mound, 0.95);
    h.take_events();
    run(&mut h, 1.0);
    assert!(words(&mut h).contains(&CrewWord::Stirs) && up(&h) == [0]);
    warned(&mut h);
    assert_eq!(up(&h), [1], "fifteen metres off, and it is up");
    let (up, whole) = (h.fight.unit(unit(&h, 1)), h.fight.max_hp(unit(&h, 1)));
    assert!(up.target() == Some(foe) && up.hp() < whole && up.hp() > whole * 0.5, "{} of {whole}", up.hp());
}

fn words(h: &mut Host) -> Vec<CrewWord> {
    h.take_events().iter().filter_map(|e| match e.event { Event::CrewSays { word, .. } => Some(word), _ => None }).collect()
}

#[test]
fn it_warns_and_calms_down_when_everybody_leaves() {
    let (mut h, who) = cave(Population::Low, &nest(serde_json::json!({})));
    h.take_events();
    h.put_player(who, [5., 0., 0.], 0.);
    run(&mut h, 2.0);
    let said = words(&mut h);
    assert!(up(&h) == [0] && said[0] == CrewWord::Stirs && said[1..] == [CrewWord::Strains], "{said:?}");
    // Three times as far as what woke it is still near.
    h.put_player(who, [15., 0., 0.], 0.);
    run(&mut h, 0.6);
    h.put_player(who, [25., 0., 0.], 0.);
    warned(&mut h);
    assert_eq!(up(&h), [0]);
    h.take_events();
    h.put_player(who, [5., 0., 0.], 0.);
    run(&mut h, 1.0);
    assert_eq!(words(&mut h)[0], CrewWord::Stirs, "it begins anew");
    slay(&mut h, &[0]);
    warned(&mut h);
    assert_eq!(up(&h), [0; 0], "destroyed in time, nobody comes out");
}

fn wall() -> Nest {
    nest(serde_json::json!({"source": "loose_wall", "broods": [[{"creature": "redjaw_scout", "level": 5, "at": [0, -2]}]]}))
}

#[test]
fn a_loose_wall_shuts_the_way_until_something_breaks_through() {
    let (mut h, who) = cave(Population::Low, &wall());
    let (before, behind, beside) = ([0., 0., 1.5], [0., 0., -1.5], [4., 0., 1.5]);
    assert!(h.into_gate(before, behind) && !h.into_gate(beside, [4., 0., -1.5]));
    assert_eq!(h.nest_walls().count(), 1);
    h.put_player(who, [0., 0., 5.], 0.);
    warned(&mut h);
    run(&mut h, 0.6);
    assert_eq!(up(&h), [1], "it is broken, and what broke it is out");
    assert!(!h.into_gate(before, behind) && h.nest_walls().count() == 0);
}

#[test]
fn a_source_that_breaks_has_one_small_brood() {
    let rules = solvane_rules::test_rules();
    let source = &rules.mobs.sources.kinds["loose_wall"];
    let part = |n: Nest| n.camp().unwrap().nest.unwrap();
    assert!(part(wall()).check("sac", source).is_ok());
    assert!(part(nest(serde_json::json!({}))).check("sac", source).is_err());
}

#[test]
fn a_bell_wakes_the_dead_of_its_keeper_one_at_a_time_the_nearest_first() {
    let lies = |id: &str, x: f32| {
        nest(serde_json::json!({"id": id, "source": "ash_sleeper", "gets_up": true, "wakes_m": 2, "called_by": "keeper", "at": [x, 0, 0], "broods": [[{"creature": "redjaw_scout", "level": 5}]]}))
    };
    let (mut h, who) = cave(Population::Low, &lies("sac", 0.));
    install(&mut h, &lies("far", -9.));
    let mut keeper = nest(serde_json::json!({"id": "keeper", "at": [4, 0, 6]})).camp().unwrap();
    keeper.nest = None;
    keeper.mobs.truncate(2);
    keeper.mobs.remove(0);
    let looks = vec![LifeLook { can: vec![], walk_mps: 1.5 }];
    h.register_sleepy_camp(Camp { sleeps: true, ..keeper }, None, looks, |_, _, _| Ok(0.0)).unwrap();
    h.put_player(who, [8., 0., 0.], 0.);
    run(&mut h, 1.);
    let bell = *h.camp_mobs[&h.camp_ids["keeper"]].iter().next().unwrap();
    let me = h.player(who).unwrap().unit;
    h.fight.set_unhurt(bell, true);
    h.fight.aggro(bell, me);
    let lying = |h: &Host, id: &str| h.nest_stands(h.camp_ids[id]).is_some();
    assert!(lying(&h, "sac") && lying(&h, "far"), "nobody rang");
    assert!(h.raise_alarm([4., 0., 6.], bell));
    run(&mut h, 3.);
    assert!(!lying(&h, "sac") && lying(&h, "far"), "one gets up for each ring");
    assert!(h.raise_alarm([4., 0., 6.], bell));
    run(&mut h, 3.);
    assert!(!lying(&h, "far"));
}

#[test]
fn a_noise_wakes_only_the_nearest_of_a_row_that_waits_for_a_bell() {
    let lies = |id: &str, x: f32| {
        nest(serde_json::json!({"id": id, "source": "ash_sleeper", "gets_up": true, "wakes_m": 2, "called_by": "keeper", "at": [x, 0, 0], "broods": [[{"creature": "redjaw_scout", "level": 5}]]}))
    };
    let (mut h, who) = cave(Population::Low, &lies("far", -9.));
    install(&mut h, &lies("near", 0.));
    h.put_player(who, [8., 0., 0.], 0.);
    run(&mut h, 1.);
    let me = h.player(who).unwrap().unit;
    assert!(h.raise_alarm([8., 0., 0.], me));
    run(&mut h, 3.);
    let lying = |id: &str| h.nest_stands(h.camp_ids[id]).is_some();
    assert!(!lying("near") && lying("far"));
}
