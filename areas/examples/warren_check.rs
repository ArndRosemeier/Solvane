//! What a dungeon's plan gets wrong, before anything is drawn:
//! `warren_check <id>` lists its problems on the real land, every two pieces
//! that nearly touch without being joined, and the length and slope of its ways.
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::{PieceKind, Warren};
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use std::sync::Arc;

/// Rock that has to stand between two pieces that are not joined (metres,
/// both sides together).
const WALL_M: f32 = 2.4;

fn ends(k: &PieceKind) -> Vec<[f32; 3]> {
    match k {
        PieceKind::Tunnel { points, .. } => vec![points[0], *points.last().unwrap()],
        PieceKind::Chamber { at, .. } => vec![*at],
        _ => vec![],
    }
}

fn main() {
    let id = std::env::args().nth(1).expect("a dungeon's id");
    let data = solvane_base::repo::data();
    let w = Warren::load(&data.join("dungeons"), &id).expect("warren");
    let map = WorldMap::load(&data, "veridia").expect("map");
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
    let c = Continent::new(map, Some(patch), 8.0);
    for p in w.problems(|x, z| w.realm_height(x, z).unwrap_or_else(|| w.shape_height(x, z, c.height(x, z)))) {
        println!("problem: {p}");
    }
    // A door stands where the file says; every other fitting finds its floor.
    for fx in &w.fittings.fixtures {
        let [x, y, z] = fx.at;
        match w.floor_below([x, y + 1.5, z], 6.) {
            Some(f) if (f - y).abs() < 0.12 => {}
            Some(f) => println!("problem: {} stands at {y}, its floor is at {f:.2}", fx.id),
            None => println!("problem: {} has no floor", fx.id),
        }
    }
    // Each piece alone, to ask what it cuts.
    let alone: Vec<Warren> = (w.file().pieces.iter())
        .map(|p| {
            let mut f = w.file().clone();
            f.pieces = vec![p.clone()];
            f.open_air = None;
            f.entrances.clear();
            f.town_entries.clear();
            f.wings.clear();
            f.fittings.clear();
            f.people.clear();
            f.lookouts = None;
            f.dark_hour = None;
            f.high_water = None;
            Warren::new(f).expect("one piece")
        })
        .collect();
    let pieces = &w.file().pieces;
    for (i, a) in pieces.iter().enumerate() {
        for (j, b) in pieces.iter().enumerate().skip(i + 1) {
            let (ea, eb) = (ends(&a.kind), ends(&b.kind));
            if ea.iter().any(|p| eb.contains(p)) {
                continue;
            }
            let ((la, ha), (lb, hb)) = (alone[i].bounds(), alone[j].bounds());
            let lo: Vec<f32> = (0..3).map(|k| la[k].max(lb[k]) - 2.0).collect();
            let hi: Vec<f32> = (0..3).map(|k| ha[k].min(hb[k]) + 2.0).collect();
            let mut worst = (-WALL_M * 0.5, [0.0; 3]);
            let mut p = [lo[0], lo[1], lo[2]];
            while p[1] <= hi[1] {
                p[2] = lo[2];
                while p[2] <= hi[2] {
                    p[0] = lo[0];
                    while p[0] <= hi[0] {
                        let both = alone[i].open(p).min(alone[j].open(p));
                        if both > worst.0 {
                            worst = (both, p);
                        }
                        p[0] += 1.0;
                    }
                    p[2] += 1.0;
                }
                p[1] += 1.0;
            }
            if worst.0 > -WALL_M * 0.5 {
                println!("thin rock: {} and {} at {:.0?} ({:.1})", a.id, b.id, worst.1, worst.0);
            }
        }
    }
    for p in pieces {
        if let PieceKind::Tunnel { points, .. } = &p.kind {
            let mut length = 0.0;
            let mut steep = 0.0f32;
            for s in points.windows(2) {
                let run = solvane_base::flat::dist(s[0], s[1]);
                length += run;
                steep = steep.max((s[1][1] - s[0][1]).abs() / run.max(0.01));
            }
            println!("way {:42} {length:5.0} m, slope {steep:.2}", p.id);
        }
    }
}
