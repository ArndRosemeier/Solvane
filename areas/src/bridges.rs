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

use crate::noise::smoothstep;
use crate::world::P2;

/// How far a road bridge's deck top stands over the highest water under it.
pub const DECK_CLEARANCE_M: f32 = 2.5;
/// How far past the edge of the river's cut channel a bridge's end rests on
/// the road (its seat).
pub const SEAT_M: f32 = 2.0;
/// The most a bridge end may stand off the ground (above or below) and still
/// count as resting on it.
pub const GROUNDED_TOLERANCE_M: f32 = 0.3;
/// How far a deck runs on past each end onto the road (its lip), metres.
pub const DECK_OVERRUN_M: f32 = 0.6;
/// How far the ground under a deck lies below its top, metres. The road's
/// fill carries a bridge's ramps right up to the deck, so without this the
/// ground and the deck are one surface: they z-fight, and the road's grass
/// and pebbles come up through the deck (2026-12-15). Half a metre lies
/// on the abutment's top and hides even long grass.
pub const UNDER_DECK_M: f32 = 0.5;
/// The ground eases down to [`UNDER_DECK_M`] from this far out on the road
/// before an end (a metre past the lip, so the lip stands a few
/// centimetres over the road) ...
const EASE_OUT_M: f32 = DECK_OVERRUN_M + 1.0;
/// ... to this far in from the end, inside the seat (an end still rests on
/// the ground within [`GROUNDED_TOLERANCE_M`]).
pub const EASE_IN_M: f32 = 4.0;
/// Across the deck the ground eases back up to the road this far either
/// side of the deck's edge (under the parapets).
const EASE_SIDE_M: f32 = 0.3;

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
    /// The box (min x, min z, max x, max z) outside which the bridge does
    /// not touch the ground ([`Self::reach`], once the deck has its heights).
    pub bounds: [f32; 4],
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

    /// The box round everything [`Self::ground_cap`] may lower: the deck,
    /// its width and the ease out onto the road at each end.
    pub fn reach(&self) -> [f32; 4] {
        let pad = self.width_m * 0.5 + EASE_SIDE_M + EASE_OUT_M;
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for p in &self.deck {
            b = [
                b[0].min(p[0] - pad),
                b[1].min(p[2] - pad),
                b[2].max(p[0] + pad),
                b[3].max(p[2] + pad),
            ];
        }
        b
    }

    /// Where (x, z) lies against the deck: the arc length along it from the
    /// first end (negative before it, past [`Self::length`] after the last,
    /// along the ends' own line), the distance from its centre line and the
    /// deck top there (the end grades carried on past the ends).
    fn locate(&self, x: f32, z: f32) -> Option<(f32, f32, f32)> {
        let n = self.deck.len();
        let mut best: Option<(f32, f32, f32)> = None;
        let mut arc = 0.0;
        for (i, w) in self.deck.windows(2).enumerate() {
            let (dx, dz) = (w[1][0] - w[0][0], w[1][2] - w[0][2]);
            let l2 = dx * dx + dz * dz;
            if l2 < 1e-6 {
                continue;
            }
            let l = l2.sqrt();
            let mut t = ((x - w[0][0]) * dx + (z - w[0][2]) * dz) / l2;
            if i > 0 {
                t = t.max(0.0);
            }
            if i + 2 < n {
                t = t.min(1.0);
            }
            let side = (x - w[0][0] - dx * t).hypot(z - w[0][2] - dz * t);
            if best.is_none_or(|b| side < b.1) {
                best = Some((arc + l * t, side, w[0][1] + (w[1][1] - w[0][1]) * t));
            }
            arc += l;
        }
        best
    }

    /// The highest the ground may stand at (x, z) for this bridge, or
    /// `None` where the bridge leaves it alone: [`UNDER_DECK_M`] under the
    /// deck top below the deck, easing up to the road at the ends (from
    /// inside the seat to a metre past the lip) and at the edges.
    pub fn ground_cap(&self, x: f32, z: f32) -> Option<f32> {
        let (s, side, top) = self.locate(x, z)?;
        let length = self.length();
        let along = smoothstep(-EASE_OUT_M, EASE_IN_M, s.min(length - s));
        let half = self.width_m * 0.5;
        let across = 1.0 - smoothstep(half - EASE_SIDE_M, half + EASE_SIDE_M, side);
        (along > 0.0 && across > 0.0).then_some(top - UNDER_DECK_M * along * across)
    }

    /// Whether (x, z) lies under the deck, its lips included: nothing grows
    /// there (it would come up through the deck where the ground eases up).
    pub fn covers(&self, x: f32, z: f32) -> bool {
        self.locate(x, z).is_some_and(|(s, side, _)| {
            side <= self.width_m * 0.5
                && s >= -DECK_OVERRUN_M
                && s <= self.length() + DECK_OVERRUN_M
        })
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

    /// A 20 m deck on a 5% ramp, 5 m wide, along +x.
    fn ramp() -> Bridge {
        let mut b = Bridge {
            road: 0,
            river: 0,
            name: None,
            crossing: [10.0, 0.0],
            deck: vec![[0.0, 1.0, 0.0], [10.0, 1.5, 0.0], [20.0, 1.0, 0.0]],
            width_m: 5.0,
            water: -2.0,
            bed: -4.0,
            channel_m: 6.0,
            bounds: [0.0; 4],
        };
        b.bounds = b.reach();
        b
    }

    /// The road's fill (the ground) runs up to the deck top, so the land
    /// must lie well below the deck under it, or the two surfaces z-fight
    /// and the road's grass comes up through the deck (2026-12-15).
    #[test]
    fn the_ground_under_a_deck_lies_below_it_but_its_ends_still_rest_on_the_road() {
        let b = ramp();
        // Under the deck, away from the ends: the full gap across the deck.
        for x in [EASE_IN_M, 5.0, 10.0, 15.0, 20.0 - EASE_IN_M] {
            let top = b.deck_at(x)[1];
            for z in [-2.2f32, -1.0, 0.0, 1.0, 2.2] {
                let cap = b.ground_cap(x, z).expect("under the deck");
                assert!(
                    top - cap >= UNDER_DECK_M * 0.5,
                    "the ground at ({x}, {z}) may stand {:.2} m under the deck",
                    top - cap
                );
            }
            let mid = b.ground_cap(x, 0.0).unwrap();
            assert!(
                (top - mid - UNDER_DECK_M).abs() < 1e-4,
                "{x}: {}",
                top - mid
            );
        }
        // The lip stands over the road, but only a step.
        for (x, top) in [
            (-DECK_OVERRUN_M, 1.0 - 0.05 * DECK_OVERRUN_M),
            (20.0 + DECK_OVERRUN_M, 1.0 - 0.05 * DECK_OVERRUN_M),
        ] {
            let gap = top - b.ground_cap(x, 0.0).unwrap();
            assert!(
                (0.03..0.15).contains(&gap),
                "the lip at {x} stands {gap:.2} m over the road"
            );
        }
        // The road beyond the ease and beside the deck is left alone.
        assert_eq!(b.ground_cap(-EASE_OUT_M - 0.1, 0.0), None);
        assert_eq!(b.ground_cap(10.0, 2.5 + EASE_SIDE_M + 0.1), None);
        // Ends still rest on the ground (here: on the cap).
        let ground = |x: f32, z: f32| b.ground_cap(x, z).unwrap_or(1.0);
        assert_eq!(ends_grounded(b.ends(), b.width_m, &ground), None);
        // Nothing grows under the deck and its lips, the road beyond is free.
        assert!(b.covers(-DECK_OVERRUN_M + 0.05, 0.0) && b.covers(10.0, 2.4));
        assert!(!b.covers(-DECK_OVERRUN_M - 0.1, 0.0) && !b.covers(10.0, 2.6));
    }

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
