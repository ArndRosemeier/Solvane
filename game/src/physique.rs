//! Body sliders occupy a separate namespace in the saved morph map. The
//! creator animates these targets directly. For play, apply the same field
//! once to the body and every garment before fitting cloth and colliders.
use actors_core::silhouette::Frame;
use engine::{anim::MeshMorph, prelude::*};
use solvane_rules::save::Look;

pub const KEYS: [&str; 5] = [
    "body.shoulders",
    "body.chest",
    "body.waist",
    "body.hips",
    "body.thighs",
];
pub const PRESETS: [(&str, [f32; 5]); 5] = [
    ("Natural", [0.0; 5]),
    ("Lean", [-0.38, -0.52, -0.65, -0.30, -0.48]),
    ("Athletic", [0.9, 0.65, -0.52, 0.04, 0.50]),
    ("Broad", [0.96, 0.88, 0.66, 0.40, 0.72]),
    ("Curved", [-0.12, 0.40, -0.48, 0.92, 0.60]),
];

pub fn weights(look: &Look) -> [f32; 5] {
    KEYS.map(|k| {
        look.face
            .get(k)
            .copied()
            .unwrap_or_default()
            .clamp(-1.0, 1.0)
    })
}

/// Sorts looks so that those of one build come one after the other.
pub(crate) fn by_build(look: &Look) -> [i32; 5] {
    weights(look).map(|w| (w * 1000.0) as i32)
}

pub fn set(look: &mut Look, values: [f32; 5]) {
    for (key, value) in KEYS.into_iter().zip(values) {
        if value.abs() < 0.001 {
            look.face.remove(key);
        } else {
            look.face.insert(key.into(), value.clamp(-1.0, 1.0));
        }
    }
}

pub(crate) fn frame(model: &AnimatedModel) -> EngineResult<Frame> {
    let s = &model.skeleton;
    let at = |name: &str| {
        s.joint_index(name)
            .map(|i| s.inverse_bind[i].inverse().w_axis.truncate())
            .ok_or_else(|| EngineError::InvalidValue(format!("body shape: missing {name}")))
    };
    let shoulder = at("upperarm_l")?;
    Ok(Frame {
        shoulder_x: shoulder.x.abs(),
        shoulder_y: shoulder.y,
        hip_y: at("thigh_l")?.y,
        knee_y: at("calf_l")?.y,
    })
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Fit {
    frame: Frame,
    values: [f32; 5],
}
impl Fit {
    /// Whether both make the same build of one body.
    pub(crate) fn same(a: Option<Self>, b: Option<Self>) -> bool {
        a.map(|f| f.values) == b.map(|f| f.values)
    }
    pub(crate) fn for_player(model: &AnimatedModel, look: &Look) -> EngineResult<Option<Self>> {
        let values = weights(look);
        if values == [0.; 5] {
            return Ok(None);
        }
        Ok(Some(Self {
            frame: frame(model)?,
            values,
        }))
    }
    pub(crate) fn apply(&self, model: &mut AnimatedModel, garment: bool) {
        for mesh in &mut model.meshes {
            if !garment && mesh.material != "skin_body" {
                continue;
            }
            for pos in &mut mesh.positions {
                let offsets = self.frame.offsets(pos.to_array());
                for (d, w) in offsets.into_iter().zip(self.values) {
                    *pos += Vec3::from_array(d) * w;
                }
            }
        }
    }
}

/// Only the cached preview needs interactive morphs. Limit them to the
/// body and garments for which there are non-zero offsets.
pub(crate) fn preview(model: &mut AnimatedModel, garments_from: usize) -> EngineResult<()> {
    let frame = frame(model)?;
    let first = model.morph_targets.len();
    if first + KEYS.len() > engine::anim::MAX_MORPH_TARGETS {
        return Err(EngineError::InvalidValue("too many preview morphs".into()));
    }
    model.morph_targets.extend(KEYS.map(String::from));
    for (index, mesh) in model.meshes.iter_mut().enumerate() {
        if index < garments_from && mesh.material != "skin_body" {
            continue;
        }
        let mut morphs: [MeshMorph; 5] = std::array::from_fn(|i| MeshMorph {
            target: first + i,
            ..Default::default()
        });
        for (i, p) in mesh.positions.iter().enumerate() {
            for (m, d) in morphs.iter_mut().zip(frame.offsets(p.to_array())) {
                if d == [0.; 3] {
                    continue;
                }
                m.vertices.push(i as u32);
                m.positions.push(Vec3::from_array(d));
            }
        }
        mesh.morphs
            .extend(morphs.into_iter().filter(|m| !m.vertices.is_empty()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_sliders_stay_neutral_and_custom_build_survives_save() {
        let mut look:Look=serde_json::from_str(r##"{"body":"f","height_m":1.7,"face_seed":7,"face":{"jaw.width":0.2},"skin_tone":0.0,"hair_colour":"#111111","eye_colour":"#333333"}"##).unwrap();
        assert_eq!(weights(&look), [0.; 5]);
        for (_, values) in PRESETS {
            set(&mut look, values);
            let restored: Look =
                serde_json::from_str(&serde_json::to_string(&look).unwrap()).unwrap();
            assert_eq!(weights(&restored), values);
            assert_eq!(restored.face["jaw.width"], 0.2);
        }
        set(&mut look, [0.; 5]);
        assert_eq!(look.face.len(), 1);
    }
}
