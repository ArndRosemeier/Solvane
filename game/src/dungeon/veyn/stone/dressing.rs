//! Quarantine signs and the two promises seen from the road.
use super::*;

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
            let mut globe = Mesh::cylinder(at, Vec3::Y, 0.17, 0.41, 8, rgb(255, 176, 77))?;
            globe.set_surface_material(SurfaceMaterial {
                emission: 2.4,
                ..SurfaceMaterial::GLOWING
            });
            mesh.append_translated(&globe, Vec3::ZERO)?;
            self.out.lamps.push(
                Lamp::point(self.site.point(u, 3.57, v), rgb(255, 188, 115), 6.5, 5.1)
                    .flicker(0.06),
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
        for row in 0..3 {
            let z = 34. + row as f32 * 0.44;
            let y = 0.93 + row as f32 * 0.43;
            self.trim
                .add_box([8.2, y * 0.5, z], [5.4, y, 0.435], rgb(97, 74, 58))?;
            for i in 0..23 {
                let x = 5.75 + i as f32 * 0.218;
                let h = 0.14 + ((13 * i + row * 7) % 17) as f32 * 0.03;
                drum(
                    &mut self.trim,
                    Vec3::new(x, y + 0.5 * h, z),
                    0.054,
                    h,
                    rgb(246, 219, 161),
                )?;
                drum(
                    &mut self.lights,
                    Vec3::new(x, y + h + 0.061, z),
                    0.035,
                    0.125,
                    rgb(255, 146, 42),
                )?;
            }
        }
        for u in [6.8, 9.6] {
            self.out.lamps.push(
                Lamp::point(self.site.point(u, 2.1, 34.2), rgb(255, 141, 54), 7.6, 4.4)
                    .flicker(0.14),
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
            let eave = pt(0.5 + 4.5 * s, 4.88);
            let peak = pt(0.5, 9.56);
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
            for j in 0..22 {
                let t = j as f32;
                let r = 0.16 + 0.145 * (1. + (t * 3.86).sin());
                let p = Vec3::new(
                    0.5 + s * 3.75 + r * 0.54 * (2. * t).sin(),
                    0.81 + t * 0.17,
                    33.18 - r * 0.54,
                );
                drum(&mut self.trim, p, r, r * 0.21, rgb(205, 186, 128))?;
                drum(
                    &mut self.trim,
                    p + Vec3::Y * r * 0.12,
                    r * 0.84,
                    r * 0.12,
                    rgb(177, 149, 97),
                )?;
            }
        }
        Ok(())
    }

    pub(super) fn vines(&mut self) -> EngineResult<()> {
        // Root the stems at coping level. Each leaf folds down from the
        // stem onto the face of the stone, growing sparser at the tips.
        for (start, tangent, normal) in [
            (Vec3::new(-3.21, 4.18, 6.6), Vec3::Z, Vec3::X),
            (Vec3::new(10.55, 5.35, 6.6), Vec3::Z, -Vec3::X),
            (Vec3::new(-3.98, 5., 33.16), Vec3::X, -Vec3::Z),
            (Vec3::new(-10.22, 6.25, -0.54), Vec3::X, -Vec3::Z),
        ] {
            for j in 0..13 {
                let mut p = start + tangent * j as f32 * 0.43;
                beam(&mut self.trim, p - normal * 0.18, p, 0.036, rgb(87, 80, 40))?;
                for i in 0..(5 + j * 9 % 14) {
                    let t = (j * 17 + i * 3) as f32;
                    let q = p + tangent * (0.14 * t.sin()) - Vec3::Y * 0.17;
                    beam(&mut self.trim, p, q, 0.022, rgb(88, 80, 40))?;
                    let side = tangent * (0.12 * t.cos()) + normal * 0.05;
                    let end = q + side * 2. - Vec3::Y * 0.18;
                    let leaf = if i % 3 == 0 {
                        rgb(132, 139, 62)
                    } else {
                        rgb(70, 96, 44)
                    };
                    let width = tangent * 0.093;
                    for face in [normal, -normal] {
                        quad(
                            &mut self.trim,
                            &Mat4::IDENTITY,
                            [p, q + side - width, end, q + side + width],
                            face,
                            leaf,
                        )?;
                    }
                    p = q;
                }
            }
        }
        Ok(())
    }
}
