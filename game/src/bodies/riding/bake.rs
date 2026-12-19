//! Build ordinary local-space tracks on the body worker. No IK in the frame loop.
use super::*;
use engine::anim::write_joint_matrices;
use engine::shared::Shared;
pub(super) type Local = (Vec3, Quat, Vec3);

pub(super) struct Pose {
    pub local: Vec<Local>,
    pub global: Vec<Mat4>,
}

impl Pose {
    pub fn sample(m: &AnimatedModel, clip: usize, t: f32) -> Self {
        let (mut local, mut global) = (Vec::new(), Vec::new());
        write_joint_matrices(m, clip, t, &mut local, &mut global, &mut Vec::new());
        Self { local, global }
    }

    pub fn point(&self, j: usize) -> Vec3 {
        self.global[j].w_axis.truncate()
    }

    pub fn parent(&self, m: &AnimatedModel, j: usize) -> Mat4 {
        m.skeleton.parents[j].map_or(m.skeleton.root_transforms[j], |p| self.global[p])
    }

    pub fn update(&mut self, m: &AnimatedModel, j: usize) {
        let (t, q, s) = self.local[j];
        self.global[j] = self.parent(m, j) * Mat4::from_scale_rotation_translation(s, q, t);
    }

    pub fn refresh(&mut self, m: &AnimatedModel) {
        for j in 0..self.local.len() {
            self.update(m, j);
        }
    }

    pub fn rotate(&mut self, m: &AnimatedModel, j: usize, world: Quat) {
        let parent = rotation(self.parent(m, j));
        self.local[j].1 = (parent.inverse() * world * parent * self.local[j].1).normalize();
        self.update(m, j);
    }

    pub fn aim(&mut self, m: &AnimatedModel, j: usize, end: usize, dir: Vec3) {
        self.update(m, end);
        let q = Quat::from_rotation_arc(
            (self.point(end) - self.point(j)).normalize(),
            dir.normalize(),
        );
        self.rotate(m, j, q);
        self.update(m, end);
    }
}

pub(super) fn rotation(p: Mat4) -> Quat {
    p.to_scale_rotation_translation().1.normalize()
}

pub(super) fn clip(
    name: &str,
    duration: f32,
    frames: &[Vec<Local>],
    m: &AnimatedModel,
) -> AnimationClip {
    let times: Shared<f32> = (0..frames.len())
        .map(|i| duration * i as f32 / (frames.len() - 1) as f32)
        .collect();
    let channels = m
        .bind_local
        .iter()
        .enumerate()
        .map(|(i, &(t, q, s))| JointChannels {
            translation: frames
                .iter()
                .any(|f| f[i].0.distance_squared(t) > 1e-12)
                .then(|| Vec3Track {
                    times: times.clone(),
                    values: frames.iter().map(|f| f[i].0).collect(),
                }),
            rotation: frames
                .iter()
                .any(|f| f[i].1.dot(q).abs() < 0.9999999)
                .then(|| QuatTrack {
                    times: times.clone(),
                    values: frames.iter().map(|f| f[i].1).collect(),
                }),
            scale: frames
                .iter()
                .any(|f| f[i].2.distance_squared(s) > 1e-12)
                .then(|| Vec3Track {
                    times: times.clone(),
                    values: frames.iter().map(|f| f[i].2).collect(),
                }),
        })
        .collect();
    AnimationClip {
        name: name.into(),
        duration,
        channels,
    }
}

pub(super) fn ease(x: f32, a: f32, b: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
