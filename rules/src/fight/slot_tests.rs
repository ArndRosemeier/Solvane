//! What a unit keeps through death, a new sheet and a passage, and what a
//! slot leaves behind when another unit takes it.
use super::*;

use crate::test_rules as rules;

fn player(class: &str, level: u32) -> Sheet {
    let gear = crate::GearSpec {
        ilvl: level,
        rarity: Rarity::Uncommon,
    };
    rules()
        .player_sheet(class, "human", level, gear, "normal")
        .unwrap()
}

fn wolf(level: u32) -> Sheet {
    rules()
        .mob_sheet("beast", Rank::Standard, level, "normal")
        .unwrap()
}

fn world() -> Fight<'static> {
    let mut f = Fight::new(rules(), 11, 0.05);
    f.set_space(Line);
    f.enable_events();
    f
}

/// A status the test makes: `seconds` long, `None` a toggle.
fn status(id: &str, seconds: Option<f32>, mods: Vec<StatMod>) -> StatusDef {
    StatusDef {
        id: id.into(),
        duration: seconds.unwrap_or(0.0),
        cc: None,
        on: Who::Caster,
        toggle: seconds.is_none(),
        tags: vec![],
        mods,
        periodic: None,
        absorb: None,
        upkeep: None,
        procs: vec![],
        group: None,
        max_stacks: 1,
        break_chance_on_hit: 0.0,
        charm_break_mult: 1.0,
        resist: None,
        unresistable: true,
        form: None,
        pastime: None,
    }
}

fn hardy() -> StatusDef {
    let mods = vec![StatMod {
        stat: Stat::MaxHpPct,
        value: 0.5,
        per_level: 0.0,
    }];
    status("hardy", None, mods)
}

const CTX: Ctx = Ctx {
    spell: true,
    threat_mult: 1.0,
    depth: 0,
    periodic: false,
    auto: false,
};

#[test]
fn what_a_unit_wears_works_again_after_a_revival() {
    let mut f = world();
    let mut sheet = player("warrior", 10);
    let bare = sheet.max_hp;
    sheet.passives = vec![hardy()];
    let p = f.add_unit(sheet, Side::Players, 0.);
    assert_eq!(f.max_hp(p), bare * 1.5);
    f.harm(p, 1.0e9, Cause::Swing);
    assert!(!f.unit(p).alive());
    f.revive(p, 1.0);
    assert_eq!(f.max_hp(p), bare * 1.5, "its passives came back with it");
    assert_eq!(f.unit(p).hp(), bare * 1.5);
}

#[test]
fn a_new_sheet_takes_hold_during_a_covered_journey() {
    let mut f = world();
    let mut sheet = player("warrior", 10);
    let p = f.add_unit(sheet.clone(), Side::Players, 0.);
    f.set_journey(p, Some([0.0; 3]));
    let bare = f.max_hp(p);
    sheet.passives.push(hardy());
    f.set_sheet(p, sheet);
    assert!(f.max_hp(p) > bare * 1.4);
}

#[test]
fn a_charmer_can_gain_a_level_while_the_charm_holds() {
    let mut f = world();
    let ench = f.add_unit(player("enchanter", 30), Side::Players, 0.);
    // The wolf crosses the permanent Charm threshold on level-up. Only a fresh cast would be permanent.
    let pet = f.add_unit(wolf(27), Side::Mobs, 5.);
    super::world_only_tests::cast_until(&mut f, ench, "dire_charm", Some(pet), |f| {
        f.unit(pet).charmed()
    });
    let time = f.charm_remaining(pet);
    assert_eq!(time, Some(rules().combat.cc.control_at(-3).charm_seconds));
    assert!(time.unwrap().is_finite());
    let hp = f.max_hp(pet);
    f.set_sheet(ench, player("enchanter", 31));
    assert_eq!(f.pet_of(ench), Some(pet));
    assert_eq!(f.max_hp(pet), hp, "a charmed mob keeps its own sheet");
    assert_eq!(f.charm_remaining(pet), time, "a level-up never rewrites the bond");
}

/// A summon is the stronger pet. A mob charmed for good is kept for what it can do (Arnd, 2026-12-29).
#[test]
fn a_mob_charmed_for_good_hits_less_hard_than_a_summon() {
    let r = rules();
    let share = r.mobs.pet_rules.charmed.permanent_damage;
    for level in [10u32, 20, 30, 60] {
        let thrall = r.pet_sheet("mirror_thrall", level).unwrap();
        let hits = |below: u32| {
            let mut f = world();
            let ench = f.add_unit(player("enchanter", level), Side::Players, 0.);
            let pet = f.add_unit(wolf(level - below), Side::Mobs, 5.);
            assert_eq!(f.charmed_damage(pet), 1., "a wild mob keeps its strength");
            super::world_only_tests::cast_until(&mut f, ench, "dire_charm", Some(pet), |f| {
                f.unit(pet).charmed()
            });
            f.unit(pet).sheet.weapon_dps * f.unit(pet).sheet.power.damage * f.charmed_damage(pet)
        };
        let most = share * r.mobs.curves.pet_dps.at(level as f32 - 4.);
        assert!(hits(4) <= most * 1.001);
        assert!(hits(4) < thrall.weapon_dps * thrall.power.damage, "level {level}");
        assert!(hits(3) >= hits(4), "a charm that can break is not held back");
    }
}

#[test]
fn a_slot_given_to_another_unit_leaves_nothing_of_the_old_one() {
    let mut f = world();
    let p = f.add_unit(player("wizard", 10), Side::Players, 0.);
    f.set_controlled(p, true);
    let m = f.add_unit(wolf(10), Side::Mobs, 5.);
    f.apply_status(m, p, &status("bite", Some(60.0), vec![]), CTX);
    f.set_target(p, m);
    let bolt = f.units[p]
        .sheet
        .abilities
        .iter()
        .find(|a| a.cast > 0.0 && a.target == TargetKind::Enemy)
        .unwrap()
        .id
        .clone();
    f.use_ability(p, &bolt, None).unwrap();
    f.take_events();
    f.park_unit(m);
    f.recycle_unit(m, wolf(40), Side::Mobs, [900., 0., 0.]);
    assert!(f.unit(p).status_ids().iter().all(|s| s != "bite"));
    assert_eq!(f.unit(p).target(), None);
    assert!(!f.unit(p).casting());
    let events = f.take_events();
    assert!(events
        .iter()
        .any(|e| matches!(e, FightEvent::StatusOff { unit, status } if *unit == p && status == "bite")));
}

#[test]
fn a_cast_that_can_no_longer_be_paid_says_so() {
    let mut f = world();
    let p = f.add_unit(player("wizard", 10), Side::Players, 0.);
    f.set_controlled(p, true);
    let m = f.add_unit(wolf(10), Side::Mobs, 5.);
    let bolt = f.units[p]
        .sheet
        .abilities
        .iter()
        .find(|a| a.cast > 0.0 && a.target == TargetKind::Enemy)
        .unwrap()
        .id
        .clone();
    f.use_ability(p, &bolt, Some(m)).unwrap();
    f.set_pool(p, Resource::Mana, 0.0);
    f.t += 60.0;
    f.finish_cast(p);
    assert!(f.take_events().iter().any(|e| matches!(
        e,
        FightEvent::CastStopped { reason: CastStop::OutOfPower, .. }
    )));
}

#[test]
fn a_refreshed_buff_follows_the_new_cast() {
    let mut f = world();
    let p = f.add_unit(player("wizard", 10), Side::Players, 0.);
    let with = |v: f32| {
        let mods = vec![StatMod {
            stat: Stat::AttackPower,
            value: v,
            per_level: 0.0,
        }];
        status("ward", Some(60.0), mods)
    };
    f.give_status(p, &with(10.0));
    f.give_status(p, &with(25.0));
    assert_eq!(f.status_stat(p, Stat::AttackPower), 25.0);
}

#[test]
fn the_dead_do_not_mend_and_a_tick_never_comes_early() {
    let mut f = world();
    let p = f.add_unit(player("warrior", 10), Side::Players, 0.);
    let m = f.add_unit(wolf(10), Side::Mobs, 5.);
    // A sleep, a wound due now that ends it, and one due later.
    let mut sleep = status("sleep", Some(60.0), vec![]);
    sleep.cc = Some(Cc::Mez);
    let wound = |id: &str| {
        let mut s = status(id, Some(60.0), vec![]);
        s.periodic = Some(Periodic::Damage {
            total: Amount {
                flat: 100.0,
                ..Default::default()
            },
            tick: 2.0,
            dtype: DamageType::Fire,
        });
        s
    };
    for s in [sleep, wound("a"), wound("b"), wound("c")] {
        f.apply_status(m, p, &s, CTX);
    }
    let late = f.t + 1.0;
    for s in &mut f.units[p].statuses {
        s.next_tick = if s.def.id == "c" { late } else { f.t };
    }
    f.tick_statuses(p);
    let c = f.units[p].statuses.iter().find(|s| s.def.id == "c").unwrap();
    assert_eq!(c.next_tick, late);
    f.disengage(p);
    f.units[p].hp = 0.01;
    f.step();
    f.step();
    assert!(!f.unit(p).alive());
    assert_eq!(f.unit(p).hp(), 0.0);
}

/// On a guest's copy a resting friend's body still eases into its place for a
/// moment: the rest ends when the host says so, not by that.
#[test]
fn a_copy_keeps_a_friend_resting_while_the_body_eases_in() {
    let mut f = world();
    let p = f.add_unit_at(player("wizard", 10), Side::Players, [0.0; 3]);
    assert!(f.toggle_meditation(p));
    let mut copy = world();
    copy.add_unit_at(player("wizard", 10), Side::Players, [2.0, 0.0, 0.0]);
    copy.apply_mirror(p, &mirror::UnitMirror { pos: [2.0, 0.0, 0.0], ..f.mirror(p) }).unwrap();
    copy.set_pos(p, [0.0; 3]);
    assert!(copy.unit(p).meditating());
    // On the host a walk still ends it.
    f.set_pos(p, [2.0, 0.0, 0.0]);
    assert!(!f.unit(p).meditating());
}

/// A new sheet without the ability being cast ends the cast.
#[test]
fn a_cast_ends_when_the_new_sheet_lacks_its_ability() {
    let mut f = world();
    let p = f.add_unit_at(player("wizard", 10), Side::Players, [0.0; 3]);
    let foe = f.add_unit_at(wolf(10), Side::Mobs, [0.0, 0.0, 10.0]);
    let known = f.unit(p).sheet().abilities.clone();
    let slow = (known.iter())
        .find(|a| f.use_ability(p, &a.id, Some(foe)).is_ok() && f.unit(p).casting())
        .map(|a| a.id.clone())
        .expect("a wizard casts something");
    assert!(f.unit(p).casting());
    let mut same = f.unit(p).sheet().clone();
    f.set_sheet(p, same.clone());
    assert!(f.unit(p).casting(), "a refit that keeps the ability keeps the cast");
    same.abilities.retain(|a| a.id != slow);
    f.set_sheet(p, same);
    assert!(!f.unit(p).casting());
}

/// A guest sees a friend far off with a wound from a mob that is not in the
/// guest's copy: it still comes across.
#[test]
fn a_copy_knows_a_status_whose_giver_it_does_not_see() {
    let r = rules();
    let wound = (r.mobs.families.iter())
        .flat_map(|f| f.abilities.iter().flat_map(|a| a.effects.statuses.iter()))
        .find(|s| !s.toggle && s.duration > 0.0)
        .expect("some mob puts a status on");
    let mut copy = world();
    let p = copy.add_unit_at(player("wizard", 10), Side::Players, [0.0; 3]);
    let on = mirror::StatusMirror {
        id: wound.id.clone(),
        source: 40,
        ends: 9.0,
        stacks: 1,
        absorb_left: 0.0,
    };
    let told = mirror::UnitMirror { statuses: vec![on], ..copy.mirror(p) };
    copy.apply_mirror(p, &told).unwrap();
    assert!(copy.mirror(p).statuses.iter().any(|s| s.id == wound.id));
}

/// A mob that leaves a guest's sight lives on at the host's: the wound it left
/// and the target it is stay on the guest's copy.
#[test]
fn a_unit_out_of_a_guests_sight_keeps_its_marks_on_others() {
    let mut copy = world();
    let p = copy.add_unit(player("wizard", 10), Side::Players, 0.);
    let m = copy.add_unit(wolf(10), Side::Mobs, 5.);
    copy.apply_status(m, p, &status("bite", Some(60.0), vec![]), CTX);
    copy.set_target(p, m);
    copy.park_out_of_sight(m);
    assert!(copy.unit(p).status_ids().iter().any(|s| s == "bite"));
    assert_eq!(copy.unit(p).target(), Some(m));
}

/// Two mobs fight, and only one stands in a guest's sight. Whether the other
/// goes out of it or comes into it, the one in sight goes on aiming at it: the
/// host says so once, when the fight begins.
#[test]
fn a_mob_in_sight_keeps_aiming_at_one_that_goes_and_comes() {
    let mut copy = world();
    let here = copy.add_unit(wolf(10), Side::Mobs, 0.);
    let there = copy.add_unit(wolf(10), Side::Mobs, 5.);
    let told = mirror::UnitMirror { engaged: true, target: Some(there), ..copy.mirror(here) };
    copy.apply_mirror(here, &told).unwrap();
    copy.park_out_of_sight(there);
    assert_eq!(copy.unit(here).target(), Some(there), "it went out of sight");
    copy.recycle_unit(there, wolf(10), Side::Mobs, [5.0, 0.0, 0.0]);
    assert_eq!(copy.unit(here).target(), Some(there), "it came into sight");
}
