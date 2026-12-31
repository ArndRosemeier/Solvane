//! How high the roof is over a cave's floor, as a grid of numbers: where a body can hang
//! (docs/dungeons/hangs.md). A `*` marks a roof level enough to cling to.
//!
//! `cargo run --release -p solvane_areas --example roofs -- <dungeon> <x> <floor y> <z> <half wide> <half long>`
use solvane_areas::dungeon::Warren;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [id, numbers @ ..] = args.as_slice() else { panic!("name a dungeon") };
    let numbers: Vec<f32> = numbers.iter().map(|n| n.parse().expect("a number")).collect();
    let [cx, y, cz, wide, long] = numbers[..] else { panic!("x, floor y, z, half wide, half long") };
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), id).unwrap();
    let xs: Vec<f32> = (0..=(2. * wide) as i32).map(|i| cx - wide + i as f32).collect();
    println!("       z  x from {} to {}", xs[0], xs[xs.len() - 1]);
    for z in (0..=(2. * long) as i32).map(|i| cz - long + i as f32) {
        let row: String = (xs.iter())
            .map(|&x| match (w.open([x, y + 1., z]) > 0.4).then(|| w.drawn_roof([x, y, z], 0.7)).flatten() {
                Some([low, spread]) => format!(" {:4.1}{}", low - y, if spread <= 1. { '*' } else { ' ' }),
                None => "   .  ".into(),
            })
            .collect();
        println!("{z:8.1}{row}");
    }
}
