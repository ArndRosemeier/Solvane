//! The fight in the game's 3D world: a space with distance and sight,
//! units in and out of combat one by one, a player the fight never steers,
//! and the event stream. (The simulator's line is pinned in pins.rs.)

use solvane_rules::data::{Rank, Rarity};
use solvane_rules::fight::{Cause, FightEvent, Pos, Space};
use solvane_rules::{Fight, GearSpec, Refused, Rules, Side};

use solvane_rules::test_rules as rules;

/// Flat ground with a wall along x = 50 that blocks sight.
struct Flat;

impl Space for Flat {
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }
    fn sees(&self, a: Pos, b: Pos) -> bool {
        (a[0] < 50.0) == (b[0] < 50.0)
    }
}

fn setup(r: &Rules) -> (Fight<'_>, usize, usize, usize) {
    let gear = GearSpec {
        ilvl: 5,
        rarity: Rarity::Uncommon,
    };
    let p = r
        .player_sheet("warrior", "human", 5, gear, "normal")
        .unwrap();
    let m = r.mob_sheet("gnoll", Rank::Standard, 4, "normal").unwrap();
    let mut f = Fight::new(r, 7, r.combat.tick);
    f.set_space(Flat);
    f.enable_events();
    let me = f.add_unit_at(p, Side::Players, [0.0, 0.0, 0.0]);
    f.set_controlled(me, true);
    let a = f.add_unit_at(m.clone(), Side::Mobs, [6.0, 0.0, 8.0]);
    let b = f.add_unit_at(m, Side::Mobs, [60.0, 0.0, 0.0]);
    (f, me, a, b)
}

#[test]
fn mobs_wait_until_they_notice_someone() {
    let r = rules();
    let (mut f, me, a, b) = setup(&r);
    for _ in 0..40 {
        f.step();
    }
    assert_eq!(f.unit(a).pos(), [6.0, 0.0, 8.0], "an idle mob stays put");
    assert!(!f.engaged());
    // Noticed: it chases diagonally (both x and z close in) to its reach.
    f.aggro(a, me);
    for _ in 0..40 {
        f.step();
    }
    let d = f.distance(me, a);
    assert!(d < 3.0, "the mob closed in, {d} m left");
    let p = f.unit(a).pos();
    assert!(
        (p[2] / p[0] - 8.0 / 6.0).abs() < 0.05,
        "it ran straight at the player: {p:?}"
    );
    assert!(!f.unit(b).engaged(), "the far mob did not join");
    assert_eq!(f.unit(b).pos(), [60.0, 0.0, 0.0]);
    // The fight never moved the player it does not steer.
    assert_eq!(f.unit(me).pos(), [0.0, 0.0, 0.0]);
    let ev = f.take_events();
    assert!(
        ev.contains(&FightEvent::Engaged { unit: me })
            && ev.contains(&FightEvent::Engaged { unit: a })
    );
    for _ in 0..200 {
        f.step();
    }
    let ev: Vec<_> = ev.into_iter().chain(f.take_events()).collect();
    assert!(ev
        .iter()
        .any(|e| matches!(e, FightEvent::Swing { unit, target } if *unit == a && *target == me)));
    assert!(ev
        .iter()
        .any(|e| matches!(e, FightEvent::Hit { user, target, .. } if *user == a && *target == me)));
}

#[test]
fn entering_combat_enables_swings_without_pulling_a_bystander() {
    let r = rules();
    let (mut f, me, a, b) = setup(&r);
    f.set_pos(a, [1., 0., 0.]);
    f.set_pos(b, [1., 0., 1.]);
    f.set_target(me, b);
    f.aggro(a, me);
    assert!(f.unit(me).auto_attacking());
    f.step();
    assert!(!f.unit(b).engaged());
    assert_eq!(f.unit(me).metrics.swings, 0);
    f.set_target(me, a);
    f.step();
    assert_eq!(f.unit(me).metrics.swings, 1);
    f.set_auto_attack(me, false);
    f.aggro(b, me);
    assert!(!f.unit(me).auto_attacking());
    f.disengage(me);
    f.aggro(a, me);
    assert!(f.unit(me).auto_attacking());
    f.disengage(me);
    assert!(!f.unit(me).auto_attacking());
}

#[test]
fn the_player_swings_only_with_auto_attack_and_a_kill_ends_the_fight() {
    let r = rules();
    let (mut f, me, a, _) = setup(&r);
    f.set_pos(a, [1.5, 0.0, 0.0]);
    f.set_target(me, a);
    f.aggro(a, me);
    assert!(f.unit(me).auto_attacking());
    f.set_auto_attack(me, false);
    f.aggro(a, me);
    for _ in 0..40 {
        f.step();
    }
    assert_eq!(
        f.unit(me).metrics.swings,
        0,
        "no swings with auto-attack off"
    );
    f.set_auto_attack(me, true);
    let mut t = 0;
    while f.unit(a).alive() && t < 2000 {
        f.step();
        t += 1;
    }
    assert!(!f.unit(a).alive(), "a Lv 5 warrior kills a Lv 4 gnoll");
    let ev = f.take_events();
    let died = ev
        .iter()
        .position(|e| {
            *e == FightEvent::Died {
                unit: a,
                killer: me,
            }
        })
        .expect("a death event");
    assert!(
        matches!(ev[died - 1], FightEvent::Hit { target, .. } if target == a),
        "the killing blow comes first"
    );
    assert_eq!(
        f.calm(),
        vec![me],
        "with its only foe dead the player leaves combat"
    );
    assert!(!f.unit(me).engaged());
}

#[test]
fn abilities_need_sight_and_a_hostile_one_pulls() {
    let r = rules();
    let (mut f, me, a, b) = setup(&r);
    let strike = f
        .unit(me)
        .sheet()
        .abilities
        .iter()
        .find(|x| {
            x.target == solvane_rules::data::TargetKind::Enemy
                && x.range == 0.0
                && x.cast == 0.0
                && x.effects.damage.is_some()
        })
        .map(|x| x.id.clone())
        .expect("a warrior has an instant melee strike");
    // Behind the wall: refused for sight, even in reach.
    f.set_pos(me, [49.0, 0.0, 0.0]);
    f.set_pos(b, [50.5, 0.0, 0.0]);
    assert_eq!(f.use_ability(me, &strike, Some(b)), Err(Refused::Sight));
    // In sight and reach: it lands and pulls the mob.
    f.set_pos(me, [0.0, 0.0, 0.0]);
    f.set_pos(a, [1.5, 0.0, 0.0]);
    f.use_ability(me, &strike, Some(a))
        .expect("in reach and sight");
    assert!(
        f.unit(a).engaged() && f.unit(me).engaged(),
        "a hostile ability starts the fight"
    );
    assert_eq!(f.unit(a).target(), Some(me));
    let ev = f.take_events();
    assert!(ev.iter().any(
        |e| matches!(e, FightEvent::Used { unit, ability, .. } if *unit == me && *ability == strike)
    ));
    assert!(ev.iter().any(|e| matches!(e,
        FightEvent::Hit { cause: Cause::Ability(x), .. } | FightEvent::Missed { cause: Cause::Ability(x), .. } if *x == strike)));
    // Leashing clears the encounter but keeps damage even if the strike missed.
    f.harm(a, 10., Cause::Swing);
    let hp = f.unit(a).hp();
    f.reset(a);
    assert!(!f.unit(a).engaged() && !f.unit(a).has_threat());
    assert_eq!(f.unit(a).hp(), hp);
}

#[test]
fn a_second_player_joins_a_fight_by_swinging() {
    let r = rules();
    let (mut f, me, a, _) = setup(&r);
    // The mob is busy with the first player.
    f.aggro(a, me);
    let p = r
        .player_sheet(
            "warrior",
            "human",
            5,
            GearSpec {
                ilvl: 5,
                rarity: Rarity::Uncommon,
            },
            "normal",
        )
        .unwrap();
    let friend = f.add_unit_at(p, Side::Players, [6.0, 0.0, 6.5]);
    f.set_controlled(friend, true);
    f.set_target(friend, a);
    f.set_auto_attack(friend, true);
    let mut swung = false;
    for _ in 0..100 {
        f.step();
        swung |= f
            .take_events()
            .iter()
            .any(|e| matches!(e, FightEvent::Swing { unit, .. } if *unit == friend));
    }
    assert!(
        f.unit(friend).engaged(),
        "swinging put the friend in the fight"
    );
    assert!(swung, "the friend's auto-attack swings");
}

#[test]
fn mobs_of_feuding_teams_fight_each_other_and_others_do_not() {
    let r = rules();
    let m = r
        .mob_sheet("humanoid", Rank::Standard, 10, "normal")
        .unwrap();
    let mut f = Fight::new(&r, 3, r.combat.tick);
    f.set_space(Flat);
    f.enable_events();
    let a = f.add_unit_at(m.clone(), Side::Mobs, [0.0, 0.0, 0.0]);
    let b = f.add_unit_at(m.clone(), Side::Mobs, [5.0, 0.0, 0.0]);
    let c = f.add_unit_at(m, Side::Mobs, [0.0, 0.0, 5.0]);
    f.set_team(a, 1);
    f.set_team(b, 2);
    f.set_team(c, 3);
    // No feud: a pull between two mob teams does nothing.
    f.aggro(a, b);
    assert!(!f.unit(a).engaged() && !f.foes(a, b) && !f.friends(a, b));
    f.set_feud(2, 1, true);
    assert!(f.foes(a, b) && f.foes(b, a) && !f.foes(a, c));
    f.aggro(a, b);
    for _ in 0..400 {
        f.step();
    }
    let ev = f.take_events();
    assert!(ev
        .iter()
        .any(|e| matches!(e, FightEvent::Hit { user, target, .. } if *user == b && *target == a)));
    assert!(ev
        .iter()
        .any(|e| matches!(e, FightEvent::Hit { user, target, .. } if *user == a && *target == b)));
    assert!(
        !ev.iter()
            .any(|e| matches!(e, FightEvent::Hit { target, .. } if *target == c)),
        "the third team stays out"
    );
    assert!(!f.unit(c).engaged());
}
