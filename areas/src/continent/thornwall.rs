//! Thornwall Estate (#481): a walled estate on the terrace between the
//! King's Causeway and the Valen, west of the Wayfarer's Rest. The lane from
//! the causeway ends at the gate. The gate, never the house, is the fixed
//! point: the frame turns with the lane's last leg.
//!
//! Local metres: +v leads from the gate into the estate, +u is left when
//! looking in (west). The lower terrace (gate, stable yard, kitchen garden)
//! lies at the gate's height; the upper terrace (fountain, haunted court,
//! house, orangery) lies `RISE` higher behind a retaining wall.
use super::Continent;

pub const SITE: &str = "thornwall_estate";
pub const LANE: &str = "thornwall_lane";
/// Half the estate's width across the lane, to the outer face of the wall.
pub const HALF_U: f32 = 72.;
/// Depth from the gate to the back wall's outer face.
pub const DEPTH: f32 = 150.;
/// The retaining wall between the terraces runs from `STEP_V` to `TOP_V`.
pub const STEP_V: f32 = 63.;
pub const TOP_V: f32 = 67.;
/// The upper terrace stands this much above the gate.
pub const RISE: f32 = 1.8;
/// The house is offset from the drive. The forecourt path ends here.
pub const MANOR_DOOR: [f32; 2] = [12., 100.];
/// Outside the wall the land eases back over this many metres.
const EASE_M: f32 = 10.;

/// Mutate only via Estate::survey once the road network has been baked.
#[derive(Clone, Copy, Debug, engine_shelf::Keep)]
pub struct Estate {
    gate: [f32; 2],
    floor: f32,
    s: f32,
    c: f32,
}

/// The finished ground's height above the gate at (u, v): the lower
/// terrace, the stair's slope, the upper terrace.
pub fn level([_, v]: [f32; 2]) -> f32 {
    if v <= STEP_V {
        0.
    } else if v >= TOP_V {
        RISE
    } else {
        RISE * (v - STEP_V) / (TOP_V - STEP_V)
    }
}

impl Estate {
    pub(super) fn survey(land: &Continent) -> Option<Self> {
        land.map.places.iter().find(|p| p.id == SITE)?;
        let line = &land.map.roads.iter().find(|r| r.id == LANE)?.line;
        let [.., from, gate] = line.as_slice() else {
            return None;
        };
        let (dx, dz) = (gate[0] - from[0], gate[1] - from[1]);
        let d = dx.hypot(dz);
        if d < 1. {
            return None;
        }
        Some(Self {
            gate: *gate,
            floor: land.height(gate[0], gate[1]),
            s: dx / d,
            c: dz / d,
        })
    }

    pub fn floor(self) -> f32 {
        self.floor
    }

    /// The finished ground's height above the gate at a local point.
    pub fn level(self, at: [f32; 2]) -> f32 {
        level(at)
    }

    pub fn yaw(self) -> f32 {
        self.s.atan2(self.c).to_degrees()
    }

    pub fn world(self, [u, v]: [f32; 2]) -> [f32; 2] {
        [
            self.gate[0] + self.c * u + self.s * v,
            self.gate[1] + self.c * v - self.s * u,
        ]
    }

    pub fn local(self, x: f32, z: f32) -> [f32; 2] {
        let (dx, dz) = (x - self.gate[0], z - self.gate[1]);
        [self.c * dx - self.s * dz, self.s * dx + self.c * dz]
    }

    // Signed distance to the outer wall face along the local axes.
    fn edge(self, x: f32, z: f32) -> f32 {
        let [u, v] = self.local(x, z);
        if u.abs() > HALF_U + 60. || !(-60. ..DEPTH + 60.).contains(&v) {
            return f32::INFINITY;
        }
        let half_v = DEPTH * 0.5;
        (u.abs() - HALF_U).max((v - half_v).abs() - half_v)
    }

    pub fn inside(self, x: f32, z: f32) -> bool {
        self.edge(x, z) <= 0.
    }

    /// Ground worn or laid by the estate's drive, yard and forecourt: 0 .. 1.
    pub fn paving(self, x: f32, z: f32) -> f32 {
        if self.edge(x, z) > 0. {
            return 0.;
        }
        let p = self.local(x, z);
        let lane = |cu: f32, cv: f32, ru: f32, rv: f32| {
            let du = (p[0] - cu).abs() - ru;
            let dv = (p[1] - cv).abs() - rv;
            (1. - du.max(dv)).clamp(0., 1.)
        };
        // Drive, stable yard, forecourt round the fountain, the walk to the house.
        let [door, front] = MANOR_DOOR;
        let walk = lane(door - 0.6, front - 4.5, 1.45, 4.5);
        let laid = lane(0., 40., 3., 40.)
            .max(lane(38., 32., 24., 22.) * 0.9)
            .max(lane(0., 83., 12., 10.))
            .max(walk);
        // Abandoned for years: grass and earth have taken patches of the
        // setts back, most of all away from the worn line of the drive.
        let worn = lane(0., 40., 1.2, 40.).max(lane(door - 0.6, front - 4.5, 0.5, 4.5));
        let weeds =
            crate::noise::smoothstep(-0.15, 0.5, crate::noise::fbm2(0x481, x / 3.5, z / 3.5, 3));
        laid * (1. - 0.85 * weeds * (1. - worn)) * 0.9
    }

    pub(super) fn grade(self, x: f32, z: f32, h: f32) -> f32 {
        let d = self.edge(x, z);
        if d >= EASE_M + 2. {
            return h;
        }
        let [u, v] = self.local(x, z);
        let inner = [u.clamp(-HALF_U, HALF_U), v.clamp(0., DEPTH)];
        let level = self.floor + self.level(inner);
        if d <= 2. {
            return level;
        }
        let t = (d - 2.) / EASE_M;
        level + (h - level) * solvane_base::ease::s_curve(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn estate() -> Estate {
        let (s, c) = (-36_f32, -60_f32);
        let d = s.hypot(c);
        Estate {
            gate: [1304., -324.],
            floor: 18.2,
            s: s / d,
            c: c / d,
        }
    }

    #[test]
    fn the_gate_frame_sets_both_terraces() {
        let q = estate();
        for (uv, level) in [
            ([0., 0.], 0.),
            ([60., 50.], 0.),
            ([-60., 60.], 0.),
            ([0., 70.], RISE),
            ([-70., 148.], RISE),
        ] {
            let [x, z] = q.world(uv);
            assert!(
                (q.grade(x, z, 30.) - (q.floor() + level)).abs() < 1e-4,
                "{uv:?}"
            );
            let back = q.local(x, z);
            assert!((back[0] - uv[0]).abs() < 1e-3 && (back[1] - uv[1]).abs() < 1e-3);
        }
        let [door, front] = MANOR_DOOR;
        for v in [front - 8., front - 4., front - 0.5] {
            let [x, z] = q.world([door, v]);
            assert!(q.paving(x, z) > 0.7);
        }
        let [x, z] = q.world([0., -20.]);
        assert_eq!(q.grade(x, z, 30.), 30.);
        assert_eq!(q.paving(x, z), 0.);
        assert!(!q.inside(x, z));
    }
}
