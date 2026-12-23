//! Where a hall's furniture stands: the room's own frame (x across, z along,
//! the origin on the planned floor of its middle), the passages that must stay
//! open, and the points along the passages that carry an arch.
use super::*;
use solvane_areas::dungeon::Plan;
use solvane_areas::noise::Rng;

/// A room's frame, the roll of its dice, and what crosses it.
pub(super) struct Stand {
    pub at: Place,
    pub rng: Rng,
    pub ways: Ways,
}

/// The passages in a room's own frame: points, half width, height.
#[derive(Default)]
pub(super) struct Ways(Vec<(Vec<Vec3>, f32, f32)>);

impl Stand {
    pub(super) fn new(w: &Warren, id: &str) -> EngineResult<Self> {
        // The planned floor, not the drawn one: the casting is laid level.
        let (p, yaw) = (w.file().pieces.iter())
            .find_map(|d| match &d.kind {
                PieceKind::Chamber { at, yaw_deg, .. } if d.id == id => Some((*at, *yaw_deg)),
                _ => None,
            })
            .ok_or_else(|| bad(format!("{}: no chamber {id:?}", w.id())))?;
        let key = id.bytes().fold(w.file().seed, |h, b| {
            h.wrapping_mul(31).wrapping_add(b as u64)
        });
        let at = Place::new(p[0], p[1], p[2]).with_yaw_deg(yaw);
        let local = at.to_matrix().inverse();
        let mut ways = Ways::default();
        for d in &w.file().pieces {
            if let PieceKind::Tunnel {
                points,
                width_m,
                height_m,
                ..
            } = &d.kind
            {
                let points = points
                    .iter()
                    .map(|q| local.transform_point3(Vec3::from_array(*q)));
                ways.0.push((points.collect(), width_m * 0.5, *height_m));
            }
        }
        Ok(Self {
            at,
            rng: Rng::new(key),
            ways,
        })
    }
}

impl Ways {
    /// Whether `p` keeps `margin` metres off every passage: what stands by a
    /// wall asks, so that no doorway is ever walled up.
    pub(super) fn free(&self, p: Vec3, margin: f32) -> bool {
        !self.0.iter().any(|(points, half, h)| {
            points.windows(2).any(|s| {
                let (a, d) = (s[0], s[1] - s[0]);
                let run = (d.x * d.x + d.z * d.z).max(1e-4);
                let t = (((p.x - a.x) * d.x + (p.z - a.z) * d.z) / run).clamp(0., 1.);
                let q = a + d * t;
                flat::dist(p, q) < half + margin && p.y > q.y - 1.5 && p.y < q.y + h
            })
        })
    }
}

/// The places along one passage where an arch stands, from its first point:
/// each with the heading of the walk there.
pub(super) struct Run {
    pub id: String,
    pub origin: Vec3,
    pub seed: u64,
    /// Width and height of the passage.
    pub size: [f32; 2],
    pub frames: Vec<(Vec3, Vec3)>,
}

/// An arch about every `step` metres along every passage, never inside a room.
pub(super) fn runs(w: &Warren, step: f32) -> Vec<Run> {
    let mut out = vec![];
    for (n, d) in w.file().pieces.iter().enumerate() {
        let PieceKind::Tunnel {
            points,
            width_m,
            height_m,
            ..
        } = &d.kind
        else {
            continue;
        };
        let points: Vec<Vec3> = points.iter().map(|p| Vec3::from_array(*p)).collect();
        let origin = points[0];
        let mut frames = vec![];
        let (mut next, mut gone) = (2., 0.);
        for pair in points.windows(2) {
            let (a, d) = (pair[0], pair[1] - pair[0]);
            let run = flat::dist(pair[0], pair[1]);
            while next < gone + run {
                let p = a + d * ((next - gone) / run);
                next += 0.75;
                if in_a_room(w, p) {
                    continue;
                }
                frames.push((p - origin, Vec3::new(d.x, 0., d.z).normalize()));
                next += step - 0.75;
            }
            gone += run;
        }
        if !frames.is_empty() {
            out.push(Run {
                id: d.id.clone(),
                origin,
                seed: n as u64 + 700,
                size: [*width_m, *height_m],
                frames,
            });
        }
    }
    out
}

/// Whether the point of a passage lies in a chamber it crosses.
fn in_a_room(w: &Warren, p: Vec3) -> bool {
    w.file().pieces.iter().any(|d| {
        let PieceKind::Chamber {
            at, size, yaw_deg, ..
        } = &d.kind
        else {
            return false;
        };
        let c = Vec3::from_array(*at);
        let l = Place::new(c.x, c.y, c.z)
            .with_yaw_deg(*yaw_deg)
            .to_matrix()
            .inverse()
            .transform_point3(p);
        if l.y < -2. || l.y > size[1] {
            return false;
        }
        let form = d.form.clone().unwrap_or_default();
        // A room with ring walks is narrower under each of them.
        let over: f32 = form
            .ledges
            .iter()
            .filter(|r| r.y_m > l.y + 1.)
            .map(|r| r.width_m)
            .sum();
        let [a, b] = [size[0] - over + 0.4, size[2] - over + 0.4];
        match form.plan {
            Plan::Oval | Plan::Octagon => Vec2::new(l.x / a, l.z / b).length() < 1.03,
            _ => l.x.abs() < a && l.z.abs() < b,
        }
    })
}
