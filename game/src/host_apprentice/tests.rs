use super::*;
use crate::{
    encounters::EncountersFile,
    host::{Event, FightEvent, Kit, OpenGround, Publisher},
    intent::{Intent, PlayerId},
};
use solvane_areas::dungeon::Warren;
use solvane_rules::quests::QuestBook;
use std::sync::Arc;

fn room() -> (Host, UnitId) {
    let dir = solvane_base::repo::data().join("dungeons");
    let site = Warren::load(&dir, "underways").unwrap();
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Veridia", vec![]);
    h.install_underways(&site).unwrap();
    let enc = EncountersFile::load(&dir.join("../encounters.json")).unwrap();
    let camp = enc
        .sources("underways")
        .into_iter()
        .find(|c| c.id == ID)
        .unwrap();
    h.spawn_camps(vec![camp], |_, _, y| Ok(y.unwrap())).unwrap();
    let unit = h.mobs().next().unwrap().unit;
    (h, unit)
}

fn step(h: &mut Host) {
    h.tick();
    crate::standalone::move_mobs(h, 1. / TICK_HZ, &|_, _| -22.);
}

fn fighter(h: &mut Host, at: Pos) -> PlayerId {
    h.join_as("Ava", Kit::new("warrior", "goblin", 4), at, 0.)
        .unwrap()
}

#[test]
fn the_host_locks_the_warning_before_any_hit_and_late_guests_see_it() {
    let (mut h, id) = room();
    let [x, y, z] = h.mobs[&id].feet;
    let a = fighter(&mut h, [x + 4., y, z]);
    let b = h.join("Bea", [x + 3., y, z + 0.5], 0.);
    let me = h.players[&a].unit;
    let other = h.players[&b].unit;
    let (hp, bhp) = (h.fight.unit(me).hp(), h.fight.unit(other).hp());
    h.fight.aggro(id, me);
    step(&mut h);
    let warning = h.apprentice_trail().unwrap();
    assert_eq!(warning.start, [x, y, z]);
    assert_eq!(warning.end, [x + RUN_M, y, z]);
    assert_eq!(warning.windup, 0.);
    h.put_player(a, [x + 3., y, z + 2.], 0.);
    for _ in 0..30 {
        step(&mut h);
    }
    let mut publisher = Publisher::new();
    let snap = publisher.snapshot(&h, 0.);
    let mut copy =
        Host::from_snapshot(h.rules, OpenGround, "Veridia", vec![], None, &snap, b).unwrap();
    assert_eq!(h.apprentice_trail(), copy.apprentice_trail());
    let mut hits = 0;
    for _ in 0..85 {
        step(&mut h);
        let tick = publisher.tick(&h, &[], 0.);
        copy.apply_tick(&tick, b).unwrap();
        let trail = h.apprentice_trail();
        assert_eq!(copy.apprentice_trail(), trail);
        if let Some(t) = trail {
            assert_eq!(t.end, warning.end);
            assert!(!t.salted);
            let actual = h.mobs[&id].feet;
            assert!(
                flat::dist(actual, [x + RUN_M * t.travel, y, z]) < 0.005,
                "{actual:?} {t:?}"
            );
            assert_eq!(h.fight.unit(me).hp(), hp);
            if t.travel == 0. {
                assert_eq!(h.fight.unit(other).hp(), bhp);
            }
            // Regeneration can tick in the same step. Count actual hits.
            for e in h.take_events() {
                if let Event::Fight(FightEvent::Hit {
                    user,
                    target,
                    amount,
                    ..
                }) = e.event
                {
                    assert!(t.travel > 0. && t.recovery == 0.);
                    assert_eq!((user, target), (id, other));
                    assert_eq!(amount, h.rules.ai.lunge.impact);
                    hits += 1;
                }
            }
        }
    }
    assert_eq!(hits, 1);
    assert!(copy.apprentice_trail().is_none());
    // Normal melee resumes after recovery.
    assert!(h.fight.unit(me).hp() < hp);
}

#[test]
fn salt_stops_the_rush_and_leaves_a_longer_opening() {
    let (mut h, id) = room();
    let who = fighter(&mut h, SALT);
    step(&mut h);
    let warning = h.apprentice_trail().unwrap();
    assert!(flat::dist(warning.end, SALT) < SALT_RADIUS);
    assert!(flat::dist(warning.start, warning.end) < flat::dist(warning.start, SALT));
    h.put_player(who, [SALT[0] + 3., SALT[1], SALT[2]], 0.);
    for _ in 0..125 {
        step(&mut h);
    }
    let rest = h.apprentice_trail().unwrap();
    assert!(rest.salted && rest.recovery > 0.5 && rest.recovery < 1.);
    assert!(flat::dist(h.mobs[&id].feet, warning.end) < 0.01);
    h.fight.lay_dead(id);
    step(&mut h);
    assert!(h.apprentice_trail().is_none());
}

#[test]
#[ignore = "slow: solo fight with a level four quest kit and real reward hand-in"]
fn a_level_four_warrior_can_dodge_then_finish_the_hunt() {
    let (mut h, id) = room();
    let book = QuestBook::load(
        solvane_base::repo::data().join("world/veridia/quests.json"),
        h.rules,
    )
    .unwrap();
    h.set_quests(Arc::new(book));
    let tiz = [-1497., 8.4, 3469.];
    h.set_quest_person("tiz_flux", tiz);
    let who = fighter(&mut h, tiz);
    h.apply_intent(who, Intent::converse("tiz_flux", Some("snail".into())));
    h.apply_intent(who, Intent::AcceptQuest(ID.into()));
    assert!(h.players[&who].kit.quests.active.contains_key(ID));
    let me = h.players[&who].unit;
    let [x, y, z] = h.mobs[&id].feet;
    h.put_player(who, [x + 4., y, z], 0.);
    h.apply_intent(who, Intent::Target(Some(id as u32)));
    h.apply_intent(who, Intent::AutoAttack(true));
    let mut dodged = false;
    for _ in 0..2400 {
        step(&mut h);
        if !h.fight.unit(id).alive() || !h.fight.unit(me).alive() {
            break;
        }
        let feet = h.players[&who].feet;
        let snail = h.mobs[&id].feet;
        let aim = if let Some(t) = h.apprentice_trail().filter(|t| t.travel < 1.) {
            if t.windup < 0.25 {
                continue;
            }
            dodged = true;
            let d = (xz(t.end) - xz(t.start)).normalize();
            xz(snail) + Vec2::new(-d.y, d.x) * 1.95
        } else {
            xz(snail)
        };
        let delta = (aim - xz(feet)).clamp_length_max(3. / TICK_HZ);
        if flat::dist(feet, snail) > 1.65 || h.apprentice_trail().is_some_and(|t| t.travel < 1.) {
            h.put_player(
                who,
                [feet[0] + delta.x, y, feet[2] + delta.y],
                flat::yaw_to(feet, snail),
            );
        }
        if !h.fight.unit(me).casting() {
            if let Some(a) = h.fight.suggested_ability(me).map(str::to_owned) {
                h.apply_intent(who, Intent::UseAbility(a));
            }
        }
    }
    eprintln!(
        "after {:.1}s warrior {} snail {}",
        h.time_s(),
        h.fight.unit(me).hp(),
        h.fight.unit(id).hp()
    );
    assert!(dodged && h.fight.unit(me).alive() && !h.fight.unit(id).alive());
    h.put_player(who, tiz, 0.);
    h.apply_intent(
        who,
        Intent::Converse {
            person: "tiz_flux".into(),
            keyword: None,
            choices: vec![(ID.into(), 0)],
        },
    );
    assert!(h.players[&who].kit.quests.done.contains(ID));
}

#[test]
fn the_hunt_cannot_be_dragged_onto_the_cheese_route() {
    let (mut h, id) = room();
    let [x, y, z] = h.mobs[&id].feet;
    let who = fighter(&mut h, [x + 5., y, z]);
    step(&mut h);
    h.put_player(who, [x + 17., y, z - 6.], 0.);
    let mut returned = false;
    for _ in 0..400 {
        step(&mut h);
        let m = &h.mobs[&id];
        assert!(flat::dist(m.feet, m.home) < 13.);
        returned |= m.returning;
        if returned && !m.returning {
            assert!(flat::dist(m.feet, m.home) < 1.1);
            return;
        }
    }
    panic!("snail failed to return from the dry bend");
}
