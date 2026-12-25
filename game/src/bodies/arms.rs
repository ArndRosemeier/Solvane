//! Real weapons in the hands of our own creatures. Their models come with a
//! weapon moulded to the hand; [`disarm`] cuts it away and says where the hand
//! held it, so any weapon of the game can hang there by its grip mark, or none.
use actors_core::grip::GripMark;
use engine::prelude::*;
use std::sync::Arc;

/// Where a creature's hand holds a weapon.
#[derive(Clone, Debug, PartialEq)]
pub struct Grip {
    /// The joint the weapon hangs on.
    pub bone: String,
    /// The fist in that joint's space: +Y up the handle to the business end,
    /// +Z the way the leading edge looks.
    pub fist: Mat4,
}

/// How a creature takes the game's own weapons in hand.
pub struct Hands {
    pub grip: Grip,
    /// How big a weapon is in this hand, against a man's.
    pub size: f32,
    /// The body with an empty fist, moving as its kind does with a weapon.
    pub armed: Arc<AnimatedModel>,
    /// The body that came without one: it stands and strikes bare-handed.
    pub bare: Box<super::CreatureModel>,
}

/// How tall the bearer is that the weapons are made for (metres).
pub(super) const MAN_M: f32 = 1.8;

/// Joints a model's moulded weapon hangs on.
const WEAPONS: [&str; 7] = ["sword", "blade", "cleaver", "axe", "spear", "club", "staff"];

/// How a creature's hand holds a weapon, and the model without it. `None` for
/// a model that has none. Teach the body its moves before this: they go by the
/// moulded weapon to know where the hand points one.
pub fn disarm(model: &mut AnimatedModel) -> Option<Grip> {
    let sk = &model.skeleton;
    let joint = sk
        .joint_names
        .iter()
        .position(|n| WEAPONS.contains(&n.as_str()))?;
    let handle = Handle::of(model, joint)?;
    let grip = Grip {
        bone: sk.joint_names[joint].clone(),
        fist: sk.inverse_bind[joint] * handle.fist(),
    };
    for m in &mut model.meshes {
        let on: Vec<bool> = (m
            .positions
            .iter()
            .zip(m.joints.iter())
            .zip(m.weights.iter()))
        .map(|((p, js), ws)| share(js, ws, joint) > 0.5 || handle.sticks_out(*p))
        .collect();
        let kept: Vec<u32> = (m.indices.chunks_exact(3))
            .filter(|t| t.iter().filter(|&&v| on[v as usize]).count() < 2)
            .flatten()
            .copied()
            .collect();
        m.indices = kept.into();
    }
    Some(grip)
}

/// The grip of a model as it was read, and the model for one that came
/// without a weapon: nothing hangs on that joint, and it is no weapon's to
/// whoever reads the body for its moves.
pub(super) fn disarmed(model: &AnimatedModel) -> Option<(Grip, AnimatedModel)> {
    let mut bare = model.clone();
    let grip = disarm(&mut bare)?;
    let joint = bare.skeleton.joint_index(&grip.bone)?;
    bare.skeleton.joint_names[joint] = "finger_empty".into();
    Some((grip, bare))
}

/// How much of a vertex hangs on `joint`.
fn share(js: &[u16; 4], ws: &[f32; 4], joint: usize) -> f32 {
    js.iter()
        .zip(ws)
        .filter(|(&j, _)| j as usize == joint)
        .map(|(_, w)| w)
        .sum()
}

/// Half a fist, as a share of the body's height.
const HALF_FIST: f32 = 0.03;

/// The handle of a moulded weapon, in the model's space at rest.
struct Handle {
    /// The middle of the fist round it.
    fist: Vec3,
    /// To the business end.
    axis: Vec3,
    /// The way the leading edge looks.
    edge: Vec3,
    radius: f32,
    half_fist: f32,
}

impl Handle {
    fn of(model: &AnimatedModel, joint: usize) -> Option<Self> {
        let sk = &model.skeleton;
        let hand = sk.parents[joint]?;
        let at = |j: usize| sk.inverse_bind[j].inverse().w_axis.truncate();
        // What is the weapon's alone, and what is the hand's.
        let (mut own, mut palm) = (Vec::new(), Vec::new());
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for m in &model.meshes {
            for ((p, js), ws) in m
                .positions
                .iter()
                .zip(m.joints.iter())
                .zip(m.weights.iter())
            {
                (low, high) = (low.min(p.y), high.max(p.y));
                if share(js, ws, joint) > 0.9 {
                    own.push(*p);
                } else if share(js, ws, hand) > 0.6 {
                    palm.push(*p);
                }
            }
        }
        let mean = |v: &[Vec3]| v.iter().sum::<Vec3>() / v.len().max(1) as f32;
        // The fist, without the stumps that hang on the hand with it.
        let mut fist = if palm.is_empty() {
            at(hand)
        } else {
            mean(&palm)
        };
        for _ in 0..4 {
            palm.sort_by(|a, b| {
                a.distance_squared(fist)
                    .total_cmp(&b.distance_squared(fist))
            });
            fist = palm
                .get(..palm.len().div_ceil(2))
                .filter(|v| !v.is_empty())
                .map_or(fist, mean);
        }
        // From there to the far end.
        own.sort_by(|a, b| {
            b.distance_squared(fist)
                .total_cmp(&a.distance_squared(fist))
        });
        let axis = (mean(own.get(..own.len().div_ceil(5))?) - fist).try_normalize()?;
        // How thick it is next to the hand.
        let mut near: Vec<(f32, f32)> = own
            .iter()
            .map(|&p| {
                (
                    (p - fist).dot(axis).abs(),
                    (p - fist).reject_from_normalized(axis).length(),
                )
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate((near.len() / 6).max(8));
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        let radius = near.get(near.len() / 2)?.1;
        // The leading edge looks the way the knuckles do: on from the forearm.
        let ahead = at(hand) - at(sk.parents[hand]?);
        let edge = ahead.reject_from_normalized(axis).try_normalize()?;
        Some(Self {
            fist,
            axis,
            edge,
            radius,
            half_fist: HALF_FIST * (high - low),
        })
    }

    fn fist(&self) -> Mat4 {
        let x = self.axis.cross(self.edge);
        Mat4::from_cols(
            x.extend(0.0),
            self.axis.extend(0.0),
            self.edge.extend(0.0),
            self.fist.extend(1.0),
        )
    }

    /// Whether a point lies on the handle outside the fist: a pommel or a
    /// shaft's foot that hangs on the hand or the forearm.
    fn sticks_out(&self, p: Vec3) -> bool {
        let to = p - self.fist;
        let along = to.dot(self.axis).abs();
        along > self.half_fist
            && along < 8.0 * self.half_fist
            && to.reject_from_normalized(self.axis).length() < 1.6 * self.radius
    }
}

impl Grip {
    /// Where a weapon with its `grip` mark goes on [`Grip::bone`], drawn at `size`.
    pub fn hang(&self, mark: &GripMark, size: f32) -> Mat4 {
        let v = |a: [f64; 3]| Vec3::new(a[0] as f32, a[1] as f32, a[2] as f32);
        let (y, z) = (v(mark.axis).normalize(), v(mark.edge).normalize());
        let mark = Mat4::from_cols(
            y.cross(z).extend(0.0),
            y.extend(0.0),
            z.extend(0.0),
            v(mark.point).extend(1.0),
        );
        self.fist * Mat4::from_scale(Vec3::splat(size)) * mark.inverse()
    }
}
