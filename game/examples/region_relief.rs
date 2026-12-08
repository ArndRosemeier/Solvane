//! A shaded relief and paint map of a square of the continent, for checking
//! a region's landforms and ground without a GPU:
//! `cargo run --release -p solvane_game --example region_relief -- <x> <z> <size_m> <px> <out.ppm>`
//! (x, z the centre). Writes the relief left, the dominant ground set right.
use solvane_areas::Area;
use solvane_game::land;
use std::io::Write;
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize, or: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(or);
    let (cx, cz, size, px) = (
        num(1, 4000.0),
        num(2, -2600.0),
        num(3, 2000.0),
        num(4, 512.0) as usize,
    );
    let out = a.get(5).cloned().unwrap_or_else(|| "relief.ppm".into());
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
    let area = Arc::new(Area::load(&land::areas_dir(), "suncoast_patch").expect("patch"));
    let c = land::continent(&data, "veridia", Some(area.clone()), 8.0).expect("continent");
    let palette = land::palette(&area, Some(&c))
        .expect("palette")
        .expect("painted");
    let step = size / px as f32;
    let mut img = vec![0u8; px * 2 * px * 3];
    let colours: Vec<[u8; 3]> = (0..palette.sets.len())
        .map(|i| {
            [
                (i * 97 % 255) as u8,
                (i * 53 % 255) as u8,
                (i * 181 % 255) as u8,
            ]
        })
        .collect();
    for j in 0..px {
        for i in 0..px {
            let x = cx - size * 0.5 + i as f32 * step;
            let z = cz - size * 0.5 + j as f32 * step;
            let h = c.height(x, z);
            let hx = c.height(x + step, z) - h;
            let hz = c.height(x, z + step) - h;
            let n = [-hx / step, 1.0, -hz / step];
            let l =
                (n[0] * -0.6 + n[1] * 0.6 + n[2] * -0.5) / (n[0] * n[0] + 1.0 + n[2] * n[2]).sqrt();
            let shade = (l.clamp(0.0, 1.0) * 200.0 + (h * 0.4).clamp(0.0, 55.0)) as u8;
            let k = (j * px * 2 + i) * 3;
            img[k..k + 3].copy_from_slice(&[shade, shade, shade]);
            let p = c.paint(x, z, &palette.roles);
            let best = p
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map_or(0, |b| b.0);
            let k = (j * px * 2 + px + i) * 3;
            img[k..k + 3].copy_from_slice(&colours[best]);
        }
    }
    let mut f = std::fs::File::create(&out).expect("out");
    write!(f, "P6\n{} {}\n255\n", px * 2, px).unwrap();
    f.write_all(&img).unwrap();
    for (i, s) in palette.sets.iter().enumerate() {
        println!("{i}: {} {:?}", s.set, colours[i]);
    }
}
