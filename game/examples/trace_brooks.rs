//! Trace the brooks of a continent from its land: where rain falling on it
//! would gather and run, down to a river, a lake or the sea. Writes
//! `data/world/veridia/brooks.json` and a map to look at:
//! `cargo run --release -p solvane_game --example trace_brooks -- [<out.jpg>]`
//!
//! Run it again when the land under the brooks has changed much (a new
//! region shape, a moved town). The water lies on the land by itself
//! ([`solvane_areas::continent`]), so a small change needs no new trace;
//! the slow test `every_brook_runs_down_its_own_bed` says when it does.
//!
//! How: the land is sampled on a grid. From every sea, lake and river cell
//! the land is flooded upwards, lowest first, which gives each cell the way
//! its rain leaves by. The rain of every cell is added down those ways, and
//! where enough has gathered a brook begins. Towns, dungeons, camps and
//! everything else placed by hand are walls to it.
use rayon::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::Warren;
use solvane_areas::world::{WorldMap, P2};
use solvane_base::flat;
use solvane_game::land;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// The grid's cell, metres.
const CELL: f32 = 8.0;
/// Rain that must have gathered before a brook begins, km2 of green land.
const HEAD_KM2: f32 = 0.028;
/// No brook shorter than this, metres.
const SHORTEST_M: f32 = 130.0;
/// How deep a brook may cut through a rise in its way, metres.
const DEEPEST_CUT_M: f32 = 3.8;
/// How near two brooks may run side by side, metres.
const APART_M: f32 = 95.0;
/// A road is this much higher to a brook than it is, so that brooks cross
/// roads and do not run along them.
const ROAD_WALL_M: f32 = 3.0;
/// How far a road may stand over or under the land where a brook crosses it.
const HIGHEST_FORD_M: f32 = 1.6;
/// Steeper than this (rise per metre) the land is a cliff: no brook.
const CLIFF: f32 = 0.85;

/// How much of the rain on a region runs off in brooks.
fn rain(region: &str) -> f32 {
    match region {
        // Nothing but ash, salt and hot rock.
        "the_soot_glass_caldera" | "the_ashen_marches" => 0.15,
        "grom_vash_the_red_crags" | "the_eastern_bloodsteppe" => 0.3,
        "the_veil_scarred_basin" | "the_sundered_coast_shattered_shoals" => 0.5,
        "cinderwick_the_brass_quays" | "solkara_the_ember_terraces" => 0.6,
        "oakhaven_the_pineward_march" | "the_whispering_deepwood" | "the_verdant_rim_jungles" => {
            1.4
        }
        "brambleford_vale"
        | "the_amber_riverlands"
        | "suncoast_downs"
        | "the_ironspine_highlands" => 1.5,
        _ => 1.0,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Land,
    /// Sea, lake or river: where brooks end.
    Water,
    /// No brook runs here.
    Wall,
}

struct Lay {
    nx: usize,
    nz: usize,
    at: [f32; 2],
    kind: Vec<Kind>,
    height: Vec<f32>,
    rain: Vec<f32>,
    road: Vec<bool>,
}

impl Lay {
    fn spot(&self, k: usize) -> P2 {
        [
            self.at[0] + (k % self.nx) as f32 * CELL,
            self.at[1] + (k / self.nx) as f32 * CELL,
        ]
    }

    fn beside(&self, k: usize) -> impl Iterator<Item = (usize, f32)> + '_ {
        let (i, j) = ((k % self.nx) as isize, (k / self.nx) as isize);
        (-1..=1)
            .flat_map(move |dj| (-1..=1).map(move |di| (di, dj)))
            .filter_map(move |(di, dj)| {
                let (a, b) = (i + di, j + dj);
                let inside = a >= 0 && b >= 0 && a < self.nx as isize && b < self.nz as isize;
                let step = if di != 0 && dj != 0 {
                    CELL * std::f32::consts::SQRT_2
                } else {
                    CELL
                };
                ((di, dj) != (0, 0) && inside).then(|| (b as usize * self.nx + a as usize, step))
            })
    }

    fn survey(c: &Continent) -> Lay {
        let b = c.map.bounds;
        let (nx, nz) = (
            ((b[2] - b[0]) / CELL) as usize,
            ((b[3] - b[1]) / CELL) as usize,
        );
        let cells: Vec<(Kind, f32, f32, bool)> = (0..nx * nz)
            .into_par_iter()
            .map(|k| {
                let p = [b[0] + (k % nx) as f32 * CELL, b[1] + (k / nx) as f32 * CELL];
                let (kind, h) = ground(c, p);
                let rain = c
                    .regions_at(p[0], p[1])
                    .iter()
                    .map(|(r, w)| w * rain(&c.map.regions[*r].id))
                    .sum();
                let road = c
                    .road_at(p[0], p[1])
                    .is_some_and(|r| r.distance < r.width_m * 0.5 + 7.0);
                (kind, h, rain, road)
            })
            .collect();
        let mut lay = Lay {
            nx,
            nz,
            at: [b[0], b[1]],
            kind: cells.iter().map(|c| c.0).collect(),
            height: cells.iter().map(|c| c.1).collect(),
            rain: cells.iter().map(|c| c.2).collect(),
            road: cells.iter().map(|c| c.3).collect(),
        };
        // Cliffs, seen between neighbours.
        let cliffs: Vec<usize> = (0..nx * nz)
            .into_par_iter()
            .filter(|&k| {
                lay.kind[k] == Kind::Land
                    && lay.beside(k).any(|(m, step)| {
                        lay.kind[m] == Kind::Land
                            && (lay.height[m] - lay.height[k]).abs() > CLIFF * step
                    })
            })
            .collect();
        for k in cliffs {
            lay.kind[k] = Kind::Wall;
        }
        lay
    }
}

/// What a point is to a brook, and how high it lies.
fn ground(c: &Continent, p: P2) -> (Kind, f32) {
    let [x, z] = p;
    let h = c.height(x, z);
    let near = |at: P2, r: f32| flat::dist(at, p) < r;
    if c.outside_patch(x, z) < 45.0
        || c.map
            .places
            .iter()
            .any(|q| near(q.at, q.footprint_m.map_or(55.0, |r| 1.55 * r + 14.0)))
        || c.recipes.placed.iter().any(|(at, r)| near(*at, r + 24.0))
        || c.districts.iter().any(|d| {
            let b = d.bbox;
            x > b[0] - 20.0 && z > b[1] - 20.0 && x < b[2] + 20.0 && z < b[3] + 20.0
        })
        || c.dungeons.iter().any(|d| {
            let (lo, hi) = d.bounds();
            x > lo[0] - 40.0 && z > lo[2] - 40.0 && x < hi[0] + 40.0 && z < hi[2] + 40.0
        })
        || c.embassy_clearance(x, z, 30.0)
        || c.ford_or_bridge_near(x, z)
        || c.groves.iter().any(|g| g.contains(x, z))
        || c.holds.iter().any(|g| g.contains(x, z))
    {
        return (Kind::Wall, h);
    }
    let lake = c.lake_distance(x, z);
    let river = c.river_at(x, z).is_some_and(|r| r.from_edge() < 3.0);
    if lake < 2.0 || river || c.coast_distance(x, z) < 1.0 || h < 0.3 {
        return (Kind::Water, h.min(c.water_level(x, z).unwrap_or(h)));
    }
    // Where something else has the last word on the land (a cloister's cut,
    // an estate): the layers after the roads.
    let layers = c.layers(x, z);
    if (layers[6] - layers[5]).abs() > 0.4 && c.river_at(x, z).is_none_or(|r| r.from_edge() > 8.0) {
        return (Kind::Wall, h);
    }
    // A road on a dam or in a cutting cannot be forded.
    if (layers[5] - layers[4]).abs() > HIGHEST_FORD_M {
        return (Kind::Wall, h);
    }
    (Kind::Land, layers[5])
}

#[derive(PartialEq, PartialOrd)]
struct Level(f32);
impl Eq for Level {}
impl Ord for Level {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0)
    }
}

/// Where each cell's rain runs (its own index: nowhere), and how much runs
/// through it, km2.
fn drain(lay: &Lay) -> (Vec<usize>, Vec<f32>) {
    let n = lay.kind.len();
    let mut to: Vec<usize> = (0..n).collect();
    let mut full = vec![f32::MAX; n];
    let mut done = vec![false; n];
    let mut order = Vec::with_capacity(n);
    let mut heap = BinaryHeap::new();
    for k in 0..n {
        if lay.kind[k] == Kind::Water && lay.beside(k).any(|(m, _)| lay.kind[m] == Kind::Land) {
            full[k] = lay.height[k];
            heap.push(Reverse((Level(full[k]), k)));
        }
    }
    while let Some(Reverse((_, k))) = heap.pop() {
        if done[k] {
            continue;
        }
        done[k] = true;
        order.push(k);
        for (m, step) in lay.beside(k) {
            if lay.kind[m] != Kind::Land || done[m] {
                continue;
            }
            let own = lay.height[m] + if lay.road[m] { ROAD_WALL_M } else { 0.0 };
            // A hollow fills by its lowest lip, but going far round to avoid
            // a small rise costs something too.
            let level = own.max(full[k] + 0.004 * step);
            if level < full[m] {
                full[m] = level;
                to[m] = k;
                heap.push(Reverse((Level(level), m)));
            }
        }
    }
    // On open slopes run down the steepest way.
    for &k in &order {
        if lay.kind[k] != Kind::Land {
            continue;
        }
        let best = lay
            .beside(k)
            .filter(|&(m, _)| done[m] && full[m] < full[k])
            .max_by(|a, b| {
                let fall = |(m, step): (usize, f32)| (full[k] - full[m]) / step;
                fall(*a).total_cmp(&fall(*b)).then(b.0.cmp(&a.0))
            });
        if let Some((m, _)) = best {
            to[k] = m;
        }
    }
    let mut runs: Vec<f32> = (0..n)
        .map(|k| {
            if lay.kind[k] == Kind::Land {
                lay.rain[k] * CELL * CELL * 1e-6
            } else {
                0.0
            }
        })
        .collect();
    let mut down = order;
    down.sort_by(|a, b| full[*b].total_cmp(&full[*a]));
    for k in down {
        if to[k] != k && lay.kind[k] == Kind::Land {
            runs[to[k]] += runs[k];
        }
    }
    (to, runs)
}

struct Traced {
    /// From the mouth up.
    cells: Vec<usize>,
    /// The cell it joins another brook at, if it does.
    joins: bool,
    runs: [f32; 2],
}

/// The brooks, each after the one it joins.
fn trace(lay: &Lay, to: &[usize], runs: &[f32]) -> Vec<Traced> {
    let n = to.len();
    let mut from: Vec<Vec<u32>> = vec![vec![]; n];
    for k in 0..n {
        if to[k] != k && runs[k] >= HEAD_KM2 && lay.kind[k] == Kind::Land {
            from[to[k]].push(k as u32);
        }
    }
    let mut taken: Vec<(usize, usize)> = vec![];
    let mut mouths: Vec<(usize, usize, bool)> = (0..n)
        .filter(|&k| lay.kind[k] == Kind::Water)
        .flat_map(|k| from[k].iter().map(move |&m| (k, m as usize, false)))
        .collect();
    mouths.sort_by(|a, b| runs[b.1].total_cmp(&runs[a.1]).then(a.1.cmp(&b.1)));
    let mut queue: std::collections::VecDeque<_> = mouths.into();
    let mut out: Vec<Traced> = vec![];
    while let Some((end, start, joins)) = queue.pop_front() {
        let mut cells = vec![end, start];
        while let Some(&up) = from[cells[cells.len() - 1]].iter().max_by(|a, b| {
            runs[**a as usize]
                .total_cmp(&runs[**b as usize])
                .then(b.cmp(a))
        }) {
            cells.push(up as usize);
        }
        // Keep off the brooks already laid, past its own mouth.
        let id = out.len();
        let mut far = 0.0;
        let mut keep = cells.len();
        for (i, w) in cells.windows(2).enumerate() {
            far += flat::dist(lay.spot(w[0]), lay.spot(w[1]));
            let p = lay.spot(w[1]);
            let clear = (0.8 * far).min(APART_M);
            if taken
                .iter()
                .any(|&(_, c)| flat::dist(lay.spot(c), p) < clear)
            {
                keep = i + 1;
                break;
            }
        }
        cells.truncate(keep);
        cells.truncate(clean(lay, &cells));
        let long: f32 = cells
            .windows(2)
            .map(|w| flat::dist(lay.spot(w[0]), lay.spot(w[1])))
            .sum();
        if long < SHORTEST_M {
            continue;
        }
        taken.extend(cells.iter().step_by(2).map(|&c| (id, c)));
        for w in cells.windows(2) {
            for &m in &from[w[0]] {
                if m as usize != w[1] && w[0] != end {
                    queue.push_back((w[0], m as usize, true));
                }
            }
        }
        out.push(Traced {
            runs: [runs[cells[cells.len() - 1]], runs[start]],
            cells,
            joins,
        });
    }
    out
}

/// How many of a brook's cells, from its mouth up, it can run through: up
/// to where it would cut too deep into a rise, or run along a road.
fn clean(lay: &Lay, cells: &[usize]) -> usize {
    let mut keep = cells.len();
    loop {
        // From the source down: the water never rises, the land does.
        let mut water = f32::MAX;
        let mut worst = None;
        for i in (1..keep).rev() {
            let h = lay.height[cells[i]];
            water = water.min(h);
            if h - water > DEEPEST_CUT_M {
                worst = Some(i);
            }
        }
        match worst {
            // Begin below the lowest rise that is in the way.
            Some(i) => keep = i,
            None => break,
        }
    }
    let mut on_road = 0;
    for i in 1..keep {
        on_road = if lay.road[cells[i]] { on_road + 1 } else { 0 };
        if on_road > 5 {
            return i - on_road + 1;
        }
    }
    keep
}

/// A brook's line from its source to its mouth, smoothed.
fn line_of(c: &Continent, lay: &Lay, t: &Traced) -> Vec<P2> {
    let raw: Vec<P2> = t.cells.iter().rev().map(|&k| lay.spot(k)).collect();
    let n = raw.len();
    let mut out: Vec<P2> = (0..n)
        .step_by(3)
        .map(|i| {
            let m = 2.min(i).min(n - 1 - i);
            let near = &raw[i - m..=i + m];
            let sum = near
                .iter()
                .fold([0.0; 2], |s, p| [s[0] + p[0], s[1] + p[1]]);
            sum.map(|v| (v / near.len() as f32 * 10.0).round() / 10.0)
        })
        .collect();
    let mut mouth = raw[n - 1];
    // Into the middle of the river, not to its edge.
    if !t.joins {
        if let Some(r) = c
            .river_at(mouth[0], mouth[1])
            .filter(|r| r.from_edge() < 12.0)
        {
            let line = &c.rivers[r.river].line;
            let near = line
                .iter()
                .min_by(|a, b| flat::dist(**a, mouth).total_cmp(&flat::dist(**b, mouth)))
                .expect("a river has a line");
            let share = (1.0 - 0.3 * r.width_m / flat::dist(*near, mouth).max(0.1)).clamp(0.0, 1.0);
            mouth = [0, 1].map(|i| mouth[i] + (near[i] - mouth[i]) * share);
        }
    }
    if out.last().is_some_and(|l| flat::dist(*l, mouth) < 14.0) {
        out.pop();
    }
    out.push(mouth.map(|v| (v * 10.0).round() / 10.0));
    out
}

fn width(km2: f32) -> f32 {
    ((1.25 + 2.3 * km2.sqrt()).clamp(1.8, 7.5) * 10.0).round() / 10.0
}

fn picture(c: &Continent, lay: &Lay, brooks: &[(Vec<P2>, [f32; 2])], out: &str) {
    let mut img = image::RgbImage::new(lay.nx as u32, lay.nz as u32);
    for k in 0..lay.kind.len() {
        let (i, j) = (k % lay.nx, k / lay.nx);
        let h = lay.height[k];
        let up = if i + 1 < lay.nx { lay.height[k + 1] } else { h };
        let shade = (130.0 + (h - up) * 14.0).clamp(40.0, 220.0) as u8;
        let px = match lay.kind[k] {
            Kind::Water => [40, 70, 130],
            Kind::Wall => [shade, shade / 2 + 40, shade / 2 + 30],
            Kind::Land if lay.road[k] => [235, 200, 120],
            Kind::Land => [shade / 2 + 20, shade, shade / 2 + 10],
        };
        img.put_pixel(i as u32, j as u32, image::Rgb(px));
    }
    let mut dot = |p: P2, r: i32, px: [u8; 3]| {
        let (i, j) = (
            ((p[0] - lay.at[0]) / CELL) as i32,
            ((p[1] - lay.at[1]) / CELL) as i32,
        );
        for (di, dj) in (-r..=r).flat_map(|a| (-r..=r).map(move |b| (a, b))) {
            let (a, b) = (i + di, j + dj);
            if a >= 0 && b >= 0 && a < lay.nx as i32 && b < lay.nz as i32 {
                img.put_pixel(a as u32, b as u32, image::Rgb(px));
            }
        }
    };
    for r in &c.rivers {
        r.line.iter().for_each(|p| dot(*p, 2, [40, 110, 255]));
    }
    for (line, _) in brooks {
        for w in line.windows(2) {
            let m = (flat::dist(w[0], w[1]) / 4.0).ceil().max(1.0);
            for i in 0..=m as i32 {
                let t = i as f32 / m;
                dot(
                    [0, 1].map(|a| w[0][a] + (w[1][a] - w[0][a]) * t),
                    1,
                    [0, 230, 255],
                );
            }
        }
    }
    img.save(out).expect("the map is written");
}

fn main() {
    let data = solvane_base::repo::data();
    let area = land::game_area().expect("patch");
    let mut map = WorldMap::load(&data, "veridia").expect("map");
    map.brooks.clear();
    let recipes = land::region_recipes(&data, "veridia", &map).expect("recipes");
    let c = Continent::with_recipes(map, Some(area), 8.0, recipes);
    let dungeons = Warren::for_continent(&data, &c).expect("dungeons");
    let c = c.with_dungeons(dungeons.into_iter().map(std::sync::Arc::new).collect());
    let lay = Lay::survey(&c);
    let (to, runs) = drain(&lay);
    let traced = trace(&lay, &to, &runs);
    let brooks: Vec<(Vec<P2>, [f32; 2])> = traced
        .iter()
        .map(|t| (line_of(&c, &lay, t), t.runs.map(width)))
        .collect();
    let mut json = String::from(
        "{\n \"note\": \"The brooks, traced from the land by game/examples/trace_brooks.rs. Do not edit by hand.\",\n \"brooks\": [\n",
    );
    for (i, (line, w)) in brooks.iter().enumerate() {
        let points: Vec<String> = line
            .iter()
            .map(|p| format!("[{:.1},{:.1}]", p[0], p[1]))
            .collect();
        json += &format!(
            "  {{\"id\": \"brook_{i}\", \"width_m\": [{:.1}, {:.1}], \"line\": [{}]}}{}\n",
            w[0],
            w[1],
            points.join(","),
            if i + 1 < brooks.len() { "," } else { "" }
        );
    }
    json += " ]\n}\n";
    let path = data.join("world/veridia/brooks.json");
    std::fs::write(&path, json).expect("brooks.json is written");
    let long: f32 = brooks
        .iter()
        .flat_map(|b| b.0.windows(2))
        .map(|w| flat::dist(w[0], w[1]))
        .sum();
    println!(
        "{} brooks, {:.1} km, into {}",
        brooks.len(),
        long / 1000.0,
        path.display()
    );
    if let Some(out) = std::env::args().nth(1) {
        picture(&c, &lay, &brooks, &out);
    }
}
