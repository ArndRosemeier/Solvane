//! Smugglers by night (`smugglers` in a region's file; docs/overland/traps.md): two with a lantern
//! carry loads from a landing to something buried, the end of one of the region's trails. Whoever
//! follows them quietly learns where to dig.
//!
//! They are planned camps like any other, one for each end of the trail, and a [`HeldPlace`] says
//! which of them is out on which night, so that host, guests and tools agree without a message.

use super::holders::{HeldBy, HeldPlace};
use super::trails::Lead;
use super::{along, band_level, dist, make, open_walk, rules, LevelField, LevelsOf, LifeData, PlannedCamp, RegionLife};
use crate::continent::Continent;
use crate::noise::hash3;
use crate::world::{WorldMap, P2};
use crate::AreaError;
use serde::Deserialize;
use solvane_base::flat;

/// One fight is one enemy or a pair.
const MOST: u32 = 2;
/// The way is looked for in steps of this length (m), and walked from one point to the next, this
/// many steps apart. At each they stop and listen.
const STEP_M: f32 = 6.0;
const STEPS_A_LEG: usize = 6;
const LISTENS_S: [f32; 2] = [1.5, 4.0];
/// This near the landing (m) they walk on the beach, where nobody else lives.
const BEACH_M: f32 = 70.0;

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
                let way = way(c, line.from, end).ok_or_else(|| bad(format!("no way for a walker from {:?} to {end:?}", line.from)))?;
                camp.id = format!("{}_smugglers_{}_{n}", region.id, line.trail);
                camp.patrol = Some((way.iter().map(|p| [p[0] - line.from[0], p[1] - line.from[1]]).collect(), LISTENS_S));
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
            held.push(HeldPlace { id: format!("smugglers_{}", line.trail), region: region.id.clone(), at: line.from, who, empty: line.idle });
        }
    }
    Ok(held)
}

/// A walk from the landing `from` to `end`, round whatever stands in the way: a point every few steps.
fn way(c: &Continent, from: P2, end: P2) -> Option<Vec<P2>> {
    let beach = |p: P2| {
        let h = c.height(p[0], p[1]);
        dist(p, from) < BEACH_M && c.slope(p[0], p[1]) < rules::WALK_SLOPE && c.water_level(p[0], p[1]).is_none_or(|l| l < h - 0.3)
    };
    walk(from, end, &|p| open_walk(c, p, None) || beach(p))
}

fn walk(from: P2, end: P2, ok: &dyn Fn(P2) -> bool) -> Option<Vec<P2>> {
    let mut steps = vec![from];
    let mut at = from;
    let most = (dist(from, end) / STEP_M * 2.5) as usize + 4;
    // Once it had to turn aside it keeps to that side until the way is free again.
    let mut side = 1.;
    while dist(at, end) > STEP_M {
        if steps.len() > most {
            return None;
        }
        let yaw = flat::yaw_to(at, end);
        let fan = [0., 25., 50., 75., 100., 125.].iter().flat_map(|t| [t * side, -t * side]);
        let (turn, next) = fan
            .map(|turn| {
                let [x, _, z] = flat::ahead([at[0], 0., at[1]], yaw + turn, STEP_M);
                (turn, [x, z])
            })
            .find(|&(_, to)| along(at, to).skip(1).all(ok) && !steps.iter().rev().skip(1).any(|p| dist(*p, to) < STEP_M * 0.5))?;
        if turn != 0. {
            side = turn.signum();
        }
        steps.push(next);
        at = next;
    }
    let mut way: Vec<P2> = steps.into_iter().step_by(STEPS_A_LEG).collect();
    // The last leg ends right there, and is no stub.
    if way.len() > 1 && way.last().is_some_and(|p| dist(*p, end) < STEP_M * 2.) {
        way.pop();
    }
    way.push(end);
    Some(way)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_walk_round_what_stands_in_the_way() {
        let straight = walk([0., 0.], [100., 0.], &|_| true).unwrap();
        assert_eq!((straight[0], straight[straight.len() - 1]), ([0., 0.], [100., 0.]));
        // A pond in the middle of the way.
        let dry = |p: P2| dist(p, [50., 3.]) > 20.;
        let round = walk([0., 0.], [100., 0.], &dry).unwrap();
        assert_eq!(round.last(), Some(&[100., 0.]));
        assert!(round.iter().all(|p| dry(*p)), "{round:?}");
        assert!(round.iter().any(|p| p[1].abs() > 12.), "{round:?}");
        assert!(walk([0., 0.], [100., 0.], &|p| p[0] < 40.).is_none(), "a wall across the land");
    }
}
