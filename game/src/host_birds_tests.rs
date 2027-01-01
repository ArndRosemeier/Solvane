use super::super::sides::tests::step;
use super::super::{Host, Kit, OpenGround, PlayerId};
use super::{Roosts, SkyBird};
use crate::encounters::Camp;
use crate::host::Publisher;
use crate::host::Event;
use crate::intent::Intent;
use solvane_base::flat;
use solvane_rules::test_rules as rules;
use solvane_rules::world_rules::LifeAct;

/// A wood everywhere but east of x = 5000.
struct Wood;
impl Roosts for Wood {
    fn kind(&self, _: [f32; 3]) -> SkyBird {
        SkyBird::Crow
    }
    fn sit(&self, at: [f32; 3]) -> Option<f32> {
        (at[0] < 5000.0).then_some(0.0)
    }
}

fn place(camps: Vec<serde_json::Value>, at: [f32; 3]) -> (Host, PlayerId) {
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    let camps = camps.into_iter().map(|c| serde_json::from_value::<Camp>(c).unwrap()).collect();
    h.spawn_camps(camps, |_, _, _| Ok(0.0)).unwrap();
    h.install_birds(Wood);
    let me = h.join_as("Ava", Kit::new("warrior", "human", 4), at, 0.0).unwrap();
    (h, me)
}

fn wolves(id: &str, x: f32) -> serde_json::Value {
    serde_json::json!({"id": id, "name": id, "at": [x, 0], "prey": ["red_deer_hind"], "mobs": [
        {"creature": "feral_dog", "level": 4, "at": [0, 0]}, {"creature": "feral_dog", "level": 4, "at": [-2, 0]},
        {"creature": "feral_dog", "level": 4, "at": [2, 0]}]})
}

/// Moves the player `m` metres to the east in steps of a second, and counts the bursts of birds.
fn go(h: &mut Host, me: PlayerId, from: f32, m: f32) -> usize {
    let mut rose = 0;
    for i in 0..=(m / 5.0) as usize {
        let at = [from + i as f32 * 5.0, 0.0, 0.0];
        h.put_player(me, at, 90.0);
        step(h, me, at, 20);
        rose += h.take_events().iter().filter(|e| matches!(e.event, Event::BirdsRise { .. })).count();
    }
    rose
}

#[test]
#[ignore = "slow: walks and runs through a wood, about 100 ms"]
fn birds_rise_before_who_runs_not_before_who_walks_and_only_out_of_woods() {
    let (mut h, me) = place(vec![], [0.0; 3]);
    let ran = go(&mut h, me, 0.0, 1500.0);
    assert!((2..=9).contains(&ran), "{ran}");
    assert_eq!(go(&mut h, me, 5100.0, 350.0), 0, "nothing sits there");
    h.apply_intent(me, Intent::Walk(true));
    assert_eq!(go(&mut h, me, 0.0, 350.0), 0, "a walker scares nobody");
}

#[test]
fn whoever_lives_near_a_players_birds_looks_there_and_notices_farther() {
    let (mut h, me) = place(vec![wolves("near", 0.0), wolves("far", 200.0)], [0.0, 0.0, 50.0]);
    step(&mut h, me, [0.0, 0.0, 50.0], 20);
    let of = |h: &Host, id: &str| *h.camp_mobs[&h.camp_ids[id]].first().unwrap();
    let (near, far) = (of(&h, "near"), of(&h, "far"));
    let before = h.noticed_from_m(near, me).unwrap();
    let now = h.time_s();
    h.birds.looks.push(([0.0, 0.0, 50.0], now + 5.0));
    assert!((h.noticed_from_m(near, me).unwrap() / before - rules().ai.birds.camp_notice).abs() < 1e-3);
    assert!(h.bird_yaw(h.mob(near).unwrap()).is_some_and(|y| y.abs() < 1.0) && h.bird_yaw(h.mob(far).unwrap()).is_none());
    step(&mut h, me, [0.0, 0.0, 50.0], 20 * 7);
    assert_eq!(h.noticed_from_m(near, me).unwrap(), before, "after a while nobody looks any more");
}

#[test]
fn birds_circle_where_several_died_and_over_a_packs_kill() {
    let packs = (0..40).map(|i| wolves(&format!("pack{i}"), i as f32 * 25.0)).collect();
    let far = [400.0, 0.0, 250.0];
    let (mut h, me) = place(packs, far);
    step(&mut h, me, far, 21);
    let kills = h.finds().count();
    assert!((2..=20).contains(&kills), "some packs have a kill, most have none: {kills}");
    assert!(!h.carrion().is_empty() && h.carrion().iter().all(|c| !c.fresh && c.remains.is_some()));
    // The same when the world is made again: the clock and the pack's name decide.
    let seen = h.carrion().to_vec();
    step(&mut h, me, far, 40);
    assert_eq!(h.carrion(), seen);
    // Three dead of one pack draw birds, one does not.
    let pack = h.camp_ids["pack16"];
    let dead: Vec<_> = h.camp_mobs[&pack].clone();
    let now = h.time_s();
    let fresh = |h: &Host| h.carrion().iter().filter(|c| c.fresh).count();
    h.mobs.get_mut(&dead[0]).unwrap().dead_since = Some(now);
    step(&mut h, me, far, 21);
    assert_eq!(fresh(&h), 0);
    for u in &dead {
        h.fight.lay_dead(*u);
        h.mobs.get_mut(u).unwrap().dead_since = Some(now);
    }
    step(&mut h, me, far, 21);
    let there = h.carrion().iter().find(|c| c.fresh).unwrap();
    assert!(flat::dist(there.at, [400.0, 0.0, 0.0]) < 3.0 && there.remains.is_none());
}

/// Whoever else has a kill.
#[test]
fn one_of_the_pack_that_a_player_comes_to_has_its_head_in_the_kill() {
    let far = [150.0, 0.0, 250.0];
    let (mut h, me) = place((0..14).map(|i| wolves(&format!("pack{i}"), i as f32 * 25.0)).collect(), far);
    step(&mut h, me, far, 21);
    let (c, at) = h.finds_by_camp().max_by_key(|(c, _)| *c).unwrap();
    assert!(h.finds_by_camp().count() > 1);
    let near = [at[0], 0.0, at[2] + 80.0];
    h.put_player(me, near, 0.0);
    step(&mut h, me, near, 100);
    let eats = |m: &&crate::host::Mob| m.act == LifeAct::Eat;
    let eaters: Vec<_> = h.mobs().filter(eats).map(|m| (m.camp, h.eats_at(m.unit))).collect();
    assert_eq!(eaters, [(c, Some(at))]);
}

#[test]
fn a_guest_sees_the_same_birds() {
    let far = [400.0, 0.0, 250.0];
    let (mut h, me) = place((0..40).map(|i| wolves(&format!("pack{i}"), i as f32 * 25.0)).collect(), far);
    let mut net = Publisher::new();
    let mut guest = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &net.snapshot(&h, 0.0), me).unwrap();
    assert!(guest.carrion().is_empty());
    step(&mut h, me, far, 21);
    guest.apply_tick(&net.tick(&h, &[], 0.0), me).unwrap();
    assert!(!h.carrion().is_empty() && guest.carrion() == h.carrion());
    // Who comes later finds them in the first word.
    let late = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &net.snapshot(&h, 0.0), me).unwrap();
    assert_eq!(late.carrion(), h.carrion());
}
