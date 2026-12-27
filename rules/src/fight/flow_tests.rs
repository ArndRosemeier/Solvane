use super::*;
use crate::{DuelSpec, GearSpec};

use crate::test_rules as rules;

fn gear(ilvl: u32) -> GearSpec {
    GearSpec {
        ilvl,
        rarity: Rarity::Uncommon,
    }
}

fn setup(level: u32) -> (Fight<'static>, UnitId, UnitId) {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    let p = f.add_unit(
        r.player_sheet("wizard", "human", level, gear(level), "normal")
            .unwrap(),
        Side::Players,
        0.,
    );
    let m = f.add_unit(
        r.mob_sheet("gnoll", Rank::Standard, level, "normal")
            .unwrap(),
        Side::Mobs,
        12.,
    );
    f.set_unhurt(m, true);
    f.set_controlled(p, true);
    f.set_controlled(m, true);
    f.set_target(p, m);
    (f, p, m)
}

#[test]
fn repeat_strikes_spend_endurance_without_an_individual_timer() {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    let p = f.add_unit(
        r.player_sheet("warrior", "human", 20, gear(20), "normal")
            .unwrap(),
        Side::Players,
        0.,
    );
    let m = f.add_unit(
        r.mob_sheet("gnoll", Rank::Standard, 20, "normal").unwrap(),
        Side::Mobs,
        1.,
    );
    let strike = "strike_of_iron";
    assert_eq!(f.use_ability(p, strike, Some(m)), Ok(Used::Instant));
    assert_eq!(f.unit(p).cooldown_left(strike, f.time()), 0.);
    let after_one = f.unit(p).pool(Resource::Endurance);
    assert_eq!(f.use_ability(p, strike, Some(m)), Err(Refused::Busy));
    assert_eq!(f.unit(p).pool(Resource::Endurance), after_one);
    f.set_time(0.4);
    assert_eq!(f.use_ability(p, strike, Some(m)), Ok(Used::Instant));
    assert!(f.unit(p).pool(Resource::Endurance) < after_one);
}

#[test]
fn rapid_darts_share_action_timing_with_readiness_and_guests() {
    let (mut f, p, m) = setup(2);
    let (mut guest, _, _) = setup(2);
    let ready = |f: &Fight<'_>| {
        f.ability_states(p)
            .find(|(a, _)| a.id == "ember_dart")
            .unwrap()
            .1
            .usable
    };
    assert!(ready(&f));
    assert_eq!(f.use_ability(p, "ember_dart", Some(m)), Ok(Used::Instant));
    assert_eq!(f.unit(p).cooldown_left("ember_dart", f.time()), 0.);
    assert!(!ready(&f));
    guest.apply_mirror(p, &f.mirror(p)).unwrap();
    assert!(!ready(&guest));
    assert_eq!(f.use_ability(p, "spark_lance", Some(m)), Err(Refused::Busy));
    let before = f.unit(p).pool(Resource::Mana);
    for _ in 0..8 {
        f.step();
    }
    assert!(ready(&f));
    assert!(f.unit(p).pool(Resource::Mana) > before);
    assert_eq!(f.use_ability(p, "ember_dart", Some(m)), Ok(Used::Instant));
    assert!(f.unit(p).pool(Resource::Mana) < before - 18.);
    assert!(f.unit(p).sheet().abilities.iter().all(|a| a.cooldown == 0.));
}

#[test]
fn meditation_breaks_on_activity_and_empty_mana_never_stalls() {
    let (mut f, p, m) = setup(2);
    let max = f.pool_max(p, Resource::Mana);
    f.units[p].pools.insert(Resource::Mana, 0.);
    let wait = f.rest_seconds(p);
    assert!(wait > 140. && wait < 170.);
    f.step();
    let first = f.unit(p).pool(Resource::Mana);
    assert!(first > 0.);
    let standing = f.rest_seconds(p);
    assert!(f.toggle_meditation(p));
    // Sitting is 50% faster (Arnd 2026-12-14).
    assert!((standing / f.rest_seconds(p) - 1.5).abs() < 0.01);
    assert!(f.mirror(p).meditating);
    f.step();
    let gain = f.unit(p).pool(Resource::Mana) - first;
    assert!((gain / first - 1.5).abs() < 0.05, "{gain} {first}");
    // A standing body settles a little every frame (Arnd: X sat and stood up at once).
    let at = f.unit(p).pos();
    for i in 0..30 {
        let j = 0.002 * (i % 5) as f32;
        f.set_pos(p, [at[0] + j, at[1] - j, at[2] + j]);
    }
    assert!(f.unit(p).meditating());
    f.set_pos(p, [at[0] + 1., at[1], at[2]]);
    assert!(!f.unit(p).meditating());
    f.units[p].pools.insert(Resource::Mana, max * 0.9);
    f.step();
    assert!(f.unit(p).pool(Resource::Mana) - max * 0.9 > first * 10.);
    assert!(f.toggle_meditation(p));
    f.use_ability(p, "spark_lance", Some(m)).unwrap();
    assert!(!f.unit(p).meditating());
    f.stop_cast(p);
    assert!(f.toggle_meditation(p));
    f.aggro(m, p);
    assert!(!f.unit(p).meditating());
    assert!(!f.toggle_meditation(p));
    assert!(!f.toggle_meditation(m));
}

#[test]
fn charges_survive_a_cast_and_stay_until_spent_out_of_a_fight() {
    let (mut f, p, _) = setup(24);
    f.units[p].pools.insert(Resource::LeyCharge, 3.);
    f.units[p].pools.insert(Resource::Mana, 0.);
    f.use_ability(p, "harvest_of_the_ley", None).unwrap();
    // A 5 s cast (Arnd, 2026-12-16) for a third of the pool.
    for _ in 0..110 {
        f.step();
    }
    assert_eq!(f.unit(p).pool(Resource::LeyCharge), 0.);
    let max = f.unit(p).sheet().pool_max[&Resource::Mana];
    assert!(f.unit(p).pool(Resource::Mana) >= max / 3. - 1.);
    // Arnd (2026-12-16): charges are a resource to save for the next
    // pull, so 30 s out of a fight (the old fade emptied them) takes none.
    f.units[p].pools.insert(Resource::LeyCharge, 3.);
    for _ in 0..600 {
        f.step();
    }
    assert!(!f.unit(p).engaged());
    assert_eq!(f.unit(p).pool(Resource::LeyCharge), 3.);
}

#[test]
fn repeated_utility_needs_charges_or_an_expired_ward() {
    let (mut f, p, _) = setup(60);
    assert!(matches!(
        f.use_ability(p, "harvest_of_the_ley", None),
        Err(Refused::Cost)
    ));
    assert!(matches!(
        f.use_ability(p, "arcane_counterspell", None),
        Err(Refused::Requirement)
    ));
    f.use_ability(p, "mana_shield", None).unwrap();
    for _ in 0..9 {
        f.step();
    }
    assert!(matches!(
        f.use_ability(p, "mana_shield", None),
        Err(Refused::Requirement)
    ));
    f.units[p].pools.insert(Resource::LeyCharge, 3.);
    f.units[p].pools.insert(Resource::Mana, 0.);
    f.engage();
    f.use_ability(p, "harvest_of_the_ley", None).unwrap();
    // A 5 s cast (Arnd, 2026-12-16) for a third of the pool.
    for _ in 0..110 {
        f.step();
    }
    assert_eq!(f.unit(p).pool(Resource::LeyCharge), 0.);
    let max = f.unit(p).sheet().pool_max[&Resource::Mana];
    assert!(f.unit(p).pool(Resource::Mana) >= max / 3. - 1.);
    assert!(f.use_ability(p, "harvest_of_the_ley", None).is_err());
    // Even with fresh charges, the next harvest waits two minutes.
    f.units[p].pools.insert(Resource::LeyCharge, 3.);
    assert!(matches!(
        f.use_ability(p, "harvest_of_the_ley", None),
        Err(Refused::Cooldown)
    ));
}

/// Keep the player's choice measurable. Same passive target, no melee,
/// meditation or free refill between the kill and the return to full.
#[test]
#[ignore = "slow: compare 40 pairs of Wizard kills and real passive recovery ticks"]
fn burst_wins_the_pull_but_loses_the_full_cycle() {
    let r = rules();
    // Story: about the old Normal mob, so one spell alone still kills it
    // inside 180 s after every level got harder (issue #463).
    let sample = |ability: &str| {
        let mut kills = 0.;
        let mut cycles = 0.;
        for seed in 0..40 {
            let mut f = Fight::new(r, seed, r.combat.tick);
            let p = f.add_unit(
                r.player_sheet("wizard", "human", 20, gear(20), "story")
                    .unwrap(),
                Side::Players,
                0.,
            );
            let m = f.add_unit(
                r.mob_sheet("gnoll", Rank::Standard, 20, "story").unwrap(),
                Side::Mobs,
                12.,
            );
            f.set_controlled(p, true);
            f.set_controlled(m, true);
            f.aggro(m, p);
            while f.unit(m).alive() && f.time() < 180. {
                match f.use_ability(p, ability, Some(m)) {
                    Ok(_) | Err(Refused::Busy | Refused::Cost) => (),
                    other => panic!("{ability} seed {seed}: {other:?}"),
                }
                f.step();
            }
            assert!(!f.unit(m).alive(), "{ability} seed {seed}");
            kills += f.time();
            f.disengage(p);
            let max = f.pool_max(p, Resource::Mana);
            while f.unit(p).pool(Resource::Mana) < max && f.time() < 400. {
                f.step();
            }
            assert_eq!(f.unit(p).pool(Resource::Mana), max);
            cycles += f.time();
        }
        println!(
            "{ability}: {:.2}s kill, {:.2}s refill",
            kills / 40.,
            (cycles - kills) / 40.
        );
        (kills, cycles)
    };
    let dart = sample("ember_dart");
    let lance = sample("spark_lance");
    assert!(dart.0 < lance.0 && dart.1 > lance.1, "{dart:?}, {lance:?}");
}

#[test]
#[ignore = "slow: models Wizard recovery from empty and sampled encounters at seven levels"]
fn wizard_curve_and_duels() {
    for active in [false, true] {
        let (mut f, p, _) = setup(2);
        f.units[p].pools.insert(Resource::Mana, 0.);
        if active {
            assert!(f.toggle_meditation(p));
        }
        let predicted = f.rest_seconds(p);
        while f.unit(p).mana_fraction_for_flow().unwrap() < 1. && f.time() < 200. {
            f.step();
        }
        println!(
            "Meditating {active}: predicted {predicted:.1}s, measured {:.1}s",
            f.time()
        );
        assert!((predicted - f.time()).abs() < 0.3);
    }
    for level in [1, 2, 10, 24, 42, 50, 60] {
        let mut wins = 0;
        let mut time = 0.;
        let mut rest = 0.;
        let mut spent = 0.;
        let mut stalled = 0;
        let (f, p, _) = setup(level);
        let max = f.pool_max(p, Resource::Mana);
        for seed in 0..40 {
            let spec = DuelSpec {
                class: "wizard".into(),
                race: "human".into(),
                level,
                gear: gear(level),
                family: "gnoll".into(),
                rank: Rank::Standard,
                mob_level: level,
                distance: 28.,
                difficulty: "normal".into(),
                room: Some(60.),
                seed,
                log: false,
                aspects: vec![],
                mastery: None,
                boss: None,
                add_after: None,
                augments: Default::default(),
            };
            let result = crate::duel(rules(), &spec).unwrap();
            wins += result.won as u32;
            stalled += result.stalemate as u32;
            time += result.duration;
            rest += result.rest;
            spent += result.player.spent.get("Mana").copied().unwrap_or_default();
        }
        println!("L{level}: {wins}/40 wins, {stalled} stalemates, {:.1}s, {:.1}/{max:.0} mana spent, {:.1}s rest",time/40.,spent/40.,rest/40.);
        assert_eq!(stalled, 0);
    }
}

#[test]
fn gear_cannot_pay_for_a_continuous_builder_by_pool_size_alone() {
    for level in [2, 24, 60] {
        let (mut f, p, m) = setup(level);
        let max = f.pool_max(p, Resource::Mana);
        f.aggro(m, p);
        f.use_ability(p, "spark_lance", Some(m)).unwrap();
        for _ in 0..28 {
            f.step();
        }
        let first = f.unit(p).pool(Resource::Mana);
        assert!(first < max);
        f.use_ability(p, "spark_lance", Some(m)).unwrap();
        for _ in 0..28 {
            f.step();
        }
        assert!(f.unit(p).pool(Resource::Mana) < first, "level {level}");
    }
}

#[test]
fn diminishing_returns_limit_repeated_wizard_roots() {
    let (mut f, p, m) = setup(2);
    let mut root = f
        .unit(p)
        .sheet
        .abilities
        .iter()
        .find(|a| a.id == "glacial_shackles")
        .unwrap()
        .effects
        .statuses[0]
        .clone();
    assert_eq!(root.cc, Some(Cc::Root));
    root.unresistable = true;
    for _ in 0..4 {
        f.units[m].statuses.clear();
        f.apply_status(p, m, &root, test_ctx());
    }
    assert!(f.can_move(m));
    assert_eq!(f.unit(m).dr[&Cc::Root].1, 4);
}

#[test]
fn near_full_mana_cannot_refund_a_mind_fracture_during_the_next_cast() {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    let gear = r.worn_gear("enchanter", &[], false).unwrap();
    let sheet = r
        .player_sheet_with("enchanter", "sylvan", 5, &gear, "normal")
        .unwrap();
    let p = f.add_unit(sheet, Side::Players, 0.);
    f.engage();
    let max = f.pool_max(p, Resource::Mana);
    let spell = f
        .unit(p)
        .sheet()
        .abilities
        .iter()
        .find(|a| a.id == "mind_fracture")
        .unwrap();
    let paid = f.cost_value(p, spell, &spell.costs[0]);
    let ticks = (spell.cast / r.combat.tick).round() as usize;
    f.change_pool(p, Resource::Mana, -paid);
    for _ in 0..ticks {
        f.regen(p);
    }
    let refund = f.unit(p).pool(Resource::Mana) - (max - paid);
    assert!(
        refund > 0. && refund < paid * 0.5,
        "refund {refund} of {paid}"
    );
}

#[test]
fn every_class_spends_reserves_and_passive_pools_slow_down_together() {
    let r = rules();
    let mut seen = Vec::new();
    for (class, def) in &r.classes {
        assert!(
            def.abilities
                .iter()
                .all(|a| (a.cooldown == 0. || a.cooldown >= crate::load::LONG_COOLDOWN_S)
                    && a.effects.cooldowns.is_empty()),
            "{class}"
        );
        for p in &def.pools {
            if p.resource == Resource::Mana {
                let peak =
                    |max| Recovery::new(p, max, 1., &r.combat, Some(1), false).per_second(max, max);
                let expected = if class == "bard" { 1.1 } else { 1.6 };
                assert!((peak(100.) - expected).abs() < 0.001, "{class}");
                assert!((peak(1000.) - 4.).abs() < 0.001, "{class}");
            }
            let max = p.max;
            for level in [Some(1), None] {
                let rate = Recovery::new(p, max, 1., &r.combat, level, false);
                let from = |x| rate.per_second(x * max, max);
                if from(1.) > 0. {
                    assert!(
                        from(0.) > 0. && from(0.) < from(0.5) && from(0.5) < from(1.),
                        "{class} {:?}",
                        p.resource
                    );
                    assert!((from(0.) / from(1.) - 0.05).abs() < 0.0001);
                    assert!(rate.seconds_left(0., max) > 4. * rate.seconds_left(max * 0.5, max));
                    if !seen.contains(&p.resource) {
                        seen.push(p.resource);
                    }
                } else {
                    assert_eq!(
                        Recovery::new(p, max, 1., &r.combat, level, true).per_second(0., max),
                        0.
                    );
                }
            }
        }
    }
    for pool in [
        Resource::Mana,
        Resource::Ki,
        Resource::Focus,
        Resource::Endurance,
    ] {
        assert!(seen.contains(&pool), "{pool:?}");
    }
}

#[test]
fn bear_can_leave_form_at_zero_mana_without_casting_a_spell() {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    let p = f.add_unit(
        r.player_sheet("druid", "human", 30, gear(30), "normal")
            .unwrap(),
        Side::Players,
        0.,
    );
    let m = f.add_unit(
        r.mob_sheet("gnoll", Rank::Standard, 30, "normal").unwrap(),
        Side::Mobs,
        1.,
    );
    f.use_ability(p, "wildshape", None).unwrap();
    f.set_time(0.5);
    assert_eq!(f.use_ability(p, "sun_sear", Some(m)), Err(Refused::Form));
    f.units[p].pools.insert(Resource::Mana, 0.);
    f.units[p].hp = f.max_hp(p);
    f.use_ability(p, "wildshape", None).unwrap();
    assert!(!f.has_tag(p, "frost_bear"));
    assert_eq!(f.unit(p).pool(Resource::Mana), 0.);
    assert_eq!(f.unit(p).hp(), f.max_hp(p));
    assert_eq!(f.use_ability(p, "wildshape", None), Err(Refused::Cost));
}

/// A buff to the most health one can have takes back what it gave when it
/// ends, in a fight too (where nothing regenerates).
#[test]
fn health_never_stays_above_the_most_one_can_have() {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    let sheet = r.player_sheet("cleric", "human", 30, gear(30), "normal").unwrap();
    let p = f.add_unit(sheet, Side::Players, 0.);
    let most = f.max_hp(p);
    f.units[p].hp = most * 1.3;
    f.units[p].engaged = true;
    f.step();
    assert_eq!(f.unit(p).hp(), most);
}

#[test]
fn resting_with_songs_accounts_for_upkeep_without_changing_the_singer() {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    let p = f.add_unit(
        r.player_sheet("bard", "human", 20, gear(20), "normal")
            .unwrap(),
        Side::Players,
        0.,
    );
    f.set_controlled(p, true);
    for song in [
        "chant_of_flame",
        "hymn_of_restoration",
        "selos_accelerando",
        "anthem_of_alacrity",
    ] {
        f.use_ability(p, song, None).unwrap();
        f.set_time(f.time() + 0.5);
    }
    let max = f.pool_max(p, Resource::Mana);
    f.units[p].pools.insert(Resource::Mana, 0.15 * max);
    let passive = f.rest_seconds(p);
    assert!(passive.is_finite() && passive > 150.);
    assert_eq!(f.unit(p).pool(Resource::Mana), 0.15 * max);
    assert!(f.toggle_meditation(p));
    let active = f.rest_seconds(p);
    assert!(active < passive);
    // The forecast leaves the singer as it was.
    let songs = f.units[p]
        .statuses
        .iter()
        .filter(|s| s.def.upkeep.is_some());
    assert_eq!(songs.count(), 4);
    let mut elapsed = 0.;
    while elapsed < active + 1. {
        elapsed += f.dt;
        if f.regen(p) {
            break;
        }
    }
    // The forecast replays upkeep and any song the pool cannot pay.
    assert!(
        (active - elapsed).abs() < 0.25,
        "{passive} {active} {elapsed}"
    );
}

#[test]
#[ignore = "slow: walk all class pools from empty to full on the combat clock"]
fn all_class_reserve_walks_match_live_recovery_and_leave_decay_alone() {
    let r = rules();
    for class in r.classes.keys() {
        let mut f = Fight::new(r, 13, r.combat.tick);
        let sheet = r
            .player_sheet(class, "human", 20, gear(20), "normal")
            .unwrap();
        let primary = sheet.pools[0].resource;
        let p = f.add_unit(sheet, Side::Players, 0.);
        f.set_controlled(p, true);
        let max = f.pool_max(p, primary);
        for combat in [true, false] {
            let mut deltas = vec![];
            for fraction in [0., 0.5, 0.9] {
                f.units[p].engaged = combat;
                f.units[p].pools.insert(primary, max * fraction);
                f.regen(p);
                deltas.push(f.unit(p).pool(primary) - max * fraction);
            }
            assert!(
                deltas[0] > 0. && deltas[0] < deltas[1] && deltas[1] < deltas[2],
                "{class} {combat} {deltas:?}"
            );
        }
        f.units[p].pools.insert(primary, 0.);
        let rest = f.rest_seconds(p);
        let start = f.time();
        while f.unit(p).pool(primary) < max && f.time() - start < rest + 1. {
            f.step();
        }
        let measured = f.time() - start;
        println!("{class} {primary:?} empty to full {measured:.2}s (predicted {rest:.2}s)");
        assert!((rest - measured).abs() < 0.4, "{class}");
        assert!(f.toggle_meditation(p));
        f.regen(p);
        for secondary in &f.unit(p).sheet().pools[1..] {
            assert_eq!(f.unit(p).pool(secondary.resource), 0.);
        }
    }
}

#[test]
fn difficulty_preserves_wounds_and_scales_recovery_and_predictions() {
    let (mut f, p, m) = setup(10);
    assert_eq!(f.difficulty(), Challenge::Normal);
    let hp = f.max_hp(m);
    let damage = f.unit(m).sheet().power.damage;
    f.units[m].hp = hp / 2.;
    f.units[p].hp = f.max_hp(p) / 2.;
    let normal = f.rest_seconds(p);
    for mode in Challenge::ALL {
        let d = &rules().combat.difficulty[mode.key()];
        f.set_difficulty(mode);
        assert!((f.unit(m).hp() / f.max_hp(m) - 0.5).abs() < 0.001);
        assert!((f.max_hp(m) / hp - d.mob.hp).abs() < 0.001);
        assert!((f.unit(m).sheet().power.damage / damage - d.mob.damage).abs() < 0.001);
        let before = f.max_hp(p) / 2.;
        f.units[p].hp = before;
        assert!((f.rest_seconds(p) * d.recovery - normal).abs() < 0.01);
        f.regen(p);
        let expected = f.max_hp(p) * rules().combat.hp_regen_rest_pct * f.dt * d.recovery;
        assert!((f.unit(p).hp() - before - expected).abs() < 0.001);
    }
}

#[test]
fn difficulty_scales_mana_in_combat_at_rest_and_while_meditating() {
    let (mut f, p, _) = setup(10);
    for (engaged, meditating) in [(true, false), (false, false), (false, true)] {
        let mut gain = |mode| {
            f.set_difficulty(mode);
            f.units[p].engaged = engaged;
            f.units[p].meditating = meditating;
            f.units[p].pools.insert(Resource::Mana, 0.);
            f.regen(p);
            f.unit(p).pool(Resource::Mana)
        };
        let normal = gain(Challenge::Normal);
        assert!(normal > 0.);
        for mode in Challenge::ALL {
            let ratio = rules().combat.difficulty[mode.key()].recovery;
            assert!((gain(mode) / normal - ratio).abs() < 0.001);
        }
    }
}

#[test]
fn hard_mode_sitting_refills_mana_in_about_three_minutes_and_fast_from_sixty() {
    let r = rules();
    let sheet = r
        .player_sheet("wizard", "human", 20, gear(20), "normal")
        .unwrap();
    let mana = Some(Resource::Mana);
    let t = |mode, from, sit| refill_seconds(r, &sheet, mode, mana, from, sit);
    let sit = t(Challenge::Hard, 0., true);
    assert!((170. ..190.).contains(&sit), "{sit}");
    assert!(t(Challenge::Hard, 0.6, true) < 25.);
    let stand = t(Challenge::Normal, 0., false);
    assert!((stand / t(Challenge::Normal, 0., true) - 1.5).abs() < 0.001);
    let hp = |mode, sit| refill_seconds(r, &sheet, mode, None, 0., sit);
    assert!((hp(Challenge::Normal, false) / hp(Challenge::Normal, true) - 1.5).abs() < 0.001);
    assert!(hp(Challenge::Hard, true) > hp(Challenge::Normal, true));
}

/// Solvane 0.417: an interrupt costs the caster that spell (its cooldown, at
/// least `cc.interrupt_lockout`), repeated interrupts harden like stuns, and
/// the rotation can wait for the end of the cast bar.
#[test]
fn interrupts_lock_out_the_spell_and_harden_the_caster() {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    let p = f.add_unit(
        r.player_sheet("warrior", "human", 20, gear(20), "normal")
            .unwrap(),
        Side::Players,
        0.,
    );
    let m = f.add_unit(
        r.mob_sheet("humanoid_caster", Rank::Standard, 20, "normal")
            .unwrap(),
        Side::Mobs,
        10.,
    );
    f.set_unhurt(p, true);
    f.set_controlled(p, true);
    f.set_controlled(m, true);
    f.set_target(p, m);
    f.set_target(m, p);
    let late = Condition::TargetCastEndsWithin { s: 0.6 };
    f.enable_events();
    let ctx = test_ctx();
    let cooldown = r.mobs.families.iter().find(|x| x.id == "humanoid_caster").unwrap()
        .abilities.iter().find(|a| a.id == "fire_bolt").unwrap().cooldown;
    for n in 0..4 {
        f.units[m].ready_at.clear();
        f.use_ability(m, "fire_bolt", Some(p)).unwrap();
        assert!(!f.check(p, Some(m), &late), "too early to interrupt");
        let (_, _, _, all) = f.unit(m).cast_bar(f.t).unwrap();
        f.t += all - 0.3;
        assert!(f.check(p, Some(m), &late));
        f.interrupt(p, m, ctx);
        if n < r.combat.cc.dr_steps.len() {
            assert!(!f.unit(m).casting(), "interrupt {n} lands");
            let left = f.unit(m).cooldown_left("fire_bolt", f.t);
            assert!((left - cooldown.max(r.combat.cc.interrupt_lockout)).abs() < 1e-3);
            assert!(f.use_ability(m, "fire_bolt", Some(p)).is_err());
        } else {
            assert!(f.unit(m).casting(), "a hardened caster gets the bolt through");
            assert!(f.take_events().iter().any(|e| matches!(e, FightEvent::Missed {
                user, target, kind: MissKind::InterruptHardened, ..
            } if *user == p && *target == m)));
        }
        f.t += 1.0;
    }
}

#[test]
fn a_snare_is_renewed_before_it_drops() {
    let (mut f, p, m) = setup(20);
    let soon = Condition::TargetLacksSoon {
        tag: "frozen".into(),
        s: 3.0,
    };
    assert!(f.check(p, Some(m), &soon));
    let def: StatusDef = serde_json::from_str(r#"{"id": "frozen", "duration": 10}"#).unwrap();
    f.apply_status(p, m, &def, test_ctx());
    assert!(!f.check(p, Some(m), &soon));
    f.t += 7.5;
    assert!(f.check(p, Some(m), &soon), "under three seconds left");
}

/// A vanish aims at its user, yet every foe forgets them (the wipe once
/// needed the target to be a foe, so Feign Death and Phase Veil did nothing).
#[test]
fn a_self_aimed_vanish_drops_the_user_off_every_threat_list() {
    let (mut f, p, m) = setup(24);
    f.set_auto_attack(p, true);
    f.aggro(m, p);
    assert!(f.unit(m).threat_on(p) > 0.);
    f.use_ability(p, "phase_veil", None).unwrap();
    assert_eq!(f.unit(m).threat_on(p), 0.);
    assert_ne!(f.unit(m).target(), Some(p));
    assert!(!f.unit(p).auto_attacking(), "no swing straight back in");
}

fn winding_up() -> (Fight<'static>, UnitId, UnitId) {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    f.enable_events();
    let p = f.add_unit(
        r.player_sheet("warrior", "human", 20, gear(20), "normal").unwrap(),
        Side::Players, 0.,
    );
    let m = f.add_unit(
        r.mob_sheet("humanoid_caster", Rank::Standard, 20, "normal").unwrap(),
        Side::Mobs, 1.,
    );
    f.set_controlled(p, true);
    f.set_controlled(m, true);
    f.set_target(p, m);
    f.set_target(m, p);
    f.use_ability(m, "fire_bolt", Some(p)).unwrap();
    (f, p, m)
}

#[test]
fn stun_and_interrupt_credit_one_stop_and_fire_one_proc() {
    let (mut f, p, m) = winding_up();
    let gear: StatusDef = serde_json::from_str(r#"{
        "id":"reward", "duration":60,
        "procs":[{"trigger":"on_interrupt","effects":{"heal":{"amount":{"max_hp_pct":0.06}}}}]
    }"#).unwrap();
    f.give_status(p, &gear);
    f.harm(p, f.max_hp(p) * 0.5, Cause::Swing);
    let hp = f.unit(p).hp();
    f.use_ability(p, "bash", Some(m)).unwrap();
    assert!(f.unit(p).hp() > hp);
    assert_eq!(f.unit(p).metrics.procs["reward"], 1);
    assert!(f.has_cc(m, Cc::Stun));
    assert!(f.unit(m).cooldown_left("fire_bolt", f.t) >= rules().combat.cc.interrupt_lockout);
    let events = f.take_events();
    let stops: Vec<_> = events.iter().filter(|e| matches!(e,
        FightEvent::Interrupted { .. } | FightEvent::CastStopped { .. })).collect();
    assert!(matches!(stops.as_slice(), [FightEvent::Interrupted {
        unit, by, ability, cause: Some(Cause::Ability(source)), status: Some(status)
    }] if *unit == m && *by == p && ability == "fire_bolt" && source == "bash" && status == "bashed"), "{events:?}");
}

#[test]
fn lost_cast_reports_why_without_crediting_an_interrupt() {
    for reason in [CastStop::Cancelled, CastStop::Movement, CastStop::Disengaged,
                   CastStop::Death, CastStop::TargetDead, CastStop::OutOfRange] {
        let (mut f, p, m) = winding_up();
        match reason {
            CastStop::Cancelled => f.stop_cast(m),
            CastStop::Movement => f.moved_during_cast(m),
            CastStop::Disengaged => f.disengage(m),
            CastStop::Death => f.harm(m, f.max_hp(m), Cause::Swing),
            CastStop::TargetDead => f.harm(p, f.max_hp(p), Cause::Swing),
            CastStop::OutOfRange => f.set_pos(p, [1000., 0., 0.]),
            _ => unreachable!(),
        }
        f.t += 10.;
        f.finish_cast(m);
        let events = f.take_events();
        assert!(events.iter().any(|e| matches!(e, FightEvent::CastStopped {
            unit, reason: r, ability
        } if *unit == m && *r == reason && ability == "fire_bolt")), "{reason:?}: {events:?}");
        assert!(!events.iter().any(|e| matches!(e, FightEvent::Interrupted { .. })));
    }
}

#[test]
fn defensive_swings_spare_a_sleeper_until_the_player_attacks() {
    let (mut f, me, foe) = setup(1);
    f.set_pos(foe, [1., 0., 0.]);
    f.aggro(foe, me);
    assert_eq!(f.unit(me).swings, Swings::Defend);
    let sleep = &rules().class_ability("enchanter", "mesmerize").unwrap().effects.statuses[0];
    f.give_status(foe, sleep);
    assert!(f.has_cc(foe, Cc::Mez));
    f.auto_attack(me);
    assert_eq!(f.unit(me).metrics.swings, 0);
    f.set_auto_attack(me, true);
    f.auto_attack(me);
    assert_eq!(f.unit(me).metrics.swings, 1);
}

#[test]
fn mesmerize_lands_reliably_on_a_mob_a_level_below() {
    let r = rules();
    let mut f = Fight::new(r, 21, r.combat.tick);
    let me = f.add_unit(
        r.player_sheet("enchanter", "human", 20, gear(20), "normal").unwrap(),
        Side::Players,
        0.,
    );
    let foe = f.add_unit(r.mob_sheet("gnoll", Rank::Standard, 19, "normal").unwrap(), Side::Mobs, 12.);
    let sleep = r.class_ability("enchanter", "mesmerize").unwrap().effects.statuses[0].clone();
    let mut plain = sleep.clone();
    plain.cc = None;
    let mut misses = |def: &StatusDef| {
        f.units[me].metrics.resisted = 0;
        for _ in 0..400 {
            f.apply_status(me, foe, def, test_ctx());
            f.units[foe].statuses.clear();
        }
        f.units[me].metrics.resisted
    };
    let (mez, other) = (misses(&sleep), misses(&plain));
    // Another arcane spell misses about one cast in seven here; Mesmerize a fifth as often.
    assert!(mez <= 24, "Mesmerize missed {mez} of 400");
    assert!(other >= 40 && other > 3 * mez, "a plain arcane status missed {other}, Mesmerize {mez}");
}

#[test]
fn damage_over_time_is_very_hard_to_resist() {
    let r = rules();
    let mut f = Fight::new(r, 27, r.combat.tick);
    let me = f.add_unit(r.player_sheet("druid", "human", 10, gear(10), "normal").unwrap(), Side::Players, 0.);
    let spider = f.add_unit(r.mob_sheet("spider", Rank::Standard, 8, "normal").unwrap(), Side::Mobs, 12.);
    let swarm = r.class_ability("druid", "stinging_swarm").unwrap().effects.statuses[0].clone();
    let mut plain = swarm.clone();
    plain.periodic = None;
    plain.resist = Some(ResistChannel::Poison);
    let mut misses = |user: UnitId, holder: UnitId, def: &StatusDef| {
        f.units[user].metrics.resisted = 0;
        for _ in 0..400 {
            f.apply_status(user, holder, def, test_ctx());
            f.units[holder].statuses.clear();
        }
        f.units[user].metrics.resisted
    };
    // Spiders shrug off one other poison spell in four, and hardly ever the swarm.
    let (dot, other) = (misses(me, spider, &swarm), misses(me, spider, &plain));
    assert!(dot <= 24, "Stinging Swarm missed {dot} of 400");
    assert!(other >= 60, "a poison status without damage missed only {other} of 400");
    // What a mob puts on a player is resisted as before.
    let bitten = misses(spider, me, &swarm);
    assert!(bitten >= 30, "a mob's damage over time missed the player only {bitten} of 400");
}
