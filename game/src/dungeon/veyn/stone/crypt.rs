//! A pair of stair lanterns around the buried crossing, and the blind
//! reliquary beyond it. The square of light at the western end is the drain.
use super::*;
use solvane_areas::continent::veyn::Cloister as Q;

const BED: f32 = Q::CRYPT_FLOOR;
const FOOT: f32 = Q::FLIGHT_FOOT;
const AXIS: f32 = Q::FLIGHT_AXIS;

impl Builder {
    pub(super) fn crypt(&mut self) -> EngineResult<()> {
        // Foundation stones are larger than the cut tracery above. This also
        // keeps the underside and unseen backs of the deep courses cheap.
        self.cut.course = [0.48, 0.72];
        self.cut.block = [0.87, 1.53];
        let first = self.out.pieces.len();
        self.terrace()?;
        for u in [-AXIS, AXIS] {
            self.descent(u)?;
        }
        self.crossing()?;
        self.sanctum()?;
        for (_, pose) in &mut self.out.pieces[first..] {
            pose.tint = rgb(127, 147, 151);
        }
        Ok(())
    }

    // Only the outside faces of the plinth carry cut stone. Drop a continuous
    // curtain to the cut bed behind them and cap the buried space. The end
    // chapel and upper stair lanterns project through real gaps in the cap.
    fn terrace(&mut self) -> EngineResult<()> {
        let mut core = Mesh::new();
        let mut block = |x: f32, h: f32, z: f32, size: Vec3| -> EngineResult<()> {
            self.out
                .solids
                .push((self.site.place(x, h, z, 0.), size * 0.5));
            core.add_box([x, h, z], size, rgb(118, 127, 116))
        };
        // Top of the retaining wall is high enough that a walker on the
        // bank can never drop into the excavation between facade and vault.
        for s in [-1., 1.] {
            block(18.9 * s, -4.5, 92.5, Vec3::new(0.7, 10., 57.))?;
            block(14.22 * s, 0.42, 106., Vec3::new(9.78, 0.46, 23.5))?;
            block(17.32 * s, 0.42, 69., Vec3::new(3.5, 0.46, 10.))?;
            block(17.1 * s, 0.42, 76., Vec3::new(3.95, 0.46, 4.))?;
        }
        block(0., -4.5, 120.9, Vec3::new(38.4, 10., 0.7))?;
        block(0., 0.42, 119.35, Vec3::new(38.4, 0.46, 3.3))?;
        block(0., 0.42, 86.18, Vec3::new(38.4, 0.46, 16.4))?;
        block(0., 0.42, 69., Vec3::new(20.86, 0.46, 10.))?;
        block(0., 0.42, 76., Vec3::new(21.75, 0.46, 4.))?;
        self.limestone(
            core,
            self.site.place(0., 0., 0., 0.),
            Growth {
                moss: 0.73,
                lichen: 0.09,
                stains: 0.91,
            },
        )?;
        for s in [-1., 1.] {
            self.wall([s * 19.28, -0.5, 92.5], [57.5, 1.67, 0.51], 90.)?;
            for v in [65., 75., 85., 95., 105., 115., 121.] {
                self.wall([s * 19.4, -0.45, v], [1.22, 2.1, 1.1], 0.)?;
                self.wall([s * 19.4, 1.65, v], [1.35, 0.19, 1.24], 0.)?;
            }
            self.wall([s * 17.4, -0.4, 64.], [3.6, 1.55, 0.51], 0.)?;
        }
        self.wall([0., -0.4, 64.], [20.6, 1.55, 0.51], 0.)?;
        self.wall([0., -0.4, 121.25], [39., 1.55, 0.51], 0.)?;
        // Return through the narrow cloister walk, including the arch
        // at the west end of the herb store. A tall and a low wall tie
        // it to the old perimeter, so it cannot bypass the main gate.
        self.wall([-16.8, 0., 49.], [30., 3.45, 0.7], 90.)?;
        self.wall([-16.8, 3.45, 49.], [30., 0.23, 0.91], 90.)?;
        self.wall([-9.33, 0., 59.], [10., 2.8, 0.65], 90.)?;
        self.wall([-9.33, 2.8, 59.], [10., 0.25, 0.85], 90.)?;
        for v in [36., 45., 54., 63.] {
            self.wall([-16.37, 0., v], [0.69, 3.8, 0.82], 0.)?;
            self.finial(Vec3::new(-16.37, 3.8, v), 0.93)?;
        }
        // Paired lips and openwork grates mark the drain all the way
        // down the wall. Nothing projects into the walking lane.
        for i in 0..14 {
            let z = 35. + 2. * i as f32;
            let x = if z > 54. { -10.12 } else { -12.74 };
            self.trim
                .add_box([x, 0.035, z], [0.46, 0.014, 1.98], rgb(35, 47, 45))?;
            for dir in [-1., 1.] {
                self.trim.add_box(
                    [x + dir * 0.256, 0.054, z],
                    [0.061, 0.078, 1.98],
                    rgb(85, 89, 79),
                )?;
            }
            if i % 3 == 0 {
                for j in -5..=5 {
                    self.bronze.add_box(
                        [x, 0.061, z + j as f32 * 0.091],
                        [0.5, 0.042, 0.046],
                        rgb(103, 81, 56),
                    )?;
                }
            }
        }
        Ok(())
    }

    fn crypt_bay(&mut self, at: [f32; 3], ext: [f32; 3], openings: Vec<[Vec3; 4]>, lanterns: Mesh) {
        let [u, y, v] = at;
        let turn = Quat::from_rotation_y(self.site.yaw().to_radians());
        self.out.aisles.push(Aisle {
            room: Room::new(self.site.point(u, y, v), ext).rotated(turn),
            doors: openings,
            breaches: vec![],
            fittings: (lanterns.prepare(), self.site.place(0., 0., 0., 0.)),
        });
    }

    fn mouth(&self, x: f32, v: f32, h: f32, span: f32, height: f32) -> [Vec3; 4] {
        let at = self.site.point(x, h, v);
        let side = Quat::from_rotation_y(self.site.yaw().to_radians()) * Vec3::X * (span * 0.5);
        let up = Vec3::Y * height;
        [at - side, at + side, at + side + up, at - side + up]
    }

    fn descent(&mut self, u: f32) -> EngineResult<()> {
        let width = Q::FLIGHT_WIDTH;
        let mut lamps = Mesh::new();
        self.mount(
            Architecture::stair(
                width,
                -BED,
                FOOT - Q::FLIGHT_TOP,
                Q::FLIGHT_STEPS,
                &self.cut,
                self.seed,
            )?,
            self.site.place(u, BED, FOOT, 180.),
            None,
        )?;
        if u < 0. {
            self.arch([u, 0., 64.], [5.6, 7.1, 0.72], 0., [3.2, HEIGHT, 2.])?;
            self.wall([u, HEIGHT, 64.39], [3.25, 2.2, 0.36], 0.)?;
            self.wall([u, 7.1, 64.], [5.95, 0.32, 1.02], 0.)?;
            self.finial(Vec3::new(u, 7.42, 64.), 1.81)?;
            for s in [-1., 1.] {
                self.wall([u + s * 2.35, 0., 63.4], [0.76, 4.52, 0.71], 0.)?;
                self.finial(Vec3::new(u + s * 2.35, 4.52, 63.4), 1.25)?;
            }
        }
        // The entire vaulted ceiling steps down with the stairs. Each
        // pointed diaphragm closes the two-metre drop to the next bay.
        for i in 0..4 {
            let from = if i == 0 {
                64.
            } else {
                Q::FLIGHT_TOP + 4. * i as f32
            };
            let to = if i == 3 { 83. } else { 70. + 4. * i as f32 };
            let front = self.site.0.floor_at([u, from]);
            let spring = front + 3.35;
            let v = (from + to) * 0.5;
            for side in [-1., 1.] {
                self.wall(
                    [u + side * 2.35, BED, v],
                    [to - from, spring - BED, 0.7],
                    90.,
                )?;
            }
            self.mount(
                Architecture::vault(width, 2.48, to - from, 0.51, &self.cut, self.seed)?,
                self.site.place(u, spring, v, 0.),
                None,
            )?;
            if i > 0 {
                self.arch([u, front, from], [5.32, 8.48, 0.59], 0., [3.52, 3.03, 2.41])?;
            }
            let tint = if u < 0. && i < 2 {
                rgb(112, 229, 222)
            } else {
                rgb(255, 190, 103)
            };
            // Clear the following camera on an uphill walk.
            let y = self.site.0.floor_at([u, v]) + 3.61;
            self.pendant(
                &mut lamps,
                Vec3::new(u + if i % 2 == 0 { 1.17 } else { -1.17 }, y, v),
                spring + 2.48,
                tint,
                5.2,
            )?;
        }
        for side in [-1., 1.] {
            // Fixed brackets support a worn rail running parallel to the treads.
            let rail = |t: f32| {
                Vec3::new(
                    u + side * 1.72,
                    1.06 + BED * t,
                    Q::FLIGHT_TOP + (FOOT - Q::FLIGHT_TOP) * t,
                )
            };
            beam(
                &mut self.bronze,
                rail(0.),
                rail(1.),
                0.083,
                rgb(151, 101, 49),
            )?;
            for i in 0..=8 {
                let p = rail(i as f32 / 8.);
                let axis = (rail(1.) - rail(0.)).normalize();
                self.bronze.append_translated(
                    &Mesh::cylinder(p, axis, 0.073, 0.089, 12, rgb(214, 157, 74))?,
                    Vec3::ZERO,
                )?;
                // Riveted anchor plates at the exact wall face.
                self.bronze.add_box(
                    p + Vec3::new(side * 0.252, -0.17, 0.),
                    [0.065, 0.26, 0.14],
                    rgb(78, 75, 59),
                )?;
                beam(
                    &mut self.bronze,
                    p,
                    p + Vec3::new(side * 0.29, -0.17, 0.),
                    0.055,
                    rgb(73, 51, 43),
                )?;
            }
        }
        let bottom = self.arch([u, BED, 82.7], [5.36, 8.48, 0.6], 0., [3.6, 2.68, 2.36])?;
        self.crypt_bay(
            [u, -0.7, 73.5],
            [2., 7.45, 9.5],
            vec![self.mouth(u, 64., 0., 3.2, 5.3), bottom],
            lamps,
        );
        Ok(())
    }

    fn crossing(&mut self) -> EngineResult<()> {
        let mut lamps = Mesh::new();
        // Keep both rows of niche tablets in deep shade beneath the spring.
        let spring = BED + 3.1;
        let wards = self.ward_mouth()?;
        for s in [-1., 1.] {
            self.wall([s * 6.6, BED, 82.7], [7.5, 7.44, 0.6], 0.)?;
            self.wall([s * 15.83, BED, 86.], [6.68, 7.53, 0.66], 90.)?;
            self.wall([s * 9.41, BED, 89.3], [13.2, 7.56, 0.6], 0.)?;
            self.wall([s * 2.33, BED, 92.], [5.9, 3.2, 0.66], 90.)?;
        }
        self.mount(
            Architecture::vault(6., 3.59, 31.12, 0.49, &self.cut, self.seed)?,
            self.site.place(0., spring, 86., 90.),
            None,
        )?;
        for x in [-12., -6., 0., 6., 12.] {
            self.mount(
                Architecture::vault(5.58, 3.36, 0.35, 0.37, &self.cut, self.seed)?,
                self.site.place(x, spring, 86., 90.),
                None,
            )?;
            let tint = if x == 0. {
                rgb(104, 218, 216)
            } else {
                rgb(255, 172, 87)
            };
            self.pendant(
                &mut lamps,
                Vec3::new(x, BED + 3.23, 86.),
                spring + 3.37,
                tint,
                5.2,
            )?;
        }
        let entry = self.arch([0., BED, 89.3], [5.7, 7.55, 0.6], 0., [4., 2.82, 2.38])?;
        self.mount(
            Architecture::vault(4., 2.52, 5.9, 0.52, &self.cut, self.seed)?,
            self.site.place(0., BED + 3.2, 92., 0.),
            None,
        )?;
        self.crypt_bay(
            [0., BED + 3.4, 86.],
            [15.5, 3.46, 3.],
            vec![
                self.mouth(-AXIS, 83., BED, 3.6, 5.),
                self.mouth(AXIS, 83., BED, 3.6, 5.),
                entry,
                wards,
            ],
            lamps,
        );
        // Link the ossuary and the last rib with a throat. Leave the line
        // down the aisle to the shattered sun free of hanging lights.
        let mut chain = Mesh::new();
        for sign in [-1., 1.] {
            self.pendant(
                &mut chain,
                Vec3::new(sign * 1.52, BED + 2.6, 92.),
                BED + 5.,
                rgb(100, 217, 199),
                5.2,
            )?;
        }
        self.crypt_bay(
            [0., BED + 2.9, 92.],
            [2., 2.98, 3.],
            vec![entry, self.mouth(0., 95., BED, 4., 5.4)],
            chain,
        );
        Ok(())
    }

    /// The arch between the two flights, and the first steps down to the
    /// wards. The passage behind it is carved into the rock
    /// (`data/dungeons/saint_veyn_wards.json`); this collar covers where it
    /// comes out into the pit the crypt stands in.
    fn ward_mouth(&mut self) -> EngineResult<[Vec3; 4]> {
        let (from, to) = (Q::WARDS_COLLAR, 82.7);
        let foot = self.site.0.floor_at([0., from]);
        let middle = (from + to) * 0.5;
        for s in [-1., 1.] {
            self.wall([s * 2.4, foot, middle], [to - from, 3.9, 0.6], 90.)?;
        }
        self.mount(
            Architecture::vault(4.3, 2.3, to - from, 0.5, &self.cut, self.seed)?,
            self.site.place(0., foot + 3.7, middle, 0.),
            None,
        )?;
        self.mount(
            Architecture::stair(4.2, BED - foot, to - from, 6, &self.cut, self.seed)?,
            self.site.place(0., foot, from, 0.),
            None,
        )?;
        self.arch([0., BED, 82.7], [5.7, 7.44, 0.6], 0., [3.6, 2.6, 2.])
    }

    fn sanctum(&mut self) -> EngineResult<()> {
        let spring = BED + 3.93;
        let rise = 10.74;
        let mut lamps = Mesh::new();
        let entry = self.arch([0., BED, 94.64], [21.4, 15.2, 0.72], 0., [4., 3., 2.5])?;
        self.wall([0., BED, 117.36], [21.4, 15.2, 0.72], 0.)?;
        for z in [100.5, 111.5] {
            self.mount(
                Architecture::vault(20., rise, 11., 0.53, &self.cut, self.seed)?,
                self.site.place(0., spring, z, 0.),
                None,
            )?;
        }
        for sign in [-1., 1.] {
            self.wall([sign * 10.36, BED, 106.], [22., spring - BED, 0.72], 90.)?;
        }
        for i in 0..4 {
            let z = 97. + i as f32 * 6.;
            self.mount(
                Architecture::vault(19.32, rise - 0.35, 0.61, 0.54, &self.cut, self.seed)?,
                self.site.place(0., spring, z, 0.),
                None,
            )?;
            for sign in [-1., 1.] {
                let x = sign * 9.71;
                self.wall([x, BED, z], [0.59, spring - BED, 0.82], 0.)?;
                for (y, rise, w) in [
                    (BED, 0.29, 1.22),
                    (BED + 0.29, 0.26, 1.),
                    (spring - 0.31, 0.31, 1.21),
                ] {
                    self.wall([x, y, z], [w, rise, w], 0.)?;
                }
                for d in [-0.29, 0., 0.29] {
                    let p = Vec3::new(x - sign * 0.29, BED + 2., z + d);
                    self.trim.append_translated(
                        &Mesh::cylinder(p, Vec3::Y, 0.165, 3.26, 10, rgb(124, 142, 146))?,
                        Vec3::ZERO,
                    )?;
                }
                let gold = rgb(195, 138, 69);
                let mut prev = Vec3::new(x - sign * 0.59, BED + 0.54, z);
                for k in 1..=4 {
                    let next = Vec3::new(
                        prev.x,
                        prev.y + 0.78,
                        z + if k % 2 == 0 { 0. } else { 0.29 },
                    );
                    beam(&mut self.bronze, prev, next, 0.046, gold)?;
                    prev = next;
                }
                let tone = if i == 0 || i == 3 {
                    rgb(250, 177, 91)
                } else {
                    rgb(101, 221, 218)
                };
                self.pendant(
                    &mut lamps,
                    Vec3::new(sign * 8.46, BED + 3.96, z),
                    spring + 6.7,
                    tone,
                    5.2,
                )?;
                self.out.lamps.push(
                    Lamp::point(self.site.point(sign * 8.77, BED + 1.25, z), tone, 2.45, 5.1)
                        .shadows(false),
                );
            }
        }
        self.crypt_bay([0., BED + 7.37, 106.], [10., 7.45, 11.], vec![entry], lamps);
        Ok(())
    }
}
