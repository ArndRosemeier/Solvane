//! What lies on the floor of a way through the rock (a tunnel, a side room,
//! a mouth's gully): broken stone fallen along the walls, a heap under a
//! hole in the roof, ferns where the sky looks in. The trodden middle stays
//! clear whatever lies there, and a made tunnel is kept swept: only a line
//! of rubble at the foot of its walls.

use engine::rng::smoothstep;
use solvane_areas::continent::{PassageFloor, PassageKind};

/// Half the width a walker keeps clear along a natural passage, metres.
pub const LANE_M: f32 = 1.1;
/// Half the width kept clear in a made tunnel at the least: a rider's way.
pub const ROAD_M: f32 = 2.4;
/// A made tunnel's rubble lies within this of the foot of its walls, metres.
const SWEPT_M: f32 = 1.0;
/// Rubble lies within this of a natural passage's walls, metres, and
/// blocks within twice that (they need the room, and roll farther).
const BY_THE_WALL_M: f32 = 2.6;

/// A thing that lies on a passage's floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lies {
    /// Small broken stone, anywhere off the lane.
    Rubble,
    /// Blocks fallen from the roof and the walls: only where there is room.
    Blocks,
    /// Ferns, where daylight reaches.
    Ferns,
}

impl Lies {
    /// The scatter rule that lays it (`OpenRule::salt`).
    pub fn of(salt: u32) -> Option<Lies> {
        match salt {
            19 => Some(Lies::Rubble),
            20 => Some(Lies::Blocks),
            12 => Some(Lies::Ferns),
            _ => None,
        }
    }

    /// How far it may reach from its middle, metres (a model is scaled
    /// down to it): with [`share`] this keeps the lane clear.
    pub fn reach(self) -> f32 {
        match self {
            Lies::Rubble => 0.8,
            Lies::Blocks => 2.2,
            Lies::Ferns => 0.0,
        }
    }
}

/// Half the width kept clear along the middle of `floor`, metres.
pub fn lane(floor: &PassageFloor) -> f32 {
    match floor.kind {
        PassageKind::Natural => LANE_M,
        PassageKind::Made => (floor.half_m - SWEPT_M).max(ROAD_M),
    }
}

/// How far the blocks of a passage's walls may stand out of them, metres
/// (`CliffFace::depth`), where the region's cliffs stand out `depth_m` and
/// the floor is `half_m` to either side: a made tunnel's walls are worked
/// flat, and a natural one's leave the lane between them, however narrow
/// the squeeze.
pub fn wall_depth(kind: PassageKind, half_m: f32, depth_m: f32) -> f32 {
    match kind {
        PassageKind::Made => 0.3,
        PassageKind::Natural => (half_m - LANE_M - 0.1).clamp(0.2, depth_m.max(0.2)),
    }
}

/// How much of `what` lies at a point of a passage's floor, 0 to 1.
/// `roofed`: rock shuts the sky out there. `clump`: the place's own noise,
/// 0 to 1 (stone lies in heaps with bare floor between).
///
/// None where it would reach into the lane; no blocks in a made tunnel; no
/// ferns in the dark.
pub fn share(floor: &PassageFloor, what: Lies, roofed: bool, clump: f32) -> f32 {
    if floor.off_m - what.reach() < lane(floor) {
        return 0.0;
    }
    let made = floor.kind == PassageKind::Made;
    let heaps = 0.2 + 0.8 * clump;
    match what {
        Lies::Ferns if roofed => 0.0,
        Lies::Ferns => 0.75 * heaps,
        Lies::Blocks if made => 0.0,
        // Under a hole in the roof lies what fell out of it.
        Lies::Rubble | Lies::Blocks if floor.shaft => 0.9,
        Lies::Rubble | Lies::Blocks => {
            let wall = floor.half_m - floor.off_m;
            let band = if what == Lies::Blocks {
                2.0 * BY_THE_WALL_M
            } else {
                BY_THE_WALL_M
            };
            (1.0 - smoothstep(band * 0.4, band, wall)) * heaps
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floor(kind: PassageKind, off_m: f32, half_m: f32, shaft: bool) -> PassageFloor {
        PassageFloor {
            kind,
            off_m,
            half_m,
            shaft,
        }
    }

    #[test]
    fn what_lies_in_a_tunnel_leaves_its_middle_clear() {
        use PassageKind::{Made, Natural};
        for what in [Lies::Rubble, Lies::Blocks, Lies::Ferns] {
            for half in [1.5, 2.2, 4.0, 11.5] {
                for step in 0..=40 {
                    let off = half * step as f32 / 40.0;
                    for shaft in [false, true] {
                        for (kind, clear) in [(Natural, LANE_M), (Made, ROAD_M)] {
                            let f = floor(kind, off, half, shaft);
                            let s = share(&f, what, !shaft, 1.0);
                            assert!((0.0..=1.0).contains(&s));
                            // Whatever lies there ends short of the lane.
                            assert!(
                                s == 0.0 || off - what.reach() >= clear,
                                "{what:?} at {off} of {half} ({kind:?})"
                            );
                        }
                    }
                }
            }
        }
        // The walls' own blocks leave the lane too, in the narrowest squeeze.
        for half in [1.5, 1.8, 2.5, 6.0] {
            let out = wall_depth(Natural, half, 1.8);
            assert!(
                half - out >= LANE_M && out > 0.0,
                "{out} m out into a way {half} m to a side"
            );
        }
        assert_eq!(wall_depth(Natural, 11.5, 1.8), 1.8);
        assert!(wall_depth(Made, 4.0, 1.8) <= 0.3);
        // A squeeze holds nothing a walker must step round.
        assert_eq!(
            share(&floor(Natural, 1.5, 1.5, false), Lies::Rubble, true, 1.0),
            0.0
        );
        // A wide chamber has stone by its walls and a bare middle.
        assert!(share(&floor(Natural, 11.0, 11.5, false), Lies::Blocks, true, 1.0) > 0.8);
        assert_eq!(
            share(&floor(Natural, 5.0, 11.5, false), Lies::Blocks, true, 1.0),
            0.0
        );
        // But a heap under a hole in its roof, with ferns in the light.
        assert!(share(&floor(Natural, 5.0, 11.5, true), Lies::Blocks, false, 0.0) > 0.8);
        assert!(share(&floor(Natural, 5.0, 11.5, true), Lies::Ferns, false, 1.0) > 0.5);
        assert_eq!(
            share(&floor(Natural, 5.0, 11.5, false), Lies::Ferns, true, 1.0),
            0.0
        );
        // A made tunnel is swept: rubble at the wall's foot, no blocks.
        assert!(share(&floor(Made, 4.0, 4.1, false), Lies::Rubble, true, 1.0) > 0.8);
        assert_eq!(
            share(&floor(Made, 2.5, 4.1, false), Lies::Rubble, true, 1.0),
            0.0
        );
        assert_eq!(
            share(&floor(Made, 4.0, 4.1, false), Lies::Blocks, true, 1.0),
            0.0
        );
    }
}
