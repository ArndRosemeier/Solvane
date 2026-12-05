//! Pins for the rules crate. Each one was watched failing once (see the
//! comment on it) before it was trusted.

use solvane_rules::data::{Rank, Rarity};
use solvane_rules::{duel, DuelSpec, GearSpec, Rules};
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn rules() -> Rules {
    Rules::load(data_dir()).expect("data/ loads")
}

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
        difficulty: "normal".into(),
        room: None,
        seed,
        log: false,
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

/// Copies data/ to a scratch folder so a test can break one file.
fn scratch_copy(name: &str) -> PathBuf {
    let dst = std::env::temp_dir().join(format!("solvane_pin_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dst);
    std::fs::create_dir_all(dst.join("classes")).unwrap();
    for e in std::fs::read_dir(data_dir()).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "json") {
            std::fs::copy(&p, dst.join(p.file_name().unwrap())).unwrap();
        }
    }
    for e in std::fs::read_dir(data_dir().join("classes")).unwrap() {
        let p = e.unwrap().path();
        std::fs::copy(&p, dst.join("classes").join(p.file_name().unwrap())).unwrap();
    }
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
    let dir = scratch_copy("unknown_field");
    let p = dir.join("classes/warrior.json");
    let text = std::fs::read_to_string(&p).unwrap();
    let broken = text.replacen("\"cooldown\": 3", "\"cooldwon\": 3", 1);
    assert_ne!(text, broken, "the test edit must change the file");
    std::fs::write(&p, broken).unwrap();
    let Err(err) = Rules::load(&dir) else {
        panic!("a misspelt field must not load")
    };
    assert!(
        err.to_string().contains("cooldwon"),
        "error names the field: {err}"
    );
}

/// Watched red: before the check, a rotation could name a `sim_unsupported` ability.
#[test]
fn pin_rotation_cannot_use_unsupported_abilities() {
    let dir = scratch_copy("unsupported_rotation");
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
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut defs = 0;
    for e in std::fs::read_dir(&src).unwrap() {
        let p = e.unwrap().path();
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
                (8.0..=45.0).contains(&secs),
                "{class} L{level}: even fights last {secs:.1} s"
            );
        }
    }
}

/// 06 §1.1: a Dungeon Boss is soloable 4-5 levels above it.
/// Watched red: with boss health ×3 it fails.
#[test]
fn pin_bosses_are_soloable_five_levels_up() {
    let r = rules();
    for class in r.classes.keys() {
        let (win, _) = win_rate(&r, &spec(class, 35, Rank::Boss, 30, 0), 20);
        assert!(
            win >= 0.7,
            "{class} L35 beats a L30 boss only {:.0}% of the time",
            win * 100.0
        );
    }
}

/// Red con (Δ ≥ +5) is lethal for a Standard mob (06 §1.2): most fights end
/// with the player dead, not in a stalemate.
/// Watched red: a flat level-delta table (no level advantage) makes it fail.
#[test]
fn pin_red_con_is_dangerous() {
    let r = rules();
    let (mut deaths, mut fights) = (0, 0);
    for class in r.classes.keys() {
        for i in 0..20 {
            let mut s = spec(class, 30, Rank::Standard, 35, 1000 + i);
            s.room = Some(40.0);
            let d = duel(&r, &s).unwrap();
            deaths += (!d.won && !d.stalemate) as u32;
            fights += 1;
        }
    }
    let rate = deaths as f64 / fights as f64;
    assert!(
        rate > 0.6,
        "only {:.0}% of red-con fights in a room kill the player",
        rate * 100.0
    );
}
