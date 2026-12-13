use super::*;

// A missing section of the western slope. Derive the aperture and each roof
// panel from the same rafters, so the rain does not come through intact boards.
const HOLE_X: [f32; 2] = [-6., -2.];
const HOLE_Z: [f32; 2] = [27., 32.];

const fn pitch(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, EAVES + 4. - (if x < 0. { -x } else { x }) / 3., z)
}
pub(super) const BREACH: [Vec3; 4] = [
    pitch(HOLE_X[0], HOLE_Z[0]),
    pitch(HOLE_X[1], HOLE_Z[0]),
    pitch(HOLE_X[1], HOLE_Z[1]),
    pitch(HOLE_X[0], HOLE_Z[1]),
];

impl Builder {
    pub(super) fn trusses(&mut self, d: &mut Dress) -> EngineResult<()> {
        // Shell stays visible from the fen, even when the room detail is culled.
        let mut shell = Dress::default();
        for (x0, x1, z0, z1) in [
            (-12.3, 0., 17.65, HOLE_Z[0]),
            (-12.3, HOLE_X[0], HOLE_Z[0], HOLE_Z[1]),
            (HOLE_X[1], 0., HOLE_Z[0], HOLE_Z[1]),
            (-12.3, 0., HOLE_Z[1], 41.2),
            (0., 12.3, 17.65, 41.2),
        ] {
            let z = (z0 + z1) * 0.5;
            let (a, b) = (pitch(x0, z), pitch(x1, z));
            self.timber(
                &mut shell,
                span(a, b, 0.34),
                Vec3::new(z1 - z0, 0.68, a.distance(b)),
                rgb(57, 42, 38),
            )?;
            // Slate courses catch the last light against the roofline.
            let rows = ((x1 - x0) * 2.) as i32;
            for k in 0..rows {
                let t = (k as f32 + 0.5) / rows as f32;
                let top = span(a, b, 0.69).to_matrix().transform_vector3(Vec3::Y) * 0.69;
                shell
                    .wood
                    .add_box(a.lerp(b, t) + top, [0.099, 0.06, z1 - z0], rgb(57, 62, 76))?;
            }
        }
        // Stepped gables lap into both roof slopes, including above the great light.
        for sign in [-1., 1.] {
            for i in 0..6 {
                let x = (1. + 2. * i as f32) * sign;
                for z in [18.25, WALL_Z] {
                    let bottom = if z == WALL_Z && i < 2 { 13.3 } else { EAVES };
                    let h = pitch(x - sign, z).y - bottom;
                    self.timber(
                        &mut shell,
                        Place::new(x, bottom + h * 0.5, z),
                        Vec3::new(2., h, 0.78),
                        oak(),
                    )?;
                    shell.wood.add_box(
                        [x - sign, bottom + h * 0.5, z],
                        [0.2, h, 0.95],
                        rgb(56, 35, 27),
                    )?;
                }
            }
        }
        shell.wood.set_surface_material(SurfaceMaterial::WOOD);
        self.detail.append_translated(&shell.wood, Vec3::ZERO)?;

        for z in [19.25, 22.5, 26., 33., 36.5, 39.7] {
            for sign in [-1., 1.] {
                let a = Vec3::new(10.73 * sign, 8.85, z);
                let b = pitch(11.5 * sign, z) - Vec3::Y * 0.16;
                let c = pitch(0., z) - Vec3::Y * 0.24;
                beam(&mut d.wood, b, c, 0.48, oak())?;
                beam(&mut d.wood, a, b.lerp(c, 0.39), 0.38, oak())?;
                beam(&mut d.wood, a, a + Vec3::Y * 1.75, 0.32, oak())?;
                for u in [0.24, 0.61] {
                    let p = b.lerp(c, u);
                    beam(&mut d.wood, p, Vec3::new(p.x, 9.82, z), 0.22, oak())?;
                    d.metal
                        .add_box([p.x, 9.86, z], [0.37, 0.25, 0.405], iron())?;
                }
            }
            d.wood.add_box([0., 9.82, z], [22., 0.35, 0.38], oak())?;
        }
        for x in [-9., -6., -2., 0., 4., 8.] {
            let p = pitch(x, 29.3) - Vec3::Y * 0.12;
            d.wood.add_box(p, [0.28, 0.39, 22.9], oak())?;
        }
        // Stubs of splintered rafters, with two more hanging from a riven joint.
        for i in 0..8 {
            let z = 27.22 + i as f32 * 0.62;
            let x = HOLE_X[i % 2];
            let a = pitch(x, z);
            let b = a + Vec3::new(
                (0.55 + (i % 3) as f32 * 0.28) * if i % 2 == 0 { 1. } else { -1. },
                if i == 3 || i == 6 { -2.15 } else { -0.41 },
                0.04,
            );
            beam(&mut d.wood, a, b, 0.19, oak())?;
            beam(
                &mut d.wood,
                b,
                b + (b - a) * 0.31 + Vec3::X * 0.09,
                0.065,
                rgb(135, 92, 55),
            )?;
        }
        Ok(())
    }
}

impl Dress {
    pub(super) fn tracery(&mut self, w: Lancet) -> EngineResult<()> {
        let c = w.sill + Vec3::Y * w.spring;
        let half = w.span / 2.;
        let ring = c + Vec3::Y * (0.39 * w.rise);
        let radius = 0.25 * w.span;
        for i in 0..16 {
            // A torn rose window, a double lancet and a few missing spokes.
            let rim = |k: i32| {
                let t = TAU * k as f32 / 16.;
                ring + (w.across * t.cos() + Vec3::Y * t.sin()) * radius
            };
            if !matches!(i, 9 | 10) {
                beam(&mut self.metal, rim(i), rim(i + 1), 0.09, iron())?;
            }
            if matches!(i, 0 | 2 | 4 | 6 | 8 | 12 | 14) {
                beam(&mut self.metal, ring, rim(i), 0.061, iron())?;
            }
        }
        beam(&mut self.metal, w.sill, ring, 0.13, iron())?;
        for s in [-1., 1.] {
            let shoulder = c + w.across * half * s;
            beam(&mut self.metal, shoulder, ring, 0.105, iron())?;
            beam(
                &mut self.metal,
                w.sill + w.across * (0.58 * s * half),
                shoulder.lerp(ring, 0.42),
                0.068,
                iron(),
            )?;
        }
        Ok(())
    }

    pub(super) fn pennant(&mut self, post: Vec3, inward: Vec3) -> EngineResult<()> {
        let p = post + inward * 0.97;
        beam(&mut self.metal, post, p + inward * 0.97, 0.065, brass())?;
        for i in 0..10 {
            let g = i as f32 * 0.16;
            let h = [2.6, 3., 2.8, 3.8, 4.2, 3.5, 3.75, 2.4, 2.65, 2.1][i];
            let q = p + inward * (g - 0.72) + Vec3::Z * (g * 9.).sin() * 0.06;
            let cloth = match i {
                0 | 9 => rgb(169, 115, 56),
                2 | 6 | 7 => rgb(67, 36, 81),
                _ => rgb(85, 45, 95),
            };
            self.wood
                .add_box(q - Vec3::Y * (h * 0.5), [0.17, h, 0.054], cloth)?;
            let diamond = 1. - (g - 0.72).abs() / 0.8;
            self.metal
                .add_box(q - Vec3::Y * 1.25, [0.166, 0.96 * diamond, 0.063], brass())?;
        }
        Ok(())
    }
}
