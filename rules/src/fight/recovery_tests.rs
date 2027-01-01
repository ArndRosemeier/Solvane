use super::recovery::Source;
use super::*;
use crate::GearSpec;

use crate::test_rules as rules;

fn player(f: &mut Fight<'static>, class: &str, x: f32) -> UnitId {
    let gear = GearSpec {
        ilvl: 20,
        rarity: Rarity::Uncommon,
    };
    let sheet = rules()
        .player_sheet(class, "human", 20, gear, "normal")
        .unwrap();
    let p = f.add_unit(sheet, Side::Players, x);
    f.set_controlled(p, true);
    p
}

fn gained(f: &mut Fight<'static>, p: UnitId, r: Resource) -> f32 {
    let before = if r == Resource::Hp {
        f.unit(p).hp()
    } else {
        f.unit(p).pool(r)
    };
    f.regen(p);
    let after = if r == Resource::Hp {
        f.unit(p).hp()
    } else {
        f.unit(p).pool(r)
    };
    (after - before) / f.dt
}

#[test]
fn the_gauge_matches_live_recovery_and_is_slow_when_low() {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    let p = player(&mut f, "wizard", 0.);
    let max = f.pool_max(p, Resource::Mana);
    let mut ratios = vec![];
    for sit in [false, true] {
        f.units[p].meditating = sit;
        for fraction in [0.2, 0.8] {
            f.units[p].pools.insert(Resource::Mana, max * fraction);
            f.units[p].hp = f.max_hp(p) * 0.5;
            let g = f.recovery_rates(p);
            let pool = g.pool.unwrap();
            assert_eq!(pool.sitting, sit);
            let live = gained(&mut f, p, Resource::Mana);
            assert!(
                (pool.per_second - live).abs() < 0.01 * live.max(1.),
                "{sit} {fraction}"
            );
            let hp_live = gained(&mut f, p, Resource::Hp);
            assert!((g.hp.per_second - hp_live).abs() < 0.01 * hp_live.max(1.));
            ratios.push(pool.ratio());
            // The peak is the rate this pool would have full, as it is now.
            let max = pool.max;
            f.units[p].pools.insert(Resource::Mana, max);
            let at_full = f.recovery_rates(p).pool.unwrap();
            assert!((at_full.per_second - pool.peak).abs() < 1e-3 * pool.peak);
            assert!((at_full.of_peak() - 1.0).abs() < 1e-4);
            assert!(pool.seconds_to_full.is_some_and(|s| s > 0.));
        }
    }
    // Standing: low is far slower than high; sitting speeds both up.
    assert!(ratios[0] < 0.25 * ratios[1], "{ratios:?}");
    assert!((ratios[3] / ratios[1] - r.combat.flow.meditation_mult).abs() < 0.01);
    assert!(ratios[1] <= 1.0 && ratios[1] > 0.6);
    // Low mana fills a small part of what is possible now.
    f.units[p].meditating = false;
    f.units[p].pools.insert(Resource::Mana, max * 0.15);
    assert!(f.recovery_rates(p).pool.unwrap().of_peak() < 0.15);
}

#[test]
fn songs_reach_the_group_and_their_upkeep_shows_on_the_singer() {
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    // Songs for allies work only in the world, not in the 1v1 simulator.
    f.set_space(Line);
    let bard = player(&mut f, "bard", 0.);
    let wiz = player(&mut f, "wizard", 5.);
    let far = player(&mut f, "wizard", 500.);
    f.use_ability(bard, "hymn_of_restoration", None).unwrap();
    f.set_time(f.time() + 0.5);
    f.use_ability(bard, "cassindras_mana_chorus", None).unwrap();
    let pulses = |g: &Gauge| {
        g.parts
            .iter()
            .filter(|p| matches!(p.source, Source::Pulse(..)))
            .map(|p| p.per_second)
            .sum::<f32>()
    };
    let before = f.recovery_rates(wiz).pool.unwrap().peak;
    // The next verse gives a short, renewable boost instead of a flat mana pulse.
    for _ in 0..(3.1 / r.combat.tick).ceil() as usize {
        f.step();
    }
    let near = f.recovery_rates(wiz);
    assert!(pulses(&near.hp) > 0.);
    let mana = near.pool.as_ref().unwrap();
    assert_eq!(pulses(mana), 0.);
    assert!(mana.peak > before && mana.boosts.iter().any(|id| id == "mana_chorus_song"));
    let away = f.recovery_rates(far);
    assert_eq!(pulses(&away.hp), 0.);
    assert_eq!(away.pool.unwrap().peak, before);
    assert!(f.has_tag(bard, "mana_chorus_song"));
    let own = f.recovery_rates(bard);
    let upkeep: Vec<_> = own
        .pool
        .unwrap()
        .parts
        .into_iter()
        .filter(|p| matches!(p.source, Source::Upkeep(_)))
        .collect();
    assert_eq!(upkeep.len(), 1, "only the hymn costs upkeep");
    assert!(upkeep.iter().all(|p| p.per_second < 0.));
}

#[test]
fn time_to_full_follows_the_curve_with_songs_on_top() {
    let rate = Recovery {
        base: 1.0,
        gain: 19.0,
    };
    let plain = rate.seconds_left(10., 100.);
    assert!((rate.seconds_left_with(0., 10., 100.) - plain).abs() < 1e-3);
    assert!(rate.seconds_left_with(2., 10., 100.) < plain);
    // An upkeep larger than the floor: low pools never fill, high ones do.
    assert!(rate.seconds_left_with(-3., 10., 100.).is_infinite());
    let high = rate.seconds_left_with(-3., 80., 100.);
    assert!(high.is_finite() && high > 0.);
}

#[test]
fn a_bards_songs_cost_the_same_however_much_mana_it_has() {
    // Arnd (2026-12-20): a song priced as a share of the live maximum made
    // more mana worthless. Songs are priced against the class pool at the
    // bard's level, so mana from gear is surplus that buys more songs.
    let gear = GearSpec {
        ilvl: 20,
        rarity: Rarity::Uncommon,
    };
    let r = rules();
    let mut f = Fight::new(r, 13, r.combat.tick);
    let plain = rules()
        .player_sheet("bard", "human", 20, gear, "normal")
        .unwrap();
    let mut rich = plain.clone();
    *rich.pool_max.get_mut(&Resource::Mana).unwrap() += 200.0;
    let a = f.add_unit(plain, Side::Players, 0.0);
    let b = f.add_unit(rich, Side::Players, 2.0);
    assert!(f.pool_max(b, Resource::Mana) > f.pool_max(a, Resource::Mana) + 199.0);

    let chant = f
        .unit(a)
        .ability("chant_of_flame")
        .unwrap()
        .as_ref()
        .clone();
    let cost = &chant.costs[0];
    let upkeep = chant.effects.statuses[0].upkeep.clone().unwrap();
    // What a level 20 bard has in the usual gear for its level.
    let base = r.reference_pool("bard", Resource::Mana, 20).unwrap();
    assert!(base > 60.0 + 4.0 * 19.0, "Resonance gives a bard mana");
    for p in [a, b] {
        let (paid, upkept) = (f.cost_value(p, &chant, cost), f.upkeep_of(p, &upkeep));
        assert!(
            (paid - cost.pct_of_base * base).abs() < 1e-3,
            "{p:?} pays {paid}"
        );
        assert!(
            (upkept - upkeep.pct_of_base * base).abs() < 1e-4,
            "{p:?} upkeep {upkept}"
        );
    }
    // The spell text prices it the same way.
    assert_eq!(
        rules().combat.cost_at(&chant, cost, 20).amount,
        f.cost_value(a, &chant, cost)
    );
}
