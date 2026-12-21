//! The start towns and the GM gate's destinations against the map
//! (data/world/veridia/starts.json, destinations.json).

use solvane_areas::destinations::{Destinations, Spot, Starts};
use solvane_areas::world::WorldMap;
use std::path::PathBuf;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn veridia() -> WorldMap {
    WorldMap::load(&data(), "veridia").expect("veridia's map loads")
}

fn peoples() -> Vec<String> {
    let text = std::fs::read_to_string(data().join("races.json")).unwrap();
    let races: serde_json::Value = serde_json::from_str(&text).unwrap();
    races
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn every_people_starts_in_a_settlement_of_the_map() {
    let starts = Starts::load(&data(), "veridia").expect("starts.json loads");
    let peoples = peoples();
    let problems = starts.problems(&veridia(), peoples.iter().map(String::as_str));
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(
        starts.of("halfling").unwrap().place.as_deref(),
        Some("brambleford")
    );
    assert!(starts.of("mermaid").is_err());
}

#[test]
fn the_shared_opening_is_opt_in_and_keeps_all_regional_starts_available() {
    let starts = Starts::load(&data(), "veridia").unwrap();
    let pilot = starts.clone().opening(Some("pilot")).unwrap();
    let people = peoples();
    assert!(pilot.problems(&veridia(), people.iter().map(String::as_str)).is_empty());
    for id in &people {
        assert_eq!(pilot.of(id).unwrap(), starts.of("goblin").unwrap());
    }
    assert!(pilot.of("mermaid").is_err());
    assert!(starts.clone().opening(Some("typo")).is_err());
    assert_eq!(starts.clone().opening(None).unwrap(), starts);
}

#[test]
fn woodland_peoples_arrive_on_the_pineward_gate_road() {
    let starts = Starts::load(&data(), "veridia").unwrap();
    let map = veridia();
    for people in ["elf", "sylvan"] {
        let start = starts.of(people).unwrap();
        let town = map
            .places
            .iter()
            .find(|p| Some(&p.id) == start.place.as_ref())
            .unwrap();
        assert_eq!(town.region, "oakhaven_the_pineward_march", "{people}");
        assert_eq!(start.spot.as_deref(), Some("gate"), "{people}");
    }
}

#[test]
fn the_gates_destinations_are_on_the_map() {
    let d = Destinations::load(&data(), "veridia").expect("destinations.json loads");
    let problems = d.problems(&veridia());
    assert!(problems.is_empty(), "{problems:#?}");
    assert!(d.of_group("towns").count() >= 5);
}

#[test]
fn a_bad_spot_says_what_is_wrong() {
    let map = veridia();
    let bad = |s: Spot| s.problems(&map, "x").join("; ");
    let none = bad(Spot::default());
    assert!(none.contains("exactly one"), "{none}");
    let unknown = bad(Spot {
        place: Some("atlantis".into()),
        ..Spot::default()
    });
    assert!(unknown.contains("no place `atlantis`"), "{unknown}");
    let spot = bad(Spot {
        place: Some("west_way_spire".into()),
        spot: Some("inn".into()),
        ..Spot::default()
    });
    assert!(spot.contains("needs a settlement"), "{spot}");
    let two = bad(Spot {
        place: Some("oakhaven".into()),
        camp: Some("redjaw_lookout".into()),
        ..Spot::default()
    });
    assert!(two.contains("exactly one"), "{two}");
    let herd = Spot {
        wildlife: Some("red_deer".into()),
        place: Some("oakhaven".into()),
        ..Spot::default()
    };
    assert!(herd.problems(&map, "x").is_empty());
}
