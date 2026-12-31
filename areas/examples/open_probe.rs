//! Along each passage of a dungeon: `open_probe <id>` prints the points where one can't stand
//! (`tests::walk_line` asks the same of the drawn place, minutes later).
use solvane_areas::dungeon::{PieceKind, Warren};

fn main() {
    let id = std::env::args().nth(1).expect("open_probe <dungeon id>");
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), &id).expect("a dungeon");
    let mut bad = 0;
    for p in &w.file().pieces {
        let PieceKind::Tunnel { points, .. } = &p.kind else { continue };
        for s in points.windows(2) {
            let long = (0..3).map(|i| (s[1][i] - s[0][i]).powi(2)).sum::<f32>().sqrt();
            let n = long.ceil() as usize;
            for k in 0..=n {
                let at: [f32; 3] = std::array::from_fn(|i| s[0][i] + (s[1][i] - s[0][i]) * k as f32 / n as f32);
                let up = |y: f32| [at[0], y, at[2]];
                let Some(floor) = w.floor_below(up(at[1] + 1.5), 3.) else {
                    println!("{} {at:.1?}: no floor", p.id);
                    bad += 1;
                    continue;
                };
                let room = [1., 2.55].map(|h| w.open(up(floor + h)));
                if room.iter().any(|&o| o <= 0.45) || (floor - at[1]).abs() > 0.45 {
                    println!("{} {at:.1?}: floor {floor:.2}, air {room:.2?}", p.id);
                    bad += 1;
                }
            }
        }
    }
    println!("{id}: {bad} bad points");
}
