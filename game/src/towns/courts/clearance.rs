//! Reserve both the occupied ground and the approach to each door.
//! Use cheap bounding boxes before polygon tests or terrain sampling.
use super::*;
use engine::settlement::geom2::{dist_point_poly_edge, point_in_poly};

/// Two frontages can start on the very same kerb. If one fits entirely
/// inside the other, there is no crossing and its first corner lies on
/// the boundary. Include contact to the centimetre used by yard clipping.
fn overlap(a: &Poly, b: &Poly) -> bool {
    let touches = |p: &Poly, q: &Poly| {
        p.chunks_exact(2)
            .any(|v| dist_point_poly_edge(q, v[0], v[1]) <= 0.01)
    };
    polys_meet(a, b) || touches(a, b) || touches(b, a)
}

struct Obstacle {
    bounds: [f64; 4],
    poly: Poly,
}

pub(super) struct Space {
    taken: Vec<Obstacle>,
    outline: Poly,
}

impl Space {
    pub(super) fn empty(outline: Poly) -> Self {
        Self {
            taken: vec![],
            outline,
        }
    }
    pub(super) fn reserve(&mut self, poly: Poly) {
        if poly.len() >= 6 {
            self.taken.push(Obstacle {
                bounds: poly_bounds(&poly),
                poly,
            });
        }
    }

    fn square(&mut self, x: f64, z: f64, r: f64) {
        self.reserve(rect(x - r, z - r, 1., 0., 0., 1., 2. * r, 2. * r));
    }

    fn lane(&mut self, a: &[f64], b: &[f64], half: f64) {
        let (x, z) = (b[0] - a[0], b[1] - a[1]);
        let len = x.hypot(z);
        if len < 0.01 {
            return;
        }
        let (u, v) = (x / len, z / len);
        self.reserve(rect(
            a[0] + v * half - u * 0.3,
            a[1] - u * half - v * 0.3,
            u,
            v,
            -v,
            u,
            len + 0.6,
            2. * half,
        ));
    }

    pub(super) fn lots(plan: &TownPlan) -> Self {
        let mut s = Self::empty(plan.outline.clone());
        s.reserve(plan.market.clone());
        for b in &plan.buildings {
            let (u, v) = (b.angle.cos(), b.angle.sin());
            let (hu, hv) = (b.hu + 1.35, b.hv + 1.35);
            s.reserve(rect(
                b.cx - u * hu - b.vx * hv,
                b.cz - v * hu - b.vz * hv,
                u,
                v,
                b.vx,
                b.vz,
                2. * hu,
                2. * hv,
            ));
            s.square(b.door[0], b.door[1], 3.7);
        }
        for f in &plan.fixtures {
            s.square(f.x, f.z, 2.4);
        }
        for y in plan.temple_grounds.iter().chain(&plan.seat_grounds) {
            s.reserve(y.outer.clone());
        }
        if let Some(h) = &plan.harbour {
            s.reserve(h.quay.clone());
        }
        if let Some(f) = &plan.fortress {
            if let Some(a) = &f.arena {
                s.square(a.x, a.z, a.outer() + 2.);
            }
            for p in &f.pieces {
                s.square(p.x, p.z, p.size.max(1.) + 1.);
            }
        }
        s
    }

    pub(super) fn new(plan: &TownPlan) -> Self {
        let mut s = Self::lots(plan);
        for street in &plan.streets {
            let half = street.width * 0.5;
            for ends in street.pts.windows(4).step_by(2) {
                s.lane(ends, &ends[2..], half);
            }
            if street.closed && street.pts.len() >= 4 {
                s.lane(&street.pts[street.pts.len() - 2..], &street.pts, half);
            }
        }
        s
    }

    pub(super) fn blocked(&self, p: &Poly) -> bool {
        let [x, z, r, b] = poly_bounds(p);
        // A diagonal street can have a town-sized bounding box. Reject
        // obstacle boxes outside the street's side lines before testing edges.
        let (u, v) = (p[2] - p[0], p[3] - p[1]);
        let max = u * u + v * v;
        let tolerance = 0.01 * max.sqrt();
        self.taken.iter().any(|o| {
            let [l, t, right, bottom] = o.bounds;
            x <= right + 0.01
                && r >= l - 0.01
                && z <= bottom + 0.01
                && b >= t - 0.01
                && {
                    let mid = (0.5 * (l + right) - p[0]) * u + (0.5 * (t + bottom) - p[1]) * v;
                    let radius = 0.5 * ((right - l) * u.abs() + (bottom - t) * v.abs()) + tolerance;
                    mid + radius >= 0. && mid - radius <= max
                }
                && overlap(&o.poly, p)
        })
    }

    pub(super) fn fits(&self, p: &Poly, site: &TownSite) -> bool {
        if self.blocked(p)
            || !p
                .chunks_exact(2)
                .all(|q| point_in_poly(&self.outline, q[0], q[1]))
        {
            return false;
        }
        // Sample through the middle as well as along the margins. The
        // harbour slopes down to the sea, and its water is not a flat mask.
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for i in 0..=6 {
            for j in 0..=5 {
                let at = |k: usize| {
                    p[k] + (p[k + 2] - p[k]) * i as f64 / 6. + (p[k + 6] - p[k]) * j as f64 / 5.
                };
                let (x, z) = (at(0), at(1));
                if site.water.is_some_and(|wet| wet(x, z) > 0.) {
                    return false;
                }
                let h = (site.height)(x, z);
                low = low.min(h);
                high = high.max(h);
                if !h.is_finite() || high - low > 3.1 {
                    return false;
                }
            }
        }
        true
    }
}

/// A group can straddle a slope. Each entrance must still have room
/// for its steps, and the footprint itself must be buildable.
pub(super) fn walkable(b: &engine::settlement::town::TownBuilding, site: &TownSite) -> bool {
    (b.floor_y - b.door_ground_y).abs() <= 1.45
        && b.floor_y - b.ground_y <= 2.4
        && !site.water.is_some_and(|wet| {
            wet(b.door[0], b.door[1]) > 0. || b.poly.chunks_exact(2).any(|p| wet(p[0], p[1]) > 0.)
        })
}

/// Leftover land between plots is called a yard even if it is empty.
/// Keep the working portions and let Engine fence only their new edges.
pub(super) fn trim_yards(plan: &mut TownPlan, occupied: &[Poly]) {
    use engine::settlement::clip::{difference, shapes_to_polys};
    if occupied.is_empty() {
        return;
    }
    let mut yards = Vec::new();
    for yard in plan.yards.drain(..) {
        if occupied.iter().any(|p| overlap(&yard.outer, p)) {
            yards.extend(difference(&shapes_to_polys(&[yard]), occupied));
        } else {
            yards.push(yard);
        }
    }
    plan.yards = yards;
}
