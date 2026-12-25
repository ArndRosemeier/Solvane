//! What the surge left: three stumps, the torn ends of the two halves and
//! the arches lying where they fell.
use super::*;

/// Courses of the old piers, as their masons laid them.
const COURSE: f32 = 1.2;
const LONG: f32 = 1.79;
const DEEP: f32 = 1.6;
/// How high each stump still stands over its footing, and which way the
/// break leans.
const STUMPS: [(f32, f32, f32); 3] = [(40., 9.5, 0.5), (80., 4.2, -0.8), (120., 13.5, -0.35)];
const FOOTING: f32 = 3.65;

impl Iron<'_, '_> {
    pub(super) fn ruin(&mut self) -> EngineResult<()> {
        // The southern pier belongs to this section, as every bay brings its own.
        let bridge = Concord {
            foot: Vec3::ZERO,
            landing: Vec3::ZERO,
            sea: 0.,
            beacon: Vec3::ZERO,
            temple: Vec3::ZERO,
        };
        self.s.pier(v(0., CLEARANCE, GAP), bridge, TO)?;
        for (z, tall, lean) in STUMPS {
            self.stump(z, tall, lean)?;
        }
        self.torn_end(PIER, 1.)?;
        self.torn_end(GAP - PIER, -1.)?;
        self.fallen()
    }

    fn stone(&mut self, c: Vec3, axes: [Vec3; 3], half: Vec3, dress: Dress) -> EngineResult<()> {
        // Dark with weed where the tide reaches, pale where it broke.
        let wet = (1. - (c.y + 0.4) / 3.4).clamp(0., 1.);
        let k = self.rng.range([0.78, 1.05]);
        let mix = |dry: f32, tide: f32| ((dry + (tide - dry) * wet) * k) as u8;
        let dye = rgb(mix(236., 138.), mix(220., 136.), mix(192., 110.));
        hewn::block(&mut self.rubble, c, axes, half, dye, dress, &mut self.rng)
    }

    fn stump(&mut self, z: f32, tall: f32, lean: f32) -> EngineResult<()> {
        let foot = v(0., -8., z);
        for (dy, size, dye) in [
            (0., v(14.6, 10.1, 10.2), shadow()),
            (10.1, v(13.7, 1., 9.2), ashlar()),
            (11.1, v(13., 0.55, 8.6), coping()),
        ] {
            block(&mut self.s.stone, foot + Vec3::Y * dy, size, dye)?;
            self.s.solid(foot + Vec3::Y * dy, size);
        }
        self.s.solid(v(0., -34., z), v(10.75, 26., 6.4));
        self.s.solid(v(0., FOOTING, z), v(10.7, tall * 0.7, 6.3));
        let (nx, nz) = (6, 4);
        for i in 0..nx {
            for j in 0..nz {
                let x = (i as f32 + 0.5 - nx as f32 * 0.5) * LONG;
                let dz = (j as f32 + 0.5 - nz as f32 * 0.5) * DEEP;
                let ragged = self.rng.range([-1.6, 1.6]);
                let top = (tall + x * lean + dz * 0.4 + ragged).max(COURSE);
                let courses = (top / COURSE).round() as usize;
                let rim = i == 0 || j == 0 || i == nx - 1 || j == nz - 1;
                for c in 0..courses {
                    // Inside the stump only what shows from above.
                    if !rim && c + 3 < courses {
                        continue;
                    }
                    let loose = c + 1 == courses;
                    let turn = if loose {
                        self.rng.range([-14., 14.])
                    } else {
                        self.rng.range([-0.8, 0.8])
                    };
                    let bond = if c % 2 == 0 { 0.22 } else { -0.22 };
                    let out = self.rng.range([-0.06, 0.06]);
                    // Neighbours overlap a little, never in one plane.
                    let bed = FOOTING + (c as f32 + 0.5) * COURSE + 0.014 * ((i + j) % 2) as f32;
                    let at = v(
                        x + if rim { bond * 0.2 } else { 0. } + out,
                        bed,
                        z + dz + out,
                    );
                    let half = v(LONG * 0.5 + 0.03, COURSE * 0.5 - 0.012, DEEP * 0.5 + 0.03);
                    self.stone(at, hewn::axes(turn), half, SPLIT)?;
                }
            }
        }
        Ok(())
    }

    /// The first stones of the lost arch still hang on the pier, course over
    /// course, up to where the iron comes in.
    fn torn_end(&mut self, face: f32, way: f32) -> EngineResult<()> {
        let spring = CLEARANCE - SPRING;
        let reach = (BAY - PIER * 2.) * 0.5;
        let rows = ((30.2 - spring) / COURSE) as usize;
        // A stone needs one under it, or the pier at its back.
        let mut held = [true; 6];
        for c in 0..rows {
            let y = spring + (c as f32 + 0.5) * COURSE + 0.03;
            // The underside keeps the curve of the arch that was here.
            let up = ((y - spring) / reach).min(0.98);
            let inner = reach * (1. - (1. - up * up).sqrt());
            for i in 0..6 {
                let x = (i as f32 - 2.5) * LONG;
                let bite =
                    self.rng.range([-1.3, 1.5]) + (i as f32 * 1.9 + c as f32 * 0.35).sin() * 0.9;
                let end = inner * 0.55 + 0.5 + bite;
                let mut d = (inner - 1.3).max(0.);
                held[i] &= d < end;
                if !held[i] && d > 0. {
                    continue;
                }
                while d < end.max(0.1) {
                    let turn = self.rng.range([-2.5, 2.5]);
                    let bed = y + 0.014 * ((i + (d / DEEP) as usize) % 2) as f32;
                    let at = v(x, bed, face + way * (d + DEEP * 0.2));
                    self.stone(
                        at,
                        hewn::axes(turn),
                        v(LONG * 0.5 + 0.02, COURSE * 0.5, DEEP * 0.5),
                        SPLIT,
                    )?;
                    d += DEEP;
                }
            }
        }
        Ok(())
    }

    /// Blocks and whole lengths of arch ring in the shallows round the
    /// footings. A swimmer climbs on the big ones.
    fn fallen(&mut self) -> EngineResult<()> {
        let mut heap_turn = 0.;
        let mut heap = (Vec3::ZERO, Vec3::ONE);
        for n in 0..46 {
            let (z, _, _) = STUMPS[n % 3];
            let round = self.rng.range([0., std::f32::consts::TAU]);
            if n % 4 == 0 {
                heap_turn = round.to_degrees();
            }
            let far = self.rng.range([6.5, 14.5]);
            let (s, c) = round.sin_cos();
            let at = v(c * (far + 2.6), 0., z + s * far);
            let big = n % 4 == 0;
            let half = if big {
                v(
                    self.rng.range([2., 3.9]),
                    self.rng.range([1.2, 1.9]),
                    self.rng.range([1.4, 2.4]),
                )
            } else {
                v(
                    self.rng.range([0.6, 1.3]),
                    self.rng.range([0.5, 0.9]),
                    self.rng.range([0.6, 1.2]),
                )
            };
            let at = if big {
                heap = (at.with_y(self.rng.range([-0.2, 1.3])), half);
                heap.0
            } else {
                // The small ones lie on the foot of the last big one.
                let side = if n % 2 == 0 { 1. } else { -1. };
                let reach = heap.1 * v(self.rng.range([-0.9, 0.9]), 0., side);
                let turned = hewn::axes(heap_turn);
                heap.0 + turned[0] * reach.x + turned[2] * reach.z + Vec3::Y * (half.y * 0.7 - 0.9)
            };
            let pose = Place::new(at.x, at.y, at.z)
                .with_yaw_deg(self.rng.range([0., 360.]))
                .with_pitch_deg(self.rng.range([-32., 32.]));
            let m = pose.to_matrix();
            let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| m.transform_vector3(a));
            self.stone(at, axes, half, SPLIT)?;
            if big {
                self.s.art.solid(
                    Place {
                        position: self.s.at + at,
                        ..pose
                    },
                    half * 0.94,
                );
                // What it lies on.
                let under = at - Vec3::Y * 6.3;
                self.stone(
                    under,
                    hewn::axes(round.to_degrees()),
                    v(half.x * 1.1, 5.5, half.z * 1.3),
                    SPLIT,
                )?;
            }
        }
        Ok(())
    }
}
