//! The start towns and the GM gate's destinations against the map
//! (data/world/veridia/starts.json, destinations.json).

use solvane_areas::destinations::{Destinations, Spot, Starts};
use solvane_areas::world::WorldMap;

fn veridia() -> WorldMap {
    WorldMap::load(solvane_base::repo::data(), "veridia").expect("veridia's map loads")
}

fn peoples() -> Vec<String> {
    let text = std::fs::read_to_string(solvane_base::repo::data().join("races.json")).unwrap();
    let races: serde_json::Value = serde_json::from_str(&text).unwrap();
    races
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn every_people_starts_in_cinderwick_market() {
    let starts = Starts::load(solvane_base::repo::data(), "veridia").expect("starts.json loads");
    let peoples = peoples();
    let problems = starts.problems(&veridia(), peoples.iter().map(String::as_str));
    assert!(problems.is_empty(), "{problems:#?}");
    for id in &peoples {
        let start = starts.of(id).unwrap();
        assert_eq!(start.place.as_deref(), Some("cinderwick"), "{id}");
        assert_eq!(start.spot.as_deref(), Some("market"), "{id}");
    }
    assert!(starts.of("mermaid").is_err());
}

#[test]
fn an_invalid_shared_start_is_reported_instead_of_falling_back() {
    let mut starts = Starts::load(solvane_base::repo::data(), "veridia").unwrap();
    starts.default_from = Some("mermaid".into());
    assert!(starts.of("elf").is_err());
    let errors = starts.problems(&veridia(), peoples().iter().map(String::as_str));
    assert!(errors
        .iter()
        .any(|e| e.contains("default_from") && e.contains("mermaid")));
}

#[test]
fn the_shared_start_preserves_the_regional_destinations() {
    let starts = Starts::load(solvane_base::repo::data(), "veridia").unwrap();
    let regional = starts.clone().regional();
    assert_eq!(starts.default_from.as_deref(), Some("goblin"));
    for (people, spot) in &starts.peoples {
        assert_eq!(regional.of(people).unwrap(), spot);
        assert_eq!(starts.of(people).unwrap(), regional.of("goblin").unwrap());
    }
    assert_eq!(
        regional.of("halfling").unwrap().place.as_deref(),
        Some("brambleford")
    );
}

#[test]
fn regional_woodland_arrivals_are_on_the_pineward_gate_road() {
    let starts = Starts::load(solvane_base::repo::data(), "veridia")
        .unwrap()
        .regional();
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
    let d =
        Destinations::load(solvane_base::repo::data(), "veridia").expect("destinations.json loads");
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
