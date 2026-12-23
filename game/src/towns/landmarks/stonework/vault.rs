//! Three-sided lintels and recessed arcades. Each stone has a front,
//! soffit and return so oblique and under-arch views retain their depth.
use super::*;

fn wedge<const N: usize>(m: &mut Mesh, face: [V; N], depth: f32, c: Color) -> EngineResult<()> {
    let rear = face.map(|p| p + V::Z * depth);
    profile::cap(m, face, -V::Z, c)?;
    profile::cap(m, rear, V::Z, c)?;
    let centre = face.iter().copied().sum::<V>() / N as f32;
    for i in 0..N {
        let j = (i + 1) % N;
        let mut normal = (face[j] - face[i]).cross(V::Z).normalize();
        if normal.dot(face[i] - centre) < 0. {
            normal = -normal;
        }
        quad(
            m,
            &Mat4::IDENTITY,
            [face[i], face[j], rear[j], rear[i]],
            normal,
            c,
        )?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Course {
    Stone,
    Inlay,
    Voussoirs,
}

impl Workshop {
    /// p is the centre of the clear opening at spring height. The outer
    /// stone extends above and beyond the clear span by 38% of its radius.
    pub fn arch(&mut self, p: V, radius: f32, depth: f32) -> EngineResult<()> {
        let d = self.dye;
        for sign in SIDES {
            let at = |x: f32, y: f32, z: f32| p + v(sign * x, y, z) * radius;
            let path = |r: f32, z: f32| {
                [
                    at(1. + r, 0., z),
                    at(1. + r, 0.28 + 0.38 * r, z),
                    at(0.44 + 0.39 * r, 0.84 + r, z),
                    at(0., 0.84 + r, z),
                ]
            };
            let lower = path(0., 0.);
            let upper = path(0.38, 0.);
            // Fill the haunch behind the voussoirs, including the soffit.
            let outer = at(1.38, 1.22, 0.);
            wedge(&mut self.cut, [upper[1], outer, upper[2]], depth, d.stone)?;
            for i in 0..3 {
                wedge(
                    &mut self.cut,
                    [lower[i], lower[i + 1], upper[i + 1], upper[i]],
                    depth,
                    d.shadow,
                )?;
            }
            for (inside, outside, front, tint, course) in [
                (0., 0.052, -0.09, d.ash, Course::Stone),
                (0.057, 0.079, -0.095, d.bronze, Course::Inlay),
                (0.095, 0.302, -0.043, d.stone, Course::Voussoirs),
                (0.31, 0.33, -0.084, d.bronze, Course::Inlay),
                (0.337, 0.38, -0.087, d.ash, Course::Stone),
            ] {
                // A finger past the body's own faces: under it, over it, below it.
                let proud = |t: f32| match t {
                    0. => -0.006,
                    0.38 => 0.386,
                    t => t,
                };
                let foot = |mut rim: [V; 4]| {
                    rim[0].y -= 0.006 * radius;
                    rim
                };
                let lo = foot(path(proud(inside), front));
                let hi = foot(path(proud(outside), front));
                let batch = if matches!(course, Course::Inlay) {
                    &mut self.metal
                } else {
                    &mut self.cut
                };
                for i in 0..3 {
                    let count = if matches!(course, Course::Voussoirs) {
                        [2, 5, 3][i]
                    } else {
                        1
                    };
                    for j in 0..count {
                        let space = if count == 1 { 0. } else { 0.018 };
                        let a = (j as f32 + space) / count as f32;
                        let b = (j as f32 + 1. - space) / count as f32;
                        let w = |rim: [V; 4], t| rim[i].lerp(rim[i + 1], t);
                        let offset = if count > 1 && j % 2 == 0 {
                            -0.014 * radius
                        } else {
                            0.
                        };
                        wedge(
                            batch,
                            [w(lo, a), w(lo, b), w(hi, b), w(hi, a)].map(|q| q + V::Z * offset),
                            -front * radius - offset + 0.021,
                            tint,
                        )?;
                    }
                }
            }
        }
        let key = p + V::Y * radius * 0.77 - V::Z * radius * 0.072;
        section(
            &mut self.cut,
            key,
            [radius * 0.21, radius * 0.21],
            key + V::Y * radius * 0.52,
            [radius * 0.33, radius * 0.25],
            radius * 0.04,
            d.ash,
        )?;
        self.sigil(key + v(0., 0.25, -0.116) * radius, 0.117 * radius)
    }

    /// The shaft, arrises and splayed footing all fit the supplied bounds.
    pub fn pier(&mut self, foot: V, width: f32, h: f32) -> EngineResult<()> {
        let d = self.dye;
        let y = |k: f32| foot + V::Y * (k * width);
        let neck = foot + V::Y * (h - width * 0.58);
        let course = |a: f32, t: f32| [width * a, width * t];
        let plinth = course(1., 1.);
        let shaft = course(0.76, 0.76);
        section(
            &mut self.cut,
            foot,
            plinth,
            y(0.22),
            plinth,
            width * 0.09,
            d.shadow,
        )?;
        section(
            &mut self.cut,
            y(0.22),
            plinth,
            y(0.44),
            shaft,
            width * 0.093,
            d.stone,
        )?;
        section(
            &mut self.cut,
            y(0.44),
            shaft,
            neck,
            shaft,
            width * 0.11,
            d.stone,
        )?;
        section(
            &mut self.cut,
            neck,
            shaft,
            neck + V::Y * width * 0.38,
            plinth,
            width * 0.1,
            d.stone,
        )?;
        block(
            &mut self.cut,
            foot + V::Y * (h - width * 0.1),
            v(width, width * 0.2, width),
            width * 0.07,
            d.shadow,
        )?;
        for (height, w) in [
            (0.19, 1.02),
            (0.47, 0.83),
            (0.54, 0.8),
            (h / width - 0.64, 0.85),
            (h / width - 0.21, 1.03),
        ] {
            block(
                &mut self.metal,
                y(height),
                v(w, 0.035, w) * width,
                width * 0.094,
                d.bronze,
            )?;
        }
        for s in SIDES {
            for k in SIDES {
                for edge in [v(0.228 * s, 0., k * 0.376), v(0.376 * s, 0., k * 0.228)] {
                    let off = edge * width;
                    beam(
                        &mut self.cut,
                        y(0.55) + off,
                        neck + off,
                        width * 0.068,
                        d.ash,
                    )?;
                }
            }
        }
        Ok(())
    }

    /// A shallow occupied tier, with a gallery rail at shoulder height.
    pub fn arcade(&mut self, p: V, count: usize, bay: f32, seed: usize) -> EngineResult<()> {
        let d = self.dye;
        let width = count as f32 * bay;
        let y = V::Y * bay;
        let front = -V::Z * bay;
        self.cut
            .add_box(p + y * 0.63, v(width, 1.27 * bay, 0.36), d.shadow)?;
        for (up, thick, depth) in [(0., 0.13, 0.54), (1.24, 0.11, 0.44)] {
            self.cut.add_box(
                p + y * up + front * depth * 0.45,
                v(width + 0.35, thick * bay, depth * bay),
                d.ash,
            )?;
        }
        for i in 0..=count {
            let q = p + V::X * (i as f32 * bay - width * 0.5);
            self.cut.add_box(
                q + y * 0.58 + front * 0.2,
                v(0.134, 1.2, 0.31) * bay,
                d.stone,
            )?;
            self.cut.add_box(
                q + y * 0.98 + front * 0.23,
                v(0.247, 0.18, 0.32) * bay,
                d.ash,
            )?;
            if i == count {
                break;
            }
            let mid = q + V::X * bay * 0.5;
            for s in SIDES {
                let a = mid + v(s * 0.432, 0.85, -0.244) * bay;
                let b = mid + v(s * 0.18, 1.124, -0.244) * bay;
                beam(&mut self.cut, a, b, 0.105 * bay, d.ash)?;
            }
            if (i * 3 + seed) % 7 < 5 {
                for dx in [-0.13, 0., 0.13] {
                    let height = if dx == 0. { 0.55 } else { 0.44 };
                    self.light.add_box(
                        mid + v(dx, 0.45 + height * 0.35, -0.06) * bay,
                        v(0.07, height, 0.047) * bay,
                        d.light,
                    )?;
                }
            }
            for dx in [-0.45, -0.15, 0.15, 0.45] {
                self.cut.add_box(
                    mid + v(dx, 0.185, -0.444) * bay,
                    v(0.049, 0.32, 0.052) * bay,
                    d.stone,
                )?;
            }
        }
        self.metal.add_box(
            p + y * 0.35 + front * 0.444,
            v(width, 0.048 * bay, 0.066 * bay),
            d.bronze,
        )
    }
}
