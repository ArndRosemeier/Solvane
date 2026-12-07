//! The rules the continent's macro map is held to (data/world/README.md).

use solvane_areas::world::WorldMap;
use std::path::PathBuf;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn veridia() -> WorldMap {
    WorldMap::load(&data(), "veridia").expect("veridia's map loads")
}

#[test]
fn the_map_holds() {
    let m = veridia();
    let problems = m.problems();
    for p in &problems {
        println!("{p}");
    }
    assert!(
        problems.is_empty(),
        "{} problems in data/world/veridia/map.json",
        problems.len()
    );
}

#[test]
fn regions_are_the_bestiary_zones() {
    let m = veridia();
    let text = std::fs::read_to_string(data().join("bestiary.json")).unwrap();
    let b: serde_json::Value = serde_json::from_str(&text).unwrap();
    let zones: Vec<_> = b["zones"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|z| z["continent"] == "veridia")
        .collect();
    assert_eq!(zones.len(), m.regions.len(), "one region per Veridia zone");
    for z in zones {
        let id = z["id"].as_str().unwrap();
        let r = m
            .region(id)
            .unwrap_or_else(|| panic!("no region for zone {id}"));
        let lv = [
            z["levels"][0].as_u64().unwrap() as u32,
            z["levels"][1].as_u64().unwrap() as u32,
        ];
        assert_eq!(r.levels, lv, "{id}: levels differ from the bestiary");
    }
}

#[test]
fn the_suncoast_patch_keeps_its_place() {
    let m = veridia();
    let patch = m
        .maps
        .iter()
        .find(|r| r.id == "suncoast_patch")
        .expect("the patch is on the map");
    assert_eq!(patch.at, [0.0, 0.0]);
    // Its whole square kilometre is Suncoast land.
    for x in [-500.0, 0.0, 500.0] {
        for z in [-500.0, 0.0, 500.0] {
            assert!(m.on_land([x, z]), "patch corner {x},{z} in the sea");
            assert_eq!(
                m.region_at([x, z]).id,
                "suncoast_downs",
                "patch point {x},{z}"
            );
        }
    }
}

#[test]
fn every_alpha_region_has_a_settlement() {
    let m = veridia();
    for r in m.regions.iter().filter(|r| r.alpha) {
        assert!(
            m.places
                .iter()
                .any(|p| p.region == r.id && p.kind == "settlement"),
            "{} has no settlement",
            r.id
        );
    }
}

#[test]
fn valenport_has_its_harbour_and_quarters() {
    let map = veridia();
    let v = map.places.iter().find(|p| p.id == "valenport").unwrap();
    assert!(v.harbour.is_some());
    assert_eq!(v.districts.len(), 2);
    assert_eq!(v.wall.as_ref().map(|w| w.kind.as_str()), Some("stone"));
}
