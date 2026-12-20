//! The astronomical instrument motif is legible even from the far gate.
use super::*;

const FACE: f32 = R + 0.69;

impl Hall<'_> {
    pub(super) fn facade(&mut self) -> EngineResult<()> {
        for (h, d, r, c) in [
            (H, 0.41, FACE, deep()),
            (H + 0.25, 0.13, FACE + 0.12, brass()),
            (3. * H - 0.53, 0.68, FACE, deep()),
            (3. * H - 0.89, 0.14, FACE + 0.27, brass()),
            (3. * H, 0.37, FACE + 0.14, brass()),
        ] {
            hoop(&mut self.f.metal, r, h, d, c)?;
        }
        for i in 0..6 {
            let a = i as f32 * TAU / 6.;
            self.dial(a + PI / 6., 3., false)?;
            self.dial(a + PI / 6., 13.42, true)?;
            for j in 2..14 {
                let b = a + j as f32 * STEP;
                let top = H * 3. - 0.5;
                quad(
                    &mut self.f.enamel,
                    &Mat4::IDENTITY,
                    [
                        p(b, FACE, H),
                        p(b + STEP, FACE, H),
                        p(b + STEP, FACE, top),
                        p(b, FACE, top),
                    ],
                    p(b, 1., 0.),
                    deep(),
                )?;
                beam(
                    &mut self.f.metal,
                    p(b, FACE, 0.31),
                    p(b + STEP, FACE, 0.31),
                    0.46,
                    deep(),
                )?;
            }
            for side in [-1., 1.] {
                self.column(a + side * STEP * 3., i == 0)?;
            }
        }
        self.crown()
    }

    fn column(&mut self, a: f32, front: bool) -> EngineResult<()> {
        let r = FACE + 0.23;
        self.solid(frame(p(a, r, 3.), a), v(0.58, 3., 0.58));
        for (start, end) in [(0., H), (H, 3. * H - 0.58)] {
            let foot = if front && start > 0. { 9.74 } else { start };
            for (y, radius, h, c) in [
                (foot + 0.29, 0.74, 0.58, cream()),
                (foot + 0.65, 0.63, 0.16, brass()),
                ((foot + end) * 0.5, 0.495, end - foot - 1.42, cream()),
                (end - 0.65, 0.63, 0.16, brass()),
                (end - 0.29, 0.75, 0.58, cream()),
            ] {
                self.f.stone.append_translated(
                    &Mesh::cylinder(p(a, r, y), UP, radius, h, 12, c)?,
                    Vec3::ZERO,
                )?;
            }
            for flute in -3..=3 {
                let q = p(a + flute as f32 * PI / 6., 0.49, 0.);
                beam(
                    &mut self.f.trim,
                    p(a, r, foot + 0.71) + q,
                    p(a, r, end - 0.71) + q,
                    0.072,
                    brass(),
                )?;
            }
        }
        let tip = p(a, r, 3. * H + 0.6);
        beam(&mut self.f.metal, tip - UP * 1.1, tip, 0.22, brass())?;
        self.f
            .metal
            .append_translated(&Mesh::ball(tip, 0.31, brass())?, Vec3::ZERO)
    }

    fn dial(&mut self, a: f32, y: f32, upper: bool) -> EngineResult<()> {
        let centre = p(a, FACE + 0.12, y);
        let normal = p(a, 1., 0.);
        let tangent = p(a + PI / 2., 1., 0.);
        let size = if upper { 3.51 } else { 2.28 };
        let polar = |t: f32, r: f32| centre + (tangent * t.sin() + UP * t.cos()) * r * size;
        self.f.enamel.append_translated(
            &Mesh::cylinder(centre - normal * 0.06, normal, size, 0.12, 40, deep())?,
            Vec3::ZERO,
        )?;
        for i in 0..48 {
            let step = TAU / 48.;
            let t = i as f32 * step;
            beam(
                &mut self.f.metal,
                polar(t, 1.),
                polar(t + step, 1.),
                0.123,
                brass(),
            )?;
            beam(
                &mut self.f.trim,
                polar(t, 0.95),
                polar(t, if i % 3 == 0 { 0.83 } else { 0.9 }),
                0.067,
                brass(),
            )?;
        }
        for i in 0..8 {
            let t = i as f32 * PI / 4.;
            let point = polar(t, if i % 2 == 0 { 1.13 } else { 0.68 }) + normal * 0.064;
            for side in [-1., 1.] {
                let b = polar(t + side * PI / 8., 0.23) + normal * 0.06;
                let c = centre + normal * 0.46;
                quad(
                    &mut self.f.metal,
                    &Mat4::IDENTITY,
                    [c, b, point, (point + c) * 0.5 + normal * 0.04],
                    normal,
                    if side > 0. {
                        brass()
                    } else {
                        rgb(255, 215, 132)
                    },
                )?;
            }
        }
        self.f.light.append_translated(
            &Mesh::ball(centre + normal * 0.41, 0.23, rgb(255, 192, 87))?,
            Vec3::ZERO,
        )
    }

    fn crown(&mut self) -> EngineResult<()> {
        let hub = UP * (3. * H + 10.2);
        beam(
            &mut self.f.metal,
            hub - UP * 2.7,
            hub + UP * 3.35,
            0.18,
            brass(),
        )?;
        self.f
            .metal
            .append_translated(&Mesh::ball(hub, 0.97, brass())?, Vec3::ZERO)?;
        for (pitch, r) in [(31., 4.7), (-53., 3.52), (82., 2.83)] {
            let mut ring = Mesh::new();
            hoop(&mut ring, r, 0., 0.14, brass())?;
            self.art
                .add(ring, self.place(frame(hub, 0.).with_pitch_deg(pitch)));
        }
        self.f.light.append_translated(
            &Mesh::ball(hub + UP * 3.4, 0.36, rgb(255, 198, 98))?,
            Vec3::ZERO,
        )
    }
}
