//! Holes that somebody dug in the open land: the pits of [`crate::life::traps`]. The land is cut
//! out under each, for good; what lies over it is a cover (`game/src/host_traps.rs`), and whoever
//! steps on that goes down with it. [`crate::continent::Continent::height`] stays the ground as it
//! was before anybody dug.

use crate::life::traps::{Hidden, HiddenIs, TrapKind};
use crate::world::P2;
use solvane_base::flat;
use std::collections::HashMap;

/// The hole: half as wide as it is (m), and how deep under the middle of its cover. One falls in
/// unharmed by the drop, and a hand reaches the rim from below only by climbing.
pub const RADIUS_M: f32 = 1.4;
pub const DEEP_M: f32 = 2.5;
/// Feet so far under the ground round a pit are in it (m).
const IN_IT_M: f32 = 0.7;
/// Which cell of the lookup a point is in (m).
const CELL_M: f32 = 32.;
/// Nothing grows taller than grass so near to the middle of a web, or to its moths (m).
const FREE_M: f32 = 2.4;

/// One hole.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct Pit {
    pub id: String,
    /// The middle of its mouth, on the ground.
    pub at: [f32; 3],
}

impl Pit {
    pub fn floor(&self) -> f32 {
        self.at[1] - DEEP_M
    }

    /// Whether (x, z) is over the hole, or within `margin` of its rim.
    pub fn under(&self, p: P2, margin: f32) -> bool {
        flat::dist(p, self.at) < RADIUS_M + margin
    }

    /// Whether whoever has their feet at `feet` is down in it.
    pub fn holds(&self, feet: [f32; 3]) -> bool {
        flat::dist(feet, self.at) < RADIUS_M + 0.5 && (self.floor() - 1. ..self.at[1] - IN_IT_M).contains(&feet[1])
    }
}

/// Every pit of the land.
#[derive(Clone, Debug, Default, engine_shelf::Keep)]
pub struct Pits {
    all: Vec<Pit>,
    /// By cell: the pits in it and round it.
    near: HashMap<(i32, i32), Vec<u32>>,
    /// Where a web hangs and where its moths sit, by cell: no tree and no bush stands in them.
    free: HashMap<(i32, i32), Vec<P2>>,
}

fn cell(x: f32, z: f32) -> (i32, i32) {
    ((x / CELL_M).floor() as i32, (z / CELL_M).floor() as i32)
}

impl Pits {
    /// The pits among what is hidden on a land whose ground is `height`.
    pub fn dig(hidden: &[Hidden], height: impl Fn(f32, f32) -> f32) -> Self {
        let mut pits = Self::default();
        for p in hidden.iter().filter_map(|h| Some([h.at, h.moths?])).flatten() {
            let (cx, cz) = cell(p[0], p[1]);
            for (i, k) in (-1..=1).flat_map(|i| (-1..=1).map(move |k| (i, k))) {
                pits.free.entry((cx + i, cz + k)).or_default().push(p);
            }
        }
        for h in hidden.iter().filter(|h| h.is == HiddenIs::Trap(TrapKind::Pit)) {
            let [x, z] = h.at;
            let at = pits.all.len() as u32;
            pits.all.push(Pit { id: h.id.clone(), at: [x, height(x, z), z] });
            let (cx, cz) = cell(x, z);
            for (i, k) in (-1..=1).flat_map(|i| (-1..=1).map(move |k| (i, k))) {
                pits.near.entry((cx + i, cz + k)).or_default().push(at);
            }
        }
        pits
    }

    /// Whether a web or its moths need the room at (x, z).
    pub fn keeps_free(&self, x: f32, z: f32) -> bool {
        self.free.get(&cell(x, z)).is_some_and(|f| f.iter().any(|p| flat::dist(*p, [x, z]) < FREE_M))
    }

    pub fn all(&self) -> &[Pit] {
        &self.all
    }

    /// The pits less than a cell from (x, z).
    pub fn near(&self, x: f32, z: f32) -> impl Iterator<Item = &Pit> {
        self.near.get(&cell(x, z)).into_iter().flatten().map(|&i| &self.all[i as usize])
    }

    /// The pit whose mouth, or the ground within `margin` of it, is at (x, z).
    pub fn at(&self, x: f32, z: f32, margin: f32) -> Option<&Pit> {
        self.near(x, z).find(|p| p.under([x, z], margin))
    }

    /// The floor under feet that are down in a pit already.
    pub fn floor_under(&self, feet: [f32; 3]) -> Option<f32> {
        self.near(feet[0], feet[2]).find(|p| p.holds(feet)).map(Pit::floor)
    }

    /// The land's density (positive in the ground) with the holes taken out.
    pub fn carve(&self, p: [f32; 3], ground: f32) -> f32 {
        // Its walls lean in a little towards the floor, as dug earth does.
        self.near(p[0], p[2]).fold(ground, |d, pit| {
            let up = (p[1] - pit.floor()).clamp(0., DEEP_M) / DEEP_M;
            let open = (RADIUS_M - 0.25 * (1. - up) - flat::dist(p, pit.at)).min(p[1] - pit.floor());
            d.min(-open)
        })
    }

    /// The deepest cut under a rectangle of the land, if it reaches a pit.
    pub fn carved_below(&self, min: P2, max: P2) -> Option<f32> {
        let r = RADIUS_M + 1.;
        let meets = |p: &&Pit| p.at[0] + r >= min[0] && p.at[0] - r <= max[0] && p.at[2] + r >= min[1] && p.at[2] - r <= max[1];
        self.all.iter().filter(meets).map(|p| p.floor() - 2.).reduce(f32::min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pits() -> Pits {
        let hidden = |is, at: P2| Hidden {
            level: 5,
            id: format!("{at:?}"), is, region: "r".into(), camp: "c".into(), camp_at: [0., 0.], at, yaw_deg: 0., moths: None, seed: 1,
        };
        let pit = HiddenIs::Trap(TrapKind::Pit);
        Pits::dig(&[hidden(pit, [31.5, 0.]), hidden(HiddenIs::Trap(TrapKind::Snare), [0., 0.]), hidden(pit, [-400., 80.])], |x, _| x * 0.1)
    }

    #[test]
    fn nothing_grows_where_a_web_hangs_or_where_its_moths_sit() {
        let web = Hidden {
            id: "w".into(), is: HiddenIs::Trap(TrapKind::Web), region: "r".into(), camp: "c".into(), level: 5, camp_at: [0., 60.],
            at: [31., 0.], yaw_deg: 0., moths: Some([33., -12.]), seed: 1,
        };
        let p = Pits::dig(&[web], |_, _| 0.);
        assert!(p.all().is_empty(), "nobody digs under a web");
        assert!([[31., 0.], [32.5, 0.5], [33., -11.]].iter().all(|q| p.keeps_free(q[0], q[1])));
        assert!(!p.keeps_free(31., 4.) && !p.keeps_free(29., -12.));
    }

    #[test]
    fn a_pit_is_a_hole_in_the_land_and_nowhere_else() {
        let p = pits();
        assert_eq!(p.all().len(), 2, "a snare is no hole");
        let density = |x: f32, y: f32, z: f32| p.carve([x, y, z], x * 0.1 - y);
        assert!(density(31.5, 2., 0.) < 0., "open");
        assert!(density(31.5, 0., 0.) > 0., "earth under its floor");
        assert!(density(33.5, 2., 0.) > 0., "earth beside it, across the edge of a cell too");
        assert!(density(31.5, 4., 0.) < 0., "air over it");
        assert!(p.carved_below([20., -5.], [40., 5.]).unwrap() < p.all()[0].floor());
        assert_eq!(p.carved_below([40., -5.], [60., 5.]), None);
    }

    #[test]
    fn feet_have_its_floor_under_them_only_once_they_are_down() {
        let p = pits();
        let floor = p.all()[0].floor();
        assert_eq!(p.floor_under([31.5, 3.1, 0.2]), None, "on its cover");
        assert_eq!(p.floor_under([31.5, floor + 0.3, 0.2]), Some(floor));
        assert_eq!(p.floor_under([36., floor + 0.3, 0.2]), None);
        assert!(p.at(32., 0.5, 0.).is_some() && p.at(33.5, 0., 0.).is_none() && p.at(33.5, 0., 1.).is_some());
    }
}
