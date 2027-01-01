//! The strong powers ten classes have for a tight spot, each through the cast a player makes.
use super::world_only_tests::{mob, player, world};
use super::*;
use crate::test_rules as rules;

/// A player of `class` in a fight with two beasts of the same level, close by.
fn against_two(class: &str) -> (Fight<'static>, UnitId, UnitId, UnitId) {
    let mut f = world();
    let me = f.add_unit(player(class, 30), Side::Players, 0.);
    let near = f.add_unit(mob("beast", 30), Side::Mobs, 1.5);
    let far = f.add_unit(mob("beast", 30), Side::Mobs, 3.);
    f.set_controlled(me, true);
    for foe in [near, far] {
        f.aggro(foe, me);
    }
    (f, me, near, far)
}

#[test]
fn nobody_falls_in_a_last_stand() {
    let (mut f, me, near, _) = against_two("warrior");
    f.use_ability(me, "last_stand", None).unwrap();
    for _ in 0..3 {
        f.harm_from(Some(near), me, 2. * f.max_hp(me), Cause::Swing);
        assert_eq!(f.unit(me).hp(), 1.);
    }
    f.set_time(f.time() + 15.1);
    f.tick_statuses(me);
    f.harm_from(Some(near), me, 2., Cause::Swing);
    assert!(!f.unit(me).alive());
}

#[test]
fn only_the_one_called_out_can_hurt_the_duellist() {
    let (mut f, me, near, far) = against_two("paladin");
    f.use_ability(me, "sworn_duel", Some(near)).unwrap();
    assert!(f.has_tag(me, DUEL) && f.has_tag(near, DUEL_FOE));
    assert!(f.duel_keeps_out(me, far) && !f.duel_keeps_out(me, near));
    // The oath ends with the one who was called out.
    f.harm_from(Some(me), near, 2. * f.max_hp(near), Cause::Swing);
    assert!(!f.duel_keeps_out(me, far));
    assert!(!f.has_tag(me, DUEL));
}

#[test]
fn a_turned_enemy_fights_its_friend() {
    let (mut f, me, near, far) = against_two("enchanter");
    f.use_ability(me, "turncoat", Some(near)).unwrap();
    while f.unit(me).casting() {
        f.step();
    }
    assert!(f.has_cc(near, Cc::Turn));
    for _ in 0..100 {
        f.step();
    }
    assert_eq!((f.unit(near).target(), f.unit(far).target()), (Some(far), Some(near)));
    assert!(f.unit(near).hp() < f.max_hp(near) && f.unit(far).hp() < f.max_hp(far));
    f.set_time(f.time() + 15.);
    f.tick_statuses(near);
    for _ in 0..20 {
        f.step();
    }
    assert_eq!((f.unit(near).target(), f.unit(far).target()), (Some(me), Some(me)));
    // Alone there is nobody to turn on, and a boss keeps its head.
    f.harm(far, 2. * f.max_hp(far), Cause::Swing);
    f.units[me].ready_at.clear();
    assert!(f.use_ability(me, "turncoat", Some(near)).is_err());
    let boss = rules().mob_sheet("beast", Rank::Boss, 30, "normal").unwrap();
    let turn = &rules().classes["enchanter"].abilities.iter().find(|a| a.id == "turncoat").unwrap().effects.statuses[0];
    assert!(boss.immune_to(turn) && !f.unit(near).sheet().immune_to(turn));
}

#[test]
fn a_trap_springs_once_on_the_first_to_step_in() {
    let mut f = world();
    let me = f.add_unit(player("ranger", 30), Side::Players, 0.);
    f.use_ability(me, "bear_trap", None).unwrap();
    for _ in 0..40 {
        f.step();
    }
    let first = f.add_unit(mob("beast", 30), Side::Mobs, 1.);
    let second = f.add_unit(mob("beast", 30), Side::Mobs, 2.);
    for foe in [first, second] {
        f.set_controlled(foe, true);
        f.aggro(foe, me);
    }
    for _ in 0..10 {
        f.step();
    }
    assert!(f.has_cc(first, Cc::Root) && !f.has_cc(second, Cc::Root));
    assert!(f.unit(first).hp() < f.max_hp(first));
    assert!(f.ground.is_empty());
}

/// An hour's rest is no gamble, but what is immune stays immune.
#[test]
fn a_certain_power_is_never_resisted() {
    for seed in 0..20 {
        let mut f = Fight::new(rules(), seed, 0.05);
        f.set_space(Line);
        let me = f.add_unit(player("monk", 30), Side::Players, 0.);
        let foe = f.add_unit(mob("beast", 38), Side::Mobs, 1.);
        f.use_ability(me, "pressure_point", Some(foe)).unwrap();
        assert!(f.has_cc(foe, Cc::Mez), "{seed}");
    }
    // Every one of them comes free, rests long and reaches its class at 12.
    for (class, id) in [
        ("warrior", "last_stand"), ("rogue", "sand_in_the_eyes"), ("monk", "pressure_point"),
        ("ranger", "bear_trap"), ("paladin", "sworn_duel"), ("shadowknight", "dread_gaze"),
        ("cleric", "pillar_of_judgement"), ("bard", "showstopper"), ("enchanter", "turncoat"),
        ("wizard", "time_stop"),
    ] {
        let sheet = player(class, 12);
        let a = sheet.abilities.iter().find(|a| a.id == id).unwrap();
        assert!(a.cooldown >= 600. && a.costs.is_empty(), "{id}");
        assert!(player(class, 11).abilities.iter().all(|a| a.id != id));
    }
}
