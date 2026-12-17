//! Pointed ribs meet a folded skylight in Sylvaris. In the Golden Canopy
//! the forks cross, and each junction carries a small living crown.
use super::{Batch, Roof, Style};
use engine::{
    architecture::{sweep, Section},
    prelude::*,
};
use std::f32::consts::TAU;

const Y: Vec3 = Vec3::Y;

fn rib<const N: usize>(mesh: &mut Mesh, path: [(Vec3, f32); N], color: Color) -> EngineResult<()> {
    let n = if path.iter().all(|p| p.1 < 0.1) { 4 } else { 6 };
    let shape: [_; 6] = std::array::from_fn(|i| Vec2::from_angle(TAU * i as f32 / n as f32));
    let samples = path.map(|(center, r)| Section {
        center,
        scale: Vec2::splat(r),
    });
    mesh.append_translated(&sweep(&shape[..n], &samples, Y, color)?, Vec3::ZERO)
}

// A separate normal and barycentric coordinates per facet for Crown glass.
fn facet(mesh: &mut Mesh, [a, b, c]: [Vec3; 3], color: Color) -> EngineResult<()> {
    let n = (b - a).cross(c - a).normalize();
    let mut point = |p, uv| {
        let i = mesh.add_point(p)?;
        mesh.set_point_normal(i, n)?;
        mesh.set_point_color(i, color)?;
        mesh.set_point_uv(i, uv)?;
        Ok::<_, EngineError>(i)
    };
    let a = point(a, [0., 0.])?;
    let b = point(b, [1., 0.])?;
    let c = point(c, [0., 1.])?;
    mesh.add_triangle(a, b, c)?;
    mesh.add_triangle(c, b, a)
}

impl Batch {
    /// Grow the smaller arches out of the jambs. Work from the actual
    /// openings, including offset doors, blind party walls and upper floors.
    pub(super) fn surrounds(
        &mut self,
        style: Style,
        shell: &engine::settlement::building::HouseShape,
        base: Vec3,
        u: Vec3,
        v: Vec3,
    ) -> EngineResult<()> {
        let crystal = style == Style::Crystal;
        let (frame, tone, trim) = if crystal {
            (&mut self.frame, rgb(233, 239, 222), rgb(207, 165, 86))
        } else {
            (&mut self.wood, rgb(176, 125, 68), rgb(213, 164, 87))
        };
        for level in &shell.storeys {
            for w in &level.walls {
                let along = (u * (w.a1 - w.a0) as f32 + v * (w.b1 - w.b0) as f32).normalize();
                let out = u * along.dot(v) - v * along.dot(u);
                let origin = base + u * w.a0 as f32 + v * w.b0 as f32 + Y * level.y0 as f32;
                for o in &w.opens {
                    let rise = ((level.y1 - level.y0 - o.t1) as f32 - 0.06).min(1.25);
                    if rise < 0.19 {
                        continue;
                    }
                    let lintel = origin
                        + along * ((o.s1 + o.s0) * 0.5) as f32
                        + Y * o.t1 as f32
                        + out * 0.115;
                    let width = ((o.s1 - o.s0) * 0.5) as f32;
                    let r = if o.door { 0.122 } else { 0.069 };
                    let high = lintel + Y * rise + out * 0.09;
                    for sign in [-1., 1.] {
                        let edge = lintel + along * sign * (width + r + 0.039);
                        let foot = edge - Y * (o.t1 - o.t0) as f32;
                        let bend = along * sign * if crystal { 0.065 } else { 0.16 };
                        let knee = edge + Y * rise * 0.39 + bend * 0.22;
                        let shoulder =
                            knee.lerp(high, 0.42) + Y * rise * if crystal { 0.07 } else { 0.24 };
                        rib(
                            frame,
                            [
                                (foot, r * 1.14),
                                (foot.lerp(edge, 0.42) + bend, r * 0.70),
                                (edge, r),
                                (knee, r * 0.81),
                                (shoulder, r * 0.65),
                                (high, r * 0.39),
                            ],
                            tone,
                        )?;
                        if o.door {
                            // A second fork spreads over the door, leaving the full reveal clear.
                            rib(
                                frame,
                                [
                                    (foot.lerp(edge, 0.65), r * 0.62),
                                    (edge + bend * 1.45 + out * 0.11, r * 0.65),
                                    (knee + along * sign * 0.38 + out * 0.12, r * 0.48),
                                    (high + along * sign * (width + 0.85), 0.024),
                                ],
                                trim,
                            )?;
                        }
                    }
                    if o.door && rise > 0.42 {
                        let p = high + out * 0.04;
                        rib(
                            &mut self.glow,
                            [(p, 0.018), (p - Y * 0.16, 0.105), (p - Y * 0.34, 0.01)],
                            rgb(255, 176, 77),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn pier(&mut self, style: Style, foot: Vec3, cap: Vec3) -> EngineResult<()> {
        let neck = foot.with_y(cap.y - 0.9);
        let elbow = neck.lerp(cap, 0.42) - Y * 0.12;
        match style {
            Style::Crystal => rib(
                &mut self.frame,
                [
                    (foot, 0.15),
                    (foot + Y * 0.44, 0.097),
                    (neck, 0.078),
                    (elbow, 0.11),
                    (cap, 0.18),
                ],
                rgb(225, 230, 218),
            ),
            Style::Arbor => {
                let turn = Y.cross(cap - foot).normalize_or_zero() * 0.095;
                for sign in [-1., 1.] {
                    rib(
                        &mut self.wood,
                        [
                            (foot, 0.16),
                            (foot.lerp(neck, 0.42) + turn * sign, 0.095),
                            (neck - turn * sign, 0.086),
                            (elbow, 0.12),
                            (cap + turn * sign, 0.14),
                        ],
                        rgb(161, 112, 61),
                    )?;
                }
                Ok(())
            }
        }
    }

    pub(super) fn raise(&mut self, style: Style, roof: Roof, sanctuary: bool) -> EngineResult<()> {
        let Roof {
            centre: c,
            across: u,
            into: v,
            seed,
        } = roof;
        let size = u.length().min(v.length()).clamp(1.7, 6.);
        let h = size * (0.82 + 0.057 * (seed % 9) as f32);
        let ivory = rgb(227, 228, 217);
        let gold = rgb(213, 169, 94);
        let bark = rgb(161, 112, 61);
        let crystal = style == Style::Crystal;
        let frame = if crystal {
            &mut self.frame
        } else {
            &mut self.wood
        };
        // Corner to corner, leave a tall opening beneath each springing.
        let corners = [-u - v, u - v, u + v, -u + v];
        let mut peaks = [c; 4];
        for i in 0..4 {
            let a = c + corners[i];
            let b = c + corners[(i + 1) % 4];
            let skew = if crystal {
                0.5
            } else {
                0.39 + 0.05 * ((seed as usize + i) % 5) as f32
            };
            let mid = a.lerp(b, skew);
            let peak = mid + Y * h * if crystal { 0.70 } else { 0.59 };
            peaks[i] = peak;
            rib(
                frame,
                [(a, 0.14), (mid, 0.10), (b, 0.14)],
                if crystal { gold } else { bark },
            )?;
            for end in [a, b] {
                let fork = end.lerp(mid, 0.14) + Y * h * 0.38;
                let tip = if crystal { peak } else { peak.lerp(end, -0.23) };
                rib(
                    frame,
                    [
                        (end, 0.18),
                        (end.lerp(fork, 0.48) - Y * h * 0.045, 0.139),
                        (fork, 0.112),
                        (peak.lerp(fork, 0.47) + Y * h * 0.04, 0.087),
                        (tip, 0.049),
                    ],
                    if crystal { ivory } else { bark },
                )?;
                if !crystal {
                    rib(
                        frame,
                        [
                            (end, 0.11),
                            (end.lerp(mid, 0.53) + Y * h * 0.13, 0.079),
                            (peak, 0.04),
                        ],
                        rgb(126, 80, 40),
                    )?;
                }
            }
            if i % 2 == 0 {
                let r = (size * 0.063).min(0.24);
                rib(
                    &mut self.glow,
                    [
                        (peak, 0.021),
                        (peak - Y * r * 1.72, r),
                        (peak - Y * r * 3.35, 0.012),
                    ],
                    rgb(255, 169, 71),
                )?;
            }
        }
        if sanctuary {
            return Ok(());
        }
        if crystal {
            let peak = c + Y * h * 1.75;
            for i in 0..4 {
                let a = c + corners[i];
                let knee = c + corners[i] * 0.55 + Y * h * 0.82;
                let tip = c + corners[i] * 0.96 + Y * h * if i % 2 == 0 { 1.19 } else { 0.96 };
                rib(frame, [(a, 0.17), (knee, 0.12), (peak, 0.036)], ivory)?;
                rib(frame, [(a, 0.115), (tip, 0.02)], ivory)?;
                for (j, p) in [peaks[i], peaks[(i + 3) % 4]].into_iter().enumerate() {
                    let tone = if j == 0 {
                        rgba(72, 134, 188, 153)
                    } else {
                        rgba(172, 216, 240, 126)
                    };
                    facet(&mut self.glass, [a, p, knee], tone)?;
                    facet(&mut self.glass, [knee, p, peak], tone)?;
                    let edge = p.lerp(a, 0.64) + Y * h * 0.23;
                    facet(&mut self.glass, [a, edge, tip], rgba(126, 188, 221, 139))?;
                    rib(frame, [(a, 0.069), (edge, 0.052), (tip, 0.015)], ivory)?;
                }
                rib(frame, [(peaks[i], 0.057), (peak, 0.022)], gold)?;
            }
            rib(
                frame,
                [
                    (peak - Y * 0.14, 0.15),
                    (peak + Y * 0.18, 0.104),
                    (peak + Y * h * 0.25, 0.01),
                ],
                gold,
            )?;
        } else {
            self.orchard(roof, peaks, size, h)?;
        }
        Ok(())
    }

    fn orchard(&mut self, roof: Roof, peaks: [Vec3; 4], size: f32, h: f32) -> EngineResult<()> {
        let Roof {
            centre: c,
            across: u,
            into: v,
            seed,
        } = roof;
        let frame = &mut self.wood;
        let bark = rgb(161, 112, 61);
        self.leaves.push((c, size * 1.92));
        // Alternating forks grow towards two off-centre orchard seats.
        let lean = if seed % 2 == 0 { 0.19 } else { -0.19 };
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            let joint = c + v * s * 0.37 + u * lean * s + Y * h * (0.62 + 0.13 * i as f32);
            for sign in [-1., 1.] {
                let root = c + u * sign + v * s;
                rib(
                    frame,
                    [
                        (root, 0.245),
                        (root.lerp(joint, 0.23) + Y * h * 0.26, 0.19),
                        (root.lerp(joint, 0.60) + Y * h * 0.20, 0.145),
                        (joint, 0.115),
                    ],
                    bark,
                )?;
            }
            rib(
                frame,
                [
                    (peaks[i * 2], 0.095),
                    (joint, 0.15),
                    (c + Y * h * 0.52, 0.165),
                ],
                bark,
            )?;
            // Start at the weather deck so the foliage encloses the
            // forks. Low outer crowns spread down towards each eave.
            for side in [-1., 1.] {
                let offset = if side == s { 0.13 } else { -0.03 };
                let root = c + v * s * (0.52 + offset) + u * (side * 0.53 + lean * 0.46 * s);
                self.leaves.push((
                    root,
                    size * (1.31 + offset + 0.06 * ((seed as usize + i) % 4) as f32),
                ));
            }
        }
        Ok(())
    }
}
