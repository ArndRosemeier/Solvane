//! The rules the continent's macro map is held to (data/world/README.md).

use solvane_areas::world::WorldMap;

fn veridia() -> WorldMap {
    WorldMap::load(solvane_base::repo::data(), "veridia").expect("veridia's map loads")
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
    let text = std::fs::read_to_string(solvane_base::repo::data().join("bestiary.json")).unwrap();
    let b: serde_json::Value = serde_json::from_str(&text).unwrap();
    let zones = b["zones"].as_array().unwrap();
    // All surface homelands share the playable grid. The Under-Roots
    // require a separate vertical layer beneath the Reach.
    for z in zones.iter().filter(|z| z["continent"] != "under_roots") {
        let id = z["id"].as_str().unwrap();
        assert!(m.region(id).is_some(), "no region for zone {id}");
    }
    for r in m.charted() {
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
fn every_alpha_region_has_a_settlement_or_a_road_through_it() {
    let m = veridia();
    for r in m.regions.iter().filter(|r| r.alpha) {
        let settled = m.places.iter().any(|p| p.region == r.id && p.kind == "settlement");
        // Nobody lives in the Whispering Deepwood, and people walk through it all the same.
        let crossed = || m.roads.iter().flat_map(|road| &road.line).any(|p| m.region_at(*p).id == r.id);
        assert!(settled || crossed(), "{} has neither a settlement nor a road", r.id);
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
    for offset in [-20., 0., 20.] {
        for step in (60..=200).step_by(10) {
            assert!(!m.on_land([h.at[0] + offset, h.at[1] + step as f32]));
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

#[test]
fn the_concord_channel_stays_open_between_two_dry_landings() {
    let m = veridia();
    let pin = |id: &str| m.places.iter().find(|p| p.id == id).unwrap().at;
    let [x, north] = pin("concord_abutment");
    let [east, south] = pin("solkara_landing");
    let outer = m.landmass(pin("cinderwick")).unwrap();
    let rim = m.landmass(pin("solkara")).unwrap();
    assert!(rim != 0 && rim != outer);
    assert_eq!(east, x);
    assert!(south > north + 120.);
    for offset in [-20., 0., 20.] {
        assert_eq!(m.landmass([x + offset, north]), Some(outer));
        assert_eq!(m.landmass([x + offset, south]), Some(rim));
        for z in ((north + 60.) as i32..=(south - 60.) as i32).step_by(10) {
            assert!(!m.on_land([x + offset, z as f32]), "blocked at {z}");
        }
    }
    assert!(!m.on_land(pin("drowned_temple")));
    assert_eq!(m.landmass(pin("solkara_way_spire")), Some(rim));
    let road = |id: &str| m.roads.iter().find(|r| r.id == id).unwrap();
    let stair = road("ember_stair");
    let baths = road("bath_walk");
    assert_eq!(stair.line[0], pin("solkara_landing"));
    assert!(stair.line.contains(&pin("sun_terrace")));
    assert!(stair.line.contains(&baths.line[0]));
    assert!(baths.line[0][1] < pin("sun_terrace")[1]);
    for r in [stair, baths] {
        assert_eq!(r.line.last(), Some(&pin("solkara")));
        assert!(r.line.iter().all(|&p| m.landmass(p) == Some(rim)));
    }
    let court = pin("sun_terrace");
    assert!(solvane_areas::world::polyline_distance(&baths.line, court, false) > 50.);
}

#[test]
fn solkara_hunts_leave_the_return_roads_clear() {
    use solvane_areas::life::{rules, RegionLife};
    use solvane_areas::world::{dist, polyline_distance};
    let m = veridia();
    let pin = |id: &str| m.places.iter().find(|p| p.id == id).unwrap();
    let town = pin("solkara");
    let region = m.region_at(town.at);
    let load = |folder: &str, name: &str| {
        std::fs::read(solvane_base::repo::data().join(format!("world/veridia/{folder}/{name}.json"))).unwrap()
    };
    let biome: solvane_areas::recipes::RegionRecipe =
        serde_json::from_slice(&load("biomes", &region.biome)).unwrap();
    assert_eq!(biome.id, region.biome);
    let life: RegionLife = serde_json::from_slice(&load("regions", &region.id)).unwrap();
    let mut spots = vec![];
    for (place, recipe) in [
        ("warm_spring_cliffs", "glasswing_perch"),
        ("watch_camp_ember", "kiln_thief"),
        ("ash_gate", "dawnscale_roost"),
    ] {
        let site = pin(place);
        let mut count = 0;
        for hunt in life.at_places.iter().filter(|a| a.place == place) {
            assert_eq!(hunt.recipe, recipe);
            let at = [0, 1].map(|i| site.at[i] + hunt.offset_m[i]);
            assert_eq!(m.landmass(at), m.landmass(town.at));
            assert!(dist(at, town.at) >= town.footprint_m.unwrap() + rules::TOWN_M);
            assert!(dist(at, site.at) > site.footprint_m.unwrap());
            assert!(spots.iter().all(|&p| dist(p, at) >= rules::GROUP_GAP_M));
            for road in &m.roads {
                let gap = polyline_distance(&road.line, at, false) - road.width_m * 0.5;
                assert!(gap >= 8., "{recipe} at {at:?} on {}", road.name);
            }
            spots.push(at);
            count += 1;
        }
        assert!(count >= 2, "{place} needs a second solo pull");
    }
}

#[test]
fn far_shores_have_a_landing_and_a_destination_in_each_region() {
    let m = veridia();
    for (landing, homeland) in [
        ("kraghold_way_spire", "frozen_crown"),
        ("sylvaris_way_spire", "emerald_reach"),
        ("verdant_way_spire", "ashen_archipelago"),
    ] {
        let start = m.places.iter().find(|p| p.id == landing).unwrap();
        let mass = m.landmass(start.at).expect("landing on dry land");
        assert_ne!(mass, 0);
        let mut regions = std::collections::BTreeSet::new();
        for p in m.places.iter().filter(|p| m.landmass(p.at) == Some(mass)) {
            let r = m.region_at(p.at);
            assert_eq!(r.id, p.region, "{}", p.id);
            assert_eq!(m.region_continent(r), homeland);
            regions.insert(&r.id);
        }
        for r in m.regions.iter().filter(|r| m.region_continent(r) == homeland) {
            if r.label_at.and_then(|at| m.landmass(at)) == Some(mass) {
                assert!(regions.contains(&r.id), "no destination in {}", r.id);
            }
        }
    }
}

/// Every region of the one seamless world has wild life, in the alpha or
/// not: a table whose packs take open meadow (treeless land is all meadow
/// to the planner) and whose creatures fit every level of the region's
/// band (bestiary levels, two either way, as `fits_level` allows).
#[test]
fn every_region_lives_at_every_level_of_its_band() {
    use solvane_areas::life::LifeData;
    let m = veridia();
    let life = LifeData::load(solvane_base::repo::data(), &m).expect("life loads");
    let text = std::fs::read_to_string(solvane_base::repo::data().join("bestiary.json")).unwrap();
    let bestiary: serde_json::Value = serde_json::from_str(&text).unwrap();
    let levels = |id: &str| {
        bestiary["creatures"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .map(|c| {
                [
                    c["levels"][0].as_i64().unwrap(),
                    c["levels"][1].as_i64().unwrap(),
                ]
            })
            .unwrap_or_else(|| panic!("{id} is not in the bestiary"))
    };
    for r in m.charted() {
        let rl = life
            .regions
            .get(&r.id)
            .unwrap_or_else(|| panic!("{} has no life table", r.id));
        let lines: Vec<_> = rl
            .life
            .iter()
            .map(|l| (&life.recipes[&l.recipe], &life.habitats[&l.recipe]))
            .filter(|(recipe, _)| recipe.is_overland())
            .collect();
        assert!(
            lines.iter().any(|(_, h)| h.homes.contains_key("meadow")),
            "{}: no pack takes open meadow",
            r.id
        );
        for lvl in r.levels[0].max(1)..=r.levels[1] {
            let lvl = lvl as i64;
            assert!(
                lines
                    .iter()
                    .any(|(recipe, _)| recipe.mobs.iter().all(|mob| {
                        let [lo, hi] = levels(&mob.creature);
                        let want = lvl + mob.level as i64;
                        want + 2 >= lo && want - 2 <= hi
                    })),
                "{}: nothing lives at level {lvl}",
                r.id
            );
        }
    }
}
