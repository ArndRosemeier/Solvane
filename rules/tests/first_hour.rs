//! First-return rewards use the same equipment and budget checks as ordinary gear.
use solvane_rules::data::{Rarity, WeaponStyle};
use solvane_rules::inventory::{paperdoll_index, Owner, Thing};
use solvane_rules::items::Slot;
use solvane_rules::{Inventory, ItemOp, Rules};
use std::sync::OnceLock;

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../data")).unwrap())
}

fn starting(class: &str, level: u32) -> Inventory {
    Inventory::starting(
        rules(),
        Owner {
            class: class.into(),
            level,
        },
        0,
        Rarity::Uncommon,
        42,
    )
    .unwrap()
}

#[test]
fn first_return_equips_an_upgrade_of_the_right_kind_for_every_class() {
    let rules = rules();
    for (class, def) in &rules.classes {
        let mut inv = starting(class, 1);
        let before = rules.worn_gear(class, &inv.worn(), false).unwrap();
        let reward = rules.first_upgrade(&inv, 17).unwrap().unwrap();
        assert_eq!(
            Some(&reward),
            rules.first_upgrade(&inv, 17).unwrap().as_ref()
        );
        assert!(inv.is_upgrade(rules, &reward), "{class}");
        let slot = if def.attribute_profile == "caster" {
            Slot::Chest
        } else if def.weapon.style == WeaponStyle::Ranged {
            Slot::Ranged
        } else {
            Slot::MainHand
        };
        let index = paperdoll_index(slot);
        let old = inv.worn_at(index).unwrap().thing.gear().unwrap();
        assert_eq!(reward.base, old.base, "{class}");
        let id = inv
            .apply(
                rules,
                ItemOp::Take {
                    thing: Thing::Gear(Box::new(reward)),
                    count: 1,
                },
            )
            .unwrap()
            .added
            .unwrap();
        inv.apply(
            rules,
            ItemOp::Equip {
                from: inv.find(id).unwrap(),
            },
        )
        .unwrap();
        let after = rules.worn_gear(class, &inv.worn(), false).unwrap();
        if slot == Slot::Chest {
            assert!(after.armor > before.armor, "{class}");
        } else {
            assert!(after.weapon_dps > before.weapon_dps, "{class}");
        }
        let next = rules.first_upgrade(&inv, 18).unwrap().unwrap();
        assert_ne!(paperdoll_index(next.slot), index, "{class}");
    }
    let veteran = starting("ranger", 12);
    assert_eq!(rules.first_upgrade(&veteran, 17).unwrap(), None);
}

#[test]
fn upgrade_marker_obeys_budget_and_eligibility() {
    let rules = rules();
    let inv = starting("warrior", 1);
    let mut prize = rules.first_upgrade(&inv, 4).unwrap().unwrap();
    let old = inv
        .worn_at(paperdoll_index(prize.slot))
        .unwrap()
        .thing
        .gear()
        .unwrap();
    prize.budget = old.budget * 1.02;
    assert!(!inv.is_upgrade(rules, &prize));
    prize.budget += 0.01;
    assert!(inv.is_upgrade(rules, &prize));
    prize.required_level = 2;
    assert!(!inv.is_upgrade(rules, &prize));
    let robe = starting("wizard", 1);
    let plate = inv
        .worn_at(paperdoll_index(Slot::Chest))
        .unwrap()
        .thing
        .gear()
        .unwrap();
    assert!(!robe.is_upgrade(rules, plate));
}
