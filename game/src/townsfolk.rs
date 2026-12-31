//! The towns' people: only those with a function stand in a town. Arnd's
//! rule (2026-12-11): no simulated daily life and no fluff people (nobody
//! who only walks about or stands for show), no ambient town bands; every
//! person a town shows has a function in play and simply stands at their
//! post with a plain idle. That holds until there is an utterly robust NPC
//! behaviour pass. One place is excepted by his word: the ghosts of the
//! Palace of the Thirteenth Hour go on with the work they died at. That is
//! data, a giver's `gesture` in `data/townsfolk.json` (`gesture.rs`,
//! `laps.rs` for the one who swims); whoever has none stands as ever.
//!
//! Today the functions the game has are the quests' named people
//! (`data/world/<world>/quests.json`: givers of quests, hails, keywords).
//! A new function (a vendor, a trainer, a banker, an innkeeper) adds its
//! people here the same way: a look in `data/townsfolk.json`, a post in
//! their town.
//!
//! Dressing a people's bases takes seconds (clips baked on, garments
//! bound), so it runs on a thread when the first town with someone of that
//! people in it is drawn. Their posts stay known to the map and host while
//! their animated models come and go independently of the town's buildings.
//!
//! No stand-ins: a missing base, garment, clip or post is an error that names it.

use solvane_base::rng::{name_hash, Rng};
use solvane_base::srgb::Srgb;
use crate::character::{self, Base};
use crate::clipbake;
use crate::cliplib;
use solvane_base::flat;
pub(crate) mod below_market;
pub mod gesture;
mod laps;
// Full animated shopkeepers. Keep a hysteresis band even under pressure.
const WAKE_M: f32 = 120.;
const SLEEP_M: f32 = 155.;
const KEEP_M: f32 = 195.;
/// Whoever stands more than this far overhead is behind their own floor.
const OVERHEAD_M: f32 = 20.;

/// How far off a resident counts for an eye: over the ground, and much
/// farther for each metre they live overhead. So Cinderwick's streets do not
/// draw the people of the palace above them.
fn resident_distance(feet: Vec3, eye: Vec3) -> f32 {
    let over = (feet.y - eye.y - OVERHEAD_M).max(0.) * 4.;
    view_distance([feet.x, feet.z], &[eye]).hypot(over)
}

#[test]
fn a_town_does_not_draw_who_lives_high_above_it() {
    let street = Vec3::new(0., 40., 0.);
    // The palace's kitchen, its lowest floor, and somebody up a tall stair.
    assert!(resident_distance(street + Vec3::Y * 72., street) > KEEP_M);
    assert!(resident_distance(street + Vec3::new(30., 18., 0.), street) < 31.);
    assert!(resident_distance(street - Vec3::Y * 72., street) < 1.);
}
/// A camp's people are dressed when somebody comes this near its middle, and
/// leave past the second distance.
const CAMP_IN_M: f32 = 600.;
const CAMP_OUT_M: f32 = 800.;
use crate::outfit::{Wardrobe, Wear};
use crate::towns::{view_distance, Planned};
use actors_core::ClipLibraryClips;
use engine::prelude::*;
use engine::settlement::building::{building_entrance, Entrance};
use engine::settlement::fixtures::fixture_blocks;
use engine::settlement::town::{BuildingForm, BuildingKind, FixtureKind, TownBuilding, TownPlan};
use engine::settlement::town_wall;
use engine::townsfolk::plan_yaw_deg;
use serde::Deserialize;
use solvane_areas::dungeon::Warren;
use solvane_areas::world::WorldMap;
use solvane_rules::quests::{Person, QuestBook};
use solvane_rules::save::{Body, Look};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

/// The work clips' pack, under `assets/`.
pub const WORK_CLIPS: &str = "rbstudio/clips.pack";

/// How a person with a function is dressed and stands.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct GiverLook {
    #[serde(default)]
    pub ghost: Option<crate::fx_bodies::GhostLook>,
    pub wear: Vec<String>,
    #[serde(default)]
    pub colours: BTreeMap<String, Srgb>,
    /// Hair colour.
    pub hair: Srgb,
    /// A stance (`data/townsfolk.json` poses) or "idle" (the body's own).
    pub pose: String,
    /// What they do there instead of standing still. Only the ghosts of the
    /// Palace of the Thirteenth Hour may (Arnd, 2026-12-29).
    #[serde(default)]
    pub gesture: Option<gesture::Gesture>,
}

/// Where a town's guards stand (`data/townsfolk.json` watch).
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WatchPost {
    /// `gates` (every gate of the town's wall, just inside, facing out) or
    /// a post as the quests' people have (`market`, `inn`, `hall`, `well`...).
    pub at: String,
    /// Guards there: 1 stands at the post, 2 stand either side of it.
    pub n: usize,
}

/// A town's watch: who keeps it and where they stand.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Watch {
    /// `bestiary.json` creature (a humanoid of the town's faction).
    pub creature: String,
    pub posts: Vec<WatchPost>,
}

/// `data/townsfolk.json`.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FolkSpec {
    #[serde(default)]
    pub note: String,
    /// Map cultures and their usual peoples for preflight and timing labels.
    /// The base used to dress a resident comes from Person::people.
    pub peoples: BTreeMap<String, String>,
    /// Dyes a garment may take where a look names none.
    pub colours: BTreeMap<String, Vec<Srgb>>,
    /// Stances: name -> the clip it plays (one still idle each).
    pub poses: BTreeMap<String, String>,
    /// Clips put together here from a standing one, for `gesture`.
    #[serde(default)]
    pub made: BTreeMap<String, clipbake::gesture::Made>,
    pub givers: BTreeMap<String, GiverLook>,
    /// Town guards per map place id: they meet players by standing with
    /// their faction and fight the foes that come into the town.
    #[serde(default)]
    pub watch: BTreeMap<String, Watch>,
}

impl FolkSpec {
    pub fn load(root: &Path) -> Result<FolkSpec, String> {
        let path = root.join("../data/townsfolk.json");
        let spec: FolkSpec = solvane_base::files::read_json(&path)?;
        spec.check()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(spec)
    }

    /// Every person's stance has a clip.
    pub fn check(&self) -> Result<(), String> {
        for (id, g) in &self.givers {
            if let Some(ghost) = &g.ghost { ghost.validate()?; }
            if g.pose != "idle" && !self.poses.contains_key(&g.pose) {
                return Err(format!("giver {id}: no pose {}", g.pose));
            }
            if g.wear.is_empty() {
                return Err(format!("giver {id}: wears nothing"));
            }
        }
        self.check_gestures()?;
        for (town, w) in &self.watch {
            for p in &w.posts {
                if !(1..=2).contains(&p.n) {
                    return Err(format!("watch {town}: {} guards at {}: 1 or 2", p.n, p.at));
                }
            }
        }
        Ok(())
    }

    /// The clip a stance plays ("idle": the body's own).
    pub fn clip_of(&self, p: &str) -> String {
        if p == "idle" {
            return "idle".into();
        }
        self.poses.get(p).cloned().unwrap_or_else(|| p.to_string())
    }

    /// Every quest person has a look, and every look a person.
    pub fn check_givers(&self, book: &QuestBook) -> Result<(), String> {
        for p in book.all_people() {
            if !self.peoples.values().any(|race| race == &p.people) {
                return Err(format!(
                    "townsfolk.json: no asset check for {} ({})",
                    p.people, p.id
                ));
            }
            if !self.givers.contains_key(&p.id) {
                return Err(format!(
                    "townsfolk.json: no look for the quest person {}",
                    p.id
                ));
            }
        }
        for id in self.givers.keys() {
            if book.person(id).is_none() {
                return Err(format!("townsfolk.json: giver {id} is not in quests.json"));
            }
        }
        Ok(())
    }
}

/// Resolve the whole group together, so two people sharing a doorway
/// cannot both claim the first safe spot. The first-hour sim uses this too.
pub fn town_posts(
    plan: &TownPlan,
    book: &QuestBook,
    town: &str,
    map: &WorldMap,
) -> Result<Vec<(Person, StandingPost)>, String> {
    PostSites::new(plan).people(book, town, map)
}

/// Keep the neutral desk on the travel pad, off the axis of the arrival
/// doorway. Plan yaw is measured from east, doorway yaw from south.
pub fn station_spot(person: &Person, map: &WorldMap) -> Option<[f64; 3]> {
    let id = person.station()?;
    let node = map.places.iter().find(|p| p.id == id)?;
    let yaw = person.gate.as_ref()?.yaw_deg;
    Some([
        f64::from(node.at[0]) + 9.,
        f64::from(node.at[1]) + 6.,
        f64::from(90. - yaw).to_radians(),
    ])
}

/// Keep the floor and position together. Upper rooms, like the original
/// shop, are fitted to cottage solids and must not be moved to street level.
pub struct StandingPost {
    pub spot: [f64; 3],
    deck: Option<RaisedPost>,
}

#[derive(Clone, Copy)]
enum RaisedPost {
    Pineward(usize),
    Underways(f32),
    /// A post in a dungeon: the height of its floor.
    Dungeon(f32),
    Platform { ground_at: [f32; 2], rise: f32 },
}

impl StandingPost {
    fn venue(map: &WorldMap, town: &str, id: &str) -> Option<Self> {
        let place = map.places.iter().find(|p| p.id == town)?;
        let venue = place.venue(id)?;
        let [x, rise, z] = place.venue_position(venue);
        Some(Self {
            spot: [x.into(), z.into(), f64::from(place.venue_yaw(venue)).to_radians()],
            deck: Some(RaisedPost::Platform { ground_at: place.at, rise }),
        })
    }

    // A recruit stands beside the mentor, on the same storey.
    fn beside(&self, taken: &[[f64; 3]]) -> Option<Self> {
        let [x, z, yaw] = self.spot;
        for side in [1.8, -1.8] {
            let (a,b) = (x - side * yaw.sin(), z + side * yaw.cos());
            if taken.iter().all(|p| (p[0] - a).hypot(p[1] - b) >= 1.5) {
                return Some(Self { spot: [a, b, yaw], deck: self.deck });
            }
        }
        None
    }

    /// Place a resident on the same floor used by the visible town.
    pub fn giver(
        &self,
        person: Person,
        plan: Option<&TownPlan>,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> EngineResult<Giver> {
        let [x, z, yaw] = self.spot;
        let y = self.height(plan, ground)?;
        Ok(Giver {
            id: person.id,
            name: person.name,
            entity: None,
            town: person.town,
            feet: Vec3::new(x as f32, y, z as f32),
            seen: Vec3::new(x as f32, y, z as f32),
            yaw_deg: plan_yaw_deg(yaw),
            in_dungeon: matches!(self.deck, Some(RaisedPost::Dungeon(_))),
        })
    }

    /// The floor under the post. A camp has no `plan`: its people stand on the land.
    pub(crate) fn height(&self, plan: Option<&TownPlan>, ground: &dyn Fn(f32, f32) -> f32) -> EngineResult<f32> {
        match self.deck {
            Some(RaisedPost::Underways(y) | RaisedPost::Dungeon(y)) => Ok(y),
            Some(RaisedPost::Pineward(n)) => {
                plan.and_then(|plan| crate::pineward::keeper_height(plan, n, ground)).ok_or_else(|| {
                    EngineError::InvalidValue(format!("Pineward post {n} has no floor"))
                })
            }
            Some(RaisedPost::Platform { ground_at: [x, z], rise }) => Ok(ground(x, z) + rise),
            None => {
                let [x, z, _] = self.spot;
                let y = solvane_areas::dungeon::as_drawn(x as f32, z as f32, ground);
                let quay = plan.and_then(|p| p.harbour.as_ref()).and_then(|h| h.floor(x, z));
                Ok(quay.map_or(y, |h| y.max(h as f32)))
            }
        }
    }
}

/// A street post uses the ground height. Keep both feet off raised
/// platforms, including the full ramp a walker uses over the visible steps.
/// Mutate only via Footprint::new.
struct Footprint<'a> {
    building: &'a TownBuilding,
    entrance: Entrance,
    u: [f64; 2],
}

impl<'a> Footprint<'a> {
    fn new(b: &'a TownBuilding) -> Self {
        Self {
            building: b,
            entrance: if b.form == BuildingForm::Framed {
                building_entrance(b)
            } else {
                Entrance::default()
            },
            u: [b.angle.cos(), b.angle.sin()],
        }
    }

    fn blocks(&self, x: f64, z: f64) -> bool {
        let b = self.building;
        let (dx, dz) = (x - b.cx, z - b.cz);
        let u = dx * self.u[0] + dz * self.u[1];
        let v = b.crescent().inverse(u, dx * b.vx + dz * b.vz);
        let overlaps =
            |u0, u1, v0, v1| u >= u0 - 0.8 && u <= u1 + 0.8 && v >= v0 - 0.8 && v <= v1 + 0.8;
        let e = &self.entrance;
        overlaps(-b.hu, b.hu, -b.hv, b.hv)
            || e.floors
                .iter()
                .chain(&e.posts)
                .any(|f| overlaps(f.u0, f.u1, f.v0, f.v1))
            || e.ramp.is_some_and(|r| {
                let [u0, u1, v0, v1] = r.bounds();
                overlaps(u0, u1, v0, v1)
            })
    }
}

/// Read the finished plan once per group of posts. Mutate only via PostSites::new.
struct PostSites<'a> {
    plan: &'a TownPlan,
    buildings: Vec<Footprint<'a>>,
}

impl<'a> PostSites<'a> {
    fn new(plan: &'a TownPlan) -> Self {
        Self {
            plan,
            buildings: plan.buildings.iter().map(Footprint::new).collect(),
        }
    }

    fn free(&self, x: f64, z: f64) -> bool {
        self.plan.fixtures.iter().all(|f| {
            (f.x - x).powi(2) + (f.z - z).powi(2) >= 1.8 * 1.8 && !fixture_blocks(f, x, z, 0.45)
        }) && !self.buildings.iter().any(|b| b.blocks(x, z))
            && !self
                .plan
                .wall
                .as_ref()
                .is_some_and(|w| town_wall::wall_blocks(w, x, z, 0.8))
    }

    fn people(&self, book: &QuestBook, town: &str, map: &WorldMap) -> Result<Vec<(Person, StandingPost)>, String> {
        let mut posts = Vec::new();
        let mut venues = std::collections::BTreeSet::new();
        let mut taken = Vec::new();
        for p in book.people_of(town) {
            let at = if p.post == "diving_society" {
                let [x,z] = crate::shallows::SHED;
                Some(StandingPost { spot: [(x+2.6).into(), (z-1.6).into(), 0.], deck:None })
            } else if let Some(id) = p.underways() {
                below_market::post(id)
            } else if p.station().is_some() {
                // Never let the search for spare street room move a keeper
                // across the pad or back to a potentially hostile street.
                station_spot(p, map)
                    .filter(|&[x, z, _]| self.free(x, z))
                    .map(|spot| StandingPost { spot, deck: None })
            } else if p.post == "archive" && town == solvane_areas::embassies::HUB {
                if !venues.insert("archive") {
                    return Err(format!("quests.json: two keepers at {town}/archive"));
                }
                crate::towns::archive_seat(map).map(|seat| {
                    let [x, rise, z] = seat.position.to_array();
                    StandingPost {
                        spot: [x.into(), z.into(), f64::from(90. - seat.yaw_degrees).to_radians()],
                        deck: Some(RaisedPost::Platform { ground_at: [x, z], rise }),
                    }
                })
            } else if let Some(id) = p.venue() {
                if !venues.insert(id) {
                    return Err(format!("quests.json: two keepers at {town}/{id}"));
                }
                StandingPost::venue(map, town, id)
            } else {
                self.resolve_post(&p.post, &taken)
            }.ok_or_else(|| {
                format!("quests.json: {} has no clear {} in {town}", p.id, p.post)
            })?;
            if at.deck.is_none() {
                taken.push(at.spot);
            }
            posts.push((p.clone(), at));
        }
        Ok(posts)
    }

    fn resolve_post(&self, post: &str, taken: &[[f64; 3]]) -> Option<StandingPost> {
        let (kind, nth) = solvane_rules::quests::post_kind(post)?;
        if kind == "pineward" {
            return Some(StandingPost {
                spot: crate::pineward::keeper_post(self.plan, nth)?,
                deck: Some(RaisedPost::Pineward(nth)),
            });
        }
        self.street_post(post_spot_raw(self.plan, kind, nth)?, taken)
    }

    fn street_post(&self, [x, z, yaw]: [f64; 3], taken: &[[f64; 3]]) -> Option<StandingPost> {
        let (fx, fz) = (yaw.cos() * TALK_FRONT_M, yaw.sin() * TALK_FRONT_M);
        let [x, z] = clear_spot([x, z], |x, z| {
            self.free(x, z)
                && self.free(x + fx, z + fz)
                && taken.iter().all(|&[a, b, face]| {
                    (x - a).hypot(z - b) >= 1.5
                        && (x + fx - a).hypot(z + fz - b) >= 1.0
                        && (a + face.cos() * TALK_FRONT_M - x)
                            .hypot(b + face.sin() * TALK_FRONT_M - z)
                            >= 1.0
                })
        })?;
        Some(StandingPost {
            spot: [x, z, yaw],
            deck: None,
        })
    }
}

/// How far inside a gate its guards stand, past the swing of its leaves, m.
const GATE_IN_M: f64 = 6.0;

/// Where a town's guards stand: feet (x, z) and the plan yaw each faces,
/// and the middle and reach of the town they keep. An error names a post
/// the town has not got.
#[allow(clippy::type_complexity)]
pub fn watch_places(
    plan: &TownPlan,
    town: &str,
    w: &Watch,
    taken: &[[f64; 2]],
) -> Result<(Vec<([f64; 2], f64)>, [f64; 2], f64), String> {
    place_watch(&PostSites::new(plan), town, w, taken)
}

#[allow(clippy::type_complexity)]
fn place_watch(
    sites: &PostSites<'_>,
    town: &str,
    w: &Watch,
    taken: &[[f64; 2]],
) -> Result<(Vec<([f64; 2], f64)>, [f64; 2], f64), String> {
    let plan = sites.plan;
    let mut out: Vec<([f64; 2], f64)> = vec![];
    // Two either side of a spot, `half` metres off its middle, as it faces.
    let mut stand = |s: [f64; 3], n: usize, half: f64| {
        let (sx, sz) = (-s[2].sin(), s[2].cos());
        if n == 1 {
            out.push(([s[0], s[1]], s[2]));
        } else {
            for k in [-1.0, 1.0] {
                out.push(([s[0] + sx * half * k, s[1] + sz * half * k], s[2]));
            }
        }
    };
    for p in &w.posts {
        if p.at == "gates" {
            let gates = plan
                .wall
                .as_ref()
                .map(|w| w.gates.as_slice())
                .unwrap_or(&[]);
            if gates.is_empty() {
                return Err(format!("townsfolk.json watch {town}: no gates (no wall)"));
            }
            let wall = plan.wall.as_ref().expect("gates come from a wall");
            for g in gates {
                // Inside the gate, past the leaves that swing in, facing out
                // along the road, on either edge of the way: seen from the
                // gateway, not hidden behind an open leaf or a tower.
                let (dx, dz) = (g.angle.cos(), g.angle.sin());
                let (sx, sz) = (-g.angle.sin(), g.angle.cos());
                let side = (g.half - 0.8).max(1.0);
                for k in [-1.0, 1.0].into_iter().take(p.n) {
                    let k = if p.n == 1 { 0.0 } else { k };
                    // Deeper in while the wall or a tower stands there.
                    let mut back = GATE_IN_M + g.half;
                    let at = |back: f64| {
                        let (x, z) = (g.x - dx * back, g.z - dz * back);
                        [x + sx * side * k, z + sz * side * k]
                    };
                    while town_wall::wall_blocks(wall, at(back)[0], at(back)[1], 0.8) {
                        back += 1.0;
                        if back > 40.0 {
                            return Err(format!(
                                "townsfolk.json watch {town}: no room inside a gate"
                            ));
                        }
                    }
                    let a = at(back);
                    stand([a[0], a[1], g.angle], 1, 0.0);
                }
            }
        } else {
            let s = sites
                .resolve_post(&p.at, &[])
                .map(|p| p.spot)
                .ok_or_else(|| format!("townsfolk.json watch {town}: no {} there", p.at))?;
            stand(s, p.n, 1.4);
        }
    }
    // Out of a war town's duelling arena (its sand and terraces): a guard
    // in it steps out to its rim, still facing the way it did.
    let arena = plan
        .fortress
        .as_ref()
        .and_then(|f| f.arena.as_ref())
        .map(|ar| (ar, ar.floor + ar.tiers as f64 * ar.tread + 1.5));
    if let Some((ar, rim)) = arena {
        for (a, _) in &mut out {
            let (dx, dz) = (a[0] - ar.x, a[1] - ar.z);
            let d = dx.hypot(dz);
            if d < rim {
                let (ux, uz) = if d > 1e-6 {
                    (dx / d, dz / d)
                } else {
                    (1.0, 0.0)
                };
                a[0] = ar.x + ux * rim;
                a[1] = ar.z + uz * rim;
            }
        }
    }
    // Check the final positions after splitting pairs and leaving the arena.
    // Backing away blindly from a named person could put a guard in a house.
    for i in 0..out.len() {
        let (placed, rest) = out.split_at_mut(i);
        let (a, _) = &mut rest[0];
        *a = clear_spot(*a, |x, z| {
            taken.iter().all(|t| flat::dist([x, z], t) >= 3.0)
                && placed.iter().all(|(p, _)| flat::dist([x, z], p) > 1.5)
                && !arena.is_some_and(|(ar, rim)| flat::dist([x, z], [ar.x, ar.z]) < rim)
                && sites.free(x, z)
        })
        .ok_or_else(|| format!("townsfolk.json watch {town}: no room for guard {i}"))?;
    }
    // The town reaches to its wall (which stands out from the houses), and
    // past its farthest guard.
    let c = plan.centre;
    let far = (out.iter())
        .map(|(a, _)| flat::dist(a, c))
        .chain(
            plan.wall
                .iter()
                .flat_map(|w| w.gates.iter())
                .map(|g| flat::dist([g.x, g.z], c)),
        )
        .fold(plan.radius, f64::max);
    Ok((out, c, far + 12.0))
}

/// Where someone talking to a person at `spot` stands: this far in front.
pub const TALK_FRONT_M: f64 = 2.2;

/// Prefer the assigned point, then search outwards. A blocked post is an
/// error if no nearby candidate works, never a fallback into the obstacle.
fn clear_spot([x, z]: [f64; 2], ok: impl Fn(f64, f64) -> bool) -> Option<[f64; 2]> {
    if ok(x, z) {
        return Some([x, z]);
    }
    for ring in 1..=12 {
        let r = ring as f64;
        let n = 12.max(6 * ring);
        for k in 0..n {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            let (x, z) = (x + r * a.cos(), z + r * a.sin());
            if ok(x, z) {
                return Some([x, z]);
            }
        }
    }
    None
}

fn post_spot_raw(plan: &TownPlan, kind: &str, nth: usize) -> Option<[f64; 3]> {
    let c = plan.centre;
    let near_centre = |x: f64, z: f64| flat::dist([x, z], c);
    // The Nth of a kind, by distance from the centre. A town planned on
    // real ground can hold fewer of a kind than on the flat (Grom-Vash on
    // its mesa has one workshop): the Nth then wraps round, and the second
    // person at the same place stands at its other side. Only a town with
    // none of the kind has no post.
    let pick = |count: usize| (count > 0).then(|| ((nth - 1) % count, (nth - 1) / count));
    let building = |kind: BuildingKind| {
        let mut all: Vec<_> = plan.buildings.iter().filter(|b| b.kind == kind).collect();
        all.sort_by(|a, b| near_centre(a.cx, a.cz).total_cmp(&near_centre(b.cx, b.cz)));
        let (i, round) = pick(all.len())?;
        // Out before the door, a little to its side, facing the street; the
        // next round on the door's other side, further out.
        let [x, z, yaw] = all[i].door;
        let (side_x, side_z) = (-yaw.sin(), yaw.cos());
        let (side, out) = if round % 2 == 0 {
            (1.4, 1.2)
        } else {
            (-1.4, 1.2)
        };
        let out = out + (round / 2) as f64 * 1.6;
        Some([
            x + yaw.cos() * out + side_x * side,
            z + yaw.sin() * out + side_z * side,
            yaw,
        ])
    };
    let fixture = |kind: FixtureKind| {
        let mut all: Vec<_> = plan.fixtures.iter().filter(|f| f.kind == kind).collect();
        all.sort_by(|a, b| near_centre(a.x, a.z).total_cmp(&near_centre(b.x, b.z)));
        let (i, round) = pick(all.len())?;
        // Beside it, facing away from it (towards whoever comes to talk);
        // the next round on its other side.
        let f = all[i];
        let (dx, dz) = (f.yaw.cos(), f.yaw.sin());
        let side = if round % 2 == 0 { 1.5 } else { -1.5 } * (1.0 + (round / 2) as f64);
        Some([
            f.x - dz * side,
            f.z + dx * side,
            f.yaw + std::f64::consts::PI,
        ])
    };
    match kind {
        "inn" => building(BuildingKind::Inn),
        "hall" => building(BuildingKind::Hall),
        "temple" => building(BuildingKind::Temple),
        "smithy" => building(BuildingKind::Smithy),
        "bakery" => building(BuildingKind::Bakery),
        "workshop" => building(BuildingKind::Workshop),
        "stable" => building(BuildingKind::Stable),
        "mill" => building(BuildingKind::Mill),
        "house" => building(BuildingKind::House),
        "well" => fixture(FixtureKind::Well),
        "stall" => fixture(FixtureKind::Stall),
        "harbour" if nth == 1 => {
            // Stand beside the town end of the ramp, facing the approach.
            let [[x, z], [a, b]] = plan.harbour.as_ref()?.approach();
            let yaw = (b - z).atan2(a - x);
            Some([
                x - yaw.sin() * 3.8,
                z + yaw.cos() * 3.8,
                yaw - std::f64::consts::FRAC_PI_2,
            ])
        }
        "market" if nth == 1 => {
            // At the market's edge nearest a stall, facing the middle.
            let s = (plan.fixtures.iter())
                .filter(|f| f.kind == FixtureKind::Stall)
                .min_by(|a, b| near_centre(a.x, a.z).total_cmp(&near_centre(b.x, b.z)));
            let (x, z) = match s {
                Some(s) => {
                    let (dx, dz) = (c[0] - s.x, c[1] - s.z);
                    let l = dx.hypot(dz).max(1e-6);
                    (s.x + dx / l * 3.0, s.z + dz / l * 3.0)
                }
                None => (c[0] + 4.0, c[1]),
            };
            Some([x, z, (c[1] - z).atan2(c[0] - x)])
        }
        "gate" => {
            let g = plan.wall.as_ref()?.gates.get(nth - 1)?;
            // Inside the gate, at the road's side, facing the road.
            let (dx, dz) = (g.angle.cos(), g.angle.sin());
            let (x, z) = (g.x - dx * 5.0 - dz * 2.6, g.z - dz * 5.0 + dx * 2.6);
            Some([x, z, (dx).atan2(-dz)])
        }
        _ => None,
    }
}

#[derive(Clone, engine_shelf::Keep)]
struct BuiltGiver {
    id: String,
    model: Arc<AnimatedModel>,
    face: Vec<(String, f32)>,
    scale: f32,
}

impl BuiltGiver {
    fn spawn(&self, world: &mut World, place: Place, clip: &str) -> EngineResult<EntityId> {
        let e = world.spawn_animated_shared(self.model.clone(), place.with_scale(self.scale))?;
        for (m, weight) in &self.face {
            world.set_morph_weight(e, m, *weight)?;
        }
        // A newly visible resident already holds the pose. Blending from
        // standing would briefly stand seated readers on their chairs.
        world.set_animation_blend(e, 0.)?;
        world.play_animation(e, clip)?;
        Ok(e)
    }
}

/// What the dressing thread sends.
enum News {
    /// What the people of the town handle, before anybody comes.
    Things(BTreeMap<String, PreparedMesh>),
    Dressed(BuiltGiver),
    /// Everybody of the town is dressed, after so many seconds.
    All(f32),
}

/// A quest person standing in the world.
#[derive(Clone, Debug)]
pub struct Giver {
    pub id: String,
    pub name: String,
    /// Absent while the post is distant. Only the visual needs an entity.
    pub entity: Option<EntityId>,
    /// The post: where one goes to look for them.
    pub feet: Vec3,
    /// The feet of the body as it is drawn, for whoever moves about.
    pub seen: Vec3,
    pub yaw_deg: f32,
    pub town: String,
    /// Their post is in a dungeon, not in a town.
    pub in_dungeon: bool,
}

impl Giver {
    /// How far they are from somebody at `feet` who wants to talk (m): from the
    /// post or from the body, whichever is nearer. The floor is the post's.
    pub fn off(&self, feet: Vec3) -> f32 {
        let to = |at: Vec3| crate::host::interaction_distance(at.to_array(), feet.to_array());
        to(self.feet).min(to(self.seen.with_y(self.feet.y)))
    }

    fn leave(&mut self, world: &mut World, spirits: &mut BTreeMap<String, crate::fx_bodies::FxBody>) {
        if let Some(mut fx) = spirits.remove(&self.id) {
            fx.remove(world);
        }
        if let Some(entity) = self.entity.take() {
            world.despawn(entity);
        }
    }

    /// Below the land: on no map of the land above.
    pub fn underground(&self) -> bool {
        self.in_dungeon || self.in_underways()
    }

    /// Whether a map shows them to somebody at `feet` on their floor.
    pub fn found_by(&self, feet: Vec3) -> bool {
        !self.in_dungeon || self.feet.distance(feet) < crate::dungeon::people::SHOWN_M
    }

    fn in_underways(&self) -> bool {
        self.town == "cinderwick" && below_market::POSTS.iter().any(|(id, _, _)| *id == self.id)
    }

    /// Arrival and model streaming must agree. A surface visitor cannot
    /// see the market below, even directly over a keeper's post.
    fn viewer_distance(&self, views: &[Vec3]) -> f32 {
        if self.in_dungeon {
            views.iter().map(|eye| eye.distance(self.feet)).fold(f32::INFINITY, f32::min)
        } else if self.in_underways() {
            views.iter().filter(|eye| eye.y < 0.).map(|eye| eye.distance(self.feet))
                .fold(f32::INFINITY, f32::min)
        } else {
            views.iter().map(|eye| resident_distance(self.feet, *eye)).fold(f32::INFINITY, f32::min)
        }
    }
}

/// A town's watch to be put in the world: its guards' feet (x, z) and the
/// plan yaw each faces, and the town it keeps.
#[derive(Clone, Debug)]
pub struct NewWatch {
    pub town: String,
    pub creature: String,
    pub posts: Vec<([f64; 2], f64)>,
    pub centre: [f64; 2],
    pub radius: f64,
}

/// A town whose people are to be dressed when their turn comes.
struct ToDress {
    // Mutate only via Folk::order. The order of the cached rig itself stays stable.
    proximity: BTreeMap<String, f32>,
    place: String,
    people: String,
    givers: Vec<Person>,
    recruits: BTreeMap<String, Look>,
    /// Asked for while the game loaded: kept for the next start.
    for_start: bool,
}

/// A town whose people a thread is dressing.
struct Dressing {
    people: String,
    news: Receiver<Result<News, String>>,
}

/// A drawn town waiting for its people to be dressed.
struct Waiting {
    posts: Vec<(Person, StandingPost)>,
    place: String,
    planned: Option<Arc<Planned>>,
}

/// Opens a clip pack as an Actors clip library.
fn library(path: &Path) -> Result<ClipLibraryClips, String> {
    if !path.is_file() {
        return Err(format!(
            "missing asset: {} (a clip library; see systems/ASSETS.md)",
            path.display()
        ));
    }
    let src = cliplib::open(path)?;
    ClipLibraryClips::load(src, cliplib::INDEX).map_err(|e| format!("{}: {e}", path.display()))
}

/// Bakes the pose clips onto a body: work clips from the RBStudio pack, the rest from Mixamo's.
pub(crate) fn bake_poses(
    model: &mut AnimatedModel,
    assets: &Path,
    clips: &BTreeSet<String>,
) -> Result<(), String> {
    let mut work = library(&assets.join(WORK_CLIPS))?;
    let mut mixamo = library(&assets.join(cliplib::PACK))?;
    let (mut a, mut b): (Vec<&str>, Vec<&str>) = (vec![], vec![]);
    for c in clips {
        if work.defs.iter().any(|d| &d.name == c) {
            a.push(c);
        } else if mixamo.defs.iter().any(|d| &d.name == c) {
            b.push(c);
        } else {
            return Err(format!(
                "townsfolk.json: no clip {c} in either clip library"
            ));
        }
    }
    clipbake::add_library_clips(model, &mut work, &a, 30.0)?;
    clipbake::add_library_clips(model, &mut mixamo, &b, 30.0)?;
    Ok(())
}

fn wear_of(
    spec: &FolkSpec,
    ids: &[String],
    pick: &mut Rng,
    own: &BTreeMap<String, Srgb>,
) -> Vec<Wear> {
    ids.iter()
        .map(|id| {
            Wear::plain(
                id.clone(),
                own.get(id)
                    .cloned()
                    .or_else(|| spec.colours.get(id).and_then(|c| pick.pick(c)).cloned()),
            )
        })
        .collect()
}

fn beard_chance(people: &str, body: Body) -> f32 {
    match (people, body) {
        ("dwarf", Body::M) => 0.90,
        ("dwarf", Body::F) => 0.35,
        ("giantkin", Body::M) => 0.75,
        ("human" | "halfling" | "sylvan" | "orc", Body::M) => 0.50,
        ("umbral" | "goblin", Body::M) => 0.25,
        _ => 0.0,
    }
}

/// A look's hair and colours, rolled from `seed`.
pub fn rolled_look(base: &Base, body: Body, seed: u64, hair: Option<Srgb>) -> Look {
    let mut d = Rng::raw(seed);
    let pieces = |kind: &str| -> Vec<String> { base.pieces(kind).map(|p| p.id.clone()).collect() };
    let hairs = pieces("hair");
    let beards = pieces("beard");
    // Elves grow no beards. An elf man still draws, so his colours stay as they were.
    let draws = !beards.is_empty() || (base.look.people == "elf" && body == Body::M);
    let hair_colours = base.palette("hair");
    let skin = base.palette("skin");
    let mut look = Look {
        body,
        height_m: base.height_m(),
        face_seed: seed,
        persona: Default::default(),
        face: Default::default(),
        skin_tone: d.normal().clamp(-2.0, 2.0) * 0.15,
        hair: d.pick(&hairs).cloned().unwrap_or_default(),
        beard: if draws && d.f32() < beard_chance(&base.look.people, body) {
            d.pick(&beards).cloned().unwrap_or_default()
        } else {
            String::new()
        },
        hair_colour: hair
            .or_else(|| d.pick(&hair_colours).copied())
            .or(Some(Srgb([0x3b, 0x26, 0x18]))),
        skin_colour: d.pick(&skin).copied(),
        brows: String::new(),
        complexion: String::new(),
        eye_colour: None,
    };
    character::roll_face(base, &mut look, true, &mut Rng::raw(seed ^ 0xface));
    look
}

/// Only residents of the same people and body can share a rig, its
/// baked poses and a wardrobe. A town can have several such groups.
fn by_base(givers: &[Person]) -> BTreeMap<(&str, Body), Vec<&Person>> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for p in givers {
        // QuestBook already validates the two body ids.
        let body = if p.body == Body::F.id() {
            Body::F
        } else {
            Body::M
        };
        groups.entry((p.people.as_str(), body)).or_default().push(p);
    }
    groups
}

/// Dresses the people of a town on its background thread and gives
/// each to `send` (until it says that nobody listens). Those of one base are
/// a piece on the disk ([`crate::shelf`]): they share skins and clothes.
fn dress_all(
    root: &Path,
    spec: &FolkSpec,
    town: &ToDress,
    send: &mut dyn FnMut(BuiltGiver) -> bool,
) -> Result<(), String> {
    let ToDress { place, givers, recruits, for_start, .. } = town;
    // On a cold arrival start the nearest rig first. Leave the order of
    // residents sharing a wardrobe alone so the shelf key stays stable.
    let mut groups: Vec<_> = by_base(givers).into_iter().collect();
    groups.sort_by_cached_key(|(_, people)| people.iter()
        .filter_map(|p| town.proximity.get(&p.id))
        .map(|&d| (d * 100.) as u32).min().unwrap_or(u32::MAX));
    for ((race, body), mine) in groups {
        // (A recruit as they look by now. All else comes from the game's files.)
        let who: Vec<_> = mine.iter().map(|p| (&p.id, recruits.get(&p.id))).collect();
        let print = engine_shelf::Print::default().and(format!("{who:?}").as_bytes());
        let mut sent = 0;
        let mut listened = true;
        let all = crate::shelf::fetch_for(*for_start, &format!("folk {place} {race}-{}", body.id()), print, || {
            let mut tailor = Tailor::new(root, spec, race, body, &mine)?;
            let mut dressed = vec![];
            let mut looks: Vec<_> = mine.iter().map(|p| (p, tailor.look_of(p, recruits.get(&p.id)))).collect();
            looks.sort_by_key(|(_, look)| crate::physique::by_build(look));
            for (p, look) in &looks {
                let one = tailor.dress(p, look)?;
                // (Whoever is ready may go: the others take a while.)
                listened = listened && send(one.clone());
                sent += 1;
                dressed.push(one);
            }
            Ok::<_, String>(dressed)
        })?;
        for one in all.into_iter().skip(sent) {
            listened = listened && send(one);
        }
        if !listened {
            return Ok(());
        }
    }
    Ok(())
}

/// Dresses people of one base. (About half a gigabyte while it is there.)
struct Tailor<'a> {
    spec: &'a FolkSpec,
    base: Base,
    body: Body,
    wardrobe: Wardrobe,
    /// The clips baked for all of them.
    poses: BTreeSet<String>,
}

impl<'a> Tailor<'a> {
    fn new(root: &Path, spec: &'a FolkSpec, race: &str, body: Body, whom: &[&Person]) -> Result<Self, String> {
        let wanted: BTreeSet<String> = (whom.iter())
            .flat_map(|p| spec.givers[&p.id].clips(spec))
            .collect();
        let base = Base::find(root, race, body).map_err(|e| e.to_string())?;
        let mut model = base.crowd_model().map_err(|e| e.to_string())?;
        let own = model.clips.len();
        gesture::bake(&mut model, &crate::bodies::assets(root), spec, &wanted)?;
        let poses = model.clips[own..].iter().map(|c| c.name.clone()).collect();
        let wardrobe = Wardrobe::crowd(&base.garments(), Arc::new(model));
        Ok(Self { spec, base, body, wardrobe, poses })
    }

    /// How somebody looks: a recruit as they were made, anybody else rolled.
    fn look_of(&self, p: &Person, recruit: Option<&Look>) -> Look {
        if let Some(look) = recruit {
            return look.clone();
        }
        let g = &self.spec.givers[&p.id];
        let seed = name_hash(0, &p.id);
        let mut look = rolled_look(&self.base, self.body, seed, Some(g.hair));
        character::roll_build(&self.base, &mut look, &g.wear, &mut Rng::raw(seed ^ 0xb111d));
        if g.sits(self.spec) {
            // (Their chair is made for the base.)
            look.height_m = self.base.height_m();
        }
        look
    }

    /// Quick for the next of the same build.
    fn dress(&mut self, p: &Person, look: &Look) -> Result<BuiltGiver, String> {
        let g = &self.spec.givers[&p.id];
        let seed = name_hash(0, &p.id);
        let wear = wear_of(self.spec, &g.wear, &mut Rng::raw(seed), &g.colours);
        let own: BTreeSet<String> = g.clips(self.spec).collect();
        self.wardrobe.build_as(look).map_err(|e| e.to_string())?;
        let mut m = self.wardrobe.dress(&wear).map_err(|e| e.to_string())?;
        // (The others' poses are not theirs.)
        m.clips.retain(|c| own.contains(&c.name) || !self.poses.contains(&c.name));
        character::dress(&mut m, &self.base, look).map_err(|e| e.to_string())?;
        Ok(BuiltGiver {
            id: p.id.clone(),
            model: Arc::new(m),
            face: character::face_weights(&self.base, look),
            scale: self.base.scale(look),
        })
    }
}

/// Files the town's people need that are not there: the work clips' pack
/// and every garment a person wears, on each people's bases (both bodies).
/// The game does not start without them.
pub fn missing_files(root: &Path, spec: &FolkSpec) -> Vec<PathBuf> {
    use crate::outfit::tailored;
    let mut out = vec![];
    let pack = crate::bodies::assets(root).join(WORK_CLIPS);
    if !pack.is_file() {
        out.push(pack);
    }
    let mh = crate::bodies::metahumans(root);
    let wear: BTreeSet<&String> = spec.givers.values().flat_map(|g| g.wear.iter()).collect();
    // Tailored garments lie once for every body, the others with each.
    let (tailored, own): (Vec<&String>, Vec<&String>) =
        (wear.into_iter()).partition(|g| g.starts_with(tailored::PREFIX));
    let mut need: Vec<PathBuf> = (tailored.into_iter())
        .flat_map(|g| tailored::files(&mh, g))
        .collect();
    let things: BTreeSet<&str> = spec.givers.values().flat_map(GiverLook::things).collect();
    need.extend(things.into_iter().map(gesture::model_file));
    let peoples: BTreeSet<&String> = spec.peoples.values().collect();
    for p in peoples {
        for b in ["f", "m"] {
            let dir = mh.join("peoples").join(format!("{p}-{b}")).join("garments");
            for g in &own {
                need.extend(["glb", "json"].map(|ext| dir.join(format!("{g}.{ext}"))));
            }
        }
    }
    out.extend(need.into_iter().filter(|f| !f.is_file()));
    out
}

struct TownRecruit {
    person: Person,
    look: Look,
    mentor: String,
}

/// The towns' people with a function, in the world.
pub struct Folk {
    root: PathBuf,
    spec: Arc<FolkSpec>,
    book: Arc<QuestBook>,
    /// Local recruits use the same physical post solver and background dressing
    /// as quest people. Their posts stay reserved while travelling or recovering.
    recruits: BTreeMap<String, TownRecruit>,
    absent: BTreeSet<String>,
    /// Dressed models of the people with a function, per town drawn: those
    /// dressed so far while the town is in `building`.
    giver_models: BTreeMap<String, Vec<BuiltGiver>>,
    /// What they handle, per town drawn.
    things: BTreeMap<String, BTreeMap<String, PreparedMesh>>,
    workers: gesture::Workers,
    // Mutate only via FxBody::show_ghost and FxBody::remove with the resident.
    spirits: BTreeMap<String, crate::fx_bodies::FxBody>,
    /// Towns whose people are being dressed (on a thread).
    // Mutate only via Folk::town_drawn, Folk::tick and Folk::town_gone.
    building: BTreeMap<String, Dressing>,
    /// Towns whose turn comes when that is done: one is dressed at a time,
    /// the first to be drawn (the nearest) first.
    to_dress: VecDeque<ToDress>,
    waiting: Vec<Waiting>,
    givers: Vec<Giver>,
    /// Towns whose watch was handed out (once: the guards stay with the
    /// host, asleep while nobody is near), and watches not yet taken.
    watched: BTreeSet<String>,
    /// The camps whose people are in. Mutate only via Folk::camps_near.
    camped: BTreeSet<String>,
    /// What a keeper holds on to, right hand and left.
    holds: BTreeMap<String, [Vec3; 2]>,
    new_watches: Vec<NewWatch>,
    /// Seconds to dress a town, keyed by its usual people for the verify report.
    pub dressed_s: BTreeMap<String, f32>,
}

impl Folk {
    pub fn new(root: &Path, spec: FolkSpec, book: Arc<QuestBook>) -> Result<Folk, String> {
        spec.check_givers(&book)?;
        Ok(Folk {
            root: root.to_path_buf(),
            spec: Arc::new(spec),
            book,
            recruits: BTreeMap::new(),
            absent: BTreeSet::new(),
            giver_models: BTreeMap::new(),
            things: BTreeMap::new(),
            workers: gesture::Workers::default(),
            spirits: BTreeMap::new(),
            building: BTreeMap::new(),
            to_dress: VecDeque::new(),
            waiting: vec![],
            givers: vec![],
            watched: BTreeSet::new(),
            camped: BTreeSet::new(),
            holds: BTreeMap::new(),
            new_watches: vec![],
            dressed_s: BTreeMap::new(),
        })
    }

    /// Register on the loading worker before any town is streamed. The
    /// mentor supplies the hall uniform, the recruit keeps their own face.
    pub fn add_recruit(&mut self, person: Person, look: Look, mentor: &str) -> Result<(), String> {
        let mut uniform = self
            .spec
            .givers
            .get(mentor)
            .cloned()
            .ok_or_else(|| format!("No uniform for trainer {mentor}"))?;
        uniform.pose = "idle".into();
        Arc::make_mut(&mut self.spec)
            .givers
            .insert(person.id.clone(), uniform);
        self.recruits.insert(
            person.id.clone(),
            TownRecruit {
                person,
                look,
                mentor: mentor.into(),
            },
        );
        Ok(())
    }

    pub fn recruit_present(&mut self, id: &str, present: bool) {
        if present {
            self.absent.remove(id);
        } else if !self.absent.contains(id) {
            self.absent.insert(id.into());
        }
    }

    /// Reserve quest and recruit posts together, including absent recruits.
    pub fn posts(
        &self,
        plan: &TownPlan,
        place: &str,
        map: &WorldMap,
    ) -> Result<Vec<(Person, StandingPost)>, String> {
        let sites = PostSites::new(plan);
        let mut posts = sites.people(&self.book, place, map)?;
        let mut taken: Vec<_> = posts
            .iter()
            .filter(|(_, s)| s.deck.is_none())
            .map(|(_, s)| s.spot)
            .collect();
        for recruit in self.recruits.values().filter(|r| r.person.town == place) {
            let person = &recruit.person;
            // A trainer may have moved clear of a wall. Start at their actual
            // feet, not the original building marker. Outposts have no mentor.
            let mentor = posts.iter().find(|(p, _)| p.id == recruit.mentor);
            let at = match mentor {
                Some((_, post)) if post.deck.is_some() => post.beside(&taken),
                Some((_, post)) => sites.street_post(post.spot, &taken),
                None => sites.resolve_post(&person.post, &taken),
            }
            .ok_or_else(|| format!("No clear post for {} in {place}", person.id))?;
            taken.push(at.spot);
            posts.push((person.clone(), at));
        }
        Ok(posts)
    }

    pub fn spec(&self) -> &FolkSpec {
        &self.spec
    }

    /// A town was drawn: its people with a function stand at their posts as
    /// soon as they are dressed. A town with nobody in it dresses nothing.
    pub fn town_drawn(&mut self, place: &str, planned: Arc<Planned>, map: &WorldMap) -> Result<(), String> {
        let posts = self.posts(&planned.plan, place, map)?;
        if let Some(w) = self.spec.watch.get(place) {
            if self.watched.insert(place.to_string()) {
                let taken: Vec<[f64; 2]> = posts
                    .iter()
                    .map(|(_, at)| at)
                    .map(|p| [p.spot[0], p.spot[1]])
                    .collect();
                let (posts, centre, radius) = watch_places(&planned.plan, place, w, &taken)?;
                self.new_watches.push(NewWatch {
                    town: place.to_string(),
                    creature: w.creature.clone(),
                    posts,
                    centre,
                    radius,
                });
            }
        }
        let culture = planned.plan.culture.name.clone();
        self.arrive(place, &culture, posts, Some(planned))
    }

    /// The people of a permanent camp come in and go like a town's. A camp
    /// has no plan, no watch and no streets.
    pub fn camps_near(&mut self, world: &mut World, map: &WorldMap, views: &[Vec3]) -> Result<(), String> {
        for place in map.places.iter().filter(|p| p.outpost.is_some()) {
            if self.book.people_of(&place.id).next().is_none() {
                continue;
            }
            let away = views.iter().map(|v| solvane_base::flat::dist(*v, place.at)).fold(f32::MAX, f32::min);
            let here = self.camped.contains(&place.id);
            if !here && away < CAMP_IN_M {
                let posts = crate::camps::outposts::keepers(map, &self.book, place)?
                    .into_iter()
                    .map(|(person, spot)| (person, StandingPost { spot, deck: None }))
                    .collect();
                self.camped.insert(place.id.clone());
                let people = place.people.as_deref().unwrap_or("human");
                self.arrive(&place.id, people, posts, None)?;
            } else if here && away > CAMP_OUT_M {
                self.camped.remove(&place.id);
                self.town_gone(world, &place.id);
            }
        }
        Ok(())
    }

    /// The captain of a merchant ship is at the stall while it is up.
    pub fn captain_near(&mut self, world: &mut World, host: &crate::host::Host, views: &[Vec3]) -> Result<(), String> {
        let id = &host.rules().events.ship.captain;
        let Some(person) = self.book.person(id).cloned() else {
            return Ok(());
        };
        let near = |at: [f32; 3]| views.iter().any(|v| solvane_base::flat::dist(*v, at) < CAMP_IN_M);
        let stands = host.captain().filter(|(at, _)| near(*at));
        let here = self.camped.contains(&person.town);
        if let (Some(([x, _, z], yaw)), false) = (stands, here) {
            let spot = [x.into(), z.into(), f64::from(90.0 - yaw).to_radians()];
            self.camped.insert(person.town.clone());
            let (town, people) = (person.town.clone(), person.people.clone());
            self.arrive(&town, &people, vec![(person, StandingPost { spot, deck: None })], None)?;
        } else if stands.is_none() && here {
            self.camped.remove(&person.town);
            self.town_gone(world, &person.town);
        }
        Ok(())
    }

    /// Whoever holds the door of a realm is there while somebody is near.
    pub fn realms_near(&mut self, world: &mut World, dungeons: &[Arc<Warren>], views: &[Vec3]) -> Result<(), String> {
        let book = self.book.clone();
        for (person, end) in crate::realm::keepers(dungeons, &book) {
            let away = views.iter().map(|v| solvane_base::flat::dist(*v, end.at)).fold(f32::MAX, f32::min);
            let here = self.camped.contains(&person.town);
            if !here && away < CAMP_IN_M {
                let [x, _, z] = end.at;
                let spot = [x.into(), z.into(), f64::from(90.0 - end.yaw_deg).to_radians()];
                self.camped.insert(person.town.clone());
                self.holds.insert(person.id.clone(), [-1., 1.].map(|side| crate::realm::hand(end, side)));
                self.arrive(&person.town, &person.people, vec![(person.clone(), StandingPost { spot, deck: None })], None)?;
            } else if here && away > CAMP_OUT_M {
                self.camped.remove(&person.town);
                self.town_gone(world, &person.town);
            }
        }
        Ok(())
    }

    /// Whoever has a post in a dungeon is there while somebody is near.
    pub fn dungeons_near(&mut self, world: &mut World, dungeons: &[Arc<Warren>], views: &[Vec3]) -> Result<(), String> {
        let book = self.book.clone();
        for w in dungeons.iter().filter(|w| !w.people().is_empty()) {
            let away = (w.people().iter())
                .flat_map(|p| views.iter().map(|v| v.distance(Vec3::from_array(p.at))))
                .fold(f32::MAX, f32::min);
            let here = self.camped.contains(w.id());
            if !here && away < CAMP_IN_M {
                let posts: Vec<_> = crate::dungeon::people::keepers(std::slice::from_ref(w), &book)
                    .map(|(person, _, post)| {
                        let [x, y, z] = post.at;
                        let spot = [x.into(), z.into(), f64::from(90.0 - post.yaw_deg).to_radians()];
                        (person.clone(), StandingPost { spot, deck: Some(RaisedPost::Dungeon(y)) })
                    })
                    .collect();
                let people = posts[0].0.people.clone();
                self.camped.insert(w.id().to_owned());
                self.arrive(w.id(), &people, posts, None)?;
            } else if here && away > CAMP_OUT_M {
                self.camped.remove(w.id());
                self.town_gone(world, w.id());
            }
        }
        Ok(())
    }

    /// Has the people of a town dressed that is about to be drawn: behind
    /// the loading screen, as soon as its plan is there.
    pub fn dress_ahead(&mut self, place: &str, planned: &Planned, map: &WorldMap,
        arrival: Option<(Vec3, &dyn Fn(f32, f32) -> f32)>) -> Result<(), String> {
        if self.ordered(place) {
            return Ok(());
        }
        let posts = self.posts(&planned.plan, place, map)?;
        let mut proximity = BTreeMap::new();
        if let Some((eye, ground)) = arrival {
            for (p, at) in &posts {
                let [x, z, _] = at.spot;
                let y = at.height(Some(&planned.plan), ground).map_err(|e| e.to_string())?;
                proximity.insert(p.id.clone(), eye.distance(Vec3::new(x as f32, y, z as f32)));
            }
        }
        self.order(place, &planned.plan.culture.name, &posts, proximity)
    }

    fn ordered(&self, place: &str) -> bool {
        self.known(place) || self.to_dress.iter().any(|t| t.place == place)
    }

    /// Lets the people of `posts` be dressed when it is their town's turn.
    fn order(&mut self, place: &str, culture: &str, posts: &[(Person, StandingPost)],
        proximity: BTreeMap<String, f32>) -> Result<(), String> {
        if self.ordered(place) {
            return Ok(());
        }
        let people = self
            .spec
            .peoples
            .get(culture)
            .cloned()
            .ok_or_else(|| format!("townsfolk.json: unknown culture {culture} ({place})"))?;
        // Only this town's people are dressed: each is a full character
        // (about half a gigabyte while dressed), and a people's towns hold
        // a dozen and more of them between vendors and quest givers.
        let recruits = (self.recruits.iter())
            .filter(|(_, r)| r.person.town == place)
            .map(|(id, r)| (id.clone(), r.look.clone()))
            .collect();
        self.to_dress.push_back(ToDress {
            proximity,
            place: place.to_string(),
            people,
            givers: posts.iter().map(|(p, _)| p.clone()).collect(),
            recruits,
            for_start: crate::shelf::loading(),
        });
        self.dress_next()
    }

    /// Dresses the people of `place` and lets them go to their posts.
    fn arrive(
        &mut self,
        place: &str,
        culture: &str,
        posts: Vec<(Person, StandingPost)>,
        planned: Option<Arc<Planned>>,
    ) -> Result<(), String> {
        if posts.is_empty() {
            return Ok(());
        }
        self.order(place, culture, &posts, BTreeMap::new())?;
        self.waiting.push(Waiting {
            posts,
            place: place.to_string(),
            planned,
        });
        Ok(())
    }

    /// Has a thread dress the next town's people, if it is free.
    fn dress_next(&mut self) -> Result<(), String> {
        if !self.building.is_empty() {
            return Ok(());
        }
        let Some(next) = self.to_dress.pop_front() else {
            return Ok(());
        };
        let (place, people) = (next.place.clone(), next.people.clone());
        let (tx, news) = channel();
        let (root, spec) = (self.root.clone(), self.spec.clone());
        engine::parallel::spawn_background(format!("townsfolk {place}"), move || {
            let _timed = crate::loading::timeline::span(format!("townsfolk {}", next.place));
            let began = std::time::Instant::now();
            let mut send = |g| tx.send(Ok(News::Dressed(g))).is_ok();
            let handled = next.givers.iter().flat_map(|p| spec.givers[&p.id].things());
            let done = gesture::load_things(handled).and_then(|things| {
                let _ = tx.send(Ok(News::Things(things)));
                dress_all(&root, &spec, &next, &mut send)
            });
            let _ = tx.send(done.map(|()| News::All(began.elapsed().as_secs_f32())));
        })
        .map_err(|e| e.to_string())?;
        self.building.insert(place, Dressing { people, news });
        Ok(())
    }

    /// Whether the people of `place` are dressed, or are being dressed.
    fn known(&self, place: &str) -> bool {
        self.giver_models.contains_key(place) || self.building.contains_key(place)
    }

    /// Takes in whom the thread has dressed in `place` since the last call.
    fn take_dressed(&mut self, place: &str) -> Result<(), String> {
        while let Some(town) = self.building.get(place) {
            match town.news.try_recv() {
                Ok(Ok(News::Things(things))) => drop(self.things.insert(place.to_string(), things)),
                Ok(Ok(News::Dressed(one))) => self.giver_models.entry(place.to_string()).or_default().push(one),
                Ok(Ok(News::All(seconds))) => {
                    self.dressed_s.insert(town.people.clone(), seconds);
                    self.giver_models.entry(place.to_string()).or_default();
                    self.building.remove(place);
                }
                Ok(Err(why)) => return Err(why),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Err(format!("dressing the {place} townsfolk stopped")),
            }
        }
        Ok(())
    }

    /// Accept dressed towns and update the models nearest the player and portal views.
    pub fn tick(
        &mut self,
        world: &mut World,
        views: &[Vec3],
        pressure: bool,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> EngineResult<()> {
        for place in self.building.keys().cloned().collect::<Vec<_>>() {
            self.take_dressed(&place).map_err(EngineError::InvalidValue)?;
        }
        self.dress_next().map_err(EngineError::InvalidValue)?;
        let mut i = 0;
        while i < self.waiting.len() {
            if self.known(&self.waiting[i].place) {
                let w = self.waiting.remove(i);
                self.put_out(w, ground)?;
            } else {
                i += 1;
            }
        }
        self.sync_models(world, views, pressure)
    }

    /// A town arrives at 900 m. Uploading every dressed resident at that
    /// point can cost hundreds of MiB, even if nobody visits the town.
    /// Use the same near range as other full characters. With headroom,
    /// keep visited posts warm for longer. Even the shortest retention
    /// range exceeds WAKE_M so releasing memory cannot trigger a reload.
    fn sync_models(
        &mut self,
        world: &mut World,
        views: &[Vec3],
        pressure: bool,
    ) -> EngineResult<()> {
        let keep = if pressure { SLEEP_M } else { KEEP_M };
        let mut nearest = None;
        let mut closest = WAKE_M;
        for post in &mut self.givers {
            if self.absent.contains(&post.id) {
                post.leave(world, &mut self.spirits);
                continue;
            }
            let distance = post.viewer_distance(views);
            if post.entity.is_some() {
                if distance > keep {
                    post.leave(world, &mut self.spirits);
                }
            } else if distance <= closest {
                let models = self.giver_models.get(&post.town);
                let dressed = models.and_then(|models| models.iter().find(|g| g.id == post.id));
                if dressed.is_none() && self.building.contains_key(&post.town) {
                    continue; // (Their turn with the tailor comes.)
                }
                closest = distance;
                nearest = Some((post, dressed));
            }
        }
        // At most one new animated model per frame, and only in a frame with
        // time for it. Share the prepared CPU mesh on return instead of
        // cloning its vertex and morph data.
        let Some((post, dressed)) = nearest else { return Ok(()) };
        if world.spare_ms("townsfolk") <= 0.0 {
            return Ok(());
        }
        let began = std::time::Instant::now();
        let g = dressed.ok_or_else(|| EngineError::InvalidValue(format!("{} was not dressed", post.id)))?;
        let feet = post.feet;
        let place = Place::new(feet.x, feet.y, feet.z).with_yaw_deg(post.yaw_deg);
        let clip = self.spec.clip_of(&self.spec.givers[&post.id].pose);
        let e = g.spawn(world, place, &clip)?;
        if let Some(effect) = &self.spec.givers[&post.id].ghost {
            self.spirits.entry(post.id.clone()).or_default()
                .show_ghost(world, effect.look(e, g.scale, 1.))?;
        }
        if let Some([right, left]) = self.holds.get(&post.id) {
            world.set_hand_ik(e, Hand::Right, Some(HandIk::to_point(*right)))?;
            world.set_hand_ik(e, Hand::Left, Some(HandIk::to_point(*left)))?;
        }
        // (Whoever has no name to tell has none over the head either.)
        if !post.name.is_empty() {
            world.set_label(e, Label::new(post.name.clone()).size(15.0).color(rgb(240, 222, 180)))?;
        }
        world.set_room_by_position(e)?;
        post.entity = Some(e);
        world.spend_spare(began);
        Ok(())
    }

    /// The town's people with a function go to their posts.
    fn put_out(&mut self, w: Waiting, ground: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
        let plan = w.planned.as_deref().map(|p| &p.plan);
        for (p, post) in w.posts {
            self.givers.push(post.giver(p, plan, ground)?);
        }
        Ok(())
    }

    /// A town was taken out of the world (everyone went far): its people
    /// go too. They come back with the town.
    pub fn town_gone(&mut self, world: &mut World, place: &str) {
        // Disconnect the worker too. A result sent after we leave is dropped
        // on its thread and cannot populate a later visit to the same town.
        self.building.remove(place);
        self.to_dress.retain(|t| t.place != place);
        self.waiting.retain(|w| w.place != place);
        for g in self.givers.iter_mut().filter(|g| g.town == place) {
            g.leave(world, &mut self.spirits);
        }
        self.givers.retain(|g| g.town != place);
        // Their dressed models go too; the town dresses them again when it comes back.
        self.giver_models.remove(place);
        self.things.remove(place);
    }

    /// Whoever has a gesture goes on with it, or listens to who talks to them.
    pub fn perform(&mut self, world: &mut World, see: &gesture::Onlooker) -> EngineResult<()> {
        let Self { workers, spec, givers, giver_models, things, .. } = self;
        workers.step(world, spec, givers, giver_models, things, see)
    }

    /// Stands people of the quest book on a floor of one's own at once, without
    /// a town (the example `folk`): who, where their feet are, which way they look.
    pub fn stand(&mut self, place: &str, who: &[(String, Vec3, f32)]) -> Result<(), String> {
        let posts = who.iter().map(|(id, at, yaw)| {
            let mut person = self.book.person(id).cloned().ok_or_else(|| format!("nobody is called {id}"))?;
            person.town = place.into();
            let spot = [at.x.into(), at.z.into(), f64::from(90.0 - yaw).to_radians()];
            Ok((person, StandingPost { spot, deck: Some(RaisedPost::Underways(at.y)) }))
        });
        let posts = posts.collect::<Result<Vec<_>, String>>()?;
        self.arrive(place, "human", posts, None)
    }

    /// How much of the ghosts among them shows, 0 to 1 (`dungeon/last_evening.rs`).
    pub(crate) fn fade(&mut self, world: &mut World, amount: f32) -> EngineResult<()> {
        for post in &self.givers {
            let (Some(e), Some(ghost)) = (post.entity, &self.spec.givers[&post.id].ghost) else { continue };
            let built = self.giver_models.get(&post.town).and_then(|all| all.iter().find(|g| g.id == post.id));
            let scale = built.map_or(1.0, |g| g.scale);
            self.spirits.entry(post.id.clone()).or_default().show_ghost(world, ghost.look(e, scale, amount))?;
        }
        Ok(())
    }

    /// Town watches whose posts were found since the last call: the host
    /// puts their guards in the world (main.rs).
    pub fn take_watches(&mut self) -> Vec<NewWatch> {
        std::mem::take(&mut self.new_watches)
    }

    /// The town watches waiting for [`Self::take_watches`] (their guards'
    /// looks can be dressed ahead).
    pub fn pending_watches(&self) -> &[NewWatch] {
        &self.new_watches
    }

    /// The people with a function standing in the world.
    pub fn givers(&self) -> &[Giver] {
        &self.givers
    }

    /// The towns whose people stand in the world.
    pub fn towns(&self) -> BTreeSet<&str> {
        self.givers.iter().map(|g| g.town.as_str()).collect()
    }

    /// Dressing runs on workers, but sync_models places only one resident
    /// per frame. A landing can be shown when every nearby post is visible.
    pub fn ready_near(&self, feet: Vec3) -> bool {
        // (Who is dressed next, and where they stand, is not known yet.)
        let coming = !self.to_dress.is_empty() || !self.waiting.is_empty();
        !coming && self.givers.iter().all(|post| {
            post.entity.is_some()
                || self.absent.contains(&post.id)
                || post.viewer_distance(&[feet]) > WAKE_M
        })
    }

    /// True while a people's persons are being dressed.
    pub fn dressing(&self) -> bool {
        !self.building.is_empty() || !self.to_dress.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_keeper_stands_on_the_ground_as_it_is_drawn() {
        let brow = |x: f32, _: f32| 5.0 - (x - 0.5).abs();
        let post = StandingPost { spot: [0.5, 3.2, 0.0], deck: None };
        assert_eq!(post.height(None, &brow).unwrap(), 4.5);
        // A platform keeps the height it was built at.
        let deck = RaisedPost::Platform { ground_at: [0.5, 3.2], rise: 1.0 };
        assert_eq!(StandingPost { deck: Some(deck), ..post }.height(None, &brow).unwrap(), 6.0);
    }

    #[test]
    #[ignore = "slow: dress the goblin historian and sample his seated animation"]
    fn tivik_uses_the_town_rig() {
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), &rules).unwrap();
        let person = book.person("tivik").unwrap().clone();
        assert_eq!(person.people, "goblin");
        let spec = Arc::new(FolkSpec::load(solvane_base::repo::game()).unwrap());
        let clip = spec.clip_of(&spec.givers["tivik"].pose);
        assert_eq!(clip, "bench sit");
        let mut tailor = Tailor::new(solvane_base::repo::game(), &spec, "goblin", Body::M, &[&person]).unwrap();
        let look = tailor.look_of(&person, None);
        let g = tailor.dress(&person, &look).unwrap();
        let mut world = World::new();
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let seat = crate::towns::archive_seat(&map).unwrap();
        let id = g.spawn(&mut world, seat, &clip).unwrap();
        let bearing = solvane_areas::embassies::ARCHIVE_BEARING.to_radians();
        let front = Mat4::from_rotation_y(bearing).transform_vector3(Vec3::Z);
        for _ in 0..60 {
            world.tick_animations(0.05);
            let joint = |name| world.bone_transform(id, name).unwrap().w_axis.truncate() - seat.position;
            let hip = joint("pelvis");
            assert!((0.20..0.32).contains(&hip.y));
            assert!(joint("head").y > 0.45);
            for side in ["calf_l", "calf_r"] {
                assert!((joint(side) - hip).dot(front) > 0.12, "knees must face the books");
            }
        }
    }

    /// `FOLK_TOWN` names a town. Prints how long its people take to dress,
    /// and how long they would take if all had the build of their base.
    #[test]
    #[ignore = "slow: dresses the people of a town twice"]
    fn a_towns_people_are_dressed_in_builds_of_their_own() {
        let town = engine::env::text("FOLK_TOWN").unwrap_or("brambleford".into());
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), &rules).unwrap();
        let spec = FolkSpec::load(solvane_base::repo::game()).unwrap();
        let people: Vec<Person> = book.people_of(&town).cloned().collect();
        let (mut scales, mut took) = (BTreeSet::new(), [0.0; 2]);
        for ((race, body), mine) in by_base(&people) {
            for (natural, took) in took.iter_mut().enumerate() {
                let mut tailor = Tailor::new(solvane_base::repo::game(), &spec, race, body, &mine).unwrap();
                let began = std::time::Instant::now();
                let plain = |p: &Person| rolled_look(&tailor.base, body, name_hash(0, &p.id), None);
                let look = |p: &Person| if natural == 1 { plain(p) } else { tailor.look_of(p, None) };
                let mut looks: Vec<_> = mine.iter().map(|p| (p, look(p))).collect();
                looks.sort_by_key(|(_, look)| crate::physique::by_build(look));
                for (p, look) in &looks {
                    let one = tailor.dress(p, look).unwrap();
                    assert!((0.93..=1.07).contains(&one.scale), "{}: {}", p.id, one.scale);
                    if natural == 0 {
                        scales.insert((one.scale * 1000.0) as i32);
                    }
                }
                *took += began.elapsed().as_secs_f32();
            }
        }
        println!("{town}: {} people, {:.1} s, in one build {:.1} s; scales {scales:?}", people.len(), took[0], took[1]);
        assert!(scales.len() > people.len() / 2, "all of one height: {scales:?}");
    }

    #[test]
    fn distant_posts_release_models_and_return_nearest_first() {
        use engine::anim::{AnimationClip, Skeleton};
        let rules = solvane_rules::test_rules();
        let book = Arc::new(
            QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), &rules).unwrap(),
        );
        let mut folk = Folk::new(solvane_base::repo::game(), FolkSpec::load(solvane_base::repo::game()).unwrap(), book.clone()).unwrap();
        let mut world = World::default();
        // Just inside the 900 m town trigger on the Oakhaven road. Use the
        // real roster, with simple rigs and synthetic posts near the centre.
        let town = "brambleford";
        let centre = Vec3::new(600., 0., -1350.);
        let road = Vec3::new(118., 0., -2106.);
        assert!(centre.distance(road) < crate::towns::NEAR_M);
        for (i, person) in book.people_of(town).enumerate() {
            let clip = folk.spec.clip_of(&folk.spec.givers[&person.id].pose);
            let model = AnimatedModel {
                meshes: vec![],
                skeleton: Skeleton {
                    joint_names: vec!["root".into()],
                    parents: vec![None],
                    inverse_bind: vec![Mat4::IDENTITY],
                    joint_node_indices: vec![0],
                    root_transforms: vec![Mat4::IDENTITY],
                },
                bind_local: vec![(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE)],
                clips: vec![AnimationClip {
                    name: clip,
                    duration: 1.0,
                    channels: vec![Default::default()].into(),
                }],
                morph_targets: vec![],
                colliders: vec![],
                cloth: None,
            };
            folk.giver_models
                .entry(town.into())
                .or_default()
                .push(BuiltGiver {
                    id: person.id.clone(),
                    model: Arc::new(model),
                    face: vec![],
                    scale: 1.,
                });
            folk.givers.push(Giver {
                id: person.id.clone(),
                name: person.name.clone(),
                entity: None,
                town: town.into(),
                feet: centre + Vec3::X * i as f32,
                seen: centre + Vec3::X * i as f32,
                yaw_deg: 0.,
                in_dungeon: false,
            });
        }
        let count = folk.givers().len();
        assert!(count > 1);
        let mut sync = |world: &mut World, views: &[Vec3], pressure, expected| {
            folk.tick(world, views, pressure, &|_, _| 0.).unwrap();
            assert_eq!(folk.givers().len(), count);
            assert_eq!(world.resource_census().animated, expected);
            assert!(folk.ready_near(road));
            assert_eq!(folk.ready_near(centre), expected == count);
            for (i, g) in folk.givers().iter().enumerate() {
                assert_eq!(g.entity.is_some(), i < expected);
                if let Some(e) = g.entity {
                    assert!(world.label(e).is_some());
                }
            }
        };
        sync(&mut world, &[road], false, 0);
        sync(&mut world, &[road], true, 0);
        // A portal brings the nearest post in first, one per frame.
        for n in 1..=count {
            sync(&mut world, &[road, centre], true, n);
        }
        let away = centre + Vec3::Z * (SLEEP_M + 10.);
        sync(&mut world, &[away], false, count);
        sync(&mut world, &[away], true, 0);
        sync(&mut world, &[away], false, 0);
        sync(&mut world, &[centre], true, 1);
        sync(&mut world, &[centre + Vec3::Z * (KEEP_M + 20.)], false, 0);
        folk.town_gone(&mut world, town);
        assert!(folk.givers().is_empty());
        assert_eq!(world.resource_census().animated, 0);
    }

    #[test]
    fn leaving_a_town_disconnects_its_dressing_job_before_a_return() {
        let rules = solvane_rules::test_rules();
        let book =
            QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), &rules).unwrap();
        let mut folk =
            Folk::new(solvane_base::repo::game(), FolkSpec::load(solvane_base::repo::game()).unwrap(), Arc::new(book)).unwrap();
        let mut world = World::default();
        let (old, pending) = channel();
        let (other, neighbour) = channel();
        let dressing = |news| Dressing { people: "human".into(), news };
        folk.building.insert("port".into(), dressing(pending));
        folk.building.insert("inn".into(), dressing(neighbour));
        folk.town_gone(&mut world, "port");

        let (new, returned) = channel();
        assert!(old.send(Err("late result".into())).is_err());
        folk.building.insert("port".into(), dressing(returned));
        assert!(new.send(Ok(News::All(1.0))).is_ok());
        assert!(other.send(Ok(News::All(1.0))).is_ok());
        folk.tick(&mut world, &[Vec3::ZERO], false, &|_, _| 0.)
            .unwrap();
        assert!(!folk.dressing());
        assert!(folk.giver_models.contains_key("port"));
        assert!(folk.giver_models.contains_key("inn"));
        folk.town_gone(&mut world, "port");
        assert!(!folk.giver_models.contains_key("port"));
        assert!(folk.giver_models.contains_key("inn"));
    }

    #[test]
    fn street_posts_clear_the_rotated_hall_landing_steps_and_towers() {
        use engine::settlement::{
            rng::Rng,
            town::{make_building, TownSite},
        };
        let site = TownSite::new(1, 0., 0., 2., &|_, _| 3.);
        // Local v runs along +X. The door faces -X, the front wall is at x = 3.
        let mut hall = make_building(
            0,
            BuildingKind::Hall,
            7.,
            6.,
            0.,
            -1.,
            1.,
            0.,
            6.,
            4.,
            false,
            false,
            false,
            1,
            &site,
            &mut Rng::new(3),
        );
        hall.trade = "ruler".into();
        hall.floor_y = hall.door_ground_y + 1.2;
        let footprint = Footprint::new(&hall);
        let [x, z, _] = hall.door;
        let raw = [x - 1.2, z + 1.4];
        assert!(footprint.blocks(raw[0], raw[1]), "on the landing");
        let ramp = footprint.entrance.ramp.unwrap();
        let foot = hall.cx + ramp.foot[1];
        assert!(footprint.blocks(foot, z), "at the first step");
        assert!(!footprint.blocks(foot - 0.81, z));
        assert!(footprint.blocks(2., 12.), "in a corner tower");
        let [x, z] = clear_spot(raw, |x, z| !footprint.blocks(x, z)).unwrap();
        assert!(!footprint.blocks(x, z));
        assert_eq!(clear_spot(raw, |_, _| false), None);
    }

    #[test]
    fn pineward_merchants_share_a_town_but_keep_their_own_bases() {
        let file: solvane_rules::quests::QuestFile =
            solvane_base::files::read_json(&solvane_base::repo::data().join("world/veridia/quests.json")).unwrap();
        let spec = FolkSpec::load(solvane_base::repo::game()).unwrap();
        let groups = by_base(&file.people);
        for (id, race, body, deck, trade) in [
            ("rowan_spindle", "human", Body::F, 1, "outfitter"),
            ("aelwen_wickstead", "elf", Body::F, 2, "provisioner"),
            ("sedge_softstep", "sylvan", Body::M, 3, "curios"),
        ] {
            let p = groups[&(race, body)].iter().find(|p| p.id == id).unwrap();
            assert_eq!(p.town, crate::pineward::TOWN);
            assert_eq!(
                solvane_rules::quests::post_kind(&p.post),
                Some(("pineward", deck))
            );
            assert_eq!(p.trade.as_deref(), Some(trade));
            assert!(spec.givers.contains_key(id));
        }
    }

    /// The towns planned exactly as the game plans them: on the real
    /// continent (region recipes, mesas, the patch, the dungeons), with
    /// its water. Posts found on flat ground can be missing on a mesa.
    fn game_towns() -> crate::towns::MapTowns {
        let data = solvane_base::repo::data();
        let area = crate::land::game_area().unwrap();
        let land = crate::land::game_continent(&data, area, 8.0).unwrap();
        crate::towns::MapTowns::new(Arc::new(land))
    }

    /// The people out in the camps are dressed by the people of the place.
    #[test]
    fn the_people_of_every_camp_can_be_dressed() {
        let spec = FolkSpec::load(solvane_base::repo::game()).unwrap();
        let quests = solvane_base::repo::data().join("world/veridia/quests.json");
        let book = QuestBook::load(quests, &solvane_rules::test_rules()).unwrap();
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        for place in map.places.iter().filter(|p| p.outpost.is_some()) {
            if book.all_people().any(|p| p.town == place.id) {
                let people = place.people.as_deref().unwrap_or("human");
                assert!(spec.peoples.contains_key(people), "{}: {people}", place.id);
            }
        }
    }

    #[test]
    #[ignore = "slow: plans every town with people on the real land"]
    fn every_quest_person_has_a_look_and_a_post_in_their_town() {
        let spec = FolkSpec::load(solvane_base::repo::game()).unwrap();
        let rules = solvane_rules::test_rules();
        let book =
            QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), &rules).unwrap();
        spec.check_givers(&book).unwrap();
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let towns = game_towns();
        // (Who comes with a world event or holds a realm's door has no town.)
        let names: BTreeSet<String> =
            book.all_people().filter(|p| p.event().or(p.realm()).or(p.dungeon()).is_none()).map(|p| p.town.clone()).collect();
        for town in names {
            let place = map
                .places
                .iter()
                .find(|p| p.id == town)
                .expect("a map place");
            if place.outpost.is_some() {
                continue; // a camp: `the_people_of_every_camp_can_be_dressed`
            }
            let culture = place.culture.clone().unwrap_or_default();
            assert!(spec.peoples.contains_key(&culture), "{town}: {culture}");
            let planned = towns.plan_of(&town).expect("the game plans the town");
            let sites = PostSites::new(&planned.plan);
            let mut stood: Vec<(&str, &StandingPost)> = vec![];
            let posts = sites.people(&book, &town, &map).unwrap();
            for (p, at) in &posts {
                let s = at.spot;
                if p.post == "harbour" {
                    let [entry, _] = planned.plan.harbour.as_ref().unwrap().approach();
                    let from_ramp = flat::dist([s[0], s[1]], entry);
                    assert!((2.5..=8.).contains(&from_ramp), "{} at {s:?}", p.id);
                }
                if at.deck.is_none() {
                    let [x, z, yaw] = s;
                    assert!(sites.free(x, z), "{} in {town} at {s:?}", p.id);
                    assert!(
                        sites.free(x + yaw.cos() * TALK_FRONT_M, z + yaw.sin() * TALK_FRONT_M),
                        "no talking space for {} in {town}",
                        p.id
                    );
                }
                for (o, other) in &stood {
                    // (In a palace of many floors one stands right over another.)
                    let over = match (at.deck, other.deck) {
                        (Some(RaisedPost::Platform { rise: a, .. }), Some(RaisedPost::Platform { rise: b, .. })) => (a - b).abs() > 3.,
                        _ => false,
                    };
                    if over {
                        continue;
                    }
                    let t = other.spot;
                    let d = flat::dist([s[0], s[1]], [t[0], t[1]]);
                    assert!(d >= 1.5, "{} stands {d:.1} m from {o} in {town}", p.id);
                }
                stood.push((p.id.as_str(), at));
            }
        }
    }
    /// Every town watch names a guard of the town's own faction and finds
    /// all its posts in the town's plan; guards stand apart, in the town.
    #[test]
    #[ignore = "slow"]
    fn every_town_watch_finds_its_posts() {
        let spec = FolkSpec::load(solvane_base::repo::game()).unwrap();
        let rules = solvane_rules::test_rules();
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let towns = game_towns();
        assert!(spec.watch.len() >= 5);
        for (town, w) in &spec.watch {
            let c = rules.creature(&w.creature).unwrap();
            assert!(c.faction.is_some(), "{town}: {} has no faction", w.creature);
            let place = (map.places.iter())
                .find(|p| &p.id == town)
                .expect("a map place");
            let _ = place;
            let planned = towns.plan_of(town).expect("the game plans the town");
            let plan = &planned.plan;
            let book =
                QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), &rules).unwrap();
            let taken: Vec<[f64; 2]> = town_posts(plan, &book, town, &map)
                .unwrap()
                .into_iter()
                .map(|(_, at)| [at.spot[0], at.spot[1]])
                .collect();
            let (posts, centre, radius) = watch_places(&plan, town, w, &taken).unwrap();
            let want: usize = (w.posts.iter())
                .map(|p| match p.at.as_str() {
                    "gates" => p.n * plan.wall.as_ref().map_or(0, |w| w.gates.len()),
                    _ => p.n,
                })
                .sum();
            assert_eq!(posts.len(), want, "{town}");
            assert!(radius > 30.0, "{town}: the watch keeps {radius:.0} m");
            let sites = PostSites::new(plan);
            for (i, (a, _)) in posts.iter().enumerate() {
                assert!(sites.free(a[0], a[1]), "{town}: guard {i} at {a:?}");
                assert!(flat::dist(a, centre) < radius);
                if let Some(ar) = plan.fortress.as_ref().and_then(|f| f.arena.as_ref()) {
                    let rim = ar.floor + ar.tiers as f64 * ar.tread;
                    assert!(
                        flat::dist(a, [ar.x, ar.z]) > rim + 1.0,
                        "{town}: a guard in the arena"
                    );
                }
                if let Some(wall) = &plan.wall {
                    assert!(
                        !town_wall::wall_blocks(wall, a[0], a[1], 0.6),
                        "{town}: a guard in the wall or a tower"
                    );
                }
                for t in &taken {
                    assert!(
                        flat::dist(a, t) >= 3.0,
                        "{town}: a guard on a quest person's post"
                    );
                }
                for (b, _) in &posts[i + 1..] {
                    assert!(
                        flat::dist(a, b) > 1.5,
                        "{town}: guards on top of each other"
                    );
                }
            }
        }
    }
}
