//! War fronts (`data/world/<continent>/fronts.json`): two camps that never
//! stop fighting over the ground between them.
//!
//! A front is an axis from one camp's gate to the other's. The **line** is
//! where the two ranks meet, 0 at side 0's gate and 1 at side 1's. It sways
//! by the world's clock, and whoever helps a side pushes it. Each soldier
//! keeps a lane along the axis and stands behind the line on it. This module
//! says where; the game's host moves the line and the soldiers.

use crate::world::WorldMap;
use crate::{bad, read, AreaError};
use serde::Deserialize;
use solvane_base::flat;
use solvane_base::standing::StandingGate;
use std::path::Path;

/// `fronts.json`.
#[derive(Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct FrontFile {
    #[serde(default)]
    pub note: String,
    pub fronts: Vec<Front>,
}

/// One war front.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Front {
    pub id: String,
    pub name: String,
    pub sides: [Side; 2],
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
    /// The camps' middles, from the map (`FrontFile::load`).
    #[serde(skip)]
    pub at: [[f32; 2]; 2],
}

/// One side of a front.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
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

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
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

impl FrontFile {
    /// The fronts of the continent whose files lie in `world`, their camps
    /// found on its `map`. A continent without the file has none.
    pub fn load(world: &Path, map: &WorldMap) -> Result<FrontFile, AreaError> {
        let path = world.join("fronts.json");
        if !path.exists() {
            return Ok(FrontFile::default());
        }
        let mut file: FrontFile = read(&path)?;
        for f in &mut file.fronts {
            f.place_on(map)?;
            f.check()?;
        }
        Ok(file)
    }
}

impl Front {
    fn place_on(&mut self, map: &WorldMap) -> Result<(), AreaError> {
        for (at, side) in self.at.iter_mut().zip(&self.sides) {
            let Some(p) = map.places.iter().find(|p| p.id == side.camp) else {
                return bad(format!("front {}: the map has no place {}", self.id, side.camp));
            };
            *at = p.at;
        }
        Ok(())
    }

    fn check(&self) -> Result<(), AreaError> {
        let positive = [
            self.lane_gap_m, self.push_half_s, self.line_mps, self.march_mps, self.wave_s,
            self.sworn_s, self.broken_s, self.sway_s[0], self.sway_s[1],
        ];
        let share = |v: f32| (0.0..=1.0).contains(&v);
        if positive.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || ![self.sway, self.push, self.pay, self.least_share].into_iter().all(share)
            || !(0.02..0.5).contains(&self.reach)
        {
            return bad(format!("front {}: a number is out of range", self.id));
        }
        if self.sides.iter().any(|s| s.first.is_empty()) || self.sides[0].faction == self.sides[1].faction {
            return bad(format!("front {}: two factions with a first rank each", self.id));
        }
        if self.length_m() < 60.0 {
            return bad(format!("front {}: its camps are too near each other", self.id));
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
        let d = self.gate_m + share * self.length_m();
        [
            self.at[0][0] + a[0] * d + a[1] * across,
            self.at[0][1] + a[1] * d - a[0] * across,
        ]
    }

    /// From gate to gate (m).
    pub fn length_m(&self) -> f32 {
        flat::dist(self.at[0], self.at[1]) - 2.0 * self.gate_m
    }

    /// The middle of the front.
    pub fn centre(&self) -> [f32; 2] {
        self.point(0.5, 0.0)
    }

    /// Whether `p` is on the front's ground: between the camps or in them.
    pub fn holds(&self, p: [f32; 2]) -> bool {
        flat::dist(p, self.centre()) < flat::dist(self.at[0], self.at[1]) * 0.5 + self.gate_m + 25.0
    }

    /// Which side `faction` is here.
    pub fn side_of(&self, faction: &str) -> Option<usize> {
        self.sides.iter().position(|s| s.faction == faction)
    }

    /// Where the line would be at `now` with `push` won by side 0 (a share
    /// of the axis, negative when side 1 won it).
    pub fn line_at(&self, now: f64, push: f32) -> f32 {
        let swing = |period: f32| (now / f64::from(period) * std::f64::consts::TAU).sin() as f32;
        let sway = self.sway * (0.7 * swing(self.sway_s[0]) + 0.3 * swing(self.sway_s[1]));
        (0.5 + sway + push).clamp(self.reach, 1.0 - self.reach)
    }

    /// When the next fresh soldiers of `side` set out, at `after` or later.
    /// The two camps take turns.
    pub fn next_wave(&self, side: usize, after: f32) -> f32 {
        let phase = self.wave_s * 0.5 * side as f32;
        ((after - phase) / self.wave_s).ceil() * self.wave_s + phase
    }

    /// The lanes of `side`'s soldiers: the first rank, then the second,
    /// spread evenly about the axis and each rank in the other's gaps.
    pub fn lanes(&self, side: usize) -> Vec<Lane> {
        let s = &self.sides[side];
        let rank = |n: usize, behind_m: f32, shift: f32| {
            (0..n).map(move |i| {
                let across = (i as f32 - (n as f32 - 1.0) * 0.5 + shift) * self.lane_gap_m;
                let gates = [self.point(0.0, across), self.point(1.0, across)];
                Lane {
                    from: gates[side],
                    to: gates[1 - side],
                    behind_m,
                }
            })
        };
        rank(s.first.len(), self.rank_m[0], 0.0)
            .chain(rank(s.second.len(), self.rank_m[1], 0.25))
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
            vec![Soldier { creature: "x".into(), level: 15 }; n]
        };
        let side = |f: &str| Side {
            camp: f.into(),
            faction: f.into(),
            takes: StandingGate { faction: f.into(), tier: None, under: None },
            first: soldiers(4),
            second: soldiers(2),
            guards: vec![],
            champion: soldiers(1).remove(0),
        };
        Front {
            id: "f".into(),
            name: "F".into(),
            sides: [side("a"), side("b")],
            gate_m: 16.0,
            lane_gap_m: 5.0,
            rank_m: [4.0, 13.0],
            sway: 0.14,
            sway_s: [600.0, 230.0],
            reach: 0.13,
            push: 0.03,
            push_half_s: 300.0,
            line_mps: 0.6,
            march_mps: 3.0,
            wave_s: 50.0,
            sworn_s: 600.0,
            broken_s: 240.0,
            pay: 0.5,
            least_share: 0.3,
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
                    let want = f.rank_m[usize::from(i >= 4)];
                    assert!((behind - want).abs() < 0.01, "side {side} mob {i}: {behind}");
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
        let (lo, hi) = alone.iter().fold((1f32, 0f32), |(l, h), v| (l.min(*v), h.max(*v)));
        assert!(lo > 0.33 && lo < 0.42 && hi > 0.58 && hi < 0.67, "{lo} {hi}");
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

    #[test]
    fn the_fronts_of_veridia_stand_on_its_map_off_the_roads() {
        let data = solvane_base::repo::data();
        let map = WorldMap::load(data, "veridia").unwrap();
        let file = FrontFile::load(&data.join("world/veridia"), &map).unwrap();
        assert!(!file.fronts.is_empty());
        for f in &file.fronts {
            for r in &map.roads {
                for share in [0.0, 0.5, 1.0] {
                    let d = crate::world::polyline_distance(&r.line, f.point(share, 0.0), false);
                    assert!(d > 120.0, "{} is {d:.0} m from {}", f.id, r.id);
                }
            }
        }
    }
}
