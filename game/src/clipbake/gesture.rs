//! A piece of work no clip of the libraries shows (a towel folded, a page
//! turned), made from a standing clip: the hands go where a few keys say, the
//! back and the head bend along, and the arms are worked out as for a carried
//! weapon ([`super::carry`]). `made` in `data/townsfolk.json`.

use super::carry::{push, turn_about, turn_of, Arm, TWISTS};
use super::pose_from;
use crate::clips::Hold;
use engine::anim::{sample_joint_matrices, AnimatedModel, AnimationClip, QuatTrack, Skeleton};
use engine::glam::{Mat4, Quat, Vec3};
use engine::shared::Shared;
use serde::Deserialize;

/// Keys a second.
const FPS: f32 = 30.0;
/// The joints a bend of the back is shared out over, and those of a nod.
const BACK: [&str; 5] = ["spine_01", "spine_02", "spine_03", "spine_04", "spine_05"];
const NECK: [&str; 3] = ["neck_01", "neck_02", "head"];

/// One round of a gesture. All places are metres in the body's own frame: to
/// its left, up from the floor, ahead. Every key begins with its second.
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Made {
    /// The clip whose legs and breath it keeps.
    pub body: String,
    /// How long a round takes.
    pub seconds: f32,
    /// `[second, left, up, ahead, thumb left, thumb up, thumb ahead]`: where
    /// the middle of the fist is and which way its thumb's side points.
    #[serde(default)]
    pub right: Vec<Vec<f32>>,
    #[serde(default)]
    pub left: Vec<Vec<f32>>,
    /// `[second, forward, to its left]` in degrees: the back.
    #[serde(default)]
    pub back: Vec<Vec<f32>>,
    /// `[second, down, to its left]` in degrees: the head, on top of the back.
    #[serde(default)]
    pub head: Vec<Vec<f32>>,
    /// Where the elbows hang: outwards, up, ahead.
    #[serde(default = "elbow")]
    pub elbow: [f32; 3],
    /// The clips whose right and left hand close round something.
    #[serde(default)]
    pub right_fist: Option<String>,
    #[serde(default)]
    pub left_fist: Option<String>,
}

fn elbow() -> [f32; 3] {
    [0.5, -0.7, -0.5]
}

impl Made {
    pub fn check(&self) -> Result<(), String> {
        if !(self.seconds > 0.5 && self.seconds < 60.0) {
            return Err(format!("a round of {} s", self.seconds));
        }
        for (what, keys, numbers) in [("right", &self.right, 7), ("left", &self.left, 7), ("back", &self.back, 3), ("head", &self.head, 3)] {
            check_keys(keys, numbers, self.seconds).map_err(|e| format!("{what}: {e}"))?;
        }
        Ok(())
    }

    /// How long the made clip is: whole rounds, about as many as fit its body's.
    fn long(&self, clip_s: f32) -> f32 {
        self.seconds * (clip_s / self.seconds).round().max(1.0)
    }

    /// The library clips it is made from.
    pub fn parts(&self) -> impl Iterator<Item = &String> {
        [Some(&self.body), self.right_fist.as_ref(), self.left_fist.as_ref()].into_iter().flatten()
    }
}

/// Keys of `numbers` numbers, each beginning with a second of its own within the round.
pub fn check_keys(keys: &[Vec<f32>], numbers: usize, seconds: f32) -> Result<(), String> {
    if let Some(k) = keys.iter().find(|k| k.len() != numbers) {
        return Err(format!("{k:?} has not {numbers} numbers"));
    }
    if !keys.windows(2).all(|w| w[0][0] < w[1][0]) {
        return Err("the keys are not in order".into());
    }
    match keys {
        [] => Ok(()),
        [first, ..] if first[0] < 0.0 || keys[keys.len() - 1][0] >= seconds => Err(format!("a key outside the {seconds} s of a round")),
        _ => Ok(()),
    }
}

/// Number `n` of `keys` at second `t` of a round of `seconds`, which closes. It
/// runs smoothly through the keys and rests where two are alike.
pub fn keyed(keys: &[Vec<f32>], n: usize, t: f32, seconds: f32) -> f32 {
    let count = keys.len() as i32;
    if count < 2 {
        return keys.first().map_or(0.0, |k| k[n]);
    }
    let t = t.rem_euclid(seconds);
    let key = |i: i32| {
        let k = &keys[i.rem_euclid(count) as usize];
        (k[0] + seconds * i.div_euclid(count) as f32, k[n])
    };
    let next = keys.partition_point(|k| k[0] <= t) as i32;
    let slope = |i: i32| {
        let ((a, x), (b, y)) = (key(i), key(i + 1));
        (y - x) / (b - a)
    };
    // (No way past a key: where it turns round or rests it stands still.)
    let pace = |i: i32| {
        let (before, after) = (slope(i - 1), slope(i));
        if before * after <= 0.0 { 0.0 } else { 2.0 * before * after / (before + after) }
    };
    let ((a, x), (b, y)) = (key(next - 1), key(next));
    let (span, u) = (b - a, (t - a) / (b - a));
    let (v, w) = (1.0 - u, engine::ease::ease(u));
    x + (y - x) * w + span * u * v * (v * pace(next - 1) - u * pace(next))
}

fn dir(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z).normalize_or(Vec3::X)
}

/// Turns `joints` and all that hangs on them, `q` in all.
fn bend(sk: &Skeleton, pose: &mut [Mat4], joints: &[usize], q: Quat) {
    let share = Quat::IDENTITY.slerp(q, 1.0 / joints.len().max(1) as f32);
    for &j in joints {
        let at = pose[j].w_axis.truncate();
        let turn = Mat4::from_translation(at) * Mat4::from_quat(share) * Mat4::from_translation(-at);
        for (i, m) in pose.iter_mut().enumerate() {
            if std::iter::successors(Some(i), |p| sk.parents[*p]).any(|p| p == j) {
                *m = turn * *m;
            }
        }
    }
}

/// Puts the clip `name` together on `model`, which has the parts of `made`.
pub fn gesture(model: &mut AnimatedModel, name: &str, made: &Made) -> Result<(), String> {
    let lacks = |what: &str| format!("{name}: the body has no {what}");
    let sk = &model.skeleton;
    let find = |clip: &str| model.clips.iter().position(|c| c.name == clip).ok_or_else(|| format!("{name}: no clip {clip}"));
    let index = find(&made.body)?;
    let mut clip = AnimationClip { name: name.into(), ..model.clips[index].clone() };
    // (The body's own clip runs a little slower or faster to fit.)
    let paced = made.long(clip.duration) / clip.duration;
    clip.duration *= paced;
    let joints = |names: &[&str]| -> Vec<usize> { names.iter().filter_map(|n| sk.joint_index(n)).collect() };
    let (back, neck) = (joints(&BACK), joints(&NECK));
    if back.is_empty() || neck.is_empty() {
        return Err(lacks("back"));
    }
    let hold = Hold::default();
    let arms = [("r", &made.right), ("l", &made.left)]
        .into_iter()
        .filter(|(_, keys)| !keys.is_empty())
        .map(|(side, keys)| Some((Arm::of(model, side, &hold)?, side, keys)))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| lacks("arm"))?;
    // The turns to be written, joint by joint.
    let mut tracks: Vec<(usize, Vec<Quat>)> = (back.iter().chain(&neck)).map(|j| (*j, vec![])).collect();
    let steps = ((clip.duration * FPS).round() as usize).max(1);
    let times: Vec<f32> = (0..=steps).map(|i| clip.duration * i as f32 / steps as f32).collect();
    let mut limbs: Vec<Vec<(usize, Vec<Quat>)>> = arms.iter().map(|_| vec![]).collect();
    for t in &times {
        let skin = sample_joint_matrices(model, index, *t / paced);
        let mut pose: Vec<Mat4> = skin.iter().zip(&sk.inverse_bind).map(|(m, b)| *m * b.inverse()).collect();
        let of = |keys: &[Vec<f32>], n: usize| keyed(keys, n, *t, made.seconds);
        for (keys, joints) in [(&made.back, &back), (&made.head, &neck)] {
            let turn = Quat::from_rotation_y(of(keys, 2).to_radians()) * Quat::from_rotation_x(of(keys, 1).to_radians());
            bend(sk, &mut pose, joints, turn);
        }
        for (j, keys) in &mut tracks {
            let parent = sk.parents[*j].map_or(Quat::IDENTITY, |p| turn_of(pose[p]));
            push(keys, parent.inverse() * turn_of(pose[*j]));
        }
        for ((arm, side, keys), limb) in arms.iter().zip(&mut limbs) {
            let grip = Vec3::new(of(keys, 1), of(keys, 2), of(keys, 3));
            let thumb = dir(of(keys, 4), of(keys, 5), of(keys, 6));
            let elbow = Vec3::new(made.elbow[0] * arm.out, made.elbow[1], made.elbow[2]);
            let turned = turns(model, arm, side, &pose, arm.reach(pose[arm.joints[1]].w_axis.truncate(), grip, thumb, elbow));
            if limb.is_empty() {
                limb.extend(turned.iter().map(|(j, _)| (*j, vec![])));
            }
            for ((_, keys), (_, q)) in limb.iter_mut().zip(turned) {
                push(keys, q);
            }
        }
    }
    let times: Shared<f32> = times.into();
    let mut channels = clip.channels.to_vec();
    let slowed = |times: &mut Shared<f32>| *times = times.iter().map(|t| t * paced).collect::<Vec<_>>().into();
    for c in &mut channels {
        c.rotation.iter_mut().for_each(|t| slowed(&mut t.times));
        [&mut c.translation, &mut c.scale].into_iter().flatten().for_each(|t| slowed(&mut t.times));
    }
    for (j, values) in tracks.into_iter().chain(limbs.into_iter().flatten()) {
        channels[j].rotation = Some(QuatTrack { times: times.clone(), values: values.into() });
    }
    clip.channels = channels.into();
    for (fist, hand) in [(&made.right_fist, "hand_r"), (&made.left_fist, "hand_l")] {
        if let Some(fist) = fist {
            let fist = model.clips[find(fist)?].clone();
            pose_from(model, &mut clip, &fist, hand, false)?;
        }
    }
    model.clips.push(clip);
    Ok(())
}

/// Each joint of an arm with its turn in its parent, the forearm's twists too.
fn turns(model: &AnimatedModel, arm: &Arm, side: &str, pose: &[Mat4], [upper, fore, hand]: [Quat; 3]) -> Vec<(usize, Quat)> {
    let sk = &model.skeleton;
    let [collar, u, f, h] = arm.joints;
    let local = fore.inverse() * hand;
    let wrist = model.bind_local[h].0.normalize();
    let twist = turn_about(local * model.bind_local[h].1.inverse(), wrist);
    let twists = TWISTS.iter().filter_map(|(n, share)| {
        let j = sk.joint_index(&format!("{n}_{side}"))?;
        Some((j, Quat::from_axis_angle(wrist, twist * share) * model.bind_local[j].1))
    });
    [(u, turn_of(pose[collar]).inverse() * upper), (f, upper.inverse() * fore), (h, local)].into_iter().chain(twists).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_run_smoothly_through_a_round_and_rest_where_two_are_alike() {
        let keys = [vec![0.0, 0.0], vec![1.0, 1.0], vec![2.0, 1.0], vec![3.0, -1.0]];
        let at = |t: f32| keyed(&keys, 1, t, 4.0);
        for k in &keys {
            assert!((at(k[0]) - k[1]).abs() < 1e-5);
        }
        assert!((0..=10).all(|i| (at(1.0 + i as f32 * 0.1) - 1.0).abs() < 1e-5), "it rests between two alike");
        // It closes, and nowhere jerks: neither its way nor its pace jumps.
        let dt = 0.01;
        let ways: Vec<f32> = (0..=400).map(|i| at((i + 1) as f32 * dt) - at(i as f32 * dt)).collect();
        assert!(ways.windows(2).all(|w| (w[1] - w[0]).abs() < 0.0012), "a jerk");
        assert!((at(4.0) - at(0.0)).abs() < 1e-5);
    }
}
