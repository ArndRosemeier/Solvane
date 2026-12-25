//! Everything a character can find and wear does something: plain items
//! too, and every stat an item rolls reaches the rules.

use solvane_rules::data::{Rank, Rarity, Stat};
use solvane_rules::gear::{Worn, GEAR_STATUS};
use solvane_rules::items::Slot;
use solvane_rules::world_rules::AggroInput;
use solvane_rules::ItemSpec;

use solvane_rules::test_rules as rules;

fn plain(base: &str, ilvl: u32) -> solvane_rules::Item {
    let spec = ItemSpec {
        base: base.into(),
        rarity: Rarity::Common,
        ilvl,
        region: None,
        lineage: None,
        quality: Some(1.0),
        crafted: false,
        class: None,
    };
    rules()
        .loot(&solvane_rules::LootSource::Exact(&spec), 11)
        .and_then(|d| d.one())
        .unwrap()
}

#[test]
fn everything_that_drops_does_something_even_when_plain() {
    let r = rules();
    for b in r.items.bases.iter().filter(|b| b.drops) {
        let it = plain(&b.id, 3);
        assert!(it.stats.is_empty(), "{}: ilvl 3 Common is plain", b.id);
        let does = it.weapon.is_some()
            || it.armor > 0.0
            || it.block > 0.0
            || it.light_radius > 0.0
            || r.item_property(&it).values().any(|v| *v > 0.0);
        assert!(does, "a plain {} does nothing when worn", b.id);
    }
}

#[test]
fn a_plain_reliquary_puts_its_bane_on_the_wearer() {
    let r = rules();
    let relic = plain("reliquary", 4);
    assert_eq!(relic.slot, Slot::Trinket);
    let gear = r
        .worn_gear(
            "cleric",
            &[Worn {
                item: &relic,
                durability: 100.0,
            }],
            false,
        )
        .unwrap();
    let sheet = r
        .player_sheet_with("cleric", "human", 4, &gear, "normal")
        .unwrap();
    let status = sheet
        .passives
        .iter()
        .find(|p| p.id == GEAR_STATUS)
        .expect("worn gear's fight stats are on the sheet");
    assert!(status
        .tags
        .iter()
        .any(|t| t == solvane_rules::gear::PASSIVE_TAG));
    assert!(status
        .mods
        .iter()
        .any(|m| m.stat == Stat::BaneDamagePct && m.value > 0.0));
    // Broken, it does nothing.
    let gear = r
        .worn_gear(
            "cleric",
            &[Worn {
                item: &relic,
                durability: 0.0,
            }],
            false,
        )
        .unwrap();
    assert!(gear.passives.is_empty() && gear.stats.is_empty());
}

#[test]
fn stealth_lets_a_player_come_nearer_without_sneaking() {
    let r = rules();
    let base = AggroInput {
        rank: Some(Rank::Standard),
        mob_level: 20,
        player_level: 20,
        ..Default::default()
    };
    let even = r.aggro_radius(&base);
    let quiet = AggroInput {
        stealth: 25.0,
        ..base.clone()
    };
    assert!(r.aggro_radius(&quiet) < even * 0.9);
    let lit = AggroInput {
        player_lit: true,
        ..quiet.clone()
    };
    assert_eq!(
        r.aggro_radius(&lit),
        even,
        "a lit light gives the player away"
    );
}
