//! The land of a square of the continent as a raw grid, for looking at a
//! region's shape without a GPU (`tools/land_view.py` draws maps and
//! eye-level views from it):
//! `cargo run --release -p solvane_game --example land_grid -- <x> <z> <size_m> <step_m> <out>`
//! (x, z the centre). Writes `<out>.json` (the layout and the ground sets'
//! names) and `<out>.bin`: per sample, row by row from the north-west, the
//! height (f32), then one byte each for the dominant ground set, the field,
//! the landform's cliff, talus and top, the road, the water and the region.
use solvane_areas::Area;
use solvane_game::land;
use std::io::Write;
use std::sync::Arc;

const BYTES: usize = 12;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize, or: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(or);
    let (cx, cz, size, step) = (num(1, -400.0), num(2, 850.0), num(3, 3600.0), num(4, 4.0));
    let out = a.get(5).cloned().unwrap_or_else(|| "land".into());
    let n = (size / step).round() as usize;
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
    let area = Arc::new(Area::load(&land::areas_dir(), "suncoast_patch").expect("patch"));
    let c = land::continent(&data, "veridia", Some(area.clone()), 8.0).expect("continent");
    let palette = land::palette(&area, Some(&c))
        .expect("palette")
        .expect("painted");
    let (x0, z0) = (cx - size * 0.5, cz - size * 0.5);
    let mut grid = vec![0u8; n * n * BYTES];
    let threads = std::thread::available_parallelism().map_or(4, |t| t.get());
    let rows = n.div_ceil(threads);
    std::thread::scope(|s| {
        for (t, chunk) in grid.chunks_mut(rows * n * BYTES).enumerate() {
            let (c, palette, area) = (&c, &palette, &area);
            s.spawn(move || {
                for (k, cell) in chunk.chunks_mut(BYTES).enumerate() {
                    let (i, j) = (k % n, t * rows + k / n);
                    let (x, z) = (x0 + i as f32 * step, z0 + j as f32 * step);
                    let h = c.height(x, z);
                    cell[..4].copy_from_slice(&h.to_le_bytes());
                    let p = c.paint(x, z, &palette.roles);
                    let best = p
                        .iter()
                        .enumerate()
                        .max_by(|a, b| a.1.total_cmp(b.1))
                        .map_or(0, |b| b.0);
                    let region = c.region_index(x, z);
                    let form = c.landform_at(region, x, z).unwrap_or_default();
                    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
                    let road = c
                        .road_at(x, z)
                        .is_some_and(|r| r.distance < r.width_m * 0.5);
                    let water = c.water_level(x, z).is_some_and(|l| l > h) || h < 0.0;
                    // The hand-built patch keeps its own fields.
                    let field = match c.outside_patch(x, z) <= 0.0 {
                        true => area.cover(x, z).in_field as u8 as f32,
                        false => c.field_at(x, z),
                    };
                    cell[4..].copy_from_slice(&[
                        best as u8,
                        byte(field),
                        byte(form.cliff),
                        byte(form.talus),
                        byte(form.top),
                        road as u8,
                        water as u8,
                        region as u8,
                    ]);
                }
            });
        }
    });
    std::fs::write(format!("{out}.bin"), &grid).expect("bin");
    let sets: Vec<String> = palette
        .sets
        .iter()
        .map(|s| format!("\"{}\"", s.set))
        .collect();
    let regions: Vec<String> = c
        .map
        .regions
        .iter()
        .map(|r| format!("\"{}\"", r.id))
        .collect();
    // The ways through the districts' blocks: kind, middle line, side
    // rooms, roof holes and mouths.
    let passages: Vec<String> = c
        .districts
        .iter()
        .flat_map(|d| d.ways())
        .map(|w| {
            let pt = |p: &[f32; 2]| format!("[{}, {}]", p[0], p[1]);
            let line: Vec<String> = w.line.iter().map(pt).collect();
            let wide: Vec<String> = w.wide_m.iter().map(|x| format!("{x:.1}")).collect();
            let rooms: Vec<String> = w
                .rooms
                .iter()
                .map(|(neck, room, r)| format!("[{}, {}, {r:.1}]", pt(neck), pt(room)))
                .collect();
            let shafts: Vec<String> = w.shafts.iter().map(|(c, r)| format!("[{}, {r:.1}]", pt(c))).collect();
            let mouths: Vec<String> = w.mouths.iter().map(|(m, _)| pt(m)).collect();
            format!(
                "{{\"made\": {}, \"line\": [{}], \"wide\": [{}], \"rooms\": [{}], \"shafts\": [{}], \"mouths\": [{}]}}",
                w.kind == solvane_areas::continent::PassageKind::Made,
                line.join(", "),
                wide.join(", "),
                rooms.join(", "),
                shafts.join(", "),
                mouths.join(", ")
            )
        })
        .collect();
    let mut f = std::fs::File::create(format!("{out}.json")).expect("json");
    write!(
        f,
        "{{\"x0\": {x0}, \"z0\": {z0}, \"step\": {step}, \"n\": {n}, \"bytes\": {BYTES}, \
         \"sets\": [{}], \"regions\": [{}], \"passages\": [{}]}}",
        sets.join(", "),
        regions.join(", "),
        passages.join(", ")
    )
    .expect("json");
    println!("{n} x {n} samples at {step} m written to {out}.bin");
}
