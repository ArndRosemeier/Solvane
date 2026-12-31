//! Roads with owners (docs/overland/PRINCIPLES.md, 5): who owns which stretch
//! of the map's roads (`data/world/<continent>/roads.json`, [`Roads`]), and
//! the pairs of guards who walk them ([`plan`]).
//!
//! A stretch belongs to a faction or to nobody. An owner with `guards` keeps
//! about one pair for every `pair_every_m` of its road. Each pair has a part
//! of the road to itself (its [`Beat`]) and walks it out and back, up to the
//! edge of a town, never through one, and not over water: a bridge ends it.
//! Which roads have an owner is said in full, for every road of the map.

use super::{land_level, LevelField, LevelsOf, PlannedCamp, PlannedMob};
use crate::continent::Continent;
use crate::noise::{hash3, Rng};
use crate::overland_cells::Population;
use crate::world::{WorldMap, P2};
use crate::{read, AreaError};
use serde::Deserialize;
use solvane_base::flat;
use std::collections::BTreeMap;
use std::path::Path;

/// The owner of a stretch that has none.
pub const NOBODY: &str = "nobody";
/// What a pair of road guards has for a recipe ([`PlannedCamp::recipe`]).
pub const RECIPE: &str = "road_guards";

/// The point where a stretch ends lies this near its road (a road winds a
/// little off its drawn line).
const ON_ROAD_M: f32 = 40.0;
/// A walk ends this far from a town's edge: at its gate, where the town's own
/// watch stands.
const GATE_M: f32 = 8.0;
/// A dungeon's mouth beside a road, and lava, are passed no nearer.
const MOUTH_M: f32 = 12.0;
const HEAT_M: f32 = 6.0;
/// Steps along the road in which the ground is looked at, and points of a walk.
const STEP_M: f32 = 6.0;
const POINT_M: f32 = 18.0;
/// The one behind walks this far to the side and behind (m).
const BESIDE: P2 = [1.3, 0.8];
/// From this long a part of the road takes a second pair at high density.
const SECOND_FROM_M: f32 = 900.0;

/// `data/world/<continent>/roads.json`.
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Roads {
    #[serde(default)]
    pub note: String,
    pub walk: Walk,
    #[serde(default)]
    pub owners_note: String,
    /// By faction id.
    pub owners: BTreeMap<String, Owner>,
    /// By the map's road id: every road of the map.
    pub roads: BTreeMap<String, Road>,
}

/// How road guards walk, the same for all of them.
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Walk {
    #[serde(default)]
    pub note: String,
    /// One pair for about this much road.
    pub pair_every_m: f32,
    /// A walk shorter than this gets nobody.
    pub shortest_m: f32,
    /// They fight what is hostile to them within this of the road.
    pub reach_m: f32,
    /// Levels above the land beside their walk, at its strongest spot.
    pub over: u32,
    /// How long they stop at each end.
    pub pause_s: [f32; 2],
}

#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    /// The two of a pair, bestiary creatures of the owner's faction. `None`:
    /// the owner has nobody on the road.
    #[serde(default)]
    pub guards: Option<[String; 2]>,
}

#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Road {
    #[serde(default)]
    pub note: String,
    /// From the first point of the road's line to its last.
    pub stretches: Vec<Stretch>,
}

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Stretch {
    /// A faction with an entry in `owners`, or [`NOBODY`].
    pub owner: String,
    /// Where it ends; the last stretch ends with the road.
    #[serde(default)]
    pub to: Option<P2>,
    /// What one sees there.
    #[serde(default)]
    pub ends_at: Option<Mark>,
}

/// What stands where the owner of a road changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    Post,
    Banner,
    Bridge,
}

/// The part of a road a pair of guards keeps.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct Beat {
    /// The map's road.
    pub road: String,
    /// The way they walk, from one end to the other.
    pub line: Vec<P2>,
    /// They fight what is hostile within this of `line`.
    pub reach_m: f32,
    /// Where on their round they are when the world's clock is 0, as a share
    /// of the way out and back.
    pub phase: f32,
    /// The lowest density of the wilderness at which they are there.
    pub from: Population,
}

impl Beat {
    /// Whether `p` is near enough to the road for its guards.
    pub fn covers(&self, p: P2) -> bool {
        self.line.windows(2).any(|w| flat::to_line(p, w[0], w[1]).0 <= self.reach_m)
    }

    pub fn length(&self) -> f32 {
        length(&self.line)
    }
}

impl Roads {
    /// The file of `map`'s continent, checked against the map.
    pub fn load(data: &Path, map: &WorldMap) -> Result<Roads, AreaError> {
        let folder = map.frame_continent().to_lowercase();
        let roads: Roads = read(&data.join("world").join(folder).join("roads.json"))?;
        let why = roads.faults(map);
        if why.is_empty() {
            Ok(roads)
        } else {
            Err(AreaError(format!("roads.json: {}", why.join("; "))))
        }
    }

    /// Everything in the file that does not fit the map or itself.
    pub fn faults(&self, map: &WorldMap) -> Vec<String> {
        let mut why = vec![];
        let w = &self.walk;
        if !(w.shortest_m >= 60.0 && w.pair_every_m >= w.shortest_m && w.reach_m > 0.0)
            || !(w.pause_s[0] >= 0.0 && w.pause_s[0] <= w.pause_s[1])
        {
            why.push("walk: shortest_m from 60, pair_every_m no less, reach_m > 0, pause_s from..to".into());
        }
        for r in map.roads.iter().filter(|r| !self.roads.contains_key(&r.id)) {
            why.push(format!("the map's road {} has no entry", r.id));
        }
        for (id, road) in &self.roads {
            match map.roads.iter().find(|r| &r.id == id) {
                None => why.push(format!("the map has no road {id}")),
                Some(r) => why.extend(self.road_faults(road, &r.line).into_iter().map(|f| format!("{id}: {f}"))),
            }
        }
        why
    }

    fn road_faults(&self, road: &Road, line: &[P2]) -> Vec<String> {
        let mut why = vec![];
        let mut from = 0.0;
        for (i, s) in road.stretches.iter().enumerate() {
            if s.owner != NOBODY && !self.owners.contains_key(&s.owner) {
                why.push(format!("no owner {}", s.owner));
            }
            let last = i + 1 == road.stretches.len();
            match (last, s.to, s.ends_at) {
                (true, None, None) => {}
                (false, Some(to), Some(_)) => {
                    let (off, d) = along(line, to);
                    if off > ON_ROAD_M {
                        why.push(format!("{to:?} is {off:.0} m off the road"));
                    }
                    if d <= from + 1.0 || d >= length(line) - 1.0 {
                        why.push(format!("{to:?} is not farther along the road than the stretch before it, or is its end"));
                    }
                    from = d;
                }
                _ => why.push("every stretch but the last has `to` and `ends_at`, the last has neither".into()),
            }
            if road.stretches.get(i + 1).is_some_and(|n| n.owner == s.owner) {
                why.push(format!("two stretches of {} in a row are one", s.owner));
            }
        }
        if road.stretches.is_empty() {
            why.push("no stretches".into());
        }
        why
    }

    /// Who owns the road at `p` (the nearest within `reach_m` of the walk
    /// rules), if anybody does.
    pub fn owner_at(&self, continent: &Continent, p: P2) -> Option<&str> {
        let near = continent.road_at(p[0], p[1]).filter(|r| r.distance <= self.walk.reach_m)?;
        let line = &continent.roads[near.road];
        let d = along(&line.line, p).1;
        let road = self.roads.get(&line.id)?;
        let own = road.stretches.iter().find(|s| s.to.is_none_or(|to| along(&line.line, to).1 > d))?;
        (own.owner != NOBODY).then_some(own.owner.as_str())
    }
}

/// The pairs of guards of every owned road, as camps on the move.
pub(super) fn plan(
    continent: &Continent,
    roads: &Roads,
    field: &LevelField,
    levels: LevelsOf,
    seed: u64,
) -> Result<Vec<PlannedCamp>, AreaError> {
    let mut out = vec![];
    for (index, line) in continent.roads.iter().enumerate() {
        let Some(road) = roads.roads.get(&line.id) else {
            return Err(AreaError(format!("roads.json: the map's road {} has no entry", line.id)));
        };
        let mut from = 0.0;
        let mut beats = 0;
        for s in &road.stretches {
            let to = s.to.map_or_else(|| length(&line.line), |to| along(&line.line, to).1);
            let guards = roads.owners.get(&s.owner).and_then(|o| o.guards.as_ref());
            let parts = guards.map_or_else(Vec::new, |_| parts(continent, &roads.walk, &line.line, from, to));
            from = to;
            let Some(guards) = guards else { continue };
            for part in parts {
                let phase = Rng::new(hash3(seed ^ 0x40AD, index as i64, beats)).f32();
                let whole = [(phase, if beats % 2 == 0 { Population::Low } else { Population::Normal })];
                let second = (length(&part) >= SECOND_FROM_M).then_some(((phase + 0.5).fract(), Population::High));
                for (n, (phase, from)) in whole.into_iter().chain(second).enumerate() {
                    let beat = Beat { road: line.id.clone(), line: part.clone(), reach_m: roads.walk.reach_m, phase, from };
                    let id = format!("road_{}_{beats}{}", line.id, ["", "b"][n]);
                    out.push(pair(continent, roads, field, levels, id, &s.owner, guards, beat)?);
                }
                beats += 1;
            }
        }
    }
    Ok(out)
}

/// The walks on the road between `from` and `to` metres along it: its open
/// parts, each cut into about `pair_every_m`.
fn parts(continent: &Continent, walk: &Walk, line: &[P2], from: f32, to: f32) -> Vec<Vec<P2>> {
    let steps = ((to - from) / STEP_M).floor().max(0.0) as usize;
    let mut open: Vec<[f32; 2]> = vec![];
    let mut began = None;
    for i in 0..=steps + 1 {
        let d = from + i as f32 * STEP_M;
        let free = i <= steps && passable(continent, at(line, d));
        match (began, free) {
            (None, true) => began = Some(d),
            (Some(a), false) => {
                open.push([a, d - STEP_M]);
                began = None;
            }
            _ => {}
        }
    }
    let mut out = vec![];
    for [a, b] in open.into_iter().filter(|[a, b]| b - a >= walk.shortest_m) {
        let n = ((b - a) / walk.pair_every_m).round().max(1.0);
        for k in 0..n as usize {
            let (lo, hi) = (a + (b - a) * k as f32 / n, a + (b - a) * (k + 1) as f32 / n);
            let points = ((hi - lo) / POINT_M).ceil().max(1.0);
            out.push((0..=points as usize).map(|i| at(line, lo + (hi - lo) * i as f32 / points)).collect());
        }
    }
    out
}

/// Whether guards walk the road here: outside the towns, on dry ground (a
/// bridge's deck is no ground), clear of a dungeon's mouth and of a war.
fn passable(continent: &Continent, p: P2) -> bool {
    let [x, z] = p;
    let map = &continent.map;
    let in_town = map.places.iter().any(|pl| {
        let keep = match pl.kind.as_str() {
            "settlement" => GATE_M,
            "dungeon" => MOUTH_M,
            _ => return false,
        };
        flat::dist(pl.at, p) < pl.footprint_m.unwrap_or(0.0) + keep
    });
    !in_town
        && map.on_land(p)
        && !continent.under_deck(x, z)
        && !continent.lava_near(p, HEAT_M)
        && !continent.dungeons.iter().any(|d| d.hollow_exclusion(x, z))
        && !continent.holds.iter().any(|h| h.off_walls(x, z) < GATE_M)
        && !continent.embassy_clearance(x, z, GATE_M)
        && !map.war_ground().near(p, 0.0)
        && continent.slope(x, z) < super::rules::WALK_SLOPE
        && continent.water_level(x, z).is_none_or(|l| l < continent.height(x, z) - 0.1)
}

#[allow(clippy::too_many_arguments)]
fn pair(
    continent: &Continent,
    roads: &Roads,
    field: &LevelField,
    levels: LevelsOf,
    id: String,
    owner: &str,
    guards: &[String; 2],
    beat: Beat,
) -> Result<PlannedCamp, AreaError> {
    let start = beat.line[0];
    let land = beat.line.iter().map(|p| land_level(field, continent, *p)).max().unwrap_or(1);
    let level = land + roads.walk.over;
    for g in guards {
        let fits = levels(g).ok_or_else(|| AreaError(format!("roads.json: no creature {g} ({owner})")))?;
        if !(fits[0]..=fits[1]).contains(&level) {
            return Err(AreaError(format!(
                "roads.json: {id} needs guards of level {level}, and {g} is {fits:?} (bestiary)"
            )));
        }
    }
    let mob = |i: usize| PlannedMob {
        creature: guards[i].clone(),
        level,
        role: None,
        at: [[0.0; 2], BESIDE][i],
        yaw_deg: 0.0,
    };
    Ok(PlannedCamp {
        name: "Road guards".into(),
        region: continent.map.regions[continent.region_index(start[0], start[1])].id.clone(),
        recipe: RECIPE.into(),
        at: start,
        level: land,
        seed: 0,
        site: None,
        stage: Default::default(),
        patrol: Some((beat.line.iter().map(|p| [p[0] - start[0], p[1] - start[1]]).collect(), roads.walk.pause_s)),
        mobs: vec![mob(0), mob(1)],
        pocket: None,
        faction: Some(owner.into()),
        active: vec!["always".into()],
        starter: false,
        window: None,
        beat: Some(beat),
        id,
    })
}

fn length(line: &[P2]) -> f32 {
    line.windows(2).map(|w| flat::dist(w[0], w[1])).sum()
}

/// The place `d` metres along `line`.
fn at(line: &[P2], d: f32) -> P2 {
    let mut left = d;
    for w in line.windows(2) {
        let l = flat::dist(w[0], w[1]);
        if left <= l && l > 0.0 {
            return [0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * (left / l).max(0.0));
        }
        left -= l;
    }
    line[line.len() - 1]
}

/// How far `p` is off `line`, and how far along it the nearest place lies.
fn along(line: &[P2], p: P2) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    let mut before = 0.0;
    for w in line.windows(2) {
        let (off, t) = flat::to_line(p, w[0], w[1]);
        let l = flat::dist(w[0], w[1]);
        if off < best.0 {
            best = (off, before + l * t);
        }
        before += l;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> WorldMap {
        WorldMap::load(&solvane_base::repo::data(), "Veridia").unwrap()
    }

    /// Every road of the map says whose it is, and what is wrong is named.
    #[test]
    fn every_road_has_an_owner_or_nobody() {
        let map = map();
        let mut roads = Roads::load(&solvane_base::repo::data(), &map).unwrap();
        assert_eq!(roads.roads.len(), map.roads.len());
        let brine = roads.roads.get_mut("brine_run").unwrap();
        brine.stretches[0].owner = "the_tax_office".into();
        brine.stretches.push(Stretch { owner: NOBODY.into(), to: None, ends_at: None });
        roads.roads.remove("slag_road");
        let why = roads.faults(&map).join("; ");
        for says in ["no owner the_tax_office", "every stretch but the last", "slag_road has no entry"] {
            assert!(why.contains(says), "{says}: {why}");
        }
    }

    #[test]
    fn a_place_along_a_road_is_found_again() {
        let line = [[0.0, 0.0], [100.0, 0.0], [100.0, 50.0]];
        assert_eq!(at(&line, 120.0), [100.0, 20.0]);
        assert_eq!(along(&line, [104.0, 20.0]), (4.0, 120.0));
        let beat = Beat { road: "x".into(), line: line.to_vec(), reach_m: 25.0, phase: 0.0, from: Population::Low };
        assert!(beat.covers([50.0, -24.0]) && !beat.covers([50.0, 26.0]) && beat.length() == 150.0);
    }
}
