//! Wings carry a body from one place to another; nothing fights in the air. A
//! status tagged [`TAKES_WING`] sends its bearer on one such flight. The host
//! picks the landing place in the room and moves the body; the fight only
//! holds it back from everything else until it is down.
use super::{Fight, Pos, UnitId};
use crate::load::LoadError;

/// The tag of a status that makes its bearer fly to another place, once.
pub const TAKES_WING: &str = "takes_wing";

/// How such a flight goes (`ai.json` `flight`).
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flight {
    pub note: String,
    /// Metres a second over the whole way, take-off and landing included.
    pub speed_mps: f32,
    /// No shorter and no longer than this.
    pub way_m: [f32; 2],
    /// How far from its foe it comes down: near enough to walk back.
    pub from_foe_m: f32,
    /// It comes down at most this far from home.
    pub round_home_m: f32,
    /// Open floor on every side of the landing place.
    pub room_m: f32,
}

impl Flight {
    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        let [least, most] = self.way_m;
        let sizes = [self.speed_mps, least, most, self.from_foe_m, self.round_home_m, self.room_m];
        if sizes.into_iter().all(|n| n.is_finite() && n > 0.) && least < most {
            Ok(())
        } else {
            Err(LoadError("ai.flight needs positive values and a way_m from short to long".into()))
        }
    }
}

impl Fight<'_> {
    /// Whether a unit may take wing now: awake, free to move and in no cast.
    pub fn may_take_wing(&self, id: UnitId) -> bool {
        let u = self.unit(id);
        u.engaged() && !u.charmed() && !u.casting() && self.can_follow(id) && self.has_tag(id, TAKES_WING)
    }

    /// Whether nothing stands between two places.
    pub fn open_between(&self, a: Pos, b: Pos) -> bool {
        self.space_sees(a, b)
    }

    /// The floor somewhere near `at`, and whether lava covers it.
    pub fn footing(&self, at: Pos) -> (Pos, bool) {
        let Some(space) = &self.space else {
            return (at, false);
        };
        let feet = [at[0], space.ground_y(at), at[2]];
        (feet, space.in_lava(feet))
    }
}
