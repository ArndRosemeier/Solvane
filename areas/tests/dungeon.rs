//! The dungeon files in data/dungeons pass their checks against the land.
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::Warren;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use std::path::PathBuf;
use std::sync::Arc;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

#[test]
fn gnollcrag_warrens_fits_its_hill() {
    let w = Warren::load(&data().join("dungeons"), "gnollcrag_warrens").expect("warren");
    let map = WorldMap::load(&data(), "veridia").expect("map");
    let place = map
        .places
        .iter()
        .find(|p| p.id == w.file.place)
        .expect("its place is on the map");
    let yard = w.file.site.yard.at;
    assert!(
        (place.at[0] - yard[0]).hypot(place.at[1] - yard[2]) < 5.0,
        "the place is the yard"
    );
    let patch = Arc::new(Area::load(&data().join("areas"), "suncoast_patch").expect("patch"));
    let c = Continent::new(map, Some(patch), 8.0);
    let problems = w.problems(|x, z| w.shape_height(x, z, c.height(x, z)));
    assert!(problems.is_empty(), "{problems:#?}");
    // The road comes in level with the yard.
    let road = c
        .road_at(w.file.site.gorge.to[0], w.file.site.gorge.to[2])
        .expect("the road reaches the gorge's head");
    assert!(
        (road.height - yard[1]).abs() < 0.6,
        "road {} vs yard {}",
        road.height,
        yard[1]
    );
}

/// The rock at each end of the mouth's doorway is cut exactly to the
/// doorway's outline (less the overlap): just inside it is air, just
/// outside it is rock, all the way round.
#[test]
fn the_mouth_is_cut_to_its_doorway() {
    use solvane_areas::dungeon::{DOOR_SQUARENESS, GATE_OVERLAP_M, GATE_SUNK_M};
    let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let w = Warren::load(&data.join("dungeons"), "gnollcrag_warrens").unwrap();
    let g = &w.file().gates[0];
    for end in [&g.outside, &g.inside] {
        let yaw = end.yaw_deg.to_radians();
        let across = [yaw.cos(), -yaw.sin()];
        let (a, b) = (
            g.width_m * 0.5 - GATE_OVERLAP_M,
            g.height_m * 0.5 - GATE_OVERLAP_M,
        );
        let mid = g.height_m * 0.5 - GATE_SUNK_M;
        for i in 0..48 {
            let t = i as f32 / 48.0 * std::f32::consts::TAU;
            let (c, s) = (t.cos(), t.sin());
            let e = 2.0 / DOOR_SQUARENESS;
            let (x, y) = (
                c.signum() * c.abs().powf(e) * a,
                mid + s.signum() * s.abs().powf(e) * b,
            );
            if y < 0.3 {
                continue; // under the floor
            }
            let at = |k: f32| {
                [
                    end.at[0] + across[0] * x * k,
                    end.at[1] + mid + (y - mid) * k,
                    end.at[2] + across[1] * x * k,
                ]
            };
            assert!(
                w.open(at(0.9)) > 0.0,
                "air just inside the outline at {t:.2}"
            );
            assert!(
                w.open(at(1.1)) < 0.0,
                "rock just outside the outline at {t:.2}"
            );
        }
    }
}
