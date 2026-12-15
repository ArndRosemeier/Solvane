//! Both ends share the ironwork and leaded panes. Only the front admits a player.
use super::super::{GLASS_GATE, GLASS_WIDTH, HERB_GATE, HERB_WIDTH};
use super::*;

const MID: f32 = GLASS_GATE[0];
const FRONT: f32 = GLASS_GATE[1];
const REAR: f32 = 54.;
const HALF: f32 = 4.5;
const SILL: f32 = 0.56;
const EAVE: f32 = 4.88;
const PEAK: f32 = 9.56;
const BAYS: i32 = 8;

fn gable(side: f32, z: f32) -> [Vec3; 2] {
    [
        Vec3::new(MID + HALF * side, EAVE, z),
        Vec3::new(MID, PEAK, z),
    ]
}

fn at_bay(i: i32) -> f32 {
    FRONT + (REAR - FRONT) * i as f32 / BAYS as f32
}

fn rafter_width(i: i32) -> f32 {
    if i % 2 == 0 {
        0.16
    } else {
        0.095
    }
}

fn tint(i: i32) -> Color {
    let n = (i * 7).rem_euclid(11) as f32;
    rgb(110, 166, 153).with_alpha(0.16 + n * 0.017)
}

impl Builder {
    /// One high vault, with a square seat for the lifting gate at the
    /// courtyard and a pointed doorway into the last growing bay.
    pub(super) fn herb_store(&mut self) -> EngineResult<()> {
        let [u, v] = HERB_GATE;
        let length = REAR - v;
        let mid = (v + REAR) * 0.5;
        let spring = 5.1;
        let rise = 4.1;
        let top = spring + rise;
        let side = MID - HALF;
        let outer = 2. * u - side;
        let span = side - outer - 0.6;
        let lip = HERB_WIDTH / 2.;
        self.arch(
            [(-17. + outer) / 2., 0., v],
            [outer + 17., 5.8, 0.82],
            0.,
            [2.8, 2.58, 2.32],
        )?;
        for (start, end) in [(outer, u - lip), (u + lip, side)] {
            self.wall([(start + end) / 2., 0., v], [end - start, top, 0.82], 0.)?;
        }
        self.wall([u, HEIGHT, v], [HERB_WIDTH, top - HEIGHT, 0.82], 0.)?;
        self.wall([u, 0., REAR], [span + 0.6, top, 0.6], 0.)?;
        self.wall([outer, 0., mid], [length, spring, 0.6], 90.)?;
        self.wall(
            [side, 0., (46. + FRONT) / 2.],
            [46. - FRONT, spring, 0.6],
            90.,
        )?;
        let arch = self.arch([side, 0., 50.], [8., spring, 0.6], 90., [4., 2.34, 2.38])?;
        self.mount(
            Architecture::vault(span, rise, length, 0.47, &self.cut, self.seed)?,
            self.site.place(u, spring, mid, 0.),
            None,
        )?;
        let turn = Quat::from_rotation_y(self.site.yaw().to_radians());
        let room = Room::new(
            self.site.point(u, top / 2., mid),
            [span / 2., top / 2. + 0.1, length / 2.],
        )
        .rotated(turn);
        let gate = [
            (u - lip, 0.),
            (u + lip, 0.),
            (u + lip, HEIGHT),
            (u - lip, HEIGHT),
        ]
        .map(|(x, h)| self.site.point(x, h, v));
        let rain = RainBreach::new(
            self.site.point(u, HEIGHT / 2., v),
            turn * Vec3::Z,
            Vec2::new(HERB_WIDTH, HEIGHT),
        )
        .strength(0.3);
        let fittings = self.pendants(u, top, [37.8, 44., 50.2])?;
        self.out.aisles.push(Aisle {
            room,
            doors: vec![gate, arch],
            breaches: vec![rain],
            fittings: (fittings.prepare(), self.site.place(0., 0., 0., 0.)),
        });
        // The walled-in lifting pocket reads as a lintel from the yard.
        for h in [HEIGHT + 0.16, 6.85] {
            self.trim.add_box(
                [u, h, v],
                [HERB_WIDTH + 0.56, 0.27, 1.1],
                rgb(175, 155, 134),
            )?;
        }
        for sign in [-1., 1.] {
            let at = Vec3::new(u + sign * (lip + 0.17), 0., v);
            self.trim
                .add_box(at + Vec3::Y * 3.4, [0.34, 6.8, 1.04], rgb(157, 146, 131))?;
            for h in [0.24, HEIGHT - 0.18, 6.64] {
                self.trim.add_box(
                    at + Vec3::new(sign * 0.115, h, 0.),
                    [0.57, 0.3, 1.19],
                    rgb(191, 176, 154),
                )?;
            }
        }
        Ok(())
    }

    pub(super) fn greenhouse(&mut self) -> EngineResult<()> {
        let mut panes = Mesh::new();
        self.end_lights(&mut panes, FRONT, GLASS_WIDTH)?;
        self.end_lights(&mut panes, REAR, 0.)?;
        self.apothecary_shelves(MID, FRONT, HALF)?;
        let green = rgb(62, 105, 97);
        let copper = rgb(155, 102, 57);
        let length = REAR - FRONT;
        let east = MID + HALF;
        // The dispensary masonry forms the west wall. Only the east
        // longitudinal face is glazed. Single sheets show from both sides.
        self.wall([east, 0., FRONT + length / 2.], [length, SILL, 0.36], 90.)?;
        self.out.solids.push((
            self.site.place(east, EAVE / 2., FRONT + length / 2., 0.),
            Vec3::new(0.075, EAVE / 2., length / 2.),
        ));
        for i in 0..=BAYS {
            let z = at_bay(i);
            let principal = i % 2 == 0;
            for side in [-1., 1.] {
                let [eave, peak] = gable(side, z);
                let rafter = |t: f32| eave.lerp(peak, t);
                beam(&mut self.bronze, eave, peak, rafter_width(i), copper)?;
                // A curled spandrel braces each tall iron rib, just above the sightline.
                let foot = eave - Vec3::Y * 1.65;
                let axis = Vec3::X * (-side);
                if principal {
                    let inset = axis * 0.36;
                    let tip = rafter(0.43);
                    // A brass boss pins each half-arch to the stanchion.
                    let stud = foot + inset + Vec3::Y * 0.31;
                    self.bronze.add_box(stud, [0.145, 0.27, 0.16], copper)?;
                    self.bronze.append_translated(
                        &Mesh::cylinder(stud, Vec3::Z, 0.069, 0.23, 8, rgb(192, 147, 73))?,
                        Vec3::ZERO,
                    )?;
                    let mut last = foot + inset;
                    for k in 1..=12 {
                        let t = k as f32 / 12.;
                        let p = (foot + inset).lerp(tip, t)
                            + Vec3::Y * (0.43 * (t * std::f32::consts::PI).sin());
                        beam(&mut self.bronze, last, p, 0.076, green)?;
                        last = p;
                    }
                    beam(&mut self.bronze, foot, foot + inset, 0.15, copper)?;
                    beam(&mut self.bronze, foot + inset, eave + inset, 0.078, green)?;
                    beam(&mut self.bronze, eave, eave + inset, 0.16, copper)?;
                }
                if i == BAYS {
                    continue;
                }
                let depth = Vec3::Z * (at_bay(i + 1) - z);
                for k in 0..6 {
                    let a = rafter(k as f32 / 6.);
                    let b = rafter((k + 1) as f32 / 6.);
                    beam(&mut self.bronze, a, a + depth, 0.058, green)?;
                    if (k + 7 * i + side as i32 * 3) % 23 == 12 {
                        continue;
                    }
                    quad(
                        &mut panes,
                        &Mat4::IDENTITY,
                        [a, b, b + depth, a + depth],
                        Vec3::new(side * (PEAK - EAVE), HALF, 0.),
                        tint(5 * i + k),
                    )?;
                }
            }
            if principal {
                self.finial(Vec3::new(MID, PEAK, z), 0.87)?;
            }
            if i == BAYS {
                continue;
            }
            let end = at_bay(i + 1);
            let pt = |h: f32, t: f32| Vec3::new(east, h, z + (end - z) * t);
            beam(&mut self.bronze, pt(SILL, 0.), pt(EAVE, 0.), 0.14, green)?;
            for h in [SILL, 3.2, 4.24] {
                beam(&mut self.bronze, pt(h, 0.), pt(h, 1.), 0.068, green)?;
            }
            for k in 0..3 {
                let a = k as f32 / 3.;
                let b = (k + 1) as f32 / 3.;
                beam(&mut self.bronze, pt(SILL, a), pt(EAVE, a), 0.047, copper)?;
                quad(
                    &mut panes,
                    &Mat4::IDENTITY,
                    [pt(SILL, a), pt(SILL, b), pt(EAVE, b), pt(EAVE, a)],
                    Vec3::X,
                    tint(3 * i + k),
                )?;
            }
            for sign in [-1., 1.] {
                let at = |h: f32, f: f32| pt(h, 0.5 + sign * f) - Vec3::X * 0.1;
                beam(&mut self.bronze, at(3.2, 0.5), at(4.23, 0.28), 0.081, green)?;
                beam(&mut self.bronze, at(4.23, 0.28), at(EAVE, 0.), 0.081, green)?;
            }
        }
        beam(
            &mut self.bronze,
            Vec3::new(MID, PEAK, FRONT),
            Vec3::new(MID, PEAK, REAR),
            0.2,
            green,
        )?;
        panes.set_surface_material(SurfaceMaterial {
            roughness: 0.19,
            metallic: 0.28,
            ..Default::default()
        });
        self.out
            .pieces
            .push((panes.prepare(), self.site.place(0., 0., 0., 0.)));
        Ok(())
    }

    fn end_lights(&mut self, panes: &mut Mesh, z: f32, gap: f32) -> EngineResult<()> {
        let pt = |x, h| Vec3::new(x, h, z);
        let top = |x: f32| PEAK - (x - MID).abs() * (PEAK - EAVE) / HALF;
        let normal = if gap > 0. { -Vec3::Z } else { Vec3::Z };
        let copper = rgb(156, 104, 63);
        let green = rgb(62, 105, 97);
        // The two bearing sills stop exactly at the jambs. For the closed end
        // their halves meet on the centre post. Solid glazing blocks projectiles.
        let width = HALF - gap / 2.;
        for sign in [-1., 1.] {
            let x = MID + sign * (HALF - width / 2.);
            self.wall([x, 0., z], [width, SILL, 0.36], 0.)?;
            self.out.solids.push((
                self.site.place(x, EAVE / 2., z, 0.),
                Vec3::new(width / 2., EAVE / 2., 0.06),
            ));
        }
        if gap > 0. {
            self.out.solids.push((
                self.site.place(MID, (EAVE + HEIGHT) / 2., z, 0.),
                Vec3::new(gap / 2., (EAVE - HEIGHT) / 2., 0.06),
            ));
        }
        // Slender keepers frame the moving handwheel. Stay on the fixed
        // mullions, clear of the travelling panel and its raised position.
        if gap > 0. {
            let brass = rgb(187, 127, 60);
            let oxide = rgb(56, 88, 78);
            for side in [-1., 1.] {
                let x = MID + side * gap * 0.5;
                for y in [SILL, HEIGHT * 0.5 - 0.65, HEIGHT * 0.5 + 0.7, HEIGHT] {
                    let at = pt(x, y) + normal * 0.064;
                    self.bronze.add_box(at, [0.149, 0.17, 0.074], oxide)?;
                    for dh in [-0.08, 0.08] {
                        self.bronze
                            .add_box(at + Vec3::Y * dh, [0.165, 0.028, 0.096], brass)?;
                    }
                    self.bronze.append_translated(
                        &Mesh::cylinder(at + normal * 0.047, normal, 0.04, 0.036, 8, brass)?,
                        Vec3::ZERO,
                    )?;
                }
                let start = pt(x, HEIGHT - 0.47) + normal * 0.19;
                let tip = pt(MID, HEIGHT + 1.48) + normal * 0.19;
                let bend = pt(x - side * 0.30, HEIGHT + 0.60) + normal * 0.19;
                let mut last = start;
                for i in 1..=10 {
                    let t = i as f32 / 10.;
                    let next = start.lerp(bend, t).lerp(bend.lerp(tip, t), t);
                    beam(&mut self.bronze, last, next, 0.067, green)?;
                    last = next;
                }
                beam(&mut self.bronze, start, pt(x, HEIGHT - 0.47), 0.079, brass)?;
            }
        }
        // Each light is split by three crossbars and a fan of shorter
        // lights raking up to the ridge. Omit a few panes high in the roof.
        let pitch = HALF / 6.;
        for i in -6_i32..=6 {
            let x = MID + pitch * i as f32;
            let y = if (x - MID).abs() < gap * 0.5 {
                HEIGHT
            } else {
                0.
            };
            beam(
                &mut self.bronze,
                pt(x, y),
                pt(x, top(x)),
                if i % 2 == 0 { 0.12 } else { 0.059 },
                copper,
            )?;
            if i == 6 {
                break;
            }
            let end = x + pitch;
            let rows = |u: f32, j: i32| {
                if j <= 3 {
                    SILL + (HEIGHT - SILL) * j as f32 / 3.
                } else {
                    HEIGHT + (top(u) - HEIGHT) * (j - 3) as f32 / 5.
                }
            };
            for j in 0..8 {
                if j < 3 && (x + pitch / 2. - MID).abs() < gap * 0.5 {
                    continue;
                }
                let p = [
                    pt(x, rows(x, j)),
                    pt(end, rows(end, j)),
                    pt(end, rows(end, j + 1)),
                    pt(x, rows(x, j + 1)),
                ];
                beam(&mut self.bronze, p[0], p[1], 0.057, green)?;
                let k = (i + 6) * 5 + j * 7;
                if j >= 5 && k % 9 == 3 {
                    continue;
                }
                quad(panes, &Mat4::IDENTITY, p, normal, tint(k))?;
                if k % 11 == 3 {
                    beam(&mut self.bronze, p[0], p[2], 0.027, copper)?;
                }
            }
        }
        // The leaded rose catches late sunlight above the transom.
        let heart = pt(MID, 6.37) - normal * 0.12;
        for i in 0..12 {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 12.).sin_cos();
            let ray = Vec3::new(s, c, 0.);
            let offset = Vec3::new(c, -s, 0.) * 0.22;
            let foot = heart + ray * 0.32;
            let bud = heart + ray * 0.91;
            let tip = heart + ray * 1.52;
            for elbow in [bud + offset, bud - offset] {
                beam(&mut self.bronze, foot, elbow, 0.058, green)?;
                beam(&mut self.bronze, elbow, tip, 0.058, green)?;
            }
        }
        for r in [0.32, 1.52, 1.6] {
            super::dressing::ring(&mut self.bronze, heart, r, 0.06, copper)?;
        }
        Ok(())
    }

    pub(super) fn glass_ivy(&self, ivy: &mut IvyGrowth) {
        for (side, from, to) in [(-1., 0.08, 0.56), (1., 0.24, 0.48)] {
            let [eave, peak] = gable(side, FRONT);
            ivy.hang(&[eave.lerp(peak, from), eave.lerp(peak, to)], -Vec3::Z);
            let [eave, peak] = gable(-side, REAR);
            ivy.hang(&[eave.lerp(peak, from), eave.lerp(peak, to)], -Vec3::Z);
        }
        for i in [1, 3, 4, 7] {
            let rail = |t| Vec3::new(MID + HALF, EAVE, t);
            ivy.hang(&[rail(at_bay(i)), rail(at_bay(i) + 1.5)], -Vec3::X);
        }
        // Root the low vines in the two stone sill caps. Continue up
        // the copper posts, keeping the view down the central aisle open.
        for side in [-1., 1.] {
            let corner = Vec3::new(MID + HALF * side, SILL, FRONT);
            ivy.climb(
                corner - Vec3::Z * 0.061,
                Vec3::X,
                -Vec3::Z,
                0.12,
                EAVE - SILL,
            );
            let foot = corner - Vec3::X * (side * 0.51) - Vec3::Z * 0.18;
            ivy.climb(Vec3::new(foot.x, 0., foot.z), Vec3::X, -Vec3::Z, 0.97, SILL);
            let start = Vec3::new(MID + side * GLASS_WIDTH * 0.5, HEIGHT, FRONT - 0.029);
            ivy.hang(&[start, start + Vec3::X * (side * 0.74)], -Vec3::Z);
        }
        // Broken ribbons along the undersides of individual rafters.
        // Leave whole bays bare so sunlight still breaks across the aisle.
        for (i, side, a, b) in [
            (1, -1., 0.17, 0.45),
            (2, 1., 0.04, 0.23),
            (3, -1., 0.06, 0.28),
            (5, 1., 0.21, 0.51),
            (6, -1., 0.11, 0.39),
            (7, 1., 0.02, 0.24),
        ] {
            let [eave, peak] = gable(side, at_bay(i));
            let out = Vec3::new(-side * (PEAK - EAVE), -HALF, 0.).normalize();
            let underside = |t| eave.lerp(peak, t) + out * (rafter_width(i) * 0.5);
            ivy.hang(&[underside(a), underside(b)], Vec3::Z);
        }
        let lintel = |x| Vec3::new(x, 6.99, HERB_GATE[1] - 0.55);
        ivy.hang(
            &[lintel(HERB_GATE[0] - 1.99), lintel(HERB_GATE[0] - 0.2)],
            -Vec3::Z,
        );
        for z in [36., 43.5, 46.6] {
            ivy.climb(
                Vec3::new(MID - HALF + 0.3, 0., z),
                Vec3::Z,
                Vec3::X,
                1.5,
                4.7,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_glasshouse_lights_fit_the_lifting_gate() {
        let pitch = HALF / 6.;
        assert_eq!((GLASS_WIDTH * 0.5) % pitch, 0.);
        assert!(HEIGHT * 2. + 0.12 < PEAK - (PEAK - EAVE) * GLASS_WIDTH / (2. * HALF));
        for sign in [-1., 1.] {
            let [eave, peak] = gable(sign, at_bay(0));
            assert_eq!(eave.x, MID + HALF * sign);
            assert_eq!(peak.z, GLASS_GATE[1]);
        }
        assert_eq!(at_bay(BAYS), REAR);
        for module in [include_str!("dressing.rs"), include_str!("../stone.rs")] {
            assert!(!module.contains("end_lights("));
        }
    }
}
