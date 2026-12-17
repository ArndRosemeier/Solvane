//! Right lead, four separate landings and a gathered suspension.
//! The existing limb curves supply the joint folds, not the stride clock.
use super::{bake::*, *};
use std::f32::consts::TAU;

pub(super) const SPEED: f32 = 10.;
// About two cycles per second at full speed. Each leg can reach 76 cm
// through the planted part of a stride without stretching the joints.
const STRIDE: f32 = 4.8;
const CONTACT: f32 = 0.76 / STRIDE;
const STEPS: usize = 48;

struct Leg {
    bones: [usize; 5],
    shoulder: Option<usize>,
    front: bool,
    landing: f32,
    start: f32,
}

impl Leg {
    fn new(m: &AnimatedModel, side: &str, front: bool, landing: f32) -> EngineResult<Self> {
        let names = if front {
            ["upperarm", "lowerarm", "hand", "fingers_01", "fingers_02"]
        } else {
            ["upperleg", "lowerleg", "foot", "toes_01", "toes_02"]
        };
        let mut bones = [0; 5];
        for (i, name) in names.iter().enumerate() {
            bones[i] = joint(m, &format!("{name}_{side}"))?;
        }
        let shoulder = front
            .then(|| joint(m, &format!("clavicle_{side}")))
            .transpose()?;
        let start = if (side == "l") == front { 0.10 } else { 0.60 };
        Ok(Self {
            bones,
            front,
            landing,
            shoulder,
            start,
        })
    }

    fn set(&self, m: &AnimatedModel, p: &mut Pose, trot: usize, phase: f32) {
        let u = (phase - self.landing).rem_euclid(1.);
        let air = ((u - CONTACT) / (1. - CONTACT)).max(0.);
        let contact = u.min(CONTACT);
        // Keep the planted hoof moving backwards at exactly ground speed.
        let sample = (self.start + 0.31 * contact / CONTACT + 0.69 * air).fract();
        let limb = Pose::sample(m, trot, sample * m.clips[trot].duration);
        for j in self.shoulder.into_iter().chain(self.bones) {
            p.local[j] = limb.local[j];
            p.update(m, j);
        }
        let [a, b, c, d, hoof] = self.bones;
        let mut toe = limb.point(hoof);
        let reach = if self.front { 0.87 } else { -0.42 };
        let planted = Vec3::new(
            toe.x,
            if self.front { 0.098 } else { 0.103 },
            reach - STRIDE * contact,
        );
        let swing = (air * std::f32::consts::PI).sin();
        toe.y += swing * swing * if self.front { 0.18 } else { 0.105 };
        toe.z += swing * (air - 0.5) * 0.46;
        // Ease the toe off the ground, then reach forward before touchdown.
        let mut target = if u <= CONTACT {
            planted
        } else {
            let end = Vec3::new(toe.x, planted.y, reach);
            let takeoff = planted - Vec3::Z * (STRIDE * (u - CONTACT));
            let land = end + Vec3::Z * (STRIDE * (1. - u));
            takeoff
                .lerp(toe, ease(air, 0., 0.12))
                .lerp(land, ease(air, 0.88, 1.))
        };
        // The hoof rolls over its front edge during push-off. Raise its
        // centre as the toe tips down so the sole clears the ground.
        let lift = u - CONTACT;
        let roll = ease(lift, -0.06, 0.02) * (1. - ease(lift, 0.02, 0.11));
        target.y += roll * if self.front { 0.008 } else { 0.035 };
        let pastern = target + limb.point(d) - limb.point(hoof);
        let mut x = [a, b, c, d].map(|j| p.point(j));
        let base = x[0];
        let lengths = [0, 1, 2].map(|i| x[i].distance(x[i + 1]));
        // A short forward/backward IK solve preserves the lengths of the
        // cannon, forearm and upper arm as the trunk pitches over the leg.
        for _ in 0..12 {
            x[3] = pastern;
            for i in (0..3).rev() {
                x[i] = x[i + 1] + (x[i] - x[i + 1]).normalize() * lengths[i];
            }
            x[0] = base;
            for i in 0..3 {
                x[i + 1] = x[i] + (x[i + 1] - x[i]).normalize() * lengths[i];
            }
        }
        for i in 0..3 {
            p.aim(m, self.bones[i], self.bones[i + 1], x[i + 1] - x[i]);
        }
        p.rotate(
            m,
            d,
            rotation(limb.global[d]) * rotation(p.global[d]).inverse(),
        );
        p.update(m, hoof);
        p.rotate(
            m,
            hoof,
            rotation(limb.global[hoof]) * rotation(p.global[hoof]).inverse(),
        );
    }
}

pub(super) fn add(m: &mut AnimatedModel) -> EngineResult<()> {
    let trot = m
        .clips
        .iter()
        .position(|c| c.name == "ride_trot")
        .ok_or_else(|| bad("Missing trot"))?;
    let legs = [
        Leg::new(m, "l", false, 0.)?,
        Leg::new(m, "r", false, 0.14)?,
        Leg::new(m, "l", true, 0.36)?,
        Leg::new(m, "r", true, 0.5)?,
    ];
    let pelvis = joint(m, "pelvis")?;
    let neck = joint(m, "neck_01")?;
    let tail = joint(m, "tail_01")?;
    let mut frames = vec![];
    for i in 0..STEPS {
        let phase = i as f32 / STEPS as f32;
        let angle = phase * TAU;
        let mut p = Pose::sample(m, trot, phase * m.clips[trot].duration);
        let pitch = 0.097 * (angle - 0.5).sin();
        let mut hip = p.point(pelvis);
        hip.y = 1.51 + 0.078 * (angle + 0.92).cos() + pitch * 0.52;
        p.local[pelvis].0 = p.parent(m, pelvis).inverse().transform_point3(hip);
        p.rotate(m, pelvis, Quat::from_rotation_x(pitch));
        p.refresh(m);
        p.rotate(
            m,
            neck,
            Quat::from_rotation_x(-0.22 - 0.10 * (angle - 0.35).sin()),
        );
        p.rotate(
            m,
            tail,
            Quat::from_rotation_x(0.28 + 0.15 * (angle - 0.8).sin()),
        );
        for leg in &legs {
            leg.set(m, &mut p, trot, phase);
        }
        frames.push(p.local);
    }
    frames.push(frames[0].clone());
    m.clips
        .push(clip("ride_gallop", STRIDE / SPEED, &frames, m));
    Ok(())
}
