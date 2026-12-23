//! Free ground in the planned town: where a giant's foot can stand with no
//! house, door, street, market stall, wall or water under it. The old city's
//! pieces are fitted to the plan each time the town is built, so a plan that
//! shifts with the planner moves them and never buries a house.

use engine::prelude::*;
use engine::settlement::building::WALL_FLIGHT_OUT;
use engine::settlement::dress::yard_fence_spans;
use engine::settlement::geom2::point_in_poly;
use engine::settlement::town::{dist_to_line, TownBuilding, TownPlan};
use solvane_areas::continent::Continent;

// The margins below are the least the raster keeps; its own caution (cells
// of half a metre, stepped distances) adds up to a metre on top.
/// Clear ground kept between a foot and a house wall, m: next to none, the
/// town built right up against the old stone.
const HOUSE_GAP: f32 = 0.1;
/// Clear ground kept before a door, m.
const DOOR_GAP: f32 = 3.0;
/// Round the strip that door steps along a house front take.
const STAIR_GAP: f32 = 0.8;
/// Clear ground kept beside a yard's fence or hedge, m.
const FENCE_GAP: f32 = 0.7;
/// Clear verge kept beside a street's paving, m.
const VERGE: f32 = 0.6;
/// Clear ground kept round a well, stall or other fixture, m.
const FIXTURE_GAP: f32 = 1.0;
/// Clear ground kept at the wall's foot, m.
const WALL_GAP: f32 = 1.4;
/// Clear ground kept round the market and the quay, m.
const SQUARE_GAP: f32 = 0.5;

/// A raster cell, m.
const CELL: f32 = 0.5;
/// Stepping from cell to cell overstates a slanted distance by up to this.
const CHAMFER: f32 = 1.0824;

/// How far the nearest taken ground is from each cell of a square of land.
/// Mutate only via the `block_*` calls, then `measure` once.
struct Raster {
    origin: Vec2,
    n: usize,
    clear: Vec<f32>,
}

fn to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0., 1.);
    (p - a - ab * t).length()
}

impl Raster {
    fn new(centre: Vec2, half: f32) -> Self {
        let n = (half * 2. / CELL).ceil() as usize;
        Self {
            origin: centre - Vec2::splat(half),
            n,
            clear: vec![f32::MAX; n * n],
        }
    }

    /// Takes every cell between `lo` and `hi` whose middle `taken` accepts.
    fn block_where(&mut self, lo: Vec2, hi: Vec2, taken: impl Fn(Vec2) -> bool) {
        let cell = |v: f32| ((v / CELL).floor().max(0.) as usize).min(self.n);
        let (lo, hi) = (lo - self.origin, hi - self.origin);
        for i in cell(lo.y)..cell(hi.y + CELL) {
            for j in cell(lo.x)..cell(hi.x + CELL) {
                let p = self.origin + (Vec2::new(j as f32, i as f32) + 0.5) * CELL;
                if taken(p) {
                    self.clear[i * self.n + j] = 0.;
                }
            }
        }
    }

    fn block_disc(&mut self, at: Vec2, r: f32) {
        self.block_where(at - r, at + r, |p| (p - at).length() < r);
    }

    /// A line of points (x, z, ...) taken `r` to each side.
    fn block_line(&mut self, line: &[f64], r: f32) {
        let at = |i: usize| Vec2::new(line[i] as f32, line[i + 1] as f32);
        for i in (0..line.len().saturating_sub(3)).step_by(2) {
            let (a, b) = (at(i), at(i + 2));
            self.block_where(a.min(b) - r, a.max(b) + r, |p| to_segment(p, a, b) < r);
        }
    }

    /// A closed shape (x, z, ...) taken with `gap` round it.
    fn block_shape(&mut self, shape: &[f64], gap: f32) {
        let Some(first) = shape.get(..2) else {
            return;
        };
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
        for p in shape.chunks_exact(2) {
            let p = Vec2::new(p[0] as f32, p[1] as f32);
            (lo, hi) = (lo.min(p), hi.max(p));
        }
        self.block_where(lo, hi, |p| point_in_poly(shape, p.x as f64, p.y as f64));
        let mut ring = shape.to_vec();
        ring.extend_from_slice(first);
        self.block_line(&ring, gap);
    }

    /// Turns taken cells into each cell's distance to the nearest of them:
    /// two sweeps, each cell one step further than its nearest neighbour.
    fn measure(&mut self) {
        let n = self.n;
        let diagonal = std::f32::consts::SQRT_2;
        let relax = |clear: &mut [f32], i: usize, j: usize, di: isize, dj: isize, step: f32| {
            let (a, b) = (i as isize + di, j as isize + dj);
            if a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n {
                let d = clear[a as usize * n + b as usize] + step;
                if d < clear[i * n + j] {
                    clear[i * n + j] = d;
                }
            }
        };
        for i in 0..n {
            for j in 0..n {
                for (di, dj, step) in [
                    (0, -1, 1.),
                    (-1, 0, 1.),
                    (-1, -1, diagonal),
                    (-1, 1, diagonal),
                ] {
                    relax(&mut self.clear, i, j, di, dj, step);
                }
            }
        }
        for i in (0..n).rev() {
            for j in (0..n).rev() {
                for (di, dj, step) in [(0, 1, 1.), (1, 0, 1.), (1, 1, diagonal), (1, -1, diagonal)]
                {
                    relax(&mut self.clear, i, j, di, dj, step);
                }
            }
        }
        for d in &mut self.clear {
            // Never further than it really is: a taken cell's middle may lie
            // half a cell inside its obstacle, and so may the asker's.
            *d = (*d * CELL / CHAMFER - CELL * 1.42).max(0.);
        }
    }

    /// Takes a disc after measuring: every cell is at most as clear as its
    /// way to the disc's rim.
    fn take_disc(&mut self, at: Vec2, r: f32) {
        for i in 0..self.n {
            for j in 0..self.n {
                let p = self.origin + (Vec2::new(j as f32, i as f32) + 0.5) * CELL;
                let d = ((p - at).length() - r - CELL).max(0.);
                let cell = &mut self.clear[i * self.n + j];
                *cell = cell.min(d);
            }
        }
    }

    /// Clear ground round `p`, m; none off the raster.
    fn at(&self, p: Vec2) -> f32 {
        let q = ((p - self.origin) / CELL).floor();
        if q.min_element() < 0. || q.max_element() >= self.n as f32 {
            return 0.;
        }
        self.clear[q.y as usize * self.n + q.x as usize]
    }
}

pub(super) struct Ground<'a> {
    plan: &'a TownPlan,
    land: &'a Continent,
    /// Streets as closed or open lines with half their width.
    streets: Vec<(Vec<f64>, f32)>,
    ring: Vec<f64>,
    raster: Raster,
    /// Ground the old works took for themselves: middle and reach.
    claims: Vec<(Vec2, f32)>,
}

/// Distance from (x, z) to a building's footprint (0 inside).
fn to_house(b: &TownBuilding, p: Vec2) -> f32 {
    let (s, c) = (b.angle as f32).sin_cos();
    let d = p - Vec2::new(b.cx as f32, b.cz as f32);
    let u = (d.x * c + d.y * s).abs() - b.hu as f32;
    let v = (-d.x * s + d.y * c).abs() - b.hv as f32;
    Vec2::new(u.max(0.), v.max(0.)).length()
}

fn closed(poly: &[f64]) -> Vec<f64> {
    let mut line = poly.to_vec();
    line.extend_from_slice(&poly[..2.min(poly.len())]);
    line
}

/// Everything the town uses, each with its margin, on a raster `reach` m
/// out from the market.
fn taken(plan: &TownPlan, streets: &[(Vec<f64>, f32)], ring: &[f64], reach: f32) -> Raster {
    let centre = Vec2::new(plan.centre[0] as f32, plan.centre[1] as f32);
    let mut raster = Raster::new(centre, reach);
    for b in &plan.buildings {
        let at = Vec2::new(b.cx as f32, b.cz as f32);
        let r = b.hu.hypot(b.hv) as f32 + HOUSE_GAP;
        raster.block_where(at - r, at + r, |p| to_house(b, p) < HOUSE_GAP);
        raster.block_disc(Vec2::new(b.door[0] as f32, b.door[1] as f32), DOOR_GAP);
        // Door steps along the wall: the flight's strip before the front, and room to reach its foot.
        if b.style.side_steps != 0 {
            let out = WALL_FLIGHT_OUT as f32 + STAIR_GAP;
            let (hu, hv) = (b.hu as f32 + STAIR_GAP, b.hv as f32);
            let (ux, uz) = ((b.angle as f32).cos(), (b.angle as f32).sin());
            let (vx, vz) = (b.vx as f32, b.vz as f32);
            raster.block_where(at - r - out, at + r + out, |p| {
                let d = p - at;
                let (u, v) = (d.x * ux + d.y * uz, d.x * vx + d.y * vz);
                u.abs() <= hu && v <= -hv && v >= -hv - out
            });
        }
    }
    // The back yards' fences and hedges, as the town draws them.
    for span in yard_fence_spans(plan, &|_, _| true) {
        raster.block_line(&span, FENCE_GAP);
    }
    for (line, half) in streets {
        raster.block_line(line, half + VERGE);
    }
    raster.block_shape(&plan.market, SQUARE_GAP);
    if let Some(h) = &plan.harbour {
        raster.block_shape(&h.quay, SQUARE_GAP);
    }
    for f in &plan.fixtures {
        raster.block_disc(Vec2::new(f.x as f32, f.z as f32), FIXTURE_GAP);
    }
    if let Some(w) = &plan.wall {
        raster.block_line(ring, w.thick as f32 * 0.5 + WALL_GAP);
        for t in &w.towers {
            raster.block_disc(
                Vec2::new(t.x as f32, t.z as f32),
                w.tower_half as f32 + WALL_GAP,
            );
        }
    }
    raster.measure();
    raster
}

impl<'a> Ground<'a> {
    /// The town's ground out to `reach` m from the market.
    pub(super) fn new(plan: &'a TownPlan, land: &'a Continent, reach: f32) -> Self {
        let streets: Vec<(Vec<f64>, f32)> = plan
            .streets
            .iter()
            .map(|s| {
                let line = if s.closed {
                    closed(&s.pts)
                } else {
                    s.pts.clone()
                };
                (line, s.width as f32 * 0.5)
            })
            .collect();
        let ring = plan
            .wall
            .as_ref()
            .map(|w| closed(&w.ring))
            .unwrap_or_default();
        let raster = taken(plan, &streets, &ring, reach);
        Self {
            plan,
            land,
            streets,
            ring,
            raster,
            claims: vec![],
        }
    }

    /// Takes the ground within `r` of `p` for one of the old works, so the
    /// works placed after it keep off.
    pub(super) fn claim(&mut self, p: Vec2, r: f32) {
        self.raster.take_disc(p, r);
        self.claims.push((p, r));
    }

    /// Clear ground round `p`, m: how far the nearest house, door, street,
    /// fixture, square or wall is, each with its own margin.
    pub(super) fn clear(&self, p: Vec2) -> f32 {
        self.raster.at(p)
    }

    /// Whether a round foot of radius `r` at `p` stands clear of everything
    /// the town uses, on dry ground.
    pub(super) fn free(&self, p: Vec2, r: f32) -> bool {
        self.clear(p) >= r && self.dry(p)
    }

    /// Like [`Self::free`], but for a foot beside the street it belongs to
    /// (a gate's pier): street `own` need only be `clear` m away.
    pub(super) fn free_by(&self, p: Vec2, r: f32, own: usize, clear: f32) -> bool {
        let (x, z) = (p.x as f64, p.y as f64);
        let streets = self.streets.iter().enumerate().all(|(i, (line, half))| {
            let d = dist_to_line(line, x, z) as f32;
            if i == own {
                d >= clear
            } else {
                d >= r + half + VERGE
            }
        });
        let claims = self
            .claims
            .iter()
            .all(|(q, taken)| (p - *q).length() >= r + taken);
        streets && claims && self.dry(p) && self.off_houses(p, r) && self.off_works(p, r)
    }

    pub(super) fn height(&self, p: Vec2) -> f32 {
        self.land.height(p.x, p.y)
    }

    pub(super) fn dry(&self, p: Vec2) -> bool {
        let level = self.land.water_level(p.x, p.y).unwrap_or(0.);
        self.land.height(p.x, p.y) > level + 0.4
    }

    /// The ground a foot of radius `r` stands on: the lowest under it.
    pub(super) fn foot(&self, p: Vec2, r: f32) -> f32 {
        let mut low = self.land.height(p.x, p.y);
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            low = low.min(self.land.height(p.x + a.cos() * r, p.y + a.sin() * r));
        }
        low
    }

    fn off_houses(&self, p: Vec2, r: f32) -> bool {
        self.plan.buildings.iter().all(|b| {
            let door = Vec2::new(b.door[0] as f32, b.door[1] as f32);
            to_house(b, p) >= r + HOUSE_GAP && (p - door).length() >= r + DOOR_GAP
        })
    }

    /// The market, fixtures, the wall with its towers and the quay.
    fn off_works(&self, p: Vec2, r: f32) -> bool {
        let (x, z) = (p.x as f64, p.y as f64);
        let near = |poly: &[f64]| {
            point_in_poly(poly, x, z) || (dist_to_line(&closed(poly), x, z) as f32) < r + SQUARE_GAP
        };
        if near(&self.plan.market) || self.plan.harbour.as_ref().is_some_and(|h| near(&h.quay)) {
            return false;
        }
        let at = |x: f64, z: f64| Vec2::new(x as f32, z as f32);
        if self
            .plan
            .fixtures
            .iter()
            .any(|f| (p - at(f.x, f.z)).length() < r + FIXTURE_GAP)
        {
            return false;
        }
        let Some(w) = &self.plan.wall else {
            return true;
        };
        let reach = r + w.tower_half as f32 + WALL_GAP;
        (dist_to_line(&self.ring, x, z) as f32) >= r + w.thick as f32 * 0.5 + WALL_GAP
            && w.towers
                .iter()
                .all(|t| (p - at(t.x, t.z)).length() >= reach)
    }

    /// How far `p` is from the middle of the town's wall, m (far off in a
    /// town without one).
    pub(super) fn to_wall(&self, p: Vec2) -> f32 {
        if self.ring.is_empty() {
            return f32::MAX;
        }
        dist_to_line(&self.ring, p.x as f64, p.y as f64) as f32
    }

    /// How far along `origin + dir * t` (t >= 0) the line leaves the wall,
    /// or `None` in a town without one or when it never crosses.
    pub(super) fn wall_crossing(&self, origin: Vec2, dir: Vec2, reach: f32) -> Option<f32> {
        if self.ring.is_empty() {
            return None;
        }
        let near = |t: &f32| {
            let p = origin + dir * *t;
            (dist_to_line(&self.ring, p.x as f64, p.y as f64) as f32) < 1.5
        };
        (0..=reach as usize).map(|t| t as f32).filter(near).last()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_raster_never_promises_more_room_than_there_is() {
        let mut raster = Raster::new(Vec2::new(100., -50.), 30.);
        let (a, b) = (Vec2::new(82., -70.), Vec2::new(96., -44.));
        let post = Vec2::new(115., -40.);
        raster.block_line(&[a.x as f64, a.y as f64, b.x as f64, b.y as f64], 3.);
        raster.block_disc(post, 2.);
        raster.block_shape(&[110., -75., 125., -75., 125., -65., 110., -65.], 1.);
        raster.measure();
        let yard = |p: Vec2| {
            let d = (p - Vec2::new(117.5, -70.)).abs() - Vec2::new(7.5, 5.);
            d.max(Vec2::ZERO).length() - 1.
        };
        let mut wide = 0;
        for i in 0..60 {
            for j in 0..60 {
                let p = Vec2::new(70.5 + j as f32, -79.5 + i as f32);
                let real = (to_segment(p, a, b) - 3.)
                    .min((p - post).length() - 2.)
                    .min(yard(p));
                let got = raster.at(p);
                assert!(got <= real.max(0.) + 1e-3, "{p}: {got} over {real}");
                // And not so cautious that free ground is lost: within a
                // tenth and a metre.
                assert!(got >= real * 0.9 - 1.2, "{p}: {got} under {real}");
                wide += usize::from(got > 5.);
            }
        }
        assert!(wide > 100, "open ground stays open");
        assert_eq!(
            raster.at(Vec2::new(200., 0.)),
            0.,
            "nothing is free off the raster"
        );
    }

    #[test]
    fn ground_one_work_takes_is_gone_for_the_next() {
        let mut raster = Raster::new(Vec2::ZERO, 40.);
        raster.block_disc(Vec2::new(-30., 0.), 2.);
        raster.measure();
        let before = raster.at(Vec2::new(20., 0.));
        assert!(before > 40.);
        raster.take_disc(Vec2::new(10., 0.), 6.);
        assert_eq!(raster.at(Vec2::new(10., 3.)), 0., "inside the taken disc");
        let beside = raster.at(Vec2::new(20., 0.));
        assert!(beside <= 4. && beside >= 3., "4 m from its rim: {beside}");
        // Ground nearer the old obstacle than the new one keeps its measure.
        let far = Vec2::new(-24., 0.);
        assert!(raster.at(far) <= 4. && raster.at(far) >= 2.4);
    }
}
