use super::world_only_tests::{cast_until, player, world};
use super::*;
use crate::test_rules as rules;

fn bare(class: &str, level: u32) -> Sheet {
    let r = rules();
    let gear = r.worn_gear(class, &[], false).unwrap();
    r.player_sheet_with(class, "human", level, &gear, "normal")
        .unwrap()
}

fn close(got: f32, want: f32) {
    assert!((got - want).abs() < 0.002, "{got} vs {want}");
}

#[test]
fn the_second_elemental_has_time_to_fight_but_the_bill_accelerates() {
    let mut f = world();
    let me = f.add_unit(bare("magician", 1), Side::Players, 0.);
    f.set_controlled(me, true);
    let base = f.recovery_rates(me).pool.unwrap();
    for (spell, share) in [("summon_elemental", 0.20), ("summon_fire_elemental", 1.)] {
        let a = f.unit(me).ability(spell).unwrap().clone();
        let (bill, cost, net) = f.pet_forecast(me, &a).unwrap();
        close(cost, 25.);
        close(bill.per_second, base.normal * share);
        f.use_ability(me, spell, None).unwrap();
        while f.unit(me).casting() {
            f.step();
        }
        let g = f.recovery_rates(me).pool.unwrap();
        close(f.pet_bill(me).unwrap().per_second, bill.per_second);
        assert!((g.per_second - net).abs() < 1.);
    }
    let bolt = f.unit(me).ability("elemental_bolt").unwrap();
    let price = f.cost_value(me, bolt, &bolt.costs[0]);
    let g = f.recovery_rates(me).pool.unwrap();
    assert!(g.per_second < 0.);
    let left = g.seconds_to_empty.unwrap();
    let newest = f.pets_of(me).next_back().unwrap();
    let mut elapsed = 0.;
    while f.unit(newest).alive() && elapsed < 90. {
        f.regen(me);
        elapsed += f.dt;
        if elapsed < 6. {
            assert!(f.unit(me).pool(Resource::Mana) > 2. * price);
        }
    }
    eprintln!(
        "Two elementals at level 1: {:.1}/{:.1} mana, {elapsed:.1}s to first loss standing",
        g.current, g.max
    );
    assert!(elapsed > 9. && (elapsed - left).abs() < 0.2);
    assert!(!f.unit(newest).alive());
}

#[test]
fn each_minor_costs_forty_percent_and_death_changes_the_next_tick() {
    let mut f = world();
    let mut sheet = player("druid", 60);
    rules().add_utilities(&mut sheet, "druid", 60).unwrap();
    let me = f.add_unit(sheet, Side::Players, 0.);
    let g = f.recovery_rates(me).pool.unwrap();
    let a = f.unit(me).ability("foster_litter").unwrap();
    let (b, _, _) = f.pet_forecast(me, a).unwrap();
    assert_eq!((b.major, b.minor), (0, 3));
    cast_until(&mut f, me, "foster_litter", None, |f| {
        f.pets_of(me).count() == 3
    });
    f.rest_to_full(me);
    let g3 = f.recovery_rates(me).pool.unwrap();
    close(b.per_second, g.normal * 1.2);
    close(g3.per_second, -0.2 * g.normal);
    eprintln!(
        "Three minor wolves: {:.1}s standing",
        g3.seconds_to_empty.unwrap()
    );
    f.regen(me);
    close(
        f.unit(me).pool(Resource::Mana),
        g.max + g3.per_second * f.dt,
    );
    let first = f.pets_of(me).next().unwrap();
    f.mark_dead(first);
    close(f.pet_bill(me).unwrap().per_second, 0.8 * g.normal);
    assert!(f.recovery_rates(me).pool.unwrap().per_second > 0.);
}

#[test]
fn major_discount_and_minor_bill_are_independent() {
    let mut f = world();
    let mut sheet = player("magician", 60);
    rules().add_utilities(&mut sheet, "magician", 60).unwrap();
    let me = f.add_unit(sheet, Side::Players, 0.);
    let base = f.recovery_rates(me).pool.unwrap().normal;
    let spell = f
        .unit(me)
        .sheet()
        .abilities
        .iter()
        .find(|a| {
            a.effects
                .statuses
                .iter()
                .any(|s| matches!(s.pastime.as_deref(), Some(Pastime::Train { .. })))
        })
        .unwrap()
        .id
        .clone();
    cast_until(&mut f, me, &spell, None, |f| f.pets_of(me).count() == 2);
    let earth = f.restore_pet(me, "earth_elemental").unwrap();
    close(f.pet_bill(me).unwrap().per_second, base);
    let fire = f.restore_pet(me, "fire_elemental").unwrap();
    close(f.pet_bill(me).unwrap().per_second, base * 1.8);
    assert!(f.release_one(me, earth));
    close(f.pet_bill(me).unwrap().per_second, base);
    assert!(f.release_one(me, fire));
    close(f.pet_bill(me).unwrap().per_second, base * 0.8);
}

#[test]
fn reserve_cooldown_survives_death_and_only_wall_time_runs_offline() {
    let mut f = world();
    let me = f.add_unit(player("wizard", 9), Side::Players, 0.);
    let spell = f
        .unit(me)
        .sheet()
        .abilities
        .iter()
        .find(|a| a.effects.persistent_cooldown)
        .unwrap()
        .id
        .clone();
    f.use_ability(me, &spell, None).unwrap();
    f.mark_dead(me);
    f.revive(me, 1.);
    let saved = f.saved_cooldowns(me, 1000);
    assert_eq!(saved[&spell], 1600);
    for (now, left) in [(900, 600.), (1111, 489.), (1600, 0.)] {
        let other = f.add_unit(player("wizard", 9), Side::Players, 0.);
        f.restore_cooldowns(other, &saved, now);
        close(f.unit(other).cooldown_left(&spell, f.time()), left);
    }
}

#[test]
fn only_the_upkeep_module_prices_the_group() {
    // Partial fixtures may omit classes. Check names against the full game.
    let r = rules();
    assert!(r.combat.pet_upkeep.first.keys().all(|id| r.classes.contains_key(id)));
    let root = solvane_base::repo::root().join("rules/src/fight");
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|x| x != "rs")
            || matches!(
                path.file_name().unwrap().to_str().unwrap(),
                "upkeep.rs" | "upkeep_tests.rs"
            )
        {
            continue;
        }
        let code = std::fs::read_to_string(&path).unwrap();
        assert!(
            !code.contains(".pet_upkeep") && !code.contains(".price_group("),
            "{}",
            path.display()
        );
    }
}

#[test]
fn melee_followers_pay_from_the_main_pool_even_at_full() {
    for (class, spell) in [
        ("rogue", "walking_alibi"),
        ("monk", "silent_school"),
        ("warrior", "pocket_battalion"),
    ] {
        let mut f = world();
        let mut sheet = bare(class, 60);
        rules().add_utilities(&mut sheet, class, 60).unwrap();
        let me = f.add_unit(sheet, Side::Players, 0.);
        cast_until(&mut f, me, spell, None, |f| f.pets_of(me).count() == 2);
        f.rest_to_full(me);
        let standing = f.recovery_rates(me).pool.unwrap();
        close(f.pet_bill(me).unwrap().per_second, standing.normal * 0.8);
        close(standing.per_second, 0.2 * standing.normal);
        f.regen(me);
        close(f.unit(me).pool(standing.resource), standing.max);
        f.set_pool(me, standing.resource, standing.max * 0.75);
        let foe = f.add_unit(super::world_only_tests::mob("beast", 60), Side::Mobs, 1.);
        f.aggro(foe, me);
        let fighting = f.recovery_rates(me).pool.unwrap();
        assert!(fighting.in_combat && fighting.per_second < 0.);
        assert!(fighting.seconds_to_empty.unwrap() > 5.);
    }
}
