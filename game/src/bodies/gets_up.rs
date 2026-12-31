//! Getting up off the ground: whoever lay in a grave or in the ash (`gets_up` of a nest,
//! host_nests.rs), and whoever is raised after it fell. The clip is the body's own fall,
//! played backwards, so every body that shares its moves has one. The fight holds it still
//! meanwhile (`gets_up` in data/ai.json `nests`). A body on more legs than two, or on none,
//! does not lie in the ground but under it: it digs itself out ([`digs_out`]).
use super::*;
use engine::anim::{AnimationClip, QuatTrack, Vec3Track};
use solvane_rules::fight::Unit;

const CLIP: &str = "gets up";
const DIGS: &str = "digs out";
/// As long as the fight holds it (`gets_up` in data/ai.json).
const DIGS_S: f32 = 1.6;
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

/// Up through the ground in three heaves, shaking the earth off: `idle` begun `deep` metres
/// under its place (in the model's own metres).
fn digs_out(model: &AnimatedModel, idle: &AnimationClip, deep: f32) -> AnimationClip {
    // (share of the time, how much of it is still under, how far it leans)
    const HEAVES: [(f32, f32, f32); 9] = [
        (0.0, 1.0, 0.0), (0.14, 0.72, 5.0), (0.26, 0.78, -3.0), (0.42, 0.42, -7.0), (0.54, 0.47, 4.0),
        (0.72, 0.06, 6.0), (0.82, -0.05, -4.0), (0.92, 0.02, 2.0), (1.0, 0.0, 0.0),
    ];
    let mut channels = idle.channels.to_vec();
    let bones = &model.skeleton;
    for j in (0..channels.len()).filter(|j| bones.parents[*j].is_none()) {
        let (at, turn, _) = model.bind_local[j];
        let first = |t: &Option<Vec3Track>| t.as_ref().and_then(|t| t.values.first().copied()).unwrap_or(at);
        let stands = first(&channels[j].translation);
        let faces = channels[j].rotation.as_ref().and_then(|t| t.values.first().copied()).unwrap_or(turn);
        // Up and ahead as the bone's own parent has them.
        let into = bones.root_transforms[j].inverse();
        let (up, ahead) = (into.transform_vector3(Vec3::Y), into.transform_vector3(Vec3::Z).normalize_or_zero());
        let times: Vec<f32> = HEAVES.iter().map(|h| h.0 * DIGS_S).collect();
        channels[j].translation = Some(Vec3Track {
            times: times.clone().into(),
            values: HEAVES.iter().map(|h| stands - up * deep * h.1).collect::<Vec<_>>().into(),
        });
        channels[j].rotation = Some(QuatTrack {
            times: times.into(),
            values: HEAVES.iter().map(|h| Quat::from_axis_angle(ahead, h.2.to_radians()) * faces).collect::<Vec<_>>().into(),
        });
    }
    AnimationClip { name: DIGS.into(), duration: DIGS_S, channels: channels.into() }
}

/// Teaches a body on two legs to get up again from how it falls on its back, and any other to
/// come up out of the ground. `high`: how high it stands, in its own metres. One whose file has
/// a clip of its own for it (an old bear asleep) keeps that.
pub(super) fn teach(model: &mut AnimatedModel, rig: &LifeRig, deaths: &[(Vec3, String)], idle: &str, high: f32) {
    if model.find_clip(CLIP).is_some() {
        return;
    }
    if !matches!(rig.plan(), BodyPlan::Biped | BodyPlan::Floating) {
        if let Some(idle) = model.find_clip(idle) {
            let up = digs_out(model, idle, high * 1.05);
            model.clips.push(up);
        }
        return;
    }
    let fall = deaths.first().and_then(|(_, c)| model.find_clip(c)).filter(|_| rig.plan() == BodyPlan::Biped);
    if let Some(up) = fall.map(backwards) {
        model.clips.push(up);
    }
}

pub(super) fn install(mut g: AnimGraph, model: &AnimatedModel) -> AnimGraph {
    if model.find_clip(DIGS).is_some() {
        g = g.state(AnimState::once("dig_out", DIGS).then("idle"));
    }
    if model.find_clip(CLIP).is_none() {
        return g.transition("death", "idle", When::flag("dead", false)).blend(0.1);
    }
    g.state(AnimState::once("get_up", CLIP).speed(PACE).then("idle"))
        .transition("death", "get_up", When::flag("dead", false))
        .blend(0.1)
}

/// A new body begins right in its first clip. (Blended in from the stand its file begins with, one
/// that digs itself out stood there first and then sank.)
pub fn first_seen(world: &mut World, entity: EntityId, graph: AnimGraph) -> EngineResult<()> {
    let blend = world.animated_entity(entity)?.animator().blend_time();
    world.set_animation_blend(entity, 0.0)?;
    world.set_anim_graph(entity, graph)?;
    world.set_animation_blend(entity, blend)
}

/// Where the graph of one that is seen for the first time begins.
pub(super) fn begin(g: &mut AnimGraph, unit: &Unit) {
    if !unit.status_ids().iter().any(|s| s == "gets_up") {
        return;
    }
    if let Some(up) = g.states.iter().find(|s| s.name == "get_up" || s.name == "dig_out") {
        g.start = up.name.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::anim::Skeleton;

    #[test]
    fn one_that_digs_itself_out_begins_under_the_ground_and_ends_on_it() {
        // An armature that lies on its side, as Blender's do.
        let lies = Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        let model = AnimatedModel {
            meshes: vec![],
            skeleton: Skeleton {
                joint_names: vec!["root".into(), "leg".into()],
                parents: vec![None, Some(0)],
                inverse_bind: vec![Mat4::IDENTITY; 2],
                joint_node_indices: vec![0, 1],
                root_transforms: vec![lies; 2],
            },
            bind_local: vec![(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE); 2],
            clips: vec![],
            morph_targets: vec![],
            colliders: vec![],
            cloth: None,
        };
        let idle = AnimationClip { name: "Idle".into(), duration: 3., channels: vec![Default::default(); 2].into() };
        let up = digs_out(&model, &idle, 2.);
        let t = up.channels[0].translation.as_ref().unwrap();
        let height = |v: &Vec3| lies.transform_vector3(*v).y;
        assert!((height(&t.values[0]) + 2.).abs() < 1e-5 && height(t.values.last().unwrap()).abs() < 1e-5);
        assert!(up.channels[1].translation.is_none(), "only the root moves");
    }

    /// The real beasts that break out of the ground: nothing of one shows at first, and it ends on its feet.
    #[test]
    #[ignore = "slow: loads creature models"]
    fn a_real_beast_begins_all_under_the_ground() {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let (dir, licensed) = (solvane_base::repo::game().join("assets/creatures"), solvane_base::repo::assets());
        for id in ["great-borer"] {
            let m = CreatureModels::load_one(&dir, &licensed, &looks, id).unwrap();
            let k = m.model.clips.iter().position(|c| c.name == DIGS).unwrap();
            let top = |s: f32| {
                let mats = engine::anim::sample_joint_matrices(&m.model, k, s);
                let at = |mesh: &engine::anim::SkinMesh, i: usize| -> f32 {
                    let (p, js, ws) = (mesh.positions[i], mesh.joints[i], mesh.weights[i]);
                    (0..4).map(|n| mats[js[n] as usize].transform_point3(p) * ws[n]).sum::<Vec3>().y
                };
                m.model.meshes.iter().flat_map(|mesh| (0..mesh.positions.len()).map(move |i| at(mesh, i))).fold(f32::MIN, f32::max)
            };
            assert!(top(0.0) < 0.02, "{id} shows {} m", top(0.0));
            let mut models = CreatureModels { looks: looks.clone(), models: Default::default() };
            models.models.insert(id.into(), m);
            let mut g = models.graph_with(id, false);
            g.start = "dig_out".into();
            let mut world = World::new();
            let e = world.spawn_animated_shared(models.models[id].model.clone(), Place::default()).unwrap();
            first_seen(&mut world, e, g).unwrap();
            let mut root = || {
                world.tick_animations(0.1);
                world.animated_entity(e).unwrap().animator().joint_matrices()[0].transform_point3(Vec3::ZERO).y
            };
            let way: Vec<f32> = (0..20).map(|_| root()).collect();
            assert!(way[0] < -0.6 && way[19].abs() < 0.1, "{id} stands there first: {way:?}");
        }
    }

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
