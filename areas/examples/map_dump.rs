//! Dump a map for a top-down picture: heights and cover on a grid
//! (`<out>/grid.bin`, f32 height, green, field per cell, row by row) and
//! the planned places (`<out>/places.json`). tools/area_map.py draws them.
use solvane_areas::Area;
use std::io::Write;
fn main() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/areas");
    let mut args = std::env::args().skip(1);
    let map = args.next().unwrap_or("suncoast_patch".into());
    let out = std::path::PathBuf::from(args.next().unwrap_or("target/area_map".into()));
    std::fs::create_dir_all(&out).unwrap();
    let a = Area::load(&dir, &map).unwrap();
    let b = a.map.bounds;
    let step = 2.0;
    let (w, h) = (
        ((b[2] - b[0]) / step) as usize,
        ((b[3] - b[1]) / step) as usize,
    );
    let mut f = std::io::BufWriter::new(std::fs::File::create(out.join("grid.bin")).unwrap());
    for j in 0..h {
        // North up: the first row is the largest z.
        let z = b[3] - (j as f32 + 0.5) * step;
        for i in 0..w {
            let x = b[0] + (i as f32 + 0.5) * step;
            let c = a.cover(x, z);
            for v in [a.height(x, z), c.green, if c.in_field { 1.0 } else { 0.0 }] {
                f.write_all(&v.to_le_bytes()).unwrap();
            }
        }
    }
    let mut places = vec![];
    for p in &a.pois {
        places.push(format!(
            "{{\"kind\":\"{}\",\"x\":{},\"z\":{}}}",
            p.recipe, p.at[0], p.at[1]
        ));
    }
    for (id, pieces) in a.hand_pieces.iter().chain(a.landmark_pieces.iter()) {
        for p in pieces {
            places.push(format!(
                "{{\"kind\":\"{}\",\"part\":\"{}\",\"x\":{},\"z\":{}}}",
                id, p.part, p.pos[0], p.pos[2]
            ));
        }
    }
    let road: Vec<String> = a.map.roads[0]
        .points
        .iter()
        .map(|p| format!("[{},{}]", p[0], p[1]))
        .collect();
    std::fs::write(
        out.join("places.json"),
        format!(
            "{{\"bounds\":{:?},\"w\":{w},\"h\":{h},\"sight_m\":{},\"coverage\":{},\"road\":[{}],\"places\":[{}]}}",
            b, a.map.pois.sight_m, a.sight_coverage(), road.join(","), places.join(",")
        ),
    )
    .unwrap();
    println!(
        "{} POIs, sight coverage {:.3}",
        a.pois.len(),
        a.sight_coverage()
    );
}
