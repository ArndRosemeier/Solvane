//! Enemies with a trade (`data/mob_trades.json`): what they know of their own
//! side, and that a trade fits any people and any level.
use super::world_only_tests::{mob, player, world};
use super::*;

const BLOW: Ctx = Ctx { spell: false, threat_mult: 1.0, depth: 0, periodic: false, auto: false };

fn tradesman(trade: &str, level: u32) -> Sheet {
    crate::test_rules()
        .trade_sheet("humanoid", Some(trade), Rank::Standard, level, "normal")
        .unwrap()
}

/// A warrior who only stands there, one of `trade` and a plain fighter beside it.
fn pair(trade: &str) -> (Fight<'static>, UnitId, UnitId, UnitId) {
    let mut f = world();
    f.enable_events();
    let me = f.add_unit(player("warrior", 20), Side::Players, 0.);
    f.set_controlled(me, true);
    f.set_unhurt(me, true);
    let one = f.add_unit(tradesman(trade, 20), Side::Mobs, 4.);
    let mate = f.add_unit(mob("humanoid", 20), Side::Mobs, 3.);
    f.aggro(one, me);
    f.aggro(mate, me);
    (f, me, one, mate)
}

/// Whether `who` uses `ability` within `s` seconds, and on whom.
fn uses(f: &mut Fight, who: UnitId, ability: &str, s: f32) -> Option<UnitId> {
    for _ in 0..(s / 0.05) as usize {
        f.step();
        for e in f.take_events() {
            if let FightEvent::Used { unit, ability: a, target, .. } = &e {
                if *unit == who && a.as_str() == ability {
                    return Some(*target);
                }
            }
        }
    }
    None
}

#[test]
fn a_hurt_friend_is_helped_and_an_unhurt_one_is_not() {
    let (mut f, _, healer, mate) = pair("field_healer");
    assert_eq!(uses(&mut f, healer, "bind_wounds", 12.), None);
    f.units[mate].hp *= 0.5;
    let before = f.unit(mate).hp();
    assert_eq!(uses(&mut f, healer, "bind_wounds", 15.), Some(mate));
    assert!(f.unit(mate).hp() > before);
    let (mut f, _, bearer, mate) = pair("shield_bearer");
    f.units[mate].hp *= 0.5;
    assert_eq!(uses(&mut f, bearer, "stand_before", 5.), Some(mate));
    assert!(f.stat(mate, Stat::DamageTakenPct) < -0.3);
}

#[test]
fn a_friends_death_is_seen_by_those_who_are_near() {
    let (mut f, me, one, mate) = pair("brawler");
    assert!(!f.check(one, Some(me), &Condition::Alone) && f.check(one, Some(me), &Condition::NotAlone));
    assert_eq!(uses(&mut f, one, "grudge", 5.), None);
    let far = f.add_unit(tradesman("brawler", 20), Side::Mobs, 200.);
    f.take_damage(me, mate, 1e9, BLOW, 0.0, false);
    let died = Condition::Recent { event: Event::FriendDied, within: 6. };
    assert!(f.check(one, Some(me), &died) && !f.check(far, Some(me), &died) && !f.check(me, Some(one), &died));
    assert!(f.check(one, Some(me), &Condition::Alone));
    assert_eq!(uses(&mut f, one, "grudge", 5.), Some(one));
}

#[test]
fn a_unit_knows_whether_the_alarm_is_up() {
    let (mut f, me, one, mate) = pair("archer");
    assert!(f.check(one, Some(me), &Condition::AlarmDown));
    f.set_alarmed(one, true);
    assert!(f.alarmed(one) && f.check(one, Some(me), &Condition::AlarmUp));
    assert!(!f.alarmed(mate) && f.check(mate, Some(me), &Condition::AlarmDown));
}

#[test]
fn a_trade_fits_any_people_and_any_level() {
    let rules = crate::test_rules();
    for t in &rules.mob_trades.trades {
        for family in ["humanoid", "skeleton", "gnoll"].iter().filter(|f| rules.mobs.families.iter().any(|m| m.id == **f)) {
            let sheet = |level| rules.trade_sheet(family, Some(&t.id), Rank::Standard, level, "normal").unwrap();
            let plain = rules.mob_sheet(family, Rank::Standard, 30, "normal").unwrap();
            assert_eq!(sheet(30).abilities.len(), t.abilities.len(), "{}", t.id);
            assert_eq!(sheet(30).resist, plain.resist);
            assert!(sheet(1).abilities.len() < t.abilities.len() && !sheet(1).abilities.is_empty(), "{}", t.id);
        }
    }
}

/// A trade is no plain fighter with more health, and most of what it does can be answered at once.
#[test]
fn a_trade_is_its_abilities_not_its_health() {
    use crate::mob_trades::Answer;
    for t in &crate::test_rules().mob_trades.trades {
        assert!((0.75..=1.15).contains(&t.hp), "{}", t.id);
        assert!(t.answers.values().any(|a| *a != Answer::WaitItOut), "{}", t.id);
    }
}

/// One of `trade` against a warrior at 3 m who does nothing, with every other
/// ability of its kit out of the way.
fn alone_with(trade: &str, only: &[&str]) -> (Fight<'static>, UnitId, UnitId) {
    let mut f = world();
    f.enable_events();
    let me = f.add_unit(player("warrior", 20), Side::Players, 0.);
    f.set_controlled(me, true);
    f.set_unhurt(me, true);
    let mut sheet = tradesman(trade, 20);
    sheet.rotation.retain(|s| only.contains(&s.ability.as_str()));
    let one = f.add_unit(sheet, Side::Mobs, 3.);
    f.aggro(one, me);
    (f, me, one)
}

#[test]
fn oil_burns_for_whoever_lights_it() {
    let (mut f, me, one) = alone_with("firebrand", &["oil_flask"]);
    assert_eq!(uses(&mut f, one, "oil_flask", 4.), Some(me));
    assert_eq!((f.ground()[0].fx.kind.as_str(), f.ground()[0].at), ("oil", f.unit(me).pos()));
    for _ in 0..30 {
        f.step();
    }
    assert!(f.has_tag(me, "snare") && f.bad_ground(me).is_some() && f.bad_ground(one).is_none());
    // The thrower's spark: it burns the player, after a moment.
    f.kindle(one, f.units[me].pos, 0., DamageType::Fire);
    assert_eq!((f.ground().len(), f.ground()[0].fx.kind.as_str(), f.ground()[0].by), (1, "fire", one));
    // The player's: their foe stands in it, too.
    let oil = f.units[one].sheet.abilities.iter().find(|a| a.id == "oil_flask").unwrap().clone();
    f.lay_ground(one, me, oil.effects.ground.as_ref().unwrap());
    f.kindle(me, f.units[me].pos, 0., DamageType::Cold);
    assert_eq!(f.ground()[1].fx.kind, "oil", "cold lights nothing");
    f.units[one].pos = f.units[me].pos;
    f.kindle(me, f.units[me].pos, 0., DamageType::Fire);
    assert!(f.bad_ground(one).is_some_and(|p| p.by == me));
    let before = f.unit(one).hp();
    for _ in 0..60 {
        f.step();
    }
    assert!(f.unit(one).hp() < before);
}

#[test]
fn ground_waits_for_one_to_step_out_and_ends_with_its_owner() {
    let (mut f, me, one) = alone_with("firebrand", &["fire_bottle"]);
    f.set_unhurt(me, false);
    f.units[one].swings = Swings::Off;
    assert_eq!(uses(&mut f, one, "fire_bottle", 4.), Some(me));
    let hp = f.unit(me).hp();
    for _ in 0..20 {
        f.step();
    }
    assert!(f.unit(me).hp() >= hp, "one second is time to step out");
    for _ in 0..40 {
        f.step();
    }
    assert!(f.unit(me).hp() < hp);
    f.take_damage(me, one, 1e9, BLOW, 0.0, false);
    f.step();
    assert!(f.ground().is_empty());
}

#[test]
fn turning_round_in_time_spoils_the_knife_and_the_evil_eye() {
    // The mob stands along +X of the player: 90 degrees looks at it.
    for (trade, ability, bad, good) in [("cutpurse", "knife_in_the_back", 270., 90.), ("hexer", "evil_eye", 90., 270.)] {
        let (mut f, me, one) = alone_with(trade, &[ability]);
        f.set_yaw(me, Some(good));
        assert_eq!(uses(&mut f, one, ability, 6.), None, "{ability} needs its opening");
        f.set_yaw(me, Some(bad));
        assert_eq!(uses(&mut f, one, ability, 6.), Some(me), "{ability}");
        f.units[one].ready_at.clear();
        while f.unit(one).cast_bar(f.time()).is_none() {
            f.step();
        }
        f.take_events();
        f.set_yaw(me, Some(good));
        assert_eq!(uses(&mut f, one, ability, 6.), None, "{ability} was turned from");
        assert!(f.units[one].cooldown_left(ability, f.t) > 0., "and it is spent");
    }
}

#[test]
fn the_fallen_get_up_once() {
    let (mut f, me, one, mate) = pair("grave_caller");
    assert_eq!(uses(&mut f, one, "call_the_fallen", 6.), None, "nobody has fallen");
    f.take_damage(me, mate, 1e9, BLOW, 0.0, false);
    assert_eq!(uses(&mut f, one, "call_the_fallen", 12.), Some(one));
    assert!(f.unit(mate).alive() && f.raised(mate) && f.unit(mate).target() == Some(me));
    assert!(f.unit(mate).hp() < 0.6 * f.max_hp(mate));
    f.take_damage(me, mate, 1e9, BLOW, 0.0, false);
    assert!(f.raised(mate), "its death pays nothing");
    assert_eq!(uses(&mut f, one, "call_the_fallen", 25.), None, "only once");
    f.revive(mate, 1.);
    assert!(!f.raised(mate), "a new life");
}

#[test]
fn what_a_source_spreads_hurts_whoever_stands_in_it() {
    let rules = crate::test_rules();
    let mut f = world();
    f.enable_events();
    let me = f.add_unit(player("warrior", 5), Side::Players, 0.);
    f.set_controlled(me, true);
    let knot = f.add_unit(rules.source_sheet(&rules.mobs.sources.kinds["rot_knot"], 5, "normal").unwrap(), Side::Mobs, 2.);
    let fx = rules.ai.nests.creeps.patch(3.);
    f.spread_ground(knot, &fx, Cause::Status("rot".into()));
    for _ in 0..(20. * rules.ai.nests.creeps.warns_s) as usize - 2 {
        f.step();
    }
    assert_eq!(f.unit(me).hp(), f.max_hp(me), "it warns first");
    let mut lowest = 1f32;
    for _ in 0..80 {
        f.step();
        lowest = lowest.min(f.unit(me).hp() / f.max_hp(me));
    }
    assert!((0.6..0.99).contains(&lowest), "it gnaws: {lowest} {:?}", f.take_events());
}
