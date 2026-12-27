//! Active volcanoes (`data/world/<continent>/volcanoes.json`): a cone of
//! ash beds and gullies, a crater with a lake of lava, and lava running down
//! its flanks between banks of its own making. This is the land and where
//! the lava lies on it; the game draws the lava, the smoke and the fire
//! (`solvane_game::volcano`).
//!
//! The cone is a height of its own, laid together with the land it stands
//! on, so a ridge that runs into it stays a ridge. Lava only ever runs
//! downhill: each flow's level is worked out from the land under its way.

use super::{seg, Buckets};
use crate::noise::{fbm2, noise2};
use crate::world::P2;
use crate::AreaError;
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use solvane_base::flat;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct VolcanoesFile {
    #[serde(default, rename = "note")]
    _note: Option<String>,
    volcanoes: Vec<VolcanoSpec>,
}

/// One entry of `volcanoes.json`; its note says what each field means.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct VolcanoSpec {
    pub id: String,
    pub at: P2,
    pub crest_m: f32,
    pub rim_m: f32,
    pub foot_y_m: f32,
    pub foot_m: f32,
    pub short: [f32; 2],
    pub lake: LakeSpec,
    pub flows: Vec<FlowSpec>,
    pub erupts: Erupts,
}

#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct LakeSpec {
    pub y_m: f32,
    pub radius_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct FlowSpec {
    way: Vec<P2>,
    width_m: P2,
    thick_m: f32,
    #[serde(default)]
    sea: bool,
}

/// When it erupts, by the clock of the world.
#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Erupts {
    pub every_s: f64,
    pub lasts_s: f64,
}

/// The volcanoes of a continent. Each is a place on its map.
pub(crate) fn load(
    path: &Path,
    places: &[crate::world::Place],
) -> Result<Vec<VolcanoSpec>, AreaError> {
    let file: VolcanoesFile = crate::read(path)?;
    for v in &file.volcanoes {
        check(v, places)
            .map_err(|e| AreaError(format!("{}: volcano {}: {e}", path.display(), v.id)))?;
    }
    Ok(file.volcanoes)
}

fn check(v: &VolcanoSpec, places: &[crate::world::Place]) -> Result<(), String> {
    match places.iter().find(|p| p.id == v.id) {
        None => return Err("no place of the map".into()),
        Some(p) if p.at != v.at => {
            return Err(format!("lies at {:?}, its place at {:?}", v.at, p.at))
        }
        Some(_) => {}
    }
    if !(v.lake.radius_m * 1.3 < v.rim_m
        && v.rim_m < v.foot_m
        && v.foot_y_m < v.lake.y_m
        && v.lake.y_m < v.crest_m)
    {
        return Err("its lake, rim and foot do not lie inside one another".into());
    }
    if !(0.0..0.6).contains(&v.short[1])
        || !(v.erupts.lasts_s > 0.0 && v.erupts.lasts_s < v.erupts.every_s)
    {
        return Err("`short` or `erupts` is out of bounds".into());
    }
    if v.flows
        .iter()
        .any(|f| f.way.len() < 2 || f.width_m[0].min(f.width_m[1]) < 3.0)
    {
        return Err("a flow needs two points and three metres of width".into());
    }
    Ok(())
}

/// Metres between the points of a flow.
const STEP_M: f32 = 4.0;
/// A bank of cooled lava stands this high over the lava beside it.
const BANK_M: f32 = 0.9;
/// How far from a flow's edge the land is as if it were not there.
const EASE_M: f32 = 17.0;
/// How deep the bed lies under the lava.
const BED_M: f32 = 1.7;
/// How far past `foot_m` the cone's height is asked for.
const SKIRT_M: f32 = 190.0;
/// The burnt ground beside a flow.
const BURNT_M: f32 = 11.0;

/// A point of a flow: where, how high the lava stands, half its width and
/// how hot it still is (1 at the source).
#[derive(Debug, Clone, Copy, engine_shelf::Keep)]
pub struct FlowPoint {
    pub at: P2,
    pub y: f32,
    pub half_m: f32,
    pub heat: f32,
}

#[derive(Debug, Clone, engine_shelf::Keep)]
pub struct Flow {
    pub points: Vec<FlowPoint>,
    /// It ends in the sea.
    pub sea: bool,
}

/// A volcano standing in the land.
#[derive(engine_shelf::Keep)]
pub struct Volcano {
    pub spec: VolcanoSpec,
    seed: u64,
    pub flows: Vec<Flow>,
    index: Buckets,
}

/// Where a point lies by the nearest flow.
struct Beside {
    /// Metres outside its edge (negative on the lava).
    off: f32,
    /// How far across from the middle, 0 to 1 at the edge.
    across: f32,
    y: f32,
    /// How far it is to its end, 0 at the source.
    along: f32,
}

impl Volcano {
    /// Raise it on the land `below`.
    pub(super) fn new(spec: VolcanoSpec, seed: u64, below: &dyn Fn(f32, f32) -> f32) -> Self {
        let r = spec.foot_m + SKIRT_M;
        let [x, z] = spec.at;
        let mut v = Self {
            index: Buckets::new([x - r, z - r, x + r, z + r], 24.0),
            seed: seed ^ 0x501C_A70E ^ ((x as i64 as u64) << 20) ^ z as i64 as u64,
            spec,
            flows: vec![],
        };
        for f in v.spec.flows.clone() {
            // Each on the land as the ones before it left it, so a fork
            // starts at the level of the flow it leaves.
            let flow = v.run(&f, below);
            let line: Vec<P2> = flow.points.iter().map(|p| p.at).collect();
            let wide = flow.points.iter().map(|p| p.half_m).fold(0.0, f32::max);
            v.index.add(v.flows.len() as u16, &line, wide + EASE_M);
            v.flows.push(flow);
        }
        v
    }

    fn point(&self, [bearing, r]: P2) -> P2 {
        let [x, z] = self.spec.at;
        let [x, _, z] = flat::ahead([x, 0.0, z], bearing, r);
        [x, z]
    }

    /// A flow's way, smooth and winding a little, with the lava's level.
    fn run(&self, f: &FlowSpec, below: &dyn Fn(f32, f32) -> f32) -> Flow {
        let ends: Vec<P2> = f.way.iter().map(|p| self.point(*p)).collect();
        let mut line = vec![];
        for k in 0..ends.len() - 1 {
            let p = |i: isize| ends[(k as isize + i).clamp(0, ends.len() as isize - 1) as usize];
            let n = (flat::dist(p(0), p(1)) / STEP_M).ceil().max(1.0) as usize;
            for i in 0..n {
                line.push(through([p(-1), p(0), p(1), p(2)], i as f32 / n as f32));
            }
        }
        line.extend(ends.last());
        let n = line.len() - 1;
        let lake = self.spec.lake.radius_m;
        let from_lake = flat::dist(line[0], self.spec.at) < lake;
        // Where it would lie on the land: sunk in its channel at first, a
        // tongue on the land at last.
        let lies: Vec<f32> = (line.iter().enumerate())
            .map(|(i, at)| {
                if flat::dist(*at, self.spec.at) < lake * 1.02 {
                    return self.spec.lake.y_m;
                }
                let over = -0.5 + (f.thick_m + 0.5) * smoothstep(0.45, 0.95, i as f32 / n as f32);
                let land = self.raise(below(at[0], at[1]), at[0], at[1]) + over;
                // Out of the lake it has broken through the rim, level with it.
                if from_lake {
                    land.min(self.spec.lake.y_m)
                } else {
                    land
                }
            })
            .collect();
        let level = downhill(&lies);
        let points = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let y = if f.sea { level[i].max(0.5) } else { level[i] };
                let swell =
                    1.0 + 0.3 * noise2(self.seed ^ 5, i as f32 * STEP_M / 23.0, f.width_m[0]);
                let half_m = 0.5 * (f.width_m[0] + (f.width_m[1] - f.width_m[0]) * t * t) * swell;
                FlowPoint {
                    at: line[i],
                    y,
                    half_m,
                    heat: 1.0 - 0.55 * t,
                }
            })
            .collect();
        Flow { points, sea: f.sea }
    }

    /// Metres from the middle, as if the cone were round.
    fn round(&self, x: f32, z: f32) -> (f32, P2) {
        let [cx, cz] = self.spec.at;
        let (dx, dz) = (x - cx, z - cz);
        let r = dx.hypot(dz);
        let dir = if r > 1e-3 {
            [dx / r, dz / r]
        } else {
            [0.0, 1.0]
        };
        let [bx, bz] = flat::toward(self.spec.short[0]);
        let near = 0.5 + 0.5 * (dir[0] * bx + dir[1] * bz);
        let out = smoothstep(self.spec.rim_m, self.spec.foot_m, r);
        (r * (1.0 + self.spec.short[1] * near.powi(2) * out), dir)
    }

    /// The cone, the crater and the gullies between them.
    fn cone(&self, x: f32, z: f32) -> f32 {
        let s = &self.spec;
        let (r, [dx, dz]) = self.round(x, z);
        // Out of round, more so farther down.
        let r = r * (1.0 + 0.07 * fbm2(self.seed, x / 150.0, z / 150.0, 2));
        let rim = s.rim_m * (1.0 + 0.09 * fbm2(self.seed ^ 1, dx * 2.1, dz * 2.1, 2));
        let crest = s.crest_m + 15.0 * fbm2(self.seed ^ 2, dx * 2.6, dz * 2.6, 3);
        if r < rim {
            return self.crater(r / rim * s.rim_m, crest, x, z);
        }
        let t = (r - rim) / (s.foot_m - rim);
        let fall = crest - s.foot_y_m;
        let h = if t < 1.0 {
            crest - fall * (1.0 - (1.0 - t).powf(1.3))
        } else {
            s.foot_y_m - (r - s.foot_m) * 0.42
        };
        // Gullies run straight down; the farther down, the deeper and the
        // more of them have joined.
        let turn = 6.5;
        let [wx, wz] = [7, 13].map(|k| {
            0.55 * noise2(self.seed ^ k, x / 85.0, z / 85.0)
                + 0.16 * noise2(self.seed ^ k ^ 64, x / 24.0, z / 24.0)
        });
        let g = noise2(self.seed ^ 3, dx * turn + wx, dz * turn + wz);
        let fine = noise2(
            self.seed ^ 4,
            (dx * turn + wx) * 2.7,
            (dz * turn + wz) * 2.7,
        );
        let cut = 0.35 + 0.95 * smoothstep(-0.4, 0.4, noise2(self.seed ^ 14, x / 120.0, z / 120.0));
        let deep = smoothstep(0.02, 0.3, t) * (1.0 - smoothstep(0.75, 1.15, t));
        let gully = ((0.3 - g.abs()).max(0.0) * 34.0 + (0.26 - fine.abs()).max(0.0) * 9.0) * cut;
        // Beds of hard lava stand out of the ash as broken steps.
        let bare = smoothstep(0.0, 0.25, fbm2(self.seed ^ 6, x / 62.0, z / 62.0, 2));
        let lies = h
            + 9.0 * fbm2(self.seed ^ 8, x / 47.0, z / 47.0, 2)
            + 7.0 * super::bedrock::plane(self.seed ^ 17, x / 13.0, z / 13.0);
        const BED: f32 = 8.5;
        let part = (lies / BED).rem_euclid(1.0);
        let ledge = (smoothstep(0.62, 0.95, part) - part) * BED * 0.4 * bare * deep;
        let blocks = 1.3 * super::bedrock::plane(self.seed ^ 9, x / 7.0, z / 7.0);
        h - gully * deep + ledge + blocks
    }

    /// Inside the rim: a wall in two steps down to the lava, and the bed
    /// under it.
    fn crater(&self, r: f32, crest: f32, x: f32, z: f32) -> f32 {
        let s = &self.spec;
        let shore = s.lake.radius_m * (1.0 + 0.12 * fbm2(self.seed ^ 11, x / 28.0, z / 28.0, 2));
        if r < shore {
            return s.lake.y_m - 6.0 * smoothstep(0.0, 9.0, shore - r) + 0.2;
        }
        // Buttresses and chimneys: the wall breaks along joints, with flat faces.
        let joint = super::bedrock::plane(self.seed ^ 15, x / 15.0, z / 15.0) * 15.0
            + super::bedrock::plane(self.seed ^ 16, x / 6.0, z / 6.0) * 6.5;
        let t = (r - shore) / (s.rim_m - shore);
        let t = (t + joint / (s.rim_m - shore) * (t * (1.0 - t) * 4.0)).clamp(0.0, 1.0);
        let up = 0.2 * smoothstep(0.0, 0.34, t)
            + 0.38 * smoothstep(0.3, 0.46, t)
            + 0.05 * smoothstep(0.44, 0.7, t)
            + 0.37 * smoothstep(0.68, 0.9, t);
        s.lake.y_m
            + 0.2
            + (crest - s.lake.y_m - 0.2) * up
            + 2.4 * smoothstep(0.0, 0.2, t) * super::bedrock::plane(self.seed ^ 9, x / 5.0, z / 5.0)
    }

    fn reaches(&self, x: f32, z: f32) -> bool {
        flat::dist([x, z], self.spec.at) < self.spec.foot_m + SKIRT_M
    }

    fn beside(&self, x: f32, z: f32) -> Option<Beside> {
        let mut best: Option<Beside> = None;
        for &(f, s) in self.index.at(x, z) {
            let points = &self.flows[f as usize].points;
            let (a, b) = (&points[s as usize], &points[s as usize + 1]);
            let (d, t) = seg([x, z], a.at, b.at);
            let half = a.half_m + (b.half_m - a.half_m) * t;
            // Ragged edges: tongues push out and stop.
            let half = half * (1.0 + 0.22 * noise2(self.seed ^ 21, x / 6.5, z / 6.5));
            let off = d - half;
            if best.as_ref().is_none_or(|b| off < b.off) {
                let along = (s as f32 + t) / (points.len() - 1) as f32;
                best = Some(Beside {
                    off,
                    across: d / half,
                    y: a.y + (b.y - a.y) * t,
                    along,
                });
            }
        }
        best
    }

    /// The land with the volcano on it: its height was `h` before.
    pub fn raise(&self, h: f32, x: f32, z: f32) -> f32 {
        if !self.reaches(x, z) {
            return h;
        }
        let cone = self.cone(x, z);
        // The higher of the two, with a soft seam; inside the rim the cone alone.
        let inside = 1.0
            - smoothstep(
                self.spec.rim_m,
                self.spec.rim_m * 1.5,
                flat::dist([x, z], self.spec.at),
            );
        let seam = (0.5 + 0.5 * (cone - h) / 9.0).clamp(0.0, 1.0);
        let both = h + (cone - h) * seam + 9.0 * seam * (1.0 - seam) * 0.5;
        let land = both + (cone - both) * inside;
        self.channel(land, x, z)
    }

    /// A flow's bed and its banks, laid into the land.
    fn channel(&self, land: f32, x: f32, z: f32) -> f32 {
        let Some(b) = self.beside(x, z).filter(|b| b.off < EASE_M) else {
            return land;
        };
        if b.off < 0.0 {
            return b.y - BED_M * (1.0 - b.across.powi(3));
        }
        let rough = 1.0 + 0.5 * noise2(self.seed ^ 22, x / 3.7, z / 3.7);
        let bank = b.y + BANK_M * rough * smoothstep(0.0, 1.6, b.off);
        // A tongue's end is a steep front of blocks.
        let wide = EASE_M - 9.0 * smoothstep(0.7, 1.0, b.along);
        land + (bank - land) * (1.0 - smoothstep(1.8, wide, b.off))
    }

    /// How high the lava stands at a point, if there is any.
    pub fn lava(&self, x: f32, z: f32) -> Option<f32> {
        if !self.reaches(x, z) {
            return None;
        }
        if let Some(b) = self.beside(x, z).filter(|b| b.off < 0.0) {
            return Some(b.y);
        }
        let s = &self.spec.lake;
        (flat::dist([x, z], self.spec.at) < s.radius_m * 1.2 && self.cone(x, z) < s.y_m)
            .then_some(s.y_m)
    }

    /// How burnt the ground is (0..1): crust beside the lava, and the
    /// crater. Nothing grows here.
    pub fn burnt(&self, x: f32, z: f32) -> f32 {
        if !self.reaches(x, z) {
            return 0.0;
        }
        let crater = 1.0
            - smoothstep(
                self.spec.rim_m * 1.02,
                self.spec.rim_m * 1.3,
                flat::dist([x, z], self.spec.at),
            );
        let edge = 3.0 * noise2(self.seed ^ 23, x / 5.0, z / 5.0);
        self.beside(x, z)
            .map_or(0.0, |b| {
                1.0 - smoothstep(BURNT_M * 0.45, BURNT_M, b.off + edge)
            })
            .max(crater)
    }

    /// How far up the bare cone a point lies (0 at its foot, 1 at the rim):
    /// ash that still falls lets less and less grow.
    pub fn ash(&self, x: f32, z: f32) -> f32 {
        if !self.reaches(x, z) {
            return 0.0;
        }
        1.0 - smoothstep(self.spec.rim_m, self.spec.foot_m, self.round(x, z).0)
    }
}

/// A level that only ever falls, as near to `lies` as it can be: it cuts
/// through half of every rise in its way and fills half of the hollow before it.
fn downhill(lies: &[f32]) -> Vec<f32> {
    let mut cut = lies.to_vec();
    let mut fill = lies.to_vec();
    for i in 1..lies.len() {
        cut[i] = cut[i].min(cut[i - 1]);
        let k = lies.len() - 1 - i;
        fill[k] = fill[k].max(fill[k + 1]);
    }
    (cut.iter().zip(fill).enumerate())
        .map(|(i, (a, b))| 0.5 * (a + b) - 0.02 * i as f32)
        .collect()
}

/// A point on the curve through `b` and `c`, a share `t` of the way.
fn through([a, b, c, d]: [P2; 4], t: f32) -> P2 {
    std::array::from_fn(|k| {
        let (a, b, c, d) = (a[k], b[k], c[k], d[k]);
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    })
}

impl super::Continent {
    /// The volcanoes standing in the land.
    pub fn volcanoes(&self) -> &[Volcano] {
        &self.volcanoes
    }

    /// How high the lava stands at a point, if there is any.
    pub fn lava_at(&self, x: f32, z: f32) -> Option<f32> {
        self.volcanoes.iter().find_map(|v| v.lava(x, z)).or_else(|| self.run_at(x, z))
    }

    /// Whether lava, or a crater, lies within `reach` metres of a point.
    pub fn lava_near(&self, [x, z]: P2, reach: f32) -> bool {
        let hill = self.volcanoes.iter().any(|v| v.reaches(x, z))
            && (self.lava_burnt(x, z) > 0.0
                || (0..8).any(|k| {
                    let [dx, dz] = flat::toward(k as f32 * 45.0);
                    self.lava_burnt(x + dx * reach, z + dz * reach) > 0.0
                }));
        hill || self.run_near([x, z], reach)
    }

    /// How burnt the ground is by lava (0..1).
    pub fn lava_burnt(&self, x: f32, z: f32) -> f32 {
        self.volcanoes
            .iter()
            .map(|v| v.burnt(x, z))
            .fold(self.run_burnt(x, z), f32::max)
    }

    /// How far up a volcano's bare cone a point lies (0..1).
    pub fn cone_ash(&self, x: f32, z: f32) -> f32 {
        self.volcanoes
            .iter()
            .map(|v| v.ash(x, z))
            .fold(0.0, f32::max)
    }

    /// Raise the map's volcanoes on the land as it is with its coast.
    pub(super) fn raise_volcanoes(&mut self) {
        for spec in self.map.volcanoes().to_vec() {
            let v = Volcano::new(spec, self.map.seed, &|x, z| self.shored(x, z));
            self.volcanoes.push(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soot_mother() -> Volcano {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        Volcano::new(map.volcanoes()[0].clone(), map.seed, &|_, _| 40.0)
    }

    #[test]
    fn lava_runs_downhill_in_a_bed_between_banks() {
        let v = soot_mother();
        for f in &v.flows {
            for w in f.points.windows(2) {
                assert!(
                    w[1].y <= w[0].y + 1e-3,
                    "uphill at {:?}: {} to {}",
                    w[1].at,
                    w[0].y,
                    w[1].y
                );
            }
            for p in &f.points[2..f.points.len() - 2] {
                let [x, z] = p.at;
                let level = v.lava(x, z).expect("lava on its way");
                assert!(v.raise(40.0, x, z) < level - 0.8, "dry at {:?}", p.at);
            }
        }
    }

    #[test]
    fn the_crater_holds_its_lake_but_for_the_breach() {
        let v = soot_mother();
        let s = &v.spec;
        assert_eq!(v.lava(s.at[0], s.at[1]), Some(s.lake.y_m));
        let open = (0..360)
            .filter(|b| {
                let top = (40..110).map(|r| {
                    let [x, z] = v.point([*b as f32, r as f32]);
                    v.raise(40.0, x, z)
                });
                top.fold(f32::MIN, f32::max) < s.lake.y_m + 12.0
            })
            .count();
        assert!(
            (4..40).contains(&open),
            "{open} degrees of the rim are open"
        );
    }

    #[test]
    fn it_ends_in_the_land_it_stands_on() {
        let v = soot_mother();
        for b in 0..36 {
            let [x, z] = v.point([b as f32 * 10.0, v.spec.foot_m + SKIRT_M - 1.0]);
            assert!((v.raise(40.0, x, z) - 40.0).abs() < 1e-3);
        }
    }
}
