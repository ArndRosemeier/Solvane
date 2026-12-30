//! Clips from an Actors clip library (the private Mixamo library) baked onto
//! an Engine [`AnimatedModel`]: the MetaHuman's skeleton is fitted the way
//! Actors' `MetaHuman.buildFitted` does it (TypeScript, packages/three
//! metahuman.ts), the clip is retargeted by `actors_core::Retargeter`, and
//! each frame's change since the bind pose is put on the model's own joints.
//!
//! One function, [`add_library_clips`], so it can move into Actors'
//! `actors-engine` once Solvane and Actors pin the same Engine (agreed with
//! the animation thread; the weapon grips will sit next to it).

mod carry;
pub mod gesture;
mod top_out;

pub use carry::{build_of, under_hand_m};

use crate::clips::ClipBook;
pub use top_out::top_out;
use actors_core::math::{quat_from_to, quat_mul};
use actors_core::{ClipLibraryClips, FittedSkeleton, InPlace, RetargetOptions, Retargeter};
use engine::anim::{AnimatedModel, AnimationClip, JointChannels, QuatTrack, Vec3Track};
use engine::physics::Swim;
use engine::prelude::{Character, Mat4, Quat, Vec3};
use engine::shared::Shared;
use std::sync::Arc;

/// The bone a bone points at (the retargeter lines limbs up by it).
fn tail_child(name: &str) -> Option<String> {
    let fixed = match name {
        "pelvis" => "spine_01",
        "spine_01" => "spine_02",
        "spine_02" => "spine_03",
        "spine_03" => "spine_04",
        "spine_04" => "spine_05",
        "spine_05" => "neck_01",
        "neck_01" => "neck_02",
        "neck_02" => "head",
        _ => "",
    };
    if !fixed.is_empty() {
        return Some(fixed.into());
    }
    let (stem, side) = name.rsplit_once('_')?;
    let to = match stem {
        "clavicle" => "upperarm".to_string(),
        "upperarm" => "lowerarm".into(),
        "lowerarm" => "hand".into(),
        // The middle finger's metacarpal where the rig has one (the Actors
        // export), else the finger's root (lorenzo.glb); see `fit`.
        "hand" => "middle_metacarpal".into(),
        "thigh" => "calf".into(),
        "calf" => "foot".into(),
        "foot" => "ball".into(),
        s => {
            let (finger, seg) = s.rsplit_once('_')?;
            let next = match seg {
                "01" => "02",
                "02" => "03",
                _ => return None,
            };
            format!("{finger}_{next}")
        }
    };
    Some(format!("{to}_{side}"))
}

/// Toes keep their bind pose (toe tracks splay them); fingers follow the
/// clips (Mixamo's hands are real hands: fists and grips).
fn own_pose(name: &str) -> bool {
    name.starts_with("ball_") || name.contains("toe_")
}

fn from_f64(q: [f64; 4]) -> Quat {
    Quat::from_xyzw(q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32).normalize()
}

/// The model's skeleton as Actors sees it, plus what is needed to come back.
struct Fit {
    fitted: FittedSkeleton,
    /// Fitted index -> model joint.
    joints: Vec<usize>,
    /// Bind rotation of each fitted bone in Actors' convention (+Y along the bone).
    bind_world: Vec<[f64; 4]>,
    /// Each model joint's bind rotation in model space.
    rest_model: Vec<Quat>,
}

fn fit(model: &AnimatedModel) -> Fit {
    let sk = &model.skeleton;
    let n = sk.joint_names.len();
    let mut global = vec![Mat4::IDENTITY; n];
    for i in 0..n {
        let (t, r, s) = model.bind_local[i];
        let local = Mat4::from_scale_rotation_translation(s, r, t);
        global[i] = match sk.parents[i] {
            Some(p) => global[p] * local,
            None => sk.root_transforms.get(i).copied().unwrap_or(Mat4::IDENTITY) * local,
        };
    }
    let joints: Vec<usize> = (0..n)
        .filter(|i| !sk.joint_names[*i].starts_with("FACIAL_"))
        .collect();
    let index = |j: usize| joints.iter().position(|x| *x == j);
    let heads: Vec<[f64; 3]> = joints
        .iter()
        .map(|j| {
            let p = global[*j].w_axis;
            [p.x as f64, p.y as f64, p.z as f64]
        })
        .collect();
    let rest_model: Vec<Quat> = global
        .iter()
        .map(|m| m.to_scale_rotation_translation().1)
        .collect();
    let tails: Vec<[f64; 3]> = joints
        .iter()
        .enumerate()
        .map(|(k, j)| {
            let name = &sk.joint_names[*j];
            let kids: Vec<usize> = (0..n)
                .filter(|c| sk.parents[*c] == Some(*j) && index(*c).is_some())
                .collect();
            let named = |w: &str| kids.iter().find(|c| sk.joint_names[**c] == w).copied();
            let want = tail_child(name).and_then(|w| {
                named(&w).or_else(|| named(&w.replace("middle_metacarpal", "middle_01")))
            });
            let child = want.or_else(|| kids.first().copied());
            if let Some(c) = child {
                return heads[index(c).expect("filtered")];
            }
            // A leaf: on along the bone from its parent.
            let h = heads[k];
            let ph = sk.parents[*j]
                .and_then(index)
                .map_or([h[0], h[1] - 0.05, h[2]], |p| heads[p]);
            let d = [h[0] - ph[0], h[1] - ph[1], h[2] - ph[2]];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-9);
            [
                h[0] + d[0] / l * 0.05,
                h[1] + d[1] / l * 0.05,
                h[2] + d[2] / l * 0.05,
            ]
        })
        .collect();
    let bind_world: Vec<[f64; 4]> = (0..joints.len())
        .map(|k| {
            let d = [
                tails[k][0] - heads[k][0],
                tails[k][1] - heads[k][1],
                tails[k][2] - heads[k][2],
            ];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if l > 1e-6 {
                quat_from_to([0.0, 1.0, 0.0], [d[0] / l, d[1] / l, d[2] / l])
            } else {
                [0.0, 0.0, 0.0, 1.0]
            }
        })
        .collect();
    let parents: Vec<i32> = joints
        .iter()
        .map(|j| sk.parents[*j].and_then(index).map_or(-1, |p| p as i32))
        .collect();
    let conj = |q: [f64; 4]| [-q[0], -q[1], -q[2], q[3]];
    let local_rotations: Vec<[f64; 4]> = (0..joints.len())
        .map(|k| {
            if parents[k] < 0 {
                bind_world[k]
            } else {
                quat_mul(conj(bind_world[parents[k] as usize]), bind_world[k])
            }
        })
        .collect();
    let local_positions: Vec<[f64; 3]> = (0..joints.len())
        .map(|k| {
            let p = parents[k];
            if p < 0 {
                return heads[k];
            }
            let p = p as usize;
            let d = [
                heads[k][0] - heads[p][0],
                heads[k][1] - heads[p][1],
                heads[k][2] - heads[p][2],
            ];
            actors_core::math::quat_rotate(conj(bind_world[p]), d)
        })
        .collect();
    let names = joints
        .iter()
        .map(|j| {
            let n = &sk.joint_names[*j];
            if own_pose(n) {
                format!("own:{n}")
            } else {
                n.clone()
            }
        })
        .collect();
    let fitted = FittedSkeleton {
        names,
        parents,
        heads,
        tails,
        world_rotations: bind_world
            .iter()
            .map(|q| actors_core::math::mat3_from_quat(*q))
            .collect(),
        local_positions,
        local_rotations,
    };
    Fit {
        fitted,
        joints,
        bind_world,
        rest_model,
    }
}

/// Actors gives us the root motion in the fitted rig. Engine needs the
/// translation in the actual parent frame, including the glTF armature
/// and any scaled or animated joints above the pelvis.
fn root_translation(
    sk: &engine::anim::Skeleton,
    mut joint: usize,
    model_pos: Vec3,
    local: impl Fn(usize) -> Mat4,
) -> Vec3 {
    let mut parent = Mat4::IDENTITY;
    while let Some(p) = sk.parents[joint] {
        parent = local(p) * parent;
        joint = p;
    }
    let armature = sk
        .root_transforms
        .get(joint)
        .copied()
        .unwrap_or(Mat4::IDENTITY);
    (armature * parent).inverse().transform_point3(model_pos)
}

/// How a clip's travel is played: the character's own move (physics) does
/// the travelling, so the clip's travel is taken out where the move is
/// made elsewhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Travel {
    /// On the ground: the steady travel over the ground is taken out, the
    /// hips keep their bob and sway.
    #[default]
    Ground,
    /// Hanging on a wall: like [`Travel::Wall`], and its body's height is
    /// the one every wall clip keeps.
    Hang,
    /// On a wall: the steady travel up, down and along is taken out (Engine
    /// moves the climber), or every loop would rise and drop back; the body
    /// stays as high as the hanging clip's on average (a clip recorded from
    /// the top of its descent would otherwise hang a metre above the climber).
    Wall,
    /// A pull-up onto a ledge: its rise and its way over the edge are taken
    /// out along Engine's pull-up path ([`engine::physics::Climb::mantle_shares`]),
    /// so the character's move and the clip's add up to the clip's path and
    /// the body ends standing on the ledge, not a ledge's height above it.
    PullUp,
    /// Off the top of a ladder: the clip keeps its way until [`top_out`]
    /// takes it out along the walker's own.
    Off,
}

/// Bakes the library clips `names` (at `fps`) onto `model` as Engine clips
/// of the same names, in place (the steady travel taken out). Clips the
/// model already has are skipped. Returns each clip added with how fast it
/// travelled as recorded (m/s over the ground), so walks and runs can be
/// matched to the real speed.
pub fn add_library_clips(
    model: &mut AnimatedModel,
    library: &mut ClipLibraryClips,
    names: &[&str],
    fps: f64,
) -> Result<Vec<(String, f32)>, String> {
    add_library_clips_as(model, library, names, fps, |_| Travel::Ground)
}

/// [`add_library_clips`] with each clip's [`Travel`]. A wall clip's speed is
/// its travel over the face (up, down or along), m/s.
pub fn add_library_clips_as(
    model: &mut AnimatedModel,
    library: &mut ClipLibraryClips,
    names: &[&str],
    fps: f64,
    travel_of: impl Fn(&str) -> Travel,
) -> Result<Vec<(String, f32)>, String> {
    let f = fit(model);
    let sk = &model.skeleton;
    let n = sk.joint_names.len();
    let conj = |q: [f64; 4]| [-q[0], -q[1], -q[2], q[3]];
    let align: actors_core::retarget::BoneFilter = Arc::new(|b: &str| {
        actors_core::retarget::is_limb_bone(b) && !(b == "foot_l" || b == "foot_r")
    });
    let mut added = vec![];
    // The hanging clip first: the other wall clips keep the body where it does.
    let mut names = names.to_vec();
    names.sort_by_key(|n| travel_of(n) != Travel::Hang);
    let mut hang: Option<f32> = None;
    for name in names {
        if model.find_clip(name).is_some() {
            continue;
        }
        let clip = library
            .load_clip(name)
            .map_err(|e| format!("clip {name}: {e}"))?;
        let how = travel_of(name);
        let options = RetargetOptions {
            // A pull-up's travel is taken out below, along its own path.
            in_place: if how == Travel::Ground {
                InPlace::Drift
            } else {
                InPlace::Off
            },
            align: Some(align.clone()),
        };
        let mut rt =
            Retargeter::new(&f.fitted, clip, &options).map_err(|e| format!("clip {name}: {e}"))?;
        let travel = rt.travel();
        let mut speed = (travel[0].hypot(travel[2]) / rt.duration.max(1e-3)) as f32;
        if how != Travel::Ground {
            speed = 0.0; // measured below, where the travel is taken out
        }
        let baked = rt.bake(fps);
        let frames = baked.times.len();
        let mut rot: Vec<Vec<Quat>> = vec![Vec::with_capacity(frames); n];
        let mut model_root: Vec<Vec3> = Vec::with_capacity(frames);
        let root_joint = f.joints[baked.root_index];
        let mut model_q = vec![Quat::IDENTITY; n];
        let mut world = vec![[0.0f64, 0.0, 0.0, 1.0]; f.joints.len()];
        for fr in 0..frames {
            // Fitted pose -> each bone's change since bind, in model space.
            for (k, j) in f.joints.iter().enumerate() {
                let r = &baked.rotations[k][fr * 4..fr * 4 + 4];
                let r = [r[0] as f64, r[1] as f64, r[2] as f64, r[3] as f64];
                let p = f.fitted.parents[k];
                world[k] = if p < 0 {
                    r
                } else {
                    quat_mul(world[p as usize], r)
                };
                let d = quat_mul(world[k], conj(f.bind_world[k]));
                model_q[*j] = from_f64(d) * f.rest_model[*j];
            }
            for j in 0..n {
                let parent_q = match sk.parents[j] {
                    Some(p) => model_q[p],
                    None => sk
                        .root_transforms
                        .get(j)
                        .map_or(Quat::IDENTITY, |m| m.to_scale_rotation_translation().1),
                };
                // Joints the fit left out (face) keep their bind relation.
                let local = if f.joints.contains(&j) {
                    (parent_q.inverse() * model_q[j]).normalize()
                } else {
                    model_q[j] = parent_q * model.bind_local[j].1;
                    model.bind_local[j].1
                };
                rot[j].push(local);
            }
            // The root bone's place: from the pose, into its parent's frame.
            let rp = &baked.root_positions[fr * 3..fr * 3 + 3];
            let rp = [rp[0] as f64, rp[1] as f64, rp[2] as f64];
            let fp = f.fitted.parents[baked.root_index];
            let model_pos = if fp < 0 {
                Vec3::new(rp[0] as f32, rp[1] as f32, rp[2] as f32)
            } else {
                let fp = fp as usize;
                let h = f.fitted.heads[fp];
                let v = actors_core::math::quat_rotate(world[fp], rp);
                Vec3::new(
                    (h[0] + v[0]) as f32,
                    (h[1] + v[1]) as f32,
                    (h[2] + v[2]) as f32,
                )
            };
            model_root.push(model_pos);
        }
        let stand = f.fitted.heads[baked.root_index][1] as f32;
        if let Some(way) = take_out_travel(how, &mut model_root, stand) {
            speed = way / rt.duration.max(1e-3) as f32;
        }
        let body = model_root.iter().map(|p| p.y).sum::<f32>() / frames.max(1) as f32;
        match (how, hang) {
            (Travel::Hang, _) => hang = Some(body),
            (Travel::Wall, Some(at)) => model_root.iter_mut().for_each(|p| p.y += at - body),
            _ => {}
        }
        let root_pos: Vec<Vec3> = (0..frames)
            .map(|fr| {
                root_translation(sk, root_joint, model_root[fr], |p| {
                    let (t, _, scale) = model.bind_local[p];
                    Mat4::from_scale_rotation_translation(scale, rot[p][fr], t)
                })
            })
            .collect();
        // (One list of key times, shared by every joint.)
        let times: Shared<f32> = baked.times.clone().into();
        let mut channels: Vec<JointChannels> = rot
            .into_iter()
            .map(|values| JointChannels {
                rotation: Some(QuatTrack {
                    times: times.clone(),
                    values: values.into(),
                }),
                ..Default::default()
            })
            .collect();
        channels[root_joint].translation = Some(Vec3Track {
            times: times.clone(),
            values: root_pos.into(),
        });
        let duration = times.last().copied().unwrap_or(0.0);
        model.clips.push(AnimationClip {
            name: name.to_string(),
            duration,
            channels: channels.into(),
        });
        added.push((name.to_string(), speed));
    }
    Ok(added)
}

/// Takes the travel out of a clip's root places (model space, one per
/// evenly spaced frame) that the character's own move makes: on a wall
/// the steady travel over the loop (returned, metres), on a pull-up
/// the way from hanging to standing on the ledge (`stand`: the root's
/// height standing), along Engine's pull-up path.
pub(crate) fn take_out_travel(how: Travel, root: &mut [Vec3], stand: f32) -> Option<f32> {
    let (Some(&first), Some(&last)) = (root.first(), root.last()) else {
        return None;
    };
    let last_frame = (root.len() - 1).max(1) as f32;
    match how {
        Travel::Ground | Travel::Off => None,
        Travel::Hang | Travel::Wall => {
            let n = root.len();
            // Some loops close on a last key that repeats the first (the
            // climbing clips): the travel is then up to the key before it,
            // plus one step, and the last key stays where the first is.
            let steps: Vec<f32> = root.windows(2).map(|w| (w[1] - w[0]).length()).collect();
            let typical = steps[..steps.len().saturating_sub(1)].iter().sum::<f32>()
                / steps.len().saturating_sub(1).max(1) as f32;
            let closes = n >= 4
                && steps[n - 2] > 4.0 * typical.max(1e-3)
                && (last - first).length() < typical.max(1e-3);
            let way = if closes {
                let before = root[n - 2];
                before - first + (before - first) / (n - 2) as f32
            } else {
                last - first
            };
            for (fr, p) in root.iter_mut().enumerate() {
                *p -= way * fr as f32 / last_frame;
            }
            if closes {
                root[n - 1] = first;
            }
            Some(way.length())
        }
        Travel::PullUp => {
            // Where the feet end, seen from where they hung.
            let way = Vec3::new(last.x - first.x, last.y - stand, last.z - first.z);
            for (fr, p) in root.iter_mut().enumerate() {
                let (rise, over) = engine::physics::Climb::mantle_shares(fr as f32 / last_frame);
                *p -= Vec3::new(way.x * over, way.y * rise, way.z * over);
            }
            None
        }
    }
}

/// Gives the joints from `root` down in `clip` the pose `from` begins with
/// (`root` itself only with `whole`).
fn pose_from(model: &AnimatedModel, clip: &mut AnimationClip, from: &AnimationClip, root: &str, whole: bool) -> Result<(), String> {
    let sk = &model.skeleton;
    let root = sk.joint_index(root).ok_or_else(|| format!("the body has no {root}"))?;
    let mut channels = clip.channels.to_vec();
    for j in 0..sk.parents.len() {
        let below = std::iter::successors(sk.parents[j], |p| sk.parents[*p]).any(|p| p == root);
        if !below && !(whole && j == root) {
            continue;
        }
        let q = (from.channels.get(j))
            .and_then(|c| c.rotation.as_ref()?.values.first().copied())
            .unwrap_or(model.bind_local[j].1);
        if let Some(c) = channels.get_mut(j) {
            c.rotation = Some(QuatTrack { times: vec![0.0].into(), values: vec![q].into() });
        }
    }
    clip.channels = channels.into();
    Ok(())
}

/// How a body lies in the water, by its clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InWater {
    /// Upright on the spot: the water comes to the root of the neck.
    Treads,
    /// Swimming on at the surface: back and clothes lie just under it, and
    /// the head comes out to breathe and goes in with the glide.
    Strokes,
    /// Under water, near the feet's place, about which a dive tilts the body.
    Dives,
}

impl InWater {
    /// The joint that tells how high the body lies, and how high over the
    /// feet's place it is held on average (metres, `hips` standing, the
    /// surface `surface` over the feet).
    fn held(self, hips: f32, surface: f32) -> (&'static str, f32) {
        match self {
            InWater::Treads => ("neck_01", surface),
            InWater::Strokes => ("pelvis", surface - 0.22 * hips),
            InWater::Dives => ("pelvis", 0.5 * surface),
        }
    }
}

/// How far under the surface Engine floats the feet of every player, of any people (m).
pub fn player_float_m() -> f32 {
    Swim::for_height(Character::default().height).float_depth
}

/// Lays the swim clip `name` as high as it belongs in the water, whose surface
/// is `surface` over the feet (in the model's metres). The clips were
/// recorded at a height of their own: the breaststroke swam on top of the
/// water, a giant's a metre over it and a halfling's a good way under it.
pub fn lay_in_water(model: &mut AnimatedModel, name: &str, how: InWater, surface: f32) -> Result<(), String> {
    let index = (model.clips.iter().position(|c| c.name == name)).ok_or_else(|| format!("no clip {name} to swim with"))?;
    let joint = |n: &str| model.skeleton.joint_index(n).ok_or_else(|| format!("the body has no {n}"));
    let root = joint("pelvis")?;
    let (measured, held_m) = how.held(hips_standing(model, root), surface);
    let heights = joint_heights(model, index, joint(measured)?);
    let lift = held_m - heights.iter().sum::<f32>() / heights.len() as f32;
    let mut clip = model.clips[index].clone();
    raise(model, &mut clip, lift)?;
    model.clips[index] = clip;
    Ok(())
}

/// Puts the whole body `up_m` metres higher (below 0 lower) all through `clip`.
pub fn raise(model: &AnimatedModel, clip: &mut AnimationClip, up_m: f32) -> Result<(), String> {
    let sk = &model.skeleton;
    let root = sk.joint_index("pelvis").ok_or("the body has no pelvis")?;
    let bind = |p: usize| {
        let (t, r, scale) = model.bind_local[p];
        Mat4::from_scale_rotation_translation(scale, r, t)
    };
    // The lift in the frame of the hips' parent, which these clips keep still.
    let up = root_translation(sk, root, Vec3::Y * up_m, bind) - root_translation(sk, root, Vec3::ZERO, bind);
    let mut channels = clip.channels.to_vec();
    let place = channels[root].translation.as_mut().ok_or_else(|| format!("clip {} does not move the hips", clip.name))?;
    place.values = place.values.iter().map(|p| *p + up).collect::<Vec<_>>().into();
    clip.channels = channels.into();
    Ok(())
}

/// How high a joint (the hips) is in the bind pose (metres, model space).
fn hips_standing(model: &AnimatedModel, hips: usize) -> f32 {
    let sk = &model.skeleton;
    let (mut at, mut joint) = (Vec3::ZERO, hips);
    loop {
        let (t, r, scale) = model.bind_local[joint];
        at = Mat4::from_scale_rotation_translation(scale, r, t).transform_point3(at);
        let Some(parent) = sk.parents[joint] else { break };
        joint = parent;
    }
    sk.root_transforms.get(joint).map_or(at, |m| m.transform_point3(at)).y
}

/// How high `joint` is (metres, model space) at even times over a clip.
fn joint_heights(model: &AnimatedModel, clip: usize, joint: usize) -> Vec<f32> {
    const TIMES: usize = 24;
    let (mut local, mut global, mut skin) = (vec![], vec![], vec![]);
    (0..TIMES)
        .map(|k| {
            let at = model.clips[clip].duration * k as f32 / TIMES as f32;
            engine::anim::write_joint_matrices(model, clip, at, &mut local, &mut global, &mut skin);
            global[joint].w_axis.y
        })
        .collect()
}

/// The last step of baking `wanted` (the parts of [`ClipBook::parts_of`]
/// are on `model`): puts the made clips together and closes the hands
/// that were recorded open.
pub fn finish(model: &mut AnimatedModel, book: &ClipBook, wanted: &[String]) -> Result<(), String> {
    let find = |m: &AnimatedModel, name: &str| {
        m.find_clip(name).cloned().ok_or_else(|| format!("no clip {name} to put together from"))
    };
    for name in wanted {
        let Some(made) = book.made.get(name).filter(|_| model.find_clip(name).is_none()) else {
            continue;
        };
        let mut clip = find(model, &made.body)?;
        clip.name = name.clone();
        if let Some(arm) = &made.arm {
            pose_from(model, &mut clip, &find(model, arm)?, "clavicle_r", true)?;
        }
        for (side, how, fist) in [("r", &made.right, &book.fist.from), ("l", &made.left, &book.fist.left)] {
            if let Some(how) = how {
                let fist = find(model, fist)?;
                carry::carry(model, &mut clip, &made.body, side, how, &book.hold_in(name, side), &fist)?;
            }
        }
        model.clips.push(clip);
    }
    if !wanted.iter().any(|c| book.needs_fist(c)) {
        return Ok(());
    }
    let fist = find(model, &book.fist.from)?;
    for i in 0..model.clips.len() {
        if book.needs_fist(&model.clips[i].name) {
            let mut clip = model.clips[i].clone();
            pose_from(model, &mut clip, &fist, "hand_r", false)?;
            model.clips[i] = clip;
        }
    }
    Ok(())
}

/// `clip` played backwards, as its own clip `name` (sitting down from a
/// stand-up clip). Every track runs from its end to its start.
pub fn reversed(clip: &AnimationClip, name: &str) -> AnimationClip {
    let d = clip.duration;
    let flip_t =
        |times: &[f32]| -> Vec<f32> { times.iter().rev().map(|t| (d - t).max(0.0)).collect() };
    let v3 = |t: &Option<Vec3Track>| {
        t.as_ref().map(|t| Vec3Track {
            times: flip_t(&t.times).into(),
            values: t.values.iter().rev().copied().collect(),
        })
    };
    AnimationClip {
        name: name.to_string(),
        duration: d,
        channels: clip
            .channels
            .iter()
            .map(|c| JointChannels {
                translation: v3(&c.translation),
                rotation: c.rotation.as_ref().map(|t| QuatTrack {
                    times: flip_t(&t.times).into(),
                    values: t.values.iter().rev().copied().collect(),
                }),
                scale: v3(&c.scale),
            })
            .collect(),
    }
}

/// The moment a get-up (or sit-down) clip's body has done `share` of its
/// travel: the joint whose place moves furthest from first to last key (the
/// pelvis), measured along that move. A clip's still tail ends there.
pub fn travel_done_at(clip: &AnimationClip, share: f32) -> f32 {
    let mut best: Option<(&Vec3Track, Vec3)> = None;
    for t in clip.channels.iter().filter_map(|c| c.translation.as_ref()) {
        let (Some(a), Some(b)) = (t.values.first(), t.values.last()) else {
            continue;
        };
        let d = *b - *a;
        if best.is_none_or(|(_, m)| d.length_squared() > m.length_squared()) {
            best = Some((t, d));
        }
    }
    let Some((t, d)) = best.filter(|(_, d)| d.length() > 1e-3) else {
        return clip.duration;
    };
    let start = t.values[0];
    t.times
        .iter()
        .zip(&t.values)
        .find(|(_, v)| (**v - start).dot(d) / d.length_squared() >= share)
        .map_or(clip.duration, |(time, _)| *time)
}

/// The pose `clip` has at `at` seconds, held for a second as its own clip `name`.
pub fn still(clip: &AnimationClip, at: f32, name: &str) -> AnimationClip {
    // (The keys on either side of the moment, and how far it is between them.)
    let between = |times: &[f32]| {
        let next = times.partition_point(|t| *t <= at).min(times.len() - 1);
        let last = next.saturating_sub(1);
        let step = times[next] - times[last];
        (last, next, if step > 0.0 { ((at - times[last]) / step).clamp(0.0, 1.0) } else { 0.0 })
    };
    let v3 = |t: &Option<Vec3Track>| {
        t.as_ref().map(|t| {
            let (a, b, k) = between(&t.times);
            Vec3Track { times: vec![0.0].into(), values: vec![t.values[a].lerp(t.values[b], k)].into() }
        })
    };
    let channels = clip.channels.iter().map(|c| JointChannels {
        translation: v3(&c.translation),
        rotation: c.rotation.as_ref().map(|t| {
            let (a, b, k) = between(&t.times);
            QuatTrack { times: vec![0.0].into(), values: vec![t.values[a].slerp(t.values[b], k)].into() }
        }),
        scale: v3(&c.scale),
    });
    AnimationClip { name: name.to_string(), duration: 1.0, channels: channels.collect() }
}

/// The clip cut short at `end` seconds (keys after it dropped).
pub fn cut_at(clip: &AnimationClip, end: f32) -> AnimationClip {
    let end = end.clamp(0.0, clip.duration);
    let keep = |times: &[f32]| {
        times
            .iter()
            .take_while(|t| **t <= end + 1e-4)
            .count()
            .max(1)
    };
    let v3 = |t: &Option<Vec3Track>| {
        t.as_ref().map(|t| {
            let n = keep(&t.times);
            Vec3Track {
                times: t.times[..n].to_vec().into(),
                values: t.values[..n].to_vec().into(),
            }
        })
    };
    AnimationClip {
        name: clip.name.clone(),
        duration: end,
        channels: clip
            .channels
            .iter()
            .map(|c| JointChannels {
                translation: v3(&c.translation),
                rotation: c.rotation.as_ref().map(|t| {
                    let n = keep(&t.times);
                    QuatTrack {
                        times: t.times[..n].to_vec().into(),
                        values: t.values[..n].to_vec().into(),
                    }
                }),
                scale: v3(&c.scale),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_get_up_loses_its_still_tail() {
        let clip = AnimationClip {
            name: "up".into(),
            duration: 4.0,
            channels: vec![JointChannels {
                translation: Some(Vec3Track {
                    times: vec![0.0, 0.5, 1.0, 1.5, 4.0].into(),
                    values: vec![
                        Vec3::ZERO,
                        Vec3::Y * 0.1,
                        Vec3::Y * 0.6,
                        Vec3::Y * 0.99,
                        Vec3::Y,
                    ]
                    .into(),
                }),
                ..Default::default()
            }]
            .into(),
        };
        let done = travel_done_at(&clip, 0.97);
        assert_eq!(done, 1.5);
        let cut = cut_at(&clip, done);
        assert_eq!(cut.duration, 1.5);
        assert_eq!(cut.channels[0].translation.as_ref().unwrap().times.len(), 4);
        let down = reversed(&cut, "down");
        assert_eq!(
            down.channels[0].translation.as_ref().unwrap().values[0],
            Vec3::Y * 0.99
        );
    }

    #[test]
    fn a_reversed_clip_starts_where_the_clip_ends() {
        let clip = AnimationClip {
            name: "up".into(),
            duration: 2.0,
            channels: vec![JointChannels {
                translation: Some(Vec3Track {
                    times: vec![0.0, 0.5, 2.0].into(),
                    values: vec![Vec3::ZERO, Vec3::Y * 0.2, Vec3::Y].into(),
                }),
                ..Default::default()
            }]
            .into(),
        };
        let down = reversed(&clip, "down");
        let t = down.channels[0].translation.as_ref().unwrap();
        assert_eq!(down.name, "down");
        assert_eq!(t.times, vec![0.0, 1.5, 2.0]);
        assert_eq!(t.values, vec![Vec3::Y, Vec3::Y * 0.2, Vec3::ZERO]);
    }

    #[test]
    fn falling_pelvis_keeps_its_motion_through_the_armature_and_parent_joints() {
        let armature = Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        let sk = engine::anim::Skeleton {
            joint_names: vec!["root".into(), "spine".into(), "pelvis".into()],
            parents: vec![None, Some(0), Some(1)],
            inverse_bind: vec![Mat4::IDENTITY; 3],
            joint_node_indices: vec![0, 1, 2],
            root_transforms: vec![armature, Mat4::IDENTITY, Mat4::IDENTITY],
        };
        // A Z-up root with no parent still takes the armature into account.
        let hip = Vec3::new(0., 0.95, 0.);
        let direct = root_translation(&sk, 0, hip, |_| unreachable!());
        assert!(direct.abs_diff_eq(Vec3::Z * 0.95, 1e-5));

        let root = Mat4::from_scale_rotation_translation(
            Vec3::splat(0.01),
            Quat::IDENTITY,
            Vec3::new(1., 0., 0.),
        );
        for (pose, angle) in [(hip, 0.), (Vec3::new(0.1, 0.12, -0.2), 0.42)] {
            let parent = Mat4::from_rotation_y(angle);
            let local = root_translation(&sk, 2, pose, |p| [root, parent][p]);
            let rendered = (armature * root * parent).transform_point3(local);
            assert!(rendered.abs_diff_eq(pose, 1e-5));
        }
    }

    #[test]
    #[ignore = "slow: loads the MetaHuman bases and bakes the shipped death clips"]
    fn humanoid_deaths_lower_the_pelvis_and_getting_up_restores_it() {
        use crate::{bodies, character::Base, cliplib, clips::ClipBook};
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let mut library = ClipLibraryClips::load(
            cliplib::open(&bodies::clip_pack(root)).unwrap(),
            cliplib::INDEX,
        )
        .unwrap();
        let deaths: std::collections::BTreeSet<_> = book
            .styles
            .values()
            .chain([&book.shared])
            .filter_map(|slots| slots.get("death"))
            .flat_map(|slot| slot.all())
            .map(String::as_str)
            .filter(|name| !name.starts_with("pack:"))
            .collect();
        assert!(!deaths.is_empty());
        let rise = book.shared["react.get_up"].pick(0);
        let names: Vec<_> = deaths.iter().copied().chain([rise]).collect();
        for (id, base) in Base::all(root).unwrap() {
            let mut model = base.crowd_model().unwrap();
            add_library_clips(&mut model, &mut library, &names, 30.).unwrap();
            let pelvis = model.skeleton.joint_index("pelvis").unwrap();
            for name in &names {
                let i = model.clips.iter().position(|c| c.name == *name).unwrap();
                // Measure the rendered joint in model space. The entity itself
                // stays at floor level even when the pose floats above it.
                let height = |time| {
                    let mut global = Vec::new();
                    engine::anim::write_joint_matrices(
                        &model,
                        i,
                        time,
                        &mut Vec::new(),
                        &mut global,
                        &mut Vec::new(),
                    );
                    global[pelvis].w_axis.y / base.height_m()
                };
                let (start, end) = (height(0.), height(model.clips[i].duration));
                let (down, up) = if *name == rise {
                    (start, end)
                } else {
                    (end, start)
                };
                assert!(
                    (0.0..0.16).contains(&down) && up > 0.3,
                    "{id} {name} pelvis as fraction of body height: {start} to {end}"
                );
            }
        }
    }

    #[test]
    fn climbing_clips_leave_the_rise_to_the_climber() {
        // A wall loop that climbs 1.2 m: its sway stays, its rise goes.
        let mut wall: Vec<Vec3> = (0..=10)
            .map(|i| Vec3::new(0.0, 1.0 + 0.12 * i as f32 + (i % 2) as f32 * 0.05, 0.0))
            .collect();
        let rise = take_out_travel(Travel::Wall, &mut wall, 0.95).unwrap();
        assert!((rise - 1.2).abs() < 1e-4);
        assert!(wall.iter().all(|p| (1.0..1.06).contains(&p.y)), "{wall:?}");
        // The same loop closed by a last key that repeats the first.
        let mut closed: Vec<Vec3> = (0..=10)
            .map(|i| Vec3::new(0.0, 1.0 + 0.12 * (i % 10) as f32, 0.0))
            .collect();
        let rise = take_out_travel(Travel::Wall, &mut closed, 0.95).unwrap();
        assert!((rise - 1.2).abs() < 1e-4, "{rise}");
        assert!(closed.iter().all(|p| (p.y - 1.0).abs() < 1e-4), "{closed:?}");
        // A pull-up from hanging (root 1.2 m over the hanging feet) to
        // standing 1.8 m up and 0.6 m on: it ends over its feet, standing.
        let mut pull: Vec<Vec3> = (0..=30)
            .map(|i| {
                let t = i as f32 / 30.0;
                Vec3::new(0.0, 1.2 + 1.55 * t, 0.6 * t * t)
            })
            .collect();
        take_out_travel(Travel::PullUp, &mut pull, 0.95);
        let (start, end) = (pull[0], pull[30]);
        assert!((start - Vec3::new(0.0, 1.2, 0.0)).length() < 1e-4, "{start}");
        assert!((end - Vec3::new(0.0, 0.95, 0.0)).length() < 1e-4, "{end}");
        // Ground clips keep what Actors made of them.
        let mut walk = vec![Vec3::new(0.0, 0.9, 0.0), Vec3::new(0.0, 1.0, 0.0)];
        assert_eq!(take_out_travel(Travel::Ground, &mut walk, 0.95), None);
        assert_eq!(walk[1].y, 1.0);
    }

    #[test]
    #[ignore = "slow: loads a MetaHuman base and bakes the shipped climbing clips"]
    fn a_climber_stays_on_the_wall_and_ends_a_pull_up_standing() {
        use crate::{bodies, character::Base, cliplib, clips::ClipBook};
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let mut library = ClipLibraryClips::load(
            cliplib::open(&bodies::clip_pack(root)).unwrap(),
            cliplib::INDEX,
        )
        .unwrap();
        let slot = |s: &str| book.shared[s].pick(0).to_string();
        let walls: Vec<String> = ["climb.hang", "climb.up", "climb.down", "climb.left", "climb.right"]
            .map(slot)
            .into();
        let pulls: Vec<String> = ["climb.over", "climb.onto"].map(slot).into();
        let names: Vec<&str> = walls.iter().chain(&pulls).map(String::as_str).collect();
        let (_, base) = Base::all(root).unwrap().into_iter().next().unwrap();
        let mut model = base.crowd_model().unwrap();
        let travel = |n: &str| {
            if pulls.iter().any(|p| p == n) {
                Travel::PullUp
            } else if n == walls[0] {
                Travel::Hang
            } else {
                Travel::Wall
            }
        };
        add_library_clips_as(&mut model, &mut library, &names, 30., travel).unwrap();
        let pelvis = model.skeleton.joint_index("pelvis").unwrap();
        let height = |name: &str, share: f32| {
            let i = model.clips.iter().position(|c| c.name == name).unwrap();
            let mut global = Vec::new();
            let at = model.clips[i].duration * share;
            engine::anim::write_joint_matrices(&model, i, at, &mut Vec::new(), &mut global, &mut Vec::new());
            global[pelvis].w_axis.y
        };
        // On the wall the pelvis stays within a hand's reach of where it
        // hangs: the climber's move does the climbing, not the clip.
        let hang = height(&walls[0], 0.0);
        for w in &walls {
            for k in 0..20 {
                let y = height(w, k as f32 / 20.0);
                assert!((y - hang).abs() < 0.6, "{w} at {k}/20: pelvis {y} m, hanging {hang} m");
            }
        }
        // A pull-up starts where the wall clips hang and ends standing over
        // the feet that Engine puts on the ledge (it climbed 1.5 m before).
        let stand = height(&pulls[0], 1.0);
        assert!((0.75..1.15).contains(&stand), "{} ends with the pelvis {stand} m over the feet", pulls[0]);
        assert!((height(&pulls[0], 0.0) - hang).abs() < 0.45);
    }
    #[test]
    #[ignore = "slow: loads a MetaHuman base and bakes the shipped underwater clip"]
    fn a_diver_lies_level_so_that_a_tilt_points_them_along_their_way() {
        use crate::{bodies, character::Base, cliplib, clips::ClipBook};
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let pack = cliplib::open(&bodies::clip_pack(root)).unwrap();
        let mut library = ClipLibraryClips::load(pack, cliplib::INDEX).unwrap();
        let name = book.shared["swim.under"].pick(0).to_string();
        let (_, base) = Base::all(root).unwrap().into_iter().next().unwrap();
        let mut model = base.crowd_model().unwrap();
        add_library_clips_as(&mut model, &mut library, &[&name], 30., |_| Travel::Ground).unwrap();
        let joint = |n: &str| model.skeleton.joint_index(n).unwrap();
        let (pelvis, head, foot) = (joint("pelvis"), joint("head"), joint("foot_l"));
        let clip = model.clips.iter().position(|c| c.name == name).unwrap();
        for k in 0..12 {
            let mut global = Vec::new();
            let at = model.clips[clip].duration * k as f32 / 12.0;
            engine::anim::write_joint_matrices(&model, clip, at, &mut Vec::new(), &mut global, &mut Vec::new());
            let at = |j: usize| global[j].w_axis.truncate();
            let spine = at(head) - at(pelvis);
            assert!(spine.z > 0.5 && spine.y.abs() < 0.3, "at {k}/12 the spine goes {spine}");
            // The tilt turns the body about the feet's place: the middle stays by it.
            assert!(at(pelvis).length() < 0.8 && at(foot).z < -0.4, "at {k}/12");
        }
    }

    /// Arnd (2026-12-27): "swimming in the ocean has the body a bit too
    /// high". The breaststroke lay on top of the water, whoever swam it.
    #[test]
    #[ignore = "slow: loads every MetaHuman base and bakes the shipped swim clips"]
    fn every_people_swims_in_the_water_and_not_on_it() {
        use crate::{bodies, character::Base, cliplib, clips::ClipBook};
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let pack = cliplib::open(&bodies::clip_pack(root)).unwrap();
        let mut library = ClipLibraryClips::load(pack, cliplib::INDEX).unwrap();
        let slot = |s: &str| book.shared[s].pick(0).to_string();
        let (tread, stroke, under) = (slot("swim.tread"), slot("swim.forward"), slot("swim.under"));
        let armed: Vec<String> = (book.made.iter())
            .filter(|(_, m)| [&tread, &stroke, &under].contains(&&m.body))
            .map(|(n, _)| n.clone())
            .collect();
        assert!(armed.len() >= 12, "{armed:?}");
        let surface = Swim::for_height(Character::default().height).float_depth;
        let mut seen = 0;
        for (id, base) in Base::all(root).unwrap() {
            let mut model = base.crowd_model().unwrap();
            let parts = book.parts_of(&armed);
            let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
            add_library_clips(&mut model, &mut library, &parts, 30.).unwrap();
            // The same moves with a weapon in the hand lie as high.
            finish(&mut model, &book, &armed).unwrap();
            for (name, how) in [(&tread, InWater::Treads), (&stroke, InWater::Strokes), (&under, InWater::Dives)] {
                lay_in_water(&mut model, name, how, player_float_m()).unwrap();
                let pelvis = model.skeleton.joint_index("pelvis").unwrap();
                let hips = |model: &AnimatedModel, n: &str| joint_heights(model, model.clips.iter().position(|c| c.name == n).unwrap(), pelvis);
                let bare = hips(&model, name);
                for with in armed.iter().filter(|a| book.made[*a].body == *name) {
                    lay_in_water(&mut model, with, how, player_float_m()).unwrap();
                    let off = hips(&model, with).iter().zip(&bare).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
                    assert!(off < 0.03, "{id}: {with} lies {off} m off {name}");
                }
            }
            let tall = base.height_m();
            // Over the surface, as shares of the body's height: the joint's
            // lowest, mean and highest place over the clip.
            let over = |clip: &str, joint: &str| {
                let clip = model.clips.iter().position(|c| c.name == clip).unwrap();
                let ys = joint_heights(&model, clip, model.skeleton.joint_index(joint).unwrap());
                let ys: Vec<f32> = ys.iter().map(|y| (y - surface) / tall).collect();
                let mean = ys.iter().sum::<f32>() / ys.len() as f32;
                (ys.iter().copied().fold(f32::MAX, f32::min), mean, ys.iter().copied().fold(f32::MIN, f32::max))
            };
            println!("{id} {tall:.2} m: tread head {:.2?} hips {:.2?}, stroke head {:.2?} chest {:.2?} hips {:.2?}, under {:.2?}",
                over(&tread, "head"), over(&tread, "pelvis"), over(&stroke, "head"), over(&stroke, "spine_05"), over(&stroke, "pelvis"), over(&under, "pelvis"));
            // Treading, the head is out and the shoulders are not.
            assert!(over(&tread, "head").0 > 0.02 && over(&tread, "clavicle_l").2 < 0.01, "{id} treads");
            // Swimming, back and chest stay in the water and the head comes
            // out to breathe.
            assert!(over(&stroke, "pelvis").2 < -0.08 && over(&stroke, "spine_05").2 < 0.0, "{id} lies on the water");
            assert!(over(&stroke, "head").2 > 0.0, "{id} never breathes");
            assert!(over(&stroke, "pelvis").0 > -0.16, "{id} swims too deep");
            seen += 1;
        }
        assert!(seen >= 20);
    }
}
