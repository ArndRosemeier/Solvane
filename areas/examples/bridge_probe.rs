//! Every road bridge and how its ends sit: `cargo run --release -p solvane_areas --example bridge_probe`
use solvane_areas::bridges::ends_grounded;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::Warren;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use std::path::PathBuf;
use std::sync::Arc;
fn main() {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let map = WorldMap::load(&data, "veridia").expect("map");
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
    let c = Continent::new(map, Some(patch), 16.0).with_dungeons(
        Warren::load_all(&data.join("dungeons"))
            .expect("dungeons")
            .into_iter()
            .map(Arc::new)
            .collect(),
    );
    for b in &c.bridges {
        let [a, e] = b.ends();
        println!(
            "{} over {} at {:?}: ends {:?} {:?}, length {:.1}, water {:.1}, bed {:.1}: {}",
            c.roads[b.road].id,
            c.rivers[b.river].id,
            b.crossing,
            a,
            e,
            b.length(),
            b.water,
            b.bed,
            ends_grounded(b.ends(), b.width_m, &|x, z| c.height(x, z)).unwrap_or("grounded".into())
        );
    }
}
