use solvane_areas::Area;
fn main() {
    let dir = solvane_base::repo::data().join("areas");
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
