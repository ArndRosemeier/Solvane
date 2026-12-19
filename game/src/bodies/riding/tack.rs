//! Tack for the WildMesh horse. Fit in the standing pose, then skin to
//! existing bones. No separate objects or CPU updates during the ride.
use super::{joint, sample_joint_matrices};
use engine::{anim::SkinMesh, glam::Vec4, prelude::*};
use std::f32::consts::TAU;

const LEATHER: Vec4 = Vec4::new(0.115, 0.045, 0.018, 1.);
const BRASS: Vec4 = Vec4::new(0.81, 0.47, 0.12, 1.);
const WOOL: Vec4 = Vec4::new(0.035, 0.14, 0.14, 1.);

pub(super) fn grip(sign: f32) -> Vec3 {
    Vec3::new(sign * 0.14, 2.04, 0.35)
}

struct Tack {
    mesh: SkinMesh,
    back: usize,
    head: usize,
    pose: Vec<Mat4>,
}

impl Tack {
    // All vertices share the same rest frame. The reins interpolate
    // between the bridle on the head and the grip over the saddle.
    fn vertex(&mut self, p: Vec3, n: Vec3, colour: Vec4, head: f32) {
        let local = (self.pose[self.back] * (1. - head) + self.pose[self.head] * head).inverse();
        self.mesh.positions.push(local.transform_point3(p));
        self.mesh
            .normals
            .push(local.transform_vector3(n).normalize());
        self.mesh.colors.push(colour);
        self.mesh.uvs.push([0., 0.]);
        self.mesh
            .joints
            .push([self.back as u16, self.head as u16, 0, 0]);
        self.mesh.weights.push([1. - head, head, 0., 0.]);
    }

    fn quad(&mut self, i: u32, width: u32) {
        self.mesh
            .indices
            .extend([i, i + 1, i + width, i + width, i + 1, i + width + 1]);
    }

    fn cloth(&mut self, leather: bool) {
        let start = self.mesh.positions.len() as u32;
        for i in 0..=14 {
            let z = if leather {
                -0.33 + 0.57 * i as f32 / 14.
            } else {
                -0.49 + 0.79 * i as f32 / 14.
            };
            for j in 0..=28 {
                let a = (j as f32 - 14.) * if leather { 0.078 } else { 0.122 };
                let n = Vec3::new(a.sin(), a.cos(), 0.);
                let mut p = Vec3::new(0.007, 1.33, z) + n * Vec3::new(0.324 - 0.09 * z, 0.372, 0.);
                p.y += z.max(0.) * 0.25 + z.min(0.).powi(2) * 0.14;
                let edge = i == 0 || i == 14 || j == 0 || j == 28;
                let c = if leather {
                    p += n * (0.024 + 0.075 * ((i as f32 - 7.) / 7.).powi(4));
                    LEATHER
                } else if edge {
                    BRASS
                } else {
                    WOOL
                };
                self.vertex(p, n, c, 0.);
                if i < 14 && j < 28 {
                    self.quad(start + i * 29 + j, 29);
                }
            }
        }
    }

    fn strap(&mut self, points: &[(Vec3, f32)], radius: f32, c: Vec4) {
        let start = self.mesh.positions.len() as u32;
        for (i, &(p, w)) in points.iter().enumerate() {
            let along = (points[(i + 1).min(points.len() - 1)].0 - points[i.saturating_sub(1)].0)
                .normalize();
            let x = along.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
            let y = along.cross(x);
            for j in 0..=6 {
                let a = TAU * j as f32 / 6.;
                let n = x * a.cos() + y * a.sin();
                self.vertex(p + n * radius, n, c, w);
                if i + 1 < points.len() && j < 6 {
                    self.quad(start + i as u32 * 7 + j, 7);
                }
            }
        }
    }

    fn bridle(&mut self, sign: f32) {
        let face = |x, y, z| (Vec3::new(-0.027 + sign * x, y, z), 1.);
        let bit = face(0.104, 1.732, 1.25);
        self.strap(
            &[
                face(0., 2.15, 0.98),
                face(0.108, 2.1, 1.02),
                face(0.154, 1.931, 1.085),
                bit,
            ],
            0.016,
            LEATHER,
        );
        self.strap(
            &[
                face(0., 1.847, 1.341),
                face(0.081, 1.825, 1.317),
                bit,
                face(0., 1.675, 1.17),
            ],
            0.015,
            LEATHER,
        );
        self.strap(
            &[face(0.103, 1.75, 1.264), bit, face(0.111, 1.71, 1.243)],
            0.023,
            BRASS,
        );
        self.strap(
            &[
                (grip(sign), 0.),
                (Vec3::new(sign * 0.194, 1.96, 0.53), 0.12),
                (Vec3::new(sign * 0.238, 1.82, 0.75), 0.43),
                (Vec3::new(sign * 0.194, 1.739, 1.02), 0.78),
                bit,
            ],
            0.009,
            LEATHER,
        );
    }
}

pub(super) fn add(m: &mut AnimatedModel) -> EngineResult<()> {
    let k = m.clips.iter().position(|c| c.name == "seat").unwrap();
    let pose = sample_joint_matrices(m, k, 0.);
    let back = joint(m, "spine_03")?;
    let head = joint(m, "head")?;
    let mut t = Tack {
        mesh: SkinMesh {
            positions: vec![].into(),
            normals: vec![].into(),
            colors: vec![].into(),
            uvs: vec![].into(),
            joints: vec![].into(),
            weights: vec![].into(),
            indices: vec![].into(),
            double_sided: true,
            albedo: None,
            maps: Default::default(),
            material: "cob_tack".into(),
            morphs: vec![],
            push: vec![].into(),
        },
        back,
        head,
        pose,
    };
    t.cloth(false);
    t.cloth(true);
    t.bridle(-1.);
    t.bridle(1.);
    m.meshes.push(t.mesh);
    Ok(())
}
