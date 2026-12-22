//! Bake a continent and report on it: timings, lake levels against the land,
//! river surfaces, road grades, and a shaded height picture
//! (`target/continent/<id>.ppm`).
//!
//! `cargo run --release -p solvane_areas --example continent -- veridia [cell_m]`

use solvane_areas::continent::{max_grade, Continent};
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use solvane_base::flat;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let id = args.get(1).map_or("veridia", |s| s.as_str());
    let cell: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8.0);
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let map = WorldMap::load(&data, id).expect("map");
    let patch = map
        .maps
        .first()
        .map(|m| Arc::new(Area::load(&data.join("areas"), &m.id).expect("patch")));
    let t = Instant::now();
    let c = Continent::new(map, patch, cell);
    println!("baked at {cell} m in {:.2} s", t.elapsed().as_secs_f32());

    for (i, l) in c.lakes.iter().enumerate() {
        println!(
            "lake {:<14} map level {:>7.1}  land allows {:>7.1}",
            l.id,
            l.level,
            c.lake_level_from_land(i)
        );
    }
    for r in &c.rivers {
        let s = &r.surface;
        println!(
            "river {:<12} {} pts, surface {:.1} -> {:.1}, in lakes {}",
            r.id,
            s.len(),
            s[0],
            s[s.len() - 1],
            r.in_lake.iter().filter(|b| **b).count()
        );
    }
    for r in &c.roads {
        let mut worst: f32 = 0.0;
        let mut at = [0.0, 0.0];
        for w in r.line.windows(2) {
            let (a, b) = (w[0], w[1]);
            if c.patch_at(a[0], a[1]).is_some() || c.patch_at(b[0], b[1]).is_some() {
                continue;
            }
            let ds = flat::dist(b, a);
            let g = (c.height(b[0], b[1]) - c.height(a[0], a[1])).abs() / ds;
            if g > worst
                && c.river_at(b[0], b[1])
                    .is_none_or(|n| n.distance > n.width_m)
            {
                worst = g;
                at = a;
            }
        }
        println!(
            "road {:<22} worst grade {:>5.1}% (limit {:.0}%) at {at:?}",
            r.id,
            worst * 100.0,
            max_grade(&r.class) * 100.0
        );
    }

    // A shaded picture, 4 m a pixel.
    let t = Instant::now();
    let b = c.map.bounds;
    let px = 4.0;
    let (w, h) = (((b[2] - b[0]) / px) as usize, ((b[3] - b[1]) / px) as usize);
    let mut img = vec![0u8; w * h * 3];
    let mut heights = vec![0.0f32; w * h];
    for j in 0..h {
        for i in 0..w {
            heights[j * w + i] = c.height(b[0] + i as f32 * px, b[1] + j as f32 * px);
        }
    }
    println!("{} samples in {:.2} s", w * h, t.elapsed().as_secs_f32());
    for j in 1..h - 1 {
        for i in 1..w - 1 {
            let (x, z) = (b[0] + i as f32 * px, b[1] + j as f32 * px);
            let hh = heights[j * w + i];
            let dx = heights[j * w + i + 1] - heights[j * w + i - 1];
            let dz = heights[(j + 1) * w + i] - heights[(j - 1) * w + i];
            let shade = (0.75 - (dx - dz) * 0.06).clamp(0.25, 1.15);
            let col: [f32; 3] = if let Some(l) = c.water_level(x, z).filter(|l| *l > hh) {
                let d = (l - hh).min(20.0) / 20.0;
                [60.0 - 30.0 * d, 120.0 - 50.0 * d, 160.0 - 40.0 * d]
            } else if c
                .road_at(x, z)
                .is_some_and(|r| r.distance < r.width_m * 0.5 + 1.0)
            {
                [90.0, 70.0, 45.0]
            } else {
                let t = (hh / 260.0).clamp(0.0, 1.0);
                [110.0 + 90.0 * t, 140.0 + 40.0 * t, 80.0 + 90.0 * t]
            };
            let k = (j * w + i) * 3;
            for m in 0..3 {
                img[k + m] = (col[m] * shade).clamp(0.0, 255.0) as u8;
            }
        }
    }
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/continent");
    std::fs::create_dir_all(&out).ok();
    let path = out.join(format!("{id}.ppm"));
    let mut f = std::fs::File::create(&path).expect("picture");
    write!(f, "P6\n{w} {h}\n255\n").ok();
    f.write_all(&img).ok();
    println!("{}", path.display());
}
