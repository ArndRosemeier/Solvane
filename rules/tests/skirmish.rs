//! Fights against groups (`solvane_rules::skirmish`), and the people who play
//! them. The balance of the classes is measured with `combat-sim`, not here.

use solvane_rules::data::{Rank, Rarity};
use solvane_rules::fight::person::{Focus, Hands};
use solvane_rules::test_rules as rules;
use solvane_rules::{skirmish, Foe, FoeKind, GearSpec, Hero, Outcome, Simulation, Skirmish, SkirmishResult};

fn foe(trade: Option<&str>, after_s: f32) -> Foe {
    let kind = FoeKind::Family { family: "humanoid".into(), trade: trade.map(Into::into), rank: Rank::Standard };
    Foe { kind, level: 8, after_s }
}

fn hero(class: &str) -> Hero {
    Hero {
        class: class.into(),
        race: "human".into(),
        level: 8,
        gear: GearSpec { ilvl: 8, rarity: Rarity::Uncommon },
        aspects: vec![],
        mastery: None,
        augments: Default::default(),
    }
}

/// `class` against `foes` in a room of 40 m, played without a slip.
fn against(class: &str, foes: Vec<Foe>) -> Skirmish {
    Skirmish {
        party: vec![hero(class)],
        foes,
        difficulty: "normal".into(),
        hands: Hands::PERFECT,
        focus: Focus::Weakest,
        runs_below: None,
        gap_m: 14.0,
        room_m: Some(40.0),
        seed: 5,
        log: false,
    }
}

fn fight(s: &Skirmish) -> SkirmishResult {
    skirmish(rules(), s).unwrap()
}

/// Average health left of `n` fights; the lost ones count as none.
fn health(s: &Skirmish, n: u64) -> f32 {
    (0..n).map(|seed| fight(&Skirmish { seed, ..s.clone() }).health()).sum::<f32>() / n as f32
}

#[test]
fn the_same_seed_fights_the_same_fight() {
    let spec = Skirmish { log: true, ..against("cleric", vec![foe(None, 0.), foe(None, 0.)]) };
    let (a, b) = (fight(&spec), fight(&spec));
    assert!(a.log.len() > 20 && a.log == b.log);
    assert_ne!(a.log, fight(&Skirmish { seed: 6, ..spec }).log);
}

#[test]
fn a_second_enemy_costs_more_and_less_when_it_comes_later() {
    // A class that cannot root or sleep the second one.
    let one = health(&against("rogue", vec![foe(None, 0.)]), 6);
    let both = health(&against("rogue", vec![foe(None, 0.), foe(None, 0.)]), 6);
    assert!(one > both + 0.05, "alone {one}, two at once {both}");
    let r = fight(&against("warrior", vec![foe(None, 0.), foe(None, 90.)]));
    assert!(r.won() && r.killed == 2 && r.seconds > 90., "{r:?}");
}

#[test]
#[ignore = "slow: plays several whole fights, near 100 ms"]
fn a_friend_makes_it_easier() {
    let foes = vec![foe(None, 0.), foe(None, 0.), foe(None, 0.)];
    let alone = against("paladin", foes);
    let two = Skirmish { party: vec![hero("paladin"), hero("cleric")], ..alone.clone() };
    assert!(health(&two, 3) > health(&alone, 3));
}

#[test]
fn whoever_runs_from_one_enemy_can_get_away() {
    let gets_away = |class: &str| {
        (0..6).filter(|&seed| {
            let s = Skirmish { runs_below: Some(1.0), seed, ..against(class, vec![foe(None, 0.)]) };
            let r = fight(&s);
            r.outcome == Outcome::Escaped && r.party[0].ran_m > 60.
        }).count()
    };
    // Who runs at the first scratch has health to spare.
    assert!(gets_away("cleric") > 0);
}

#[test]
fn a_group_nobody_can_fight_is_refused() {
    for bad in [against("cleric", vec![]), against("cleric", vec![foe(None, -1.)]), against("cleric", vec![foe(Some("juggler"), 0.)])] {
        assert!(skirmish(rules(), &bad).is_err());
    }
    let short = Skirmish { room_m: Some(5.0), ..against("cleric", vec![foe(None, 0.)]) };
    assert!(skirmish(rules(), &short).is_err());
}

#[test]
fn the_simulation_file_names_the_player_its_check_uses() {
    let sim = Simulation::load(solvane_base::repo::data()).unwrap();
    assert!(sim.hands(&sim.check.hands).unwrap().reaction_s > sim.hands("perfect").unwrap().reaction_s);
    assert!(sim.hands("nobody").is_err() && (0.5..=1.0).contains(&sim.check.wins));
}
