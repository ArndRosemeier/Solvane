//! A leaf in section. The ridge leans, sweeps forward above the door
//! and rolls back into a crozier. All courses, rafters and gables use
//! the same surface so the boards meet even on the windward side.

use super::{rib, DEPTH, HALF, WALL};
use crate::land::quad;
use engine::prelude::*;
use engine::rng::SplitMix64;
use std::f32::consts::TAU;

const ROWS: usize = 9;
const RUNS: usize = 12;
const WING: f32 = 3.14;

struct Leaf {
    lean: f32,
    rise: f32,
    green: Color,
}

impl Leaf {
    // u runs from spine to eave; v runs from front fascia towards the pine.
    fn at(&self, side: f32, u: f32, v: f32) -> Vec3 {
        let spine = 1. - u;
        let front = 1. - v;
        let tip = u.powi(6);
        let x = self.lean * spine + side * WING * u;
        let z = 2.03 * v - front * (1.98 + 0.63 * spine.powi(3) + 0.28 * tip);
        let y = WALL
            + 0.17
            + (self.rise + 0.9 * front.powi(5) + 0.42 * v.powi(4)) * spine.powi(2)
            + 0.17 * tip
            + (v - 0.48).powi(2) * (0.25 + 1.40 * tip);
        Vec3::new(x, y, z)
    }

    fn half(&self, m: &mut Mesh, side: f32, rng: &mut SplitMix64) -> EngineResult<()> {
        let dark = rgb(66, 42, 30);
        let bark = rgb(104, 63, 38);
        let wheat = rgb(172, 119, 65);
        let at = |u, v| self.at(side, u, v);
        let mut edge = vec![];
        let step = 1. / ROWS as f32;
        // A continuous dark lining under the split shakes. The first
        // and last courses turn up to show the honey-coloured soffit.
        for row in 0..ROWS {
            let a = row as f32 * step;
            let b = a + step;
            for k in 0..RUNS / 2 {
                let v = (k * 2) as f32 / RUNS as f32;
                let w = ((k + 1) * 2) as f32 / RUNS as f32;
                let p = [at(a, v), at(b, v), at(b, w), at(a, w)];
                let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize() * -side;
                quad(m, &Mat4::IDENTITY, p, n, dark)?;
                quad(
                    m,
                    &Mat4::IDENTITY,
                    p,
                    -n,
                    dark.lerp(wheat, rng.range(0.13, 0.42)),
                )?;
            }
            edge.push(at(a, 0.) - Vec3::Y * 0.04);
            // Stagger the bonds. Each shake ends in two uneven facets
            // with a raised ridge, a frayed lip and a dark cut edge.
            let mut v = 0.;
            while v < 1. {
                let first = v == 0. && row % 2 == 1;
                let width = if first { 0.5 } else { rng.range(0.86, 1.14) };
                let mut w = (v + width / RUNS as f32).min(1.0);
                if 1. - w < 0.034 {
                    w = 1.;
                }
                let mid = (w + v) * 0.5;
                let tone = if row == 0 || (row + 1 == ROWS && rng.chance(0.63)) {
                    bark.lerp(rgb(181, 94, 53), rng.range(0.26, 0.94))
                } else {
                    self.green.lerp(rgb(145, 150, 76), rng.range(0.0, 0.63))
                };
                let cut = |t, end, lift| at(end, t) + Vec3::Y * lift;
                let tail = b + rng.range(0.005, 0.025);
                let reach = if v == 0. {
                    -rng.range(0.01, 0.04)
                } else {
                    v + 0.002
                };
                let p = cut(reach, b, 0.08);
                let q = cut(mid, tail, 0.12);
                let r = cut(w - 0.002, b + rng.range(-0.005, 0.011), 0.075);
                let root = cut(mid, a, 0.048);
                for (l, h, j, k, c) in [
                    (cut(v, a, 0.025), root, q, p, tone),
                    (root, cut(w, a, 0.025), r, q, tone.lerp(dark, 0.14)),
                ] {
                    let normal = (h - l).cross(k - l).normalize() * side;
                    quad(m, &Mat4::IDENTITY, [l, h, j, k], normal, c)?;
                    let drop = Vec3::Y * 0.056;
                    quad(
                        m,
                        &Mat4::IDENTITY,
                        [j, k, k - drop, j - drop],
                        Vec3::X * side,
                        c.lerp(dark, 0.49),
                    )?;
                }
                if row > 1 && rng.chance(0.09) {
                    rib(
                        m,
                        Mat4::IDENTITY,
                        &[p, p.lerp(q, 0.4) + Vec3::Y * 0.018, q, r],
                        0.037,
                        0.012,
                        rgb(116, 131, 54),
                    )?;
                }
                v = w;
            }
        }
        edge.push(at(1., 0.));
        edge.push(at(1.04, 0.) + Vec3::Y * 0.036);
        rib(m, Mat4::IDENTITY, &edge, 0.12, 0.035, bark)?;
        let points = |u| {
            (0..=RUNS)
                .map(|i| at(u, i as f32 / RUNS as f32) - Vec3::Y * 0.05)
                .collect::<Vec<_>>()
        };
        for u in [0.46, 0.76, 0.985] {
            rib(m, Mat4::IDENTITY, &points(u), 0.082, 0.068, bark)?;
        }
        for v in [0.08, 0.25, 0.79, 0.96] {
            let ribline: Vec<_> = (0..=ROWS)
                .map(|i| at(i as f32 * step, v) - Vec3::Y * 0.08)
                .collect();
            rib(m, Mat4::IDENTITY, &ribline, 0.082, 0.05, dark)?;
        }
        Ok(())
    }

    fn infill(&self, m: &mut Mesh, side: f32, face: f32, rng: &mut SplitMix64) -> EngineResult<()> {
        let out = if face == 0. {
            Vec3::X * side
        } else {
            Vec3::Z * face
        };
        let point = |i| {
            let t = i as f32 / 10.;
            let (x, z) = if face == 0. {
                (side * HALF, DEPTH * (2. * t - 1.))
            } else {
                (self.lean + (side * HALF - self.lean) * t, face * DEPTH)
            };
            let u = (x - self.lean) / (side * WING - self.lean);
            let start = self.at(side, u, 0.).z;
            self.at(side, u, (z - start) / (2.03 - start))
        };
        let mut rim = vec![];
        for i in 0..10 {
            let p = point(i);
            let q = point(i + 1);
            let foot = |a: Vec3| Vec3::new(a.x, WALL - 0.03, a.z);
            let shade = rgb(61, 37, 29).lerp(rgb(153, 89, 54), rng.range(0.18, 0.74));
            quad(m, &Mat4::IDENTITY, [foot(p), foot(q), q, p], out, shade)?;
            rim.push(p);
        }
        rim.push(point(10));
        rib(
            m,
            Mat4::from_translation(out * 0.024),
            &rim,
            0.095,
            0.073,
            rgb(91, 56, 35),
        )
    }
}

pub(super) fn roof(m: &mut Mesh, seed: u32, rng: &mut SplitMix64) -> EngineResult<()> {
    let (lean, rise, green) = match seed % 4 {
        0 => (0.57, 1.09, rgb(47, 83, 60)),
        1 => (-0.23, 1.46, rgb(77, 98, 51)),
        2 => (-0.53, 1.16, rgb(48, 85, 80)),
        _ => (0.14, 1.57, rgb(67, 82, 38)),
    };
    let leaf = Leaf { lean, rise, green };
    for side in [-1., 1.] {
        leaf.half(m, side, rng)?;
        for face in [-1., 0., 1.] {
            leaf.infill(m, side, face, rng)?;
        }
    }
    let peak = leaf.at(1., 0., 0.);
    let ridge: Vec<_> = (0..=RUNS)
        .map(|i| leaf.at(1., 0., i as f32 / RUNS as f32))
        .collect();
    rib(m, Mat4::IDENTITY, &ridge, 0.132, 0.098, rgb(145, 80, 48))?;
    let curl: Vec<_> = (0..=13)
        .map(|i| {
            let t = i as f32 / 13.;
            let (s, c) = (t * TAU * 1.04).sin_cos();
            let r = 0.28 * (1. - t * 0.83);
            peak + Vec3::new(0., r * c - 0.28, -r * s)
        })
        .collect();
    rib(m, Mat4::IDENTITY, &curl, 0.096, 0.009, rgb(154, 108, 54))?;
    Ok(())
}
