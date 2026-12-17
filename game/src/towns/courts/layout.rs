//! Lots in metres along the kerb (u) and away from it (v). Keep the
//! footprint, door side and storey count together when reflecting a block.
use super::StreetStyle;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Layout {
    Facing,
    Hall,
    Passage,
    Row,
}

#[derive(Clone, Copy)]
pub(super) struct Lot {
    pub u: f64,
    pub v: f64,
    pub width: f64,
    pub depth: f64,
    pub inward: bool,
    pub floors: i64,
}

fn street(u: f64, setback: f64, width: f64, depth: f64, floors: i64) -> Lot {
    Lot {
        u,
        v: setback + depth * 0.5,
        width,
        depth,
        inward: false,
        floors,
    }
}

pub(super) fn wing(hand: f64, setback: f64, length: f64, depth: f64, floors: i64) -> Lot {
    // Grow outwards from the lane, never into its walking space.
    Lot {
        u: hand * (5.3 + depth * 0.5),
        v: setback + length * 0.5,
        width: length,
        depth,
        inward: true,
        floors,
    }
}

impl Layout {
    pub fn choose(style: StreetStyle, index: usize) -> Self {
        use Layout::*;
        // Lead with the local public use. Each run of three includes
        // all the plans, even when the town has room for only a few.
        let order = match style {
            StreetStyle::WarTent => [Hall, Facing, Passage],
            StreetStyle::Still => [Passage, Hall, Facing],
            _ => [Facing, Passage, Hall],
        };
        order[index % order.len()]
    }

    /// The first two buildings carry the hanging decoration, in left
    /// to right order. It marks the rear cut-through in a passage yard.
    pub fn lots(self, index: usize, seed: u32) -> impl Iterator<Item = Lot> {
        let mirror = (index as u32 ^ seed) & 1 != 0;
        let wide = (seed.rotate_right(index as u32) & 2) != 0;
        let (mut ends, mut third) = match self {
            Self::Facing => (
                [wing(-1., 1.4, 8.6, 5.9, 2), wing(1., 3.2, 6.7, 5.1, 1)],
                Some(street(-0.65, 12.35, if wide { 10.6 } else { 8.4 }, 5.5, 2)),
            ),
            Self::Hall => (
                [
                    wing(-1., 1.55, if wide { 13.6 } else { 12.1 }, 6., 2),
                    street(8.15, 1.65, 6.2, 6.1, 1),
                ],
                Some(street(1.05, 12.2, 8., 5.9, 2)),
            ),
            Self::Passage => (
                [
                    street(-6.6, 12.1, 9.2, 5.8, 2),
                    street(6.6, 10.6, 8.4, 7.1, 2),
                ],
                Some(wing(-1., 1.4, 8.1, if wide { 6. } else { 5. }, 1)),
            ),
            Self::Row => {
                let (broad, small) = if index % 2 == 0 {
                    (8.4, 6.)
                } else {
                    (7.5, 6.9)
                };
                let a = street(-8.3 + broad * 0.5, 1.5, broad, 6.9, 2);
                let b = street(
                    8.3 - small * 0.5,
                    if wide { 3.55 } else { 2.7 },
                    small,
                    4.9,
                    1,
                );
                ([a, b], None)
            }
        };
        if mirror {
            for lot in ends.iter_mut().chain(&mut third) {
                lot.u = -lot.u;
            }
            ends.swap(0, 1);
        }
        ends.into_iter().chain(third)
    }
}
