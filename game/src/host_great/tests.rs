// What crosses the land. On the real land: great_survey.rs (slow).
use super::super::OpenGround;
use super::*;
use solvane_areas::life::great::What;
use solvane_rules::test_rules;

fn sight(who: &[&str]) -> Sight {
    let who = who.iter().map(|w| w.to_string()).collect();
    Sight { id: "them".into(), what: What::Crosses, who, weight: 1.0, times: vec!["day".into()], apart_m: 3.0, round: None }
}

/// A band stands behind its first.
#[test]
fn a_band_walks_behind_its_first_and_a_boss_keeps_its_level() {
    let way = vec![[100.0, 0.0], [100.0, 300.0]];
    let mut rng = Rng::new(3);
    let camp = party(test_rules(), "great/a/1".into(), &sight(&["grey_wolf"; 5]), way.clone(), 60, &mut rng).unwrap();
    let most = test_rules().creature("grey_wolf").unwrap().levels[1];
    assert!(camp.mobs.len() == 5 && camp.crosses && camp.mobs.iter().all(|m| m.level == most));
    assert_eq!(camp.patrol.unwrap().route, [[0.0, 0.0], [0.0, 300.0]]);
    let one = party(test_rules(), "great/a/2".into(), &sight(&["old_bellows"]), way, 3, &mut rng).unwrap();
    assert_eq!((one.mobs[0].level, one.name.as_str()), (16, "Old Bellows"));
}

/// Once over, it is over: it reaches the end of its way asleep and leaves nothing.
#[test]
fn it_walks_on_unseen_and_is_gone() {
    let mut h = Host::new(test_rules(), OpenGround, "Downs", vec![]);
    h.join("Ava", [0.0; 3], 0.0);
    let mut rng = Rng::new(1);
    let camp = party(test_rules(), "great/a/1".into(), &sight(&["grey_wolf"]), vec![[400.0, 0.0], [400.0, 60.0]], 5, &mut rng).unwrap();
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
