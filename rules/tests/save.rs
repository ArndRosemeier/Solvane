//! Saves and character creation (rules/src/save.rs). Each test was watched
//! failing once before it was trusted.

use solvane_rules::save::{
    check_name, Body, CharacterSave, DeadMob, Look, NewCharacter, SaveDir, WorldSave, FORMAT,
};
use solvane_rules::Rules;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| {
        Rules::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).expect("data/ loads")
    })
}

fn look(height_m: f32) -> Look {
    Look {
        body: Body::F,
        height_m,
        face_seed: 7,
        face: [("jaw".to_string(), 0.4)].into_iter().collect(),
        skin_tone: -0.2,
        hair: "Hair_L_Braids".into(),
        beard: String::new(),
        hair_colour: "#5a3b22".into(),
        eye_colour: "#4f7a55".into(),
        skin_colour: String::new(),
    }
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
    assert!(c.inventory.worn().len() > 3, "starts dressed and armed");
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
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/character_format1.json");
    let c = CharacterSave::from_json(&std::fs::read_to_string(p).unwrap(), "test").unwrap();
    assert_eq!(c.name, "Ysolde");
    assert_eq!(c.format, FORMAT);
    assert!(c.boss_rewards.is_empty());
    assert_eq!(c.pet, None);
    let w = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/world_format1.json");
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
