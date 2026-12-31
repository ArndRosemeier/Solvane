//! Smugglers by night (`smugglers` in a region's file; docs/overland/traps.md): two with a lantern
//! carry loads from a landing to something buried, the end of one of the region's trails. Whoever
//! follows them quietly learns where to dig.
//!
//! They are planned camps like any other, one for each end of the trail, and a [`HeldPlace`] says
//! which of them is out on which night, so that host, guests and tools agree without a message.

use super::holders::{HeldBy, HeldPlace};
use super::trails::Lead;
use super::{band_level, clear_of_places, dist, file_m, in_file, make, rules, LevelField, LevelsOf, LifeData, OnPatch, PlannedCamp, RegionLife};
use crate::continent::Continent;
use crate::noise::hash3;
use crate::world::{WorldMap, P2};
use crate::AreaError;
use serde::Deserialize;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// One fight is one enemy or a pair.
const MOST: u32 = 2;
/// The way is looked for in steps of this length (m), no farther (m) from the landing than its end
/// lies and this much more.
const STEP_M: f32 = 6.0;
const ASTRAY_M: f32 = 200.0;
/// The ground is looked at every so many metres.
const SURE_M: f32 = 1.5;
/// They walk so far at most (m) before they stop and listen.
const LEG_M: f32 = 40.0;
const LISTENS_S: [f32; 2] = [1.5, 4.0];
/// This near the landing (m) they walk on the beach, where nobody else lives.
const BEACH_M: f32 = 100.0;
/// They wade a brook that is no deeper (m), boots in hand.
const WADES_M: f32 = 0.6;

/// Who carries what from where to where.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct SmugglerLine {
    /// The camp recipe: one or two people, best with `"lantern": true`.
    pub recipe: String,
    /// The trail of this region whose ends they bury things at (its `leads` is `buried`). One end a night.
    pub trail: String,
    /// The landing, where they take the load up (x, z).
    pub from: P2,
    /// What the first one carries: a .glb under the game's folder, as for a crew's `hauls`.
    pub load: String,
    /// How often nobody comes, against one for each end.
    #[serde(default)]
    pub idle: f32,
}

impl RegionLife {
    /// What is wrong with the smugglers of the region `id`.
    pub(super) fn smuggler_faults(&self, id: &str, life: &LifeData, map: &WorldMap) -> Vec<String> {
        let mut why = vec![];
        for s in &self.smugglers {
            let mut fault = |bad: bool, what: &str| {
                if bad {
                    why.push(format!("region {id}: smugglers of {}: {what}", s.trail));
                }
            };
            let recipe = life.recipes.get(&s.recipe);
            fault(recipe.is_none(), "no such camp recipe");
            fault(recipe.is_some_and(|r| r.patrol.is_some() || r.site.is_some()), "their recipe has a camp or a round of its own");
            fault(recipe.is_some_and(|r| r.mobs.iter().map(|m| m.count[1]).sum::<u32>() > MOST), "more than two at once");
            let buried = |t: &super::trails::Trail| t.id == s.trail && matches!(t.leads, Lead::Buried(_));
            fault(!self.trails.iter().any(buried), "no trail of that name leads to something buried");
            fault(!map.on_land(s.from), "their landing is not on land");
            fault(s.load.is_empty(), "they carry nothing");
            fault(!(s.idle >= 0.), "idle is 0 or more");
        }
        why
    }
}

/// Puts the smugglers of all regions into `out`, and says which of them are out when.
pub(super) fn plan(
    c: &Continent,
    life: &LifeData,
    field: &LevelField,
    levels: LevelsOf,
    seed: u64,
    out: &mut Vec<PlannedCamp>,
) -> Result<Vec<HeldPlace>, AreaError> {
    let mut held = vec![];
    for (ri, region) in c.map.regions.iter().enumerate() {
        for line in life.regions.get(&region.id).iter().flat_map(|r| &r.smugglers) {
            let bad = |what: String| AreaError(format!("region {}: smugglers of {}: {what}", region.id, line.trail));
            let trail = life.regions[&region.id].trails.iter().find(|t| t.id == line.trail).expect("checked at load");
            let mut who = vec![];
            for (n, &end) in trail.to.iter().enumerate() {
                let recipe = &life.recipes[&line.recipe];
                let level = band_level(field.at(c, line.from), region);
                let own = hash3(seed, (line.from[0] * 8.) as i64, (line.from[1] * 8.) as i64 * 8 + n as i64);
                let mut camp = make(c, field, recipe, region, ri, n, line.from, level, own, levels, None, None)
                    .ok_or_else(|| bad(format!("{} does not fit level {level}", recipe.id)))?;
                let off_guards = |p: P2| field.roads.roams(c, recipe.faction.as_deref(), p);
                let way = way(c, line.from, end, &off_guards)
                    .ok_or_else(|| bad(format!("no way on foot from {:?} to {end:?} that keeps off the roads with guards", line.from)))?;
                camp.id = format!("{}_smugglers_{}_{n}", region.id, line.trail);
                camp.patrol = Some((way.iter().map(|p| [p[0] - line.from[0], p[1] - line.from[1]]).collect(), LISTENS_S));
                in_file(&mut camp.mobs, file_m());
                camp.carries = Some(line.load.clone());
                camp.active = vec!["night".into()];
                who.push(HeldBy {
                    camps: vec![camp.id.clone()],
                    own: false,
                    creatures: camp.mobs.iter().map(|m| m.creature.clone()).collect(),
                    weight: 1.,
                    active: camp.active.clone(),
                    stands: vec![],
                    sign: None,
                });
                out.push(camp);
            }
            held.push(HeldPlace { id: format!("smugglers_{}", line.trail), region: region.id.clone(), at: line.from, who, stays_days: None, empty: line.idle });
        }
    }
    Ok(held)
}

/// A walk from the landing `from` to `end`, round whatever stands in the way: a point wherever they stop.
fn way(c: &Continent, from: P2, end: P2, off_guards: &dyn Fn(P2) -> bool) -> Option<Vec<P2>> {
    let ground = |p: P2| {
        c.slope(p[0], p[1]) < rules::WALK_SLOPE && c.water_level(p[0], p[1]).is_none_or(|l| l < c.height(p[0], p[1]) + WADES_M)
    };
    let free = |p: P2| dist(p, from) < BEACH_M || clear_of_places(c, p, None, rules::COAST_M * 0.5, OnPatch::ClearOfSights);
    walk(from, end, &|p| ground(p) && free(p) && off_guards(p))
}

/// The shortest way over a grid of [`STEP_M`], then straight from one point to the farthest in clear sight of it.
fn walk(from: P2, end: P2, ok: &dyn Fn(P2) -> bool) -> Option<Vec<P2>> {
    type Cell = [i32; 2];
    let at = |[i, j]: Cell| [from[0] + i as f32 * STEP_M, from[1] + j as f32 * STEP_M];
    let clear = |a: P2, b: P2| {
        let n = (dist(a, b) / SURE_M).ceil();
        (1..=n as usize).all(|i| ok([0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f32 / n)))
    };
    let far = dist(from, end) + ASTRAY_M;
    let mut open = BinaryHeap::from([Reverse((0, [0, 0]))]);
    let mut came: BTreeMap<Cell, (i32, Cell)> = BTreeMap::from([([0, 0], (0, [0, 0]))]);
    let mut last = loop {
        let Reverse((cost, cell)) = open.pop()?;
        if cost > came[&cell].0 {
            continue;
        }
        if dist(at(cell), end) < STEP_M && clear(at(cell), end) {
            break cell;
        }
        for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))).filter(|step| *step != (0, 0)) {
            let next = [cell[0] + i, cell[1] + j];
            let cost = cost + if i != 0 && j != 0 { 14 } else { 10 };
            let better = came.get(&next).is_none_or(|(c, _)| cost < *c);
            if better && dist(at(next), from) < far && clear(at(cell), at(next)) {
                came.insert(next, (cost, cell));
                open.push(Reverse((cost, next)));
            }
        }
    };
    let mut steps = vec![end];
    while last != [0, 0] {
        steps.push(at(last));
        last = came[&last].1;
    }
    steps.push(from);
    steps.reverse();
    let (mut way, mut n) = (vec![from], 0);
    while n + 1 < steps.len() {
        let on = (n + 1..steps.len()).take_while(|&k| dist(steps[n], steps[k]) < LEG_M);
        n = on.filter(|&k| clear(steps[n], steps[k])).last().unwrap_or(n + 1);
        way.push(steps[n]);
    }
    Some(way)
}

#[cfg(test)]
mod tests {
    use super::super::along;
    use super::*;

    #[test]
    fn they_walk_round_what_stands_in_the_way() {
        let straight = walk([0., 0.], [100., 0.], &|_| true).unwrap();
        assert_eq!((straight[0], straight[straight.len() - 1]), ([0., 0.], [100., 0.]));
        // A pond in the middle of the way.
        let dry = |p: P2| dist(p, [50., 3.]) > 20.;
        let round = walk([0., 0.], [100., 0.], &dry).unwrap();
        assert_eq!(round.last(), Some(&[100., 0.]));
        assert!(round.windows(2).all(|w| along(w[0], w[1]).all(dry)), "{round:?}");
        assert!(round.iter().any(|p| p[1].abs() > 10.), "{round:?}");
        assert!(walk([0., 0.], [100., 0.], &|p| p[0] < 40.).is_none(), "a wall across the land");
    }
}
