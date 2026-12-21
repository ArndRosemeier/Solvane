//! The stone drum, the two public levels and the independent workers' stair.
//! Coordinates are local to the upper station. X follows the old ore road.
use super::*;
use crate::dungeon::{add_turned_box, glow};
use crate::towns::landmarks::beam;
use engine::texgen::{self, MedievalLayer};
use std::f32::consts::TAU;

pub(super) const X: Vec3 = Vec3::X;
pub(super) const Y: Vec3 = Vec3::Y;
pub(super) const Z: Vec3 = Vec3::Z;
pub(super) const BOTH: [f32; 2] = [-1., 1.];
pub(super) fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub(super) fn iron() -> Color {
    rgb(65, 67, 76)
}
pub(super) fn brass() -> Color {
    rgb(218, 139, 56)
}
pub(super) fn copper() -> Color {
    rgb(146, 72, 37)
}
pub(super) fn hot() -> Color {
    rgb(255, 111, 24)
}
pub(super) fn ice() -> Color {
    rgb(91, 212, 255)
}
pub(super) fn metal(mut mesh: Mesh) -> EngineResult<PreparedMesh> {
    mesh.set_material_maps(texgen::layer(MedievalLayer::Iron).material_maps())?;
    mesh.set_surface_material(SurfaceMaterial {
        metallic: 0.51,
        roughness: 0.49,
        ..Default::default()
    });
    Ok(mesh.prepare())
}
pub(super) fn shine(mut mesh: Mesh) -> PreparedMesh {
    mesh.set_surface_material(glow(2.4));
    mesh.prepare()
}

#[derive(Default)]
pub(super) struct Foundry {
    stone: Mesh,
    alloy: Mesh,
    light: Mesh,
    pub solids: Vec<(Place, Vec3)>,
    pub lamps: Vec<(Vec3, Color, f32, f32)>,
}
impl Foundry {
    pub fn build() -> EngineResult<Self> {
        let mut f = Self::default();
        f.drum()?;
        f.hearth()?;
        f.headframe()?;
        for y in LEVELS {
            f.station(y)?;
        }
        f.stair(0., -PITCH)?;
        f.stair(FURNACE, -51.6)?;
        for (y, r) in [(0., 12.), (-PITCH, 16.), (FURNACE, 12.), (-51.6, 16.)] {
            f.floor(-20., -13., y, 6., r)?;
            f.rail(v(-19.8, y, 7.6), v(-19.8, y, r))?;
            f.rail(v(-19.8, y, r), v(-13., y, r))?;
            if r > 13. {
                f.rail(v(-13., y, 7.6), v(-13., y, 12.))?;
            }
        }
        for i in 0..7 {
            let x = -39. - i as f32 * 3.6;
            let at = X * x + Y * ((x + 40.).min(0.) * 0.25);
            for s in BOTH {
                let b = at + Z * 3.8 * s;
                f.alloy.add_box(b + Y * 2.45, v(0.35, 5.7, 0.42), iron())?;
                beam(
                    &mut f.alloy,
                    b + Y * 4.,
                    b + Y * 5. - Z * s * 2.,
                    0.4,
                    copper(),
                )?;
            }
            f.alloy.add_box(at + Y * 5., v(0.45, 0.45, 8.), iron())?;
        }
        Ok(f)
    }
    pub fn finish(mut self) -> EngineResult<Vec<PreparedMesh>> {
        texgen::layer(MedievalLayer::Blockwork).apply_triplanar(&mut self.stone)?;
        Ok(vec![
            self.stone.prepare(),
            metal(self.alloy)?,
            shine(self.light),
        ])
    }
    #[cfg(test)]
    pub fn meshes(&self) -> [(&'static str, &Mesh); 3] {
        [
            ("drum stone", &self.stone),
            ("drum metal", &self.alloy),
            ("drum light", &self.light),
        ]
    }
    fn solid(&mut self, p: Vec3, size: Vec3) {
        self.solids.push((place(p), size * 0.5));
    }
    fn floor(&mut self, a: f32, b: f32, y: f32, l: f32, r: f32) -> EngineResult<()> {
        let c = v((a + b) * 0.5, y - 0.25, (l + r) * 0.5);
        let size = v(b - a, 0.5, r - l);
        self.solid(c, size);
        self.stone.add_box(c, size, rgb(94, 99, 112))?;
        for z in [l, r] {
            // The trims stand past the slab's ends, each by its own amount:
            // a shared end plane would flicker.
            self.alloy.add_box(
                c.with_z(z) - Y * 0.2,
                v(size.x + 0.02, 0.52, 0.17),
                copper(),
            )?;
            self.alloy.add_box(
                c.with_z(z) - Y * 0.41,
                v(size.x + 0.03, 0.09, 0.22),
                brass(),
            )?;
        }
        Ok(())
    }
    fn rail(&mut self, a: Vec3, b: Vec3) -> EngineResult<()> {
        let n = (b.distance(a) / 2.).ceil() as usize;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            beam(&mut self.alloy, p, p + Y * 1.25, 0.115, iron())?;
            self.alloy
                .add_box(p + Y * 1.25, Vec3::splat(0.19), brass())?;
        }
        for h in [0.35, 0.67, 1.21] {
            beam(
                &mut self.alloy,
                a + Y * h,
                b + Y * h,
                0.085,
                if h > 1. { brass() } else { iron() },
            )?;
        }
        let d = b - a;
        let angle = d.y.atan2(d.x);
        let (size, angle) = if d.z.abs() > 0. {
            (v(0.14, 1.23, d.z.abs()), 0.)
        } else {
            (v(d.length(), 1.23, 0.14), angle)
        };
        self.solids.push((
            place((a + b) * 0.5 + Y * 0.61).with_roll_deg(angle.to_degrees()),
            size * 0.5,
        ));
        Ok(())
    }
    fn flight(&mut self, a: Vec3, b: Vec3) -> EngineResult<()> {
        let d = b - a;
        let angle = d.y.atan2(d.x);
        let normal = v(-angle.sin(), angle.cos(), 0.);
        self.solids.push((
            place((a + b) * 0.5 - normal * 0.15).with_roll_deg(angle.to_degrees()),
            v(d.length() * 0.5, 0.15, 1.82),
        ));
        let steps = (d.y.abs() / 0.18).ceil() as usize;
        for i in 0..steps {
            let at = a.lerp(b, (i as f32 + 0.5) / steps as f32);
            self.alloy.add_box(
                at - Y * 0.17,
                v(d.x / steps as f32 + 0.01, 0.34, 3.6),
                iron(),
            )?;
            self.alloy.add_box(
                at - Y * 0.015 - X * 0.18 * d.y.signum(),
                v(0.06, 0.04, 3.3),
                brass(),
            )?;
        }
        for s in BOTH {
            let offset = Z * 1.74 * s;
            self.rail(a + offset, b + offset)?;
            beam(
                &mut self.alloy,
                a + offset - Y * 0.38,
                b + offset - Y * 0.38,
                0.42,
                copper(),
            )?;
        }
        Ok(())
    }
    fn stair(&mut self, top: f32, end: f32) -> EngineResult<()> {
        let mid = (top + end) * 0.5;
        self.flight(v(-13., top, 10.), v(13., mid, 10.))?;
        self.flight(v(-13., end, 14.), v(13., mid, 14.))?;
        self.floor(13., 17., mid, 8., 16.)?;
        self.rail(v(16.8, mid, 8.), v(16.8, mid, 16.))?;
        for z in [8., 16.] {
            self.rail(v(13., mid, z), v(16.8, mid, z))?;
        }
        let p = v(16.6, mid + 2., 12.);
        self.light.add_box(p, v(0.36, 1.4, 0.36), ice())?;
        self.lamps.push((p - X, ice(), 6., 12.));
        Ok(())
    }
    fn station(&mut self, y: f32) -> EngineResult<()> {
        self.floor(-22., -2.55, y, -7.7, 7.7)?;
        {
            self.floor(-39., -22., y, -4., 4.)?;
            for s in BOTH {
                self.rail(v(-39., y, 3.9 * s), v(-22., y, 3.9 * s))?;
                self.rail(v(-22., y, 3.9 * s), v(-22., y, 7.6 * s))?;
                for z in [1.18, 1.28] {
                    self.alloy
                        .add_box(v(-20., y + 0.03, z * s), v(36., 0.06, 0.075), copper())?;
                }
            }
        }
        self.rail(v(-22., y, -7.6), v(-2.7, y, -7.6))?;
        self.rail(v(-13., y, 7.6), v(-2.7, y, 7.6))?;
        self.rail(v(-22., y, 7.6), v(-20., y, 7.6))?;
        // Its ends run into the gate jambs.
        self.rail(v(-2.7, y, -R + 1.85), v(-2.7, y, R - 1.85))?;
        for s in BOTH {
            let at = v(-2.85, y, s * R);
            for side in BOTH {
                let p = at + Z * side * 1.95;
                for i in 1..=11 {
                    self.alloy.add_box(
                        p - X * 0.232 + Y * i as f32 * 0.38,
                        Vec3::splat(0.085),
                        brass(),
                    )?;
                }
                self.alloy
                    .add_box(p + Y * 2.35, v(0.43, 4.7, 0.34), iron())?;
                for h in [0.33, 3.35, 4.62] {
                    self.alloy
                        .add_box(p + Y * h, v(0.53, 0.21, 0.48), brass())?;
                }
            }
            self.alloy.add_box(
                at + Y * 4.5,
                v(0.44, 0.57, 4.3),
                if s > 0. { iron() } else { copper() },
            )?;
            for j in -9..=9 {
                self.alloy.add_box(
                    at + Y * 4.48 - X * 0.24 + Z * (j as f32 * 0.21),
                    Vec3::splat(0.085),
                    brass(),
                )?;
            }
            for side in BOTH {
                let p = at + Z * side * 1.95;
                beam(
                    &mut self.alloy,
                    p + Y * 3.35,
                    p + Y * 4.48 - Z * side * 0.88,
                    0.17,
                    brass(),
                )?;
            }
            let color = if s > 0. { ice() } else { hot() };
            for x in [-1., -3., -5., -7.] {
                let p = at + X * x + Y * 0.018;
                for side in BOTH {
                    beam(
                        &mut self.alloy,
                        p + X * 0.52,
                        p + Z * side * 0.64,
                        0.085,
                        brass(),
                    )?;
                }
            }
            // Down is amber, up is glacial blue. Repeat the arrow above the gate.
            for j in [0., 0.45] {
                let c = at - X * 0.28 + Y * (4.44 + j);
                for k in BOTH {
                    beam(
                        &mut self.light,
                        c + Y * s * 0.24,
                        c + Z * k * 0.55 - Y * s * 0.15,
                        0.105,
                        color,
                    )?;
                }
            }
            self.lamps.push((at - X * 2. + Y * 3., color, 6., 11.));
            for x in [-19., -13., -7.] {
                // Standing on the hand rail, bottom 2 cm under its top bar.
                let p = v(x, y + 1.4, s * 7.58);
                if s < 0. || x > -13. {
                    self.light.add_box(p, v(0.21, 0.42, 0.21), color)?;
                }
            }
        }
        self.lamps
            .push((v(-16., y + 4., 0.), rgb(255, 185, 112), 7., 14.));
        Ok(())
    }
}

impl Foundry {
    // Radial bays keyed into bedrock. Leave the west mouth clear above rail level.
    fn drum(&mut self) -> EngineResult<()> {
        for i in 0i32..28 {
            let a = TAU * (i as f32 + 0.5) / 28.;
            let n = v(-a.cos(), 0., a.sin());
            let t = Y.cross(n);
            let axes = [t, Y, n];
            let mouth = i == 0 || i == 27;
            let block = |m: &mut Mesh, x, y, r, w, h, d, c| {
                add_turned_box(m, n * r + t * x + Y * y, axes, v(w, h, d) * 0.5, c)
            };
            let sections = [(-53., -32.65), (-25., -16.65), (-9., -0.65), (7., 20.)];
            for &(lo, hi) in if mouth {
                &sections[..]
            } else {
                &[(-53., 20.)][..]
            } {
                block(
                    &mut self.stone,
                    0.,
                    (hi + lo) * 0.5,
                    26.,
                    6.,
                    hi - lo,
                    2.,
                    rgb(67, 74, 97),
                )?;
            }
            block(
                &mut self.stone,
                2.77,
                -17.,
                24.6,
                1.3,
                71.,
                2.2,
                rgb(71, 81, 105),
            )?;
            for j in 0..9 {
                let y = -48. + j as f32 * 8.;
                if mouth && LEVELS.contains(&y) {
                    continue;
                }
                // 2 cm under the landings that rest on it, so their tops never share a plane.
                block(
                    &mut self.stone,
                    0.,
                    y - 0.57,
                    24.,
                    5.94,
                    1.1,
                    3.8,
                    rgb(101, 107, 128),
                )?;
                block(
                    &mut self.alloy,
                    0.,
                    y - 0.3,
                    22.07,
                    5.25,
                    0.12,
                    0.13,
                    brass(),
                )?;
                block(
                    &mut self.alloy,
                    2.6,
                    y + 0.55,
                    23.33,
                    1.47,
                    1.45,
                    0.82,
                    copper(),
                )?;
                let bay = n * 24.6 + Y * y;
                let form = (i * 17 + j * 7 + i * j).rem_euclid(11);
                if form < 4 || (j < 2 && form < 8) {
                    self.kiln(bay, t, n)?;
                } else if form < 8 {
                    self.valves(bay, t, n)?;
                } else {
                    block(&mut self.alloy, 0., y + 2.25, 24.94, 3.8, 4.52, 0.4, iron())?;
                    for k in -2..=2 {
                        let h = if form == 10 { 1.5 } else { 0.65 };
                        block(
                            &mut self.light,
                            k as f32 * 0.52,
                            y + 2.38,
                            24.66,
                            0.30,
                            h,
                            0.14,
                            if form == 10 {
                                rgb(65, 148, 207)
                            } else {
                                rgb(241, 142, 58)
                            },
                        )?;
                    }
                }
                if (i + j * 3) % 5 == 0 && j > 0 {
                    block(
                        &mut self.alloy,
                        0.,
                        y - 2.25,
                        21.94,
                        1.52,
                        3.25,
                        0.07,
                        rgb(133, 29, 25),
                    )?;
                    for k in -2..=2 {
                        let a = k as f32 * 0.49;
                        let p = n * 21.85 + Y * (y - 2.52);
                        beam(
                            &mut self.alloy,
                            p,
                            p + (t * a.sin() + Y * a.cos()) * 0.69,
                            0.086,
                            brass(),
                        )?;
                    }
                }
                for side in BOTH {
                    let p = n * 24.4 + Y * (y + 3.45) + t * (side * 2.1);
                    beam(
                        &mut self.alloy,
                        p,
                        p + Y * 1.6 - t * side * 1.6,
                        0.36,
                        brass(),
                    )?;
                    beam(&mut self.alloy, p - Y * 3.4, p, 0.32, copper())?;
                    let q = n * 22.4 + Y * y + t * (side * 1.9);
                    beam(&mut self.alloy, q, q + Y * 1.26, 0.13, brass())?;
                }
                block(&mut self.alloy, 0., y + 1.26, 22.4, 5.2, 0.12, 0.17, iron())?;
            }
            if i % 2 == 0 {
                self.vault_rib(n)?;
            }
        }
        self.stone.add_box(Y * 23., v(51., 2., 51.), iron())?;
        self.stone.add_box(-Y * 36.5, v(53., 1., 53.), iron())?;
        Ok(())
    }

    fn vault_rib(&mut self, n: Vec3) -> EngineResult<()> {
        beam(
            &mut self.alloy,
            n * 23. + Y * 11.,
            n * 8. + Y * 21.,
            0.88,
            iron(),
        )?;
        beam(
            &mut self.alloy,
            n * 23. + Y * 11.3,
            n * 8. + Y * 21.3,
            0.29,
            brass(),
        )?;
        Ok(())
    }

    fn hearth(&mut self) -> EngineResult<()> {
        for z in [-11., -4., 3.] {
            let p = v(2., -51.96, z);
            self.light.add_box(p, v(33., 0.17, 2.75), rgb(235, 56, 9))?;
            for s in BOTH {
                self.stone
                    .add_box(p + Z * s * 1.6, v(34., 0.84, 0.57), rgb(104, 72, 65))?;
                for j in 0..31 {
                    let q = p
                        + Z * s * (0.6 + (j as f32 * 1.47 + z).sin() * 0.43)
                        + X * (j as f32 - 15.);
                    self.light
                        .add_box(q + Y * 0.09, v(1.48, 0.07, 0.13), rgb(255, 108, 18))?;
                }
            }
            self.lamps.push((p + Y * 2., hot(), 14., 19.));
        }
        for s in BOTH {
            for z in [-16., 17.] {
                let p = v(8. * s, 0., z);
                self.stone
                    .add_box(p - Y * 17., v(2.4, 70., 2.4), rgb(80, 87, 104))?;
                for y in [-47., -39., -31., -23., -15., -7., 1., 9., 17.] {
                    self.alloy
                        .add_box(p + Y * y, v(2.85, 0.62, 2.85), copper())?;
                    self.alloy
                        .add_box(p + Y * (y + 0.34), v(3., 0.1, 3.), brass())?;
                    self.light.add_box(
                        p + Y * (y + 3.6) - Z * z.signum() * 1.23,
                        v(0.18, 2.4, 0.17),
                        if y < -8. { hot() } else { ice() },
                    )?;
                }
            }
        }
        Ok(())
    }
    fn headframe(&mut self) -> EngineResult<()> {
        // A masonry leat enters above the buckets. A separate tailrace
        // takes the spent water through the north wall, away from the iron.
        for s in BOTH {
            for y in [-1., -17., -33.] {
                let start = v(-2.95, y, s * 7.13);
                beam(&mut self.alloy, start, start - X * 19., 0.55, iron())?;
                beam(
                    &mut self.alloy,
                    start,
                    start - X * 11. - Y * 6.,
                    0.58,
                    copper(),
                )?;
                for j in 0..5 {
                    let a = start - X * (2. + j as f32 * 2.);
                    beam(
                        &mut self.alloy,
                        a,
                        a - Y * (1. + j as f32 * 1.1),
                        0.21,
                        brass(),
                    )?;
                }
                if y < -24. {
                    self.stone
                        .add_box(v(-14., -42., s * 7.13), v(1.15, 19., 1.15), iron())?;
                }
            }
        }
        // The trough's floor 2 cm under the water's lip (y 15), so the sheet
        // of water running out over it never shares its plane.
        self.stone
            .add_box(v(11., 14.48, -21.5), v(4.5, 1., 11.), iron())?;
        for s in BOTH {
            self.alloy.add_box(
                v(11. + s * 2.15, 15.46, -21.5),
                v(0.38, 1.6, 10.96),
                copper(),
            )?;
            self.stone
                .add_box(v(11. + s * 2.4, -12., -19.), v(0.48, 2., 13.), iron())?;
        }
        self.stone
            .add_box(v(11., -12.65, -19.), v(5., 1., 13.), iron())?;
        self.lamps.push((v(8., 8., -14.), ice(), 13., 21.));
        self.lamps.push((v(7., -11., -12.), ice(), 10., 17.));
        self.lamps
            .push((v(6., 4., 3.), rgb(255, 165, 73), 10., 19.));
        self.lamps.push((v(2., -20., 2.), hot(), 12., 19.));
        self.lamps.push((v(-1., 15., -3.), ice(), 11., 18.));
        for z in [-9., 8.] {
            let p = v(4., 0., z);
            self.alloy
                .add_box(p - Y * 16., v(0.96, 71., 0.85), iron())?;
            for y in [-45., -36., -29., -20., -12., -4., 4., 12., 18.] {
                self.alloy
                    .add_box(p + Y * y, v(1.18, 0.48, 1.18), brass())?;
            }
            for y in [LOWER_GEAR, 12.] {
                beam(
                    &mut self.alloy,
                    p + Y * (y - 5.),
                    v(4., y, 0.),
                    0.66,
                    copper(),
                )?;
            }
        }
        for y in [LOWER_GEAR, 12.] {
            self.alloy
                .add_box(v(5., y, 0.), v(3.9, 1.03, 1.03), iron())?;
        }
        self.alloy
            .add_box(v(15., 2., -3.), v(17., 1.5, 1.5), copper())?;
        Ok(())
    }
}

impl Foundry {
    fn kiln(&mut self, p: Vec3, t: Vec3, n: Vec3) -> EngineResult<()> {
        let c = p + Y * 1.65;
        for i in 0..=10 {
            let a = i as f32 * std::f32::consts::PI / 10.;
            let dir = t * a.cos() + Y * a.sin();
            // The brass keystone stands 2 cm proud of the copper voussoirs.
            let (depth, color) = if i == 5 {
                (0.52, brass())
            } else {
                (0.5, copper())
            };
            add_turned_box(
                &mut self.alloy,
                c + dir * 1.53,
                [dir, n.cross(dir), n],
                v(0.22, 0.27, depth),
                color,
            )?;
        }
        for i in -4..=4 {
            let x = i as f32 * 0.31;
            let h = 1.1 + (1.84 - x * x).sqrt();
            let b = p + t * x + Y * 0.49;
            beam(&mut self.light, b, b + Y * h, 0.156, rgb(245, 77, 13))?;
        }
        for s in BOTH {
            beam(
                &mut self.alloy,
                p + t * 1.55 * s,
                c + t * 1.55 * s,
                0.45,
                iron(),
            )?;
            beam(
                &mut self.alloy,
                c - n * 0.33 + t * s * 1.58,
                c - n * 0.33,
                0.12,
                copper(),
            )?;
        }
        beam(&mut self.alloy, c + Y * 1.61, p + Y * 6.8, 0.7, iron())?;
        Ok(())
    }
    fn valves(&mut self, p: Vec3, t: Vec3, n: Vec3) -> EngineResult<()> {
        for s in BOTH {
            let a = p + t * s * 1.31 + Y * 1.85;
            beam(&mut self.alloy, a, p + Y * 1.85, 0.52, copper())?;
            beam(&mut self.alloy, a, a + Y * 4., 0.52, copper())?;
            for h in [0., 1.4, 3.6] {
                add_turned_box(
                    &mut self.alloy,
                    a + Y * h,
                    [t, Y, n],
                    v(0.39, 0.11, 0.39),
                    brass(),
                )?;
            }
        }
        let c = p + Y * 1.85 - n * 0.49;
        for i in 0..12 {
            let ray = |k: f32| {
                let a = k * TAU / 12.;
                t * a.sin() + Y * a.cos()
            };
            let end = c + ray(i as f32);
            beam(&mut self.alloy, end, c + ray(i as f32 + 1.), 0.13, brass())?;
            if i % 2 == 0 {
                beam(&mut self.alloy, c, end, 0.09, copper())?;
            }
        }
        Ok(())
    }
}
