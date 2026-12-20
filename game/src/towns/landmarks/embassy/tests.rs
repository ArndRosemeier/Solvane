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
