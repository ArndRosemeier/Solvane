//! What one sees where the owner of a road changes ([`crate::life::roads`]):
//! a signpost whose boards say whose the road is from here on, each way, and
//! at a `banner` the owners' flags on both sides of the road.

use super::{nearest_folk, wayfinding_clear, yaw_deg_of, PocketPlan, SignArm, Signpost, WayfindingSpec};
use crate::continent::Continent;
use crate::life::roads::{along, at, length, Mark, Roads, NOBODY};
use crate::world::{dist, P2};
use crate::AreaError;

/// The post stands within this of the place the file names (m along the road).
const SLIDE_M: f32 = 60.0;
const STEP_M: f32 = 6.0;
/// Clear of another signpost or milestone (m).
const APART_M: f32 = 12.0;
/// A board points at the road this far on (m).
const AHEAD_M: f32 = 30.0;
/// A flag stands this far on its own side of the post (m).
const FLAG_ON_M: f32 = 7.0;

/// A flag beside the road, in the colours of whose road begins there.
#[derive(Debug, Clone, engine_shelf::Keep)]
pub struct RoadFlag {
    pub at: P2,
    /// Facing whoever comes from the other owner's road.
    pub yaw_deg: f32,
    pub faction: String,
}

impl PocketPlan {
    /// Puts up the marks of every change of owner. A mark that finds no room
    /// beside its road is an error: one must see whose road it is.
    pub(super) fn mark_owners(&mut self, c: &Continent, roads: &Roads, spec: &WayfindingSpec) -> Result<(), AreaError> {
        for road in &c.roads {
            let Some(own) = roads.roads.get(&road.id) else { continue };
            let mut from = 0.0;
            for (n, pair) in own.stretches.windows(2).enumerate() {
                let (Some(to), Some(mark)) = (pair[0].to, pair[0].ends_at) else { continue };
                let on = along(&road.line, to).1;
                let next = pair[1].to.map_or_else(|| length(&road.line), |to| along(&road.line, to).1);
                let long = [on - from, next - on];
                from = on;
                if mark == Mark::Bridge {
                    continue;
                }
                let off = road.width_m * 0.5 + spec.verge_offset_m;
                let (d, side, post) = places(on)
                    .flat_map(|d| [1.0, -1.0].map(|side| (d, side, beside(&road.line, d, side * off))))
                    .find(|(.., p)| self.room_for_mark(c, spec, *p))
                    .ok_or_else(|| AreaError(format!("roads.json: {}: no room beside the road for the mark at {to:?}", road.id)))?;
                let here = at(&road.line, d);
                let owners = [&pair[0].owner, &pair[1].owner];
                let arms = [0, 1].map(|k| {
                    let ahead = at(&road.line, (d + [-AHEAD_M, AHEAD_M][k]).max(0.0));
                    SignArm {
                        label: roads.sign(owners[k]).to_owned(),
                        place_id: owners[k].clone(),
                        yaw_deg: yaw_deg_of(ahead[0] - here[0], ahead[1] - here[1]),
                        distance_m: long[k],
                    }
                });
                let (town, people) = nearest_folk(c, post);
                self.wayfinding.signposts.push(Signpost {
                    id: format!("border_{}_{n}", road.id),
                    at: post,
                    y: c.height(post[0], post[1]),
                    junction: here,
                    arms: arms.to_vec(),
                    town,
                    people,
                    border: true,
                });
                if mark == Mark::Banner {
                    for k in [0, 1].into_iter().filter(|&k| owners[k] != NOBODY) {
                        // On its owner's side of the post, across the road from it.
                        let p = beside(&road.line, d + [-FLAG_ON_M, FLAG_ON_M][k], -side * off);
                        let to_other = at(&road.line, d + [AHEAD_M, -AHEAD_M][k]);
                        if wayfinding_clear(c, &self.pockets, spec, p, 1.4) {
                            let yaw_deg = yaw_deg_of(to_other[0] - p[0], to_other[1] - p[1]);
                            self.wayfinding.flags.push(RoadFlag { at: p, yaw_deg, faction: owners[k].clone() });
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn room_for_mark(&self, c: &Continent, spec: &WayfindingSpec, p: P2) -> bool {
        let way = &self.wayfinding;
        let others = way.signposts.iter().map(|s| s.at).chain(way.milestones.iter().map(|m| m.at));
        wayfinding_clear(c, &self.pockets, spec, p, 1.4) && others.into_iter().all(|q| dist(q, p) > APART_M)
    }
}

/// Places along the road round `on`, the nearest first.
fn places(on: f32) -> impl Iterator<Item = f32> {
    (0..=(SLIDE_M / STEP_M) as i32).flat_map(move |k| [on + k as f32 * STEP_M, on - k as f32 * STEP_M])
}

/// `off` metres to the side of the road, `d` along it.
fn beside(line: &[P2], d: f32, off: f32) -> P2 {
    let (a, b) = (at(line, (d - 2.0).max(0.0)), at(line, d + 2.0));
    let (here, long) = (at(line, d), dist(a, b).max(1e-3));
    [here[0] - (b[1] - a[1]) / long * off, here[1] + (b[0] - a[0]) / long * off]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_post_stands_beside_the_road_near_its_place() {
        let line = [[0.0, 0.0], [100.0, 0.0]];
        assert_eq!(beside(&line, 40.0, 3.0), [40.0, 3.0]);
        assert_eq!(beside(&line, 40.0, -3.0), [40.0, -3.0]);
        assert_eq!(places(50.0).take(3).collect::<Vec<_>>(), [50.0, 50.0, 56.0]);
    }
}
