//! The rules every authored map is held to (data/areas/README.md).

use solvane_areas::{data::PartShape, Area};
use solvane_base::flat;
use std::path::PathBuf;

fn dir() -> PathBuf {
    solvane_base::repo::data().join("areas")
}

fn patch() -> Area {
    Area::load(&dir(), "suncoast_patch").expect("suncoast_patch loads")
}

#[test]
#[ignore = "slow: 187 ms here, over the 100 ms fast-test limit"]
fn same_seed_same_land() {
    let (a, b) = (patch(), patch());
    assert_eq!(a.pois.len(), b.pois.len());
    let pa: Vec<_> = a.all_pieces().cloned().collect();
    let pb: Vec<_> = b.all_pieces().cloned().collect();
    assert_eq!(pa, pb);
    for (x, z) in [(0.0, 0.0), (-123.0, 321.0), (480.0, -470.0)] {
        assert_eq!(a.height(x, z), b.height(x, z));
    }
}

#[test]
#[ignore = "slow: 98 ms here, too close to the 100 ms fast-test limit"]
fn a_poi_is_always_in_sight() {
    let a = patch();
    let c = a.sight_coverage();
    println!("{} POIs, coverage {:.3}", a.pois.len(), c);
    for r in &a.map.pois.recipes {
        println!(
            "  {r}: {}",
            a.pois.iter().filter(|p| &p.recipe == r).count()
        );
    }
    assert!(
        c >= a.map.pois.coverage,
        "only {:.1}% of the ground sees a POI",
        c * 100.0
    );
}

#[test]
#[ignore = "slow: 93 ms here, too close to the 100 ms fast-test limit"]
fn every_recipe_is_used() {
    let a = patch();
    for r in &a.map.pois.recipes {
        assert!(a.pois.iter().any(|p| &p.recipe == r), "no {r} placed");
    }
}

#[test]
#[ignore = "slow: 94 ms here, too close to the 100 ms fast-test limit"]
fn no_two_pois_alike() {
    let a = patch();
    for (i, p) in a.pois.iter().enumerate() {
        for q in &a.pois[i + 1..] {
            if p.recipe != q.recipe {
                continue;
            }
            // Same parts in the same local arrangement would be a repeat.
            let shape = |poi: &solvane_areas::Poi| {
                let mut v: Vec<(String, i32, i32, i32)> = poi
                    .pieces
                    .iter()
                    .map(|s| {
                        (
                            s.part.clone(),
                            ((s.pos[0] - poi.at[0]) * 10.0) as i32,
                            ((s.pos[2] - poi.at[1]) * 10.0) as i32,
                            (s.scale[1] * 100.0) as i32,
                        )
                    })
                    .collect();
                v.sort();
                v
            };
            assert_ne!(shape(p), shape(q), "{} at {:?} repeats", p.recipe, q.at);
        }
    }
}

#[test]
#[ignore = "slow: 95 ms here, too close to the 100 ms fast-test limit"]
fn roads_and_hand_spots_stay_clear() {
    let a = patch();
    for p in &a.pois {
        let (d, w, _) = a.road(p.at[0], p.at[1]).unwrap();
        assert!(
            d > w * 0.5 + 2.0,
            "{} at {:?} stands on the road",
            p.recipe,
            p.at
        );
        for piece in &p.pieces {
            let (d, w, _) = a.road(piece.pos[0], piece.pos[2]).unwrap();
            assert!(
                d > w * 0.5,
                "a {} of {} stands on the road",
                piece.part,
                p.recipe
            );
        }
    }
}

#[test]
#[ignore = "slow: 96 ms here, too close to the 100 ms fast-test limit"]
fn the_road_is_level_across() {
    let a = patch();
    let road = &a.map.roads[0];
    for w in road.points.windows(2) {
        let mid = [(w[0][0] + w[1][0]) * 0.5, (w[0][1] + w[1][1]) * 0.5];
        let (dx, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        let len = (dx * dx + dz * dz).sqrt();
        let (nx, nz) = (-dz / len, dx / len);
        let left = a.height(mid[0] + nx * 1.5, mid[1] + nz * 1.5);
        let right = a.height(mid[0] - nx * 1.5, mid[1] - nz * 1.5);
        assert!(
            (left - right).abs() < 0.3,
            "road tilts {:.2} m across at {mid:?}",
            left - right
        );
    }
}

#[test]
#[ignore = "slow: 98 ms here, too close to the 100 ms fast-test limit"]
fn the_landmark_stands_above_the_land() {
    let a = patch();
    let l = &a.map.landmarks[0];
    let top = a.height(l.at[0], l.at[1]);
    let b = a.map.bounds;
    let mut higher = 0;
    let mut n = 0;
    let mut z = b[1];
    while z <= b[3] {
        let mut x = b[0];
        while x <= b[2] {
            n += 1;
            if a.height(x, z) > top {
                higher += 1;
            }
            x += 25.0;
        }
        z += 25.0;
    }
    assert!(
        higher * 100 < n * 3,
        "{higher} of {n} points are higher than the landmark's hill"
    );
}

#[test]
#[ignore = "slow: 104 ms here, over the 100 ms fast-test limit"]
fn nothing_floats() {
    let a = patch();
    let piers: Vec<[f32; 3]> = a
        .all_pieces()
        .filter(|p| p.part == "pier")
        .map(|p| p.pos)
        .collect();
    let channels: Vec<[f32; 4]> = a
        .all_pieces()
        .filter(|p| p.part == "channel")
        .map(|p| [p.pos[0], p.pos[1], p.pos[2], p.scale[0]])
        .collect();
    for p in a.all_pieces() {
        let def = &a.parts.parts[&p.part];
        if def.shape == PartShape::Arch
            || ["channel", "tower_crown", "column", "capstone", "cornice"]
                .contains(&p.part.as_str())
        {
            continue; // stand on other pieces
        }
        // Bushes rooted in the silted channel stand on the deck.
        let on_deck = |c: &[f32; 4]| {
            flat::dist([c[0], c[2]], p.pos) < c[3] * 0.5 + 0.8 && (p.pos[1] - c[1]).abs() < 3.0
        };
        if p.part == "shrub" && channels.iter().any(on_deck) {
            continue;
        }
        // Blocks left on a broken pier's top stand on the pier.
        if p.part == "block" && piers.iter().any(|q| flat::dist(q, p.pos) < 1.2) {
            continue;
        }
        let g = a.height(p.pos[0], p.pos[2]);
        assert!(
            p.pos[1] <= g + 0.01,
            "{} at {:?} floats {:.2} m",
            p.part,
            p.pos,
            p.pos[1] - g
        );
    }
}

#[test]
#[ignore = "slow: 97 ms here, too close to the 100 ms fast-test limit"]
fn the_aqueduct_has_standing_and_broken_spans() {
    let a = patch();
    let pieces = &a.hand_pieces["broken_aqueduct"];
    let arches = pieces.iter().filter(|p| p.part == "arch").count();
    let piers = pieces.iter().filter(|p| p.part == "pier").count();
    let aq = a.map.hand_spots[0].aqueduct.as_ref().unwrap();
    assert_eq!(piers, aq.spans as usize + 1);
    let standing = aq.spans as usize - aq.broken_spans.len();
    // Every standing span has its arch; in the valley a lower row as well.
    assert!(
        arches > standing,
        "{arches} arches for {standing} standing spans"
    );
    // The valley makes the piers differ: the tallest is far taller than the shortest.
    let h: Vec<f32> = pieces
        .iter()
        .filter(|p| p.part == "pier")
        .map(|p| p.scale[1])
        .collect();
    let (lo, hi) = (
        h.iter().cloned().fold(f32::MAX, f32::min),
        h.iter().cloned().fold(0.0, f32::max),
    );
    assert!(hi > lo + 10.0, "piers {lo:.1} to {hi:.1} m");
    // The deck is level: every channel at one height.
    let ys: Vec<f32> = pieces
        .iter()
        .filter(|p| p.part == "channel")
        .map(|p| p.pos[1])
        .collect();
    assert!(ys.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-3));
}

#[test]
#[ignore = "slow: 99 ms here, too close to the 100 ms fast-test limit"]
fn fields_exist_but_do_not_cover_everything() {
    let a = patch();
    let b = a.map.bounds;
    let (mut fields, mut n) = (0, 0);
    let mut z = b[1];
    while z <= b[3] {
        let mut x = b[0];
        while x <= b[2] {
            n += 1;
            fields += a.cover(x, z).in_field as usize;
            x += 10.0;
        }
        z += 10.0;
    }
    let share = fields as f32 / n as f32;
    println!("fields cover {:.0}%", share * 100.0);
    assert!(
        share > 0.01 && share < 0.45,
        "fields cover {:.0}%",
        share * 100.0
    );
}

/// The patch and the continent grow fields by one rule: the patch's homes
/// are farming settlements of the continent's map, where that map has them,
/// and both reach as far.
#[test]
fn the_patchs_homes_are_farming_places_of_the_continent() {
    use solvane_areas::{data::MapFile, world::WorldMap};
    let data = dir().join("..");
    let json = |path: PathBuf| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(&path).expect("file")).expect("json")
    };
    let patch: MapFile =
        serde_json::from_value(json(dir().join("maps/suncoast_patch.json"))).expect("map");
    let world = WorldMap::load(&data, "veridia").expect("veridia");
    assert!(
        !patch.homes.is_empty(),
        "the patch has barley, so someone farms it"
    );
    for h in &patch.homes {
        let p = world.places.iter().find(|p| p.id == h.place);
        let p = p.unwrap_or_else(|| panic!("{} is no place of Veridia", h.place));
        assert!(p.farms(), "{} does not farm", h.place);
        assert_eq!(
            (p.at, p.footprint_m),
            (h.at, Some(h.footprint_m)),
            "{}",
            h.place
        );
    }
    let own = json(dir().join(format!("biomes/{}.json", patch.biome)));
    let far = json(data.join(format!("world/veridia/biomes/{}.json", patch.biome)));
    assert_eq!(own["ground"]["fields"]["home_m"], far["farmland"]["home_m"]);
}

#[test]
#[ignore = "slow: loads the patch, about 100 ms"]
fn no_field_of_the_patch_lies_out_of_a_homes_reach() {
    let a = patch();
    let b = a.map.bounds;
    let (mut fields, mut z) = (0, b[1]);
    while z <= b[3] {
        let mut x = b[0];
        while x <= b[2] {
            if a.cover(x, z).in_field {
                fields += 1;
                assert!(
                    a.home_share(x, z) > 0.0,
                    "a field at ({x}, {z}) with nobody near"
                );
            }
            x += 10.0;
        }
        z += 10.0;
    }
    assert!(fields > 0);
}

#[test]
#[ignore = "slow: 101 ms here, over the 100 ms fast-test limit"]
fn fields_have_walls_and_hedges_and_the_road_its_walls() {
    let a = patch();
    let walls = a
        .bounds
        .iter()
        .filter(|p| p.part == "drystone_wall")
        .count();
    let hedges = a.bounds.iter().filter(|p| p.part == "shrub").count();
    println!("{walls} wall stretches, {hedges} hedge bushes");
    assert!(
        walls > 300 && hedges > 200,
        "{walls} walls, {hedges} hedges"
    );
    for p in &a.bounds {
        let (d, w, _) = a.road(p.pos[0], p.pos[2]).unwrap();
        assert!(
            d > w * 0.5 + 1.5,
            "a {} stands on the road at {:?}",
            p.part,
            p.pos
        );
    }
    // Walls along the road: some stretch lies about 5.5 m from its centre.
    let by_road = a
        .bounds
        .iter()
        .filter(|p| {
            p.part == "drystone_wall"
                && a.road(p.pos[0], p.pos[2])
                    .is_some_and(|(d, _, _)| (d - 5.5).abs() < 0.6)
        })
        .count();
    assert!(by_road > 40, "{by_road} wall stretches by the road");
}

#[test]
#[ignore = "slow: 100 ms here, too close to the 100 ms fast-test limit"]
fn the_ground_is_painted_whole_and_the_road_stays_clear_of_wild_grass() {
    let a = patch();
    let road = &a.map.roads[0];
    let on_road = road.points[road.points.len() / 2];
    // On the road centre: flags only, no long grass.
    let p = a.paint(on_road[0], on_road[1]);
    assert!(p[4] > 0.99, "road paint {p:?}");
    assert_eq!(a.wild(on_road[0], on_road[1]), 0.0);
    // Everywhere the roles add up to the whole ground.
    let mut wild = 0;
    for i in 0..400 {
        let (x, z) = (
            -480.0 + (i % 20) as f32 * 48.0,
            -480.0 + (i / 20) as f32 * 48.0,
        );
        let sum: f32 = a.paint(x, z).iter().sum();
        assert!((sum - 1.0).abs() < 1e-3, "paint at {x},{z} sums to {sum}");
        let w = a.wild(x, z);
        assert!((0.0..=1.0).contains(&w));
        wild += (w > 0.5) as usize;
    }
    // Some of the land is left wild, most is grazed.
    println!("{wild} of 400 points wild");
    assert!(wild > 10 && wild < 200, "{wild} of 400 points wild");
}
