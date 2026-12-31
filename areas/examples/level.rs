//! The level of the open land, to see who can live at a spot: `level <x> <z> ...`.
use solvane_areas::life::{LevelField, LifeData};

fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().expect("a number")).collect();
    assert!(!a.is_empty() && a.len() % 2 == 0, "<x> <z> ...");
    let data = solvane_base::repo::data();
    let c = solvane_areas::recipes::land_without_mesas(&data, "veridia");
    let field = LevelField::new(&c.map, &LifeData::load(&data, &c.map).expect("life"));
    for p in a.chunks_exact(2) {
        let p = [p[0], p[1]];
        println!("{:.0} {:.0}: a camp {:.1}, a place of the map {:.1}, {:.0} m high", p[0], p[1], field.at(&c, p), field.regions_at(&c, p), c.height(p[0], p[1]));
    }
}
