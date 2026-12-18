//! Rock that stands over the land a district raises: the hard beds jut out
//! over the softer ones under them, and over a narrow cleft the lips of the
//! top bed reach for each other and here and there close into a roof.
//!
//! The land itself stays one height per point ([`District::sample`]); what
//! overhangs it is given per point as spans of height, for the game's
//! density (`Land::density`, `Land::solid_above`).

use super::passage::{Passage, Station, Way, LEAST_ROOF_M};
use super::{bed_run, District, OPEN_GAP};
use crate::noise::{noise2, smoothstep};
use crate::world::P2;
use std::collections::HashMap;

/// The survey's cells and the spacing of its samples, metres.
const PEAK_CELL_M: f32 = 32.0;
const PEAK_STEP_M: f32 = 8.0;

/// A scarp lower than this has no overhangs, metres.
const LEAST_SCARP_M: f32 = 22.0;
/// Jutting beds are looked for every this many cells of their grid.
const SEARCH_CELLS: usize = 5;
/// A span thinner than this is left out, metres: thinner rock breaks into
/// flakes on the far land's coarse lattice (4 m).
const LEAST_SPAN_M: f32 = 5.0;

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
        self.passage_at([x, z]).is_some_and(|o| o.over < margin)
    }

    /// The kind of the passage whose floor this point lies on, or within
    /// `margin` metres of.
    pub fn passage_kind_at(&self, x: f32, z: f32, margin: f32) -> Option<super::PassageKind> {
        self.passage_at([x, z]).filter(|o| o.over < margin).map(|o| o.kind)
    }

    /// Would the blocks roof this passage well enough? A good part of its
    /// way lies under rock, and that rock is thick: a tunnel through a
    /// tall block, not a slab over a gully. (Asked while the passages are
    /// traced, before any is cut.)
    pub(super) fn roofs(&self, p: &Passage) -> bool {
        let mut roofs: Vec<f32> = p
            .line
            .iter()
            .filter_map(|s| {
                let col = self.column(s.at[0], s.at[1])?;
                let whole = self.uncut(&col, s.at[0], s.at[1]);
                let roof = whole.rise - s.height_m;
                (whole.talus < 0.05 && roof >= LEAST_ROOF_M + 5.0).then_some(roof)
            })
            .collect();
        if roofs.len() * 3 < p.line.len() || roofs.len() < 6 {
            return false;
        }
        roofs.sort_by(f32::total_cmp);
        roofs[roofs.len() / 2] >= self.spec.roof_m
    }

    /// Is the passage's own roof over this station?
    fn roofed(&self, s: &Station) -> bool {
        self.rock(s.at[0], s.at[1])
            .is_some_and(|r| r.spans().iter().any(|span| span[0] <= s.height_m + 0.5))
    }

    /// Where the rock begins at each end of every passage, and the way out
    /// from there.
    pub(super) fn find_mouths(&mut self) {
        let mouths: Vec<Vec<(P2, P2)>> = self
            .passages
            .iter()
            .map(|p| {
                let n = p.line.len();
                let first = (0..n).find(|i| self.roofed(&p.line[*i]));
                let last = (0..n).rev().find(|i| self.roofed(&p.line[*i]));
                [(first, 0usize), (last, n - 1)]
                    .iter()
                    .filter_map(|(at, end)| {
                        let at = (*at)?;
                        let (m, e) = (p.line[at].at, p.line[*end].at);
                        // From the mouth to the open end; at the very end, on along the line.
                        let e = if at == *end { p.line[if at == 0 { 1 } else { n - 2 }].at } else { e };
                        let sign = if at == *end { -1.0 } else { 1.0 };
                        let (dx, dz) = ((e[0] - m[0]) * sign, (e[1] - m[1]) * sign);
                        let len = dx.hypot(dz).max(1e-3);
                        Some((m, [dx / len, dz / len]))
                    })
                    .collect()
            })
            .collect();
        for (p, m) in self.passages.iter_mut().zip(mouths) {
            p.mouths = m;
        }
    }

    /// The passages through the blocks, in world metres.
    pub fn ways(&self) -> Vec<Way> {
        self.passages.iter().map(Passage::way).collect()
    }

    /// The rock that overhangs the land at a point, if any: the roof of a
    /// passage, and the beds that jut there, each joined to the land,
    /// straight or through other rock.
    pub fn rock(&self, x: f32, z: f32) -> Option<Rock> {
        let juts = self.juts.get(&self.jut_cell(x, z));
        let roof = self.passage_at([x, z]).filter(|o| o.over < o.wall());
        if juts.is_none() && roof.is_none() {
            return None;
        }
        let col = self.column(x, z)?;
        let whole = self.uncut(&col, x, z);
        // Rock hangs in the air: none of it under the land's own surface.
        let mut rock = Rock {
            floor: self.pierce([x, z], whole).rise,
            ..Rock::default()
        };
        // The roof of a passage: the block as it stood, above the arch. Only
        // rock roofs it; through the talus it is an open gully.
        if let Some(o) = roof {
            let low = o.ceiling();
            let lit = self.passages.iter().any(|p| p.under_shaft([x, z]));
            if whole.talus < 0.05 && whole.rise - low >= LEAST_ROOF_M && !lit {
                rock.push(low, whole.rise);
            }
        }
        for s in juts.into_iter().flat_map(|j| j.iter()) {
            rock.push(s[0], s[1]);
        }
        (!rock.is_empty()).then_some(rock)
    }

    fn jut_cell(&self, x: f32, z: f32) -> (i32, i32) {
        (
            ((x - self.bbox[0]) / Self::JUT_CELL_M).floor() as i32,
            ((z - self.bbox[1]) / Self::JUT_CELL_M).floor() as i32,
        )
    }

    /// The beds that jut are laid on a grid of this many metres, once, and
    /// are the same all over a cell: [`Self::lay_juts`].
    pub const JUT_CELL_M: f32 = 2.0;

    /// Lay the beds that jut out of the walls (asked once, when the
    /// district is laid, after its passages are cut).
    ///
    /// Each point's rule ([`Self::juts_at`]) knows nothing of its
    /// neighbours: an overhang ends at a corner, at a passage's cut, where
    /// the edge breaks, and what lay beyond could be left standing free in
    /// the air (Arnd, 2026-12-18: beds floating in the sky). So the rule is
    /// asked on a grid, and only what is held stays: a span that starts on
    /// its own ground, or that the land beside it reaches into, and
    /// whatever such rock holds in turn. Nothing else is ever handed out.
    pub(super) fn lay_juts(&mut self, land: &dyn Fn(f32, f32) -> f32) {
        self.juts.clear();
        if self.spec.overhang_m <= 0.0 {
            return;
        }
        let cell = Self::JUT_CELL_M;
        let at = |k: (i32, i32)| {
            [
                self.bbox[0] + (k.0 as f32 + 0.5) * cell,
                self.bbox[1] + (k.1 as f32 + 0.5) * cell,
            ]
        };
        let nx = ((self.bbox[2] - self.bbox[0]) / cell).ceil() as i32;
        let nz = ((self.bbox[3] - self.bbox[1]) / cell).ceil() as i32;
        type Cells = HashMap<(i32, i32), Vec<([f32; 2], bool)>>;
        // (Heights are compared as they stand in the world: the land under
        // the district slopes, and a bed's top does not follow it.)
        let look = |k: (i32, i32)| -> Vec<([f32; 2], bool)> {
            let [x, z] = at(k);
            let juts = self.juts_at(x, z);
            if juts.is_empty() {
                return vec![];
            }
            let base = land(x, z);
            juts.spans().iter().map(|s| ([base + s[0], base + s[1]], false)).collect()
        };
        // Where anything juts at all: looked for every few cells (a jutting
        // bed is a band many metres wide and long), then all round a find.
        let mut cells: Cells = HashMap::new();
        let mut finds = vec![];
        for j in (0..nz).step_by(SEARCH_CELLS) {
            for i in (0..nx).step_by(SEARCH_CELLS) {
                let spans = look((i, j));
                if !spans.is_empty() {
                    cells.insert((i, j), spans);
                    finds.push((i, j));
                }
            }
        }
        while let Some((i, j)) = finds.pop() {
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let k = (i + a, j + b);
                if k.0 < 0 || k.1 < 0 || k.0 >= nx || k.1 >= nz || cells.contains_key(&k) {
                    continue;
                }
                let spans = look(k);
                if !spans.is_empty() {
                    finds.push(k);
                }
                cells.insert(k, spans);
            }
        }
        const AROUND: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let mut tops: HashMap<(i32, i32), f32> = HashMap::new();
        let mut rise = |k: (i32, i32)| {
            *tops.entry(k).or_insert_with(|| {
                let [x, z] = at(k);
                land(x, z) + self.sample(x, z).rise
            })
        };
        // Held by the land.
        let mut open = vec![];
        let keys: Vec<(i32, i32)> = cells.keys().copied().collect();
        for k in &keys {
            if cells[k].is_empty() {
                continue;
            }
            let own = rise(*k);
            let beside = AROUND.map(|(a, b)| rise((k.0 + a, k.1 + b)));
            for (s, span) in cells.get_mut(k).expect("listed").iter_mut().enumerate() {
                let low = span.0[0];
                if low <= own + 0.5 || beside.iter().any(|r| *r >= low + 1.0) {
                    span.1 = true;
                    open.push((*k, s));
                }
            }
        }
        // Held by rock that is held.
        while let Some((k, s)) = open.pop() {
            let [low, high] = cells[&k][s].0;
            for (a, b) in AROUND {
                let n = (k.0 + a, k.1 + b);
                let Some(spans) = cells.get_mut(&n) else {
                    continue;
                };
                for (t, span) in spans.iter_mut().enumerate() {
                    if !span.1 && span.0[0].max(low) + 1.0 <= span.0[1].min(high) {
                        span.1 = true;
                        open.push((n, t));
                    }
                }
            }
        }
        for (k, spans) in cells {
            let [x, z] = at(k);
            let base = land(x, z);
            let held: Box<[[f32; 2]]> =
                spans.iter().filter(|s| s.1).map(|s| [s.0[0] - base, s.0[1] - base]).collect();
            if !held.is_empty() {
                self.juts.insert(k, held);
            }
        }
    }

    /// The beds that would jut over a point by the rule alone, before
    /// [`Self::lay_juts`] has kept what is held: whole, also where the land
    /// stands in them ([`Self::rock`] cuts them to the land point by point).
    fn juts_at(&self, x: f32, z: f32) -> Rock {
        let mut rock = Rock::default();
        let reach = self.spec.overhang_m;
        let Some(col) = self.column(x, z) else {
            return rock;
        };
        // A cleft's mouth and a way up stand open to the sky.
        if self.cut_at([x, z]).is_some_and(|o| o.over < 2.0) || self.ramp_at([x, z]).is_some_and(|o| o.over < 4.0) {
            return rock;
        }
        let seed = self.frame.seed;
        // Overhangs come and go along a wall, over a few hundred metres,
        // and keep off what is kept clear. How far a bed juts changes by
        // well under a metre a metre, and tapers to nothing where it ends:
        // going in towards the wall the way to it shrinks faster than the
        // jut can, so a bed that juts is whole from its tip to its root.
        // (With a jut that came and went quickly, or was cut off below a
        // least reach, more tips stayed where their roots had gone.)
        let wide = noise2(seed ^ 0x0E4A, x / 300.0, z / 300.0);
        let here = ((wide + 0.15) / 0.5).clamp(0.0, 1.0);
        let kept = (0.35 * (col.clear - 10.0)).max(0.0);
        for t in &col.tiers[..col.n] {
            if reach * here <= 0.0 || kept <= 0.0 {
                break;
            }
            if t.e >= 0.0 || t.full < LEAST_SCARP_M {
                continue;
            }
            // Over a cleft the top bed's lips close into a roof here and
            // there (a natural bridge); elsewhere the sky stays open.
            // (A cleft is a facing wall, `t.gap` away at its middle: what is
            // kept clear beyond a foot hems a scarp in, but nothing there
            // holds the far end of a roof.)
            let lips = (t.gap < OPEN_GAP * 0.5).then(|| {
                let close = noise2(seed ^ 0x0E4B, x / 110.0, z / 110.0);
                t.gap * 1.25 * smoothstep(0.12, 0.3, close)
            });
            self.juts(-t.e, t, col.room(t), (reach * here, kept), lips, x, z, &mut rock);
        }
        rock
    }

    /// The spans the hard beds of one tier's scarp hang over a point `d`
    /// metres out from its top edge. A bed juts most at its top (up to
    /// `reach` metres for a thick one, `lips` for the top bed over a cleft)
    /// and its underside falls back to its foot. `reach` is how far a bed
    /// 20 m thick juts here, and the most any bed may.
    #[allow(clippy::too_many_arguments)]
    fn juts(
        &self,
        d: f32,
        t: &super::TierAt,
        room: f32,
        reach: (f32, f32),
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
                    (0, Some(lips)) if lips > 0.75 * t.gap => lips,
                    (_, Some(_)) => 0.0,
                    _ => (reach.0 * (thick / 20.0).min(1.2)).min(reach.1),
                };
                let out = d - at;
                if out > 0.0 && out < jut {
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
