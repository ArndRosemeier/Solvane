//! What people hide in the open land (docs/overland/traps.md): pits and snares on the way to their
//! camps, and ambushes round something that lies by a road. A region's file says who does it and how
//! often (`traps`, `ambushes`); this plan finds the spots and keeps the limits, so that nobody who
//! writes a region can break them: [`HIDDEN_GAP_M`] between any two, none on a road, by water or in
//! a start town's ring.
//!
//! Everything here is planned once, with the fixed camps, so the host, every guest and the ground
//! itself (which has a hole where a pit is) agree without sending anything.
use super::{
    along, band_level, clear_of_places, dist, fits_level, ground_ok, make, open_walk, rules, LevelField, LevelsOf,
    LifeData, OnPatch, PlannedCamp, RegionLife,
};
use crate::continent::Continent;
use crate::noise::{hash3, Rng};
use crate::places::region_samples;
use crate::world::{WorldMap, P2};
use crate::AreaError;
use serde::Deserialize;
use solvane_base::flat;
use std::collections::BTreeMap;

/// Two hidden threats are never nearer than this (m), whatever a region asks for.
pub const HIDDEN_GAP_M: f32 = 300.;
/// Two ambushes on one road: a walker meets one, and not the next at once (m).
pub const AMBUSH_ROAD_GAP_M: f32 = 1000.;
/// The most hidden threats a region may ask for, all kinds together, per km².
pub const HIDDEN_PER_KM2: f32 = 2.;
/// A trap lies so far out from the camp of those who laid it (m).
pub const TRAP_OUT_M: [f32; 2] = [40., 110.];
/// An ambush attacks with so many at most: one player alone can win.
pub const AMBUSH_MOST: u32 = 2;

/// Free of a trap: from the edge of a road, from a river's bank, from standing water (m).
const OFF_ROAD_M: f32 = 9.;
const OFF_RIVER_M: f32 = 25.;
const OFF_WATER_M: f32 = 14.;
/// From another camp than its owners', and from any wall or hedge (m).
const OFF_CAMP_M: f32 = 25.;
const OFF_WALL_M: f32 = 4.;
/// What lies by a road stands on a bank or a verge just as well (rise per metre).
const STAGE_SLOPE: f32 = 0.35;
/// Nothing hides where a start town's ring has creatures of no higher level than this.
const MILD_LEVEL: u32 = 2;
/// How far apart two places are at most for people to walk straight from one to the other.
const WAY_M: f32 = 1200.;
/// The moths sit so far before a web (m), and so far aside of the straight way to it (degrees).
const MOTHS_M: [f32; 2] = [8., 14.];
const MOTHS_ASIDE_DEG: f32 = 22.;
/// The ground a trap is laid in is gentler than this.
const TRAP_SLOPE: f32 = 0.22;
/// What an ambush lies round stands so far from the road's edge (m): in plain view from it, and
/// whoever stays on the road is left alone.
const STAGE_OFF_ROAD_M: [f32; 2] = [11., 17.];
/// Those who wait lie so far to each side of it, and so much farther from the road (m).
const WAIT_ASIDE_M: f32 = 5.;
const WAIT_BEHIND_M: f32 = 3.;
/// An ambush keeps so far from everybody else's camp (m): one trouble at a time.
const AMBUSH_ALONE_M: f32 = 45.;
/// Spots looked at for each one that is wanted.
const TRIES: usize = 60;

/// What lies hidden on the way to a camp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum TrapKind {
    /// A hole under branches and leaves.
    Pit,
    /// A loop at a tree that holds the foot.
    Snare,
    /// A spider's web across the way, with a stump full of moths some steps before it.
    Web,
}

/// What lies by the road, and makes people come nearer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    FelledTree,
    DeadHorse,
    /// A chest, standing in the open.
    Chest,
    BrokenCart,
}

/// Who digs or lays traps in a region (`traps` in its file).
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct TrapLine {
    pub kind: TrapKind,
    /// The camp recipe of its owners: people, who stay where they are. Camps of theirs that stand
    /// here anyway get the traps first; where there are too few, new ones come with a trap each.
    pub owner: String,
    /// Traps per km² of the region's land.
    #[serde(default)]
    pub per_km2: f32,
    /// Traps with a place of their own, beside those.
    #[serde(default)]
    pub at: Vec<Spot>,
}

/// Who lies in wait in a region, and round what (`ambushes` in its file).
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct AmbushLine {
    pub stage: Stage,
    /// The camp recipe of those who wait: one or two.
    pub recipe: String,
    /// Ambushes per km² of the region's land. They lie beside its roads.
    #[serde(default)]
    pub per_km2: f32,
    /// When it is out (the words of a camp's `active`); always, where nothing is said.
    #[serde(default)]
    pub active: Vec<String>,
    /// Ambushes with a place of their own, beside those.
    #[serde(default)]
    pub at: Vec<Spot>,
    /// The share of its broken carts that are what they look like: a trader's, with nobody behind
    /// the bush and the load still in it. The wheel tells which.
    #[serde(default)]
    pub honest: f32,
}

/// A spot by a place of the map: for a trap the hole or the loop, for an ambush what lies there.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    pub place: String,
    /// East and south of the place's pin (m).
    pub offset_m: P2,
}

/// What it is that lies there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, engine_shelf::Keep)]
pub enum HiddenIs {
    Trap(TrapKind),
    Ambush(Stage),
    /// A trader's broken cart, and nobody there: the trader has gone for help.
    Cart,
}

/// Something hidden, on the land.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct Hidden {
    pub id: String,
    pub is: HiddenIs,
    pub region: String,
    /// The camp of its owners, or of those who wait. Nobody's (empty) for an honest cart.
    pub camp: String,
    /// The level of the land there, or of that camp.
    pub level: u32,
    pub camp_at: P2,
    pub at: P2,
    /// The way somebody comes who walks into it, away from the road and towards the camp.
    pub yaw_deg: f32,
    /// Where the moths of a web sit, whose dust shows it.
    pub moths: Option<P2>,
    pub seed: u32,
}

impl Spot {
    fn on(&self, map: &WorldMap) -> P2 {
        let pin = map.places.iter().find(|p| p.id == self.place).expect("checked at load").at;
        [pin[0] + self.offset_m[0], pin[1] + self.offset_m[1]]
    }
}

impl RegionLife {
    /// What is wrong with the traps and ambushes of the region `id`.
    pub(super) fn trap_faults(&self, id: &str, life: &LifeData, map: &WorldMap) -> Vec<String> {
        let mut why = vec![];
        let lines = (self.traps.iter().map(|t| (&t.owner, t.per_km2, &t.at)))
            .chain(self.ambushes.iter().map(|a| (&a.recipe, a.per_km2, &a.at)));
        for (recipe, per_km2, at) in lines {
            match life.recipes.get(recipe) {
                None => why.push(format!("region {id}: no camp recipe {recipe}")),
                Some(r) if r.patrol.is_some() => {
                    why.push(format!("region {id}: {recipe} wanders, and whoever hides something stays by it"));
                }
                Some(_) => {}
            }
            if !(per_km2 >= 0.) || (per_km2 == 0. && at.is_empty()) {
                why.push(format!("region {id}: {recipe} hides nothing: per_km2 above 0, or places in `at`"));
            }
            for s in at.iter().filter(|s| !map.places.iter().any(|p| p.id == s.place)) {
                why.push(format!("region {id}: the map has no place {}", s.place));
            }
        }
        for a in &self.ambushes {
            let most = life.recipes.get(&a.recipe).map_or(0, |r| r.mobs.iter().map(|m| m.count[1]).sum::<u32>());
            if most > AMBUSH_MOST {
                why.push(format!("region {id}: an ambush of {} is up to {most} at once, and {AMBUSH_MOST} are the most", a.recipe));
            }
            if life.recipes.get(&a.recipe).is_some_and(|r| r.site.is_some()) {
                why.push(format!("region {id}: {} has a camp, and nobody camps in an ambush", a.recipe));
            }
            if !(0. ..=1.).contains(&a.honest) || (a.honest > 0. && a.stage != Stage::BrokenCart) {
                why.push(format!("region {id}: `honest` is a share from 0 to 1, and only of broken carts"));
            }
            why.extend(crate::places::time_faults(&a.active).into_iter().map(|f| format!("region {id}: an ambush: {f}")));
        }
        let all: f32 = self.traps.iter().map(|t| t.per_km2).chain(self.ambushes.iter().map(|a| a.per_km2)).sum();
        if all > HIDDEN_PER_KM2 {
            why.push(format!("region {id}: {all} hidden threats per km², and {HIDDEN_PER_KM2} are the most"));
        }
        why
    }
}

/// Puts everything hidden on the land, and the camps that come with it into `out`.
#[allow(clippy::too_many_arguments)]
pub(super) fn plan(
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    levels: LevelsOf,
    enemies: &dyn Fn(&str, &str) -> bool,
    seed: u64,
    out: &mut Vec<PlannedCamp>,
) -> Result<(Vec<Hidden>, Vec<String>), AreaError> {
    let mut hidden: Vec<Hidden> = vec![];
    let mut short: Vec<String> = vec![];
    for (ri, region) in continent.map.regions.iter().enumerate() {
        let Some(rl) = life.regions.get(&region.id).filter(|r| !(r.traps.is_empty() && r.ambushes.is_empty())) else {
            continue;
        };
        let rseed = hash3(seed, ri as i64, 0x7_12AB);
        let mut hider = Hider { continent, life, field, levels, enemies, ri, camps: out, hidden: &mut hidden, short: &mut short };
        // What has a place of its own comes first: it has no other to go to.
        for (li, line) in rl.traps.iter().enumerate() {
            for (i, s) in line.at.iter().enumerate() {
                let key = hash3(rseed, li as i64, 0x1000 + i as i64);
                hider.trap_here(line, s.on(&continent.map), key).map_err(|e| {
                    AreaError(format!("region {}: a {:?} by {}: {e}", region.id, line.kind, s.place))
                })?;
            }
        }
        for (li, line) in rl.ambushes.iter().enumerate() {
            for (i, s) in line.at.iter().enumerate() {
                let key = hash3(rseed, li as i64, 0x2000 + i as i64);
                hider.ambush_here(line, s.on(&continent.map), key).map_err(|e| {
                    AreaError(format!("region {}: an ambush by {}: {e}", region.id, s.place))
                })?;
            }
        }
        let (land, km2) = region_samples(continent, ri, 1200, rseed);
        for (li, line) in rl.ambushes.iter().enumerate() {
            let key = hash3(rseed, li as i64, 0x3000);
            hider.ambushes(line, quota(line.per_km2 * km2, key), key);
        }
        for (li, line) in rl.traps.iter().enumerate() {
            let key = hash3(rseed, li as i64, 0x4000);
            hider.traps(line, quota(line.per_km2 * km2, key), &land, key);
        }
    }
    Ok((hidden, short))
}

/// The spot `far` metres from `p` along a heading.
fn step_out(p: P2, yaw_deg: f32, far: f32) -> P2 {
    let [x, _, z] = flat::ahead([p[0], 0., p[1]], yaw_deg, far);
    [x, z]
}

/// `want` as a whole number: the rest of it decides whether there is one more.
fn quota(want: f32, seed: u64) -> usize {
    want as usize + usize::from(Rng::new(seed ^ 0xB17).chance(want.fract()))
}

struct Hider<'a> {
    continent: &'a Continent,
    life: &'a LifeData,
    field: &'a LevelField,
    levels: LevelsOf<'a>,
    enemies: &'a dyn Fn(&str, &str) -> bool,
    ri: usize,
    camps: &'a mut Vec<PlannedCamp>,
    hidden: &'a mut Vec<Hidden>,
    /// Lines that got fewer than they ask for, and why: for whoever writes a region.
    short: &'a mut Vec<String>,
}

impl Hider<'_> {
    /// Up to `want` traps: at the camps of their owners, then at new ones on the `land`.
    fn traps(&mut self, line: &TrapLine, want: usize, land: &[P2], seed: u64) {
        let mut left = want;
        let region = &self.continent.map.regions[self.ri].id;
        let mut homes: Vec<(u64, usize)> = (self.camps.iter().enumerate())
            .filter(|(_, c)| c.recipe == line.owner && &c.region == region && c.patrol.is_none() && !c.starter)
            .map(|(i, c)| (hash3(seed, i64::from(c.seed), 1), i))
            .collect();
        homes.sort_unstable();
        for (key, i) in homes {
            if left == 0 {
                return;
            }
            left -= usize::from(self.trap_of(line.kind, i, key));
        }
        let mut why = BTreeMap::<String, usize>::new();
        for (i, &p) in land.iter().enumerate().take(left * TRIES) {
            if left == 0 {
                return;
            }
            let key = hash3(seed, i as i64, 2);
            let no = match self.home(&line.owner, p, key) {
                Err(e) => e,
                Ok(camp) => {
                    self.camps.push(camp);
                    if self.trap_of(line.kind, self.camps.len() - 1, key) {
                        left -= 1;
                        continue;
                    }
                    self.camps.pop();
                    "no good ground for a trap by the camp".into()
                }
            };
            *why.entry(no).or_default() += 1;
        }
        self.fell_short(&format!("{:?} by {}", line.kind, line.owner), want, left, &why);
    }

    /// A trap on the way to camp `i`, if there is room for one.
    fn trap_of(&mut self, kind: TrapKind, i: usize, seed: u64) -> bool {
        let camp = &self.camps[i];
        if self.hidden.iter().any(|h| h.camp == camp.id) {
            return false;
        }
        // Whoever comes, comes from the road, or from the nearest place there is.
        let from = self.whence(camp.at);
        let way = flat::yaw_to(camp.at, from);
        let mut rng = Rng::new(seed ^ 0x9_1709);
        let spot = (0..16).map(|_| step_out(camp.at, way + rng.range([-35., 35.]), rng.range(TRAP_OUT_M)))
            .filter(|&p| self.trap_ground(p).is_ok() && self.not_by_strangers(p, i).is_ok())
            .find_map(|p| Some((p, self.moths_before(kind, p, flat::yaw_to(p, camp.at), seed).ok()?)));
        let Some((at, moths)) = spot else { return false };
        self.lay(HiddenIs::Trap(kind), at, flat::yaw_to(at, camp.at), i, seed);
        self.hidden.last_mut().expect("just laid").moths = moths;
        true
    }

    /// The trap a region's file wants at `at`, for the nearest camp of its owners or a new one.
    fn trap_here(&mut self, line: &TrapLine, at: P2, seed: u64) -> Result<(), String> {
        self.trap_ground(at)?;
        let theirs = |c: &PlannedCamp| c.recipe == line.owner && c.patrol.is_none() && !c.starter;
        let near = |c: &PlannedCamp| (TRAP_OUT_M[0]..=TRAP_OUT_M[1]).contains(&dist(c.at, at));
        let i = match self.camps.iter().position(|c| theirs(c) && near(c)) {
            Some(i) => i,
            None => {
                let mut rng = Rng::new(seed);
                // Behind it, seen from where people come.
                let on = flat::yaw_to(self.whence(at), at);
                let camp = (0..TRIES).find_map(|_| {
                    let p = step_out(at, on + rng.range([-60., 60.]), rng.range(TRAP_OUT_M));
                    self.home(&line.owner, p, seed).ok()
                });
                self.camps.push(camp.ok_or_else(|| format!("no room for {} near it", line.owner))?);
                self.camps.len() - 1
            }
        };
        self.not_by_strangers(at, i)?;
        let yaw = flat::yaw_to(at, self.camps[i].at);
        let moths = self.moths_before(line.kind, at, yaw, seed)?;
        self.lay(HiddenIs::Trap(line.kind), at, yaw, i, seed);
        self.hidden.last_mut().expect("just laid").moths = moths;
        Ok(())
    }

    /// Where the moths sit that give away a web at `at`, which one walks into along `yaw_deg`:
    /// before it. None for the other traps, which are their own sign.
    fn moths_before(&self, kind: TrapKind, at: P2, yaw_deg: f32, seed: u64) -> Result<Option<P2>, String> {
        if kind != TrapKind::Web {
            return Ok(None);
        }
        let mut rng = Rng::new(seed ^ 0x3_0743);
        let spot = (0..16)
            .map(|_| step_out(at, yaw_deg + 180. + rng.range([-MOTHS_ASIDE_DEG, MOTHS_ASIDE_DEG]), rng.range(MOTHS_M)))
            .find(|&p| self.trap_ground(p).is_ok());
        spot.map(Some).ok_or_else(|| "no room for the moths before it".into())
    }

    /// Up to `want` ambushes beside the region's roads.
    fn ambushes(&mut self, line: &AmbushLine, want: usize, seed: u64) {
        let mut left = want;
        let mut why = BTreeMap::<String, usize>::new();
        // Where the roads have no room, the ways people take from one place to the next.
        for (k, ways) in [self.roads(), self.ways()].into_iter().enumerate() {
            let mut rng = Rng::new(hash3(seed, k as i64, 5));
            let mut beside: Vec<P2> = vec![];
            for (a, b, width) in ways {
                let across = flat::yaw_to(a, b);
                beside.extend(along(a, b).step_by(8).map(|p| {
                    let side = if rng.chance(0.5) { 90. } else { -90. };
                    step_out(p, across + side, width * 0.5 + rng.range(STAGE_OFF_ROAD_M))
                }));
            }
            beside.retain(|&p| self.continent.region_index(p[0], p[1]) == self.ri && !self.mild(p));
            for t in 0..want * TRIES * 3 {
                if left == 0 || beside.is_empty() {
                    break;
                }
                let at = beside.swap_remove((rng.next_u64() % beside.len() as u64) as usize);
                match self.ambush_here(line, at, hash3(seed, t as i64, 3 + k as i64)) {
                    Ok(()) => left -= 1,
                    Err(e) => *why.entry(e).or_default() += 1,
                }
            }
        }
        self.fell_short(&format!("{:?} by {}", line.stage, line.recipe), want, left, &why);
    }

    /// Every stretch of road, with its width.
    fn roads(&self) -> Vec<(P2, P2, f32)> {
        self.continent.roads.iter().flat_map(|r| r.line.windows(2).map(|w| (w[0], w[1], r.width_m))).collect()
    }

    /// From each place of the region straight to the two nearest others: no road, but a way people take.
    fn ways(&self) -> Vec<(P2, P2, f32)> {
        let places = || self.continent.map.places.iter().map(|p| p.at);
        let mut out = vec![];
        for a in places().filter(|p| self.continent.region_index(p[0], p[1]) == self.ri) {
            let mut others: Vec<P2> = places().filter(|&b| (1. ..WAY_M).contains(&dist(a, b))).collect();
            others.sort_by(|p, q| dist(a, *p).total_cmp(&dist(a, *q)));
            out.extend(others.into_iter().take(2).map(|b| (a, b, 2.)));
        }
        out
    }

    /// Notes that `left` of the `want` a line asks for found no spot.
    fn fell_short(&mut self, what: &str, want: usize, left: usize, why: &BTreeMap<String, usize>) {
        if left > 0 {
            let region = &self.continent.map.regions[self.ri].id;
            self.short.push(format!("{region}: {what}: {left} of {want} found no spot; tried: {why:?}"));
        }
    }

    /// The ambush `line` round what lies at `at`.
    fn ambush_here(&mut self, line: &AmbushLine, at: P2, seed: u64) -> Result<(), String> {
        let c = self.continent;
        if !open_walk(c, at, None) {
            return Err("too near a place, a town or the coast, or wet".into());
        }
        if c.slope(at[0], at[1]) > STAGE_SLOPE {
            return Err("too steep".into());
        }
        if c.road_at(at[0], at[1]).is_some_and(|r| r.distance < r.width_m * 0.5 + 3.) {
            return Err("on another road".into());
        }
        let roads = &self.life.roads;
        if roads.owner_at(c, at).is_some_and(|o| roads.owners.get(o).is_some_and(|o| o.guards.is_some())) {
            return Err("guards walk that road".into());
        }
        self.apart(at)?;
        if self.camps.iter().any(|o| dist(o.at, at) < AMBUSH_ALONE_M) {
            return Err(format!("somebody else lives within {AMBUSH_ALONE_M} m"));
        }
        let road = |p: P2| c.road_at(p[0], p[1]).map(|r| r.road);
        let same_road = |h: &Hidden| matches!(h.is, HiddenIs::Ambush(_)) && dist(h.at, at) < AMBUSH_ROAD_GAP_M && road(h.at) == road(at);
        if self.hidden.iter().any(same_road) {
            return Err(format!("another ambush lies by this road within {AMBUSH_ROAD_GAP_M} m"));
        }
        let yaw = flat::yaw_to(self.whence(at), at);
        // They wait a little farther from the road than what lies there, one on each side of it.
        let camp_at = step_out(at, yaw, WAIT_BEHIND_M);
        if Rng::new(seed ^ 0xCA_27).chance(line.honest) {
            let level = band_level(self.field.at(c, at), &c.map.regions[self.ri]);
            self.put(HiddenIs::Cart, at, yaw, (String::new(), camp_at, level), seed);
            return Ok(());
        }
        let mut camp = self.group(&line.recipe, camp_at, seed)?;
        for (i, m) in camp.mobs.iter_mut().enumerate() {
            let side = if i % 2 == 0 { 90. } else { -90. };
            let p = step_out(camp_at, yaw + side, WAIT_ASIDE_M);
            if !open_walk(c, p, None) || c.slope(p[0], p[1]) > STAGE_SLOPE * 1.3 {
                return Err("no room beside it for those who wait".into());
            }
            m.at = [p[0] - camp_at[0], p[1] - camp_at[1]];
            m.yaw_deg = flat::yaw_to(p, at);
        }
        if !line.active.is_empty() {
            camp.active.clone_from(&line.active);
        }
        self.camps.push(camp);
        self.lay(HiddenIs::Ambush(line.stage), at, yaw, self.camps.len() - 1, seed);
        Ok(())
    }

    fn lay(&mut self, is: HiddenIs, at: P2, yaw_deg: f32, camp: usize, seed: u64) {
        let camp = &self.camps[camp];
        let level = camp.mobs.iter().map(|m| m.level).max().unwrap_or(1);
        self.put(is, at, yaw_deg, (camp.id.clone(), camp.at, level), seed);
    }

    fn put(&mut self, is: HiddenIs, at: P2, yaw_deg: f32, (camp, camp_at, level): (String, P2, u32), seed: u64) {
        let region = self.continent.map.regions[self.ri].id.clone();
        let what = match is {
            HiddenIs::Trap(TrapKind::Pit) => "pit",
            HiddenIs::Trap(TrapKind::Snare) => "snare",
            HiddenIs::Trap(TrapKind::Web) => "web",
            HiddenIs::Ambush(_) => "ambush",
            HiddenIs::Cart => "cart",
        };
        // Named after its spot, so that a change elsewhere in the region renames nothing.
        let id = format!("{what}/{region}/{:.0}_{:.0}", at[0], at[1]);
        self.hidden.push(Hidden { id, is, region, camp, camp_at, level, at, yaw_deg, moths: None, seed: (seed >> 32) as u32 });
    }

    /// Whether the land at `p` takes a trap.
    fn trap_ground(&self, p: P2) -> Result<(), String> {
        let c = self.continent;
        let [x, z] = p;
        if !clear_of_places(c, p, None, rules::COAST_M, OnPatch::Out) {
            return Err("too near a place, a town or the coast".into());
        }
        if c.region_index(x, z) != self.ri {
            return Err("outside the region".into());
        }
        if c.road_at(x, z).is_some_and(|r| r.distance < r.width_m * 0.5 + OFF_ROAD_M) || c.ford_or_bridge_near(x, z) {
            return Err(format!("within {OFF_ROAD_M} m of a road"));
        }
        let wet = |[x, z]: P2| c.water_level(x, z).is_some_and(|l| l > c.height(x, z) - 0.6);
        let round = |far: f32| (0..8).map(move |k| step_out(p, k as f32 * 45., far));
        if c.river_at(x, z).is_some_and(|r| r.distance < r.width_m * 0.5 + OFF_RIVER_M) || wet(p) || round(OFF_WATER_M).any(wet) {
            return Err("too near water".into());
        }
        // Even ground all round, and earth: nobody digs in a cliff or over a cave.
        if std::iter::once(p).chain(round(3.)).any(|[x, z]| c.slope(x, z) > TRAP_SLOPE) {
            return Err("too steep".into());
        }
        if c.rock_at(x, z).is_some() || c.on_passage(x, z, 8.) || c.near_giant(p, rules::GIANT_M) || c.dungeons_at(x, z).next().is_some() {
            return Err("rock, a cave, a dungeon or a giant's roots are under it".into());
        }
        if c.farm_bound_across(step_out(p, 0., OFF_WALL_M), step_out(p, 180., OFF_WALL_M), OFF_WALL_M) {
            return Err("a wall or a hedge is too near".into());
        }
        self.apart(p)
    }

    /// Nobody but the camp `own` lives right by a trap at `p`.
    fn not_by_strangers(&self, p: P2, own: usize) -> Result<(), String> {
        let near = self.camps.iter().enumerate().any(|(i, o)| i != own && dist(o.at, p) < OFF_CAMP_M);
        if near { Err("somebody else's camp is too near".into()) } else { Ok(()) }
    }

    /// Whether newcomers hunt at `p`: in the bands round a start town where singles of level 1 and 2
    /// live. Farther out in its ring somebody may hide who is no stronger than the land there.
    fn mild(&self, p: P2) -> bool {
        let bands = &self.life.starters.bands;
        let width = bands.iter().take_while(|b| b.levels[1] <= MILD_LEVEL).last().map_or(0., |b| b.to_m);
        self.field.by_a_start_town(p, width + 50.)
    }

    /// Far from everything else that is hidden, and from the newcomers of a start town.
    fn apart(&self, p: P2) -> Result<(), String> {
        if let Some(h) = self.hidden.iter().find(|h| dist(h.at, p) < HIDDEN_GAP_M) {
            return Err(format!("{} lies within {HIDDEN_GAP_M} m", h.id));
        }
        if self.mild(p) {
            return Err("where a start town's newcomers hunt".into());
        }
        Ok(())
    }

    /// A new camp of `recipe` for a trap, where one can live.
    fn home(&self, recipe: &str, p: P2, seed: u64) -> Result<PlannedCamp, String> {
        let slope = if self.life.recipes[recipe].site.is_some() { rules::SLOPE } else { rules::PACK_SLOPE };
        let room = ground_ok(self.continent, p, None, slope)
            && !self.mild(p)
            && !self.camps.iter().any(|o| dist(o.at, p) < rules::GROUP_GAP_M);
        if !room {
            return Err("no room for a camp".into());
        }
        self.group(recipe, p, seed)
    }

    fn group(&self, recipe: &str, p: P2, seed: u64) -> Result<PlannedCamp, String> {
        let region = &self.continent.map.regions[self.ri];
        let recipe = &self.life.recipes[recipe];
        let level = band_level(self.field.at(self.continent, p), region);
        if !fits_level(recipe, level, self.levels) {
            return Err(format!("{} does not fit level {level}", recipe.id));
        }
        let at_war = |c: &PlannedCamp| matches!((&c.faction, &recipe.faction), (Some(a), Some(b)) if (self.enemies)(a, b) || (self.enemies)(b, a));
        if self.camps.iter().any(|c| dist(c.at, p) < rules::FACTION_GAP_M && at_war(c)) {
            return Err(format!("an enemy camp stands within {} m", rules::FACTION_GAP_M));
        }
        let mut camp = make(self.continent, self.field, recipe, region, self.ri, 0, p, level, seed, self.levels, None, None)
            .ok_or_else(|| format!("{} finds no room", recipe.id))?;
        camp.id = format!("{}_by_{:.0}_{:.0}_{}", region.id, p[0], p[1], recipe.id);
        if let Some(h) = self.life.habitats.get(&recipe.id) {
            camp.active.clone_from(&h.active);
        }
        Ok(camp)
    }

    /// Where people come from who come to `p`: the nearest road within 400 m, or the nearest place.
    fn whence(&self, p: P2) -> P2 {
        let c = self.continent;
        let on_road = c.roads.iter().flat_map(|r| r.line.windows(2)).map(|w| {
            let (d, t) = flat::to_line(p, w[0], w[1]);
            (d, [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t])
        });
        let nearest = |a: (f32, P2), b: (f32, P2)| if b.0 < a.0 { b } else { a };
        on_road.reduce(nearest).filter(|(d, _)| *d < 400.)
            .or_else(|| c.map.places.iter().map(|pl| (dist(pl.at, p), pl.at)).reduce(nearest))
            .map_or(p, |(_, at)| at)
    }
}

#[cfg(test)]
#[path = "traps/tests.rs"]
mod tests;
