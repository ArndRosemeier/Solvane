// What crosses the land. On the real land: great_survey.rs (slow).
use super::super::OpenGround;
use super::*;
use solvane_rules::test_rules;

fn those(who: &[&str]) -> Vec<String> {
    who.iter().map(|w| w.to_string()).collect()
}

/// A band stands behind its first.
#[test]
fn a_band_walks_behind_its_first_and_a_boss_keeps_its_level() {
    let way = vec![[100.0, 0.0], [100.0, 300.0]];
    let mut rng = Rng::new(3);
    let camp = party(test_rules(), "great/a/1".into(), (&those(&["grey_wolf"; 5]), 3.0), way.clone(), 60, &mut rng).unwrap();
    let most = test_rules().creature("grey_wolf").unwrap().levels[1];
    assert!(camp.mobs.len() == 5 && camp.crosses && camp.mobs.iter().all(|m| m.level == most));
    assert_eq!(camp.patrol.unwrap().route, [[0.0, 0.0], [0.0, 300.0]]);
    let one = party(test_rules(), "great/a/2".into(), (&those(&["old_bellows"]), 3.0), way, 3, &mut rng).unwrap();
    assert_eq!((one.mobs[0].level, one.name.as_str()), (16, "Old Bellows"));
}

/// Once over, it is over: it reaches the end of its way asleep and leaves nothing.
#[test]
fn it_walks_on_unseen_and_is_gone() {
    let mut h = Host::new(test_rules(), OpenGround, "Downs", vec![]);
    h.join("Ava", [0.0; 3], 0.0);
    let mut rng = Rng::new(1);
    let camp = party(test_rules(), "great/a/1".into(), (&those(&["grey_wolf"]), 3.0), vec![[400.0, 0.0], [400.0, 60.0]], 5, &mut rng).unwrap();
    let ready = Host::prepare_camp(test_rules(), camp, None, vec![crate::host::LifeLook { can: vec![], walk_mps: 1.5 }], &|_, _, _| Ok(0.0)).unwrap();
    let c = h.install_camp(ready);
    h.sets_out(c);
    assert!(h.camp_asleep(c) && !h.has_crossed(c));
    for _ in 0..20 * 240 {
        h.tick();
        if h.has_crossed(c) {
            break;
        }
    }
    assert!(h.has_crossed(c), "it never gets there");
    h.never_again(c);
    assert!(h.evict_sleepy_camp(c));
}

/// Sends `camp` across level ground.
fn send(h: &mut Host, camp: Camp) -> usize {
    let looks = camp.mobs.iter().map(|_| crate::host::LifeLook { can: vec![], walk_mps: 1.5 }).collect();
    let c = h.install_camp(Host::prepare_camp(test_rules(), camp, None, looks, &|_, _, _| Ok(0.0)).unwrap());
    h.sets_out(c);
    c
}

fn step(h: &mut Host) {
    h.tick();
    crate::standalone::move_mobs(h, 1.0 / crate::host::TICK_HZ, &|_, _| solvane_rules::fight::Depths::dry(0.0));
}

/// Two walk toward each other, fight where they meet although nobody is within earshot, and
/// whoever is left goes on. Who struck one of them down is let be by the other.
#[test]
fn two_meet_halfway_and_one_of_them_walks_on() {
    let mut h = Host::new(test_rules(), OpenGround, "Downs", vec![]);
    h.join("Ava", [0.0; 3], 0.0);
    let (there, mut rng) = (vec![[-20.0, 70.0], [0.0, 74.0], [20.0, 70.0]], Rng::new(1));
    let back = there.iter().rev().copied().collect();
    let mut one = party(test_rules(), "great/a/1".into(), (&those(&["old_bellows"]), 3.0), there, 16, &mut rng).unwrap();
    let mut other = party(test_rules(), "great/a/1/foes".into(), (&those(&["grey_wolf"]), 3.0), back, 1, &mut rng).unwrap();
    meets::against(&mut one, &mut other);
    let both = [send(&mut h, one), send(&mut h, other)];
    let unit = |h: &Host, c: usize| h.camp_mobs.get(&both[c]).and_then(|u| u.first().copied());
    let mut met = false;
    for _ in 0..20 * 180 {
        step(&mut h);
        if let (Some(a), Some(b)) = (unit(&h, 0), unit(&h, 1)) {
            met |= h.fight.unit(a).target() == Some(b) && h.fight.unit(b).target() == Some(a);
        }
        if h.has_crossed(both[1]) {
            break;
        }
    }
    assert!(met, "they pass each other");
    assert!(h.has_crossed(both[1]) && !h.has_crossed(both[0]), "the wolf has fallen");
    let winner = unit(&h, 0).unwrap();
    for _ in 0..20 * 60 {
        step(&mut h);
        if h.has_crossed(both[0]) {
            break;
        }
    }
    assert!(h.fight.unit(winner).alive() && h.has_crossed(both[0]), "it does not walk on");
}

/// The ground knocks for a while, and then somebody is held by it for a moment as they come up.
#[test]
fn the_ground_knocks_before_it_opens() {
    let mut h = Host::new(test_rules(), OpenGround, "Downs", vec![]);
    h.join("Ava", [0.0; 3], 0.0);
    let camp = party(test_rules(), "great/a/1".into(), (&those(&["grey_wolf"]), 3.0), vec![[60.0, 0.0], [400.0, 0.0]], 5, &mut Rng::new(1)).unwrap();
    let ready = Host::prepare_camp(test_rules(), camp, None, vec![crate::host::LifeLook { can: vec![], walk_mps: 1.5 }], &|_, _, _| Ok(0.0)).unwrap();
    let asked = Asked { region: 0, day: 1, what: What::ComesUp };
    let mut rising = meets::Rising::new(asked, vec![ready], |_, _| 0.0, h.time_s()).unwrap();
    let (mut knocks, mut ticks) = (0, 0);
    while !rising.is_up(&mut h) {
        step(&mut h);
        ticks += 1;
        knocks += h.take_events().iter().filter(|e| matches!(e.event, crate::host::Event::GroundKnocks { .. })).count();
    }
    assert!((100..200).contains(&ticks) && (6..12).contains(&knocks), "{knocks} knocks in {ticks} ticks");
    let c = h.install_camp(rising.camps.pop().unwrap());
    h.sets_out(c);
    h.digs_out(c);
    let unit = h.camp_mobs[&c][0];
    assert!(h.fight.unit(unit).status_ids().iter().any(|s| s == "gets_up"));
    for _ in 0..20 * 6 {
        step(&mut h);
    }
    assert!(h.mobs[&unit].feet[0] > 63.0, "it does not walk off");
}

/// Two meet as far from one end as from the other, beside whoever it is for.
#[test]
fn two_come_equally_far() {
    let (way, me) = (vec![[0.0, 0.0], [300.0, 0.0], [300.0, 700.0]], [[380.0, 0.0, 200.0]]);
    let both = Way::new(&meets::even(&way, &me));
    assert!((both.long() - 1000.0).abs() < 10.0 && flat::dist(both.at(both.long() / 2.0), [300.0, 200.0]) < 10.0, "{}", both.long());
}

/// What fell today does not come again when the world is loaded, and the next day has its own.
#[test]
fn whoever_fell_today_stays_dead_in_a_save() {
    let host = || {
        let mut h = Host::new(test_rules(), OpenGround, "Downs", vec![]);
        h.join("Ava", [0.0; 3], 0.0);
        h
    };
    for id in [camp_id("a", 1), camp_id("a", 1) + FOES] {
        let mut h = host();
        let camp = party(test_rules(), id, (&those(&["grey_wolf"]), 3.0), vec![[60.0, 0.0], [400.0, 0.0]], 5, &mut Rng::new(1)).unwrap();
        let c = send(&mut h, camp);
        step(&mut h);
        let unit = h.camp_mobs[&c][0];
        h.fight.harm(unit, 1.0e6, solvane_rules::fight::Cause::Status("test".into()));
        step(&mut h);
        let base = solvane_rules::save::WorldSave::new("Downs", "test", 0);
        let save = h.world_save(base, 0.0, 1, "test");
        let mut again = host();
        assert_eq!(again.restore_world(&save), 1);
        assert!(again.has_dead(&camp_id("a", 1)) && !again.has_dead(&camp_id("a", 11)) && !again.has_dead(&camp_id("a", 2)));
    }
}
