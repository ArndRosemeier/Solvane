//! The way of a great herd ([`solvane_rules::happenings::HerdDef`]): from a
//! heading picked by chance, the best line over open country that passes a
//! player. It is looked for step by step across a lattice laid along the
//! heading, so it bends round woods, water, steep ground, camps and
//! everything of a place. The white stag finds its way the same, nearer to
//! the woods and away from the player.
use super::Pos;
use solvane_areas::continent::Continent;
use solvane_areas::life::{open_walk, LifeLand};
use solvane_areas::places::settlement_farm_clearance;
use solvane_areas::world::{Place, WorldMap};
use solvane_base::flat::{self, Frame};
use solvane_rules::happenings::{EventsFile, Way};
use solvane_rules::rng::Rng;
use std::cell::RefCell;
use std::collections::HashMap;

/// The lattice: how far one step goes, how far apart its lanes lie, how
/// many there are to each side, and how many of them it may cross in one.
const STEP_M: f32 = 30.0;
const LANE_M: f32 = 18.0;
const SIDE: i32 = 10;
/// A herd goes farther out of its way than a stag or whales: round a whole
/// village and its fields.
const HERD_SIDE: i32 = 26;
/// The same for the stag, which has only the settlements to go round.
const STAG_SIDE: i32 = 18;
const CROSSES: i32 = 2;
/// The column never comes nearer than the first to a camp or to the edge of a
/// pocket of the land, and goes out of its way to stay beyond the second. (There
/// are up to fifty camps to a square kilometre: it cannot shun them all.)
const CAMP_GAP_M: [f32; 2] = [26.0, 60.0];
const POCKET_GAP_M: [f32; 2] = [14.0, 45.0];
/// The outermost beasts walk this far beside the middle of the column.
const HALF_M: f32 = 24.0;
/// The middle of it keeps this far from all the land a town or a village works:
/// its farmsteads, paddocks and strips lie far outside the houses
/// (`settlement_farm_clearance`), and a herd is not to walk through any of it.
const FARMS_GAP_M: f32 = HALF_M + 20.0;
/// What it costs to walk right at the first of these.
const CROWDED: f32 = 6.0;
/// A herd's way keeps this far from every player as it sets out.
const ROOM_M: f32 = 35.0;
/// Headings tried before giving up for now; more for a herd, which needs the
/// most room.
const TRIES: usize = 60;
const HERD_TRIES: usize = 160;
/// While it looks, it asks once for every so many metres what the land costs:
/// its many lines lie over each other. The line it takes is asked for exactly.
const ASKED_M: f32 = 9.0;
/// How often a line that meets a shut spot is looked for again.
const MENDS: usize = 12;
/// Its way comes at least this near to the player it is for.
pub(super) const SEEN_M: f32 = 420.0;
/// Animals climb no bank higher than this from one stride to the next, metres.
pub(super) const STRIDE_M: f32 = 4.0;
const BANK_M: f32 = 2.8;
/// Whales follow the coast within this many degrees.
const ALONG_DEG: f32 = 38.0;
/// The stag's hoard lies this far beside its last stand.
const HOARD_M: f32 = 9.0;
/// Whales keep this far from a bridge.
pub(super) const SPAN_GAP_M: f32 = 90.0;
/// How much of the way lies before the player it passes.
const PASSES_AT: [f32; 2] = [0.4, 0.6];

pub(super) struct Country<'a> {
    pub continent: &'a Continent,
    pub land: &'a dyn LifeLand,
    pub camps: &'a [[f32; 2]],
    pub events: &'a EventsFile,
}

/// What crosses the land: how far it goes, and where it may.
pub(super) struct Passing<'a> {
    pub way_m: [f32; 2],
    /// How near it passes whom it comes by.
    pub passes_m: [f32; 2],
    /// However the land bends its way, it comes at least this near to them.
    pub seen_m: f32,
    /// How long a column it is, and how far from everybody all of that sets out.
    pub strung_m: f32,
    pub starts_m: f32,
    /// The country it sets out in and passes somebody in.
    pub open_to: &'a dyn Fn([f32; 2]) -> bool,
    /// What it costs to walk over a place.
    pub toll: &'a dyn Fn([f32; 2]) -> f32,
    /// Whether it may go there between the points of the lattice too.
    pub clear: &'a dyn Fn(&Way) -> bool,
}

impl Country<'_> {
    /// A way for a herd that passes one of `players` and sets out far from
    /// all of them.
    pub fn way(&self, players: &[Pos], rng: &mut Rng) -> Option<Vec<[f32; 2]>> {
        let def = &self.events.herd;
        self.passing(players, players, rng, &Passing {
            way_m: def.way_m,
            passes_m: def.passes_m,
            seen_m: SEEN_M,
            strung_m: def.strung_m,
            starts_m: def.starts_m,
            open_to: &|p| self.crosses(p),
            toll: &|p| self.toll(p),
            clear: &|way| self.off_farms(way),
        })
    }

    /// A way that passes one of those it is `meant` for and sets out far from
    /// all `players`.
    pub fn passing(&self, meant: &[Pos], players: &[Pos], rng: &mut Rng, def: &Passing) -> Option<Vec<[f32; 2]>> {
        let asked = RefCell::new(HashMap::new());
        let cell = |p: [f32; 2]| p.map(|v| (v / ASKED_M).round() as i32);
        let toll = |p: [f32; 2]| {
            let at = cell(p);
            *asked.borrow_mut().entry(at).or_insert_with(|| (def.toll)(at.map(|v| v as f32 * ASKED_M)))
        };
        (0..HERD_TRIES).find_map(|_| {
            let p = meant[(rng.next_u64() % meant.len() as u64) as usize];
            let (long, passes) = (rng.range(def.way_m), rng.range(def.passes_m));
            let side = if rng.f32() < 0.5 { -passes } else { passes };
            let heading = rng.range([0.0, 360.0]);
            let before = long * rng.range(PASSES_AT);
            let from = Frame::new(p, heading).to_world([side, -before]);
            if !(def.open_to)(from) || !(def.open_to)(Frame::new(from, heading).to_world([0.0, before])) {
                return None;
            }
            let steps = (long / STEP_M) as usize;
            // Abreast of the player it is held near enough to be seen.
            let abreast = Frame::new(p, heading);
            let near = |q: [f32; 2]| {
                let [aside, along] = abreast.to_own(q);
                if along.abs() <= STEP_M * 0.5 && aside.abs() > def.seen_m { f32::INFINITY } else { toll(q) }
            };
            // What was asked for a cell's middle is asked again for the line's own points.
            // Where one of them is shut its cell is shut too, and the line looks again.
            let mut mends = MENDS;
            let line = loop {
                let line = self.line(from, heading, [steps, HERD_SIDE as usize], &near, &|a, b| self.no_bank(a, b))?;
                let shut: Vec<_> = line.iter().filter(|&&p| (def.toll)(p).is_infinite()).map(|&p| cell(p)).collect();
                if shut.is_empty() {
                    break line;
                }
                mends = mends.checked_sub(1)?;
                asked.borrow_mut().extend(shut.into_iter().map(|at| (at, f32::INFINITY)));
            };
            let way = round_off(&line);
            let start = Way::new(&way);
            let far = |p: &Pos| (0..=4).all(|i| flat::dist(*p, start.at(i as f32 * 0.25 * def.strung_m)) >= def.starts_m);
            // It bends as the land has it, but never right over somebody.
            let past = |p: &Pos| (0..=(start.long() / LANE_M) as usize).all(|i| flat::dist(*p, start.at(i as f32 * LANE_M)) > ROOM_M);
            let seen = (0..=(start.long() / STEP_M) as usize).any(|i| flat::dist(p, start.at(i as f32 * STEP_M)) < def.seen_m);
            let good = seen && start.long() >= def.way_m[0] * 0.95 && players.iter().all(|p| far(p) && past(p))
                && self.walks(&start)
                && (def.clear)(&start);
            good.then_some(way)
        })
    }

    /// A way that begins `from_m` from one of those it is `meant` for and no nearer to any of
    /// `players`, and leads off across the land, never nearer to them again than its first point.
    pub fn off_from(&self, meant: &[Pos], players: &[Pos], from_m: [f32; 2], rng: &mut Rng, def: &Passing) -> Option<Vec<[f32; 2]>> {
        let toll = |p: [f32; 2]| if players.iter().any(|q| flat::dist(*q, p) < from_m[0]) { f32::INFINITY } else { (def.toll)(p) };
        (0..HERD_TRIES).find_map(|_| {
            let p = meant[(rng.next_u64() % meant.len() as u64) as usize];
            let bearing = rng.range([0.0, 360.0]);
            let from = Frame::new(p, bearing).to_world([0.0, rng.range(from_m)]);
            if !(def.open_to)(from) || !toll(from).is_finite() {
                return None;
            }
            let steps = (rng.range(def.way_m) / STEP_M).ceil() as usize + 1;
            let way = round_off(&self.line(from, bearing + rng.range([-80.0, 80.0]), [steps, HERD_SIDE as usize], &toll, &|a, b| self.no_bank(a, b))?);
            let line = Way::new(&way);
            // It may begin on another lane beside the spot.
            let near = flat::dist(p, way[0]) <= from_m[1];
            let open = way.iter().all(|&p| toll(p).is_finite());
            (near && open && self.walks(&line) && (def.clear)(&line)).then_some(way)
        })
    }

    /// The way of a white stag: first seen near one of `players` and nowhere
    /// near another, and away from there by the edges of the woods; and where
    /// the hoard lies that it leads to.
    pub fn stag_way(&self, players: &[Pos], rng: &mut Rng) -> Option<(Vec<[f32; 2]>, [f32; 2])> {
        let def = &self.events.stag;
        // One stag may cross a field, but never comes in among the farms.
        let toll = |p: [f32; 2]| match self.land.habitat(p[0], p[1]) {
            _ if by_settlement(self.continent, p) => f32::INFINITY,
            // Cover is what it likes, a road is what it does not.
            Some("meadow") => self.open(p) + 1.2,
            Some(_) => (self.open(p) - 2.5).max(0.0),
            None => self.open(p) + 3.0,
        };
        (0..TRIES).find_map(|_| {
            let p = players[(rng.next_u64() % players.len() as u64) as usize];
            let bearing = rng.range([0.0, 360.0]);
            let from = Frame::new(p, bearing).to_world([0.0, rng.range(def.from_m)]);
            if players.iter().any(|&q| flat::dist(q, from) < def.from_m[0]) || !self.open(from).is_finite() {
                return None;
            }
            // A line bends, so it is a little longer than its lattice.
            let steps = (def.way_m() / STEP_M).ceil() as usize + 1;
            let way = self.line(from, bearing + rng.range([-50.0, 50.0]), [steps, STAG_SIDE as usize], &toll, &|a, b| self.no_bank(a, b))?;
            let way = round_off(&way);
            let line = Way::new(&way);
            let hoard = line.beside(def.leg_m * def.legs as f32, HOARD_M);
            (self.open(hoard).is_finite() && self.walks(&line)).then_some((way, hoard))
        })
    }

    /// No scarp and no gully lies across it, corners cut and all.
    fn walks(&self, way: &Way) -> bool {
        self.climbs((way.long() / STRIDE_M) as usize, |s| way.at(s as f32 * STRIDE_M))
    }

    /// Nowhere along it does the column reach a field, a paddock or a wall
    /// round one, between the points of the lattice either.
    fn off_farms(&self, way: &Way) -> bool {
        let c = self.continent;
        (0..=(way.long() / STRIDE_M) as usize).map(|i| i as f32 * STRIDE_M).all(|s| {
            !by_settlement(c, way.at(s))
                && [-HALF_M, -HALF_M * 0.5, HALF_M * 0.5, HALF_M].iter().all(|&side| !field(c, way.beside(s, side)))
        })
    }

    /// None lies between two points of the lattice either, which are
    /// [`STEP_M`] apart: a brook's bed is narrower than that.
    fn no_bank(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        let strides = (flat::dist(a, b) / STRIDE_M).ceil();
        let part = |s: usize, k: usize| a[k] + (b[k] - a[k]) * s as f32 / strides;
        self.climbs(strides as usize, |s| [part(s, 0), part(s, 1)])
    }

    /// Every one of so many strides is low enough for an animal, and clear
    /// of lava.
    fn climbs(&self, strides: usize, at: impl Fn(usize) -> [f32; 2]) -> bool {
        let high = |s| {
            let [x, z] = at(s);
            self.continent.height(x, z)
        };
        let mut was = high(0);
        (1..=strides).all(|s| {
            let now = high(s);
            (now - std::mem::replace(&mut was, now)).abs() < BANK_M
                && !self.continent.lava_near(at(s), 8.0)
        })
    }

    /// Which way the open sea lies from `p`.
    fn seaward(&self, [x, _, z]: Pos) -> f32 {
        const FAR_M: f32 = 80.0;
        let inland = |x, z| self.continent.coast_distance(x, z);
        flat::yaw_of([inland(x - FAR_M, z) - inland(x + FAR_M, z), inland(x, z - FAR_M) - inland(x, z + FAR_M)])
    }

    /// A way through deep water for a pod of whales that passes one of
    /// `players`, if any of them is at the sea.
    pub fn pod_way(&self, players: &[Pos], rng: &mut Rng) -> Option<Vec<[f32; 2]>> {
        let (def, map) = (&self.events.pod, &self.continent.map);
        let toll = |p: [f32; 2]| {
            let by_span = off_span(map, p) < SPAN_GAP_M;
            let deep = map.frame.sea_level_m - self.continent.height(p[0], p[1]);
            let open = self.continent.coast_distance(p[0], p[1]) < 0.0 && deep >= def.depth_m;
            if open && !by_span && self.events.allowed(p[0], p[1]) { 0.0 } else { f32::INFINITY }
        };
        // As near as there is water enough: farther out with every heading that fails.
        let [near, far] = def.passes_m;
        (0..TRIES * 2).find_map(|i| {
            let p = players[(rng.next_u64() % players.len() as u64) as usize];
            let (long, passes) = (rng.range(def.way_m), near + (far - near) * i as f32 / (TRIES * 2) as f32);
            // Along the coast one way or the other, with the player on its landward side.
            let turn = if rng.f32() < 0.5 { 1.0 } else { -1.0 };
            let heading = self.seaward(p) - 90.0 * turn + rng.range([-ALONG_DEG, ALONG_DEG]);
            let side = passes * turn;
            let own = Frame::new(p, heading);
            let before = long * rng.range(PASSES_AT);
            // The middle first: most headings run ashore there already.
            let wet = |ahead: f32| toll(own.to_world([side, ahead])).is_finite();
            let steps = (long / STEP_M) as usize;
            (wet(0.0) && wet(-before) && wet(long - before))
                .then(|| self.line(own.to_world([side, -before]), heading, [steps, SIDE as usize], &toll, &|_, _| true))?
                .map(|line| round_off(&line))
        })
    }

    /// Whether herds cross the region of `p`.
    fn crosses(&self, p: [f32; 2]) -> bool {
        let region = &self.continent.map.regions[self.continent.region_index(p[0], p[1])];
        self.events.herd.regions.contains(&region.id)
    }

    /// The cheapest line of `steps` steps from `from` along `heading`, each of
    /// which can be gone, over so many lanes to each `side`.
    fn line(
        &self,
        from: [f32; 2],
        heading: f32,
        [steps, side]: [usize; 2],
        toll: &dyn Fn([f32; 2]) -> f32,
        goes: &dyn Fn([f32; 2], [f32; 2]) -> bool,
    ) -> Option<Vec<[f32; 2]>> {
        let (lanes, side) = (side * 2 + 1, side as i32);
        let own = Frame::new(from, heading);
        let spot = |step: usize, lane: usize| own.to_world([(lane as i32 - side) as f32 * LANE_M, step as f32 * STEP_M]);
        // What the best line to each lane has cost so far, and where it came from.
        let mut cost: Vec<f32> = (0..lanes)
            .map(|l| toll(spot(0, l)) + (l as i32 - side).abs() as f32)
            .collect();
        let mut came: Vec<Vec<usize>> = vec![];
        for step in 1..=steps {
            let (mut next, mut by) = (vec![f32::INFINITY; lanes], vec![0; lanes]);
            for lane in 0..lanes {
                let mut near: Vec<(f32, usize)> = (-CROSSES..=CROSSES)
                    .filter_map(|d| {
                        let was = usize::try_from(lane as i32 + d).ok()?;
                        Some((cost.get(was)? + 0.8 * (d * d) as f32, was))
                    })
                    .filter(|(c, _)| c.is_finite())
                    .collect();
                // The land is asked only where the line can get to at all.
                let here = if near.is_empty() { f32::INFINITY } else { toll(spot(step, lane)) };
                if here.is_infinite() {
                    continue;
                }
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
                let open = near.into_iter().find(|&(_, was)| goes(spot(step - 1, was), spot(step, lane)));
                if let Some((best, was)) = open {
                    next[lane] = best + here;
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

    /// What it costs a herd to walk over `p`: as an animal, and nowhere near
    /// land that somebody works.
    pub fn toll(&self, p: [f32; 2]) -> f32 {
        if by_settlement(self.continent, p) {
            return f32::INFINITY;
        }
        let open = self.open(p);
        if open.is_finite() && by_field(self.continent, p) { f32::INFINITY } else { open }
    }

    /// What it costs an animal to walk over `p`: nothing on a meadow, all of it
    /// where it cannot or should not go.
    fn open(&self, p: [f32; 2]) -> f32 {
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
            || c.rock_at(x, z).is_some()
        {
            return f32::INFINITY;
        }
        let camp = self.camps.iter().map(|&q| flat::dist(p, q)).fold(f32::INFINITY, f32::min);
        cover + c.slope(x, z) * 5.0 + crowded(camp, CAMP_GAP_M) + crowded(off_pockets(c, p), POCKET_GAP_M)
    }
}

/// What it costs to be `off` metres from something to keep clear of.
pub(super) fn crowded(off: f32, [never, shy]: [f32; 2]) -> f32 {
    if off < never {
        return f32::INFINITY;
    }
    CROWDED * ((shy - off) / (shy - never)).max(0.0)
}

/// Whether a column with its middle at `p` comes to a field out in the country.
pub(super) fn by_field(c: &Continent, p: [f32; 2]) -> bool {
    let beside = |k: usize| Frame::new(p, k as f32 * 45.0).to_world([0.0, HALF_M]);
    field(c, p) || (0..8).any(|k| field(c, beside(k)))
}

/// Whether it comes to a settlement or its farmsteads, paddocks and strips.
fn by_settlement(c: &Continent, p: [f32; 2]) -> bool {
    let reach = |s: &Place| s.footprint_m.unwrap_or(0.0) + settlement_farm_clearance(s) + FARMS_GAP_M;
    c.map.places.iter().any(|s| s.kind == "settlement" && flat::dist(s.at, p) < reach(s))
}

/// Whether `p` lies in a field out in the country, or on the strip with its
/// wall or hedge.
pub(super) fn field(c: &Continent, [x, z]: [f32; 2]) -> bool {
    c.is_farmland(x, z) || c.patch_at(x, z).is_some_and(|a| a.in_field(x, z))
}

/// How far `p` is from the edge of the nearest pocket of the land, as far as
/// a herd minds.
pub(super) fn off_pockets(c: &Continent, p: [f32; 2]) -> f32 {
    let far = 160.0;
    let off = |at: [f32; 2], r: f32| flat::dist(p, at) - r;
    let named = c.pockets.iter().flat_map(|k| &k.pockets).map(|k| off(k.spec.at, k.spec.radius_m));
    let wild = c.habitat_pockets.iter().flat_map(|k| {
        let near = k.in_tile(p.map(|v| v - far), p.map(|v| v + far));
        near.into_iter().map(move |i| off(k.pockets[i].at, k.pockets[i].radius_m))
    });
    named.chain(wild).fold(f32::INFINITY, f32::min)
}

/// How far `p` is from the Concord span: its piers stand too close for
/// anything to pass.
pub(super) fn off_span(map: &WorldMap, p: [f32; 2]) -> f32 {
    let end = |id| map.places.iter().find(|p| p.id == id).map(|p| p.at);
    let span = end("concord_abutment").zip(end("solkara_landing"));
    span.map_or(f32::INFINITY, |(a, b)| flat::to_line(p, a, b).0)
}

/// The line with its corners cut, twice.
pub(super) fn round_off(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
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
    let mut off = vec![];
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
        off.push(nearest);
        assert!((15.0..SEEN_M).contains(&nearest), "it passes {nearest} m from {me:?}");
        for s in (0..way.long() as usize).step_by(4) {
            let ([x, z], [nx, nz]) = (way.at(s as f32), way.at(s as f32 + 4.0));
            let step = (continent.height(nx, nz) - continent.height(x, z)).abs();
            assert!(step < 3.2, "a step of {step} m at {x:.0},{z:.0}");
        }
    }
    off.sort_by(f32::total_cmp);
    println!("{found} of {tried} places have a way for a herd, half of them within {:.0} m", off[found / 2]);
    assert!(found * 2 >= tried, "{found} of {tried} places have a way for a herd");
}

/// Whoever is near a town or a village sees the herd go past it: no beast
/// comes to a house, a paddock or a field, the farmsteads far out included.
#[test]
#[ignore = "slow: shapes the whole continent and plans its towns"]
fn no_herd_walks_through_a_village_or_its_farms() {
    use engine::settlement::geom2::point_in_poly;
    let area = crate::land::game_area().unwrap();
    let continent = crate::land::game_continent(&solvane_base::repo::data(), area.clone(), 8.).unwrap();
    let continent = std::sync::Arc::new(continent);
    let land = crate::ambient::CritterLand { area, continent: continent.clone() };
    let towns = crate::towns::MapTowns::new(continent.clone());
    let events = &solvane_rules::test_rules().events;
    let country = Country { continent: &continent, land: &land, camps: &[], events };
    let plans: Vec<_> = (continent.map.places.iter())
        .filter(|p| p.kind == "settlement" && country.crosses(p.at))
        .filter_map(|p| Some((p, towns.plan_of(&p.id)?)))
        .collect();
    let (mut rng, mut found, mut wrong) = (Rng::new(5), 0, vec![]);
    for (place, _) in &plans {
        let mut here = 0;
        for k in 0..12 {
            let out = place.footprint_m.unwrap() + 200.0 + 150.0 * (k % 4) as f32;
            let [x, z] = Frame::new(place.at, k as f32 * 30.0).to_world([0.0, out]);
            let Some(way) = country.way(&[[x, continent.height(x, z), z]], &mut rng) else {
                continue;
            };
            here += 1;
            let way = Way::new(&way);
            let trod = (0..way.long() as usize / 6).flat_map(|s| [-22.0, 0.0, 22.0].map(|side| way.beside(s as f32 * 6.0, side)));
            let trod: Vec<_> = trod.collect();
            for (near, town) in &plans {
                let plan = &town.plan;
                let house = |p: [f32; 2]| plan.buildings.iter().any(|b| flat::dist(p, [b.cx as f32, b.cz as f32]) < 25.0);
                let farmed = |[x, z]: [f32; 2]| {
                    let farms = &plan.farmland;
                    let mut worked = farms.paddocks.iter().map(|p| &p.poly).chain(farms.fields.iter().map(|f| &f.poly));
                    worked.any(|poly| point_in_poly(poly, x.into(), z.into()))
                };
                if let Some(p) = trod.iter().find(|&&p| house(p) || farmed(p)) {
                    wrong.push(format!("from {x:.0},{z:.0} through {} at {p:.0?}", near.id));
                }
            }
            if let Some(p) = trod.iter().find(|&&[x, z]| continent.is_farmland(x, z)) {
                wrong.push(format!("from {x:.0},{z:.0} over a field at {p:.0?}"));
            }
        }
        println!("{}: {here} of 12 places round it see a herd", place.id);
        found += here;
    }
    assert!(wrong.is_empty(), "{} of {found} herds walk\n{}", wrong.len(), wrong.join("\n"));
    assert!(found >= plans.len(), "only {found} herds round {} towns", plans.len());
}

/// Whoever stands on a coast with deep water before it can see whales pass,
/// and their way keeps to that water.
#[test]
#[ignore = "slow: shapes the whole continent"]
fn whales_find_deep_water_along_the_real_coasts() {
    let area = crate::land::game_area().unwrap();
    let continent = crate::land::game_continent(&solvane_base::repo::data(), area.clone(), 8.).unwrap();
    let continent = std::sync::Arc::new(continent);
    let land = crate::ambient::CritterLand { area, continent: continent.clone() };
    let events = &solvane_rules::test_rules().events;
    let country = Country { continent: &continent, land: &land, camps: &[], events };
    let mut rng = Rng::new(11);
    let ([mut tried, mut found], reach) = ([0; 2], 7000.0);
    while tried < 80 {
        let [x, z] = [rng.range([-reach, reach]), rng.range([-reach, reach])];
        if !(5.0..60.0).contains(&continent.coast_distance(x, z)) {
            continue;
        }
        tried += 1;
        let Some(way) = country.pod_way(&[[x, 1.0, z]], &mut rng) else {
            continue;
        };
        found += 1;
        if found <= 12 {
            println!("from {x:.0},{z:.0}: {:.0?} to {:.0?}", way[0], way[way.len() - 1]);
        }
        let way = Way::new(&way);
        for s in (0..way.long() as usize).step_by(10) {
            let [x, z] = way.at(s as f32);
            let deep = continent.map.frame.sea_level_m - continent.height(x, z);
            assert!(deep > events.pod.depth_m * 0.7, "only {deep} m of water at {x:.0},{z:.0}");
        }
    }
    println!("{found} of {tried} places at a coast can see whales");
    assert!(found * 5 >= tried * 2, "{found} of {tried} places at a coast can see whales");
}
