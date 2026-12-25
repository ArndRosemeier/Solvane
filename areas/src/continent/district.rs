//! A district of fault blocks: the country between a region's roads and
//! places broken into tilted plateaus by one bedding and two joint families.
//!
//! A heightmap of noise gives rounded hills that could stand anywhere. A
//! district gives rock that has a history instead. The beds fall one way
//! across the whole country (the dip), so every block is a ramp at its
//! down-dip end and a scarp at its up-dip end. The joints cut the beds into
//! rows of unequal slabs. A parent block is a few rows of slabs; some
//! parents stand, neighbours either fuse into one plateau or are split by a
//! cleft, and the slabs on a block's rim fall, stand lower as a bench or
//! stand detached. Hard beds stand sheer and weak beds weather back into
//! ledges at the same depth below every top, so the eye can follow a bed
//! from one block to the next.
//!
//! Everything is decided once, when the continent is baked: which slabs
//! stand (whole, clear of roads, places and placed things), each plateau's
//! level, and per tier (the caps, and the benches under them) a raster of
//! the distance to its edge. [`District::sample`] is then a few lookups.

use solvane_base::flat;
use std::collections::{HashMap, HashSet};

mod cuts;
mod passage;
mod roads;
mod rock;
pub use passage::{Floor as PassageFloor, Kind as PassageKind, Way};
use passage::{Opening, Passage};
pub use roads::OldRoad;
pub use rock::{Rock, RockPeaks};

use super::bedrock::plane;
use super::Continent;
use crate::noise::{hash3, noise2, smoothstep, unit};
use crate::recipes::{DistrictSpec, LandformSample};
use crate::spread;
use crate::world::{inside, seg_dist, P2};

/// Raster cell, metres.
const CELL_M: f32 = 4.0;
/// How far from an edge the rasters know their distance, metres: no scarp
/// with its talus runs out further.
const REACH_M: f32 = 160.0;
/// The `room` of an edge with nothing in its scarp's way.
const OPEN_GAP: f32 = 1.0e3;
/// The edges wander off their joints by up to this far, metres, over a
/// few hundred metres: long scarps bend a little.
const WARP_M: f32 = 18.0;
/// The whole layout bends: a joint is straight for a slab or two, never for
/// a kilometre. Two swings: metres of shift, and the length each changes
/// over.
const BENDS: [(f32, f32); 2] = [(70.0, 520.0), (30.0, 170.0)];
/// The most a point is shifted, metres (the noise stays within 0.7).
const BEND_M: f32 = 70.0;
/// Half the level floor left in a cleft, metres.
const FLOOR_M: f32 = 3.5;
/// The narrowest cleft, metres from wall to wall, whatever a recipe's
/// `cleft_m` and a joint's own lot come to: room for the level floor. In
/// less, the walls' feet meet and the blocks that stand out of them shut
/// the slot (seen on the Bloodsteppe, 2026-12-19: a camera on the floor of
/// a slot 3.5 m wide between walls of 45 m stood inside rock).
const LEAST_CLEFT_M: f32 = 2.0 * FLOOR_M;
/// A hard bed's face leans back this much per metre of height.
const BATTER: f32 = 0.07;
/// A weak bed weathers back to this slope, and leaves a ledge this wide.
const WEAK_SLOPE: f32 = 1.1;
const LEDGE_M: f32 = 2.6;
/// A scarp's foot keeps this far from places and placed things, metres.
const FOOT_CLEAR_M: f32 = 14.0;
/// And this far from the hand-built patch: its edge and the strip the
/// land round it meets it in stay as they are.
const PATCH_FOOT_M: f32 = 30.0;
/// Trees find shelter this far out from a scarp's foot, metres.
const LEE_M: f32 = 34.0;
/// A wall's foot is bare rock and rubble this far out, metres.
const FOOT_M: f32 = 3.0;
/// A top's lip is bare rock this far in from its edge, metres.
const LIP_M: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stand {
    Out,
    Bench,
    Cap,
}

/// One joint-bounded slab: a parallelogram in the district's frame.
struct Slab {
    block: (i64, i64),
    u: [f32; 2],
    v: [f32; 2],
    /// Clear of everything the district keeps off.
    free: bool,
    stand: Stand,
    /// Stands apart behind clefts.
    stack: bool,
    group: usize,
}

/// Two slabs and the joint between them (from `p0` to `p1`).
struct Joint {
    a: usize,
    b: usize,
    p0: P2,
    p1: P2,
}

/// A stretch of a tier's edge. `gap` is half a cleft's width (0 for an
/// open edge), `room` how far its scarp may run out (half a cleft, or the
/// way to a road's edge), `level` the plateau level on the `a` side and
/// the `b` side.
#[derive(Clone, Debug)]
pub struct Edge {
    pub p0: P2,
    pub p1: P2,
    pub gap: f32,
    pub room: f32,
    pub level: [f32; 2],
    /// Points from the `a` side to the `b` side.
    pub normal: P2,
}

/// The joints' frame: `u` runs down the dip, `v` along the strike.
struct Frame {
    seed: u64,
    down: P2,
    cross: P2,
    inv: [[f32; 2]; 2],
    slab_m: [f32; 2],
    rows: i64,
    block_m: f32,
}

impl Frame {
    fn new(spec: &DistrictSpec, seed: u64) -> Frame {
        let (ss, sc) = spec.strike_deg.to_radians().sin_cos();
        let (js, jc) = spec.joint_deg.to_radians().sin_cos();
        let down = [-ss, sc];
        // The cross joints' normal, turned so v grows along the strike.
        let mut cross = [-js, jc];
        if cross[0] * sc + cross[1] * ss < 0.0 {
            cross = [-cross[0], -cross[1]];
        }
        let det = down[0] * cross[1] - down[1] * cross[0];
        assert!(
            det.abs() > 0.2,
            "district: strike and joint bearings must differ"
        );
        Frame {
            seed,
            down,
            cross,
            inv: [
                [cross[1] / det, -down[1] / det],
                [-cross[0] / det, down[0] / det],
            ],
            slab_m: spec.slab_m,
            rows: spec.block_rows.max(2) as i64,
            block_m: spec.block_m,
        }
    }

    fn uv(&self, p: P2) -> (f32, f32) {
        (
            p[0] * self.down[0] + p[1] * self.down[1],
            p[0] * self.cross[0] + p[1] * self.cross[1],
        )
    }

    fn xz(&self, u: f32, v: f32) -> P2 {
        [
            self.inv[0][0] * u + self.inv[0][1] * v,
            self.inv[1][0] * u + self.inv[1][1] * v,
        ]
    }

    /// Where slab row `i` begins across the strike.
    fn row_edge(&self, i: i64) -> f32 {
        (i as f32 + 0.6 * (unit(hash3(self.seed ^ 0x51AB, i, 0)) - 0.5)) * self.slab_m[0]
    }

    fn first_row(&self, block: i64) -> i64 {
        block * self.rows + (hash3(self.seed ^ 0xB10C, block, 0) % 3) as i64 - 1
    }

    /// The parent row that slab row `i` belongs to.
    fn block_row(&self, i: i64) -> i64 {
        let r = i.div_euclid(self.rows);
        if i < self.first_row(r) {
            r - 1
        } else if i >= self.first_row(r + 1) {
            r + 1
        } else {
            r
        }
    }

    /// Where parent `j` of parent row `r` begins along the strike: each row
    /// is shifted against the next, like courses of masonry.
    fn block_edge(&self, r: i64, j: i64) -> f32 {
        let shift = unit(hash3(self.seed ^ 0x5417, r, 0));
        (j as f32 + 0.5 * (unit(hash3(self.seed ^ 0xED6E, r, j)) - 0.5) + shift) * self.block_m
    }

    /// The cross joints of slab row `i` inside parent (`r`, `j`): its ends
    /// and the cuts between, each row's own.
    fn cuts(&self, i: i64, r: i64, j: i64) -> Vec<f32> {
        let (lo, hi) = (self.block_edge(r, j), self.block_edge(r, j + 1));
        let n = ((hi - lo) / self.slab_m[1]).round().max(1.0) as i64;
        let key = hash3(self.seed ^ 0xC075, i, j);
        let mut out = vec![lo];
        for k in 1..n {
            let jitter = 0.5 * (unit(hash3(key, k, 0)) - 0.5);
            out.push(lo + (hi - lo) * (k as f32 + jitter) / n as f32);
        }
        out.push(hi);
        out
    }
}

/// A raster over the district's box.
#[derive(Clone)]
struct Raster {
    x0: f32,
    z0: f32,
    cell: f32,
    nx: usize,
    nz: usize,
}

impl Raster {
    fn new(b: [f32; 4], cell: f32) -> Raster {
        Raster {
            x0: b[0],
            z0: b[1],
            cell,
            nx: ((b[2] - b[0]) / cell).ceil() as usize + 2,
            nz: ((b[3] - b[1]) / cell).ceil() as usize + 2,
        }
    }

    fn at(&self, k: usize) -> P2 {
        [
            self.x0 + (k % self.nx) as f32 * self.cell,
            self.z0 + (k / self.nx) as f32 * self.cell,
        ]
    }

    /// The node below a point and the weights across the cell, if inside.
    fn cell(&self, x: f32, z: f32) -> Option<(usize, f32, f32)> {
        let (u, v) = ((x - self.x0) / self.cell, (z - self.z0) / self.cell);
        if u < 0.0 || v < 0.0 {
            return None;
        }
        let (i, j) = (u as usize, v as usize);
        (i + 1 < self.nx && j + 1 < self.nz).then(|| (j * self.nx + i, u - i as f32, v - j as f32))
    }

    fn lerp(&self, f: &[f32], (k, fu, fv): (usize, f32, f32)) -> f32 {
        let a = f[k] + (f[k + 1] - f[k]) * fu;
        let b = f[k + self.nx] + (f[k + self.nx + 1] - f[k + self.nx]) * fu;
        a + (b - a) * fv
    }
}

/// One height of plateau: the caps, or the benches (which reach under the
/// caps). Per raster node, the signed distance to its edge (positive on
/// it), the plateau level there and the room the nearest edge's scarp has
/// ([`Edge::room`]).
struct Tier {
    /// How far below a plateau's level this tier's top lies, metres.
    drop_m: f32,
    edge: Vec<f32>,
    level: Vec<f32>,
    gap: Vec<f32>,
    /// Its edges, for what stands on them (formations, routes).
    edges: Vec<Edge>,
}

/// What a district makes at a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DistrictSample {
    /// Height added to the land, metres.
    pub rise: f32,
    /// 1 on a hard bed's face, less on a weak bed's ledge.
    pub cliff: f32,
    /// 1 at the head of the talus, 0 where it runs out.
    pub talus: f32,
    /// Signed distance to the nearest scarp top, metres: positive on a
    /// plateau, negative on its face, its talus and the open land.
    pub edge_m: f32,
    /// The height of the whole scarp here, metres: what `rise` is on top.
    pub scarp_m: f32,
    /// The room the scarp has here, metres: half the width of the cleft
    /// the point lies in or beside, or the way to a road (very large on an
    /// open edge).
    pub gap_m: f32,
    /// How sheltered the ground is, 0..1: the talus and the strip at a
    /// tall scarp's foot, where woods grow out of the wind.
    pub shelter: f32,
    /// How dark a gorge's floor is, 0..1: 1 where the walls stand so high
    /// over so narrow a floor that the sun never reaches it.
    pub shade: f32,
}

/// What the rasters say of a point ([`District::column`]): how far it is
/// to what must stay clear, and each tier there.
struct Column {
    clear: f32,
    n: usize,
    tiers: [TierAt; 2],
}

/// One tier at a point: the signed distance to its edge (positive on it),
/// how high its top stands over the land there, the room its nearest edge
/// has, and how far below the plateau's level it lies.
#[derive(Clone, Copy, Default)]
struct TierAt {
    e: f32,
    full: f32,
    gap: f32,
    drop_m: f32,
}

impl Column {
    /// The room a tier's scarp has here: hemmed in by a cleft, or by what
    /// lies beyond the foot.
    fn room(&self, t: &TierAt) -> f32 {
        t.gap.min(self.clear - t.e)
    }
}

/// A point of a scarp's profile ([`District::scarp`]).
struct Scarp {
    rise: f32,
    cliff: f32,
    talus: f32,
    shelter: f32,
}

impl Scarp {
    fn new(rise: f32, cliff: f32, talus: f32, shelter: f32) -> Scarp {
        Scarp {
            rise,
            cliff,
            talus,
            shelter,
        }
    }
}

impl Default for DistrictSample {
    fn default() -> Self {
        DistrictSample {
            rise: 0.0,
            cliff: 0.0,
            talus: 0.0,
            edge_m: -REACH_M,
            scarp_m: 0.0,
            gap_m: OPEN_GAP,
            shelter: 0.0,
            shade: 0.0,
        }
    }
}

impl From<DistrictSample> for LandformSample {
    /// The tops are grass, not bare rock: they paint as open land.
    fn from(s: DistrictSample) -> LandformSample {
        LandformSample {
            rise: s.rise,
            cliff: s.cliff,
            talus: s.talus,
            top: 0.0,
            edge_m: s.edge_m,
        }
    }
}

/// A region's district, baked.
pub struct District {
    pub region: usize,
    spec: DistrictSpec,
    frame: Frame,
    raster: Raster,
    /// Per raster node, how far it is to what a scarp's foot must stay off
    /// (roads, places, the patch, the shore), metres.
    clear: Vec<f32>,
    /// The ways through its blocks.
    passages: Vec<Passage>,
    road_bounds: [f32; 4],
    /// Where a cleft runs out through the foot of the wall it splits: open
    /// cuts to the land outside ([`District::open_mouths`]).
    cuts: Vec<Passage>,
    /// The ways up: ravines that climb from a wall's foot to its top
    /// ([`District::lay_ramps`]). A station's height is its floor's.
    ramps: Vec<Passage>,
    /// The beds that jut out of the walls, per cell of
    /// [`District::JUT_CELL_M`]: spans of height over the district's base.
    juts: rock::Juts,
    /// The cells of that grid where a passage's roof is held by nothing
    /// and so is none ([`District::loose_roofs_on`]).
    loose_roofs: HashSet<(i32, i32)>,
    tiers: Vec<Tier>,
    /// The land under the district, smoothed, on a coarse lattice: what the
    /// plateaus' rise is measured from.
    datum_raster: Raster,
    datum: Vec<f32>,
    /// min x, min z, max x, max z of everything it raises.
    pub bbox: [f32; 4],
    /// The most the district raises the land at each node of a 4 m raster
    /// over its box, once what stands thinner than the far land can draw
    /// is taken out ([`District::thin_cap`]).
    cap_raster: Raster,
    cap: Vec<f32>,
}

/// An apron whose mean grade is over the first is turning to wall, and
/// over the second it is one (loose rock lies at about 0.7).
const STANDS: [f32; 2] = [1.0, 1.8];

/// A top's own unevenness over a few metres never counts as a remnant.
const THIN_SLACK_M: f32 = 1.5;

/// The raster the thin remnants are found on: the far land's own lattice
/// step, metres. What stands on fewer than three of its nodes across goes.
const CAP_CELL_M: f32 = 4.0;
/// A node stands alone when it is this much over both its neighbours, metres.
const LONE_M: f32 = 2.5;

impl District {
    /// Reserve the whole rock formation, including open channels between
    /// blocks, before raising the neighbouring hills. Follow the actual
    /// footprint so there is still room in the district's open country.
    pub(super) fn reserve_ground(&self, reserve: &mut impl FnMut(P2, f32)) {
        let [x0, z0, x1, z1] = self.bbox;
        for i in 0..=((x1 - x0) / 40.).ceil() as usize {
            for j in 0..=((z1 - z0) / 40.).ceil() as usize {
                let (x, z) = (x0 + i as f32 * 40., z0 + j as f32 * 40.);
                if self.sample(x, z).rise > 0.1 {
                    reserve([x, z], 65.);
                }
            }
        }
        for way in self.passages.iter().chain(&self.cuts).chain(&self.ramps) {
            for s in way.line.iter().step_by(2).chain(way.rooms.iter().flatten()) {
                reserve(s.at, s.half_m + 30.);
            }
        }
        for road in self.old_roads() {
            for p in super::densify(&road.line, 28.) {
                reserve(p, 35.);
            }
        }
    }

    /// Bake region `region`'s district on continent `c` (before the water
    /// and roads read the land). `weight` is the region's share of each of
    /// the continent's grid cells. `None` where no block finds room.
    pub(super) fn bake(
        c: &Continent,
        region: usize,
        spec: &DistrictSpec,
        weight: &[f32],
    ) -> Option<District> {
        let seed = c.map.seed ^ ((spec.seed as u64) << 20) ^ 0xD157;
        let outline: Vec<P2> = c.map.regions[region]
            .outline
            .iter()
            .flatten()
            .copied()
            .collect();
        let bbox = super::bbox(&outline, BEND_M);
        let near = super::bbox(&outline, 2.0 * REACH_M + 2.0 * BEND_M);
        let blocked = Blocked::new(c, region, spec, weight, seed, false, near);
        let feet = Blocked::new(c, region, spec, weight, seed, true, near);
        District::lay(
            region,
            spec,
            &Ground {
                network: Some(c),
                stone: c.recipes.recipes[region]
                    .as_ref()
                    .and_then(|r| r.scatter.as_ref())
                    .map(|s| s.stone)
                    .unwrap_or_default(),
                seed,
                bbox,
                blocked: &|p| blocked.at(p),
                feet: &|p| feet.at(p),
                land: &|x, z| c.shape(x, z),
                shored: &|x, z| c.shored(x, z),
                juts_now: false,
            },
        )
    }

    /// Lay a district on `ground`.
    fn lay(region: usize, spec: &DistrictSpec, ground: &Ground) -> Option<District> {
        let seed = ground.seed;
        let frame = Frame::new(spec, seed);
        let (mut slabs, rows) = lay_slabs(&frame, ground.bbox);
        let free = spread::map(&slabs, |s| {
            slab_points(&frame, s).all(|p| !(ground.blocked)(unbend(seed, p)))
        });
        for (s, free) in slabs.iter_mut().zip(free) {
            s.free = free;
        }
        let joints = find_joints(&frame, &slabs, &rows);
        let groups = stand_slabs(&frame, spec, &mut slabs, &joints);
        // The box of what stands, and the land under it.
        let standing: Vec<P2> = slabs
            .iter()
            .filter(|s| s.stand != Stand::Out)
            .flat_map(|s| corners(&frame, s))
            .collect();
        if standing.is_empty() {
            return None;
        }
        let layout = super::bbox(&standing, REACH_M + CELL_M);
        let world: Vec<P2> = standing.iter().map(|p| unbend(seed, *p)).collect();
        let bbox = super::bbox(&world, REACH_M + CELL_M + 0.3 * BEND_M);
        let datum_raster = Raster::new(bbox, 32.0);
        let datum = spread::each(datum_raster.nx * datum_raster.nz, |k| {
            let [x, z] = datum_raster.at(k);
            let ring: f32 = [(40.0, 0.0), (-40.0, 0.0), (0.0, 40.0), (0.0, -40.0)]
                .iter()
                .map(|(dx, dz)| (ground.land)(x + dx, z + dz))
                .sum();
            0.4 * (ground.land)(x, z) + 0.15 * ring
        });
        let mut d = District {
            region,
            spec: spec.clone(),
            frame,
            raster: Raster::new(layout, CELL_M),
            clear: vec![],
            passages: vec![],
            road_bounds: [0.; 4],
            cuts: vec![],
            ramps: vec![],
            juts: rock::Juts::new(),
            loose_roofs: HashSet::new(),
            tiers: vec![],
            datum_raster,
            datum,
            bbox,
            cap_raster: {
                // On the far land's own lattice: its points are the nodes.
                let on = |v: f32| (v / CAP_CELL_M).floor() * CAP_CELL_M;
                Raster::new([on(bbox[0]), on(bbox[1]), bbox[2], bbox[3]], CAP_CELL_M)
            },
            cap: vec![],
        };
        d.clear = clearance(&d.raster, &|q| (ground.feet)(unbend(seed, q)));
        let levels = d.levels(&mut slabs, groups);
        let located = Located::new(&slabs, &rows, &d.frame);
        for (tier, drop_m) in [(Stand::Cap, 0.0), (Stand::Bench, spec.bench_m)] {
            let on = |s: &Slab| {
                s.stand == Stand::Cap || (tier == Stand::Bench && s.stand == Stand::Bench)
            };
            let edges = tier_edges(&d.frame, spec, &slabs, &joints, &levels, &on);
            if edges.is_empty() {
                continue;
            }
            let t = d.rasterise(&slabs, &located, &levels, edges, drop_m, &on);
            d.tiers.push(t);
        }
        d.cuts = d.open_mouths();
        let crossings = d.crossings(ground);
        d.passages = passage::trace(
            &d.frame,
            spec,
            &slabs,
            &located,
            crossings,
            ground.stone,
            &|p| d.open_approaches(p) && d.roofs(p) && p.keeps_off_cliffs(ground.shored),
        );
        let road_points: Vec<_> = d.old_roads().flat_map(|r| r.line).collect();
        d.road_bounds = super::bbox(&road_points, 6.);
        d.lay_ramps();
        d.cap = d.thin_cap();
        if ground.juts_now {
            d.lay_juts(ground.land);
            d.set_loose_roofs(d.loose_roofs_on(ground.land));
        }
        d.find_mouths();
        (!d.tiers.is_empty()).then_some(d)
    }

    /// Each plateau's level: its top meets the land near its down-dip end
    /// ([`DistrictSpec::toe_m`]) and rises against the dip from there. A
    /// plateau whose scarp would stay under the least rise does not stand.
    fn levels(&self, slabs: &mut [Slab], groups: usize) -> Vec<f32> {
        let (f, spec) = (&self.frame, &self.spec);
        let mut levels = vec![f32::NAN; groups];
        for (g, level) in levels.iter_mut().enumerate() {
            let caps: Vec<&Slab> = slabs
                .iter()
                .filter(|s| s.group == g && s.stand == Stand::Cap)
                .collect();
            let Some(end) = caps.iter().map(|s| s.u[1]).reduce(f32::max) else {
                continue;
            };
            let toes: Vec<f32> = caps
                .iter()
                .filter(|s| s.u[1] > end - 1.0)
                .map(|s| {
                    let p = unbend(f.seed, f.xz(s.u[1], (s.v[0] + s.v[1]) * 0.5));
                    self.datum_at(p[0], p[1])
                })
                .collect();
            let toe = toes.iter().sum::<f32>() / toes.len() as f32;
            let lift = spec.toe_m[0]
                + (spec.toe_m[1] - spec.toe_m[0]) * unit(hash3(f.seed ^ 0x70E, g as i64, 0));
            let l = toe + lift + spec.dip * end;
            let tallest = caps
                .iter()
                .map(|s| {
                    let p = unbend(f.seed, f.xz(s.u[0], (s.v[0] + s.v[1]) * 0.5));
                    l - spec.dip * s.u[0] - self.datum_at(p[0], p[1])
                })
                .fold(0.0, f32::max);
            if tallest >= spec.rise_m[0] {
                *level = l;
            }
        }
        for s in slabs.iter_mut() {
            if s.group != usize::MAX && !levels[s.group].is_finite() {
                s.stand = Stand::Out;
            }
        }
        levels
    }

    fn datum_at(&self, x: f32, z: f32) -> f32 {
        let r = &self.datum_raster;
        let x = x.clamp(r.x0, r.x0 + (r.nx - 2) as f32 * r.cell);
        let z = z.clamp(r.z0, r.z0 + (r.nz - 2) as f32 * r.cell);
        r.cell(x, z).map_or(0.0, |c| r.lerp(&self.datum, c))
    }

    /// One tier's rasters: per node, the distance to the nearest of its
    /// edges, signed by whether a slab of the tier holds the node.
    fn rasterise(
        &self,
        slabs: &[Slab],
        located: &Located,
        levels: &[f32],
        edges: Vec<Edge>,
        drop_m: f32,
        on: &dyn Fn(&Slab) -> bool,
    ) -> Tier {
        let r = &self.raster;
        let n = r.nx * r.nz;
        let mut within = vec![false; n];
        let mut level = vec![f32::NAN; n];
        for k in 0..n {
            let (u, v) = self.frame.uv(r.at(k));
            if let Some(s) = located.slab(u, v).map(|i| &slabs[i]).filter(|s| on(s)) {
                within[k] = true;
                level[k] = levels[s.group];
            }
        }
        let mut best = vec![REACH_M; n];
        let mut gap = vec![OPEN_GAP; n];
        for e in &edges {
            let reach = REACH_M + e.gap;
            let lo = |a: f32, b: f32, o: f32| {
                (((a.min(b) - reach - o) / r.cell).floor().max(0.0)) as usize
            };
            let hi = |a: f32, b: f32, o: f32, m: usize| {
                ((((a.max(b) + reach - o) / r.cell).ceil().max(0.0)) as usize + 1).min(m)
            };
            let (i0, i1) = (lo(e.p0[0], e.p1[0], r.x0), hi(e.p0[0], e.p1[0], r.x0, r.nx));
            let (j0, j1) = (lo(e.p0[1], e.p1[1], r.z0), hi(e.p0[1], e.p1[1], r.z0, r.nz));
            for j in j0..j1 {
                for i in i0..i1 {
                    let k = j * r.nx + i;
                    let p = r.at(k);
                    let d = seg_dist(p, e.p0, e.p1).0;
                    let reach = if within[k] { d - e.gap } else { d + e.gap };
                    if reach < best[k] {
                        best[k] = reach;
                        gap[k] = e.room;
                        if !within[k] {
                            let side =
                                (p[0] - e.p0[0]) * e.normal[0] + (p[1] - e.p0[1]) * e.normal[1];
                            level[k] = e.level[(side > 0.0) as usize];
                        }
                    }
                }
            }
        }
        let edge = (0..n)
            .map(|k| if within[k] { best[k] } else { -best[k] })
            .collect();
        for l in level.iter_mut() {
            if !l.is_finite() {
                *l = 0.0;
            }
        }
        Tier {
            drop_m,
            edge,
            level,
            gap,
            edges,
        }
    }

    /// What the rasters say of a point, before any scarp is drawn: `None`
    /// outside the district's box.
    fn column(&self, x: f32, z: f32) -> Option<Column> {
        let (spec, seed) = (&self.spec, self.frame.seed);
        let [bx, bz] = bend(seed, [x, z]);
        let straight = self.raster.cell(bx, bz)?;
        // Long edges bend off their joints, less where a scarp is hemmed in.
        let room = self
            .tiers
            .iter()
            .map(|t| self.raster.lerp(&t.gap, straight))
            .fold(OPEN_GAP, f32::min);
        let clear = self.raster.lerp(&self.clear, straight);
        let room = room.min(clear);
        let warp = WARP_M / 0.7 * (room / 60.0).clamp(0.2, 1.0);
        let wx = bx + warp * noise2(seed ^ 0x3A1, x / 260.0, z / 260.0);
        let wz = bz + warp * noise2(seed ^ 0x3A2, x / 260.0, z / 260.0);
        let cell = self.raster.cell(wx, wz)?;
        let (u, v) = self.frame.uv([bx, bz]);
        let (wu, wv) = self.frame.uv([wx, wz]);
        // Buttresses and re-entrants, then the slabs' own joints, then
        // single blocks: planes that meet at creases, never rounded.
        let rag = 26.0 * plane(seed ^ 0x4A5, wu / 150.0, wv / 130.0)
            + 12.0 * plane(seed ^ 0x4A6, wu / 41.0, wv / 37.0)
            + 3.2 * plane(seed ^ 0x4A7, wu / 9.0, wv / 9.0);
        // Dry valleys run down the dip slopes and notch the scarp's skyline.
        let combe = if spec.combe_m > 0.0 {
            let c = noise2(seed ^ 0xC0B, v / 280.0, u / 1100.0).abs();
            let w = (1.0 - c / 0.1).max(0.0);
            spec.combe_m * solvane_base::ease::s_curve(w)
        } else {
            0.0
        };
        let mut col = Column {
            clear,
            n: 0,
            tiers: [TierAt::default(); 2],
        };
        let mut datum = None;
        for t in &self.tiers {
            let e0 = self.raster.lerp(&t.edge, cell);
            if e0 <= -REACH_M + 1.0 {
                continue;
            }
            let gap = self.raster.lerp(&t.gap, cell);
            let e = e0 + rag * (gap / 40.0).clamp(0.05, 1.0).powf(1.5);
            let datum = *datum.get_or_insert_with(|| self.datum_at(x, z));
            let level = self.raster.lerp(&t.level, cell);
            let plain = (level - spec.dip * u - t.drop_m - datum).min(spec.rise_m[1] - t.drop_m);
            let full = plain - combe * smoothstep(6.0, 36.0, plain);
            col.tiers[col.n] = TierAt {
                e,
                full,
                gap,
                drop_m: t.drop_m,
            };
            col.n += 1;
        }
        Some(col)
    }

    /// The district at a point: nothing outside its box.
    pub fn sample(&self, x: f32, z: f32) -> DistrictSample {
        let mut s = self.as_cut(x, z);
        s.rise = self.capped(x, z, s.rise);
        s
    }

    /// A rise at a point, taken down to what stands there once nothing is
    /// thinner than the far land can draw ([`Self::thin_cap`]).
    fn capped(&self, x: f32, z: f32, rise: f32) -> f32 {
        let Some(cell) = self.cap_raster.cell(x, z).filter(|_| !self.cap.is_empty()) else {
            return rise;
        };
        let most = self.cap_raster.lerp(&self.cap, cell);
        if rise > most + THIN_SLACK_M {
            most
        } else {
            rise
        }
    }

    /// The district at a point as its blocks, cuts and ways leave it,
    /// thin remnants and all.
    fn as_cut(&self, x: f32, z: f32) -> DistrictSample {
        let Some(col) = self.column(x, z) else {
            return DistrictSample::default();
        };
        self.pierce([x, z], self.uncut(&col, x, z))
    }

    /// Where two cuts run close together (a cleft's mouth beside a way up,
    /// a ravine along a wall's face, a joint beside a road's room), a blade
    /// of the block is left standing between them at its full height: a fin
    /// a few metres thick, a needle where two blades cross (Arnd,
    /// 2026-12-18: "clear remnants of cutting"). No rule of the blocks makes
    /// such a thing on purpose, and the far land, drawn on a 4 m lattice,
    /// shows it as spikes.
    ///
    /// So the rock's top as the sky sees it (the land, or a passage's roof)
    /// is opened on that lattice: what stands on fewer than three nodes
    /// across is taken down to what stands beside it. The result is a
    /// ceiling one node wider than what is left, so no wall that stays
    /// loses its edge to the raster; between the nodes it runs straight
    /// ([`Self::capped`]). What that node of growth still leaves alone (the
    /// spur of a kept wall, a point of its ragged edge) goes after it
    /// ([`take_down_lone`]).
    fn thin_cap(&self) -> Vec<f32> {
        let r = &self.cap_raster;
        let (rise, roofed): (Vec<f32>, Vec<bool>) = spread::each(r.nx * r.nz, |k| {
            // The rock's top as the sky sees it: a tunnel's roof, not
            // its floor.
            let [x, z] = r.at(k);
            let Some(col) = self.column(x, z) else {
                return (0.0, false);
            };
            let whole = self.uncut(&col, x, z);
            let land = self.pierce([x, z], whole).rise;
            let roof = self
                .roof_span([x, z], whole)
                .filter(|[low, high]| high - low.max(land) >= rock::VAULT_M)
                .map(|roof| roof[1]);
            (roof.unwrap_or(land), roof.is_some())
        })
        .into_iter()
        .unzip();
        let worn = around(r, &rise, f32::min);
        let opened = around(r, &worn, f32::max);
        let mut cap = around(r, &opened, f32::max);
        // The node of growth keeps a spur of a kept wall, and a wall's own
        // ragged edge can leave a point alone: those go one by one.
        for _ in 0..32 {
            let stands: Vec<f32> = rise
                .iter()
                .zip(&cap)
                .map(|(v, c)| if *v > c + THIN_SLACK_M { *c } else { *v })
                .collect();
            if take_down_lone(r, &stands, &mut cap) + take_down_bars(r, &stands, &roofed, &mut cap)
                == 0
            {
                break;
            }
        }
        cap
    }

    /// `whole` with the passages and the clefts' mouths cut through it: the
    /// land is cut down to its base, sheer through rock, a V through the
    /// talus.
    fn pierce(&self, at: P2, whole: DistrictSample) -> DistrictSample {
        let whole = self.climb(at, whole);
        let cut = self.cut_at(at);
        let through = self.passage_at(at);
        let nearest = match (cut, through) {
            (Some(a), Some(b)) => Some(if a.over < b.over { a } else { b }),
            (a, b) => a.or(b),
        };
        Self::opened(whole, nearest)
    }

    /// `whole` as it stands over a passage: with the ways up and the
    /// clefts' mouths cut into it, and the passage not.
    fn over_passages(&self, at: P2, whole: DistrictSample) -> DistrictSample {
        Self::opened(self.climb(at, whole), self.cut_at(at))
    }

    /// The roof of a passage over a point, `[low, high]` above the
    /// district's base: the block as it stands there, above the arch. Only
    /// rock roofs it (through the talus it is an open gully), and only a
    /// roof thick enough to stand; under a shaft it is open to the sky.
    fn roof_span(&self, at: P2, whole: DistrictSample) -> Option<[f32; 2]> {
        let o = self.passage_at(at).filter(|o| o.over < o.wall())?;
        let (low, high) = (o.ceiling(), self.over_passages(at, whole).rise);
        let lit = || self.passages.iter().any(|p| p.under_shaft(at));
        (whole.talus < 0.05 && high - low >= passage::LEAST_ROOF_M && !lit()).then_some([low, high])
    }

    /// `whole` with an opening cut down through it.
    fn opened(whole: DistrictSample, nearest: Option<Opening>) -> DistrictSample {
        let Some(o) = nearest.filter(|_| whole.rise > 0.0) else {
            return whole;
        };
        let wall = o.wall() + whole.rise * 0.8 * whole.talus;
        let open = smoothstep(0.0, wall, o.over);
        if open >= 1.0 {
            return whole;
        }
        let rock = whole.talus < 0.05;
        // The ground is painted by the column, and a cut wall's lowest
        // metres stand in the columns of its floor: by a wall of rock the
        // floor is bare rock, or the wall would wear the floor's rubble.
        let foot = if rock {
            1.0 - smoothstep(FOOT_M * 0.4, FOOT_M, -o.over)
        } else {
            0.0
        };
        DistrictSample {
            rise: (whole.rise * open).max(o.bank().min(whole.rise)),
            cliff: if rock && open > 0.02 {
                1.0
            } else {
                (whole.cliff * open).max(foot)
            },
            talus: if rock && open > 0.02 { 0.0 } else { 1.0 - foot },
            ..whole
        }
    }

    /// The passage a world point lies in or beside: of all of them, the one
    /// whose floor it is nearest to.
    fn passage_at(&self, q: P2) -> Option<Opening> {
        self.passages
            .iter()
            .filter_map(|p| p.at(q))
            .min_by(|a, b| a.over.total_cmp(&b.over))
    }

    /// The district at a point as its blocks stand, before any passage is
    /// cut through them.
    fn uncut(&self, col: &Column, x: f32, z: f32) -> DistrictSample {
        let mut out = DistrictSample::default();
        for t in &col.tiers[..col.n] {
            out.edge_m = out.edge_m.max(t.e);
            if t.full < 0.5 {
                continue;
            }
            let (rise, cliff, talus) = if t.e >= 0.0 {
                // The very lip is bare rock: the turf has crumbled away.
                (t.full, 1.0 - smoothstep(0.5, LIP_M, t.e), 0.0)
            } else {
                let at = self.scarp(-t.e, t.full, col.room(t), t.drop_m, x, z);
                // The sun reaches a gorge's floor only where it is about
                // as wide as its walls are high: a deep narrow one is too
                // dark for trees and grows what lives in shade.
                let shade = if -t.e < 2.0 * t.gap {
                    smoothstep(0.8, 2.0, t.full / (2.0 * t.gap))
                } else {
                    0.0
                };
                out.shade = out.shade.max(shade);
                out.shelter = out.shelter.max(at.shelter);
                // Whatever the profile says, nothing stands on what is kept clear.
                (
                    at.rise.min((col.clear - 2.0).max(0.0) * 1.5),
                    at.cliff,
                    at.talus,
                )
            };
            // A floor at a wall's foot keeps the wall's paint.
            if rise > out.rise || (out.rise == 0.0 && cliff > out.cliff) {
                out = DistrictSample {
                    rise,
                    cliff,
                    talus,
                    scarp_m: t.full,
                    gap_m: t.gap,
                    ..out
                };
            }
        }
        // The darkest wall decides: no other scarp's lee makes up for it.
        out.shelter *= 1.0 - out.shade;
        out
    }

    /// How a scarp `full` metres high is made up at a point: the height of
    /// its face, the run of its talus, and how far the whole profile is
    /// drawn in (1 with room to spare) to fit `gap` metres of room.
    fn profile(&self, full: f32, gap: f32, depth0: f32, x: f32, z: f32) -> (f32, f32, f32) {
        let spec = &self.spec;
        let share = (spec.cliff + 0.12 * noise2(self.frame.seed ^ 0x5CA, x / 170.0, z / 170.0))
            .clamp(0.3, 0.95);
        let face = full * share;
        let face_run: f32 = self
            .beds(depth0, face)
            .map(|(hard, t)| bed_run(hard, t))
            .sum();
        let talus_run = (full - face) / spec.talus * 1.35;
        let whole = face_run + talus_run;
        let mut k = ((REACH_M - 12.0) / whole).min(1.0);
        if gap < OPEN_GAP * 0.5 {
            k = k.min(((gap - FLOOR_M) / whole).clamp(0.04, 1.0));
        }
        (face, talus_run, k)
    }

    /// A scarp `full` metres high seen `d` metres out from its top edge:
    /// what still stands there, and how much of it is face and talus. The
    /// beds are taken from `depth0` metres down the column (a bench starts
    /// below the cap's beds); with only `gap` metres of room (half a cleft,
    /// the way to a road) the whole profile is drawn in so a floor stays
    /// open.
    fn scarp(&self, d: f32, full: f32, gap: f32, depth0: f32, x: f32, z: f32) -> Scarp {
        let (face, talus_run, k) = self.profile(full, gap, depth0, x, z);
        // A low step shelters nothing.
        let lee = smoothstep(8.0, 30.0, full);
        let (mut at, mut depth) = (0.0, 0.0);
        for (hard, t) in self.beds(depth0, face) {
            let w = bed_run(hard, t) * k;
            if d < at + w {
                let here = depth + t * (d - at) / w;
                return if hard {
                    Scarp::new(full - here, 1.0, 0.0, 0.0)
                } else {
                    Scarp::new(full - here, 0.8, 0.0, 0.0)
                };
            }
            at += w;
            depth += t;
        }
        // The ground is painted by the column, and a wall's lowest metres
        // stand in the columns of its foot: those are bare rock and rubble,
        // or the wall would wear its floor's grass.
        let foot = 1.0 - smoothstep(FOOT_M * 0.4, FOOT_M, d - at);
        let run = (talus_run * k).max(0.01);
        let q = (d - at) / run;
        if q >= 1.0 {
            let past = d - at - run;
            return Scarp::new(0.0, foot, 0.0, lee * (1.0 - smoothstep(0.0, LEE_M, past)));
        }
        // Bare scree at the head and in fans below the gullies; the rest
        // of the apron is grown over.
        let fan = noise2(self.frame.seed ^ 0x7A1, x / 19.0, z / 33.0);
        let scree = ((1.0 - q) * 1.5 - 0.4 + 0.65 * fan).clamp(0.0, 1.0);
        let rise = (full - face) * (1.0 - q).powf(1.7);
        // Drawn into a narrow room, an apron stands steeper than loose
        // rock lies: it is the wall's own foot, and painted as rubble it
        // is a wall of rubble.
        let wall = 0.8 * smoothstep(STANDS[0], STANDS[1], (full - face) / run);
        Scarp::new(
            rise,
            foot.max(wall),
            scree * (1.0 - foot) * (1.0 - wall / 0.8),
            lee * (1.0 - foot),
        )
    }

    /// The beds between `from` and `from + height` metres down the column:
    /// (hard, thickness of the part inside).
    fn beds(&self, from: f32, height: f32) -> impl Iterator<Item = (bool, f32)> + '_ {
        let beds = &self.spec.beds;
        let column: f32 = beds.iter().map(|b| b[0]).sum();
        let mut pos = from.rem_euclid(column.max(0.1));
        let mut i = 0;
        while pos >= beds[i][0] {
            pos -= beds[i][0];
            i = (i + 1) % beds.len();
        }
        let mut left = height;
        std::iter::from_fn(move || {
            if left <= 1e-3 {
                return None;
            }
            let t = (beds[i][0] - pos).min(left);
            let hard = beds[i][1] > 0.5;
            left -= t;
            pos = 0.0;
            i = (i + 1) % beds.len();
            Some((hard, t))
        })
    }

    /// The edges of the caps: scarp tops and cleft joints, for what stands
    /// on them.
    pub fn rims(&self) -> Vec<Edge> {
        let world = |p: P2| unbend(self.frame.seed, p);
        self.tiers.first().map_or(vec![], |t| {
            t.edges
                .iter()
                .map(|e| Edge {
                    p0: world(e.p0),
                    p1: world(e.p1),
                    ..e.clone()
                })
                .collect()
        })
    }
}

/// How far a bed `t` metres thick runs out from its top to its foot: a
/// hard bed stands sheer with a little batter, a weak one slopes and
/// leaves a ledge.
fn bed_run(hard: bool, t: f32) -> f32 {
    if hard {
        t * BATTER
    } else {
        t / WEAK_SLOPE + LEDGE_M
    }
}

/// A world point's place in the layout the slabs are laid in.
fn bend(seed: u64, p: P2) -> P2 {
    let mut q = p;
    for (k, (shift, scale)) in BENDS.iter().enumerate() {
        let (x, z) = (p[0] / scale, p[1] / scale);
        let salt = seed ^ (0xBE1 + 2 * k as u64);
        q[0] += shift * noise2(salt, x, z);
        q[1] += shift * noise2(salt + 1, x, z);
    }
    q
}

/// The world point of a place in the layout: the bend undone by fixed-point
/// steps (it is small and smooth).
fn unbend(seed: u64, q: P2) -> P2 {
    let mut p = q;
    for _ in 0..8 {
        let b = bend(seed, p);
        p = [p[0] + q[0] - b[0], p[1] + q[1] - b[1]];
    }
    p
}

/// What a district needs to know of the land it is laid on.
struct Ground<'a> {
    network: Option<&'a Continent>,
    stone: crate::recipes::Stone,
    seed: u64,
    /// min x, min z, max x, max z of where it may stand.
    bbox: [f32; 4],
    /// Where no plateau may stand.
    blocked: &'a (dyn Fn(P2) -> bool + Sync),
    /// What a scarp's foot must stay off.
    feet: &'a (dyn Fn(P2) -> bool + Sync),
    /// The land's height so far.
    land: &'a (dyn Fn(f32, f32) -> f32 + Sync),
    /// That land with the coast's fall to the sea in it: what a way must
    /// not lead down.
    shored: &'a dyn Fn(f32, f32) -> f32,
    /// Lay the beds that jut on this land at once: a district that stands
    /// by itself. A continent's lays them later, on its finished land.
    juts_now: bool,
}

/// Where the district may not stand.
struct Blocked<'a> {
    c: &'a Continent,
    region: usize,
    spec: &'a DistrictSpec,
    weight: &'a [f32],
    seed: u64,
    /// Only what a scarp's foot must stay off (the things themselves), not
    /// the room the plateaus leave round them.
    tight: bool,
    /// Places and placed things near the region: centre and clear radius.
    rounds: Vec<(P2, f32)>,
    /// The roads' pieces near the region: both ends, half the width, the
    /// road's index and how far along it the piece begins.
    roads: Vec<(P2, P2, f32, usize, f32)>,
}

impl<'a> Blocked<'a> {
    /// `bbox` holds every point that will be asked about.
    fn new(
        c: &'a Continent,
        region: usize,
        spec: &'a DistrictSpec,
        weight: &'a [f32],
        seed: u64,
        tight: bool,
        bbox: [f32; 4],
    ) -> Blocked<'a> {
        let near = |p: P2, r: f32| {
            p[0] > bbox[0] - r && p[0] < bbox[2] + r && p[1] > bbox[1] - r && p[1] < bbox[3] + r
        };
        let clear = if tight {
            FOOT_CLEAR_M
        } else {
            spec.place_clear_m
        };
        let mut rounds: Vec<(P2, f32)> = c
            .map
            .places
            .iter()
            .map(|p| {
                let own = if p.kind == "settlement" {
                    p.footprint_m.unwrap_or(120.0) + crate::places::settlement_farm_clearance(p)
                } else {
                    p.footprint_m.unwrap_or(30.0)
                };
                (p.at, own + clear)
            })
            .collect();
        rounds.extend(c.recipes.placed.iter().map(|(at, r)| (*at, r + clear)));
        rounds.retain(|(at, r)| near(*at, *r));
        let mut roads = vec![];
        for (ri, road) in c.map.roads.iter().enumerate() {
            let reach = road.width_m * 0.5 + spec.road_clear_m[1];
            let mut along = 0.0;
            for w in road.line.windows(2) {
                let len = flat::dist(w[1], w[0]);
                if near(w[0], reach + len) {
                    roads.push((w[0], w[1], road.width_m * 0.5, ri, along));
                }
                along += len;
            }
        }
        Blocked {
            c,
            region,
            spec,
            weight,
            seed,
            tight,
            rounds,
            roads,
        }
    }

    fn at(&self, p: P2) -> bool {
        let (c, spec) = (self.c, self.spec);
        let [x, z] = p;
        // A foot may not leave the region either: its share of the land says so.
        if !self.tight
            && !c.map.regions[self.region]
                .outline
                .iter()
                .any(|ring| inside(ring, p))
        {
            return true;
        }
        let (share, shore, patch_clear) = if self.tight {
            (0.5, 3.0, PATCH_FOOT_M)
        } else {
            (0.62, spec.shore_clear_m, spec.patch_clear_m)
        };
        if c.grid.sample(self.weight, x, z) < share || c.grid.sample(&c.coast, x, z) < shore {
            return true;
        }
        if c.patch
            .as_ref()
            .is_some_and(|patch| patch.outside(x, z) < patch_clear)
        {
            return true;
        }
        if self
            .rounds
            .iter()
            .any(|(at, r)| (at[0] - x).hypot(at[1] - z) < *r)
        {
            return true;
        }
        for (a, b, half, ri, along) in &self.roads {
            let (d, t) = seg_dist(p, *a, *b);
            if self.tight {
                if d < half + FLOOR_M {
                    return true;
                }
            } else if d < half + spec.road_clear_m[1] {
                // A vale here, a defile there, along the road.
                let len = flat::dist(b, a);
                let n = noise2(
                    self.seed ^ 0x40AD,
                    (along + t * len) / 420.0,
                    *ri as f32 * 7.3,
                );
                let wide = smoothstep(0.3, 0.7, 0.5 + 0.5 * n);
                let clear =
                    spec.road_clear_m[0] + (spec.road_clear_m[1] - spec.road_clear_m[0]) * wide;
                if d < half + clear {
                    return true;
                }
            }
        }
        let clear = if self.tight { 2.0 } else { spec.place_clear_m };
        if c.map
            .rivers
            .iter()
            .any(|r| crate::world::polyline_distance(&r.line, p, false) < r.valley_m * 0.5 + clear)
        {
            return true;
        }
        c.map.lakes.iter().any(|l| {
            inside(&l.outline, p) || crate::world::polyline_distance(&l.outline, p, true) < clear
        })
    }
}

/// Lower `cap` at every node of `stands` that stands alone, more than
/// [`LONE_M`] over both its neighbours across and along (a needle, and so
/// each node of a blade askew to the raster), or as one of three such in a
/// row (a blade along it), to what stands beside it. How many were lowered.
fn take_down_lone(r: &Raster, stands: &[f32], cap: &mut [f32]) -> usize {
    let (nx, nz) = (r.nx as i64, r.nz as i64);
    let v = |i: i64, j: i64| stands[(j * nx + i) as usize];
    let beside = |i: i64, j: i64, a: (i64, i64)| v(i + a.0, j + a.1).max(v(i - a.0, j - a.1));
    let lone = |i: i64, j: i64, a: (i64, i64)| {
        i > 0 && j > 0 && i < nx - 1 && j < nz - 1 && beside(i, j, a) < v(i, j) - LONE_M
    };
    let mut down = vec![];
    for j in 1..nz - 1 {
        for i in 1..nx - 1 {
            const X: (i64, i64) = (1, 0);
            const Z: (i64, i64) = (0, 1);
            if lone(i, j, X) && lone(i, j, Z) {
                down.push((i, j, beside(i, j, X).max(beside(i, j, Z))));
            }
            for (thin, run) in [(X, Z), (Z, X)] {
                if (-1..=1).all(|n| lone(i + run.0 * n, j + run.1 * n, thin)) {
                    down.extend((-1..=1).map(|n| {
                        let (i, j) = (i + run.0 * n, j + run.1 * n);
                        (i, j, beside(i, j, thin))
                    }));
                }
            }
        }
    }
    let mut lowered = 0;
    for (i, j, to) in down {
        let k = (j * nx + i) as usize;
        if to < cap[k] {
            cap[k] = to;
            lowered += 1;
        }
    }
    lowered
}

/// Lower `cap` at every node of a passage's roof that stands more than
/// [`LONE_M`] over both its neighbours across, or both along: a roof one
/// node wide spans nothing, it is a bar left over an open cut (the end of
/// a roof where its passage turns in the gully before its mouth). Such a
/// tongue goes node by node from its tip. How many were lowered.
fn take_down_bars(r: &Raster, stands: &[f32], roofed: &[bool], cap: &mut [f32]) -> usize {
    let (nx, nz) = (r.nx, r.nz);
    let mut lowered = 0;
    for j in 1..nz.saturating_sub(1) {
        for i in 1..nx.saturating_sub(1) {
            let k = j * nx + i;
            if !roofed[k] {
                continue;
            }
            let beside = [
                stands[k - 1].max(stands[k + 1]),
                stands[k - nx].max(stands[k + nx]),
            ];
            let to = beside
                .into_iter()
                .filter(|b| *b < stands[k] - LONE_M)
                .fold(f32::MAX, f32::min);
            if to < cap[k] {
                cap[k] = to;
                lowered += 1;
            }
        }
    }
    lowered
}

/// A node's value and its eight neighbours', folded with `pick` (the least:
/// the raster worn back by a node; the most: grown by one).
fn around(r: &Raster, f: &[f32], pick: fn(f32, f32) -> f32) -> Vec<f32> {
    let (nx, nz) = (r.nx as i64, r.nz as i64);
    (0..nx * nz)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            let mut out = f[k as usize];
            for (a, b) in [
                (-1, -1),
                (0, -1),
                (1, -1),
                (-1, 0),
                (1, 0),
                (-1, 1),
                (0, 1),
                (1, 1),
            ] {
                let (i, j) = (i + a, j + b);
                if i >= 0 && j >= 0 && i < nx && j < nz {
                    out = pick(out, f[(j * nx + i) as usize]);
                }
            }
            out
        })
        .collect()
}

/// Per node of `r`, how far it is to the nearest node that `feet` keeps
/// clear, metres (a chamfer distance, at most twice [`REACH_M`]).
fn clearance(r: &Raster, feet: &(dyn Fn(P2) -> bool + Sync)) -> Vec<f32> {
    let (nx, nz) = (r.nx, r.nz);
    let mut d = spread::each(nx * nz, |k| if feet(r.at(k)) { 0.0 } else { 2.0 * REACH_M });
    let (side, diag) = (r.cell, r.cell * std::f32::consts::SQRT_2);
    let relax = |d: &mut [f32], k: usize, i: usize, j: usize, back: bool| {
        let mut best = d[k];
        let mut see = |ok: bool, q: usize, w: f32| {
            if ok {
                best = best.min(d[q] + w);
            }
        };
        if back {
            see(i + 1 < nx, k + 1, side);
            see(j + 1 < nz, k + nx, side);
            see(j + 1 < nz && i + 1 < nx, k + nx + 1, diag);
            see(j + 1 < nz && i > 0, k + nx - 1, diag);
        } else {
            see(i > 0, k.wrapping_sub(1), side);
            see(j > 0, k.wrapping_sub(nx), side);
            see(j > 0 && i > 0, k.wrapping_sub(nx + 1), diag);
            see(
                j > 0 && i + 1 < nx,
                k.wrapping_sub(nx).wrapping_add(1),
                diag,
            );
        }
        d[k] = best;
    };
    for k in 0..nx * nz {
        relax(&mut d, k, k % nx, k / nx, false);
    }
    for k in (0..nx * nz).rev() {
        relax(&mut d, k, k % nx, k / nx, true);
    }
    d
}

/// The slabs over a box, and per slab row (keyed by its index) its slabs
/// in order along the strike.
fn lay_slabs(f: &Frame, b: [f32; 4]) -> (Vec<Slab>, HashMap<i64, Vec<usize>>) {
    let uv: Vec<(f32, f32)> = [[b[0], b[1]], [b[2], b[1]], [b[0], b[3]], [b[2], b[3]]]
        .iter()
        .map(|p| f.uv(*p))
        .collect();
    let span = |get: fn(&(f32, f32)) -> f32| {
        (
            uv.iter().map(get).fold(f32::MAX, f32::min),
            uv.iter().map(get).fold(f32::MIN, f32::max),
        )
    };
    let (u0, u1) = span(|p| p.0);
    let (v0, v1) = span(|p| p.1);
    let i0 = (u0 / f.slab_m[0]).floor() as i64 - 1;
    let i1 = (u1 / f.slab_m[0]).ceil() as i64 + 1;
    let j0 = (v0 / f.block_m).floor() as i64 - 2;
    let j1 = (v1 / f.block_m).ceil() as i64 + 1;
    let mut slabs = vec![];
    let mut rows = HashMap::new();
    for i in i0..=i1 {
        let r = f.block_row(i);
        let u = [f.row_edge(i), f.row_edge(i + 1)];
        let mut row = vec![];
        for j in j0..=j1 {
            for w in f.cuts(i, r, j).windows(2) {
                if w[1] < v0 - 1.0 || w[0] > v1 + 1.0 {
                    continue;
                }
                row.push(slabs.len());
                slabs.push(Slab {
                    block: (r, j),
                    u,
                    v: [w[0], w[1]],
                    free: false,
                    stand: Stand::Out,
                    stack: false,
                    group: usize::MAX,
                });
            }
        }
        rows.insert(i, row);
    }
    (slabs, rows)
}

fn corners(f: &Frame, s: &Slab) -> [P2; 4] {
    [
        f.xz(s.u[0], s.v[0]),
        f.xz(s.u[0], s.v[1]),
        f.xz(s.u[1], s.v[1]),
        f.xz(s.u[1], s.v[0]),
    ]
}

/// Points over a slab about 20 m apart, its rim included.
fn slab_points<'a>(f: &'a Frame, s: &'a Slab) -> impl Iterator<Item = P2> + 'a {
    let nu = ((s.u[1] - s.u[0]) / 20.0).ceil().max(1.0) as usize;
    let nv = ((s.v[1] - s.v[0]) / 20.0).ceil().max(1.0) as usize;
    (0..=nu).flat_map(move |a| {
        (0..=nv).map(move |b| {
            f.xz(
                s.u[0] + (s.u[1] - s.u[0]) * a as f32 / nu as f32,
                s.v[0] + (s.v[1] - s.v[0]) * b as f32 / nv as f32,
            )
        })
    })
}

/// Every pair of slabs that share a joint.
fn find_joints(f: &Frame, slabs: &[Slab], rows: &HashMap<i64, Vec<usize>>) -> Vec<Joint> {
    let mut out = vec![];
    for (i, row) in rows {
        for w in row.windows(2) {
            let s = &slabs[w[0]];
            out.push(Joint {
                a: w[0],
                b: w[1],
                p0: f.xz(s.u[0], s.v[1]),
                p1: f.xz(s.u[1], s.v[1]),
            });
        }
        let Some(next) = rows.get(&(i + 1)) else {
            continue;
        };
        let (mut a, mut b) = (0, 0);
        while a < row.len() && b < next.len() {
            let (sa, sb) = (&slabs[row[a]], &slabs[next[b]]);
            let (lo, hi) = (sa.v[0].max(sb.v[0]), sa.v[1].min(sb.v[1]));
            if hi - lo > 0.5 {
                out.push(Joint {
                    a: row[a],
                    b: next[b],
                    p0: f.xz(sa.u[1], lo),
                    p1: f.xz(sa.u[1], hi),
                });
            }
            if sa.v[1] < sb.v[1] {
                a += 1;
            } else {
                b += 1;
            }
        }
    }
    // In the same order whatever the map's iteration: seeds key on it.
    out.sort_by_key(|j| (j.a, j.b));
    out
}

/// Decide which slabs stand, and how: sets each slab's `stand`, `stack`
/// and `group` (its plateau), and returns the number of plateaus.
fn stand_slabs(f: &Frame, spec: &DistrictSpec, slabs: &mut [Slab], joints: &[Joint]) -> usize {
    // The parents that stand: by lot, and only with room for most of them.
    let mut parents: HashMap<(i64, i64), (usize, usize)> = HashMap::new();
    for s in slabs.iter() {
        let e = parents.entry(s.block).or_default();
        e.0 += 1;
        e.1 += s.free as usize;
    }
    let stands = |b: (i64, i64)| {
        let (all, free) = parents[&b];
        free >= 3 && free * 6 >= all && unit(hash3(f.seed ^ 0x57A2, b.0, b.1)) < spec.cover
    };
    let mut ids: Vec<(i64, i64)> = parents.keys().copied().filter(|b| stands(*b)).collect();
    ids.sort();
    let index: HashMap<(i64, i64), usize> = ids.iter().enumerate().map(|(i, b)| (*b, i)).collect();
    // Neighbours fuse into one plateau or stay split.
    let mut group: Vec<usize> = (0..ids.len()).collect();
    fn root(g: &mut [usize], mut i: usize) -> usize {
        while g[i] != i {
            g[i] = g[g[i]];
            i = g[i];
        }
        i
    }
    for j in joints {
        let (Some(&a), Some(&b)) = (index.get(&slabs[j.a].block), index.get(&slabs[j.b].block))
        else {
            continue;
        };
        // Along the strike a scarp runs on from block to block more often
        // than a plateau reaches down the dip into the next row.
        let fuse = spec.fuse[(slabs[j.a].block.0 != slabs[j.b].block.0) as usize];
        if a != b && unit(hash3(f.seed ^ 0xF05E, a.min(b) as i64, a.max(b) as i64)) < fuse {
            let (ra, rb) = (root(&mut group, a), root(&mut group, b));
            group[ra.max(rb)] = ra.min(rb);
        }
    }
    let ok: Vec<bool> = slabs
        .iter()
        .map(|s| s.free && index.contains_key(&s.block))
        .collect();
    for (k, s) in slabs.iter_mut().enumerate() {
        if ok[k] {
            s.group = root(&mut group, index[&s.block]);
            s.stand = Stand::Cap;
        }
    }
    // The rim: slabs beside ground that does not stand.
    let mut rim = vec![false; slabs.len()];
    for j in joints {
        if ok[j.a] != ok[j.b] {
            rim[j.a] |= ok[j.a];
            rim[j.b] |= ok[j.b];
        }
    }
    let mut fell = vec![false; slabs.len()];
    for (k, s) in slabs.iter_mut().enumerate() {
        if !rim[k] {
            continue;
        }
        let lot = unit(hash3(f.seed ^ 0x21A, k as i64, 0));
        if lot < spec.fall {
            fell[k] = true;
            // Some leave their lower beds standing as a bench.
            s.stand = if unit(hash3(f.seed ^ 0x21B, k as i64, 0)) < 0.4 {
                Stand::Bench
            } else {
                Stand::Out
            };
        } else if lot < spec.fall + spec.lower {
            s.stand = Stand::Bench;
        } else if lot < spec.fall + spec.lower + spec.detach {
            s.stack = true;
        }
    }
    // Behind a fallen slab the next one is often let down too; and beside
    // a block a free slab now and then carries a remnant.
    for j in joints {
        for (a, b) in [(j.a, j.b), (j.b, j.a)] {
            let lot = unit(hash3(f.seed ^ 0x21C, a as i64, 0));
            if fell[b] && ok[a] && !rim[a] && lot < spec.lower * 0.6 {
                slabs[a].stand = Stand::Bench;
            }
            if !ok[a]
                && slabs[a].free
                && rim[b]
                && slabs[b].stand != Stand::Out
                && lot < spec.outlier
            {
                slabs[a].stand = if lot < spec.outlier * 0.5 {
                    Stand::Cap
                } else {
                    Stand::Bench
                };
                slabs[a].stack = true;
                slabs[a].group = slabs[b].group;
            }
        }
    }
    // A cap with no cap beside it stands as a stack.
    let mut joined = vec![false; slabs.len()];
    for j in joints {
        let (a, b) = (&slabs[j.a], &slabs[j.b]);
        if a.stand == Stand::Cap && b.stand == Stand::Cap && a.group == b.group {
            joined[j.a] = true;
            joined[j.b] = true;
        }
    }
    for (k, s) in slabs.iter_mut().enumerate() {
        if s.stand == Stand::Cap && !joined[k] {
            s.stack = true;
        }
    }
    ids.len()
}

/// The edges of the slabs `on` holds: where one of them meets ground that
/// is not, and the clefts between two of them (plateaus split from each
/// other, and stacks).
fn tier_edges(
    f: &Frame,
    spec: &DistrictSpec,
    slabs: &[Slab],
    joints: &[Joint],
    levels: &[f32],
    on: &dyn Fn(&Slab) -> bool,
) -> Vec<Edge> {
    let mut out = vec![];
    for j in joints {
        let (a, b) = (&slabs[j.a], &slabs[j.b]);
        let (ia, ib) = (on(a), on(b));
        if !ia && !ib {
            continue;
        }
        let level = |s: &Slab| levels[s.group];
        let mid = |s: &Slab| f.xz((s.u[0] + s.u[1]) * 0.5, (s.v[0] + s.v[1]) * 0.5);
        let (ma, mb) = (mid(a), mid(b));
        let n = [mb[0] - ma[0], mb[1] - ma[1]];
        // A cap beside a bench of another plateau (or a stack) meets it
        // across the bench tier's cleft. Its own scarp keeps to that
        // cleft: run out over it as an open edge, it fills the cleft up
        // to half the wall's height and leaves a crack hanging high in
        // the tops, while the cleft's mouth is cut at the land's level
        // and ends in a blind slot (Arnd, 2026-12-21: "a gorge at a dead
        // end but the minimap suggests that there is a way forward").
        let split = a.group != b.group || a.stack || b.stack;
        let (gap, level) = if ia != ib && !(split && a.stand != Stand::Out && b.stand != Stand::Out)
        {
            let l = level(if ia { a } else { b });
            (0.0, [l, l])
        } else if a.group != b.group {
            // The whole cleft between two plateaus keeps one width, a
            // little wider or narrower from slab to slab.
            let (lo, hi) = (a.group.min(b.group) as i64, a.group.max(b.group) as i64);
            let wide = spec.cleft_m[0]
                + (spec.cleft_m[1] - spec.cleft_m[0]) * unit(hash3(f.seed ^ 0xC1EF, lo, hi));
            let local = 0.75 + 0.5 * unit(hash3(f.seed ^ 0xC1F0, j.a as i64, j.b as i64));
            (
                (wide * local).max(LEAST_CLEFT_M) * 0.5,
                [level(a), level(b)],
            )
        } else if a.stack || b.stack {
            let lot = unit(hash3(f.seed ^ 0xC1F1, j.a as i64, j.b as i64));
            let wide = spec.cleft_m[0] * (0.6 + 0.8 * lot);
            (wide.max(LEAST_CLEFT_M) * 0.5, [level(a), level(b)])
        } else {
            continue;
        };
        // An open edge's scarp runs out as far as the land lets it
        // ([`District::clear`]).
        let room = if gap > 0.0 { gap } else { OPEN_GAP };
        out.push(Edge {
            p0: j.p0,
            p1: j.p1,
            gap,
            room,
            level,
            normal: n,
        });
    }
    out
}

/// Which slab holds a point of the frame.
struct Located {
    /// Row edges across the strike, ascending, and each row's slabs:
    /// (start along the strike, end, slab).
    edges: Vec<f32>,
    rows: Vec<Vec<(f32, f32, usize)>>,
}

impl Located {
    fn new(slabs: &[Slab], rows: &HashMap<i64, Vec<usize>>, f: &Frame) -> Located {
        let mut keys: Vec<i64> = rows.keys().copied().collect();
        keys.sort();
        let mut edges: Vec<f32> = keys.iter().map(|i| f.row_edge(*i)).collect();
        edges.push(f.row_edge(keys.last().map_or(0, |k| k + 1)));
        Located {
            edges,
            rows: keys
                .iter()
                .map(|i| {
                    rows[i]
                        .iter()
                        .map(|&k| (slabs[k].v[0], slabs[k].v[1], k))
                        .collect()
                })
                .collect(),
        }
    }

    fn slab(&self, u: f32, v: f32) -> Option<usize> {
        let row = self.edges.partition_point(|e| *e <= u).checked_sub(1)?;
        let row = self.rows.get(row)?;
        let i = row.partition_point(|s| s.0 <= v).checked_sub(1)?;
        (v < row[i].1).then_some(row[i].2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suncoast() -> DistrictSpec {
        let recipe: crate::recipes::RegionRecipe = serde_json::from_str(include_str!(
            "../../../data/world/veridia/biomes/suncoast_downs.json"
        ))
        .expect("the Suncoast recipe");
        recipe.district.expect("the Suncoast district")
    }

    /// A road along the north and a camp in the middle of open, tilted land.
    const ROAD_Z: f32 = -380.0;
    const CAMP: P2 = [120.0, 60.0];

    fn far(p: P2, from: P2) -> f32 {
        flat::dist(p, from)
    }

    fn laid(seed: u64) -> District {
        laid_with(seed, &suncoast())
    }

    fn laid_with(seed: u64, spec: &DistrictSpec) -> District {
        District::lay(
            0,
            spec,
            &Ground {
                network: None,
                stone: crate::recipes::Stone::Chalk,
                seed,
                bbox: [-520.0, -520.0, 520.0, 520.0],
                blocked: &|p| {
                    (p[1] - ROAD_Z).abs() < 60.0
                        || far(p, CAMP) < 110.0
                        || p[0].abs().max(p[1].abs()) > 470.0
                },
                feet: &|p| (p[1] - ROAD_Z).abs() < 6.0 || far(p, CAMP) < 40.0,
                land: &|x, _| 50.0 + 0.01 * x,
                shored: &|x, _| 50.0 + 0.01 * x,
                juts_now: true,
            },
        )
        .expect("blocks find room on open land")
    }

    /// The rise over the test ground, every `step` metres.
    fn rises(d: &District, step: f32) -> (usize, Vec<DistrictSample>) {
        let n = (1400.0 / step) as usize;
        let at = |k: usize| -700.0 + k as f32 * step;
        let all = (0..n * n).map(|k| d.sample(at(k % n), at(k / n))).collect();
        (n, all)
    }

    #[test]
    #[ignore = "slow: bakes a district (about 0.5 s unoptimised)"]
    fn the_same_seed_lays_the_same_district_and_another_seed_another() {
        let (a, b, other) = (laid(7), laid(7), laid(8));
        let (_, ra) = rises(&a, 20.0);
        let (_, rb) = rises(&b, 20.0);
        let (_, ro) = rises(&other, 20.0);
        assert!(ra == rb, "one seed, two districts");
        assert!(ra != ro, "two seeds, one district");
        let tall = ra.iter().map(|s| s.rise).fold(0.0, f32::max);
        assert!(tall > 30.0, "the tallest scarp is only {tall:.0} m");
    }

    #[test]
    #[ignore = "slow: bakes a district (about 0.5 s unoptimised)"]
    fn scarps_keep_their_feet_off_the_road_and_the_camp() {
        let d = laid(7);
        for k in 0..280 {
            let x = -700.0 + k as f32 * 5.0;
            let on_road = d.sample(x, ROAD_Z);
            assert!(
                on_road.rise < 0.05,
                "{:.1} m of rock on the road at x {x}",
                on_road.rise
            );
        }
        for k in 0..36 {
            let a = k as f32 * std::f32::consts::TAU / 36.0;
            for r in [0.0, 12.0, 24.0, 34.0] {
                let p = [CAMP[0] + r * a.cos(), CAMP[1] + r * a.sin()];
                let s = d.sample(p[0], p[1]);
                assert!(
                    s.rise < 0.05,
                    "{:.1} m of rock in the camp at {p:?}",
                    s.rise
                );
            }
        }
    }

    #[test]
    #[ignore = "slow: bakes a district (about 0.5 s unoptimised)"]
    fn a_gorge_too_dark_for_trees_grows_none() {
        let d = laid(7);
        let (mut dark, mut lit) = (0, 0);
        for i in 0..100 {
            for j in 0..100 {
                let s = d.sample(-470.0 + i as f32 * 9.4, -470.0 + j as f32 * 9.4);
                assert!((0.0..=1.0).contains(&s.shade) && (0.0..=1.0).contains(&s.shelter));
                if s.shade > 0.9 {
                    dark += 1;
                    assert!(s.shelter < 0.1, "a wood on a floor the sun never reaches");
                }
                lit += (s.shade == 0.0 && s.shelter > 0.5) as u32;
            }
        }
        assert!(
            dark > 5,
            "no deep narrow gorge in the district: {dark} dark samples"
        );
        assert!(
            lit > 20,
            "no sheltered wood left in the light: {lit} samples"
        );
    }

    #[test]
    #[ignore = "slow: bakes a district (about 0.5 s unoptimised)"]
    fn a_scarp_steps_down_in_beds_and_runs_out_in_talus() {
        let d = laid(7);
        let (full, gap) = (80.0, OPEN_GAP);
        let mut last = full;
        let (mut faces, mut ledges, mut scree) = (0, 0, 0);
        for k in 0..640 {
            let s = d.scarp(k as f32 * 0.25, full, gap, 0.0, 10.0, 20.0);
            assert!(s.rise <= last + 1e-3, "the scarp rises again {k} steps out");
            last = s.rise;
            faces += (s.cliff > 0.9) as u32;
            ledges += (s.cliff > 0.1 && s.cliff < 0.9) as u32;
            scree += (s.cliff == 0.0 && s.talus > 0.0) as u32;
        }
        assert!(
            faces > 8 && ledges > 8 && scree > 40,
            "{faces} {ledges} {scree}"
        );
        assert!(last == 0.0, "the talus never runs out: {last}");
        // Hemmed in, the same scarp stands within its room and leaves a floor.
        let tight = d.scarp(20.0 - FLOOR_M + 0.01, full, 20.0, 0.0, 10.0, 20.0);
        assert!(tight.rise == 0.0, "{:.1} m on a cleft's floor", tight.rise);
    }

    #[test]
    #[ignore = "slow: bakes a district (about 0.5 s unoptimised)"]
    fn the_high_tops_can_be_walked_onto_from_the_open_land() {
        let d = laid(7);
        let step = 5.0;
        let (n, all) = rises(&d, step);
        let h: Vec<f32> = all.iter().map(|s| s.rise).collect();
        let mut seen = vec![false; n * n];
        let mut todo = vec![0usize];
        seen[0] = true;
        assert!(h[0] == 0.0);
        while let Some(k) = todo.pop() {
            let (i, j) = (k % n, k / n);
            for (di, dj) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                let (a, b) = (i as i64 + di, j as i64 + dj);
                if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                    continue;
                }
                let q = b as usize * n + a as usize;
                // A horse takes a slope of one in two, no more.
                if !seen[q] && (h[q] - h[k]).abs() <= 0.5 * step {
                    seen[q] = true;
                    todo.push(q);
                }
            }
        }
        let tops: Vec<usize> = (0..n * n)
            .filter(|k| all[*k].edge_m > 8.0 && h[*k] > 20.0)
            .collect();
        let reached = tops.iter().filter(|k| seen[**k]).count();
        assert!(tops.len() > 200, "only {} cells of high top", tops.len());
        assert!(
            reached * 2 > tops.len(),
            "only {reached} of {} high cells can be ridden onto",
            tops.len()
        );
    }

    #[test]
    #[ignore = "slow: bakes a district (about 0.5 s unoptimised)"]
    fn a_way_up_climbs_from_a_walls_foot_to_its_top_at_a_horses_grade() {
        let mut spec = suncoast();
        // Tops that stand behind walls all round: no toe on this ground.
        (spec.ways_up, spec.toe_m) = (6, [30.0, 40.0]);
        let d = laid_with(7, &spec);
        let ways = d.ways_up();
        assert!(!ways.is_empty(), "no way up was cut");
        for line in &ways {
            let (mut last, mut least) = (f32::NAN, f32::MAX);
            for w in line.windows(2) {
                for k in 0..4 {
                    let t = k as f32 / 4.0;
                    let p = [
                        w[0][0] + (w[1][0] - w[0][0]) * t,
                        w[0][1] + (w[1][1] - w[0][1]) * t,
                    ];
                    let rise = d.sample(p[0], p[1]).rise;
                    // Never steeper than the floor is cut (3 m between samples).
                    assert!(
                        !(rise - last > cuts::GRADE * 3.0 + 0.8),
                        "a step of {:.1} m at {p:?}",
                        rise - last
                    );
                    // Open to the sky all the way.
                    assert!(
                        d.rock(p[0], p[1]).is_none(),
                        "rock over the way up at {p:?}"
                    );
                    (last, least) = (rise, least.min(rise));
                }
            }
            let foot = line[0];
            assert!(
                d.sample(foot[0], foot[1]).rise < least + 4.0,
                "the way starts in the air at {foot:?}"
            );
            // It comes out on a top: the land as the blocks left it.
            let out = line.iter().rev().take(3).any(|p| {
                let col = d.column(p[0], p[1]).expect("a way lies in the district");
                let (cut, whole) = (d.sample(p[0], p[1]), d.uncut(&col, p[0], p[1]));
                cut.edge_m > 0.0 && cut.rise >= 6.0 && whole.rise - cut.rise < 0.5
            });
            assert!(out, "the way from {foot:?} ends short of a top");
        }
    }

    #[test]
    #[ignore = "slow: bakes a district (about 0.5 s unoptimised)"]
    fn rock_hangs_in_the_air_over_the_land_and_never_over_the_road() {
        let d = laid(7);
        let (mut hung, mut roofed) = (0, 0);
        for k in 0..280 * 280 {
            let (x, z) = (
                -700.0 + (k % 280) as f32 * 5.0,
                -700.0 + (k / 280) as f32 * 5.0,
            );
            let Some(rock) = d.rock(x, z) else {
                continue;
            };
            let land = d.sample(x, z).rise;
            for s in rock.spans() {
                // (What the land cuts into stands on it, however little is
                // left; free rock is cut to the lattice's levels, never to
                // a sliver. That none of it flakes on the far lattice is
                // the real map's test.)
                let stands = s[0] <= land + 0.6;
                assert!(
                    stands || s[1] - s[0] >= 1.4,
                    "a flake of rock at {x} {z}: {s:?}"
                );
                assert!(
                    s[0] >= land - 0.5,
                    "rock buried in the land at {x} {z}: {s:?} over {land}"
                );
                hung += 1;
                // Over a floor one can ride under it (a natural passage is
                // a walker's, and low at its sides: its own test).
                if land < 0.5 {
                    let natural = d.passage_kind_at(x, z, 6.0) == Some(PassageKind::Natural);
                    let least = if natural { 1.8 } else { 4.0 };
                    assert!(
                        s[0] >= least,
                        "a roof {:.1} m over the floor at {x} {z}",
                        s[0]
                    );
                    roofed += 1;
                }
            }
            assert!((z - ROAD_Z).abs() > 12.0, "rock over the road at {x} {z}");
            assert!(far([x, z], CAMP) > 45.0, "rock over the camp at {x} {z}");
        }
        assert!(
            hung > 100 && roofed > 10,
            "{hung} spans, {roofed} over a floor"
        );
    }

    #[test]
    #[ignore = "slow: bakes a district (about 0.5 s unoptimised)"]
    fn a_passage_runs_through_a_block_at_the_level_of_the_land() {
        let d = laid(7);
        let ways = d.ways();
        assert!(!ways.is_empty(), "no passage through any block");
        for way in ways {
            let (mut roofed, mut steps) = (0, 0);
            for (k, [x, z]) in way.line.iter().copied().enumerate() {
                let s = d.sample(x, z);
                assert!(
                    s.rise < 0.6,
                    "{:.1} m of rock in the way at {x} {z}",
                    s.rise
                );
                if let Some(rock) = d.rock(x, z) {
                    let low = rock.spans().iter().map(|s| s[0]).fold(f32::MAX, f32::min);
                    assert!(low >= way.high_m[k] - 0.5, "headroom {low:.1} m at {x} {z}");
                    roofed += 1;
                }
                steps += 1;
            }
            assert!(
                roofed * 3 > steps && roofed >= 6,
                "only {roofed} of {steps} steps of the passage are under rock"
            );
            assert_eq!(way.mouths.len(), 2, "a passage has a mouth at each end");
        }
    }

    #[test]
    #[ignore = "slow: bakes a district (about 0.5 s unoptimised)"]
    fn a_made_passage_is_one_straight_section_and_a_natural_one_never_the_same() {
        let mut spec = suncoast();
        spec.passages_made = 0;
        spec.roof_m = 10.;
        let d = laid_with(7, &spec);
        let natural = d.ways();
        assert!(!natural.is_empty());
        spec.passages = 0;
        let made = roads::surveyed(&laid_with(7, &spec));
        assert!(!made.is_empty());
        assert!(natural.iter().all(|w| w.kind == PassageKind::Natural));
        for w in &made {
            let (a, b) = (w.line[0], w.line[w.line.len() - 1]);
            for (k, p) in w.line.iter().enumerate() {
                let off = crate::world::seg_dist(*p, a, b).0;
                assert!(off < 0.05, "a made passage bends {off:.2} m off its line");
                assert_eq!(w.wide_m[k], w.wide_m[0]);
                assert_eq!(w.high_m[k], w.high_m[0]);
            }
            // A cart gets through.
            assert!(w.wide_m[0] >= 7.0 && w.high_m[0] >= 7.0);
            assert!(w.rooms.is_empty() && w.shafts.is_empty());
        }
        let mut rooms = 0;
        for w in &natural {
            let (a, b) = (w.line[0], w.line[w.line.len() - 1]);
            let (narrow, wide) = w
                .wide_m
                .iter()
                .fold((f32::MAX, 0.0f32), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
            assert!(
                wide > 1.8 * narrow,
                "a natural passage {narrow:.1} to {wide:.1} m wide"
            );
            // A walker gets through the tightest squeeze.
            assert!(narrow >= 3.0 && w.high_m.iter().all(|h| *h >= 3.0));
            let bend = w
                .line
                .iter()
                .map(|p| crate::world::seg_dist(*p, a, b).0)
                .fold(0.0, f32::max);
            assert!(bend > 4.0, "a natural passage as straight as a made one");
            for (neck, room, r) in &w.rooms {
                rooms += 1;
                assert!(*r >= 4.0);
                // A side room is a room in the rock: floor cut level, rock over it.
                assert!(
                    d.sample(room[0], room[1]).rise < 0.6,
                    "a side room full of rock"
                );
                assert!(d.on_passage(neck[0], neck[1], 0.0));
            }
        }
        assert!(rooms > 0, "no natural passage has a side room");
    }
}
