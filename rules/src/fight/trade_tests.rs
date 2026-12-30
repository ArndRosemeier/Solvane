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
    assert!(f.stat(mate, Stat::DamageTakenPct) < -0.4);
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
