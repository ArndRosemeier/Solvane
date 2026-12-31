//! What a place hides, as data (`data/dungeons/*.json`, a fitting of kind `secret`): where it is,
//! what in the world gives it away, and from how far somebody with ordinary cunning sees that.
//! The clue is there for everybody to see, whatever their cunning; whoever finds the thing by
//! their own eyes can use it at once.
use super::Hides;
use serde::Deserialize;
use solvane_base::flat::Frame;

/// What gives a secret away. Built into the world, never shown by the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Clue {
    /// Muddy prints that walk up to the wall and end there.
    Footprints,
    /// A cat's prints in the dust, small and round, that end there too.
    Paws,
    /// A cobweb in the corner that stirs, in air that comes from nowhere.
    Draught,
    /// Bows scraped into the floor where the stone turns.
    Scratches,
    /// No dirt in the joints round one part of it.
    CleanJoint,
    /// Light through a crack.
    Light,
}

#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct Secret {
    /// The fixture it hides.
    pub id: String,
    pub is: Hides,
    /// The chest it lies under the bottom of.
    pub within: Option<String>,
    /// Its foot, on the floor; under a loose stone or a writing, right at the wall.
    pub at: [f32; 3],
    /// The way its face looks.
    pub yaw_deg: f32,
    /// From wall to wall, of a tripwire (m).
    pub wide_m: f32,
    /// From how far somebody with ordinary cunning notices it (m).
    pub distance_m: f32,
    /// What gives a false wall away. The others are their own clue.
    pub clues: Vec<Clue>,
}

/// How thick a false wall is (m), leaf and all.
pub const FALSE_WALL_M: f32 = 0.6;
/// How far its face stands back behind the mouth of the passage it closes (m).
pub const SET_BACK_M: f32 = 0.08;
/// How far in front of the place named in the file that mouth may be (m).
pub const MOUTH_WITHIN_M: f32 = 4.;
/// How high over the floor the middle of a loose stone is, a writing, and a wire (m).
pub const STONE_UP_M: f32 = 0.9;
pub const WRITING_UP_M: f32 = 1.5;
pub const WIRE_UP_M: f32 = 0.22;
/// The middle of a web across a way in the open, and how far it reaches from there to each side (m).
pub const WEB_UP_M: f32 = 1.15;
pub const WEB_HALF_M: f32 = 1.2;
/// Whoever is so much farther on all at once did not walk (m).
const ONE_GO_M: f32 = 2.;

impl Secret {
    /// What a character keeps in mind once they noticed it.
    pub fn mark(id: &str) -> String {
        format!("{MARK}{id}")
    }

    /// Whether `discovered` is the mark of a secret, not a place on the map.
    pub fn is_mark(discovered: &str) -> bool {
        discovered.starts_with(MARK)
    }

    /// A spot (m) `out` in front of its face, or behind it for whoever stands at `from` there.
    pub fn before(&self, from: [f32; 3], out: f32) -> [f32; 3] {
        let frame = Frame::new(self.at, self.yaw_deg);
        let (half, two_sided) = match self.is {
            Hides::Wall => (FALSE_WALL_M * 0.5, true),
            Hides::Tripwire | Hides::Pit | Hides::Snare | Hides::Web => (0., true),
            Hides::Bottom => (0.3, false),
            Hides::Stone | Hides::Writing => (0.15, false),
        };
        let side = if two_sided && frame.to_own(from)[1] < 0. { -1. } else { 1. };
        super::delves::at_height(frame, [0., side * (half + out)], self.at[1])
    }

    /// Where whoever notices it looks: the floor before it, or the joint at the height of the eyes.
    pub fn catches_eye(&self, from: [f32; 3]) -> [f32; 3] {
        let low = self.clues.first().is_some_and(|c| matches!(c, Clue::Footprints | Clue::Paws | Clue::Scratches));
        let up = match self.is {
            Hides::Wall if low => 0.05,
            Hides::Wall => 1.4,
            Hides::Stone => STONE_UP_M,
            Hides::Bottom => 0.2,
            Hides::Writing => WRITING_UP_M,
            Hides::Tripwire => WIRE_UP_M,
            Hides::Pit | Hides::Snare => 0.1,
            Hides::Web => WEB_UP_M,
        };
        let [x, y, z] = self.before(from, if low { 0.5 } else { 0. });
        [x, y + up, z]
    }

    /// Whether whoever walked from `a` to `b` in one go went through this wire, not over it.
    pub fn trips(&self, a: [f32; 3], b: [f32; 3]) -> bool {
        let frame = Frame::new(self.at, self.yaw_deg);
        let ([ax, az], [bx, bz]) = (frame.to_own(a), frame.to_own(b));
        if (az < 0.) == (bz < 0.) || (az - bz).abs() > ONE_GO_M {
            return false;
        }
        let t = az / (az - bz);
        let up = a[1] + (b[1] - a[1]) * t - self.at[1];
        (ax + (bx - ax) * t).abs() <= self.wide_m * 0.5 && (-0.6..WIRE_UP_M).contains(&up)
    }
}

const MARK: &str = "secret/";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wire_is_walked_through_or_jumped_over() {
        let wire = Secret {
            id: "w".into(), is: Hides::Tripwire, within: None, at: [2., 5., 3.], yaw_deg: 90., wide_m: 3., distance_m: 4., clues: vec![],
        };
        // It lies across x.
        assert!(wire.trips([1.8, 5., 3.5], [2.2, 5., 3.5]));
        assert!(wire.trips([2.2, 5.05, 3.5], [1.8, 5.05, 3.5]), "from the other side");
        assert!(!wire.trips([1.8, 5.5, 3.5], [2.2, 5.5, 3.5]), "over it");
        assert!(!wire.trips([1.8, 5., 5.], [2.2, 5., 5.]), "past its end");
        assert!(!wire.trips([1.6, 5., 3.], [1.9, 5., 3.]), "up to it");
        assert!(!wire.trips([-8., 5., 3.], [8., 5., 3.]), "set down elsewhere");
    }
}
