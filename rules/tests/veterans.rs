//! Veterans (`data/veterans.json`): generated names and keepsakes, the same
//! for the same seed, for every family that has veterans.

use solvane_rules::data::{Rank, Rarity};
use solvane_rules::{DropContext, LootSource, Rules};
use std::collections::BTreeSet;
use std::sync::OnceLock;

fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../data")).unwrap())
}

#[test]
fn every_family_names_its_veterans_and_the_same_seed_gives_the_same_name() {
    let r = rules();
    for family in r.veterans.families.keys() {
        let mut names = BTreeSet::new();
        for seed in 0..40u64 {
            let v = r.veteran_name(family, seed).unwrap();
            assert_eq!(v, r.veteran_name(family, seed).unwrap());
            assert!(
                !v.name.contains('{') && !v.owner.contains('{'),
                "{family}: {v:?}"
            );
            assert!(
                v.name.chars().next().unwrap().is_uppercase(),
                "{family}: {v:?}"
            );
            // The keepsake names a word of the name.
            let core = v
                .owner
                .trim_start_matches("the ")
                .trim_start_matches("Sir ");
            assert!(
                v.name.contains(core.trim_start_matches("Old ")),
                "{family}: {v:?}"
            );
            names.insert(v.name);
        }
        // A generator, not a short list: forty veterans of one kind are
        // mostly different.
        assert!(names.len() >= 30, "{family}: only {} names", names.len());
    }
}

#[test]
fn a_veteran_is_a_veteran_ranked_sheet_under_its_own_name() {
    let r = rules();
    let (sheet, name) = r.veteran_sheet("redjaw_scout", 6, "normal", 7).unwrap();
    let plain = r.mob_sheet("gnoll", Rank::Standard, 6, "normal").unwrap();
    assert_eq!(sheet.name, name.name);
    assert_eq!(sheet.level, 6);
    assert!(sheet.max_hp > plain.max_hp * 1.5);
    assert!(sheet.weapon_dps > plain.weapon_dps);
    // Game animals and bosses have none.
    assert!(!r.has_veterans("game", Rank::Standard));
    assert!(!r.has_veterans("gnoll", Rank::Boss));
}

#[test]
fn a_keepsake_is_magic_named_for_its_owner_and_fits_the_looter() {
    let r = rules();
    // The keepsake comes last in a veteran's kill loot.
    let keepsake = |family: &str, owner: &str, level: u32, class: &str, seed: u64| {
        let mut ctx = DropContext::new(level, Rank::Standard, family);
        ctx.looter_class = Some(class.to_string());
        ctx.veteran(family, owner);
        let drop = r.loot(&LootSource::Kill(&ctx), seed).unwrap();
        drop.items.last().cloned().expect("a keepsake")
    };
    for seed in 0..12u64 {
        let item = keepsake("humanoid", "Brask", 14, "warrior", seed);
        assert!(item.name.starts_with("Brask's "), "{}", item.name);
        assert!(item.rarity >= Rarity::Uncommon);
        assert_eq!(item.ilvl, 14);
        let base = r.base(&item.base).unwrap();
        assert!(r.can_use("warrior", base).unwrap(), "{}", item.base);
        // A beast's keepsake is something caught in its teeth or its den.
        let trinket = keepsake("beast", "Old Greymuzzle", 3, "wizard", seed);
        assert!(
            ["amulet", "torc", "band", "signet", "charm"].contains(&trinket.base.as_str()),
            "{}",
            trinket.base
        );
        assert!(trinket.name.starts_with("Old Greymuzzle's "));
    }
}
