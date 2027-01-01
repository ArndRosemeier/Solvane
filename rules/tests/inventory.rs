//! The inventory seam (`Inventory::apply(ItemOp)`) and the sheet built from
//! worn items. Each test was watched failing once before it was trusted.

use solvane_rules::data::Rarity;
use solvane_rules::gear::Worn;
use solvane_rules::inventory::{
    coin_text, paperdoll_index, BagDef, Goods, Owner, Refusal, Thing, MAIN_HAND, OFF_HAND,
};
use solvane_rules::items::Slot;
use solvane_rules::{GearSpec, Inventory, ItemOp, ItemSpec, Loc};

use solvane_rules::test_rules as rules;

fn owner(class: &str, level: u32) -> Owner {
    Owner {
        class: class.into(),
        level,
    }
}

fn item(base: &str, ilvl: u32, seed: u64) -> Thing {
    let spec = ItemSpec {
        base: base.into(),
        craft: None,
        rarity: Rarity::Uncommon,
        ilvl,
        region: None,
        lineage: None,
        quality: Some(1.0),
        crafted: false,
        class: None,
    };
    Thing::Gear(Box::new(rules().loot(&solvane_rules::LootSource::Exact(&spec), seed).and_then(|d| d.one()).unwrap()))
}

fn sheet(inv: &Inventory, fractured: bool) -> solvane_rules::Sheet {
    let r = rules();
    let g = r
        .worn_gear(&inv.owner.class, &inv.worn(), fractured)
        .unwrap();
    r.player_sheet_with(&inv.owner.class, "human", inv.owner.level, &g, "normal")
        .unwrap()
}

#[test]
fn starting_kit_is_worn_and_makes_the_sheet() {
    let r = rules();
    let inv = Inventory::starting(r, owner("paladin", 10), 0, Rarity::Common, 7).unwrap();
    let main = inv.worn_at(MAIN_HAND).expect("a weapon");
    assert!(main.thing.gear().unwrap().weapon.is_some());
    assert!(
        inv.worn_at(OFF_HAND).unwrap().thing.gear().unwrap().block > 0.0,
        "paladins start with a shield"
    );
    assert!(inv.worn_at(paperdoll_index(Slot::Chest)).is_some());
    let bare = Inventory::new(r, owner("paladin", 10), 0);
    let (dressed, naked) = (sheet(&inv, false), sheet(&bare, false));
    assert!(
        dressed.armor > naked.armor * 5.0,
        "armour {} vs {}",
        dressed.armor,
        naked.armor
    );
    assert!(dressed.weapon_dps > naked.weapon_dps);
    assert!(
        dressed.tags.contains(&"shield".to_string()) && !naked.tags.contains(&"shield".to_string())
    );
    assert_eq!(dressed.attrs, naked.attrs, "plain gear raises nothing");
}

#[test]
fn equip_checks_slot_class_and_level() {
    let r = rules();
    let mut inv = Inventory::new(r, owner("paladin", 10), 0);
    inv.apply(
        r,
        ItemOp::Take {
            thing: item("dagger", 10, 1),
            count: 1,
        },
    )
    .unwrap();
    inv.apply(
        r,
        ItemOp::Take {
            thing: item("plate_chest", 30, 2),
            count: 1,
        },
    )
    .unwrap();
    inv.apply(
        r,
        ItemOp::Take {
            thing: item("plate_head", 8, 3),
            count: 1,
        },
    )
    .unwrap();
    assert_eq!(
        inv.apply(r, ItemOp::Equip { from: Loc::Pack(0) }),
        Err(Refusal::CannotUse)
    );
    assert!(matches!(
        inv.apply(r, ItemOp::Equip { from: Loc::Pack(1) }),
        Err(Refusal::NeedsLevel(_))
    ));
    assert_eq!(
        inv.apply(
            r,
            ItemOp::Move {
                from: Loc::Pack(2),
                to: Loc::Worn(paperdoll_index(Slot::Feet))
            }
        ),
        Err(Refusal::WrongSlot)
    );
    let done = inv.apply(r, ItemOp::Equip { from: Loc::Pack(2) }).unwrap();
    assert!(done.worn_changed);
    assert!(inv.get(Loc::Pack(2)).is_none());
    let head = paperdoll_index(Slot::Head);
    assert!(inv.worn_at(head).is_some());
    inv.apply(r, ItemOp::Unequip { slot: head }).unwrap();
    assert!(inv.worn_at(head).is_none());
    assert!(
        inv.get(Loc::Pack(2)).is_some(),
        "unequip goes to the first free cell"
    );
}

#[test]
fn preview_follows_the_free_finger_and_both_hands() {
    let r = rules();
    let mut inv = Inventory::new(r, owner("warrior", 20), 0);
    for (i, base) in ["band", "signet", "sword_1h", "kite_shield"].iter().enumerate() {
        inv.apply(r, ItemOp::Take { thing: item(base, 15, i as u64), count: 1 }).unwrap();
        inv.apply(r, ItemOp::Equip { from: Loc::Pack(0) }).unwrap();
        if i == 0 {
            assert_eq!(inv.replaced_by(Slot::Ring), [None, None]);
        }
    }
    assert_eq!(inv.replaced_by(Slot::Ring)[0], inv.worn_at(paperdoll_index(Slot::Ring)));
    assert_eq!(inv.replaced_by(Slot::TwoHand), [inv.worn_at(MAIN_HAND), inv.worn_at(OFF_HAND)]);
}

#[test]
fn two_hander_and_shield_never_together() {
    let r = rules();
    let mut inv = Inventory::new(r, owner("warrior", 20), 0);
    inv.apply(
        r,
        ItemOp::Take {
            thing: item("kite_shield", 15, 1),
            count: 1,
        },
    )
    .unwrap();
    inv.apply(
        r,
        ItemOp::Take {
            thing: item("greatsword", 15, 2),
            count: 1,
        },
    )
    .unwrap();
    inv.apply(r, ItemOp::Equip { from: Loc::Pack(0) }).unwrap();
    inv.apply(r, ItemOp::Equip { from: Loc::Pack(1) }).unwrap();
    assert_eq!(
        inv.worn_at(MAIN_HAND).unwrap().thing.gear().unwrap().slot,
        Slot::TwoHand
    );
    assert!(
        inv.worn_at(OFF_HAND).is_none(),
        "the shield went back to the bag"
    );
    assert!(inv
        .cells()
        .iter()
        .any(|(_, s)| s.is_some_and(|s| s.thing.gear().is_some_and(|i| i.block > 0.0))));
    // And the other way: the shield pushes the two-hander out.
    assert_eq!(inv.replaced_by(Slot::OffHand), [None, inv.worn_at(MAIN_HAND)]);
    let at = inv.cells().iter().find(|(_, s)| s.is_some()).unwrap().0;
    inv.apply(r, ItemOp::Equip { from: at }).unwrap();
    assert!(inv.worn_at(MAIN_HAND).is_none());
    assert!(inv.worn_at(OFF_HAND).is_some());
    // Paladins cannot dual-wield; rogues can.
    let mut pal = Inventory::new(r, owner("paladin", 20), 0);
    pal.apply(
        r,
        ItemOp::Take {
            thing: item("sword_1h", 15, 3),
            count: 1,
        },
    )
    .unwrap();
    assert_eq!(
        pal.apply(
            r,
            ItemOp::Move {
                from: Loc::Pack(0),
                to: Loc::Worn(OFF_HAND)
            }
        ),
        Err(Refusal::NoDualWield)
    );
    let mut rogue = Inventory::new(r, owner("rogue", 20), 0);
    rogue
        .apply(
            r,
            ItemOp::Take {
                thing: item("dagger", 15, 4),
                count: 1,
            },
        )
        .unwrap();
    rogue
        .apply(
            r,
            ItemOp::Move {
                from: Loc::Pack(0),
                to: Loc::Worn(OFF_HAND),
            },
        )
        .unwrap();
}

#[test]
fn loot_stacks_fills_and_refuses_whole() {
    let r = rules();
    let mut inv = Inventory::new(r, owner("ranger", 10), 0);
    let fang = Thing::Goods(r.trophy("gnoll", 12));
    if let Thing::Goods(g) = &fang {
        assert_eq!(g.name, "Gnoll Fang");
    }
    inv.apply(
        r,
        ItemOp::Take {
            thing: fang.clone(),
            count: 25,
        },
    )
    .unwrap();
    assert_eq!(
        inv.get(Loc::Pack(0)).unwrap().count,
        20,
        "trophies stack to 20"
    );
    assert_eq!(inv.get(Loc::Pack(1)).unwrap().count, 5);
    inv.apply(
        r,
        ItemOp::Take {
            thing: fang.clone(),
            count: 3,
        },
    )
    .unwrap();
    assert_eq!(
        inv.get(Loc::Pack(1)).unwrap().count,
        8,
        "onto the open stack first"
    );
    for i in 0..14 {
        inv.apply(
            r,
            ItemOp::Take {
                thing: item("band", 10, 100 + i),
                count: 1,
            },
        )
        .unwrap();
    }
    let before = inv.clone();
    assert_eq!(
        inv.apply(
            r,
            ItemOp::Take {
                thing: fang.clone(),
                count: 40
            }
        ),
        Err(Refusal::NoRoom)
    );
    assert_eq!(inv, before, "a refused op changes nothing");
    // A bag adds room.
    let bag = Thing::Bag(BagDef {
        name: "Hide Satchel".into(),
        slots: 8,
        rarity: None,
        value: 50,
        weight: 1.0,
    });
    inv.apply(
        r,
        ItemOp::Destroy {
            from: Loc::Pack(15),
        },
    )
    .unwrap();
    inv.apply(
        r,
        ItemOp::Take {
            thing: bag,
            count: 1,
        },
    )
    .unwrap();
    inv.apply(
        r,
        ItemOp::Move {
            from: Loc::Pack(15),
            to: Loc::BagSlot(0),
        },
    )
    .unwrap();
    assert_eq!(inv.cells().len(), 16 + 8);
    inv.apply(
        r,
        ItemOp::Take {
            thing: fang,
            count: 40,
        },
    )
    .unwrap();
    assert_eq!(
        inv.apply(
            r,
            ItemOp::Move {
                from: Loc::BagSlot(0),
                to: Loc::Pack(15)
            }
        ),
        Err(Refusal::BagNotEmpty)
    );
}

#[test]
fn coin_buy_sell_repair_and_death() {
    let r = rules();
    let mut inv = Inventory::starting(r, owner("warrior", 12), 0, Rarity::Common, 3).unwrap();
    let sword = item("sword_1h", 12, 9);
    assert!(matches!(
        inv.apply(
            r,
            ItemOp::Buy {
                thing: sword.clone(),
                count: 1,
                price: 500
            }
        ),
        Err(Refusal::NoCoin(500))
    ));
    inv.apply(r, ItemOp::Coin(1_234)).unwrap();
    assert_eq!(coin_text(inv.coin()), "12 silver · 34 copper");
    inv.apply(
        r,
        ItemOp::Buy {
            thing: sword,
            count: 1,
            price: 500,
        },
    )
    .unwrap();
    assert_eq!(inv.coin(), 734);
    inv.apply(
        r,
        ItemOp::Sell {
            from: Loc::Pack(0),
            count: 1,
            price: 125,
        },
    )
    .unwrap();
    assert_eq!(inv.coin(), 859);
    assert!(inv.get(Loc::Pack(0)).is_none());

    let full = sheet(&inv, false);
    for _ in 0..10 {
        inv.apply(r, ItemOp::DeathWear).unwrap();
    }
    let chest = Loc::Worn(paperdoll_index(Slot::Chest));
    assert_eq!(inv.get(chest).unwrap().durability, 0.0);
    let broken = sheet(&inv, false);
    assert!(
        broken.armor < full.armor * 0.2,
        "broken items give nothing: {} vs {}",
        broken.armor,
        full.armor
    );
    let cost = inv.repair_cost(r, chest);
    let value = inv.get(chest).unwrap().thing.value();
    assert_eq!(
        cost,
        (value as f32 * 0.2).ceil() as u64,
        "a broken item costs 20% of its value"
    );
    inv.apply(r, ItemOp::Coin(1_000_000)).unwrap();
    inv.apply(r, ItemOp::RepairAll).unwrap();
    assert_eq!(sheet(&inv, false).armor, full.armor);
    let echo = sheet(&inv, true);
    assert!(
        (echo.weapon_dps / full.weapon_dps - 0.8).abs() < 1e-4,
        "the death echo takes 20%"
    );
}

#[test]
fn inventory_survives_a_save() {
    let r = rules();
    let mut inv = Inventory::starting(r, owner("rogue", 14), 1 << 40, Rarity::Common, 11).unwrap();
    inv.apply(
        r,
        ItemOp::Take {
            thing: Thing::Goods(r.trophy("beast", 3)),
            count: 4,
        },
    )
    .unwrap();
    let text = serde_json::to_string(&inv).unwrap();
    let back: Inventory = serde_json::from_str(&text).unwrap();
    assert_eq!(back, inv);
    assert!(back.find(back.worn_at(MAIN_HAND).unwrap().id).is_some());
    let _ = Goods {
        id: String::new(),
        name: String::new(),
        kind: "trophy".into(),
        value: 0,
        weight: 0.0,
    };
}

/// The sheet built from real items must stay where the simulator's gear
/// model puts it, or the balance work stops being true in the game. A full
/// kit rolled for each class at its level (Uncommon) against the model kit.
/// Watched red: worn_gear summing the off-hand weapon at full DPS.
#[test]
#[ignore = "slow: over a second here, over the 100 ms fast-test limit"]
fn pin_worn_kit_matches_the_gear_model() {
    let r = rules();
    for lv in [20u32, 40] {
        // (A class with many other stats to its taste gets fewer attributes, so they are judged together.)
        let (mut all, mut modelled) = (0.0, 0.0);
        for class in r.classes.keys() {
            let m = r
                .model_gear(
                    class,
                    lv,
                    GearSpec {
                        ilvl: lv,
                        rarity: Rarity::Uncommon,
                    },
                )
                .unwrap();
            // (Less than half of a usual kit is magic, and each such piece raises one thing.)
            let n = 200;
            let (mut attrs, mut body_armor, mut dps) = (0.0, 0.0, 0.0);
            for s in 0..n {
                let kit = r.loot(&solvane_rules::LootSource::Kit { class, ilvl: lv, rarity: Rarity::Uncommon }, s).map(|d| d.items).unwrap();
                let worn: Vec<Worn> = kit
                    .iter()
                    .filter(|i| i.block == 0.0)
                    .map(|i| Worn {
                        item: i,
                        durability: 100.0,
                    })
                    .collect();
                let g = r.worn_gear(class, &worn, false).unwrap();
                attrs += g.attrs.values().sum::<f32>();
                // A cloak's little armour comes on top of the set the model counts, as a shield's does.
                let cloak = kit.iter().find(|i| i.slot == Slot::Cloak).map_or(0.0, |i| i.armor);
                body_armor += g.armor - cloak;
                dps += g.weapon_dps;
            }
            let n = n as f32;
            let model_attrs: f32 = m.attrs.values().sum();
            let near = |got: f32, want: f32, tol: f32| (got / want - 1.0).abs() < tol;
            eprintln!("L{lv} {class}: attributes {:.0} vs model {model_attrs:.0}", attrs / n);
            assert!(near(attrs / n, model_attrs, 0.3), "L{lv} {class}: see above");
            all += attrs / n;
            modelled += model_attrs;
            assert!(
                near(body_armor / n, m.armor, 0.10),
                "L{lv} {class}: armour {:.0} vs model {:.0}",
                body_armor / n,
                m.armor
            );
            assert!(
                near(dps / n, m.weapon_dps, 0.06),
                "L{lv} {class}: weapon DPS {:.1} vs model {:.1}",
                dps / n,
                m.weapon_dps
            );
        }
        assert!((all / modelled - 1.0).abs() < 0.12, "L{lv}: attributes {all:.0} vs model {modelled:.0}");
    }
}

#[test]
fn equipping_swaps_the_fighters_sheet() {
    use solvane_rules::{Fight, Side};
    let r = rules();
    let bare = Inventory::new(r, owner("paladin", 10), 0);
    let dressed = Inventory::starting(r, owner("paladin", 10), 0, Rarity::Mythic, 7).unwrap();
    let mut f = Fight::new(r, 1, 0.05);
    let me = f.add_unit(sheet(&bare, false), Side::Players, 0.0);
    let before = f.max_hp(me);
    f.set_sheet(me, sheet(&dressed, false));
    assert!(f.max_hp(me) > before, "gear adds health");
    assert!(
        (f.unit(me).hp() - f.max_hp(me)).abs() < 1e-3,
        "full health stays full"
    );
    assert!(f.unit(me).sheet().armor > 0.0);
}

#[test]
fn a_new_bag_goes_on_the_back_and_its_things_survive_a_save() {
    let r = rules();
    let mut inv = Inventory::new(r, owner("warrior", 12), 0);
    let bag = Thing::Bag(r.loot_bag(Rarity::Rare, 12).unwrap());
    let done = inv
        .apply(
            r,
            ItemOp::Take {
                thing: bag,
                count: 1,
            },
        )
        .unwrap();
    assert_eq!(inv.wear_bag(r, done.added.unwrap()), Some(0));
    assert_eq!(inv.cells().len(), 16 + 12);
    for seed in 0..17 {
        inv.apply(
            r,
            ItemOp::Take {
                thing: item("sword_1h", 12, seed),
                count: 1,
            },
        )
        .unwrap();
    }
    assert!(
        inv.get(Loc::Bag { bag: 0, cell: 0 }).is_some(),
        "the 17th went into the bag"
    );
    let back: Inventory = serde_json::from_str(&serde_json::to_string(&inv).unwrap()).unwrap();
    assert_eq!(back, inv, "the bag and what it holds come back from a save");
    // Every slot taken: a new bag stays in its cell.
    let mut inv = Inventory::new(r, owner("warrior", 12), 0);
    for _ in 0..5 {
        let d = inv
            .apply(
                r,
                ItemOp::Take {
                    thing: Thing::Bag(r.vendor_bag(12).unwrap()),
                    count: 1,
                },
            )
            .unwrap();
        inv.wear_bag(r, d.added.unwrap());
    }
    assert_eq!(inv.cells().len(), 16 + 4 * 8);
    assert!(inv
        .get(Loc::Pack(0))
        .is_some_and(|s| matches!(s.thing, Thing::Bag(_))));
}

#[test]
fn every_character_carries_a_home_stone_and_old_saves_get_theirs() {
    let r = rules();
    let mut inv = Inventory::new_character(r, owner("warrior", 1), 0, 3).unwrap();
    assert!(inv.has_home_stone(), "a new character has one");
    assert!(!inv.grant_home_stone(), "a second one is never given");
    // An inventory saved before the stone existed has none until it loads.
    let mut json = serde_json::to_value(&inv).unwrap();
    json.as_object_mut().unwrap().remove("home_stone");
    let mut old: Inventory = serde_json::from_value(json).unwrap();
    assert!(!old.has_home_stone());
    assert!(old.grant_home_stone());
    let back: Inventory = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
    assert!(back.has_home_stone(), "and keeps it through the next save");
    assert!(inv.to_save().has_home_stone());
}

#[test]
fn a_keepsake_is_given_once_and_stays_in_every_save() {
    use solvane_rules::quests::Keepsake;
    let r = rules();
    let mut inv = Inventory::new_character(r, owner("warrior", 1), 0, 3).unwrap();
    assert!(!inv.has_dungeonometer(), "nobody starts with one");
    // A character saved before there was such a thing.
    let mut json = serde_json::to_value(&inv).unwrap();
    for kept in ["dungeonometer", "loom_key"] {
        json.as_object_mut().unwrap().remove(kept);
    }
    let old: Inventory = serde_json::from_value(json).unwrap();
    assert!(!old.has_dungeonometer());
    assert!(inv.grant(Keepsake::Dungeonometer));
    assert!(!inv.grant(Keepsake::Dungeonometer), "a second one is never given");
    assert!(!old.has_loom_key());
    assert!(inv.grant(Keepsake::LoomKey) && !inv.grant(Keepsake::LoomKey));
    let back: Inventory = serde_json::from_str(&serde_json::to_string(&inv.to_save()).unwrap()).unwrap();
    assert!(back.has_dungeonometer() && back.has_loom_key());
}

/// Arnd (2026-12-18): pelts from wolves of different levels lay in separate cells. One
/// family's trophies stack whatever they are worth, the stack keeps their worth, and a pelt
/// from a save made before (value in the id) joins the stack too.
#[test]
fn trophies_of_one_family_stack_across_levels_and_keep_their_worth() {
    let r = rules();
    let mut inv = Inventory::new(r, owner("ranger", 10), 0);
    let take = |inv: &mut Inventory, g: Goods, count| {
        inv.apply(
            r,
            ItemOp::Take {
                thing: Thing::Goods(g),
                count,
            },
        )
        .unwrap();
    };
    take(&mut inv, r.trophy("beast", 10), 1);
    take(&mut inv, r.trophy("beast", 20), 1);
    let old = Goods {
        id: "trophy_beast_30".into(),
        ..r.trophy("beast", 30)
    };
    take(&mut inv, old, 1);
    let pelts = inv.get(Loc::Pack(0)).unwrap();
    assert_eq!(pelts.count, 3, "three pelts, one stack");
    assert_eq!(pelts.thing.value(), 20, "worth what the three were worth");
    assert!(inv.get(Loc::Pack(1)).is_none());

    // A cat's pelt is another trophy and keeps its own cell.
    take(&mut inv, r.trophy("feline", 20), 1);
    assert_eq!(inv.get(Loc::Pack(1)).unwrap().thing.name(), "Cat Pelt");
    assert_eq!(inv.get(Loc::Pack(0)).unwrap().count, 3);

    // Split off and dropped back, a pelt joins the stack again.
    inv.apply(
        r,
        ItemOp::Split {
            from: Loc::Pack(0),
            count: 1,
            to: Loc::Pack(5),
        },
    )
    .unwrap();
    take(&mut inv, r.trophy("beast", 2), 1);
    inv.apply(
        r,
        ItemOp::Move {
            from: Loc::Pack(5),
            to: Loc::Pack(0),
        },
    )
    .unwrap();
    let pelts = inv.get(Loc::Pack(0)).unwrap();
    assert_eq!(pelts.count, 4);
    assert_eq!(
        pelts.thing.value(),
        16,
        "(20 + 20 + 2 + 20) / 4 = 15.5, rounded"
    );
    assert!(inv.get(Loc::Pack(5)).is_none());
}

/// Arnd (2026-12-18): only behaviour decides what stacks. Runes found at levels 12 and 18 are
/// of one rune level, so they do the same: they stack and stay runes of their grade and
/// level. A rune of another grade or rune level does not.
#[test]
fn runes_that_do_the_same_stack_whatever_they_are_worth() {
    let r = rules();
    let mut inv = Inventory::new(r, owner("wizard", 30), 0);
    let take = |inv: &mut Inventory, g: Goods| {
        inv.apply(r, ItemOp::Take { thing: Thing::Goods(g), count: 1 }).unwrap();
    };
    let low = r.graded_rune("searing", 12, Rarity::Rare).unwrap();
    let high = r.graded_rune("searing", 18, Rarity::Rare).unwrap();
    assert_ne!(low.value, high.value, "worth more higher up");
    take(&mut inv, low.clone());
    take(&mut inv, high.clone());
    let s = inv.get(Loc::Pack(0)).unwrap();
    assert_eq!(s.count, 2, "one stack");
    let Thing::Goods(g) = &s.thing else { panic!("goods") };
    assert_eq!(g.value, (low.value + high.value).div_ceil(2));
    assert_eq!(r.rune_make(g), r.rune_make(&low), "still a rare rune of its level");
    assert_eq!(r.rune_pick(g).and_then(|p| r.pick_rune(&p)).as_ref(), Some(g), "set and taken out, the same rune");
    take(&mut inv, r.graded_rune("searing", 12, Rarity::Uncommon).unwrap());
    assert_eq!(inv.get(Loc::Pack(1)).unwrap().count, 1, "another grade, another stack");
    take(&mut inv, r.graded_rune("searing", 30, Rarity::Rare).unwrap());
    assert_eq!(inv.get(Loc::Pack(2)).unwrap().count, 1, "another rune level, another stack");
}

/// Arnd (2026-12-21): anybody wears an item up to 5 levels above them, and
/// things made under the older, stricter rule follow as they load.
#[test]
fn anybody_wears_an_item_five_levels_above_them_and_old_items_follow() {
    let r = rules();
    let mut inv = Inventory::new(r, owner("warrior", 10), 0);
    for (n, ilvl) in [15, 16].into_iter().enumerate() {
        let thing = item("plate_head", ilvl, n as u64);
        inv.apply(r, ItemOp::Take { thing, count: 1 }).unwrap();
    }
    assert!(matches!(
        inv.apply(r, ItemOp::Equip { from: Loc::Pack(1) }),
        Err(Refusal::NeedsLevel(11))
    ));
    assert!(inv.apply(r, ItemOp::Equip { from: Loc::Pack(0) }).is_ok());
    // An item saved when it asked for its item level less one.
    let mut old = item("plate_head", 15, 7);
    if let Thing::Gear(i) = &mut old {
        i.required_level = 14;
    }
    let mut saved = Inventory::new(r, owner("warrior", 10), 0);
    saved.apply(r, ItemOp::Take { thing: old, count: 1 }).unwrap();
    saved.refresh_requirements(r);
    assert!(saved.apply(r, ItemOp::Equip { from: Loc::Pack(0) }).is_ok());
}
