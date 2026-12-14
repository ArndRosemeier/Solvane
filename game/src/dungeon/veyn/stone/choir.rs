//! The vaulted nave in the abbey frame. The hollow sun hangs on two
//! gilded stays. Its missing rays recur underfoot, pointing to the altar.
use super::*;
use std::f32::consts::TAU;

const COURT: [f32; 4] = super::super::Cloister::COURTS[2];
const AXIS: f32 = (COURT[0] + COURT[1]) * 0.5;
const HALF: f32 = 7.;
const SPRING: f32 = 9.1;
const RISE: f32 = 7.9;
const TOP: f32 = SPRING + RISE;
const SILL: f32 = 2.7;
const FRONT: f32 = COURT[2];
const REAR: f32 = COURT[3];
const LENGTH: f32 = REAR - FRONT;
const BAY: f32 = LENGTH / 5.;
const MID: f32 = FRONT + LENGTH * 0.5;
const ALTAR: f32 = 60.;

impl Builder {
    pub(super) fn choir(&mut self) -> EngineResult<()> {
        let start = self.out.pieces.len();
        let mut panes = Mesh::new();
        let mut cloth = Mesh::new();
        let turn = Quat::from_rotation_y(self.site.yaw().to_radians());
        let mut doors = Vec::new();
        let mut breaches = Vec::new();
        for (u, z, w, h) in [(8.2, 33.75, 5.2, 5.5), (14., FRONT, 3., HEIGHT)] {
            let at = self.site.point(u, 0., z);
            let edge = turn * Vec3::X * (w * 0.5);
            let up = Vec3::Y * h;
            doors.push([at - edge, at + edge, at + edge + up, at - edge + up]);
            breaches.push(
                RainBreach::new(at + up * 0.5, turn * Vec3::Z, Vec2::new(w, h)).strength(0.23),
            );
        }
        // Split the barrel at the middle bay to stay within the masonry
        // budget per piece. The halves meet at the centre line.
        for z in [FRONT + LENGTH * 0.25, REAR - LENGTH * 0.25] {
            self.mount(
                Architecture::vault(HALF * 2., RISE, LENGTH / 2., 0.46, &self.cut, self.seed)?,
                self.site.place(AXIS, SPRING, z, 0.),
                None,
            )?;
        }
        for sign in [-1., 1.] {
            let x = AXIS + sign * (HALF + 0.35);
            self.wall([x, 0., MID], [REAR - FRONT, SILL, 0.7], 90.)?;
            for i in 0..5 {
                let z = FRONT + (i as f32 + 0.5) * BAY;
                doors.push(self.arch(
                    [x, SILL, z],
                    [BAY, SPRING - SILL, 0.7],
                    90.,
                    [2.8, 3.55, 2.32],
                )?);
                self.lancet(&mut panes, x, z, sign, i)?;
            }
        }
        for i in 1..5 {
            let z = FRONT + i as f32 * BAY;
            self.rib(z)?;
            if i == 1 || i == 4 {
                for side in [-1., 1.] {
                    self.hanging(&mut cloth, side, z)?;
                }
            }
        }
        // A dark grille in front of the sealed postern. The solid back
        // continues behind it until a real stair is opened in the crypt.
        self.wall([AXIS, 0., REAR], [15.4, TOP, 0.72], 0.)?;
        self.arch([AXIS, 0., 63.31], [5.3, 5.92, 0.64], 0., [3.2, 2.51, 2.8])?;
        for i in -6_i32..=6 {
            let u = AXIS + i as f32 * 0.245;
            self.bronze
                .add_box([u, 2.64, 63.41], [0.058, 5.28, 0.064], rgb(57, 61, 65))?;
        }
        for h in [0.51, 2., 2.14] {
            self.bronze
                .add_box([AXIS, h, 63.35], [3.25, 0.071, 0.077], rgb(91, 78, 59))?;
        }
        self.out.solids.push((
            self.site.place(AXIS, 2.66, 63.4, 0.),
            Vec3::new(1.61, 2.66, 0.075),
        ));
        // Keep the existing stone texture, mortar growth and shared solids.
        // Shift only the backing stone towards the cool colour of wet slate.
        for (_, pose) in &mut self.out.pieces[start..] {
            pose.tint = rgb(141, 157, 166);
        }
        self.altar()?;
        panes.set_surface_material(SurfaceMaterial {
            emission: 0.76,
            roughness: 0.22,
            ..Default::default()
        });
        let pose = self.site.place(0., 0., 0., 0.);
        self.out.pieces.push((panes.prepare(), pose));
        self.out.aisles.push(Aisle {
            room: Room::new(
                self.site.point(AXIS, TOP / 2., MID),
                [HALF, TOP / 2. + 0.1, LENGTH / 2.],
            )
            .rotated(turn),
            doors,
            breaches,
            fittings: (cloth.prepare(), pose),
        });
        Ok(())
    }

    fn lancet(&mut self, panes: &mut Mesh, x: f32, z: f32, sign: f32, i: i32) -> EngineResult<()> {
        let at = |h: f32, d: f32| Vec3::new(x, SILL + h, z + d);
        let lead = rgb(72, 63, 54);
        // Long, pale lozenges between darker honey borders. The upper panes
        // meet the inner arch inside its reveal, hiding their straight edges.
        for col in 0..6 {
            let a = (col as f32 - 3.) * 0.47;
            for row in 0..7 {
                let h = row as f32 * 0.84;
                let tint = match (i + 3 * col + 5 * row) % 7 {
                    _ if col == 0 || col == 5 => rgb(194, 89, 31),
                    0 | 1 => rgb(255, 230, 156),
                    2 => rgb(225, 136, 51),
                    _ => rgb(246, 180, 80),
                };
                quad(
                    panes,
                    &Mat4::IDENTITY,
                    [
                        at(h, a),
                        at(h + 0.84, a),
                        at(h + 0.84, a + 0.47),
                        at(h, a + 0.47),
                    ],
                    -sign * Vec3::X,
                    tint.with_alpha(0.68),
                )?;
            }
        }
        self.out.solids.push((
            self.site.place(x, SILL + 2.94, z, 0.),
            Vec3::new(0.04, 2.94, 1.4),
        ));
        for d in [-0.94, 0., 0.94] {
            beam(&mut self.bronze, at(0., d), at(5.88, d), 0.076, lead)?;
        }
        for h in [0.84, 2.52, 4.2] {
            beam(&mut self.bronze, at(h, -1.4), at(h, 1.4), 0.072, lead)?;
            for d in [-0.94, 0., 0.94] {
                for side in [-1., 1.] {
                    let p = at(h, d + side * 0.47);
                    beam(&mut self.bronze, at(h - 0.84, d), p, 0.038, lead)?;
                    beam(&mut self.bronze, p, at(h + 0.84, d), 0.038, lead)?;
                }
            }
        }
        if i % 2 == 0 {
            self.out.lamps.push(
                Lamp::point(
                    self.site.point(x - sign * 0.8, 4.6, z),
                    rgb(255, 182, 91),
                    4.4,
                    5.8,
                )
                .shadows(false),
            );
        }
        Ok(())
    }

    fn rib(&mut self, z: f32) -> EngineResult<()> {
        // Nest a smaller vault into the main spring. Its voussoirs and
        // piers share exact visibility and motion bounds with the walls.
        self.mount(
            Architecture::vault(
                2. * HALF - 0.78,
                RISE - 0.34,
                0.48,
                0.46,
                &self.cut,
                self.seed,
            )?,
            self.site.place(AXIS, SPRING, z, 0.),
            None,
        )?;
        for sign in [-1., 1.] {
            let x = AXIS + sign * (HALF - 0.24);
            self.wall([x, 0., z], [0.65, SPRING, 0.85], 0.)?;
            for (h, height, width) in [
                (0., 0.47, 1.12),
                (0.47, 0.21, 0.95),
                (SPRING - 0.44, 0.44, 1.11),
            ] {
                self.wall([x, h, z], [width, height, width], 0.)?;
            }
            for d in [-0.25, 0., 0.25] {
                let center = Vec3::new(x - 0.31 * sign, SPRING / 2., z + d);
                let flute = Mesh::cylinder(
                    center,
                    Vec3::Y,
                    0.126,
                    SPRING - 0.91,
                    10,
                    rgb(121, 132, 132),
                )?;
                self.trim.append_translated(&flute, Vec3::ZERO)?;
            }
        }
        Ok(())
    }

    fn altar(&mut self) -> EngineResult<()> {
        for (height, thick, width, depth) in [
            (0., 0.22, 4.44, 2.4),
            (0.22, 0.2, 4.16, 2.17),
            (0.42, 0.82, 3.8, 1.8),
            (1.24, 0.2, 4., 2.),
        ] {
            self.wall([AXIS, height, ALTAR], [width, thick, depth], 0.)?;
        }
        let gold = rgb(204, 147, 72);
        for i in -2..=2 {
            let at = Vec3::new(AXIS + 0.69 * i as f32, 0.83, ALTAR - 0.913);
            for s in [-1., 1.] {
                let v = at + Vec3::X * (s * 0.26);
                beam(&mut self.bronze, v, at + Vec3::Y * 0.36, 0.038, gold)?;
                beam(&mut self.bronze, v, at - Vec3::Y * 0.36, 0.038, gold)?;
            }
        }
        let center = Vec3::new(AXIS, 8.15, ALTAR);
        for side in [-1., 1.] {
            beam(
                &mut self.bronze,
                center + Vec3::new(1.27 * side, 2.17, 0.),
                Vec3::new(AXIS + 1.86 * side, TOP, ALTAR),
                0.041,
                gold,
            )?;
        }
        let mut gilding = Mesh::new();
        // One die for the raised emblem and the smaller shattered floor inlay.
        sun(&mut gilding, center, Vec3::Y, 1., false)?;
        sun(
            &mut gilding,
            Vec3::new(AXIS, 0.036, MID),
            Vec3::Z,
            0.54,
            true,
        )?;
        gilding.set_surface_material(SurfaceMaterial {
            metallic: 0.66,
            roughness: 0.34,
            emission: 0.34,
            ..SurfaceMaterial::METAL
        });
        self.out
            .pieces
            .push((gilding.prepare(), self.site.place(0., 0., 0., 0.)));
        self.out.lamps.push(
            Lamp::point(
                self.site.point(AXIS, 7.2, ALTAR - 1.6),
                rgb(255, 199, 97),
                3.7,
                5.1,
            )
            .shadows(false),
        );
        Ok(())
    }

    fn hanging(&mut self, cloth: &mut Mesh, side: f32, z: f32) -> EngineResult<()> {
        let post = Vec3::new(AXIS + side * (HALF - 0.24), 7.8, z);
        let into = -side * Vec3::X;
        let edge = post + into * 2.52;
        beam(&mut self.bronze, post, edge, 0.074, rgb(133, 95, 58))?;
        let p = |i: i32, j: i32| {
            let u = i as f32 / 18.;
            let v = j as f32 / 10.;
            let fold = (25. * u + v * 1.1).sin();
            let tear = if j == 10 {
                ((i * 11 + 3) % 7) as f32 * 0.085
            } else {
                0.
            };
            post + into * (0.78 + 1.63 * u)
                - Vec3::Y * (v * (3.46 + 0.46 * (u * std::f32::consts::PI).sin()) + tear)
                + Vec3::Z * (0.09 * fold * v + 0.16 * v * v)
        };
        for i in 0..18 {
            for j in 0..10 {
                if j == 9 && (i == 6 || i == 14) {
                    continue;
                }
                let edge =
                    i == 0 || i == 17 || j == 1 || ((i - 8_i32).abs() + 2 * (j - 5_i32).abs() == 6);
                let tone = if edge {
                    rgb(165, 119, 63)
                } else {
                    rgb(188, 176, 145)
                };
                let face = [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)];
                let normal = (face[1] - face[0]).cross(face[3] - face[0]);
                for n in [normal, -normal] {
                    quad(cloth, &Mat4::IDENTITY, face, n, tone)?;
                }
            }
        }
        Ok(())
    }
}

fn sun(mesh: &mut Mesh, center: Vec3, up: Vec3, scale: f32, broken: bool) -> EngineResult<()> {
    let n = up.cross(Vec3::X);
    let at = |angle: f32, radius: f32| {
        let (s, c) = angle.sin_cos();
        center + (Vec3::X * s + up * c) * (radius * scale)
    };
    let gold = rgb(240, 183, 83);
    let ochre = rgb(148, 91, 36);
    // Fine seams cut the gilt into separate hammered plates. Every third
    // ray is longer so the silhouette survives at the front screen.
    for i in 0..24 {
        if broken && matches!(i, 3 | 4 | 13 | 21) {
            continue;
        }
        let angle = i as f32 * TAU / 24.;
        let reach = if i % 3 == 0 {
            5.14
        } else if i % 2 == 0 {
            4.36
        } else {
            3.61
        };
        let tone = gold.lerp(ochre, ((i * 5) % 9) as f32 * 0.048);
        let relief = if broken { Vec3::ZERO } else { n * 0.074 };
        let ridge = at(angle, 3.36) + relief;
        let tip = at(angle, reach);
        let root = at(angle, 2.65) + relief;
        for s in [-1., 1.] {
            let shoulder = at(angle + s * 0.069, 2.65);
            let barb = at(angle + s * 0.034, 3.36);
            let end = at(angle + s * 0.001, reach);
            let face = if s > 0. { tone } else { tone.lerp(ochre, 0.52) };
            for facet in [[root, shoulder, barb, ridge], [ridge, barb, end, tip]] {
                quad(mesh, &Mat4::IDENTITY, facet, n, face)?;
                if !broken {
                    quad(mesh, &Mat4::IDENTITY, facet, -n, face)?;
                }
            }
        }
        let width = if broken { 0.12 } else { TAU / 48. };
        for r in 0..3 {
            let (inner, outer, shade) = match r {
                0 => (2.29, 2.35, gold),
                1 => (2.35, 2.59, tone),
                _ => (2.59, 2.67, gold),
            };
            let face = [
                at(angle - width, inner),
                at(angle + width, inner),
                at(angle + width, outer),
                at(angle - width, outer),
            ];
            quad(mesh, &Mat4::IDENTITY, face, n, shade)?;
            if !broken {
                quad(mesh, &Mat4::IDENTITY, face, -n, shade)?;
            }
        }
        if !broken {
            let at = at(angle, 2.46);
            mesh.append_translated(&Mesh::cylinder(at, n, 0.064, 0.128, 8, ochre)?, Vec3::ZERO)?;
        }
    }
    Ok(())
}
