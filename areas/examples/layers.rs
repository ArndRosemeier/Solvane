//! The height after each land layer at points: `cargo run -p solvane_areas --example layers -- x z [x z ...]`
use solvane_areas::continent::Continent;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use std::path::PathBuf;
use std::sync::Arc;

fn main() {
    let a: Vec<f32> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let map = WorldMap::load(&data, "veridia").expect("map");
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
    let c = Continent::new(map, Some(patch), 32.0);
    for p in a.chunks_exact(2) {
        println!(
            "{p:?}: {:?} water {:?} river {:?} road {:?}",
            c.layers(p[0], p[1]),
            c.water_level(p[0], p[1]),
            c.river_at(p[0], p[1]),
            c.road_at(p[0], p[1])
        );
    }
}
