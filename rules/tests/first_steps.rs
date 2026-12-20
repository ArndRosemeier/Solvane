//! A new character's first steps (Arnd, 2026-12-12): it starts with one plain
//! weapon, very low level gear has no bonuses, magic items stay special, the
//! start towns' undead and outlaws drop plain armour, and a level 1 character
//! with only its weapon still wins even fights.
use solvane_rules::data::{Rank, Rarity};
use solvane_rules::gear::Worn;
use solvane_rules::inventory::Owner;
use solvane_rules::sheet::GearSpec;
use solvane_rules::{duel_wearing, DuelSpec, Inventory, Rules};
use std::sync::OnceLock;

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../data")).unwrap())
}

fn new_character(class: &str) -> Inventory {
    let owner = Owner {
        class: class.into(),
        level: 1,
    };
    Inventory::new_character(rules(), owner, 0, 9).unwrap()
}

/// Watched red: `Inventory::starting` (the full Uncommon kit) in its place.
/// A bow class with close arms (the Ranger) also has a blade for a foe up close.
#[test]
fn a_new_character_has_only_a_plain_weapon() {
    let r = rules();
    for (class, def) in &r.classes {
        let inv = new_character(class);
        let worn = inv.worn();
        let weapons = 1 + usize::from(def.weapon.close.is_some());
        assert_eq!(worn.len(), weapons, "{class} wears {}", worn.len());
        for w in &worn {
            let it = w.item;
            assert!(it.weapon.is_some(), "{class}: {} is no weapon", it.name);
            assert_eq!(it.rarity, Rarity::Common, "{class}");
            assert!(
                it.stats.is_empty(),
                "{class}: {} has {:?}",
                it.name,
                it.stats
            );
            assert!(!it.magic, "{class}");
        }
    }
}

#[test]
fn early_weapon_rolls_beat_even_a_top_quality_starter_in_the_right_skill() {
    let r = rules();
    for (class, def) in &r.classes {
        let mut inv = new_character(class);
        inv.owner.level = 2;
        let starter = inv.worn()[0].item;
        let best = r
            .loot(
                &solvane_rules::LootSource::Exact(&solvane_rules::ItemSpec {
                    base: starter.base.clone(),
                    rarity: starter.rarity,
                    ilvl: starter.ilvl,
                    quality: Some(r.items.quality.drop[1]),
                    region: None,
                    lineage: None,
                    crafted: false,
                    class: None,
                }),
                1,
            )
            .and_then(|d| d.one())
            .unwrap();
        let best_dps = best.weapon.unwrap().dps;
        let mut ctx = r.drop_context("restless_bones", 2, false).unwrap();
        ctx.looter_class = Some(class.clone());
        let mut found = 0;
        for item in (0..256).flat_map(|seed| {
            r.loot(&solvane_rules::LootSource::Kill(&ctx), seed)
                .unwrap()
                .items
        }) {
            let Some(w) = &item.weapon else { continue };
            let kind = &r.base(&item.base).unwrap().kind;
            assert_eq!(
                r.progression.skills.weapon_skill(Some(kind)),
                Some(def.weapon.skill.as_str())
            );
            assert!(
                w.dps > best_dps && inv.is_upgrade(r, &item),
                "{class}: {item:?}"
            );
            found += 1;
            if found == 3 {
                break;
            }
        }
        assert_eq!(found, 3, "{class}");
    }
}

#[test]
fn hollow_boss_weapons_fit_the_caster_and_leave_the_named_reward_intact() {
    let r = rules();
    let mut ctx = r.drop_context("bellspindle", 4, true).unwrap();
    ctx.looter_class = Some("enchanter".into());
    ctx.first_kill = true;
    let mut weapons = 0;
    for seed in 0..64 {
        let items = r
            .loot(&solvane_rules::LootSource::Kill(&ctx), seed)
            .unwrap()
            .items;
        assert!(items
            .iter()
            .any(|i| i.seeded.as_deref() == Some("bellspindle_amulet")));
        for item in items.iter().filter(|i| i.weapon.is_some()) {
            assert_eq!(r.base(&item.base).unwrap().kind, "staff");
            assert!(item.ilvl >= 4 && item.required_level <= 4);
            weapons += 1;
        }
    }
    assert!(weapons > 0);
}

/// Watched red: `mundane.max_mob_level` 0 (a Lv 3 kill then drops magic items).
#[test]
fn the_first_levels_drop_plain_gear_and_the_starter_dead_drop_armour() {
    let r = rules();
    let (mut armour, mut kills) = (0, 0);
    for seed in 0..300u64 {
        let level = 1 + (seed % 4) as u32;
        let mut ctx = r.drop_context("restless_bones", level, false).unwrap();
        ctx.looter_class = Some("cleric".into());
        let drop = r
            .loot(&solvane_rules::LootSource::Kill(&ctx), seed)
            .unwrap();
        kills += 1;
        for it in &drop.items {
            assert_eq!(it.rarity, Rarity::Common, "{} from a Lv {level}", it.name);
            assert!(it.stats.is_empty(), "{} has {:?}", it.name, it.stats);
            if it.armor > 0.0 && it.weapon.is_none() {
                armour += 1;
                let base = r.base(&it.base).unwrap();
                assert!(r.can_use("cleric", base).unwrap(), "{}", it.name);
            }
        }
    }
    let share = armour as f32 / kills as f32;
    assert!(
        (0.25..0.5).contains(&share),
        "armour from {share:.2} of kills"
    );
}

/// Include the smallest purse at the bottom of the spread. Only the ordinary
/// owner receives it, even when a party member has a personal boss roll.
#[test]
fn humanoid_and_undead_purses_belong_to_the_ordinary_owner() {
    use solvane_rules::loot::DropShare;
    use solvane_rules::DropContext;

    let r = rules();
    for family in &r.mobs.families {
        if family.tags.iter().any(|t| t == "humanoid" || t == "undead") {
            let ctx = DropContext::new(1, Rank::Minion, &family.id);
            for seed in 0..32 {
                assert!(
                    r.loot(&solvane_rules::LootSource::Kill(&ctx), seed)
                        .unwrap()
                        .coin
                        > 0,
                    "{}",
                    family.id
                );
            }
        }
    }
    for (id, level) in [
        ("restless_bones", 1),
        ("cliff_bandit_footpad", 1),
        ("terrace_robber", 1),
        ("grave_wisp", 5),
        ("redjaw_pup", 8),
        ("war_chief_ironmaw", 1),
    ] {
        let mut ctx = r.drop_context(id, level, false).unwrap();
        let coin = r
            .loot(&solvane_rules::LootSource::Kill(&ctx), 17)
            .unwrap()
            .coin;
        assert!(coin > 0, "{id}");
        ctx.share = DropShare::OrdinaryOnly;
        assert_eq!(
            r.loot(&solvane_rules::LootSource::Kill(&ctx), 17)
                .unwrap()
                .coin,
            coin,
            "{id}"
        );
        ctx.share = DropShare::SeededOnly;
        let personal = r.loot(&solvane_rules::LootSource::Kill(&ctx), 17).unwrap();
        assert_eq!(personal.coin, 0, "{id}");
        assert!(personal.trophies.is_empty(), "{id}");
    }
}

/// Starter vermin usually leave a pelt. More trophies must not mean a purse
/// or an increased chance of equipment.
#[test]
fn wharf_rats_pay_in_pelts_and_rarely_carry_keepsakes() {
    let r = rules();
    let ctx = r.drop_context("wharf_rat", 1, false).unwrap();
    let (mut pelts, mut gear) = (0, 0);
    for seed in 0..200 {
        let drop = r
            .loot(&solvane_rules::LootSource::Kill(&ctx), seed)
            .unwrap();
        assert_eq!(drop.coin, 0);
        if let Some(value) = drop.trophies.first() {
            assert_eq!(r.trophy(&ctx.family, *value).name, "Pelt");
            pelts += 1;
        }
        assert!(drop.bags.is_empty());
        for item in &drop.items {
            use solvane_rules::items::Slot;
            assert!(matches!(
                r.base(&item.base).unwrap().slot,
                Slot::Ring | Slot::Trinket
            ));
        }
        gear += drop.items.len();
    }
    assert!(pelts >= 160, "only {pelts} pelts in 200 kills");
    assert!(gear <= 8, "{gear} keepsakes in 200 kills");
}

/// Magic (Uncommon and better) is a small share of what ordinary mobs drop.
/// Watched red: the old standard odds (common 0.62).
#[test]
fn magic_items_are_rare_from_ordinary_mobs() {
    let r = rules();
    for (rank, most) in [(Rank::Minion, 0.1), (Rank::Standard, 0.2)] {
        let odds = &r.loot.ranks[&rank].rarity;
        let total: f32 = odds.values().sum();
        let magic = 1.0 - odds[&Rarity::Common] / total;
        assert!(
            magic <= most,
            "{rank:?}: {magic:.2} of item drops are magic"
        );
    }
}

/// Every class at level 1 with only its starting weapon beats an even
/// Standard humanoid most of the time. Watched red: mobs.json fledgling hp
/// and damage 1.0 (warriors and paladins then win almost never).
#[test]
#[ignore = "slow: 140 duels, over the 100 ms fast-test limit in a debug build"]
fn a_level_one_character_with_only_a_weapon_wins_even_fights() {
    let r = rules();
    let (mut sum, mut n) = (0.0, 0);
    for class in r.classes.keys() {
        let inv = new_character(class);
        let worn: Vec<Worn> = inv.worn();
        let gear = r.worn_gear(class, &worn, false).unwrap();
        let mut wins = 0;
        let runs = 10;
        for i in 0..runs {
            let spec = DuelSpec {
                class: class.clone(),
                race: "human".into(),
                level: 1,
                gear: GearSpec {
                    ilvl: 1,
                    rarity: Rarity::Common,
                },
                family: "humanoid".into(),
                rank: Rank::Standard,
                mob_level: 1,
                distance: 20.0,
                difficulty: "normal".into(),
                room: None,
                add_after: None,
                augments: Default::default(),
                seed: 1000 + i,
                log: false,
                aspects: vec![],
                mastery: None,
                boss: None,
            };
            wins += duel_wearing(r, &spec, &gear).unwrap().won as u32;
        }
        let rate = wins as f32 / runs as f32;
        assert!(rate >= 0.6, "{class} wins {:.0}% at level 1", rate * 100.0);
        sum += rate;
        n += 1;
    }
    let avg = sum / n as f32;
    assert!(
        avg >= 0.85,
        "the classes win {:.0}% on average",
        avg * 100.0
    );
}
