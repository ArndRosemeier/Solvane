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
    let item = |id: &str| Wear {
        trim: None,
        id: id.into(),
        colour: None,
    };
    let tunic = item("med-tunic");
    assert!(exposed(std::slice::from_ref(&tunic)));
    assert!(!exposed(&[item("med-jerkin"), tunic]));
    assert!(!exposed(&[item("wizard-robe")]));
    assert!(swings("med-jerkin") && swings("med-hauberk") && !swings("med-cuirass"));
}
