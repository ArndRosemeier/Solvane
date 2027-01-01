//! What a place hides, as data (`data/dungeons/*.json`, a fitting of kind `secret`): where it is,
//! what gives it away to whoever has noticed it, and from how far somebody with ordinary cunning
//! does. A false wall and a loose stone look like the wall round them until then (`plug.rs`);
//! whoever leans on a false wall goes through it, whatever they have noticed.
use super::plug::BEHIND_M;
use super::Hides;
use serde::{Deserialize, Serialize};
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

/// An ordinary thing that anybody can try. Every dungeon is full of them and nearly all only give a
/// little (`data/looks/dungeons/things.json`): that is why one of them may open a false wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Thing {
    /// A torch, lantern or lamp one turns on its foot.
    Light,
    Barrel,
    /// A shelf, a cupboard, a cabinet.
    Shelf,
    Statue,
}

impl Thing {
    pub const ALL: [Self; 4] = [Self::Light, Self::Barrel, Self::Shelf, Self::Statue];
}

/// The one thing of them that opens a false wall.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Opener {
    pub thing: Thing,
    /// Its foot.
    pub at: [f32; 3],
}

impl Opener {
    /// What stands so near to `at` is meant (m): things step aside a little as they settle on a slope.
    pub const NEAR_M: f32 = 0.9;

    pub fn is(&self, thing: Thing, at: [f32; 3]) -> bool {
        self.thing == thing && solvane_base::flat::dist(self.at, at) <= Self::NEAR_M && (self.at[1] - at[1]).abs() <= 2.
    }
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
    /// How far the rock before a false wall reaches out from its foot (`Warren::rock_before`), at
    /// `ROCK_AT_M` across it (m).
    pub rock_m: [f32; 3],
    /// What else opens a false wall, besides leaning on it.
    pub opened_by: Option<Opener>,
}

/// Where across a false wall `rock_m` is measured.
pub(super) const ROCK_AT_M: [f32; 3] = [-1.2, 0., 1.2];
/// The part of a false wall that gives way reaches so far to each side, and so high (m).
const GIVES_M: [f32; 2] = [1.35, 3.];
/// Feet so near to its face press against it: a body and a little (m).
const PRESSED_M: f32 = 0.55;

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
            Hides::Wall if frame.to_own(from)[1] < 0. => (BEHIND_M, true),
            Hides::Wall => (self.rock_at(0.), true),
            Hides::Tripwire | Hides::Pit | Hides::Snare | Hides::Web => (0., true),
            Hides::Bottom => (0.3, false),
            Hides::Stone | Hides::Writing => (0.15, false),
        };
        let side = if two_sided && frame.to_own(from)[1] < 0. { -1. } else { 1. };
        super::delves::at_height(frame, [0., side * (half + out)], self.at[1])
    }

    /// How far the face of a false wall is from its foot, `across` from its middle: the rock's, or its
    /// own where that stands farther out.
    fn rock_at(&self, across: f32) -> f32 {
        let [low, mid, high] = self.rock_m;
        let t = (across / ROCK_AT_M[2]).clamp(-1., 1.);
        let side = if t < 0. { low } else { high };
        (mid + (side - mid) * t.abs()).max(FALSE_WALL_M * 0.5)
    }

    /// Whether whoever stands at `feet` presses against this false wall: against the rock before or
    /// behind it, or against itself where that is gone.
    pub fn pressed(&self, feet: [f32; 3]) -> bool {
        let [across, out] = Frame::new(self.at, self.yaw_deg).to_own(feet);
        let against = |face: f32| (-0.3..=PRESSED_M).contains(&(out.abs() - face));
        self.is == Hides::Wall
            && across.abs() <= GIVES_M[0]
            && (-0.8..1.).contains(&(feet[1] - self.at[1]))
            && (against(FALSE_WALL_M * 0.5) || against(if out < 0. { BEHIND_M } else { self.rock_at(across) }))
    }

    /// The place on a false wall nearest to `p`, whether or not the rock before it is there.
    pub fn nearest(&self, p: [f32; 3]) -> [f32; 3] {
        let frame = Frame::new(self.at, self.yaw_deg);
        let [across, out] = frame.to_own(p);
        let across = across.clamp(-GIVES_M[0], GIVES_M[0]);
        let out = out.clamp(-BEHIND_M, self.rock_at(across));
        super::delves::at_height(frame, [across, out], p[1].clamp(self.at[1], self.at[1] + GIVES_M[1]))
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
            id: "w".into(), is: Hides::Tripwire, within: None, at: [2., 5., 3.], yaw_deg: 90., wide_m: 3., distance_m: 4., clues: vec![], rock_m: [0.; 3], opened_by: None,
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
