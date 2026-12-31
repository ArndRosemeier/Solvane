//! The abbey starts at the end of Blight Road. The entrance, never the
//! building centre, is the fixed point when the road moves.
use super::Continent;

pub const SITE: &str = "blighted_abbey_of_saint_veyn";

/// Mutate only via Cloister::survey when the road network has been baked.
#[derive(Clone, Copy, Debug, engine_shelf::Keep)]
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
    /// The procession and the drain use opposite ends of one stair profile.
    pub const CRYPT_FLOOR: f32 = -8.;
    pub const FLIGHT_TOP: f32 = 66.;
    pub const FLIGHT_FOOT: f32 = 82.;
    pub const FLIGHT_STEPS: u32 = 48;
    pub const FLIGHT_WIDTH: f32 = 4.;
    pub const FLIGHT_AXIS: f32 = 13.;
    /// The steps to the wards start in the ossuary's south wall and are
    /// masonry down to here; the carved passage goes on at the same grade.
    pub const WARDS_COLLAR: f32 = 79.4;
    const WARDS_GRADE: f32 = 0.36;
    pub const DRAIN_LANE: [[f32; 4]; 2] = [[-17., -12., 34., 54.], [-17., -9., 54., 64.]];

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
    pub fn local(self, x: f32, z: f32) -> [f32; 2] {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        [self.c * dx - self.s * dz, self.s * dx + self.c * dz]
    }

    /// The stone tread is authoritative even when terrain below it is unloaded.
    pub fn crypt_floor(self, x: f32, z: f32) -> Option<f32> {
        self.crypt_offset(self.local(x, z))
            .map(|dy| self.floor + dy)
    }

    /// Floor relative to the abbey threshold, including the two landings.
    pub fn floor_at(self, uv: [f32; 2]) -> f32 {
        self.crypt_offset(uv).unwrap_or_default()
    }

    fn crypt_offset(self, [u, v]: [f32; 2]) -> Option<f32> {
        let x = u.abs();
        if (x - Self::FLIGHT_AXIS).abs() <= Self::FLIGHT_WIDTH / 2. + 0.1
            && (63.9..=83.).contains(&v)
        {
            let t = (v - Self::FLIGHT_TOP) / (Self::FLIGHT_FOOT - Self::FLIGHT_TOP);
            let steps = Self::FLIGHT_STEPS as f32;
            return Some(Self::CRYPT_FLOOR * (t.clamp(0., 1.) * steps).floor() / steps);
        }
        if x <= 2.1 && (Self::WARDS_COLLAR..82.95).contains(&v) {
            return Some(Self::CRYPT_FLOOR + (v - 82.6).min(0.) * Self::WARDS_GRADE);
        }
        let low = (x <= 15.6 && (82.95..=89.05).contains(&v))
            || (x <= 2.1 && (89. ..=95.).contains(&v))
            || (x <= 10.1 && (94.95..=117.05).contains(&v));
        low.then_some(Self::CRYPT_FLOOR)
    }

    // Signed distance to the outer wall along the local axes.
    fn edge(self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        if dx.abs() > 135. || dz.abs() > 135. {
            return f32::INFINITY;
        }
        let [u, v] = self.local(x, z);
        Self::COURTS
            .into_iter()
            .chain(Self::DRAIN_LANE)
            .chain([[-19., 19., 64., 121.]])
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
            // Sink bedrock faster than the stairs. The outer return to grade
            // remains inside the solid plinth so no exterior moat can form.
            let [u, v] = self.local(x, z);
            // The rock between the two flights stays: the way down to the
            // wards (data/dungeons/saint_veyn_wards.json) runs through it.
            let cut = ((v - 64.001) * 0.13)
                .min(((u.abs() - 9.3) * 0.8).max((v - 80.) * 0.6))
                .min((19. - u.abs()) * 0.52)
                .min((121. - v) * 0.52)
                .clamp(0., 1.);
            return self.floor + cut * (Self::CRYPT_FLOOR - 1.);
        }
        let t = (d - 2.) / 7.;
        self.floor + (h - self.floor) * solvane_base::ease::s_curve(t)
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
    #[test]
    fn both_descents_land_on_the_same_ossuary() {
        let q = Cloister {
            at: [3950., 1900.],
            floor: 49.63,
            s: 0.6,
            c: 0.8,
        };
        for u in [-13., 13.] {
            for i in 0..=48 {
                let v = 66. + (i as f32 + 0.5) / 3.;
                let [x, z] = q.world([u, v]);
                let y = q.crypt_floor(x, z).unwrap();
                assert!((y - q.floor() + i as f32 / 6.).abs() < 0.001);
                assert!(q.grade(x, z, 62.) < y - 0.5);
            }
        }
        for uv in [[0., 86.], [0., 92.], [0., 105.], [9., 116.]] {
            let [x, z] = q.world(uv);
            assert_eq!(q.crypt_floor(x, z), Some(q.floor() - 8.));
            assert!(q.grade(x, z, 62.) < q.floor() - 8.5);
        }
        for uv in [[0., 70.], [10., 93.], [12., 116.], [0., -4.]] {
            let [x, z] = q.world(uv);
            assert!(q.crypt_floor(x, z).is_none());
        }
    }
}
