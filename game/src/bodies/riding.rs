//! Shared horse clips and a fitted rider. Both graphs run from the same
//! speed and gait switches. Only the player's physics body travels.
mod tack;
use super::{bad, PlayerRig};
use engine::anim::{sample_joint_matrices, AnimationClip, JointChannels, QuatTrack, Vec3Track};
use engine::prelude::*;
use std::path::Path;
use std::sync::{Arc, OnceLock};

const GAITS: [&str; 3] = ["seat", "ride_walk", "ride_trot"];

struct Gait {
    duration: f32,
    times: Vec<f32>,
    back: Vec<Vec3>,
    speed: f32,
}

struct Horse {
    model: Arc<AnimatedModel>,
    gaits: Vec<Gait>,
    graph: AnimGraph,
}

fn joint(m: &AnimatedModel, name: &str) -> EngineResult<usize> {
    m.skeleton
        .joint_index(name)
        .ok_or_else(|| bad(format!("Riding needs joint {name}")))
}

impl Horse {
    fn load(root: &Path) -> EngineResult<Self> {
        let dir = super::assets(root).join("wildmesh3d");
        let mut m = crate::character::load_model(dir.join("horse.glb"), &dir)?;
        let root = joint(&m, "root")?;
        let spine = joint(&m, "spine_03")?;
        let mut gaits = vec![];
        for (i, name) in ["Idle", "G0_Walk", "G1_Trot"].iter().enumerate() {
            let k = m
                .clips
                .iter()
                .position(|c| c.name == *name)
                .ok_or_else(|| bad(format!("Missing {name}")))?;
            let c = &mut m.clips[k];
            c.name = GAITS[i].into();
            let duration = c.duration;
            // WildMesh's locomotion is authored with displacement and the
            // walk starts part-way up the track. Preserve vertical travel.
            let t = c.channels[root]
                .translation
                .as_mut()
                .ok_or_else(|| bad("Missing horse root track"))?;
            let travel = t.values.last().unwrap().distance(t.values[0]);
            for v in &mut t.values {
                v.x = 0.;
                v.y = 0.;
            }
            let n = (duration * 24.).ceil() as usize;
            let times: Vec<_> = (0..=n).map(|j| duration * j as f32 / n as f32).collect();
            let back = times
                .iter()
                .map(|&time| {
                    let pose = sample_joint_matrices(&m, k, time);
                    let bone = pose[spine] * m.skeleton.inverse_bind[spine].inverse();
                    bone.w_axis.truncate() + Vec3::new(0., 0.285, -0.045)
                })
                .collect();
            gaits.push(Gait {
                duration,
                times,
                back,
                speed: travel / duration,
            });
        }
        tack::add(&mut m)?;
        let graph = states(AnimGraph::new(GAITS[0]), &gaits, false);
        graph.validate(&m)?;
        Ok(Self {
            model: Arc::new(m),
            graph,
            gaits,
        })
    }
}

fn states(mut g: AnimGraph, gaits: &[Gait], rider: bool) -> AnimGraph {
    for (i, name) in GAITS.into_iter().enumerate() {
        let mut state = AnimState::looped(name, name);
        if i != 0 {
            state = state.match_speed("stride", gaits[i].speed);
        }
        g = g
            .state(state)
            .transition_any(name, When::flag(name, true))
            .blend(0.13);
        if rider {
            g = g
                .transition(name, "idle", When::flag("mounted", false))
                .blend(0.13);
        }
    }
    g
}

pub(super) struct Saddle {
    horse: Arc<Horse>,
    scale: f32,
    lift: f32,
    entity: Option<EntityId>,
}

impl Saddle {
    pub(super) fn fit(root: &Path, m: &mut AnimatedModel) -> EngineResult<Self> {
        static HORSE: OnceLock<Result<Arc<Horse>, String>> = OnceLock::new();
        let horse = HORSE
            .get_or_init(|| Horse::load(root).map(Arc::new).map_err(|e| e.to_string()))
            .as_ref()
            .map_err(bad)?
            .clone();
        let pelvis = joint(m, "pelvis")?;
        let rest = |j: usize| m.skeleton.inverse_bind[j].inverse();
        let hip = rest(pelvis).w_axis.truncate();
        // Keep the seat and the knees in proportion across the different
        // character bases. Entity scale then applies equally to both meshes.
        let scale = rest(joint(m, "head")?).w_axis.y / 1.82;
        let parent = m.skeleton.parents[pelvis]
            .map(rest)
            .unwrap_or(m.skeleton.root_transforms[pelvis]);
        let to_parent = parent.inverse();
        let pose = riding_pose(m)?;
        let lift = horse.gaits[0].back[0].y * scale - hip.y;
        for (name, gait) in GAITS.into_iter().zip(&horse.gaits) {
            let mut channels = pose.clone();
            if name == "ride_trot" {
                // Fold forward slightly from the lower back and absorb the
                // vertical impulse instead of locking the upper body upright.
                let spine = joint(m, "spine_01")?;
                let (_, rest_q, _) = rest(spine).to_scale_rotation_translation();
                let axis = rest_q.normalize().inverse() * Vec3::X;
                let center = gait.back.iter().map(|p| p.y).sum::<f32>() / gait.back.len() as f32;
                channels[spine].rotation = Some(QuatTrack {
                    times: gait.times.clone(),
                    values: gait
                        .back
                        .iter()
                        .map(|p| {
                            let bend = 0.09 + (p.y - center) * 0.85;
                            m.bind_local[spine].1 * Quat::from_axis_angle(axis, bend)
                        })
                        .collect(),
                });
            }
            channels[pelvis].translation = Some(Vec3Track {
                times: gait.times.clone(),
                values: gait
                    .back
                    .iter()
                    .map(|&v| to_parent.transform_point3(v * scale))
                    .collect(),
            });
            m.clips.push(AnimationClip {
                name: name.into(),
                duration: gait.duration,
                channels,
            });
        }
        Ok(Self {
            horse,
            scale,
            lift,
            entity: None,
        })
    }

    pub(super) fn states(&self, g: AnimGraph) -> AnimGraph {
        states(g, &self.horse.gaits, true)
    }
}

/// Bend the limbs in body space, then express each change in its
/// parent's frame. Preserve the bind lengths, toe direction and hand roll.
fn riding_pose(m: &AnimatedModel) -> EngineResult<Vec<JointChannels>> {
    let mut channels = vec![JointChannels::default(); m.bind_local.len()];
    let pos = |i: usize| m.skeleton.inverse_bind[i].inverse().w_axis.truncate();
    for (side, sign) in [("l", 1.), ("r", -1.)] {
        let mut inherited = Quat::IDENTITY;
        for (part, child, x, y, z) in [
            ("thigh", "calf", 0.48, -0.55, 0.68),
            ("calf", "foot", -0.07, -0.96, -0.26),
            ("foot", "ball", 0.15, -0.45, 0.88),
            ("upperarm", "lowerarm", 0.19, -0.93, 0.31),
            ("lowerarm", "hand", -0.34, 0.04, 0.94),
        ] {
            if part == "upperarm" {
                inherited = Quat::IDENTITY;
            }
            let i = joint(m, &format!("{part}_{side}"))?;
            let j = joint(m, &format!("{child}_{side}"))?;
            let dir = Vec3::new(sign * x, y, z).normalize();
            let delta = Quat::from_rotation_arc((pos(j) - pos(i)).normalize(), dir);
            let global = m.skeleton.inverse_bind[i]
                .inverse()
                .to_scale_rotation_translation()
                .1
                .normalize();
            let parent = global * m.bind_local[i].1.inverse();
            let local = (parent.inverse() * inherited.inverse() * delta * global).normalize();
            channels[i].rotation = Some(QuatTrack {
                times: vec![0.],
                values: vec![local],
            });
            inherited = delta;
        }
    }
    Ok(channels)
}

impl PlayerRig {
    pub fn saddle_lift(&self, scale: f32) -> f32 {
        if self.saddle.entity.is_some() {
            self.saddle.lift * scale
        } else {
            0.
        }
    }

    pub fn clear_mount(&mut self, world: &mut World) {
        if let Some(id) = self.saddle.entity.take() {
            world.despawn(id);
        }
    }

    /// The local and remote bodies both use this after their movement
    /// transform has been set. The capsule stays at hoof level.
    pub fn ride(
        &mut self,
        world: &mut World,
        body: EntityId,
        mounted: bool,
        speed: f32,
    ) -> EngineResult<()> {
        if !mounted && self.saddle.entity.is_none() {
            return Ok(());
        }
        world.set_anim_flag(body, "mounted", mounted)?;
        if !mounted {
            self.clear_mount(world);
            world.set_foot_ik(body, Some(FootIk::default()))?;
            for name in GAITS {
                world.set_anim_flag(body, name, false)?;
            }
            return Ok(());
        }
        let mut place = crate::held::place_of(world.world_transform(body)?);
        place.scale *= self.saddle.scale;
        let id = if let Some(id) = self.saddle.entity {
            world.set_place(id, place)?;
            id
        } else {
            let horse = &self.saddle.horse;
            let id = world.spawn_animated_shared(horse.model.clone(), place)?;
            world.set_anim_graph(id, horse.graph.clone())?;
            world.set_foot_ik(body, None)?;
            self.saddle.entity = Some(id);
            id
        };
        let stride = speed / place.scale;
        let gait = if stride < 0.25 {
            0
        } else if stride < 2.3 {
            1
        } else {
            2
        };
        for e in [body, id] {
            world.set_anim_value(e, "stride", stride)?;
            for (i, name) in GAITS.iter().enumerate() {
                world.set_anim_flag(e, name, i == gait)?;
            }
        }
        Ok(())
    }
}
