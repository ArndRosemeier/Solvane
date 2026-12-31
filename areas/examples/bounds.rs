//! The boxes of land that dungeons claim, and which of them overlap: `bounds [<id>]`. The game
//! refuses a dungeon with a way in from a town when its box overlaps another's.
use solvane_areas::dungeon::Warren;

fn main() {
    let only = std::env::args().nth(1);
    let all = Warren::load_all(&solvane_base::repo::data().join("dungeons")).expect("dungeons");
    for w in all.iter().filter(|w| only.as_deref().is_none_or(|id| id == w.id())) {
        let (min, max) = w.bounds();
        println!("{}: x {:.1} to {:.1}, z {:.1} to {:.1}", w.id(), min[0], max[0], min[2], max[2]);
        for other in all.iter().filter(|o| o.id() != w.id()) {
            let (lo, hi) = other.bounds();
            if [0, 2].into_iter().all(|i| min[i] <= hi[i] && max[i] >= lo[i]) {
                println!("  overlaps {}: x {:.1} to {:.1}, z {:.1} to {:.1}", other.id(), lo[0], hi[0], lo[2], hi[2]);
            }
        }
    }
}
