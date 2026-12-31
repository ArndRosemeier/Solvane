//! The floor under points, for the rounds of a crew (docs/dungeons/crews.md): the points of every
//! passage from one room to the next, on its middle line, with the floor under each.
//!
//! ```text
//! cargo run --release -p solvane_areas --example floors -- <dungeon> <room> <room> ...
//! ```
use solvane_areas::dungeon::{PieceKind, Warren};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [id, rooms @ ..] = args.as_slice() else { panic!("floors <dungeon> <room> <room> ...") };
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), id).expect("the dungeon");
    for ends in rooms.windows(2) {
        let [a, b] = [&ends[0], &ends[1]];
        let way = w.file().pieces.iter().find(|p| p.id == format!("{a}_to_{b}") || p.id == format!("{b}_to_{a}"));
        let Some(PieceKind::Tunnel { points, .. }) = way.map(|p| &p.kind) else { panic!("no way from {a} to {b}") };
        let mut line: Vec<[f32; 3]> = points.clone();
        if way.is_some_and(|p| p.id.starts_with(&format!("{b}_to_"))) {
            line.reverse();
        }
        println!("{a} -> {b}");
        for [x, y, z] in line {
            match w.floor_below([x, y + 1.5, z], 6.) {
                Some(f) => println!("  [{x:.1}, {f:.2}, {z:.1}]"),
                None => println!("  [{x:.1}, {y:.2}, {z:.1}] has no floor"),
            }
        }
    }
}
