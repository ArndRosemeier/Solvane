//! Clips from an Actors clip library (the private Mixamo library) baked onto
//! an Engine [`AnimatedModel`]: the MetaHuman's skeleton is fitted the way
//! Actors' `MetaHuman.buildFitted` does it (TypeScript, packages/three
//! metahuman.ts), the clip is retargeted by `actors_core::Retargeter`, and
//! each frame's change since the bind pose is put on the model's own joints.
//!
//! One function, [`add_library_clips`], so it can move into Actors'
//! `actors-engine` once Solvane and Actors pin the same Engine (agreed with
//! the animation thread; the weapon grips will sit next to it).

use actors_core::math::{quat_from_to, quat_mul};
use actors_core::{ClipLibraryClips, FittedSkeleton, InPlace, RetargetOptions, Retargeter};
use engine::anim::{AnimatedModel, AnimationClip, JointChannels, QuatTrack, Vec3Track};
use engine::prelude::{Mat4, Quat, Vec3};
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
    let f = fit(model);
    let sk = &model.skeleton;
    let n = sk.joint_names.len();
    let conj = |q: [f64; 4]| [-q[0], -q[1], -q[2], q[3]];
    let align: actors_core::retarget::BoneFilter = Arc::new(|b: &str| {
        actors_core::retarget::is_limb_bone(b) && !(b == "foot_l" || b == "foot_r")
    });
    let options = RetargetOptions {
        in_place: InPlace::Drift,
        align: Some(align),
    };
    let mut added = vec![];
    for name in names {
        if model.find_clip(name).is_some() {
            continue;
        }
        let clip = library
            .load_clip(name)
            .map_err(|e| format!("clip {name}: {e}"))?;
        let mut rt =
            Retargeter::new(&f.fitted, clip, &options).map_err(|e| format!("clip {name}: {e}"))?;
        let travel = rt.travel();
        let speed = (travel[0].hypot(travel[2]) / rt.duration.max(1e-3)) as f32;
        let baked = rt.bake(fps);
        let frames = baked.times.len();
        let mut rot: Vec<Vec<Quat>> = vec![Vec::with_capacity(frames); n];
        let mut root_pos: Vec<Vec3> = Vec::with_capacity(frames);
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
            let parent_m = match sk.parents[root_joint] {
                // Rare (a root under another joint): fall back to the bind place.
                Some(_) => None,
                None => Some(
                    sk.root_transforms
                        .get(root_joint)
                        .copied()
                        .unwrap_or(Mat4::IDENTITY),
                ),
            };
            root_pos.push(match parent_m {
                Some(m) => m.inverse().transform_point3(model_pos),
                None => model.bind_local[root_joint].0,
            });
        }
        let times = baked.times.clone();
        let mut channels: Vec<JointChannels> = rot
            .into_iter()
            .map(|values| JointChannels {
                rotation: Some(QuatTrack {
                    times: times.clone(),
                    values,
                }),
                ..Default::default()
            })
            .collect();
        channels[root_joint].translation = Some(Vec3Track {
            times: times.clone(),
            values: root_pos,
        });
        let duration = times.last().copied().unwrap_or(0.0);
        model.clips.push(AnimationClip {
            name: name.to_string(),
            duration,
            channels,
        });
        added.push((name.to_string(), speed));
    }
    Ok(added)
}
