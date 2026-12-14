//! Quarantine signs and the two promises seen from the road.
use super::*;
use crate::title::{lathe, Facing};

fn ring(mesh: &mut Mesh, center: Vec3, r: f32, size: f32, color: Color) -> EngineResult<()> {
    let edge = |i: i32| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 16.).sin_cos();
        center + Vec3::new(s, c, 0.) * r
    };
    for i in 0..16 {
        beam(mesh, edge(i), edge(i + 1), size, color)?;
    }
    Ok(())
}

fn drum(mesh: &mut Mesh, p: Vec3, r: f32, h: f32, color: Color) -> EngineResult<()> {
    mesh.append_translated(&Mesh::cylinder(p, Vec3::Y, r, h, 10, color)?, Vec3::ZERO)
}

impl Builder {
    pub(super) fn finial(&mut self, base: Vec3, h: f32) -> EngineResult<()> {
        for (t, r) in [
            (0.12, 0.21),
            (0.37, 0.16),
            (0.57, 0.2),
            (0.72, 0.1),
            (0.88, 0.065),
        ] {
            drum(
                &mut self.trim,
                base + Vec3::Y * h * t,
                r * h,
                0.25 * h,
                rgb(192, 174, 144),
            )?;
        }
        Ok(())
    }

    pub(super) fn pendants(&mut self, u: f32, top: f32) -> EngineResult<Mesh> {
        let mut mesh = Mesh::new();
        for v in [10.5, 17., 23.5] {
            let at = Vec3::new(u, 3.8, v);
            let black = rgb(65, 49, 41);
            beam(&mut mesh, at, Vec3::new(u, top + 0.07, v), 0.033, black)?;
            for h in [-0.23, 0.23] {
                drum(&mut mesh, at + Vec3::Y * h, 0.26, 0.06, black)?;
            }
            for s in [-1., 1.] {
                for t in [-1., 1.] {
                    mesh.add_box(
                        at + Vec3::new(s * 0.15, 0., t * 0.15),
                        [0.032, 0.45, 0.032],
                        black,
                    )?;
                }
            }
            // Leave air between the flame and its cage, especially from below.
            let brass = rgb(153, 117, 67);
            drum(&mut mesh, at - Vec3::Y * 0.175, 0.11, 0.065, brass)?;
            drum(&mut mesh, at + Vec3::Y * 0.285, 0.14, 0.06, brass)?;
            let mut globe = lathe(
                &[
                    (0.042, -0.15),
                    (0.089, -0.064),
                    (0.065, 0.042),
                    (0.008, 0.148),
                ],
                8,
                rgb(246, 191, 110),
                Facing::Out,
                &|_, _| true,
            )?;
            globe.set_surface_material(SurfaceMaterial {
                emission: 1.15,
                ..SurfaceMaterial::GLOWING
            });
            mesh.append_translated(&globe, at)?;
            self.out.lamps.push(
                Lamp::point(self.site.point(u, 3.57, v), rgb(255, 223, 177), 3.25, 4.7)
                    .flicker(0.035),
            );
        }
        Ok(mesh)
    }

    // The ribbons have a rolled fold, two unequal tails and a pale selvedge.
    // They silhouette against the open arches even in monochrome.
    pub(super) fn linen(&mut self, v: f32, i: i32) -> EngineResult<()> {
        let p = Vec3::new(10.49, 3.18, v);
        let iron = rgb(72, 57, 51);
        beam(&mut self.bronze, p, p + Vec3::X * 0.39, 0.066, iron)?;
        ring(&mut self.bronze, p, 0.16, 0.03, iron)?;
        for (h, w) in [(0.17, 0.96), (0.41, 0.85), (2.46, 0.84), (2.59, 0.95)] {
            self.trim
                .add_box([11., h, v], [w, 0.16, w], rgb(185, 168, 142))?;
        }
        for side in [-1., 1.] {
            let point = |j: i32, k: i32| {
                let t = j as f32 / 9.;
                let x = k as f32 / 4. - 0.5;
                p + Vec3::new(
                    -t * (0.6 + 0.055 * i as f32) + 0.06 * (8. * t + 3. * x).sin(),
                    -0.15 - t * (1.28 + 0.22 * side) + t * x * 0.14,
                    (side * 0.44 + x * 0.31) * t + 0.09 * x + 0.08 * (6. * t).sin(),
                )
            };
            for j in 0..9 {
                for k in 0..4 {
                    let points = [
                        point(j, k),
                        point(j, k + 1),
                        point(j + 1, k + 1),
                        point(j + 1, k),
                    ];
                    let n = (points[1] - points[0])
                        .cross(points[3] - points[0])
                        .normalize();
                    let color = if k == 0 {
                        rgb(185, 213, 218)
                    } else {
                        rgb(56, 106, 155)
                    };
                    for face in [n, -n] {
                        quad(&mut self.trim, &Mat4::IDENTITY, points, face, color)?;
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn rear(&mut self) -> EngineResult<()> {
        // The small choir is on the arcade side so the garden wall never
        // masks it from A. Only the upper tracery opens to the sky.
        self.wall([-10.5, 0., 34.], [13., 5.8, 0.82], 0.)?;
        self.wall([0.5, 0., 35.48], [9., 4.7, 0.7], 0.)?;
        for u in [-4., 5.] {
            self.wall([u, 0., 34.47], [2.5, 5., 0.58], 90.)?;
        }
        self.wall([14.2, 0., 34.], [5.6, 6.65, 0.82], 0.)?;
        self.arch([8.2, 0., 33.75], [6.4, 14., 0.9], 0., [5.2, 7.45, 5.48])?;
        self.wall([8.2, 0., 35.56], [6.4, 6.65, 0.7], 0.)?;
        for s in [-1., 1.] {
            let u = 8.2 + s * 2.9;
            self.wall([u, 0., 34.82], [1.68, 6.65, 0.6], 90.)?;
            self.wall([u, 0., 33.17], [0.83, 12.85, 0.84], 0.)?;
            self.wall([u, 12.85, 33.17], [1., 0.25, 1.], 0.)?;
            self.finial(Vec3::new(u, 13.1, 33.17), 1.85)?;
            let p = Vec3::new(8.2, 10.6, 33.6);
            ring(
                &mut self.trim,
                p + Vec3::X * s * 0.55,
                0.55,
                0.16,
                rgb(186, 163, 137),
            )?;
            for d in [-1., 1.] {
                let a = Vec3::new(8.2 + s * 1.3 + d * 1.28, 5.55, 33.6);
                beam(
                    &mut self.trim,
                    a,
                    a + Vec3::Y * 2.35,
                    0.14,
                    rgb(182, 164, 143),
                )?;
                beam(
                    &mut self.trim,
                    a + Vec3::Y * 2.35,
                    a + Vec3::new(-d * 1.28, 4.26, 0.),
                    0.14,
                    rgb(182, 164, 143),
                )?;
            }
        }
        ring(
            &mut self.trim,
            Vec3::new(8.2, 11.56, 33.6),
            0.55,
            0.16,
            rgb(186, 163, 137),
        )?;
        let iron = rgb(71, 53, 43);
        // Individual bars, not a sight-blocking slab. Gaps admit rays and
        // are narrower than a capsule. The upper stone is well above a jump.
        for i in -10_i32..=10 {
            let u = 8.2 + i as f32 * 0.25;
            let w = if i % 5 == 0 { 0.095 } else { 0.048 };
            let p = Vec3::new(u, 2.8, 33.44);
            self.bronze.add_box(p, [w, 5.6, w], iron)?;
            self.out
                .solids
                .push((self.site.place(u, p.y, p.z, 0.), Vec3::new(w, 5.6, w) * 0.5));
            for h in [0.67, 4.02, 5.45] {
                self.bronze
                    .add_box([u, h, p.z], [0.112, 0.16, 0.111], rgb(154, 108, 62))?;
            }
            if i % 5 == 0 {
                for s in [-1., 1.] {
                    beam(
                        &mut self.bronze,
                        Vec3::new(u, 4., p.z),
                        Vec3::new(u + s * 0.625, 5.16, p.z),
                        0.058,
                        iron,
                    )?;
                }
            }
        }
        for h in [0.67, 4.02, 5.45] {
            self.bronze
                .add_box([8.2, h, 33.43], [5.38, 0.094, 0.095], iron)?;
        }
        let flame = lathe(
            &[(0.007, 0.012), (0.026, 0.041), (0.003, 0.105)],
            6,
            rgb(242, 165, 68),
            Facing::Out,
            &|_, _| true,
        )?;
        for row in 0..3 {
            let z = 34. + row as f32 * 0.44;
            let y = 0.93 + row as f32 * 0.43;
            self.trim
                .add_box([8.2, y * 0.5, z], [5.4, y, 0.435], rgb(97, 74, 58))?;
            // Gather offerings in small banks. Leave dark space between
            // them and at the far left where the pyre overlaps the choir.
            for side in [-1., 1.] {
                for i in 0..6 {
                    let k = (i * 7 + row * 5 + if side > 0. { 3 } else { 0 }) % 11;
                    let x = 8.03 + side * (0.5 + 0.318 * i as f32 + 0.012 * k as f32);
                    let p = Vec3::new(x, y, z + 0.017 * (k as f32 - 5.));
                    let h = 0.11 + 0.026 * k as f32;
                    drum(
                        &mut self.bronze,
                        p + Vec3::Y * 0.018,
                        0.087,
                        0.036,
                        rgb(143, 104, 57),
                    )?;
                    drum(
                        &mut self.trim,
                        p + Vec3::Y * (0.036 + h * 0.5),
                        0.049,
                        h,
                        rgb(223, 199, 157),
                    )?;
                    let wick = p + Vec3::Y * (h + 0.036);
                    drum(
                        &mut self.trim,
                        wick + Vec3::Y * 0.01,
                        0.006,
                        0.026,
                        rgb(55, 39, 26),
                    )?;
                    if k > 1 {
                        self.lights.append_translated(&flame, wick)?;
                    }
                }
            }
        }
        for u in [6.8, 9.6] {
            self.out.lamps.push(
                Lamp::point(
                    self.site.point(u, 2.1, 34.2),
                    rgb(255, 196, 128),
                    2.15,
                    2.85,
                )
                .flicker(0.07),
            );
        }
        Ok(())
    }

    pub(super) fn greenhouse(&mut self) -> EngineResult<()> {
        let copper = rgb(156, 104, 63);
        let green = rgb(70, 119, 109);
        let mut panes = Mesh::new();
        // One translucent surface, broken towards the peak. Cut each last
        // light against the sloping roof instead of filling the gable.
        let top = |x: f32| 9.56 - (x - 0.5).abs() * 1.04;
        let pt = |x, h| Vec3::new(x, h, 33.18);
        for col in 0..=12 {
            let x = -4. + col as f32 * 0.75;
            beam(
                &mut self.bronze,
                pt(x, 0.),
                pt(x, top(x)),
                if col % 3 == 0 { 0.12 } else { 0.064 },
                copper,
            )?;
            if col == 12 {
                break;
            }
            let end = x + 0.75;
            for row in 0..9 {
                let y = 0.56 + row as f32;
                if y >= top(x).max(top(end)) {
                    break;
                }
                let (a, b) = if x < 0.5 {
                    ((0.5_f32 - (9.56 - y) / 1.04).max(x), end)
                } else {
                    (x, (0.5_f32 + (9.56 - y) / 1.04).min(end))
                };
                if b - a < 0.01 {
                    continue;
                }
                beam(&mut self.bronze, pt(a, y), pt(b, y), 0.059, green)?;
                let k = (col * 5 + row * 7) % 11;
                if row >= 4 && k < 2 {
                    continue;
                }
                let y1: f32 = y + 1.;
                let p = [
                    pt(a, y),
                    pt(b, y),
                    pt(b, y1.min(top(b))),
                    pt(a, y1.min(top(a))),
                ];
                // Only three corners remain where the rafter meets a rail.
                let mut ids = Vec::with_capacity(4);
                for i in [3, 2, 1, 0] {
                    if i >= 2 && (p[i] - p[3 - i]).length() < 0.001 {
                        continue;
                    }
                    let id = panes.add_point(p[i])?;
                    panes.set_point_normal(id, -Vec3::Z)?;
                    panes.set_point_color(
                        id,
                        rgb(110, 166, 153).with_alpha(0.27 + k as f32 * 0.027),
                    )?;
                    ids.push(id);
                }
                panes.add_face(&ids)?;
                if k == 3 || k == 7 {
                    let sh = Vec3::Z * 0.026;
                    beam(&mut self.bronze, p[0] - sh, p[2] - sh, 0.026, green)?;
                }
            }
        }
        panes.set_surface_material(SurfaceMaterial {
            roughness: 0.19,
            metallic: 0.28,
            ..Default::default()
        });
        self.out
            .pieces
            .push((panes.prepare(), self.site.place(0., 0., 0., 0.)));
        self.out.solids.push((
            self.site.place(0.5, 2.4, 33.18, 0.),
            Vec3::new(4.5, 2.4, 0.06),
        ));
        self.wall([0.5, 0., 33.18], [9., 0.54, 0.32], 0.)?;
        for s in [-1., 1.] {
            let [eave, peak] = gable(s);
            let depth = Vec3::Z * 2.35;
            for step in 0..=3 {
                let z = depth * step as f32 / 3.;
                beam(&mut self.bronze, eave + z, peak + z, 0.16, copper)?;
            }
            quad(
                &mut self.trim,
                &Mat4::IDENTITY,
                [eave, peak, peak + depth, eave + depth],
                Vec3::new(s, 1., 0.),
                green,
            )?;
            for i in 0..=8 {
                let p = eave.lerp(peak, i as f32 / 8.);
                beam(&mut self.bronze, p, p + depth, 0.07, copper)?;
            }
            let center = 0.5 + 2.67 * s;
            for step in 0..4 {
                let y = 0.82 + 0.98 * step as f32;
                self.trim
                    .add_box([center, y, 34.06], [2.68, 0.09, 0.66], rgb(109, 76, 45))?;
                for j in 0..6 {
                    let x = center - 1.11 + j as f32 * 0.44;
                    let h = 0.22 + 0.063 * ((step * 5 + j * 7) % 6) as f32;
                    let pot = if j % 3 == 1 {
                        rgb(179, 113, 71)
                    } else {
                        rgb(141, 162, 112)
                    };
                    drum(
                        &mut self.trim,
                        Vec3::new(x, y + 0.042 + h * 0.5, 34.),
                        0.138,
                        h,
                        pot,
                    )?;
                    drum(
                        &mut self.trim,
                        Vec3::new(x, y + 0.08 + h, 34.),
                        0.085,
                        0.096,
                        pot,
                    )?;
                }
            }
            for dx in [-1.22, 1.22] {
                self.trim
                    .add_box([center + dx, 2., 34.26], [0.12, 4., 0.12], rgb(102, 74, 53))?;
            }
            self.out.lamps.push(Lamp::point(
                self.site.point(center, 2.6, 33.78),
                rgb(184, 216, 139),
                3.7,
                3.8,
            ));
        }
        self.finial(pt(0.5, 9.56), 1.1)?;
        // Sage-white bracket fungi climb the rusted end stanchions.
        for s in [-1., 1.] {
            for j in 0..17 {
                let t = j as f32;
                let phase = 3.86 * t + 1.7 * s;
                let r = 0.265 + 0.119 * phase.sin();
                let h = 0.79 + t * 0.203 + 0.037 * (t * 1.8 + s).cos();
                bracket(&mut self.trim, pt(0.5 + s * 3.75, h), r, phase)?;
            }
        }
        Ok(())
    }

    pub(super) fn vines(&mut self) -> EngineResult<()> {
        // Use the aqueduct's leaf atlas and growth at both distances. The
        // courtyard has one local frame, so all of its ivy can share a draw.
        let mut ivy = IvyGrowth::new(
            Ivy {
                sprig: 0.27,
                hang: 1.94,
                strands_per_m: 3.2,
                color: rgb(105, 129, 64),
                ..Ivy::default()
            },
            482,
        );
        // Broken runs over the shoulders, leaving daylight at each arch
        // crown and a clear view of the linen, lanterns and patrolling hound.
        for (start, end) in [
            (6.12, 7.16),
            (10.53, 12.35),
            (16.71, 17.43),
            (21.5, 23.55),
            (27.18, 27.96),
        ] {
            let at = |v| Vec3::new(10.64, 5.4, v);
            ivy.hang(&[at(start), at(end)], -Vec3::X);
        }

        // Climb only the uninterrupted faces. The damp garden wall has
        // overlapping growth from the paving and the lip of the vault.
        let garden = GATE[0] + WIDTH * 0.5 + 0.7;
        for (mid, width, height) in [(7.52, 2.8, 4.2), (13.6, 1.55, 2.4), (25.5, 3.4, 3.8)] {
            ivy.climb(Vec3::new(garden, 0., mid), Vec3::Z, Vec3::X, width, height);
        }
        for (start, end) in [(6.15, 9.8), (12., 13.2), (19.1, 21.3), (25.8, 27.7)] {
            let at = |v| Vec3::new(garden, 4.2, v);
            ivy.hang(&[at(start), at(end)], Vec3::X);
        }
        for (mid, width, height) in [(8.2, 2.6, 4.9), (19.7, 1.6, 2.8)] {
            ivy.climb(Vec3::new(16.45, 0., mid), -Vec3::Z, -Vec3::X, width, height);
        }
        ivy.climb(Vec3::new(-8., 0., -0.5), Vec3::X, -Vec3::Z, 4.4, 6.9);
        ivy.climb(Vec3::new(14., 0., 33.59), Vec3::X, -Vec3::Z, 3.3, 6.65);

        // Trail from the actual sloping copper rails. Leave the central
        // panes and the two columns of shelf fungi in view.
        for (side, from, to) in [(-1., 0.08, 0.56), (1., 0.24, 0.48)] {
            let [eave, peak] = gable(side);
            ivy.hang(&[eave.lerp(peak, from), eave.lerp(peak, to)], -Vec3::Z);
        }
        let model = ivy.build()?;
        self.out.fringe.push((
            model.near.prepare(),
            model.far.prepare(),
            self.site.place(0., 0., 0., 0.),
        ));
        Ok(())
    }
}

fn gable(side: f32) -> [Vec3; 2] {
    [
        Vec3::new(0.5 + 4.5 * side, 4.88, 33.18),
        Vec3::new(0.5, 9.56, 33.18),
    ]
}

// A fan attached to the front of a mullion, with a thin pale lip,
// a darker growth ring and a tilted underside leading back to the wood.
fn bracket(mesh: &mut Mesh, root: Vec3, radius: f32, phase: f32) -> EngineResult<()> {
    let section = |i: i32| {
        let angle = std::f32::consts::PI * (i as f32 / 12. - 0.5);
        let (x, depth) = angle.sin_cos();
        let wave = (angle * 5. + phase).sin();
        let contour = 1. + 0.09 * wave + 0.06 * (angle * 9. - phase).cos();
        let tilt = x * phase.cos() * 0.18 + wave * 0.06;
        let width = x * (0.066 + 1.7 * depth) + 0.49 * phase.sin() * depth;
        let edge = Vec3::new(width, tilt, -1.42 * depth) * contour;
        let at = |r: f32, y: f32| root + (edge * r + Vec3::Y * y) * radius;
        [
            at(0.04, -0.27),
            at(1., -0.054),
            at(1., 0.022),
            at(0.8, 0.086),
            at(0.04, 0.16),
        ]
    };
    let mut a = section(0);
    for i in 1..=12 {
        let b = section(i);
        for (k, color) in [
            rgb(132, 118, 89),
            rgb(215, 205, 164),
            rgb(166, 152, 108),
            rgb(115, 109, 77),
        ]
        .into_iter()
        .enumerate()
        {
            let face = [a[k], b[k], b[k + 1], a[k + 1]];
            let n = (a[k + 1] - a[k]).cross(b[k] - a[k]);
            quad(mesh, &Mat4::IDENTITY, face, n, color)?;
        }
        a = b;
    }
    Ok(())
}
