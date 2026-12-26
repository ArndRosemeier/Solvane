//! The trunks that stand on a tile, so that a stump or a fallen log laid
//! after them does not stick in a living tree.

use super::Footing;
use engine::prelude::{Place, Vec3};
use solvane_base::flat;

/// Free ground between a trunk and what lies beside it, m. (A trunk's foot
/// is wider than the trunk.)
const ROOM_M: f32 = 0.35;

/// Trunks standing on one tile: where, and how thick.
#[derive(Default)]
pub(super) struct Stems(Vec<(Vec3, f32)>);

impl Stems {
    /// Notes the trunk of what stands at `place`, if it has one.
    pub fn note(&mut self, footing: Option<&Footing>, place: &Place) {
        if let Some(&Footing::Trunk { radius, .. }) = footing {
            self.0.push((place.position, radius * place.scale));
        }
    }

    /// Has a stump or a log at `place` room beside every trunk? Anything
    /// else may touch one, as a bush or a boulder does.
    pub fn room(&self, footing: Option<&Footing>, place: &Place) -> bool {
        let (radius, half) = match footing {
            Some(&Footing::Trunk { radius, .. }) => (radius * place.scale, 0.0),
            Some(&Footing::Log { radius, half }) => (radius * place.scale, half * place.scale),
            _ => return true,
        };
        let along = place.to_matrix().transform_vector3(Vec3::X).normalize_or_zero();
        self.0.iter().all(|(at, trunk)| {
            let t = (*at - place.position).dot(along).clamp(-half, half);
            flat::dist(place.position + along * t, *at) > radius + trunk + ROOM_M
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_log_keeps_off_a_trunk_along_its_whole_length() {
        let trunk = Footing::Trunk {
            radius: 0.5,
            height: 6.0,
        };
        let log = Footing::Log {
            radius: 0.3,
            half: 3.0,
        };
        let mut stems = Stems::default();
        stems.note(Some(&trunk), &Place::new(2.5, 1.0, 0.2));
        stems.note(Some(&Footing::None), &Place::new(0.0, 0.0, 8.0));
        let here = Place::new(0.0, 0.0, 0.0);
        assert!(!stems.room(Some(&log), &here), "it lies through the trunk");
        assert!(stems.room(Some(&log), &here.with_yaw_deg(90.0)));
        assert!(stems.room(Some(&trunk), &here), "a stump has room there");
        assert!(!stems.room(Some(&trunk), &Place::new(1.6, 0.0, 0.0)));
        assert!(stems.room(None, &Place::new(2.5, 1.0, 0.2)));
    }
}
