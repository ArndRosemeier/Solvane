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
use crate::spread;
use crate::world::P2;
use std::collections::{HashMap, HashSet};

/// How far in from its block's edges a passage lies under a roof that
/// shuts the day out, metres (`Continent::roof_top` looks for the open in steps
/// of 6 m).
const ROOF_IN_M: f32 = 8.0;
/// The fewest stations of a passage that lie that far in.
const LEAST_DEEP: usize = 5;

/// The survey's cells and the spacing of its samples, metres.
const PEAK_CELL_M: f32 = 32.0;
const PEAK_STEP_M: f32 = 8.0;

/// A scarp lower than this has no overhangs, metres.
const LEAST_SCARP_M: f32 = 22.0;
/// Jutting beds are looked for at every this many points of the lattice.
const SEARCH_POINTS: usize = 2;
/// A span thinner than this is left out, metres: thinner rock breaks into
/// flakes on the far land's coarse lattice (4 m).
const LEAST_SPAN_M: f32 = 5.0;
/// Two full samples on the 4 m far lattice, even if a ceiling lands
/// exactly on a lattice plane. A thinner vault can stand as a lone bar.
pub(super) const VAULT_M: f32 = 8.05;
/// Of a bed cut to the levels the lattice holds, a slice thinner than this
/// is left out between the lattice's points, metres.
const LEAST_SLICE_M: f32 = 1.5;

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
        self.push_over(low, high, LEAST_SPAN_M);
    }

    /// A span over the land, if at least `least` metres of it are.
    fn push_over(&mut self, low: f32, high: f32, least: f32) {
        let low = low.max(self.floor);
        if high - low >= least && self.n < self.spans.len() {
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

/// The beds that jut, per cell of their grid: spans of height over the
/// district's base ([`District::lay_juts`]).
pub(in crate::continent) type Juts = HashMap<(i32, i32), Box<[[f32; 2]]>>;
/// Per lattice point, the world heights where rock stands in for the land
/// ([`District::keep_held`]).
type Roots = HashMap<(i32, i32), Vec<[f32; 2]>>;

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

    /// The kind of the passage whose floor this point lies on or within
    /// `margin` metres of, and half its floor's width there.
    pub fn passage_room(&self, x: f32, z: f32, margin: f32) -> Option<(super::PassageKind, f32)> {
        self.passage_at([x, z])
            .filter(|o| o.over < margin)
            .map(|o| (o.kind, o.half_m))
    }

    /// The floor of the way through the blocks that this point lies on (a
    /// tunnel, a side room, a mouth's gully): none beside it.
    pub fn passage_floor(&self, x: f32, z: f32) -> Option<super::PassageFloor> {
        self.passages
            .iter()
            .filter_map(|p| p.floor([x, z]))
            .min_by(|a, b| a.off_m.total_cmp(&b.off_m))
    }

    /// The kind of the passage whose floor this point lies on, or within
    /// `margin` metres of.
    pub fn passage_kind_at(&self, x: f32, z: f32, margin: f32) -> Option<super::PassageKind> {
        self.passage_at([x, z])
            .filter(|o| o.over < margin)
            .map(|o| o.kind)
    }

    /// The gully may end in deep scree. Carry it down the fan to
    /// unraised ground. A buried end with daylight above it is a pit.
    pub(super) fn open_approaches(&self, p: &mut Passage) -> bool {
        for first in [false, true] {
            let n = p.line.len();
            let (i, j) = if first { (0, 1) } else { (n - 1, n - 2) };
            let end = p.line[i];
            let [x, z] = end.at;
            let [a, b] = p.line[j].at;
            let d = (x - a).hypot(z - b).max(0.1);
            let dir = [(x - a) / d, (z - b) / d];
            let Some(extra) = self.outlet(end, dir) else {
                return false;
            };
            p.extend_gully(first, extra);
        }
        true
    }

    fn outlet(&self, end: Station, dir: P2) -> Option<Vec<Station>> {
        let [x, z] = end.at;
        let [u, v] = dir;
        let turns: &[f32] = &[0., 0.48, -0.48, 1., -1., 1.45, -1.45];
        let mut best = None;
        let mut limit = 12;
        for angle in turns {
            let (s, c) = angle.sin_cos();
            let at = |t: f32| [x + t * (u * c - v * s), z + t * (v * c + u * s)];
            for k in 0..limit {
                let t = k as f32 * 5.;
                let [a, b] = at(t);
                let foot = self.as_cut(a, b);
                if foot.rise > 0.1 && foot.talus < 0.05 {
                    break;
                }
                if (0..=6).all(|m| {
                    let [a, b] = at(t + m as f32 * 2.);
                    self.as_cut(a, b).rise < 0.1
                }) {
                    if k == 0 {
                        return Some(vec![]);
                    }
                    best = Some(
                        (1..=k)
                            .map(|j| Station {
                                at: at(5. * j as f32),
                                ..end
                            })
                            .collect(),
                    );
                    limit = k;
                    break;
                }
            }
        }
        best
    }

    /// Would the blocks roof this passage well enough? A good part of its
    /// way lies under rock, and that rock is thick: a tunnel through a
    /// tall block, not a slab over a gully. (Asked while the passages are
    /// traced, before any is cut.) And some of it lies well in from the
    /// block's edges: a way that only runs along the rim of a cleft has the
    /// sky a few steps aside all along, and is no tunnel but a ledge in
    /// half light.
    pub(super) fn roofs(&self, p: &Passage) -> bool {
        let mut deep = 0;
        let mut roofs: Vec<f32> = p
            .line
            .iter()
            .filter_map(|s| {
                let col = self.column(s.at[0], s.at[1])?;
                let whole = self.uncut(&col, s.at[0], s.at[1]);
                let roof = whole.rise - s.height_m;
                let roofed = whole.talus < 0.05 && roof >= LEAST_ROOF_M + 5.0;
                deep += (roofed && col.tiers[..col.n].iter().any(|t| t.e >= ROOF_IN_M)) as usize;
                roofed.then_some(roof)
            })
            .collect();
        if roofs.len() * 3 < p.line.len() || roofs.len() < 6 || deep < LEAST_DEEP {
            return false;
        }
        // Both ends come out under the sky, not under a neighbouring block
        // or a remnant (where blocks stand close, as fins do).
        let open = |s: &Station| {
            self.column(s.at[0], s.at[1]).is_none_or(|col| {
                let whole = self.uncut(&col, s.at[0], s.at[1]);
                whole.talus >= 0.05 || whole.rise - s.height_m < LEAST_ROOF_M
            })
        };
        if !p.line.first().is_some_and(open) || !p.line.last().is_some_and(open) {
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
                        let e = if at == *end {
                            p.line[if at == 0 { 1 } else { n - 2 }].at
                        } else {
                            e
                        };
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
        let cell = Self::jut_cell(x, z);
        let juts = self.juts.get(&cell);
        let roof = self
            .passage_at([x, z])
            .filter(|o| o.over < o.wall() && !self.loose_roofs.contains(&cell));
        if juts.is_none() && roof.is_none() {
            return None;
        }
        let col = self.column(x, z)?;
        let whole = self.uncut(&col, x, z);
        // Rock hangs in the air: none of it under the land's own surface.
        let mut rock = Rock {
            floor: self.capped(x, z, self.pierce([x, z], whole).rise),
            ..Rock::default()
        };
        // The roof of a passage: as high as the land beside it stands.
        if let Some([low, high]) = roof.and_then(|_| self.roof_span([x, z], whole)) {
            rock.push_over(low, self.capped(x, z, high), VAULT_M);
        }
        // (Cut to the land, whatever is left of a bed stands on it.)
        for s in juts.into_iter().flat_map(|j| j.iter()) {
            rock.push_over(s[0], s[1], 0.5);
        }
        (!rock.is_empty()).then_some(rock)
    }

    /// The roof of a passage over a point as [`Self::rock`] lays it, loose
    /// or held: `[low, high]` above the district's base.
    fn roof_over(&self, x: f32, z: f32) -> Option<[f32; 2]> {
        self.passage_at([x, z]).filter(|o| o.over < o.wall())?;
        let col = self.column(x, z)?;
        let whole = self.uncut(&col, x, z);
        let floor = self.capped(x, z, self.pierce([x, z], whole).rise);
        let [low, high] = self.roof_span([x, z], whole)?;
        let (low, high) = (low.max(floor), self.capped(x, z, high));
        (high - low >= VAULT_M).then_some([low, high])
    }

    /// The cells of the beds' grid where a passage's roof is loose: no land
    /// beside it reaches into it, and no roof that is held; or it is a
    /// sliver, over a corner of the cell and not over its middle.
    ///
    /// A roof is the block over a way, column by column, and a column knows
    /// nothing of its neighbours. Where a way runs along a slot as wide as
    /// itself it bites the ragged edges of the walls: a tooth of a wall is
    /// cut away below the ceiling and what is left of it above hung over
    /// the way with air on all four sides (the Bloodsteppe's made tunnel,
    /// 2026-12-19). Such a column is no roof: the way is open to the sky
    /// there. `land` as for [`Self::lay_juts`].
    pub(in crate::continent) fn loose_roofs_on(
        &self,
        land: &(dyn Fn(f32, f32) -> f32 + Sync),
    ) -> HashSet<(i32, i32)> {
        const AROUND: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let at = |k: (i32, i32)| (k.0 as f32 * Self::JUT_CELL_M, k.1 as f32 * Self::JUT_CELL_M);
        // Per cell under a roof: its span in the world, and whether held.
        let mut roofs: HashMap<(i32, i32), ([f32; 2], bool)> = HashMap::new();
        let mut slivers = vec![];
        const CORNER_M: f32 = 0.45 * District::JUT_CELL_M;
        const CORNERS: [(f32, f32); 4] = [
            (CORNER_M, CORNER_M),
            (-CORNER_M, CORNER_M),
            (CORNER_M, -CORNER_M),
            (-CORNER_M, -CORNER_M),
        ];
        for p in &self.passages {
            let b = p.bbox();
            let (i0, k0) = Self::jut_cell(b[0], b[1]);
            let (i1, k1) = Self::jut_cell(b[2], b[3]);
            let cells: Vec<_> = (k0..=k1)
                .flat_map(|k| (i0..=i1).map(move |i| (i, k)))
                .collect();
            let found = spread::map(&cells, |&cell| {
                let (x, z) = at(cell);
                if roofs.contains_key(&cell) || p.at([x, z]).is_none() {
                    return None;
                }
                if let Some([low, high]) = self.roof_over(x, z) {
                    let base = land(x, z);
                    return Some(Some([base + low, base + high]));
                }
                // A sliver: a roof over less than the cell's middle.
                (CORNERS
                    .iter()
                    .any(|(a, b)| self.roof_over(x + a, z + b).is_some()))
                .then_some(None)
            });
            for (cell, found) in cells.into_iter().zip(found) {
                match found {
                    Some(Some(span)) => {
                        roofs.insert(cell, (span, false));
                    }
                    Some(None) => slivers.push(cell),
                    None => {}
                }
            }
        }
        let top = |k: (i32, i32)| {
            let (x, z) = at(k);
            land(x, z) + self.sample(x, z).rise
        };
        let mut open = vec![];
        for (k, (span, held)) in roofs.iter_mut() {
            if AROUND
                .iter()
                .any(|(a, b)| top((k.0 + a, k.1 + b)) >= span[0] + 0.5)
            {
                *held = true;
                open.push(*k);
            }
        }
        while let Some(k) = open.pop() {
            let [low, high] = roofs[&k].0;
            for (a, b) in AROUND {
                let n = (k.0 + a, k.1 + b);
                if let Some((span, held)) = roofs.get_mut(&n) {
                    if !*held && span[0].max(low) + 0.5 <= span[1].min(high) {
                        *held = true;
                        open.push(n);
                    }
                }
            }
        }
        let loose = roofs
            .into_iter()
            .filter(|(_, (_, held))| !held)
            .map(|(k, _)| k);
        loose.chain(slivers).collect()
    }

    pub(in crate::continent) fn set_loose_roofs(&mut self, loose: HashSet<(i32, i32)>) {
        self.loose_roofs = loose;
    }

    /// The rims of the gorges whose middle a point lies on, to `within`
    /// metres of the middle line: one level per tier that faces a wall of
    /// its own there, above the district's base. Over a gorge the sky stays
    /// open, so no rock belongs at or below a rim there (for checks).
    /// (Beyond the middle a point lies on the far wall's side: over a
    /// bench, where a cap's cleft meets a bench, and past it.)
    pub fn gorge_rims(&self, x: f32, z: f32, within: f32) -> Vec<f32> {
        let Some(col) = self.column(x, z) else {
            return vec![];
        };
        col.tiers[..col.n]
            .iter()
            .filter(|t| {
                t.e < 0.0
                    && t.gap < OPEN_GAP * 0.5
                    && (-t.e - t.gap).abs() <= within
                    && t.full >= LEAST_SCARP_M
            })
            .map(|t| t.full)
            .collect()
    }

    /// The cell of the jutting beds' grid a point lies in: cells stand
    /// round the grid's points, so every point of the far land's lattice is
    /// the middle of one.
    fn jut_cell(x: f32, z: f32) -> (i32, i32) {
        (
            (x / Self::JUT_CELL_M).round() as i32,
            (z / Self::JUT_CELL_M).round() as i32,
        )
    }

    /// The beds that jut are laid on a grid of this many metres, once, and
    /// are the same all over a cell: [`Self::lay_juts`].
    pub const JUT_CELL_M: f32 = 2.0;
    /// The far land's lattice, in cells of the grid: the world's 4 m
    /// lattice the Engine draws the far rock and the outer voxels on.
    const LATTICE_CELLS: i32 = 2;

    /// Lay the beds that jut out of the walls (asked once, when the
    /// district is laid, after its passages are cut).
    ///
    /// Each point's rule ([`Self::juts_at`]) knows nothing of its
    /// neighbours: an overhang ends at a corner, at a passage's cut, where
    /// the edge breaks, and what lay beyond could be left standing free in
    /// the air (Arnd, 2026-12-18: beds floating in the sky). And the far
    /// land is drawn on a lattice of 4 m, where rock is what a lattice
    /// point lies in and what joins two points is the edge between them: a
    /// bed that was held through a neck thinner than that came out as
    /// flakes along the rim (Arnd, the same day: "still has floaters").
    ///
    /// So the rule is asked at the lattice's points, and of the rock there
    /// only what is held stays: a point with the land right under or
    /// beside it, and whatever such rock holds in turn along the lattice.
    /// The beds keep their own shape between the points, cut to the levels
    /// that stayed. Nothing else is ever handed out.
    ///
    /// `land` is the land the district stands on, without its own rise, as
    /// it is in the end: the continent lays the beds again once its coast,
    /// rivers and roads have cut what they cut
    /// ([`super::super::Continent`]'s survey), so what holds a bed here is
    /// what holds it in the world.
    pub(in crate::continent) fn lay_juts(&mut self, land: &(dyn Fn(f32, f32) -> f32 + Sync)) {
        self.juts = self.juts_on(land);
    }

    pub(in crate::continent) fn set_juts(&mut self, juts: Juts) {
        self.juts = juts;
    }

    /// [`Self::lay_juts`], without laying them.
    pub(in crate::continent) fn juts_on(&self, land: &(dyn Fn(f32, f32) -> f32 + Sync)) -> Juts {
        if self.spec.overhang_m <= 0.0 {
            return Juts::new();
        }
        let step = Self::JUT_CELL_M * Self::LATTICE_CELLS as f32;
        let at = |k: (i32, i32)| [k.0 as f32 * step, k.1 as f32 * step];
        let (i0, k0) = (
            (self.bbox[0] / step).floor() as i32,
            (self.bbox[1] / step).floor() as i32,
        );
        let (i1, k1) = (
            (self.bbox[2] / step).ceil() as i32,
            (self.bbox[3] / step).ceil() as i32,
        );
        // The land's top at a lattice point, the district's rise with it.
        let mut tops: HashMap<(i32, i32), f32> = HashMap::new();
        let top_at = |k: (i32, i32)| {
            let [x, z] = at(k);
            land(x, z) + self.sample(x, z).rise
        };
        let mut top = |k: (i32, i32)| *tops.entry(k).or_insert_with(|| top_at(k));
        // The lattice rows of rock over the land at a point: (row, held).
        type Rows = HashMap<(i32, i32), Vec<(i32, bool)>>;
        let look = |k: &(i32, i32)| -> Vec<(i32, bool)> {
            let k = *k;
            let [x, z] = at(k);
            let juts = self.juts_at(x, z);
            if juts.is_empty() {
                return vec![];
            }
            let (base, own) = (land(x, z), top_at(k));
            let mut rows = vec![];
            for s in juts.spans() {
                let from = ((base + s[0]).max(own) / step).floor() as i32 + 1;
                let to = ((base + s[1]) / step).ceil() as i32 - 1;
                rows.extend((from..=to).map(|n| (n, false)));
            }
            rows.sort_unstable();
            rows.dedup();
            rows
        };
        // Where anything juts at all: looked for every other point (a
        // jutting bed is a band many metres wide and long), then all round
        // a find.
        let mut rows: Rows = HashMap::new();
        let mut asked: Vec<(i32, i32)> = (k0..=k1)
            .step_by(SEARCH_POINTS)
            .flat_map(|k| (i0..=i1).step_by(SEARCH_POINTS).map(move |i| (i, k)))
            .collect();
        while !asked.is_empty() {
            let answers = spread::map(&asked, look);
            let finds: Vec<_> = (asked.iter().zip(&answers))
                .filter(|(_, found)| !found.is_empty())
                .map(|(k, _)| *k)
                .collect();
            rows.extend(asked.into_iter().zip(answers));
            asked = finds
                .into_iter()
                .flat_map(|(i, k)| {
                    [
                        (1, 0),
                        (-1, 0),
                        (0, 1),
                        (0, -1),
                        (1, 1),
                        (1, -1),
                        (-1, 1),
                        (-1, -1),
                    ]
                    .map(|(a, b)| (i + a, k + b))
                })
                .filter(|n| !rows.contains_key(n))
                .collect();
            asked.sort_unstable();
            asked.dedup();
        }
        rows.retain(|_, r| !r.is_empty());
        // What is loose from close by goes after the lattice has held it,
        // and may be what held a neighbour on the lattice: so again, until
        // the lattice finds every row it kept in what was laid.
        loop {
            let roots = self.keep_held(&mut rows, &mut top, step);
            let mut juts = self.cut_to_held(&rows, &roots, land, step);
            self.drop_loose(&mut juts, land);
            if Self::forget_lost(
                &mut rows,
                &juts,
                &mut |k| (land(at(k)[0], at(k)[1]), top(k)),
                step,
            ) == 0
            {
                return juts;
            }
        }
    }

    /// Take the rows out that the laid beds no longer hold at their
    /// lattice point; how many went. `ground` gives the district's base and
    /// the land's top at a point.
    fn forget_lost(
        rows: &mut HashMap<(i32, i32), Vec<(i32, bool)>>,
        juts: &Juts,
        ground: &mut dyn FnMut((i32, i32)) -> (f32, f32),
        step: f32,
    ) -> usize {
        let mut lost = 0;
        for (&k, col) in rows.iter_mut() {
            let (base, own) = ground(k);
            let spans = juts.get(&(k.0 * Self::LATTICE_CELLS, k.1 * Self::LATTICE_CELLS));
            let before = col.len();
            col.retain(|r| {
                let y = r.0 as f32 * step;
                spans.is_some_and(|s| {
                    s.iter()
                        .any(|s| (base + s[0]).max(own) < y && y < base + s[1])
                })
            });
            lost += before - col.len();
        }
        rows.retain(|_, col| !col.is_empty());
        lost
    }

    /// Take out what is left loose from close by: a corner of a bed that
    /// the lattice held and that touches the rest in no cell of the grid.
    /// What stays starts on its own ground, or has the land beside it
    /// reach into it, or overlaps such rock in the cell next to it.
    fn drop_loose(&self, juts: &mut Juts, land: &(dyn Fn(f32, f32) -> f32 + Sync)) {
        const AROUND: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let at = |k: (i32, i32)| (k.0 as f32 * Self::JUT_CELL_M, k.1 as f32 * Self::JUT_CELL_M);
        // The land (and the district's base) at each cell and beside it:
        // most lie beside several, so each is worked out once.
        let mut near: Vec<(i32, i32)> = juts
            .keys()
            .flat_map(|k| {
                AROUND
                    .map(|(a, b)| (k.0 + a, k.1 + b))
                    .into_iter()
                    .chain([*k])
            })
            .collect();
        near.sort_unstable();
        near.dedup();
        let grounds = spread::map(&near, |k| {
            let (x, z) = at(*k);
            let base = land(x, z);
            (base, base + self.sample(x, z).rise)
        });
        let grounds: HashMap<(i32, i32), (f32, f32)> = near.into_iter().zip(grounds).collect();
        // Per cell: the spans as they stand in the world, and whether held.
        let mut cells: HashMap<(i32, i32), Vec<([f32; 2], bool)>> = HashMap::new();
        let mut open = vec![];
        for (&k, spans) in juts.iter() {
            let (base, own) = grounds[&k];
            let beside = AROUND.map(|(a, b)| grounds[&(k.0 + a, k.1 + b)].1);
            let spans: Vec<([f32; 2], bool)> = spans
                .iter()
                .enumerate()
                .map(|(s, span)| {
                    let low = base + span[0];
                    let held = low <= own + 0.5 || beside.iter().any(|h| *h >= low + 0.5);
                    if held {
                        open.push((k, s));
                    }
                    ([low, base + span[1]], held)
                })
                .collect();
            cells.insert(k, spans);
        }
        while let Some((k, s)) = open.pop() {
            let [low, high] = cells[&k][s].0;
            for (a, b) in AROUND {
                let n = (k.0 + a, k.1 + b);
                let Some(spans) = cells.get_mut(&n) else {
                    continue;
                };
                for (t, span) in spans.iter_mut().enumerate() {
                    if !span.1 && span.0[0].max(low) + 0.5 <= span.0[1].min(high) {
                        span.1 = true;
                        open.push((n, t));
                    }
                }
            }
        }
        juts.retain(|k, spans| {
            let held = &cells[k];
            if held.iter().any(|s| !s.1) {
                let mut at = held.iter();
                *spans = spans
                    .iter()
                    .copied()
                    .filter(|_| at.next().is_some_and(|s| s.1))
                    .collect();
            }
            !spans.is_empty()
        });
    }

    /// Mark the rock that is held: a bed juts out of a wall, so at its own
    /// level it reaches the land, straight (the lattice point beside it is
    /// in the ground) or through held rock of that level.
    ///
    /// The ground under a bed holds nothing, nor does the bed below it:
    /// where the land was cut away after the rule had laid its beds (a
    /// cleft's mouth, a way up, a road's room), what was left of them
    /// stood on the ground underneath, held from below: needles on the
    /// rim, a post with a cap, a bar across two of them with a window
    /// under it (Arnd, 2026-12-18: "clear remnants of cutting"). What is
    /// one lattice point thin goes as well: a finger, a bar.
    ///
    /// Returns the roots: per lattice point, the heights at which rock
    /// stands in for the land there, so that a bed the lattice joins to the
    /// land also meets it from close by. (Between two lattice points the
    /// land's face and the bed's own end can lie a metre or two apart: a
    /// slot of air that the lattice never sees and a walker does.) Under a
    /// held bed that lies right on the ground, down to that ground; beside
    /// one that the wall holds, the bed's level on into the wall.
    fn keep_held(
        &self,
        rows: &mut HashMap<(i32, i32), Vec<(i32, bool)>>,
        top: &mut dyn FnMut((i32, i32)) -> f32,
        step: f32,
    ) -> Roots {
        const AROUND: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        loop {
            for col in rows.values_mut() {
                col.iter_mut().for_each(|r| r.1 = false);
            }
            let mut open = vec![];
            for (&k, col) in rows.iter_mut() {
                let beside = AROUND.map(|(a, b)| top((k.0 + a, k.1 + b)));
                for (n, held) in col.iter_mut() {
                    if beside.iter().any(|h| *h >= *n as f32 * step) {
                        *held = true;
                        open.push((k, *n));
                    }
                }
            }
            while let Some((k, n)) = open.pop() {
                for (a, b) in AROUND {
                    let k = (k.0 + a, k.1 + b);
                    let Some(row) = rows
                        .get_mut(&k)
                        .and_then(|col| col.iter_mut().find(|r| r.0 == n))
                    else {
                        continue;
                    };
                    if !row.1 {
                        row.1 = true;
                        open.push((k, n));
                    }
                }
            }
            for col in rows.values_mut() {
                col.retain(|r| r.1);
            }
            rows.retain(|_, col| !col.is_empty());
            // Thin: nothing solid on either side of it, across or along.
            let mut thin = vec![];
            for (&k, col) in rows.iter() {
                for &(n, _) in col {
                    let mut solid = |a: i32, b: i32| {
                        let at = (k.0 + a, k.1 + b);
                        top(at) >= n as f32 * step
                            || rows
                                .get(&at)
                                .is_some_and(|col| col.iter().any(|r| r.0 == n))
                    };
                    if !((solid(1, 0) || solid(-1, 0)) && (solid(0, 1) || solid(0, -1))) {
                        thin.push((k, n));
                    }
                }
            }
            if thin.is_empty() {
                break;
            }
            for (k, n) in thin {
                if let Some(col) = rows.get_mut(&k) {
                    col.retain(|r| r.0 != n);
                }
            }
            rows.retain(|_, col| !col.is_empty());
        }
        let mut roots = Roots::new();
        for (&k, col) in rows.iter() {
            let own = top(k);
            for &(n, _) in col {
                let y = n as f32 * step;
                let level = [y - 0.5 * step, y + 0.5 * step];
                if y - step <= own {
                    roots.entry(k).or_default().push([own - 1.0, level[1]]);
                }
                for (a, b) in AROUND {
                    let at = (k.0 + a, k.1 + b);
                    // (No higher than the land it stands in: a level reaches
                    // half a step over its row, and a root that did stood on
                    // the rim as a box up to 2 m high, one per lattice
                    // point, a row of bunkers along a gorge.)
                    let wall = top(at);
                    if wall >= y {
                        roots
                            .entry(at)
                            .or_default()
                            .push([level[0], level[1].min(wall)]);
                    }
                }
            }
        }
        roots
    }

    /// Lay the beds in the grid's cells round each lattice point that
    /// holds rock, in their own shape there, cut to the levels that stayed
    /// (a level reaches half a lattice step up and down from its row).
    fn cut_to_held(
        &self,
        rows: &HashMap<(i32, i32), Vec<(i32, bool)>>,
        roots: &Roots,
        land: &(dyn Fn(f32, f32) -> f32 + Sync),
        step: f32,
    ) -> Juts {
        let cells = Self::LATTICE_CELLS;
        let none = vec![];
        let points: Vec<(i32, i32)> = rows
            .keys()
            .chain(roots.keys().filter(|k| !rows.contains_key(k)))
            .copied()
            .collect();
        let laid = spread::map(&points, |&k| {
            let mut juts = vec![];
            let levels: Vec<[f32; 2]> = rows
                .get(&k)
                .unwrap_or(&none)
                .iter()
                .filter(|r| r.1)
                .map(|r| [(r.0 as f32 - 0.5) * step, (r.0 as f32 + 0.5) * step])
                .collect();
            let roots = roots.get(&k).map_or(&[][..], |r| &r[..]);
            if levels.is_empty() && roots.is_empty() {
                return juts;
            }
            for (a, b) in (0..cells * cells).map(|c| (c % cells, c / cells)) {
                // The cells from half a step before the point to half a step after.
                let cell = (k.0 * cells + a - cells / 2, k.1 * cells + b - cells / 2);
                let at_point = (k.0 * cells, k.1 * cells);
                let (x, z) = (
                    cell.0 as f32 * Self::JUT_CELL_M,
                    cell.1 as f32 * Self::JUT_CELL_M,
                );
                let base = land(x, z);
                // A root stands in for the land where the wall's face has
                // fallen back from the lattice's point; where the land
                // stands in it, the land is what there is. (What is left
                // of a root is then a skin on the land, and none: on a
                // steep face it stood out of the cell's lower side as a
                // flake a metre thick.)
                let own = base + self.sample(x, z).rise;
                let mut held: Vec<[f32; 2]> = roots
                    .iter()
                    .map(|r| [r[0], if own >= r[0] { r[1].min(own) } else { r[1] }])
                    .filter(|r| r[1] - r[0] >= LEAST_SLICE_M)
                    .map(|r| [r[0] - base, r[1] - base])
                    .collect();
                let rule = if levels.is_empty() {
                    Rock::default()
                } else {
                    self.juts_at(x, z)
                };
                for s in rule.spans() {
                    for l in &levels {
                        let (low, high) = ((base + s[0]).max(l[0]), (base + s[1]).min(l[1]));
                        // (A sliver of a level is less than the near voxels
                        // can draw; at the lattice's own point it stays,
                        // being what the far land joins there.)
                        if high - low >= LEAST_SLICE_M || (high > low && cell == at_point) {
                            held.push([low - base, high - base]);
                        }
                    }
                }
                // Levels that follow one another are one span again.
                held.sort_by(|a, b| a[0].total_cmp(&b[0]));
                held.dedup_by(|next, last| {
                    let joined = next[0] <= last[1] + 0.01;
                    if joined {
                        last[1] = last[1].max(next[1]);
                    }
                    joined
                });
                if !held.is_empty() {
                    juts.push((cell, held.into_boxed_slice()));
                }
            }
            juts
        });
        laid.into_iter().flatten().collect()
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
        if self.cut_at([x, z]).is_some_and(|o| o.over < 2.0)
            || self.ramp_at([x, z]).is_some_and(|o| o.over < 4.0)
        {
            return rock;
        }
        // So does the way to a passage's mouth: a bed left across the
        // gully hung before the portal as a bar, the wall's face behind it.
        if self.passage_at([x, z]).is_some_and(|o| o.over < 4.0) {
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
            // Over a cleft the top bed juts as lips here and there, and the
            // sky stays open between them all along.
            // (A cleft is a facing wall, `t.gap` away at its middle: what is
            // kept clear beyond a foot hems a scarp in, but nothing there
            // holds the far end of a bed.)
            let lips = (t.gap < OPEN_GAP * 0.5).then(|| {
                let close = noise2(seed ^ 0x0E4B, x / 110.0, z / 110.0);
                smoothstep(0.12, 0.3, close)
            });
            // Below the rims of a lower tier's cleft nothing of a higher
            // wall juts: its lower beds know no facing wall of their own
            // (the higher tier's edge may be open there) and reached right
            // across the gorge between two benches, a roof at the benches'
            // level 50 m long.
            let rims = col.tiers[..col.n]
                .iter()
                .filter(|u| u.full < t.full - 1.0 && u.e < 0.0 && u.gap < OPEN_GAP * 0.5)
                .map(|u| u.full)
                .fold(f32::MIN, f32::max);
            self.juts(
                -t.e,
                t,
                col.room(t),
                (reach * here, kept),
                (lips, rims),
                x,
                z,
                &mut rock,
            );
        }
        rock
    }

    /// The spans the hard beds of one tier's scarp hang over a point `d`
    /// metres out from its top edge. A bed juts most at its top (up to
    /// `reach` metres for a thick one; over a cleft only the top bed, by the
    /// share `lips` of that and short of the cleft's middle) and its
    /// underside falls back to its foot. `reach` is how far a bed
    /// 20 m thick juts here, and the most any bed may. Nothing juts below
    /// `rims`, the rims of a lower cleft the point lies in.
    #[allow(clippy::too_many_arguments)]
    fn juts(
        &self,
        d: f32,
        t: &super::TierAt,
        room: f32,
        reach: (f32, f32),
        (lips, rims): (Option<f32>, f32),
        x: f32,
        z: f32,
        rock: &mut Rock,
    ) {
        let (face, _, k) = self.profile(t.full, room, t.drop_m, x, z);
        let (mut at, mut depth) = (0.0, 0.0);
        for (i, (hard, thick)) in self.beds(t.drop_m, face).enumerate() {
            let w = bed_run(hard, thick) * k;
            if hard && thick >= 10.0 {
                // In a cleft only the top bed reaches out: the way along
                // the floor stays open. And it stops short of the middle,
                // so the floor stays lit and the gorge shows from above.
                // (The lips once met as a roof where the cleft was narrow.
                // Such a roof ended over the gorge in the lattice's 4 m
                // squares, the face of a slab 8 m thick and more: a row of
                // bunkers seen from the rim above, the land's turf darker
                // on them, and the gorge gone from the view from the air:
                // the round of views of 2026-12-19. A way under rock is a
                // passage, cut and roofed as one.)
                let open = (reach.0 * (thick / 20.0).min(1.2)).min(reach.1);
                let jut = match (i, lips) {
                    (0, Some(share)) => {
                        // A slot keeps a strip of sky, and a lip shorter
                        // than a cell of the lattice is none: narrow slots
                        // stand between plain walls.
                        let most = (LIPS_REACH * t.gap).min(t.gap - LEAST_SKY_M * 0.5);
                        if most >= Self::JUT_CELL_M {
                            open.min(most) * share
                        } else {
                            0.0
                        }
                    }
                    (_, Some(_)) => 0.0,
                    _ => open,
                };
                let out = d - at;
                if out > 0.0 && out < jut {
                    // How far down the bed the bulge still reaches this far out.
                    let share = 1.0 - (out / jut).powf(2.5);
                    let (low, high) = ((t.full - depth - thick * share).max(rims), t.full - depth);
                    if high - low >= LEAST_SLICE_M {
                        rock.push(low, high);
                    }
                }
            }
            at += w;
            depth += thick;
        }
    }
}

/// The most the top bed's lips reach over a cleft, as a share of the way
/// to its middle: the rest is sky.
const LIPS_REACH: f32 = 0.6;
/// The strip of sky lips leave over the narrowest gorge they hang in, metres.
const LEAST_SKY_M: f32 = 5.0;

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
    pub fn survey(d: &District, height: &(dyn Fn(f32, f32) -> f32 + Sync)) -> RockPeaks {
        let [x0, z0, x1, z1] = d.bbox;
        let nx = ((x1 - x0) / PEAK_CELL_M).ceil().max(1.0) as usize;
        let nz = ((z1 - z0) / PEAK_CELL_M).ceil().max(1.0) as usize;
        let mut top = vec![f32::MIN; nx * nz];
        let cell = |v: f32, o: f32, n: usize| {
            ((v - o) / PEAK_CELL_M).floor().clamp(0.0, n as f32 - 1.0) as usize
        };
        // Rock of height `high` within `reach` metres of a point.
        let mut note = |x: f32, z: f32, reach: f32, high: f32| {
            for j in cell(z - reach, z0, nz)..=cell(z + reach, z0, nz) {
                for i in cell(x - reach, x0, nx)..=cell(x + reach, x0, nx) {
                    top[j * nx + i] = top[j * nx + i].max(high + 4.0);
                }
            }
        };
        // The roofs of passages are many metres wide: found by sampling.
        let per = (PEAK_CELL_M / PEAK_STEP_M) as usize;
        let roofs = spread::each(nx * per * nz * per, |k| {
            let (i, j) = (k % (nx * per), k / (nx * per));
            let x = x0 + (i as f32 + 0.5) * PEAK_STEP_M;
            let z = z0 + (j as f32 + 0.5) * PEAK_STEP_M;
            let rock = d.rock(x, z)?;
            Some((x, z, height(x, z) - d.sample(x, z).rise + rock.top()))
        });
        for (x, z, high) in roofs.into_iter().flatten() {
            note(x, z, PEAK_STEP_M, high);
        }
        // The beds that jut are known cell by cell, and a narrow one slips
        // between the samples: its rock was then cut off along the edge of
        // a survey cell, straight as a saw (Arnd, 2026-12-18: "clear
        // remnants of cutting").
        for (k, spans) in &d.juts {
            let (x, z) = (
                k.0 as f32 * District::JUT_CELL_M,
                k.1 as f32 * District::JUT_CELL_M,
            );
            let high = spans.iter().map(|s| s[1]).fold(f32::MIN, f32::max);
            note(
                x,
                z,
                District::JUT_CELL_M,
                height(x, z) - d.sample(x, z).rise + high,
            );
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
        let (i0, i1) = (
            cell(min[0], self.x0, self.nx),
            cell(max[0], self.x0, self.nx),
        );
        let (j0, j1) = (
            cell(min[1], self.z0, self.nz),
            cell(max[1], self.z0, self.nz),
        );
        let mut best = f32::MIN;
        for j in j0..=j1 {
            for i in i0..=i1 {
                best = best.max(self.top[j * self.nx + i]);
            }
        }
        (best > f32::MIN).then_some(best)
    }
}
