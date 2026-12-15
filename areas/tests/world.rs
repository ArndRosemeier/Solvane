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
    let zones = b["zones"].as_array().unwrap();
    // Every mainland zone must still be present, including when a second
    // continent shares the grid. A neighbouring region uses its real zone.
    for z in zones.iter().filter(|z| z["continent"] == m.id.as_str()) {
        let id = z["id"].as_str().unwrap();
        assert!(m.region(id).is_some(), "no region for zone {id}");
    }
    for r in &m.regions {
        let id = &r.id;
        let z = zones
            .iter()
            .find(|z| z["id"].as_str() == Some(id.as_str()))
            .unwrap_or_else(|| panic!("no zone for region {id}"));
        assert_eq!(z["continent"], m.region_continent(r), "{id}: homeland");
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

#[test]
fn the_outer_isle_has_two_landfalls_and_a_clear_harbour() {
    let m = veridia();
    let pin = |id: &str| m.places.iter().find(|p| p.id == id).unwrap();
    let town = pin("cinderwick");
    let isle = m.landmass(town.at).expect("Cinderwick on land");
    assert_ne!(isle, 0);
    assert_eq!(
        m.region_continent(m.region_at(town.at)),
        "ashen_archipelago"
    );
    assert_eq!(m.landmass(pin("valenport_way_spire").at), Some(0));
    for id in ["cinderwick_way_spire", "concord_abutment", "salvage_beach"] {
        assert_eq!(m.landmass(pin(id).at), Some(isle), "{id}");
    }
    let h = town.harbour.as_ref().unwrap();
    let bridge = pin("concord_abutment");
    for offset in [-20., 0., 20.] {
        for step in (60..=200).step_by(10) {
            assert!(!m.on_land([h.at[0] + offset, h.at[1] + step as f32]));
        }
        for step in (60..=820).step_by(10) {
            assert!(!m.on_land([bridge.at[0] + offset, bridge.at[1] + step as f32]));
        }
    }

    // One detached settlement on the same island still needs a connecting road.
    let mut broken = m.clone();
    let mut isolated = town.clone();
    isolated.id = "isolated".into();
    isolated.at = [-2070., 3900.];
    isolated.footprint_m = Some(25.);
    isolated.harbour = None;
    let mut road = m.roads[0].clone();
    road.id = "detached".into();
    road.line = vec![isolated.at, [-2070., 3990.]];
    road.crossings.clear();
    broken.places.push(isolated);
    broken.roads.push(road);
    assert!(broken
        .problems()
        .iter()
        .any(|e| e == "isolated has no road to cinderwick"));
}
