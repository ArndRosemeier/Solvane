//! Pins for the rules crate. Each one was watched failing once (see the
//! comment on it) before it was trusted.

use solvane_rules::data::{Condition, Rank, Rarity, RotationStep};
use solvane_rules::{duel, DuelSpec, GearSpec, Rules};
use std::path::PathBuf;

use solvane_rules::test_rules as rules;

use solvane_rules::duel::BALANCE;

fn spec(class: &str, level: u32, rank: Rank, mob_level: u32, seed: u64) -> DuelSpec {
    DuelSpec {
        class: class.into(),
        race: "human".into(),
        level,
        gear: GearSpec {
            ilvl: level,
            rarity: Rarity::Uncommon,
        },
        family: "humanoid".into(),
        rank,
        mob_level,
        distance: 20.0,
        difficulty: BALANCE.into(),
        room: None,
        add_after: None,
        augments: Default::default(),
        seed,
        log: false,
        aspects: vec![],
        mastery: None,
        boss: None,
    }
}

fn win_rate(r: &Rules, s: &DuelSpec, runs: u64) -> (f64, f64) {
    let (mut wins, mut secs) = (0, 0.0);
    for i in 0..runs {
        let mut s = s.clone();
        s.seed = 1000 + i;
        let d = duel(r, &s).expect("duel runs");
        wins += d.won as u32;
        secs += d.duration as f64;
    }
    (wins as f64 / runs as f64, secs / runs as f64)
}

/// Copies data/ to a scratch folder so a test can break the file of `class`. The other classes
/// stay behind: loading refuses the broken one without them, a third sooner.
fn scratch_copy(name: &str, class: &str) -> PathBuf {
    let dst = std::env::temp_dir().join(format!("solvane_pin_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dst);
    for folder in ["bestiary", "classes"] {
        std::fs::create_dir_all(dst.join(folder)).unwrap();
    }
    // Only the JSON bytes matter. Copying file metadata for every small
    // file on Windows can spend the entire test budget before Rules::load.
    for subdir in ["", "bestiary", "classes"] {
        for entry in std::fs::read_dir(solvane_base::repo::data().join(subdir)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|x| x == "json") && (subdir != "classes" || path.file_stem().is_some_and(|c| c == class)) {
                let bytes = std::fs::read(&path).unwrap();
                std::fs::write(dst.join(subdir).join(path.file_name().unwrap()), bytes).unwrap();
            }
        }
    }
    // The one look the rules read: the paths of the moons.
    let moons = "looks/light.json";
    std::fs::create_dir_all(dst.join("looks")).unwrap();
    std::fs::write(dst.join(moons), std::fs::read(solvane_base::repo::data().join(moons)).unwrap()).unwrap();
    dst
}

#[test]
fn pin_data_loads_with_all_fourteen_classes() {
    let r = rules();
    assert_eq!(r.classes.len(), 14, "the bible's 14 classes");
    assert_eq!(r.races.len(), 10, "the bible's 10 peoples");
}

/// Watched red: with `deny_unknown_fields` removed from `Ability`, the typo loaded silently.
#[test]
fn pin_unknown_field_in_data_is_a_load_error() {
    let dir = scratch_copy("unknown_field", "warrior");
    let p = dir.join("classes/warrior.json");
    let text = std::fs::read_to_string(&p).unwrap();
    let mut broken: serde_json::Value = serde_json::from_str(&text).unwrap();
    broken["abilities"][0]["costz"] = serde_json::json!([]);
    std::fs::write(&p, broken.to_string()).unwrap();
    let Err(err) = Rules::load(&dir) else {
        panic!("a misspelt field must not load")
    };
    assert!(
        err.to_string().contains("costz"),
        "error names the field: {err}"
    );
}

/// Watched red: before the check, a rotation could name a `sim_unsupported` ability.
#[test]
fn pin_rotation_cannot_use_unsupported_abilities() {
    let dir = scratch_copy("unsupported_rotation", "cleric");
    let p = dir.join("classes/cleric.json");
    let text = std::fs::read_to_string(&p).unwrap();
    let broken = text.replacen(
        "\"rotation\": [",
        "\"rotation\": [\n    {\"ability\": \"pacify\"},",
        1,
    );
    std::fs::write(&p, broken).unwrap();
    let Err(err) = Rules::load(&dir) else {
        panic!("must be refused")
    };
    assert!(err.to_string().contains("sim_unsupported"), "{err}");
}

#[test]
fn pin_same_seed_same_fight() {
    let r = rules();
    let s = spec("shaman", 24, Rank::Standard, 25, 7);
    let a = duel(&r, &s).unwrap();
    let b = duel(&r, &s).unwrap();
    assert_eq!(a.duration, b.duration);
    assert_eq!(a.player_hp_left, b.player_hp_left);
    assert_eq!(a.player.uses, b.player.uses);
}

/// 06 §1.4: every class has an interrupt, stun, silence or knockback by Lv 10.
/// Watched red: Voice of Terror back at Lv 22 (as 06 wrote it) makes it fail.
#[test]
fn pin_every_class_can_interrupt_by_level_10() {
    let r = rules();
    for (id, cl) in &r.classes {
        let ok = cl.abilities.iter().filter(|a| a.level <= 10).any(|a| {
            let fx = &a.effects;
            fx.interrupt
                || fx.movement.as_ref().is_some_and(|m| m.knockback > 0.0)
                || fx.statuses.iter().any(|s| {
                    matches!(
                        s.cc,
                        Some(solvane_rules::data::Cc::Stun)
                            | Some(solvane_rules::data::Cc::Silence)
                    )
                })
        });
        assert!(
            ok,
            "{id} has no interrupt, stun, silence or knockback at Lv 10 or below"
        );
    }
}

/// The single seam: only fight.rs applies an `Effects` record. Abilities,
/// procs, songs and later augments all go through `Fight::apply_effects`.
/// Watched red: a second `fn apply_effects` added to duel.rs makes it fail.
#[test]
fn pin_effects_are_applied_in_one_place() {
    let src = solvane_base::repo::root().join("rules/src");
    let mut defs = 0;
    // Every source file, also in folders (fight/mirror.rs).
    let mut files = vec![];
    let mut dirs = vec![src];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                dirs.push(p);
            } else {
                files.push(p);
            }
        }
    }
    for p in files {
        let text = std::fs::read_to_string(&p).unwrap();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        defs += text.matches("fn apply_effects(").count();
        if name != "fight.rs" {
            assert!(
                !text.contains("apply_effects("),
                "{name} calls apply_effects; only fight.rs may"
            );
        }
    }
    assert_eq!(defs, 1, "exactly one fn apply_effects");
}

/// Balance pin: every class wins a fair even-level fight against a Standard
/// mob in the open, in a sensible time (06 §1.2: "fair 1v1 duel").
/// Watched red: with mob damage ×1.8 it fails (and the first mob curves left Bard at 0% at L10).
#[test]
#[ignore = "slow: 489 ms here, over the 100 ms fast-test limit"]
fn pin_every_class_wins_even_fights() {
    let r = rules();
    for class in r.classes.keys() {
        for level in [10, 30, 60] {
            let (win, secs) = win_rate(&r, &spec(class, level, Rank::Standard, level, 0), 30);
            assert!(
                win >= 0.75,
                "{class} L{level} wins only {:.0}% of even fights",
                win * 100.0
            );
            assert!(
                (6.0..=45.0).contains(&secs),
                "{class} L{level}: even fights last {secs:.1} s"
            );
        }
    }
}

/// The two classes whose answer to a second enemy is to put it to sleep, which the simulated
/// player never does.
fn lives_by_sleep(class: &str) -> bool {
    matches!(class, "bard" | "enchanter")
}

/// 06 §1.1: a Dungeon Boss is soloable 4-5 levels above it, by nearly every class. Bard and
/// Enchanter may fail alone: they deal less damage on purpose and live by sleep and charm
/// (Arnd, 2027-01-01, the damage table in COMBAT.md), and a boss takes neither.
/// Watched red: with boss health ×3 it fails.
#[test]
#[ignore = "slow: 322 ms here, over the 100 ms fast-test limit"]
fn pin_bosses_are_soloable_five_levels_up() {
    let r = rules();
    for class in r.classes.keys().filter(|c| !lives_by_sleep(c)) {
        let (win, _) = win_rate(&r, &spec(class, 35, Rank::Boss, 30, 0), 20);
        assert!(
            win >= 0.7,
            "{class} L35 beats a L30 boss only {:.0}% of the time",
            win * 100.0
        );
    }
}

/// Three level 4 friends can take on a single level 7, even a level 8 (Arnd, 2026-12-29).
/// They play their own rotations and nobody heals a friend, so real teamwork does better.
#[test]
fn pin_three_friends_beat_a_mob_four_levels_up() {
    let r = rules();
    for party in [["warrior", "cleric", "wizard"], ["rogue", "monk", "bard"], ["paladin", "enchanter", "ranger"]] {
        for (level, seed) in [(7, 1), (7, 2), (8, 3), (8, 4)] {
            let mut f = Fight::new(r, seed, r.combat.tick);
            let foe = f.add_unit(r.mob_sheet("humanoid", Rank::Standard, level, "normal").unwrap(), Side::Mobs, 15.);
            let friends = party.map(|class| {
                let gear = GearSpec { ilvl: 4, rarity: Rarity::Common };
                let id = f.add_unit(r.player_sheet(class, "human", 4, gear, "normal").unwrap(), Side::Players, 0.);
                f.set_target(id, foe);
                id
            });
            f.engage();
            while f.unit(foe).alive() && f.time() < 90. && friends.iter().any(|&p| f.unit(p).alive()) {
                f.step();
            }
            assert!(!f.unit(foe).alive(), "{party:?} lost to a level {level}");
            assert!(friends.iter().all(|&p| f.unit(p).alive()), "{party:?} lost a friend to a level {level}");
        }
    }
}

/// The first red level is playable on Story. A much stronger enemy of
/// the same colour should still win on its own stats.
#[test]
#[ignore = "slow: 173 ms here, over the 100 ms fast-test limit"]
fn pin_red_con_depends_on_actual_levels() {
    let r = rules();
    let wins = |level| {
        let mut total = 0.0;
        for class in r.classes.keys() {
            let mut s = spec(class, 30, Rank::Standard, level, 0);
            s.room = Some(40.0);
            total += win_rate(r, &s, 20).0;
        }
        total / r.classes.len() as f64
    };
    let (near, far) = (wins(35), wins(60));
    assert!(near > 0.5 && far < 0.5, "L30 win rates vs L35 {near:.2}, vs L60 {far:.2}");
}

// ---------------------------------------------------------------------------
// Pass 2: loot, economy, death, AI, co-op (GAPS LOT, ECO, DTH, AI, COP)
// ---------------------------------------------------------------------------

use solvane_rules::items::{ItemStat, Slot};
use solvane_rules::{DropContext, ItemSpec};

fn boss_ctx() -> DropContext {
    let mut c = DropContext::new(30, Rank::Boss, "humanoid");
    c.region = Some("ironspine".into());
    c.dungeon = true;
    c.looter_class = Some("warrior".into());
    c
}

/// Watched red: replacing `Rng::new(seed)` in the kill roll (`Rules::loot`, `LootSource::Kill`) with a
/// seed taken from the clock made the second drop differ.
#[test]
fn pin_same_seed_same_drop() {
    let r = rules();
    let c = boss_ctx();
    let a = r.loot(&solvane_rules::LootSource::Kill(&c), 42).unwrap();
    let b = r.loot(&solvane_rules::LootSource::Kill(&c), 42).unwrap();
    assert_eq!(a, b, "same seed and context must give the same drop");
    let other = r.loot(&solvane_rules::LootSource::Kill(&c), 43).unwrap();
    assert_ne!(a, other, "a different seed should give a different drop");
}

/// 06 §3.3: "an Exquisite iLvl 35 chestplate can never accidentally roll
/// weaker than an Uncommon iLvl 38 drop". Holds from iLvl 35 up, against
/// dropped and crafted Uncommons (below 35, levels outgrow rarity on purpose).
/// Watched red: crafted quality [1.04, 1.12] breaks it at iLvl 35.
#[test]
fn pin_rarity_outweighs_three_item_levels_from_35() {
    let r = rules();
    let q = &r.items.quality;
    for n in 35..=(r.items.ilvl_max - 3) {
        let worst = r.item_budget(n, Rarity::Exquisite, 1.0) * q.drop[0];
        let best = r.item_budget(n + 3, Rarity::Uncommon, 1.0) * q.drop[1].max(q.crafted[1]);
        assert!(
            worst > best,
            "iLvl {n}: worst Exquisite {worst:.1} <= best Uncommon at {} {best:.1}",
            n + 3
        );
    }
}

/// The simulator's gear model (sheet.rs: the rarity's `attribute_share` of a
/// full kit's budget becomes attributes) must match what the roller really
/// makes, or combat balance and loot drift apart. Watched red: uncommon
/// `attribute_share` 0.61 (the pass-1 assumption).
#[test]
#[ignore = "slow: 93 ms here, too close to the 100 ms fast-test limit"]
fn pin_gear_model_matches_rolled_items() {
    let r = rules();
    // (A plain piece has no bonus at all: tests/worn_effects.rs.)
    for rarity in [
        Rarity::Uncommon,
        Rarity::Rare,
        Rarity::Exquisite,
        Rarity::Mythic,
    ] {
        let (mut attr, mut total) = (0.0f64, 0.0f64);
        for (slot, sd) in &r.items.slots {
            if *slot == Slot::TwoHand || sd.budget == 0.0 {
                continue;
            }
            let bases: Vec<_> = r
                .items
                .bases
                .iter()
                .filter(|b| b.slot == *slot && b.drops)
                .collect();
            let n = 300;
            let mut slot_attr = 0.0;
            for i in 0..n {
                let b = bases[i % bases.len()];
                let spec = ItemSpec {
                    base: b.id.clone(),
                    craft: None,
                    rarity,
                    ilvl: 40,
                    region: None,
                    lineage: None,
                    quality: Some(1.0),
                    crafted: false,
                    class: None,
                };
                let it = r
                    .loot(&solvane_rules::LootSource::Exact(&spec), 7 + i as u64)
                    .and_then(|d| d.one())
                    .unwrap();
                for l in &it.lines {
                    for (s, v) in &l.stats {
                        if s.is_attribute() {
                            slot_attr += *v as f64 * r.items.stats[&ItemStat::Str].cost as f64;
                        }
                    }
                }
            }
            let w = sd.count as f64;
            attr += slot_attr / n as f64 * w;
            total += r.item_budget(40, rarity, sd.budget) as f64 * w;
        }
        let share = attr / total;
        let model = r.items.rarities[&rarity].attribute_share as f64;
        eprintln!("SHARE {rarity:?} {share:.3}");
        assert!(
            (share - model).abs() < 0.03,
            "{rarity:?}: rolled items put {share:.3} of their budget into attributes; the gear model assumes {model:.3}"
        );
    }
}

/// Prices are in hours of wage; the wage curve must be what loot really pays.
/// Watched red: loot.json coin curve `b` 0.8 → 1.6.
#[test]
fn pin_wage_matches_what_loot_pays() {
    let r = rules();
    for l in 1..=r.progression.level_cap {
        let paid = r.expected_income_per_kill(l, Rank::Standard, "humanoid")
            * r.economy.kills_per_hour as f64;
        let w = r.wage(l);
        assert!(
            (w / paid - 1.0).abs() < 0.05,
            "L{l}: wage curve {w:.0} c/h, loot pays {paid:.0} c/h"
        );
    }
}

/// Every item aspect is a working proc in the simulator. Watched red: the
/// `on_cast` trigger removed from `Fight::finish`.
#[test]
#[ignore = "slow: 183 ms here, over the 100 ms fast-test limit"]
fn pin_every_aspect_fires_in_a_fight() {
    let r = rules();
    for a in &r.loot.aspects {
        if a.status.procs.is_empty() {
            continue; // pulses (Silver-Beak Filter) have no proc to count
        }
        let mut fired = false;
        'tries: for class in ["warrior", "wizard", "shaman", "ranger"] {
            for family in ["humanoid", "skeleton"] {
                for seed in 0..6 {
                    let mut s = spec(class, 30, Rank::Standard, 32, seed);
                    s.family = family.into();
                    s.aspects = vec![a.id.clone()];
                    // Hard: low-health procs need fights that hurt.
                    s.difficulty = "hard".into();
                    let d = duel(&r, &s).unwrap();
                    if d.player.procs.get(&a.status.id).copied().unwrap_or(0) > 0 {
                        fired = true;
                        break 'tries;
                    }
                }
            }
        }
        assert!(fired, "aspect `{}` never fired", a.id);
    }
}

/// Seeded archetypes keep their identity on every roll. Watched red:
/// dropping `Some(s) => s.signature.clone()` from the aspect choice.
#[test]
fn pin_seeded_items_keep_their_identity() {
    let r = rules();
    for sd in &r.loot.seeded_items {
        for seed in 0..20 {
            let it = r
                .loot(&solvane_rules::LootSource::Seeded { id: &sd.id }, seed)
                .and_then(|d| d.one())
                .unwrap();
            assert!(it.name.starts_with(&sd.name), "{}: name {}", sd.id, it.name);
            assert_eq!(it.base, sd.base);
            assert_eq!(it.rarity, sd.rarity);
            assert_eq!(it.ilvl, sd.ilvl);
            assert_eq!(it.aspect, sd.signature);
            assert_eq!(it.socket, sd.rarity == Rarity::Mythic);
        }
    }
}

/// Death, co-op XP and aggro formulas keep their promises. Watched red:
/// `debt_after_death` without the cap.
#[test]
fn pin_world_rules_keep_their_promises() {
    let r = rules();
    // Debt is capped at one level's worth; absorbing never takes more than the gain.
    let mut debt = 0.0;
    for _ in 0..50 {
        debt = r.debt_after_death(20, debt);
    }
    let next = r.progression.xp_to_next(20, r.delta_row(0).xp);
    assert!(
        debt <= r.death.xp_debt.cap * next + 1e-3,
        "debt {debt} over the cap"
    );
    // No debt below from_level (Arnd: "Debt should be a level 5+ thing").
    let from = r.death.xp_debt.from_level;
    assert_eq!(from, 5);
    assert_eq!(r.debt_after_death(from - 1, 0.0), 0.0);
    assert!(r.debt_after_death(from, 0.0) > 0.0);
    let (gain, left) = r.absorb_debt(100.0, debt);
    assert!(gain >= 0.0 && left >= 0.0 && gain + (debt - left) <= 100.0 + 1e-3);
    // A party of n shares group_total.
    for n in 1..=r.session.party.max_players {
        let total = r.group_xp_share(n).unwrap() * n as f32;
        assert!((total - r.session.xp.group_total[&n]).abs() < 1e-4);
    }
    // Gray mobs ignore you unless always-aggro; sneaking shrinks the radius; a light at night grows it.
    use solvane_rules::world_rules::AggroInput;
    let base = AggroInput {
        rank: Some(Rank::Standard),
        mob_level: 20,
        player_level: 20,
        ..Default::default()
    };
    let even = r.aggro_radius(&base);
    assert_eq!(even, 12.0);
    for (mob_level, factor) in [(14, 0.976), (25, 1.02), (40, 1.05)] {
        let mob = AggroInput { mob_level, ..base.clone() };
        assert!((r.aggro_radius(&mob) - even * factor).abs() < 1e-4);
    }
    let gray = AggroInput {
        mob_level: 8,
        ..base.clone()
    };
    assert_eq!(r.aggro_radius(&gray), 0.0);
    let gray_undead = AggroInput {
        mob_level: 8,
        mob_tags: vec!["undead".into()],
        ..base.clone()
    };
    assert!(r.aggro_radius(&gray_undead) > 0.0);
    let sneak = AggroInput {
        sneaking: 1.0,
        stealth: 50.0,
        ..base.clone()
    };
    assert!(r.aggro_radius(&sneak) < even * 0.5);
    let lit_night = AggroInput {
        dark: true,
        player_lit: true,
        ..base.clone()
    };
    // A light in the dark gives one away at least as far as the day does (as far, until the
    // dungeons are laid out for more: `lit_mult`), and going without one helps.
    assert!(r.aggro_radius(&lit_night) >= even);
    let unlit_night = AggroInput { player_lit: false, ..lit_night.clone() };
    assert!(r.aggro_radius(&unlit_night) < even);
}

// ---------------------------------------------------------------------------
// Pass 3 (0.024): factions, masteries, world clock, skills, crafting, CC,
// over-power, creature families and named bosses.
// ---------------------------------------------------------------------------

use solvane_rules::society::FactionEvent;
use solvane_rules::{Fight, Side};

fn tier(r: &Rules, race: &str, class: &str, deity: Option<&str>, faction: &str) -> String {
    let v = r
        .starting_standing(race, class, deity, faction)
        .expect("standing");
    r.tier_of(v).id.clone()
}

/// The bible's stated starting tiers (02 §5) come out of the data.
/// Watched red: with the Necromancer class_mods back at the bible's −600
/// (and none for the Undercroft) the Human Necromancer case failed.
#[test]
fn pin_faction_matrix_gives_the_bibles_tiers() {
    let r = rules();
    assert_eq!(
        tier(&r, "human", "warrior", None, "valenport_guard"),
        "warmly"
    );
    // The local watch grants passage. The underlying race matrix and
    // other factions sharing that column keep the original reaction.
    assert_eq!(
        r.factions.race_start["umbral"]["valenport_guard"],
        "scowling"
    );
    assert_eq!(
        tier(&r, "umbral", "rogue", None, "valenport_guard"),
        "dubiously"
    );
    assert_eq!(
        tier(&r, "umbral", "rogue", None, "oakhaven_militia"),
        "scowling"
    );
    assert_eq!(
        tier(&r, "orc", "warrior", None, "valenport_guard"),
        "scowling"
    );
    // "A Human Necromancer drops to Dubiously in Valenport's Temple Quarter
    // while remaining Kindly in the hidden Undercroft" (02 §5).
    assert_eq!(
        tier(&r, "human", "necromancer", None, "order_of_the_dawnwarden"),
        "dubiously"
    );
    assert_eq!(
        tier(&r, "human", "necromancer", None, "valenport_undercroft"),
        "kindly"
    );
    // Cinderwick never drops below Apprehensively from race or deity alone.
    for race in r.races.keys() {
        for d in &r.character.deities {
            let v = r
                .starting_standing(race, "warrior", Some(&d.id), "cinderwick_trade_cartels")
                .unwrap();
            assert!(
                v >= -749.0,
                "{race} of {} starts below Apprehensively in Cinderwick",
                d.id
            );
        }
    }
}

/// The Frozen Crown triangle: +100 to the patron, −200 to its sworn enemy,
/// −150 to the third, no ripples. Watched red with the Thanes' loss to the
/// Rime-Vault Clans set to −200.
#[test]
fn pin_triangle_math() {
    let r = rules();
    let ch = r
        .standing_changes("stoneborn_thanes", FactionEvent::Quest("normal"))
        .unwrap();
    let get = |id: &str| ch.iter().find(|(f, _)| f == id).map(|x| x.1);
    assert_eq!(ch.len(), 3, "only the three powers move: {ch:?}");
    assert_eq!(get("stoneborn_thanes"), Some(100.0));
    assert_eq!(get("scalebound_broods"), Some(-200.0));
    assert_eq!(get("rime_vault_clans"), Some(-150.0));
}

/// Masteries make a class better at what it does, not a different power
/// level. At Lv 50: a mastery changes the class's damage per second against
/// a +1 Standard by −10% to +30%, and its reach (the highest mob level above
/// it that it still beats at least half the time) by at most two levels.
/// Win rates at one fixed delta swing too much where the curve is steep, so
/// the pin measures damage and reach. Watched red with a +100% damage
/// passive on the Shaman's Hex-Seer (185% of its damage).
#[test]
#[ignore = "slow: 15678 ms here, over the 100 ms fast-test limit"]
fn pin_masteries_stay_modest() {
    let r = rules();
    let reach = |s: &DuelSpec| -> i32 {
        let mut best = -1;
        for d in 0..=7 {
            let mut t = s.clone();
            t.mob_level = 50 + d as u32;
            if win_rate(&r, &t, 40).0 >= 0.5 {
                best = d;
            } else {
                break;
            }
        }
        best
    };
    let dps = |s: &DuelSpec| -> f64 {
        let mut sum = 0.0;
        for i in 0..40 {
            let mut t = s.clone();
            t.seed = 1000 + i;
            sum += duel(&r, &t).expect("duel runs").dps();
        }
        sum / 40.0
    };
    for (id, c) in &r.classes {
        let base = spec(id, 50, Rank::Standard, 50, 1);
        let r0 = reach(&base);
        let mut plus1 = base.clone();
        plus1.mob_level = 51;
        let d0 = dps(&plus1);
        for m in &c.masteries {
            let mut s = base.clone();
            s.mastery = Some(m.id.clone());
            let rm = reach(&s);
            assert!(
                (rm - r0).abs() <= 2,
                "{id} mastery {}: reach +{rm} vs +{r0} without",
                m.id
            );
            let mut s1 = plus1.clone();
            s1.mastery = Some(m.id.clone());
            let ratio = dps(&s1) / d0;
            assert!(
                (0.9..=1.3).contains(&ratio),
                "{id} mastery {}: {:.0}% of the damage without it",
                m.id,
                ratio * 100.0
            );
        }
    }
}

/// 110 hours of play: the 72-minute day, a Crown-Tide every 28 days, and
/// Star-Ash showers often enough to gather on but not every night.
/// Watched red with crown_tide.every_days at 7 (26 tide nights).
#[test]
fn pin_clock_and_star_ash_over_110_hours() {
    let r = rules();
    let w = &r.world;
    assert_eq!(w.time_of(0.0), (0, "dawn"));
    assert_eq!(w.time_of(72.0 * 60.0 - 1.0).1, "night");
    // The sky's hour: dawn at 5.4, the day through to 17, midnight inside the night.
    assert!((w.hour_of(0.0) - 5.4).abs() < 1e-9);
    assert!((w.hour_of(480.0) - 7.0).abs() < 1e-9);
    let midnight = w.world_s_at(0, 0.0);
    assert!(w.time_of(midnight).1 == "night" && w.hour_of(midnight).abs() < 1e-6);
    for h in [0.0, 5.5, 12.0, 16.4, 18.0, 23.9] {
        let back = w.hour_of(w.world_s_at(3, h));
        assert!((back - h).abs() < 1e-6, "{h} came back as {back}");
    }
    let days = (110.0 * 3600.0 / w.clock.day_s) as u64; // 91 days
    let tides = (0..days).filter(|d| w.is_crown_tide(*d)).count();
    assert!(
        (6..=8).contains(&tides),
        "{tides} Crown-Tide nights in {days} days"
    );
    let ashfalls = (0..days)
        .filter(|d| w.night(7, "veridia", *d).ashfall)
        .count();
    let squalls = (0..days)
        .filter(|d| w.night(7, "veridia", *d).squall)
        .count();
    assert!(
        (days / 10..=days / 3).contains(&(ashfalls as u64)),
        "{ashfalls} Ashfall nights in {days} days on Veridia"
    );
    assert!(
        squalls >= tides && squalls <= tides + 8,
        "{squalls} squalls, {tides} tides"
    );
}

/// Skills are fixed class multipliers (Arnd, 2026-12-07): the class weapon is at
/// the class's skill, a Human adds its `skill_bonus` to every skill the class has,
/// and a skill the class lacks stays 0. Watched red with the Human bonus left out of
/// `Rules::skill`.
#[test]
fn pin_skills_are_fixed_multipliers() {
    let r = rules();
    let bonus: f32 = r
        .race("human")
        .unwrap()
        .perks
        .iter()
        .filter_map(|p| p.values.get("skill_bonus"))
        .sum();
    assert!(bonus > 0.0, "the Human perk lost its skill bonus");
    let gear = GearSpec {
        ilvl: 30,
        rarity: Rarity::Uncommon,
    };
    let elf = r
        .player_sheet("warrior", "elf", 30, gear, "normal")
        .unwrap();
    let human = r
        .player_sheet("warrior", "human", 30, gear, "normal")
        .unwrap();
    assert_eq!(elf.weapon_skill, 1.0);
    assert!(
        (human.weapon_skill - (1.0 + bonus)).abs() < 1e-6,
        "Human warrior weapon skill {} (bonus {bonus})",
        human.weapon_skill
    );
    // A wizard has no archery and no lockpicking, Human or not.
    assert_eq!(r.skill("wizard", "human", "archery").unwrap(), 0.0);
    assert_eq!(r.skill("wizard", "human", "pick_locks").unwrap(), 0.0);
    // Every class can fight with its own weapon and every caster can cast.
    for c in r.classes.keys() {
        let cl = r.class(c).unwrap();
        assert!(r.skill(c, "elf", &cl.weapon.skill).unwrap() > 0.0, "{c}");
    }
}

/// Crafting: at the recipe's difficulty a combine succeeds more often than
/// not, far above it nearly always, far below it at the floor but never zero;
/// skill stops rising at the trivial. Watched red with success.per_point at 0.
#[test]
fn pin_crafting_formulas() {
    let c = &rules().crafting;
    let at = c.success_chance(150.0, 150.0);
    assert!((0.5..=0.8).contains(&at), "{at}");
    assert!(c.success_chance(250.0, 150.0) >= 0.9);
    let low = c.success_chance(0.0, 300.0);
    assert!(low > 0.0 && low == c.success.min, "{low}");
    assert_eq!(c.skill_up_chance(150.0, 150.0, 0.0), 0.0);
    assert!(c.skill_up_chance(100.0, 150.0, 0.0) > c.skill_up_chance(140.0, 150.0, 0.0));
}

fn test_ability(
    id: &str,
    status: &str,
    cc: &str,
    secs: f32,
) -> std::sync::Arc<solvane_rules::data::Ability> {
    let json = format!(
        r#"{{"id":"{id}","name":"{id}","level":1,"range":30,
            "effects":{{"statuses":[{{"id":"{status}","duration":{secs},"tags":["{cc}"],"cc":"{cc}","unresistable":true}}]}}}}"#
    );
    std::sync::Arc::new(serde_json::from_str(&json).expect("test ability"))
}

fn cc_fight<'r>(
    r: &'r Rules,
    class: &str,
    level: u32,
    mob_level: u32,
    abs: &[(&str, &str, &str, f32)],
    seed: u64,
) -> (Fight<'r>, usize, usize) {
    let mut p = r
        .player_sheet(
            class,
            "human",
            level,
            GearSpec {
                ilvl: level,
                rarity: Rarity::Uncommon,
            },
            "normal",
        )
        .unwrap();
    for (id, st, cc, secs) in abs {
        p.abilities.push(test_ability(id, st, cc, *secs));
    }
    let m = r
        .mob_sheet("humanoid", Rank::Standard, mob_level, "normal")
        .unwrap();
    let mut f = Fight::new(r, seed, r.combat.tick);
    let a = f.add_unit(p, Side::Players, 0.0);
    let b = f.add_unit(m, Side::Mobs, 5.0);
    (f, a, b)
}

/// Repeated stuns shorten. Even a very high target can be mesmerized.
#[test]
fn pin_cc_soft_limits_and_diminishing_returns() {
    let r = rules();
    let abs: Vec<(String, String)> = (0..6)
        .map(|i| (format!("t_stun_{i}"), format!("t_stunned_{i}")))
        .collect();
    let spec_abs: Vec<(&str, &str, &str, f32)> = abs
        .iter()
        .map(|(a, s)| (a.as_str(), s.as_str(), "stun", 8.0))
        .collect();
    let (mut f, p, m) = cc_fight(&r, "warrior", 30, 25, &spec_abs, 3);
    let mut landed = vec![];
    for (a, s) in &abs {
        f.use_ability(p, a, Some(m)).unwrap();
        if let Some(t) = f.status_remaining(m, s) {
            landed.push(t);
        }
        // Separate releases, all inside one diminishing-returns window.
        f.set_time(f.time() + 0.5);
    }
    assert!(
        landed.len() == 3,
        "exactly three stuns land in the window: {landed:?}"
    );
    assert!(
        (landed[1] / landed[0] - 0.5).abs() < 0.01 && (landed[2] / landed[0] - 0.25).abs() < 0.01,
        "{landed:?}"
    );

    let mez = [("t_mez", "t_mezzed", "mez", 20.0)];
    let lands = |level| {
        (0..30).any(|seed| {
            let (mut f, p, m) = cc_fight(&r, "enchanter", 30, level, &mez, seed);
            let _ = f.use_ability(p, "t_mez", Some(m));
            f.status_remaining(m, "t_mezzed").is_some()
        })
    };
    assert!(lands(38), "mez never landed 8 levels up");
    assert!(lands(60), "level alone prevented mez against a red foe");
}

/// Hold actual gear stats fixed to isolate the sign and size of Over-Power.
/// Before 0.024 it was subtracted. Win rates saturate against weaker bosses.
#[test]
fn pin_over_power_helps() {
    let r = rules();
    let gear = GearSpec { ilvl: 66, rarity: Rarity::Exquisite };
    let hero = r.player_sheet("warrior", "human", 60, gear, BALANCE).unwrap();
    let mut plain = hero.clone();
    plain.over_power = 0.;
    let mut f = Fight::new(r, 1, r.combat.tick);
    let base = f.add_unit(plain, Side::Players, 0.);
    let geared = f.add_unit(hero, Side::Players, 0.);
    let boss = f.add_unit(r.mob_sheet("dragonkin", Rank::Boss, 64, BALANCE).unwrap(), Side::Mobs, 5.);
    // The 5.1 effective levels turn +4 into −1.1.
    assert!(f.level_factor(base, boss) < 1. && f.level_factor(boss, base) > 1.);
    assert!((f.level_factor(geared, boss) - 1.04125).abs() < 1e-5);
    assert!((f.level_factor(boss, geared) - 0.9482).abs() < 1e-5);
}

/// Every creature family is a fair even fight: averaged over the 14 classes,
/// a Standard of the player's level loses at least 75% of the time at Lv 20
/// and 45. Watched red with the naga's first numbers (67% at Lv 45).
#[test]
#[ignore = "slow: 8270 ms here, over the 100 ms fast-test limit"]
fn pin_every_family_is_a_fair_even_fight() {
    let r = rules();
    for f in &r.mobs.families {
        for lv in [20, 45] {
            let mut sum = 0.0;
            for c in r.classes.keys() {
                let mut s = spec(c, lv, Rank::Standard, lv, 1);
                s.family = f.id.clone();
                sum += win_rate(&r, &s, 20).0;
            }
            let mean = sum / r.classes.len() as f64;
            assert!(
                mean >= 0.75,
                "{} at L{lv}: classes win {:.0}% on average",
                f.id,
                mean * 100.0
            );
        }
    }
}

/// Named bosses keep the bible's solo promise: a Veteran 3 levels up, a Boss
/// 5 levels up, and above Lv 55 at the cap with Heroic Over-Power gear
/// (Exquisite iLvl 66). At least 10 of 14 classes win 70%+ (Sovereigns 7).
/// Watched red with Vaelryx's damage back at 1.0 (0 of 14).
#[test]
#[ignore = "slow: 18196 ms here, over the 100 ms fast-test limit"]
fn pin_named_bosses_are_soloable() {
    let r = rules();
    for b in &r.bestiary.bosses {
        let up = if b.rank == Rank::Veteran { 3 } else { 5 };
        let need = if b.rank == Rank::Sovereign { 7 } else { 10 };
        let mut ok = 0;
        for c in r.classes.keys() {
            let lv = (b.level + up).min(60);
            let mut s = spec(c, lv, b.rank, b.level, 1);
            s.boss = Some(b.id.clone());
            if b.level + up > 60 {
                s.gear = GearSpec {
                    ilvl: 66,
                    rarity: Rarity::Exquisite,
                };
            }
            ok += (win_rate(&r, &s, 30).0 >= 0.7) as u32;
        }
        assert!(ok >= need, "{}: only {ok} of 14 classes solo it", b.id);
    }
}

/// The Underways is a starter's expedition. Every calling needs a way
/// through a guardian within three levels, with the approach for kiting.
#[test]
#[ignore = "slow: fights every Underways guardian on all fourteen callings"]
fn pin_underways_guardians_leave_each_calling_a_solo_route() {
    let r = rules();
    let mut hard = vec![];
    let mut guardians = 0;
    for b in &r.bestiary.bosses {
        if b.dungeon.as_deref() != Some("underways") || b.rank != Rank::Boss {
            continue;
        }
        guardians += 1;
        for class in r.classes.keys() {
            let mut s = spec(class, b.level + 3, b.rank, b.level, 1);
            s.boss = Some(b.id.clone());
            s.room = Some(40.);
            s.distance = 18.;
            let (wins, _) = win_rate(&r, &s, 10);
            if wins < 0.6 {
                hard.push(format!(
                    "{} / {class}: {wins:.0}%",
                    b.id,
                    wins = wins * 100.
                ));
            }
        }
    }
    assert!(guardians >= 10);
    assert!(hard.is_empty(), "{}", hard.join(", "));
}

/// Arnd (2026-12-06): players have the edge in a 1:1 fight most of the time,
/// with reserves for what real play adds (an add, a bad pull). At Lv 20, 35
/// and 50, against Standard mobs in the open:
/// - even level: every class wins 90%+, and the classes end with 60%+ health on average;
/// - two levels up: the classes win 85%+ on average;
/// - even level with an even add joining 10 s in: 80%+ on average, and no class
///   below 35% but the two that live by sleep. The floor is low because the simulated
///   player never snares, roots or mezzes the add, which a real Ranger, Wizard or Druid would.
///
/// The knob is `combat.json` power (flat multipliers on all player and all mob power).
/// Watched red with power.mob.damage back at 1.0 (a Ranger at L20 survives an add 10% of the time).
#[test]
#[ignore = "slow: 2747 ms here, over the 100 ms fast-test limit"]
fn pin_players_have_an_edge() {
    let r = rules();
    let n = r.classes.len() as f64;
    for lv in [20, 35, 50] {
        let (mut hp, mut up2, mut add) = (0.0, 0.0, 0.0);
        for c in r.classes.keys() {
            let even = spec(c, lv, Rank::Standard, lv, 1);
            let (mut wins, mut left) = (0, 0.0);
            for i in 0..30 {
                let mut s = even.clone();
                s.seed = 1000 + i;
                let d = duel(&r, &s).unwrap();
                wins += d.won as u32;
                left += (d.player_hp_left / d.player_max_hp) as f64;
            }
            let win = wins as f64 / 30.0;
            assert!(
                win >= 0.9,
                "{c} L{lv} wins only {:.0}% of even fights",
                win * 100.0
            );
            hp += left / 30.0;
            let mut s2 = even.clone();
            s2.mob_level = lv + 2;
            up2 += win_rate(&r, &s2, 30).0;
            let mut sa = even.clone();
            sa.add_after = Some(10.0);
            let wa = win_rate(&r, &sa, 30).0;
            assert!(
                wa >= 0.35 || lives_by_sleep(c),
                "{c} L{lv} survives an add only {:.0}% of the time",
                wa * 100.0
            );
            add += wa;
        }
        assert!(
            hp / n >= 0.6,
            "L{lv}: even fights leave {:.0}% health on average",
            hp / n * 100.0
        );
        assert!(
            up2 / n >= 0.85,
            "L{lv}: the classes win {:.0}% two levels up",
            up2 / n * 100.0
        );
        assert!(
            add / n >= 0.8,
            "L{lv}: the classes survive an add {:.0}% of the time",
            add / n * 100.0
        );
    }
}

/// Every class ability spends power or commits a long, persistent cooldown.
/// The exact cost and availability of each reserve are pinned in crowd_tests.
#[test]
fn pin_each_class_ability_spends_power_or_commits_a_long_cooldown() {
    let r = rules();
    let free: Vec<String> = r
        .classes
        .values()
        .flat_map(|c| c.abilities.iter().map(move |a| (c, a)))
        .filter(|(_, a)| {
            a.costs.is_empty()
                && !(a.effects.persistent_cooldown && a.cooldown >= solvane_rules::load::LONG_COOLDOWN_S)
        })
        .map(|(c, a)| format!("{}/{}", c.id, a.id))
        .collect();
    assert!(free.is_empty(), "free abilities: {free:?}");
}

/// Pressing one ability over and over must not beat a boss of one's own level
/// that the class cannot beat otherwise (Bone Rattle did in 0.968: always, at
/// full health).
/// Watched red: Bone Rattle without `requires` makes it fail.
#[test]
#[ignore = "slow: several thousand duels"]
fn pin_no_single_ability_wins_a_boss_by_itself() {
    let r = rules();
    // As the game starts, not on `BALANCE`: there any small change tips the fight.
    let boss = |class: &str, level| DuelSpec {
        difficulty: "normal".into(),
        ..spec(class, level, Rank::Boss, level, 0)
    };
    let mashed = |class: &str| {
        let mut found = vec![];
        for level in [30, 58] {
            let boss = boss(class, level);
            let (without, _) = win_rate(r, &boss, 20);
            let kit = &r.classes[class].abilities;
            for a in kit.iter().filter(|a| a.level <= level && a.sim_unsupported.is_none()) {
                let mut mashing = r.clone();
                let first = RotationStep { ability: a.id.clone(), when: vec![Condition::InCombat], aim: Default::default() };
                mashing.classes.get_mut(class).unwrap().rotation.insert(0, first);
                let (with, _) = win_rate(&mashing, &boss, 20);
                if without < 0.2 && with >= 0.9 {
                    found.push(format!("{class}/{} at {level}: {without:.2} -> {with:.2}", a.id));
                }
            }
        }
        found
    };
    let mashed = &mashed;
    let far_too_strong: Vec<String> = std::thread::scope(|s| {
        let each: Vec<_> = r.classes.keys().map(|class| s.spawn(move || mashed(class))).collect();
        each.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(far_too_strong.is_empty(), "{far_too_strong:?}");
}

/// Arnd (2026-12-14, issue #463): every difficulty is harder than the one
/// below it. Averaged over the 14 classes at Lv 30, an even Standard with an
/// even add joining 10 s in is survived less often on each harder level, and
/// on Legend at most half as often as on Story.
#[test]
#[ignore = "slow: several hundred duels"]
fn pin_difficulty_ladder_climbs() {
    let r = rules();
    let n = r.classes.len() as f64;
    let mut survive = vec![];
    for mode in ["story", "normal", "veteran", "hard", "legend"] {
        let mut sum = 0.0;
        for c in r.classes.keys() {
            let mut s = spec(c, 30, Rank::Standard, 30, 1);
            s.difficulty = mode.into();
            s.add_after = Some(10.0);
            sum += win_rate(&r, &s, 20).0;
        }
        survive.push((mode, sum / n));
    }
    for w in survive.windows(2) {
        assert!(
            w[1].1 < w[0].1,
            "{} survives an add {:.0}%, not less than {} {:.0}%",
            w[1].0,
            w[1].1 * 100.0,
            w[0].0,
            w[0].1 * 100.0
        );
    }
    assert!(
        survive[4].1 <= survive[0].1 * 0.5,
        "legend {:.0}% vs story {:.0}%",
        survive[4].1 * 100.0,
        survive[0].1 * 100.0
    );
}
