use super::*;
use crate::{embassies::CITIES, space::TownCover};

fn sample(city: &'static str) -> Station {
    Station {
        city,
        name: city,
        feet: [1580., 22.12, -4950.],
        yaw: 71.,
        hub: true,
    }
}

#[test]
fn embassy_lane_reaches_through_the_gate_on_its_own_floor() {
    let s = sample("valenport");
    let mut art = Art::default();
    Embassy::new(&mut art, &s).unwrap().hall().unwrap();
    let cover = TownCover::new(art.cover().collect());
    // Approach in the public station frame, independently of the workshop.
    let m = Place::default().with_yaw_deg(s.yaw).to_matrix();
    let point = |x, y, z| V::from_array(s.feet) + m.transform_vector3(v(x, y, z));
    for x in [-1.25, 0., 1.25] {
        for y in [0.05, 1.4, 3.6] {
            assert!(!cover.blocks(point(x, y, 7.), point(x, y, -1.2)));
            assert!(cover.blocks(point(x, y, -1.2), point(x, y, -3.)));
        }
        for z in [5.6, 3., 0., -1.2] {
            assert!(cover.blocks(point(x, 0.02, z), point(x, -0.02, z)));
        }
    }
    for x in [-1.97, 1.97] {
        assert!(cover.blocks(point(x, 1.6, 1.), point(x, 1.6, -1.)));
    }
    for src in [
        include_str!("../embassy.rs"),
        include_str!("hall.rs"),
        include_str!("crowns.rs"),
    ] {
        assert!(!src.contains("add_collider_box(") && !src.contains("place_prepared("));
        assert!(!src.contains(".solids."));
    }
}

#[test]
fn every_consulate_has_a_house() {
    for city in CITIES {
        House::of(city).unwrap();
    }
    assert!(House::of("unknown").is_err());
}

#[test]
#[ignore = "slow: build all nine dressed halls and their rooflines"]
fn the_nine_embassies_fit_their_plots() {
    for city in CITIES {
        let mut art = Art::default();
        let mut e = Embassy::new(&mut art, &sample(city)).unwrap();
        e.hall().unwrap();
        e.crown().unwrap();
        for mesh in [&e.w.cut, &e.w.light, &e.w.metal, &e.wood, &e.roof] {
            if let Some((a, b)) = mesh.bounds() {
                assert!(a.x >= -7. && b.x <= 7., "{city}: {a:?} to {b:?}");
                assert!(a.z >= -6. && b.z <= 3., "{city}: {a:?} to {b:?}");
            }
        }
    }
}

/// Every mesh of a dressed hall and its roofline, in the station's own frame.
fn dressed(city: &'static str) -> [(&'static str, Mesh); 6] {
    let mut art = Art::default();
    let mut e = Embassy::new(&mut art, &sample(city)).unwrap();
    e.hall().unwrap();
    e.crown().unwrap();
    let Embassy { w, wood, roof, .. } = e;
    [
        ("cut", w.cut),
        ("light", w.light),
        ("metal", w.metal),
        ("fine", w.fine),
        ("wood", wood),
        ("roof", roof),
    ]
}

/// The halls are boxes laid on each other: no two faces may share a plane.
#[test]
#[ignore = "slow: build all nine dressed halls and their rooflines"]
fn no_face_of_an_embassy_flickers() {
    let mut worst = (0., "");
    for city in CITIES {
        let mut check = engine::zfight::ZFightCheck::new();
        for (name, mesh) in dressed(city) {
            check.add(name, &mesh, Place::default());
        }
        let found = check.run();
        println!("{city}: {}", found.summary(25));
        for s in found.spots(2.) {
            if s.area > worst.0 {
                worst = (s.area, city);
            }
        }
    }
    assert!(worst.0 < 0.05, "{:.2} m² flickers in {}", worst.0, worst.1);
}

#[test]
#[ignore = "slow: build all nine dressed halls and their rooflines"]
fn nothing_of_an_embassy_hangs_in_the_air() {
    let mut hanging = 0;
    for city in CITIES {
        let mut check = engine::floating::FloatCheck::new(|p| p.y < 0.);
        for (name, mesh) in dressed(city) {
            check.add(name, &mesh, Place::default());
        }
        let found = check.run();
        println!("{city}: {found}");
        hanging += (found.hanging())
            .filter(|i| i.size() > 0.1 && i.nearest.is_none_or(|n| n > 0.05))
            .count();
    }
    assert_eq!(
        hanging, 0,
        "pieces of the halls hang in the air (printed above)"
    );
}

#[test]
fn embassy_letters_cover_every_route() {
    let dispatches = inscriptions::letters();
    assert_eq!(dispatches.len(), CITIES.len());
    for city in CITIES {
        let s = sample(city);
        assert_eq!(s.destination_name(), s.name);
        assert_eq!(Station { hub: false, ..s }.destination_name(), "Cinderwick");
        assert!(!dispatches[city].trim().is_empty());
    }
}

#[test]
#[ignore = "slow: cast all destination names and bake all embassy scrolls"]
fn both_shores_have_a_readable_name_and_dispatch() {
    let data = solvane_base::repo::data();
    let map = solvane_areas::world::WorldMap::load(&data, "veridia").unwrap();
    let mut count = 0;
    for s in solvane_areas::embassies::markers(&map) {
        let mut art = Art::default();
        let mut e = Embassy::new(&mut art, &s).unwrap();
        e.destination_board().unwrap();
        e.dispatch(V::ZERO).unwrap();
        assert_eq!(art.parts(), 2);
        count += 1;
    }
    assert_eq!(count, 2 * CITIES.len());
}
