//! Rock that stands over the land a district raises: the hard beds jut out
//! over the softer ones under them, and over a narrow cleft the lips of the
//! top bed reach for each other and here and there close into a roof.
//!
//! The land itself stays one height per point ([`District::sample`]); what
//! overhangs it is given per point as spans of height, for the game's
//! density (`Land::density`, `Land::solid_above`).

use super::passage::{LEAST_ROOF_M, WALL_M};
use super::{bed_run, District, OPEN_GAP};
use crate::noise::{noise2, smoothstep};
use crate::world::P2;

/// The survey's cells and the spacing of its samples, metres.
const PEAK_CELL_M: f32 = 32.0;
const PEAK_STEP_M: f32 = 8.0;

/// A scarp lower than this has no overhangs, metres.
const LEAST_SCARP_M: f32 = 22.0;
/// A span thinner than this is left out, and a bed that would jut less
/// than [`LEAST_JUT_M`] does not jut at all, metres: smaller rock breaks
/// into flakes on the far land's coarse lattice (4 m).
const LEAST_SPAN_M: f32 = 5.0;
const LEAST_JUT_M: f32 = 8.0;

/// The rock over a point: spans of height, in metres above the land the
/// district stands on (the land's height less [`super::DistrictSample::rise`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rock {
    /// The land's own rise here: spans start above it.
    floor: f32,
    n: usize,
    spans: [[f32; 2]; 8],
}

impl Rock {
    fn push(&mut self, low: f32, high: f32) {
        let low = low.max(self.floor);
        if high - low >= LEAST_SPAN_M && self.n < self.spans.len() {
            self.spans[self.n] = [low, high];
            self.n += 1;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The spans, each `[low, high]`.
    pub fn spans(&self) -> &[[f32; 2]] {
        &self.spans[..self.n]
    }

    /// How deep in rock a point `above` metres over the district's base
    /// lies, metres: negative in the air.
    pub fn solid(&self, above: f32) -> f32 {
        self.spans()
            .iter()
            .map(|s| (above - s[0]).min(s[1] - above))
            .fold(f32::MIN, f32::max)
    }

    /// The top of the highest span.
    pub fn top(&self) -> f32 {
        self.spans().iter().map(|s| s[1]).fold(f32::MIN, f32::max)
    }
}

impl District {
    /// Does this district hang rock over the land at all?
    pub fn overhangs(&self) -> bool {
        self.spec.overhang_m > 0.0 || !self.passages.is_empty()
    }

    /// Is this point on a passage's floor, or within `margin` metres of it?
    /// (A way through: nothing grows or lies on it.)
    pub fn on_passage(&self, x: f32, z: f32, margin: f32) -> bool {
        if self.passages.is_empty() {
            return false;
        }
        let q = super::bend(self.frame.seed, [x, z]);
        self.passages.iter().any(|p| p.off(q) < p.half_m + margin)
    }

    /// Would the blocks roof this passage over a good part of its way?
    /// (Asked while the passages are traced, before any is cut.)
    pub(super) fn roofs(&self, p: &super::Passage) -> bool {
        let n = 16;
        let under = (0..=n)
            .filter(|k| {
                let t = *k as f32 / n as f32;
                let q = [p.a[0] + (p.b[0] - p.a[0]) * t, p.a[1] + (p.b[1] - p.a[1]) * t];
                let [x, z] = super::unbend(self.frame.seed, q);
                self.column(x, z).is_some_and(|col| {
                    let whole = self.uncut(&col, x, z);
                    whole.talus < 0.05 && whole.rise >= p.height_m + LEAST_ROOF_M + 5.0
                })
            })
            .count();
        under * 3 >= n
    }

    /// The passages through the blocks: the middle line of each as world
    /// points about 8 m apart (it bends with the layout), from the open on
    /// one side to the open on the other, and its width at the floor.
    pub fn passages(&self) -> Vec<(Vec<P2>, f32)> {
        let world = |p: P2| super::unbend(self.frame.seed, p);
        self.passages
            .iter()
            .map(|p| {
                let len = (p.b[0] - p.a[0]).hypot(p.b[1] - p.a[1]);
                let n = (len / 8.0).ceil().max(1.0) as usize;
                let line = (0..=n)
                    .map(|k| {
                        let t = k as f32 / n as f32;
                        world([p.a[0] + (p.b[0] - p.a[0]) * t, p.a[1] + (p.b[1] - p.a[1]) * t])
                    })
                    .collect();
                (line, 2.0 * p.half_m)
            })
            .collect()
    }

    /// The rock that overhangs the land at a point, if any.
    pub fn rock(&self, x: f32, z: f32) -> Option<Rock> {
        let reach = self.spec.overhang_m;
        if reach <= 0.0 && self.passages.is_empty() {
            return None;
        }
        let col = self.column(x, z)?;
        let seed = self.frame.seed;
        let mut rock = Rock::default();
        let whole = self.uncut(&col, x, z);
        // Rock hangs in the air: none of it under the land's own surface.
        rock.floor = self.pierce(&col, whole).rise;
        // The roof of a passage: the block as it stood, above the arch. Only
        // rock roofs it; through the talus it is an open gully.
        if let Some((p, off)) = self.passage_at(col.at).filter(|(p, off)| *off < p.half_m + WALL_M) {
            let low = p.ceiling(off);
            if whole.talus < 0.05 && whole.rise - low >= LEAST_ROOF_M {
                rock.push(low, whole.rise);
            }
        }
        // Overhangs come and go along a wall, and keep off what is kept clear.
        let along = noise2(seed ^ 0x0E4A, x / 47.0, z / 47.0);
        let here = smoothstep(0.0, 0.35, along) * smoothstep(10.0, 26.0, col.clear);
        for t in &col.tiers[..col.n] {
            if reach * here <= 0.0 {
                break;
            }
            if t.e >= 0.0 || t.full < LEAST_SCARP_M {
                continue;
            }
            let room = col.room(t);
            // Over a cleft the top bed's lips close into a roof here and
            // there (a natural bridge); elsewhere the sky stays open.
            let lips = (room < OPEN_GAP * 0.5).then(|| {
                let close = noise2(seed ^ 0x0E4B, x / 110.0, z / 110.0);
                room * 1.25 * smoothstep(0.12, 0.3, close)
            });
            self.juts(-t.e, t, room, reach * here, lips, x, z, &mut rock);
        }
        (!rock.is_empty()).then_some(rock)
    }

    /// The spans the hard beds of one tier's scarp hang over a point `d`
    /// metres out from its top edge. A bed juts most at its top (up to
    /// `reach` metres for a thick one, `lips` for the top bed over a cleft)
    /// and its underside falls back to its foot.
    #[allow(clippy::too_many_arguments)]
    fn juts(
        &self,
        d: f32,
        t: &super::TierAt,
        room: f32,
        reach: f32,
        lips: Option<f32>,
        x: f32,
        z: f32,
        rock: &mut Rock,
    ) {
        let (face, _, k) = self.profile(t.full, room, t.drop_m, x, z);
        let (mut at, mut depth) = (0.0, 0.0);
        for (i, (hard, thick)) in self.beds(t.drop_m, face).enumerate() {
            let w = bed_run(hard, thick) * k;
            if hard && thick >= 10.0 {
                // In a cleft only the top bed reaches out, and then right
                // across: the way along the floor stays open and lit.
                let jut = match (i, lips) {
                    (0, Some(lips)) if lips > 0.75 * room => lips,
                    (_, Some(_)) => 0.0,
                    _ => reach * (thick / 20.0).min(1.2),
                };
                let out = d - at;
                if jut >= LEAST_JUT_M.min(room) && out > 0.0 && out < jut {
                    // How far down the bed the bulge still reaches this far out.
                    let share = 1.0 - (out / jut).powf(2.5);
                    rock.push(t.full - depth - thick * share, t.full - depth);
                }
            }
            at += w;
            depth += thick;
        }
    }
}

/// Where a district has rock over the land, coarsely: per cell the height
/// of the highest such rock, for the stream's `solid_above`.
pub struct RockPeaks {
    x0: f32,
    z0: f32,
    nx: usize,
    nz: usize,
    top: Vec<f32>,
}

impl RockPeaks {
    /// Survey `d`'s rock on land of height `height` (the finished land).
    pub fn survey(d: &District, height: &dyn Fn(f32, f32) -> f32) -> RockPeaks {
        let [x0, z0, x1, z1] = d.bbox;
        let nx = ((x1 - x0) / PEAK_CELL_M).ceil().max(1.0) as usize;
        let nz = ((z1 - z0) / PEAK_CELL_M).ceil().max(1.0) as usize;
        let mut top = vec![f32::MIN; nx * nz];
        let per = (PEAK_CELL_M / PEAK_STEP_M) as usize;
        for j in 0..nz * per {
            for i in 0..nx * per {
                let x = x0 + (i as f32 + 0.5) * PEAK_STEP_M;
                let z = z0 + (j as f32 + 0.5) * PEAK_STEP_M;
                let Some(rock) = d.rock(x, z) else {
                    continue;
                };
                let high = height(x, z) - d.sample(x, z).rise + rock.top();
                // A jut narrower than the step may reach into the next cell.
                let (ci, cj) = ((i / per) as i64, (j / per) as i64);
                for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (a, b) = (ci + a, cj + b);
                    if a >= 0 && b >= 0 && (a as usize) < nx && (b as usize) < nz {
                        let k = b as usize * nx + a as usize;
                        top[k] = top[k].max(high + 4.0);
                    }
                }
            }
        }
        RockPeaks {
            x0,
            z0,
            nx,
            nz,
            top,
        }
    }

    /// The highest rock over the rectangle `min..max`, if any stands there.
    pub fn peak(&self, min: P2, max: P2) -> Option<f32> {
        let cell = |v: f32, o: f32, n: usize| {
            (((v - o) / PEAK_CELL_M).floor().max(0.0) as usize).min(n - 1)
        };
        let end = [
            self.x0 + self.nx as f32 * PEAK_CELL_M,
            self.z0 + self.nz as f32 * PEAK_CELL_M,
        ];
        if max[0] < self.x0 || max[1] < self.z0 || min[0] > end[0] || min[1] > end[1] {
            return None;
        }
        let (i0, i1) = (cell(min[0], self.x0, self.nx), cell(max[0], self.x0, self.nx));
        let (j0, j1) = (cell(min[1], self.z0, self.nz), cell(max[1], self.z0, self.nz));
        let mut best = f32::MIN;
        for j in j0..=j1 {
            for i in i0..=i1 {
                best = best.max(self.top[j * self.nx + i]);
            }
        }
        (best > f32::MIN).then_some(best)
    }
}
