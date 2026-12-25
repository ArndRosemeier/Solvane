//! The way of the travelling merchant ship
//! ([`solvane_rules::happenings::ShipDef`]): from the open sea to where it
//! lies at anchor and out again, through deep water all along and under no
//! bridge. It is looked for outward from the anchor, bow and stern, so a
//! strand in a strait works as well as one on an open coast.
use super::herd_way::{off_span, round_off, SPAN_GAP_M};
use solvane_areas::continent::Continent;
use solvane_base::flat::Frame;
use solvane_rules::happenings::Landing;
#[cfg(test)]
use solvane_rules::happenings::{Happening, Kind, ShipDef};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// The lattice's cells, metres, and how far it reaches from the anchor.
const CELL_M: f32 = 12.0;
const REACH: i32 = 110;
/// It comes in sight, and is out of it, this far from the anchor.
const FAR_M: f32 = 1100.0;
/// Its keel and some water under it, this many cells round it. It anchors
/// in less, and feels its way out from there by the deeper side.
const DEPTH_M: f32 = 3.5;
const ROUND: i32 = 2;
const KEEL_M: f32 = 2.6;
const FEELS_M: f32 = 170.0;
const SHOAL_COSTS: u32 = 5;
/// Straight ahead and straight astern of the anchor it runs true this far.
const TRUE_M: f32 = 36.0;
/// Every so many cells of the found way become a point of it.
const THIN: usize = 5;

/// The way in, the anchor itself, and the way out: one line.
pub fn sea_way(continent: &Continent, landing: &Landing) -> Option<Vec<[f32; 2]>> {
    let [x, z, yaw] = landing.ship;
    let own = Frame::new([x, z], yaw);
    let sea = Sea::new(continent, own);
    let mut comes = sea.out(-1.0)?;
    let goes = sea.out(1.0)?;
    comes.reverse();
    let mut way = round_off(&comes);
    way.extend(round_off(&goes).into_iter().skip(1));
    Some(way)
}

/// What a hull can float over, asked once per cell.
struct Sea {
    own: Frame<f32>,
    /// How deep each cell is, by its place in the lattice; nothing under the bridge.
    deep: Vec<f32>,
}

const WIDE: i32 = REACH * 2 + 1;

fn index([i, k]: [i32; 2]) -> Option<usize> {
    let inside = |v: i32| (-REACH..=REACH).contains(&v);
    (inside(i) && inside(k)).then(|| ((k + REACH) * WIDE + i + REACH) as usize)
}

impl Sea {
    fn new(continent: &Continent, own: Frame<f32>) -> Self {
        let mut sea = Self { own, deep: vec![] };
        let cells = (-REACH..=REACH).flat_map(|k| (-REACH..=REACH).map(move |i| [i, k]));
        let level = continent.map.frame.sea_level_m;
        sea.deep = cells
            .map(|c| {
                let [x, z] = sea.at(c);
                let open = continent.coast_distance(x, z) < 0.0
                    && off_span(&continent.map, [x, z]) > SPAN_GAP_M;
                if open {
                    level - continent.height(x, z)
                } else {
                    0.0
                }
            })
            .collect();
        sea
    }

    fn at(&self, cell: [i32; 2]) -> [f32; 2] {
        self.own.to_world(cell.map(|v| v as f32 * CELL_M))
    }

    /// What a cell costs, as so many of open water.
    fn toll(&self, [i, k]: [i32; 2]) -> Option<u32> {
        let own = self.deep[index([i, k])?];
        let deep = |a, b| index([i + a, k + b]).is_none_or(|n| self.deep[n] >= DEPTH_M);
        if (-ROUND..=ROUND).all(|a| (-ROUND..=ROUND).all(|b| deep(a, b))) {
            return Some(1);
        }
        (own >= KEEL_M && (i as f32).hypot(k as f32) * CELL_M < FEELS_M).then_some(SHOAL_COSTS)
    }

    /// The shortest way from the anchor out of sight, setting out ahead (1)
    /// or astern (-1).
    fn out(&self, sign: f32) -> Option<Vec<[f32; 2]>> {
        let first = [0, (sign * TRUE_M / CELL_M) as i32];
        // It turns no circle round its own anchor.
        let toll = |c: [i32; 2]| {
            let by_anchor = c[0].abs().max(c[1].abs()) as f32 * CELL_M < TRUE_M * 3.0;
            let back = by_anchor && c[1] * first[1].signum() < first[1].abs();
            if back {
                None
            } else {
                self.toll(c)
            }
        };
        toll(first)?;
        let mut cost = vec![u32::MAX; (WIDE * WIDE) as usize];
        let mut came: Vec<Option<[i32; 2]>> = vec![None; cost.len()];
        let mut next = BinaryHeap::from([(Reverse(0u32), first)]);
        cost[index(first)?] = 0;
        while let Some((Reverse(so_far), cell)) = next.pop() {
            if so_far > cost[index(cell)?] {
                continue;
            }
            if (cell[0] as f32).hypot(cell[1] as f32) * CELL_M >= FAR_M {
                return Some(self.trace(cell, &came));
            }
            for (a, b) in (-1..=1)
                .flat_map(|a| (-1..=1).map(move |b| (a, b)))
                .filter(|&d| d != (0, 0))
            {
                let to = [cell[0] + a, cell[1] + b];
                let Some((n, toll)) = index(to).zip(toll(to)) else {
                    continue;
                };
                let step = so_far + toll * if a == 0 || b == 0 { 10 } else { 14 };
                if step < cost[n] {
                    cost[n] = step;
                    came[n] = Some(cell);
                    next.push((Reverse(step), to));
                }
            }
        }
        None
    }

    /// From the anchor to `end`, thinned out.
    fn trace(&self, end: [i32; 2], came: &[Option<[i32; 2]>]) -> Vec<[f32; 2]> {
        let mut cells = vec![end];
        while let Some(before) = index(cells[cells.len() - 1]).and_then(|n| came[n]) {
            cells.push(before);
        }
        cells.reverse();
        let last = cells.len() - 1;
        let kept = cells
            .iter()
            .enumerate()
            .filter(|(i, _)| i % THIN == 0 && i + THIN <= last || *i == last);
        let mut line = vec![self.at([0, 0])];
        line.extend(kept.map(|(_, &c)| self.at(c)));
        line
    }
}

/// What she meets on her way: the least water under her hull and how near she
/// comes to the Concord span, metres, and how fast she turns, degrees a second.
#[cfg(test)]
pub(crate) fn sailed(
    c: &Continent,
    def: &ShipDef,
    landing: &Landing,
    way: Vec<[f32; 2]>,
    lasts_s: f64,
) -> [f32; 3] {
    const EVERY_S: usize = 4;
    let now = Happening {
        kind: Kind::MerchantShip,
        at: [landing.stall[0], 0.0, landing.stall[1]],
        way,
        leg: Default::default(),
        starts_s: 0.0,
        ends_s: lasts_s,
        level: 1,
    };
    let def = ShipDef {
        landings: vec![landing.clone()],
        ..def.clone()
    };
    let [mut water, mut span, mut turns] = [f32::MAX, f32::MAX, 0.0f32];
    let mut was = def.berth(&now, 0.0).unwrap();
    for s in (0..lasts_s as usize).step_by(EVERY_S) {
        let b = def.berth(&now, s as f64).unwrap();
        turns =
            turns.max(solvane_base::angle::turn_deg(was.yaw_deg, b.yaw_deg).abs() / EVERY_S as f32);
        was = b;
        let hull = Frame::new(b.at, b.yaw_deg);
        for own in [[0.0, 14.0], [0.0, -14.0], [3.1, 0.0], [-3.1, 0.0]] {
            let [x, z] = hull.to_world(own);
            water = water.min(c.map.frame.sea_level_m - c.height(x, z));
        }
        span = span.min(off_span(&c.map, b.at));
    }
    [water, span, turns]
}
