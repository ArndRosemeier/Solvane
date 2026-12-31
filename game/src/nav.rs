//! Where feet can go on an area: a grid of the ground blocked by the solid
//! pieces (field walls, ruins, the aqueduct's piers), with paths around
//! them. Mobs chase and walk home along it; the demo bot plans its walk
//! with it.
//!
//! Field maps are built from the same pieces `land::spawn_pieces` makes solid
//! (boxes, cylinders and low arches), so it agrees with what the player
//! bumps into there. Trees and rocks are not on it (the scattered ones
//! stream in with their tiles): they are Engine solids, and a body slides
//! round them step by step (`land::walk_body`).

pub(crate) mod caves;
pub(crate) mod streets;
pub use caves::{CaveStore, WayBetween};
use engine::prelude::Vec3;
use solvane_areas::data::PartShape;
use solvane_areas::{Area, Piece};
use solvane_base::flat::{self, Frame};
use solvane_rules::fight::UnitId;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};
use std::sync::Arc;

/// Grid cell, metres.
pub const CELL_M: f32 = 0.5;

/// The height of a cell without a deck: under all there is.
const NO_DECK: f32 = -1.0e4;

/// Field pieces or a prepared town's ground-level obstacles.
/// Mutate only via WalkMap's construction methods before publication.
#[derive(engine_shelf::Keep)]
pub struct WalkMap {
    min: [f32; 2],
    nx: usize,
    nz: usize,
    blocked: Arc<Vec<bool>>,
    /// Optional single-valued tread heights. Mutate only via with_surface.
    surface: Option<Arc<Vec<f32>>>,
    /// Short sorted overlay on immutable terrain. Mutate only via with_gates.
    gate_cells: Vec<usize>,
}

impl WalkMap {
    /// On the town worker, rasterize the very same boxes as combat sight.
    /// World::slide ignores tilted stairs, low steps and overhead beams too.
    pub(crate) fn town(
        boxes: &[engine::settlement::solids::SolidBox],
        floor: impl Fn(f32, f32) -> f32,
    ) -> Self {
        use engine::glam::Vec2;
        use engine::solids::Solid;
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = -lo;
        let mut walls = Vec::new();
        for b in boxes.iter().filter(|b| b.pitch_deg.abs() <= 1.) {
            let at = b.center.map(|v| v as f32);
            let wall = Solid::cuboid(at, b.half.map(|v| v as f32), b.yaw_deg as f32);
            if wall.stops_feet_at(floor(at[0], at[2])) {
                let (a, b) = wall.bounds_xz();
                lo = lo.min(a);
                hi = hi.max(b);
                walls.push(wall);
            }
        }
        if walls.is_empty() {
            return Self::open([0.; 4]);
        }
        // Room to go around the outermost fence.
        let mut grid = Self::open([
            lo.x.floor() - 8.,
            lo.y.floor() - 8.,
            hi.x.ceil() + 8.,
            hi.y.ceil() + 8.,
        ]);
        for wall in walls {
            grid.block_solid(&wall);
        }
        grid
    }

    /// Prepare a continuous walkable storey, including its stair connections.
    /// Guard both edges of abrupt drops so A* and path smoothing agree.
    pub(crate) fn with_surface(mut self, floor: impl Fn(f32, f32) -> f32) -> Self {
        let n = self.nx * self.nz;
        let mut heights = Vec::with_capacity(n);
        for k in 0..n {
            let (x, z) = self.centre(k % self.nx, k / self.nx);
            heights.push(floor(x, z));
        }
        let blocked = Arc::make_mut(&mut self.blocked);
        for k in 0..n {
            let mut join = |other: usize| {
                // A half-metre cell may span two or three treads.
                if (heights[k] - heights[other]).abs() > 0.65 {
                    blocked[k] = true;
                    blocked[other] = true;
                }
            };
            if k % self.nx != 0 {
                join(k - 1);
            }
            if k >= self.nx {
                join(k - self.nx);
            }
        }
        self.surface = Some(Arc::new(heights));
        self
    }

    /// A map of what is built over the water or a gorge: only the decks and stairs of `floor` can
    /// be walked, never off their edges, and round the level `solids` that stand on them.
    pub(crate) fn decks(
        rect: [f32; 4],
        solids: impl Iterator<Item = engine::solids::Solid>,
        floor: impl Fn(f32, f32) -> Option<f32>,
    ) -> Self {
        let mut m = Self::open(rect).with_surface(|x, z| floor(x, z).unwrap_or(NO_DECK));
        let blocked = Arc::make_mut(&mut m.blocked);
        for (b, h) in blocked.iter_mut().zip(m.surface.iter().flat_map(|h| h.iter())) {
            *b |= *h == NO_DECK;
        }
        for wall in solids {
            // What stops feet on a lower deck may carry a higher one: each cell asks for its own.
            m.raster(&wall, |m, i| {
                if wall.stops_feet_at(m.surface.as_ref().map_or(NO_DECK, |h| h[i])) {
                    Arc::make_mut(&mut m.blocked)[i] = true;
                }
            });
        }
        m
    }

    /// Is one with feet at height `y` here on a deck of this map? `None`: it has none.
    pub(crate) fn on_deck(&self, [x, y, z]: [f32; 3]) -> Option<bool> {
        let deck = || (y - self.floor_at(x, z, NO_DECK)).abs() <= 1.5;
        self.surface.as_ref().map(|_| self.inside(x, z) && deck())
    }

    pub(crate) fn floor_at(&self, x: f32, z: f32, base: f32) -> f32 {
        self.surface.as_ref().map_or(base, |h| {
            let (i, j) = self.cell(x, z);
            h[j * self.nx + i]
        })
    }

    /// The same round walker and solid as World::slide, plus room for
    /// small deviations between cell centres.
    pub(crate) fn block_solid(&mut self, wall: &engine::solids::Solid) {
        self.raster(wall, |m, i| Arc::make_mut(&mut m.blocked)[i] = true);
    }

    /// The large static grid stays shared. Re-rasterize only the closed leaves.
    pub(crate) fn with_gates(&self, gates: impl Iterator<Item = engine::solids::Solid>) -> Self {
        let mut m = Self {
            min: self.min,
            nx: self.nx,
            nz: self.nz,
            blocked: self.blocked.clone(),
            surface: self.surface.clone(),
            gate_cells: vec![],
        };
        for gate in gates {
            m.raster(&gate, |m, i| m.gate_cells.push(i));
        }
        m.gate_cells.sort_unstable();
        m
    }

    fn occupied(&self, i: usize) -> bool {
        self.blocked[i] || self.gate_cells.binary_search(&i).is_ok()
    }

    fn raster(&mut self, wall: &engine::solids::Solid, mark: impl Fn(&mut Self, usize)) {
        use engine::glam::Vec2;
        let r = crate::land::BODY_RADIUS_M + 0.1;
        let (a, b) = wall.bounds_xz();
        let (i0, j0) = self.cell(a.x - r, a.y - r);
        let (i1, j1) = self.cell(b.x + r, b.y + r);
        for j in j0..=j1 {
            for i in i0..=i1 {
                if wall.push_out(Vec2::from(self.centre(i, j)), r).is_some() {
                    mark(self, j * self.nx + i);
                }
            }
        }
    }

    /// The walk map of `area` within `[x0, z0, x1, z1]`, pieces grown by
    /// `radius_m` (the walker's half width).
    pub fn from_area(area: &Area, rect: [f32; 4], radius_m: f32) -> Self {
        let nx = ((rect[2] - rect[0]) / CELL_M).ceil().max(1.0) as usize;
        let nz = ((rect[3] - rect[1]) / CELL_M).ceil().max(1.0) as usize;
        let mut m = WalkMap {
            min: [rect[0], rect[1]],
            nx,
            nz,
            blocked: Arc::new(vec![false; nx * nz]),
            surface: None,
            gate_cells: vec![],
        };
        for p in area.all_pieces() {
            let Some(def) = area.parts.parts.get(&p.part) else {
                continue;
            };
            if matches!(def.shape, PartShape::Tree | PartShape::Rock) {
                continue;
            }
            // Arches high on piers leave the ground under them free.
            if def.shape == PartShape::Arch && p.pos[1] > area.height(p.pos[0], p.pos[2]) + 1.8 {
                continue;
            }
            m.block_piece(p, def.size, radius_m);
        }
        m
    }

    /// The land round `centre` (x, z) as Engine's solids stand on it there:
    /// trunks, rocks, hedgerows, field walls, everything a body bumps into
    /// out on the land that the field map does not hold. `floor`: the
    /// ground under (x, z); what is stepped over or walked under is left open.
    pub fn land(
        solids: &[engine::solids::Solid],
        centre: [f32; 2],
        half_m: f32,
        floor: impl Fn(f32, f32) -> f32,
    ) -> Self {
        let [x, z] = centre;
        let mut m = Self::open([x - half_m, z - half_m, x + half_m, z + half_m]);
        for s in solids {
            let (a, b) = s.bounds_xz();
            let mid = (a + b) * 0.5;
            if s.stops_feet_at(floor(mid.x, mid.y)) {
                m.block_solid(s);
            }
        }
        m
    }

    /// Is (x, z) on the map, `margin` metres in from its edge or more?
    pub(crate) fn covers(&self, x: f32, z: f32, margin: f32) -> bool {
        x >= self.min[0] + margin
            && z >= self.min[1] + margin
            && x < self.min[0] + self.nx as f32 * CELL_M - margin
            && z < self.min[1] + self.nz as f32 * CELL_M - margin
    }

    /// An open map (tests).
    pub fn open(rect: [f32; 4]) -> Self {
        let nx = ((rect[2] - rect[0]) / CELL_M).ceil().max(1.0) as usize;
        let nz = ((rect[3] - rect[1]) / CELL_M).ceil().max(1.0) as usize;
        WalkMap {
            min: [rect[0], rect[1]],
            nx,
            nz,
            blocked: Arc::new(vec![false; nx * nz]),
            surface: None,
            gate_cells: vec![],
        }
    }

    /// Blocks a box of `half` (x, z) extents at `at`, turned by Engine `yaw_deg`.
    pub fn block_box(&mut self, at: [f32; 2], half: [f32; 2], yaw_deg: f32) {
        let frame = Frame::new(at, yaw_deg);
        let r = half[0].hypot(half[1]);
        let (i0, j0) = self.cell(at[0] - r, at[1] - r);
        let (i1, j1) = self.cell(at[0] + r, at[1] + r);
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (x, z) = self.centre(i, j);
                let [lx, lz] = frame.to_own([x, z]);
                if lx.abs() <= half[0] && lz.abs() <= half[1] {
                    Arc::make_mut(&mut self.blocked)[j * self.nx + i] = true;
                }
            }
        }
    }

    fn block_piece(&mut self, p: &Piece, size: [f32; 3], grow: f32) {
        let s = [
            size[0] * p.scale[0],
            size[1] * p.scale[1],
            size[2] * p.scale[2],
        ];
        // A piece lying on its side shows its height along x.
        let (w, d) = if p.roll_deg.abs() > 45.0 {
            (s[1], s[2])
        } else {
            (s[0], s[2])
        };
        self.block_box(
            [p.pos[0], p.pos[2]],
            [w * 0.5 + grow, d * 0.5 + grow],
            p.yaw_deg,
        );
    }

    fn cell(&self, x: f32, z: f32) -> (usize, usize) {
        let i = ((x - self.min[0]) / CELL_M)
            .floor()
            .clamp(0.0, (self.nx - 1) as f32) as usize;
        let j = ((z - self.min[1]) / CELL_M)
            .floor()
            .clamp(0.0, (self.nz - 1) as f32) as usize;
        (i, j)
    }

    fn centre(&self, i: usize, j: usize) -> (f32, f32) {
        (
            self.min[0] + (i as f32 + 0.5) * CELL_M,
            self.min[1] + (j as f32 + 0.5) * CELL_M,
        )
    }

    pub(crate) fn inside(&self, x: f32, z: f32) -> bool {
        x >= self.min[0]
            && z >= self.min[1]
            && x < self.min[0] + self.nx as f32 * CELL_M
            && z < self.min[1] + self.nz as f32 * CELL_M
    }

    /// Opens the cell at (x, z): a place made to be stood on (a camp's
    /// spot beside a post) stays reachable whatever was blocked round it.
    pub fn open_at(&mut self, x: f32, z: f32) {
        if self.inside(x, z) {
            let (i, j) = self.cell(x, z);
            Arc::make_mut(&mut self.blocked)[j * self.nx + i] = false;
        }
    }

    /// Is the ground at (x, z) blocked? Outside the map is open.
    pub fn blocked(&self, x: f32, z: f32) -> bool {
        if !self.inside(x, z) {
            return false;
        }
        let (i, j) = self.cell(x, z);
        self.occupied(j * self.nx + i)
    }

    /// Can one walk straight from `a` to `b`?
    pub fn clear(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        let d = flat::dist(b, a);
        let n = (d / (CELL_M * 0.5)).ceil() as usize;
        (1..=n).all(|k| {
            let t = k as f32 / n as f32;
            !self.blocked(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
        })
    }

    /// The nearest open cell centre to (x, z), within 4 m.
    fn open_near(&self, x: f32, z: f32) -> Option<(usize, usize)> {
        let (ci, cj) = self.cell(x, z);
        let r = (4.0 / CELL_M) as i64;
        let mut best = None;
        for dj in -r..=r {
            for di in -r..=r {
                let (i, j) = (ci as i64 + di, cj as i64 + dj);
                if i < 0 || j < 0 || i >= self.nx as i64 || j >= self.nz as i64 {
                    continue;
                }
                let (i, j) = (i as usize, j as usize);
                if self.occupied(j * self.nx + i) {
                    continue;
                }
                let d = di * di + dj * dj;
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, (i, j)));
                }
            }
        }
        best.map(|(_, c)| c)
    }

    /// A walk from `from` to `to` around blocked ground: corner points
    /// after `from`, ending at `to`. Straight when nothing is in the way;
    /// `None` when there is no way within `max_cells` searched.
    pub fn path(&self, from: [f32; 2], to: [f32; 2], max_cells: usize) -> Option<Vec<[f32; 2]>> {
        if self.clear(from, to) {
            return Some(vec![to]);
        }
        let mut search = self.begin(from, to)?;
        self.advance(&mut search, max_cells)
    }

    fn begin(&self, from: [f32; 2], to: [f32; 2]) -> Option<Search> {
        let start = self.open_near(from[0], from[1])?;
        let goal = self.open_near(to[0], to[1])?;
        let k = start.1 * self.nx + start.0;
        Some(Search {
            from,
            to,
            goal,
            cost: HashMap::from([(k, 0)]),
            came: HashMap::new(),
            open: BinaryHeap::from([Reverse((0, k))]),
            seen: 0,
        })
    }

    /// Keep a frontier across frames. No result with a non-empty frontier
    /// means we are still searching, never permission to walk into a wall.
    fn advance(&self, search: &mut Search, budget: usize) -> Option<Vec<[f32; 2]>> {
        let Search {
            from,
            to,
            goal,
            cost,
            came,
            open,
            seen,
        } = search;
        let (from, to, goal) = (*from, *to, *goal);
        let idx = |(i, j): (usize, usize)| j * self.nx + i;
        let h = |(i, j): (usize, usize)| {
            let (dx, dz) = (
                (i as f32 - goal.0 as f32).abs(),
                (j as f32 - goal.1 as f32).abs(),
            );
            (dx.max(dz) + (std::f32::consts::SQRT_2 - 1.0) * dx.min(dz)) * 10.0
        };
        for _ in 0..budget {
            let Reverse((_, c)) = open.pop()?;
            if c == idx(goal) {
                return Some(self.corners(from, to, c, came));
            }
            *seen += 1;
            let (i, j) = (c % self.nx, c / self.nx);
            let g = cost[&c];
            for (di, dj, step) in [
                (1, 0, 10),
                (-1, 0, 10),
                (0, 1, 10),
                (0, -1, 10),
                (1, 1, 14),
                (1, -1, 14),
                (-1, 1, 14),
                (-1, -1, 14),
            ] {
                let (ni, nj) = (i as i64 + di, j as i64 + dj);
                if ni < 0 || nj < 0 || ni >= self.nx as i64 || nj >= self.nz as i64 {
                    continue;
                }
                let n = (ni as usize, nj as usize);
                let k = idx(n);
                if self.occupied(k) {
                    continue;
                }
                // No cutting corners between two blocked cells.
                if di != 0
                    && dj != 0
                    && (self.occupied(j * self.nx + ni as usize)
                        || self.occupied(nj as usize * self.nx + i))
                {
                    continue;
                }
                let ng = g + step;
                if cost.get(&k).is_none_or(|&old| ng < old) {
                    cost.insert(k, ng);
                    came.insert(k, c);
                    open.push(Reverse((ng + h(n) as u32, k)));
                }
            }
        }
        None
    }

    fn corners(
        &self,
        from: [f32; 2],
        to: [f32; 2],
        last: usize,
        came: &HashMap<usize, usize>,
    ) -> Vec<[f32; 2]> {
        let mut cells = vec![last];
        while let Some(&p) = came.get(cells.last().unwrap()) {
            cells.push(p);
        }
        cells.reverse();
        let mut pts: Vec<[f32; 2]> = cells
            .iter()
            .map(|&c| {
                let (x, z) = self.centre(c % self.nx, c / self.nx);
                [x, z]
            })
            .collect();
        // A target against a wall can be in a padded cell. Keep the
        // reachable endpoint instead of putting the last leg into masonry.
        if self.inside(to[0], to[1]) && !self.blocked(to[0], to[1]) {
            *pts.last_mut().unwrap() = to;
        }
        // Pull the string: keep only the corners.
        let mut out = vec![];
        let mut at = from;
        let mut k = 0;
        while k < pts.len() {
            let mut far = k;
            while far + 1 < pts.len() && self.clear(at, pts[far + 1]) {
                far += 1;
            }
            out.push(pts[far]);
            at = pts[far];
            k = far + 1;
        }
        out
    }
}

// Mutate only via WalkMap::advance.
struct Search {
    from: [f32; 2],
    to: [f32; 2],
    goal: (usize, usize),
    cost: HashMap<usize, u32>,
    came: HashMap<usize, usize>,
    open: BinaryHeap<Reverse<(u32, usize)>>,
    seen: usize,
}

// Mutate only via Routes::steer. A finished search with no corners means
// hold position until the goal changes, even between two fight ticks.
struct Detour {
    map: Arc<WalkMap>,
    goal: [f32; 2],
    search: Option<Search>,
    corners: VecDeque<[f32; 2]>,
    exhausted: bool,
}

/// What shuts a body in ([`Routes::shut_in`]).
#[derive(Clone, Copy)]
pub(crate) struct Shut {
    /// Hedges, trees and walls of the open land, not a building or a town.
    pub outdoors: bool,
    /// One floor, without the drops of stairs and galleries.
    pub level: bool,
}

/// Host-only steering. Keep path searches out of the per-frame mob snapshots.
/// Mutate only via Routes::steer and Routes::clear.
#[derive(Default)]
pub(crate) struct Routes {
    field: Option<Arc<WalkMap>>,
    built: Vec<(f32, Arc<WalkMap>)>,
    towns: Option<Arc<crate::towns::MapTowns>>,
    /// Maps of the land's solids round bodies that bumped into them (the
    /// newest last), with the host time each was made.
    land: Vec<(f32, Arc<WalkMap>)>,
    detours: BTreeMap<UnitId, Detour>,
    journeys: BTreeMap<UnitId, streets::Journey>,
    /// Carved places, over all their rooms and storeys.
    pub(crate) caves: caves::Caves,
}

const REPLAN_M: f32 = 1.5;

/// Half the side of a land map made round a held body (m): a field and the
/// fields beside it, so the way round a hedgerow to its gate is on it.
pub const LAND_MAP_HALF_M: f32 = 64.0;
/// A body this near a land map's edge, or nearer, gets a new one (m).
const LAND_MAP_MARGIN_M: f32 = 20.0;
/// After this long a land map is made again where a body is held (s):
/// tiles stream in with their trees and hedges.
const LAND_MAP_FRESH_S: f32 = 8.0;
/// Land maps kept at once (the oldest goes).
const LAND_MAPS: usize = 6;

impl Routes {
    pub(crate) fn new(field: Arc<WalkMap>, towns: Option<Arc<crate::towns::MapTowns>>) -> Self {
        Self {
            field: Some(field),
            towns,
            ..Self::default()
        }
    }

    /// Another field and other towns. The caves stay.
    pub(crate) fn above(self, field: Arc<WalkMap>, towns: Option<Arc<crate::towns::MapTowns>>) -> Self {
        Self { caves: self.caves, ..Self::new(field, towns) }
    }

    pub(crate) fn set_built(&mut self, maps: Vec<(f32, Arc<WalkMap>)>) {
        self.detours
            .retain(|_, r| !self.built.iter().any(|(_, m)| Arc::ptr_eq(m, &r.map)));
        self.built = maps;
    }

    pub(crate) fn clear(&mut self, unit: UnitId) {
        self.journeys.remove(&unit);
        self.detours.remove(&unit);
        self.caves.clear(unit);
    }

    /// Does a body held at `feet` (out on the land) want a land map made
    /// round it at host time `now`: none covers it well, or the one that
    /// does is stale?
    pub(crate) fn needs_land(&self, feet: [f32; 3], now: f32) -> bool {
        let (x, z) = (feet[0], feet[2]);
        self.interior(feet, false).is_none()
            && !self
                .land
                .iter()
                .any(|(made, m)| now - made < LAND_MAP_FRESH_S && m.covers(x, z, LAND_MAP_MARGIN_M))
    }

    pub(crate) fn add_land(&mut self, map: Arc<WalkMap>, now: f32) {
        self.land.push((now, map));
        if self.land.len() > LAND_MAPS {
            let old = self.land.remove(0).1;
            self.detours.retain(|_, r| !Arc::ptr_eq(&r.map, &old));
        }
    }

    pub(crate) fn active(&self, unit: UnitId) -> bool {
        self.detours.contains_key(&unit) || self.journeys.contains_key(&unit) || self.caves.active(unit)
    }

    /// Searching across frames is normal. Only give up on the same goal
    /// after exhausting the search, never while a corner remains to walk.
    pub(crate) fn stranded(&self, unit: UnitId, target: [f32; 3]) -> bool {
        self.caves.stranded(unit, target)
            || (self.detours.get(&unit)).is_some_and(|r| r.exhausted && flat::dist(r.goal, target) <= REPLAN_M)
    }

    /// The body of `unit` stands still because its map knows no way (or none
    /// nearer than where it stands), and what sort of map that is.
    pub(crate) fn shut_in(&self, unit: UnitId) -> Option<Shut> {
        if self.caves.shut_in(unit) {
            return Some(Shut { outdoors: false, level: false });
        }
        let r = self.detours.get(&unit).filter(|r| r.search.is_none() && r.corners.is_empty())?;
        let outdoors = self.land.iter().map(|(_, m)| m).chain(&self.field).any(|m| Arc::ptr_eq(m, &r.map));
        Some(Shut { outdoors, level: r.map.surface.is_none() })
    }

    /// Share the nearest built floor and its live gate overlay with the minimap.
    pub(crate) fn interior(&self, feet: [f32; 3], carved: bool) -> Option<&Arc<WalkMap>> {
        let at = [feet[0], feet[2]];
        self.built
            .iter()
            .filter(|(_, m)| m.inside(at[0], at[1]))
            .map(|(base, m)| ((feet[1] - m.floor_at(at[0], at[1], *base)).abs(), m))
            .filter(|(gap, _)| *gap <= 1.5)
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, m)| m)
            .or_else(|| {
                self.towns
                    .as_ref()
                    .filter(|_| !carved)
                    .and_then(|t| t.walk_at(feet))
            })
    }

    fn map_for(&self, feet: [f32; 3], underground: bool) -> Option<&Arc<WalkMap>> {
        self.interior(feet, underground)
            .or_else(|| {
                // The newest land map under it (never under the ground).
                self.land
                    .iter()
                    .rev()
                    .filter(|_| !underground)
                    .map(|(_, m)| m)
                    .find(|m| m.covers(feet[0], feet[2], 0.0))
            })
            .or(self.field.as_ref())
    }

    pub(crate) fn raised_town(&self, feet: [f32; 3]) -> Option<&str> {
        Some(self.towns.as_ref()?.district_at(feet)?.district_name())
    }

    pub(crate) fn clear_offset(&self, feet: [f32; 3], target: [f32; 3]) -> bool {
        // Fall into single file where the party's lateral offset could
        // put a follower over a rail or on the floor beneath the leader.
        if self.raised_town(feet).is_some() {
            return false;
        }
        self.map_for(feet, false)
            .is_none_or(|m| m.clear([feet[0], feet[2]], [target[0], target[2]]))
    }

    pub(crate) fn steer(
        &mut self,
        unit: UnitId,
        feet: [f32; 3],
        want: [f32; 3],
        goal: [f32; 3],
        underground: bool,
    ) -> [f32; 3] {
        if let Some(next) = self.caves.steer(unit, feet, want, goal) {
            self.journeys.remove(&unit);
            self.detours.remove(&unit);
            return next;
        }
        let (mut want, mut goal) = match self.caves.way_in(unit, feet, goal) {
            Some(mouth) => (mouth, mouth),
            None => (want, goal),
        };
        if let Some(towns) = self.towns.as_ref().filter(|_| !underground) {
            let (streets, destination) = towns.street_route(feet, goal);
            if let Some(net) = streets {
                self.detours.remove(&unit);
                let next = streets::Journey::steer(&mut self.journeys, unit, net,
                    Vec3::from_array(feet), Vec3::from_array(destination));
                return if next.to_array() == goal { want } else { next.to_array() };
            }
            if destination != goal {
                want = destination;
                goal = destination;
            }
        }
        self.journeys.remove(&unit);
        let at = [feet[0], feet[2]];
        let step = [want[0], want[2]];
        let goal = [goal[0], goal[2]];
        if at == step && !self.active(unit) {
            return want;
        }
        let map = self.map_for(feet, underground);
        // A fight gives us only one tick of lead. Once detouring, keep
        // following corners between ticks until the whole way is clear.
        let test = if self.active(unit) { goal } else { step };
        let Some(map) = map.filter(|m| !m.clear(at, test)).cloned() else {
            self.detours.remove(&unit);
            return want;
        };
        let d = |a: [f32; 2], b: [f32; 2]| flat::dist(a, b);
        if self.detours.get(&unit).is_some_and(|r| {
            !Arc::ptr_eq(&map, &r.map) || (r.search.is_none() && d(goal, r.goal) > REPLAN_M)
        }) {
            self.detours.remove(&unit);
        }
        let route = self.detours.entry(unit).or_insert_with(|| Detour {
            map: map.clone(),
            goal,
            search: map.begin(at, goal),
            corners: VecDeque::new(),
            exhausted: false,
        });
        // No free cell near the body or near where it wants to go: no way either.
        route.exhausted |= route.search.is_none() && route.corners.is_empty();
        if let Some(mut search) = route.search.take() {
            // The body waits while searching. Moving the destination changes
            // priorities, but not the paths already reached from that body.
            // Restarting every 1.5 m lets a runner keep a sealed room in combat.
            if d(goal, route.goal) > REPLAN_M {
                if let Some(cell) = map.open_near(goal[0], goal[1]) {
                    search.goal = cell;
                    search.to = goal;
                    route.goal = goal;
                    // The new goal might have been popped from the heap.
                    let k = cell.1 * map.nx + cell.0;
                    if search.cost.contains_key(&k) {
                        route.corners = map.corners(search.from, goal, k, &search.came).into();
                    }
                }
            }
            if route.corners.is_empty() {
                if let Some(path) = map.advance(&mut search, 128) {
                    route.corners = path.into();
                } else if search.open.is_empty() {
                    route.exhausted = true;
                } else if search.seen < 40_000 {
                    route.search = Some(search);
                } else {
                    route.exhausted = true;
                }
            }
        }
        while route.corners.front().is_some_and(|&p| d(at, p) < 0.1) {
            route.corners.pop_front();
        }
        route
            .corners
            .front()
            .map_or(feet, |p| [p[0], want[1], p[1]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_walk_respects_open_gates_overhead_boxes_and_footprint() {
        use engine::settlement::solids::SolidBox;
        let panel = |x, y, half| SolidBox {
            center: [x, y, 0.],
            half,
            yaw_deg: 0.,
            pitch_deg: 0.,
        };
        let map = WalkMap::town(
            &[
                panel(-5., 1., [4., 1., 0.1]),
                panel(5., 1., [4., 1., 0.1]),
                panel(0., 3., [1., 0.5, 0.1]),
                panel(0., 0., [1., 0.05, 1.]),
            ],
            |_, _| 0.,
        );
        assert!(map.clear([0., -2.], [0., 2.]));
        assert!(
            !map.clear([0.75, -2.], [0.75, 2.]),
            "a shoulder hits the jamb"
        );
        let path = map.path([2., -2.], [2., 2.], 500).unwrap();
        assert!(path.iter().any(|p| p[0].abs() < 0.5));
        let short = map.path([3., -2.], [3., 0.], 500).unwrap();
        let end = short.last().unwrap();
        assert!(!map.blocked(end[0], end[1]), "no last step into masonry");
    }

    #[test]
    fn guard_walk_holds_for_unreachable_targets_and_resumes_when_the_way_opens() {
        let mut grid = WalkMap::open([-10., -10., 10., 10.]);
        grid.block_box([0., 0.], [10., 1.], 0.);
        let mut routes = Routes::new(Arc::new(grid), None);
        let at = [0., 0., -1.1];
        let step = [0., 0., -0.9];
        let foe = [0., 0., 3.];
        assert_eq!(routes.steer(1, at, step, foe, false), at);
        assert!(routes.detours[&1].search.is_some(), "search spans frames");
        assert!(!routes.stranded(1, foe));
        for _ in 0..40 {
            assert_eq!(routes.steer(1, at, at, foe, false), at);
        }
        assert!(
            routes.detours[&1].search.is_none(),
            "failed route stays cached"
        );
        assert!(routes.stranded(1, foe));
        let free = [0., 0., -4.];
        assert!(!routes.stranded(1, free));
        assert_eq!(routes.steer(1, at, free, free, false), free);
        assert!(!routes.active(1));
        let host = concat!(include_str!("host.rs"), include_str!("host_snag.rs"));
        assert!(host.contains("self.routes.steer("));
        assert!(!host.contains("map.path("));
        // The real host must receive town routes. The terrain grid can be
        // constructed inline or in a local binding.
        let main: String = concat!(include_str!("main.rs"), include_str!("play_loop.rs")).split_whitespace().collect();
        let (_, call) = main
            .split_once("host.set_walk_map(")
            .expect("install routes");
        let (args, _) = call.split_once(';').expect("walk map statement");
        assert!(args.contains(",Some(map_towns.clone())"));
        // The central town and remote outposts prepare separate grids. The
        // intervening field must stay on the land map. See the coverage test
        // in towns/landmarks.rs for the actual grid boundaries.
        let towns = include_str!("towns.rs").split("#[cfg(test)]\nmod tests").next().unwrap();
        assert!(towns.contains(".prepare_cover(solids, floor)"));
        assert!(!towns.contains("WalkMap::town("));
        let landmarks = include_str!("towns/landmarks.rs");
        assert!(landmarks.contains("WalkMap::town(&solids,"));
        assert!(landmarks.contains("WalkMap::town(&solids[start..],"));
    }

    /// Two Redjaw scouts pressed against a hedgerow (Arnd, 2026-12-15).
    /// Once a body is held out on the land, the land's solids become a map
    /// and the body walks round the hedge, through its gate, to the far side.
    #[test]
    fn a_body_held_by_a_hedgerow_routes_through_its_gate() {
        use engine::solids::Solid;
        // Ten 4 m sections along x at z = 0, a 4 m gap at x 8..12.
        let hedge: Vec<Solid> = (-10..10)
            .filter(|i| *i != 2)
            .map(|i| Solid::cuboid([i as f32 * 4. + 2., 0.9, 0.], [2., 0.9, 0.6], 0.))
            .collect();
        let mut routes = Routes::new(Arc::new(WalkMap::open([0.; 4])), None);
        let (mut at, goal) = ([0., 0., -5.], [0., 0., 6.]);
        // Blind: straight on into the hedge.
        assert_eq!(routes.steer(1, at, goal, goal, false), goal);
        assert!(routes.needs_land(at, 0.));
        let map = WalkMap::land(&hedge, [at[0], at[2]], LAND_MAP_HALF_M, |_, _| 0.);
        routes.add_land(Arc::new(map), 0.);
        assert!(!routes.needs_land(at, 1.), "fresh and covering");
        assert!(routes.needs_land(at, LAND_MAP_FRESH_S + 1.), "stale");
        let r = crate::land::BODY_RADIUS_M;
        for _ in 0..2000 {
            let to = routes.steer(1, at, goal, goal, false);
            let (dx, dz) = (to[0] - at[0], to[2] - at[2]);
            let d = dx.hypot(dz);
            if d > 0.1 {
                at = [at[0] + dx / d * 0.1, 0., at[2] + dz / d * 0.1];
            } else {
                at = to;
            }
            let c = engine::glam::Vec2::new(at[0], at[2]);
            assert!(
                hedge.iter().all(|h| h.push_out(c, r).is_none()),
                "walked into the hedge at {at:?}"
            );
            if flat::dist(at, goal) < 0.2 {
                break;
            }
        }
        assert!(at[2] > 5.5, "never got through the gate: at {at:?}");
    }

    #[test]
    fn running_past_a_sealed_room_cannot_restart_a_search_forever() {
        let mut grid = WalkMap::open([-20., -20., 20., 20.]);
        grid.block_box([0., 0.], [20., 1.], 0.);
        let mut routes = Routes::new(Arc::new(grid), None);
        let at = [0., 0., -3.];
        let mut exhausted = false;
        for frame in 0..100 {
            let runner = [-10. + frame as f32 * 0.2, 0., 4.];
            assert_eq!(routes.steer(1, at, runner, runner, false), at);
            if routes.stranded(1, runner) {
                exhausted = true;
                break;
            }
        }
        assert!(exhausted);
        let back = [0., 0., -6.];
        assert_eq!(routes.steer(1, at, back, back, false), back);
        assert!(!routes.active(1));
    }

    #[test]
    fn stepped_paths_use_the_stairs_and_keep_their_heights_after_a_gate_update() {
        let m = WalkMap::open([-8., -8., 8., 8.]).with_surface(|x, z| {
            if x.abs() >= 4. {
                (z + 2.).clamp(0., 4.)
            } else if z > 0. {
                4.
            } else {
                0.
            }
        });
        let m = m.with_gates(std::iter::empty());
        assert_eq!(m.floor_at(0., 4., 0.), 4.);
        assert!(!m.clear([0., -5.], [0., 5.]));
        let p = m.path([0., -5.], [0., 5.], 4000).expect("stair detour");
        assert!(p.iter().any(|q| q[0].abs() >= 4.));
        let mut routes = Routes::default();
        routes.set_built(vec![(0., Arc::new(m))]);
        let goal = [0., 0., -5.];
        assert_ne!(routes.steer(0, [0., 4., 5.], goal, goal, false), goal);
    }

    #[test]
    fn a_walk_goes_around_a_wall() {
        let mut m = WalkMap::open([-20.0, -20.0, 20.0, 20.0]);
        // A wall 20 m long across x = 0, from z = -10 to 10.
        m.block_box([0.0, 0.0], [0.5, 10.0], 0.0);
        assert!(!m.clear([-5.0, 0.0], [5.0, 0.0]));
        let p = m
            .path([-5.0, 0.0], [5.0, 0.0], 50_000)
            .expect("a way round");
        assert_eq!(*p.last().unwrap(), [5.0, 0.0]);
        let mut at = [-5.0, 0.0];
        for q in &p {
            assert!(m.clear(at, *q), "each leg is clear: {at:?} -> {q:?}");
            at = *q;
        }
        assert!(
            p.iter().any(|q| q[1].abs() > 9.9),
            "it goes past an end of the wall: {p:?}"
        );
        // A turned wall blocks along its own length.
        let mut t = WalkMap::open([-20.0, -20.0, 20.0, 20.0]);
        t.block_box([0.0, 0.0], [10.0, 0.5], 90.0);
        assert!(t.blocked(0.0, 8.0) && !t.blocked(8.0, 0.0));
    }

    #[test]
    #[ignore = "slow: 107 ms here, over the 100 ms fast-test limit"]
    fn the_suncoast_walls_block_and_leave_the_road_open() {
        let area = Area::load(&crate::land::areas_dir(), "suncoast_patch").unwrap();
        let m = WalkMap::from_area(&area, [-260.0, -80.0, -60.0, 120.0], 0.4);
        let n = m.blocked.iter().filter(|b| **b).count();
        assert!(n > 100, "walls block some ground: {n} cells");
        let start = area.map.start.as_ref().unwrap().at;
        assert!(!m.blocked(start[0], start[1]), "the start is open");
        let p = m.path(start, [-158.0, 6.0], 200_000);
        assert!(p.is_some(), "the lookout can be reached from the start");
    }
}
