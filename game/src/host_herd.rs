//! The way of a great herd ([`solvane_rules::happenings::HerdDef`]): from a
//! heading picked by chance, the best line over open country that passes a
//! player. It is looked for step by step across a lattice laid along the
//! heading, so it bends round woods, water, steep ground, camps and
//! everything of a place.
use super::Pos;
use solvane_areas::continent::Continent;
use solvane_areas::life::{open_walk, LifeLand};
use solvane_base::flat::{self, Frame};
use solvane_rules::happenings::{EventsFile, Way};
use solvane_rules::rng::Rng;

/// The lattice: how far one step goes, how far apart its lanes lie, how
/// many there are to each side, and how many of them it may cross in one.
const STEP_M: f32 = 30.0;
const LANE_M: f32 = 18.0;
const SIDE: i32 = 7;
const CROSSES: i32 = 1;
/// The column keeps this far from camps and from the pockets of the land.
const CAMP_GAP_M: f32 = 55.0;
const POCKET_GAP_M: f32 = 45.0;
/// Headings tried before giving up for now.
const TRIES: usize = 14;
/// How much of the way lies before the player it passes.
const PASSES_AT: [f32; 2] = [0.4, 0.6];

pub(super) struct Country<'a> {
    pub continent: &'a Continent,
    pub land: &'a dyn LifeLand,
    pub camps: &'a [[f32; 2]],
    pub events: &'a EventsFile,
}

impl Country<'_> {
    /// A way for a herd that passes one of `players` and sets out far from
    /// all of them.
    pub fn way(&self, players: &[Pos], rng: &mut Rng) -> Option<Vec<[f32; 2]>> {
        let def = &self.events.herd;
        (0..TRIES).find_map(|_| {
            let p = players[(rng.next_u64() % players.len() as u64) as usize];
            let (long, passes) = (rng.range(def.way_m), rng.range(def.passes_m));
            let side = if rng.f32() < 0.5 { -passes } else { passes };
            let heading = rng.range([0.0, 360.0]);
            let before = long * rng.range(PASSES_AT);
            let from = Frame::new(p, heading).to_world([side, -before]);
            if !self.crosses(from) || !self.crosses(Frame::new(from, heading).to_world([0.0, before])) {
                return None;
            }
            let way = round_off(&self.line(from, heading, (long / STEP_M) as usize)?);
            let start = Way::new(&way);
            let far = |p: &Pos| (0..=4).all(|i| flat::dist(*p, start.at(i as f32 * 0.25 * def.strung_m)) >= def.starts_m);
            (start.long() >= def.way_m[0] * 0.95 && players.iter().all(far)).then_some(way)
        })
    }

    /// Whether herds cross the region of `p`.
    fn crosses(&self, p: [f32; 2]) -> bool {
        let region = &self.continent.map.regions[self.continent.region_index(p[0], p[1])];
        self.events.herd.regions.contains(&region.id)
    }

    /// The cheapest line of `steps` steps from `from` along `heading`.
    fn line(&self, from: [f32; 2], heading: f32, steps: usize) -> Option<Vec<[f32; 2]>> {
        let lanes = (SIDE * 2 + 1) as usize;
        let own = Frame::new(from, heading);
        let spot = |step: usize, lane: usize| own.to_world([(lane as i32 - SIDE) as f32 * LANE_M, step as f32 * STEP_M]);
        // What the best line to each lane has cost so far, and where it came from.
        let mut cost: Vec<f32> = (0..lanes)
            .map(|l| self.toll(spot(0, l)) + (l as i32 - SIDE).abs() as f32)
            .collect();
        let mut came: Vec<Vec<usize>> = vec![];
        for step in 1..=steps {
            let (mut next, mut by) = (vec![f32::INFINITY; lanes], vec![0; lanes]);
            for lane in 0..lanes {
                let near = (-CROSSES..=CROSSES).filter_map(|d| {
                    let was = usize::try_from(lane as i32 + d).ok()?;
                    Some((cost.get(was)? + 0.8 * (d * d) as f32, was))
                });
                let (best, was) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
                if best.is_finite() {
                    next[lane] = best + self.toll(spot(step, lane));
                    by[lane] = was;
                }
            }
            if next.iter().all(|c| c.is_infinite()) {
                return None;
            }
            cost = next;
            came.push(by);
        }
        let mut lane = (0..lanes).min_by(|&a, &b| cost[a].total_cmp(&cost[b]))?;
        let mut line = vec![spot(steps, lane)];
        for (step, by) in came.iter().enumerate().rev() {
            lane = by[lane];
            line.push(spot(step, lane));
        }
        line.reverse();
        Some(line)
    }

    /// What it costs a herd to walk over `p`: nothing on a meadow, all of it
    /// where it cannot or should not go.
    fn toll(&self, p: [f32; 2]) -> f32 {
        let [x, z] = p;
        let c = self.continent;
        let on_road = c.road_at(x, z).is_some_and(|r| r.distance < r.width_m + 4.0);
        let cover = match self.land.habitat(x, z) {
            Some("meadow") => 0.0,
            Some("wood_edge") => 2.5,
            _ if on_road => 0.5,
            _ => return f32::INFINITY,
        };
        if !self.events.allowed(x, z)
            || !open_walk(c, p, None)
            || self.camps.iter().any(|&q| flat::dist(p, q) < CAMP_GAP_M)
            || in_pocket(c, p)
            || c.rock_at(x, z).is_some()
        {
            return f32::INFINITY;
        }
        cover + c.slope(x, z) * 5.0
    }
}

/// A pocket of the land lies at `p` or close by.
fn in_pocket(c: &Continent, p: [f32; 2]) -> bool {
    let near = |at: [f32; 2], r: f32| flat::dist(p, at) < r + POCKET_GAP_M;
    c.pockets.as_ref().is_some_and(|k| k.pockets.iter().any(|k| near(k.spec.at, k.spec.radius_m)))
        || c.habitat_pockets.as_ref().is_some_and(|k| {
            let far = 160.0;
            (k.in_tile(p.map(|v| v - far), p.map(|v| v + far)).into_iter())
                .any(|i| near(k.pockets[i].at, k.pockets[i].radius_m))
        })
}

/// The line with its corners cut, twice.
fn round_off(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut line = line.to_vec();
    for _ in 0..2 {
        let (first, last) = (line[0], line[line.len() - 1]);
        let mut next = vec![first];
        for w in line.windows(2) {
            let mix = |t: f32| [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t];
            next.extend([mix(0.25), mix(0.75)]);
        }
        next.push(last);
        line = next;
    }
    line
}

/// Whoever is out in the herds' country has a good chance to see one, and
/// its way is a line that a herd can walk.
#[test]
#[ignore = "slow: shapes the whole continent"]
fn herds_find_their_way_over_the_real_land() {
    let area = crate::land::game_area().unwrap();
    let continent = crate::land::game_continent(&solvane_base::repo::data(), area.clone(), 8.).unwrap();
    let continent = std::sync::Arc::new(continent);
    let land = crate::ambient::CritterLand { area, continent: continent.clone() };
    let events = &solvane_rules::test_rules().events;
    let country = Country { continent: &continent, land: &land, camps: &[], events };
    let mut rng = Rng::new(7);
    let ([mut tried, mut found], reach) = ([0; 2], 7000.0);
    while tried < 60 {
        let [x, z] = [rng.range([-reach, reach]), rng.range([-reach, reach])];
        if !country.crosses([x, z]) || !country.toll([x, z]).is_finite() {
            continue;
        }
        tried += 1;
        let me = [x, continent.height(x, z), z];
        let Some(way) = country.way(&[me], &mut rng) else {
            continue;
        };
        found += 1;
        if found <= 8 {
            println!("one at {x:.0},{z:.0}: from {:.0?} to {:.0?}", way[0], way[way.len() - 1]);
        }
        let way = Way::new(&way);
        let nearest = (0..way.long() as usize).map(|s| flat::dist(way.at(s as f32), me)).fold(f32::INFINITY, f32::min);
        assert!((15.0..events.herd.passes_m[1] + 150.0).contains(&nearest), "it passes {nearest} m from {me:?}");
        for s in (0..way.long() as usize).step_by(4) {
            let ([x, z], [nx, nz]) = (way.at(s as f32), way.at(s as f32 + 4.0));
            let step = (continent.height(nx, nz) - continent.height(x, z)).abs();
            assert!(step < 3.2, "a step of {step} m at {x:.0},{z:.0}");
        }
    }
    println!("{found} of {tried} places have a way for a herd");
    assert!(found * 3 >= tried, "{found} of {tried} places have a way for a herd");
}
