//! First-return rewards use the same equipment and budget checks as ordinary gear.
use solvane_rules::data::{Rarity, WeaponStyle};
use solvane_rules::inventory::{paperdoll_index, Owner, Thing};
use solvane_rules::items::Slot;
use solvane_rules::{Inventory, ItemOp};

use solvane_rules::test_rules as rules;

/// A new character's things: its plain starting weapon.
fn starting(class: &str) -> Inventory {
    let owner = Owner {
        class: class.into(),
        level: 1,
    };
    Inventory::new_character(rules(), owner, 0, 42).unwrap()
}

/// A full Uncommon kit at `level` (a character that has played a while).
fn kit(class: &str, level: u32) -> Inventory {
    let owner = Owner {
        class: class.into(),
        level,
    };
    Inventory::starting(rules(), owner, 0, Rarity::Uncommon, 42).unwrap()
}

#[test]
fn first_return_equips_an_upgrade_of_the_right_kind_for_every_class() {
    let rules = rules();
    for (class, def) in &rules.classes {
        let mut inv = starting(class);
        let before = rules.worn_gear(class, &inv.worn(), false).unwrap();
        let reward = rules
            .loot(&solvane_rules::LootSource::FirstReturn(&inv), 17)
            .map(|d| d.items.into_iter().next())
            .unwrap()
            .unwrap();
        assert_eq!(
            Some(&reward),
            rules
                .loot(&solvane_rules::LootSource::FirstReturn(&inv), 17)
                .map(|d| d.items.into_iter().next())
                .unwrap()
                .as_ref()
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
        if let Some(old) = inv.worn_at(index).and_then(|s| s.thing.gear()) {
            assert_eq!(reward.base, old.base, "{class}");
        }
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
        let next = rules
            .loot(&solvane_rules::LootSource::FirstReturn(&inv), 18)
            .map(|d| d.items.into_iter().next())
            .unwrap()
            .unwrap();
        assert_ne!(paperdoll_index(next.slot), index, "{class}");
    }
    let veteran = kit("ranger", 12);
    assert_eq!(
        rules
            .loot(&solvane_rules::LootSource::FirstReturn(&veteran), 17)
            .map(|d| d.items.into_iter().next())
            .unwrap(),
        None
    );
}

#[test]
fn upgrade_marker_obeys_budget_and_eligibility() {
    let rules = rules();
    let inv = starting("warrior");
    let mut prize = rules
        .loot(&solvane_rules::LootSource::FirstReturn(&inv), 4)
        .map(|d| d.items.into_iter().next())
        .unwrap()
        .unwrap();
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
    let robe = kit("wizard", 1);
    let warrior = kit("warrior", 1);
    let plate = warrior
        .worn_at(paperdoll_index(Slot::Chest))
        .unwrap()
        .thing
        .gear()
        .unwrap();
    assert!(!robe.is_upgrade(rules, plate));
}

type Spender = (
    &'static str,
    &'static str,
    &'static str,
    solvane_rules::data::Resource,
    f32,
);

fn starter_spenders() -> [Spender; 6] {
    use solvane_rules::data::Resource::*;
    [
        ("rogue", "quick_stab", "rupture", Edge, 3.),
        ("warrior", "strike_of_iron", "second_wind", Momentum, 3.),
        ("wizard", "spark_lance", "sunstrike_charged", LeyCharge, 3.),
        (
            "paladin",
            "sun_lance_smite",
            "hearth_light_mend_zeal",
            Zeal,
            2.,
        ),
        (
            "shadowknight",
            "siphon_strike",
            "vampiric_embrace",
            Dread,
            3.,
        ),
        ("ranger", "flame_fletched_shot", "throat_shot", Focus, 15.),
    ]
}

/// Where a class opens a fight from: arm's length, or for a bow class with
/// close arms (the Ranger) beyond them, where its bow can be drawn.
fn opening_distance(class: &str) -> f32 {
    rules()
        .class(class)
        .unwrap()
        .weapon
        .close
        .as_ref()
        .map_or(1., |c| c.within + 3.)
}

/// Use real starting equipment, the bar's normal learning order and the actual
/// cast checks. An enemy selected at the first pull must still allow a self heal.
#[test]
fn the_first_bar_has_a_usable_signature_and_an_attack_for_every_class() {
    use solvane_rules::bars::ActionBars;
    use solvane_rules::data::Rank;
    use solvane_rules::{Fight, Side};

    let rules = rules();
    let signatures = [
        ("bard", "hymn_of_restoration", None),
        ("cleric", "sacred_mend", Some(2)),
        ("druid", "grasping_vines", Some(3)),
        ("enchanter", "mesmerize", Some(3)),
        ("magician", "elemental_bolt", Some(2)),
        ("monk", "flying_kick", None),
        ("necromancer", "animate_bone_servant", Some(3)),
        ("paladin", "flash_of_dawn", Some(4)),
        ("ranger", "briar_snare", Some(4)),
        ("rogue", "hide", None),
        ("shadowknight", "clinging_darkness", Some(4)),
        ("shaman", "spirit_shield", Some(2)),
        ("warrior", "provoke", None),
        ("wizard", "glacial_shackles", Some(3)),
    ];
    assert_eq!(signatures.len(), rules.classes.len());
    let mob = rules
        .mob_sheet("gnoll", Rank::Standard, 1, "normal")
        .unwrap();
    for (class, signature, cost_level) in signatures {
        let inv = starting(class);
        let gear = rules.worn_gear(class, &inv.worn(), false).unwrap();
        let sheet = rules
            .player_sheet_with(class, "human", 1, &gear, "normal")
            .unwrap();
        let learned: Vec<_> = sheet.abilities.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(learned, rules.unlocked_at(class, 1), "{class}");
        let mut bars = ActionBars::default();
        assert!(bars.settle(learned.iter().copied()).is_empty());
        assert!(matches!(bars.find(signature), Some((0, _))), "{class}");
        assert!(learned.len() >= 2 && learned.len() <= solvane_rules::bars::SLOTS);
        if class == "rogue" {
            assert!(matches!(bars.find("backstab"), Some((0, _))));
        }

        let mut fight = Fight::new(rules, 7, rules.combat.tick);
        let player = fight.add_unit(sheet, Side::Players, 0.);
        let foe = fight.add_unit(mob.clone(), Side::Mobs, opening_distance(class));
        fight.set_controlled(player, true);
        fight.set_target(player, foe);
        for (ability, state) in fight.ability_states(player) {
            let needs_charges = starter_spenders()
                .iter()
                .any(|&(owner, _, id, _, _)| owner == class && id == ability.id);
            assert_eq!(
                state.usable, !needs_charges,
                "{class} opening {}",
                ability.id
            );
            if ability.id == signature {
                assert_eq!(ability.mana_cost_level, cost_level, "{class}");
            }
        }
        fight.use_ability(player, signature, None).unwrap();
    }
}

/// Builders must work with a plain weapon and no outside source of charges.
/// Keep a stationary, invulnerable target so a crit cannot end the exercise.
#[test]
fn the_six_starter_spenders_can_be_earned_and_used() {
    use solvane_rules::data::Rank;
    use solvane_rules::fight::Refused;
    use solvane_rules::{Fight, Side};

    let r = rules();
    for (class, builder, spender, pool, cost) in starter_spenders() {
        let gear = r.worn_gear(class, &starting(class).worn(), false).unwrap();
        let sheet = r
            .player_sheet_with(class, "human", 1, &gear, "normal")
            .unwrap();
        let mut f = Fight::new(r, 7, r.combat.tick);
        let p = f.add_unit(sheet, Side::Players, 0.);
        let m = f.add_unit(
            r.mob_sheet("gnoll", Rank::Standard, 1, "normal").unwrap(),
            Side::Mobs,
            opening_distance(class),
        );
        for id in [p, m] {
            f.set_controlled(id, true);
            f.set_auto_attack(id, false);
        }
        f.set_unhurt(m, true);
        f.set_target(p, m);
        f.engage();
        assert_eq!(
            f.use_ability(p, spender, None),
            Err(Refused::Cost),
            "{class}"
        );
        let ready = |f: &Fight, id: &str| f.ability_states(p).any(|(a, s)| a.id == id && s.usable);
        while f.time() < 20. && !ready(&f, spender) {
            if f.unit(p).pool(pool) < cost && ready(&f, builder) {
                f.use_ability(p, builder, None).unwrap();
            }
            f.step();
        }
        assert!(ready(&f, spender), "{class} never earned {spender}");
        let before = f.unit(p).pool(pool);
        f.use_ability(p, spender, None).unwrap();
        while f.time() < 25. && f.unit(p).casting() {
            f.step();
        }
        assert!(!f.unit(p).casting());
        assert_eq!(f.unit(p).pool(pool), before - cost, "{class}");
    }
}

#[test]
fn earlier_training_preserves_saved_bar_positions_and_hidden_actions() {
    use solvane_rules::bars::ActionBars;
    let rules = rules();
    let mut bars = ActionBars::default();
    bars.place("quick_stab", 1, 5);
    bars.place("backstab", 0, 0);
    bars.clear(0, 0);
    let known = rules.unlocked_at("rogue", 1);
    bars.settle(known.iter().map(String::as_str));
    assert_eq!(bars.get(1, 5), Some("quick_stab"));
    assert_eq!(bars.find("backstab"), None);
    assert_eq!(bars.get(0, 0), Some("hide"));
    assert_eq!(rules.unlocked_at("rogue", 2), ["sinister_slash"]);
    assert!(!rules
        .unlocked_at("rogue", 3)
        .iter()
        .any(|id| id == "backstab"));
}

/// These were self spells in earlier saves. Every component of the original
/// spell now follows the ally, while self augments on it must remain valid.
#[test]
fn support_spells_share_one_target_and_keep_saved_augments() {
    use solvane_rules::data::{TargetKind, Who};
    use solvane_rules::GearSpec;

    let rules = rules();
    for (class, id) in [
        ("cleric", "sacred_mend"),
        ("cleric", "dawnlight_renewal"),
        ("cleric", "complete_heal"),
        ("shaman", "spirit_shield"),
        ("shaman", "ancestral_mend"),
        ("paladin", "hearth_light_mend"),
        ("paladin", "hearth_light_mend_zeal"),
        ("paladin", "lay_on_hands"),
    ] {
        let gear = GearSpec {
            ilvl: 45,
            rarity: Rarity::Uncommon,
        };
        let mut sheet = rules
            .player_sheet(class, "human", 45, gear, "normal")
            .unwrap();
        let spell = sheet.abilities.iter().find(|a| a.id == id).unwrap();
        assert_eq!(spell.target, TargetKind::Ally, "{id}");
        assert_eq!(spell.range, 30.0, "{id}");
        let fx = &spell.effects;
        assert!(fx.heal.is_some() || !fx.statuses.is_empty());
        for recipient in fx
            .heal
            .iter()
            .map(|h| h.on)
            .chain(fx.statuses.iter().map(|s| s.on))
            .chain(fx.cleanse.iter().map(|c| c.on))
        {
            assert_eq!(recipient, Who::Target, "{id}");
        }
        let picks = [(id.to_string(), vec!["purifying".to_owned()])]
            .into_iter()
            .collect();
        rules.apply_augments(&mut sheet, class, &picks).unwrap();
        assert_eq!(
            sheet.augments[id][0].cleanse.as_ref().unwrap().on,
            Who::Caster
        );
    }
}
