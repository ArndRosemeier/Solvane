//! The climb off the top of a ladder, made fit for the ladders of the game:
//! its way up and over the edge is the walker's (`dungeon/ladder/step.rs`),
//! so it is taken out of the clip along the same shares.

use super::carry::{turn_about, turn_of, Arm, REACH, TWISTS};
use super::{cut_at, hips_standing, pose_from, root_translation};
use crate::clips::ClipBook;
use crate::dungeon::ladder::step::{post, shares, LEAD};
use engine::anim::{write_joint_matrices, AnimatedModel, JointChannels, QuatTrack, Vec3Track};
use engine::glam::{Mat4, Quat, Vec3};
use engine::ease::smoothstep;
use engine::shared::Shared;

/// The climber stands on the deck by then (s); the film goes on standing.
const STANDS_S: f32 = 3.2;
/// The right hand takes the post in these moments of the film (s), and lets
/// go of it in those.
const TAKES_S: [f32; 2] = [0.45, 0.72];
const LETS_GO_S: [f32; 2] = [2.3, 2.55];
/// How high over the deck it holds the post, per metre of the body.
const HOLDS_PER_M: f32 = 0.34;

/// Makes the filmed clip `name` of `model` a step off a ladder: the first
/// pose waits while the walker is drawn up to the rungs, and the way is the
/// walker's. A body drawn `scale` times as large as `model`, `height` tall
/// then, takes the post in its right hand. Returns how far the climber rose (m).
pub fn top_out(model: &mut AnimatedModel, name: &str, book: &ClipBook, scale: f32, height: f32) -> Result<f32, String> {
    let index = (model.clips.iter().position(|c| c.name == name)).ok_or_else(|| format!("no clip {name} to climb off a ladder with"))?;
    let joint = |n: &str| model.skeleton.joint_index(n).ok_or_else(|| format!("the body has no {n}"));
    let (root, balls) = (joint("pelvis")?, [joint("ball_l")?, joint("ball_r")?]);
    let film = cut_at(&model.clips[index], STANDS_S);
    let (mut local, mut global, mut skin) = (vec![], vec![], vec![]);
    let mut pose = |t: f32| {
        write_joint_matrices(model, index, t, &mut local, &mut global, &mut skin);
        let at = |j: usize| global[j].w_axis.truncate();
        (at(root), balls.map(|b| at(b).y))
    };
    let (first, last) = (pose(0.).0, pose(film.duration));
    let standing = balls.map(|b| hips_standing(model, b));
    let rise = (last.1[0] - standing[0]).min(last.1[1] - standing[1]);
    let way = Vec3::new(last.0.x - first.x, rise, last.0.z - first.z);

    // The film begins once the walker is drawn up.
    let wait = film.duration * LEAD / (1. - LEAD);
    let duration = film.duration + wait;
    let times = |t: &[f32]| -> Shared<f32> { std::iter::once(0.).chain(t.iter().map(|t| t + wait)).collect::<Vec<_>>().into() };
    let sk = &model.skeleton;
    let bind = |p: usize| {
        let (t, r, scale) = model.bind_local[p];
        Mat4::from_scale_rotation_translation(scale, r, t)
    };
    // The way in the frame of the hips' parent, which the film keeps still.
    let origin = root_translation(sk, root, Vec3::ZERO, bind);
    let gone = |t: f32| {
        let [_, up, over] = shares(t / duration);
        root_translation(sk, root, Vec3::new(way.x * over, way.y * up, way.z * over), bind) - origin
    };
    let held = |v: &Shared<Vec3>| -> Vec<Vec3> { v.first().into_iter().chain(v.iter()).copied().collect() };
    let channels: Vec<JointChannels> = (film.channels.iter().enumerate())
        .map(|(j, c)| JointChannels {
            translation: c.translation.as_ref().map(|t| {
                let (times, mut values) = (times(&t.times), held(&t.values));
                if j == root {
                    times.iter().zip(&mut values).for_each(|(t, v)| *v -= gone(*t));
                }
                Vec3Track { times, values: values.into() }
            }),
            rotation: c.rotation.as_ref().map(|t| QuatTrack {
                times: times(&t.times),
                values: t.values.first().into_iter().chain(t.values.iter()).copied().collect::<Vec<_>>().into(),
            }),
            scale: c.scale.as_ref().map(|t| Vec3Track { times: times(&t.times), values: held(&t.values).into() }),
        })
        .collect();
    let clip = &mut model.clips[index];
    clip.duration = duration;
    clip.channels = channels.into();
    hold_post(model, index, book, scale, height, wait)?;
    Ok(rise)
}

/// Puts the right hand of the step in clip `index` round the post it passes,
/// for a body of any size: one with short arms leans over to it.
fn hold_post(model: &mut AnimatedModel, index: usize, book: &ClipBook, scale: f32, height: f32, wait: f32) -> Result<(), String> {
    let mut clip = model.clips[index].clone();
    let hold = book.hold_in(&clip.name, "r");
    let arm = Arm::of(model, "r", &hold).ok_or("the body has no arm to hold on with")?;
    let sk = &model.skeleton;
    let root = sk.joint_index("pelvis").ok_or("the body has no pelvis")?;
    let [collar, upper, fore, hand] = arm.joints;
    let twists: Vec<(usize, f32)> = TWISTS.iter().filter_map(|(n, share)| Some((sk.joint_index(&format!("{n}_r"))?, *share))).collect();
    let mut channels = clip.channels.to_vec();
    let times = channels[root].translation.as_ref().ok_or("the step does not move the hips")?.times.to_vec();
    let on = |t: f32| smoothstep(TAKES_S[0], TAKES_S[1], t - wait) * (1. - smoothstep(LETS_GO_S[0], LETS_GO_S[1], t - wait));
    // The post, seen from the body (model space).
    let at = |t: f32| {
        let [aside, ahead, under] = post(height, t / clip.duration);
        Vec3::new(arm.out * aside, under + HOLDS_PER_M * height, ahead) / scale
    };
    let (mut local, mut global, mut skin) = (vec![], vec![], vec![]);
    let mut pose = |t: f32| {
        write_joint_matrices(model, index, t, &mut local, &mut global, &mut skin);
        global.clone()
    };
    // How far it has to lean over: what the arm lacks where it reaches most.
    let arm_m = (arm.upper_m + arm.fore_m) * REACH;
    let lean = (times.iter().filter(|t| on(**t) > 0.99))
        .map(|t| {
            let to = at(*t) - pose(*t)[upper].w_axis.truncate();
            (to.x.abs() - (arm_m * arm_m - to.y * to.y - to.z * to.z).max(0.).sqrt()).max(0.)
        })
        .fold(0., f32::max)
        * arm.out;
    let bind = |p: usize| {
        let (t, r, scale) = model.bind_local[p];
        Mat4::from_scale_rotation_translation(scale, r, t)
    };
    let aside = root_translation(sk, root, Vec3::X * lean, bind) - root_translation(sk, root, Vec3::ZERO, bind);
    let wrist = model.bind_local[hand].0.normalize();
    let mut keys: Vec<(usize, Vec<Quat>)> = [upper, fore, hand].into_iter().chain(twists.iter().map(|t| t.0)).map(|j| (j, vec![])).collect();
    for t in &times {
        let (pose, w) = (pose(*t), on(*t));
        let from = pose[upper].w_axis.truncate() + Vec3::X * lean * w;
        let [u, f, h] = arm.reach(from, at(*t), Vec3::Y, Vec3::new(arm.out * 0.6, -1., -0.1));
        let bent = f.inverse() * h;
        let twist = turn_about(bent * model.bind_local[hand].1.inverse(), wrist);
        let holding = [turn_of(pose[collar]).inverse() * u, u.inverse() * f, bent].into_iter();
        let holding = holding.chain(twists.iter().map(|(j, share)| Quat::from_axis_angle(wrist, twist * share) * model.bind_local[*j].1));
        for ((j, keys), held) in keys.iter_mut().zip(holding) {
            let own = match sk.parents[*j] {
                Some(p) => turn_of(pose[p]).inverse() * turn_of(pose[*j]),
                None => turn_of(pose[*j]),
            };
            keys.push(own.slerp(held, w).normalize());
        }
    }
    let shared: Shared<f32> = times.clone().into();
    for (j, values) in keys {
        channels[j].rotation = Some(QuatTrack { times: shared.clone(), values: values.into() });
    }
    if let Some(place) = channels[root].translation.as_mut() {
        place.values = place.values.iter().zip(&times).map(|(p, t)| *p + aside * on(*t)).collect::<Vec<_>>().into();
    }
    clip.channels = channels.into();
    let fist = model.find_clip(&book.fist.from).ok_or_else(|| format!("no clip {} to close the hand with", book.fist.from))?;
    pose_from(model, &mut clip, fist, "hand_r", false)?;
    model.clips[index] = clip;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clipbake::{add_library_clips_as, Travel};
    use crate::dungeon::ladder::step::RISE_PER_M;
    use crate::{bodies, character::Base, cliplib};
    use actors_core::ClipLibraryClips;

    #[test]
    #[ignore = "slow: loads every people's bodies and bakes the climb off a ladder onto them"]
    fn every_people_steps_off_a_ladder_with_a_hand_on_the_post() {
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let pack = cliplib::open(&bodies::clip_pack(root)).unwrap();
        let name = book.shared["climb.off"].pick(0).to_string();
        let only = engine::env::text("PEOPLE");
        for (id, base) in Base::all(root).unwrap().into_iter().filter(|(id, _)| only.as_ref().is_none_or(|o| o.contains(id.as_str()))) {
            let mut library = ClipLibraryClips::load(pack.clone(), cliplib::INDEX).unwrap();
            let mut model = base.crowd_model().unwrap();
            add_library_clips_as(&mut model, &mut library, &[&name, &book.fist.from], 30., |n| if n == name { Travel::Off } else { Travel::Ground }).unwrap();
            let tall = base.height_m();
            let rise = top_out(&mut model, &name, &book, 1., tall).unwrap();
            assert!((rise - RISE_PER_M * tall).abs() < 0.12 * tall, "{id} of {tall} m rises {rise} m");
            let index = model.clips.iter().position(|c| c.name == name).unwrap();
            let pose = |t: f32| {
                let mut global = vec![];
                write_joint_matrices(&model, index, model.clips[index].duration * t, &mut vec![], &mut global, &mut vec![]);
                global
            };
            let joint = |n: &str| model.skeleton.joint_index(n).unwrap();
            // The palm stays on the post while the body goes by.
            let mut worst = 0f32;
            for k in 0..=20 {
                let t = 0.39 + 0.35 * k as f32 / 20.;
                let [aside, ahead, _] = post(tall, t);
                let knuckle = pose(t)[joint("middle_01_r")].w_axis;
                worst = worst.max((knuckle.x + aside).hypot(knuckle.z - ahead));
            }
            println!("{id} {tall:.2} m rises {rise:.2} m, knuckles {worst:.3} m off the post at most");
            assert!(worst < 0.06 + 0.02 * tall, "{id}: the hand leaves the post by {worst} m");
            // At the end both feet stand on the deck.
            let feet = ["ball_l", "ball_r"].map(|n| pose(1.)[joint(n)].w_axis.y - hips_standing(&model, joint(n)));
            assert!(feet.iter().all(|y| y.abs() < 0.05), "{id} ends {feet:?} m over the deck");
        }
    }
}
