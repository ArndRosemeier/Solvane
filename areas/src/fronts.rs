//! War fronts (`data/world/<continent>/fronts.json`): camps that never stop
//! fighting over the ground between them.
//!
//! A **war** has two sides and one or more **stretches**, each a [`Front`] of
//! its own: two camps, their levels, and the axis from one gate to the other.
//! The **line** is where the two ranks meet, 0 at side 0's gate and 1 at side
//! 1's. It sways by the world's clock, and whoever helps a side pushes it,
//! there and a little on the stretches beside it. Each soldier keeps a lane
//! along the axis and stands behind the line on it. This module says where;
//! the game's host moves the line and the soldiers.

use crate::world::WorldMap;
use crate::{bad, read, AreaError};
use serde::Deserialize;
use solvane_base::flat;
use solvane_base::standing::StandingGate;
use std::collections::BTreeMap;
use std::path::Path;

/// `fronts.json`.
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
struct FrontFile {
    #[serde(default, rename = "note")]
    _note: String,
    /// How every war is fought.
    ways: Ways,
    wars: Vec<War>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
struct War {
    id: String,
    sides: [Host; 2],
    /// In order: neighbours in the list are neighbours in the war.
    stretches: Vec<Stretch>,
}

/// The people one side sends to all its stretches.
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
struct Host {
    faction: String,
    takes: StandingGate,
    first: Vec<Rank>,
    second: Vec<Rank>,
    guards: Vec<Rank>,
    champion: Rank,
}

/// A kind of soldier, and where its level lies between the lowest (0) and
/// the highest (1) of the stretch it is sent to.
#[derive(Deserialize, Debug, Clone)]
struct Rank(String, f32);

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
struct Stretch {
    id: String,
    name: String,
    levels: [u32; 2],
    /// The camp of each side: places of the map.
    camps: [String; 2],
    field: Field,
    /// Who stands in for a kind of soldier here.
    #[serde(default)]
    instead: BTreeMap<String, String>,
    /// What the war has left and posted in the country round it.
    #[serde(default)]
    works: Vec<Work>,
}

/// A small place of a war out in the country round a stretch and on the way
/// to the next one (found by the `front_works` example).
#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Work {
    pub kind: WorkKind,
    pub at: [f32; 2],
    /// Where it looks: from side 0 to side 1, or toward the enemy of its own.
    pub yaw: f32,
    /// Whose it is; a clash and what lies abandoned are nobody's.
    #[serde(default)]
    pub side: Option<usize>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkKind {
    /// A few soldiers at a fire behind stakes.
    Picket,
    /// Bowmen by a lookout tower.
    Watch,
    /// Two bands who met by chance.
    Clash,
    /// Where a waggon train burnt.
    Wreck,
    /// Where they bury their dead.
    Graves,
}

impl Work {
    /// The ranks of `side` who are here, and where each stands in the
    /// work's own metres (its enemy ahead, along +z).
    pub fn posts(&self, side: usize) -> &'static [(Post, [f32; 2])] {
        match self.kind {
            _ if self.side.is_some_and(|s| s != side) => &[],
            WorkKind::Picket => &[
                (Post::Guard(0), [-1.6, 4.6]),
                (Post::First(0), [1.8, 4.2]),
                (Post::Second(1), [3.4, 1.4]),
            ],
            WorkKind::Watch => &[(Post::Second(0), [-1.4, 3.6]), (Post::Guard(1), [1.6, 3.8])],
            WorkKind::Clash => &[
                (Post::First(0), [-2.6, -5.0]),
                (Post::First(2), [2.4, -5.4]),
                (Post::Second(0), [0.2, -11.0]),
            ],
            WorkKind::Wreck | WorkKind::Graves => &[],
        }
    }

    /// The ways of those who come back to a clash with each wave; elsewhere
    /// nobody does.
    pub fn lanes(&self, side: usize) -> Vec<Lane> {
        if self.kind != WorkKind::Clash {
            return vec![];
        }
        let own = self.frame(side);
        let lane = |(_, [x, z]): &(Post, [f32; 2])| Lane {
            from: own.to_world([*x, -CLASH_M]),
            to: own.to_world([*x, CLASH_M]),
            behind_m: -z,
        };
        self.posts(side).iter().map(lane).collect()
    }

    /// The work as `side` stands in it. A clash is laid out from side 0's
    /// end; side 1 comes from the other.
    pub fn frame(&self, side: usize) -> flat::Frame<f32> {
        let turned = self.side.is_none() && side == 1;
        flat::Frame::new(self.at, if turned { self.yaw + 180.0 } else { self.yaw })
    }
}

/// Those who come back to a clash come from this far off (m).
const CLASH_M: f32 = 32.0;

/// A soldier of a side, by rank and number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Post {
    First(usize),
    Second(usize),
    Guard(usize),
}

/// What the ground between two camps is littered and barred with.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    /// Burnt carts and stakes.
    Wrecks,
    /// Trampled pasture: hurdles, broken fences, few dead yet.
    Pasture,
    /// Felled thorn trees, the points toward each other.
    Thorns,
    /// Bones and totems, an old killing ground.
    Bones,
    /// Wells both sides want.
    Wells,
    /// Ponds where linen was bleached, its racks still hung.
    Ponds,
    /// Rows of pyres that never quite go out.
    Pyres,
    /// A burial field with the bells brought out to it.
    Bells,
    /// Old vineyard walls, taken and lost.
    Terraces,
    /// Columns of a road, all fallen one way.
    Columns,
    /// Fang-stones where the Scale-Kin leave their skins.
    Skins,
    /// Ice furrowed by claws, hammers dropped on it.
    Furrows,
    /// Where the mammoths of the baggage train fell.
    Mammoths,
    /// A hatching ground, trampled.
    Clutch,
}

/// The ground of a work reaches this far (m).
const WORK_M: f32 = 45.0;

/// How a war is fought, on every stretch alike.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ways {
    /// How far a camp's gate is from its middle (m).
    pub gate_m: f32,
    /// Metres between two lanes.
    pub lane_gap_m: f32,
    /// How far behind the line the first and the second rank stand (m).
    pub rank_m: [f32; 2],
    /// How far the line sways by itself (share of the axis either way), and
    /// how long its two swings take (s).
    pub sway: f32,
    pub sway_s: [f32; 2],
    /// How near the line comes to a gate (share of the axis).
    pub reach: f32,
    /// How far one enemy slain with a player's help pushes the line, and
    /// the time in which half of it is lost again (s).
    pub push: f32,
    pub push_half_s: f32,
    /// The share of a push that the stretches next to it feel, and what a
    /// slain champion is worth there (in such pushes).
    pub lean: f32,
    pub champion_pushes: f32,
    /// How fast the line moves (m/s), and the soldiers march (m/s).
    pub line_mps: f32,
    pub march_mps: f32,
    /// Fresh soldiers leave each camp together this often (s).
    pub wave_s: f32,
    /// How long a side remembers who fought for it (s).
    pub sworn_s: f32,
    /// How long a side whose champion fell sends nobody (s).
    pub broken_s: f32,
    /// What a soldier's death pays, as a share of the usual XP and loot:
    /// they come back much sooner than other foes.
    pub pay: f32,
    /// The share of a soldier's wounds a player must have dealt to be paid.
    pub least_share: f32,
}

/// One stretch of a war, ready to be fought over.
#[derive(Debug, Clone, PartialEq)]
pub struct Front {
    pub id: String,
    pub name: String,
    pub war: String,
    pub levels: [u32; 2],
    pub field: Field,
    pub ways: Ways,
    pub sides: [Side; 2],
    /// The camps' middles.
    pub at: [[f32; 2]; 2],
    /// The first stretch of its war (an index into the continent's fronts).
    pub first: usize,
    /// The stretches next to this one (indices into the continent's fronts).
    pub beside: Vec<usize>,
    pub works: Vec<Work>,
    /// How far from its middle anything of it lies (m).
    pub span_m: f32,
}

/// One side of a front.
#[derive(Debug, Clone, PartialEq)]
pub struct Side {
    /// Its camp: a place of the map.
    pub camp: String,
    pub faction: String,
    /// Whom it takes to fight beside it. It lets them walk through, too; all
    /// others it meets as its faction does anywhere.
    pub takes: StandingGate,
    /// Those who hold the line; the first rank and the second.
    pub first: Vec<Soldier>,
    pub second: Vec<Soldier>,
    /// Those who keep the camp.
    pub guards: Vec<Soldier>,
    /// Who leads them. While the champion is down, no fresh soldiers come.
    pub champion: Soldier,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Soldier {
    pub creature: String,
    pub level: u32,
}

/// One soldier's way: from its own gate to the enemy's, and how far behind
/// the line it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct Lane {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub behind_m: f32,
}

impl Side {
    fn new(host: &Host, camp: &str, s: &Stretch) -> Side {
        let [low, high] = s.levels;
        let soldier = |Rank(creature, at): &Rank| Soldier {
            creature: s.instead.get(creature).unwrap_or(creature).clone(),
            level: low + ((high - low) as f32 * at).round() as u32,
        };
        let all = |ranks: &[Rank]| ranks.iter().map(soldier).collect();
        Side {
            camp: camp.into(),
            faction: host.faction.clone(),
            takes: host.takes.clone(),
            first: all(&host.first),
            second: all(&host.second),
            guards: all(&host.guards),
            champion: soldier(&host.champion),
        }
    }

    /// Who stands at `post`; a side with fewer of a rank sends the first.
    pub fn at(&self, post: Post) -> &Soldier {
        let (rank, i) = match post {
            Post::First(i) => (&self.first, i),
            Post::Second(i) => (&self.second, i),
            Post::Guard(i) => (&self.guards, i),
        };
        rank.get(i).or(rank.first()).unwrap_or(&self.first[0])
    }

    /// Everyone this side sends.
    pub fn soldiers(&self) -> impl Iterator<Item = &Soldier> {
        (self.first.iter().chain(&self.second).chain(&self.guards)).chain([&self.champion])
    }
}

impl Front {
    /// The fronts of the continent whose files lie in `world`, their camps
    /// found on its `map`. A continent without the file has none.
    pub fn load_all(world: &Path, map: &WorldMap) -> Result<Vec<Front>, AreaError> {
        let path = world.join("fronts.json");
        if !path.exists() {
            return Ok(vec![]);
        }
        let file: FrontFile = read(&path)?;
        let mut all: Vec<Front> = vec![];
        for war in &file.wars {
            let (first, n) = (all.len(), war.stretches.len());
            for (i, s) in war.stretches.iter().enumerate() {
                let mut at = [[0.0; 2]; 2];
                for (at, camp) in at.iter_mut().zip(&s.camps) {
                    let Some(p) = map.places.iter().find(|p| p.id == *camp) else {
                        return bad(format!("front {}: the map has no place {camp}", s.id));
                    };
                    *at = p.at;
                }
                let ranks = war.sides.iter().flat_map(|h| {
                    h.first
                        .iter()
                        .chain(&h.second)
                        .chain(&h.guards)
                        .chain([&h.champion])
                });
                if s.levels[0] < 1
                    || s.levels[1] < s.levels[0]
                    || ranks.into_iter().any(|r| !(0.0..=1.0).contains(&r.1))
                {
                    return bad(format!(
                        "front {}: levels rise from 1, ranks lie between them (0 to 1)",
                        s.id
                    ));
                }
                let centre = [0, 1].map(|k| (at[0][k] + at[1][k]) * 0.5);
                let far = s
                    .works
                    .iter()
                    .map(|w| flat::dist(w.at, centre))
                    .fold(flat::dist(at[0], at[1]), f32::max);
                let front = Front {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    war: war.id.clone(),
                    levels: s.levels,
                    field: s.field,
                    ways: file.ways.clone(),
                    sides: [0, 1].map(|k| Side::new(&war.sides[k], &s.camps[k], s)),
                    at,
                    first,
                    works: s.works.clone(),
                    span_m: far + WORK_M,
                    beside: [i.checked_sub(1), Some(i + 1).filter(|k| *k < n)]
                        .into_iter()
                        .flatten()
                        .map(|k| first + k)
                        .collect(),
                };
                front.check()?;
                all.push(front);
            }
        }
        Ok(all)
    }

    fn check(&self) -> Result<(), AreaError> {
        let w = &self.ways;
        let positive = [
            w.lane_gap_m,
            w.push_half_s,
            w.line_mps,
            w.march_mps,
            w.wave_s,
            w.sworn_s,
            w.broken_s,
            w.sway_s[0],
            w.sway_s[1],
        ];
        let share = |v: f32| (0.0..=1.0).contains(&v);
        if positive.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || ![w.sway, w.push, w.lean, w.pay, w.least_share]
                .into_iter()
                .all(share)
            || !(0.02..0.5).contains(&w.reach)
            || w.champion_pushes < 0.0
        {
            return bad(format!("front {}: a number is out of range", self.id));
        }
        if self.sides.iter().any(|s| s.first.is_empty())
            || self.sides[0].faction == self.sides[1].faction
        {
            return bad(format!(
                "front {}: two factions with a first rank each",
                self.id
            ));
        }
        let sided =
            |w: &Work| w.side.is_some() == matches!(w.kind, WorkKind::Picket | WorkKind::Watch);
        if !self
            .works
            .iter()
            .all(|w| sided(w) && w.side.is_none_or(|s| s < 2))
        {
            return bad(format!(
                "front {}: pickets and watches have a side (0 or 1), nothing else has",
                self.id
            ));
        }
        if self.length_m() < 60.0 {
            return bad(format!(
                "front {}: its camps are too near each other",
                self.id
            ));
        }
        Ok(())
    }

    /// The way from side 0 to side 1 (a unit vector).
    pub fn ahead(&self) -> [f32; 2] {
        let d = flat::dist(self.at[0], self.at[1]).max(1e-3);
        [
            (self.at[1][0] - self.at[0][0]) / d,
            (self.at[1][1] - self.at[0][1]) / d,
        ]
    }

    /// The point `share` along the axis (0: side 0's gate, 1: side 1's) and
    /// `across` metres to its right.
    pub fn point(&self, share: f32, across: f32) -> [f32; 2] {
        let a = self.ahead();
        let d = self.ways.gate_m + share * self.length_m();
        [
            self.at[0][0] + a[0] * d + a[1] * across,
            self.at[0][1] + a[1] * d - a[0] * across,
        ]
    }

    /// From gate to gate (m).
    pub fn length_m(&self) -> f32 {
        flat::dist(self.at[0], self.at[1]) - 2.0 * self.ways.gate_m
    }

    /// The middle of the front.
    pub fn centre(&self) -> [f32; 2] {
        self.point(0.5, 0.0)
    }

    /// Whether `p` is on the front's ground: between the camps or in them.
    pub fn holds(&self, p: [f32; 2]) -> bool {
        let d = flat::dist(p, self.centre());
        d < self.span_m
            && (d < flat::dist(self.at[0], self.at[1]) * 0.5 + self.ways.gate_m + 25.0
                || self.works.iter().any(|w| flat::dist(p, w.at) < WORK_M))
    }

    /// Which side `faction` is here.
    pub fn side_of(&self, faction: &str) -> Option<usize> {
        self.sides.iter().position(|s| s.faction == faction)
    }

    /// Where the line would be at `now` with `push` won by side 0 (a share
    /// of the axis, negative when side 1 won it).
    pub fn line_at(&self, now: f64, push: f32) -> f32 {
        let swing = |period: f32| (now / f64::from(period) * std::f64::consts::TAU).sin() as f32;
        let sway =
            self.ways.sway * (0.7 * swing(self.ways.sway_s[0]) + 0.3 * swing(self.ways.sway_s[1]));
        (0.5 + sway + push).clamp(self.ways.reach, 1.0 - self.ways.reach)
    }

    /// When the next fresh soldiers of `side` set out, at `after` or later.
    /// The two camps take turns.
    pub fn next_wave(&self, side: usize, after: f32) -> f32 {
        let phase = self.ways.wave_s * 0.5 * side as f32;
        ((after - phase) / self.ways.wave_s).ceil() * self.ways.wave_s + phase
    }

    /// The lanes of `side`'s soldiers: the first rank, then the second,
    /// spread evenly about the axis and each rank in the other's gaps.
    pub fn lanes(&self, side: usize) -> Vec<Lane> {
        let s = &self.sides[side];
        let rank = |n: usize, behind_m: f32, shift: f32| {
            (0..n).map(move |i| {
                let across = (i as f32 - (n as f32 - 1.0) * 0.5 + shift) * self.ways.lane_gap_m;
                let gates = [self.point(0.0, across), self.point(1.0, across)];
                Lane {
                    from: gates[side],
                    to: gates[1 - side],
                    behind_m,
                }
            })
        };
        rank(s.first.len(), self.ways.rank_m[0], 0.0)
            .chain(rank(s.second.len(), self.ways.rank_m[1], 0.25))
            .collect()
    }
}

impl Lane {
    /// How far along the lane (share) its soldier of `side` stands when the
    /// line is at `line`.
    pub fn share(&self, side: usize, line: f32) -> f32 {
        let own = if side == 0 { line } else { 1.0 - line };
        let length = flat::dist(self.from, self.to).max(1.0);
        (own - self.behind_m / length).clamp(0.0, 1.0)
    }

    pub fn point(&self, share: f32) -> [f32; 2] {
        [0, 1].map(|i| self.from[i] + (self.to[i] - self.from[i]) * share)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn front() -> Front {
        let soldiers = |n: usize| {
            vec![
                Soldier {
                    creature: "x".into(),
                    level: 15
                };
                n
            ]
        };
        let side = |f: &str| Side {
            camp: f.into(),
            faction: f.into(),
            takes: StandingGate {
                faction: f.into(),
                tier: None,
                under: None,
            },
            first: soldiers(4),
            second: soldiers(2),
            guards: vec![],
            champion: soldiers(1).remove(0),
        };
        Front {
            id: "f".into(),
            name: "F".into(),
            sides: [side("a"), side("b")],
            war: "w".into(),
            levels: [15, 15],
            field: Field::Wrecks,
            first: 0,
            works: vec![],
            span_m: 300.0,
            beside: vec![],
            ways: Ways {
                gate_m: 16.0,
                lane_gap_m: 5.0,
                rank_m: [4.0, 13.0],
                sway: 0.14,
                sway_s: [600.0, 230.0],
                reach: 0.13,
                push: 0.03,
                push_half_s: 300.0,
                lean: 0.3,
                champion_pushes: 5.0,
                line_mps: 0.6,
                march_mps: 3.0,
                wave_s: 50.0,
                sworn_s: 600.0,
                broken_s: 240.0,
                pay: 0.5,
                least_share: 0.3,
            },
            at: [[0.0, 0.0], [200.0, 0.0]],
        }
    }

    #[test]
    fn the_two_ranks_face_each_other_across_the_line_wherever_it_is() {
        let f = front();
        assert_eq!(f.length_m(), 168.0);
        for line in [0.13, 0.5, 0.87] {
            let x = f.point(line, 0.0)[0];
            for (side, sign) in [(0, 1.0), (1, -1.0)] {
                for (i, lane) in f.lanes(side).iter().enumerate() {
                    let p = lane.point(lane.share(side, line));
                    let behind = (x - p[0]) * sign;
                    let want = f.ways.rank_m[usize::from(i >= 4)];
                    assert!(
                        (behind - want).abs() < 0.01,
                        "side {side} mob {i}: {behind}"
                    );
                }
            }
            // No two of a side share a lane.
            let mut across: Vec<f32> = f.lanes(0).iter().map(|l| l.from[1]).collect();
            across.sort_by(f32::total_cmp);
            assert!(across.windows(2).all(|w| w[1] - w[0] > 1.0), "{across:?}");
        }
    }

    #[test]
    fn the_line_sways_by_itself_and_only_help_takes_it_to_a_gate() {
        let f = front();
        let alone: Vec<f32> = (0..2000).map(|s| f.line_at(f64::from(s), 0.0)).collect();
        let (lo, hi) = alone
            .iter()
            .fold((1f32, 0f32), |(l, h), v| (l.min(*v), h.max(*v)));
        assert!(
            lo > 0.33 && lo < 0.42 && hi > 0.58 && hi < 0.67,
            "{lo} {hi}"
        );
        assert_eq!(f.line_at(0.0, 0.9), 0.87);
        assert_eq!(f.line_at(0.0, -0.9), 0.13);
    }

    #[test]
    fn the_camps_take_turns_sending_fresh_soldiers() {
        let f = front();
        assert_eq!(f.next_wave(0, 101.0), 150.0);
        assert_eq!(f.next_wave(1, 101.0), 125.0);
        assert_eq!(f.next_wave(0, 150.0), 150.0);
    }

    fn veridia() -> (WorldMap, Vec<Front>) {
        let data = solvane_base::repo::data();
        let map = WorldMap::load(data, "veridia").unwrap();
        let fronts = Front::load_all(&data.join("world/veridia"), &map).unwrap();
        (map, fronts)
    }

    #[test]
    fn the_fronts_of_veridia_stand_on_its_map_off_the_roads() {
        let (map, fronts) = veridia();
        assert!(!fronts.is_empty());
        for f in &fronts {
            for r in &map.roads {
                for share in [0.0, 0.5, 1.0] {
                    let d = crate::world::polyline_distance(&r.line, f.point(share, 0.0), false);
                    assert!(d > 120.0, "{} is {d:.0} m from {}", f.id, r.id);
                }
            }
            // A camp looks at the nearest camp of another craft: its enemy's.
            for side in [0, 1] {
                let own = map
                    .places
                    .iter()
                    .find(|p| p.id == f.sides[side].camp)
                    .unwrap();
                let foe = own.outpost.unwrap().foe_of(own, &map.places).unwrap();
                assert_eq!(foe.id, f.sides[1 - side].camp, "{}", own.id);
            }
        }
        // Neighbours stand far enough apart to be fought one at a time.
        for (i, a) in fronts.iter().enumerate() {
            for b in &fronts[i + 1..] {
                let d = flat::dist(a.centre(), b.centre());
                assert!(d > 380.0, "{} and {}: {d:.0} m", a.id, b.id);
            }
        }
    }

    /// The door of a delve once opened in the middle of a war camp: only the
    /// dungeons built by hand had been asked.
    #[test]
    fn no_front_lies_on_the_mouth_of_a_dungeon() {
        #[derive(Deserialize)]
        struct Sites {
            sites: Vec<Site>,
        }
        #[derive(Deserialize)]
        struct Site {
            id: String,
            at: [f32; 2],
        }
        let (_, fronts) = veridia();
        let world = solvane_base::repo::data().join("world/veridia");
        for file in ["delves.json", "hollows.json"] {
            let doors: Sites = solvane_base::files::read_json(&world.join(file)).unwrap();
            assert!(!doors.sites.is_empty(), "{file}");
            for (f, door) in fronts
                .iter()
                .flat_map(|f| doors.sites.iter().map(move |d| (f, d)))
            {
                let strip = crate::world::polyline_distance(&f.at, door.at, false);
                assert!(
                    strip > 100.0,
                    "{} is {strip:.0} m from the door of {}",
                    f.id,
                    door.id
                );
                for w in &f.works {
                    let d = flat::dist(w.at, door.at);
                    assert!(
                        d > 100.0,
                        "a work of {} is {d:.0} m from the door of {}",
                        f.id,
                        door.id
                    );
                }
            }
        }
    }

    /// Whoever outgrows one stretch finds the next: no level is left out
    /// between the lowest and the highest of a war.
    #[test]
    fn a_war_has_a_stretch_for_every_level_on_its_way() {
        let (_, fronts) = veridia();
        for (i, f) in fronts.iter().enumerate() {
            for &n in &f.beside {
                assert!(fronts[n].beside.contains(&i) && fronts[n].war == f.war);
                if n > i {
                    assert!(
                        fronts[n].levels[0] <= f.levels[1] + 1,
                        "{} to {}",
                        f.id,
                        fronts[n].id
                    );
                }
            }
        }
    }
}
