//! Reserves are paid for with a cooldown. No encounter starts one for free.
use super::world_only_tests::{mob, player, world};
use super::*;
use crate::test_rules as rules;

#[test]
fn every_class_chooses_when_to_use_its_level_nine_reserve() {
    // Primary recovery is shared. These three bonuses are deliberately different.
    let bonuses = [
        ("bard", 0., 0., 0.),
        ("cleric", 0., 0., 0.),
        ("druid", 0., 0., 0.),
        ("enchanter", 0., 0., 0.),
        ("magician", 0., 0., 0.),
        ("monk", 0.50, 0.015, 0.),
        ("necromancer", 0., 0., 0.),
        ("paladin", 0.25, 0., 0.),
        ("ranger", 0.30, 0.015, 0.),
        ("rogue", 0.50, 0.015, 0.40),
        ("shadowknight", 0.25, 0., 0.),
        ("shaman", 0., 0., 0.),
        ("warrior", 0.25, 0.015, 0.),
        ("wizard", 0., 0., 0.40),
    ];
    let r = rules();
    assert_eq!(r.classes.len(), bonuses.len());
    for (class, armor, healing, damage) in bonuses {
        let mut reserves = r.class_spells(class).filter(|a| a.effects.persistent_cooldown && !a.effects.calls_train());
        let a = reserves.next().unwrap();
        assert!(reserves.next().is_none());
        assert!(r.unlocked_at(class, 9).contains(&a.id), "{class}");
        assert!(a.costs.is_empty() && a.requires.is_empty());
        assert_eq!(a.effects.preserve_stealth, class == "rogue");
        let stats = [Stat::PrimaryRegenFull, Stat::ArmorPct, Stat::HpRegenCombat, Stat::DamageDonePct];
        for mut f in [Fight::new(r, 11, 0.05), world()] {
            let me = f.add_unit(player(class, 9), Side::Players, 0.);
            let before = stats.map(|s| f.stat(me, s));
            let power = f.unit(me).sheet().pools[0].resource;
            f.units[me].pools.insert(power, 0.);
            assert_eq!(f.use_ability(me, &a.id, None), Ok(Used::Instant), "{class}");
            assert_eq!(f.unit(me).pool(power), 0., "no flat restoration");
            assert_eq!(f.unit(me).cooldown_left(&a.id, f.time()), 600.);
            assert_eq!(f.status_remaining(me, &a.id), Some(15.));
            for ((stat, base), want) in stats.into_iter().zip(before).zip([0.8, armor, healing, damage]) {
                let got = f.stat(me, stat) - base;
                assert!((got - want).abs() < 1e-5, "{class} {stat:?}: {got} vs {want}");
            }
            f.set_time(15.);
            f.tick_statuses(me);
            assert_eq!(stats.map(|s| f.stat(me, s)), before);
            f.set_time(599.);
            assert_eq!(f.use_ability(me, &a.id, None), Err(Refused::Cooldown));
            f.set_time(600.);
            assert_eq!(f.use_ability(me, &a.id, None), Ok(Used::Instant));
        }
    }
}

#[test]
fn a_double_pull_does_not_change_defences_or_speed_ranger_focus() {
    let mut f = world();
    let me = f.add_unit(player("ranger", 9), Side::Players, 0.);
    f.set_controlled(me, true);
    let read = |f: &Fight| {
        [Stat::DamageTakenPct, Stat::DamageDonePct, Stat::PrimaryRegenPct,
            Stat::RegenPct, Stat::ArmorPct, Stat::HpRegenCombat].map(|s| f.stat(me, s))
    };
    let calm = read(&f);
    for x in [8., 10.] {
        let foe = f.add_unit(mob("humanoid", 9), Side::Mobs, x);
        f.aggro(foe, me);
        f.step();
        assert_eq!(read(&f), calm);
    }
    assert!(f.unit(me).engaged());
    let gain = |f: &mut Fight| {
        let resources = [Resource::Mana, Resource::Focus];
        for r in resources {
            f.units[me].pools.insert(r, 0.);
        }
        f.regen(me);
        resources.map(|r| f.unit(me).pool(r))
    };
    let [mana, focus] = gain(&mut f);
    f.use_ability(me, "hunters_resolve", None).unwrap();
    let [boosted, still] = gain(&mut f);
    assert!(boosted > mana && mana > 0.);
    assert_eq!(still, focus);
}

#[test]
fn short_chorus_verses_never_erase_clarity_and_the_reserve_adds_to_either() {
    let mut f = world();
    let bard = f.add_unit(player("bard", 20), Side::Players, 0.);
    let me = f.add_unit(player("enchanter", 20), Side::Players, 2.);
    f.use_ability(me, "clarity", Some(me)).unwrap();
    f.set_time(3.);
    f.finish_cast(me);
    assert!(f.has_tag(me, "clarity"));
    f.use_ability(bard, "cassindras_mana_chorus", None).unwrap();
    f.set_time(6.1);
    f.tick_statuses(bard);
    assert!(f.has_tag(bard, "mana_chorus_song"));
    assert!(f.has_tag(me, "clarity"));
    assert_eq!(f.stat(me, Stat::PrimaryRegenPct), 0.2);
    let plain = f.full_regen_bonus(me);
    f.use_ability(me, "golden_thread", None).unwrap();
    assert_eq!(f.stat(me, Stat::PrimaryRegenPct), 0.2);
    assert!(plain == 0. && f.full_regen_bonus(me) > 0.);
}

/// Arnd, 2027-01-01: 80% of the full rate on top, so it helps in every
/// situation, and most when the pool is nearly empty.
#[test]
fn the_reserve_gives_the_same_points_to_a_low_pool_as_to_a_full_one() {
    for (class, reserve) in [("wizard", "starfire"), ("warrior", "iron_resolve")] {
        for fighting in [false, true] {
            let mut f = world();
            let me = f.add_unit(player(class, 30), Side::Players, 0.);
            if fighting {
                let foe = f.add_unit(mob("humanoid", 30), Side::Mobs, 8.);
                f.aggro(foe, me);
                f.step();
            }
            assert_eq!(f.unit(me).engaged(), fighting);
            let pool = f.unit(me).sheet().pools[0].resource;
            let max = f.pool_max(me, pool);
            let rates = |f: &mut Fight| {
                [0., 0.5, 0.9].map(|share| {
                    f.units[me].pools.insert(pool, share * max);
                    let shown = f.recovery_rates(me).pool.unwrap();
                    f.regen(me);
                    let gained = (f.unit(me).pool(pool) - share * max) / f.dt;
                    assert!((gained - shown.per_second).abs() < 0.02 * shown.per_second);
                    (shown.per_second, shown.peak)
                })
            };
            let before = rates(&mut f);
            f.use_ability(me, reserve, None).unwrap();
            let after = rates(&mut f);
            for (b, a) in before.into_iter().zip(after) {
                let want = 0.8 * b.1;
                assert!((a.0 - b.0 - want).abs() < 0.01 * want, "{class}: {b:?} {a:?}");
            }
        }
    }
}
