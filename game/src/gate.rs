//! Where characters are put down: a new character's home town and the GM
//! gate's destinations.
//!
//! The data says *where* with a [`Spot`] (`areas::destinations`: a town's
//! market, the door of its inn, a mob camp, a herd, a point). [`Land`] turns
//! a spot into feet and a facing: it knows the ground, the town plans and
//! the camps. A new character begins at the spot selected by `starts.json`.
//!
//! The [`Gate`] is the GM power `gm_gate` (`data/gm.json`) on the game's
//! side: it works out where every destination of `destinations.json` is and
//! hands each to the host as a travel node of the `destinations` network,
//! and it draws the list to pick from. Picking sends the same
//! [`Intent::Portal`](crate::intent::Intent::Portal) a wizard's portal does,
//! so the Gate opens the real see-through doorway.
//!
//! A town's spots need its plan, and planning a town takes a second or
//! more: the destinations are worked out on a background thread, a town at
//! a time, and arrive over the next seconds (the list shows which are still
//! on their way). The herds are found on the main thread (the herds live
//! there), one a frame.

use crate::encounters::EncountersFile;
use crate::host::{gate_node_id, DoorEnd, Host, TravelNode};
use crate::towns::{way_in, MapTowns};
use crate::wildlife::Wildlife;
use engine::parallel::Job;
use engine::prelude::*;
use engine::settlement::geom2::point_in_poly;
use engine::settlement::town::{dist_to_poly, BuildingKind, StreetKind, TownPlan};
use engine::ui_skin::ButtonKind;
use solvane_areas::continent::Continent;
use solvane_areas::destinations::{Destinations, Spot, Starts};
use solvane_base::flat;
use solvane_rules::bestiary::BossDef;
use solvane_rules::data::TravelNetwork;
use std::collections::{BTreeMap, VecDeque};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

/// How far before a house's door one arrives (metres).
const BEFORE_DOOR_M: f64 = 7.0;
/// How far outside a town's wall or edge its `gate` spot lies (metres).
const BEFORE_GATE_M: f64 = 18.0;
/// A herd is looked for this far round its place (metres).
const HERD_REACH_M: f32 = 1500.0;

/// The ground, the towns and the camps: what a [`Spot`] is worked out on.
pub struct Land {
    pub continent: Arc<Continent>,
    pub towns: Arc<MapTowns>,
    /// Every camp of `encounters.json`, in the continent's frame, with the
    /// height of its floor when it lies under the land (a dungeon's). The
    /// game replaces them with the camps as the host placed them
    /// ([`Land::with_camps`]: the abbey's and the estate's turned with their
    /// road, the world's planned camps added).
    pub camps: BTreeMap<String, ([f32; 2], Option<f32>)>,
}

/// How far before a dungeon's mouth its `entrance` stands (metres).
const BEFORE_MOUTH_M: f32 = 8.0;
/// How far before a warren's yard one stands when it has no mouth (metres).
const BEFORE_YARD_M: f32 = 17.0;
/// How far inside a mouth with the sea before it one stands (metres).
const INSIDE_MOUTH_M: f32 = 6.0;
/// How far down the lane from the estate's gate (metres).
const BEFORE_BUILT_GATE_M: f32 = 12.0;

/// A herd still to be found: `back_m` before it, facing `yaw_deg`.
pub struct Herd {
    pub kind: String,
    pub from: [f32; 2],
    pub back_m: f32,
    pub yaw_deg: f32,
}

/// What working out a spot gave.
pub enum Stand {
    At(DoorEnd),
    /// The herds live on the main thread: [`Land::herd_end`] there.
    Herd(Herd),
}

/// Walks a street's centre line in steps of about a metre.
fn along(pts: &[f64]) -> impl Iterator<Item = [f64; 2]> + '_ {
    pts.chunks_exact(2)
        .zip(pts.chunks_exact(2).skip(1))
        .flat_map(|(a, b)| {
            let len = flat::dist([b[0], b[1]], [a[0], a[1]]);
            let n = len.ceil().max(1.0) as usize;
            (0..n).map(move |i| {
                let t = i as f64 / n as f64;
                [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
            })
        })
        .chain(pts.chunks_exact(2).last().map(|p| [p[0], p[1]]))
}

/// The roads of a town (its lanes and tracks when it has none).
fn roads(plan: &TownPlan) -> Vec<&[f64]> {
    let of = |kind: StreetKind| -> Vec<&[f64]> {
        (plan.streets.iter())
            .filter(|s| s.kind == kind && s.pts.len() >= 4)
            .map(|s| s.pts.as_slice())
            .collect()
    };
    let roads = of(StreetKind::Road);
    if roads.is_empty() {
        of(StreetKind::Lane)
    } else {
        roads
    }
}

/// Where a road comes into the market, x and z, and the yaw that faces the
/// market's middle from there.
pub fn market_spot(plan: &TownPlan) -> Result<([f64; 2], f32), String> {
    let [cx, cz] = plan.centre;
    let far = |p: &[f64; 2]| (p[0] - cx).hypot(p[1] - cz);
    // Just outside the market place, on the road.
    let edge = (plan.market.chunks_exact(2))
        .map(|p| (p[0] - cx).hypot(p[1] - cz))
        .fold(0.0, f64::max)
        + 4.0;
    let at = roads(plan)
        .into_iter()
        .flat_map(along)
        .min_by(|a, b| (far(a) - edge).abs().total_cmp(&(far(b) - edge).abs()))
        .ok_or("the town has no road")?;
    if (far(&at) - edge).abs() > 25.0 {
        return Err("no road comes to the market".into());
    }
    Ok((at, ((cx - at[0]).atan2(cz - at[1])).to_degrees() as f32))
}

/// A spot on a road outside the town's wall (its edge, when it has no
/// wall), and the yaw that looks back along the road at the gate.
pub fn gate_spot(plan: &TownPlan) -> Result<([f64; 2], f32), String> {
    let ring: &[f64] = match &plan.wall {
        Some(w) => &w.ring,
        None => &plan.outline,
    };
    let [cx, cz] = plan.centre;
    for road in roads(plan) {
        // Outward: from the end nearer the middle.
        let mut pts: Vec<[f64; 2]> = along(road).collect();
        let far = |p: &[f64; 2]| (p[0] - cx).hypot(p[1] - cz);
        if far(&pts[0]) > far(&pts[pts.len() - 1]) {
            pts.reverse();
        }
        let out = (pts.iter()).position(|p| {
            !point_in_poly(ring, p[0], p[1]) && dist_to_poly(ring, p[0], p[1]) >= BEFORE_GATE_M
        });
        if let Some(i) = out {
            let (at, back) = (pts[i], pts[i.saturating_sub(6)]);
            let yaw = ((back[0] - at[0]).atan2(back[1] - at[1])).to_degrees() as f32;
            return Ok((at, yaw));
        }
    }
    Err("no road leaves the town".into())
}

impl Land {
    /// The ground, the towns and every camp of `encounters`.
    pub fn new(
        continent: Arc<Continent>,
        towns: Arc<MapTowns>,
        encounters: &EncountersFile,
    ) -> Land {
        let mut camps = BTreeMap::new();
        let (abbey, estate) = (continent.cloister(), continent.estate());
        for (map, m) in &encounters.maps {
            // A camp is placed in its map's frame; an authored map sits at
            // its `at` on the continent, and the abbey's and the estate's
            // camps turn with their road (dungeon/veyn.rs, thornwall.rs).
            let off = (continent.map.maps.iter())
                .find(|r| &r.id == map)
                .map_or([0.0, 0.0], |r| r.at);
            for c in &m.camps {
                let at = match map.as_str() {
                    solvane_areas::continent::veyn::SITE => abbey.map(|q| q.world(c.at)),
                    solvane_areas::continent::thornwall::SITE => estate.map(|e| e.world(c.at)),
                    _ => Some([c.at[0] + off[0], c.at[1] + off[1]]),
                };
                if let Some(at) = at {
                    camps.insert(c.id.clone(), (at, c.y));
                }
            }
        }
        Land {
            continent,
            towns,
            camps,
        }
    }

    /// The camps as the host has them, in the continent's frame (id, where,
    /// floor height under the land): they replace the file's.
    pub fn with_camps<'a>(
        mut self,
        camps: impl IntoIterator<Item = (&'a str, [f32; 2], Option<f32>)>,
    ) -> Land {
        for (id, at, y) in camps {
            self.camps.insert(id.to_string(), (at, y));
        }
        self
    }

    /// Before the way into the built dungeon `id`, facing in (see
    /// [`Spot::entrance`]).
    pub fn entrance(&self, id: &str, back_m: Option<f32>) -> Result<DoorEnd, String> {
        let land = &self.continent;
        let built = |at: [f32; 2], yaw: f32| {
            self.before(at, None, back_m.unwrap_or(BEFORE_BUILT_GATE_M), yaw)
        };
        if id == solvane_areas::continent::veyn::SITE {
            // The route walk's start: already on the road, 20 m out.
            let q = land.cloister().ok_or("Saint Veyn does not end Blight Road")?;
            let at = q.world(crate::dungeon::veyn::START);
            return self.before(at, None, back_m.unwrap_or(0.0), q.yaw());
        }
        if id == solvane_areas::continent::thornwall::SITE {
            let e = land.estate().ok_or("Thornwall Estate does not end its lane")?;
            return built(e.world([0.0, 0.0]), e.yaw());
        }
        if let Some(e) = land.dungeons.iter().flat_map(|w| w.town_entries()).find(|e| e.pin == id) {
            // Face the opening from the same clear spot used to step off the ladder.
            let [x, z] = e.world_xz(0., 0.5 * e.depth_m + crate::dungeon::ladder::STEP_OUT);
            let floor = if e.building.is_some() { e.at[1] } else { land.height(x, z) };
            return Ok(DoorEnd {
                at: [x, floor, z],
                yaw_deg: (e.yaw_deg + 180.).rem_euclid(360.),
            });
        }
        // By a mouth's own pin, or the dungeon's name for its first mouth.
        let mouth = (land.dungeons.iter().flat_map(|w| w.mouths()).find(|m| m.id == id))
            .or_else(|| land.dungeons.iter().find(|w| w.id() == id)?.mouths().next());
        if let Some(m) = mouth {
            let at = [m.at[0], m.at[2]];
            // A mouth out in the sea has no yard: one stands just inside it.
            return (self.before(at, None, back_m.unwrap_or(BEFORE_YARD_M), m.yaw()))
                .or_else(|_| self.before(at, Some(m.at[1]), -INSIDE_MOUTH_M, m.yaw()));
        }
        let w = (land.dungeons.iter())
            .find(|w| w.id() == id)
            .ok_or_else(|| format!("no dungeon `{id}` (warrens, hollows.json, delves.json)"))?;
        if let Some(g) = w.file().gates.first() {
            let yaw = g.outside.yaw_deg + 180.0;
            let at = [g.outside.at[0], g.outside.at[2]];
            return self.before(at, None, back_m.unwrap_or(BEFORE_MOUTH_M), yaw);
        }
        Err(format!("{id} has no mouth and no facing"))
    }

    /// Before pocket `id` (`pockets.json`), outside its rim: from the
    /// south, or from the first side that is dry land.
    pub fn before_pocket(&self, id: &str) -> Result<DoorEnd, String> {
        let plan = (self.continent.pockets.as_ref()).ok_or("the land has no pockets")?;
        let p = (plan.pockets.iter())
            .find(|p| p.spec.id == id)
            .ok_or_else(|| format!("no pocket `{id}`"))?;
        let back = p.spec.radius_m + 12.0;
        let mut why = String::new();
        for yaw in [180.0, 0.0, 90.0, 270.0] {
            match self.before(p.spec.at, None, back, yaw) {
                Ok(end) => return Ok(end),
                Err(e) => why = e,
            }
        }
        Err(why)
    }

    /// Standing on open ground at (x, z), facing `yaw_deg`; `y` puts the
    /// feet under the land, on the dungeon's floor near that height (an
    /// error where there is none), also under the sea. Without it, sea, lake
    /// and river are refused.
    pub fn on_ground(
        &self,
        x: f32,
        z: f32,
        y: Option<f32>,
        yaw_deg: f32,
    ) -> Result<DoorEnd, String> {
        if y.is_none() {
            self.dry([x, z])?;
        }
        let ground = match y {
            // A rough height may identify an upper gallery or a carved floor.
            Some(y) => self.towns.camp_floor(x, z, Some(y))?,
            None => self.continent.height(x, z),
        };
        Ok(DoorEnd {
            at: [x, ground, z],
            yaw_deg: yaw_deg.rem_euclid(360.0),
        })
    }

    /// An error where the sea, a lake or a river stands over the land.
    fn dry(&self, [x, z]: [f32; 2]) -> Result<(), String> {
        let land = &self.continent;
        if !land.map.on_land([x, z]) {
            return Err(format!("{x:.0} {z:.0} is out at sea"));
        }
        if land.water_level(x, z).is_some_and(|w| w > land.height(x, z) + 0.3) {
            return Err(format!("{x:.0} {z:.0} is under water"));
        }
        Ok(())
    }

    /// `back_m` before the thing at `at`, looking at it along `yaw_deg`.
    pub fn before(
        &self,
        at: [f32; 2],
        y: Option<f32>,
        back_m: f32,
        yaw_deg: f32,
    ) -> Result<DoorEnd, String> {
        let [sin, cos] = flat::toward(yaw_deg);
        self.on_ground(
            at[0] - sin * back_m,
            at[1] - cos * back_m,
            y,
            yaw_deg,
        )
    }

    /// Resolve a wildlife destination against the actual roaming population.
    pub(crate) fn herd_end(&self, herd: &Herd, wildlife: &Wildlife) -> Result<DoorEnd, String> {
        let from = Vec2::new(herd.from[0], herd.from[1]);
        match wildlife.find(&herd.kind, from, HERD_REACH_M) {
            Ok(Some(site)) => self.before(site.to_array(), None, herd.back_m, herd.yaw_deg),
            Ok(None) => Err(format!(
                "no {} within {HERD_REACH_M:.0} m",
                solvane_base::words::spaced(&herd.kind)
            )),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Where `spot` is. A town's spot plans the town when nobody has yet,
    /// which takes a second or more: off the main thread while the game
    /// plays (at the start, behind the loading screen, it is fine).
    pub fn stand(&self, spot: &Spot) -> Result<Stand, String> {
        let map = &self.continent.map;
        let yaw = spot.yaw_deg.unwrap_or(180.0);
        let place = match &spot.place {
            Some(id) => Some(
                (map.places.iter())
                    .find(|p| &p.id == id)
                    .ok_or_else(|| format!("no place `{id}` on the map"))?,
            ),
            None => None,
        };
        if let Some(kind) = &spot.wildlife {
            let from = (place.map(|p| p.at).or(spot.at))
                .ok_or("wildlife needs a place or at to look from")?;
            return Ok(Stand::Herd(Herd {
                kind: kind.clone(),
                from,
                back_m: spot.back_m.unwrap_or(40.0),
                yaw_deg: yaw,
            }));
        }
        if let Some(id) = &spot.camp {
            let (at, y) =
                (self.camps.get(id)).ok_or_else(|| format!("no camp `{id}` in data/encounters/"))?;
            let back = spot.back_m.unwrap_or(30.0);
            // A camp on the sea bed is met on the sea bed.
            let bed = y.is_none() && self.dry(*at).is_err();
            let y = if bed { Some(self.towns.camp_floor(at[0], at[1], None)?) } else { *y };
            // With no facing given, the first side with a floor (a boss's
            // room under the land is not as long one way as the other).
            let sides: &[f32] = match spot.yaw_deg {
                Some(_) => &[yaw],
                None => &[180.0, 0.0, 90.0, 270.0],
            };
            let mut why = String::new();
            for side in sides {
                match self.before(*at, y, back, *side) {
                    Ok(end) => return Ok(Stand::At(end)),
                    Err(e) => why = e,
                }
            }
            return Err(why);
        }
        if let Some(id) = &spot.entrance {
            return self.entrance(id, spot.back_m).map(Stand::At);
        }
        if let Some(id) = &spot.pocket {
            return self.before_pocket(id).map(Stand::At);
        }
        if let Some(at) = spot.at {
            return (self.before(at, spot.y, spot.back_m.unwrap_or(0.0), yaw)).map(Stand::At);
        }
        let place = place.ok_or("needs a place, a camp, a herd or a point")?;
        let town = self.towns.plan_of(&place.id);
        let Some(town) = town else {
            if let Some(s) = &spot.spot {
                return Err(format!(
                    "{} is not a town the game builds yet (spot `{s}`)",
                    place.name
                ));
            }
            let back = (spot.back_m).unwrap_or(place.footprint_m.unwrap_or(30.0) + 10.0);
            // With no facing given, the first side that is dry land.
            let sides: &[f32] = match spot.yaw_deg {
                Some(_) => &[yaw],
                None => &[180.0, 0.0, 90.0, 270.0],
            };
            // With no distance given either, farther out for a place in the
            // water (a wreck, a drowned temple) until the shore is reached.
            let reach: &[f32] = match spot.back_m {
                Some(_) => &[1.0],
                None => &[1.0, 2.0, 4.0, 8.0],
            };
            let mut why = String::new();
            for k in reach {
                for side in sides {
                    match self.before(place.at, None, back * k, *side) {
                        Ok(end) => return Ok(Stand::At(end)),
                        Err(e) => why = e,
                    }
                }
            }
            return Err(why);
        };
        let plan = &town.plan;
        let on_street =
            |(at, yaw): ([f64; 2], f32)| self.on_ground(at[0] as f32, at[1] as f32, None, yaw);
        let house = |kind: BuildingKind, name: &str| {
            let way = way_in(plan, kind, BEFORE_DOOR_M)
                .ok_or_else(|| format!("{} has no open {name}", place.name))?;
            Ok(DoorEnd {
                at: way.start,
                yaw_deg: way.yaw_deg.rem_euclid(360.0),
            })
        };
        let end: Result<DoorEnd, String> = match spot.spot.as_deref().unwrap_or("market") {
            s if s.starts_with("venue:") => {
                let v = place.venue(&s[6..]).ok_or_else(|| format!("unknown {s} in {}", place.id))?;
                let [x, rise, z] = place.venue_position(v);
                let a = place.venue_yaw(v).to_radians();
                let d = crate::townsfolk::TALK_FRONT_M as f32;
                let y = self.continent.height(place.at[0], place.at[1]) + rise;
                let mut at = [x + d * a.cos(), y, z + d * a.sin()];
                at[1] = self.towns.restore_floor(at);
                if (at[1] - y).abs() > 0.3 {
                    return Err(format!("{} has no floor at {s}", place.id));
                }
                Ok(DoorEnd { at, yaw_deg: spot.yaw_deg.unwrap_or((-90. - place.venue_yaw(v)).rem_euclid(360.)) })
            }
            "canopy" => self.towns.canopy_arrival(&place.id).map(|p| DoorEnd {
                at: p.to_array(),
                yaw_deg: spot.yaw_deg.unwrap_or(0.),
            }),
            "market" => market_spot(plan).and_then(on_street),
            "gate" if place.id == crate::pineward::TOWN => {
                let (p, yaw) = self
                    .towns
                    .pineward()
                    .ok_or("missing Pineward road")?
                    .approach();
                self.on_ground(p.x, p.z, None, yaw)
            }
            "gate" => gate_spot(plan).and_then(on_street),
            "inn" => house(BuildingKind::Inn, "inn"),
            "temple" => house(BuildingKind::Temple, "temple"),
            "smithy" => house(BuildingKind::Smithy, "smithy"),
            "bakery" => house(BuildingKind::Bakery, "bakery"),
            "hall" => house(BuildingKind::Hall, "hall"),
            other => Err(format!("unknown spot `{other}`")),
        };
        end.map(Stand::At)
    }

    /// Where a new character begins: a spot that needs no herd.
    pub fn start(&self, spot: &Spot) -> Result<DoorEnd, String> {
        match self.stand(spot)? {
            Stand::At(end) => Ok(end),
            Stand::Herd(_) => Err("a start cannot be a herd".into()),
        }
    }

    /// Feet and facing of whoever arrives at `spot`, on its floor and clear
    /// of hatches and hulls.
    pub fn arrive(&self, spot: &Spot) -> Result<([f32; 3], f32), String> {
        let end = self.start(spot)?;
        let [x, y, z] = end.at;
        let raised = spot.spot.as_deref().is_some_and(Spot::raised);
        let y = if raised { y } else { self.continent.height(x, z) };
        Ok((self.towns.safe_arrival([x, y + 0.05, z]), end.yaw_deg))
    }

    /// Where a stuck player is put down (`Host::set_haven`): the start all
    /// peoples share. It plans the town: on a worker.
    pub fn haven(&self, starts: &Starts) -> Result<([f32; 3], f32), String> {
        let spot = starts.shared().map_err(|e| e.0)?;
        self.arrive(spot.ok_or("starts.json: no start that all peoples share")?)
    }
}

/// How far a destination is.
#[derive(Clone, Debug, PartialEq)]
pub enum Ready {
    /// Still being worked out.
    Waiting,
    Yes,
    /// Why it cannot be reached.
    No(String),
}

/// What the list's panel did this frame.
#[derive(Clone, Debug, PartialEq)]
pub enum GatePick {
    /// A destination: the id of its travel node on the host.
    Go(String),
    Cancel,
}

/// The GM gate on the game's side: the destinations worked out, and the
/// list to pick from.
pub struct Gate {
    list: Destinations,
    land: Arc<Land>,
    ready: Vec<Ready>,
    started: bool,
    results: Option<Receiver<(usize, Result<Stand, String>)>>,
    herds: VecDeque<(usize, Herd)>,
    /// The heading shown and its page.
    group: usize,
    page: usize,
}

/// Destinations a page of the list holds (two columns).
const PAGE: usize = 16;

/// The headings the Gate fills from the land itself, so every hollow,
/// delve and pocket is on the list the day it is built: (id, name).
pub const FOUND_GROUPS: [(&str, &str); 2] = [
    ("delves", "Hollows and delves"),
    ("pockets", "Pockets and landmarks"),
];

/// The GM list and the maps use the same names as the service addresses.
pub(crate) fn venue_stops(map: &solvane_areas::world::WorldMap)
    -> impl Iterator<Item = solvane_areas::destinations::Destination> + '_ {
    map.places.iter().flat_map(|p| {
        p.venues.iter().map(move |v| solvane_areas::destinations::Destination {
            id: format!("{}_{}", p.id, v.id),
            name: format!("{}, {}", p.district_name(), v.name),
            group: "towns".into(),
            spot: Spot {
                place: Some(p.id.clone()),
                spot: Some(format!("venue:{}", v.id)),
                ..Spot::default()
            },
        })
    })
}

/// `list` with a line for every hollow and delve (at its entrance) and
/// every pocket of `continent`, under [`FOUND_GROUPS`]; every built
/// dungeon's ways in and the rooms of its bosses (`bosses`, by the camps
/// of `encounters` that hold them) under "Dungeons", beside the file's
/// lines for the same dungeon; and every place of the map no line names
/// yet, under its kind's heading. Lines the file already has (by id, or a
/// room by its camp) stay as written.
pub fn with_found(
    mut list: Destinations,
    continent: &Continent,
    encounters: &EncountersFile,
    bosses: &[BossDef],
) -> Destinations {
    use solvane_areas::destinations::{Destination, Group};
    for (id, name) in FOUND_GROUPS {
        if !list.groups.iter().any(|g| g.id == id) {
            list.groups.push(Group {
                id: id.into(),
                name: name.into(),
            });
        }
    }
    for (dungeon, d) in dungeon_lines(continent, encounters, bosses) {
        let known = |l: &Destination| {
            l.id == d.id || (d.spot.camp.is_some() && l.spot.camp == d.spot.camp)
        };
        if list.destinations.iter().any(known) {
            continue;
        }
        // Beside the dungeon's own lines (the file's or found), else last.
        let of = |l: &Destination| {
            l.group == "dungeons" && dungeon_of(&l.spot, continent, encounters) == Some(dungeon)
        };
        match list.destinations.iter().rposition(of) {
            Some(i) => list.destinations.insert(i + 1, d),
            None => list.destinations.push(d),
        }
    }
    let mut found: Vec<_> = venue_stops(&continent.map).collect();
    found.extend(crate::sylvaris::well_stops(continent));
    found.extend(crate::towns::palace::well_stops(continent));
    for w in &continent.dungeons {
        let kind = match (w.hollow(), w.delve()) {
            (Some(h), _) => format!("hollow {}", h.level),
            (_, Some(d)) => format!("delve {}-{}", d.levels[0], d.levels[1]),
            _ => continue,
        };
        found.push(Destination {
            id: w.id().to_string(),
            name: format!("{} ({kind})", w.file().name),
            group: "delves".into(),
            spot: Spot {
                entrance: Some(w.id().to_string()),
                ..Spot::default()
            },
        });
    }
    for p in continent.pockets.iter().flat_map(|plan| &plan.pockets) {
        found.push(Destination {
            id: format!("pocket_{}", p.spec.id),
            name: p.spec.name.clone(),
            group: "pockets".into(),
            spot: Spot {
                pocket: Some(p.spec.id.clone()),
                ..Spot::default()
            },
        });
    }
    for d in found {
        if !list.destinations.iter().any(|l| l.id == d.id) {
            list.destinations.push(d);
        }
    }
    let places = place_lines(&continent.map, &list);
    list.destinations.extend(places);
    list
}

/// Every built dungeon's ways in, then the rooms where its bosses stand,
/// each with the id of the dungeon (warren or `encounters.json` map) it
/// belongs to.
fn dungeon_lines<'a>(
    continent: &'a Continent,
    encounters: &'a EncountersFile,
    bosses: &[BossDef],
) -> Vec<(&'a str, solvane_areas::destinations::Destination)> {
    use solvane_areas::destinations::Destination;
    let mut out = Vec::new();
    for w in continent.dungeons.iter().filter(|w| !w.file().entrances.is_empty() || !w.town_entries().is_empty()) {
        for m in w.discovery_pins() {
            out.push((w.id(), Destination {
                id: m.id.to_string(),
                name: m.name.to_string(),
                group: "dungeons".into(),
                spot: Spot { entrance: Some(m.id.to_string()), ..Spot::default() },
            }));
        }
    }
    for (map, m) in &encounters.maps {
        let name = short_name(dungeon_name(continent, map), " of ");
        for c in &m.camps {
            // A world boss camped in the dungeon's yard counts too.
            let Some(boss) =
                (c.mobs.iter()).find_map(|mob| bosses.iter().find(|b| b.id == mob.creature))
            else {
                continue;
            };
            out.push((map.as_str(), Destination {
                id: c.id.clone(),
                name: format!("{name}: {}", short_name(&boss.name, ", ")),
                group: "dungeons".into(),
                spot: Spot {
                    camp: Some(c.id.clone()),
                    back_m: Some(BEFORE_BOSS_M),
                    ..Spot::default()
                },
            }));
        }
    }
    out
}

/// How far before a boss's camp a found line stands (metres): inside its
/// room, out of reach of its first swing.
const BEFORE_BOSS_M: f32 = 6.0;

/// A name short enough for a button: "Blighted Abbey of Saint Veyn" ->
/// "Saint Veyn" (`cut` " of ": what follows), "Solenne the Unsetting" ->
/// "Solenne" (`cut` ", ": what comes before it, " the " or " of the ").
fn short_name<'a>(name: &'a str, cut: &str) -> &'a str {
    let name = name.strip_prefix("The ").unwrap_or(name);
    if cut == " of " {
        return name.split_once(" of ").map_or(name, |(_, b)| b.strip_prefix("the ").unwrap_or(b));
    }
    [cut, " the ", " of the "]
        .iter()
        .filter_map(|c| name.find(c))
        .min()
        .map_or(name, |i| &name[..i])
}

/// A dungeon's name as the list shows it: the warren's, else the map
/// place's of the same id, else the id.
fn dungeon_name<'a>(continent: &'a Continent, id: &'a str) -> &'a str {
    if let Some(w) = continent.dungeons.iter().find(|w| w.id() == id) {
        return &w.file().name;
    }
    (continent.map.places.iter())
        .find(|p| p.id == id)
        .map_or(id, |p| p.name.as_str())
}

/// The dungeon (warren or `encounters.json` map id) a spot leads into.
fn dungeon_of<'a>(spot: &Spot, continent: &'a Continent, encounters: &'a EncountersFile) -> Option<&'a str> {
    if let Some(camp) = &spot.camp {
        return (encounters.maps.iter())
            .find(|(_, m)| m.camps.iter().any(|c| &c.id == camp))
            .map(|(id, _)| id.as_str());
    }
    if let Some(id) = &spot.entrance {
        return (continent.dungeons.iter())
            .find(|w| w.id() == id || w.discovery_pins().any(|m| m.id == id))
            .map(|w| w.id())
            .or_else(|| (encounters.maps.keys()).find(|k| *k == id).map(String::as_str));
    }
    let id = spot.place.as_ref()?;
    (encounters.maps.keys()).find(|k| *k == id).map(String::as_str)
}

/// A line for every place of `map` that no line of `list` names (by its
/// id or its `place`): settlements under "Towns", spires and circles
/// under "Spires and circles", the rest under "Land and landmarks".
/// Dungeons are left to [`dungeon_lines`] and the file.
fn place_lines(
    map: &solvane_areas::world::WorldMap,
    list: &Destinations,
) -> Vec<solvane_areas::destinations::Destination> {
    use solvane_areas::destinations::Destination;
    let named = |id: &str| {
        (list.destinations.iter()).any(|l| l.id == id || l.spot.place.as_deref() == Some(id))
    };
    let mut out = Vec::new();
    for p in &map.places {
        let group = match p.kind.as_str() {
            "dungeon" => continue,
            "settlement" => "towns",
            "way_spire" | "star_circle" => "travel",
            _ => "land",
        };
        if named(&p.id) || !list.groups.iter().any(|g| g.id == group) {
            continue;
        }
        out.push(Destination {
            id: p.id.clone(),
            name: p.name.clone(),
            group: group.into(),
            spot: Spot { place: Some(p.id.clone()), ..Spot::default() },
        });
    }
    out
}

impl Gate {
    pub fn new(list: Destinations, land: Arc<Land>) -> Gate {
        let ready = vec![Ready::Waiting; list.destinations.len()];
        Gate {
            list,
            land,
            ready,
            started: false,
            results: None,
            herds: VecDeque::new(),
            group: 0,
            page: 0,
        }
    }

    pub fn land(&self) -> &Land {
        &self.land
    }

    pub fn destinations(&self) -> &Destinations {
        &self.list
    }

    /// How far each destination is, in the file's order.
    pub fn ready(&self) -> &[Ready] {
        &self.ready
    }

    /// Destinations still being worked out.
    pub fn waiting(&self) -> usize {
        (self.ready.iter())
            .filter(|r| **r == Ready::Waiting)
            .count()
    }

    /// Starts working the destinations out, on a thread of its own.
    fn start(&mut self) -> Result<(), String> {
        self.started = true;
        let (tx, rx) = channel();
        self.results = Some(rx);
        let (land, spots) = (self.land.clone(), self.list.destinations.clone());
        engine::parallel::spawn_background("gate destinations", move || {
            for (i, d) in spots.iter().enumerate() {
                if tx.send((i, land.stand(&d.spot))).is_err() {
                    return;
                }
            }
        })
        .map_err(|e| format!("cannot start the gate's thread: {e}"))?;
        Ok(())
    }

    fn settle(&mut self, host: &mut Host, i: usize, end: Result<DoorEnd, String>) {
        let d = &self.list.destinations[i];
        self.ready[i] = match end {
            Ok(end) => {
                host.add_travel_node(TravelNode {
                    id: gate_node_id(&d.id),
                    name: d.name.clone(),
                    network: TravelNetwork::Destinations,
                    at: [end.at[0], end.at[2]],
                    door: end.at,
                    door_yaw: end.yaw_deg,
                    broken: false,
                });
                Ready::Yes
            }
            Err(why) => {
                crate::glog!("solvane: gate destination {} is not ready: {why}", d.id);
                Ready::No(why)
            }
        };
    }

    /// Every frame: starts the work when a game master is in the world,
    /// takes what the thread worked out and finds one herd.
    pub fn poll(&mut self, host: &mut Host, wildlife: &Wildlife) -> Result<(), String> {
        if !self.started {
            if !host.players().any(|(_, p)| p.kit.gm) {
                return Ok(());
            }
            self.start()?;
        }
        let got: Vec<_> = (self.results.iter()).flat_map(|rx| rx.try_iter()).collect();
        for (i, stand) in got {
            match stand {
                Ok(Stand::At(end)) => self.settle(host, i, Ok(end)),
                Ok(Stand::Herd(h)) => self.herds.push_back((i, h)),
                Err(why) => self.settle(host, i, Err(why)),
            }
        }
        if let Some((i, herd)) = self.herds.pop_front() {
            let end = self.land.herd_end(&herd, wildlife);
            self.settle(host, i, end);
        }
        Ok(())
    }

    /// The list: headings on the left, the heading's destinations on the
    /// right. `reachable` holds the travel node ids the host would open a
    /// doorway to now (all that are ready but the one stood on).
    pub fn menu(
        &mut self,
        frame: &Frame,
        skin: &UiSkin,
        now: f32,
        title: &str,
        reachable: &[String],
    ) -> Option<GatePick> {
        use engine::egui::{pos2, vec2, Align2, Rect};
        let ui = frame.ui.skin(skin, now).design_height(900.0);
        let s = ui.size();
        let groups: Vec<usize> = (0..self.list.groups.len())
            .filter(|g| {
                self.list
                    .of_group(&self.list.groups[*g].id)
                    .next()
                    .is_some()
            })
            .collect();
        if !groups.contains(&self.group) {
            self.group = groups.first().copied().unwrap_or(0);
            self.page = 0;
        }
        let rows = (groups.len().max(PAGE / 2)) as f32;
        let panel = crate::top_bar::page(s, vec2(1010.0, 190.0 + rows * 54.0));
        let esc = ui
            .window(engine::ui_skin::Window::titled("gate_menu", panel, title).no_close_button())
            .closed;
        let top = panel.min.y + 84.0;
        let mut pick = None;
        for (k, g) in groups.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(panel.min.x + 34.0, top + k as f32 * 54.0),
                vec2(250.0, 44.0),
            );
            let kind = if *g == self.group {
                ButtonKind::Primary
            } else {
                ButtonKind::Normal
            };
            let name = &self.list.groups[*g].name;
            if ui.button(("gate_group", k), r, name, kind, true).clicked {
                self.group = *g;
                self.page = 0;
            }
        }
        let group = self.list.groups.get(self.group).map(|g| g.id.clone());
        let lines: Vec<usize> = (self.list.destinations.iter().enumerate())
            .filter(|(_, d)| Some(&d.group) == group.as_ref())
            .map(|(i, _)| i)
            .collect();
        let pages = lines.len().div_ceil(PAGE).max(1);
        self.page = self.page.min(pages - 1);
        let mut not_ready = vec![];
        for (k, i) in lines.iter().skip(self.page * PAGE).take(PAGE).enumerate() {
            let d = &self.list.destinations[*i];
            let (col, row) = ((k % 2) as f32, (k / 2) as f32);
            let r = Rect::from_min_size(
                pos2(panel.min.x + 310.0 + col * 338.0, top + row * 54.0),
                vec2(326.0, 44.0),
            );
            let here = self.ready[*i] == Ready::Yes && !reachable.contains(&gate_node_id(&d.id));
            let label = match (&self.ready[*i], here) {
                (Ready::Waiting, _) => format!("{} ...", d.name),
                (Ready::No(why), _) => {
                    not_ready.push(format!("{}: {why}", d.name));
                    format!("{} (not ready)", d.name)
                }
                (Ready::Yes, true) => format!("{} (here)", d.name),
                (Ready::Yes, false) => d.name.clone(),
            };
            let open = self.ready[*i] == Ready::Yes && !here;
            if ui
                .button(("gate_to", *i), r, &label, ButtonKind::Normal, open)
                .clicked
            {
                pick = Some(GatePick::Go(gate_node_id(&d.id)));
            }
        }
        // What is still on its way, and why a place is not ready.
        let foot = panel.max.y - 86.0;
        let waiting = self.waiting();
        let mut note = not_ready.join("   ");
        if waiting > 0 {
            note = format!("Finding {waiting} more places ...   {note}");
        }
        if !note.is_empty() {
            ui.label(
                pos2(panel.min.x + 310.0, foot - 12.0),
                Align2::LEFT_BOTTOM,
                &note,
                "body",
            );
        }
        let low = |x: f32, w: f32| Rect::from_min_size(pos2(panel.min.x + x, foot), vec2(w, 46.0));
        if pages > 1 {
            let label = format!("More ({} of {pages})", self.page + 1);
            if (ui.button(
                "gate_page",
                low(310.0, 326.0),
                &label,
                ButtonKind::Normal,
                true,
            ))
            .clicked
            {
                self.page = (self.page + 1) % pages;
            }
        }
        if (ui.button(
            "gate_cancel",
            low(648.0, 326.0),
            "Cancel",
            ButtonKind::Normal,
            true,
        ))
        .clicked
            || esc
        {
            pick = Some(GatePick::Cancel);
        }
        pick
    }
}

/// The place a stuck player is put down, found on a worker: its town may not
/// be planned yet. The host is told once it is known.
pub struct Haven(Option<Job<Result<([f32; 3], f32), String>>>);

impl Haven {
    pub fn seek(land: Arc<Land>, starts: Starts) -> EngineResult<Haven> {
        Job::start("haven", move || land.haven(&starts))
            .map(|job| Haven(Some(job)))
            .map_err(|e| EngineError::InvalidValue(format!("haven thread: {e}")))
    }

    /// Once a frame. A start that no longer resolves stops the game, as it
    /// does for a new character.
    pub fn tell(&mut self, host: &mut Host) -> EngineResult<()> {
        let Some(found) = self.0.as_ref().and_then(Job::poll) else {
            return Ok(());
        };
        self.0 = None;
        let (feet, yaw_deg) = found.and_then(|at| at).map_err(|e| {
            EngineError::InvalidValue(format!("starts.json: where a stuck player is put down: {e}"))
        })?;
        host.set_haven(feet, yaw_deg);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_areas::destinations::Starts;
    use solvane_areas::world::WorldMap;
    

    /// The land as the game builds it: its dungeons (Gnollcrag, the
    /// hollows, the delves, the Keep's crypt) and its pockets.
    fn land() -> Land {
        let area = crate::land::game_area().expect("the patch loads");
        let base = crate::land::game_continent(solvane_base::repo::data(), area, 16.0).expect("the land builds");
        let pockets = solvane_areas::pockets::PocketPlan::load(solvane_base::repo::data(), "veridia", &base)
            .expect("the pockets plan");
        let continent = Arc::new(base.with_pockets(Arc::new(pockets)));
        let towns = Arc::new(MapTowns::new(continent.clone()));
        let encounters = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
        Land::new(continent, towns, &encounters)
    }

    /// The dungeonometer's doorways: every picture under the Athenaeum leads
    /// to firm ground at its dungeon, which is open to the sky or dry floor.
    #[test]
    #[ignore = "slow: builds the continent"]
    fn every_picture_opens_on_firm_ground_at_its_dungeon() {
        let land = land();
        let hall = land.continent.cellars().expect("Veridia has the Athenaeum");
        let gallery = solvane_areas::cellars::Gallery::load(solvane_base::repo::data(), "veridia").unwrap();
        let paintings = solvane_areas::cellars::Painting::load_all(solvane_base::repo::data(), "veridia").unwrap();
        let gates = crate::host::picture_gates(hall, &gallery, &paintings, &land).unwrap();
        assert_eq!(gates.len(), gallery.pictures.len() + paintings.len());
        let below = |id: &str| gallery.pictures.iter().any(|p| p.dungeon == id);
        for g in &gates {
            let [x, y, z] = g.far.at;
            let ground = land.continent.height(x, z);
            println!("{:29} {:.1?} to {:.1?} yaw {:.0} ground {ground:.1}", g.id, g.near.at, g.far.at, g.far.yaw_deg);
            assert!(y - ground < 1.5, "{} opens {:.1} m in the air", g.id, y - ground);
            assert_eq!(hall.holds(g.near.at), below(&g.id), "{} hangs on the wrong side of the ground", g.id);
            let floor = hall.deck(g.near.at).expect("a picture has a floor before it");
            assert!((floor - g.near.at[1]).abs() < 0.01, "{} opens over its floor", g.id);
            // A wreck out in the sea is met inside its hull.
            let within = land.continent.dungeons.iter().any(|w| w.open([x, y + 1., z]) > 0.);
            if !within {
                land.dry([x, z]).unwrap_or_else(|e| panic!("{}: {e}", g.id));
            }
        }
    }

    /// Found lines are short enough for the Gate's buttons.
    #[test]
    fn found_names_are_short() {
        assert_eq!(short_name("Blighted Abbey of Saint Veyn", " of "), "Saint Veyn");
        assert_eq!(short_name("The Hollow Sun", " of "), "Hollow Sun");
        assert_eq!(short_name("Hall of the Frost-Thane", " of "), "Frost-Thane");
        assert_eq!(short_name("Solenne the Unsetting", ", "), "Solenne");
        assert_eq!(short_name("King Torvald, The Frost-Thane", ", "), "King Torvald");
        assert_eq!(short_name("Meret of the Last Watch", ", "), "Meret");
        assert_eq!(short_name("The Star-Ash Titan", ", "), "Star-Ash Titan");
    }

    /// Every place of the map that is no dungeon has a line, under its
    /// kind's heading, once (Arnd, 2026-12-19: places were missing).
    #[test]
    fn every_place_of_the_map_has_a_line() {
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let mut list = Destinations::load(solvane_base::repo::data(), "veridia").unwrap();
        for v in venue_stops(&map) {
            if !list.destinations.iter().any(|l| l.id == v.id) {
                list.destinations.push(v);
            }
        }
        let found = place_lines(&map, &list);
        assert!(found.iter().any(|d| d.id == "valenport_way_spire" && d.group == "travel"));
        list.destinations.extend(found);
        for p in map.places.iter().filter(|p| p.kind != "dungeon") {
            let named = (list.destinations.iter())
                .any(|l| l.id == p.id || l.spot.place.as_deref() == Some(p.id.as_str()));
            assert!(named, "{} has no line", p.id);
        }
        let mut ids: Vec<_> = list.destinations.iter().map(|d| &d.id).collect();
        ids.sort();
        assert!(ids.windows(2).all(|w| w[0] != w[1]), "an id twice");
    }

    /// The camps and wild kinds the destinations name exist, and every
    /// start is a town the game builds (no plan needed: fast).
    #[test]
    fn destinations_name_real_camps_and_kinds_and_starts_are_built_towns() {
        let encounters = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
        let camps: Vec<&String> = (encounters.maps.values())
            .flat_map(|m| m.camps.iter().map(|c| &c.id))
            .collect();
        let text = std::fs::read_to_string(solvane_base::repo::data().join("wildlife.json")).unwrap();
        let wild: serde_json::Value = serde_json::from_str(&text).unwrap();
        let list = Destinations::load(solvane_base::repo::data(), "veridia").unwrap();
        // The built dungeons' ways in, and the pockets, by their files.
        let ids = |file: &str, key: &str| -> Vec<String> {
            let text = std::fs::read_to_string(solvane_base::repo::data().join(file)).unwrap();
            let v: serde_json::Value = serde_json::from_str(&text).unwrap();
            (v[key].as_array().unwrap().iter())
                .map(|s| s["id"].as_str().unwrap().to_string())
                .collect()
        };
        let mut ways_in = vec![];
        for book in ["world/veridia/hollows.json", "world/veridia/delves.json"] {
            ways_in.extend(["sites", "own"].iter().flat_map(|list| ids(book, list)));
        }
        ways_in.extend(
            [
                "gnollcrag_warrens",
                "blighted_abbey_of_saint_veyn",
                "thornwall_estate",
                "vault_of_the_pale_conclave",
                "wreck_of_the_silver_sovereign",
                "the_sheared_spire",
                "redstingers_hollows",
                "caravan_pool_grotto",
                "sunken_vanes_crossing",
                "the_drowning_sink",
                "pyre_field_catacombs",
                "star_circle_barrow",
                "mirelles_flooded_dig",
                "sky_roost_of_vaelryx",
            ]
            .map(String::from),
        );
        let pockets = ids("world/veridia/pockets.json", "pockets");
        for d in &list.destinations {
            if let Some(c) = &d.spot.camp {
                assert!(camps.contains(&c), "{}: no camp {c}", d.id);
            }
            if let Some(e) = &d.spot.entrance {
                assert!(ways_in.contains(e), "{}: no dungeon {e}", d.id);
            }
            if let Some(p) = &d.spot.pocket {
                assert!(pockets.contains(p), "{}: no pocket {p}", d.id);
            }
            if let Some(k) = &d.spot.wildlife {
                assert!(wild["kinds"].get(k).is_some(), "{}: no wild kind {k}", d.id);
            }
        }
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let flat = |_: f64, _: f64| 0.0;
        let built = |id: &str| {
            (map.places.iter())
                .find(|p| p.id == id)
                .is_some_and(|p| crate::towns::town_site(&map, p, &flat).is_some())
        };
        let starts = Starts::load(solvane_base::repo::data(), "veridia").unwrap();
        for (people, spot) in &starts.peoples {
            let place = spot.place.as_deref().unwrap_or_default();
            assert!(
                built(place),
                "{people} regional destination {place} is not built"
            );
        }
        for d in list.destinations.iter().filter(|d| d.spot.spot.is_some()) {
            let place = d.spot.place.as_deref().unwrap_or_default();
            assert!(
                built(place),
                "{}: {place} is not a town the game builds",
                d.id
            );
        }
    }

    #[test]
    #[ignore = "slow: 501 ms here, over the 100 ms fast-test limit"]
    fn one_stands_before_a_thing_looking_at_it() {
        let land = land();
        // 30 m before the Redjaw cookfire from the south, looking north.
        let camp = land.camps["redjaw_cookfire"].0;
        let Stand::At(end) = land
            .stand(&Spot {
                camp: Some("redjaw_cookfire".into()),
                back_m: Some(30.0),
                ..Spot::default()
            })
            .unwrap()
        else {
            panic!("a camp is a spot at once");
        };
        assert!((end.at[0] - camp[0]).abs() < 0.01 && (end.at[2] - camp[1] - 30.0).abs() < 0.01);
        assert_eq!(end.yaw_deg, 180.0);
        assert!((end.at[1] - land.continent.height(end.at[0], end.at[2])).abs() < 0.01);
        // From the west, looking east.
        let Stand::At(east) = land
            .stand(&Spot {
                place: Some("west_way_spire".into()),
                back_m: Some(40.0),
                yaw_deg: Some(90.0),
                ..Spot::default()
            })
            .unwrap()
        else {
            panic!("a place is a spot at once");
        };
        assert!((east.at[0] - (1950.0 - 40.0)).abs() < 0.01 && (east.at[2] + 1250.0).abs() < 0.01);
        // A herd is found later, on the main thread.
        let herd = land.stand(&Spot {
            wildlife: Some("red_deer".into()),
            place: Some("oakhaven".into()),
            ..Spot::default()
        });
        assert!(matches!(herd, Ok(Stand::Herd(h)) if h.from == [-150.0, -2350.0]));
        // The sea is no place to stand, and a camp nobody made is said so.
        assert!(land.on_ground(-6000.0, 0.0, None, 0.0).is_err());
        let none = land.stand(&Spot {
            camp: Some("picnic".into()),
            ..Spot::default()
        });
        assert!(none.is_err_and(|e| e.contains("no camp `picnic`")));
        // A settlement Engine does not build as a town yet (an orc camp) has no market.
        let orc = land.stand(&Spot {
            place: Some("nomad_caravan_oasis".into()),
            spot: Some("market".into()),
            ..Spot::default()
        });
        assert!(orc.is_err_and(|e| e.contains("not a town")));
    }

    #[test]
    #[ignore = "slow: plan the Oakhaven watch approach on Veridia"]
    fn pineward_starts_on_foot_with_a_clear_route_under_the_crossing() {
        let land = land();
        let starts = Starts::load(solvane_base::repo::data(), "veridia").unwrap().regional();
        let elf = land.start(starts.of("elf").unwrap()).unwrap();
        let sylvan = land.start(starts.of("sylvan").unwrap()).unwrap();
        assert_eq!(elf.at, sylvan.at);
        let grove = land.towns.pineward().unwrap();
        for x in [-6.5, 6.5] {
            let foot = grove.at(x, -1.);
            let ground = land.continent.height(foot.x, foot.z);
            let deck = land.towns.restore_floor([foot.x, foot.y + 4., foot.z]);
            assert!((ground - deck).abs() < 0.2);
        }
        let town = land.towns.plan_of("oakhaven").unwrap();
        for centre in crate::pineward::PERCHES {
            let at = grove.at(centre.x, centre.z);
            let above = at.y + centre.y - land.continent.height(at.x, at.z);
            let point = (at.x as f64, at.z as f64);
            let wall = town.plan.wall.as_ref().unwrap();
            let dist = engine::settlement::town::dist_to_poly(&wall.ring, point.0, point.1);
            let inside = engine::settlement::geom2::point_in_poly(&wall.ring, point.0, point.1);
            assert!(above >= 3.5, "{centre:?} only {above:.1}m above soil");
            assert!(!inside && dist > 4., "{centre:?} overlaps the palisade");
            assert_eq!(land.towns.restore_floor([at.x, at.y + centre.y, at.z]), at.y + centre.y);
        }
        let p = grove.at(0., 12.05);
        let deck = land.towns.restore_floor([p.x, p.y + 4., p.z]);
        let ground = land.continent.height(p.x, p.z);
        assert!(
            deck - ground >= 2.6,
            "only {} m under crossing",
            deck - ground
        );
    }

    #[test]
    #[ignore = "slow: builds the continent and samples both approaches"]
    fn hollow_sun_shortcuts_face_their_own_gate_on_dry_ground() {
        let land = land();
        let mut gates = Vec::new();
        for m in land.continent.dungeons.iter().flat_map(|w| w.mouths()) {
            if matches!(m.id, "hollow_sun" | "sun_watch_gate") {
                let end = land.entrance(m.id, None).unwrap();
                let [x, y, z] = end.at;
                let yard = flat::ahead(end.at, end.yaw_deg, BEFORE_YARD_M);
                assert!(flat::dist(yard, m.at) < 0.01);
                assert!(land.continent.water_level(x, z).is_none_or(|level| level <= y));
                println!("{}: {:?} yaw {}", m.name, end.at, end.yaw_deg);
                gates.push(m.id);
            }
        }
        assert_eq!(gates, ["hollow_sun", "sun_watch_gate"]);
    }

    /// Every line the land adds to the file (the dungeons' ways in and
    /// boss rooms, the places no line named) stands on ground; plans no
    /// town but those places that are towns.
    #[test]
    #[ignore = "slow: builds the continent"]
    fn every_found_dungeon_room_and_place_stands_on_ground() {
        let land = land();
        let encounters = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
        let rules = solvane_rules::test_rules();
        let file = Destinations::load(solvane_base::repo::data(), "veridia").unwrap();
        let list = with_found(file.clone(), &land.continent, &encounters, &rules.bestiary.bosses);
        let rooms: Vec<_> = list.of_group("dungeons").map(|d| d.name.as_str()).collect();
        println!("Dungeons: {rooms:?}");
        for want in ["The Hollow Sun · Pickers’ Gate", "Hollow Sun: Solenne", "Gnollcrag Warrens: Fang-Caller Grizzak"] {
            assert!(rooms.contains(&want), "no {want}");
        }
        let mut bad = vec![];
        let new = (list.destinations.iter())
            .filter(|d| !file.destinations.iter().any(|f| f.id == d.id))
            .filter(|d| d.group == "dungeons" || d.group == "land" || d.group == "travel");
        for d in new {
            match land.stand(&d.spot) {
                Ok(Stand::At(end)) => println!("{} ({}): {:?} yaw {:.0}", d.id, d.name, end.at, end.yaw_deg),
                Ok(Stand::Herd(_)) => bad.push(format!("{}: a herd", d.id)),
                Err(why) => bad.push(format!("{}: {why}", d.id)),
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Every destination and every start resolves to open ground (plans
    /// every town: slow). The herds need the game running; the GM gate's
    /// list shows those that fail.
    #[test]
    #[ignore = "slow"]
    fn every_destination_and_start_is_open_ground() {
        let land = land();
        let encounters = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
        let rules = solvane_rules::test_rules();
        let list = with_found(
            Destinations::load(solvane_base::repo::data(), "veridia").unwrap(),
            &land.continent,
            &encounters,
            &rules.bestiary.bosses,
        );
        assert!(list.of_group("dungeons").any(|d| d.id == "sun_black_sun"), "the Hollow Sun's bosses");
        // (A delve that was made anew is a built dungeon and stands among those.)
        let small = land.continent.dungeons.iter().filter(|w| w.hollow().is_some() || w.delve().is_some());
        for w in small {
            assert!(list.destinations.iter().any(|d| d.id == w.id()), "{} has no line", w.id());
        }
        assert!(list.of_group("pockets").count() >= 40);
        let mut bad = vec![];
        for d in &list.destinations {
            match land.stand(&d.spot) {
                Ok(Stand::At(end)) => println!("{}: {:?} yaw {:.0}", d.id, end.at, end.yaw_deg),
                Ok(Stand::Herd(_)) => {}
                Err(why) => bad.push(format!("{}: {why}", d.id)),
            }
        }
        let starts = Starts::load(solvane_base::repo::data(), "veridia").unwrap();
        for (people, spot) in &starts.peoples {
            match land.start(spot) {
                Ok(end) => println!("{people} regional arrival at {:?} yaw {:.0}", end.at, end.yaw_deg),
                Err(why) => bad.push(format!("start of {people}: {why}")),
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    #[ignore = "slow"]
    fn a_towns_market_and_gate_spots_lie_on_its_roads() {
        let land = land();
        let town = land.towns.plan_of("oakhaven").expect("Oakhaven is built");
        let plan = &town.plan;
        let (m, yaw) = market_spot(plan).unwrap();
        let from_middle = flat::dist(m, plan.centre);
        assert!(from_middle < plan.radius, "{from_middle}");
        // Looking at the middle of the market.
        let r = (yaw as f64).to_radians();
        let ahead = [m[0] + r.sin() * from_middle, m[1] + r.cos() * from_middle];
        assert!(flat::dist(ahead, plan.centre) < 0.5);
        let (g, _) = gate_spot(plan).unwrap();
        let wall = plan.wall.as_ref().expect("Oakhaven has a palisade");
        assert!(!point_in_poly(&wall.ring, g[0], g[1]));
        assert!(dist_to_poly(&wall.ring, g[0], g[1]) >= BEFORE_GATE_M - 1.5);
    }
}
