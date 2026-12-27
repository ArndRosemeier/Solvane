//! Linen ties for the abbey and the estate. Both tails share one draw and one woven map.
//! Each bay plays a different phase of the same draft. Bake joint rotations
//! once so the strips bend without stretching or rebuilding a mesh each frame.
use engine::{
    anim::{JointChannels, QuatTrack, Skeleton, SkinMesh},
    glam::Vec4,
    prelude::*,
    AlbedoMap, AnimationClip, MaterialMaps, SurfaceLook,
};
use std::f32::consts::TAU;

const LINKS: usize = 12;
const ACROSS: usize = 10;
const PERIOD: f32 = 9.;
const KEYS: usize = 144;
const TAILS: [(f32, f32); 2] = [(-1., 1.29), (1., 1.72)];

pub(super) enum Dye {
    Indigo,
    Madder,
}

#[derive(engine_shelf::Keep)]
pub(super) struct Ties {
    model: AnimatedModel,
    rings: Vec<Place>,
}

impl Ties {
    pub(super) fn new(dye: Dye) -> Self {
        Self {
            model: model(dye),
            rings: Vec::new(),
        }
    }

    pub(super) fn pin(&mut self, place: Place) {
        self.model.clips.push(clip(self.rings.len()));
        self.rings.push(place);
    }

    pub(super) fn spawn(self, world: &mut World) -> EngineResult<()> {
        let model = std::sync::Arc::new(self.model);
        for (place, clip) in self.rings.into_iter().zip(&model.clips) {
            let id = world.spawn_animated_shared(model.clone(), place)?;
            world.play_animation(id, &clip.name)?;
        }
        Ok(())
    }
}

// The squall reaches the next arch a little later. A slack interval lets
// gravity draw the hem down before the next gust. Fine ripples travel faster.
fn bend(phase: f32, bay: f32, side: f32, t: f32) -> Quat {
    let wind = phase - bay * 0.41;
    let wave = wind - t * (0.54 + 0.08 * side);
    let gust = 0.5 + 0.32 * (2. * wave).sin() + 0.18 * (3. * wave + 1.2).sin();
    let ripple = 8. * wave - 4.1 * t + side * 1.3 + bay;
    let lift = 0.23 + 0.56 * gust - 0.17 * t
        + t * (0.16 * ripple.sin() + 0.06 * (13. * wave + side).cos());
    let spread =
        side * (0.36 - 0.11 * t) + 0.12 * (3. * wave).cos() + 0.09 * t * (ripple * 0.5).sin();
    let twist = side * 0.33 + t * (0.48 * (4. * wave + side).sin() + 0.31 * ripple.cos());
    Quat::from_rotation_z(-lift) * Quat::from_rotation_x(-spread) * Quat::from_rotation_y(twist)
}

fn clip(index: usize) -> AnimationClip {
    let mut channels = vec![JointChannels::default(); 2 * LINKS];
    for (tail, (side, _)) in TAILS.into_iter().enumerate() {
        for key in 0..=KEYS {
            let phase = TAU * (key % KEYS) as f32 / KEYS as f32;
            let mut parent = Quat::IDENTITY;
            for j in 0..LINKS {
                let t = j as f32 / (LINKS - 1) as f32;
                let q = bend(phase, index as f32, side, t);
                let track = channels[tail * LINKS + j]
                    .rotation
                    .get_or_insert_with(|| QuatTrack {
                        times: (0..=KEYS)
                            .map(|k| PERIOD * k as f32 / KEYS as f32)
                            .collect(),
                        values: Vec::with_capacity(KEYS + 1).into(),
                    });
                track.values.push(parent.conjugate() * q);
                parent = q;
            }
        }
    }
    AnimationClip {
        name: format!("draft_{index}"),
        duration: PERIOD,
        channels: channels.into(),
    }
}

fn linen(color: Dye) -> AlbedoMap {
    let (cloth, border, hem) = match color {
        Dye::Indigo => ([37, 76, 115], [162, 191, 192], [146, 174, 178]),
        Dye::Madder => ([149, 32, 24], [97, 21, 17], [107, 28, 17]),
    };
    let mut rgba = Vec::with_capacity(96 * 384 * 4);
    for y in 0..384 {
        for x in 0..96 {
            let edge = x.min(95 - x);
            let dye = match edge {
                1..=4 | 9 if y > 12 => border,
                6..=7 if y % 8 < 6 => [177, 139, 77],
                _ if y > 375 => hem,
                _ => cloth,
            };
            let thread = (x * 37 + y * 81 + x * y * 13) % 17 - 8 + (x + y) % 2 * 8;
            rgba.extend(dye.map(|c| (c + thread) as u8));
            rgba.push(255);
        }
    }
    AlbedoMap {
        width: 96,
        height: 384,
        rgba: rgba.into(),
    }
}

fn model(dye: Dye) -> AnimatedModel {
    let mut mesh = SkinMesh {
        positions: Default::default(),
        normals: Default::default(),
        colors: Default::default(),
        uvs: Default::default(),
        joints: Default::default(),
        weights: Default::default(),
        indices: Default::default(),
        double_sided: true,
        albedo: Some(linen(dye)),
        maps: MaterialMaps {
            roughness: 0.92,
            look: SurfaceLook::cloth([0.09, 0.12, 0.14]),
            ..Default::default()
        },
        material: "quarantine_linen".into(),
        morphs: vec![],
        push: Default::default(),
    };
    let n = 2 * LINKS;
    let mut skeleton = Skeleton {
        joint_names: (0..n).map(|i| format!("tie_{i}")).collect(),
        parents: vec![],
        inverse_bind: vec![],
        joint_node_indices: (0..n).collect(),
        root_transforms: vec![Mat4::IDENTITY; n],
    };
    let mut bind_local = vec![];
    for (tail, (side, length)) in TAILS.into_iter().enumerate() {
        let start = tail * LINKS;
        let root = Vec3::Z * (side * 0.015);
        let step = Vec3::NEG_Y * (length / LINKS as f32);
        for j in 0..LINKS {
            skeleton.parents.push(j.checked_sub(1).map(|p| start + p));
            skeleton
                .inverse_bind
                .push(Mat4::from_translation(-root - step * j as f32));
            bind_local.push((if j == 0 { root } else { step }, Quat::IDENTITY, Vec3::ONE));
        }
        // Tightly gathered at the ring, rolled along the length. Smooth
        // normals follow the folds across the width, even on the reverse.
        for row in 0..=2 * LINKS {
            let t = row as f32 / (2 * LINKS) as f32;
            let width = 0.022 + 0.30 * (1. - (1. - t).powi(3));
            let j = (row / 2).min(LINKS - 1);
            let next = (j + 1).min(LINKS - 1);
            let blend = (row % 2) as f32 * 0.5;
            for col in 0..=ACROSS {
                let u = col as f32 / ACROSS as f32;
                let roll = (u * 1.6 + t * 0.42) * TAU;
                let hem = t.powi(9) * (0.06 * (u - 0.5) + 0.008 * (24. * u).sin());
                let p = Vec3::new(0.048 * width * roll.sin(), hem, width * (u - 0.5));
                mesh.positions.push(root + step * (row as f32 * 0.5) + p);
                mesh.normals
                    .push(Vec3::new(1., 0., -0.048 * TAU * 1.6 * roll.cos()).normalize());
                mesh.colors.push(Vec4::ONE);
                mesh.uvs.push([u, t]);
                mesh.joints
                    .push([(start + j) as u16, (start + next) as u16, 0, 0]);
                mesh.weights.push([1. - blend, blend, 0., 0.]);
                if row > 0 && col > 0 {
                    let d = mesh.positions.len() as u32 - 1;
                    let b = d - (ACROSS + 1) as u32;
                    mesh.indices.extend([b - 1, b, d, b - 1, d, d - 1]);
                }
            }
        }
    }
    AnimatedModel {
        skeleton,
        meshes: vec![mesh],
        clips: vec![],
        bind_local,
        morph_targets: vec![],
        colliders: vec![],
        cloth: None,
    }
}

#[test]
fn the_draft_travels_but_the_knots_stay_put() {
    use engine::anim::sample_joint_matrices;
    let mut ties = Ties::new(Dye::Indigo);
    for bay in 0..5 {
        ties.pin(Place::new(0., 0., 5.5 * bay as f32));
    }
    let m = &ties.model;
    let mut last = None;
    for bay in 0..5 {
        let pose = |t| sample_joint_matrices(m, bay, t);
        let start = pose(0.);
        for (a, b) in start.iter().zip(pose(PERIOD)) {
            assert!(a.abs_diff_eq(b, 1e-5), "visible loop seam");
        }
        for (tail, (side, length)) in TAILS.into_iter().enumerate() {
            let base = tail * LINKS;
            let root = Vec3::Z * (side * 0.015);
            let hem = root - Vec3::Y * length;
            let tip = |joints: &[Mat4]| joints[base + LINKS - 1].transform_point3(hem);
            let first = tip(&start);
            if tail == 1 {
                if let Some(prev) = last {
                    assert!(first.distance(prev) > 0.02, "neighbouring bays in lockstep");
                }
                last = Some(first);
            }
            let mut travel = 0.0_f32;
            for k in 0..24 {
                let joints = pose(PERIOD * k as f32 / 24.);
                assert!(joints[base].transform_point3(root).distance(root) < 1e-5);
                let mut p = root;
                for j in 0..LINKS {
                    let step = length / LINKS as f32;
                    let q =
                        joints[base + j].transform_point3(root - Vec3::Y * step * (j + 1) as f32);
                    assert!((p.distance(q) - step).abs() < 1e-5, "stretched linen");
                    p = q;
                }
                travel = travel.max(first.distance(tip(&joints)));
            }
            assert!(travel > 0.2, "rigid tail");
        }
    }
}
