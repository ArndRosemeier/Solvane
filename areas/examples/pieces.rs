use solvane_areas::Area;
fn main() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/areas");
    let a = Area::load(&dir, "suncoast_patch").unwrap();
    for (id, p) in &a.landmark_pieces {
        println!("{id}: {:?}", p);
    }
    println!(
        "barrow0: {:?}",
        a.pois
            .iter()
            .find(|p| p.recipe == "barrow")
            .map(|p| &p.pieces[..3])
    );
}
