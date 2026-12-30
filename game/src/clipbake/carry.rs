//! How people carry what they hold while nothing is fought: the arm of a
//! clip put where that kind of weapon is carried (`made` in
//! `data/looks/clips.json`, [`Carry`]).
//!
//! No clip of the library carries a staff, and an arm borrowed from a sword
//! guard holds it out in front like something to be shown. So the arm is
//! worked out: the hand goes where the pose says, the elbow hangs, the wrist
//! turns no more than the weapon's direction asks for, and the forearm shares
//! that turn. The rest of the body keeps its clip.

use super::pose_from;
use crate::clips::{Carry, Hold, With};
use crate::held::{hand_local, rest, Marks};
use actors_core::grip::GripMark;
use engine::anim::{sample_joint_matrices, AnimatedModel, AnimationClip, QuatTrack};
use engine::glam::{Mat3, Mat4, Quat, Vec3};
use engine::shared::Shared;

/// The arm (shoulder to wrist, m) the poses are written for: the base `human-m`.
const ARM_M: f32 = 0.548;
/// Keys a second of a carrying arm.
const FPS: f32 = 30.0;
/// An arm is never stretched further than this share of its length.
pub(super) const REACH: f32 = 0.985;
/// The share of the turn between elbow and hand that each twist joint takes.
pub(super) const TWISTS: [(&str, f32); 2] = [("lowerarm_twist_01", 0.67), ("lowerarm_twist_02", 0.33)];

/// How far (m) the foot of a shaft is under the hand that holds it, for
/// `share` of the height of the body's shoulder: it stands on the ground
/// beside a body that carries it upright, whatever the body's size.
pub fn under_hand_m(model: &AnimatedModel, share: f32) -> Option<f32> {
    Some(rest(model, "upperarm_r")?.w_axis.y * share)
}

/// How large a body is built beside the one that carrying and stowing are
/// written for, by the length of its arm.
pub fn build_of(model: &AnimatedModel) -> Option<f32> {
    let at = |n: &str| Some(rest(model, n)?.w_axis.truncate());
    let elbow = at("lowerarm_r")?;
    Some((at("upperarm_r")?.distance(elbow) + elbow.distance(at("hand_r")?)) / ARM_M)
}

/// One arm of a skeleton, at rest and by its joints.
pub(super) struct Arm {
    /// Collar, upper arm, forearm, hand.
    pub(super) joints: [usize; 4],
    /// The rest pose's turns of upper arm, forearm and hand (model space).
    turns: [Quat; 3],
    pub(super) upper_m: f32,
    pub(super) fore_m: f32,
    /// Outwards along x: -1 for the right arm of a body that faces +z.
    pub(super) out: f32,
    /// Upper arm and elbow axis, forearm and elbow axis, as at rest.
    frames: [Mat3; 2],
    /// The weapon (its handle's middle, +y to the business end) in the hand.
    weapon: Mat4,
}

pub(super) fn turn_of(m: Mat4) -> Quat {
    m.to_scale_rotation_translation().1.normalize()
}

/// A frame of a bone that points along `along` with the elbow's axis `axis`.
fn frame(along: Vec3, axis: Vec3) -> Mat3 {
    let y = along.normalize();
    let x = (axis - y * axis.dot(y)).normalize();
    Mat3::from_cols(x, y, x.cross(y))
}

impl Arm {
    pub(super) fn of(model: &AnimatedModel, side: &str, hold: &Hold) -> Option<Arm> {
        let sk = &model.skeleton;
        let names = ["clavicle", "upperarm", "lowerarm", "hand"].map(|n| format!("{n}_{side}"));
        let joint = |i: usize| sk.joint_index(&names[i]);
        let at = |i: usize| rest(model, &names[i]);
        let [s, e, w] = [at(1)?, at(2)?, at(3)?].map(|m| m.w_axis.truncate());
        let axis = (e - s).cross(w - e);
        // (An arm that rests straight says nothing of its elbow: it opens to the front.)
        let axis = if axis.length() > 0.02 * (e - s).length() * (w - e).length() { axis } else { (e - s).cross(Vec3::Z) };
        let handle = GripMark { point: [0.0; 3], axis: [0.0, 1.0, 0.0], edge: [0.0, 0.0, 1.0], thickness: 0.032 };
        Some(Arm {
            joints: [joint(0)?, joint(1)?, joint(2)?, joint(3)?],
            turns: [turn_of(at(1)?), turn_of(at(2)?), turn_of(at(3)?)],
            upper_m: s.distance(e),
            fore_m: e.distance(w),
            out: s.x.signum(),
            frames: [frame(e - s, axis), frame(w - e, axis)],
            weapon: hand_local(model, side, &Marks::from([("grip".into(), handle)]), hold)?,
        })
    }

    /// The turns (model space) of upper arm, forearm and hand that hold a
    /// weapon at `grip` pointing `along`, from the shoulder at `from`, with
    /// the elbow toward `elbow`.
    pub(super) fn reach(&self, from: Vec3, grip: Vec3, along: Vec3, elbow: Vec3) -> [Quat; 3] {
        let (handle_turn, handle_at) = (turn_of(self.weapon), self.weapon.w_axis.truncate());
        let mut fore = (grip - from).normalize_or(Vec3::NEG_Y);
        let mut out = self.turns;
        // Wrist and elbow hang together: a few rounds bring them to rest.
        for _ in 0..8 {
            let z = (fore - along * fore.dot(along)).normalize_or(along.any_orthonormal_vector());
            let hand = Quat::from_mat3(&Mat3::from_cols(along.cross(z), along, z)) * handle_turn.inverse();
            let wrist = grip - hand * handle_at;
            let (a, b) = (self.upper_m, self.fore_m);
            let to = wrist - from;
            let d = to.length().clamp((a - b).abs() * 1.02 + 0.01, (a + b) * REACH);
            let dir = to.normalize_or(Vec3::NEG_Y);
            let bend = (elbow - dir * elbow.dot(dir)).normalize_or(dir.any_orthonormal_vector());
            let along_dir = (a * a - b * b + d * d) / (2.0 * d);
            let aside = (a * a - along_dir * along_dir).max(0.0).sqrt();
            let upper = dir * along_dir + bend * aside;
            fore = (dir * d - upper).normalize();
            let axis = upper.cross(fore);
            out = [
                Quat::from_mat3(&(frame(upper, axis) * self.frames[0].transpose())) * self.turns[0],
                Quat::from_mat3(&(frame(fore, axis) * self.frames[1].transpose())) * self.turns[1],
                hand,
            ];
        }
        out.map(Quat::normalize)
    }
}

/// Adds `q` to `keys`, on the last one's side of the sphere.
pub(super) fn push(keys: &mut Vec<Quat>, q: Quat) {
    let near = keys.last().is_none_or(|last| last.dot(q) >= 0.0);
    keys.push(if near { q } else { -q });
}

/// How far `q` turns about the unit vector `axis` (radians, -pi to pi).
pub(super) fn turn_about(q: Quat, axis: Vec3) -> f32 {
    let a = 2.0 * q.xyz().dot(axis).atan2(q.w);
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// Puts the arm on `side` of `clip`, made of the clip `body` that `model`
/// has, where `carry` says and closes its hand as `fist` does.
pub(super) fn carry(
    model: &AnimatedModel,
    clip: &mut AnimationClip,
    body: &str,
    side: &str,
    carry: &Carry,
    hold: &Hold,
    fist: &AnimationClip,
) -> Result<(), String> {
    let lacks = |what: &str| format!("the body has no {what} to carry a weapon with");
    let sk = &model.skeleton;
    let arm = Arm::of(model, side, hold).ok_or_else(|| lacks("arm"))?;
    let index = model.clips.iter().position(|c| c.name == body).ok_or_else(|| format!("no clip {body}"))?;
    let steps = ((clip.duration * FPS).round() as usize).max(1);
    let times: Vec<f32> = (0..=steps).map(|i| clip.duration * i as f32 / steps as f32).collect();
    let at: Vec<Vec<Mat4>> = (times.iter())
        .map(|t| {
            let skin = sample_joint_matrices(model, index, *t);
            skin.iter().zip(&sk.inverse_bind).map(|(m, b)| *m * b.inverse()).collect()
        })
        .collect();
    let place = |j: usize| at.iter().map(move |p| p[j].w_axis.truncate());
    let mean = |j: usize| place(j).sum::<Vec3>() / at.len() as f32;
    let [collar, upper, fore, hand] = arm.joints;
    let size = (arm.upper_m + arm.fore_m) / ARM_M;
    let v = |v: [f32; 3]| Vec3::new(v[0] * arm.out, v[1], v[2]);
    let (offset, points, elbow) = (v(carry.hand) * size, v(carry.points).normalize(), v(carry.elbow));
    let own = mean(hand) - mean(upper);
    let ball = sk.joint_index(if side == "r" { "ball_l" } else { "ball_r" }).ok_or_else(|| lacks("foot"))?;
    let step_from = mean(ball);
    let sole = place(ball).map(|p| p.y).fold(f32::MAX, f32::min);
    let shaft = match hold.foot {
        Some(share) => under_hand_m(model, share).ok_or_else(|| lacks("shoulder"))?,
        None if carry.with == With::Shoulder => 0.0,
        None => return Err(format!("{}: its style's hold does not say where the shaft's `foot` is", clip.name)),
    };

    let mut keys: [Vec<Quat>; 3] = Default::default();
    let mut twists: Vec<(usize, f32, Vec<Quat>)> = (TWISTS.iter())
        .filter_map(|(n, share)| Some((sk.joint_index(&format!("{n}_{side}"))?, *share, vec![])))
        .collect();
    let wrist = model.bind_local[hand].0.normalize();
    for pose in &at {
        let joint = |j: usize| pose[j].w_axis.truncate();
        let from = joint(upper);
        // The arm's own swing in the clip, as far as the load lets it.
        let sway = (joint(hand) - from - own) * carry.sway;
        let (grip, along) = match carry.with {
            With::Shoulder => (from + offset + sway, (points + Vec3::Y * sway.z).normalize()),
            With::Ground => {
                let stand = mean(upper) + offset;
                (Vec3::new(stand.x, points.y * shaft, stand.z), points)
            }
            With::Step => {
                // The shaft's foot goes with the other foot: down as it lands,
                // back over the ground as fast, up as it lifts.
                let step = joint(ball) - step_from;
                let hold = mean(upper) + offset;
                let foot = Vec3::new(hold.x - points.x * shaft, (joint(ball).y - sole) * 0.7, hold.z + step.z - points.z * shaft);
                let top = Vec3::new(hold.x, 0.0, hold.z + step.z * carry.sway);
                let lean = Vec3::new(top.x - foot.x, 0.0, top.z - foot.z);
                let rise = (shaft * shaft - lean.length_squared()).max(0.0).sqrt();
                (foot + lean + Vec3::Y * rise, (lean + Vec3::Y * rise).normalize())
            }
        };
        let [u, f, h] = arm.reach(from, grip, along, elbow);
        let local = f.inverse() * h;
        push(&mut keys[0], turn_of(pose[collar]).inverse() * u);
        push(&mut keys[1], u.inverse() * f);
        push(&mut keys[2], local);
        let twist = turn_about(local * model.bind_local[hand].1.inverse(), wrist);
        for (j, share, keys) in &mut twists {
            push(keys, Quat::from_axis_angle(wrist, twist * *share) * model.bind_local[*j].1);
        }
    }
    let times: Shared<f32> = times.into();
    let mut channels = clip.channels.to_vec();
    let arm_keys = [upper, fore, hand].into_iter().zip(keys);
    for (j, values) in arm_keys.chain(twists.into_iter().map(|(j, _, k)| (j, k))) {
        channels[j].rotation = Some(QuatTrack { times: times.clone(), values: values.into() });
    }
    clip.channels = channels.into();
    pose_from(model, clip, fist, &format!("hand_{side}"), false)
}
