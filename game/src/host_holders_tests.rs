use super::super::{Host, Kit, Motion, OpenGround, PlayerId, TICK_HZ};
use crate::encounters::MapEncounters;
use crate::host::Publisher;
use solvane_areas::life::{HeldBy, HeldPlace};
use solvane_rules::quests::QuestBook;
use solvane_rules::{save::WorldSave, test_rules as rules};
use std::sync::Arc;

/// A ruin that robbers hold by day and the dead by night. They are its `own`.
const PLACE: &str = r#"{"camps": [
    {"id": "robbers", "name": "a", "at": [0, 0], "mobs": [{"creature": "cliff_bandit_cutthroat", "level": 9}]},
    {"id": "dead", "name": "b", "at": [0, 0], "mobs": [{"creature": "sun_bleached_skeleton", "level": 9}]}
]}"#;
const FAR: [f32; 3] = [0.0, 0.0, 900.0];
const NEAR: [f32; 3] = [0.0, 0.0, 150.0];

fn ruin() -> Arc<Vec<HeldPlace>> {
    let by = |camp: &str, creature: &str, time: &str, own| HeldBy {
        camps: vec![camp.into()],
        own,
        creatures: vec![creature.into()],
        weight: 1.0,
        active: vec![time.into()],
        stands: vec![],
        sign: None,
    };
    let who = vec![by("robbers", "cliff_bandit_cutthroat", "day", true), by("dead", "sun_bleached_skeleton", "night", false)];
    Arc::new(vec![HeldPlace { id: "ruin".into(), region: "downs".into(), at: [0.0; 2], who, empty: 0.0, stays_days: None }])
}

fn set_time(h: &mut Host, hour: f32) {
    h.set_clock(rules().world.world_s_at(3, hour.into()));
    h.set_hour(hour);
}

fn host_at(feet: [f32; 3], hour: f32) -> (Host, PlayerId) {
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    let me = h.join_as("Ava", Kit::new("warrior", "human", 40), feet, 0.0).unwrap();
    for mut camp in serde_json::from_str::<MapEncounters>(PLACE).unwrap().camps {
        camp.sleeps = true;
        let looks = vec![super::super::LifeLook { can: vec![], walk_mps: 1.4 }; camp.mobs.len()];
        h.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
    h.set_held_places(ruin());
    set_time(&mut h, hour);
    (h, me)
}

fn stay(h: &mut Host, me: PlayerId, feet: [f32; 3], seconds: usize) {
    for _ in 0..seconds * TICK_HZ as usize {
        h.report_motion(me, Motion { feet, grounded: true, ..Default::default() });
        h.tick();
    }
}

/// Who holds the ruin, and who of them is up and about.
fn home(h: &Host) -> (Option<usize>, Vec<&str>) {
    let up = h.awake_camps.iter().map(|c| h.camps[*c].id.as_str()).collect();
    (h.held_places().next().unwrap().1, up)
}

#[test]
fn others_move_in_only_while_nobody_is_near() {
    let (mut h, me) = host_at(NEAR, 12.0);
    stay(&mut h, me, NEAR, 2);
    assert_eq!(home(&h), (Some(0), vec!["robbers"]));
    set_time(&mut h, 23.0);
    stay(&mut h, me, NEAR, 3);
    assert_eq!(home(&h), (Some(0), vec!["robbers"]), "a player sees them");
    stay(&mut h, me, [0.0, 0.0, 380.0], 3);
    assert_eq!(home(&h), (Some(0), vec![]), "they sleep, and it is still too near");
    stay(&mut h, me, FAR, 2);
    assert_eq!(home(&h), (Some(1), vec![]));
    stay(&mut h, me, NEAR, 2);
    assert_eq!(home(&h), (Some(1), vec!["dead"]));
}

#[test]
fn whoever_was_killed_stays_dead_while_others_hold_the_place() {
    let (mut h, me) = host_at(NEAR, 12.0);
    stay(&mut h, me, NEAR, 2);
    let robber = h.mobs.values().find(|m| m.creature == "cliff_bandit_cutthroat").unwrap().unit;
    h.fight.lay_dead(robber);
    let now = h.time_s();
    let m = h.mobs.get_mut(&robber).unwrap();
    (m.dead_since, m.respawn_at) = (Some(now), now + 1.0e6);
    assert!(h.held_places().next().unwrap().2, "their fire burns");
    stay(&mut h, me, NEAR, 1);
    assert!(!h.held_places().next().unwrap().2, "nobody is left to feed it");
    let robbers = h.camp_ids["robbers"];
    assert!(h.camp_slot_dead(robbers, 0));
    set_time(&mut h, 23.0);
    stay(&mut h, me, FAR, 2);
    assert_eq!(home(&h).0, Some(1));
    set_time(&mut h, 12.0);
    stay(&mut h, me, FAR, 2);
    assert_eq!(home(&h).0, Some(0));
    assert!(h.camp_slot_dead(robbers, 0), "a day's change of hands brings nobody back early");
}

#[test]
fn a_quest_keeps_the_places_own_people() {
    let (mut h, me) = host_at(FAR, 23.0);
    let book = Arc::new(QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules()).unwrap());
    let hunt = (book.file.quests.iter())
        .find(|q| q.steps.iter().any(|s| s.targets.iter().any(|t| t == "cliff_bandit_cutthroat") && s.place.is_none()))
        .expect("a hunt for cutthroats");
    let step = hunt.steps.iter().position(|s| s.targets.iter().any(|t| t == "cliff_bandit_cutthroat")).unwrap();
    let mut places = (*ruin()).clone();
    places[0].id = hunt.steps[step].near.clone().unwrap_or("ruin".into());
    h.set_quests(book.clone());
    h.set_held_places(Arc::new(places));
    stay(&mut h, me, FAR, 2);
    assert_eq!(home(&h).0, Some(1));
    let active = solvane_rules::quests::Active { step, ..Default::default() };
    h.players.get_mut(&me).unwrap().kit.quests.active.insert(hunt.id.clone(), active);
    stay(&mut h, me, FAR, 2);
    assert_eq!(home(&h).0, Some(0), "they wait for whoever hunts them");
    h.players.get_mut(&me).unwrap().kit.quests.active.clear();
    stay(&mut h, me, FAR, 2);
    assert_eq!(home(&h).0, Some(1));
}

#[test]
fn a_guest_and_a_world_put_back_find_the_same_people() {
    let (mut h, me) = host_at(FAR, 23.0);
    stay(&mut h, me, FAR, 2);
    assert_eq!(home(&h).0, Some(1));
    let mut net = Publisher::new();
    let snap = net.snapshot(&h, 0.0);
    let mut guest = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
    guest.set_held_places(ruin());
    assert_eq!(home(&guest).0, Some(1));
    // Morning comes, and the guest hears of it.
    set_time(&mut h, 12.0);
    stay(&mut h, me, FAR, 2);
    guest.apply_tick(&net.tick(&h, &[], 0.0), me).unwrap();
    assert_eq!(home(&guest).0, Some(0));
    assert!(guest.held_places().next().unwrap().2, "and that they live");

    // Saved by night and put back into a world that began by day.
    set_time(&mut h, 23.0);
    let saved = h.world_save(WorldSave::new("w", "test", 0), h.clock_s(), 1, "test");
    let saved = WorldSave::from_json(&saved.to_json(), "test").unwrap();
    let (mut again, you) = host_at(NEAR, 12.0);
    stay(&mut again, you, FAR, 2);
    again.restore_world(&saved);
    again.set_hour(23.0);
    stay(&mut again, you, NEAR, 2);
    assert_eq!(home(&again), (Some(1), vec!["dead"]));
}

#[test]
fn a_group_with_two_homes_moves_only_while_nobody_is_near_either() {
    let (mut h, me) = host_at(NEAR, 12.0);
    let mut places = (*ruin()).clone();
    places[0].stays_days = Some(3);
    places[0].who[1].active = vec!["always".into()];
    places[0].who[1].stands = vec![[0.0, 1300.0]];
    h.set_held_places(Arc::new(places.clone()));
    let day = |h: &mut Host, day| h.set_clock(rules().world.world_s_at(day, 12.0));
    let on = |day| places[0].holder(crate::life_camps::SEED, day, 12.0, Default::default());
    let moves = (3..9).find(|d| on(*d) != on(d - 1)).unwrap();
    assert!(on(moves) == on(moves + 2) && on(moves) != on(moves + 3), "it stays for three days");
    day(&mut h, moves - 1);
    stay(&mut h, me, [900.0, 0.0, 600.0], 2);
    assert_eq!(home(&h).0, on(moves - 1));
    day(&mut h, moves);
    // Far from the one home, but beside the other.
    stay(&mut h, me, [0.0, 0.0, 1200.0], 2);
    assert_eq!(home(&h).0, on(moves - 1));
    stay(&mut h, me, [900.0, 0.0, 600.0], 2);
    assert_eq!(home(&h).0, on(moves));
}
