use super::*;
use crate::dungeon::{hollow::in_route, DungeonLooks};

fn data() -> (Warren, DungeonLooks) {
    let dir = solvane_base::repo::data();
    let w = Warren::load(&dir.join("dungeons"), super::super::ID).unwrap();
    let looks = DungeonLooks::for_warren(&dir.join("looks/dungeons"), &w).unwrap();
    (w, looks)
}

#[test]
#[ignore = "slow: prepare seven district casts and all four entrance landmarks"]
fn the_deep_landmarks_keep_the_crossings_and_the_ladder_lips_clear() {
    let (w, looks) = data();
    let mut solids = Vec::new();
    let plan = Plan::prepare(&w, &mut solids).unwrap();
    let count: usize = plan
        .groups
        .iter()
        .flat_map(|group| &group.items)
        .map(|p| p.triangle_count())
        .sum();
    println!(
        "{} triangles, {} landmarks, {} lamps, {} stops",
        count,
        plan.groups.len(),
        plan.lights.len(),
        solids.len()
    );
    assert_eq!(plan.groups.len(), DEEP_ROOMS.len() + 4);
    assert!(count < 100_000);
    let eye = Vec3::from_array(looks.views["overlook"].eye);
    let window = Vec3::from_array(looks.views["overlook"].look);
    for lamp in &plan.lights {
        assert!(!lamp.shadows);
        let line = window - eye;
        let t = ((lamp.position - eye).dot(line) / line.length_squared()).clamp(0., 1.);
        assert!(
            lamp.position.distance(eye + t * line) > lamp.range,
            "light on the tower sight line: {lamp:?}"
        );
    }
    for (name, group) in DEEP_ROOMS.iter().zip(&plan.groups) {
        let eye = Vec3::from_array(looks.views[*name].eye);
        assert!(
            group.visible(eye) && w.open(eye.to_array()) > 0.25,
            "camera in rock: {name}"
        );
        assert!(!group.visible(eye.with_y(2.)));
        for (pose, half) in &solids {
            let d = pose.position - group.at.position;
            if d.y.abs() > half.y + 1. {
                continue;
            }
            assert!(
                !in_route(&w, pose.position.to_array()),
                "{name} on tunnel centreline at {d:?}"
            );
            assert!(
                d.x.abs() - half.x >= 4. && d.z.abs() - half.z >= 4.,
                "{name} blocked by {d:?}"
            );
        }
    }
    for entry in w.town_entries() {
        for (pose, half) in piers(entry) {
            let [x, _] = entry.local_xz(pose.position.x, pose.position.z);
            assert!(x.abs() - half.x > entry.width_m * 0.5 + 0.12);
        }
    }
}

#[test]
#[ignore = "slow: compare full seeded wall surveys of every district"]
fn each_district_reuses_its_own_stock_without_blocking_a_route() {
    let (w, looks) = data();
    let (_, second) = data();
    let dir = solvane_base::repo::data().join("looks/dungeons");
    let authored = DungeonLooks::load(&dir, w.id())
        .unwrap()
        .dressing
        .places
        .len();
    let goods = |looks: &DungeonLooks| {
        looks
            .dressing
            .places
            .iter()
            // (Lanterncap Wood has its own table and test.)
            .skip(authored + crate::dungeon::landmarks::lanterncap::stands() + crate::dungeon::landmarks::rustworks::stands() + crate::dungeon::landmarks::heart_works::stands() + crate::dungeon::landmarks::below_market::stands() + crate::dungeon::landmarks::blackwater::stands())
            .map(|p| {
                let id = p.chamber.as_deref().unwrap();
                let (at, _) = w.chamber_spot(id, p.at).unwrap();
                assert!(!in_route(&w, at), "{id} {at:?}");
                assert!(looks.dressing.props.contains_key(&p.prop));
                assert!(!DEEP_ROOMS.contains(&id));
                (id.to_owned(), p.prop.clone(), at, p.yaw_deg, p.scale)
            })
            .collect::<Vec<_>>()
    };
    let stock = goods(&looks);
    assert_eq!(stock, goods(&second));
    for district in DEEP_ROOMS {
        let wing = w
            .file()
            .wings
            .iter()
            .find(|wing| wing.pieces.iter().any(|id| id == district))
            .unwrap();
        assert!(
            stock.iter().any(|item| wing.pieces.contains(&item.0)),
            "{}",
            wing.name
        );
    }
    println!("{} placements outside the main chambers", stock.len());
}
