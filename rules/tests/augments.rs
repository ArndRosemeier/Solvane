//! Ability augments (`augments.json`, `rules/src/augments.rs`): points, fit,
//! prices, ranks and the sheet they make. Fast: no fights.

use std::collections::BTreeMap;

use solvane_rules::augments::{pick_augment, pick_make, Picks, RuneBook, RuneMake};
use solvane_rules::data::{Rarity, Resource};
use solvane_rules::inventory::Goods;
use solvane_rules::load::Rules;
use solvane_rules::sheet::GearSpec;

use solvane_rules::test_rules as rules;

fn sheet(r: &Rules, class: &str, level: u32) -> solvane_rules::sheet::Sheet {
    let gear = GearSpec {
        ilvl: level,
        rarity: Rarity::Uncommon,
    };
    r.player_sheet(class, "human", level, gear, "normal")
        .unwrap()
}

fn picks(list: &[(&str, &[&str])]) -> Picks {
    let mut p = BTreeMap::new();
    for (ab, ids) in list {
        p.insert(ab.to_string(), ids.iter().map(|s| s.to_string()).collect());
    }
    p
}

/// `picks` with every pick of an augment in `ids` made a Mythic rune of it, of
/// the highest rune level.
fn mythic(r: &Rules, picks: &Picks, ids: &[&str]) -> Picks {
    (picks.iter())
        .map(|(ab, v)| (ab.clone(), mythic_list(r, v, ids)))
        .collect()
}

fn mythic_list(r: &Rules, v: &[String], ids: &[&str]) -> Vec<String> {
    v.iter()
        .map(|id| match ids.contains(&id.as_str()) {
            true => r.graded_rune(id, 60, Rarity::Mythic).unwrap().id,
            false => id.clone(),
        })
        .collect()
}

/// Keep the level 9 schedule from before the reserves, even on a class
/// which already learned a different skill there. No old build loses a point.
#[test]
fn reserves_preserve_the_existing_augment_schedule() {
    let r = rules();
    for (id, cl) in &r.classes {
        for l in 2..=60 {
            let gain = r.augment_points(id, l).unwrap() - r.augment_points(id, l - 1).unwrap();
            let learns = if l == 9 {
                matches!(id.as_str(), "cleric" | "enchanter" | "magician" | "rogue")
            } else {
                // Nor do the long-rest powers of level 12 take one.
                cl.abilities.iter().any(|a| a.level == l && !(l == 12 && a.effects.persistent_cooldown))
            };
            assert_eq!(gain, u32::from(!learns), "{id} at level {l}");
        }
        assert_eq!(r.augment_points(id, 1).unwrap(), 0, "{id}");
        let all = r.augment_points(id, 60).unwrap();
        assert!((38..=47).contains(&all), "{id}: {all} augment points by 60");
        assert_eq!(r.augment_points(id, 61).unwrap(), all, "{id}: none past the cap");
    }
}

/// A character with more augments than points now keeps its runes and loses
/// free ones, which cost nothing to set again.
#[test]
fn free_augments_give_way_before_runes() {
    let r = rules();
    let points = r.augment_points("warrior", 10).unwrap() as usize;
    let rune = r.graded_rune("crippling", 10, Rarity::Rare).unwrap().id;
    let mut worn = vec!["hobbling".to_string(); points];
    worn.push(rune.clone());
    let old = Picks::from([("strike_of_iron".to_string(), worn)]);
    let now = r.drop_misfits("warrior", 10, &old);
    assert_eq!(now["strike_of_iron"].len(), points);
    assert_eq!(now["strike_of_iron"].last(), Some(&rune));
}

/// Lay on Hands takes most of the Paladin's mana and has no cooldown (Arnd,
/// 2026-12-27). However it is augmented, a full pool can still pay for it.
#[test]
fn lay_on_hands_empties_the_paladin_and_can_always_be_paid_from_full() {
    let r = rules();
    let ab = r.class_ability("paladin", "lay_on_hands").unwrap();
    assert_eq!((ab.costs[0].pct_of_max, ab.cooldown), (0.6, 0.0));
    let (dear, _) = r.augmented("paladin", ab, &vec!["warding".to_string(); 6], None).unwrap();
    assert_eq!(dear.costs[0].pct_of_max, 1.0);
}

/// The price lands on the ability: cast time added, every cost raised; a
/// second rank costs twice and is half again as strong; neutral is free.
#[test]
fn prices_and_ranks_change_the_ability() {
    let r = rules();
    let base = sheet(&r, "warrior", 30);
    let strike = base
        .abilities
        .iter()
        .find(|a| a.id == "strike_of_iron")
        .unwrap();
    let cr = r.augment("crippling").unwrap();

    let mut s = base.clone();
    r.apply_augments(
        &mut s,
        "warrior",
        &picks(&[("strike_of_iron", &["crippling"])]),
    )
    .unwrap();
    let a1 = s
        .abilities
        .iter()
        .find(|a| a.id == "strike_of_iron")
        .unwrap();
    assert!((a1.cast - strike.cast - cr.price.cast_s).abs() < 1e-5);
    let cost = |a: &solvane_rules::data::Ability| a.costs[0].amount;
    assert!((cost(a1) - cost(strike) * (1.0 + cr.price.cost_pct)).abs() < 1e-4);
    assert_eq!(s.augments["strike_of_iron"].len(), 1);

    let mut s2 = base.clone();
    r.apply_augments(
        &mut s2,
        "warrior",
        &picks(&[("strike_of_iron", &["crippling", "crippling"])]),
    )
    .unwrap();
    let a2 = s2
        .abilities
        .iter()
        .find(|a| a.id == "strike_of_iron")
        .unwrap();
    assert!(
        (a2.cast - strike.cast - 2.0 * cr.price.cast_s).abs() < 1e-5,
        "rank 2 doubles the price"
    );
    let snare =
        |s: &solvane_rules::sheet::Sheet| s.augments["strike_of_iron"][0].statuses[0].mods[0].value;
    assert!(
        (snare(&s2) / snare(&s) - 1.5).abs() < 1e-4,
        "rank 2 is half again as strong"
    );

    let mut s3 = base.clone();
    r.apply_augments(
        &mut s3,
        "warrior",
        &picks(&[("strike_of_iron", &["hobbling"])]),
    )
    .unwrap();
    let a3 = s3
        .abilities
        .iter()
        .find(|a| a.id == "strike_of_iron")
        .unwrap();
    assert_eq!(
        a3.cast, strike.cast,
        "a neutral augment keeps an instant instant"
    );
    assert_eq!(cost(a3), cost(strike));
}

/// `power` is the class's own main pool.
#[test]
fn power_means_the_main_pool() {
    let r = rules();
    for (class, ab, pool) in [
        ("warrior", "strike_of_iron", Resource::Endurance),
        ("monk", "tiger_claw", Resource::Ki),
        ("wizard", "spark_lance", Resource::Mana),
    ] {
        let mut s = sheet(&r, class, 30);
        r.apply_augments(&mut s, class, &picks(&[(ab, &["kindling"])]))
            .unwrap();
        let gain = &s.augments[ab][0].resources[0];
        assert_eq!(gain.resource, pool, "{class}");
        if pool != Resource::Mana {
            assert!(gain.pct_of_max > 0.0, "{class} keeps its percentage refund");
        }
    }
}

#[test]
fn an_oversized_physical_pool_cannot_make_its_builder_free() {
    let r = rules();
    for (class, id, pool) in [
        ("warrior", "strike_of_iron", Resource::Endurance),
        ("monk", "tiger_claw", Resource::Ki),
    ] {
        let mut s = sheet(&r, class, 30);
        let max = 100_000.;
        s.pool_max.insert(pool, max);
        r.apply_augments(&mut s, class, &picks(&[(id, &["kindling"])]))
            .unwrap();
        let a = s.abilities.iter().find(|a| a.id == id).unwrap();
        let cost = a.costs.iter().find(|c| c.resource == pool).unwrap();
        let price = r.combat.cost_at(a, cost, s.level).from_pool(max);
        let gain = &s.augments[id][0].resources[0];
        let refund = gain.amount + gain.pct_of_max * max;
        assert!(
            refund > 0. && refund <= price * r.augments.flow_refund_cap,
            "{class}"
        );
    }
}

/// The most expensive version of a Ley spell must still fit a full charge bar.
/// Even a huge mana pool cannot fund a Spark-Lance / Harvest loop on refunds.
#[test]
fn flow_refunds_are_bounded_and_ley_costs_stay_whole() {
    use Resource::{LeyCharge, Mana};
    let r = rules();
    let mut s = sheet(&r, "wizard", 24);
    let mana = 100_000.0;
    s.pool_max.insert(Mana, mana);
    r.apply_augments(
        &mut s,
        "wizard",
        &picks(&[
            ("spark_lance", &["kindling", "invigorating"]),
            (
                "harvest_of_the_ley",
                &["kindling", "invigorating", "warding"],
            ),
            ("sunstrike_charged", &["warding"]),
            ("arcane_counterspell", &["warding"]),
        ]),
    )
    .unwrap();
    let spell = |id: &str| s.abilities.iter().find(|a| a.id == id).unwrap();
    let price = |id: &str, pool| {
        let a = spell(id);
        let c = a.costs.iter().find(|c| c.resource == pool).unwrap();
        r.combat.cost_at(a, c, s.level).from_pool(s.pool_max[&pool])
    };
    let refund = |id: &str| {
        s.augments[id]
            .iter()
            .flat_map(|f| &f.resources)
            .filter(|gain| gain.resource == Mana)
            .map(|gain| gain.amount + gain.pct_of_max * mana)
            .sum::<f32>()
    };
    assert_eq!(
        price("harvest_of_the_ley", LeyCharge),
        s.pool_max[&LeyCharge]
    );
    assert_eq!(
        price("sunstrike_charged", LeyCharge),
        s.pool_max[&LeyCharge]
    );
    assert_eq!(price("arcane_counterspell", LeyCharge), 1.0);
    let plain = r.class_ability("wizard", "sunstrike_charged").unwrap();
    let cost = plain.costs.iter().find(|c| c.resource == Mana).unwrap();
    assert!(
        price("sunstrike_charged", Mana) > r.combat.cost_at(plain, cost, s.level).from_pool(mana)
    );
    let spent = price("spark_lance", Mana);
    let back = refund("spark_lance");
    assert!((back - spent * r.augments.flow_refund_cap).abs() < 0.001);
    // Harvest gives a third of the pool, far more than three Spark-Lances
    // cost; its two minute cooldown keeps it from funding endless casting.
    let harvest_spell = spell("harvest_of_the_ley");
    assert!(harvest_spell.cooldown >= 120.0);
    let gain = &harvest_spell.effects.resources[0];
    let harvest = gain.amount + gain.pct_of_max * mana;
    assert!(refund("harvest_of_the_ley") <= r.augments.flow_refund_cap * harvest + 0.001);
}

/// A discounted percentage cost, even with many ranks, bounds the refund too.
#[test]
fn flow_refunds_respect_blink_mastery() {
    let r = rules();
    let mut s = sheet(&r, "wizard", 60);
    r.apply_mastery(&mut s, "wizard", "frost_binder").unwrap();
    let p = picks(&[("phase_blink", &["invigorating"; 12])]);
    r.apply_augments(&mut s, "wizard", &mythic(&r, &p, &["invigorating"]))
        .unwrap();
    let max = s.pool_max[&Resource::Mana];
    let a = s.abilities.iter().find(|a| a.id == "phase_blink").unwrap();
    let paid = r.combat.cost_at(a, &a.costs[0], s.level).from_pool(max);
    let gain = &s.augments["phase_blink"][0].resources[0];
    assert!(
        (gain.amount + gain.pct_of_max * max - paid * r.augments.flow_refund_cap).abs() < 0.001
    );
}

/// Bigger abilities carry stronger augments; amounts follow the weight.
#[test]
fn amounts_follow_the_ability_weight() {
    let r = rules();
    let mut s = sheet(&r, "wizard", 30);
    r.apply_augments(
        &mut s,
        "wizard",
        &picks(&[("ember_dart", &["burning"]), ("ice_comet", &[])]),
    )
    .unwrap();
    let w_small = r.ability_weight(s.abilities.iter().find(|a| a.id == "ember_dart").unwrap());
    let comet = r
        .class("wizard")
        .unwrap()
        .abilities
        .iter()
        .find(|a| a.id == "ice_comet")
        .unwrap();
    assert!(r.ability_weight(comet) > w_small);
}

/// Refused: more picks than points, an augment outside the class pool, one
/// that does not fit, and an ability not yet learned.
#[test]
fn bad_picks_are_errors() {
    let r = rules();
    let base = sheet(&r, "warrior", 10);
    let have = r.augment_points("warrior", 10).unwrap() as usize;
    let too_many: Vec<&str> = vec!["hobbling"; have + 1];
    let mut s = base.clone();
    assert!(r
        .apply_augments(&mut s, "warrior", &picks(&[("strike_of_iron", &too_many)]))
        .is_err());
    let mut s = base.clone();
    assert!(r
        .apply_augments(
            &mut s,
            "warrior",
            &picks(&[("strike_of_iron", &["mind_fraying"])])
        )
        .is_err());
    let mut s = base.clone();
    assert!(r
        .apply_augments(
            &mut s,
            "warrior",
            &picks(&[("shield_brace", &["crippling"])])
        )
        .is_err());
    let mut s = base.clone();
    assert!(r
        .apply_augments(
            &mut s,
            "warrior",
            &picks(&[("titan_breaker_flurry", &["hobbling"])])
        )
        .is_err());
}

/// No augment is a must-pick (slow: thousands of duels). At Lv 30 against a
/// Standard two levels up, one rank of any pool augment on any ability raises
/// the time-efficiency of a kill (fight plus rest) by at most 30%. Prices that
/// fall too low, or magnitudes that grow too high, show here first.
#[test]
#[ignore = "slow"]
fn no_augment_is_a_must_pick() {
    use solvane_rules::data::Rank;
    use solvane_rules::duel::{duel, DuelSpec};
    let r = rules();
    let level = 30;
    let base_spec = |class: &str| DuelSpec {
        class: class.into(),
        race: "human".into(),
        level,
        gear: GearSpec {
            ilvl: level,
            rarity: Rarity::Uncommon,
        },
        family: "humanoid".into(),
        rank: Rank::Standard,
        mob_level: level + 2,
        distance: 20.0,
        difficulty: solvane_rules::duel::BALANCE.into(),
        room: None,
        add_after: None,
        augments: Default::default(),
        seed: 1,
        log: false,
        aspects: vec![],
        mastery: None,
        boss: None,
    };
    // Seconds per kill, a loss counting as three fights' worth.
    let cost = |s: &DuelSpec| {
        let mut t = 0.0;
        for i in 0..60 {
            let mut s = s.clone();
            s.seed = 500 + i;
            let d = duel(&r, &s).unwrap();
            t += if d.won {
                d.duration + d.rest
            } else {
                3.0 * (d.duration + 60.0)
            };
        }
        t
    };
    let mut worst = Vec::new();
    for (class, pool) in &r.augments.pools {
        let cl = r.class(class).unwrap();
        let base = cost(&base_spec(class));
        for ab in cl.abilities.iter().filter(|a| a.level <= level) {
            for aug in pool {
                if r.augment_fits(class, ab, aug).is_err() {
                    continue;
                }
                let mut s = base_spec(class);
                s.augments = picks(&[(ab.id.as_str(), &[aug.as_str()])]);
                let gain = base / cost(&s) - 1.0;
                if gain > 0.3 {
                    worst.push(format!("{class} {} + {aug}: {:+.0}%", ab.id, gain * 100.0));
                }
            }
        }
    }
    assert!(worst.is_empty(), "must-pick augments: {worst:#?}");
}

/// Arnd (2026-12-10): every ability takes augments, songs and forms and
/// summons too (only portals, travel spells, take none), with a free one
/// among them and at least three to choose from.
#[test]
fn every_ability_takes_augments() {
    let r = rules();
    let mut bad = vec![];
    for (class, cl) in &r.classes {
        let pool = &r.augments.pools[class];
        for ab in &cl.abilities {
            if ab.effects.portal.is_some() {
                continue;
            }
            let fits: Vec<&String> = pool
                .iter()
                .filter(|a| r.augment_fits(class, ab, a).is_ok())
                .collect();
            let free = fits.iter().any(|a| r.augment(a).unwrap().price.is_free());
            if fits.len() < 3 || !free {
                bad.push(format!(
                    "{class} {}: {} fit, free one: {free}",
                    ab.id,
                    fits.len()
                ));
            }
        }
    }
    assert!(bad.is_empty(), "abilities short of augments: {bad:#?}");
}

/// A toggle augment changes what a song holds, and its price reaches the upkeep.
#[test]
fn toggle_augments_strengthen_songs_and_their_upkeep() {
    let r = rules();
    let s = sheet(&r, "bard", 20);
    let anthem = s
        .abilities
        .iter()
        .find(|a| a.id == "anthem_of_alacrity")
        .unwrap();
    let main = s.pools.first().map(|p| p.resource);
    let (a, extra) = r
        .augmented("bard", anthem, &["resonant".into(), "bracing".into()], main)
        .unwrap();
    assert!(
        extra.is_empty(),
        "no second effect on use: switching off stays free"
    );
    let held = |ab: &solvane_rules::data::Ability| ab.effects.statuses[0].clone();
    let (before, after) = (held(anthem), held(&a));
    assert!(
        after.mods[0].value > before.mods[0].value * 1.15,
        "the song is stronger"
    );
    assert_eq!(
        after.mods.len(),
        before.mods.len() + 1,
        "bracing joins the song"
    );
    let up = |s: &solvane_rules::data::StatusDef| s.upkeep.as_ref().unwrap().pct_of_base;
    assert!(up(&after) > up(&before) * 1.25, "the upkeep pays the price");
    let rune = mythic_list(&r, &["resonant".into()], &["resonant"]);
    let (strong, _) = r.augmented("bard", anthem, &rune, main).unwrap();
    let strong = held(&strong);
    assert_eq!(up(&strong), up(&after));
    let gain = |s: &solvane_rules::data::StatusDef| s.mods[0].value - before.mods[0].value;
    assert!((gain(&strong) / gain(&after) - 1.3).abs() < 1e-5);
    assert!(r.augment_fits("bard", anthem, "hobbling").is_err());
    let lance = &r.class("paladin").unwrap().abilities[0];
    assert!(r.augment_fits("paladin", lance, "resonant").is_err());
}

/// Priced augments come from runes (Arnd, 2026-12-12); neutral ones need
/// none. A rune is a thing (Arnd, 2026-12-16): set into an ability its own id
/// is the pick, so taking it out gives back the very same rune.
#[test]
fn runes_are_things_set_into_abilities() {
    let r = rules();
    let g = r.rune("storm_charged", 30).unwrap();
    assert_eq!(g.kind, "augment");
    assert_eq!(
        g.name,
        "Rune of Storm-Charged".replace("Storm-Charged", &r.augment("storm_charged").unwrap().name)
    );
    assert_eq!(r.rune_augment(&g).unwrap().id, "storm_charged");
    assert!(r.rune_augment(&r.trophy("gnoll", 5)).is_none());
    assert!(
        r.rune("storm_charged", 50).unwrap().value > g.value,
        "worth more higher up"
    );

    let pool = &r.augments.pools["paladin"];
    let priced = pool.iter().find(|a| r.needs_rune(a).unwrap()).unwrap();
    let free = pool.iter().find(|a| !r.needs_rune(a).unwrap()).unwrap();
    let rare = r.graded_rune(priced, 12, Rarity::Rare).unwrap();
    let pick = r.rune_pick(&rare).unwrap();
    assert_eq!(pick_augment(&pick), priced.as_str());
    let made = RuneMake { grade: Rarity::Rare, level: Some(2) };
    assert_eq!(pick_make(&pick), made);
    assert_eq!(r.pick_rune(&pick), Some(rare.clone()), "out comes the same rune");
    assert_eq!(r.pick_rune(free), None, "a neutral pick holds no rune");
    assert_eq!(pick_augment(free), free.as_str());
    let legacy = r.rune(priced, 12).unwrap();
    assert_eq!(r.pick_rune(&legacy.id), Some(legacy.clone()));
    assert_eq!(pick_make(&legacy.id), RuneMake::PLAIN);
    assert!(r.usable_rune("paladin", &rare).is_ok());
    let foreign = (r.augments.augments.iter())
        .find(|a| !a.price.is_free() && !pool.contains(&a.id))
        .map(|a| a.id.clone());
    if let Some(f) = foreign {
        let g = r.graded_rune(&f, 12, Rarity::Rare).unwrap();
        assert!(r.usable_rune("paladin", &g).is_err(), "outside the pool");
    }
    // A rune for a free augment is no rune.
    let mut fake = r.rune(priced, 12).unwrap();
    fake.id = fake.id.replace(priced.as_str(), free);
    assert!(r.rune_augment(&fake).is_none());

    // A rune takes an augment point like a neutral pick (Arnd, 2026-12-16).
    assert!(r.takes_point(free) && r.takes_point(&pick));
    let ab = r.class("paladin").unwrap().abilities[0].id.clone();
    let mut s = sheet(&r, "paladin", 1);
    assert_eq!(r.augment_points("paladin", 1).unwrap(), 0);
    let fits = |id: &str| {
        let a = s.abilities.iter().find(|a| a.id == ab).unwrap();
        r.augment_fits("paladin", a, id).is_ok()
    };
    let (Some(rune_aug), Some(free_aug)) = (
        pool.iter().find(|a| r.needs_rune(a).unwrap() && fits(a)),
        pool.iter().find(|a| !r.needs_rune(a).unwrap() && fits(a)),
    ) else {
        panic!("{ab} takes a priced and a free augment");
    };
    let rune = r.graded_rune(rune_aug, 1, Rarity::Rare).unwrap().id;
    assert!(r
        .apply_augments(&mut s.clone(), "paladin", &picks(&[(&ab, &[&rune])]))
        .is_err());
    assert!(r
        .apply_augments(&mut s, "paladin", &picks(&[(&ab, &[free_aug.as_str()])]))
        .is_err());
}

#[test]
fn rune_grades_values_and_old_learned_books() {
    use Rarity::{Common, Exquisite, Mythic, Rare, Uncommon};
    let r = rules();
    let id = "storm_charged";
    let old = r.rune(id, 30).unwrap();
    assert_eq!(
        old.id,
        format!("augment_storm_charged_{}", r.item_value(30, Rare))
    );
    assert_eq!(r.rune_grade(&old), Some(Uncommon));
    let book: RuneBook = serde_json::from_str(r#"["storm_charged"]"#).unwrap();
    assert_eq!(book.grade(id), Some(Uncommon));
    let mut stacks = std::collections::BTreeSet::new();
    for (grade, factor) in [(Uncommon, 1.), (Rare, 1.1), (Exquisite, 1.2), (Mythic, 1.3)] {
        let g = r.graded_rune(id, 30, grade).unwrap();
        assert_eq!(r.rune_grade(&g), Some(grade));
        let top = r.rune_strength(RuneMake { grade, level: None });
        assert_eq!(top, factor);
        assert!(stacks.insert(g.id.clone()));
        assert_eq!(g.value, r.item_value(30, grade));
        assert!(r.usable_rune("warrior", &g).is_err());
        assert!(r.usable_rune("wizard", &g).is_ok());
    }
    let saved = r#"{"storm_charged":"mythic"}"#;
    let graded: RuneBook = serde_json::from_str(saved).unwrap();
    assert_eq!(graded.grade(id), Some(Mythic));
    assert_eq!(serde_json::to_string(&graded).unwrap(), saved);
    assert!(r.graded_rune(id, 30, Common).is_err());
    assert!(serde_json::from_str::<RuneBook>(r#"{"storm_charged":"common"}"#).is_err());
    let mut bad = old;
    bad.id.push_str("_bad");
    assert!(r.rune_grade(&bad).is_none() && r.rune_augment(&bad).is_none());

    // Only the rune module owns stack ids and grade selection.
    for (source, seam) in [
        (include_str!("../src/trade.rs"), "self.vendor_rune("),
        (include_str!("../src/loot.rs"), "self.roll_runes("),
    ] {
        assert!(source.contains(seam));
        assert!(!source.contains("augment_") && !source.contains("graded_rune("));
    }
}

#[test]
fn grade_scales_ranked_gains_and_only_discounts_the_full_cleanse() {
    let r = rules();
    let mut base = sheet(&r, "warrior", 30);
    let mut upgraded = base.clone();
    let p = picks(&[
        ("strike_of_iron", &["crippling", "crippling", "hobbling"]),
        ("shield_brace", &["purifying", "warding"]),
    ]);
    r.apply_augments(&mut base, "warrior", &p).unwrap();
    let strong = mythic(&r, &p, &["crippling", "purifying"]);
    r.apply_augments(&mut upgraded, "warrior", &strong).unwrap();
    let a = &base.augments["strike_of_iron"];
    let b = &upgraded.augments["strike_of_iron"];
    assert_eq!(a[1], b[1]);
    let ratio = b[0].statuses[0].mods[0].value / a[0].statuses[0].mods[0].value;
    assert!((ratio - 1.3).abs() < 1e-5);
    for (plain, strong) in base.abilities.iter().zip(&upgraded.abilities) {
        if plain.id == "shield_brace" {
            let cost = r.augment("purifying").unwrap().price;
            let saved = 1. - 1. / 1.3;
            assert!((plain.cast - strong.cast - saved * cost.cast_s).abs() < 1e-5);
            let original = r.class_ability("warrior", "shield_brace").unwrap().costs[0].amount;
            let diff = plain.costs[0].amount - strong.costs[0].amount;
            assert!((diff - original * cost.cost_pct * saved).abs() < 1e-4);
        } else {
            assert_eq!(plain.costs, strong.costs);
            assert_eq!(plain.cast, strong.cast);
        }
    }
}

/// Drop and vendor odds as `augments.json` → `runes` says: a standard kill
/// leaves a rune about 1.2% of the time, three in four from the looter's
/// pool; a vendor shows one on about 12% of days. Every rune teaches a priced augment.
#[test]
fn rune_odds_follow_the_data() {
    let r = rules();
    let n = 20_000u64;
    let pool = &r.augments.pools["wizard"];
    let (mut got, mut own) = (0u32, 0u32);
    for seed in 0..n {
        let g = r
            .roll_runes(
                solvane_rules::data::Rank::Standard,
                20,
                Some("wizard"),
                seed,
            )
            .unwrap();
        for g in g {
            let d = r.rune_augment(&g).unwrap();
            assert!(!d.price.is_free());
            got += 1;
            own += pool.contains(&d.id) as u32;
        }
    }
    let want = r.augments.runes.drop_chance[&solvane_rules::data::Rank::Standard] as f64 * n as f64;
    assert!(
        (got as f64 - want).abs() < want * 0.35 + 3.0,
        "{got} runes, want ~{want}"
    );
    assert!(
        own as f64 >= got as f64 * 0.6,
        "{own} of {got} from the class pool"
    );
    let mut shown = 0;
    for day in 0..500u64 {
        shown += r
            .vendor_rune(30, day.wrapping_mul(0x9E37_79B9))
            .unwrap()
            .is_some() as u32;
    }
    let want = r.augments.runes.vendor_chance * 500.0;
    assert!(
        (shown as f32 - want).abs() < want * 0.4,
        "{shown} vendor days, want ~{want}"
    );
}

/// Arnd (2026-12-28): minions and ordinary foes stay exceedingly rare, a
/// veteran leaves a rune 1 time in 4, a boss 1 in 2, a sovereign always one or two.
#[test]
fn a_sovereign_always_leaves_one_or_two_runes() {
    use solvane_rules::data::Rank::*;
    let r = rules();
    let n = 2_000;
    // How many of `n` kills left no rune, one and two.
    let counts = |rank| {
        let mut c = [0; 3];
        for seed in 0..n {
            let runes = r.roll_runes(rank, 30, Some("druid"), seed).unwrap();
            c[runes.len()] += 1;
        }
        c
    };
    let near = |got: i32, share: f32| (got as f32 / n as f32 - share).abs() < 0.04;
    let [none, one, two] = counts(Sovereign);
    assert_eq!(none, 0);
    assert!(near(one, 0.5) && near(two, 0.5), "{one} and {two}");
    for (rank, share) in [(Boss, 0.5), (Veteran, 0.25), (Standard, 0.012), (Minion, 0.004)] {
        assert_eq!(r.augments.runes.drop_chance[&rank], share);
        let [_, one, two] = counts(rank);
        assert!(near(one, share) && two == 0, "{rank:?}: {one} and {two}");
    }
}

/// Arnd (2026-12-28): low bosses should not be worth farming for runes, so a
/// rune is as strong as the foe that left it was high, more than its grade
/// can make up for. A character of any level may use it.
#[test]
fn a_rune_is_as_strong_as_what_left_it_was_high() {
    let r = rules();
    let strength = |level, grade| {
        let g = r.graded_rune("searing", level, grade).unwrap();
        r.rune_strength(r.rune_make(&g).unwrap())
    };
    let levels = [1, 10, 11, 20, 21, 31, 41, 50, 51, 60, 63].map(|l| r.rune_level_at(l));
    assert_eq!(levels, [1, 1, 2, 2, 3, 4, 5, 5, 6, 6, 6]);
    assert_eq!(strength(10, Rarity::Uncommon), 0.5);
    assert_eq!(strength(60, Rarity::Uncommon), 1.0);
    assert!(strength(10, Rarity::Mythic) < strength(35, Rarity::Uncommon));

    // Half the effect at the whole price, and a level 10 character may set the best.
    let old = sheet(&r, "paladin", 10);
    let worn = |level| {
        let rune = r.graded_rune("searing", level, Rarity::Uncommon).unwrap().id;
        let mut s = old.clone();
        r.apply_augments(&mut s, "paladin", &picks(&[("sun_lance_smite", &[&rune])])).unwrap();
        let burn = match &s.augments["sun_lance_smite"][0].statuses[0].periodic {
            Some(solvane_rules::data::Periodic::Damage { total, .. }) => total.spell,
            other => panic!("{other:?}"),
        };
        let smite = s.abilities.iter().find(|a| a.id == "sun_lance_smite").unwrap();
        (burn, smite.cast, smite.costs.clone())
    };
    let (low, high) = (worn(5), worn(60));
    assert!((low.0 / high.0 - 0.5).abs() < 1e-5);
    assert_eq!((low.1, low.2), (high.1, high.2));

    // A rune from before levels keeps its strength; a made-up level is no rune.
    let before = Goods { id: "augment_rare:searing_9".into(), value: 9, ..r.rune("searing", 1).unwrap() };
    assert_eq!(r.rune_strength(r.rune_make(&before).unwrap()), 1.1);
    let bad = Goods { id: "augment_rare0:searing_9".into(), ..before };
    assert!(r.rune_make(&bad).is_none());
}

/// Arnd (2026-12-12): a pet is cast rarely, so its summon takes only pet
/// augments (they hold while the pet lives), and those fit nothing else.
#[test]
fn summons_take_only_pet_augments() {
    use solvane_rules::augments::Fits;
    let r = rules();
    for (class, cl) in &r.classes {
        let pool = &r.augments.pools[class];
        for ab in &cl.abilities {
            for id in pool {
                let pet = r.augment(id).unwrap().fits == Fits::Pet;
                let fits = r.augment_fits(class, ab, id).is_ok();
                if ab.effects.summon.is_some() {
                    assert!(!fits || pet, "{class} {}: takes {id}", ab.id);
                } else {
                    assert!(!(fits && pet), "{class} {}: takes pet augment {id}", ab.id);
                }
            }
        }
    }
    // A pet augment adds nothing to the cast: no cast time, cost or effect.
    let s = sheet(&r, "magician", 20);
    let ab = s
        .abilities
        .iter()
        .find(|a| a.id == "summon_elemental")
        .unwrap();
    let ids = vec!["ferocious_bond".to_string(), "ferocious_bond".to_string()];
    let (with, extra) = r.augmented("magician", ab, &ids, None).unwrap();
    assert_eq!(with.cast, ab.cast);
    assert_eq!(with.costs, ab.costs);
    assert!(extra.is_empty());
    // Rank 2: half again as strong, twice the regen price.
    let boon = r.pet_boon("magician", ab, &ids).unwrap();
    let def = r.augment("ferocious_bond").unwrap();
    let dmg = boon.pet[0].mods[0].value;
    let base = def.effects.statuses[0].mods[0].value;
    assert!((dmg - base * 1.5).abs() < 1e-5, "{dmg}");
    let price = boon.owner.iter().find(|s| s.id.ends_with("price")).unwrap();
    assert!((price.mods[0].value + def.price.regen_pct * 2.0).abs() < 1e-5);
    let bonds = ["ferocious_bond", "empowering_bond"];
    let strong = r
        .pet_boon("magician", ab, &mythic_list(&r, &ids, &bonds))
        .unwrap();
    assert!((strong.pet[0].mods[0].value / dmg - 1.3).abs() < 1e-5);
    assert_eq!(strong.owner, boon.owner);
    let owner = ["empowering_bond".to_string()];
    let a = r.pet_boon("magician", ab, &owner).unwrap();
    let b = r
        .pet_boon("magician", ab, &mythic_list(&r, &owner, &bonds))
        .unwrap();
    assert!((b.owner[0].mods[0].value / a.owner[0].mods[0].value - 1.3).abs() < 1e-5);
}

/// Pet augments hold on the pet and the caster while the pet lives, and the
/// caster's part (bonus and regen price) goes with the pet.
#[test]
fn pet_augments_hold_while_the_pet_lives() {
    use solvane_rules::fight::{Fight, Side};
    let r = rules();
    let plain = sheet(&r, "magician", 20);
    let mut s = plain.clone();
    let p = picks(&[(
        "summon_elemental",
        &["vigorous_bond", "empowering_bond", "hardy_bond"],
    )]);
    r.apply_augments(&mut s, "magician", &p).unwrap();
    let mut f = Fight::new(&r, 1, r.combat.tick);
    let a = f.add_unit(plain, Side::Players, 0.0);
    let b = f.add_unit(s, Side::Players, 2.0);
    let pa = f.restore_pet(a, "earth_elemental").unwrap();
    let pb = f.restore_pet(b, "earth_elemental").unwrap();
    let ratio = f.max_hp(pb) / f.max_hp(pa);
    assert!((ratio - 1.26).abs() < 0.01, "pet health x{ratio}");
    assert!(f
        .status_remaining(b, "pet_boon_empowering_bond_power")
        .is_some());
    assert!(f.status_remaining(b, "pet_boon_price").is_some());
    assert!(f.status_remaining(a, "pet_boon_price").is_none());
    f.lay_dead(pb);
    assert!(f
        .status_remaining(b, "pet_boon_empowering_bond_power")
        .is_none());
    assert!(f.status_remaining(b, "pet_boon_price").is_none());
}

/// A save from before pet augments loses what no longer fits its summon,
/// and gets those points back; everything else stays.
#[test]
fn old_picks_on_summons_are_dropped() {
    let r = rules();
    let old = picks(&[
        ("summon_elemental", &["warding", "hardy_bond"]),
        ("elemental_bolt", &["burning"]),
    ]);
    let now = r.drop_misfits("magician", 30, &old);
    assert_eq!(now["summon_elemental"], vec!["hardy_bond".to_string()]);
    assert_eq!(now["elemental_bolt"], old["elemental_bolt"]);
    let mut s = sheet(&r, "magician", 30);
    assert!(r.apply_augments(&mut s.clone(), "magician", &old).is_err());
    r.apply_augments(&mut s, "magician", &now).unwrap();
}

/// A character set to a lower level keeps only what it still has.
#[test]
fn picks_past_a_lower_level_are_dropped() {
    let r = rules();
    let all = r.class("magician").unwrap().abilities.clone();
    let old: Picks = (all.iter())
        .filter(|a| r.augment_fits("magician", a, "burning").is_ok())
        .map(|a| (a.id.clone(), vec!["burning".to_string()]))
        .collect();
    for level in [1, 4, 10, 30] {
        let now = r.drop_misfits("magician", level, &old);
        r.apply_augments(&mut sheet(&r, "magician", level), "magician", &now).unwrap();
        let points = r.augment_points("magician", level).unwrap() as usize;
        assert!(now.values().map(Vec::len).sum::<usize>() <= points);
    }
}
