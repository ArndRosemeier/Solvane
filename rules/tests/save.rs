//! Saves and character creation (rules/src/save.rs). Each test was watched
//! failing once before it was trusted.

use solvane_rules::save::{
    check_name, Body, CharacterSave, DeadMob, Look, NewCharacter, SaveDir, WorldSave, FORMAT,
};
use std::path::PathBuf;

use solvane_rules::test_rules as rules;

fn look(height_m: f32) -> Look {
    Look {
        body: Body::F,
        height_m,
        face_seed: 7,
        persona: Default::default(),
        face: [("jaw".to_string(), 0.4)].into_iter().collect(),
        skin_tone: -0.2,
        hair: "Hair_L_Braids".into(),
        beard: String::new(),
        brows: "Eyebrows_M_Thin".into(),
        complexion: "093".into(),
        hair_colour: Some(solvane_base::srgb::Srgb([0x5a, 0x3b, 0x22])),
        eye_colour: Some(solvane_base::srgb::Srgb([0x4f, 0x7a, 0x55])),
        skin_colour: None,
    }
}

#[test]
fn a_look_from_before_brows_and_skins_keeps_the_peoples_own() {
    let mut old = serde_json::to_value(look(1.8)).unwrap();
    for key in ["brows", "complexion"] {
        assert!(old.as_object_mut().unwrap().remove(key).is_some());
    }
    let read: Look = serde_json::from_value(old).unwrap();
    assert_eq!((read.brows.as_str(), read.complexion.as_str()), ("", ""));
    assert_eq!(read.face, look(1.8).face);
}

fn new(name: &str, people: &str, class: &str, deity: Option<&str>, height: f32) -> NewCharacter {
    NewCharacter {
        name: name.into(),
        people: people.into(),
        class: class.into(),
        deity: deity.map(String::from),
        look: look(height),
        world: "Veridia".into(),
        seed: 42,
    }
}

/// A fresh, empty folder for one test.
fn scratch(test: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("solvane-save-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    p
}

#[test]
fn a_new_character_follows_the_creation_rules() {
    let r = rules();
    let c = r
        .new_character(
            &new("Ysolde", "human", "paladin", Some("solarius"), 1.7),
            "0.065",
            1,
        )
        .expect("a human paladin of Solarius");
    assert_eq!(c.level, r.character.start.level);
    assert_eq!(c.inventory.owner.class, "paladin");
    // Only a plain weapon (Arnd, 2026-12-12): armour comes from hunting.
    let worn = c.inventory.worn();
    assert_eq!(worn.len(), 1, "starts with only a weapon");
    assert!(worn[0].item.weapon.is_some() && worn[0].item.stats.is_empty());
    // Solarius raises the Valenport guard (+150 over a plain human paladin).
    let plain = r
        .starting_standing("human", "paladin", None, "valenport_guard")
        .unwrap();
    assert!(
        (c.standing["valenport_guard"] - (plain + 150.0).min(r.factions.range.max)).abs() < 1e-3
    );

    let refused = |n: NewCharacter| r.new_character(&n, "0.065", 1).unwrap_err().0;
    assert!(refused(new("Grak", "orc", "paladin", Some("korrath"), 1.9))
        .contains("cannot be a paladin"));
    assert!(
        refused(new("Ysolde", "human", "paladin", Some("malakor"), 1.7)).contains("cannot follow")
    );
    assert!(refused(new("Ysolde", "human", "paladin", None, 1.7)).contains("must follow"));
    assert!(refused(new("Pip", "halfling", "rogue", None, 1.6)).contains("0.95 to 1.15"));
    // A warrior may follow no one.
    r.new_character(&new("Brakka", "orc", "warrior", None, 1.95), "0.065", 1)
        .expect("agnostic warrior");
}

#[test]
fn valenport_watches_human_necromancers_of_every_permitted_faith() {
    use solvane_rules::society::Guards;
    let r = rules();
    let faiths = r.deities_of("human", "necromancer").unwrap();
    assert_eq!(faiths.len(), 4);
    for faith in faiths {
        let deity = faith.as_deref();
        let c = r
            .new_character(
                &new("Aerith", "human", "necromancer", deity, 1.7),
                "0.312",
                1,
            )
            .unwrap();
        let score = match deity {
            None | Some("nyssara") => -300.,
            Some("malakor" | "morvath") => -600.,
            _ => panic!("unexpected faith {deity:?}"),
        };
        for id in [
            "valenport_guard",
            "valenport_yeomanry",
            "order_of_the_dawnwarden",
        ] {
            let v = c.standing[id];
            assert_eq!(
                v,
                if id == "order_of_the_dawnwarden" {
                    -600.
                } else {
                    score
                }
            );
            assert_eq!(r.tier_of(v).guards, Guards::Watch, "{deity:?} {id}");
        }
        // The capital's race column is shared. Its local exception must
        // not spread to other towns, merchants, or the temple inquisitors.
        assert_eq!(c.standing["valenport_merchant_senate"], 850.);
        assert_eq!(c.standing["dawnwarden_inquisitors"], -600.);
        assert_eq!(
            c.standing["oakhaven_militia"],
            if score == -600. { -1900. } else { 500. }
        );
    }
    assert_eq!(
        r.starting_standing("human", "warrior", Some("malakor"), "valenport_guard")
            .unwrap(),
        -600.
    );
    assert_eq!(
        r.starting_standing("umbral", "necromancer", Some("morvath"), "valenport_guard")
            .unwrap(),
        -600.
    );
}

#[test]
fn saved_umbral_necromancers_keep_earned_changes_and_get_passage_once() {
    let r = rules();
    let dir = SaveDir::new(PathBuf::new(), r);
    for deity in r.deities_of("umbral", "necromancer").unwrap() {
        let old_guard = match deity.as_deref() {
            None | Some("nyssara") => -1550.,
            Some("malakor" | "morvath") => -3000.,
            other => panic!("unexpected faith {other:?}"),
        };
        let mut original = r
            .new_character(
                &new("Aerith", "umbral", "necromancer", deity.as_deref(), 1.75),
                "0.379",
                1,
            )
            .unwrap();
        assert_eq!(original.standing["valenport_guard"], -600.);
        assert_eq!(original.standing["valenport_yeomanry"], -600.);
        assert_eq!(original.standing["oakhaven_militia"], old_guard);
        assert_eq!(original.standing["valenport_merchant_senate"], -1200.);
        let mut old = original.clone();
        old.game = "0.378".into();
        old.standing.insert("valenport_guard".into(), old_guard);
        old.standing.insert("valenport_yeomanry".into(), -1200.);
        assert_eq!(
            dir.decode_character(&old.to_json(), "0.379").unwrap(),
            original
        );
        // Keep changes per faction, including fractional reputation.
        old.standing
            .insert("valenport_guard".into(), old_guard + 0.5);
        original
            .standing
            .insert("valenport_guard".into(), old_guard + 0.5);
        assert_eq!(
            dir.decode_character(&old.to_json(), "0.379").unwrap(),
            original
        );
        original
            .standing
            .insert("valenport_yeomanry".into(), -1200.);
        assert_eq!(
            dir.decode_character(&original.to_json(), "0.380").unwrap(),
            original
        );
    }
}

#[test]
fn oakhaven_accepts_every_elf_and_sylvan_start() {
    use solvane_rules::society::Guards;
    let r = rules();
    for people in ["elf", "sylvan"] {
        for class in r.classes_of(people).unwrap() {
            for faith in r.deities_of(people, class).unwrap() {
                for id in ["oakhaven_militia", "pineward_rangers"] {
                    let v = r
                        .starting_standing(people, class, faith.as_deref(), id)
                        .unwrap();
                    assert!(
                        matches!(r.tier_of(v).guards, Guards::Ignore | Guards::Aid),
                        "{people} {class} {faith:?} {id} {v}"
                    );
                }
            }
        }
    }
}

#[test]
fn valenport_only_corrects_exact_old_starts_and_only_once() {
    let r = rules();
    let dir = SaveDir::new(PathBuf::new(), r);
    for (faith, old_guard, new_guard) in [
        (None, 500., -300.),
        (Some("nyssara"), 500., -300.),
        (Some("malakor"), -1900., -600.),
        (Some("morvath"), -1900., -600.),
    ] {
        let mut c = r
            .new_character(
                &new("Aerith", "human", "necromancer", faith, 1.7),
                "0.311",
                1,
            )
            .unwrap();
        c.standing.insert("valenport_guard".into(), old_guard);
        c.standing.insert("valenport_yeomanry".into(), 850.);
        if faith == Some("nyssara") {
            c.standing.insert("order_of_the_dawnwarden".into(), -800.);
        }
        let migrated = dir.decode_character(&c.to_json(), "0.312").unwrap();
        assert_eq!(migrated.standing["valenport_guard"], new_guard);
        assert_eq!(migrated.standing["valenport_yeomanry"], new_guard);
        assert_eq!(migrated.standing["order_of_the_dawnwarden"], -600.);
        // Nyssara exercises both the road and the temple corrections.
        if faith != Some("nyssara") {
            continue;
        }
        // Half-point gains and losses from faction ripples must survive,
        // even alongside an unchanged standing with a neighbouring faction.
        c.game = "0.074".into();
        c.standing.insert("valenport_guard".into(), old_guard - 0.5);
        c.standing.insert("order_of_the_dawnwarden".into(), -799.5);
        let mut back = dir.decode_character(&c.to_json(), "0.312").unwrap();
        assert_eq!(back.standing["valenport_guard"], old_guard - 0.5);
        assert_eq!(back.standing["order_of_the_dawnwarden"], -799.5);
        assert_eq!(back.standing["valenport_yeomanry"], new_guard);
        back.standing.insert("valenport_guard".into(), old_guard);
        back.standing
            .insert("order_of_the_dawnwarden".into(), -800.);
        assert_eq!(
            dir.decode_character(&back.to_json(), "0.313").unwrap(),
            back
        );
    }
    // A traveller's unrelated standing may happen to equal an old default.
    let mut elf = r
        .new_character(&new("Aerith", "elf", "wizard", None, 1.8), "0.311", 1)
        .unwrap();
    elf.standing.insert("valenport_guard".into(), -1900.);
    assert_eq!(dir.decode_character(&elf.to_json(), "0.312").unwrap(), elf);
}

#[test]
fn deity_choices_come_from_people_and_class() {
    let r = rules();
    let d = r.deities_of("elf", "paladin").unwrap();
    assert_eq!(
        d,
        vec![Some("solarius".to_string())],
        "elf deities in the light_order triad"
    );
    let w = r.deities_of("orc", "warrior").unwrap();
    assert_eq!(w[0], None, "warriors may be agnostic");
    assert!(r
        .classes_of("dwarf")
        .unwrap()
        .contains(&"magician".to_string()));
}

#[test]
fn names_are_checked() {
    for ok in ["Ysolde", "Kel'tha", "Ann-Mari", "Ödrun"] {
        check_name(ok).unwrap_or_else(|e| panic!("{ok}: {e}"));
    }
    for bad in [
        "Al",
        "ysolde",
        "Kel''tha",
        "Ann-",
        "R2D2",
        "Averyveryverylongname",
    ] {
        assert!(check_name(bad).is_err(), "{bad} should be refused");
    }
}

#[test]
fn characters_round_trip_with_rotating_backups() {
    let r = rules();
    let dir = SaveDir::new(scratch("rotate"), r);
    let mut c = r
        .new_character(
            &new("Ysolde", "human", "cleric", Some("aurelia"), 1.66),
            "0.065",
            10,
        )
        .unwrap();
    for i in 0..5 {
        c.played_s = i as f64;
        c.saved_at = 10 + i;
        dir.save_character(&c).unwrap();
    }
    let back = dir.load_character("ysolde", "0.065").unwrap();
    assert_eq!(back, c, "the file holds exactly what was saved");
    let p = dir.character_path("ysolde");
    for n in 1..=r.session.save.backups {
        let b = PathBuf::from(format!("{}.{n}", p.display()));
        let old = CharacterSave::from_json(&std::fs::read_to_string(&b).unwrap(), "0.065").unwrap();
        assert_eq!(old.played_s, (4 - n) as f64, "backup .{n} is {n} saves old");
    }
    let extra = PathBuf::from(format!("{}.{}", p.display(), r.session.save.backups + 1));
    assert!(!extra.exists(), "no more backups than session.json says");
    assert!(dir.taken("Ysolde"));
    let listed = dir.characters("0.065");
    assert_eq!(listed.len(), 1);
    dir.delete_character("ysolde").unwrap();
    assert!(dir.characters("0.065").is_empty());
    let _ = std::fs::remove_dir_all(&dir.root);
}

#[test]
fn a_newer_save_refuses_and_names_both_versions() {
    let r = rules();
    let c = r
        .new_character(
            &new("Ysolde", "human", "cleric", Some("aurelia"), 1.66),
            "0.065",
            1,
        )
        .unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&c.to_json()).unwrap();
    v["format"] = (FORMAT + 1).into();
    let e = CharacterSave::from_json(&v.to_string(), "0.065")
        .unwrap_err()
        .0;
    assert!(
        e.contains(&format!("format {}", FORMAT + 1)) && e.contains("0.065"),
        "{e}"
    );
    let e = CharacterSave::from_json("{\"name\": \"x\"}", "0.065")
        .unwrap_err()
        .0;
    assert!(e.contains("not a Solvane save"), "{e}");
}

/// The first format, as the game wrote it: every later format must still
/// read it (through the migrations). Never edit the fixture; add new ones.
#[test]
fn format_1_fixture_still_loads() {
    let p = solvane_base::repo::root().join("rules/tests/fixtures/character_format1.json");
    let c = CharacterSave::from_json(&std::fs::read_to_string(p).unwrap(), "test").unwrap();
    assert_eq!(c.name, "Ysolde");
    assert_eq!(c.format, FORMAT);
    assert!(c.boss_rewards.is_empty());
    assert_eq!(c.pet, None);
    let w = solvane_base::repo::root().join("rules/tests/fixtures/world_format1.json");
    let w = WorldSave::from_json(&std::fs::read_to_string(w).unwrap(), "test").unwrap();
    assert_eq!(w.format, FORMAT);
    assert_eq!(
        w.dead,
        vec![DeadMob {
            camp: "redjaw_lookout".into(),
            slot: 0,
            respawn_in_s: 95.5
        }]
    );
}

#[test]
fn format_2_preserves_existing_progress_without_granting_a_pet() {
    let text = include_str!("fixtures/character_format2.json");
    let mut c = CharacterSave::from_json(text, "test").unwrap();
    assert_eq!(c.format, FORMAT);
    assert_eq!(c.pet, None);
    assert!(c.boss_rewards.contains("war_chief_ironmaw"));
    assert_eq!(c.bars.get(0, 0), Some("elemental_bolt"));
    assert_eq!(c.bars.get(0, 1), Some("summon_elemental"));
    c.pet = Some("air_elemental".into());
    assert_eq!(CharacterSave::from_json(&c.to_json(), "test").unwrap(), c);

    let text = include_str!("fixtures/world_format2.json");
    let w = WorldSave::from_json(text, "test").unwrap();
    assert_eq!(w.format, FORMAT);
    assert_eq!(w.bosses_killed, ["war_chief_ironmaw"]);
    assert_eq!(w.dead[0].respawn_in_s, 95.5);
    assert_eq!(WorldSave::from_json(&w.to_json(), "test").unwrap(), w);
}

#[test]
fn guide_progress_migrates_and_stays_with_one_character() {
    let mut prior: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/character_format2.json")).unwrap();
    prior["format"] = 5.into();
    let mut hero = CharacterSave::from_json(&prior.to_string(), "test").unwrap();
    assert_eq!(hero.format, FORMAT);
    assert!(!hero.guide.muted());
    assert!(!hero.guide.done("move"));
    let other = hero.clone();

    hero.guide.complete("move");
    hero.guide.complete("move");
    hero.guide.set_muted(true);
    let mut loaded = CharacterSave::from_json(&hero.to_json(), "test").unwrap();
    assert!(loaded.guide.done("move"));
    assert!(!loaded.guide.done("map"));
    assert!(loaded.guide.muted());
    let saved = serde_json::to_value(&loaded.guide).unwrap();
    assert_eq!(saved["completed"], serde_json::json!(["move"]));

    loaded.guide.set_muted(false);
    assert!(!loaded.guide.muted());
    assert!(loaded.guide.done("move"));
    loaded.guide.set_muted(true);
    loaded.guide.reset();
    assert_eq!(loaded, other);

    // Keep sibling modules on the same mutation path as the guide UI.
    let (_, fields) = include_str!("../src/save.rs")
        .split_once("pub struct GuideProgress {")
        .unwrap();
    let (fields, _) = fields.split_once('}').unwrap();
    assert!(!fields.contains("pub"), "guide state must stay private");
}

#[test]
fn old_dismissals_stay_quiet_and_new_evidence_survives_reload() {
    use solvane_rules::save::GuideProgress;
    let mut guide: GuideProgress =
        serde_json::from_str(r#"{"completed":["gear"],"muted":false}"#).unwrap();
    assert!(guide.quiet("gear") && !guide.done("gear"));
    guide.see("vendor");
    guide.retire("vendor", true);
    guide.try_action("mechanism");
    guide.complete("gear");
    let loaded: GuideProgress =
        serde_json::from_str(&serde_json::to_string(&guide).unwrap()).unwrap();
    assert_eq!(loaded, guide);
    assert!(loaded.done("gear") && !loaded.lesson("gear").seen);
    assert!(loaded.lesson("vendor").seen && loaded.lesson("vendor").dismissed);
    assert!(!loaded.done("vendor"));
    assert!(loaded.lesson("mechanism").tried && !loaded.done("mechanism"));
}
