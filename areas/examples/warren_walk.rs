//! What a visitor sees on the way in: `warren_walk <id> <step_m> <back_m> <name>=<x>,<y>,<z> ...`
//! finds the shortest walk from the first way in to each place (over the
//! carved floors, without doors or furniture) and prints camera views as JSON:
//! for the first place one every `step_m` along the walk, for every place one
//! `back_m` before it, looking at it. `calibration/gnollcrag` shoots them: their
//! eyes and looks, with ";" between them, as `GNOLL_EYE` and `GNOLL_LOOK`.
use solvane_areas::dungeon::Warren;
use std::collections::{HashMap, VecDeque};

/// The height of the eye over the floor, metres.
const EYE_M: f32 = 1.7;
/// A step a walker takes without a jump, metres to the next cell.
const STEP_M: f32 = 1.05;

type Cell = (i32, i32, i32);

fn cell(p: [f32; 3]) -> Cell {
    (p[0].round() as i32, (p[1] / 1.5).round() as i32, p[2].round() as i32)
}

/// Every cell of floor one reaches from `from`, with the cell one came from.
fn flood(w: &Warren, from: [f32; 3]) -> HashMap<Cell, ([f32; 3], Option<Cell>)> {
    let start = cell(from);
    let mut seen = HashMap::from([(start, (from, None))]);
    let mut open = VecDeque::from([start]);
    while let Some(c) = open.pop_front() {
        let at = seen[&c].0;
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (x, z) = ((c.0 + dx) as f32, (c.2 + dz) as f32);
            let Some(y) = w.floor_below([x, at[1] + 1.2, z], 7.) else { continue };
            let to = [x, y, z];
            // Room for a body: open round its chest.
            let free = w.open([x, y + 1.1, z]) > 0.7;
            if y - at[1] > STEP_M || !free || seen.contains_key(&cell(to)) {
                continue;
            }
            seen.insert(cell(to), (to, Some(c)));
            open.push_back(cell(to));
        }
    }
    seen
}

fn view(name: &str, eye: [f32; 3], look: [f32; 3]) -> String {
    let point = |p: [f32; 3], up: f32| format!("[{:.1}, {:.1}, {:.1}]", p[0], p[1] + up, p[2]);
    format!("\"{name}\": {{\"eye\": {}, \"look\": {}}}", point(eye, EYE_M), point(look, 1.2))
}

fn numbers(at: &str) -> [f32; 3] {
    let n: Vec<f32> = at.split(',').map(|n| n.trim().parse().expect("a number")).collect();
    [n[0], n[1], n[2]]
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let data = solvane_base::repo::data();
    let w = Warren::load(&data.join("dungeons"), &a[0]).expect("a dungeon's id");
    let (step, back): (usize, usize) = (a[1].parse().expect("metres"), a[2].parse().expect("metres"));
    // `WALK_FROM=<x>,<y>,<z>` says where one comes in: for a place under the
    // open sky, or by another door than the first.
    let from = match (std::env::var("WALK_FROM"), w.mouths().next(), w.town_entries().iter().next()) {
        (Ok(at), ..) => numbers(&at),
        (_, Some(m), _) => [m.at[0], m.at[1], m.at[2]],
        (_, None, Some(e)) => e.landing(),
        (_, None, None) => panic!("{} has no mouth: give WALK_FROM", a[0]),
    };
    let seen = flood(&w, from);
    let mut views = vec![];
    for (i, target) in a[3..].iter().enumerate() {
        let (name, at) = target.split_once('=').expect("<name>=<x>,<y>,<z>");
        let at = numbers(at);
        let far = |p: &[f32; 3]| (p[0] - at[0]).powi(2) + (2. * (p[1] - at[1])).powi(2) + (p[2] - at[2]).powi(2);
        let near = seen.iter().min_by(|a, b| far(&a.1 .0).total_cmp(&far(&b.1 .0))).expect("a floor").0;
        let mut way = vec![];
        let mut next = Some(*near);
        while let Some(c) = next {
            way.push(seen[&c].0);
            next = seen[&c].1;
        }
        way.reverse();
        let last = way.len() - 1;
        if far(&way[last]) > 9. {
            eprintln!("{name}: nothing walkable nearer than {:.0} m", far(&way[last]).sqrt());
        }
        if i == 0 {
            for (n, k) in (0..last).step_by(step).enumerate() {
                views.push(view(&format!("way_{n:02}"), way[k], way[(k + 7).min(last)]));
            }
        }
        views.push(view(name, way[last.saturating_sub(back)], at));
    }
    println!("{{{}}}", views.join(",\n"));
}
