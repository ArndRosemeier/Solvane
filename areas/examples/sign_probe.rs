//! Every road signpost, its arms and the nearest settlement: `cargo run --release -p solvane_areas --example sign_probe`
use solvane_areas::continent::Continent;
use solvane_areas::pockets::PocketPlan;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use solvane_base::flat;
use std::sync::Arc;
fn main() {
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").expect("map");
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
    let c = Continent::new(map, Some(patch), 32.0);
    let plan = PocketPlan::load(&data, "veridia", &c).expect("pockets");
    for s in &plan.wayfinding.signposts {
        let near = c
            .map
            .places
            .iter()
            .filter(|p| p.kind == "settlement")
            .map(|p| (p.id.clone(), flat::dist(p.at, s.at)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        let arms: Vec<String> = s
            .arms
            .iter()
            .map(|a| format!("{} {:.0}m @{:.0}", a.label, a.distance_m, a.yaw_deg))
            .collect();
        println!(
            "{} at {:?} near {} ({:.0} m): {}",
            s.id,
            s.at,
            near.0,
            near.1,
            arms.join(" | ")
        );
    }
    println!("milestones {}", plan.wayfinding.milestones.len());
    // The signpost a camp stands at a crossroads village (camps::SIGNPOST).
    for p in c
        .map
        .places
        .iter()
        .filter(|p| p.id == "hanging_tree_crossroads")
    {
        match solvane_areas::pockets::signpost_at(&c, "camp", p.at) {
            Some(s) => {
                let arms: Vec<String> = s
                    .arms
                    .iter()
                    .map(|a| format!("{} {:.0}m @{:.0}", a.label, a.distance_m, a.yaw_deg))
                    .collect();
                println!(
                    "camp sign at {} ({:?}, {}): {}",
                    p.id,
                    s.people,
                    s.town,
                    arms.join(" | ")
                );
            }
            None => println!("camp sign at {}: no road", p.id),
        }
    }
}
