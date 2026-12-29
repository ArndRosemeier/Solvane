//! A hollow brass or silver setting around a cut-glass ribbon. Local +Z
//! faces the reader. Heights are in units of one complete sign.
use super::*;
use std::f32::consts::TAU;

struct Smith {
    metal: Mesh,
    glass: Mesh,
    rim: Color,
    stone: Color,
}

impl Smith {
    fn new(mark: Sign) -> Self {
        let (rim, stone) = match mark {
            Talk => (rgb(210, 233, 255), rgb(4, 161, 249)),
            // Bare iron. Grey is the colour of work far below the player.
            Locked => (rgb(92, 97, 110), rgb(52, 56, 68)),
            Return => (rgb(255, 174, 54), rgb(255, 156, 3)),
            Offer(con) => {
                let colour = con.color();
                (colour.lerp(Color::WHITE, 0.3), colour)
            }
        };
        let mut metal = Mesh::new();
        metal.set_surface_material(SurfaceMaterial {
            metallic: 0.81,
            roughness: 0.29,
            emission: 0.14,
            ..SurfaceMaterial::DEFAULT
        });
        let mut glass = Mesh::new();
        glass.set_surface_material(SurfaceMaterial {
            metallic: 0.13,
            roughness: 0.16,
            emission: if mark.playful() { 1.24 } else { 0.26 },
            ..SurfaceMaterial::DEFAULT
        });
        Self {
            metal,
            glass,
            rim,
            stone,
        }
    }

    fn finish(mut self) -> EngineResult<Mesh> {
        self.metal.append_translated(&self.glass, Vec3::ZERO)?;
        Ok(self.metal)
    }

    // Raised compass rose with alternating polished and shaded faces.
    fn compass(&mut self, p: Vec3, r: f32, points: usize) -> EngineResult<()> {
        let tip = p + Vec3::Z * r * 0.38;
        let edge = |i: usize| {
            let (s, c) = (TAU * i as f32 / (2 * points) as f32).sin_cos();
            let size = if i % 2 == 1 {
                0.31
            } else if i % 4 == 2 && points == 8 {
                0.62
            } else {
                1.
            };
            p + Vec3::new(c, s * 1.28, 0.) * r * size
        };
        for i in 0..2 * points {
            let col = if i % 2 == 0 {
                self.rim.lerp(Color::WHITE, 0.54)
            } else {
                shade(self.rim, 0.17)
            };
            face(&mut self.metal, &[edge(i), edge(i + 1), tip], col)?;
        }
        Ok(())
    }

    fn shank(&mut self, hook: bool) -> EngineResult<()> {
        // A dark outer wall, light-catching chamfers, narrow dark channel
        // and a convex, faceted luminous core. The return is solid metal.
        let profile = [
            (-1., -0.034),
            (-1., 0.034),
            (-0.88, 0.059),
            (-0.75, 0.064),
            (-0.66, 0.05),
            (-0.55, 0.055),
            (0., 0.065),
            (0.55, 0.055),
            (0.66, 0.05),
            (0.75, 0.064),
            (0.88, 0.059),
            (1., 0.034),
            (1., -0.034),
            (0.8, -0.05),
            (-0.8, -0.05),
        ];
        let count = if hook { 42 } else { 14 };
        let ring = |i: usize| {
            let t = i as f32 / count as f32;
            let (center, width) = spine(hook, t);
            let tangent = (spine(hook, (t + 0.001).min(1.)).0 - spine(hook, (t - 0.001).max(0.)).0)
                .normalize();
            let axis = Vec3::new(tangent.y, -tangent.x, 0.);
            profile.map(|(x, z)| {
                let cap = if i == count {
                    (1. - x * x) * 0.043
                } else if i == 0 {
                    -(1. - x * x) * 0.012
                } else {
                    0.
                };
                center + axis * x * width + Vec3::Z * z + tangent * cap
            })
        };
        let mut last = ring(0);
        for i in 1..=count {
            let next = ring(i);
            for j in 0..last.len() {
                let k = (j + 1) % last.len();
                let quad = [last[j], last[k], next[k], next[j]];
                let light = ((i * 23 + j * 7) as f32 * 1.135).sin();
                if (4..8).contains(&j) {
                    let c = self
                        .stone
                        .lerp(Color::WHITE, if j == 5 { 0.044 } else { 0. });
                    face(&mut self.glass, &quad[..3], shade(c, 0.78 + 0.20 * light))?;
                    face(
                        &mut self.glass,
                        &[quad[0], quad[2], quad[3]],
                        shade(c, 0.82 - 0.16 * light),
                    )?;
                } else {
                    let strength = match j {
                        0 | 11 | 13 => 0.23,
                        3 | 8 => 0.063,
                        _ => 0.88,
                    };
                    let col = if j == 2 || j == 9 {
                        self.rim.lerp(Color::WHITE, 0.44)
                    } else {
                        self.rim
                    };
                    face(&mut self.metal, &quad, shade(col, strength + 0.09 * light))?;
                }
            }
            last = next;
        }
        for (r, top) in [(ring(0), false), (last, true)] {
            let c = (r[0] + r[12]) * 0.5;
            for j in 0..r.len() {
                let (a, b) = (r[j], r[(j + 1) % r.len()]);
                let tri = if top { [a, b, c] } else { [b, a, c] };
                face(&mut self.metal, &tri, self.rim)?;
            }
        }
        let mount = |t| spine(hook, t).0 + Vec3::Z * 0.067;
        let t = if hook { 0.46 } else { 0.70 };
        let rose = mount(t);
        self.compass(rose, if hook { 0.064 } else { 0.077 }, 8)?;
        for j in 0..24 {
            let p = |i: usize, r| {
                let (s, c) = (TAU * i as f32 / 24.).sin_cos();
                rose + Vec3::new(c, s, 0.) * r
            };
            face(
                &mut self.metal,
                &[p(j, 0.041), p(j, 0.047), p(j + 1, 0.047), p(j + 1, 0.041)],
                shade(self.rim, 0.19),
            )?;
        }
        // Raised collars flare across both ends, with a bright edge on
        // the crown and a darker return that separates it from the inlay.
        for i in [0, count] {
            let r = ring(i);
            let d = if i == 0 { 1. } else { -1. };
            let t = i as f32 / count as f32;
            let dir = (spine(hook, t + d * 0.01).0 - spine(hook, t).0).normalize();
            for j in 1..11 {
                let a = r[j] + Vec3::Z * 0.009;
                let b = r[j + 1] + Vec3::Z * 0.009;
                let u = dir * 0.019;
                let v = dir * 0.026 - Vec3::Z * 0.014;
                let mut top = [a, b, b + u, a + u];
                let mut edge = [a + u, b + u, b + v, a + v];
                if i > 0 {
                    top.reverse();
                    edge.reverse();
                }
                face(&mut self.metal, &top, self.rim.lerp(Color::WHITE, 0.23))?;
                face(&mut self.metal, &edge, shade(self.rim, 0.19))?;
            }
        }
        for t in [0.10, 0.92] {
            self.compass(mount(t), 0.026, 4)?;
        }
        Ok(())
    }
}

fn shade(c: Color, strength: f32) -> Color {
    c.lerp(rgb(20, 12, 16), 1. - strength)
}

fn face(mesh: &mut Mesh, points: &[Vec3], c: Color) -> EngineResult<()> {
    let mut ids = Vec::with_capacity(points.len());
    for p in points {
        let id = mesh.add_point(*p)?;
        mesh.set_point_color(id, c)?;
        ids.push(id);
    }
    mesh.add_face(&ids)
}

/// Shared by the goldsmith and the travelling light, from foot to tip.
pub(super) fn spine(hook: bool, t: f32) -> (Vec3, f32) {
    if !hook {
        return (
            Vec3::new(0., -0.15 + 0.61 * t, 0.),
            0.059 + 0.028 * t + 0.10 * t * t * t,
        );
    }
    let bezier = |a: Vec3, b: Vec3, c: Vec3, d: Vec3, x: f32| {
        let y = 1. - x;
        a * y * y * y + b * 3. * x * y * y + c * 3. * y * x * x + d * x * x * x
    };
    let p = |x, y| Vec3::new(x, y, 0.);
    let bend = p(0.218, 0.245);
    let at = if t < 0.5 {
        bezier(
            p(-0.012, -0.15),
            p(-0.012, 0.076),
            p(0.218, 0.032),
            bend,
            t * 2.,
        )
    } else {
        bezier(
            bend,
            p(0.218, 0.479),
            p(-0.202, 0.485),
            p(-0.21, 0.206),
            t * 2. - 1.,
        )
    };
    (at, 0.063 + 0.032 * (t * 3.35).sin() + 0.014 * t)
}

fn jewel(mut smith: Smith) -> EngineResult<Mesh> {
    let n = 16;
    let ring = |i: usize, r: f32, z: f32, shift: f32| {
        let (s, c) = (TAU * (i as f32 + shift) / n as f32).sin_cos();
        Vec3::new(c * r, s * r, z)
    };
    for i in 0..n {
        let col = smith.rim.lerp(Color::WHITE, 0.12 * (i % 3) as f32);
        let rim = [
            (0.01, -0.052),
            (0.094, -0.052),
            (0.115, -0.025),
            (0.115, 0.023),
            (0.105, 0.045),
            (0.086, 0.043),
        ];
        face(
            &mut smith.metal,
            &[
                ring(i, 0.01, -0.052, 0.),
                ring(i + 1, 0.01, -0.052, 0.),
                -Vec3::Z * 0.058,
            ],
            col,
        )?;
        for pair in rim.windows(2) {
            let [(a, z), (b, h)] = [pair[0], pair[1]];
            face(
                &mut smith.metal,
                &[
                    ring(i, a, z, 0.),
                    ring(i + 1, a, z, 0.),
                    ring(i + 1, b, h, 0.),
                    ring(i, b, h, 0.),
                ],
                col,
            )?;
        }
        let a = ring(i, 0.087, 0.041, 0.);
        let b = ring(i + 1, 0.087, 0.041, 0.);
        let c = ring(i, 0.052, 0.076, 0.5);
        let d = ring(i + 1, 0.052, 0.076, 0.5);
        let light = ((i * 11) % 7) as f32 / 7.;
        face(
            &mut smith.glass,
            &[a, b, c],
            shade(smith.stone, 0.12 + 0.68 * light),
        )?;
        face(
            &mut smith.glass,
            &[c, b, d],
            smith.stone.lerp(Color::WHITE, 0.14 * light),
        )?;
        face(
            &mut smith.glass,
            &[c, d, Vec3::Z * 0.086],
            shade(smith.stone, 1. - 0.46 * light),
        )?;
        if i % 4 == 0 {
            smith.compass(ring(i, 0.104, 0.047, 0.), 0.023, 4)?;
        }
    }
    smith.finish()
}

pub(super) fn make(part: Part) -> EngineResult<PreparedMesh> {
    let mesh = match part {
        Part::Stem(mark) => {
            let mut s = Smith::new(mark);
            s.shank(hook(mark))?;
            s.finish()?
        }
        Part::Gem(mark) => jewel(Smith::new(mark))?,
        Part::Spark => {
            let mut s = Smith::new(Offer(Con::White));
            s.rim = Color::WHITE;
            s.compass(Vec3::ZERO, 1., 4)?;
            let mut m = s.metal;
            m.set_surface_material(SurfaceMaterial {
                emission: 4.,
                ..SurfaceMaterial::DEFAULT
            });
            m
        }
    };
    Ok(mesh.prepare())
}
