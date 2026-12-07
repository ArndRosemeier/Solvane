//! Levelling: XP for kills, quests and discoveries, level-ups and debt.

use solvane_rules::data::Rank;
use solvane_rules::{Progress, Rules};
use std::path::PathBuf;

fn rules() -> Rules {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    Rules::load(data).expect("data/ loads")
}

/// A white-con Standard kill is worth one "kill" of the curve, so a level
/// takes `kills_per_level` of them. Watched red: con XP taken from the mob's
/// side of the delta.
#[test]
fn a_level_takes_its_kills() {
    let r = rules();
    for level in [1, 10, 16, 40] {
        let kill = r.kill_xp(level, Rank::Standard, level);
        let kills = r.xp_to_next(level) / kill;
        let want = r.progression.kills_per_level.at(level as f32);
        assert!(
            (kills - want).abs() < 0.01,
            "L{level}: {kills} kills, want {want}"
        );
    }
    // Harder mobs pay more, grey ones nothing.
    assert!(r.kill_xp(12, Rank::Standard, 10) > r.kill_xp(10, Rank::Standard, 10));
    assert_eq!(r.kill_xp(2, Rank::Standard, 10), 0.0);
    assert!(r.kill_xp(10, Rank::Veteran, 10) > r.kill_xp(10, Rank::Standard, 10));
}

/// XP carries over into new levels; the cap keeps the bar empty.
#[test]
fn gains_carry_into_new_levels() {
    let r = rules();
    let mut p = Progress::at(10);
    let need = r.xp_to_next(10);
    let g = r.gain_xp(&mut p, need * 0.6);
    assert!(g.levels.is_empty() && (p.xp - need * 0.6).abs() < 0.5);
    let g = r.gain_xp(&mut p, need * 0.6 + r.xp_to_next(11));
    assert_eq!(g.levels, vec![11, 12]);
    assert_eq!(p.level, 12);
    assert!((p.xp - need * 0.2).abs() < 1.0, "carried {}", p.xp);
    let cap = r.progression.level_cap;
    let mut top = Progress::at(cap);
    let g = r.gain_xp(&mut top, 1e6);
    assert!(g.levels.is_empty() && top.xp == 0.0 && top.level == cap);
}

/// A death adds debt (never a lost level); half of later gains pay it.
#[test]
fn death_adds_debt_that_gains_pay_off() {
    let r = rules();
    let mut p = Progress::at(10);
    r.gain_xp(&mut p, 100.0);
    let added = r.die_xp(&mut p);
    let next = r.xp_to_next(10);
    assert!((added - r.death.xp_debt.per_death * next).abs() < 0.5);
    assert_eq!((p.level, p.xp), (10, 100.0));
    let g = r.gain_xp(&mut p, 200.0);
    assert!((g.paid - 200.0 * r.death.xp_debt.absorb).abs() < 0.01);
    assert!((g.earned + g.paid - 200.0).abs() < 0.01);
    for _ in 0..30 {
        r.die_xp(&mut p);
    }
    assert!(p.debt <= r.death.xp_debt.cap * next + 1e-3);
    let off = r.forgive_debt(&mut p, 0.5);
    assert!(off > 0.0 && p.debt > 0.0);
}

/// A party shares group_total, conned from its highest member.
#[test]
fn parties_split_and_con_from_the_top() {
    let r = rules();
    let solo = r.kill_shares(10, Rank::Standard, &[10]).unwrap();
    assert_eq!(solo, vec![r.kill_xp(10, Rank::Standard, 10)]);
    let duo = r.kill_shares(10, Rank::Standard, &[10, 10]).unwrap();
    let total: f32 = duo.iter().sum();
    assert!((total - solo[0] * r.session.xp.group_total[&2]).abs() < 0.01);
    // A level 20 friend makes the level 10 mob grey for both.
    let carried = r.kill_shares(10, Rank::Standard, &[10, 20]).unwrap();
    assert_eq!(carried, vec![0.0, 0.0]);
}

/// Quests and discoveries pay in kill equivalents; new abilities are found by level.
#[test]
fn quests_discoveries_and_unlocks() {
    let r = rules();
    let kill = r.kill_xp(10, Rank::Standard, 10);
    let q = r.quest_xp(10, "normal").unwrap();
    assert!((q / kill - r.quests.rewards.kill_equivalents["normal"]).abs() < 0.01);
    assert!(r.quest_xp(10, "huge").is_err());
    assert!(r.discovery_xp("landmark", 10) > r.discovery_xp("poi", 10));
    assert_eq!(r.discovery_xp("nowhere", 10), 0.0);
    let paladin_12 = r.unlocked_at("paladin", 12);
    assert!(!paladin_12.is_empty(), "the paladin learns something at 12");
    assert!(r.unlocked_at("paladin", 13).is_empty());
}
