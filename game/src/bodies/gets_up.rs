//! Getting up off the ground: whoever lay in a grave or in the ash (`gets_up` of a nest,
//! host_nests.rs), and whoever is raised after it fell. The clip is the body's own fall,
//! played backwards, so every body that shares its moves has one. The fight holds it still
//! meanwhile (`gets_up` in data/ai.json `nests`).
use super::*;
use engine::anim::{AnimationClip, QuatTrack, Vec3Track};
use solvane_rules::fight::Unit;

const CLIP: &str = "gets up";
/// It gets up slower than it falls.
const PACE: f32 = 0.75;

fn turned<T: Clone>(list: &[T]) -> Vec<T> {
    list.iter().rev().cloned().collect()
}

fn backwards(clip: &AnimationClip) -> AnimationClip {
    let times = |t: &[f32]| -> Vec<f32> { t.iter().rev().map(|t| clip.duration - t).collect() };
    let vec3 = |t: &Vec3Track| Vec3Track { times: times(&t.times).into(), values: turned(&t.values).into() };
    let quat = |t: &QuatTrack| QuatTrack { times: times(&t.times).into(), values: turned(&t.values).into() };
    let channels: Vec<_> = (clip.channels.iter())
        .map(|c| engine::anim::JointChannels {
            translation: c.translation.as_ref().map(vec3),
            rotation: c.rotation.as_ref().map(quat),
            scale: c.scale.as_ref().map(vec3),
        })
        .collect();
    AnimationClip { name: CLIP.into(), duration: clip.duration, channels: channels.into() }
}

/// Teaches a body on two legs to get up again from how it falls on its back.
pub(super) fn teach(model: &mut AnimatedModel, rig: &LifeRig, deaths: &[(Vec3, String)]) {
    let fall = deaths.first().and_then(|(_, c)| model.find_clip(c)).filter(|_| rig.plan() == BodyPlan::Biped);
    if let Some(up) = fall.map(backwards) {
        model.clips.push(up);
    }
}

pub(super) fn install(g: AnimGraph, model: &AnimatedModel) -> AnimGraph {
    if model.find_clip(CLIP).is_none() {
        return g.transition("death", "idle", When::flag("dead", false)).blend(0.1);
    }
    g.state(AnimState::once("get_up", CLIP).speed(PACE).then("idle"))
        .transition("death", "get_up", When::flag("dead", false))
        .blend(0.1)
}

/// Where the graph of one that is seen for the first time begins.
pub(super) fn begin(g: &mut AnimGraph, unit: &Unit) {
    if g.states.iter().any(|s| s.name == "get_up") && unit.status_ids().iter().any(|s| s == "gets_up") {
        g.start = "get_up".into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fall_played_backwards_begins_where_it_ended() {
        let track = Vec3Track { times: vec![0., 0.3, 1.].into(), values: vec![Vec3::Y, Vec3::X, Vec3::ZERO].into() };
        let channels = vec![engine::anim::JointChannels { translation: Some(track), ..Default::default() }];
        let up = backwards(&AnimationClip { name: "falls back".into(), duration: 1.2, channels: channels.into() });
        let t = up.channels[0].translation.as_ref().unwrap();
        assert_eq!(t.values.to_vec(), [Vec3::ZERO, Vec3::X, Vec3::Y]);
        assert!(t.times.iter().zip([0.2, 0.9, 1.2]).all(|(a, b)| (a - b).abs() < 1e-6), "{:?}", t.times.to_vec());
    }
}
