//! Along each passage of a dungeon: `open_probe <id>` prints the points where one can't stand
//! (`tests::walk_line` asks the same of the drawn place, minutes later), and the same for the
//! rounds of its crews and the ways out of its prisoners.
use solvane_areas::dungeon::{PieceKind, Warren};

fn main() {
    let id = std::env::args().nth(1).expect("open_probe <dungeon id>");
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), &id).expect("a dungeon");
    let mut bad = 0;
    for p in &w.file().pieces {
        let PieceKind::Tunnel { points, .. } = &p.kind else { continue };
        bad += walk(&w, &p.id, points);
    }
    let own = solvane_base::repo::data().join(format!("encounters/{id}.json"));
    if own.exists() {
        let file: serde_json::Value = solvane_base::files::read_json(&own).expect("its encounters");
        let of = |v: &serde_json::Value, list: &str, line: &str| -> Vec<(String, Vec<[f32; 3]>)> {
            let all = v[list].as_array().into_iter().flatten();
            let points = |x: &serde_json::Value| serde_json::from_value(x[line].clone()).expect("points");
            all.map(|x| (x["id"].as_str().unwrap_or("?").to_owned(), points(x))).collect()
        };
        let pairs = file["crews"].as_array().into_iter().flatten().flat_map(|c| of(c, "pairs", "round"));
        for (name, points) in pairs.chain(of(&file, "captives", "way")) {
            bad += walk(&w, &name, &points);
        }
    }
    println!("{id}: {bad} bad points");
}

/// Says each metre of the line where nobody could walk, and how many there are.
fn walk(w: &Warren, id: &str, points: &[[f32; 3]]) -> usize {
    let mut bad = 0;
    for s in points.windows(2) {
        let long = (0..3).map(|i| (s[1][i] - s[0][i]).powi(2)).sum::<f32>().sqrt();
        let n = long.ceil() as usize;
        for k in 0..=n {
            let at: [f32; 3] = std::array::from_fn(|i| s[0][i] + (s[1][i] - s[0][i]) * k as f32 / n as f32);
            let up = |y: f32| [at[0], y, at[2]];
            // The ground of an open pit and its road, under the sky.
            if w.file().pit.as_ref().is_some_and(|p| p.lane(at[0], at[2]) || (p.height(at[0], at[2], f32::MAX) - at[1]).abs() < 0.45) {
                continue;
            }
            let Some(floor) = w.floor_below(up(at[1] + 1.5), 3.) else {
                println!("{id} {at:.1?}: no floor");
                bad += 1;
                continue;
            };
            let room = [1., 2.55].map(|h| w.open(up(floor + h)));
            if room.iter().any(|&o| o <= 0.45) || (floor - at[1]).abs() > 0.45 {
                println!("{id} {at:.1?}: floor {floor:.2}, air {room:.2?}");
                bad += 1;
            }
        }
    }
    bad
}
