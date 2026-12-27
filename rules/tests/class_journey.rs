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
