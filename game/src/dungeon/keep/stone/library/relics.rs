use super::*;
use crate::{
    dungeon::add_turned_box,
    title::{lathe, torus, Facing},
};

impl Dress {
    pub(super) fn broken_glass(&mut self, w: Lancet) -> EngineResult<()> {
        for s in [-1., 1.] {
            for i in 0..16 {
                let v =
                    w.sill + w.across * (w.span * s * 0.49) + Vec3::Y * (w.spring * i as f32 / 16.);
                let tip =
                    v + Vec3::Y * 0.14 - w.across * (s * (0.23 + 0.19 * ((i * 7) % 5) as f32));
                let b = v + Vec3::Y * (w.spring / 16.);
                let tint = match i % 3 {
                    0 => rgb(169, 42, 76),
                    1 => rgb(63, 105, 182),
                    _ => rgb(110, 69, 144),
                };
                for pts in [[v, b, tip], [b, v, tip]] {
                    let mut ids = Vec::new();
                    for p in pts {
                        let id = self.metal.add_point(p)?;
                        self.metal.set_point_color(id, tint)?;
                        ids.push(id);
                    }
                    self.metal.add_face(&ids)?;
                }
                beam(&mut self.metal, b, tip, 0.023, iron())?;
            }
        }
        Ok(())
    }

    pub(super) fn stacks(&mut self, p: Vec3, index: i32) -> EngineResult<()> {
        for x in [-0.97, 0.97] {
            self.wood
                .add_box(p + Vec3::new(x, 1.96, -0.41), [0.11, 3.92, 0.33], oak())?;
        }
        for row in 0..=7 {
            let at = p + Vec3::new(0., 0.09 + 0.54 * row as f32, -0.44);
            self.wood.add_box(at, [2., 0.085, 0.41], oak())?;
            if row == 7 {
                break;
            }
            for k in 0..11 {
                let n = index * 17 + row * 7 + k * 11;
                if n % 13 < 2 {
                    continue;
                }
                let h = 0.25 + 0.029 * (n % 7) as f32;
                let b = at + Vec3::new((k - 5) as f32 * 0.16, 0.04, -0.02 * (n % 3) as f32);
                let hide = match n % 5 {
                    0 => rgb(112, 38, 33),
                    1 => rgb(38, 63, 64),
                    2 => rgb(174, 123, 76),
                    3 => rgb(65, 46, 53),
                    _ => rgb(96, 65, 41),
                };
                self.wood
                    .add_box(b + Vec3::Y * h * 0.5, [0.15, h, 0.31], hide)?;
                self.metal.add_box(
                    b + Vec3::new(0., h * 0.73, -0.157),
                    [0.11, 0.033, 0.015],
                    brass(),
                )?;
            }
        }
        for h in [0.26, 0.49, 0.37] {
            self.candle(p + Vec3::new(h * 1.9 - 0.8, 3.92, -0.47), h)?;
        }
        Ok(())
    }

    pub(super) fn relics(&mut self) -> EngineResult<()> {
        let bronze = rgb(132, 103, 63);
        let cold = rgb(83, 190, 228);
        let all = |_: f32, _: f32| true;
        for (profile, face, tint) in [
            (
                &[
                    (2.42, 0.),
                    (2.42, 0.16),
                    (2.14, 0.39),
                    (1.89, 0.84),
                    (1.55, 2.4),
                    (1.53, 3.32),
                    (1.38, 3.61),
                    (0.14, 3.89),
                ][..],
                Facing::Out,
                bronze,
            ),
            (
                &[
                    (2.12, 0.),
                    (1.71, 0.7),
                    (1.28, 2.22),
                    (1.19, 3.15),
                    (0.11, 3.52),
                ][..],
                Facing::In,
                rgb(64, 46, 31),
            ),
            (&[(2.12, 0.), (2.42, 0.)][..], Facing::Down, brass()),
        ] {
            self.metal
                .append_translated(&lathe(profile, 48, tint, face, &all)?, MOUTH)?;
        }
        for (h, r) in [(0.16, 2.42), (0.76, 1.94), (2.62, 1.54), (3.24, 1.55)] {
            self.metal
                .append_translated(&torus(r, 0.067, 48, 7, brass())?, MOUTH + Vec3::Y * h)?;
        }
        self.pulse
            .append_translated(&torus(2.25, 0.042, 48, 6, cold)?, MOUTH)?;
        beam(
            &mut self.metal,
            MOUTH - Vec3::Y * 0.81,
            MOUTH + Vec3::Y * 4.3,
            0.24,
            iron(),
        )?;
        self.metal.append_translated(
            &Mesh::ball(Vec3::ZERO, 0.47, bronze)?,
            MOUTH - Vec3::Y * 0.31,
        )?;
        let axle = MOUTH + Vec3::Y * 4.26;
        self.wood.add_box(axle, [8., 0.86, 0.82], oak())?;
        for s in [-1., 1.] {
            let end = axle + Vec3::X * (s * 3.48);
            self.metal.add_box(end, [0.48, 1., 1.], iron())?;
            for z in [50., 59.] {
                let anchor = Vec3::new(4. * s, 17., z);
                beam(&mut self.metal, end, anchor, 0.11, iron())?;
                for i in 1..16 {
                    let link = end.lerp(anchor, i as f32 / 16.);
                    self.metal.add_box(link, [0.19, 0.21, 0.18], bronze)?;
                }
            }
        }
        for i in 0..18 {
            let t = TAU * i as f32 / 18.;
            let dir = Vec3::new(t.cos(), 0., t.sin());
            let jewel = MOUTH + dir * 1.55 + Vec3::Y * 2.94;
            for k in [-1., 1.] {
                let wing = jewel + dir.cross(Vec3::Y) * k * 0.14;
                for l in [-1., 1.] {
                    beam(
                        &mut self.pulse,
                        wing,
                        jewel + Vec3::Y * l * 0.21,
                        0.034,
                        cold,
                    )?;
                }
            }
            // Loose quires spiral out of the recess toward the clapper.
            let p = Vec3::new(0., 2.8 + 0.28 * i as f32, 51.8) + dir * 2.3;
            let tangent = dir.cross(Vec3::Y);
            for s in [-1., 1.] {
                let a = 0.53 * s + 0.3 * t.sin();
                let page = tangent * a.cos() + Vec3::Y * a.sin();
                let up = Vec3::Y * a.cos() - tangent * a.sin();
                let mid = p + page * (0.18 * s);
                for (lift, extent, color) in [
                    (0., Vec3::new(0.18, 0.023, 0.25), rgb(119, 52, 36)),
                    (0.051, Vec3::new(0.17, 0.032, 0.229), rgb(228, 202, 145)),
                ] {
                    add_turned_box(
                        &mut self.wood,
                        mid + up * lift,
                        [page, up, -dir],
                        extent,
                        color,
                    )?;
                }
                beam(
                    &mut self.pulse,
                    mid - dir * 0.25 + up * 0.086,
                    mid + dir * 0.25 + up * 0.086,
                    0.018,
                    cold,
                )?;
            }
        }
        for i in 0..94 {
            let t = i as f32 * 2.4;
            let (s, c) = t.sin_cos();
            let top = i % 3 == 0;
            let p = if top {
                Vec3::new(8.9 * c, TOP, 59. + s * 3.6)
            } else {
                Vec3::new(5.3 * c, AISLE, 48. + s * 5.7)
            };
            add_turned_box(
                &mut self.wood,
                p + Vec3::Y * (0.003 + 0.004 * (i % 4) as f32),
                [Vec3::new(c, 0., s), Vec3::Y, Vec3::new(-s, 0., c)],
                Vec3::new(0.12, 0.004, 0.17),
                rgb(167, 142, 99),
            )?;
        }
        Ok(())
    }
}
