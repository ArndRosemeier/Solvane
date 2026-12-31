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
/// And whoever falls upon them.
pub const FOES_RECIPE: &str = "road_foes";

/// So much fits on a board.
const SIGN_LONG: usize = 24;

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
    /// What a signpost calls a road that is nobody's.
    pub nobody_sign: String,
    #[serde(default)]
    pub foes_note: String,
    /// Who falls upon the guards now and then, by the region where their beat
    /// begins: the first whose levels fit, and how many. (A creature hostile
    /// to every watch.)
    pub foes: BTreeMap<String, Vec<(String, u32)>>,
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
    /// Nobody on a road is above this (the bestiary ends there).
    pub level_most: u32,
    /// How long they stop at each end.
    pub pause_s: [f32; 2],
    /// What roams the wild goes on its rounds no nearer to a road with guards.
    pub wild_off_m: f32,
    pub trouble: Trouble,
}

/// Now and then one comes upon a pair that is in a fight, or dead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Trouble {
    /// The world's clock is cut into turns of so many seconds.
    pub every_s: f32,
    /// How many of a beat's turns have trouble, as a share.
    pub chance: f32,
    /// How many of those find the pair dead; the others find it fighting.
    pub dead: f32,
    /// Its foes are so many levels above the land.
    pub foes_over: u32,
}

#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    /// What a signpost calls them where their road begins.
    pub sign: String,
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
    pub trouble: Trouble,
    /// These are not the guards but who falls upon them; they are there
    /// only while there is a fight.
    pub foes: bool,
}

/// What a turn of trouble finds: where on the beat, and whether the guards are dead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    /// Metres along the beat's line.
    pub on: f32,
    pub dead: bool,
}

impl Beat {
    /// Whether `p` is near enough to the road for its guards.
    pub fn covers(&self, p: P2) -> bool {
        self.line.windows(2).any(|w| flat::to_line(p, w[0], w[1]).0 <= self.reach_m)
    }

    pub fn length(&self) -> f32 {
        length(&self.line)
    }

    /// The trouble on this beat when the world's clock is `clock_s`, if there
    /// is any: the same for a pair and its foes, and for every start.
    pub fn trouble_at(&self, clock_s: f64) -> Option<Found> {
        let t = &self.trouble;
        let turn = (clock_s / t.every_s as f64 + self.phase as f64).floor() as i64;
        let own = solvane_base::rng::name_hash(self.phase.to_bits() as u64, &self.road);
        let mut rng = Rng::new(hash3(own, turn, 0x7_20BB));
        (rng.f32() < t.chance).then(|| Found {
            on: self.length() * rng.range([0.2, 0.8]),
            dead: rng.f32() < t.dead,
        })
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

    /// What a signpost says of the road of `owner`.
    pub(crate) fn sign(&self, owner: &str) -> &str {
        self.owners.get(owner).map_or(&self.nobody_sign, |o| &o.sign)
    }

    /// Everything in the file that does not fit the map or itself.
    pub fn faults(&self, map: &WorldMap) -> Vec<String> {
        let mut why = vec![];
        let w = &self.walk;
        if !(w.shortest_m >= 60.0 && w.pair_every_m >= w.shortest_m && w.reach_m > 0.0 && w.wild_off_m >= w.reach_m)
            || !(w.pause_s[0] >= 0.0 && w.pause_s[0] <= w.pause_s[1])
        {
            why.push("walk: shortest_m from 60, pair_every_m no less, reach_m > 0, wild_off_m no less, pause_s from..to".into());
        }
        let t = &w.trouble;
        if !(t.every_s >= 600.0 && (0.0..=0.5).contains(&t.chance) && (0.0..=1.0).contains(&t.dead)) {
            why.push("walk.trouble: every_s from 600, chance 0..0.5, dead 0..1".into());
        }
        if self.foes.values().flatten().any(|(_, n)| !(1..=5).contains(n)) {
            why.push("foes: 1 to 5 of them".into());
        }
        for (id, _) in self.owners.iter().filter(|(_, o)| o.sign.is_empty() || o.sign.len() > SIGN_LONG) {
            why.push(format!("{id}: a sign of 1 to {SIGN_LONG} letters"));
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
        self.owner_within(continent, p, self.walk.reach_m)
    }

    /// Whether whoever belongs to `faction` goes on its rounds at `p`: on a
    /// road with guards, and near it, only the owner's own people do. A road
    /// without guards is crossed like any other land.
    pub fn roams(&self, continent: &Continent, faction: Option<&str>, p: P2) -> bool {
        self.owner_within(continent, p, self.walk.wild_off_m)
            .is_none_or(|own| faction == Some(own) || self.owners[own].guards.is_none())
    }

    fn owner_within(&self, continent: &Continent, p: P2, m: f32) -> Option<&str> {
        let near = continent.road_at(p[0], p[1]).filter(|r| r.distance <= m)?;
        let line = &continent.roads[near.road];
        let d = along(&line.line, p).1;
        let road = self.roads.get(&line.id)?;
        let own = road.stretches.iter().find(|s| s.to.is_none_or(|to| along(&line.line, to).1 > d))?;
        (own.owner != NOBODY).then_some(own.owner.as_str())
    }
}

/// The pairs of guards of every owned road, and their foes, as camps on the move.
pub(super) fn plan(
    continent: &Continent,
    roads: &Roads,
    field: &LevelField,
    levels: LevelsOf,
    seed: u64,
) -> Result<Vec<PlannedCamp>, AreaError> {
    let (mut out, mut why) = (vec![], std::collections::BTreeSet::new());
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
                    let beat = Beat {
                        road: line.id.clone(),
                        line: part.clone(),
                        reach_m: roads.walk.reach_m,
                        phase,
                        from,
                        trouble: roads.walk.trouble,
                        foes: false,
                    };
                    let id = format!("road_{}_{beats}{}", line.id, ["", "b"][n]);
                    let made = pair(continent, roads, field, levels, id, &s.owner, guards, beat)
                        .and_then(|pair| Ok([foes_of(roads, levels, &pair)?, pair]));
                    match made {
                        Ok(both) => out.extend(both),
                        Err(e) => why.extend([e.0]),
                    }
                }
                beats += 1;
            }
        }
    }
    if !why.is_empty() {
        return Err(AreaError(why.into_iter().collect::<Vec<_>>().join("\n")));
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
        && !continent.embassy_clearance(x, z, super::rules::EMBASSY_M)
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
    let level = (land + roads.walk.over).min(roads.walk.level_most);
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
        silk: None,
        statue: None,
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
        lantern: true,
        carries: None,
        id,
    })
}

/// Who falls upon a pair: on the same beat, and there only in a fight.
fn foes_of(roads: &Roads, levels: LevelsOf, guards: &PlannedCamp) -> Result<PlannedCamp, AreaError> {
    let (id, region) = (&guards.id, &guards.region);
    let level = (guards.level + roads.walk.trouble.foes_over).min(roads.walk.level_most);
    let mut found = None;
    for (creature, count) in roads.foes.get(region).into_iter().flatten() {
        let fits = levels(creature).ok_or_else(|| AreaError(format!("roads.json: no creature {creature} (foes)")))?;
        if found.is_none() && (fits[0]..=fits[1]).contains(&level) {
            found = Some((creature, count));
        }
    }
    let (creature, count) = found
        .ok_or_else(|| AreaError(format!("roads.json: {id} needs `foes` of level {level} in {region}, and there are none")))?;
    let mut foes = PlannedCamp {
        id: format!("{id}_foes"),
        name: "Raiders on the road".into(),
        recipe: FOES_RECIPE.into(),
        lantern: false,
        carries: None,
        faction: None,
        mobs: (0..*count).map(|i| PlannedMob {
            creature: creature.clone(),
            level,
            role: None,
            at: [i as f32 * 1.6 - 1.6, i as f32 * 0.7],
            yaw_deg: 0.0,
            silk: None,
            statue: None,
        }).collect(),
        ..guards.clone()
    };
    if let Some(beat) = &mut foes.beat {
        beat.foes = true;
    }
    Ok(foes)
}

pub(crate) fn length(line: &[P2]) -> f32 {
    line.windows(2).map(|w| flat::dist(w[0], w[1])).sum()
}

/// The place `d` metres along `line`.
pub(crate) fn at(line: &[P2], d: f32) -> P2 {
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
pub(crate) fn along(line: &[P2], p: P2) -> (f32, f32) {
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
        let trouble = Trouble { every_s: 100.0, chance: 0.25, dead: 0.5, foes_over: 1 };
        let beat = Beat { road: "x".into(), line: line.to_vec(), reach_m: 25.0, phase: 0.0, from: Population::Low, trouble, foes: false };
        assert!(beat.covers([50.0, -24.0]) && !beat.covers([50.0, 26.0]) && beat.length() == 150.0);
        // About a quarter of the turns have trouble, half of it is over, and
        // a turn keeps what it has from its first second to its last.
        let turns: Vec<_> = (0..400).map(|n| beat.trouble_at(n as f64 * 100.0 + 1.0)).collect();
        let (all, dead) = (turns.iter().flatten().count(), turns.iter().flatten().filter(|f| f.dead).count());
        assert!((70..130).contains(&all) && (all / 3..all * 2 / 3).contains(&dead), "{all} {dead}");
        assert!((0..400).all(|n| beat.trouble_at(n as f64 * 100.0 + 99.0) == turns[n]));
    }
}
