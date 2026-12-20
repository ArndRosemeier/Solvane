//! Closed gauntlets enclose the hand even as the fingers curl. A nearest
//! surface test alone gets ambiguous between adjacent moving fingers.
use engine::anim::{Skeleton, SkinMesh};

fn hand_joints(rig: &Skeleton) -> Vec<bool> {
    let hands = [rig.joint_index("hand_l"), rig.joint_index("hand_r")];
    (0..rig.parents.len())
        .map(|i| {
            let mut joint = Some(i);
            while let Some(j) = joint {
                if hands.contains(&joint) {
                    return true;
                }
                joint = rig.parents[j];
            }
            false
        })
        .collect()
}

/// Only complete faces inside a single glove mask, on the hand side of
/// the wrist. The cuff and forearm still use the ordinary overlap rules.
pub(super) fn cover(skin: &mut SkinMesh, rig: &Skeleton, mask: &[u32]) {
    let hand = hand_joints(rig);
    let mut inside = vec![false; skin.positions.len()];
    for &v in mask {
        let i = v as usize;
        let influence: f32 = skin.joints[i]
            .iter()
            .zip(skin.weights[i])
            .filter(|&(&j, _)| hand[j as usize])
            .map(|(_, w)| w)
            .sum();
        inside[i] = influence > 0.1;
    }
    let faces = &mut skin.indices;
    let mut end = 0;
    for start in (0..faces.len()).step_by(3) {
        if !faces[start..start + 3].iter().all(|&v| inside[v as usize]) {
            faces.copy_within(start..start + 3, end);
            end += 3;
        }
    }
    faces.truncate(end);
}
