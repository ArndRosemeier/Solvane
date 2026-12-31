//! What a place hides, as data (`data/dungeons/*.json`, a fitting of kind `secret`): where it is,
//! what in the world gives it away, and from how far somebody with ordinary cunning sees that.
//! The clue is there for everybody to see, whatever their cunning; whoever finds the thing by
//! their own eyes can use it at once.
use serde::Deserialize;
use solvane_base::flat::Frame;

/// What gives a secret away. Built into the world, never shown by the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Clue {
    /// Muddy prints that walk up to the wall and end there.
    Footprints,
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
    /// Its foot, on the floor.
    pub at: [f32; 3],
    /// The way its face looks.
    pub yaw_deg: f32,
    /// From how far somebody with ordinary cunning notices it (m).
    pub distance_m: f32,
    pub clues: Vec<Clue>,
}

/// How thick a false wall is (m), leaf and all.
pub const FALSE_WALL_M: f32 = 0.6;
/// How far its face stands back behind the mouth of the passage it closes (m).
pub const SET_BACK_M: f32 = 0.08;
/// How far in front of the place named in the file that mouth may be (m).
pub const MOUTH_WITHIN_M: f32 = 4.;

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
        let side = if frame.to_own(from)[1] < 0. { -1. } else { 1. };
        super::delves::at_height(frame, [0., side * (FALSE_WALL_M * 0.5 + out)], self.at[1])
    }

    /// Where whoever notices it looks: the floor before it, or the joint at the height of the eyes.
    pub fn catches_eye(&self, from: [f32; 3]) -> [f32; 3] {
        let low = self.clues.first().is_some_and(|c| matches!(c, Clue::Footprints | Clue::Scratches));
        let [x, y, z] = self.before(from, if low { 0.5 } else { 0. });
        [x, y + if low { 0.05 } else { 1.4 }, z]
    }
}

const MARK: &str = "secret/";
