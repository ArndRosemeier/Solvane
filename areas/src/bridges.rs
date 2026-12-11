//! Bridges that stand on their banks, by construction.
//!
//! A bridge is found from the land, not placed by hand: the road's graded
//! profile is raised to the deck (ramps at the road's grade, the road's own
//! fill under them), and the span runs along the road from one side of the
//! river's cut channel to the other, a seat's length onto the road. Its ends
//! are the road itself, so they lie on the ground (see
//! [`crate::continent::Continent::bridges`]). [`ends_grounded`] is the check,
//! for any bridge (a road's, a dungeon's rope bridge over a ravine): each end
//! must rest on the ground across its whole width.

use crate::world::P2;

/// How far a road bridge's deck top stands over the highest water under it.
pub const DECK_CLEARANCE_M: f32 = 2.5;
/// How far past the edge of the river's cut channel a bridge's end rests on
/// the road (its seat).
pub const SEAT_M: f32 = 2.0;
/// The most a bridge end may stand off the ground (above or below) and still
/// count as resting on it.
pub const GROUNDED_TOLERANCE_M: f32 = 0.3;

/// A road bridge over a river, as the land makes it.
#[derive(Clone, Debug)]
pub struct Bridge {
    /// The road it carries (index into `Continent::roads`).
    pub road: usize,
    /// The river it spans (index into `Continent::rivers`).
    pub river: usize,
    /// The map's name for it, if it has one ("Three-Arches Toll Bridge").
    pub name: Option<String>,
    /// Where the road crosses the river's line.
    pub crossing: P2,
    /// The deck top along the road's centre, from one end to the other:
    /// (x, height, z), the road's own graded line, so a bridge over a deep
    /// river humps over it. The first and last points are the ends.
    pub deck: Vec<[f32; 3]>,
    /// Deck width, metres (the road's width and a parapet's room).
    pub width_m: f32,
    /// The highest water surface under the deck.
    pub water: f32,
    /// The deepest river bed under the deck.
    pub bed: f32,
    /// How far from the river's line its cut channel reaches (half the
    /// channel and the bank), metres: piers stand inside it, abutments at it.
    pub channel_m: f32,
}

impl Bridge {
    /// The deck top at each end.
    pub fn ends(&self) -> [[f32; 3]; 2] {
        [self.deck[0], self.deck[self.deck.len() - 1]]
    }

    /// Horizontal length along the deck.
    pub fn length(&self) -> f32 {
        self.deck
            .windows(2)
            .map(|w| (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]))
            .sum()
    }

    /// The deck top `d` metres along it from the first end.
    pub fn deck_at(&self, d: f32) -> [f32; 3] {
        let mut left = d.max(0.0);
        for w in self.deck.windows(2) {
            let l = (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]);
            if left <= l && l > 0.0 {
                let t = left / l;
                return [
                    w[0][0] + (w[1][0] - w[0][0]) * t,
                    w[0][1] + (w[1][1] - w[0][1]) * t,
                    w[0][2] + (w[1][2] - w[0][2]) * t,
                ];
            }
            left -= l;
        }
        self.deck[self.deck.len() - 1]
    }
}

/// Where a bridge end does not rest on the ground: `None` when both ends
/// sit on it across their width, else what is wrong.
///
/// `ends` are the deck top at the centre of each end (x, height, z), `width`
/// the deck's width and `height(x, z)` the ground. Each end is sampled at its
/// centre and both edges, at the end and a little way in along the deck (the
/// seat): the ground there must be within [`GROUNDED_TOLERANCE_M`] of the
/// deck top. Pure, so any bridge can be checked: road bridges in the
/// continent's tests, a dungeon's rope bridge over its ravine.
pub fn ends_grounded(
    ends: [[f32; 3]; 2],
    width: f32,
    height: &dyn Fn(f32, f32) -> f32,
) -> Option<String> {
    let [a, b] = ends;
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let len = dx.hypot(dz);
    if len < 1e-3 {
        return Some("the bridge has no length".into());
    }
    let (fx, fz) = (dx / len, dz / len);
    let (sx, sz) = (fz, -fx);
    let rise = (b[1] - a[1]) / len;
    let mut worst: Option<(f32, String)> = None;
    for (k, end) in [a, b].into_iter().enumerate() {
        // Inwards along the deck from this end.
        let inward = if k == 0 { 1.0 } else { -1.0 };
        for along in [0.0f32, 0.5] {
            for side in [-0.5f32, 0.0, 0.5] {
                let off = side * (width - 0.2).max(0.0);
                let x = end[0] + fx * along * inward + sx * off;
                let z = end[2] + fz * along * inward + sz * off;
                let deck = end[1] + rise * along * inward;
                let gap = deck - height(x, z);
                if gap.abs() > GROUNDED_TOLERANCE_M
                    && worst.as_ref().is_none_or(|w| gap.abs() > w.0)
                {
                    let what = if gap > 0.0 { "floats" } else { "is buried" };
                    worst = Some((
                        gap.abs(),
                        format!(
                            "end {} {what} {:.2} m at ({x:.1}, {z:.1})",
                            k + 1,
                            gap.abs()
                        ),
                    ));
                }
            }
        }
    }
    worst.map(|w| w.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deck_on_its_road_is_grounded_and_a_floating_one_is_not() {
        let ground = |x: f32, _z: f32| x * 0.1;
        let on = [[0.0, 0.0, 0.0], [20.0, 2.0, 0.0]];
        assert_eq!(ends_grounded(on, 4.0, &ground), None);
        let up = [[0.0, 1.0, 0.0], [20.0, 2.0, 0.0]];
        let why = ends_grounded(up, 4.0, &ground).expect("floats");
        assert!(why.contains("end 1 floats"), "{why}");
    }
}
