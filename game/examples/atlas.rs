//! Bakes the world map's art (`systems/MAP.md`): the painted atlas and the
//! ink sketch of common knowledge, in tiles under `assets/map/<world>/`,
//! from the real continent, its towns and the Suncoast patch.
//!
//! `cargo run --release -p solvane_game --example atlas [-- --preview]`
//! (`--preview` also writes whole-map pictures to `target/atlas/`).
//!
//! Run it after a change to map.json, knowledge.json or looks/atlas.json;
//! the fast test `atlas::tests::the_map_art_is_baked_from_the_current_map`
//! fails until it has run.

use solvane_areas::continent::Continent;
use solvane_areas::data::PartShape;
use solvane_areas::{noise, Area};
use solvane_base::flat;
use solvane_game::atlas::{
    self, AtlasLook, AtlasMeta, Knowledge, LevelMeta, Rgb, LEVEL_M, TILE_PX,
};
use solvane_game::land;
use solvane_game::towns::MapTowns;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

const WORLD: &str = "veridia";

fn main() {
    let preview = std::env::args().any(|a| a == "--preview");
    let data = solvane_base::repo::data();
    let assets = solvane_base::repo::assets();
    let t = Instant::now();
    let area = Arc::new(Area::load(&land::areas_dir(), "suncoast_patch").expect("patch"));
    let c = Arc::new(land::continent(&data, WORLD, Some(area.clone()), 8.0).expect("continent"));
    let towns = MapTowns::new(c.clone());
    let look = AtlasLook::load(&data).expect("atlas.json");
    let know = Knowledge::load(&data, WORLD).expect("knowledge.json");
    println!("land ready in {:.1} s", t.elapsed().as_secs_f32());
    let b = c.map.bounds;
    let dir = atlas::atlas_dir(&assets, WORLD);
    let _ = std::fs::remove_dir_all(dir.join("painted"));
    let _ = std::fs::remove_dir_all(dir.join("ink"));
    std::fs::create_dir_all(dir.join("painted")).unwrap();
    std::fs::create_dir_all(dir.join("ink")).unwrap();
    let mut levels = vec![];
    for (level, &m) in LEVEL_M.iter().enumerate() {
        let t = Instant::now();
        let cols = ((b[2] - b[0]) / m / TILE_PX as f32).ceil() as usize;
        let rows = ((b[3] - b[1]) / m / TILE_PX as f32).ceil() as usize;
        let bake = Bake {
            c: &c,
            area: &area,
            towns: &towns,
            look: &look,
            know: &know,
            m,
            x0: b[0],
            z0: b[1],
            w: cols * TILE_PX,
            h: rows * TILE_PX,
        };
        let fields = bake.fields();
        println!(
            "level {level}: {}x{} px, fields in {:.1} s",
            bake.w,
            bake.h,
            t.elapsed().as_secs_f32()
        );
        let painted = bake.painted(&fields);
        println!(
            "level {level}: painted in {:.1} s",
            t.elapsed().as_secs_f32()
        );
        let ink = bake.ink(&fields);
        println!("level {level}: ink in {:.1} s", t.elapsed().as_secs_f32());
        for (layer, img) in [("painted", &painted), ("ink", &ink)] {
            write_tiles(&dir, layer, level, cols, rows, bake.w, img);
            if preview {
                let p = solvane_base::repo::game()
                    .join(format!("../target/atlas/{layer}_z{level}.jpg"));
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                save_jpg(&p, bake.w, bake.h, &to_u8(img), 90);
            }
        }
        levels.push(LevelMeta {
            m_per_px: m,
            cols,
            rows,
        });
        println!("level {level} done in {:.1} s", t.elapsed().as_secs_f32());
    }
    let meta = AtlasMeta {
        note: "Baked by `cargo run --release -p solvane_game --example atlas` (systems/MAP.md); do not edit.".into(),
        bounds: b,
        tile_px: TILE_PX,
        levels,
        source: atlas::source_hash(&data, WORLD).unwrap(),
        baker: atlas::BAKER,
    };
    std::fs::write(
        dir.join("atlas.json"),
        serde_json::to_string_pretty(&meta).unwrap() + "\n",
    )
    .unwrap();
    println!("atlas written to {}", dir.display());
}

// ---------------------------------------------------------------- pictures

type Img = Vec<Rgb>;

fn to_u8(img: &Img) -> Vec<u8> {
    let mut out = Vec::with_capacity(img.len() * 3);
    for p in img {
        for k in 0..3 {
            out.push((p[k].clamp(0.0, 1.0) * 255.0).round() as u8);
        }
    }
    out
}

fn save_jpg(path: &Path, w: usize, h: usize, rgb: &[u8], quality: u8) {
    let f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    image::codecs::jpeg::JpegEncoder::new_with_quality(f, quality)
        .encode(rgb, w as u32, h as u32, image::ExtendedColorType::Rgb8)
        .unwrap();
}

fn write_tiles(
    dir: &Path,
    layer: &str,
    level: usize,
    cols: usize,
    rows: usize,
    w: usize,
    img: &Img,
) {
    for r in 0..rows {
        for c in 0..cols {
            let mut tile = Vec::with_capacity(TILE_PX * TILE_PX * 3);
            for j in 0..TILE_PX {
                let row = (r * TILE_PX + j) * w + c * TILE_PX;
                for p in &img[row..row + TILE_PX] {
                    for k in 0..3 {
                        tile.push((p[k].clamp(0.0, 1.0) * 255.0).round() as u8);
                    }
                }
            }
            save_jpg(
                &atlas::tile_path(dir, layer, level, c, r),
                TILE_PX,
                TILE_PX,
                &tile,
                88,
            );
        }
    }
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn mul(a: Rgb, s: f32) -> Rgb {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    noise::smoothstep(a, b, x)
}

/// A hash in 0..1 of integer coordinates.
fn hash01(seed: u64, a: i64, b: i64) -> f32 {
    noise::unit(noise::hash3(seed, a, b))
}

/// Runs `f(row, out_row)` over the rows of a `w` x `h` picture on every core.
fn rows_par<T: Send + Clone + Default>(
    w: usize,
    h: usize,
    f: impl Fn(usize, &mut [T]) + Sync,
) -> Vec<T> {
    let mut out = vec![T::default(); w * h];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let band = h.div_ceil(threads * 8).max(1);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let chunks: Vec<(usize, &mut [T])> = out.chunks_mut(w * band).enumerate().collect();
    let chunks = std::sync::Mutex::new(chunks);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let job = chunks.lock().unwrap().pop();
                let Some((k, rows)) = job else { break };
                for (j, row) in rows.chunks_mut(w).enumerate() {
                    f(k * band + j, row);
                }
                next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        }
    });
    out
}

/// Anti-aliased coverage of a stroke from a to b (pixel coordinates).
fn stroke(cov: &mut [f32], w: usize, h: usize, a: [f32; 2], b: [f32; 2], width: f32, alpha: f32) {
    stroke_dashed(cov, w, h, a, b, width, alpha, 0.0, None);
}

#[allow(clippy::too_many_arguments)]
fn stroke_dashed(
    cov: &mut [f32],
    w: usize,
    h: usize,
    a: [f32; 2],
    b: [f32; 2],
    width: f32,
    alpha: f32,
    t0: f32,
    dash: Option<(f32, f32)>,
) {
    let r = width * 0.5 + 1.0;
    let (x0, x1) = (
        (a[0].min(b[0]) - r).floor().max(0.0) as usize,
        (a[0].max(b[0]) + r).ceil().min(w as f32 - 1.0),
    );
    let (y0, y1) = (
        (a[1].min(b[1]) - r).floor().max(0.0) as usize,
        (a[1].max(b[1]) + r).ceil().min(h as f32 - 1.0),
    );
    if x1 < 0.0 || y1 < 0.0 {
        return;
    }
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = (dx * dx + dy * dy).max(1e-6);
    let len = len2.sqrt();
    for y in y0..=y1 as usize {
        for x in x0..=x1 as usize {
            let (px, py) = (x as f32 - a[0], y as f32 - a[1]);
            let t = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
            let (ex, ey) = (px - dx * t, py - dy * t);
            let d = (ex * ex + ey * ey).sqrt();
            let mut c = (width * 0.5 - d + 0.5).clamp(0.0, 1.0) * alpha;
            if let Some((on, period)) = dash {
                let s = (t0 + t * len) % period;
                c *= smooth(on + 0.8, on - 0.2, s) * smooth(-0.2, 0.8, s);
            }
            let k = y * w + x;
            if c > cov[k] {
                cov[k] = c;
            }
        }
    }
}

/// A polyline in map metres through `px`, dashed or not.
#[allow(clippy::too_many_arguments)]
fn polyline(
    cov: &mut [f32],
    w: usize,
    h: usize,
    pts: &[[f32; 2]],
    px: impl Fn([f32; 2]) -> [f32; 2],
    width: f32,
    alpha: f32,
    dash: Option<(f32, f32)>,
) {
    let mut t = 0.0;
    for s in pts.windows(2) {
        let (a, b) = (px(s[0]), px(s[1]));
        stroke_dashed(cov, w, h, a, b, width, alpha, t, dash);
        t += flat::dist(b, a);
    }
}

/// Lays `col` over the picture by coverage.
fn lay(img: &mut Img, cov: &[f32], col: Rgb) {
    for (p, c) in img.iter_mut().zip(cov) {
        if *c > 0.0 {
            *p = mix(*p, col, *c);
        }
    }
}

// ---------------------------------------------------------------- the bake

/// What the land is at each pixel.
#[derive(Clone, Copy, Default)]
struct Field {
    h: f32,
    /// Water above the ground, m (0 on dry land).
    depth: f32,
    /// Signed distance to the sea's coast (positive on land).
    coast: f32,
    /// Water that is a lake or river, not the sea.
    inland: bool,
}

struct Bake<'a> {
    c: &'a Continent,
    area: &'a Area,
    towns: &'a MapTowns,
    look: &'a AtlasLook,
    know: &'a Knowledge,
    /// Metres a pixel.
    m: f32,
    x0: f32,
    z0: f32,
    w: usize,
    h: usize,
}

impl Bake<'_> {
    /// The map point at a pixel's centre.
    fn at(&self, i: f32, j: f32) -> (f32, f32) {
        (self.x0 + (i + 0.5) * self.m, self.z0 + (j + 0.5) * self.m)
    }

    /// The pixel (centre-indexed) of a map point.
    fn px(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - self.x0) / self.m - 0.5,
            (p[1] - self.z0) / self.m - 0.5,
        ]
    }

    fn fields(&self) -> Vec<Field> {
        rows_par(self.w, self.h, |j, row: &mut [Field]| {
            for (i, f) in row.iter_mut().enumerate() {
                let (x, z) = self.at(i as f32, j as f32);
                let h = self.c.height(x, z);
                let coast = self.c.coast_distance(x, z);
                let wl = self.c.water_level(x, z).unwrap_or(f32::MIN);
                // Brooks are narrower than a pixel: `stamp_brooks` draws them.
                let brook = self
                    .c
                    .river_at(x, z)
                    .is_some_and(|r| r.brook && r.distance < r.width_m && !r.in_lake);
                let depth = if brook { 0.0 } else { (wl - h).max(0.0) };
                *f = Field {
                    h,
                    depth,
                    coast,
                    inland: depth > 0.0 && coast > 0.0,
                };
            }
        })
    }

    fn region_paint(&self, x: f32, z: f32) -> atlas::RegionPaint {
        let mut out = atlas::RegionPaint {
            light: [0.0; 3],
            dark: [0.0; 3],
            rock: [0.0; 3],
            trees: [0.0; 3],
        };
        let mut total = 0.0;
        for (r, w) in self.c.regions_at(x, z) {
            if w <= 0.0 {
                continue;
            }
            let Some(p) = self.look.regions.get(&self.c.map.regions[r].id) else {
                continue;
            };
            for k in 0..3 {
                out.light[k] += p.light[k] * w;
                out.dark[k] += p.dark[k] * w;
                out.rock[k] += p.rock[k] * w;
                out.trees[k] += p.trees[k] * w;
            }
            total += w;
        }
        if total > 0.0 {
            out.light = mul(out.light, 1.0 / total);
            out.dark = mul(out.dark, 1.0 / total);
            out.rock = mul(out.rock, 1.0 / total);
            out.trees = mul(out.trees, 1.0 / total);
        }
        out
    }

    /// Paper grain and stains, shared by both layers so they meet unseen.
    fn paper(&self, x: f32, z: f32, i: usize, j: usize) -> f32 {
        let stain = noise::fbm2(77, x / 700.0, z / 700.0, 3) * 0.5 + 0.5;
        let fibre = hash01(5, (x / 1.3) as i64, (z / 0.6) as i64) - 0.5;
        let grain = hash01(9, i as i64, j as i64) - 0.5;
        1.0 - 0.06 * smooth(0.55, 0.85, stain) + 0.018 * fibre + 0.02 * grain
    }

    // ------------------------------------------------------------- painted

    fn painted(&self, f: &[Field]) -> Img {
        let (w, h) = (self.w, self.h);
        let m = self.m;
        let get = |i: isize, j: isize| {
            f[(j.clamp(0, h as isize - 1) as usize) * w + i.clamp(0, w as isize - 1) as usize]
        };
        let roads = &self.c.map.roads;
        let mut img = rows_par(w, h, |j, row: &mut [Rgb]| {
            for (i, out) in row.iter_mut().enumerate() {
                let (x, z) = self.at(i as f32, j as f32);
                let here = get(i as isize, j as isize);
                // Hills lit from the north-west, heights raised for a map.
                // Over ~12 m, so the light shows hills, not every bump.
                let s = ((12.0 / m) as isize).max(2);
                let hx = (get(i as isize + s, j as isize).h - get(i as isize - s, j as isize).h)
                    / (2.0 * s as f32 * m);
                let hz = (get(i as isize, j as isize + s).h - get(i as isize, j as isize - s).h)
                    / (2.0 * s as f32 * m);
                let ex = 2.2;
                let n = [-hx * ex, 1.0, -hz * ex];
                let nl = (n[0] * n[0] + 1.0 + n[2] * n[2]).sqrt();
                let l = [-0.55, 0.62, -0.55];
                let lit = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]) / nl;
                let slope = (hx * hx + hz * hz).sqrt();
                let paper = self.paper(x, z, i, j);
                let wash = noise::fbm2(31, x / 380.0, z / 380.0, 3) * 0.06
                    + noise::fbm2(32, x / 55.0, z / 55.0, 2) * 0.035;
                let col = if here.depth > 0.05 {
                    let wa = &self.look.water;
                    let mut col = if here.inland {
                        mix(wa.lake, wa.deep, smooth(0.5, 9.0, here.depth))
                    } else {
                        mix(
                            wa.shallow,
                            wa.deep,
                            smooth(0.4, 5.0, here.depth).max(smooth(10.0, 170.0, -here.coast)),
                        )
                    };
                    // Ripples and the sea's wave lines along the coast.
                    let ripple = noise::fbm2(41, x / 30.0, z / 9.0, 2);
                    col = mul(col, 1.0 + ripple * 0.03 + wash * 0.5);
                    if !here.inland {
                        let d = -here.coast + noise::fbm2(43, x / 90.0, z / 90.0, 2) * 6.0;
                        for (at, a) in [(16.0, 0.35), (34.0, 0.22), (58.0, 0.13)] {
                            let line = 1.0 - smooth(0.0, 1.1 * m, (d - at).abs());
                            col = mix(col, wa.foam, line * a);
                        }
                    }
                    // Foam where it meets the land.
                    let near = (-1..=1).any(|dj| {
                        (-1..=1).any(|di| get(i as isize + di, j as isize + dj).depth <= 0.05)
                    });
                    if near {
                        col = mix(col, wa.foam, 0.45);
                    }
                    col
                } else {
                    let p = self.region_paint(x, z);
                    let t = (0.6 + (lit - 0.72) * 1.9 + wash * 2.0).clamp(0.0, 1.0);
                    let mut col = mix(p.dark, p.light, t);
                    // Watercolour: meadow greens wander through the wash, pigment
                    // pools darker where washes meet, granulation in the hollows.
                    let meadow = smooth(0.05, 0.45, noise::fbm2(35, x / 520.0, z / 520.0, 3));
                    col = mix(
                        col,
                        mix(p.trees, p.light, 0.55),
                        0.28 * meadow * (1.0 - smooth(0.3, 0.8, slope)),
                    );
                    let pool = noise::fbm2(36, x / 240.0, z / 240.0, 3);
                    col = mul(
                        col,
                        1.0 - 0.08 * smooth(0.1, 0.5, pool) + 0.04 * smooth(-0.1, -0.5, pool),
                    );
                    let gran = hash01(37, (x / 3.0) as i64, (z / 3.0) as i64) - 0.5;
                    col = mul(col, 1.0 + gran * 0.05 * (1.0 - t));
                    col = mix(
                        col,
                        mix(mul(p.rock, 0.8), p.rock, t),
                        smooth(0.45, 1.0, slope),
                    );
                    col = mix(
                        col,
                        mix(p.rock, [0.93, 0.92, 0.88], 0.4),
                        0.45 * smooth(140.0, 300.0, here.h),
                    );
                    // Pale sand or shingle along the sea.
                    if here.coast < 22.0 && here.h < 2.5 {
                        col = mix(
                            col,
                            [0.91, 0.86, 0.71],
                            0.75 * smooth(22.0, 6.0, here.coast),
                        );
                    }
                    // Fields, yards and streets of the towns.
                    if let Some(tp) = self.towns.paint(x, z) {
                        let tl = &self.look.town;
                        let furrow = 0.5 + 0.5 * ((x * 0.55 + z * 0.83) / 2.4).sin();
                        col = mix(
                            col,
                            mul(tl.grain, 0.92 + 0.12 * furrow),
                            tp.grain.min(1.0) * 0.85,
                        );
                        col = mix(
                            col,
                            tl.earth,
                            (tp.earth + tp.ruts + tp.gravel).min(1.0) * 0.8,
                        );
                        col = mix(col, tl.paved, tp.paved.min(1.0) * 0.9);
                    }
                    // Roads.
                    if let Some(rn) = self.c.road_at(x, z) {
                        let half = rn.width_m * 0.5 + 0.6;
                        if rn.distance < half + 1.5 * m {
                            let rp = &self.look.roads;
                            let surface = match roads.get(rn.road).map(|r| r.surface.as_str()) {
                                Some("flagstone") => rp.flagstone,
                                Some("gravel") => rp.gravel,
                                _ => rp.earth,
                            };
                            let road = mix(
                                surface,
                                mul(surface, 0.9),
                                hash01(3, (x / 1.5) as i64, (z / 1.5) as i64),
                            );
                            let fill = smooth(half + 0.5 * m, half - 0.5 * m, rn.distance);
                            col = mix(col, road, fill);
                            let edge = 1.0 - smooth(0.0, 0.9 * m, (rn.distance - half).abs());
                            col = mix(col, rp.edge, edge * 0.55);
                        }
                    }
                    // An ink line along every shore.
                    let shore = (-1..=1).any(|dj| {
                        (-1..=1).any(|di| get(i as isize + di, j as isize + dj).depth > 0.05)
                    });
                    if shore {
                        col = mix(col, self.look.water.shore_ink, 0.6);
                    }
                    col
                };
                *out = mul(col, paper);
            }
        });
        self.stamp_brooks(&mut img);
        self.stamp_lava(&mut img);
        self.stamp_patch(&mut img, f);
        self.stamp_trees(&mut img, f);
        self.stamp_towns(&mut img);
        self.stamp_crossings(&mut img);
        img
    }

    /// Every brook as a thin line of water, swelling a little downstream.
    fn stamp_brooks(&self, img: &mut Img) {
        let mut cov = vec![0.0; self.w * self.h];
        for r in self.c.rivers.iter().filter(|r| r.brook) {
            let end = r.line.len().max(2) - 1;
            for (k, s) in r.line.windows(2).enumerate() {
                let metres = 2.2 + 2.2 * k as f32 / end as f32;
                let width = (metres / self.m).max(0.9);
                let (a, b) = (self.px(s[0]), self.px(s[1]));
                stroke_dashed(&mut cov, self.w, self.h, a, b, width, 0.8, 0.0, None);
            }
        }
        lay(img, &cov, self.look.water.lake);
    }

    /// Lava, wider than it is so that it shows, with its light round it.
    fn stamp_lava(&self, img: &mut Img) {
        for (wider, alpha, col) in [
            (16.0, 0.7, self.look.lava.glow),
            (0.0, 0.95, self.look.lava.melt),
        ] {
            let mut cov = vec![0.0; self.w * self.h];
            for v in self.c.volcanoes() {
                let mid = self.px(v.spec.at);
                let lake = 2.0 * v.spec.lake.radius_m + wider;
                stroke(
                    &mut cov,
                    self.w,
                    self.h,
                    mid,
                    [mid[0] + 0.01, mid[1]],
                    lake / self.m,
                    alpha,
                );
                for s in v.flows.iter().flat_map(|f| f.points.windows(2)) {
                    let width = ((2.0 * s[0].half_m + wider) / self.m).max(1.2);
                    stroke(
                        &mut cov,
                        self.w,
                        self.h,
                        self.px(s[0].at),
                        self.px(s[1].at),
                        width,
                        alpha,
                    );
                }
            }
            lay(img, &cov, col);
        }
    }

    fn stamp_crossings(&self, img: &mut Img) {
        let town = &self.look.town;
        let walks = self.towns.district_walks().expect("upper streets");
        // Draw all the lower strokes first to keep the joining mouths open.
        let width = (4.5 / self.m).max(1.3);
        for (w, colour) in [(width + 1.4, town.wall_dark), (width, town.paved)] {
            for pair in walks.iter().flat_map(|line| line.windows(2)) {
                self.seg_paint(img, self.px(pair[0]), self.px(pair[1]), w, colour, 1.);
            }
        }
        for (a, b, width, open) in self.towns.concord_road() {
            let (a, b) = (self.px(a), self.px(b));
            let w = width / self.m;
            self.seg_paint(img, a, b, w + 1., town.wall_dark, 1.);
            self.seg_paint(img, a, b, w, town.wall, 1.);
            if open {
                self.seg_paint(img, a, b, w * 0.62, town.paved, 1.);
            }
            // Pier caps describe the cadence of the arches even at 4 m per pixel.
            self.seg_paint(img, a, a, w * 1.35, town.wall_dark, 1.);
            self.seg_paint(img, a, a, w, town.wall, 1.);
        }
    }

    /// One tree crown, shaded as lit from the north-west, with its shadow.
    fn crown(&self, img: &mut Img, cx: f32, cy: f32, r: f32, col: Rgb, kind: &str, seed: u64) {
        let (w, h) = (self.w, self.h);
        let lobes: Vec<(f32, f32, f32)> = match kind {
            "pine" => vec![(0.0, 0.0, 0.85)],
            "cypress" => vec![(0.0, 0.0, 0.62)],
            _ => (0..3)
                .map(|k| {
                    let a = k as f32 * 2.1 + hash01(seed, k, 1) * 1.2;
                    (a.cos() * 0.33, a.sin() * 0.33, 0.68)
                })
                .collect(),
        };
        let rr = r * 1.6 + 2.0;
        let (x0, x1) = (
            (cx - rr).floor().max(0.0) as usize,
            ((cx + rr).ceil() as usize).min(w - 1),
        );
        let (y0, y1) = (
            (cy - rr).floor().max(0.0) as usize,
            ((cy + rr).ceil() as usize).min(h - 1),
        );
        if cx + rr < 0.0 || cy + rr < 0.0 {
            return;
        }
        let shadow = (r * 0.5, r * 0.4);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32, y as f32);
                // Shadow first.
                let mut sh: f32 = 0.0;
                let mut inside: f32 = 0.0;
                let mut best = (f32::MAX, 0.0, 0.0, 1.0);
                for &(ox, oy, lr) in &lobes {
                    let (lx, ly, lrr) = (cx + ox * r, cy + oy * r, lr * r);
                    let ds = ((px - lx - shadow.0).powi(2) + (py - ly - shadow.1).powi(2)).sqrt();
                    sh = sh.max((lrr - ds + 0.5).clamp(0.0, 1.0));
                    let mut d = ((px - lx).powi(2) + (py - ly).powi(2)).sqrt();
                    if kind == "pine" {
                        // A star of needles: the edge goes in and out.
                        let a = (py - ly).atan2(px - lx);
                        d /= 1.0 + 0.16 * (a * 7.0 + seed as f32).cos();
                    }
                    let c = (lrr - d + 0.5).clamp(0.0, 1.0);
                    if c > inside {
                        inside = c;
                    }
                    if d / lrr < best.0 {
                        best = (d / lrr, (px - lx) / lrr, (py - ly) / lrr, lrr);
                    }
                }
                let k = y * w + x;
                if sh > 0.0 {
                    img[k] = mul(img[k], 1.0 - 0.32 * sh * (1.0 - inside));
                }
                if inside > 0.0 {
                    let (d, nx, ny, _) = best;
                    let lit = (-(nx + ny) * 0.7071 * 0.8 + 0.25 * (1.0 - d * d).max(0.0).sqrt())
                        .clamp(-1.0, 1.0);
                    let mut c = mul(col, 0.86 + 0.42 * lit);
                    c = mix(c, mul(col, 0.5), smooth(0.72, 1.0, d) * 0.7);
                    c = mul(c, 0.96 + 0.08 * hash01(seed ^ 11, x as i64, y as i64));
                    img[k] = mix(img[k], c, inside);
                }
            }
        }
    }

    /// The continent's woods, from the same clumps the game plants in.
    fn stamp_trees(&self, img: &mut Img, f: &[Field]) {
        let spacing = if self.m <= 2.0 { 8.5 } else { 13.0 };
        let radius = if self.m <= 2.0 { 5.6 } else { 8.0 };
        let b = self.c.map.bounds;
        let (nx, nz) = (
            ((b[2] - b[0]) / spacing) as i64,
            ((b[3] - b[1]) / spacing) as i64,
        );
        let mut trees = vec![];
        for gz in 0..nz {
            for gx in 0..nx {
                let x = b[0] + (gx as f32 + 0.2 + 0.6 * hash01(1, gx, gz)) * spacing;
                let z = b[1] + (gz as f32 + 0.2 + 0.6 * hash01(2, gx, gz)) * spacing;
                if self.c.patch_at(x, z).is_some() {
                    continue;
                }
                let [i, j] = self.px([x, z]);
                let k = (j.round().max(0.0) as usize).min(self.h - 1) * self.w
                    + (i.round().max(0.0) as usize).min(self.w - 1);
                if f[k].depth > 0.0 || f[k].coast < 8.0 {
                    continue;
                }
                let cover = land::tree_cover(self.area, self.c, x, z);
                if hash01(3, gx, gz) > smooth(0.18, 0.7, cover) * 0.95 {
                    continue;
                }
                if self
                    .c
                    .road_at(x, z)
                    .is_some_and(|r| r.distance < r.width_m * 0.5 + 3.0)
                    || self.towns.farmed(x, z)
                {
                    continue;
                }
                trees.push((x, z, hash01(4, gx, gz)));
            }
        }
        // North first, so southern crowns overlap them.
        trees.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (x, z, rnd) in trees {
            let region = &self.c.map.regions[self.c.scatter_region(x, z)];
            let p = self.region_paint(x, z);
            let col = mul(p.trees, 0.9 + 0.2 * rnd);
            let [i, j] = self.px([x, z]);
            let r = radius * (0.8 + 0.4 * rnd) / self.m;
            self.crown(img, i, j, r, col, &region.look.tree, (rnd * 1e6) as u64);
        }
    }

    /// The Suncoast patch's own trees, rocks, walls and ruins, where they stand.
    fn stamp_patch(&self, img: &mut Img, _f: &[Field]) {
        let mut built = vec![];
        let mut trees = vec![];
        for p in self.area.all_pieces() {
            let Some(def) = self.area.parts.parts.get(&p.part) else {
                continue;
            };
            match def.shape {
                PartShape::Tree => trees.push((
                    p.pos[0],
                    p.pos[2],
                    def.size[0].max(def.size[2]) * p.scale[0],
                )),
                _ => built.push((p, def)),
            }
        }
        let stone = [0.78, 0.75, 0.68];
        for (p, def) in built {
            let (sx, sz) = (
                def.size[0] * p.scale[0] * 0.5,
                def.size[2] * p.scale[2] * 0.5,
            );
            if sx * sz < 0.05 {
                continue;
            }
            let rock = def.shape == PartShape::Rock;
            let [sin, cos] = flat::toward(p.yaw_deg);
            let (ux, uz) = (cos, -sin);
            let (vx, vz) = (sin, cos);
            let corners = [(-sx, -sz), (sx, -sz), (sx, sz), (-sx, sz)]
                .map(|(u, v)| self.px([p.pos[0] + ux * u + vx * v, p.pos[2] + uz * u + vz * v]));
            let tall = def.size[1] * p.scale[1];
            let col = if rock { [0.66, 0.65, 0.6] } else { stone };
            self.fill_quad(img, corners, col, tall);
        }
        trees.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (k, (x, z, size)) in trees.into_iter().enumerate() {
            let p = self.region_paint(x, z);
            let rnd = hash01(21, k as i64, 0);
            let [i, j] = self.px([x, z]);
            let r = (size * 0.55).clamp(2.5, 7.0) / self.m;
            let kind = &self.c.map.regions[self.c.region_index(x, z)].look.tree;
            self.crown(img, i, j, r, mul(p.trees, 0.9 + 0.2 * rnd), kind, k as u64);
        }
    }

    /// A box seen from above: a lit top, a shadow to the south-east and an
    /// ink edge.
    fn fill_quad(&self, img: &mut Img, q: [[f32; 2]; 4], col: Rgb, tall_m: f32) {
        let off = (tall_m * 0.35 / self.m).min(6.0);
        self.poly(
            img,
            &q.map(|p| [p[0] + off, p[1] + off * 0.8]),
            |c, _, _| mul(c, 0.7),
            1.0,
        );
        self.poly(img, &q, |_, _, edge| mix(col, mul(col, 0.45), edge), 1.0);
    }

    /// Fills a simple polygon (pixel coordinates); `shade(colour under, pixel,
    /// edge 0..1)` gives the colour.
    fn poly(
        &self,
        img: &mut Img,
        q: &[[f32; 2]],
        shade: impl Fn(Rgb, [f32; 2], f32) -> Rgb,
        alpha: f32,
    ) {
        let (w, h) = (self.w, self.h);
        let minx = q
            .iter()
            .map(|p| p[0])
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.0) as usize;
        let maxx = q
            .iter()
            .map(|p| p[0])
            .fold(f32::MIN, f32::max)
            .ceil()
            .min(w as f32 - 1.0);
        let miny = q
            .iter()
            .map(|p| p[1])
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.0) as usize;
        let maxy = q
            .iter()
            .map(|p| p[1])
            .fold(f32::MIN, f32::max)
            .ceil()
            .min(h as f32 - 1.0);
        if maxx < 0.0 || maxy < 0.0 {
            return;
        }
        // Orientation, so inside is positive whichever way the corners run.
        let area: f32 = (0..q.len())
            .map(|k| {
                let (a, b) = (q[k], q[(k + 1) % q.len()]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum();
        let sign = if area >= 0.0 { 1.0 } else { -1.0 };
        // At a reentrant corner the intersection of the edge half-planes
        // loses both wings. Measure distance to finite segments there.
        let concave = (0..q.len()).any(|i| {
            let (a, b, c) = (q[i], q[(i + 1) % q.len()], q[(i + 2) % q.len()]);
            sign * ((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])) < 0.
        });
        for y in miny..=maxy as usize {
            for x in minx..=maxx as usize {
                let p = [x as f32, y as f32];
                let mut sd = f32::MAX;
                for k in 0..q.len() {
                    let (a, b) = (q[k], q[(k + 1) % q.len()]);
                    let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
                    if concave {
                        sd = sd.min(segment_distance(p, a, b));
                        continue;
                    }
                    let len = (ex * ex + ey * ey).sqrt().max(1e-6);
                    let d = sign * (ex * (p[1] - a[1]) - ey * (p[0] - a[0])) / len;
                    sd = sd.min(d);
                }
                if concave && !point_in(q, p[0], p[1]) {
                    sd = -sd;
                }
                let cov = (sd + 0.5).clamp(0.0, 1.0) * alpha;
                if cov <= 0.0 {
                    continue;
                }
                let k = y * w + x;
                let edge = 1.0 - smooth(0.0, 0.9, sd);
                let c = shade(img[k], p, edge);
                img[k] = mix(img[k], c, cov);
            }
        }
    }

    fn stamp_streets(&self, img: &mut Img, streets: &[engine::settlement::town::TownStreet]) {
        let px = |p: &[f64]| self.px([p[0] as f32, p[1] as f32]);
        for street in streets {
            for span in street.pts.windows(4).step_by(2) {
                self.seg_paint(
                    img,
                    px(span),
                    px(&span[2..]),
                    street.width as f32 / self.m,
                    self.look.town.paved,
                    0.82,
                );
            }
        }
    }

    /// The towns as planned in the game: roofs lit and shaded either side of
    /// the ridge, walls with their towers.
    fn stamp_towns(&self, img: &mut Img) {
        for place in &self.c.map.places {
            if place.kind != "settlement" {
                continue;
            }
            let Some(planned) = self.towns.plan_of(&place.id) else {
                continue;
            };
            let plan = &planned.plan;
            if let Some(h) = &plan.harbour {
                // Use the same strip as the paving. A concave bay cannot
                // be filled as a single convex polygon without hiding water.
                let tl = &self.look.town;
                let px = |p: &[f64]| self.px([p[0] as f32, p[1] as f32]);
                for (e, b) in h
                    .edge
                    .windows(4)
                    .step_by(2)
                    .zip(h.back.windows(4).step_by(2))
                {
                    let q = [px(e), px(&e[2..]), px(&b[2..]), px(b)];
                    self.poly(img, &q, |_, _, _| tl.paved, 1.);
                    self.seg_paint(img, q[0], q[1], 1., tl.wall_dark, 0.9);
                }
                let [a, b] = h.approach();
                self.seg_paint(img, px(&a), px(&b), (5. / self.m).max(1.5), tl.paved, 1.);
                for p in &h.piers {
                    let a = px(&[p.x0, p.z0]);
                    let b = px(&[p.x1, p.z1]);
                    let width = (2. * p.half as f32 / self.m).max(1.3);
                    self.seg_paint(img, a, b, width + 1., tl.wall_dark, 1.);
                    self.seg_paint(img, a, b, width, tl.earth, 1.);
                }
                for span in h.mole.windows(4).step_by(2) {
                    self.seg_paint(
                        img,
                        px(span),
                        px(&span[2..]),
                        (3. / self.m).max(1.),
                        tl.wall,
                        1.,
                    );
                }
            }
            if place.coiled {
                self.stamp_streets(img, &plan.streets);
            }
            let mut bs: Vec<_> = plan.buildings.iter().collect();
            bs.sort_by(|a, b| a.cz.total_cmp(&b.cz));
            // Shadows of all first, then the roofs.
            for b in &bs {
                let tall = (b.floors as f64 * b.floor_h) as f32;
                let off = (tall * 0.3 / self.m).min(8.0);
                let q: Vec<[f32; 2]> = b
                    .poly
                    .chunks(2)
                    .map(|p| self.px([p[0] as f32, p[1] as f32]))
                    .collect();
                let sq: Vec<[f32; 2]> = q.iter().map(|p| [p[0] + off, p[1] + off * 0.8]).collect();
                self.poly(img, &sq, |c, _, _| mul(c, 0.66), 0.9);
            }
            for b in &bs {
                let cover = format!("{:?}", b.cover).to_lowercase();
                let roof = self.look.roof(&cover);
                let q: Vec<[f32; 2]> = b
                    .poly
                    .chunks(2)
                    .map(|p| self.px([p[0] as f32, p[1] as f32]))
                    .collect();
                let c = self.px([b.cx as f32, b.cz as f32]);
                let (ua, va) = (
                    [b.angle.cos() as f32, b.angle.sin() as f32],
                    [b.vx as f32, b.vz as f32],
                );
                // The ridge's cross direction: across v when it runs along u.
                let across = if b.ridge_along_u { va } else { ua };
                // Which side faces the light (north-west: -x, -z).
                let lit_sign = if -(across[0] + across[1]) >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                let jitter = 0.94 + 0.12 * hash01(7, b.id as i64, plan.seed as i64);
                let roof = mul(roof, jitter);
                self.poly(
                    img,
                    &q,
                    |_, p, edge| {
                        let s = (p[0] - c[0]) * across[0] + (p[1] - c[1]) * across[1];
                        let side = if s * lit_sign >= 0.0 { 1.12 } else { 0.74 };
                        let mut col = mul(roof, side);
                        col = mix(
                            col,
                            mul(roof, 0.42),
                            (1.0 - smooth(0.0, 0.8, s.abs())) * 0.6,
                        );
                        mix(col, mul(roof, 0.35), edge * 0.85)
                    },
                    1.0,
                );
            }
            if let Some(wall) = &plan.wall {
                let tl = &self.look.town;
                let ring: Vec<[f32; 2]> = wall
                    .ring
                    .chunks(2)
                    .map(|p| [p[0] as f32, p[1] as f32])
                    .collect();
                let width = (wall.thick as f32 / self.m).max(1.3);
                for k in 0..ring.len() {
                    if !engine::settlement::town_wall::stretch_stands(wall, k) {
                        continue;
                    }
                    let (a, b) = (self.px(ring[k]), self.px(ring[(k + 1) % ring.len()]));
                    self.seg_paint(
                        img,
                        [a[0] + 1.0, a[1] + 0.8],
                        [b[0] + 1.0, b[1] + 0.8],
                        width + 0.8,
                        mul(tl.wall_dark, 0.8),
                        0.5,
                    );
                    self.seg_paint(img, a, b, width + 0.8, tl.wall_dark, 1.0);
                    self.seg_paint(img, a, b, width, tl.wall, 1.0);
                }
                for t in &wall.towers {
                    let [x, y] = self.px([t.x as f32, t.z as f32]);
                    let s = (wall.tower_half as f32 / self.m).max(1.5);
                    let q = [
                        [x - s, y - s],
                        [x + s, y - s],
                        [x + s, y + s],
                        [x - s, y + s],
                    ];
                    self.fill_quad(img, q, tl.wall, wall.tower_h as f32);
                }
            }
        }
    }

    fn seg_paint(&self, img: &mut Img, a: [f32; 2], b: [f32; 2], width: f32, col: Rgb, alpha: f32) {
        let r = width * 0.5 + 1.0;
        let (x0, x1) = (
            (a[0].min(b[0]) - r).max(0.0) as usize,
            ((a[0].max(b[0]) + r) as usize).min(self.w - 1),
        );
        let (y0, y1) = (
            (a[1].min(b[1]) - r).max(0.0) as usize,
            ((a[1].max(b[1]) + r) as usize).min(self.h - 1),
        );
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = segment_distance([x as f32, y as f32], a, b);
                let c = (width * 0.5 - d + 0.5).clamp(0.0, 1.0) * alpha;
                if c > 0.0 {
                    let k = y * self.w + x;
                    img[k] = mix(img[k], col, c);
                }
            }
        }
    }

    // ------------------------------------------------------------------ ink

    // Known roads: the Causeway as a double line, roads dashed.
    fn known_roads(&self, ink: &mut [f32], scale: f32) {
        let (w, h, m) = (self.w, self.h, self.m);
        for line in self.towns.district_walks().expect("upper streets") {
            polyline(
                ink,
                w,
                h,
                &line,
                |p| self.px(p),
                1.15 * scale.sqrt(),
                0.72,
                None,
            );
        }
        // The bridge is a public causeway even over unseen sea tiles.
        for (a, b, _, open) in self.towns.concord_road() {
            if open {
                polyline(
                    ink,
                    w,
                    h,
                    &[a, b],
                    |p| self.px(p),
                    2.2 * scale.sqrt(),
                    0.88,
                    None,
                );
            }
        }
        for r in &self.c.map.roads {
            if !self.know.roads.contains(&r.id) {
                continue;
            }
            let pts = &r.line;
            if r.class == "causeway" {
                for side in [-1.0f32, 1.0] {
                    let off = (r.width_m * 0.5 / m).max(1.3 * scale) * side;
                    let shifted = offset(pts, off * m);
                    polyline(
                        ink,
                        w,
                        h,
                        &shifted,
                        |p| self.px(p),
                        0.9 * scale.sqrt(),
                        0.8,
                        None,
                    );
                }
            } else {
                polyline(
                    ink,
                    w,
                    h,
                    pts,
                    |p| self.px(p),
                    1.0 * scale.sqrt(),
                    0.75,
                    Some((5.0 * scale, 9.0 * scale)),
                );
            }
        }
    }

    fn ink(&self, f: &[Field]) -> Img {
        let (w, h) = (self.w, self.h);
        let m = self.m;
        let paper = &self.look.paper;
        let mut img = rows_par(w, h, |j, row: &mut [Rgb]| {
            for (i, out) in row.iter_mut().enumerate() {
                let (x, z) = self.at(i as f32, j as f32);
                let stain = noise::fbm2(78, x / 1600.0, z / 1600.0, 3) * 0.5 + 0.5;
                let col = mix(paper.base, paper.stain, 0.45 * smooth(0.5, 0.9, stain));
                *out = mul(col, self.paper(x, z, i, j));
            }
        });
        let scale = 4.0 / m; // ink lines keep their look at either level
        let mut ink = vec![0.0f32; w * h];
        let mut wet = vec![0.0f32; w * h];
        let get = |i: isize, j: isize| {
            f[(j.clamp(0, h as isize - 1) as usize) * w + i.clamp(0, w as isize - 1) as usize]
        };
        // The coast and the sea's hatching.
        if self.know.coast {
            let lines = rows_par(w, h, |j, row: &mut [(f32, f32)]| {
                for (i, out) in row.iter_mut().enumerate() {
                    let (x, z) = self.at(i as f32, j as f32);
                    let d = get(i as isize, j as isize).coast;
                    let coast = 1.0 - smooth(0.4 * m * scale, 1.0 * m * scale, d.abs());
                    let mut sea = 0.0f32;
                    if d < 0.0 {
                        let wob = noise::fbm2(44, x / 140.0, z / 140.0, 2) * 5.0;
                        for (k, a) in [(1.0, 0.7), (2.0, 0.5), (3.0, 0.32), (4.6, 0.18)] {
                            let at = k * 26.0 + wob * (k / 2.0);
                            sea = sea.max(
                                (1.0 - smooth(0.0, 0.7 * m * scale.min(1.5), (-d - at).abs())) * a,
                            );
                        }
                    }
                    *out = (coast, sea);
                }
            });
            for (k, (c, s)) in lines.into_iter().enumerate() {
                ink[k] = ink[k].max(c);
                wet[k] = wet[k].max(s);
            }
        }
        // Known rivers and lakes: their banks, and a pale wash inside.
        let known_lakes: Vec<usize> = self
            .c
            .lakes
            .iter()
            .enumerate()
            .filter(|(_, l)| self.know.lakes.contains(&l.id))
            .map(|(k, _)| k)
            .collect();
        let water = rows_par(w, h, |j, row: &mut [u8]| {
            for (i, out) in row.iter_mut().enumerate() {
                let here = get(i as isize, j as isize);
                if !here.inland {
                    continue;
                }
                let (x, z) = self.at(i as f32, j as f32);
                let river = self
                    .c
                    .river_at(x, z)
                    .filter(|r| r.distance < r.width_m * 0.5 + 2.0 * m && !r.in_lake)
                    .is_some_and(|r| self.know.rivers.contains(&self.c.rivers[r.river].id));
                let lake = known_lakes
                    .iter()
                    .any(|&k| point_in(&self.c.lakes[k].outline, x, z));
                *out = (river || lake) as u8;
            }
        });
        for j in 0..h {
            for i in 0..w {
                let k = j * w + i;
                if water[k] == 0 {
                    continue;
                }
                let edge = (-1isize..=1).any(|dj| {
                    (-1isize..=1).any(|di| {
                        let (ii, jj) = (i as isize + di, j as isize + dj);
                        ii < 0
                            || jj < 0
                            || ii >= w as isize
                            || jj >= h as isize
                            || water[jj as usize * w + ii as usize] == 0
                    })
                });
                wet[k] = wet[k].max(if edge { 0.85 } else { 0.16 });
            }
        }
        // A thin river too narrow for banks is a single line.
        for r in &self.c.map.rivers {
            if self.know.rivers.contains(&r.id) && r.width_m < 2.5 * m {
                polyline(
                    &mut wet,
                    w,
                    h,
                    &r.line,
                    |p| self.px(p),
                    1.3 * scale.sqrt(),
                    0.85,
                    None,
                );
            }
        }
        self.known_roads(&mut ink, scale);
        // Mountain marks along the known ridges, forest marks in the known woods.
        let mut marks: Vec<(f32, f32, f32, u8)> = vec![];
        for r in &self.c.map.ridges {
            if !self.know.ridges.contains(&r.id) {
                continue;
            }
            let step = 210.0;
            let mut t = 0.0;
            for s in r.line.windows(2) {
                let (a, b) = (s[0], s[1]);
                let len = flat::dist(b, a);
                let (nx, nz) = (-(b[1] - a[1]) / len, (b[0] - a[0]) / len);
                while t < len {
                    let k = (a[0] * 7.0 + t) as i64;
                    for (row, off) in [(-1i64, -0.42f32), (0, 0.0), (1, 0.42)] {
                        let o = off * r.half_width_m * 1.3 + (hash01(8, k, row) - 0.5) * 90.0;
                        let along = t + (hash01(9, k, row) - 0.5) * 40.0;
                        let x = a[0] + (b[0] - a[0]) / len * along + nx * o;
                        let z = a[1] + (b[1] - a[1]) / len * along + nz * o;
                        let size = r.height_m.sqrt()
                            * 15.0
                            * (1.0 - off.abs() * 0.9)
                            * (0.85 + 0.3 * hash01(10, k, row));
                        let wet = self
                            .c
                            .water_level(x, z)
                            .is_some_and(|l| l > self.c.height(x, z) - 1.0)
                            || self
                                .c
                                .water_level(x, z + 60.0)
                                .is_some_and(|l| l > self.c.height(x, z + 60.0) - 1.0);
                        if self.c.coast_distance(x, z) > 30.0 && !wet {
                            marks.push((x, z, size, 0));
                        }
                    }
                    t += step;
                }
                t -= len;
            }
        }
        let b = self.c.map.bounds;
        let spacing = 230.0;
        let (gx, gz) = (
            ((b[2] - b[0]) / spacing) as i64,
            ((b[3] - b[1]) / spacing) as i64,
        );
        for j in 0..gz {
            for i in 0..gx {
                let x = b[0] + (i as f32 + 0.15 + 0.7 * hash01(12, i, j)) * spacing;
                let z = b[1] + (j as f32 + 0.15 + 0.7 * hash01(13, i, j)) * spacing;
                let region = &self.c.map.regions[self.c.scatter_region(x, z)];
                if !self.know.forests.contains(&region.id)
                    || self
                        .c
                        .water_level(x, z)
                        .is_some_and(|l| l > self.c.height(x, z))
                {
                    continue;
                }
                if land::tree_cover(self.area, self.c, x, z) < 0.55 || hash01(14, i, j) > 0.7 {
                    continue;
                }
                let kind = if region.look.tree == "pine" { 1 } else { 2 };
                marks.push((x, z, 105.0 * (0.85 + 0.3 * hash01(15, i, j)), kind));
            }
        }
        marks.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (x, z, size_m, kind) in marks {
            let [cx, cy] = self.px([x, z]);
            let s = size_m / m;
            let lw = 1.25 * scale.sqrt();
            match kind {
                0 => {
                    // A peak: two flanks, the eastern one hatched in shade.
                    let (l, top, rt) = (
                        [cx - s * 0.85, cy],
                        [cx + s * 0.08, cy - s],
                        [cx + s * 0.85, cy],
                    );
                    erase_tri(
                        &mut img,
                        &mut ink,
                        &mut wet,
                        w,
                        h,
                        [l, top, rt],
                        paper.base,
                        self,
                        x,
                        z,
                    );
                    stroke(&mut ink, w, h, l, top, lw, 0.9);
                    stroke(&mut ink, w, h, top, rt, lw, 0.9);
                    for k in 1..4 {
                        let t = k as f32 / 4.0;
                        let a = [top[0] + (rt[0] - top[0]) * t, top[1] + (rt[1] - top[1]) * t];
                        stroke(
                            &mut ink,
                            w,
                            h,
                            a,
                            [a[0] - s * 0.18, a[1] + s * 0.45 * (1.0 - t * 0.5)],
                            lw * 0.8,
                            0.55,
                        );
                    }
                }
                1 => {
                    // A fir: a trunk and three tiers.
                    stroke(&mut ink, w, h, [cx, cy], [cx, cy - s], lw * 0.8, 0.8);
                    for k in 0..3 {
                        let y = cy - s * (0.25 + k as f32 * 0.25);
                        let half = s * (0.42 - k as f32 * 0.1);
                        stroke(
                            &mut ink,
                            w,
                            h,
                            [cx - half, y + s * 0.12],
                            [cx, y - s * 0.12],
                            lw * 0.8,
                            0.75,
                        );
                        stroke(
                            &mut ink,
                            w,
                            h,
                            [cx, y - s * 0.12],
                            [cx + half, y + s * 0.12],
                            lw * 0.8,
                            0.75,
                        );
                    }
                }
                _ => {
                    // A round tree on its trunk.
                    stroke(&mut ink, w, h, [cx, cy], [cx, cy - s * 0.45], lw * 0.8, 0.8);
                    let r = s * 0.32;
                    let n = 14;
                    for k in 0..n {
                        let (a0, a1) = (
                            k as f32 / n as f32 * 6.283,
                            (k + 1) as f32 / n as f32 * 6.283,
                        );
                        let wob = |a: f32| r * (1.0 + 0.12 * (a * 4.0).sin());
                        stroke(
                            &mut ink,
                            w,
                            h,
                            [cx + a0.cos() * wob(a0), cy - s * 0.72 + a0.sin() * wob(a0)],
                            [cx + a1.cos() * wob(a1), cy - s * 0.72 + a1.sin() * wob(a1)],
                            lw * 0.8,
                            0.75,
                        );
                    }
                }
            }
        }
        lay(&mut img, &wet, paper.water_ink);
        lay(&mut img, &ink, paper.ink);
        img
    }
}

/// Clears the paper under a mountain mark (marks behind it stay hidden).
#[allow(clippy::too_many_arguments)]
fn erase_tri(
    img: &mut Img,
    ink: &mut [f32],
    wet: &mut [f32],
    w: usize,
    h: usize,
    t: [[f32; 2]; 3],
    _paper: Rgb,
    _b: &Bake,
    _x: f32,
    _z: f32,
) {
    let minx = t.iter().map(|p| p[0]).fold(f32::MAX, f32::min).max(0.0) as usize;
    let maxx = (t.iter().map(|p| p[0]).fold(f32::MIN, f32::max) as usize).min(w - 1);
    let miny = t.iter().map(|p| p[1]).fold(f32::MAX, f32::min).max(0.0) as usize;
    let maxy = (t.iter().map(|p| p[1]).fold(f32::MIN, f32::max) as usize).min(h - 1);
    let _ = img;
    for y in miny..=maxy {
        for x in minx..=maxx {
            let p = [x as f32, y as f32];
            let s = |a: [f32; 2], b: [f32; 2]| {
                (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
            };
            let (d0, d1, d2) = (s(t[0], t[1]), s(t[1], t[2]), s(t[2], t[0]));
            if (d0 >= 0.0 && d1 >= 0.0 && d2 >= 0.0) || (d0 <= 0.0 && d1 <= 0.0 && d2 <= 0.0) {
                ink[y * w + x] = 0.0;
                wet[y * w + x] = 0.0;
            }
        }
    }
}

fn segment_distance(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let (px, py) = (p[0] - a[0], p[1] - a[1]);
    let t = ((px * dx + py * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0., 1.);
    ((px - dx * t).powi(2) + (py - dy * t).powi(2)).sqrt()
}

fn point_in(poly: &[[f32; 2]], x: f32, z: f32) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// A polyline moved sideways by `d` metres (left of its direction for d > 0).
fn offset(pts: &[[f32; 2]], d: f32) -> Vec<[f32; 2]> {
    let n = pts.len();
    (0..n)
        .map(|k| {
            let a = pts[k.saturating_sub(1)];
            let b = pts[(k + 1).min(n - 1)];
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dz).max(1e-6);
            [pts[k][0] - dz / l * d, pts[k][1] + dx / l * d]
        })
        .collect()
}
