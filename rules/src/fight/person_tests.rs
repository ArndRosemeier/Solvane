//! What somebody at the keys does that a rotation does not ([`super::person`]).
use super::person::{Focus, Hands, Person};
use super::world_only_tests::{mob, player, world};
use super::*;

fn trade(id: &str) -> Sheet {
    crate::test_rules().trade_sheet("humanoid", Some(id), Rank::Standard, 8, "normal").unwrap()
}

fn played(class: &str, hands: Hands, foes: [Sheet; 2]) -> (Fight<'static>, UnitId, [UnitId; 2]) {
    let mut f = world();
    f.enable_events();
    let me = f.add_unit(player(class, 8), Side::Players, 0.);
    f.play(me, Person::new(hands, Focus::Weakest, None, None));
    f.engage();
    let foes = foes.map(|s| {
        let o = f.add_unit(s, Side::Mobs, 14.);
        f.aggro(o, me);
        o
    });
    (f, me, foes)
}

/// How many heavy blows a brawler lands and misses in 40 s.
fn heavy_blows(hands: Hands) -> (usize, usize) {
    let (mut f, me, foes) = played("warrior", hands, [trade("brawler"), trade("brawler")]);
    f.set_unhurt(me, true);
    foes.iter().for_each(|&o| f.set_unhurt(o, true));
    let (mut landed, mut missed) = (0, 0);
    for _ in 0..800 {
        f.step();
        for e in f.take_events() {
            match e {
                FightEvent::Used { ability, .. } if ability.as_str() == "mighty_swing" => landed += 1,
                FightEvent::CastStopped { reason: CastStop::OutOfRange, .. } => missed += 1,
                _ => {}
            }
        }
    }
    (landed, missed)
}

#[test]
fn somebody_steps_back_from_a_heavy_blow() {
    let (_, quick) = heavy_blows(Hands::PERFECT);
    let (hit, slow) = heavy_blows(Hands { reaction_s: 1.6, ..Hands::PERFECT });
    assert!(quick > 0, "nobody steps back");
    assert!(slow == 0 && hit > 0, "too late to step back: {hit} landed, {slow} missed");
}

#[test]
fn a_sleeper_is_left_asleep() {
    let (mut f, me, foes) = played("enchanter", Hands::PERFECT, [mob("humanoid", 8), mob("humanoid", 8)]);
    let (mut slept, mut struck) = (0, 0);
    for _ in 0..300 {
        f.step();
        let asleep = foes.map(|o| f.has_cc(o, Cc::Mez));
        for (i, o) in foes.into_iter().enumerate() {
            slept += asleep[i] as u32;
            // Only the last one who is awake keeps a sleeper safe.
            let awake = f.units[foes[1 - i]].alive && !asleep[1 - i];
            struck += (asleep[i] && awake && f.units[me].target == Some(o)) as u32;
        }
    }
    assert!(slept > 60, "asleep for {slept} steps of 300");
    assert_eq!(struck, 0);
}

#[test]
fn somebody_with_a_bow_walks_round_the_room_and_not_into_its_corner() {
    let foes = [mob("humanoid", 8), mob("humanoid", 8)];
    let (mut f, me, _) = played("ranger", Hands::PERFECT, foes);
    let room = [[-10., -15.], [20., 15.]];
    f.play(me, Person::new(Hands::PERFECT, Focus::Weakest, None, Some(room)));
    let (mut cornered, mut walked) = (0, 0.);
    let mut last = f.unit(me).pos();
    for _ in 0..600 {
        f.step();
        // The walls, as a skirmish keeps them.
        let at = super::person::within(room, f.unit(me).pos());
        f.set_pos(me, at);
        walked += solvane_base::flat::dist(at, last);
        last = at;
        let edge = |v: f32, lo: f32, hi: f32| v - lo < 0.5 || hi - v < 0.5;
        cornered += (edge(at[0], room[0][0], room[1][0]) && edge(at[2], room[0][1], room[1][1])) as u32;
    }
    assert!(walked > 30. && cornered < 200, "walked {walked} m, {cornered} of 600 steps in a corner");
}

/// How often a bard sings the crowd to sleep in the first 2 s, with enemies `m` metres off that cannot come.
fn lullabies(m: f32) -> usize {
    let mut f = world();
    f.enable_events();
    let me = f.add_unit(player("bard", 30), Side::Players, 0.);
    f.play(me, Person::new(Hands::PERFECT, Focus::Weakest, None, None));
    f.engage();
    for _ in 0..2 {
        let o = f.add_unit(mob("humanoid", 30), Side::Mobs, m);
        f.aggro(o, me);
        f.set_controlled(o, true);
    }
    let mut sung = 0;
    for _ in 0..40 {
        f.step();
        let used = f.take_events().into_iter().filter(|e| matches!(e, FightEvent::Used { ability, .. } if ability.as_str() == "kelins_lullaby"));
        sung += used.count();
    }
    sung
}

#[test]
fn nobody_sings_a_room_to_sleep_that_is_out_of_reach_or_used_to_it() {
    assert_eq!(lullabies(25.), 0);
    assert!(lullabies(8.) <= 3);
}

#[test]
fn ordinary_hands_break_a_cast_at_its_end() {
    let hands = Hands { reaction_s: 0.7, pause_s: 0.2, wrong_target: 0. };
    let (mut f, me, foes) = played("warrior", hands, [mob("humanoid_caster", 8), mob("humanoid_caster", 8)]);
    f.set_unhurt(me, true);
    foes.iter().for_each(|&o| f.set_unhurt(o, true));
    let mut broken = 0;
    for _ in 0..1200 {
        f.step();
        for e in f.take_events() {
            broken += matches!(e, FightEvent::Interrupted { .. }) as u32;
        }
    }
    assert!(broken > 2, "only {broken} casts broken in a minute");
}

#[test]
fn nobody_roots_a_ghost_that_no_root_holds() {
    let vines = |family: &str| {
        let mut f = world();
        f.enable_events();
        let me = f.add_unit(player("druid", 24), Side::Players, 0.);
        let foe = f.add_unit(mob(family, 24), Side::Mobs, 15.);
        f.engage();
        f.set_target(me, foe);
        let mut cast = 0;
        for _ in 0..400 {
            f.step();
            let used = f.take_events().into_iter().filter(|e| matches!(e, FightEvent::Used { ability, .. } if ability.as_str() == "grasping_vines"));
            cast += used.count();
        }
        cast
    };
    assert_eq!(vines("spectral"), 0);
    assert!(vines("humanoid") > 0, "whom it holds is rooted as before");
}
