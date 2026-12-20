//! Free tunic fit. The numbers are fractions of the bind-pose thigh,
//! checked offline by starter_leggings_stay_covered. Never run the
//! animation sweep on the game thread or infer fit from class or gear tint.
use super::{AnimatedModel, EngineResult, Path, Wear};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Clone, Copy, Deserialize)]
pub(super) struct Fit {
    lift: f32,
    band: f32,
    /// Front-to-back rise per metre of depth, fading to zero at the belt.
    #[serde(default)]
    slope: f32,
}

fn profiles() -> &'static BTreeMap<String, Fit> {
    static TABLE: OnceLock<BTreeMap<String, Fit>> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/looks/tunic.json"))
            .expect("checked tunic profiles")
    })
}

#[derive(Deserialize)]
struct Skirts {
    swing: Vec<String>,
}

/// Whether a player's garment `id` has a skirt that swings as cloth
/// (`data/looks/skirts.json`): fitted, the thigh comes through it in a stride.
pub(super) fn swings(id: &str) -> bool {
    static SWING: OnceLock<Vec<String>> = OnceLock::new();
    SWING
        .get_or_init(|| {
            serde_json::from_str::<Skirts>(include_str!("../../../data/looks/skirts.json"))
                .expect("checked skirts")
                .swing
        })
        .iter()
        .any(|s| s == id)
}

pub(super) fn exposed(wear: &[Wear]) -> bool {
    wear.iter().any(|w| w.id == "med-tunic") && !wear.iter().any(|w| w.id == "med-jerkin")
}

impl Fit {
    pub(super) fn for_export(dir: &Path) -> Self {
        dir.parent()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .and_then(|id| profiles().get(id))
            .copied()
            .unwrap_or(Self {
                lift: 0.30,
                band: 0.85,
                slope: 0.,
            })
    }

    // Mutate only via Closet::dress_layered, before Engine computes
    // permanent crossing cuts in the hose. Keep the layered source intact.
    pub(super) fn prepare(
        self,
        body: &AnimatedModel,
        source: &AnimatedModel,
    ) -> EngineResult<AnimatedModel> {
        let f = crate::physique::frame(body)?;
        let thigh = f.hip_y - f.knee_y;
        let mut tunic = source.clone();
        let lift = self.lift * thigh;
        let band = self.band * thigh;
        for mesh in &mut tunic.meshes {
            let low = mesh
                .positions
                .iter()
                .map(|p| p.y)
                .fold(f32::INFINITY, f32::min);
            for (i, p) in mesh.positions.iter_mut().enumerate() {
                let amount = (1. - (p.y - low) / band).clamp(0., 1.);
                if amount > 0. {
                    p.y += amount * lift;
                    p.y += p.z * self.slope * amount;
                    // Inverse transpose of the local stretch and shear.
                    let stretch = 1. - (lift + p.z * self.slope) / band;
                    if stretch <= 0. {
                        return Err(engine::prelude::EngineError::InvalidValue(
                            "tunic hem would invert".into(),
                        ));
                    }
                    if let Some(n) = mesh.normals.get_mut(i) {
                        n.y /= stretch;
                        n.z -= self.slope * amount * n.y;
                        *n = n.normalize_or_zero();
                    }
                }
            }
        }
        Ok(tunic)
    }
}

#[test]
fn every_player_export_has_a_non_inverting_fit() {
    use crate::character::PEOPLES;
    assert_eq!(profiles().len(), PEOPLES.len() * 2);
    for people in PEOPLES {
        for body in ["m", "f"] {
            let id = format!("{people}-{body}");
            let fit = profiles()[&id];
            assert!(
                0. < fit.lift && fit.lift < fit.band && fit.band <= 1. && fit.slope.abs() < 1.,
                "{id}"
            );
        }
    }
    let item = |id: &str| Wear::plain(id.into(), None);
    let tunic = item("med-tunic");
    assert!(exposed(std::slice::from_ref(&tunic)));
    assert!(!exposed(&[item("med-jerkin"), tunic]));
    assert!(!exposed(&[item("wizard-robe")]));
    assert!(swings("med-jerkin") && swings("med-hauberk") && !swings("med-cuirass"));
}

/// The export gives both thighs equal influence across the entire hem,
/// cancelling their stride. Rebalance both layers before fitting. This is
/// the pose the renderer fades to beyond cloth range and at first sight.
pub(super) fn fit_mail(model: &mut AnimatedModel) -> EngineResult<()> {
    let frame = crate::physique::frame(model)?;
    let rig = &model.skeleton;
    let joint = |name| {
        rig.joint_index(name).ok_or_else(|| {
            engine::prelude::EngineError::InvalidValue(format!("mail: missing {name}"))
        })
    };
    let (left, right, pelvis) = (joint("thigh_l")?, joint("thigh_r")?, joint("pelvis")?);
    let hip_x = rig.inverse_bind[left].inverse().w_axis.x;
    let thigh = frame.hip_y - frame.knee_y;
    if hip_x.abs() < 0.001 || thigh < 0.001 {
        return Err(engine::prelude::EngineError::InvalidValue(
            "degenerate mail rig".into(),
        ));
    }
    for mesh in &mut model.meshes {
        for (i, p) in mesh.positions.iter_mut().enumerate() {
            let drop = (frame.hip_y - p.y) / thigh;
            if drop <= 0.
                || !mesh.joints[i]
                    .iter()
                    .zip(mesh.weights[i])
                    .any(|(&j, w)| [pelvis, left, right].contains(&(j as usize)) && w > 0.)
            {
                continue;
            }
            // Share the centre seam across thighs, keep a little pelvic
            // support even at the hem so a long step doesn't split it.
            let side = (0.5 + 0.6 * p.x / hip_x).clamp(0., 1.);
            let follow = (drop * 3.5).min(0.92);
            mesh.joints[i] = [left as u16, right as u16, pelvis as u16, 0];
            mesh.weights[i] = [side * follow, (1. - side) * follow, 1. - follow, 0.];
            // Flare below the hip, with more room front to back. Apply
            // the inverse transpose to normals before cloth binding.
            let sx = 1. + 0.08 * drop;
            let sz = 1. + 0.23 * drop;
            let n = &mut mesh.normals[i];
            n.x /= sx;
            n.z /= sz;
            n.y += (0.08 * p.x * n.x + 0.23 * p.z * n.z) / thigh;
            *n = n.normalize_or_zero();
            p.x *= sx;
            p.z *= sz;
        }
    }
    Ok(())
}
