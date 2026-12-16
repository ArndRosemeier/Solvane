//! The world map's art (`systems/MAP.md`): two baked layers of the same
//! continent, cut in tiles under `assets/map/<world>/`.
//!
//! - **painted**: the land as an illustrated atlas, made from the real
//!   continent (heights, water, roads, the towns' houses and fields, the
//!   trees' clumps), so every road and house sits where it is in the game.
//! - **ink**: what every citizen knows (`knowledge.json`) drawn in sepia on
//!   vellum: coast, the great rivers and roads, mountain and forest marks.
//!
//! Both are made by `cargo run --release -p solvane_game --example atlas`;
//! the game shows ink where the character has charted nothing and blends in
//! the painted land where it has ([`compose`]).

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Pixels on a side of one tile.
pub const TILE_PX: usize = 512;
/// The baked levels: metres a pixel. Level 0 serves the minimap and a
/// zoomed-in map, level 1 the whole map.
pub const LEVEL_M: [f32; 2] = [2.0, 4.0];
/// The baker's own version: raise it when its look changes.
pub const BAKER: u32 = 3;

/// An sRGB colour, 0..1 a channel.
pub type Rgb = [f32; 3];

/// "#rrggbb" as a colour.
pub fn hex(s: &str) -> Result<Rgb, String> {
    let t = s.trim_start_matches('#');
    if t.len() != 6 {
        return Err(format!("not a colour: {s}"));
    }
    let n = u32::from_str_radix(t, 16).map_err(|_| format!("not a colour: {s}"))?;
    Ok([
        ((n >> 16) & 255) as f32 / 255.0,
        ((n >> 8) & 255) as f32 / 255.0,
        (n & 255) as f32 / 255.0,
    ])
}

fn de_rgb<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Rgb, D::Error> {
    let s = String::deserialize(d)?;
    hex(&s).map_err(serde::de::Error::custom)
}

#[derive(Clone, Debug, Deserialize)]
pub struct RegionPaint {
    #[serde(deserialize_with = "de_rgb")]
    pub light: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub dark: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub rock: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub trees: Rgb,
}

#[derive(Clone, Debug, Deserialize)]
pub struct WaterPaint {
    #[serde(deserialize_with = "de_rgb")]
    pub shallow: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub deep: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub lake: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub foam: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub shore_ink: Rgb,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RoadPaint {
    #[serde(deserialize_with = "de_rgb")]
    pub flagstone: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub gravel: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub earth: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub edge: Rgb,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TownPaintLook {
    #[serde(deserialize_with = "de_rgb")]
    pub paved: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub earth: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub grain: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub wall: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub wall_dark: Rgb,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PaperLook {
    #[serde(deserialize_with = "de_rgb")]
    pub base: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub stain: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub ink: Rgb,
    #[serde(deserialize_with = "de_rgb")]
    pub water_ink: Rgb,
}

/// `data/looks/atlas.json`: the painted map's colours.
#[derive(Clone, Debug, Deserialize)]
pub struct AtlasLook {
    #[serde(default)]
    pub note: String,
    pub regions: BTreeMap<String, RegionPaint>,
    pub water: WaterPaint,
    pub roofs: BTreeMap<String, String>,
    pub roads: RoadPaint,
    pub town: TownPaintLook,
    pub paper: PaperLook,
}

impl AtlasLook {
    pub fn load(data: &Path) -> Result<AtlasLook, String> {
        let p = data.join("looks/atlas.json");
        crate::data_file::read_json(&p)
    }

    pub fn roof(&self, cover: &str) -> Rgb {
        self.roofs
            .get(cover)
            .and_then(|h| hex(h).ok())
            .unwrap_or([0.6, 0.4, 0.3])
    }
}

/// How charting works (`knowledge.json` "chart").
#[derive(Clone, Debug, Deserialize)]
pub struct ChartRules {
    #[serde(default)]
    pub note: String,
    /// One cell of the chart, metres.
    pub cell_m: f32,
    /// How far around a player the land is charted, metres.
    pub sight_m: f32,
    /// A place is charted this near its footprint's edge, metres.
    pub place_m: f32,
}

/// `data/world/<world>/knowledge.json`: what every citizen knows.
#[derive(Clone, Debug, Deserialize)]
pub struct Knowledge {
    #[serde(default)]
    pub note: String,
    pub coast: bool,
    /// "all" or a list of region ids whose names are known.
    pub regions: serde_json::Value,
    pub ridges: Vec<String>,
    pub rivers: Vec<String>,
    pub lakes: Vec<String>,
    pub roads: Vec<String>,
    /// Regions whose woods are marked.
    pub forests: Vec<String>,
    pub places: Vec<String>,
    pub chart: ChartRules,
}

impl Knowledge {
    pub fn load(data: &Path, world: &str) -> Result<Knowledge, String> {
        let p = data.join(format!("world/{world}/knowledge.json"));
        crate::data_file::read_json(&p)
    }

    /// Whether every citizen knows the name of region `id`.
    pub fn knows_region(&self, id: &str) -> bool {
        match &self.regions {
            serde_json::Value::String(s) => s == "all",
            serde_json::Value::Array(a) => a.iter().any(|v| v.as_str() == Some(id)),
            _ => false,
        }
    }

    pub fn knows_place(&self, id: &str) -> bool {
        self.places.iter().any(|p| p == id)
    }
}

/// One baked level.
#[derive(Clone, Debug, serde::Serialize, Deserialize, PartialEq)]
pub struct LevelMeta {
    pub m_per_px: f32,
    pub cols: usize,
    pub rows: usize,
}

/// `assets/map/<world>/atlas.json`, written by the baker.
#[derive(Clone, Debug, serde::Serialize, Deserialize, PartialEq)]
pub struct AtlasMeta {
    pub note: String,
    /// min x, min z, max x, max z (map frame).
    pub bounds: [f32; 4],
    pub tile_px: usize,
    pub levels: Vec<LevelMeta>,
    /// [`source_hash`] of what it was baked from.
    pub source: String,
    pub baker: u32,
}

impl AtlasMeta {
    pub fn load(dir: &Path) -> Result<AtlasMeta, String> {
        let p = dir.join("atlas.json");
        crate::data_file::read_json(&p)
    }

    /// The level's pixel of a map point (fractional).
    pub fn px(&self, level: usize, x: f32, z: f32) -> (f32, f32) {
        let m = self.levels[level].m_per_px;
        ((x - self.bounds[0]) / m, (z - self.bounds[1]) / m)
    }
}

/// Where a world's atlas lives.
pub fn atlas_dir(assets: &Path, world: &str) -> PathBuf {
    assets.join("map").join(world)
}

/// A tile's file: `layer` is "painted" or "ink".
pub fn tile_path(dir: &Path, layer: &str, level: usize, col: usize, row: usize) -> PathBuf {
    dir.join(layer).join(format!("z{level}_{col}_{row}.jpg"))
}

/// A hash of everything the art is baked from (line endings ignored, so a
/// Windows checkout agrees): map.json, knowledge.json, atlas.json and the
/// baker's version. The fast test compares it with the baked atlas.json.
pub fn source_hash(data: &Path, world: &str) -> Result<String, String> {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ BAKER as u64;
    for p in [
        data.join(format!("world/{world}/map.json")),
        data.join(format!("world/{world}/knowledge.json")),
        data.join("looks/atlas.json"),
    ] {
        let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        for b in bytes {
            if b == b'\r' {
                continue;
            }
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    Ok(format!("{h:016x}"))
}

/// A tile of a layer as pixels, RGB 8 bit, `TILE_PX` square.
pub type TilePixels = Vec<u8>;

/// Reads a baked tile.
pub fn read_tile(path: &Path) -> Result<TilePixels, String> {
    let img = image::open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .to_rgb8();
    if img.width() as usize != TILE_PX || img.height() as usize != TILE_PX {
        return Err(format!("{}: not {TILE_PX} px square", path.display()));
    }
    Ok(img.into_raw())
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A cheap hash noise in world metres (the fog's ragged edge must agree
/// across tiles and levels).
fn noise(x: f32, z: f32) -> f32 {
    let v = |i: i32, j: i32| {
        let mut h = (i as u32).wrapping_mul(0x8da6_b343) ^ (j as u32).wrapping_mul(0xd816_3841);
        h ^= h >> 13;
        h = h.wrapping_mul(0x85eb_ca6b);
        h ^= h >> 16;
        (h & 0xffff) as f32 / 65535.0
    };
    let (fx, fz) = (x.floor(), z.floor());
    let (i, j) = (fx as i32, fz as i32);
    let (tx, tz) = (x - fx, z - fz);
    let (sx, sz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    let a = v(i, j) + (v(i + 1, j) - v(i, j)) * sx;
    let b = v(i, j + 1) + (v(i + 1, j + 1) - v(i, j + 1)) * sx;
    a + (b - a) * sz
}

/// The charted share of the land at (x, z), 0..1, soft and ragged at its
/// edge like a wash of watercolour: `seen(col, row)` reads the chart.
pub fn reveal(chart: &solvane_rules::chart::Chart, x: f32, z: f32) -> f32 {
    if chart.cols == 0 {
        return 0.0;
    }
    let c = chart.cell_m;
    // Cell centres around the point, bilinear over a 3x3-blurred grid.
    let fx = (x - chart.origin[0]) / c - 0.5;
    let fz = (z - chart.origin[1]) / c - 0.5;
    let (i, j) = (fx.floor() as i32, fz.floor() as i32);
    let (tx, tz) = (fx - i as f32, fz - j as f32);
    let blur = |ci: i32, cj: i32| {
        let mut s = 0.0;
        for (dj, wj) in [(-1, 1.0), (0, 2.0), (1, 1.0)] {
            for (di, wi) in [(-1, 1.0), (0, 2.0), (1, 1.0)] {
                if chart.seen(ci + di, cj + dj) {
                    s += wi * wj;
                }
            }
        }
        s / 16.0
    };
    let a = blur(i, j) + (blur(i + 1, j) - blur(i, j)) * tx;
    let b = blur(i, j + 1) + (blur(i + 1, j + 1) - blur(i, j + 1)) * tx;
    let m = a + (b - a) * tz;
    if m <= 0.0 {
        return 0.0;
    }
    let n = noise(x / 41.0, z / 41.0) * 0.6 + noise(x / 13.0, z / 13.0) * 0.4;
    smooth(0.3, 0.62, m + (n - 0.5) * 0.42)
}

/// Ink and painted pixels of one place blended by how charted it is, with
/// the darker rim a watercolour wash leaves where it dries.
#[inline]
pub fn blend(ink: [u8; 3], painted: [u8; 3], m: f32) -> [u8; 3] {
    if m <= 0.0 {
        return ink;
    }
    if m >= 1.0 {
        return painted;
    }
    // The drying edge: a little darker just inside the wash.
    let rim = 1.0 - 0.16 * smooth(0.0, 0.35, m) * (1.0 - smooth(0.45, 0.9, m));
    let mut out = [0u8; 3];
    for k in 0..3 {
        let p = painted[k] as f32 * rim;
        out[k] = (ink[k] as f32 + (p - ink[k] as f32) * smooth(0.0, 0.55, m))
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    out
}

/// One tile of the map as shown: ink where nothing is charted, the painted
/// land where it is. RGBA, `TILE_PX` square.
pub fn compose(
    meta: &AtlasMeta,
    level: usize,
    col: usize,
    row: usize,
    ink: &TilePixels,
    painted: &TilePixels,
    chart: &solvane_rules::chart::Chart,
) -> Vec<u8> {
    let m = meta.levels[level].m_per_px;
    let mut out = vec![255u8; TILE_PX * TILE_PX * 4];
    let (x0, z0) = (
        meta.bounds[0] + (col * TILE_PX) as f32 * m,
        meta.bounds[1] + (row * TILE_PX) as f32 * m,
    );
    // The chart is coarse: whole cells off the land's charted edge skip the noise.
    for j in 0..TILE_PX {
        let z = z0 + (j as f32 + 0.5) * m;
        for i in 0..TILE_PX {
            let x = x0 + (i as f32 + 0.5) * m;
            let k = j * TILE_PX + i;
            let a = [ink[k * 3], ink[k * 3 + 1], ink[k * 3 + 2]];
            let b = [painted[k * 3], painted[k * 3 + 1], painted[k * 3 + 2]];
            let px = blend(a, b, reveal(chart, x, z));
            out[k * 4..k * 4 + 3].copy_from_slice(&px);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    /// The map art must show the land as it is (Arnd: maps are authoritative):
    /// a change to map.json, knowledge.json or atlas.json needs it baked again.
    #[test]
    fn the_map_art_is_baked_from_the_current_map() {
        let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets");
        let meta = AtlasMeta::load(&atlas_dir(&assets, "veridia")).unwrap();
        assert_eq!(
            meta.source,
            source_hash(&data(), "veridia").unwrap(),
            "the world map art is older than map.json / knowledge.json / looks/atlas.json: \
             bake it again with `cargo run --release -p solvane_game --example atlas` and commit assets/map"
        );
    }

    #[test]
    fn a_mainland_chart_keeps_its_visits_as_the_map_grows_south() {
        use solvane_rules::chart::Chart;
        let map = solvane_areas::world::WorldMap::load(&data(), "veridia").unwrap();
        let town = |name: &str| map.places.iter().find(|p| p.id == name).unwrap().at;
        let [x, z] = town("valenport");
        let [u, v] = town("cinderwick");
        let mut old = Chart::new("veridia", [-3600., -4000., 5600., 3200.], 16.);
        old.reveal_disc(x, z, 60.);
        let mut expanded = Chart::new("veridia", map.bounds, 16.);
        expanded.merge_saved(&old.to_save());
        assert!(expanded.seen_at(x, z));
        assert!(!expanded.seen_at(u, v));
        expanded.reveal_disc(u, v, 60.);
        let mut again = Chart::new("veridia", map.bounds, 16.);
        again.merge_saved(&expanded.to_save());
        assert!(again.seen_at(x, z) && again.seen_at(u, v));
    }

    #[test]
    fn a_chart_from_before_the_northern_expansion_keeps_world_coordinates() {
        use solvane_rules::chart::Chart;
        let map = solvane_areas::world::WorldMap::load(&data(), "veridia").unwrap();
        let town = |name: &str| map.places.iter().find(|p| p.id == name).unwrap().at;
        let known = ["valenport", "cinderwick", "solkara"].map(town);
        let mut old = Chart::new("veridia", [-3600., -4000., 5600., 5664.], 16.);
        for [x, z] in known {
            old.reveal_disc(x, z, 60.);
        }
        let mut next = Chart::new("veridia", map.bounds, 16.);
        next.merge_saved(&old.to_save());
        for [x, z] in known {
            assert!(next.seen_at(x, z));
            assert!(!next.seen_at(x, z - 4096.));
        }
        for [x, z] in ["kraghold", "sylvaris", "verdant_landing"].map(town) {
            assert!(!next.seen_at(x, z));
            next.reveal_disc(x, z, 60.);
            assert!(next.seen_at(x, z));
        }
    }

    #[test]
    fn knowledge_names_real_places() {
        let k = Knowledge::load(&data(), "veridia").unwrap();
        let map = solvane_areas::world::WorldMap::load(&data(), "veridia").unwrap();
        for p in &k.places {
            assert!(
                map.places.iter().any(|q| &q.id == p),
                "knowledge.json: no place {p}"
            );
        }
        for r in &k.roads {
            assert!(
                map.roads.iter().any(|q| &q.id == r),
                "knowledge.json: no road {r}"
            );
        }
        for r in &k.rivers {
            assert!(
                map.rivers.iter().any(|q| &q.id == r),
                "knowledge.json: no river {r}"
            );
        }
        for r in &k.lakes {
            assert!(
                map.lakes.iter().any(|q| &q.id == r),
                "knowledge.json: no lake {r}"
            );
        }
        for r in k.ridges.iter() {
            assert!(
                map.ridges.iter().any(|q| &q.id == r),
                "knowledge.json: no ridge {r}"
            );
        }
        let look = AtlasLook::load(&data()).unwrap();
        for r in &map.regions {
            assert!(
                look.regions.contains_key(&r.id),
                "looks/atlas.json: no colours for region {}",
                r.id
            );
        }
    }

    #[test]
    fn the_fog_lifts_where_charted() {
        let mut c = solvane_rules::chart::Chart::new("v", [0.0, 0.0, 1000.0, 1000.0], 16.0);
        c.reveal_disc(500.0, 500.0, 150.0);
        assert!(reveal(&c, 500.0, 500.0) > 0.99);
        assert_eq!(reveal(&c, 100.0, 100.0), 0.0);
        let edge = (0..40)
            .map(|k| reveal(&c, 500.0 + 150.0 + k as f32 - 20.0, 500.0))
            .collect::<Vec<_>>();
        assert!(edge.iter().any(|m| *m > 0.05 && *m < 0.95), "a soft edge");
    }
}
