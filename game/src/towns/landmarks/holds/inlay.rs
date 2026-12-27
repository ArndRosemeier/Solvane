//! Lay the processional paths from the walking graph. Thin, upward-facing
//! faces in existing batches leave navigation and the ground surface alone.
use super::*;

struct Inlay {
    field: Color,
    rim: Color,
    vein: Color,
    sides: usize,
}

impl Works<'_> {
    pub(super) fn inlay(&mut self) -> EngineResult<()> {
        let design = match self.site.style {
            Style::Forge => Inlay {
                field: rgb(43, 62, 92),
                rim: rgb(209, 157, 80),
                vein: rgb(112, 145, 169),
                sides: 4,
            },
            Style::Moot => Inlay {
                field: rgb(121, 51, 34),
                rim: rgb(219, 171, 100),
                vein: rgb(246, 202, 141),
                sides: 8,
            },
            Style::Underroots => Inlay {
                field: rgb(50, 35, 75),
                rim: rgb(177, 152, 187),
                vein: rgb(152, 113, 224),
                sides: 12,
            },
        };
        let mut nodes = Vec::new();
        for street in self.site.streets() {
            let mut last = None;
            for [x, _, z] in street {
                let [u, w] = self.site.local(x, z);
                let p = v(u, self.site.level(w) - self.site.rise, w);
                if let Some(a) = last {
                    design.stripe(self, a, p)?;
                }
                if w > RUN && !nodes.contains(&p) {
                    nodes.push(p);
                }
                last = Some(p);
            }
        }
        for p in nodes {
            design.seal(self, p)?;
        }
        Ok(())
    }
}

impl Inlay {
    fn stripe(&self, b: &mut Works<'_>, a: Vec3, p: Vec3) -> EngineResult<()> {
        let dir = (p - a).normalize();
        let side = Vec3::Y.cross(dir).normalize();
        let start = if a.z > RUN { a + dir * 3.6 } else { a };
        let end = if p.z > RUN { p - dir * 3.6 } else { p };
        // Where two paths meet at an acute turn they cross: each colour lies at
        // a height of its own, or the crossings flicker.
        let band = |m: &mut Mesh, x: f32, width: f32, up: f32, tint| {
            let edge = |u| side * u + Vec3::Y * up;
            let l = edge(x - width * 0.5);
            let r = edge(x + width * 0.5);
            quad(
                m,
                &Mat4::IDENTITY,
                [start + l, start + r, end + r, end + l],
                Vec3::Y,
                tint,
            )
        };
        band(&mut b.stone, 0., 3.5, 0.095, self.field)?;
        for s in SIDES {
            band(&mut b.metal, 1.84 * s, 0.18, 0.102, self.rim)?;
            band(&mut b.stone, 2.2 * s, 0.09, 0.109, self.vein)?;
        }
        let count = (start.distance(end) / 5.).round() as usize;
        for i in 0..count {
            let c = start.lerp(end, (i as f32 + 0.5) / count as f32) + Vec3::Y * 0.116;
            let d = dir * 0.61;
            let w = side * 0.26;
            quad(
                &mut b.metal,
                &Mat4::IDENTITY,
                [c - d, c + w, c + d, c - w],
                Vec3::Y,
                self.rim,
            )?;
        }
        Ok(())
    }

    fn seal(&self, b: &mut Works<'_>, p: Vec3) -> EngineResult<()> {
        let centre = p + Vec3::Y * 0.127;
        let ray = |i: usize, n: usize| {
            let a = TAU * i as f32 / n as f32;
            v(a.sin(), 0., a.cos())
        };
        // One eight-sided landing masks the join even on the acute turns.
        for i in 0..8 {
            let a = ray(i, 8);
            let d = ray(i + 1, 8);
            let ring = |m: &mut Mesh, inner, outer, tint| {
                let at = |r| [centre + a * r, centre + d * r];
                let [l, r] = at(inner);
                let [s, t] = at(outer);
                quad(m, &Mat4::IDENTITY, [l, r, t, s], Vec3::Y, tint)
            };
            ring(&mut b.metal, 4.42, 4.65, self.rim)?;
            ring(&mut b.stone, 3.79, 4.42, self.field)?;
            ring(&mut b.stone, 3.67, 3.79, self.vein)?;
            ring(&mut b.stone, 0.65, 3.67, self.field)?;
        }
        let o = centre + Vec3::Y * 0.016;
        for i in 0..self.sides {
            let a = ray(2 * i, self.sides * 2);
            let d = ray(2 * i + 1, self.sides * 2);
            let e = ray(2 * i + 2, self.sides * 2);
            quad(
                &mut b.metal,
                &Mat4::IDENTITY,
                [o, o + a * 1.1, o + d * 3.2, o + e * 1.1],
                Vec3::Y,
                self.rim,
            )?;
        }
        Ok(())
    }
}
