//! The abbey starts at the end of Blight Road. The entrance, never the
//! building centre, is the fixed point when the road moves.
use super::Continent;

pub const SITE: &str = "blighted_abbey_of_saint_veyn";

/// Mutate only via Cloister::survey when the road network has been baked.
#[derive(Clone, Copy, Debug)]
pub struct Cloister {
    at: [f32; 2],
    floor: f32,
    s: f32,
    c: f32,
}
impl Cloister {
    pub const NAVE: [f32; 4] = [5., 21., 34., 64.];
    /// Local bounds shared by grading, paving and the land survey.
    pub const COURTS: [[f32; 4]; 3] = [[-17., 17., 0., 34.], [-12., 5., 34., 54.], Self::NAVE];
    pub(super) fn survey(land: &Continent) -> Option<Self> {
        let at = land.map.places.iter().find(|p| p.id == SITE)?.at;
        let line = &land.map.roads.iter().find(|r| r.id == "blight_road")?.line;
        let [.., from, end] = line.as_slice() else {
            return None;
        };
        let (dx, dz) = (at[0] - from[0], at[1] - from[1]);
        let d = dx.hypot(dz);
        if *end != at || d < 1. {
            return None;
        }
        Some(Self {
            at,
            floor: land.height(at[0], at[1]),
            s: dx / d,
            c: dz / d,
        })
    }
    pub fn floor(self) -> f32 {
        self.floor
    }
    pub fn yaw(self) -> f32 {
        self.s.atan2(self.c).to_degrees()
    }
    pub fn world(self, [u, v]: [f32; 2]) -> [f32; 2] {
        [
            self.at[0] + self.c * u + self.s * v,
            self.at[1] + self.c * v - self.s * u,
        ]
    }
    // Signed distance to the outer wall along the local axes.
    fn edge(self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        if dx.abs() > 78. || dz.abs() > 78. {
            return f32::INFINITY;
        }
        let u = self.c * dx - self.s * dz;
        let v = self.s * dx + self.c * dz;
        Self::COURTS
            .into_iter()
            .map(|[l, r, a, b]| (l - u).max(u - r).max(a - v).max(v - b))
            .fold(f32::INFINITY, f32::min)
    }
    pub fn inside(self, x: f32, z: f32) -> bool {
        self.edge(x, z) <= 0.
    }
    pub fn paving(self, x: f32, z: f32) -> f32 {
        (2.5 - self.edge(x, z)).clamp(0., 1.)
    }
    pub(super) fn grade(self, x: f32, z: f32, h: f32) -> f32 {
        // Keep terrain tessellation out of the paving, then ease back
        // into the rising bank. The river safeguard still runs last.
        let d = self.edge(x, z);
        if d >= 9. {
            return h;
        }
        if d <= 2. {
            return self.floor;
        }
        let t = (d - 2.) / 7.;
        self.floor + (h - self.floor) * t * t * (3. - 2. * t)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_road_frame_sets_the_cut() {
        let q = Cloister {
            at: [3950., 1900.],
            floor: 49.63,
            s: 0.6,
            c: 0.8,
        };
        for uv in [
            [-17., 34.],
            [17., 34.],
            [0., 0.],
            [0., 17.],
            [-11., 53.9],
            [4.9, 54.],
            [14., 48.],
            [21., 64.],
        ] {
            let [x, z] = q.world(uv);
            assert_eq!(q.grade(x, z, 52.), q.floor());
            assert_eq!(q.paving(x, z), 1.);
        }
        let [x, z] = q.world([22., 48.]);
        assert!(!q.inside(x, z));
        let [x, z] = q.world([0., -10.]);
        assert_eq!(q.grade(x, z, 52.), 52.);
        assert_eq!(q.paving(x, z), 0.);
        assert!(!q.inside(x, z));
    }
}
