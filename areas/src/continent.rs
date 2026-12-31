//! A continent's land, made from its macro map ([`WorldMap`]): the height,
//! the water and the region weights at any point, in layers applied in a
//! fixed order (world plan W1, "How the land is made"):
//!
//! 1. region shape: each region's base height and relief, blended into its
//!    neighbours' over `land.blend_m` (weights `exp(-d / blend_m)` from its
//!    outline), plus the ridges; near an authored map (the Suncoast patch)
//!    the land eases into that map's own height;
//! 2. the coast: land falls to the sea over `shore_m` (`cliff_shore_m` where
//!    the region has cliffs), the sea floor shelves away;
//! 3. river valleys: banks and shoulders down to the river's surface, which
//!    only ever falls from source to mouth;
//! 4. lakes: a bed under the surface and a lip round it, so the water holds;
//! 5. places: flat pads under towns and camps;
//! 6. roads: graded to their class's steepest slope and level across;
//! 7. river channels: cut last, so a road crosses on a bridge, or through a
//!    shallow ford where the map says so.
//!
//! Inside an authored map's bounds the land is that map's own ([`Area`]),
//! unchanged. Everything is a pure function of the map file: the same file
//! gives the same world. The slow parts (region weights and the coast's
//! distance) are baked once into rasters.

use solvane_base::flat;
use std::sync::Arc;

use crate::bridges::{Bridge, DECK_CLEARANCE_M, SEAT_M};
use crate::dungeon::{as_drawn, Warren};
use crate::noise::{fbm2, noise2, smoothstep};
use crate::places::HabitatPocketPlan;
use crate::pockets::PocketPlan;
use crate::recipes::{self, LandformSample, RegionRecipes, MAX_SETS};
use crate::world::{inside, polyline_distance, Place, WorldMap, P2};
use crate::{spread, Area};

/// The steepest a road of a class may climb (rise per metre).
pub fn max_grade(class: &str) -> f32 {
    match class {
        "causeway" => 0.08,
        "road" => 0.12,
        _ => 0.18,
    }
}

/// Bushes stand in thickets with open ground between them (0 in a gap, up
/// to 1.9 inside): the factor on a region's `brush`. One bush every few
/// metres all over a hill reads as polka dots.
fn thicket(seed: u64, x: f32, z: f32) -> f32 {
    1.9 * smoothstep(-0.13, 0.27, fbm2(seed ^ 0x7C1C, x / 13.0, z / 13.0, 2))
}

/// The regions' weights ([`Continent::regions_at`]) as their grounds meet: in
/// patches a stride to a house wide, each of one ground with a short seam.
/// The even mix of two grounds over the whole width of a border is a third
/// one that grows nowhere (snow showing through every tuft of heath).
fn in_patches(regions: [(usize, f32); 3], seed: u64, x: f32, z: f32) -> [(usize, f32); 3] {
    if regions[0].1 > 0.97 {
        return regions;
    }
    let drawn = regions.map(|(r, w)| {
        if w <= 0.0 {
            return (r, 0.0);
        }
        let s = seed ^ (r as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407);
        let n = noise2(s, x / 31.0, z / 31.0) + 0.45 * noise2(s ^ 0x51, x / 7.5, z / 7.5);
        (r, w.powf(2.5) * (6.0 * n).exp())
    });
    let sum: f32 = drawn.iter().map(|d| d.1).sum();
    drawn.map(|(r, w)| (r, w / sum.max(1e-9)))
}

#[test]
fn two_grounds_meet_in_patches_and_a_regions_heart_is_its_own() {
    let half = [(3, 0.5), (8, 0.5), (0, 0.0)];
    let mut clear = 0;
    for k in 0..400 {
        let (x, z) = (k as f32 * 13.7, k as f32 * -7.1);
        let d = in_patches(half, 5, x, z);
        assert!((d.iter().map(|d| d.1).sum::<f32>() - 1.0).abs() < 1e-4);
        assert_eq!(d[2], (0, 0.0));
        clear += (d[0].1.max(d[1].1) > 0.8) as u32;
    }
    assert!(clear > 200, "only {clear} of 400 places are of one ground");
    let heart = [(3, 0.99), (8, 0.01), (0, 0.0)];
    assert_eq!(in_patches(heart, 5, 1.0, 2.0), heart);
}

/// How far the day reaches in under a tunnel's roof, in four steps of
/// this many metres ([`Continent::roof_top`]).
const MOUTH_STEP_M: f32 = 6.0;
/// The texture set of snow: little grass stands on it.
const SNOW: &str = "snow";
/// How far from the patch's edge the land outside eases into the patch's own.
const PATCH_EASE_M: f32 = 400.0;
/// From this share of the ground a region of lava rock says what grows on it.
const LAVA_ROCK_HOLDS: f32 = 0.3;
/// The lip round a lake: how far out it reaches and how high over the water.
const LAKE_LIP_M: f32 = 30.0;
const LAKE_LIP_RISE: f32 = 1.2;
/// A river's bank top over its surface, and how wide the bank is.
const BANK_RISE: f32 = 0.8;
/// Dry sand above the sea's level, about, and how far inland a beach reaches.
const BEACH_TOP_M: f32 = 1.35;
const BEACH_REACH_M: f32 = 55.0;
const BANK_M: f32 = 6.0;
/// How far past a river's bank its top stays at least `BANK_RISE` over the
/// water, whatever the land does after the valleys (a town's pad, a road, a
/// pond): the levee that keeps a river in its bed.
const LEVEE_TOP_M: f32 = 4.0;
/// The levee's back slope down to lower land behind it (fall per metre).
const LEVEE_BACK: f32 = 0.5;
/// How far a town's pad takes to rise from its own level to a river's bank
/// top beside it (a gentle slope up to the riverside, not a step).
const TOWN_RISE_M: f32 = 60.0;
/// The steepest a river runs on its way into the sea (m per m): it cuts its
/// valley down to a lowland river's grade instead of falling down the
/// coast's last rise (the Valen at Valenport fell 11 m in 400 m, a torrent
/// that drew as white water from bank to bank).
pub const MOUTH_GRADE: f32 = 0.004;
/// How far up from the sea a river's last fall reaches, metres: the coast's
/// last rise. Only the river up to the height it holds here is graded.
pub const COAST_FALL_M: f32 = 600.0;
/// How deep a ford is.
const FORD_DEPTH: f32 = 0.35;
/// Spacing of the densified river and road lines.
const STEP_M: f32 = 10.0;
/// Height of the bands of land whose pools share a level, where a region
/// has no terraces.
const POOL_STEP_M: f32 = 0.6;
/// How far a pool's water lies below the lowest ground of its band.
const POOL_FREEBOARD_M: f32 = 0.08;
/// How far from the edge of its band of land a pool keeps, metres: the
/// ridge between pools of two levels is about twice as wide.
const POOL_RIDGE_M: f32 = 1.0;
/// How much of its height over its band's flat a wet hollow on a slope
/// digs away besides its own depth.
const POOL_SLOPE_DIG: f32 = 0.6;

/// A wet hollow at a point: how deep it is dug, and its water's level.
#[derive(Clone, Copy, Debug)]
struct Pond {
    dig: f32,
    level: f32,
}

/// A raster over the continent's bounds.
#[derive(Clone, Copy, Debug, engine_shelf::Keep)]
struct Grid {
    x0: f32,
    z0: f32,
    cell: f32,
    nx: usize,
    nz: usize,
}

impl WorldMap {
    /// Sample all coasts on a square lattice, row-major from the north-west
    /// sample. Terrain and both globes use the same union of shoreline rings.
    pub fn land_mask(&self, [x0, z0]: P2, cell: f32, [nx, nz]: [usize; 2]) -> Vec<bool> {
        let grid = Grid {
            x0,
            z0,
            cell,
            nx,
            nz,
        };
        let mut land = vec![false; grid.len()];
        for ring in self.shorelines() {
            grid.paint(&mut land, std::slice::from_ref(ring));
        }
        land
    }
}

impl Grid {
    fn new(bounds: [f32; 4], cell: f32) -> Grid {
        let nx = ((bounds[2] - bounds[0]) / cell).ceil() as usize + 1;
        let nz = ((bounds[3] - bounds[1]) / cell).ceil() as usize + 1;
        Grid {
            x0: bounds[0],
            z0: bounds[1],
            cell,
            nx,
            nz,
        }
    }

    fn len(&self) -> usize {
        self.nx * self.nz
    }

    /// Bilinear sample, clamped at the edges.
    fn sample(&self, v: &[f32], x: f32, z: f32) -> f32 {
        let fx = ((x - self.x0) / self.cell).clamp(0.0, (self.nx - 1) as f32 - 1e-3);
        let fz = ((z - self.z0) / self.cell).clamp(0.0, (self.nz - 1) as f32 - 1e-3);
        let (i, j) = (fx as usize, fz as usize);
        let (u, w) = (fx - i as f32, fz - j as f32);
        let k = j * self.nx + i;
        let a = v[k] + (v[k + 1] - v[k]) * u;
        let b = v[k + self.nx] + (v[k + self.nx + 1] - v[k + self.nx]) * u;
        a + (b - a) * w
    }

    /// The nearest cell's index.
    fn nearest(&self, x: f32, z: f32) -> usize {
        let i = ((x - self.x0) / self.cell)
            .round()
            .clamp(0.0, (self.nx - 1) as f32) as usize;
        let j = ((z - self.z0) / self.cell)
            .round()
            .clamp(0.0, (self.nz - 1) as f32) as usize;
        j * self.nx + i
    }

    /// Cells inside rings (even-odd), by scanlines.
    fn fill(&self, rings: &[Vec<P2>]) -> Vec<bool> {
        let mut out = vec![false; self.len()];
        self.paint(&mut out, rings);
        out
    }

    /// Paint one polygon without clearing other land. An island is always
    /// added to the mainland mask, never an even-odd cut out of it.
    fn paint(&self, out: &mut [bool], rings: &[Vec<P2>]) {
        let mut xs = Vec::new();
        for j in 0..self.nz {
            let z = self.z0 + j as f32 * self.cell;
            xs.clear();
            for ring in rings {
                let n = ring.len();
                for k in 0..n {
                    let (a, b) = (ring[k], ring[(k + 1) % n]);
                    if (a[1] > z) != (b[1] > z) {
                        xs.push(a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                    }
                }
            }
            xs.sort_by(f32::total_cmp);
            for pair in xs.chunks_exact(2) {
                let i0 = ((pair[0] - self.x0) / self.cell).ceil().max(0.0) as isize;
                let i1 =
                    (((pair[1] - self.x0) / self.cell).floor() as isize).min(self.nx as isize - 1);
                for i in i0..=i1 {
                    out[j * self.nx + i as usize] = true;
                }
            }
        }
    }

    /// Only run the distance transform over cells that can reach the blend
    /// threshold. Keep the original scanlines so fractional cell sizes and
    /// polygons crossing map edges rasterize identically to the full map.
    fn region_distances(&self, rings: &[Vec<P2>], reach: f32) -> impl Iterator<Item = (usize, f32)> {
        let mask = self.fill(rings);
        let mut left = self.nx;
        let mut top = self.nz;
        let (mut right, mut bottom) = (0, 0);
        for (j, row) in mask.chunks_exact(self.nx).enumerate() {
            if let Some(i) = row.iter().position(|&b| b) {
                top = top.min(j);
                bottom = j + 1;
                left = left.min(i);
                right = right.max(row.iter().rposition(|&b| b).unwrap() + 1);
            }
        }
        let pad = (reach / self.cell).ceil() as usize;
        let x = left.saturating_sub(pad);
        let y = top.saturating_sub(pad);
        let nx = right.saturating_add(pad).min(self.nx).saturating_sub(x);
        let nz = bottom.saturating_add(pad).min(self.nz).saturating_sub(y);
        let stride = self.nx;
        let local = Grid { nx, nz, ..*self };
        let mut cells = Vec::with_capacity(local.len());
        for j in y..y + nz {
            let start = j * stride + x;
            cells.extend_from_slice(&mask[start..start + nx]);
        }
        let distances = if right == 0 { Vec::new() } else { local.distance(&cells) };
        distances.into_iter().enumerate().map(move |(k, d)| {
            ((y + k / nx) * stride + x + k % nx, d)
        })
    }

    /// Metres to the shore from the middle of each cell: positive on land.
    fn shore_distance(&self, land: &[bool]) -> Vec<f32> {
        let to_land = self.distance(land);
        let sea: Vec<bool> = land.iter().map(|l| !l).collect();
        let to_sea = self.distance(&sea);
        (0..land.len())
            .map(|k| {
                if land[k] {
                    to_sea[k] - self.cell * 0.5
                } else {
                    -(to_land[k] - self.cell * 0.5)
                }
            })
            .collect()
    }

    /// Distance in metres from every cell to the nearest `true` cell
    /// (0 on them): an exact Euclidean distance transform.
    fn distance(&self, mask: &[bool]) -> Vec<f32> {
        const FAR: f64 = 1.0e20;
        let f: Vec<f64> = mask.iter().map(|&m| if m { 0.0 } else { FAR }).collect();
        let columns = spread::each(self.nx, |i| {
            let line: Vec<f64> = (0..self.nz).map(|j| f[j * self.nx + i]).collect();
            edt_1d(&line)
        });
        let rows = spread::each(self.nz, |j| {
            let line: Vec<f64> = columns.iter().map(|c| c[j]).collect();
            edt_1d(&line)
        });
        rows.iter().flatten().map(|d| (d.sqrt() as f32) * self.cell).collect()
    }
}

/// Felzenszwalb and Huttenlocher's squared distance transform of one line.
fn edt_1d(f: &[f64]) -> Vec<f64> {
    let n = f.len();
    if n == 0 {
        return vec![];
    }
    let mut d = vec![0.0f64; n];
    let (mut v, mut z) = (vec![0usize; n], vec![0.0f64; n + 1]);
    let meet = |q: usize, p: usize| {
        ((f[q] + (q * q) as f64) - (f[p] + (p * p) as f64)) / (2.0 * (q as f64 - p as f64))
    };
    let mut k = 0usize;
    v[0] = 0;
    z[0] = f64::NEG_INFINITY;
    z[1] = f64::INFINITY;
    for q in 1..n {
        let mut s = meet(q, v[k]);
        while s <= z[k] {
            k -= 1;
            s = meet(q, v[k]);
        }
        k += 1;
        v[k] = q;
        z[k] = s;
        z[k + 1] = f64::INFINITY;
    }
    k = 0;
    for (q, dq) in d.iter_mut().enumerate().take(n) {
        while z[k + 1] < q as f64 {
            k += 1;
        }
        let dx = q as f64 - v[k] as f64;
        *dq = dx * dx + f[v[k]];
    }
    d
}

/// Segments of lines sorted into square buckets, for nearest-line queries.
#[derive(engine_shelf::Keep)]
struct Buckets {
    x0: f32,
    z0: f32,
    cell: f32,
    nx: usize,
    nz: usize,
    /// (line, segment) per bucket.
    items: Vec<Vec<(u16, u32)>>,
}

impl Buckets {
    fn new(bounds: [f32; 4], cell: f32) -> Buckets {
        let nx = ((bounds[2] - bounds[0]) / cell).ceil() as usize + 1;
        let nz = ((bounds[3] - bounds[1]) / cell).ceil() as usize + 1;
        Buckets {
            x0: bounds[0],
            z0: bounds[1],
            cell,
            nx,
            nz,
            items: vec![Vec::new(); nx * nz],
        }
    }

    fn cell_of(&self, x: f32, z: f32) -> (isize, isize) {
        (
            ((x - self.x0) / self.cell).floor() as isize,
            ((z - self.z0) / self.cell).floor() as isize,
        )
    }

    /// File each segment of `line` under every bucket within `reach` of it.
    fn add(&mut self, id: u16, line: &[P2], reach: f32) {
        for (s, w) in line.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let (i0, j0) = self.cell_of(a[0].min(b[0]) - reach, a[1].min(b[1]) - reach);
            let (i1, j1) = self.cell_of(a[0].max(b[0]) + reach, a[1].max(b[1]) + reach);
            for j in j0.max(0)..=j1.min(self.nz as isize - 1) {
                for i in i0.max(0)..=i1.min(self.nx as isize - 1) {
                    self.items[j as usize * self.nx + i as usize].push((id, s as u32));
                }
            }
        }
    }

    fn at(&self, x: f32, z: f32) -> &[(u16, u32)] {
        let (i, j) = self.cell_of(x, z);
        if i < 0 || j < 0 || i >= self.nx as isize || j >= self.nz as isize {
            return &[];
        }
        &self.items[j as usize * self.nx + i as usize]
    }
}

/// How far `p` lies past the nearer end of the segment `a` to `b`, along it.
fn past_end(p: P2, a: P2, b: P2) -> f32 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let long = along[0].hypot(along[1]).max(1e-6);
    let at = ((p[0] - a[0]) * along[0] + (p[1] - a[1]) * along[1]) / long;
    (-at).max(at - long).max(0.0)
}

/// [`flat::to_line`] with a square root for its length: the land asks it at every
/// point, and its last bit is part of how the land comes out.
fn seg(p: P2, a: P2, b: P2) -> (f32, f32) {
    let (vx, vz) = (b[0] - a[0], b[1] - a[1]);
    let t = flat::along_line(p, a, b);
    let (dx, dz) = (p[0] - a[0] - vx * t, p[1] - a[1] - vz * t);
    ((dx * dx + dz * dz).sqrt(), t)
}

/// A line with points no further apart than `step`.
fn densify(line: &[P2], step: f32) -> Vec<P2> {
    let mut out = vec![];
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let n = ((((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt() / step).ceil() as usize)
            .max(1);
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    if let Some(last) = line.last() {
        out.push(*last);
    }
    out
}

fn bbox(pts: &[P2], margin: f32) -> [f32; 4] {
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for p in pts {
        b = [
            b[0].min(p[0]),
            b[1].min(p[1]),
            b[2].max(p[0]),
            b[3].max(p[1]),
        ];
    }
    [b[0] - margin, b[1] - margin, b[2] + margin, b[3] + margin]
}

/// How far (x, z) lies from the line of something laid along one (a reef, a lagoon).
fn off_line(line: &[P2], x: f32, z: f32) -> f32 {
    line.windows(2).map(|w| seg([x, z], w[0], w[1]).0).fold(f32::MAX, f32::min)
}

/// The seed of one thing of the sea floor, by its kind and where it lies.
fn seed_at(seed: u64, kind: u64, [x, z]: P2) -> u64 {
    seed ^ kind ^ ((x as i64 as u64) << 20) ^ z as i64 as u64
}

fn in_box(b: &[f32; 4], x: f32, z: f32) -> bool {
    x >= b[0] && z >= b[1] && x <= b[2] && z <= b[3]
}

/// A road as the land sees it: its line, densified, and its graded height.
#[derive(engine_shelf::Keep)]
pub struct RoadLine {
    pub id: String,
    pub class: String,
    pub line: Vec<P2>,
    pub profile: Vec<f32>,
    pub width_m: f32,
    /// Fords on it: (point, river index).
    pub fords: Vec<P2>,
    /// Bridges on it: (point, river index).
    pub bridges: Vec<(P2, usize)>,
}

/// A lake as the land sees it, with its surface as baked.
#[derive(engine_shelf::Keep)]
pub struct LakeShape {
    pub id: String,
    pub outline: Vec<P2>,
    pub level: f32,
    pub depth_m: f32,
    island: Option<(P2, f32)>,
    bbox: [f32; 4],
}

/// Where water rises: a river's source.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub at: P2,
    pub level: f32,
    /// Cubic metres a second.
    pub flow: f32,
}

/// The nearest road to a point.
#[derive(Clone, Copy, Debug)]
pub struct RoadNear {
    pub road: usize,
    pub distance: f32,
    pub height: f32,
    pub width_m: f32,
    /// How far past the road's end the point lies, m (0 beside the road).
    pub past_end_m: f32,
}

/// An authored map set into the continent.
#[derive(engine_shelf::Keep)]
struct Patch {
    area: Arc<Area>,
    /// min x, min z, max x, max z in the continent's frame.
    bounds: [f32; 4],
}

impl Patch {
    fn placed(map: &WorldMap, area: Arc<Area>) -> Self {
        let at = map.maps.first().map_or([0.0, 0.0], |m| m.at);
        let b = area.map.bounds;
        Self {
            bounds: [b[0] + at[0], b[1] + at[1], b[2] + at[0], b[3] + at[1]],
            area,
        }
    }

    /// How far a point lies outside the patch (0 inside).
    fn outside(&self, x: f32, z: f32) -> f32 {
        let b = self.bounds;
        let dx = (b[0] - x).max(x - b[2]).max(0.0);
        let dz = (b[1] - z).max(z - b[3]).max(0.0);
        (dx * dx + dz * dz).sqrt()
    }
}

/// How far a region's coast character (`coast` recipe, map cliffs) reaches
/// past its outline, metres (weights exp(-d / this)).
const COAST_BLEND_M: f32 = 35.0;

/// The regional blend has a long tail. A neighbouring ragged coast's
/// sub-centimetre contribution must never switch on full-height reefs.
fn reef_weight(ragged_m: f32) -> f32 {
    smoothstep(0.01, 1.0, ragged_m)
}
/// Land at least this high above the sea meets it in a sheer cliff where its
/// region has one; half of it or lower, in the gentle shore.
const CLIFF_LAND_M: f32 = 24.0;
/// How far from a sea-cliff's face its fallen blocks lie, metres.
const CLIFF_FOOT_M: f32 = 14.0;
/// A shore narrower than this is a sea-cliff (gullies, buttresses, ledges).
const CLIFF_SHORE_M: f32 = 30.0;

/// The map `ground` of a place sunk under still water (Vane's Crossing).
pub const FLOODED: &str = "flooded";
/// How deep a sunken place's basin is dug below its pad (m).
const FLOOD_DIG_M: f32 = 1.3;
/// Where the water stands below the pad (m), at most; lower where the
/// land round it is lower.
const FLOOD_BELOW_PAD_M: f32 = 0.35;
/// How far the water stays below the lowest land round it (m).
const FLOOD_FREEBOARD_M: f32 = 0.15;
/// The basin's full depth out to this share of the footprint, rising to
/// the pad by the second.
const FLOOD_RIM: [f32; 2] = [0.62, 0.95];
/// The levee round a sunken place: at the pad's level out to the first
/// share of the footprint, fallen `FLOOD_LEVEE_FALL_M` by the second.
const FLOOD_LEVEE: [f32; 2] = [1.08, 1.45];
const FLOOD_LEVEE_FALL_M: f32 = 3.0;

/// A place sunk under still water: its pad dug into a basin with humps
/// and islands, and one flat water level in it.
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct Flood {
    pub at: [f32; 2],
    pub radius_m: f32,
    /// The level of the pad it was dug into.
    pub pad: f32,
    /// The water's level.
    pub level: f32,
    seed: u64,
}

impl Flood {
    /// The land at (x, z) given its height `h` with the pad: inside, the
    /// pad's level dug into the basin; round it, a low levee at the pad's
    /// level that falls away to the land, so the water stays in.
    pub fn shape(&self, x: f32, z: f32, h: f32) -> f32 {
        let d = flat::dist([x, z], self.at);
        let r = self.radius_m;
        if d > r * FLOOD_LEVEE[1] {
            return h;
        }
        let flat = 1.0 - smoothstep(r * FLOOD_RIM[1], r * FLOOD_LEVEE[0], d);
        let h = h + (self.pad - self.dig(x, z) - h) * flat;
        let levee = self.pad - 0.05 - FLOOD_LEVEE_FALL_M * smoothstep(r * FLOOD_LEVEE[0], r * FLOOD_LEVEE[1], d);
        if d < r * FLOOD_RIM[1] {
            h
        } else {
            h.max(levee)
        }
    }

    /// How deep the basin is dug at (x, z) (m): full in the middle, none
    /// past the rim, shallower on humps (a few break the surface as
    /// islands of mud and reed).
    pub fn dig(&self, x: f32, z: f32) -> f32 {
        let d = flat::dist([x, z], self.at);
        let r = self.radius_m;
        if d >= r * FLOOD_RIM[1] {
            return 0.0;
        }
        let edge = 1.0 - smoothstep(r * FLOOD_RIM[0], r * FLOOD_RIM[1], d);
        let hump = 0.5 + 0.5 * fbm2(self.seed, x / 11.0, z / 11.0, 3);
        let rise = smoothstep(0.56, 0.7, hump);
        FLOOD_DIG_M * edge * (1.0 - 0.85 * rise)
    }
}

/// The land of a whole continent.
#[derive(engine_shelf::Keep)]
pub struct Continent {
    circle: crate::embassies::Foundations,
    /// Where stars have come down ([`Self::craters`]).
    craters: solvane_base::crater::Craters,
    /// How low the sea is just now ([`Self::tide`]).
    tide: solvane_base::tide::Tide,
    /// The volcanoes ([`Self::raise_volcanoes`]).
    volcanoes: Vec<volcano::Volcano>,
    /// The great coral reefs ([`Self::raise_reefs`]).
    reefs: Vec<coral::Reef>,
    /// The forests of giant kelp ([`Self::plant_forests`]).
    forests: Vec<kelp::Forest>,
    /// The lagoons with coral islands ([`Self::fill_lagoons`]).
    lagoons: Vec<lagoon::Lagoon>,
    /// The valleys behind a gate of rock ([`Self::raise_arches`]).
    arches: Vec<arch::Arch>,
    /// The wide valleys that whales pass over ([`Self::raise_valleys`]).
    valleys: Vec<valley::Valley>,
    /// Lava in built channels ([`Self::lay_lava_runs`]).
    lava_runs: Vec<lava_run::Run>,
    cloister: Option<veyn::Cloister>,
    estate: Option<thornwall::Estate>,
    pub holds: Vec<holds::Hold>,
    pub groves: Vec<canopy::Grove>,
    pub map: WorldMap,
    patch: Option<Patch>,
    grid: Grid,
    /// Blended base height and relief, how wide the land falls to the sea
    /// (metres: the map's `shore_m`, `cliff_shore_m` where a region has
    /// cliffs, or its recipe's `coast.shore_m`), and the signed distance to
    /// the coast (positive on land).
    base: Vec<f32>,
    relief: Vec<f32>,
    shore: Vec<f32>,
    /// How far a region's coastline wanders off the map's line into
    /// headlands and bays, metres, with sea stacks off it (its recipe's
    /// `coast.ragged_m`, blended; 0 keeps the map's line).
    ragged: Vec<f32>,
    coast: Vec<f32>,
    /// The three heaviest regions per cell: (region, weight 0..255).
    top: Vec<[(u8, u8); 3]>,
    ridges: Vec<(Vec<P2>, f32, f32, [f32; 4])>,
    pub lakes: Vec<LakeShape>,
    pub rivers: Vec<RiverLine>,
    pub roads: Vec<RoadLine>,
    /// The road bridges, found from the land (see [`crate::bridges`]): each
    /// rests on its road at both ends by construction.
    pub bridges: Vec<Bridge>,
    /// Places sunk under still water (map `ground` `flooded`): see
    /// [`Flood`].
    pub floods: Vec<Flood>,
    /// The middles of the rivers' valleys, of their water, and the brooks.
    valley_index: Buckets,
    river_index: Buckets,
    brook_index: Buckets,
    road_index: Buckets,
    /// How high each of the map's `flats` lies at the ends of its line.
    flats: Vec<[f32; 2]>,
    /// The pads under settlements and camps ([`Pad`]), once the rivers are cut.
    pads: Vec<Pad>,
    /// Dungeons carved into the land (`data/dungeons`): their sites shape
    /// the ground after the roads (gorges, yards).
    pub dungeons: Vec<Arc<Warren>>,
    /// Data-driven micro-recipe pockets and wayfinding (`pockets.json`).
    pub pockets: Option<Arc<PocketPlan>>,
    /// Compiled open-land habitat pockets and camp pads (`pocket_kinds.json`).
    pub habitat_pockets: Option<Arc<HabitatPocketPlan>>,
    /// The holes people dug to catch somebody (`life::traps`).
    pub pits: crate::pits::Pits,
    /// The regions' recipes (W2) and their landforms.
    pub recipes: RegionRecipes,
    /// The regions with a landform: where it may rise.
    mesas: Vec<MesaField>,
    /// The regions' districts of fault blocks ([`District`]).
    pub districts: Vec<District>,
    /// Where each district has rock over the land ([`Continent::rock_peak`]).
    rock_peaks: Vec<RockPeaks>,
    /// Which cells of the regions' field grids are fields ([`crate::farmland`]).
    pub(crate) farm_cells: crate::farmland::FarmCells,
    /// The regions' own relief (recipe `relief`): a coarse grid and, per
    /// region with one, its spec and weight there (faded round lakes).
    relief_grid: Grid,
    /// Where rugged rock may break through, on the relief grid, 0..1 (0
    /// at places and placed things and round them: [`rock_room`]).
    rock_room: Vec<f32>,
    relief_fields: Vec<(usize, recipes::ReliefSpec, Vec<f32>)>,
}

/// A [`Continent`] for the disk ([`engine_shelf`]): all but its landforms.
#[derive(engine_shelf::Keep)]
pub struct KeptContinent(Arc<Continent>);

impl From<Arc<Continent>> for KeptContinent {
    fn from(land: Arc<Continent>) -> Self {
        KeptContinent(land)
    }
}

impl KeptContinent {
    /// The continent as it was, with the landform `make` builds for each
    /// recipe that has mesas or mini mesas.
    pub fn raise(mut self, make: impl Fn(&recipes::MesaSpec) -> Arc<dyn recipes::Landform>) -> Arc<Continent> {
        if !self.0.recipes.stands() {
            let land = Arc::get_mut(&mut self.0).expect("read back, and not yet given to anyone");
            land.recipes.raise(make);
        }
        self.0
    }
}

/// Where one region's landform may rise: a raster of the bias added to its
/// mass (strongly negative outside the region and round roads, rivers,
/// lakes, places and the coast), over the region's box.
#[derive(engine_shelf::Keep)]
struct MesaField {
    region: usize,
    /// The region's mini mesas ([`recipes::RegionRecipe::mini_mesas`]),
    /// not its mesas.
    mini: bool,
    /// Width of its cliffs, metres ([`recipes::MesaSpec::cliff_m`]).
    cliff_m: f32,
    bbox: [f32; 4],
    bias: Vec<f32>,
    /// Where roads leave the region's towns, and how far round them the
    /// cliffs lie back ([`recipes::MesaSpec::gate_ease_m`]).
    gates: Vec<P2>,
    ease_m: f32,
    /// The eased rise round each gate.
    eased: Vec<EaseRaster>,
    /// Mini mesas: the buttes kept whole (they rise unbiased there; `bias`
    /// is then dropped).
    buttes: Option<Buttes>,
    /// Rise of the first tier, metres.
    height_m: f32,
}

/// A mini mesa field's kept buttes, on the grid cells over its box: which
/// butte stands on each cell (1-based, 0 none), and the level each one's
/// ground is taken at (the smoothed land under its top), so its top lies
/// level on a gentle hill instead of tilting with it.
#[derive(engine_shelf::Keep)]
struct Buttes {
    i0: usize,
    j0: usize,
    nx: usize,
    nz: usize,
    id: Vec<u32>,
    level: Vec<f32>,
}

impl Buttes {
    /// The butte on the grid cell nearest a point, if any (0-based).
    fn at(&self, g: &Grid, x: f32, z: f32) -> Option<usize> {
        let i = ((x - g.x0) / g.cell).round() - self.i0 as f32;
        let j = ((z - g.z0) / g.cell).round() - self.j0 as f32;
        if i < 0.0 || j < 0.0 || i as usize >= self.nx || j as usize >= self.nz {
            return None;
        }
        let id = self.id[j as usize * self.nx + i as usize];
        (id > 0).then(|| id as usize - 1)
    }
}

/// Land heights on a coarse lattice (smoothed, under a mini mesa field);
/// NaN where none was needed.
struct BaseLattice {
    x0: f32,
    z0: f32,
    step: f32,
    nx: usize,
    nz: usize,
    h: Vec<f32>,
}

impl BaseLattice {
    /// Bilinear; `None` off the lattice or with no node near.
    fn sample(&self, x: f32, z: f32) -> Option<f32> {
        let (u, v) = ((x - self.x0) / self.step, (z - self.z0) / self.step);
        if u < 0.0 || v < 0.0 {
            return None;
        }
        let (i, j) = (u as usize, v as usize);
        if i + 1 >= self.nx || j + 1 >= self.nz {
            return None;
        }
        let (fu, fv) = (u - i as f32, v - j as f32);
        // Over the corners it has (a butte near a missing node keeps a
        // level top rather than a seam).
        let (mut sum, mut wsum) = (0.0, 0.0);
        for (di, dj, w) in [
            (0, 0, (1.0 - fu) * (1.0 - fv)),
            (1, 0, fu * (1.0 - fv)),
            (0, 1, (1.0 - fu) * fv),
            (1, 1, fu * fv),
        ] {
            let h = self.h[(j + dj) * self.nx + i + di];
            if h.is_finite() {
                sum += h * w;
                wsum += w;
            }
        }
        (wsum > 1e-3).then(|| sum / wsum)
    }
}

/// A landform's rise eased round a gate, on a square raster.
#[derive(engine_shelf::Keep)]
struct EaseRaster {
    x0: f32,
    z0: f32,
    n: usize,
    rise: Vec<f32>,
}

impl EaseRaster {
    const CELL_M: f32 = 4.0;

    /// Bilinear; `None` off the raster.
    fn sample(&self, x: f32, z: f32) -> Option<f32> {
        let u = (x - self.x0) / Self::CELL_M;
        let v = (z - self.z0) / Self::CELL_M;
        let last = (self.n - 1) as f32;
        if !(0.0..last).contains(&u) || !(0.0..last).contains(&v) {
            return None;
        }
        let (i, j) = (u as usize, v as usize);
        let (fu, fv) = (u - i as f32, v - j as f32);
        let at = |i: usize, j: usize| self.rise[j * self.n + i];
        let a = at(i, j) + (at(i + 1, j) - at(i, j)) * fu;
        let b = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * fu;
        Some(a + (b - a) * fv)
    }
}

/// Lower an `n` x `n` raster until no step to a neighbour rises more than
/// `step` per cell (a diagonal by its length): the highest such field under
/// it (two chamfer passes each way).
fn lower_to_slope(v: &mut [f32], n: usize, step: f32) {
    let diag = step * std::f32::consts::SQRT_2;
    for _ in 0..2 {
        for j in 0..n {
            for i in 0..n {
                let k = j * n + i;
                let mut m = v[k];
                if i > 0 {
                    m = m.min(v[k - 1] + step);
                }
                if j > 0 {
                    m = m.min(v[k - n] + step);
                    if i > 0 {
                        m = m.min(v[k - n - 1] + diag);
                    }
                    if i + 1 < n {
                        m = m.min(v[k - n + 1] + diag);
                    }
                }
                v[k] = m;
            }
        }
        for j in (0..n).rev() {
            for i in (0..n).rev() {
                let k = j * n + i;
                let mut m = v[k];
                if i + 1 < n {
                    m = m.min(v[k + 1] + step);
                }
                if j + 1 < n {
                    m = m.min(v[k + n] + step);
                    if i + 1 < n {
                        m = m.min(v[k + n + 1] + diag);
                    }
                    if i > 0 {
                        m = m.min(v[k + n - 1] + diag);
                    }
                }
                v[k] = m;
            }
        }
    }
}

/// The level ground under a settlement or a camp ([`Continent::bake_pads`]).
#[derive(engine_shelf::Keep)]
struct Pad {
    at: P2,
    radius_m: f32,
    level: f32,
}

/// The river and the road by a point: several layers of the land ask for
/// them, so a height finds them once.
struct Beside {
    waters: rivers::Waters,
    road: Option<RoadNear>,
}

impl MesaField {
    /// What to add to land `h` with this field's `rise` on it so a mini
    /// mesa's tiers lie level at its butte's ground level plus their rise
    /// (blended in up the cliff, so the face stays whole; on a slope the
    /// uphill face is lower, never under a third of its rise). 0 for mesas.
    fn level(&self, g: &Grid, x: f32, z: f32, h: f32, rise: f32) -> f32 {
        if rise <= 0.0 {
            return 0.0;
        }
        let Some(b) = &self.buttes else {
            return 0.0;
        };
        let Some(base) = b.at(g, x, z).map(|i| b.level[i]).filter(|l| l.is_finite()) else {
            return 0.0;
        };
        let w = smoothstep(0.0, self.height_m.max(0.1), rise);
        let level = h + rise + w * (base - h);
        level.max(h + rise * 0.3) - (h + rise)
    }

    /// 1 within 60% of `ease_m` of a gate, fading to 0 at `ease_m`.
    fn ease(&self, x: f32, z: f32) -> f32 {
        self.gates
            .iter()
            .map(|g| 1.0 - smoothstep(self.ease_m * 0.6, self.ease_m, (g[0] - x).hypot(g[1] - z)))
            .fold(0.0, f32::max)
    }
}

/// The beds of a slope cut back beside a gate: a low ledge every this many
/// metres of height.
const EASE_BED_M: f32 = 6.0;

/// A bias that clears any point of a landform.
const CLEAR_BIAS: f32 = -1.5;

/// A wall's bare rock reaches this far back from its lip onto the flat
/// ground above, metres, and this far out from its foot.
const LIP_REACH_M: f32 = 6.0;
const FOOT_REACH_M: f32 = 2.5;

/// How much of flat rock away from walls is bare: nearly none, and in
/// patches up to the second.
const FLAT_BARE: [f32; 2] = [0.06, 0.7];

/// Shares of blending rocks (layer, weight), drawn towards the heaviest and
/// one in all: the blocks that clad a wall are all of its rock
/// (`rock_region`), so a wall painted half in the neighbour's showed white
/// patches between black blocks. Two regions still pass into each other,
/// over a tenth of the way.
fn mostly_one(rocks: &[(usize, f32)]) -> impl Iterator<Item = (usize, f32)> + '_ {
    let pull = |share: f32| share.powi(7);
    let total: f32 = rocks.iter().map(|c| c.1).sum();
    let pulled: f32 = rocks.iter().map(|c| pull(c.1 / total)).sum();
    rocks.iter().map(move |&(layer, share)| (layer, pull(share / total) / pulled))
}

/// Of all regions that reach a point, keep the three that weigh the most
/// there, the heaviest first.
fn keep_heaviest(top: &mut [(u8, u8); 3], weights: &mut [f32; 3], region: u8, w: f32) {
    if let Some(s) = weights.iter().position(|&v| w > v) {
        weights[s..].rotate_right(1);
        top[s..].rotate_right(1);
        weights[s] = w;
        top[s] = (region, 0);
    }
}

impl Continent {
    /// Bake the continent from its map at `cell_m` (8 m in the game, coarser
    /// in fast tests), with the authored map at the origin (the Suncoast
    /// patch) set in unchanged.
    pub fn new(map: WorldMap, patch: Option<Arc<Area>>, cell_m: f32) -> Continent {
        let n = map.regions.len();
        Continent::with_recipes(map, patch, cell_m, RegionRecipes::flat(vec![None; n]))
    }

    /// [`Self::new`] with the regions' recipes (W2): their ground sets and
    /// their landforms (mesas), which rise in the first layer.
    pub fn with_recipes(
        map: WorldMap,
        patch: Option<Arc<Area>>,
        cell_m: f32,
        recipes: RegionRecipes,
    ) -> Continent {
        let grid = Grid::new(map.bounds, cell_m);
        let n = grid.len();
        let blend = map.land.blend_m;
        let (mut sum_w, mut base, mut relief, mut shore) = (
            vec![0.0f32; n],
            vec![0.0f32; n],
            vec![0.0f32; n],
            vec![0.0f32; n],
        );
        let mut top = vec![[(0u8, 0u8); 3]; n];
        let mut topw = vec![[0.0f32; 3]; n];
        let shaped = |ri: usize| recipes.shaped(ri);
        let mut ragged = vec![0.0f32; n];
        // A coast's own character (sheer cliffs, a ragged line) stays inside
        // its region: it blends over ~100 m, not the land's few hundred, so
        // a neighbour's sea-cliffs never leak along another region's shore.
        let mut coast_w = vec![0.0f32; n];
        let mut own: Vec<(usize, Vec<f32>)> = vec![];
        for (ri, r) in map.regions.iter().enumerate() {
            let coast = recipes.recipes.get(ri).and_then(Option::as_ref)
                .and_then(|recipe| recipe.coast.as_ref());
            let default_shore = if r.cliffs { map.land.cliff_shore_m } else { map.land.shore_m };
            let width = coast.map_or(default_shore, |c| c.shore_m);
            let variation = coast.map_or(0.0, |c| c.ragged_m);
            // Shaped regions consume even the tiny tails when normalising
            // their masks. All other regions have an exact cutoff.
            const MIN_WEIGHT: f32 = 1e-4;
            let mut weights = shaped(ri).then(|| vec![0.0; n]);
            let reach = if weights.is_some() { f32::INFINITY } else { -blend * MIN_WEIGHT.ln() };
            for (k, distance) in grid.region_distances(&r.outline, reach) {
                let w = (-distance / blend).exp();
                if let Some(values) = &mut weights {
                    values[k] = w;
                }
                if w < MIN_WEIGHT {
                    continue;
                }
                sum_w[k] += w;
                base[k] += w * r.base_m;
                relief[k] += w * r.relief_m;
                let wc = (-distance / COAST_BLEND_M).exp();
                shore[k] += wc * width;
                ragged[k] += wc * variation;
                coast_w[k] += wc;
                keep_heaviest(&mut top[k], &mut topw[k], ri as u8, w);
            }
            if let Some(values) = weights {
                own.push((ri, values));
            }
        }
        for k in 0..n {
            let s = sum_w[k].max(1e-6);
            base[k] /= s;
            relief[k] /= s;
            let c = coast_w[k].max(1e-6);
            shore[k] /= c;
            ragged[k] /= c;
            let tsum: f32 = topw[k].iter().sum::<f32>().max(1e-6);
            for m in 0..3 {
                top[k][m].1 = (topw[k][m] / tsum * 255.0).round() as u8;
            }
        }
        for (_, w) in own.iter_mut() {
            for k in 0..n {
                w[k] /= sum_w[k].max(1e-6);
            }
        }
        // Measure the coast on the same lattice as the region weights.
        let origin = [grid.x0, grid.z0];
        let size = [grid.nx, grid.nz];
        let land = map.land_mask(origin, grid.cell, size);
        let coast = grid.shore_distance(&land);
        let patch = patch.map(|area| Patch::placed(&map, area));
        let (map, ridges) = lay_winding_roads(map, &grid, &base, &relief, patch.as_ref(), &recipes);
        let mesas = own
            .iter()
            .filter_map(|(ri, w)| {
                recipes.landforms.get(*ri)?.as_ref()?;
                let spec = recipes.recipes.get(*ri)?.as_ref()?.mesas.clone()?;
                Some(mesa_field(&map, &grid, &coast, *ri, w, &spec, false))
            })
            .collect();
        let (relief_grid, relief_fields) = relief_fields(&map, &recipes);
        let mut c = Continent {
            rock_room: rock_room(&map, &recipes, &relief_grid),
            recipes,
            mesas,
            districts: vec![],
            rock_peaks: vec![],
            relief_grid,
            relief_fields,
            farm_cells: Default::default(),
            valley_index: Buckets::new(map.bounds, 128.0),
            river_index: Buckets::new(map.bounds, 128.0),
            brook_index: Buckets::new(map.bounds, 48.0),
            road_index: Buckets::new(map.bounds, 128.0),
            dungeons: vec![],
            pockets: None,
            habitat_pockets: None,
            pits: Default::default(),
            volcanoes: vec![],
            reefs: vec![],
            forests: vec![],
            lagoons: vec![],
            arches: vec![],
            valleys: vec![],
            lava_runs: vec![],
            cloister: None,
            estate: None,
            circle: Default::default(),
            craters: Default::default(),
            tide: Default::default(),
            holds: Vec::new(),
            groves: Vec::new(),
            map,
            patch,
            grid,
            base,
            relief,
            shore,
            ragged,
            coast,
            top,
            ridges,
            lakes: vec![],
            rivers: vec![],
            roads: vec![],
            bridges: vec![],
            floods: vec![],
            flats: vec![],
            pads: vec![],
        };
        c.finish_landforms(&own);
        c.bake_waters_and_ways();
        c.survey_sites();
        c
    }

    /// What is cut into the finished landforms, each step on the ground the
    /// one before it left.
    fn bake_waters_and_ways(&mut self) {
        self.bake_lakes();
        self.bake_rivers();
        self.flats = self.bake_flats();
        self.pads = self.bake_pads();
        self.bake_roads();
        self.bake_brooks();
        self.floods = self.bake_floods();
    }

    /// These foundations depend on the finished road and flood heights.
    fn survey_sites(&mut self) {
        self.lay_lava_runs();
        self.cloister = veyn::Cloister::survey(self);
        self.estate = thornwall::Estate::survey(self);
        self.groves = canopy::Grove::survey(self);
        self.holds = holds::Hold::survey(self);
        self.circle = crate::embassies::Foundations::survey(self);
        // The beds that jut are held by the land as it is now, with the
        // coast, the rivers and the roads cut into it.
        let laid: Vec<_> = self
            .districts
            .iter()
            .map(|d| d.juts_on(&|x, z| self.height(x, z) - d.sample(x, z).rise))
            .collect();
        for (d, juts) in self.districts.iter_mut().zip(laid) {
            d.set_juts(juts);
        }
        // And a passage's roof by the land beside it.
        let loose: Vec<_> = self
            .districts
            .iter()
            .map(|d| d.loose_roofs_on(&|x, z| self.height(x, z) - d.sample(x, z).rise))
            .collect();
        for (d, loose) in self.districts.iter_mut().zip(loose) {
            d.set_loose_roofs(loose);
        }
        self.rock_peaks = self
            .districts
            .iter()
            .map(|d| RockPeaks::survey(d, &|x, z| self.height(x, z)))
            .collect();
    }

    // ------------------------------------------------------------ layers

    /// Layer 1: the regions' blended shape and the ridges.
    fn shape(&self, x: f32, z: f32) -> f32 {
        let broad = self.broad(x, z);
        let mut h = broad.0;
        let mut lay = None;
        for (ri, spec, w) in &self.relief_fields {
            let k = self.relief_grid.sample(w, x, z);
            if k > 1e-3 {
                let lay = spec
                    .rugged
                    .as_ref()
                    .map(|_| *lay.get_or_insert_with(|| self.lay(x, z, broad)));
                h = relieve(self.map.seed, *ri, spec, k, h, x, z, lay);
            }
        }
        h += self.figures().iter().map(|f| f.rise(x, z)).sum::<f32>();
        for f in &self.mesas {
            if in_box(&f.bbox, x, z) {
                let rise = self.landform(f, x, z).rise;
                h += rise + f.level(&self.grid, x, z, h, rise);
            }
        }
        // Beside a town's gate the slopes a walker takes up are rock, not
        // sand: the beds stand out as low ledges (soft steps every bed,
        // still walked up) with lumps between.
        let e = self.gate_ease(x, z);
        if e > 0.0 {
            let phase = std::f32::consts::TAU * h / EASE_BED_M;
            let ledges = -0.6 * phase.sin() * EASE_BED_M / std::f32::consts::TAU;
            let lumps = 0.6 * fbm2(self.map.seed ^ 0x6A7E, x / 20.0, z / 20.0, 2);
            h += e * (ledges + lumps);
        }
        if let Some(p) = &self.patch {
            let out = p.outside(x, z);
            if out < PATCH_EASE_M {
                let w = smoothstep(0.0, PATCH_EASE_M, out);
                h = p.area.height(x, z) + (h - p.area.height(x, z)) * w;
            }
        }
        // A district's blocks stand on the land as it now is, at their full
        // height: they keep off the patch themselves. (Eased into the patch
        // with the land, a block stood lower than the rock that hangs from
        // it, which is measured from its foot: beds and tunnel roofs then
        // stood over their own walls, in the air. Arnd, 2026-12-18.)
        for d in &self.districts {
            if in_box(&d.bbox, x, z) {
                h += d.sample(x, z).rise;
            }
        }
        h
    }

    /// The map's broad heights and its ridges at a point, before any
    /// region's relief, and how near a ridge's crest it lies (0..1).
    fn broad(&self, x: f32, z: f32) -> (f32, f32) {
        let m = &self.map;
        broad_at(&m.land, m.seed, &self.grid, &self.base, &self.relief, &self.ridges, x, z)
    }

    /// The broad land's slope at a point (over a few metres), for where
    /// rock breaks through it ([`rugged`]).
    fn lay(&self, x: f32, z: f32, (h, crest): (f32, f32)) -> rugged::Lay {
        const E: f32 = 3.0;
        let gx = self.broad(x + E, z).0 - h;
        let gz = self.broad(x, z + E).0 - h;
        rugged::Lay {
            slope: gx.hypot(gz) / E,
            crest,
            calm: self.relief_grid.sample(&self.rock_room, x, z),
        }
    }

    /// How much of the land at a point is broken rock (recipe
    /// `relief.rugged`), 0..1, and that region's rugged recipe: where
    /// ledges stand out of the hillsides and slabs jut from them.
    pub fn bedrock_at(&self, x: f32, z: f32) -> Option<(f32, &recipes::RuggedSpec)> {
        let mut best: Option<(f32, &recipes::RuggedSpec)> = None;
        let mut lay = None;
        for (ri, spec, w) in &self.relief_fields {
            let Some(r) = &spec.rugged else { continue };
            let k = self.relief_grid.sample(w, x, z);
            if k <= 1e-3 {
                continue;
            }
            let lay = *lay.get_or_insert_with(|| self.lay(x, z, self.broad(x, z)));
            let v = k * rugged::rockiness(relief_seed(self.map.seed, *ri), r, x, z, lay);
            if best.is_none_or(|(b, _)| v > b) {
                best = Some((v, r));
            }
        }
        best.filter(|(v, _)| *v > 0.0)
    }

    /// 0 on a settlement's ground, 1 well away from it. A town is planned on
    /// the height of its land (which house stands where, its quays, the way
    /// down to its cellars): nothing that only dresses a shore may move it.
    fn off_towns(&self, x: f32, z: f32) -> f32 {
        self.map
            .places
            .iter()
            .filter(|p| p.kind == "settlement")
            .map(|p| {
                let edge = p.footprint_m.unwrap_or(0.0) + 40.0;
                smoothstep(edge, edge + 100.0, (p.at[0] - x).hypot(p.at[1] - z))
            })
            .fold(1.0, f32::min)
    }

    /// What the waves make of a beach, metres up or down: horns and hollows
    /// along the waterline, and a broken bar of sand some way out that the
    /// first line of surf stands on. No beach is a ruled plane.
    fn strand_relief(&self, x: f32, z: f32, dc: f32) -> f32 {
        let near = smoothstep(-70.0, -45.0, dc) * (1.0 - smoothstep(6.0, 26.0, dc));
        let near = if near > 0.0 { near * self.off_towns(x, z) } else { 0.0 };
        if near <= 0.0 {
            return 0.0;
        }
        let s = self.map.seed ^ 0x57A2D;
        let bays = fbm2(s, x / 37.0, z / 37.0, 2);
        let horns = fbm2(s ^ 0x3, x / 11.0, z / 11.0, 2) * smoothstep(-16.0, -6.0, dc);
        let off = (dc + 30.0 + 9.0 * bays) / 6.0;
        let broken = smoothstep(-0.25, 0.25, fbm2(s ^ 0x5, x / 53.0, z / 53.0, 2));
        near * (0.32 * bays + 0.14 * horns + 0.45 * broken * (-off * off).exp())
    }

    /// How high a rock of a ragged coast stands over the sea's bed, metres:
    /// flat faces meeting at joints, stepped by its beds, 0 off the rocks.
    /// (Of smooth noise the rocks lay in the surf like whales.)
    fn reef(&self, x: f32, z: f32, dc: f32) -> f32 {
        const LEDGE_M: f32 = 0.55;
        /// The bearing of the joints, as cosine and sine.
        const STRIKE: [f32; 2] = [0.848, 0.53];
        if !(-30.0..0.0).contains(&dc) {
            return 0.0;
        }
        let ragged = reef_weight(self.grid.sample(&self.ragged, x, z));
        if ragged <= 0.0 {
            return 0.0;
        }
        let seed = self.map.seed ^ 0x5EEF;
        let stands = 3.2 * smoothstep(-30.0, -12.0, dc) * ragged / LEDGE_M;
        let rise = |n: f32| (n - 0.05).max(0.0) * stands;
        let (u, v) = (x * STRIKE[0] + z * STRIKE[1], z * STRIKE[0] - x * STRIKE[1]);
        let faces = 0.95 * bedrock::plane(seed, u / 8.0, v / 11.0)
            + 0.35 * bedrock::plane(seed ^ 0x1D, u / 3.4, v / 4.6);
        let broken = rise(faces);
        let ledges = broken.floor() + smoothstep(0.7, 1.0, broken.fract());
        let open = self.off_towns(x, z);
        if open >= 1.0 {
            return LEDGE_M * ledges;
        }
        let round = rise(fbm2(seed, x / 9.0, z / 9.0, 2));
        LEDGE_M * (round + (ledges - round) * open)
    }

    /// Whether a rock of the reef stands here: nothing grows on it.
    pub fn on_reef(&self, x: f32, z: f32) -> bool {
        self.reef(x, z, self.coast_distance(x, z)) > 0.1
    }

    /// Layer 2: the coast.
    fn shored(&self, x: f32, z: f32) -> f32 {
        let dc = self.coast_distance(x, z);
        let h = self.coast_profile(x, z, dc) + self.strand_relief(x, z, dc);
        self.volcanoes.iter().fold(h, |h, v| v.raise(h, x, z))
    }

    fn coast_profile(&self, x: f32, z: f32, dc: f32) -> f32 {
        let g = &self.grid;
        let beach = 0.6;
        if dc < 0.0 {
            let mut floor = (beach + dc * 0.08).max(-35.0);
            // Ragged coasts: a broken rock shelf at the cliff foot, reefs that
            // break the surface, so the surf foams round them.
            floor += self.reef(x, z, dc);
            let floor = self.forests_raise(self.reefs_raise(floor, x, z), x, z);
            let floor = self.arches_raise(self.lagoons_raise(floor, x, z), x, z);
            return self.valleys_raise(floor, x, z);
        }
        let shore = g.sample(&self.shore, x, z).max(1.0);
        let h = self.shape(x, z);
        // A cliff is raised land falling to the sea: where the land stands
        // low, it reaches the water over the map's gentle shore instead, so
        // no low block of land stands on the beach with sheer sides.
        let shore = if shore < self.map.land.shore_m {
            let high = smoothstep(CLIFF_LAND_M * 0.5, CLIFF_LAND_M, h);
            self.map.land.shore_m + (shore - self.map.land.shore_m) * high
        } else {
            shore
        };
        let (dc, s) = if shore < CLIFF_SHORE_M {
            // A sea-cliff: gullies cut back into the land between buttresses
            // (only ever inland, so no rock stands loose in the sea), and a
            // ledge partway up, at a height that wanders along the coast.
            let sd = self.map.seed ^ 0x6A11;
            let g = fbm2(sd, x / 26.0, z / 26.0, 3) * 0.5 + 0.5;
            let gully = smoothstep(0.55, 0.8, g) * (shore * 1.6 + 6.0);
            // Seen from afar: big coves bitten into the land every few
            // hundred metres, and stretches where the cliff gives way to a
            // steep green slope, so the coast is no single even wall.
            let c = fbm2(sd ^ 11, x / 160.0, z / 160.0, 2) * 0.5 + 0.5;
            let cove = smoothstep(0.6, 0.85, c) * 90.0;
            // Green slopes: the face lies back far enough (under ~40 degrees
            // at its steepest) that grass holds and no rock paint takes it.
            let sl = fbm2(sd ^ 13, x / 200.0, z / 200.0, 2) * 0.5 + 0.5;
            let shore = shore * (1.0 + 14.0 * smoothstep(0.55, 0.78, sl));
            let dc = dc - gully - cove;
            let f = 0.3 + 0.35 * (fbm2(sd ^ 3, x / 70.0, z / 70.0, 2) * 0.5 + 0.5);
            let bench = 0.12 + 0.12 * (fbm2(sd ^ 7, x / 33.0, z / 33.0, 2) * 0.5 + 0.5);
            let lower = smoothstep(0.0, shore * f, dc) * f;
            let upper = smoothstep(shore * (f + bench), shore * (1.0 + bench), dc) * (1.0 - f);
            // The cliff's height rises and falls along the coast: where it
            // is low, the land climbs on inland over a long green brow, so
            // the line of the top is no ruler edge seen from the sea.
            let k = fbm2(sd ^ 17, x / 260.0, z / 260.0, 2) * 0.5 + 0.5;
            let k = 0.3 + 0.7 * smoothstep(0.3, 0.7, k);
            let k = k + (1.0 - k) * smoothstep(40.0, 280.0, dc);
            let low = beach + dc.max(0.0) * 0.02;
            let h = low + (h - low) * k;
            return low + (h - low) * (lower + upper);
        } else {
            (dc, smoothstep(0.0, shore, dc))
        };
        let low = beach + dc.max(0.0) * 0.02;
        low + (h - low) * s
    }

    /// Layer 3: river valleys (not the channels).
    fn valleyed(&self, x: f32, z: f32) -> f32 {
        let mut h = self.shored(x, z);
        if let Some(r) = self.valley_at(x, z) {
            if !r.in_lake {
                let river = &self.rivers[r.river];
                let ch = river.width_m * 0.5;
                let bank = ch + BANK_M;
                let hw = (river.valley_m * 0.5).max(bank + 1.0);
                let floor = r.valley_level() + BANK_RISE;
                if r.distance < hw {
                    let target = floor + (h - floor) * smoothstep(bank, hw, r.distance);
                    h = h.min(target);
                }
                // Banks hold the water where the land lies low.
                if r.distance < bank + 4.0 {
                    let levee = r.valley_level()
                        + 0.4 * (1.0 - smoothstep(bank, bank + 4.0, r.distance)).max(0.5);
                    h = h.max(levee);
                }
            }
        }
        h
    }

    /// Layer 4: lakes, after the valleys, so no valley cuts through a lake's lip.
    fn laked(&self, x: f32, z: f32) -> f32 {
        let mut h = self.valleyed(x, z);
        for l in &self.lakes {
            h = l.shape(h, x, z);
        }
        self.flattened(x, z, h)
    }

    /// The map's level strips ([`crate::world::Flat`]), with a ragged edge
    /// and a seventh of the land's own rise and fall left in them. One with
    /// levels of its own cuts through whatever stood there, a sea cliff too:
    /// it keeps none of that, only the small unevenness of trodden ground.
    /// Where several meet, the land goes from one into the other: the nearer
    /// line has more say.
    fn flattened(&self, x: f32, z: f32, h: f32) -> f32 {
        // `flats` holds the levels, empty while they are worked out.
        let (mut most, mut sum, mut level) = (0.0f32, 0.0f32, 0.0f32);
        for (f, &[from, to]) in self.map.flats.iter().zip(&self.flats) {
            let d = polyline_distance(&f.line, [x, z], false);
            if d > f.half_m + f.fade_m * 1.3 {
                continue;
            }
            let edge = d + f.fade_m * 0.3 * fbm2(self.map.seed ^ 0xF1A7, x / 34.0, z / 34.0, 3);
            let share = 1.0 - smoothstep(f.half_m, f.half_m + f.fade_m, edge);
            let say = share * share / (d + 8.0);
            sum += say;
            if f.levels_m.is_none() {
                most = most.max(0.86 * share);
                level += say * from;
                continue;
            }
            let along = flat::along_line([x, z], f.line[0], f.line[1]);
            let uneven = 0.9 * fbm2(self.map.seed ^ 0x57A2, x / 21.0, z / 21.0, 3);
            most = most.max(share);
            level += say * (from + (to - from) * along + uneven);
        }
        if sum > 0.0 {
            h + (level / sum - h) * most
        } else {
            h
        }
    }

    fn bake_flats(&self) -> Vec<[f32; 2]> {
        let mean = |f: &crate::world::Flat| {
            let [a, b] = f.line;
            let along = |k: i32| k as f32 / 12.0;
            let at = |t: f32| self.laked(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
            (0..=12).map(|k| at(along(k))).sum::<f32>() / 13.0
        };
        self.map.flats.iter().map(|f| f.levels_m.unwrap_or_else(|| [mean(f); 2])).collect()
    }

    /// Layer 5: pads under settlements and camps.
    fn padded(&self, x: f32, z: f32) -> f32 {
        let mut h = self.laked(x, z);
        // A river running by: the pad meets its bank top towards it, so a
        // town never lies below the water beside it (Valenport, Arnd
        // 2026-12-11) nor stands over it as a wall (the Valen's mouth,
        // 2026-12-12): it slopes up or down to the levee over TOWN_RISE_M.
        let mut bank = None;
        for p in &self.pads {
            let (dx, dz) = (x - p.at[0], z - p.at[1]);
            let d2 = dx * dx + dz * dz;
            let outer = p.radius_m * 1.5;
            if d2 < outer * outer {
                let mut level = p.level;
                let bank = *bank.get_or_insert_with(|| {
                    self.valley_at(x, z)
                        .filter(|r| !r.in_lake)
                        .map(|r| {
                            let edge = r.width_m * 0.5 + BANK_M + LEVEE_TOP_M;
                            let k = 1.0 - smoothstep(edge, edge + TOWN_RISE_M, r.distance);
                            (r.valley_level() + BANK_RISE, k)
                        })
                });
                if let Some((top, k)) = bank {
                    level += (top - level) * k;
                }
                let w = 0.85 * (1.0 - smoothstep(p.radius_m * 0.8, outer, d2.sqrt()));
                h += (level - h) * w;
            }
        }
        for f in &self.floods {
            h = f.shape(x, z, h);
        }
        h
    }

    /// The pads under the map's places. A pad's level is the land at the
    /// place's centre with the rivers and lakes in it: the same for every
    /// point of the pad, so it is worked out here once and not per point.
    fn bake_pads(&self) -> Vec<Pad> {
        self.map
            .places
            .iter()
            .filter(|p| (p.ground == "pad" || p.ground == FLOODED) && p.in_map.is_none())
            .filter_map(|p| {
                Some(Pad {
                    at: p.at,
                    radius_m: p.footprint_m?,
                    level: self.laked(p.at[0], p.at[1]),
                })
            })
            .collect()
    }

    /// The sunken places ([`Flood`]): each place whose map `ground` is
    /// `flooded`, its basin dug into its pad and the still water in it,
    /// kept below the lowest point of the land round it, so it never runs
    /// out.
    /// Roads keep their unflooded height as causeways.
    fn bake_floods(&self) -> Vec<Flood> {
        let mut out = vec![];
        for (i, p) in self.map.places.iter().enumerate() {
            if p.ground != FLOODED || p.in_map.is_some() {
                continue;
            }
            let Some(r) = p.footprint_m else { continue };
            let pad = self.padded(p.at[0], p.at[1]);
            let mut rim = f32::MAX;
            let mut f = Flood {
                at: p.at,
                radius_m: r,
                pad,
                level: pad - FLOOD_BELOW_PAD_M,
                seed: 0xF100_D000 ^ i as u64,
            };
            // The levee round it holds the water by construction; this
            // only lowers it where the land round it would still not.
            for k in 0..48 {
                let a = k as f32 / 48.0 * std::f32::consts::TAU;
                for m in [FLOOD_RIM[1], 1.0, 1.05] {
                    let (x, z) = (p.at[0] + a.cos() * r * m, p.at[1] + a.sin() * r * m);
                    rim = rim.min(f.shape(x, z, self.padded(x, z)));
                }
            }
            f.level = f.level.min(rim - FLOOD_FREEBOARD_M);
            out.push(f);
        }
        out
    }

    /// Still water over a sunken place ([`Flood`]), where the land is
    /// below it.
    pub fn flood_level(&self, x: f32, z: f32) -> Option<f32> {
        self.floods.iter().find_map(|f| {
            let d = flat::dist([x, z], f.at);
            (d < f.radius_m * FLOOD_RIM[1] && self.channelled(x, z) < f.level).then_some(f.level)
        })
    }

    /// Layer 6: roads, graded and level across.
    fn roaded(&self, x: f32, z: f32, road: Option<RoadNear>) -> f32 {
        let h = self.padded(x, z);
        match road {
            Some(r) => {
                let flat = r.width_m * 0.5 + 1.0;
                // A deep cut or a high fill lays back its sides (about 1 in
                // 1.5) instead of standing as a wall beside the road.
                // (Not near an authored map: its roads meet ours as they are.)
                let lay = smoothstep(0.0, PATCH_EASE_M, self.outside_patch(x, z));
                // Beside a town's gate gentler still (about 1 in 2.5), so
                // the way out of town is no trench.
                let gate = self.gate_ease(x, z);
                let side = (shoulder(&self.roads[r.road].class)
                    + (h - r.height).abs() * (1.5 + gate) * lay)
                    .min(CUT_REACH_M * (1.0 + 1.5 * gate));
                let w = 1.0 - smoothstep(flat, flat + side, r.distance);
                let laid = h + (r.height - h) * w;
                // In rock country a deep cut stands as a wall over a talus apron.
                match self.cut_wall(x, z, h, &r) {
                    Some((walled, k)) => laid + (walled.min(h).max(r.height) - laid) * k * lay,
                    None => laid,
                }
            }
            None => h,
        }
    }

    /// The cut spec that holds at a point and how much (region blend).
    fn cut_spec(&self, x: f32, z: f32) -> Option<(recipes::CutSpec, f32)> {
        let mut spec = None;
        let mut k = 0.0;
        for (r, w) in self.regions_at(x, z) {
            if let Some(c) = self
                .recipes
                .recipes
                .get(r)
                .and_then(|r| r.as_ref())
                .and_then(|r| r.cuts)
            {
                spec.get_or_insert(c);
                k += w;
            }
        }
        spec.map(|s| (s, k.min(1.0)))
    }

    /// A walled road cut at a point: the height the wall profile gives and
    /// how much it holds (0 where the region lays its cuts back or the cut
    /// is shallow). `h` is the land before the road.
    fn cut_wall(&self, x: f32, z: f32, h: f32, r: &RoadNear) -> Option<(f32, f32)> {
        let depth = h - r.height;
        if depth < 1.5 {
            return None;
        }
        let (spec, k) = self.cut_spec(x, z)?;
        // Beside a town's gate the cut lies back like any other.
        let k = k * smoothstep(1.5, 4.0, depth) * (1.0 - self.gate_ease(x, z));
        let (apron, wall) = self.cut_profile(x, z, depth, &spec);
        let d = (r.distance - r.width_m * 0.5 - 1.5).max(0.0);
        let rise = if d < apron {
            // Concave: steepest under the wall.
            let t = d / apron;
            spec.talus * t * t
        } else {
            spec.talus + (1.0 - spec.talus) * smoothstep(0.0, 1.0, (d - apron) / wall)
        };
        Some((r.height + depth * rise, k))
    }

    /// Width of a cut's talus apron and wall at a point, ragged along the road.
    fn cut_profile(&self, x: f32, z: f32, depth: f32, spec: &recipes::CutSpec) -> (f32, f32) {
        let s = self.map.seed ^ 0xC07;
        let n = fbm2(s, x / 19.0, z / 19.0, 3);
        let m = fbm2(s ^ 0x55, x / 7.0, z / 7.0, 2);
        let apron = (depth * 0.7).min(spec.talus_m) * (0.75 + 0.5 * (n * 0.5 + 0.5)) + 0.5;
        let wall = depth * spec.batter * (0.6 + 0.8 * (m * 0.5 + 0.5)) + 0.6;
        (apron, wall)
    }

    /// How much a point lies on the talus apron of a walled road cut, 0..1
    /// (fallen blocks gather there).
    pub fn cut_talus(&self, x: f32, z: f32) -> f32 {
        let Some(r) = self.road_at(x, z) else {
            return 0.0;
        };
        let h = self.padded(x, z);
        let depth = h - r.height;
        if depth < 3.0 {
            return 0.0;
        }
        let Some((spec, k)) = self.cut_spec(x, z) else {
            return 0.0;
        };
        let (apron, _) = self.cut_profile(x, z, depth, &spec);
        let d = r.distance - r.width_m * 0.5 - 1.5;
        let lay = smoothstep(0.0, PATCH_EASE_M, self.outside_patch(x, z));
        // Thickest just under the wall, thin out towards the road.
        k * lay * smoothstep(0.0, apron * 0.5, d) * (1.0 - smoothstep(apron * 0.8, apron + 0.3, d))
    }

    /// The continent's own land at a point, outside any authored map.
    fn open_height(&self, x: f32, z: f32) -> f32 {
        let beside = self.beside(x, z);
        let h = self.channelled_beside(x, z, &beside);
        let h = h - self
            .pond_at(x, z, h, &|x, z| self.channelled(x, z))
            .map_or(0.0, |p| p.dig);
        let h = self.pocketed(x, z, h, &beside);
        let h = self.cloister.map_or(h, |q| q.grade(x, z, h));
        let h = self.estate.map_or(h, |q| q.grade(x, z, h));
        let h = self.groves.iter().fold(h, |h, g| g.grade(x, z, h));
        let h = self.holds.iter().fold(h, |h, site| site.grade(x, z, h));
        let h = self.circle.grade(x, z, h);
        self.decked(x, z, self.banked(h, &beside))
    }

    pub fn embassy_clearance(&self, x: f32, z: f32, extra: f32) -> bool {
        self.circle.clear(x, z, extra)
    }

    pub fn orrery(&self) -> Option<[f32; 3]> {
        self.circle.centre()
    }

    /// The shaft of the galleries under the Grand Athenaeum.
    pub fn cellars(&self) -> Option<&crate::cellars::Cellars> {
        self.circle.cellars()
    }

    /// The very last word: under a bridge's deck the road's fill stands
    /// below the deck ([`Bridge::ground_cap`]), never the same surface
    /// (they z-fight and the road's grass grows through the deck).
    fn decked(&self, x: f32, z: f32, h: f32) -> f32 {
        self.bridges
            .iter()
            .filter(|b| in_box(&b.bounds, x, z))
            .filter_map(|b| b.ground_cap(x, z))
            .fold(h, f32::min)
    }

    /// Whether (x, z) lies under a bridge's deck (nothing grows there).
    pub fn under_deck(&self, x: f32, z: f32) -> bool {
        self.bridges
            .iter()
            .any(|b| in_box(&b.bounds, x, z) && b.covers(x, z))
    }

    /// The last word on the land beside a river: its channel keeps its
    /// cross-section and its banks stand over its water, however a later
    /// layer moved the land (a town's pad pulls the land to its centre's
    /// height, which can lie under a river crossing the town: Valenport,
    /// 2026-12-11). Without this the water window spills the river over the
    /// low ground. Below the sea's level the sea holds the water anyway.
    fn banked(&self, h: f32, beside: &Beside) -> f32 {
        beside.waters.hold(h, self.map.frame.sea_level_m)
    }

    /// Layer 7: river channels, on the roaded land.
    fn channelled(&self, x: f32, z: f32) -> f32 {
        self.channelled_beside(x, z, &self.beside(x, z))
    }

    fn beside(&self, x: f32, z: f32) -> Beside {
        Beside {
            waters: self.waters(x, z),
            road: self.road_at(x, z),
        }
    }

    fn channelled_beside(&self, x: f32, z: f32, beside: &Beside) -> f32 {
        let h = self.roaded(x, z, beside.road);
        // Layer 7: river channels.
        beside.waters.carve(h, |r| {
            if !r.brook && r.in_channel() && self.ford_near(x, z) {
                FORD_DEPTH
            } else {
                r.depth_m
            }
        })
    }

    /// Layer 9: dungeon sites and micro-recipe pockets.
    fn pocketed(&self, x: f32, z: f32, mut h: f32, beside: &Beside) -> f32 {
        for d in &self.dungeons {
            h = d.shape_height(x, z, h);
        }
        if let Some(pockets) = &self.pockets {
            // Faded, never cut off: a cut leaves a step in the ground.
            let mut guard = 1.0;
            if let Some(r) = beside.road {
                let edge = r.width_m * 0.5;
                guard *= smoothstep(edge + 8.0, edge + 18.0, r.distance);
            }
            if let Some(r) = beside.waters.nearer() {
                let edge = r.width_m * 0.5;
                guard *= smoothstep(edge + 10.0, edge + 24.0, r.distance);
            }
            if guard > 0.0 {
                let shaped = pockets.shape_height(x, z, h);
                h += (shaped - h) * guard;
            }
        }
        if let Some(hab) = &self.habitat_pockets {
            let mut guard = smoothstep(20.0, 60.0, self.outside_patch(x, z));
            if guard > 0.0 {
                if let Some(r) = beside.road {
                    let edge = r.width_m * 0.5;
                    guard *= smoothstep(edge + 4.0, edge + 12.0, r.distance);
                }
            }
            if guard > 0.0 {
                if let Some(r) = beside.waters.nearer() {
                    let edge = r.width_m * 0.5;
                    guard *= smoothstep(edge + 6.0, edge + 16.0, r.distance);
                }
            }
            if guard > 0.0 {
                let shaped = hab.shape_height(x, z, h);
                h += (shaped - h) * guard;
            }
        }
        h
    }

    /// Set the dungeons carved into the land (after [`Self::new`]).
    pub fn with_dungeons(mut self, dungeons: Vec<Arc<Warren>>) -> Self {
        self.dungeons = dungeons;
        self
    }

    /// Set the micro-recipe pockets carved into the land (after [`Self::new`]).
    pub fn with_pockets(mut self, pockets: Arc<PocketPlan>) -> Self {
        self.pockets = Some(pockets);
        self
    }

    /// Set the compiled open-land habitat pockets and camp pads (after [`Self::new`]).
    pub fn with_habitat_pockets(mut self, habitat_pockets: Arc<HabitatPocketPlan>) -> Self {
        self.habitat_pockets = Some(habitat_pockets);
        self
    }

    /// Digs the pits among what is hidden in the land (after [`Self::new`]).
    pub fn with_pits(mut self, hidden: &[crate::life::traps::Hidden]) -> Self {
        self.pits = crate::pits::Pits::dig(hidden, |x, z| self.drawn_height(x, z));
        self
    }

    /// The realm beyond the Veil that (x, z) is in. They lie outside the
    /// map's bounds, so nothing on the map pays for the question.
    pub fn realm_at(&self, x: f32, z: f32) -> Option<&Arc<Warren>> {
        if in_box(&self.map.bounds, x, z) {
            return None;
        }
        self.dungeons.iter().find(|w| w.realm().is_some_and(|r| r.holds(x, z)))
    }

    /// The dungeons whose pieces lie over (x, z). One may lie under another
    /// (Barrow-Hill over the Hollow Sun).
    pub fn dungeons_at(&self, x: f32, z: f32) -> impl Iterator<Item = &Arc<Warren>> {
        self.dungeons.iter().filter(move |d| d.covers(x, z))
    }

    /// Whether any dungeon lies at (x, z), and one of them. Who stands in it
    /// is a question for [`Self::dungeon_near`].
    pub fn dungeon_at(&self, x: f32, z: f32) -> Option<&Arc<Warren>> {
        self.dungeons_at(x, z).next()
    }

    /// The dungeon a body at `p` is in: where one lies under another, the one
    /// whose carved air is nearest.
    pub fn dungeon_near(&self, p: [f32; 3]) -> Option<&Arc<Warren>> {
        let mut here = self.dungeons_at(p[0], p[2]);
        let first = here.next()?;
        let mut best = (first, f32::NAN);
        for d in here {
            if best.1.is_nan() {
                best.1 = first.open(p);
            }
            let air = d.open(p);
            if air > best.1 {
                best = (d, air);
            }
        }
        Some(best.0)
    }

    pub fn cloister(&self) -> Option<veyn::Cloister> {
        self.cloister
    }

    pub fn estate(&self) -> Option<thornwall::Estate> {
        self.estate
    }

    // ------------------------------------------------------------ queries

    /// The height after each layer, for tools and debugging: shape, coast,
    /// valleys, lakes, pads, roads, channels.
    pub fn layers(&self, x: f32, z: f32) -> [f32; 7] {
        [
            self.shape(x, z),
            self.shored(x, z),
            self.valleyed(x, z),
            self.laked(x, z),
            self.padded(x, z),
            self.roaded(x, z, self.road_at(x, z)),
            self.open_height(x, z),
        ]
    }

    /// Ground height at a point: what the terrain draws and walkers stand on.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        crate::height_memo::height(self, x, z, || match self.patch_at(x, z) {
            Some(a) => a.height(x, z),
            None => (self.realm_at(x, z).and_then(|w| w.realm_height(x, z)))
                .unwrap_or_else(|| self.open_height(x, z)),
        }) + self.craters.relief(x, z)
    }

    /// The craters fallen stars have left. One can be added while the game
    /// runs, and every height asked for from then on knows it: whoever adds
    /// one tells the streamed world too (Engine `World::refresh_land`).
    pub fn craters(&self) -> &solvane_base::crater::Craters {
        &self.craters
    }

    /// The ground at a point as it is drawn and walked on: voxels stand a
    /// metre apart with straight lines between them, so over the rim of a
    /// bank it lies up to a hand's length under [`Self::height`]. For what is
    /// laid on the ground and small enough to show a gap.
    pub fn drawn_height(&self, x: f32, z: f32) -> f32 {
        as_drawn(x, z, |x, z| self.height(x, z))
    }

    /// The authored map whose bounds hold the point.
    pub fn patch_at(&self, x: f32, z: f32) -> Option<&Arc<Area>> {
        self.patch
            .as_ref()
            .filter(|p| in_box(&p.bounds, x, z))
            .map(|p| &p.area)
    }

    /// Whether something built on the authored map (its landmark, a hand
    /// spot piece or a POI) stands within `radius_m` of a point.
    pub fn near_patch_sight(&self, x: f32, z: f32, radius_m: f32) -> bool {
        self.patch.as_ref().is_some_and(|p| {
            let b = p.area.map.bounds;
            let (dx, dz) = (p.bounds[0] - b[0], p.bounds[1] - b[1]);
            p.area.sight_points().iter().any(|s| {
                let (ex, ez) = (s[0] + dx - x, s[1] + dz - z);
                ex * ex + ez * ez < radius_m * radius_m
            })
        })
    }

    /// Distance outside the authored map (0 inside, f32::MAX without one).
    pub fn outside_patch(&self, x: f32, z: f32) -> f32 {
        self.patch.as_ref().map_or(f32::MAX, |p| p.outside(x, z))
    }

    /// Rise per metre at a point.
    pub fn slope(&self, x: f32, z: f32) -> f32 {
        let dx = self.height(x + 1.0, z) - self.height(x - 1.0, z);
        let dz = self.height(x, z + 1.0) - self.height(x, z - 1.0);
        (dx * dx + dz * dz).sqrt() * 0.5
    }

    /// Signed distance to the coast, metres (positive on land), with the
    /// region's ragged coastline (recipe `coast.ragged_m`): headlands and bays.
    pub fn coast_distance(&self, x: f32, z: f32) -> f32 {
        if let Some(r) = self.realm_at(x, z).and_then(|w| w.realm()) {
            return r.inland(x, z);
        }
        let dc = self.grid.sample(&self.coast, x, z);
        let rag = self.grid.sample(&self.ragged, x, z);
        if rag <= 0.0 || dc.abs() > rag * 2.0 + 40.0 {
            return dc;
        }
        let s = self.map.seed ^ 0xC0A5;
        // Broad headlands and bays only: a finer wobble broke the land into
        // islands and fingers that stood in the sea like pillars (0.241).
        let n = fbm2(s, x / 220.0, z / 220.0, 2) * 1.4;
        dc + rag * n
    }

    /// The foot of a sea-cliff, 0..1: low ground and shallows within a few
    /// metres of land that stands 10 m or more above it (fallen blocks and
    /// talus gather there). Cheap off the coast.
    pub fn sea_cliff_foot(&self, x: f32, z: f32) -> f32 {
        let dc = self.grid.sample(&self.coast, x, z);
        if !(-40.0..40.0).contains(&dc) || !(-30.0..16.0).contains(&self.coast_distance(x, z)) {
            return 0.0;
        }
        let h = self.height(x, z);
        if h > 7.0 {
            return 0.0;
        }
        let mut up = h;
        for (dx, dz) in [
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (0.7, 0.7),
            (-0.7, 0.7),
            (0.7, -0.7),
            (-0.7, -0.7),
        ] {
            up = up.max(self.height(x + dx * CLIFF_FOOT_M, z + dz * CLIFF_FOOT_M));
        }
        smoothstep(8.0, 20.0, up - h)
    }

    /// Distance to the nearest lake's shore, metres: 0 on its water,
    /// `f32::MAX` with no lake. (A handful of outlines: cheap enough to ask
    /// a few times a second.)
    pub fn lake_distance(&self, x: f32, z: f32) -> f32 {
        let mut best = f32::MAX;
        for l in &self.lakes {
            let b = &l.bbox;
            // Further from the box than the best so far: cannot be nearer.
            let out = (b[0] - x)
                .max(x - b[2])
                .max(0.0)
                .hypot((b[1] - z).max(z - b[3]).max(0.0));
            if out >= best {
                continue;
            }
            if in_box(b, x, z) && inside(&l.outline, [x, z]) {
                return 0.0;
            }
            best = best.min(polyline_distance(&l.outline, [x, z], true));
        }
        best
    }

    /// The level of the map's lake that holds a point.
    pub fn mapped_lake(&self, x: f32, z: f32) -> Option<f32> {
        self.lakes
            .iter()
            .find(|l| in_box(&l.bbox, x, z) && inside(&l.outline, [x, z]))
            .map(|l| l.level)
    }

    /// The same open channel as the map and terrain. Keep the tidal mouth,
    /// lakes, hollows and pools on the finite-water path.
    pub fn perennial_channel(&self, x: f32, z: f32, level: f32) -> bool {
        self.river_at(x, z).is_some_and(|r| {
            r.in_channel()
                && r.above_mouth(self.map.frame.sea_level_m)
                && r.surface == level
                && self.patch_at(x, z).is_none()
                && self.mapped_lake(x, z).is_none()
        })
    }

    /// The tide: a stretch of coast the sea has drawn back from. Whoever
    /// runs the world sets it as it goes. The land itself does not change.
    pub fn tide(&self) -> &solvane_base::tide::Tide {
        &self.tide
    }

    /// [`Self::water_level`] as it stands at this moment, the tide with it:
    /// for what swims or wades now, never for shaping or planting land.
    pub fn water_now(&self, x: f32, z: f32) -> Option<f32> {
        let level = self.water_level(x, z)?;
        let ebb = if level == self.map.frame.sea_level_m { self.tide.by([x, z]) } else { 0.0 };
        Some(level - ebb).filter(|l| ebb == 0.0 || *l > self.height(x, z))
    }

    /// The water's surface at a point (sea, lake or river), `None` on dry land.
    pub fn water_level(&self, x: f32, z: f32) -> Option<f32> {
        if let Some(y) = self.groves.iter().find_map(|g| g.water(x, z)) {
            return (self.height(x, z) < y).then_some(y);
        }
        if self.patch_at(x, z).is_some() {
            return None;
        }
        if let Some(level) = self.mapped_lake(x, z) {
            return Some(level);
        }
        if let Some(r) = self.river_at(x, z).filter(|r| r.in_channel()) {
            return Some(r.surface);
        }
        if let Some(level) = self.pool_level(x, z) {
            return Some(level);
        }
        if let Some(level) = self.flood_level(x, z) {
            return Some(level);
        }
        if let Some(level) = self
            .habitat_pockets
            .as_ref()
            .and_then(|hp| hp.water_level(x, z))
        {
            if !self
                .road_at(x, z)
                .is_some_and(|r| r.distance < r.width_m * 0.5 + 4.0)
            {
                return Some(level);
            }
        }
        (self.coast_distance(x, z) < 20.0).then_some(self.map.frame.sea_level_m)
    }

    /// Still water in a region's wet hollows (recipe `relief` `hollows`
    /// with `hollow_m`): the deepest share of each hollow holds a pool.
    /// Every pool lies at one flat level (see [`Self::pond_at`]).
    pub fn pool_level(&self, x: f32, z: f32) -> Option<f32> {
        if self.patch_at(x, z).is_some() {
            return None;
        }
        // (Most land has no hollows: no need to know how high it lies.)
        if !self.hollowed(x, z) {
            return None;
        }
        let g = self.channelled(x, z);
        let p = self.pond_at(x, z, g, &|x, z| self.channelled(x, z))?;
        (g - p.dig < p.level).then_some(p.level)
    }

    /// Whether some region's wet hollows reach a point, room or not.
    fn hollowed(&self, x: f32, z: f32) -> bool {
        self.relief_fields
            .iter()
            .any(|(ri, spec, w)| self.wetness(*ri, spec, w, x, z).is_some())
    }

    /// How deep in one region's wet hollows a point lies, 0..1 (none
    /// outside them).
    fn wetness(&self, ri: usize, spec: &recipes::ReliefSpec, w: &[f32], x: f32, z: f32) -> Option<f32> {
        if spec.hollows <= 0.0 || spec.hollow_m <= 0.0 {
            return None;
        }
        let k = self.relief_grid.sample(w, x, z);
        if k < 1e-3 {
            return None;
        }
        let wet = hollow(relief_seed(self.map.seed, ri), spec, x, z) * k;
        (wet >= 1e-3).then_some(wet)
    }

    /// Layer 8: the wet hollows dug into the land `g` (the land with every
    /// layer before it) at a point, and the level of the water they hold.
    ///
    /// Water lies flat, so a pool takes its level from a band of the land's
    /// height, not from the ground under it: the land is cut into bands
    /// `step` high (the region's terrace step, else [`POOL_STEP_M`]), each
    /// band's pools lie [`POOL_FREEBOARD_M`] below the band's lowest ground,
    /// and nothing is dug where two bands meet, so a ridge of undug land
    /// keeps each band's pools apart. No hollows near rivers, roads, places
    /// and the coast, whose land slopes away below the pools.
    fn pond_at(&self, x: f32, z: f32, g: f32, land: &dyn Fn(f32, f32) -> f32) -> Option<Pond> {
        let mut best: Option<Pond> = None;
        let mut slope: Option<f32> = None;
        for (ri, spec, w) in &self.relief_fields {
            let Some(wet) = self.wetness(*ri, spec, w, x, z) else {
                continue;
            };
            let step = if spec.terrace_m > 0.3 {
                spec.terrace_m
            } else {
                POOL_STEP_M
            };
            // Where the band starts below a terrace's flat (so its flats lie
            // inside a band): pools start `pool_from` into a hollow there.
            let from = spec.pool_from.clamp(0.05, 0.95) * spec.hollow_m;
            let offset = (from - POOL_FREEBOARD_M).clamp(0.03 * step, 0.45 * step);
            let t = (g + offset) / step;
            let band = t.floor();
            let frac = t - band;
            // Keep a ridge where the band meets the next: nothing dug within
            // a few metres of either edge (measured across the slope).
            let slope = *slope.get_or_insert_with(|| {
                let e = POOL_RIDGE_M;
                let d = |dx: f32, dz: f32| (land(x + dx, z + dz) - g).abs() / e;
                d(e, 0.0).max(d(-e, 0.0)).max(d(0.0, e)).max(d(0.0, -e))
            });
            let to_edge = frac.min(1.0 - frac) * step / slope.max(1e-4);
            let dig_share = smoothstep(POOL_RIDGE_M, POOL_RIDGE_M * 2.0, to_edge);
            // On a slope the hollow digs down to the band's floor too, so
            // the land keeps its pools where it is not flat.
            let above = frac * step - offset;
            let dig = (spec.hollow_m + POOL_SLOPE_DIG * above.max(0.0)) * wet * dig_share;
            if dig < 1e-3 || best.is_some_and(|b| b.dig >= dig) {
                continue;
            }
            best = Some(Pond {
                dig,
                level: band * step - offset - POOL_FREEBOARD_M,
            });
        }
        let mut p = best?;
        p.dig *= self.pond_room(x, z);
        (p.dig > 1e-3).then_some(p)
    }

    /// How much room the land leaves for wet hollows at a point, 0..1: none
    /// by rivers, roads, places and the coast.
    fn pond_room(&self, x: f32, z: f32) -> f32 {
        let mut room = smoothstep(30.0, 60.0, self.coast_distance(x, z));
        if let Some(r) = self.river_at(x, z) {
            if !r.in_lake {
                let bank = r.width_m * 0.5 + BANK_M;
                room *= smoothstep(bank + 3.0, bank + 8.0, r.distance);
            }
        }
        if let Some(r) = self.road_at(x, z) {
            let edge = r.width_m * 0.5;
            room *= smoothstep(edge + 4.0, edge + 8.0, r.distance);
        }
        if room > 0.0 {
            for p in &self.map.places {
                let d = (p.at[0] - x).hypot(p.at[1] - z) - p.footprint_m.unwrap_or(0.0);
                room *= smoothstep(25.0, 32.0, d);
            }
        }
        room
    }

    /// The three heaviest regions at a point and their weights (summing to 1),
    /// across a noise-warped border so it never runs in a straight line.
    pub fn regions_at(&self, x: f32, z: f32) -> [(usize, f32); 3] {
        if let Some(r) = self.realm_at(x, z).and_then(|w| w.realm()) {
            let ground = self.map.regions.iter().position(|b| b.biome == r.ground);
            return [(ground.expect("a realm's ground was checked"), 1.0), (0, 0.0), (0, 0.0)];
        }
        let s = self.map.seed ^ 0xB0DE;
        let wx = x + 70.0 * fbm2(s, x / 260.0, z / 260.0, 3);
        let wz = z + 70.0 * fbm2(s ^ 0x77, x / 260.0, z / 260.0, 3);
        let t = self.top[self.grid.nearest(wx, wz)];
        t.map(|(r, w)| (r as usize, w as f32 / 255.0))
    }

    /// The region a point belongs to most.
    pub fn region_index(&self, x: f32, z: f32) -> usize {
        self.regions_at(x, z)[0].0
    }

    /// The nearest road within its shoulders.
    pub fn road_at(&self, x: f32, z: f32) -> Option<RoadNear> {
        let mut best: Option<RoadNear> = None;
        for &(ri, s) in self.road_index.at(x, z) {
            let r = &self.roads[ri as usize];
            let s = s as usize;
            let (d, t) = seg([x, z], r.line[s], r.line[s + 1]);
            if best.is_none_or(|b| d < b.distance) {
                let ends = (t <= 0.0 && s == 0) || (t >= 1.0 && s + 2 == r.line.len());
                best = Some(RoadNear {
                    past_end_m: if ends { past_end([x, z], r.line[s], r.line[s + 1]) } else { 0.0 },
                    road: ri as usize,
                    distance: d,
                    height: r.profile[s] + (r.profile[s + 1] - r.profile[s]) * t,
                    width_m: r.width_m,
                });
            }
        }
        best
    }

    /// A road crosses water near the point (a ford or a bridge): keep its
    /// banks open.
    pub fn ford_or_bridge_near(&self, x: f32, z: f32) -> bool {
        self.ford_near(x, z)
            || self.waters(x, z).brook.is_some_and(|b| b.reach.ford > 0.3 && b.distance < 16.0)
            || self.bridges.iter().any(|b| {
                let reach = b.width_m + 14.0;
                b.deck
                    .windows(2)
                    .any(|w| seg([x, z], [w[0][0], w[0][2]], [w[1][0], w[1][2]]).0 < reach)
            })
    }

    fn ford_near(&self, x: f32, z: f32) -> bool {
        self.roads.iter().any(|r| {
            r.fords
                .iter()
                .any(|f| (f[0] - x).hypot(f[1] - z) < r.width_m + 8.0)
        })
    }

    /// River sources inside a rectangle, to feed the rivers that flow.
    pub fn springs(&self, min: P2, max: P2) -> Vec<Spring> {
        self.rivers
            .iter()
            .filter(|r| !r.brook && !r.in_lake[0])
            .filter_map(|r| {
                let at = r.line[0];
                (at[0] >= min[0] && at[1] >= min[1] && at[0] <= max[0] && at[1] <= max[1]).then(
                    || Spring {
                        at,
                        level: r.surface[0],
                        flow: r.reach[0].width_m * r.reach[0].depth_m * 0.5,
                    },
                )
            })
            .collect()
    }

    // ------------------------------------------------------------ looks

    /// A region's look with its recipe's `scatter.trees` (how wooded it is)
    /// in place of the map's placeholder `trees`.
    pub fn wooded_look(&self, region: usize) -> crate::world::RegionLook {
        let mut look = self.map.regions[region].look.clone();
        if let Some(t) = self
            .recipes
            .recipes
            .get(region)
            .and_then(|r| r.as_ref())
            .and_then(|r| r.scatter.as_ref())
            .and_then(|s| s.trees)
        {
            look.trees = t;
        }
        look
    }

    /// The regions' placeholder looks blended at a point: (green, dry, wild).
    /// How much the ground keeps its own painted colour between thin grass
    /// there (the regions' recipes' `ground.soil`, blended), 0..1.
    pub fn soil_at(&self, x: f32, z: f32) -> f32 {
        self.regions_at(x, z)
            .iter()
            .map(|&(r, w)| {
                let s = self
                    .recipes
                    .recipes
                    .get(r)
                    .and_then(|r| r.as_ref())
                    .map_or(0.0, |rc| rc.ground.soil);
                s * w
            })
            .sum::<f32>()
            .clamp(0.0, 1.0)
    }

    /// The role a region paints its snow with, if snow lies on its open ground:
    /// what feet tread there is snow over rock, not earth and mud.
    pub fn snow_role(&self, region: usize) -> Option<usize> {
        let g = &self.recipes.recipes.get(region)?.as_ref()?.ground;
        [(recipes::FLOOR, &g.floor), (recipes::SCRUB, &g.scrub)].into_iter().find(|(_, l)| l.set == SNOW).map(|(role, _)| role)
    }

    /// How much of a region's open ground lies under its `snow` set here.
    fn snowed(&self, region: usize, x: f32, z: f32) -> f32 {
        let Some(rc) = self.recipes.recipes.get(region).and_then(|r| r.as_ref()) else {
            return 0.0;
        };
        let g = &rc.ground;
        let (floor, scrub) = (g.floor.set == SNOW, g.scrub.set == SNOW);
        match (floor, scrub) {
            (false, false) => 0.0,
            (true, true) => 1.0,
            _ => {
                let seed = self.map.seed ^ (region as u64 * 0x9E37);
                let patch = self.scrub_patch(g, seed, x, z);
                if scrub { patch } else { 1.0 - patch }
            }
        }
    }

    /// How much of the open ground lies under snow here, 0..1.
    pub fn snow_lies(&self, x: f32, z: f32) -> f32 {
        self.regions_at(x, z).iter().map(|&(r, w)| self.snowed(r, x, z) * w).sum::<f32>().clamp(0.0, 1.0)
    }

    pub fn look_at(&self, x: f32, z: f32) -> (f32, f32, f32) {
        let mut out = (0.0, 0.0, 0.0);
        for (r, w) in self.regions_at(x, z) {
            let l = &self.map.regions[r].look;
            let wild = match self.recipes.recipes.get(r).and_then(|r| r.as_ref()) {
                Some(rc) if rc.ground.tufts > 0.0 => {
                    let g = &rc.ground;
                    let seed = self.map.seed ^ (r as u64 * 0x9E37);
                    // Tussocks a few metres apart inside the scrub patches
                    // (round them, where the patches are snow).
                    let c = fbm2(seed ^ 0x7F1, x / 3.5, z / 3.5, 2) * 0.5 + 0.5;
                    let t = g.tufts.min(1.0);
                    let patch = self.scrub_patch(g, seed, x, z);
                    (t * 1.3).min(1.0)
                        * if g.scrub.set == SNOW { 1.0 - patch } else { patch }
                        * smoothstep(0.62 - 0.22 * t, 0.74 - 0.22 * t, c)
                }
                _ => l.wild,
            };
            // Fields: their own green; the uncut strips round them stand tall.
            let (field, strip) = self.farm_at(r, x, z);
            let wild = wild * (1.0 - field) + 0.9 * strip;
            let own = self
                .recipes
                .recipes
                .get(r)
                .and_then(|r| r.as_ref())
                .and_then(|r| r.ground.green)
                .unwrap_or(l.green);
            let green = match self.field_green(r) {
                Some(g) => own * (1.0 - field) + g * field,
                None => own,
            };
            // No grass in the wet hollows; reeds stand there instead.
            let wet = self.wet_in(r, x, z);
            let green = green * (1.0 - 0.9 * wet);
            // Snow lies over the grass: a few tips stand out of it.
            let green = green * (1.0 - 0.92 * self.snowed(r, x, z));
            out.0 += green * w;
            out.1 += l.dry * w;
            out.2 += wild * w;
        }
        if let Some((wear, _)) = self.road_remains(x, z) {
            out.0 *= 1. - wear;
            out.2 *= 1. - wear;
        }
        if self.grid.sample(&self.coast, x, z) < 2.0 * BEACH_REACH_M {
            let beach = self.beach(x, z, self.height(x, z), 0.0);
            // Marram: tall dry tussocks hold the sand's upper edge.
            let edge = smoothstep(0.0, 0.3, beach) * (1.0 - smoothstep(0.6, 1.0, beach));
            let tussock = fbm2(self.map.seed ^ 0xD0E, x / 5.5, z / 5.5, 2);
            let stand = fbm2(self.map.seed ^ 0xD0F, x / 19.0, z / 19.0, 2);
            let marram = edge * smoothstep(0.15, 0.4, tussock) * smoothstep(-0.05, 0.25, stand);
            // Nor does a meadow root on the rocks the sea washes over.
            let bare = beach.max(smoothstep(0.05, 0.3, self.reef(x, z, self.coast_distance(x, z))));
            out.0 = (out.0 * (1.0 - bare)).max(0.6 * marram);
            out.1 = out.1.max(0.2 * marram);
            out.2 = (out.2 * (1.0 - bare)).max(marram);
        }
        out
    }

    /// How much a point lies in a region's wet hollows (recipe `relief`
    /// `hollows`), 0..1, for that region alone.
    pub fn wet_in(&self, region: usize, x: f32, z: f32) -> f32 {
        let Some(Some(rc)) = self.recipes.recipes.get(region) else {
            return 0.0;
        };
        let Some(s) = rc.relief.as_ref() else {
            return 0.0;
        };
        // Not by lakes, where the relief fades out.
        let k = self
            .relief_fields
            .iter()
            .find(|(r, _, _)| *r == region)
            .map_or(0.0, |(_, _, w)| self.relief_grid.sample(w, x, z));
        let k = (k * 2.0).min(1.0);
        hollow(relief_seed(self.map.seed, region), s, x, z) * k
    }

    /// One world-space mask at every terrain LOD. Large trailing patches
    /// survive the coarse distant grid. Finer gaps break up their edges
    /// near the player. A crag keeps its exposed vertical rock.
    fn slope_cover(
        spec: &recipes::SlopeCover, seed: u64, x: f32, z: f32, h: f32, slope: f32,
    ) -> f32 {
        if h <= 3. || slope <= 0.25 || slope >= 3.4 || spec.share <= 0. {
            return 0.;
        }
        let m = spec.spread_m.max(18.);
        let broad = fbm2(seed ^ 0xC101, x / m, z / m, 3);
        // The narrow layer follows contours instead of stretching up
        // a wall. Small bare breaks remain even inside a large moss bed.
        let edge = fbm2(seed ^ 0x6E1D, (x + h) / 23., (z - h * 1.4) / 23., 2);
        let patch = broad + edge * 0.74 + (spec.share.clamp(0., 1.) - 0.5) * 1.4;
        let tilt = smoothstep(0.25, 0.55, slope) * (1. - smoothstep(1.25, 3.4, slope));
        let spray = smoothstep(3., 19., h);
        let gaps = 0.63 + 0.36 * smoothstep(-0.35, 0.28, edge);
        spray * gaps * tilt * smoothstep(-0.18, 0.15, patch)
    }

    /// The existing brush scatter supplies the near silhouette. On steep
    /// ground only the moss mask can authorise it. Trees are unaffected.
    pub fn brush_at(&self, region: usize, x: f32, z: f32, h: f32, slope: f32) -> f32 {
        let Some(Some(rc)) = self.recipes.recipes.get(region) else {
            return 0.;
        };
        let seed = self.map.seed ^ (region as u64 * 0x9E37);
        let brush = rc.scatter.as_ref().map_or(0., |s| s.brush);
        if brush <= 0. {
            return 0.;
        }
        let plain = if slope <= 0.6 {
            brush * thicket(seed, x, z) * self.scrub_patch(&rc.ground, seed, x, z)
        } else {
            0.
        };
        let ledge = rc.ground.slope_cover.as_ref().map_or(0., |spec| {
            Self::slope_cover(spec, seed, x, z, h, slope) * (brush * 2.).min(1.)
        });
        plain.max(ledge)
    }

    /// The most [`Self::brush_at`] can be at a point, whatever the land's
    /// height and slope there: a noise instead of five heights.
    pub fn brush_most(&self, region: usize, x: f32, z: f32) -> f32 {
        let Some(Some(rc)) = self.recipes.recipes.get(region) else {
            return 0.;
        };
        let brush = rc.scatter.as_ref().map_or(0., |s| s.brush);
        if brush <= 0. {
            return 0.;
        }
        let seed = self.map.seed ^ (region as u64 * 0x9E37);
        let plain = brush * thicket(seed, x, z) * self.scrub_patch(&rc.ground, seed, x, z);
        let ledge = rc.ground.slope_cover.as_ref().map_or(0., |_| (brush * 2.).min(1.));
        plain.max(ledge)
    }

    /// Where bare rock breaks through a region's floor (recipe
    /// `ground.outcrops`), 0..1.
    pub fn outcrop_at(&self, region: usize, x: f32, z: f32) -> f32 {
        let Some(Some(rc)) = self.recipes.recipes.get(region) else {
            return 0.0;
        };
        self.outcrop_patch(&rc.ground, self.map.seed ^ (region as u64 * 0x9E37), x, z)
    }

    fn outcrop_patch(&self, g: &recipes::GroundRecipe, seed: u64, x: f32, z: f32) -> f32 {
        let o = fbm2(seed ^ 0x0C7, x / 23.0, z / 23.0, 3) * 0.5 + 0.5;
        smoothstep(1.0 - g.outcrops, 1.0 - g.outcrops + 0.06, o)
    }

    /// Where a recipe's scrub patches lie, 0..1.
    fn scrub_patch(&self, g: &recipes::GroundRecipe, seed: u64, x: f32, z: f32) -> f32 {
        let mut n = fbm2(seed ^ 0x5C2, x / g.scrub_m, z / g.scrub_m, 3) * 0.5 + 0.5;
        let edge = g.scrub_edge.unwrap_or(0.08);
        if edge > 0.08 {
            // A soft edge frayed at a few metres, so no patch shows the paint grid.
            n += fbm2(seed ^ 0x5C3, x / 3.5, z / 3.5, 2) * (edge - 0.08);
        }
        smoothstep(1.0 - g.scrub_share - edge, 1.0 - g.scrub_share + edge, n)
    }

    /// The region whose scatter rules hold at a point: one of the heaviest,
    /// picked by a seeded dither, so trees thin out across a border instead
    /// of shrinking into it.
    pub fn scatter_region(&self, x: f32, z: f32) -> usize {
        let t = self.regions_at(x, z);
        let u = crate::noise::unit(crate::noise::hash3(
            self.map.seed ^ 0xD17,
            (x * 0.5) as i64,
            (z * 0.5) as i64,
        ));
        let mut acc = 0.0;
        for (r, w) in t {
            acc += w;
            if u <= acc {
                return r;
            }
        }
        t[0].0
    }

    /// The lava rock a point belongs to, if it holds a good part of the
    /// ground there: such a region alone says what grows on it. Dealt out
    /// between neighbours like the rest ([`Self::scatter_region`]), a
    /// jungle's ferns and palms stood between glowing cracks far into the
    /// Soot Glass Caldera.
    pub fn lava_rock_region(&self, x: f32, z: f32) -> Option<usize> {
        let glows = |r: usize| {
            let recipe = self.recipes.recipes.get(r).and_then(Option::as_ref);
            recipe.is_some_and(|r| r.ground.glows())
        };
        let lava = |&(r, w): &(usize, f32)| w >= LAVA_ROCK_HOLDS && glows(r);
        self.regions_at(x, z).iter().find(|t| lava(t)).map(|t| t.0)
    }

    /// The region whose plants grow at a point (trees: `tree_region`).
    pub fn growing_region(&self, x: f32, z: f32) -> usize {
        self.lava_rock_region(x, z)
            .unwrap_or_else(|| self.scatter_region(x, z))
    }

    /// The region whose stone lies or stands at a point. On a district's
    /// blocks and under its scarps it is the district's own, whole: what
    /// stands in a chalk wall and what fell from it is chalk. Regions blend
    /// into each other over hundreds of metres and loose things are dealt
    /// out between them ([`Self::scatter_region`]); dealt out like that,
    /// dark granite blocks sat all over the white walls and round brown
    /// boulders lay at their feet (the round of views of 2026-12-19).
    pub fn stone_region(&self, x: f32, z: f32) -> usize {
        self.district_region(x, z)
            .unwrap_or_else(|| self.scatter_region(x, z))
    }

    /// The region whose rock a wall's blocks are of at a point: the one that
    /// raised the rock there ([`Self::raised_by`]), else the heaviest.
    /// One rock, never a throw of the dice between blending regions.
    pub fn rock_region(&self, x: f32, z: f32) -> usize {
        self.raised_by(x, z)
            .unwrap_or_else(|| self.regions_at(x, z)[0].0)
    }

    /// The region that raised the rock at a point: its district's on a
    /// district's blocks, on a mesa and its foot the one whose mesa it is
    /// (however the regions blend round it: a mesa between two of them
    /// changed its rock from block to block).
    pub fn raised_by(&self, x: f32, z: f32) -> Option<usize> {
        self.district_region(x, z).or_else(|| {
            self.mesas
                .iter()
                .filter(|f| in_box(&f.bbox, x, z))
                .map(|f| (f.region, self.landform(f, x, z)))
                .filter(|(_, s)| s.rise > 0.5 || s.cliff > 0.0 || s.talus > 0.0)
                .max_by(|a, b| a.1.rise.total_cmp(&b.1.rise))
                .map(|(region, _)| region)
        })
    }

    /// The region of the district whose blocks stand at a point or whose
    /// scarps stand over it.
    fn district_region(&self, x: f32, z: f32) -> Option<usize> {
        self.districts
            .iter()
            .filter(|d| in_box(&d.bbox, x, z))
            .find(|d| {
                let s = d.sample(x, z);
                s.rise > 0.5 || s.shelter > 0.0
            })
            .map(|d| d.region)
    }

    /// A region's landform at a point (nothing outside its field); beside
    /// a town's gate, its cliffs cut back into slopes a walker takes.
    fn landform(&self, f: &MesaField, x: f32, z: f32) -> LandformSample {
        let mut s = self.landform_raw(f, x, z);
        let e = f.ease(x, z);
        if e > 0.0 {
            if let Some(eased) = f.eased.iter().find_map(|r| r.sample(x, z)) {
                s.rise += (eased - s.rise) * e;
                // No sheer face left to paint as cliff: a talus slope.
                s.talus = s.talus.max(s.cliff) * (1.0 - e) + e * (s.rise > 0.5) as u8 as f32;
                s.cliff *= 1.0 - e;
            }
        }
        s
    }

    /// The region's landform as it stands, no easing.
    fn landform_raw(&self, f: &MesaField, x: f32, z: f32) -> LandformSample {
        let forms = if f.mini {
            &self.recipes.minis
        } else {
            &self.recipes.landforms
        };
        let Some(Some(lf)) = forms.get(f.region) else {
            return LandformSample::default();
        };
        let g = &self.grid;
        if let Some(b) = &f.buttes {
            // Mini mesas: whole buttes where kept, the rest none.
            if b.at(g, x, z).is_none() {
                return LandformSample::default();
            }
            return lf.sample(x, z, &|_, _| 0.0);
        }
        let bias = |x: f32, z: f32| {
            if in_box(&f.bbox, x, z) {
                g.sample(&f.bias, x, z)
            } else {
                CLEAR_BIAS
            }
        };
        if bias(x, z) <= CLEAR_BIAS + 0.05 {
            return LandformSample::default();
        }
        lf.sample(x, z, &bias)
    }

    /// The landform's rise round a gate with its cliffs cut back into the
    /// tops until no slope is steeper than `slope` (the highest land under
    /// the mesas that keeps to it: the feet stay where they were, the tops'
    /// edges move back), on a raster reaching past the eased ground by as
    /// far as a cut can reach.
    fn bake_ease(&self, f: &MesaField, gate: P2, slope: f32) -> EaseRaster {
        let cell = EaseRaster::CELL_M;
        let tallest = 120.0;
        let half = f.ease_m + tallest / slope.max(0.05) + cell * 2.0;
        let n = (2.0 * half / cell).ceil() as usize;
        let (x0, z0) = (gate[0] - half, gate[1] - half);
        let mut rise: Vec<f32> = (0..n * n)
            .map(|k| {
                let (i, j) = (k % n, k / n);
                self.landform_raw(f, x0 + i as f32 * cell, z0 + j as f32 * cell)
                    .rise
            })
            .collect();
        lower_to_slope(&mut rise, n, slope * cell);
        EaseRaster { x0, z0, n, rise }
    }

    /// How far the land beside a town's gate is laid back here, 0..1
    /// ([`recipes::MesaSpec::gate_ease_m`]): mesa cliffs and walled road
    /// cuts become slopes a walker takes, so the way out of town reads open.
    pub fn gate_ease(&self, x: f32, z: f32) -> f32 {
        self.mesas.iter().map(|f| f.ease(x, z)).fold(0.0, f32::max)
    }

    /// The landform of region `region` at a point (cliff, talus, top), if it
    /// has one: its mesas and mini mesas together.
    pub fn landform_at(&self, region: usize, x: f32, z: f32) -> Option<LandformSample> {
        self.landform_face(region, x, z).map(|(s, _)| s)
    }

    /// The rock that overhangs the land at a point (a district's jutting
    /// beds and roofed clefts), and the district's rise there: the rock's
    /// spans are measured from the land's height less that rise.
    pub fn rock_at(&self, x: f32, z: f32) -> Option<(Rock, f32)> {
        self.rock_peak([x, z], [x, z])?;
        self.districts
            .iter()
            .filter(|d| in_box(&d.bbox, x, z))
            .find_map(|d| Some((d.rock(x, z)?, d.sample(x, z).rise)))
    }

    /// The highest rock that overhangs the land in the rectangle `min..max`
    /// (a little over it), if any does: cheap, for the stream's
    /// `solid_above`.
    pub fn rock_peak(&self, min: P2, max: P2) -> Option<f32> {
        self.rock_peaks
            .iter()
            .filter_map(|p| p.peak(min, max))
            .reduce(f32::max)
    }

    /// How high a mini mesa (a small butte of the region's own) stands at a
    /// point, metres: 0 where none does.
    pub fn mini_rise_at(&self, x: f32, z: f32) -> f32 {
        self.mesas
            .iter()
            .filter(|f| f.mini)
            .map(|f| self.landform(f, x, z).rise)
            .fold(0.0, f32::max)
    }

    /// Is this point on the floor of a way through a district's blocks (a
    /// tunnel or its gullies), or within `margin` metres of it?
    pub fn on_passage(&self, x: f32, z: f32, margin: f32) -> bool {
        self.districts
            .iter()
            .any(|d| in_box(&d.bbox, x, z) && d.on_passage(x, z, margin))
    }

    /// The floor of a way through a district's blocks under this point (a
    /// tunnel, a side room, a mouth's gully): none beside it.
    pub fn passage_floor(&self, x: f32, z: f32) -> Option<PassageFloor> {
        self.districts
            .iter()
            .filter(|d| in_box(&d.bbox, x, z))
            .find_map(|d| d.passage_floor(x, z))
    }

    /// The top of the rock that shuts the sky out over a point, as a world
    /// height, for the lighting (`Land::land_top`): what lies 8 m or more
    /// under it is in the dark, what lies less than 4 m under it in the day.
    ///
    /// A tunnel's roof counts from its mouth on, and the day fades in under
    /// it: the top rises from 4 m over the floor, where the open is
    /// [`MOUTH_STEP_M`] away, to the roof's own top where none is within
    /// four times that. The same from wherever one looks (Arnd, 2026-12-18:
    /// a lit stretch 30 m long that ended in black, where the roof only
    /// counted once it was shut in all round). A bed that merely juts from
    /// a wall, and the lips that close over a cleft, count as no roof: the
    /// ground under one is lit from the side. `None` there and in the open.
    pub fn roof_top(&self, x: f32, z: f32) -> Option<f32> {
        if let Some(top) = self.holds.iter().find_map(|h| h.roof_top(x, z)) {
            return Some(top);
        }
        let (rock, rise) = self.rock_at(x, z)?;
        let h = self.height(x, z);
        let base = h - rise;
        let under = base + rock.spans().iter().map(|s| s[0]).fold(f32::MAX, f32::min);
        let top = base + rock.top();
        let shut = |away: f32| {
            let diagonal = away * std::f32::consts::FRAC_1_SQRT_2;
            [
                (away, 0.0),
                (-away, 0.0),
                (0.0, away),
                (0.0, -away),
                (diagonal, diagonal),
                (diagonal, -diagonal),
                (-diagonal, diagonal),
                (-diagonal, -diagonal),
            ]
            .iter()
            .all(|(dx, dz)| {
                let (px, pz) = (x + dx, z + dz);
                self.rock_at(px, pz).is_some() || self.height(px, pz) > under
            })
        };
        // (Under a jutting bed in a corner of the walls every way out can
        // look shut, and the place stood black on the wall by day: Arnd's
        // picture of 2026-12-18. Only a passage has a roof.)
        if !self.on_passage(x, z, 1.0) {
            return None;
        }
        let rings = (1..=4).take_while(|k| shut(*k as f32 * MOUTH_STEP_M)).count();
        if rings == 4 {
            return Some(top);
        }
        // In the dark the roof's underside too lies 8 m under the top.
        let dark = (under + 8.0).min(top);
        Some(h + 4.0 + (dark - h - 4.0).max(0.0) * rings as f32 / 4.0)
    }

    /// Does solid rock block the sky directly above this point? Rain needs
    /// the actual column, even under a high ceiling or a shallow overhang.
    pub fn rock_above(&self, x: f32, y: f32, z: f32) -> bool {
        self.rock_at(x, z)
            .is_some_and(|(rock, rise)| self.height(x, z) - rise + rock.top() > y)
    }

    /// Is there rock over a walker's head here or a few steps on: a
    /// tunnel's roof, a side room's, a bed that juts from a wall? For the
    /// belt lantern, which is rather lit once too often than left out in
    /// the dark (Arnd, 2026-12-18: "if in doubt, switch lantern on").
    pub fn rock_overhead(&self, x: f32, y: f32, z: f32) -> bool {
        const STEPS_M: f32 = 5.0;
        let over = |px, pz| self.rock_above(px, y + 2.0, pz);
        over(x, z)
            || over(x + STEPS_M, z)
            || over(x - STEPS_M, z)
            || over(x, z + STEPS_M)
            || over(x, z - STEPS_M)
    }

    /// The way through a district's blocks that this point lies in or
    /// within `margin` metres of: its kind, and half its floor's width
    /// there (what its walls may stand out into).
    pub fn passage_room(&self, x: f32, z: f32, margin: f32) -> Option<(PassageKind, f32)> {
        self.districts
            .iter()
            .filter(|d| in_box(&d.bbox, x, z))
            .find_map(|d| d.passage_room(x, z, margin))
    }

    /// Is this point in a tunnel people cut (or within `margin` metres of
    /// its floor)? Its walls are worked rock.
    pub fn in_made_passage(&self, x: f32, z: f32, margin: f32) -> bool {
        self.districts.iter().any(|d| {
            in_box(&d.bbox, x, z) && d.passage_kind_at(x, z, margin) == Some(PassageKind::Made)
        })
    }

    /// How sheltered the ground is, 0..1: under a district's tall scarps,
    /// on their talus and in their clefts, where woods grow out of the wind.
    pub fn shelter_at(&self, x: f32, z: f32) -> f32 {
        self.districts
            .iter()
            .filter(|d| in_box(&d.bbox, x, z))
            .map(|d| d.sample(x, z).shelter)
            .fold(0.0, f32::max)
    }

    /// How dark the floor of a district's gorge is, 0..1: 1 where the sun
    /// never reaches it, so no tree grows there, only what lives in shade.
    pub fn gorge_shade(&self, x: f32, z: f32) -> f32 {
        self.districts
            .iter()
            .filter(|d| in_box(&d.bbox, x, z))
            .map(|d| d.sample(x, z).shade)
            .fold(0.0, f32::max)
    }

    /// How much of a district's rock is bare at (x, z), 0..1: all of it at
    /// a wall's lip (within [`LIP_REACH_M`] of a drop, which also holds the
    /// cliff's paint on a coarse far paint map), at a wall's very foot and
    /// under a passage's roof; patches of it where it lies flat under the
    /// open sky. Turf takes the rest: a bench or the floor of a way up, a
    /// band of level white, read from a top as poured concrete (the round
    /// of views of 2026-12-19). 1 outside every district. `h` is the
    /// land's height there.
    pub fn bare_share(&self, x: f32, z: f32, h: f32) -> f32 {
        if !self.districts.iter().any(|d| in_box(&d.bbox, x, z)) || self.on_passage(x, z, 2.0) {
            return 1.0;
        }
        let around = |e: f32| {
            [(e, 0.0), (-e, 0.0), (0.0, e), (0.0, -e)].map(|(dx, dz)| self.height(x + dx, z + dz) - h)
        };
        let drop = around(LIP_REACH_M).into_iter().fold(0.0, |d: f32, step| d.max(-step));
        let rise = around(FOOT_REACH_M).into_iter().fold(0.0, f32::max);
        let wall = smoothstep(2.5, 6.0, drop).max(smoothstep(1.5, 4.0, rise));
        let patch = fbm2(self.map.seed ^ 0xBA2E, x / 11.0, z / 11.0, 3) * 0.5 + 0.5;
        wall.max(FLAT_BARE[0] + (FLAT_BARE[1] - FLAT_BARE[0]) * smoothstep(0.55, 0.8, patch))
    }

    /// [`Self::landform_at`] and how much the cliff paint reaches over the
    /// lip and down onto the talus head there, 0..1, so a coarse paint map
    /// (6 m far off) still holds it on the face.
    fn landform_face(&self, region: usize, x: f32, z: f32) -> Option<(LandformSample, f32)> {
        let mut out: Option<(LandformSample, f32)> = None;
        for d in self.districts.iter().filter(|d| d.region == region) {
            if in_box(&d.bbox, x, z) {
                out = Some((d.sample(x, z).into(), 0.0));
            }
        }
        for f in self.mesas.iter().filter(|f| f.region == region) {
            let s = if in_box(&f.bbox, x, z) {
                self.landform(f, x, z)
            } else {
                LandformSample::default()
            };
            let face = if s.edge_m.is_finite() {
                let e = s.edge_m;
                smoothstep(-(f.cliff_m + 9.0), -(f.cliff_m + 4.0), e)
                    * (1.0 - smoothstep(1.0, 4.0, e))
            } else {
                0.0
            };
            out = Some(match out {
                None => (s, face),
                Some((o, of)) => (
                    LandformSample {
                        rise: o.rise + s.rise,
                        cliff: o.cliff.max(s.cliff),
                        talus: o.talus.max(s.talus),
                        top: o.top.max(s.top),
                        edge_m: o.edge_m.max(s.edge_m),
                    },
                    of.max(face),
                ),
            });
        }
        out
    }

    /// The landforms' last steps, before the water and roads, which read
    /// the land: the mesas cut back into slopes round town gates, then the
    /// mini mesas on the gentle land the mesas, relief and ridges leave, and
    /// the volcanoes over it all.
    fn finish_landforms(&mut self, own: &[(usize, Vec<f32>)]) {
        let eased: Vec<Vec<EaseRaster>> = self
            .mesas
            .iter()
            .map(|f| {
                let slope = self.recipes.recipes[f.region]
                    .as_ref()
                    .and_then(|r| r.mesas.as_ref())
                    .map_or(1.0, |m| m.ease_slope);
                f.gates
                    .iter()
                    .map(|g| self.bake_ease(f, *g, slope))
                    .collect()
            })
            .collect();
        for (f, e) in self.mesas.iter_mut().zip(eased) {
            f.eased = e;
        }
        // The districts stand on the land so far, one after the other.
        for (ri, w) in own {
            let spec = self.recipes.recipes[*ri]
                .as_ref()
                .and_then(|r| r.district.clone());
            if let Some(d) = spec.and_then(|spec| District::bake(self, *ri, &spec, w)) {
                self.districts.push(d);
            }
        }
        country::bake(self);
        let minis = self.mini_fields(own);
        self.mesas.extend(minis);
        self.raise_volcanoes();
        self.raise_reefs();
        self.plant_forests();
        self.fill_lagoons();
        self.raise_arches();
        self.raise_valleys();
    }

    /// Bake where each region's mini mesas may rise: as its mesas' field,
    /// then clear of every place and placed thing, and off land steeper than
    /// their `max_slope` or under a mesa (on a lattice of 32 m or more, so
    /// hills count, not knolls).
    fn mini_fields(&self, own: &[(usize, Vec<f32>)]) -> Vec<MesaField> {
        let mut out = vec![];
        for (ri, w) in own {
            if !self.recipes.minis.get(*ri).is_some_and(|m| m.is_some()) {
                continue;
            }
            let Some(spec) = self
                .recipes
                .recipes
                .get(*ri)
                .and_then(|r| r.as_ref())
                .and_then(|r| r.mini_mesas.as_ref())
            else {
                continue;
            };
            let mut f = mesa_field(&self.map, &self.grid, &self.coast, *ri, w, spec, true);
            let lattice = self.keep_minis_clear(&mut f, spec);
            self.keep_whole_buttes(&mut f, &lattice);
            out.push(f);
        }
        out
    }

    /// Keep a mini mesa field's buttes whole: each butte with its talus
    /// apron (a connected patch of the unbiased landform) stands where all
    /// of it lies on open land and its top is more than a sliver, and is
    /// gone otherwise, so none is cut into a strip along a road or a slope.
    /// Each stands at the mean of `lattice` (the smoothed land) under its top.
    fn keep_whole_buttes(&self, f: &mut MesaField, lattice: &BaseLattice) {
        let Some(Some(lf)) = self.recipes.minis.get(f.region) else {
            return;
        };
        let g = &self.grid;
        let n = g.nx * g.nz;
        let open = |b: f32| b > CLEAR_BIAS + 0.01;
        // 1 under a butte or its apron, 2 on its top; only on open cells.
        let mut cover = vec![0u8; n];
        for (k, c) in cover.iter_mut().enumerate() {
            if !open(f.bias[k]) {
                continue;
            }
            let (x, z) = (
                g.x0 + (k % g.nx) as f32 * g.cell,
                g.z0 + (k / g.nx) as f32 * g.cell,
            );
            let s = lf.sample(x, z, &|_, _| 0.0);
            if s.top > 0.5 {
                *c = 2;
            } else if s.rise > 0.05 || s.talus > 0.02 {
                *c = 1;
            }
        }
        let [bx0, bz0, bx1, bz1] = f.bbox;
        let i0 = ((bx0 - g.x0) / g.cell).floor().max(0.0) as usize;
        let j0 = ((bz0 - g.z0) / g.cell).floor().max(0.0) as usize;
        let bnx = (((bx1 - g.x0) / g.cell).ceil() as usize + 1).min(g.nx).saturating_sub(i0);
        let bnz = (((bz1 - g.z0) / g.cell).ceil() as usize + 1).min(g.nz).saturating_sub(j0);
        let mut buttes = Buttes {
            i0,
            j0,
            nx: bnx,
            nz: bnz,
            id: vec![0; bnx * bnz],
            level: vec![],
        };
        let mut seen = vec![false; n];
        let mut stack = vec![];
        let mut patch = vec![];
        for start in 0..n {
            if cover[start] == 0 || seen[start] {
                continue;
            }
            seen[start] = true;
            stack.push(start);
            patch.clear();
            let (mut ok, mut top) = (true, 0usize);
            while let Some(k) = stack.pop() {
                patch.push(k);
                top += usize::from(cover[k] == 2);
                ok &= f.bias[k] > -0.95;
                let (i, j) = (k % g.nx, k / g.nx);
                let nbs = [
                    (i > 0).then(|| k - 1),
                    (i + 1 < g.nx).then(|| k + 1),
                    (j > 0).then(|| k - g.nx),
                    (j + 1 < g.nz).then(|| k + g.nx),
                ];
                for m in nbs {
                    let Some(m) = m else {
                        ok = false;
                        continue;
                    };
                    // Running onto land it may not stand on.
                    if !open(f.bias[m]) {
                        ok = false;
                    }
                    if cover[m] != 0 && !seen[m] {
                        seen[m] = true;
                        stack.push(m);
                    }
                }
            }
            if ok && top >= 4 {
                let (mut sum, mut count) = (0.0, 0.0);
                for &k in &patch {
                    let (i, j) = (k % g.nx, k / g.nx);
                    if cover[k] == 2 {
                        let at = (g.x0 + i as f32 * g.cell, g.z0 + j as f32 * g.cell);
                        if let Some(h) = lattice.sample(at.0, at.1) {
                            sum += h;
                            count += 1.0;
                        }
                    }
                    if (i0..i0 + bnx).contains(&i) && (j0..j0 + bnz).contains(&j) {
                        let id = buttes.level.len() as u32 + 1;
                        buttes.id[(j - j0) * bnx + i - i0] = id;
                    }
                }
                buttes.level.push(if count > 0.0 { sum / count } else { f32::NAN });
            }
        }
        f.buttes = Some(buttes);
        f.bias = vec![];
    }

    /// Lower a mini mesa field's bias round places, placed things, steep
    /// land and mesas; the smoothed land under it.
    fn keep_minis_clear(&self, f: &mut MesaField, spec: &recipes::MesaSpec) -> BaseLattice {
        self.minis_clear_of_places(f, spec.clear_m);
        self.minis_off_districts(f, spec.clear_m);
        let (lattice, steep) = self.land_under_minis(f);
        self.minis_off_steep_land(f, spec, &lattice, &steep);
        lattice
    }

    /// No mini mesa stands on a district's blocks or within `clear` of
    /// them: the district is the landform there. (On a bench of the
    /// Suncoast's chalk the 7 m buttes stood in a row, flat-topped, a line
    /// of bunkers seen from the rim above: the round of views of 2026-12-19.)
    fn minis_off_districts(&self, f: &mut MesaField, clear: f32) {
        let g = &self.grid;
        let raised = |x: f32, z: f32| {
            let on = |x: f32, z: f32| {
                self.districts
                    .iter()
                    .any(|d| in_box(&d.bbox, x, z) && d.sample(x, z).rise > 0.5)
            };
            on(x, z) || [(clear, 0.0), (-clear, 0.0), (0.0, clear), (0.0, -clear)]
                .iter()
                .any(|(dx, dz)| on(x + dx, z + dz))
        };
        for (k, b) in f.bias.iter_mut().enumerate() {
            if *b <= CLEAR_BIAS + 0.01 {
                continue;
            }
            let (x, z) = (g.x0 + (k % g.nx) as f32 * g.cell, g.z0 + (k / g.nx) as f32 * g.cell);
            if raised(x, z) {
                *b = CLEAR_BIAS;
            }
        }
    }

    /// Lower a mini mesa field's bias round every place and placed thing.
    fn minis_clear_of_places(&self, f: &mut MesaField, clear: f32) {
        let g = &self.grid;
        let fade = clear;
        let open = |b: f32| b > CLEAR_BIAS + 0.01;
        // Round a point: every grid cell within its reach.
        let away_from = |bias: &mut Vec<f32>, at: P2, near: f32| {
            let reach = near + fade;
            let i0 = (((at[0] - reach - g.x0) / g.cell).floor().max(0.0)) as usize;
            let j0 = (((at[1] - reach - g.z0) / g.cell).floor().max(0.0)) as usize;
            let i1 = (((at[0] + reach - g.x0) / g.cell).ceil().max(0.0) as usize).min(g.nx);
            let j1 = (((at[1] + reach - g.z0) / g.cell).ceil().max(0.0) as usize).min(g.nz);
            for j in j0..j1 {
                let z = g.z0 + j as f32 * g.cell;
                for i in i0..i1 {
                    let k = j * g.nx + i;
                    if !open(bias[k]) {
                        continue;
                    }
                    let x = g.x0 + i as f32 * g.cell;
                    let d = (at[0] - x).hypot(at[1] - z);
                    let b = bias[k] - (1.0 - smoothstep(near, near + fade, d));
                    bias[k] = b.max(CLEAR_BIAS);
                }
            }
        };
        for p in &self.map.places {
            away_from(&mut f.bias, p.at, p.footprint_m.unwrap_or(30.0) + clear);
        }
        for old in self.districts.iter().flat_map(District::old_roads) {
            for at in densify(&old.line, g.cell) {
                away_from(&mut f.bias, at, clear + g.cell);
            }
        }
        for (at, r) in &self.recipes.placed {
            away_from(&mut f.bias, *at, r + clear);
        }
    }

    /// The land under a mini mesa field on a coarse lattice (32 m or more,
    /// so hills count, not knolls): smoothed heights (the level the tops
    /// stand on) and how steep it is (1 on or under a mesa).
    fn land_under_minis(&self, f: &MesaField) -> (BaseLattice, Vec<f32>) {
        let g = &self.grid;
        let [bx0, bz0, bx1, bz1] = f.bbox;
        let open = |b: f32| b > CLEAR_BIAS + 0.01;
        // How steep the land is under them, on a coarse lattice.
        let step = (g.cell * 4.0).max(32.0);
        let nx = ((bx1 - bx0) / step).ceil() as usize + 1;
        let nz = ((bz1 - bz0) / step).ceil() as usize + 1;
        let at = |i: usize, j: usize| (bx0 + i as f32 * step, bz0 + j as f32 * step);
        let mut need = vec![false; nx * nz];
        for j in 0..nz {
            for i in 0..nx {
                let (x, z) = at(i, j);
                if open(g.sample(&f.bias, x, z)) {
                    for (di, dj) in [
                        (-1i64, -1i64),
                        (0, -1),
                        (1, -1),
                        (-1, 0),
                        (0, 0),
                        (1, 0),
                        (-1, 1),
                        (0, 1),
                        (1, 1),
                    ] {
                        let (u, v) = (i as i64 + di, j as i64 + dj);
                        if (0..nx as i64).contains(&u) && (0..nz as i64).contains(&v) {
                            need[v as usize * nx + u as usize] = true;
                        }
                    }
                }
            }
        }
        let mut h = vec![f32::NAN; nx * nz];
        for k in 0..nx * nz {
            if need[k] {
                let (x, z) = at(k % nx, k / nx);
                h[k] = self.shape(x, z);
                // On or under a mesa: not for a mini mesa.
                let under = self.mesas.iter().any(|m| {
                    m.region == f.region && in_box(&m.bbox, x, z) && {
                        let s = self.landform(m, x, z);
                        s.rise > 1.0 || s.talus > 0.05
                    }
                });
                // Nor on a district's plateaus or within reach of their feet.
                let under = under
                    || self.districts.iter().any(|d| {
                        d.region == f.region && in_box(&d.bbox, x, z) && {
                            let s = d.sample(x, z);
                            s.rise > 1.0 || s.edge_m > -40.0
                        }
                    });
                if under {
                    h[k] = f32::INFINITY;
                }
            }
        }
        let steep: Vec<f32> = (0..nx * nz)
            .map(|k| {
                let (i, j) = (k % nx, k / nx);
                let hk = h[k];
                if !hk.is_finite() {
                    return 1.0;
                }
                let grad = |a: Option<usize>, b: Option<usize>| -> f32 {
                    let ha = a.map(|a| h[a]).filter(|v| v.is_finite());
                    let hb = b.map(|b| h[b]).filter(|v| v.is_finite());
                    match (ha, hb) {
                        (Some(a), Some(b)) => (b - a) / (2.0 * step),
                        (Some(a), None) => (hk - a) / step,
                        (None, Some(b)) => (b - hk) / step,
                        (None, None) => 0.0,
                    }
                };
                let gx = grad(
                    i.checked_sub(1).map(|i| j * nx + i),
                    (i + 1 < nx).then(|| j * nx + i + 1),
                );
                let gz = grad(
                    j.checked_sub(1).map(|j| j * nx + i),
                    (j + 1 < nz).then(|| (j + 1) * nx + i),
                );
                gx.hypot(gz)
            })
            .collect();
        // Wide and round, so the mesas' outlines never follow the lattice:
        // grown by a step (clear of a mesa's foot), then averaged over five.
        let pass = |v: &[f32], r: i64, max: bool| -> Vec<f32> {
            (0..nx * nz)
                .map(|k| {
                    let (i, j) = ((k % nx) as i64, (k / nx) as i64);
                    let (mut acc, mut n) = (0.0f32, 0.0f32);
                    for dj in -r..=r {
                        for di in -r..=r {
                            let (u, w) = (i + di, j + dj);
                            if (0..nx as i64).contains(&u) && (0..nz as i64).contains(&w) {
                                let x = v[w as usize * nx + u as usize];
                                acc = if max { acc.max(x) } else { acc + x };
                                n += 1.0;
                            }
                        }
                    }
                    if max {
                        acc
                    } else {
                        acc / n
                    }
                })
                .collect()
        };
        let steep = pass(&pass(&steep, 1, true), 2, false);
        // The land smoothed over three lattice steps: the level the tops
        // stand on.
        let smooth: Vec<f32> = (0..nx * nz)
            .map(|k| {
                let (i, j) = ((k % nx) as i64, (k / nx) as i64);
                let (mut sum, mut n) = (0.0, 0.0);
                for dj in -1..=1 {
                    for di in -1..=1 {
                        let (u, v) = (i + di, j + dj);
                        if (0..nx as i64).contains(&u) && (0..nz as i64).contains(&v) {
                            let hv = h[v as usize * nx + u as usize];
                            if hv.is_finite() {
                                sum += hv;
                                n += 1.0;
                            }
                        }
                    }
                }
                if h[k].is_finite() && n > 0.0 {
                    sum / n
                } else {
                    f32::NAN
                }
            })
            .collect();
        let lattice = BaseLattice {
            x0: bx0,
            z0: bz0,
            step,
            nx,
            nz,
            h: smooth,
        };
        (lattice, steep)
    }

    /// Lower a mini mesa field's bias where the land under it is steeper
    /// than its `max_slope`, and where the land eases into the patch.
    fn minis_off_steep_land(
        &self,
        f: &mut MesaField,
        spec: &recipes::MesaSpec,
        lattice: &BaseLattice,
        steep: &[f32],
    ) {
        let g = &self.grid;
        let fade = spec.clear_m;
        let [bx0, bz0, bx1, bz1] = f.bbox;
        let (step, nx, nz) = (lattice.step, lattice.nx, lattice.nz);
        let open = |b: f32| b > CLEAR_BIAS + 0.01;
        let max = spec.max_slope.max(0.01);
        for j in 0..g.nz {
            let z = g.z0 + j as f32 * g.cell;
            if z < bz0 || z > bz1 {
                continue;
            }
            for i in 0..g.nx {
                let x = g.x0 + i as f32 * g.cell;
                let k = j * g.nx + i;
                if x < bx0 || x > bx1 || !open(f.bias[k]) {
                    continue;
                }
                let (u, v) = ((x - bx0) / step, (z - bz0) / step);
                let (iu, iv) = ((u as usize).min(nx - 2), (v as usize).min(nz - 2));
                let (fu, fv) = (u - iu as f32, v - iv as f32);
                let s = |i: usize, j: usize| steep[j * nx + i];
                let a = s(iu, iv) + (s(iu + 1, iv) - s(iu, iv)) * fu;
                let b = s(iu, iv + 1) + (s(iu + 1, iv + 1) - s(iu, iv + 1)) * fu;
                let slope = a + (b - a) * fv;
                // Nor where the land eases into the authored patch.
                let patch = self.patch.as_ref().map_or(0.0, |p| {
                    1.0 - smoothstep(PATCH_EASE_M, PATCH_EASE_M + fade, p.outside(x, z))
                });
                let b = f.bias[k] - smoothstep(max * 0.6, max, slope) - patch;
                f.bias[k] = b.max(CLEAR_BIAS);
            }
        }
    }

    /// Loose sediment settles on shallow margins. Leave steep cuts to
    /// the region's rock and slope cover, even right beside the water.
    fn bank_paint(&self, x: f32, z: f32, h: f32, slope: f32) -> f32 {
        let mut bank = 1.0 - smoothstep(1.2, 2.5, h);
        if let Some(r) = self.river_at(x, z) {
            let from_edge = r.from_edge();
            let near = if r.brook {
                1.0 - smoothstep(0.5, 2.6, from_edge)
            } else {
                1.0 - smoothstep(2.0, BANK_M + 4.0, from_edge)
            };
            bank = bank.max(near * sediment(h - r.surface));
        }
        for lake in &self.lakes {
            if in_box(&lake.bbox, x, z) {
                bank = bank.max(sediment(h - lake.level));
            }
        }
        bank * (1.0 - smoothstep(0.35, 0.8, slope))
    }

    /// How much of the ground is the sea's beach, 0..1: its bed, the strand
    /// the waves run up and the dry sand behind it, up to a ragged edge where
    /// the land's own growth begins. Rivers and lakes keep their banks, and a
    /// steep face its rock.
    pub fn beach(&self, x: f32, z: f32, h: f32, slope: f32) -> f32 {
        if h > BEACH_TOP_M + 1.2 || self.grid.sample(&self.coast, x, z) > 2.0 * BEACH_REACH_M {
            return 0.0;
        }
        let inland = self.coast_distance(x, z);
        let seed = self.map.seed ^ 0xBEAC;
        let edge = BEACH_TOP_M + 0.35 * fbm2(seed, x / 31.0, z / 31.0, 2) + 0.4 * fbm2(seed ^ 0x3, x / 4.7, z / 4.7, 2);
        (1.0 - smoothstep(edge - 0.16, edge + 0.16, h - self.map.frame.sea_level_m))
            * (1.0 - smoothstep(BEACH_REACH_M, 1.4 * BEACH_REACH_M, inland))
            * (1.0 - smoothstep(0.4, 0.8, slope))
            * (1.0 - smoothstep(0.05, 0.3, self.reef(x, z, inland)))
    }

    fn road_paint(&self, x: f32, z: f32) -> (f32, f32, f32) {
        // Roads, with a verge either side.
        let mut road = 0.0;
        let mut verge = 0.0;
        let mut ruts = 0.0;
        if let Some(r) = self.road_at(x, z) {
            // Two wheel tracks a cart's gauge apart, wandering a little.
            let s = self.map.seed ^ 0x2075;
            let gauge = 0.8 + 0.1 * fbm2(s, x / 30.0, z / 30.0, 2);
            let width = 0.5 + 0.1 * fbm2(s ^ 0x3, x / 17.0, z / 17.0, 2);
            let worn = 0.6 + 0.4 * (fbm2(s ^ 0x7, x / 23.0, z / 23.0, 2) * 0.5 + 0.5);
            // (They stop where the road does: carried on by their distance to
            // it, the two would meet in a ring round its last point.)
            let there = 1.0 - smoothstep(0.0, 0.6, r.past_end_m);
            ruts = (1.0 - smoothstep(width * 0.5, width, (r.distance - gauge).abs())) * worn * there;
            let half = r.width_m * 0.5;
            road = 1.0 - smoothstep(half - 1.0, half + 0.8, r.distance);
            verge = (1.0 - smoothstep(half + 1.0, half + 3.0, r.distance)) * (1.0 - road);
        }
        if let Some((wear, wheels)) = self.road_remains(x, z) {
            if wear > road {
                road = wear;
                ruts = wheels;
                verge *= 1. - wear;
            }
        }
        (road, verge, ruts)
    }

    /// Ground paint weights outside the authored maps, over the regions'
    /// [`recipes::Palette`]: the Suncoast roles (turf, verge, soil, field,
    /// road, bank) where a region has no recipe, its own sets where it has
    /// (`roles`, from the palette), blended across borders. Sums to 1.
    pub fn paint(&self, x: f32, z: f32, roles: &[Option<[usize; recipes::ROLES]>]) -> [f32; MAX_SETS] {
        let h = self.height(x, z);
        let slope = self.slope(x, z);
        let (road, verge, ruts) = self.road_paint(x, z);
        let bank = self.bank_paint(x, z, h, slope);
        // Ragged sea-cliffs and stacks: the face within a few metres is cliff
        // all the way down to the water (a coarse paint map far off would
        // otherwise smear the shore or the heath up the face).
        let reef = reef_weight(self.grid.sample(&self.ragged, x, z));
        let sea_face = if reef > 0.0 && h < 120.0 {
            let e = 6.0;
            let d = |dx: f32, dz: f32| (self.height(x + dx, z + dz) - h).abs() / e;
            smoothstep(
                0.9,
                1.6,
                d(e, 0.0).max(d(-e, 0.0)).max(d(0.0, e)).max(d(0.0, -e)),
            ) * reef
        } else {
            0.0
        };
        // So are the rocks that stand off it.
        let sea_face = sea_face.max(smoothstep(0.05, 0.3, self.reef(x, z, self.coast_distance(x, z))));
        // Under a sea-cliff the shore is scree, not the beach's stones.
        let foot = self.sea_cliff_foot(x, z);
        let beach = self.beach(x, z, h, slope);
        let bank = bank.max(beach).min(1.0 - road).min(1.0 - sea_face).min(1.0 - foot);
        let beach = beach.min(bank);
        let rest = (1.0 - road) * (1.0 - bank);
        let mut out = [0.0f32; MAX_SETS];
        let mut cliffs = 0.0;
        for (r, w) in in_patches(self.regions_at(x, z), self.map.seed, x, z) {
            if w <= 0.0 {
                continue;
            }
            let recipe = self.recipes.recipes.get(r).and_then(|r| r.as_ref());
            match (recipe, roles.get(r).copied().flatten()) {
                (Some(rc), Some(idx)) => {
                    let g = &rc.ground;
                    // The cliff set reaches a few metres over the lip and
                    // down onto the talus head (`face`).
                    let (lf, face) = self.landform_face(r, x, z).unwrap_or_default();
                    // The slopes laid back beside a town's gate are rock:
                    // banded beds and scree, not sand.
                    let gate_rock = if rc.mesas.is_some() {
                        self.gate_ease(x, z) * smoothstep(0.05, 0.15, slope)
                    } else {
                        0.0
                    };
                    let bare = if lf.cliff > 0.0 { self.bare_share(x, z, h) } else { 1.0 };
                    let cliff = (lf.cliff * bare)
                        .max(face)
                        .max(smoothstep(g.steep[1] * 0.8, g.steep[1], slope))
                        .max(sea_face)
                        .max(gate_rock * 0.5);
                    let talus = (lf
                        .talus
                        .powf(0.7)
                        .max(smoothstep(g.steep[0], g.steep[0] * 1.3, slope))
                        .max(gate_rock)
                        .max(if rc.cuts.is_some() {
                            self.cut_talus(x, z)
                        } else {
                            0.0
                        })
                        .max(foot))
                        * (1.0 - cliff);
                    let top = (lf.top * (1.0 - cliff - talus)).max(0.0);
                    let open = (1.0 - cliff - talus - top).max(0.0);
                    // Fields on the open land, with a grass strip round them.
                    let (field, _) = self.farm_at(r, x, z);
                    let burnt = self.lava_burnt(x, z);
                    let chalk = self.figure_bare(x, z).max(burnt);
                    let lawn = if self.figure_lawn(x, z) { 0.0 } else { 1.0 };
                    let field = open * field * lawn;
                    let open = open - field;
                    let seed = self.map.seed ^ (r as u64 * 0x9E37);
                    let scrub = self.scrub_patch(g, seed, x, z) * lawn;
                    let outcrop = (self.outcrop_patch(g, seed, x, z) * lawn).max(chalk);
                    let mut role = [0.0f32; recipes::ROLES];
                    role[recipes::CLIFF] = cliff;
                    // Pale scree does not last on a volcano: it is all dark rock and ash.
                    let sooty = burnt.max(smoothstep(0.0, 0.2, self.cone_ash(x, z)));
                    role[recipes::CLIFF] += talus * sooty;
                    role[recipes::TALUS] = talus * (1.0 - sooty);
                    role[recipes::TOP] = top + open * outcrop;
                    let soft = open * (1.0 - outcrop);
                    // Wet hollows lie in the bank set.
                    let wet = soft * self.wet_in(r, x, z);
                    let soft = soft - wet;
                    role[recipes::SCRUB] = soft * scrub;
                    role[recipes::FLOOR] = soft * (1.0 - scrub);
                    role[recipes::BANK] = wet;
                    role[recipes::FIELD] = field;
                    if let Some(spec) = &g.slope_cover {
                        // Transfer rock only, before roads, shores and town
                        // surfaces take their usual priority.
                        let cover = Self::slope_cover(spec, seed, x, z, h, slope)
                            * (1. - gate_rock) * (1. - sea_face);
                        role[recipes::SLOPE_COVER] = (cliff + talus) * cover;
                        role[recipes::CLIFF] *= 1. - cover;
                        role[recipes::TALUS] *= 1. - cover;
                    }
                    if role[recipes::CLIFF] > 0. {
                        if let Some(spec) = &rc.relief {
                            let rock = crag(spec, relief_seed(self.map.seed, r), x, z, h);
                            let worn = role[recipes::CLIFF] * rock.weathering;
                            role[recipes::CLIFF] -= worn;
                            role[recipes::TOP] += worn;
                        }
                    }
                    for v in role.iter_mut() {
                        *v *= rest * (1.0 - verge);
                    }
                    role[recipes::VERGE] = verge * rest;
                    let rut = if g.ruts.is_some() { road * ruts } else { 0.0 };
                    role[recipes::ROAD] = road - rut;
                    role[recipes::RUTS] = rut;
                    role[recipes::BANK] += bank - beach;
                    role[recipes::BEACH] = beach;
                    cliffs += std::mem::take(&mut role[recipes::CLIFF]) * w;
                    for (k, v) in role.iter().enumerate() {
                        out[idx[k]] += v * w;
                    }
                }
                _ => {
                    for (k, v) in self
                        .suncoast_paint(r, x, z, slope, [road, verge, bank, rest])
                        .iter()
                        .enumerate()
                    {
                        out[k] += v * w;
                    }
                }
            }
        }
        self.one_rock(&mut out, cliffs, x, z, roles);
        self.coral_paint(&mut out, x, z, roles);
        self.lagoon_paint(&mut out, x, z, roles);
        let sum: f32 = out.iter().sum();
        out.map(|v| v / sum.max(1e-6))
    }

    /// A wall is one rock. Turf, scree and roads blend from region to region
    /// over hundreds of metres, in patches ([`in_patches`]); but a district
    /// or a mesa stands in its own rock (its blocks, its beds in the air, its
    /// fallen stone), and a wall painted as 43 parts chalk and 56 parts of
    /// the neighbour's shore rock is neither. So the regions' cliff paint
    /// (`cliffs`: how much in all) goes to the set of the region that raised
    /// the rock ([`Self::raised_by`]); on other steep ground nearly all of it
    /// to the heaviest region's ([`mostly_one`]), as the blocks there are.
    fn one_rock(
        &self,
        out: &mut [f32; MAX_SETS],
        cliffs: f32,
        x: f32,
        z: f32,
        roles: &[Option<[usize; recipes::ROLES]>],
    ) {
        if cliffs <= 0.0 {
            return;
        }
        let set = |region: usize| roles.get(region).copied().flatten().map(|idx| idx[recipes::CLIFF]);
        if let Some(own) = self.raised_by(x, z).and_then(set) {
            out[own] += cliffs;
            return;
        }
        let rocks: Vec<_> = (self.regions_at(x, z).into_iter())
            .filter(|(_, w)| *w > 0.0)
            .filter_map(|(r, w)| Some((set(r)?, w)))
            .collect();
        mostly_one(&rocks).for_each(|(layer, share)| out[layer] += cliffs * share);
    }

    /// The placeholder paint of a region without a recipe, in the Suncoast
    /// roles: turf, bare soil where the region is dry and on steep ground.
    fn suncoast_paint(&self, region: usize, x: f32, z: f32, slope: f32, rvb: [f32; 4]) -> [f32; 6] {
        let [road, verge, bank, rest] = rvb;
        let dry = self.map.regions[region].look.dry;
        let n = fbm2(self.map.seed ^ 0x501, x / 45.0, z / 45.0, 3) * 0.5 + 0.5;
        let soil =
            (smoothstep(1.0 - dry, 1.0 - dry + 0.25, n) + smoothstep(0.45, 0.8, slope)).min(1.0);
        let mut w = [0.0f32; 6];
        w[4] = road;
        w[5] = bank;
        w[1] = verge * rest;
        w[2] = soil * rest * (1.0 - verge);
        w[0] = (rest - w[1] - w[2]).max(0.0);
        w
    }

    // ------------------------------------------------------------ routes

    /// The way along the roads from one point to another (shortest over the
    /// road network; roads join where they come within 25 m), as the road
    /// lines' points from the nearest road point to each end.
    pub fn route(&self, from: P2, to: P2) -> Option<Vec<P2>> {
        use std::cmp::Ordering;
        use std::collections::BinaryHeap;
        let mut nodes: Vec<P2> = vec![];
        let mut start = vec![];
        for r in &self.roads {
            start.push(nodes.len());
            nodes.extend_from_slice(&r.line);
        }
        let mut edges: Vec<Vec<(usize, f32)>> = vec![vec![]; nodes.len()];
        let d = |a: P2, b: P2| flat::dist(a, b);
        for (ri, r) in self.roads.iter().enumerate() {
            for k in 1..r.line.len() {
                let (a, b) = (start[ri] + k - 1, start[ri] + k);
                let w = d(nodes[a], nodes[b]);
                edges[a].push((b, w));
                edges[b].push((a, w));
            }
        }
        for ri in 0..self.roads.len() {
            for rj in ri + 1..self.roads.len() {
                for (a, pa) in self.roads[ri].line.iter().enumerate() {
                    for (b, pb) in self.roads[rj].line.iter().enumerate() {
                        let w = d(*pa, *pb);
                        if w < 25.0 {
                            edges[start[ri] + a].push((start[rj] + b, w));
                            edges[start[rj] + b].push((start[ri] + a, w));
                        }
                    }
                }
            }
        }
        let nearest =
            |p: P2| (0..nodes.len()).min_by(|&a, &b| d(nodes[a], p).total_cmp(&d(nodes[b], p)));
        let (s, t) = (nearest(from)?, nearest(to)?);
        #[derive(PartialEq)]
        struct Q(f32, usize);
        impl Eq for Q {}
        impl PartialOrd for Q {
            fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for Q {
            fn cmp(&self, o: &Self) -> Ordering {
                o.0.total_cmp(&self.0)
            }
        }
        let mut dist = vec![f32::MAX; nodes.len()];
        let mut prev = vec![usize::MAX; nodes.len()];
        let mut heap = BinaryHeap::new();
        dist[s] = 0.0;
        heap.push(Q(0.0, s));
        while let Some(Q(dn, n)) = heap.pop() {
            if n == t {
                break;
            }
            if dn > dist[n] {
                continue;
            }
            for &(m, w) in &edges[n] {
                if dn + w < dist[m] {
                    dist[m] = dn + w;
                    prev[m] = n;
                    heap.push(Q(dist[m], m));
                }
            }
        }
        if dist[t] == f32::MAX {
            return None;
        }
        let mut path = vec![nodes[t]];
        let mut n = t;
        while n != s {
            n = prev[n];
            path.push(nodes[n]);
        }
        path.reverse();
        Some(path)
    }

    // ------------------------------------------------------------ baking

    fn bake_lakes(&mut self) {
        let mut lakes = vec![];
        for l in &self.map.lakes {
            lakes.push(LakeShape {
                id: l.id.clone(),
                bbox: bbox(&l.outline, LAKE_LIP_M + 2.0),
                outline: l.outline.clone(),
                level: l.level_m,
                depth_m: l.depth_m,
                island: l.island.as_ref().map(|i| (i.at, i.radius_m)),
            });
        }
        self.lakes = lakes;
    }

    /// The surface each lake's shore allows: a little under the lowest
    /// ground round it (the map's `level_m` should agree; a test holds it).
    pub fn lake_level_from_land(&self, lake: usize) -> f32 {
        let l = &self.lakes[lake];
        densify(&l.outline, STEP_M)
            .iter()
            .map(|p| self.shored(p[0], p[1]))
            .fold(f32::MAX, f32::min)
            - 0.6
    }

    fn bake_rivers(&mut self) {
        // Rivers ending in another river come after it.
        let mut order: Vec<usize> = (0..self.map.rivers.len()).collect();
        let ends_in = |i: usize| -> Option<usize> {
            let r = &self.map.rivers[i];
            let mouth = *r.line.last()?;
            self.map
                .rivers
                .iter()
                .position(|o| o.id != r.id && polyline_distance(&o.line, mouth, false) < o.width_m)
        };
        order.sort_by_key(|&i| ends_in(i).is_some());
        let mut rivers: Vec<Option<RiverLine>> = (0..self.map.rivers.len()).map(|_| None).collect();
        for &i in &order {
            let r = &self.map.rivers[i];
            let mut line = densify(&r.line, STEP_M);
            let lake_of = |p: P2| {
                self.lakes
                    .iter()
                    .position(|l| in_box(&l.bbox, p[0], p[1]) && inside(&l.outline, p))
            };
            let mut surface = Vec::with_capacity(line.len());
            let mut in_lake = Vec::with_capacity(line.len());
            // A river that leaves a lake starts at its surface.
            let from_lake = line.first().and_then(|s| {
                self.lakes.iter().find(|l| {
                    in_box(&l.bbox, s[0], s[1]) && polyline_distance(&l.outline, *s, true) < 60.0
                })
            });
            let mut prev = from_lake.map_or(f32::MAX, |l| l.level);
            for (k, p) in line.iter().enumerate() {
                let lake = lake_of(*p);
                let ground = match lake {
                    Some(li) => self.lakes[li].level,
                    None => self.river_ground(&line, k, r.width_m) - if k == 0 { 1.0 } else { BANK_RISE + 0.4 },
                };
                prev = prev.min(ground);
                surface.push(prev);
                in_lake.push(lake.is_some());
            }
            // The mouth: a lake, the river it joins, or the sea.
            let mouth = *line.last().unwrap_or(&[0.0, 0.0]);
            let into_lake = self
                .lakes
                .iter()
                .find(|l| in_box(&l.bbox, mouth[0], mouth[1]) && inside(&l.outline, mouth))
                .map(|l| l.level);
            let end = match ends_in(i).and_then(|j| rivers[j].as_ref()) {
                _ if into_lake.is_some() => into_lake.unwrap_or(0.0),
                Some(o) => {
                    let m = *line.last().unwrap_or(&[0.0, 0.0]);
                    let k = (0..o.line.len())
                        .min_by(|&a, &b| {
                            let da = flat::dist(o.line[a], m);
                            let db = flat::dist(o.line[b], m);
                            da.total_cmp(&db)
                        })
                        .unwrap_or(0);
                    o.surface[k]
                }
                None => self.map.frame.sea_level_m,
            };
            for s in &mut surface {
                *s = s.max(end);
            }
            // (Only a river that reaches the sea: one that ends on land
            // keeps the land's own fall.)
            let at_sea = self.coast_distance(mouth[0], mouth[1]) < r.width_m;
            let sea_outlet =
                into_lake.is_none() && ends_in(i).is_none() && at_sea && line.len() >= 2;
            if sea_outlet {
                graded_to_mouth(&line, &mut surface, end, MOUTH_GRADE);
                // A short river may have no sample at COAST_FALL_M.
                *surface.last_mut().unwrap() = end;
                line.push(self.offshore(line[line.len() - 2], mouth, r.width_m));
                surface.push(end);
                in_lake.push(false);
            }
            let fords: Vec<_> = self
                .map
                .roads
                .iter()
                .flat_map(|road| {
                    road.crossings
                        .iter()
                        .filter(|c| c.river == r.id && c.kind == "ford")
                        .map(|c| (c.at, road.width_m + 8.0 + STEP_M))
                })
                .collect();
            let incision = rapid_cut(&line, &mut surface, r.depth_m, |k| {
                in_lake[k]
                    || fords
                        .iter()
                        .any(|&(p, radius)| flat::dist(line[k], p) <= radius)
            });
            rivers[i] = Some(RiverLine {
                incision,
                sea_outlet,
                brook: false,
                axis: line.clone(),
                reach: vec![Reach::plain(r.width_m, r.depth_m); line.len()],
                id: r.id.clone(),
                line,
                surface,
                in_lake,
                width_m: r.width_m,
                depth_m: r.depth_m,
                valley_m: r.valley_m,
            });
        }
        let mut rivers: Vec<RiverLine> = rivers.into_iter().flatten().collect();
        let mut valleys = Buckets::new(self.map.bounds, 128.0);
        let mut courses = Buckets::new(self.map.bounds, 128.0);
        for (i, r) in rivers.iter_mut().enumerate() {
            let reach = (r.valley_m * 0.5).max(r.width_m * 0.65 + BANK_M + 4.0) + 2.0;
            valleys.add(i as u16, &r.axis, reach);
            let id = r.id.clone();
            r.course(self.map.seed ^ (i as u64 + 1) << 32, |p| self.river_calm(&id, p));
            courses.add(i as u16, &r.line, reach);
        }
        self.rivers = rivers;
        self.valley_index = valleys;
        self.river_index = courses;
    }

    /// The land a river of this width can lie in at point `k` of its line:
    /// the lowest across its bed and banks, so that along a hillside it
    /// cuts into the hill and does not stand over the lower side behind a
    /// dam. (Never much below its middle: past that a low bank is raised.)
    /// A settlement levels its own ground, so there the middle counts.
    fn river_ground(&self, line: &[P2], k: usize, width: f32) -> f32 {
        const DEEPEST_M: f32 = 3.0;
        let [x, z] = line[k];
        let middle = self.shored(x, z);
        let in_town = |q: &Place| {
            q.kind == "settlement"
                && q.footprint_m.is_some_and(|r| flat::dist(q.at, line[k]) < r * 1.15)
        };
        if self.map.places.iter().any(in_town) {
            return middle;
        }
        let [ax, az] = rivers::across(line, k);
        let side = 0.5 * width + BANK_M;
        [side, side + 14.0]
            .into_iter()
            .flat_map(|d| [d, -d])
            .map(|d| self.shored(x + ax * d, z + az * d))
            .fold(middle, f32::min)
            .max(middle - DEEPEST_M)
    }

    /// Reach beyond the bank and the shelf in front of it. Follow the
    /// current where possible, turning toward deeper water if the last
    /// bend was parallel to shore. Evaluated once per sea-bound river.
    fn offshore(&self, from: P2, mouth: P2, width: f32) -> P2 {
        let reach = 2. * width + 40.;
        let theta = (mouth[1] - from[1]).atan2(mouth[0] - from[0]);
        let mut best = mouth;
        let mut best_distance = self.coast_distance(mouth[0], mouth[1]);
        for turn in [
            0., 30., -30., 60., -60., 90., -90., 120., -120., 150., -150., 180.,
        ] {
            let (s, c) = (theta + f32::to_radians(turn)).sin_cos();
            let p = [mouth[0] + reach * c, mouth[1] + reach * s];
            let d = self.coast_distance(p[0], p[1]);
            if d < -width.max(32.) {
                return p;
            }
            if d < best_distance {
                best = p;
                best_distance = d;
            }
        }
        best
    }

    /// Where a road bridge stands: the road's crossing of the river, and the
    /// stretch of the road (arc lengths along `line`) over the river's cut
    /// channel and a seat onto the road each side, with the highest water
    /// and the deepest bed under a deck `width` wide.
    fn bridge_span(&self, line: &[P2], river: usize, at: P2, width: f32) -> Option<Span> {
        let rv = &self.rivers[river];
        // The real crossing nearest the map's mark (the mark is a hint).
        let crossing = crate::world::crossings(line, &rv.line)
            .into_iter()
            .min_by(|a, b| {
                let d = |p: &P2| flat::dist(p, at);
                d(a).total_cmp(&d(b))
            })
            .filter(|p| flat::dist(p, at) < 80.0)?;
        let arcs = arc_lengths(line);
        let total = *arcs.last()?;
        // Arc length of the crossing.
        let s0 = (1..line.len())
            .map(|i| {
                let (d, t) = seg(crossing, line[i - 1], line[i]);
                (d, arcs[i - 1] + (arcs[i] - arcs[i - 1]) * t)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        let near = |p: P2| {
            let mut best = rv.section(river, 0, 0.0, f32::MAX);
            for k in 1..rv.line.len() {
                let (d, t) = seg(p, rv.line[k - 1], rv.line[k]);
                if d < best.distance {
                    best = rv.section(river, k - 1, t, d);
                }
            }
            best
        };
        let ch = rv.width_m * 0.5;
        let cut = ch + BANK_M;
        // Walk out each way until the road has left the cut channel (on
        // every side of the deck), then a seat further.
        const STEP: f32 = 0.5;
        let mut ends = [s0, s0];
        for (k, dir) in [-1.0f32, 1.0].into_iter().enumerate() {
            let mut s = s0;
            loop {
                let p = point_at(line, s);
                let side = side_at(line, s);
                let inside = [-0.5f32, 0.0, 0.5].iter().any(|o| {
                    let q = [p[0] + side[0] * o * width, p[1] + side[1] * o * width];
                    near(q).distance < cut
                });
                if !inside || (s - s0).abs() > 200.0 || !(0.0..=total).contains(&s) {
                    break;
                }
                s += dir * STEP;
            }
            ends[k] = (s + dir * SEAT_M).clamp(0.0, total);
        }
        // Water and bed under the deck.
        let mut water = f32::MIN;
        let mut bed = f32::MAX;
        let mut under = vec![];
        let mut s = ends[0];
        while s <= ends[1] {
            let p = point_at(line, s);
            let side = side_at(line, s);
            let mut here = f32::MIN;
            for o in [-0.5f32, 0.0, 0.5] {
                let q = [p[0] + side[0] * o * width, p[1] + side[1] * o * width];
                let r = near(q);
                if r.distance < ch {
                    here = here.max(r.valley_level());
                    water = water.max(r.surface);
                    bed = bed.min(r.profile(r.depth_m));
                }
            }
            if here > f32::MIN {
                under.push((s, here));
            }
            s += STEP;
        }
        if water == f32::MIN {
            water = near(crossing).surface;
            bed = water - rv.depth_m;
            under.push((s0, water));
        }
        Some(Span {
            crossing,
            from: ends[0],
            to: ends[1],
            water,
            bed,
            under,
        })
    }

    fn bake_roads(&mut self) {
        let mut roads = vec![];
        let mut bridges: Vec<Bridge> = vec![];
        // Each road's profile before its bridges raised it.
        let mut graded: Vec<Vec<f32>> = vec![];
        for r in &self.map.roads {
            // A wound road already has its points at most a step apart, on
            // the drawn road's own points where it keeps its line.
            let line = if r.wind_m > 0.0 { r.line.clone() } else { densify(&r.line, STEP_M) };
            // Over a lake the road runs on an earthen causeway above the water.
            let raw: Vec<f32> = line
                .iter()
                .map(|p| {
                    let h = self.padded(p[0], p[1]);
                    match self.lakes.iter().find(|l| {
                        in_box(&l.bbox, p[0], p[1])
                            && polyline_distance(&l.outline, *p, true) < 12.0
                            || in_box(&l.bbox, p[0], p[1]) && inside(&l.outline, *p)
                    }) {
                        Some(l) => h.max(l.level + 0.9),
                        None => h,
                    }
                })
                .collect();
            let mut profile = grade(&line, &raw, max_grade(&r.class));
            graded.push(profile.clone());
            let river_of = |id: &str| self.rivers.iter().position(|v| v.id == id);
            // Bridges: the road is raised to each deck (ramps at its grade,
            // so its own fill carries it), and the deck runs from road to
            // road across the river's cut channel. Its ends are the road.
            let width = r.width_m + 1.0;
            for c in r.crossings.iter().filter(|c| c.kind == "bridge") {
                let Some(ri) = river_of(&c.river) else {
                    continue;
                };
                let Some(span) = self.bridge_span(&line, ri, c.at, width) else {
                    continue;
                };
                raise_to_deck(
                    &line,
                    &mut profile,
                    &span,
                    max_grade(&r.class),
                    c.clearance_m
                        .unwrap_or(DECK_CLEARANCE_M)
                        .max(DECK_CLEARANCE_M),
                );
                // The deck: the road's own points between the two ends.
                let arcs = arc_lengths(&line);
                let mut deck = vec![point_at(&line, span.from)];
                for (k, s) in arcs.iter().enumerate() {
                    if *s > span.from + 0.5 && *s < span.to - 0.5 {
                        deck.push(line[k]);
                    }
                }
                deck.push(point_at(&line, span.to));
                bridges.push(Bridge {
                    road: roads.len(),
                    river: ri,
                    name: c.name.clone(),
                    crossing: span.crossing,
                    deck: deck.into_iter().map(|p| [p[0], 0.0, p[1]]).collect(),
                    width_m: width,
                    water: span.water,
                    bed: span.bed,
                    channel_m: self.rivers[ri].width_m * 0.5 + BANK_M,
                    bounds: [0.0; 4],
                });
            }
            roads.push(RoadLine {
                id: r.id.clone(),
                class: r.class.clone(),
                line,
                profile,
                width_m: r.width_m,
                fords: r
                    .crossings
                    .iter()
                    .filter(|c| c.kind == "ford")
                    .map(|c| c.at)
                    .collect(),
                bridges: r
                    .crossings
                    .iter()
                    .filter(|c| c.kind == "bridge")
                    .filter_map(|c| Some((c.at, river_of(&c.river)?)))
                    .collect(),
            });
        }
        carry_raises(&mut roads, &graded, self.map.bounds);
        // The deck lies on its road as finally raised.
        for b in &mut bridges {
            let r = &roads[b.road];
            for e in &mut b.deck {
                e[1] = height_on(r, [e[0], e[2]]);
            }
            b.bounds = b.reach();
        }
        let mut idx = Buckets::new(self.map.bounds, 128.0);
        for (i, r) in roads.iter().enumerate() {
            idx.add(i as u16, &r.line, r.width_m * 0.5 + 1.0 + CUT_REACH_M + 2.0);
        }
        self.roads = roads;
        self.road_index = idx;
        // Two roads that share a crossing share its bridge (the wider one's).
        let mut kept: Vec<Bridge> = vec![];
        for b in bridges {
            match kept
                .iter_mut()
                .find(|k| k.river == b.river && flat::dist(k.crossing, b.crossing) < 15.0)
            {
                Some(k) if b.width_m > k.width_m => *k = b,
                Some(_) => {}
                None => kept.push(b),
            }
        }
        self.bridges = kept;
    }
}

/// The farthest a deep road cut or fill lays its sides back, metres.
const CUT_REACH_M: f32 = 45.0;

/// How far a road's cut or fill reaches past its edge.
/// Bake where a region's landform may rise ([`MesaField`]): the region's
/// own weight (it fades out well inside the border), and clear ground round
/// roads, rivers, lakes, places and the coast.
fn mesa_field(
    map: &WorldMap,
    grid: &Grid,
    coast: &[f32],
    region: usize,
    w: &[f32],
    spec: &recipes::MesaSpec,
    mini: bool,
) -> MesaField {
    let r = &map.regions[region];
    let pts: Vec<P2> = r.outline.iter().flatten().copied().collect();
    let bbox = bbox(&pts, 50.0);
    let clear = spec.clear_m;
    // Over a wide fade, so the mesas' own outlines bend away from what they
    // keep clear of: a road runs along a canyon floor, not through a trench.
    // Mini mesas stand alone on open land: a narrower fade, and nearer the
    // region's edge (its neighbour has its own).
    let fade = if mini { clear } else { clear * 3.0 };
    let inside = if mini { [0.25, 0.5] } else { [0.5, 0.85] };
    let away = |d: f32, near: f32| -(1.0 - smoothstep(near, near + fade, d));
    let roads: Vec<(&[P2], f32)> = map
        .roads
        .iter()
        .map(|r| (r.line.as_slice(), r.width_m * 0.5 + clear))
        .collect();
    let rivers: Vec<(&[P2], f32)> = map
        .rivers
        .iter()
        .map(|r| (r.line.as_slice(), r.valley_m * 0.5 + clear))
        .collect();
    let mut bias = vec![CLEAR_BIAS; grid.len()];
    // The grid cells over the box, and which of them the region holds.
    let i0 = (((bbox[0] - grid.x0) / grid.cell).ceil().max(0.0) as usize).min(grid.nx);
    let i1 = (((bbox[2] - grid.x0) / grid.cell).floor().max(-1.0) as isize + 1)
        .clamp(0, grid.nx as isize) as usize;
    let j0 = (((bbox[1] - grid.z0) / grid.cell).ceil().max(0.0) as usize).min(grid.nz);
    let j1 = (((bbox[3] - grid.z0) / grid.cell).floor().max(-1.0) as isize + 1)
        .clamp(0, grid.nz as isize) as usize;
    let (bw, bh) = (i1.saturating_sub(i0), j1.saturating_sub(j0));
    let at = |i: usize, j: usize| {
        [
            grid.x0 + i as f32 * grid.cell,
            grid.z0 + j as f32 * grid.cell,
        ]
    };
    for j in j0..j1 {
        for i in i0..i1 {
            let k = j * grid.nx + i;
            let b = CLEAR_BIAS * (1.0 - smoothstep(inside[0], inside[1], w[k]));
            if b > CLEAR_BIAS + 0.01 {
                let p = at(i, j);
                bias[k] = b + away(coast[k], clear * 2.0);
                for pl in &map.places {
                    // Towns and camps stand on open ground; hunting grounds
                    // (a gulch, the flats) are the land itself.
                    let built = pl.ground == "pad" || pl.ground == FLOODED || pl.size.is_some();
                    let near = pl.footprint_m.unwrap_or(30.0) * if built { 1.1 } else { 0.3 };
                    bias[k] += away(flat::dist(pl.at, p), near);
                }
            }
        }
    }
    // Each road, river and lake: its nearest distance over the cells its
    // fade reaches, segment by segment, then its term (as summing
    // `away(polyline_distance)` over every cell, without the far cells).
    let lakes: Vec<(&[P2], f32)> = map
        .lakes
        .iter()
        .map(|l| (l.outline.as_slice(), clear))
        .collect();
    let mut near_d = vec![f32::MAX; bw * bh];
    let mut touched: Vec<usize> = vec![];
    for (closed, (line, near)) in roads
        .iter()
        .chain(rivers.iter())
        .map(|l| (false, l))
        .chain(lakes.iter().map(|l| (true, l)))
    {
        let reach = near + fade;
        let n = line.len();
        let segs = if closed && n > 2 {
            n
        } else {
            n.saturating_sub(1)
        };
        for s in 0..segs {
            let (a, b) = (line[s], line[(s + 1) % n]);
            let lo = |u: f32, v: f32, o: f32, c: f32, m: usize| {
                (((u.min(v) - reach - o) / c).floor().max(0.0) as usize).min(m)
            };
            let hi = |u: f32, v: f32, o: f32, c: f32, m: usize| {
                (((u.max(v) + reach - o) / c).ceil().max(0.0) as usize + 1).min(m)
            };
            let (ja, jb) = (
                lo(a[1], b[1], grid.z0, grid.cell, j1).max(j0),
                hi(a[1], b[1], grid.z0, grid.cell, j1),
            );
            let (ia, ib) = (
                lo(a[0], b[0], grid.x0, grid.cell, i1).max(i0),
                hi(a[0], b[0], grid.x0, grid.cell, i1),
            );
            for j in ja..jb {
                for i in ia..ib {
                    if bias[j * grid.nx + i] <= CLEAR_BIAS + 0.01 {
                        continue;
                    }
                    let d = polyline_distance(&[a, b], at(i, j), false);
                    let m = (j - j0) * bw + (i - i0);
                    if near_d[m] == f32::MAX {
                        touched.push(m);
                    }
                    near_d[m] = near_d[m].min(d);
                }
            }
        }
        for m in touched.drain(..) {
            let k = (j0 + m / bw) * grid.nx + i0 + m % bw;
            bias[k] += away(near_d[m], *near);
            near_d[m] = f32::MAX;
        }
    }
    for b in bias.iter_mut() {
        *b = b.max(CLEAR_BIAS);
    }
    let gates = if spec.gate_ease_m > 0.0 {
        town_gates(map, &bbox)
    } else {
        vec![]
    };
    MesaField {
        region,
        mini,
        cliff_m: spec.cliff_m,
        bbox,
        bias,
        gates,
        ease_m: spec.gate_ease_m,
        eased: vec![],
        buttes: None,
        height_m: spec.height_m,
    }
}

/// Where the map's roads cross the edge of a town (a settlement with a
/// footprint) whose middle lies in `bbox`: its gates.
fn town_gates(map: &WorldMap, bbox: &[f32; 4]) -> Vec<P2> {
    let mut out = vec![];
    for p in &map.places {
        let Some(r) = p.footprint_m.filter(|_| p.kind == "settlement") else {
            continue;
        };
        if !in_box(bbox, p.at[0], p.at[1]) {
            continue;
        }
        for road in &map.roads {
            for w in road.line.windows(2) {
                // Segment a + t (b - a) meets the circle |q - c| = r.
                let (a, b, c) = (w[0], w[1], p.at);
                let d = [b[0] - a[0], b[1] - a[1]];
                let f = [a[0] - c[0], a[1] - c[1]];
                let qa = d[0] * d[0] + d[1] * d[1];
                let qb = 2.0 * (f[0] * d[0] + f[1] * d[1]);
                let qc = f[0] * f[0] + f[1] * f[1] - r * r;
                let disc = qb * qb - 4.0 * qa * qc;
                if qa <= 0.0 || disc < 0.0 {
                    continue;
                }
                for t in [
                    (-qb - disc.sqrt()) / (2.0 * qa),
                    (-qb + disc.sqrt()) / (2.0 * qa),
                ] {
                    if (0.0..=1.0).contains(&t) {
                        out.push([a[0] + d[0] * t, a[1] + d[1] * t]);
                    }
                }
            }
        }
    }
    out
}

fn shoulder(class: &str) -> f32 {
    match class {
        "causeway" => 14.0,
        "road" => 11.0,
        _ => 8.0,
    }
}

/// A road's height along its line: the land smoothed, then held to `max`
/// rise per metre both ways.
fn grade(line: &[P2], raw: &[f32], max: f32) -> Vec<f32> {
    let n = raw.len();
    let mut p: Vec<f32> = (0..n)
        .map(|i| {
            let (a, b) = (i.saturating_sub(3), (i + 3).min(n - 1));
            raw[a..=b].iter().sum::<f32>() / (b - a + 1) as f32
        })
        .collect();
    let ds = |i: usize| flat::dist(line[i], line[i - 1]);
    // Two passes each way settle cuts and fills on both sides.
    for _ in 0..2 {
        for i in 1..n {
            let lim = max * ds(i) * 0.98;
            p[i] = p[i].clamp(p[i - 1] - lim, p[i - 1] + lim);
        }
        for i in (1..n).rev() {
            let lim = max * ds(i) * 0.98;
            p[i - 1] = p[i - 1].clamp(p[i] - lim, p[i] + lim);
        }
    }
    p
}

/// The map's ridge bands, and the roads that wind ([`crate::world::winding`])
/// laid over the broad land before anything else reads them: the landforms
/// kept clear of them and the graded road read them as laid.
#[allow(clippy::type_complexity)]
fn lay_winding_roads(
    mut map: WorldMap,
    grid: &Grid,
    base: &[f32],
    relief: &[f32],
    patch: Option<&Patch>,
    recipes: &RegionRecipes,
) -> (WorldMap, Vec<(Vec<P2>, f32, f32, [f32; 4])>) {
    let ridges = ridge_bands(&map);
    let keep = laid_out(&map, patch, recipes);
    let (land_rules, seed) = (map.land.clone(), map.seed);
    crate::world::winding::wind_roads(&mut map, &keep, &|x, z| {
        broad_at(&land_rules, seed, grid, base, relief, &ridges, x, z).0
    });
    (map, ridges)
}

/// How far past the patch's edge roads keep their drawn line, metres.
const PATCH_ROAD_KEEP_M: f32 = 180.0;

/// Ground laid out for the roads as drawn, where no road winds: the
/// hand-built patch, the canopy towns' approaches, and the regions of
/// district country, whose gorges, ways up and made tunnels are cut along
/// the drawn roads.
fn laid_out(map: &WorldMap, patch: Option<&Patch>, recipes: &RegionRecipes) -> Vec<(Vec<P2>, f32)> {
    // The patch's road meets the continent's at its edge: a road graded
    // over a different line would reach the edge at another height.
    let boxes = patch.map(|p| {
        let b = p.bounds;
        (vec![[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]], PATCH_ROAD_KEEP_M)
    });
    let canopies = canopy::grounds(map).into_iter().map(|ring| (ring, 30.0));
    // A district reaches past its region's outline as far as the region's
    // weight does (the land's blend).
    let reach = map.land.blend_m * 3.0;
    let districts = map.regions.iter().enumerate().flat_map(|(ri, r)| {
        let district = recipes.recipes.get(ri).and_then(Option::as_ref).and_then(|s| s.district.as_ref());
        district.map_or(vec![], |_| r.outline.iter().map(|ring| (ring.clone(), reach)).collect())
    });
    boxes.into_iter().chain(canopies).chain(districts).collect()
}

/// The broad land at a point (base, relief noise and ridges) and how much
/// of a ridge's crest it lies on: [`Continent::broad`], also for laying the
/// roads before the continent is made.
#[allow(clippy::too_many_arguments)]
fn broad_at(
    l: &crate::world::LandRules,
    seed: u64,
    g: &Grid,
    base: &[f32],
    relief: &[f32],
    ridges: &[(Vec<P2>, f32, f32, [f32; 4])],
    x: f32,
    z: f32,
) -> (f32, f32) {
    let n = fbm2(
        seed ^ 0x5EED,
        x / l.relief_scale_m,
        z / l.relief_scale_m,
        l.relief_octaves,
    );
    let mut h = g.sample(base, x, z) + g.sample(relief, x, z) * n;
    let mut crest = 0.0f32;
    for (line, height, hw, b) in ridges {
        if in_box(b, x, z) {
            let d = polyline_distance(line, [x, z], false);
            let e = (-(d / hw) * (d / hw)).exp();
            h += height * e;
            crest = crest.max(e);
        }
    }
    (h, crest)
}

/// Where a bridge stands on a road: arc lengths along the road's line.
struct Span {
    crossing: P2,
    from: f32,
    to: f32,
    water: f32,
    bed: f32,
    /// The highest water under the deck at arc lengths along the span (a
    /// river falling through rapids is higher under one side).
    under: Vec<(f32, f32)>,
}

/// A road's graded height at the point of its line nearest `p`.
fn height_on(r: &RoadLine, p: P2) -> f32 {
    let mut best = (f32::MAX, 0.0);
    for k in 1..r.line.len() {
        let (d, t) = seg(p, r.line[k - 1], r.line[k]);
        if d < best.0 {
            best = (d, r.profile[k - 1] + (r.profile[k] - r.profile[k - 1]) * t);
        }
    }
    best.1
}

/// Roads grade independently. A shared vertex joins their elevations even
/// on dry land: pin it to the higher grade, then propagate the ramps just
/// like a bridge approach. Where roads meet or run together, a raise is
/// carried into the other, ramped at its own grade: where a raised road
/// touches another, that one rises to meet it. Only raises, so it settles.
fn carry_raises(roads: &mut [RoadLine], graded: &[Vec<f32>], bounds: [f32; 4]) {
    let mut idx = Buckets::new(bounds, 64.0);
    for (i, r) in roads.iter().enumerate() {
        idx.add(i as u16, &r.line, r.width_m + 4.0);
    }
    let arcs: Vec<Vec<f32>> = roads.iter().map(|r| arc_lengths(&r.line)).collect();
    for _ in 0..8 {
        let mut changed = false;
        for i in 0..roads.len() {
            let g = max_grade(&roads[i].class) * 0.98;
            for k in 0..roads[i].line.len() {
                let p = roads[i].line[k];
                // A shared node, or the raised approach of a neighbouring road.
                let mut target = f32::MIN;
                for &(j, s) in idx.at(p[0], p[1]) {
                    let j = j as usize;
                    if j == i {
                        continue;
                    }
                    let (a, b) = (roads[j].line[s as usize], roads[j].line[s as usize + 1]);
                    let (d, t) = seg(p, a, b);
                    if d > (roads[i].width_m + roads[j].width_m) * 0.5 + 1.0 {
                        continue;
                    }
                    let s = s as usize;
                    let rj = &roads[j].profile;
                    let gj = &graded[j];
                    let lift = (rj[s] - gj[s]) + ((rj[s + 1] - gj[s + 1]) - (rj[s] - gj[s])) * t;
                    if p == a || p == b || lift > 0.01 {
                        target = target.max(rj[s] + (rj[s + 1] - rj[s]) * t);
                    }
                }
                if target > roads[i].profile[k] + 0.01 {
                    let at = arcs[i][k];
                    for (h, s) in roads[i].profile.iter_mut().zip(&arcs[i]) {
                        *h = h.max(target - g * (s - at).abs());
                    }
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

/// Arc length at each point of a line.
fn arc_lengths(line: &[P2]) -> Vec<f32> {
    let mut out = Vec::with_capacity(line.len());
    let mut s = 0.0;
    for (i, p) in line.iter().enumerate() {
        if i > 0 {
            s += flat::dist(p, line[i - 1]);
        }
        out.push(s);
    }
    out
}

/// The segment holding arc length `s` and how far along it.
fn seg_at(line: &[P2], s: f32) -> (usize, f32) {
    let mut acc = 0.0;
    for i in 1..line.len() {
        let l = flat::dist(line[i], line[i - 1]);
        if s <= acc + l || i == line.len() - 1 {
            return (
                i,
                if l > 0.0 {
                    ((s - acc) / l).clamp(0.0, 1.0)
                } else {
                    0.0
                },
            );
        }
        acc += l;
    }
    (1, 0.0)
}

/// The point at arc length `s` along a line.
fn point_at(line: &[P2], s: f32) -> P2 {
    let (i, t) = seg_at(line, s);
    let (a, b) = (line[i - 1], line[i]);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The unit vector across a line (to its right) at arc length `s`.
fn side_at(line: &[P2], s: f32) -> P2 {
    let (i, _) = seg_at(line, s);
    let (a, b) = (line[i - 1], line[i]);
    let l = flat::dist(b, a).max(1e-6);
    [(b[1] - a[1]) / l, -(b[0] - a[0]) / l]
}

/// Raise a road's profile to carry a bridge: at least the deck height
/// (water and clearance) over the span and a little past its ends, falling
/// away no steeper than the road's grade, so the road's fill makes ramps up
/// to the deck. Lowering nothing keeps every other grade.
fn raise_to_deck(line: &[P2], profile: &mut [f32], span: &Span, max: f32, clearance: f32) {
    let arcs = arc_lengths(line);
    // The deck may climb with the road (at its grade), as long as it clears
    // the water under every part of it.
    let g = max * 0.98;
    for (i, s) in arcs.iter().enumerate() {
        for &(u, w) in &span.under {
            profile[i] = profile[i].max(w + clearance - g * (s - u).abs());
        }
    }
    // The ends (between two points) lie on road that is straight between
    // them: level the points next to each end to the line through it, so
    // the deck's straight run meets the road it lands on.
    let _ = (span.from, span.to);
}

/// Keep the bed covered but let vegetation return above the waterline.
fn sediment(above_water: f32) -> f32 {
    1.0 - smoothstep(0.25, 1.25, above_water)
}

impl LakeShape {
    /// Meet the mapped waterline from either side. Spread larger changes
    /// over more ground, varying the grade along the shore. The cubic
    /// starts with a slope at the water and eases into the original land.
    fn grade(&self, h: f32, distance: f32, limit: f32, x: f32, z: f32) -> f32 {
        let rise = h - self.level;
        let run = (3.4 * rise.abs()).max(1.6);
        if distance >= limit.min(run * 1.3) {
            return h;
        }
        let variation = fbm2(0x1a4e, x / 19.0, z / 19.0, 2).clamp(-1.0, 1.0);
        let width = limit.min(run * (1.0 + 0.3 * variation));
        let t = (distance / width).min(1.0);
        self.level + rise * t * (1.0 + t * (1.0 - t))
    }

    /// The ground at a point with this lake's bed and lip.
    fn shape(&self, h: f32, x: f32, z: f32) -> f32 {
        if !in_box(&self.bbox, x, z) {
            return h;
        }
        let p = [x, z];
        let mut d = polyline_distance(&self.outline, p, true);
        if inside(&self.outline, p) {
            let slope = (self.depth_m * 4.0).max(30.0);
            let bed = self.level - 0.4 - (self.depth_m - 0.4) * smoothstep(0.0, slope, d);
            if let Some((at, r)) = self.island {
                let to_island = flat::dist([x, z], at) - r;
                if to_island < 0.0 {
                    let top = h.max(self.level - 1.5 * to_island / r);
                    return self.grade(top, -to_island, r * 0.75, x, z);
                }
                // The island has its own beach, with the deep bed beyond.
                d = d.min(to_island);
            }
            self.grade(h.min(bed), d, LAKE_LIP_M, x, z)
        } else if d < LAKE_LIP_M {
            let lip = self.level + LAKE_LIP_RISE * (1.0 - smoothstep(0.0, LAKE_LIP_M, d));
            self.grade(h.max(lip), d, LAKE_LIP_M, x, z)
        } else {
            h
        }
    }
}

/// Rugged rock keeps this far from a place's footprint or a placed
/// thing's radius (m), and fades in over [`ROCK_FADE_M`] beyond it: a
/// pocket's camps and their rounds, a town's fields and the ground a delve
/// opens on keep the map's level land (2026-12-20: a story pocket in the
/// Red Crags found no room for its hyenas' round among the ledges).
const ROCK_CLEAR_M: f32 = 40.0;
const ROCK_FADE_M: f32 = 90.0;

/// The map's ridges with their heights, half widths and boxes.
fn ridge_bands(map: &WorldMap) -> Vec<(Vec<P2>, f32, f32, [f32; 4])> {
    map.ridges
        .iter()
        .map(|r| {
            let b = bbox(&r.line, r.half_width_m * 2.5);
            (r.line.clone(), r.height_m, r.half_width_m, b)
        })
        .collect()
}

/// Where rugged rock may break through, on the relief grid (0..1).
fn rock_room(map: &WorldMap, recipes: &RegionRecipes, g: &Grid) -> Vec<f32> {
    let mut room = vec![1.0f32; g.len()];
    let mut keep = |at: P2, r: f32| {
        let near = r + ROCK_CLEAR_M;
        let reach = near + ROCK_FADE_M;
        let i0 = ((at[0] - reach - g.x0) / g.cell).floor().max(0.0) as usize;
        let j0 = ((at[1] - reach - g.z0) / g.cell).floor().max(0.0) as usize;
        let i1 = (((at[0] + reach - g.x0) / g.cell).ceil().max(0.0) as usize + 1).min(g.nx);
        let j1 = (((at[1] + reach - g.z0) / g.cell).ceil().max(0.0) as usize + 1).min(g.nz);
        for j in j0..j1 {
            let z = g.z0 + j as f32 * g.cell;
            for i in i0..i1 {
                let x = g.x0 + i as f32 * g.cell;
                let d = (at[0] - x).hypot(at[1] - z);
                let k = j * g.nx + i;
                room[k] = room[k].min(smoothstep(near, reach, d));
            }
        }
    };
    for p in &map.places {
        keep(p.at, p.footprint_m.unwrap_or(30.0));
    }
    for (at, r) in &recipes.placed {
        keep(*at, *r);
    }
    room
}

/// Cell of the relief weight grid, metres (weights change over ~120 m).
const RELIEF_CELL_M: f32 = 32.0;

/// Each region's relief weight on a coarse grid, blended across borders as
/// the map's heights are, and faded to nothing round the lakes (their
/// shores keep the level the map gives them).
fn relief_fields(
    map: &WorldMap,
    recipes: &RegionRecipes,
) -> (Grid, Vec<(usize, recipes::ReliefSpec, Vec<f32>)>) {
    let g = Grid::new(map.bounds, RELIEF_CELL_M);
    let specs: Vec<(usize, recipes::ReliefSpec)> = recipes
        .recipes
        .iter()
        .enumerate()
        .filter_map(|(i, r)| Some((i, r.as_ref()?.relief.clone()?)))
        .collect();
    if specs.is_empty() {
        return (g, vec![]);
    }
    let n = g.len();
    let blend = map.land.blend_m;
    let mut sum = vec![0.0f32; n];
    let mut own: Vec<Vec<f32>> = vec![];
    for (ri, r) in map.regions.iter().enumerate() {
        let d = g.distance(&g.fill(&r.outline));
        let w: Vec<f32> = d.iter().map(|d| (-d / blend).exp()).collect();
        for k in 0..n {
            sum[k] += w[k];
        }
        if specs.iter().any(|(i, _)| *i == ri) {
            own.push(w);
        }
    }
    let lakes: Vec<Vec<P2>> = map.lakes.iter().map(|l| l.outline.clone()).collect();
    let lake_d = if lakes.is_empty() {
        vec![f32::MAX; n]
    } else {
        g.distance(&g.fill(&lakes))
    };
    let calm: Vec<f32> = lake_d
        .iter()
        .map(|d| smoothstep(LAKE_LIP_M + 40.0, LAKE_LIP_M + 180.0, *d))
        .collect();
    let calm_near: Vec<f32> = lake_d
        .iter()
        .map(|d| smoothstep(LAKE_LIP_M + 8.0, LAKE_LIP_M + 50.0, *d))
        .collect();
    let fields = specs
        .into_iter()
        .zip(own)
        .map(|((ri, spec), mut w)| {
            // A bog's pools and hummocks come close to its lakes.
            let near = spec.hollows > 0.0;
            for k in 0..n {
                let c = if near { calm_near[k] } else { calm[k] };
                w[k] = w[k] / sum[k].max(1e-6) * c;
            }
            (ri, spec, w)
        })
        .collect();
    (g, fields)
}

/// The knolls' noise at a point, 0..1 (knolls where high, hollows where low).
fn knoll_v(seed: u64, s: &recipes::ReliefSpec, x: f32, z: f32) -> f32 {
    let sc = s.knoll_scale_m.max(1.0);
    fbm2(seed ^ 0x4B, x / sc, z / sc, 3) * 0.5 + 0.5
}

/// How much a point lies in a wet hollow between the knolls, 0..1.
fn hollow(seed: u64, s: &recipes::ReliefSpec, x: f32, z: f32) -> f32 {
    if s.hollows <= 0.0 {
        return 0.0;
    }
    // The lowest `hollows` share of the noise (it centres on 0.5).
    let edge = 0.5 - 0.35 * (1.0 - s.hollows.clamp(0.0, 1.0));
    match s.hollow_scale_m {
        // Pools of their own size, off the knolls' tops.
        Some(sc) => {
            let sc = sc.max(1.0);
            let v = fbm2(seed ^ 0x9A11, x / sc, z / sc, 2) * 0.5 + 0.5;
            let knoll = if s.knoll_m > 0.0 {
                let c = s.knoll_cover.clamp(0.01, 1.0);
                ((knoll_v(seed, s, x, z) - (1.0 - c)) / (c * 0.7)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let pools = smoothstep(edge, edge - 0.06, v);
            // In places a maze: water everywhere but along narrow winding
            // ridges of peat that close into cells (the zero lines of a
            // warped noise).
            let maze = if s.maze > 0.0 {
                let m = fbm2(seed ^ 0x3A2E, x / 170.0, z / 170.0, 2) * 0.5 + 0.5;
                let share = s.maze.clamp(0.0, 1.0);
                // (The noise centres on 0.5, mostly within 0.3 of it.)
                let at = 0.5 + 0.3 * (0.5 - share);
                smoothstep(at - 0.03, at + 0.03, m)
            } else {
                0.0
            };
            let wet = if maze > 0.0 {
                let ms = sc * 2.4;
                let wx = x + 0.4 * ms * fbm2(seed ^ 0x77A1, x / ms, z / ms, 2);
                let wz = z + 0.4 * ms * fbm2(seed ^ 0x77A2, x / ms, z / ms, 2);
                let ridge = fbm2(seed ^ 0x5E1D, wx / ms, wz / ms, 2).abs();
                let water = smoothstep(0.08, 0.15, ridge);
                pools.max(water * maze)
            } else {
                pools
            };
            wet * (1.0 - knoll)
        }
        None => smoothstep(edge, edge - 0.06, knoll_v(seed, s, x, z)),
    }
}

fn relief_seed(seed: u64, region: usize) -> u64 {
    seed ^ 0x2E11_EF00 ^ (region as u64).wrapping_mul(0x9E37_79B9)
}

/// The same fractures shape a ridge and break up its exposed rock at
/// every paint LOD. Mutate only via `crag`. No camera or tile coordinates.
#[derive(Default)]
struct Crag {
    rise: f32,
    weathering: f32,
}

fn crag(spec: &recipes::ReliefSpec, seed: u64, x: f32, z: f32, h: f32) -> Crag {
    let Some([foot, amount, spacing]) = spec.crags_m else {
        return Crag::default();
    };
    if h <= foot || amount <= 0. {
        return Crag::default();
    }
    let scale = spacing.max(1.);
    let u = (0.96 * x + 0.28 * z) / scale;
    let v = (0.96 * z - 0.28 * x) / scale;
    // Keep the watershed and broad saddles. Break the exposed faces
    // into planar ribs, with the same seams in the distant ground paint.
    let massif = fbm2(seed ^ 0xC2A6, x / (2.1 * scale), z / (2.1 * scale), 2);
    let (rise, seam) = bedrock::fractures(seed, u, v, h);
    let relief = massif * 1.04 + rise;
    let fade = smoothstep(foot, foot + amount, h);
    Crag {
        rise: amount * fade * relief.clamp(-0.88, 1.1),
        weathering: 0.93 * fade * smoothstep(0.18, 0.43, seam),
    }
}

/// A region's relief laid on the height `h` with weight `k`: swells and
/// knolls added, then soft terrace steps.
#[allow(clippy::too_many_arguments)]
fn relieve(
    seed: u64,
    region: usize,
    s: &recipes::ReliefSpec,
    k: f32,
    h: f32,
    x: f32,
    z: f32,
    lay: Option<rugged::Lay>,
) -> f32 {
    let seed = relief_seed(seed, region);
    let mut add = swell_and_knoll(seed, s, x, z);
    // Fracture the high rock without shifting the lowland town, road or
    // beach. Fade in by height and use the same surface for play and art.
    add += crag(s, seed, x, z, h).rise;
    if let (Some(r), Some(lay)) = (&s.rugged, lay) {
        add += rugged::rise(seed, r, x, z, h + add, lay);
    }
    let mut out = h + add * k;
    if s.terrace_m > 0.0 {
        let t = out / s.terrace_m;
        let f = t.floor();
        let w = (s.terrace_bank.clamp(0.02, 1.0)) * 0.5;
        let stepped = (f + smoothstep(0.5 - w, 0.5 + w, t - f)) * s.terrace_m;
        out += (stepped - out) * k;
    }
    out
}

/// A region's broad swells and its knolls at a point (m), on its relief seed.
fn swell_and_knoll(seed: u64, s: &recipes::ReliefSpec, x: f32, z: f32) -> f32 {
    let mut add = 0.0;
    if s.swell_m > 0.0 {
        let sc = s.swell_scale_m.max(1.0);
        add += s.swell_m * fbm2(seed, x / sc, z / sc, 3);
    }
    // (The wet hollows are dug last, by `Continent::pond_at`, so that each
    // pool lies at one flat level.)
    if s.knoll_m > 0.0 {
        let v = knoll_v(seed, s, x, z);
        let c = s.knoll_cover.clamp(0.01, 1.0);
        add += s.knoll_m * solvane_base::ease::ease((v - (1.0 - c)) / (c * 0.7));
    }
    add
}

/// Rapids carry momentum beyond a bend or a break in grade. Cut into
/// the valley instead of raising walls across the roads alongside it.
/// Mutate the water profile only here, when baking the river.
fn rapid_cut(
    line: &[P2],
    surface: &mut [f32],
    depth: f32,
    fixed: impl Fn(usize) -> bool,
) -> Vec<f32> {
    let n = line.len();
    let mut cut = vec![0.0_f32; n];
    let step = |k: usize| flat::dist(line[k], line[k - 1]);
    // At 12% grade the Valen needs 2.5 water depths of headroom to
    // contain a surge (watch_road_stays_dry_through_the_rapids).
    for k in 1..n {
        let ds = step(k);
        let grade = (surface[k - 1] - surface[k]) / ds.max(0.001);
        let extra = 2.5 * depth * smoothstep(0.02, 0.12, grade);
        cut[k - 1] = cut[k - 1].max(extra);
        cut[k] = extra.max(cut[k - 1] - 0.05 * ds);
    }
    // Carry the cut across short flat reaches and into the approach.
    for k in (1..n).rev() {
        cut[k - 1] = cut[k - 1].max(cut[k] - 0.05 * step(k));
    }
    for (k, c) in cut.iter_mut().enumerate() {
        if k == 0 || k + 1 == n || fixed(k) {
            *c = 0.0;
        }
    }
    // Taper into fixed crossings, lake levels and endpoints. On the way
    // out spend at most 70% of the original drop so water still runs downhill.
    for k in 1..n {
        cut[k] = cut[k].min(cut[k - 1] + 0.08 * step(k));
    }
    for k in (1..n).rev() {
        let drop = (surface[k - 1] - surface[k]).max(0.0);
        cut[k - 1] = cut[k - 1].min(cut[k] + (0.08 * step(k)).min(0.7 * drop));
    }
    for (h, extra) in surface.iter_mut().zip(&cut) {
        *h -= extra;
    }
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two wheel tracks of a road met in a ring round its last point
    /// (the bridge at the outer isle, 2026-12-27).
    #[test]
    fn a_point_past_a_roads_end_is_told_from_one_beside_it() {
        let (a, b) = ([0.0, 0.0], [0.0, 10.0]);
        assert_eq!(past_end([0.8, 9.0], a, b), 0.0);
        assert_eq!(past_end([0.8, 10.5], a, b), 0.5);
        assert_eq!(past_end([-0.8, -2.0], a, b), 2.0);
    }

    #[test]
    fn a_rim_between_two_voxels_is_drawn_lower_than_it_is() {
        let rim = |x: f32| 5.0 - (x - 0.5).abs();
        let drawn = |x: f32| as_drawn(x, 3.2, |x, _| rim(x));
        assert_eq!((rim(0.5), drawn(0.5)), (5.0, 4.5));
        assert_eq!((rim(1.0), drawn(1.0)), (4.5, 4.5));
    }

    #[test]
    fn a_wall_between_two_regions_is_mostly_of_the_heavier_ones_rock() {
        let of = |a: f32, b: f32| mostly_one(&[(3, a), (8, b)]).map(|c| c.1).collect::<Vec<_>>();
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        let (even, tipped) = (of(0.4, 0.4), of(0.33, 0.27));
        assert!(near(even[0], 0.5) && near(even[1], 0.5), "{even:?}");
        assert!(tipped[0] > 0.8 && near(tipped[0] + tipped[1], 1.0), "{tipped:?}");
        let alone: Vec<_> = mostly_one(&[(3, 0.7)]).collect();
        assert!(alone[0].0 == 3 && near(alone[0].1, 1.0));
    }

    #[test]
    fn road_junction_grades_are_continuous_even_without_a_bridge() {
        let road = |line: Vec<P2>, y| RoadLine {
            id: "track".into(),
            class: "track".into(),
            profile: vec![y; line.len()],
            line,
            width_m: 3.,
            fords: vec![],
            bridges: vec![],
        };
        let mut roads = [
            road(vec![[-30., 0.], [0., 0.], [30., 0.]], 10.),
            road(vec![[0., 0.], [0., 5.], [0., 30.]], 7.),
            road(vec![[0., -30.], [0., -5.], [0., 0.]], 8.),
        ];
        let graded: Vec<_> = roads.iter().map(|r| r.profile.clone()).collect();
        carry_raises(&mut roads, &graded, [-100., -100., 100., 100.]);
        for r in &roads {
            assert_eq!(height_on(r, [0., 0.]), 10.);
            for (p, h) in r.line.windows(2).zip(r.profile.windows(2)) {
                let run = flat::dist(p[1], p[0]);
                assert!((h[1] - h[0]).abs() <= max_grade(&r.class) * run);
            }
        }
        assert_eq!(roads[1].profile[2], 7.);
    }

    #[test]
    fn bushes_stand_in_thickets_with_gaps_between() {
        let at: Vec<f32> =
            (0..4096).map(|i| thicket(7, (i % 64) as f32 * 5., (i / 64) as f32 * 5.)).collect();
        let share = |f: &dyn Fn(f32) -> bool| at.iter().filter(|v| f(**v)).count() as f32 / 4096.;
        assert!((0.15..0.6).contains(&share(&|v| v < 0.1)), "gaps");
        assert!((0.1..0.5).contains(&share(&|v| v > 1.4)), "thickets");
        let mean = at.iter().sum::<f32>() / 4096.;
        assert!((0.6..1.05).contains(&mean), "about as many bushes as before: {mean}");
    }

    #[test]
    fn ground_and_brush_share_patchy_rock_cover() {
        let spec: recipes::SlopeCover = serde_json::from_str(
            r#"{"mat":{"set":"pine_moss","tile_m":2.5},"spread_m":65,"share":0.5}"#,
        ).unwrap();
        let mut samples = 0;
        for i in 0..96 {
            let at = |slope| Continent::slope_cover(&spec, 43, i as f32 * 6., 35., 54., slope);
            assert_eq!(Continent::slope_cover(&spec, 43, i as f32, 35., 2., 0.8), 0.);
            assert_eq!(at(0.2), 0.);
            assert_eq!(at(4.), 0.);
            assert!((0.0..=1.0).contains(&at(0.8)));
            assert_eq!(at(0.8), at(1.25));
            samples += usize::from(at(0.8) > 0.5);
        }
        assert!((8..89).contains(&samples));
        let src = include_str!("continent.rs").split("mod tests {").next().unwrap();
        assert_eq!(src.matches("Self::slope_cover(").count(), 2);
    }

    #[test]
    fn crag_gullies_and_ribs_share_one_fracture_field() {
        let recipe: recipes::RegionRecipe = serde_json::from_str(include_str!(
            "../../data/world/veridia/biomes/cinderwick_the_brass_quays.json"
        ))
        .unwrap();
        let mut spec = recipe.relief.expect("caldera relief");
        // Compare the crag contribution in isolation. Broad swells, grassy
        // knolls and terraces have their own height offsets.
        spec.swell_m = 0.;
        spec.knoll_m = 0.;
        spec.terrace_m = 0.;
        // Even a perfect pair of masks would repeat the same stone if
        // both roles resolved to one texture, as on the original rim.
        assert_ne!(recipe.ground.cliff.set, recipe.ground.top.set);
        assert!(recipe.ground.cliff.strata.is_some());
        let seed = relief_seed(42, 0);
        let mut bare = 0;
        let mut worn = 0;
        let mut relief = [0.0_f32; 2];
        // Coarse distant paint spacing. A face must contain both dark
        // buttresses and weathered cuts even far beyond the detail mesh.
        for i in 0..128 {
            let x = -1900. + i as f32 * 6.;
            let z = 2954.;
            assert_eq!(crag(&spec, seed, x, z, 30.).weathering, 0.);
            let rock = crag(&spec, seed, x, z, 110.);
            assert!((0.0..=1.0).contains(&rock.weathering));
            assert_eq!(110. + rock.rise, relieve(42, 0, &spec, 1., 110., x, z, None));
            bare += (rock.weathering < 0.1) as usize;
            worn += (rock.weathering > 0.55) as usize;
            relief[0] = relief[0].min(rock.rise);
            relief[1] = relief[1].max(rock.rise);
        }
        assert!(bare >= 12 && worn >= 6, "{bare} bare, {worn} worn");
        assert!(relief[1] - relief[0] > 35., "{relief:?}");
        let source = include_str!("continent.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert_eq!(source.matches(".crags_m").count(), 1);
    }

    #[test]
    fn crags_keep_the_valley_floor_and_fade_at_the_border() {
        let s: recipes::ReliefSpec =
            serde_json::from_str(r#"{"crags_m":[30,45,57]}"#).unwrap();
        let plain: recipes::ReliefSpec = serde_json::from_str("{}").unwrap();
        let mut range = 0.0_f32;
        for i in 0..50 {
            let at = |spec, k, h| relieve(42, 0, spec, k, h, i as f32 * 4., 7., None);
            assert_eq!(at(&s, 1., 30.), 30.);
            assert_eq!(at(&s, 0., 95.), 95.);
            assert_eq!(at(&plain, 1., 95.), 95.);
            let delta = at(&s, 1., 95.) - 95.;
            assert!((at(&s, 0.5, 95.) - 95. - delta * 0.5).abs() < 0.0001);
            range = range.max(delta.abs());
        }
        assert!(range > 5.);
    }

    #[test]
    fn rapids_keep_their_grade_and_fixed_levels() {
        let line: Vec<_> = (0..101).map(|k| [k as f32 * 10., 0.]).collect();
        let mut gentle: Vec<_> = line.iter().map(|p| 150. - p[0] * 0.01).collect();
        assert!(rapid_cut(&line, &mut gentle, 3., |_| false)
            .iter()
            .all(|&d| d == 0.));
        let original: Vec<_> = line.iter().map(|p| (250. - p[0] * 0.25).max(10.)).collect();
        let mut surface = original.clone();
        let incision = rapid_cut(&line, &mut surface, 3., |k| {
            k == 40 || (60..=65).contains(&k)
        });
        for k in [0, 40, 60, 65, 96, 100] {
            assert_eq!(surface[k], original[k]);
        }
        assert!(surface.windows(2).all(|s| s[1] <= s[0]));
        assert!(incision.windows(2).all(|d| (d[1] - d[0]).abs() <= 0.801));
        assert!(incision[20] > 7.);
        let r = RiverLine {
            id: "rapid".into(),
            brook: false,
            axis: line.clone(),
            reach: vec![Reach::plain(36., 3.); 101],
            line,
            surface,
            incision,
            in_lake: vec![false; 101],
            width_m: 36.,
            depth_m: 3.,
            valley_m: 56.,
            sea_outlet: false,
        };
        let centre = r.section(0, 20, 0.5, 0.);
        let edge = r.section(0, 20, 0.5, centre.bank_edge());
        assert!(centre.in_channel() && centre.above_mouth(0.));
        assert!(!edge.in_channel());
        assert!(!RiverNear {
            in_lake: true,
            ..centre
        }
        .in_channel());
        assert!(!centre.above_mouth(centre.surface));
        assert!((centre.profile(r.depth_m) - (centre.surface - 3.1)).abs() < 0.001);
        assert!(
            (edge.profile(0.) - ((original[20] + original[21]) * 0.5 + BANK_RISE)).abs() < 0.001
        );
        assert!(edge.profile(0.) > centre.surface + 7.);
    }

    /// A mini mesa on a hillside: its top lies level at its butte's level
    /// whatever the slope under it, its cliff stays whole (it rises all the
    /// way up from its foot), and the uphill face keeps a third of its rise.
    #[test]
    fn mini_mesa_tops_lie_level_on_a_slope() {
        let g = Grid::new([0.0, 0.0, 100.0, 100.0], 4.0);
        let n = 5;
        let mut id = vec![0u32; n * n];
        id[2 * n + 2] = 1;
        let f = MesaField {
            region: 0,
            mini: true,
            cliff_m: 2.5,
            bbox: [0.0, 0.0, 100.0, 100.0],
            bias: vec![],
            gates: vec![],
            ease_m: 0.0,
            eased: vec![],
            buttes: Some(Buttes {
                i0: 10,
                j0: 10,
                nx: n,
                nz: n,
                id,
                level: vec![20.0],
            }),
            height_m: 8.0,
        };
        // The butte stands on the cell at (48, 48); land rises 0.2 per metre.
        let land = |x: f32| 10.0 + 0.2 * x;
        let top = |x: f32| {
            let h = land(x);
            h + 8.0 + f.level(&g, x, 48.0, h, 8.0)
        };
        assert!((top(47.0) - 28.0).abs() < 1e-4, "top at its level: {}", top(47.0));
        assert!((top(49.0) - 28.0).abs() < 1e-4, "level across: {}", top(49.0));
        // Higher land than the level: the face keeps a third of its rise.
        let up = land(80.0) + 8.0 + f.level(&g, 48.0, 48.0, land(80.0), 8.0);
        assert!((up - (land(80.0) + 8.0 * 0.3)).abs() < 1e-4, "uphill face: {up}");
        // At the foot nothing changes, and off the butte nothing either.
        assert_eq!(f.level(&g, 48.0, 48.0, 15.0, 0.0), 0.0);
        assert_eq!(f.level(&g, 20.0, 20.0, 15.0, 8.0), 0.0);
    }

    /// A mesa beside a gate is cut back into a slope no steeper than asked:
    /// its foot stays, its top's edge moves back, nothing rises.
    #[test]
    fn eased_mesas_keep_their_feet_and_slope_gently() {
        let n = 64;
        // A 40 m mesa over the right half, a sheer edge at column 32.
        let raw: Vec<f32> = (0..n * n)
            .map(|k| if k % n >= 32 { 40.0 } else { 0.0 })
            .collect();
        let mut v = raw.clone();
        lower_to_slope(&mut v, n, 0.4 * 4.0);
        for k in 0..n * n {
            assert!(v[k] <= raw[k], "nothing rises");
            if k % n < 32 {
                assert_eq!(v[k], 0.0, "the foot stays");
            }
            if k % n + 1 < n {
                assert!(v[k + 1] - v[k] <= 1.6 + 1e-4, "steeper than asked");
            }
        }
        // The top's edge moved back by its height over the slope (25 cells).
        let row = &v[10 * n..11 * n];
        assert!(row[32 + 23] < 40.0 && row[32 + 25] == 40.0, "{row:?}");
    }

    #[test]
    fn cropped_region_blends_match_the_whole_map() {
        let g = Grid::new([-90., -50., 70., 100.], 2.3);
        let rings = vec![
            vec![[-110., -40.], [-80., -40.], [-84., 5.]],
            vec![[-41., 31.], [-28., 12.], [-20., 32.]],
        ];
        let full = g.distance(&g.fill(&rings));
        for reach in [14., f32::INFINITY] {
            let mut seen = vec![false; g.len()];
            for (k, d) in g.region_distances(&rings, reach) {
                assert_eq!(d, full[k]);
                seen[k] = true;
            }
            assert!(full.iter().enumerate().all(|(k, &d)| d > reach || seen[k]));
            assert_eq!(seen.iter().all(|&s| s), reach.is_infinite());
        }
        assert_eq!(g.region_distances(&[], 3.).count(), 0);
    }

    #[test]
    fn distance_transform_is_exact_on_a_point() {
        let g = Grid::new([0.0, 0.0, 10.0, 10.0], 1.0);
        let mut m = vec![false; g.len()];
        m[5 * g.nx + 5] = true;
        let d = g.distance(&m);
        assert!((d[5 * g.nx + 8] - 3.0).abs() < 1e-4);
        assert!((d[9 * g.nx + 8] - 5.0).abs() < 1e-4);
    }

    #[test]
    fn reef_relief_and_paint_fade_at_a_sheltered_coast() {
        let leaked = 75.0 * (-985.0 / COAST_BLEND_M).exp();
        assert!(leaked > 0.0);
        assert_eq!(reef_weight(leaked), 0.);
        assert!((0.4..0.6).contains(&reef_weight(0.5)));
        assert_eq!(reef_weight(75.), 1.);
        let src = include_str!("continent.rs").split("mod tests {").next().unwrap();
        assert_eq!(src.matches("reef_weight(self.grid.sample(").count(), 2);
    }

    #[test]
    fn the_coast_mask_includes_islands_and_keeps_the_channel_open() {
        let map: WorldMap = serde_json::from_str(
            r##"{
            "id": "test", "seed": 11, "bounds": [-300,-140,300,140],
            "frame": {"x":"east","z":"south","sea_level_m":0},
            "land": {"blend_m":100,"relief_scale_m":200,"relief_octaves":2,
                     "shore_m":40,"cliff_shore_m":20},
            "coast": [[-260,-100],[-80,-100],[-80,100],[-260,100]],
            "islands": [[[80,-80],[240,-80],[240,80],[80,80]]],
            "regions": [{"id":"r","name":"R","levels":[1,5],"biome":"r",
                "outline":[[[-300,-140],[300,-140],[300,140],[-300,140]]],
                "base_m":14,"relief_m":0,"cliffs":false,"colour":"#888888","alpha":true}],
            "ridges":[], "lakes":[], "roads":[], "maps":[], "rivers":[], "places":[]
            }"##,
        )
        .unwrap();
        let c = Continent::new(map, None, 10.);
        for (x, land) in [(-160., true), (0., false), (160., true), (280., false)] {
            assert_eq!(c.map.on_land([x, 0.]), land);
            assert_eq!(c.coast_distance(x, 0.) > 0., land);
            assert_eq!(c.height(x, 0.) > 0., land);
        }
        let source = include_str!("continent.rs").split("mod tests {").next().unwrap();
        assert!(source.contains("map.land_mask(") && source.contains("self.shorelines()"));
        assert!(!source.contains("map.coast") && !source.contains("map.islands"));
    }

    #[test]
    fn a_strip_with_levels_of_its_own_leads_down_through_a_cliff() {
        let map: WorldMap = serde_json::from_str(
            r##"{
            "id": "test", "seed": 11, "bounds": [-300,-240,300,240],
            "frame": {"x":"east","z":"south","sea_level_m":0},
            "land": {"blend_m":100,"relief_scale_m":200,"relief_octaves":2,
                     "shore_m":40,"cliff_shore_m":20},
            "coast": [[-260,-200],[200,-200],[200,200],[-260,200]], "islands": [],
            "regions": [{"id":"r","name":"R","levels":[1,5],"biome":"r",
                "outline":[[[-300,-240],[300,-240],[300,240],[-300,240]]],
                "base_m":70,"relief_m":0,"cliffs":true,"colour":"#888888","alpha":true}],
            "flats": [{"id":"way","line":[[-60,0],[170,0]],"half_m":15,"fade_m":25,"levels_m":[60,2]}],
            "ridges":[], "lakes":[], "roads":[], "maps":[], "rivers":[], "places":[]
            }"##,
        )
        .unwrap();
        let c = Continent::new(map, None, 10.);
        let (beside, way) = (c.height(130., 90.), c.height(130., 0.));
        assert!(beside > way + 8., "the plateau beside it stays: {beside}, the way {way}");
        let mut last = c.height(-60., 0.);
        assert!((55.0..65.0).contains(&last), "{last}");
        for x in (-50..=170).step_by(10) {
            let h = c.height(x as f32, 0.);
            assert!((h - last).abs() < 4.5 && h > 0., "a step of {} m at {x}", h - last);
            last = h;
        }
        assert!(last < 4., "{last}");
    }

    #[test]
    fn lake_and_island_banks_meet_at_water_level_without_a_step() {
        let lake = LakeShape {
            id: "pond".into(),
            outline: vec![[-80., -80.], [80., -80.], [80., 80.], [-80., 80.]],
            level: 50.,
            depth_m: 3.,
            island: Some(([0., 0.], 22.)),
            bbox: [-112., -112., 112., 112.],
        };
        for land in [48., 54., 63.] {
            let height = |x| lake.shape(land, x, 0.);
            for (edge, dry) in [(80., 1.), (22., -1.)] {
                assert_eq!(height(edge), lake.level);
                for step in 1..=12 {
                    let d = step as f32 * 0.25;
                    let wet = height(edge - dry * d);
                    let bank = height(edge + dry * d);
                    assert!(wet < lake.level && bank > lake.level);
                    assert!((bank - wet) < 1.6 * d);
                }
            }
            assert_eq!(height(0.), land.max(51.5));
            assert_eq!(height(45.), 47.);
            assert_eq!(height(111.), land);
        }
    }

    #[test]
    fn grading_holds_the_limit() {
        let line: Vec<P2> = (0..50).map(|i| [i as f32 * 10.0, 0.0]).collect();
        let raw: Vec<f32> = (0..50).map(|i| if i < 25 { 0.0 } else { 40.0 }).collect();
        let p = grade(&line, &raw, 0.08);
        for w in p.windows(2) {
            assert!((w[1] - w[0]).abs() <= 0.8 + 1e-3);
        }
    }

    #[test]
    fn a_flooded_place_holds_flat_water_below_its_rim_with_islands() {
        let map: WorldMap = serde_json::from_str(
            r##"{
            "id": "t", "seed": 7, "bounds": [-256, -256, 256, 256],
            "frame": {"x": "east", "z": "south", "sea_level_m": 0},
            "land": {"blend_m": 120, "relief_scale_m": 300, "relief_octaves": 2,
                     "shore_m": 150, "cliff_shore_m": 40},
            "coast": [[-250,-250],[250,-250],[250,250],[-250,250]],
            "regions": [{"id": "r", "name": "R", "levels": [1,5], "biome": "r",
                "outline": [[[-256,-256],[256,-256],[256,256],[-256,256]]],
                "base_m": 14, "relief_m": 3, "cliffs": false, "colour": "#888888", "alpha": true}],
            "ridges": [], "lakes": [], "roads": [], "maps": [], "rivers": [],
            "places": [{"id":"sunk","name":"Sunk","kind":"settlement","region":"r",
                "at":[0,0],"footprint_m":60,"ground":"flooded","size":"village"}]
        }"##,
        )
        .expect("map");
        let c = Continent::new(map, None, 16.);
        let f = c.floods.first().expect("a flood");
        let (mut wet, mut islands) = (0, 0);
        for i in -8..=8 {
            for j in -8..=8 {
                let (x, z) = (i as f32 * 5.0, j as f32 * 5.0);
                let d = x.hypot(z);
                let h = c.height(x, z);
                if d < 60.0 * FLOOD_RIM[0] {
                    match c.water_level(x, z) {
                        Some(l) => {
                            assert_eq!(l, f.level, "one flat level");
                            wet += 1;
                        }
                        None => islands += 1,
                    }
                }
                if d > 60.0 * FLOOD_RIM[1] {
                    assert!(c.flood_level(x, z).is_none(), "water past the rim at {x},{z}");
                    assert!(h > f.level, "the rim at {x},{z} ({h}) is below the water");
                }
            }
        }
        // Mostly water, with a few humps breaking it.
        assert!(wet > 80 && islands > 0, "wet {wet} islands {islands}");
    }

    #[test]
    fn sea_outlet_cuts_the_end_cap_but_does_not_move_the_banks() {
        // A river ends a little offshore next to a graded settlement.
        // The circular levee used to rise across the mouth even here.
        let map: WorldMap = serde_json::from_str(
            r##"{
            "id": "t", "seed": 7, "bounds": [-512, -256, 512, 256],
            "frame": {"x": "east", "z": "south", "sea_level_m": 0},
            "land": {"blend_m": 120, "relief_scale_m": 900, "relief_octaves": 1,
                     "shore_m": 150, "cliff_shore_m": 40},
            "coast": [[-480,-240],[260,-240],[260,240],[-480,240]],
            "regions": [{"id": "r", "name": "R", "levels": [1,5], "biome": "r",
                "outline": [[[-512,-256],[512,-256],[512,256],[-512,256]]],
                "base_m": 14, "relief_m": 0, "cliffs": false, "colour": "#888888", "alpha": true}],
            "ridges": [], "lakes": [], "roads": [], "maps": [],
            "rivers": [{"id":"v","name":"V","line":[[-390,0],[280,0]],
                "width_m": 36,"depth_m": 3,"valley_m": 150}],
            "places": [{"id":"port","name":"Port","kind":"settlement","region":"r",
                "at":[180,80],"footprint_m":100,"ground":"pad","size":"town"}]
        }"##,
        )
        .expect("map");
        let c = Continent::new(map, None, 12.);
        // At the authored tip the channel continues, but the valley and
        // land levelling stop. Check all the way beyond the new segment.
        let wall = 280. + 18. + BANK_M;
        assert!(c.valley_at(wall, 0.).unwrap().distance > 20.);
        assert!(c.river_at(wall, 0.).unwrap().distance < 0.01);
        for x in 260..=420 {
            for z in [-9., 0., 9.] {
                let x = x as f32;
                let water = c.water_level(x, z).expect("continuous water");
                assert!(water - c.height(x, z) > 1., "shoal at {x},{z}");
            }
        }
        // The opposite banks stay high by the town, even after cutting
        // the passage to sea.
        for z in [-25., 25.] {
            assert!(c.height(180., z) > c.river_at(180., z).unwrap().surface);
        }
        // The index is private. Both actual consumers must take the same channel
        // (the ground by what lies `beside` a point).
        let code = include_str!("continent.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!code.contains("river_index.at("));
        for (layer, asks) in [("beside", "self.waters(x, z)"), ("water_level", "self.river_at(x, z)")] {
            let start = code.find(&format!("fn {layer}(")).unwrap();
            let body = code[start..].split("\n    }").next().unwrap();
            assert!(
                body.contains(asks),
                "{layer} bypassed the channel"
            );
        }
    }

    /// A river that keeps its height to the coast and then falls down the
    /// last rise into the sea cuts its valley down to a gentle grade
    /// instead: a torrent there drew as white water from bank to bank
    /// (the Valen at Valenport, 2026-12-11).
    #[test]
    fn a_river_runs_into_the_sea_at_a_gentle_grade() {
        // 3.8 km at 11.6 m, then down to the sea over its last 200 m.
        let line: Vec<P2> = (0..=400).map(|k| [k as f32 * 10.0, 0.0]).collect();
        let mut surface: Vec<f32> = line
            .iter()
            .map(|p| {
                if p[0] < 3800.0 {
                    11.6
                } else {
                    11.6 * (4000.0 - p[0]) / 200.0
                }
            })
            .collect();
        graded_to_mouth(&line, &mut surface, 0.0, MOUTH_GRADE);
        for k in 1..line.len() {
            let fall = (surface[k - 1] - surface[k]) / 10.0;
            assert!(
                fall <= MOUTH_GRADE + 1e-5,
                "the river falls {fall:.4} per m at x {}",
                line[k][0]
            );
            assert!(surface[k] <= surface[k - 1] + 1e-6, "the river runs uphill");
        }
        assert_eq!(
            surface[0], 11.6,
            "the river far from the sea keeps its height"
        );
        assert!(surface[400].abs() < 1e-6);
        // A river from the hills keeps its own fall above the coast's rise.
        let line: Vec<P2> = (0..=3000).map(|k| [k as f32 * 10.0, 0.0]).collect();
        let mut surface: Vec<f32> = line
            .iter()
            .map(|p| {
                if p[0] < 26000.0 {
                    268.0 - p[0] * 0.01
                } else {
                    8.0 * (30000.0 - p[0]) / 4000.0
                }
            })
            .collect();
        let before = surface.clone();
        graded_to_mouth(&line, &mut surface, 0.0, MOUTH_GRADE);
        for k in 0..line.len() {
            if line[k][0] < 26000.0 {
                assert_eq!(
                    surface[k], before[k],
                    "the river up in the hills was cut at x {}",
                    line[k][0]
                );
            }
        }
    }

    /// A town on a rise above a river: its pad must not stand as a wall
    /// over the river's levee, but slope down to the bank (the Valen's
    /// mouth at Valenport rose as a 4 m cobble cliff, 2026-12-12).
    #[test]
    fn a_town_above_a_river_slopes_down_to_its_bank() {
        let map: WorldMap = serde_json::from_str(
            r##"{
            "id": "t", "seed": 7, "bounds": [-1200, -1200, 1200, 1200],
            "frame": {"x": "east", "z": "south", "sea_level_m": 0},
            "land": {"blend_m": 120, "relief_scale_m": 900, "relief_octaves": 1,
                     "shore_m": 250, "cliff_shore_m": 40},
            "coast": [[-1150, -1150], [1150, -1150], [1150, 1150], [-1150, 1150]],
            "regions": [{"id": "r", "name": "R", "levels": [1, 5], "biome": "r",
                "outline": [[[-1200, -1200], [1200, -1200], [1200, 1200], [-1200, 1200]]],
                "base_m": 30, "relief_m": 0, "cliffs": false, "colour": "#888888", "alpha": true}],
            "ridges": [{"id": "rise", "line": [[-900, 190], [900, 190]], "height_m": 10, "half_width_m": 90}],
            "rivers": [{"id": "v", "name": "V", "line": [[-800, 0], [800, 0]],
                "width_m": 20, "depth_m": 2, "valley_m": 120}],
            "lakes": [], "roads": [], "maps": [],
            "places": [{"id": "town", "name": "Town", "kind": "settlement", "region": "r",
                "at": [0, 170], "footprint_m": 150, "ground": "pad", "size": "town"}]
        }"##,
        )
        .expect("map");
        let c = Continent::new(map, None, 32.0);
        let r = c.river_at(0.0, 0.0).expect("river");
        // Even inside the bank band, pebbles need a low, shallow surface.
        let edge = r.width_m * 0.5;
        assert_eq!(c.bank_paint(0., edge, r.surface, 0.2), 1.);
        assert_eq!(c.bank_paint(0., edge, r.surface, 1.), 0.);
        assert_eq!(c.bank_paint(0., edge, r.surface + 2., 0.2), 0.);
        assert!(
            c.laked(0.0, 170.0) > r.surface + 3.0,
            "the town should stand well above the river (the case to test)"
        );
        for x in [-60.0f32, 0.0, 60.0] {
            // From the water's edge up to the town.
            let mut z = r.width_m * 0.5;
            while z < 160.0 {
                let (a, b) = (c.height(x, z), c.height(x, z + 2.0));
                assert!(
                    (b - a).abs() <= 1.0,
                    "the ground between the river and the town at ({x}, {z}) rises {:.2} m in 2 m",
                    b - a
                );
                z += 2.0;
            }
        }
    }

    /// A town beside a river on a crest: the pad pulls the land to the
    /// town centre's height, 4 m under the river. The river must still be
    /// held by its banks all along, or the water window floods the town
    /// (Valenport, 2026-12-11).
    #[test]
    fn a_river_past_a_low_town_stays_in_its_bed() {
        let map: WorldMap = serde_json::from_str(
            r##"{
            "id": "t", "seed": 7, "bounds": [-1200, -1200, 1200, 1200],
            "frame": {"x": "east", "z": "south", "sea_level_m": 0},
            "land": {"blend_m": 120, "relief_scale_m": 900, "relief_octaves": 1,
                     "shore_m": 250, "cliff_shore_m": 40},
            "coast": [[-1150, -1150], [1150, -1150], [1150, 1150], [-1150, 1150]],
            "regions": [{"id": "r", "name": "R", "levels": [1, 5], "biome": "r",
                "outline": [[[-1200, -1200], [1200, -1200], [1200, 1200], [-1200, 1200]]],
                "base_m": 30, "relief_m": 0, "cliffs": false, "colour": "#888888", "alpha": true}],
            "ridges": [{"id": "crest", "line": [[-900, 0], [900, 0]], "height_m": 6, "half_width_m": 60}],
            "rivers": [{"id": "v", "name": "V", "line": [[-800, 0], [800, 0]],
                "width_m": 20, "depth_m": 2, "valley_m": 120}],
            "lakes": [], "roads": [], "maps": [],
            "places": [{"id": "town", "name": "Town", "kind": "settlement", "region": "r",
                "at": [0, 170], "footprint_m": 150, "ground": "pad", "size": "town"}]
        }"##,
        )
        .expect("map");
        let c = Continent::new(map, None, 32.0);
        let r = &c.rivers[0];
        // Beyond the cut bank, the land stands over the water (the valley's
        // own levee gives at least 0.2 m), so no water leaves the bed.
        let mut low_town = false;
        for (k, p) in r.line.iter().enumerate() {
            if p[0].abs() > 600.0 {
                continue;
            }
            let water = r.surface[k];
            let edge = r.reach[k].width_m * 0.5 + BANK_M;
            low_town |= c.laked(0.0, 170.0) < water; // the town centre's own level
            for side in [-1.0, 1.0] {
                for d in [
                    edge + 0.5,
                    edge + LEVEE_TOP_M * 0.5,
                    edge + LEVEE_TOP_M - 0.5,
                ] {
                    if c.river_at(p[0], p[1] + side * d).unwrap().distance < edge {
                        continue; // a bend brings the water nearer
                    }
                    let h = c.height(p[0], p[1] + side * d);
                    assert!(
                        h >= water + 0.1,
                        "the bank at ({}, {}) is {h:.2}, the river beside it {water:.2}",
                        p[0],
                        p[1] + side * d
                    );
                }
            }
        }
        assert!(
            low_town,
            "the town's pad should lie under the river (the case to test)"
        );
        // And the town rises to its river: its ground beside the levee is
        // not below the water (Arnd: towns sit above their rivers).
        for (k, p) in r.line.iter().enumerate() {
            if p[0].abs() > 100.0 {
                continue;
            }
            let edge = r.width_m * 0.5 + BANK_M;
            for d in [edge + LEVEE_TOP_M + 2.0, edge + LEVEE_TOP_M + 10.0] {
                let h = c.height(p[0], p[1] + d);
                assert!(
                    h >= r.surface[k] - 0.05,
                    "the town at ({}, {}) is {h:.2}, under the river beside it ({:.2})",
                    p[0],
                    p[1] + d,
                    r.surface[k]
                );
            }
        }
    }
}

/// Lowers the last fall of a river into the sea to `grade`: the stretch
/// whose water stands no higher than it does `COAST_FALL_M` from the mouth
/// (the coast's last rise) runs at most `grade` above the mouth's level
/// `end`. The river further up keeps its own fall, gorges and rapids.
fn graded_to_mouth(line: &[P2], surface: &mut [f32], end: f32, grade: f32) {
    let n = line.len();
    let mut along = vec![0.0f32; n];
    for k in (0..n.saturating_sub(1)).rev() {
        along[k] = along[k + 1] + flat::dist(line[k + 1], line[k]);
    }
    let Some(top) = (0..n)
        .rev()
        .find(|&k| along[k] >= COAST_FALL_M)
        .map(|k| surface[k])
    else {
        return;
    };
    for k in (0..n).rev() {
        if surface[k] > top + 1e-4 {
            break;
        }
        surface[k] = surface[k].min(end + grade * along[k]);
    }
}

pub mod arch;
mod bedrock;
pub mod coral;
pub mod kelp;
pub mod lagoon;
mod country;
pub mod lava_run;
mod rivers;
mod rugged;
pub use rivers::{Reach, RiverLine, RiverNear, RiverStep};
pub mod canopy;
pub mod figure;
pub mod giants;
mod district;
pub use district::{
    District, DistrictSample, Edge as DistrictEdge, OldRoad, PassageFloor, PassageKind, Rock, RockPeaks, Way,
};
pub mod holds;
pub mod thornwall;
pub mod veyn;
pub mod valley;
pub mod volcano;
