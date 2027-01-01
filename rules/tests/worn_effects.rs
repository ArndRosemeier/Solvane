//! Everything a character can find and wear does something, a plain item without
//! any bonus, and every stat an item rolls reaches the rules.

use solvane_rules::data::{Rank, Rarity, Stat};
use solvane_rules::gear::{Worn, GEAR_STATUS};
use solvane_rules::items::{ItemStat, Slot};
use solvane_rules::world_rules::AggroInput;
use solvane_rules::ItemSpec;

use solvane_rules::test_rules as rules;

fn made(base: &str, rarity: Rarity, ilvl: u32, seed: u64) -> Result<solvane_rules::Item, solvane_rules::LoadError> {
    let spec = ItemSpec {
        base: base.into(),
        craft: None,
        rarity,
        ilvl,
        region: None,
        lineage: None,
        quality: Some(1.0),
        crafted: false,
        class: None,
    };
    rules().loot(&solvane_rules::LootSource::Exact(&spec), seed).and_then(|d| d.one())
}

/// Arnd, 2027-01-01: "Mundane items still have boni. I think that should not be the case."
/// What would do nothing without one (a ring) is never plain.
/// Watched red: an amulet without the check in `assemble`, and a cloak without `armor`.
#[test]
fn a_plain_piece_has_no_bonus_and_what_would_do_nothing_is_never_plain() {
    let r = rules();
    for b in r.items.bases.iter().filter(|b| b.drops) {
        for rarity in [Rarity::Worn, Rarity::Common] {
            let Ok(it) = made(&b.id, rarity, 3, 11) else {
                let magic = made(&b.id, Rarity::Uncommon, 3, 11).unwrap();
                assert_eq!(magic.stats.len(), 1, "{}", b.id);
                assert!(b.weapon.is_none() && b.armor_weight.is_none() && b.shield.is_none(), "{}", b.id);
                continue;
            };
            let does = it.weapon.is_some() || it.armor > 0.0 || it.block > 0.0 || it.light_radius > 0.0;
            assert!(does, "a plain {} does nothing when worn", b.id);
            assert!(it.stats.is_empty() && it.aspect.is_none(), "{}", b.id);
            // Worn, it adds nothing but what it is: a caster's weapon its spell power.
            let gear = r.worn_gear("wizard", &[Worn { item: &it, durability: 100.0 }], false).unwrap();
            let caster = b.weapon.as_ref().is_some_and(|w| w.spell_power > 0.0);
            let adds: Vec<_> = gear.stats.keys().copied().collect();
            assert_eq!(adds, if caster { vec![ItemStat::SpellPower] } else { vec![] }, "{}", b.id);
            assert!(gear.attrs.values().all(|v| *v == 0.0), "{}", b.id);
        }
    }
}

#[test]
fn magic_likes_to_raise_what_its_kind_of_thing_is_for() {
    let pierces = |base: &str| {
        let raises = |seed| made(base, Rarity::Uncommon, 30, seed).unwrap().stats.contains_key(&ItemStat::ArmorPenPct);
        (0..200).filter(|s| raises(*s)).count()
    };
    let (quiver, totem) = (pierces("quiver"), pierces("primal_totem"));
    assert!(quiver > 80 && totem < 40, "a quiver {quiver}, a totem {totem} of 200");
}

#[test]
fn a_reliquary_puts_its_bane_on_the_wearer() {
    let r = rules();
    let relic = (0..2000).map(|s| made("reliquary", Rarity::Uncommon, 30, s).unwrap())
        .find(|i| i.stats.contains_key(&ItemStat::UndeadBanePct)).expect("a bane now and then");
    assert_eq!(relic.slot, Slot::Trinket);
    let gear = r
        .worn_gear("cleric", &[Worn { item: &relic, durability: 100.0 }], false)
        .unwrap();
    let sheet = r
        .player_sheet_with("cleric", "human", 4, &gear, "normal")
        .unwrap();
    let status = sheet
        .passives
        .iter()
        .find(|p| p.id == GEAR_STATUS)
        .expect("worn gear's fight stats are on the sheet");
    assert!(status.tags.iter().any(|t| t == solvane_rules::gear::PASSIVE_TAG));
    assert!(status
        .mods
        .iter()
        .any(|m| m.stat == Stat::BaneDamagePct && m.value > 0.0));
    // Broken, it does nothing.
    let gear = r
        .worn_gear("cleric", &[Worn { item: &relic, durability: 0.0 }], false)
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
    assert_eq!(r.aggro_radius(&lit), even, "a lit light gives the player away");
}
