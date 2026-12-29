//! A new trick between adventures, even at the long end of the XP curve.
use solvane_rules::data::{Rank, Rarity, Resource};
use solvane_rules::fight::Line;
use solvane_rules::{test_rules, Fight, GearSpec, Side};

#[test]
fn each_calling_keeps_learning_through_the_last_fifty_levels() {
    let rules = test_rules();
    for (class, kit) in &rules.classes {
        let mut levels: Vec<_> = kit.abilities.iter().map(|a| a.level).collect();
        levels.sort_unstable();
        levels.dedup();
        assert_eq!(levels.last(), Some(&rules.progression.level_cap), "{class}");
        assert!(levels.iter().filter(|&&l| l > 30).count() >= 8, "{class}");
        for pair in levels.windows(2) {
            if pair[1] > 10 {
                assert!(
                    pair[1] - pair[0] <= 5,
                    "{class} from {} to {}",
                    pair[0],
                    pair[1]
                );
            }
        }
        for a in kit.abilities.iter().filter(|a| a.level > 10) {
            assert!(
                rules.unlocked_at(class, a.level).contains(&a.id),
                "{class} {}",
                a.id
            );
        }
    }
}

/// Abilities no rotation uses, so the simulator and the companions leave them
/// to the player, with the reason.
const LEFT_TO_THE_PLAYER: [(&str, &[&str]); 5] = [
    // `coop_tactics` picks these for an add; a duel has none.
    ("holds a foe still", &["bramble_patch", "threads_of_forgetting", "mirror_shackles", "ashen_shackles", "poachers_knot", "kelins_lullaby"]),
    ("moves somebody or takes the pack on", &[
        "dancing_step", "tumbling_escape", "tiger_at_the_gate", "break_formation", "cut_the_purse", "hold_the_line",
        "drum_of_the_rearguard", "fall_back", "provoke", "wind_step", "phase_veil", "concussion", "fading_memories",
        "memory_blur", "pacify", "feign_death", "harmony_of_the_wild",
    ]),
    ("is for the others or needs a healer behind it", &[
        "burden_of_the_faithful", "anvil_guard", "cassindras_mana_chorus", "psalm_of_the_four_veils", "mana_twitch",
        "purify_affliction", "purge_blight", "ward_of_courage", "reviviscence", "oath_of_revival",
    ]),
    ("takes a servant or a shape by choice", &[
        "sirens_soliloquy", "befriend_wildkin", "dire_charm", "dominate_hollowed", "summon_fire_elemental",
        "summon_air_elemental", "summon_water_elemental", "wildshape", "racial_illusion",
    ]),
    ("is no part of a fight", &[
        "star_circle_portal", "way_spire_portal", "conjure_armaments", "call_of_the_hero", "summon_remains",
        "master_tracking", "pick_locks",
    ]),
];

/// The only abilities that may cost a share of the player's full pool, with
/// the reason. Everything else takes `amount` or `pct_of_base`, so that more
/// mana buys more casts (Arnd, 2026-12-28).
const COSTS_A_SHARE_OF_THE_POOL: [(&str, &str); 2] = [
    ("lay_on_hands", "its heal grows with the target's health, and it is meant to end the player's reserves"),
    ("mana_twitch", "mana for mana: at a flat cost two big pools could make it out of nothing"),
];

/// A share of the player's health is a sacrifice and stays allowed.
#[test]
fn a_bigger_pool_buys_more_of_every_ability_but_two() {
    for (class, kit) in &test_rules().classes {
        for a in &kit.abilities {
            let upkeeps = a.effects.statuses.iter().filter_map(|s| s.upkeep.as_ref());
            let share = a.costs.iter().chain(upkeeps).any(|c| c.resource != Resource::Hp && c.pct_of_max != 0.0);
            let allowed = COSTS_A_SHARE_OF_THE_POOL.iter().any(|(id, _)| *id == a.id);
            assert_eq!(share, allowed, "{class}/{}: price it with `amount` or `pct_of_base`", a.id);
        }
    }
}

/// What a rotation leaves out, neither a companion nor the balance pins ever
/// use: 0.968 brought 96 abilities that no test of the balance saw.
#[test]
fn every_ability_is_used_by_companions_and_the_simulator_or_says_why_not() {
    let left: Vec<&str> = LEFT_TO_THE_PLAYER.iter().flat_map(|(_, ids)| ids.iter().copied()).collect();
    for (class, kit) in &test_rules().classes {
        for a in &kit.abilities {
            let used = kit.rotation.iter().any(|s| s.ability == a.id);
            assert!(
                used != left.contains(&a.id.as_str()),
                "{class}/{}: put it in the class's rotation or in LEFT_TO_THE_PLAYER, not in both",
                a.id
            );
        }
    }
}

/// An instant that breaks casts costs a moment only: with a heal or a hard
/// blow on top it must need a cast to break, or one presses nothing else.
#[test]
fn the_bell_and_the_rattle_only_answer_a_cast() {
    let r = test_rules();
    for (class, id) in [("cleric", "penitent_bell"), ("shaman", "bone_rattle")] {
        let a = r.class_ability(class, id).unwrap();
        let gear = GearSpec { ilvl: a.level, rarity: Rarity::Uncommon };
        let mut f = Fight::new(r, 3, r.combat.tick);
        f.set_space(Line);
        let me = f.add_unit(r.player_sheet(class, "human", a.level, gear, "normal").unwrap(), Side::Players, 0.);
        f.set_controlled(me, true);
        let foe = f.add_unit(r.training_dummy_sheet(a.level), Side::Mobs, 5.);
        f.set_controlled(foe, true);
        f.aggro(foe, me);
        assert!(f.use_ability(me, id, Some(foe)).is_err(), "{id} has nothing to break");
        f.use_ability(foe, "training_chant", Some(foe)).unwrap();
        f.use_ability(me, id, Some(foe)).unwrap();
        assert!(!f.unit(foe).casting(), "{id} breaks the chant");
        for _ in 0..40 {
            f.step();
            assert!(f.use_ability(me, id, Some(foe)).is_err(), "{id} went off without a cast");
        }
    }
}

#[test]
fn a_wave_starts_where_the_target_stood_before_the_knockback() {
    let r = test_rules();
    let gear = GearSpec {
        ilvl: 31,
        rarity: Rarity::Uncommon,
    };
    let mut f = Fight::new(r, 18, r.combat.tick);
    f.set_space(Line);
    let wiz = f.add_unit(
        r.player_sheet("wizard", "human", 31, gear, "normal")
            .unwrap(),
        Side::Players,
        0.,
    );
    let monster = r.mob_sheet("gnoll", Rank::Standard, 31, "normal").unwrap();
    let first = f.add_unit(monster.clone(), Side::Mobs, 1.);
    let near = f.add_unit(monster.clone(), Side::Mobs, 2.);
    let beyond = f.add_unit(monster, Side::Mobs, 9.);
    for mob in [first, near, beyond] {
        f.aggro(mob, wiz);
    }
    f.set_pool(wiz, Resource::LeyCharge, 1.);
    f.use_ability(wiz, "frozen_wake", Some(first)).unwrap();
    assert!(f.distance(wiz, first) > 5.);
    assert!(f.distance(wiz, near) > 5.);
    assert_eq!(f.distance(wiz, beyond), 9.);
}

#[test]
fn the_new_short_steps_move_the_caster_and_leave_the_mark_in_place() {
    let r = test_rules();
    for (class, name, ally, retreat, charge) in [
        ("bard", "dancing_step", false, true, None),
        ("rogue", "tumbling_escape", false, true, None),
        ("enchanter", "mirror_step", false, false, None),
        (
            "paladin",
            "to_the_rescue",
            true,
            false,
            Some(Resource::Zeal),
        ),
        (
            "shadowknight",
            "dread_leap",
            false,
            false,
            Some(Resource::Dread),
        ),
    ] {
        let level = r.class_ability(class, name).unwrap().level;
        let gear = GearSpec {
            ilvl: level,
            rarity: Rarity::Uncommon,
        };
        let sheet = r
            .player_sheet(class, "human", level, gear, "normal")
            .unwrap();
        let mut f = Fight::new(r, 18, r.combat.tick);
        f.set_space(Line);
        let user = f.add_unit(sheet.clone(), Side::Players, 0.);
        let mark = if ally {
            f.add_unit(sheet, Side::Players, 8.)
        } else {
            f.add_unit(
                r.mob_sheet("gnoll", Rank::Standard, level, "normal")
                    .unwrap(),
                Side::Mobs,
                8.,
            )
        };
        if let Some(pool) = charge {
            f.set_pool(user, pool, 1.);
        }
        let before = f.unit(mark).pos();
        let gap = f.distance(user, mark);
        f.use_ability(user, name, Some(mark)).unwrap();
        assert_eq!(f.unit(mark).pos(), before, "{name}");
        if retreat {
            assert!(f.distance(user, mark) > gap + 3., "{name}");
        } else {
            assert!(f.distance(user, mark) < gap - 3., "{name}");
        }
    }
}

#[test]
fn each_mastery_tier_changes_a_character_as_soon_as_it_opens() {
    let r = test_rules();
    for (class, c) in &r.classes {
        for path in &c.masteries {
            for tier in &path.tiers {
                let gear = GearSpec { ilvl: tier.level, rarity: Rarity::Uncommon };
                let bare = r.player_sheet(class, "human", tier.level, gear, "normal").unwrap();
                let mut after = bare.clone();
                r.apply_mastery(&mut after, class, &path.id).unwrap();
                let mut before = bare;
                before.level -= 1;
                r.apply_mastery(&mut before, class, &path.id).unwrap();
                assert!(
                    after.passives != before.passives || after.abilities != before.abilities
                        || after.augments != before.augments,
                    "{class} {} has no effect at {}", path.id, tier.level,
                );
            }
        }
    }
}
