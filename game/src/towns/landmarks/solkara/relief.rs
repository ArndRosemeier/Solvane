//! The Gold House dragon in overlapping, bevelled courses of basalt.
//! Coordinates in the carving run from -1 to 1 in the plane of the wall.
use super::*;

struct Face {
    o: Vec3,
    n: Vec3,
    u: Vec3,
    r: f32,
}

impl Face {
    fn at(&self, x: f32, y: f32, relief: f32) -> Vec3 {
        self.o + (self.u * x + Vec3::Y * y + self.n * relief) * self.r
    }

    // One convex plate. Keep a dark vertical cut behind the lighter
    // sloping bevel so the profile is legible even when the sun moves.
    fn plate(
        &self,
        mesh: &mut Mesh,
        outline: &[[f32; 2]],
        height: f32,
        dye: Color,
    ) -> EngineResult<()> {
        let points: Vec<_> = outline
            .iter()
            .map(|&[x, y]| self.at(x, y, height))
            .collect();
        let c = points.iter().copied().sum::<Vec3>() / points.len() as f32;
        let edge = |p: Vec3| p - self.n * self.r * 0.036;
        let back = |p: Vec3| p - self.n * self.r * (height + 0.012);
        let lip = |p: Vec3| p.lerp(c, 0.16);
        let mut ids = Vec::new();
        for (i, &a) in points.iter().enumerate() {
            let b = points[(i + 1) % points.len()];
            let mut out = (b - a).cross(self.n).normalize();
            if out.dot(a - c) < 0. {
                out = -out;
            }
            quad(
                mesh,
                &Mat4::IDENTITY,
                [back(a), back(b), edge(b), edge(a)],
                out,
                rgb(55, 48, 46),
            )?;
            quad(
                mesh,
                &Mat4::IDENTITY,
                [edge(a), edge(b), lip(b), lip(a)],
                out + self.n,
                dye,
            )?;
            let id = mesh.add_point(lip(a))?;
            mesh.set_point_normal(id, self.n)?;
            mesh.set_point_color(id, dye)?;
            ids.push(id);
        }
        if (points[1] - points[0]).cross(c - points[0]).dot(self.n) < 0. {
            ids.reverse();
        }
        for i in 1..ids.len() - 1 {
            mesh.add_triangle(ids[0], ids[i], ids[i + 1])?;
        }
        Ok(())
    }

    fn sun(&self, m: &mut Mesh) -> EngineResult<()> {
        for i in 0..48 {
            let a = TAU * i as f32 / 48.;
            let b = a + TAU / 48.;
            let arc = |a: f32, radius: f32| self.at(a.cos() * radius, a.sin() * radius, 0.057);
            beam(m, arc(a, 0.87), arc(b, 0.87), 0.051 * self.r, gold())?;
            beam(
                m,
                arc(a, 0.82),
                arc(b, 0.82),
                0.012 * self.r,
                rgb(173, 100, 54),
            )?;
            if i % 2 == 0 {
                let ray = |a: f32, r: f32| [a.cos() * r, a.sin() * r];
                let r = if i % 4 == 0 { 1.16 } else { 1.015 };
                self.plate(
                    m,
                    &[ray(a - 0.059, 0.89), ray(a, r), ray(a + 0.059, 0.89)],
                    0.069,
                    gold(),
                )?;
            }
        }
        Ok(())
    }
}

pub(super) fn dragon(s: &mut Site<'_>, o: Vec3, n: Vec3, r: f32) -> EngineResult<()> {
    let f = Face {
        o,
        n,
        u: Vec3::Y.cross(n),
        r,
    };
    // Offset stone courses beneath the carving. At the ends, the broken
    // joints terminate in the shadow of the two corner buttresses.
    for j in -5..=5 {
        for i in -3..=3 {
            let offset = 0.07 * (j % 2) as f32;
            let c = f.at(i as f32 * 0.299 + offset, j as f32 * 0.213, 0.);
            let size = f.u.abs() * 0.296 + Vec3::Y * 0.21 + n.abs() * 0.044;
            let t = ((i * 3 + j * 2 + 20) % 8) as f32 / 8.;
            let dye = rgb(87, 81, 87).lerp(rgb(148, 129, 111), t);
            block(&mut s.basalt, c - Vec3::Y * 0.105 * r, size * r, dye)?;
        }
    }
    f.sun(&mut s.bronze)?;
    let slate = rgb(135, 125, 124);
    let ash = rgb(175, 159, 134);
    let dark = rgb(89, 80, 83);
    // Swept horns, nape, descending throat, jaw and hooked upper beak.
    let mut carve =
        |outline: &[[f32; 2]], height, dye| f.plate(&mut s.basalt, outline, height, dye);
    carve(
        &[[-0.82, 0.87], [-0.31, 0.54], [0.09, 0.22], [-0.29, 0.29]],
        0.133,
        ash,
    )?;
    carve(
        &[[-0.9, 0.47], [-0.56, 0.44], [-0.24, 0.29], [-0.48, 0.12]],
        0.117,
        slate,
    )?;
    carve(
        &[[-0.76, 0.09], [-0.35, 0.22], [-0.22, 0.04], [-0.69, -0.15]],
        0.122,
        slate,
    )?;
    carve(
        &[
            [-0.67, -0.22],
            [-0.3, 0.05],
            [0.04, -0.14],
            [-0.27, -0.38],
            [-0.72, -0.44],
        ],
        0.115,
        slate,
    )?;
    carve(
        &[
            [-0.46, -0.26],
            [-0.08, -0.13],
            [0.14, -0.74],
            [-0.19, -0.78],
        ],
        0.127,
        dark,
    )?;
    for k in 0..4 {
        let y = -0.69 + k as f32 * 0.135;
        let x = -0.07 - k as f32 * 0.058;
        carve(
            &[
                [x - 0.13, y],
                [x + 0.055, y - 0.029],
                [x + 0.18, y + 0.058],
                [x, y + 0.124],
            ],
            0.143,
            slate,
        )?;
    }
    carve(
        &[[-0.33, -0.08], [-0.07, -0.04], [0.37, -0.33], [0.06, -0.32]],
        0.162,
        ash,
    )?;
    carve(
        &[[0.07, -0.32], [0.42, -0.29], [0.45, -0.2], [0.18, -0.22]],
        0.157,
        slate,
    )?;
    carve(
        &[
            [-0.55, 0.29],
            [-0.21, 0.45],
            [0.32, 0.18],
            [0.13, -0.01],
            [-0.29, 0.01],
        ],
        0.148,
        slate,
    )?;
    carve(
        &[
            [0.03, 0.16],
            [0.44, 0.15],
            [0.69, -0.02],
            [0.57, -0.11],
            [0., 0.02],
        ],
        0.176,
        ash,
    )?;
    carve(
        &[[0.47, 0.05], [0.66, 0.06], [0.77, -0.05], [0.67, -0.26]],
        0.196,
        slate,
    )?;
    for i in 0..4 {
        let x = 0.13 + i as f32 * 0.104;
        carve(
            &[
                [x, 0.],
                [x + 0.075, 0.],
                [x + 0.087, -0.117 - i as f32 * 0.019],
            ],
            0.131,
            ash,
        )?;
    }
    carve(
        &[[-0.43, 0.52], [-0.08, 0.42], [0.28, 0.19], [-0.03, 0.25]],
        0.215,
        ash,
    )?;
    carve(
        &[
            [-0.52, -0.04],
            [-0.29, 0.17],
            [-0.01, 0.06],
            [-0.25, -0.082],
        ],
        0.182,
        ash,
    )?;
    carve(
        &[[0.56, 0.008], [0.65, 0.032], [0.69, -0.027], [0.63, -0.049]],
        0.207,
        dark,
    )?;
    let eye = f.at(-0.02, 0.181, 0.165);
    drum(&mut s.bronze, eye, n, r * 0.067, r * 0.062, gold())?;
    drum(
        &mut s.lit,
        eye + n * r * 0.034,
        n,
        r * 0.043,
        r * 0.017,
        rgb(255, 137, 27),
    )?;
    beam(
        &mut s.bronze,
        eye + n * r * 0.047 - Vec3::Y * r * 0.034,
        eye + n * r * 0.047 + Vec3::Y * r * 0.034,
        r * 0.016,
        dark,
    )?;
    Ok(())
}
