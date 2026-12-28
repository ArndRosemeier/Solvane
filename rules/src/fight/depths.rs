//! How deep a body goes in water. It floats while nothing calls it down, dives
//! after whoever it fights or follows, and one that lives on the bottom comes
//! up for a swimmer. Mobs (`host_depth.rs` in the game) and pets keep one rule.
use super::{Pos, UnitId};

/// Water shallower than this under a floating body is no water to it (m).
const AFLOAT_M: f32 = 0.05;
/// Half a person's height: bodies in a fight come level at their middles.
const MIDDLE_M: f32 = 0.9;
/// The farthest a very small or very large body is shifted for that (m).
const SHIFT_M: f32 = 1.0;
/// So far off level it stays where it rests, and from there on it comes all the way (m).
const STAYS_M: f32 = 0.6;
const COMES_M: f32 = 1.5;

/// How low and how high the feet of a body can be at a place: on the ground,
/// and where it floats. On dry land, and where it can stand, both are the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Depths {
    pub ground: f32,
    pub float: f32,
}

/// How far a body leaves its resting height for one `off` metres away from it.
fn leaves(off: f32) -> f32 {
    let eased = (off - STAYS_M) / (COMES_M - STAYS_M) * COMES_M;
    if off < COMES_M {
        eased.max(0.0)
    } else {
        off
    }
}

impl Depths {
    pub fn dry(ground: f32) -> Self {
        Self { ground, float: ground }
    }

    pub fn afloat(self) -> bool {
        self.float > self.ground + AFLOAT_M
    }

    /// The height for a body `tall` metres high beside one whose feet are at
    /// `other`. It rests afloat, or on the ground when it is a bottom dweller.
    pub fn beside(self, other: f32, tall: f32, bottom_dweller: bool) -> f32 {
        let level = other + (MIDDLE_M - 0.5 * tall).clamp(-SHIFT_M, SHIFT_M);
        let to = if bottom_dweller {
            self.ground + leaves(other - self.ground)
        } else {
            self.float - leaves(self.float - level)
        };
        to.clamp(self.ground, self.float)
    }

    /// From `y` towards `to`, at most `step` metres.
    pub fn go(self, y: f32, to: f32, step: f32) -> f32 {
        let y = y.clamp(self.ground, self.float);
        y + (to.clamp(self.ground, self.float) - y).clamp(-step, step)
    }
}

/// How tall a pet counts in the fight, whatever its model.
pub const PET_TALL_M: f32 = 1.7;

impl super::Fight<'_> {
    /// The ground and the float line for a pet at `at`: the floor it would stand on, from that height.
    pub fn pet_water(&self, at: Pos) -> Depths {
        self.space.as_ref().map_or(Depths::dry(at[1]), |s| s.depths(at, PET_TALL_M))
    }

    /// The place of pet `id` when it goes to `at` beside `other`: in water its
    /// height comes level with theirs by at most `step` metres, on land it is `at`'s own.
    pub fn pet_depth(&self, id: UnitId, at: Pos, other: UnitId, step: f32) -> Pos {
        let Some(space) = &self.space else { return at };
        let y = self.units[id].pos[1];
        let water = space.depths([at[0], y, at[2]], PET_TALL_M);
        if !water.afloat() {
            return at;
        }
        let to = water.beside(self.units[other].pos[1], PET_TALL_M, false);
        [at[0], water.go(y, to, step), at[2]]
    }

    /// A pet at blows dives or rises to its foe, also while it stands still.
    pub(super) fn pet_dives(&mut self, id: UnitId) {
        let u = &self.units[id];
        let foe = u.target.filter(|t| u.owner.is_some() && u.engaged && self.units[*t].alive);
        let Some(foe) = foe.filter(|_| self.can_follow(id)) else { return };
        let step = self.speed(id) * self.dt;
        self.units[id].pos = self.pet_depth(id, self.units[id].pos, foe, step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_floats_until_its_foe_dives_and_comes_all_the_way() {
        let sea = Depths { ground: -20.0, float: -1.2 };
        assert_eq!(sea.beside(-1.35, 1.6, false), -1.2, "a swimmer at the surface calls nobody down");
        assert!((sea.beside(-8.0, 1.6, false) - -7.9).abs() < 0.01);
        assert_eq!(sea.beside(-30.0, 1.6, false), -20.0);
        assert_eq!(sea.beside(4.0, 1.6, false), -1.2, "nobody leaves the water upwards");
        // From one to the other without a jump.
        let at = |y: f32| sea.beside(y, 1.6, false);
        assert!((0..800).all(|i| (at(-i as f32 * 0.01) - at(-(i + 1) as f32 * 0.01)).abs() < 0.03));
        assert_eq!(sea.beside(-19.9, 0.5, true), -20.0, "a crab stays on the bottom beside a diver there");
        assert!((sea.beside(-1.35, 0.5, true) + 1.35).abs() < 0.001, "and swims up to one at the surface");
        assert!((sea.go(-1.2, -8.0, 0.2) + 1.4).abs() < 0.001);
        let land = Depths::dry(3.0);
        assert!(!land.afloat() && land.beside(-9.0, 1.6, false) == 3.0 && land.go(7.0, -9.0, 0.1) == 3.0);
    }
}
