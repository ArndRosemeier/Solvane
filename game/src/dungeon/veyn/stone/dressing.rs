//! Quarantine signs and the two promises seen from the road.
use super::*;
use crate::title::{lathe, Facing};

pub(super) fn ring(
    mesh: &mut Mesh,
    center: Vec3,
    r: f32,
    size: f32,
    color: Color,
) -> EngineResult<()> {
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

    pub(super) fn pendants(&mut self, u: f32, top: f32, bays: [f32; 3]) -> EngineResult<Mesh> {
        let mut mesh = Mesh::new();
        for v in bays {
            self.pendant(
                &mut mesh,
                Vec3::new(u, 3.8, v),
                top,
                rgb(255, 223, 177),
                4.7,
            )?;
        }
        Ok(mesh)
    }

    pub(super) fn pendant(
        &mut self,
        mesh: &mut Mesh,
        at: Vec3,
        top: f32,
        tint: Color,
        range: f32,
    ) -> EngineResult<()> {
        let u = at.x;
        let v = at.z;
        let black = rgb(65, 49, 41);
        beam(mesh, at, Vec3::new(u, top + 0.07, v), 0.033, black)?;
        for h in [-0.23, 0.23] {
            drum(mesh, at + Vec3::Y * h, 0.26, 0.06, black)?;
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
        drum(mesh, at - Vec3::Y * 0.175, 0.11, 0.065, brass)?;
        drum(mesh, at + Vec3::Y * 0.285, 0.14, 0.06, brass)?;
        let mut globe = lathe(
            &[
                (0.042, -0.15),
                (0.089, -0.064),
                (0.065, 0.042),
                (0.008, 0.148),
            ],
            8,
            tint,
            Facing::Out,
            &|_, _| true,
        )?;
        globe.set_surface_material(SurfaceMaterial {
            emission: 1.15,
            ..SurfaceMaterial::GLOWING
        });
        mesh.append_translated(&globe, at)?;
        self.out.lamps.push(
            Lamp::point(self.site.point(u, at.y - 0.23, v), tint, 3.25, range)
                // The moving fire is a fill, as in the original cloister.
                // A shadow cube per pendant multiplies the outdoor draw work.
                .shadows(false)
                .flicker(0.035),
        );
        Ok(())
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
        self.herb_store()?;
        let [u, v] = super::super::NAVE_GATE;
        let half = super::super::GLASS_WIDTH / 2.;
        for (l, r) in [(11.4, u - half), (u + half, 21.)] {
            self.wall([(l + r) * 0.5, 0., v], [r - l, 17., 0.82], 0.)?;
        }
        self.wall([u, HEIGHT, v], [half * 2., 17. - HEIGHT, 0.82], 0.)?;
        self.wall([8.2, 14., 33.75], [6.4, 3., 0.9], 0.)?;
        self.arch([8.2, 0., 33.75], [6.4, 14., 0.9], 0., [5.2, 7.45, 5.48])?;
        // The entire lower screen now travels up on its inside bolt.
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
        for i in -10_i32..=10 {
            let u = 8.2 + i as f32 * 0.25;
            self.bronze
                .add_box([u, 4.46, 33.55], [0.049, 2.32, 0.071], iron)?;
        }
        for y in [HEIGHT + 0.06, 5.55] {
            self.bronze
                .add_box([8.2, y, 33.55], [5.3, 0.12, 0.16], rgb(156, 109, 66))?;
        }
        Ok(())
    }

    pub(super) fn apothecary_shelves(
        &mut self,
        mid: f32,
        front: f32,
        half: f32,
    ) -> EngineResult<()> {
        for s in [-1., 1.] {
            // Centre each shelf in a side light. The clay pots leave the entrance clear.
            let center = mid + (half - 1.5) * s;
            let shelf = front + 0.88;
            self.out.solids.push((
                self.site.place(center, 2., shelf, 0.),
                Vec3::new(1.34, 2., 0.33),
            ));
            for step in 0..4 {
                let y = 0.82 + 0.98 * step as f32;
                self.trim
                    .add_box([center, y, shelf], [2.68, 0.09, 0.66], rgb(109, 76, 45))?;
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
                        Vec3::new(x, y + 0.042 + h * 0.5, shelf - 0.06),
                        0.138,
                        h,
                        pot,
                    )?;
                    drum(
                        &mut self.trim,
                        Vec3::new(x, y + 0.08 + h, shelf - 0.06),
                        0.085,
                        0.096,
                        pot,
                    )?;
                }
            }
            for dx in [-1.22, 1.22] {
                self.trim.add_box(
                    [center + dx, 2., shelf + 0.2],
                    [0.12, 4., 0.12],
                    rgb(102, 74, 53),
                )?;
            }
            self.out.lamps.push(Lamp::point(
                self.site.point(center, 2.6, shelf - 0.28),
                rgb(184, 216, 139),
                3.7,
                3.8,
            ));
        }
        let pt = |x, h| Vec3::new(x, h, front);
        // Sage-white bracket fungi climb the rusted end stanchions.
        for s in [-1., 1.] {
            for j in 0..17 {
                let t = j as f32;
                let phase = 3.86 * t + 1.7 * s;
                let r = 0.265 + 0.119 * phase.sin();
                let h = 0.79 + t * 0.203 + 0.037 * (t * 1.8 + s).cos();
                bracket(&mut self.trim, pt(mid + s * (half - 0.75), h), r, phase)?;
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
        // Keep the opening free when the glass leaves swing inward.
        ivy.climb(Vec3::new(16., 0., 33.59), Vec3::X, -Vec3::Z, 0.68, 6.65);

        // The postern walk catches runoff along the western coping.
        for (start, end) in [
            (34.3, 36.1),
            (38.4, 41.8),
            (42.1, 43.),
            (46.1, 50.7),
            (54.6, 58.4),
            (59.2, 62.2),
        ] {
            let at = |v| Vec3::new(-16.32, 3.69, v);
            ivy.hang(&[at(start), at(end)], Vec3::X);
            ivy.climb(
                Vec3::new(-16.43, 0., 0.5 * (start + end)),
                Vec3::Z,
                Vec3::X,
                (end - start) * 0.68,
                2.4,
            );
        }
        ivy.hang(
            &[Vec3::new(-9.78, 3.06, 54.1), Vec3::new(-9.78, 3.06, 58.)],
            -Vec3::X,
        );
        ivy.climb(Vec3::new(-12.32, 0., 50.), -Vec3::Z, -Vec3::X, 4., 5.6);
        self.glass_ivy(&mut ivy);
        let model = ivy.build()?;
        self.out.fringe.push((
            model.near.prepare(),
            model.far.prepare(),
            self.site.place(0., 0., 0., 0.),
        ));
        Ok(())
    }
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
