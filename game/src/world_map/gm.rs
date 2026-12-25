//! The GM's survey of the land for the world map (Arnd, 2026-12-18: "map
//! layers just in GM mode ... everything that helps to understand the
//! areas"): what the land is made of, sampled straight from the
//! [`Continent`] the game walks on, not from the baked atlas.
//!
//! The map asks for the window it shows, at about one sample per two
//! screen pixels; a background thread samples it (a coarse pass first,
//! then the fine one) and colours every raster layer at once, so switching
//! layers costs one texture upload. Nothing here runs on the main thread
//! but reading the finished grid under the pointer. Players without the GM
//! switch never start the thread.

use crate::encounters::Camp;
use engine::egui::{self, Color32};
use solvane_areas::continent::{Continent, PassageKind};
use solvane_areas::{life::LevelField, Area};
use solvane_rules::{data::Rank, Rules};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// A region as the GM layers name and colour it.
pub struct GmRegion {
    pub name: String,
    pub levels: [u32; 2],
    pub colour: [u8; 3],
    pub label_at: [f32; 2],
    pub outline: Vec<Vec<[f32; 2]>>,
}

/// What kind of encounter a camp is, for its mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampKind {
    Wild,
    /// A start town's ring of easy camps.
    Starter,
    /// A town's guards.
    Watch,
    /// Out only now and then (a start town's roaming boss).
    Roamer,
}

/// A planned camp: where, how strong, who, and the way its patrol walks.
pub struct GmCamp {
    pub id: String,
    pub name: String,
    pub at: [f32; 2],
    pub levels: [u32; 2],
    pub rank: Rank,
    pub count: usize,
    pub creatures: String,
    pub route: Vec<[f32; 2]>,
    pub under: bool,
    pub rare: bool,
    pub kind: CampKind,
}

/// A way through a district's blocks (a tunnel or a gully).
pub struct GmWay {
    pub made: bool,
    pub line: Vec<[f32; 2]>,
    /// Neck, middle and radius of each side room.
    pub rooms: Vec<([f32; 2], [f32; 2], f32)>,
    pub mouths: Vec<[f32; 2]>,
}

/// Everything the GM layers are drawn from, gathered once in play
/// preparation (cheap: the land itself is only sampled on demand).
pub struct GmSource {
    continent: Arc<Continent>,
    area: Arc<Area>,
    field: LevelField,
    pub bounds: [f32; 4],
    pub regions: Vec<GmRegion>,
    pub camps: Vec<GmCamp>,
    pub ways: Vec<GmWay>,
    pub ways_up: Vec<Vec<[f32; 2]>>,
    /// The districts' bounding boxes (min x, min z, max x, max z).
    pub districts: Vec<[f32; 4]>,
    /// Where the map's places stand (seeds for the reach layer).
    seeds: Vec<[f32; 2]>,
}

impl GmSource {
    pub fn new(
        continent: &Arc<Continent>,
        area: &Arc<Area>,
        field: &LevelField,
        camps: &[Camp],
        rules: &Rules,
    ) -> Self {
        let map = &continent.map;
        let regions = map
            .regions
            .iter()
            .map(|r| GmRegion {
                name: r.name.clone(),
                levels: r.levels,
                colour: r.colour.0,
                label_at: r.label_at.unwrap_or_else(|| centroid(&r.outline)),
                outline: r.outline.clone(),
            })
            .collect();
        let ranks: HashMap<&str, Rank> = (rules.bestiary.creatures.iter())
            .map(|m| (m.id.as_str(), m.rank))
            .chain(
                rules
                    .bestiary
                    .bosses
                    .iter()
                    .map(|m| (m.id.as_str(), m.rank)),
            )
            .collect();
        let ways = (continent.districts.iter())
            .flat_map(|d| d.ways())
            .map(|w| GmWay {
                made: w.kind == PassageKind::Made,
                line: w.line.clone(),
                rooms: w.rooms.clone(),
                mouths: w.mouths.iter().map(|(m, _)| *m).collect(),
            })
            .collect();
        let mut marks: Vec<_> = camps.iter().map(|c| gm_camp(c, &ranks)).collect();
        for w in &continent.dungeons {
            let levels = if let Some(d) = w.delve() {
                d.levels
            } else if let Some(h) = w.hollow() {
                [h.level; 2]
            } else {
                continue;
            };
            for (id, [x, _, z]) in crate::encounters::EncountersFile::room_pins(w) {
                marks.push(GmCamp {
                    id,
                    name: w.file().name.clone(),
                    at: [x, z],
                    levels,
                    rank: Rank::Standard,
                    count: 0,
                    creatures: String::new(),
                    route: vec![],
                    under: true,
                    rare: false,
                    kind: CampKind::Wild,
                });
            }
        }
        GmSource {
            continent: continent.clone(),
            area: area.clone(),
            field: field.clone(),
            bounds: map.bounds,
            regions,
            camps: marks,
            ways,
            ways_up: continent
                .districts
                .iter()
                .flat_map(|d| d.ways_up())
                .collect(),
            districts: continent.districts.iter().map(|d| d.bbox).collect(),
            seeds: map.places.iter().map(|p| p.at).collect(),
        }
    }

    /// Everything the layers show at one point of the land.
    fn sample(&self, x: f32, z: f32) -> Sample {
        let c = &*self.continent;
        let h = c.height(x, z);
        let region = c.region_index(x, z);
        let water = c.water_level(x, z).is_some_and(|l| l > h) || h < 0.0;
        let road = c
            .road_at(x, z)
            .is_some_and(|r| r.distance < r.width_m * 0.5);
        let form = c.landform_at(region, x, z).unwrap_or_default();
        let in_patch = c.outside_patch(x, z) <= 0.0;
        // The hand-built patch keeps its own fields and homes.
        let (field, home) = if in_patch {
            let field = self.area.cover(x, z).in_field as u8 as f32;
            (field, self.area.home_share(x, z))
        } else {
            let home = c
                .farm(region)
                .map_or(0.0, |f| c.home_share(region, f, x, z));
            (c.field_at(x, z), home)
        };
        let mut flags = 0;
        for (on, flag) in [(water, WATER), (road, ROAD), (in_patch, PATCH)] {
            if on {
                flags |= flag;
            }
        }
        if !c.districts.is_empty() {
            if c.rock_at(x, z).is_some() {
                flags |= ROCK;
            }
            if c.on_passage(x, z, 0.0) {
                flags |= WAY;
                if c.in_made_passage(x, z, 0.0) {
                    flags |= MADE;
                }
            }
        }
        let level = if water {
            0
        } else {
            self.field.at(c, [x, z]).round().clamp(1.0, 255.0) as u8
        };
        Sample {
            h,
            region: region.min(255) as u8,
            level,
            cliff: unit(form.cliff),
            talus: unit(form.talus),
            top: unit(form.top),
            field: unit(field),
            home: unit(home),
            wood: unit(crate::land::tree_cover(&self.area, c, x, z)),
            flags,
        }
    }

    /// Samples `rect` every `step` metres on a few low-priority threads;
    /// `None` once a newer window is wanted (`latest` moved on from `gen`).
    fn survey(&self, rect: [f32; 4], step: f32, gen: u64, latest: &AtomicU64) -> Option<Grid> {
        let n = [
            (((rect[2] - rect[0]) / step).ceil() as usize).max(2),
            (((rect[3] - rect[1]) / step).ceil() as usize).max(2),
        ];
        let mut cells = vec![Sample::default(); n[0] * n[1]];
        let threads = std::thread::available_parallelism().map_or(2, |t| t.get());
        let threads = threads.saturating_sub(1).clamp(1, 8);
        let rows = n[1].div_ceil(threads);
        std::thread::scope(|s| {
            for (t, chunk) in cells.chunks_mut(rows * n[0]).enumerate() {
                s.spawn(move || {
                    engine::parallel::background_thread();
                    for (k, cell) in chunk.iter_mut().enumerate() {
                        if k % n[0] == 0 && latest.load(Ordering::Relaxed) != gen {
                            return;
                        }
                        let (i, j) = (k % n[0], t * rows + k / n[0]);
                        let x = rect[0] + (i as f32 + 0.5) * step;
                        let z = rect[1] + (j as f32 + 0.5) * step;
                        *cell = self.sample(x, z);
                    }
                });
            }
        });
        (latest.load(Ordering::Relaxed) == gen).then_some(Grid {
            rect,
            step,
            n,
            cells,
        })
    }
}

fn gm_camp(c: &Camp, ranks: &HashMap<&str, Rank>) -> GmCamp {
    let mut levels = [u32::MAX, 0];
    let mut rank = Rank::Minion;
    let mut names: Vec<&str> = Vec::new();
    for m in &c.mobs {
        levels = [levels[0].min(m.level), levels[1].max(m.level)];
        let r = ranks
            .get(m.creature.as_str())
            .copied()
            .unwrap_or(Rank::Standard);
        if rank_order(r) > rank_order(rank) {
            rank = r;
        }
        if !names.contains(&m.creature.as_str()) {
            names.push(&m.creature);
        }
    }
    if c.mobs.is_empty() {
        levels = [0, 0];
    }
    let more = names.len().saturating_sub(3);
    let mut creatures = names[..names.len().min(3)].join(", ").replace('_', " ");
    if more > 0 {
        creatures.push_str(&format!(" and {more} more"));
    }
    let kind = if c.watch.is_some() {
        CampKind::Watch
    } else if c.window.is_some() {
        CampKind::Roamer
    } else if c.starter {
        CampKind::Starter
    } else {
        CampKind::Wild
    };
    let route = c.patrol.as_ref().map_or(Vec::new(), |p| {
        let mut r = vec![c.at];
        r.extend(p.route.iter().map(|[x, z]| [c.at[0] + x, c.at[1] + z]));
        r
    });
    GmCamp {
        id: c.id.clone(),
        name: c.name.clone(),
        at: c.at,
        levels,
        rank,
        count: c.mobs.len(),
        creatures,
        route,
        under: c.y.is_some(),
        rare: !c.named.is_empty(),
        kind,
    }
}

pub fn rank_order(r: Rank) -> u8 {
    match r {
        Rank::Minion => 0,
        Rank::Standard => 1,
        Rank::Veteran => 2,
        Rank::Boss => 3,
        Rank::Sovereign => 4,
    }
}

fn centroid(outline: &[Vec<[f32; 2]>]) -> [f32; 2] {
    let pts: Vec<&[f32; 2]> = outline.iter().flatten().collect();
    let n = pts.len().max(1) as f32;
    [
        pts.iter().map(|p| p[0]).sum::<f32>() / n,
        pts.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

fn unit(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub const WATER: u8 = 1;
pub const ROAD: u8 = 2;
pub const PATCH: u8 = 4;
/// Rock over the land (a district's overhangs and tunnel roofs).
pub const ROCK: u8 = 8;
/// On the floor of a way through a district (tunnel or gully).
pub const WAY: u8 = 16;
/// ... and that way is a made one.
pub const MADE: u8 = 32;

/// One point of the survey.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Sample {
    pub h: f32,
    pub region: u8,
    /// The creatures' level here (the level field), 0 on water.
    pub level: u8,
    pub cliff: u8,
    pub talus: u8,
    pub top: u8,
    pub field: u8,
    /// How much a farming home nearby keeps fields here.
    pub home: u8,
    pub wood: u8,
    pub flags: u8,
}

impl Sample {
    pub fn is(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }
}

/// A window of the land sampled on a square lattice, row by row from the
/// north-west (min x, min z).
pub struct Grid {
    pub rect: [f32; 4],
    pub step: f32,
    pub n: [usize; 2],
    pub cells: Vec<Sample>,
}

impl Grid {
    /// The area the samples cover (n x step from the window's corner).
    pub fn extent(&self) -> [f32; 4] {
        let [x, z] = [self.rect[0], self.rect[1]];
        [
            x,
            z,
            x + self.n[0] as f32 * self.step,
            z + self.n[1] as f32 * self.step,
        ]
    }

    pub fn at(&self, p: [f32; 2]) -> Option<&Sample> {
        let i = ((p[0] - self.rect[0]) / self.step).floor();
        let j = ((p[1] - self.rect[1]) / self.step).floor();
        if i < 0.0 || j < 0.0 || i as usize >= self.n[0] || j as usize >= self.n[1] {
            return None;
        }
        Some(&self.cells[j as usize * self.n[0] + i as usize])
    }

    fn cell(&self, i: usize, j: usize) -> &Sample {
        &self.cells[j.min(self.n[1] - 1) * self.n[0] + i.min(self.n[0] - 1)]
    }

    /// The land's gradient at a sample (rise per metre east and south).
    fn gradient(&self, i: usize, j: usize) -> (f32, f32) {
        let h = |i: usize, j: usize| self.cell(i, j).h;
        let (l, r) = (i.saturating_sub(1), (i + 1).min(self.n[0] - 1));
        let (u, d) = (j.saturating_sub(1), (j + 1).min(self.n[1] - 1));
        let gx = (h(r, j) - h(l, j)) / (((r - l).max(1)) as f32 * self.step);
        let gz = (h(i, d) - h(i, u)) / (((d - u).max(1)) as f32 * self.step);
        (gx, gz)
    }

    /// Rise per metre at the sample under a point.
    pub fn slope_at(&self, p: [f32; 2]) -> Option<f32> {
        let i = ((p[0] - self.rect[0]) / self.step).floor();
        let j = ((p[1] - self.rect[1]) / self.step).floor();
        if i < 0.0 || j < 0.0 || i as usize >= self.n[0] || j as usize >= self.n[1] {
            return None;
        }
        let (gx, gz) = self.gradient(i as usize, j as usize);
        Some(gx.hypot(gz))
    }
}

// ------------------------------------------------------------- layers

/// A colour wash over the map: one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Relief,
    Slope,
    Regions,
    Landforms,
    Farmland,
    Woods,
    Levels,
    Reach,
}

impl Layer {
    pub const ALL: [Layer; 8] = [
        Layer::Relief,
        Layer::Slope,
        Layer::Regions,
        Layer::Landforms,
        Layer::Farmland,
        Layer::Woods,
        Layer::Levels,
        Layer::Reach,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Layer::Relief => "Relief",
            Layer::Slope => "Slope",
            Layer::Regions => "Regions",
            Layer::Landforms => "Landforms",
            Layer::Farmland => "Fields",
            Layer::Woods => "Woods",
            Layer::Levels => "Mob levels",
            Layer::Reach => "Reach",
        }
    }

    /// What its colours mean (the panel's tooltip).
    pub fn key(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Layer::Relief => &[
                ("Height in colour, lit from the north-west.", "tip"),
                (
                    "Green low, ochre and brown higher, white peaks; roads tan, water blue.",
                    "quiet",
                ),
            ],
            Layer::Slope => &[
                ("How steep the ground is.", "tip"),
                (
                    "Yellow from 15°, orange from 30°, red from 45° (too steep to walk up).",
                    "quiet",
                ),
            ],
            Layer::Regions => &[
                (
                    "Each region in its own colour; the borders are darker.",
                    "tip",
                ),
                (
                    "The region borders overlay names each with its levels.",
                    "quiet",
                ),
            ],
            Layer::Landforms => &[
                (
                    "Red cliffs, ochre talus, teal flat tops (mesas, scarps, blocks).",
                    "tip",
                ),
                (
                    "Purple: rock overhead. Orange: natural way through. Crimson: made tunnel.",
                    "quiet",
                ),
            ],
            Layer::Farmland => &[
                ("Gold: fields and orchards.", "tip"),
                (
                    "Green: within reach of a farming home (where fields may grow).",
                    "quiet",
                ),
            ],
            Layer::Woods => &[("How wooded the land is, from the tree clumps.", "tip")],
            Layer::Levels => &[
                (
                    "The creatures' level by place (the level field), not by camp.",
                    "tip",
                ),
                (
                    "Blue 1, green 10, yellow 20, orange 35, red 50, purple 60.",
                    "quiet",
                ),
            ],
            Layer::Reach => &[
                (
                    "Red: level ground one cannot walk to from a road or a place in view.",
                    "tip",
                ),
                (
                    "Dark: too steep. Needs a close zoom (6 m or finer).",
                    "quiet",
                ),
            ],
        }
    }
}

/// Finer than this, in metres per sample, the reach layer means something
/// (coarser samples average cliffs away).
pub const REACH_STEP_M: f32 = 6.0;

/// The heights one can step between neighbouring samples, per metre.
const WALK_GRADE: f32 = 0.85;

/// Every layer's picture of a grid, in [`Layer::ALL`] order, and the contours.
fn paint_all(grid: &Grid, src: &GmSource) -> (Vec<egui::ColorImage>, egui::ColorImage) {
    let reach = reach(grid, &seeds_in(grid, src));
    let layers = Layer::ALL
        .iter()
        .map(|&l| paint(grid, l, &src.regions, &reach))
        .collect();
    (layers, contours(grid))
}

/// Seeds of the reach layer: the map's places in the window.
fn seeds_in(grid: &Grid, src: &GmSource) -> Vec<usize> {
    let e = grid.extent();
    src.seeds
        .iter()
        .filter(|p| (e[0]..e[2]).contains(&p[0]) && (e[1]..e[3]).contains(&p[1]))
        .map(|p| {
            let i = ((p[0] - grid.rect[0]) / grid.step) as usize;
            let j = ((p[1] - grid.rect[1]) / grid.step) as usize;
            j.min(grid.n[1] - 1) * grid.n[0] + i.min(grid.n[0] - 1)
        })
        .collect()
}

/// Reach on foot: 1 reached from a road or a seed, 2 level ground not
/// reached, 3 too steep, 0 water (or the grid too coarse to say).
pub fn reach(grid: &Grid, seeds: &[usize]) -> Vec<u8> {
    let [w, h] = grid.n;
    let mut out = vec![0u8; w * h];
    if grid.step > REACH_STEP_M {
        return out;
    }
    let mut queue = VecDeque::new();
    for (k, c) in grid.cells.iter().enumerate() {
        if c.is(WATER) {
            continue;
        }
        let (gx, gz) = grid.gradient(k % w, k / w);
        out[k] = if gx.hypot(gz) > WALK_GRADE { 3 } else { 2 };
        if c.is(ROAD) || seeds.contains(&k) {
            out[k] = 1;
            queue.push_back(k);
        }
    }
    let rise = WALK_GRADE * grid.step;
    while let Some(k) = queue.pop_front() {
        let (i, j) = (k % w, k / w);
        let near = [
            (i > 0).then(|| k - 1),
            (i + 1 < w).then(|| k + 1),
            (j > 0).then(|| k - w),
            (j + 1 < h).then(|| k + w),
        ];
        for n in near.into_iter().flatten() {
            if out[n] == 0 || out[n] == 1 {
                continue;
            }
            if (grid.cells[n].h - grid.cells[k].h).abs() <= rise {
                out[n] = 1;
                queue.push_back(n);
            }
        }
    }
    out
}

/// A colour over the map at `alpha`, premultiplied in linear light as the
/// UI composites it (as the peril wash does).
fn wash(rgb: [u8; 3], alpha: f32) -> Color32 {
    use egui::ecolor::{gamma_u8_from_linear_f32, linear_f32_from_gamma_u8};
    let a = alpha.clamp(0.0, 1.0);
    let ch = |c: u8| gamma_u8_from_linear_f32(linear_f32_from_gamma_u8(c) * a);
    Color32::from_rgba_premultiplied(
        ch(rgb[0]),
        ch(rgb[1]),
        ch(rgb[2]),
        (a * 255.0).round() as u8,
    )
}

/// A colour on a ramp of (value, colour) stops.
fn ramp(stops: &[(f32, [u8; 3])], v: f32) -> [u8; 3] {
    let k = stops.iter().position(|s| s.0 > v).unwrap_or(stops.len());
    if k == 0 {
        return stops[0].1;
    }
    if k == stops.len() {
        return stops[k - 1].1;
    }
    let (a, b) = (stops[k - 1], stops[k]);
    let t = (v - a.0) / (b.0 - a.0);
    let mix = |c: usize| (a.1[c] as f32 + (b.1[c] as f32 - a.1[c] as f32) * t).round() as u8;
    [mix(0), mix(1), mix(2)]
}

const HEIGHTS: [(f32, [u8; 3]); 7] = [
    (0.0, [96, 128, 72]),
    (40.0, [134, 150, 84]),
    (100.0, [176, 168, 104]),
    (200.0, [176, 140, 96]),
    (350.0, [150, 120, 104]),
    (600.0, [200, 196, 190]),
    (900.0, [245, 245, 245]),
];

pub const LEVELS: [(f32, [u8; 3]); 6] = [
    (1.0, [90, 140, 200]),
    (10.0, [60, 170, 80]),
    (20.0, [230, 200, 60]),
    (35.0, [220, 120, 40]),
    (50.0, [200, 40, 50]),
    (60.0, [130, 30, 130]),
];

/// The colour of a creature level, as the level layer and the camp marks use it.
pub fn level_colour(level: f32) -> [u8; 3] {
    ramp(&LEVELS, level)
}

fn paint(grid: &Grid, layer: Layer, regions: &[GmRegion], reach: &[u8]) -> egui::ColorImage {
    let [w, _] = grid.n;
    let pixels = (grid.cells.iter().enumerate())
        .map(|(k, c)| {
            let (i, j) = (k % w, k / w);
            match layer {
                Layer::Relief => relief(grid, c, i, j),
                Layer::Regions | Layer::Woods | Layer::Farmland if c.is(WATER) => {
                    Color32::TRANSPARENT
                }
                Layer::Slope => {
                    let (gx, gz) = grid.gradient(i, j);
                    let deg = gx.hypot(gz).atan().to_degrees();
                    match deg {
                        _ if c.is(WATER) || deg < 15.0 => Color32::TRANSPARENT,
                        _ if deg < 30.0 => wash([235, 205, 60], 0.45),
                        _ if deg < 45.0 => wash([230, 130, 40], 0.6),
                        _ => wash([200, 30, 40], 0.7),
                    }
                }
                Layer::Regions => {
                    let r = regions
                        .get(c.region as usize)
                        .map_or([128; 3], |r| r.colour);
                    let edge = grid.cell(i + 1, j).region != c.region
                        || grid.cell(i, j + 1).region != c.region;
                    if edge {
                        wash([40, 30, 20], 0.85)
                    } else {
                        wash(r, 0.55)
                    }
                }
                Layer::Landforms => landform(c),
                Layer::Farmland if c.field > 0 => {
                    wash([235, 190, 60], c.field as f32 / 255.0 * 0.8)
                }
                Layer::Farmland => wash([60, 170, 90], c.home as f32 / 255.0 * 0.35),
                Layer::Woods => wash([30, 120, 50], c.wood as f32 / 255.0 * 0.75),
                Layer::Levels if c.level == 0 => Color32::TRANSPARENT,
                Layer::Levels => wash(level_colour(c.level as f32), 0.55),
                Layer::Reach => match reach[k] {
                    2 => wash([220, 30, 40], 0.6),
                    3 => wash([30, 20, 20], 0.45),
                    _ => Color32::TRANSPARENT,
                },
            }
        })
        .collect();
    egui::ColorImage::new(grid.n, pixels)
}

fn relief(grid: &Grid, c: &Sample, i: usize, j: usize) -> Color32 {
    if c.is(WATER) {
        return Color32::from_rgb(70, 110, 150);
    }
    if c.is(ROAD) {
        return Color32::from_rgb(214, 196, 150);
    }
    let (gx, gz) = grid.gradient(i, j);
    // Lit from the north-west, high: map north is towards -z.
    let n = [-gx, 1.0, -gz];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let sun = [-0.5, 0.7, -0.5];
    let lit = ((n[0] * sun[0] + n[1] * sun[1] + n[2] * sun[2]) / len / 0.995).max(0.0);
    let k = (0.45 + 0.7 * lit).min(1.25);
    let [r, g, b] = ramp(&HEIGHTS, c.h);
    let s = |v: u8| (v as f32 * k).min(255.0) as u8;
    Color32::from_rgb(s(r), s(g), s(b))
}

fn landform(c: &Sample) -> Color32 {
    if c.is(MADE) {
        return wash([200, 20, 50], 0.85);
    }
    if c.is(WAY) {
        return wash([255, 140, 0], 0.8);
    }
    if c.is(ROCK) {
        return wash([140, 60, 200], 0.7);
    }
    let parts = [
        (c.cliff, [210, 60, 50]),
        (c.talus, [200, 150, 60]),
        (c.top, [40, 170, 170]),
    ];
    let (v, rgb) = parts
        .iter()
        .max_by_key(|p| p.0)
        .copied()
        .unwrap_or((0, [0; 3]));
    wash(rgb, v as f32 / 255.0 * 0.75)
}

/// The height between contour lines for a sample spacing, metres.
pub fn contour_interval(step: f32) -> f32 {
    match step {
        s if s <= 2.0 => 5.0,
        s if s <= 5.0 => 10.0,
        s if s <= 15.0 => 25.0,
        s if s <= 40.0 => 50.0,
        _ => 100.0,
    }
}

fn contours(grid: &Grid) -> egui::ColorImage {
    let [w, _] = grid.n;
    let every = contour_interval(grid.step);
    let band = |c: &Sample| (c.h / every).floor() as i32;
    let pixels = (grid.cells.iter().enumerate())
        .map(|(k, c)| {
            let (i, j) = (k % w, k / w);
            let (r, d) = (grid.cell(i + 1, j), grid.cell(i, j + 1));
            let me = band(c);
            let cross = [band(r), band(d)].into_iter().find(|b| *b != me);
            match cross {
                _ if c.is(WATER) => Color32::TRANSPARENT,
                // Every fifth line is an index line, darker.
                Some(b) if me.max(b) % 5 == 0 => wash([70, 40, 20], 0.85),
                Some(_) => wash([110, 70, 40], 0.55),
                None => Color32::TRANSPARENT,
            }
        })
        .collect();
    egui::ColorImage::new(grid.n, pixels)
}

// ------------------------------------------------------------- worker

struct Ask {
    rect: [f32; 4],
    step: f32,
    gen: u64,
}

/// A finished window: the grid and every layer's picture of it.
pub struct Survey {
    pub gen: u64,
    pub grid: Arc<Grid>,
    pub layers: Vec<egui::ColorImage>,
    pub contours: egui::ColorImage,
    /// The fine pass (the coarse one comes first).
    pub fine: bool,
}

/// The thread that samples the windows the GM map asks for.
pub struct Surveyor {
    jobs: Sender<Ask>,
    done: Receiver<Survey>,
    latest: Arc<AtomicU64>,
}

impl Surveyor {
    pub fn start(src: Arc<GmSource>) -> Result<Self, String> {
        let (jobs, rx) = channel::<Ask>();
        let (tx, done) = channel::<Survey>();
        let latest = Arc::new(AtomicU64::new(0));
        let newest = latest.clone();
        engine::parallel::spawn_background("gm map survey", move || {
            while let Ok(mut ask) = rx.recv() {
                // Only the newest window matters.
                while let Ok(newer) = rx.try_recv() {
                    ask = newer;
                }
                for (step, fine) in [(ask.step * 4.0, false), (ask.step, true)] {
                    let Some(grid) = src.survey(ask.rect, step, ask.gen, &newest) else {
                        break;
                    };
                    let (layers, contours) = paint_all(&grid, &src);
                    let s = Survey {
                        gen: ask.gen,
                        grid: Arc::new(grid),
                        layers,
                        contours,
                        fine,
                    };
                    if tx.send(s).is_err() {
                        return;
                    }
                }
            }
        })
        .map_err(|e| format!("gm map survey thread: {e}"))?;
        Ok(Surveyor { jobs, done, latest })
    }

    /// Asks for a window; an older one still being sampled is dropped.
    pub fn ask(&self, rect: [f32; 4], step: f32, gen: u64) {
        self.latest.store(gen, Ordering::Relaxed);
        let _ = self.jobs.send(Ask { rect, step, gen });
    }

    pub fn finished(&self) -> Vec<Survey> {
        self.done.try_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(n: usize, step: f32, h: impl Fn(usize, usize) -> f32) -> Grid {
        let cells = (0..n * n)
            .map(|k| Sample {
                h: h(k % n, k / n),
                level: 5,
                ..Default::default()
            })
            .collect();
        Grid {
            rect: [0.0, 0.0, n as f32 * step, n as f32 * step],
            step,
            n: [n, n],
            cells,
        }
    }

    #[test]
    fn reach_stops_at_cliffs_and_finds_shut_in_tops() {
        // A flat plain with a 20 m high plateau in the middle, sheer all round.
        let mut g = grid(30, 2.0, |i, j| {
            if (10..20).contains(&i) && (10..20).contains(&j) {
                20.0
            } else {
                0.0
            }
        });
        g.cells[0].flags |= ROAD;
        let r = reach(&g, &[]);
        assert_eq!(r[0], 1);
        assert_eq!(r[29 * 30 + 29], 1, "the plain is reached round the plateau");
        assert_eq!(r[15 * 30 + 15], 2, "the plateau's top is shut in");
        assert_eq!(r[10 * 30 + 15], 3, "its rim is too steep");
        // A seed on the top reaches it.
        let r = reach(&g, &[15 * 30 + 15]);
        assert_eq!(r[14 * 30 + 14], 1);
        // Too coarse a grid says nothing.
        let coarse = grid(4, 20.0, |_, _| 0.0);
        assert!(reach(&coarse, &[0]).iter().all(|v| *v == 0));
    }

    #[test]
    fn contours_follow_the_interval_and_skip_water() {
        assert_eq!(contour_interval(1.0), 5.0);
        assert_eq!(contour_interval(30.0), 50.0);
        // A ramp rising 1 m a sample: a line every 5 samples at 2 m spacing.
        let mut g = grid(20, 2.0, |i, _| i as f32);
        let img = contours(&g);
        let lines = (0..20).filter(|i| img.pixels[5 * 20 + i].a() > 0).count();
        assert_eq!(lines, 3);
        for c in &mut g.cells {
            c.flags |= WATER;
        }
        assert!(contours(&g).pixels.iter().all(|p| p.a() == 0));
    }

    #[test]
    fn grid_lookups_and_level_colours() {
        let g = grid(10, 4.0, |i, j| (i + 10 * j) as f32);
        assert_eq!(g.at([5.0, 9.0]).unwrap().h, 21.0);
        assert!(g.at([-1.0, 0.0]).is_none());
        assert!(g.at([40.5, 0.0]).is_none());
        assert!((g.slope_at([20.0, 20.0]).unwrap() - (0.0625f32 + 6.25).sqrt()).abs() < 1e-4);
        assert_eq!(level_colour(1.0), LEVELS[0].1);
        assert_eq!(level_colour(70.0), LEVELS[5].1);
        assert_eq!(level_colour(15.0), [145, 185, 70]);
    }
}
