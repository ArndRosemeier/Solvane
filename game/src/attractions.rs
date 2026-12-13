//! Attractions near the player for the minimap's rim (`systems/MAP.md`):
//! the dungeons one can walk into (the big ones and the small hollows by the
//! starter towns) and the discoverable pockets. Within `REACH_M` but beyond
//! the minimap's rim, each gets a brass pointer on the dial toward it; once
//! inside the rim, its symbol is drawn on the minimap itself.
//!
//! Undiscovered ones show too (that is the point: to find them), but only
//! by kind and distance ("Unexplored dungeon, 420 m"); the name comes once
//! the place is on the character's chart.

use crate::world_map::{Charting, MapPlace};
use solvane_areas::dungeon::Warren;
use std::collections::HashSet;
use std::sync::Arc;

/// How far the minimap looks for attractions, m (about a minute and a half
/// at a run): far enough to lead from a town gate to its hollows (750 m at
/// most), near enough that the rim does not fill with far places.
pub const REACH_M: f32 = 1000.0;
/// At most this many pointers on the rim, the nearest first.
pub const MAX_POINTERS: usize = 4;

/// The map places that count as attractions (ids of `Charting::places`).
#[derive(Clone, Debug, Default)]
pub struct Attractions {
    ids: HashSet<String>,
}

/// One attraction as the minimap shows it.
#[derive(Clone, Debug)]
pub struct Near<'a> {
    pub place: &'a MapPlace,
    /// On the character's chart (found by going there).
    pub found: bool,
    pub distance_m: f32,
    /// From the player to it on the map (x, z).
    pub dir: [f32; 2],
}

impl Near<'_> {
    /// The hover text: the name once found, else only what kind of place.
    pub fn tip(&self) -> String {
        let d = self.distance_m.round() as u32;
        let d = if d >= 100 { (d + 5) / 10 * 10 } else { d };
        if self.found {
            format!("{} · {d} m", self.place.name)
        } else {
            let kind = if self.place.kind == "dungeon" {
                "dungeon"
            } else {
                "place"
            };
            format!("Unexplored {kind} · {d} m")
        }
    }
}

/// The small walk-in dungeons by the starter towns as map places: found
/// like any small place (passing near the entrance), drawn as a dungeon.
pub fn hollow_map_places(dungeons: &[Arc<Warren>]) -> Vec<MapPlace> {
    dungeons
        .iter()
        .filter(|w| w.hollow().is_some())
        .map(|w| {
            let [x, _, z] = w.file().site.yard.at;
            MapPlace {
                id: w.id().to_string(),
                name: w.file().name.clone(),
                kind: "dungeon".into(),
                size: None,
                at: [x, z],
                footprint_m: 20.0,
            }
        })
        .collect()
}

impl Attractions {
    /// The dungeons carved into the land (a big one by its map place, a
    /// hollow by its own id, see [`hollow_map_places`]) and every pocket
    /// place the chart knows of. Map dungeons not yet built are left out:
    /// a pointer must lead somewhere.
    pub fn new(dungeons: &[Arc<Warren>], places: &[MapPlace]) -> Attractions {
        let mut ids: HashSet<String> = dungeons
            .iter()
            .map(|w| {
                if w.hollow().is_some() {
                    w.id().to_string()
                } else {
                    w.file().place.clone()
                }
            })
            .collect();
        ids.extend(
            places
                .iter()
                .filter(|p| p.kind == "pocket")
                .map(|p| p.id.clone()),
        );
        Attractions { ids }
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// The attractions within `reach_m` of `me`, nearest first.
    pub fn near<'c>(&self, charting: &'c Charting, me: [f32; 2], reach_m: f32) -> Vec<Near<'c>> {
        self.near_in(&charting.places, |p| charting.found(p), me, reach_m)
    }

    fn near_in<'c>(
        &self,
        places: &'c [MapPlace],
        found: impl Fn(&MapPlace) -> bool,
        me: [f32; 2],
        reach_m: f32,
    ) -> Vec<Near<'c>> {
        let mut out: Vec<Near> = places
            .iter()
            .filter(|p| self.ids.contains(&p.id))
            .filter_map(|p| {
                let dir = [p.at[0] - me[0], p.at[1] - me[1]];
                let distance_m = dir[0].hypot(dir[1]);
                (distance_m <= reach_m).then(|| Near {
                    place: p,
                    found: found(p),
                    distance_m,
                    dir,
                })
            })
            .collect();
        out.sort_by(|a, b| a.distance_m.total_cmp(&b.distance_m));
        out
    }
}

/// The bearing for a pointer at `dir` (map x, z) on a minimap drawn with x
/// right and z down: 0 up, clockwise, degrees.
pub fn screen_bearing(dir: [f32; 2]) -> f32 {
    dir[0].atan2(-dir[1]).to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_map::MapPlace;

    fn place(id: &str, kind: &str, at: [f32; 2]) -> MapPlace {
        MapPlace {
            id: id.into(),
            name: id.replace('_', " "),
            kind: kind.into(),
            size: None,
            at,
            footprint_m: 20.0,
        }
    }

    /// Only pockets and built dungeons are pointed at, nearest first and
    /// within reach; an unfound one is named only by its kind.
    #[test]
    fn pointers_lead_to_near_pockets_and_dungeons_only() {
        let places = vec![
            place("far_pocket", "pocket", [1500.0, 0.0]),
            place("near_pocket", "pocket", [0.0, 300.0]),
            place("cave", "dungeon", [-600.0, 0.0]),
            place("town", "settlement", [100.0, 0.0]),
            place("unbuilt_keep", "dungeon", [50.0, 0.0]),
        ];
        let mut a = Attractions::new(&[], &places);
        a.ids.insert("cave".into()); // as a built dungeon would add it
        let near: Vec<(String, f32)> = a
            .near_in(&places, |_| false, [0.0, 0.0], REACH_M)
            .into_iter()
            .map(|n| (n.place.id.clone(), n.distance_m))
            .collect();
        assert_eq!(
            near,
            vec![("near_pocket".into(), 300.0), ("cave".into(), 600.0)]
        );
        let found: HashSet<String> = ["cave".to_string()].into();
        let tips: Vec<String> = a
            .near_in(&places, |p| found.contains(&p.id), [0.0, 0.0], REACH_M)
            .iter()
            .map(|n| n.tip())
            .collect();
        assert_eq!(tips, vec!["Unexplored place · 300 m", "cave · 600 m"]);
    }

    #[test]
    fn bearings_turn_clockwise_from_up() {
        // On the minimap +x is right and +z is down.
        assert!((screen_bearing([0.0, -1.0]) - 0.0).abs() < 1e-4);
        assert!((screen_bearing([1.0, 0.0]) - 90.0).abs() < 1e-4);
        assert!((screen_bearing([0.0, 1.0]).abs() - 180.0).abs() < 1e-4);
        assert!((screen_bearing([-1.0, 0.0]) + 90.0).abs() < 1e-4);
    }
}
