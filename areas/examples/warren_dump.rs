//! A dungeon's carved air on a grid, for pictures: `warren_dump <id> <step> <out.bin>`
//! writes nx ny nz (u32), x0 y0 z0 step (f32), then one byte per cell
//! (1 air in the warren, 2 open sky above the land, 0 rock), x fastest, then z, then y.
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::Warren;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use std::path::PathBuf;
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let w = Warren::load(&data.join("dungeons"), &a[0]).expect("warren");
    let step: f32 = a[1].parse().unwrap();
    let map = WorldMap::load(&data, "veridia").expect("map");
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
    let c = Continent::new(map, Some(patch), 8.0);
    for p in w.problems(|x, z| c.height(x, z)) {
        eprintln!("problem: {p}");
    }
    let (lo, hi) = w.bounds();
    let (x0, z0) = (lo[0], lo[2]);
    let y0 = lo[1];
    let y1 = (hi[1]).min(lo[1] + 200.0);
    let nx = ((hi[0] - x0) / step) as u32 + 1;
    let nz = ((hi[2] - z0) / step) as u32 + 1;
    let ny = ((y1 - y0) / step) as u32 + 1;
    let mut out = vec![];
    for v in [nx, ny, nz] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for v in [x0, y0, z0, step] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    let mut ground = vec![0.0f32; (nx * nz) as usize];
    for k in 0..nz {
        for i in 0..nx {
            let (x, z) = (x0 + i as f32 * step, z0 + k as f32 * step);
            ground[(k * nx + i) as usize] = w.shape_height(x, z, c.height(x, z));
        }
    }
    for j in 0..ny {
        for k in 0..nz {
            for i in 0..nx {
                let p = [
                    x0 + i as f32 * step,
                    y0 + j as f32 * step,
                    z0 + k as f32 * step,
                ];
                let g = ground[(k * nx + i) as usize];
                let o = w.open(p);
                out.push(if p[1] > g && o <= 0.0 {
                    2
                } else if o > 0.0 {
                    1
                } else {
                    0
                });
            }
        }
    }
    std::fs::write(&a[2], out).unwrap();
}
