//! The towns' people: only those with a function stand in a town. Arnd's
//! rule (2026-12-11): no simulated daily life and no fluff people (nobody
//! who only walks about or stands for show), no ambient town bands; every
//! person a town shows has a function in play and simply stands at their
//! post with a plain idle. That holds until there is an utterly robust NPC
//! behaviour pass.
//!
//! Today the functions the game has are the quests' named people
//! (`data/world/<world>/quests.json`: givers of quests, hails, keywords).
//! A new function (a vendor, a trainer, a banker, an innkeeper) adds its
//! people here the same way: a look in `data/townsfolk.json`, a post in
//! their town.
//!
//! Dressing a people's bases takes seconds (clips baked on, garments
//! bound), so it runs on a thread when the first town with someone of that
//! people in it is drawn; the town's people stand at their posts once they
//! are dressed, one a frame.
//!
//! No stand-ins: a missing base, garment, clip or post is an error that names it.

use crate::character::{self, Base, Dice};
use crate::clipbake;
use crate::cliplib;
use crate::outfit::{Wardrobe, Wear};
use crate::towns::Planned;
use actors_core::ClipLibraryClips;
use engine::prelude::*;
use engine::settlement::town::{BuildingKind, FixtureKind, TownPlan};
use engine::settlement::town_wall;
use engine::townsfolk::plan_yaw_deg;
use serde::Deserialize;
use solvane_rules::quests::{Person, QuestBook};
use solvane_rules::save::{Body, Look};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

/// The work clips' pack, under `assets/`.
pub const WORK_CLIPS: &str = "rbstudio/clips.pack";

/// How a person with a function is dressed and stands.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct GiverLook {
    pub wear: Vec<String>,
    #[serde(default)]
    pub colours: BTreeMap<String, String>,
    /// Hair colour (sRGB hex).
    pub hair: String,
    /// A stance (`data/townsfolk.json` poses) or "idle" (the body's own).
    pub pose: String,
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
    pub colours: BTreeMap<String, Vec<String>>,
    /// Stances: name -> the clip it plays (one still idle each).
    pub poses: BTreeMap<String, String>,
    pub givers: BTreeMap<String, GiverLook>,
    /// Town guards per map place id: they meet players by standing with
    /// their faction and fight the foes that come into the town.
    #[serde(default)]
    pub watch: BTreeMap<String, Watch>,
}

impl FolkSpec {
    pub fn load(root: &Path) -> Result<FolkSpec, String> {
        let path = root.join("../data/townsfolk.json");
        let spec: FolkSpec = crate::data_file::read_json(&path)?;
        spec.check()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(spec)
    }

    /// Every person's stance has a clip.
    pub fn check(&self) -> Result<(), String> {
        for (id, g) in &self.givers {
            if g.pose != "idle" && !self.poses.contains_key(&g.pose) {
                return Err(format!("giver {id}: no pose {}", g.pose));
            }
            if g.wear.is_empty() {
                return Err(format!("giver {id}: wears nothing"));
            }
        }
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

/// Where a named person stands for a post: x, z and the plan yaw they face
/// (radians, atan2(z, x)). `None`: the town has no such place.
pub fn post_spot(plan: &TownPlan, post: &str) -> Option<[f64; 3]> {
    resolve_post(plan, post).map(|p| p.spot)
}

/// Keep the floor and position together. Upper rooms, like the original
/// shop, are fitted to cottage solids and must not be moved to street level.
struct StandingPost {
    spot: [f64; 3],
    deck: Option<usize>,
}

fn resolve_post(plan: &TownPlan, post: &str) -> Option<StandingPost> {
    let (kind, nth) = solvane_rules::quests::post_kind(post)?;
    if kind == "pineward" {
        return Some(StandingPost {
            spot: crate::pineward::keeper_post(plan, nth)?,
            deck: Some(nth),
        });
    }
    Some(StandingPost {
        spot: clear_spot(plan, post_spot_raw(plan, kind, nth)?),
        deck: None,
    })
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
            let s = post_spot(plan, &p.at)
                .ok_or_else(|| format!("townsfolk.json watch {town}: no {} there", p.at))?;
            stand(s, p.n, 1.4);
        }
    }
    // Out of a war town's duelling arena (its sand and terraces): a guard
    // in it steps out to its rim, still facing the way it did.
    if let Some(ar) = plan.fortress.as_ref().and_then(|f| f.arena.as_ref()) {
        let rim = ar.floor + ar.tiers as f64 * ar.tread + 1.5;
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
    // Off the named people's posts (and whoever talks to them): a guard
    // there steps back, behind where it faces.
    for (a, yaw) in &mut out {
        for _ in 0..4 {
            if taken
                .iter()
                .all(|t| (a[0] - t[0]).hypot(a[1] - t[1]) >= 3.0)
            {
                break;
            }
            a[0] -= yaw.cos() * 2.5;
            a[1] -= yaw.sin() * 2.5;
        }
    }
    // The town reaches to its wall (which stands out from the houses), and
    // past its farthest guard.
    let c = plan.centre;
    let far = (out.iter())
        .map(|(a, _)| (a[0] - c[0]).hypot(a[1] - c[1]))
        .chain(
            plan.wall
                .iter()
                .flat_map(|w| w.gates.iter())
                .map(|g| (g.x - c[0]).hypot(g.z - c[1])),
        )
        .fold(plan.radius, f64::max);
    Ok((out, c, far + 12.0))
}

/// Where someone talking to a person at `spot` stands: this far in front.
pub const TALK_FRONT_M: f64 = 2.2;

/// Moves a post off fixtures (a well, a stall) and out of houses, so the
/// person and whoever talks to them stand free: the nearest free spot on
/// rings round it, facing as before.
fn clear_spot(plan: &TownPlan, spot: [f64; 3]) -> [f64; 3] {
    let free = |x: f64, z: f64| {
        let off_fixtures = (plan.fixtures.iter()).all(|f| (f.x - x).hypot(f.z - z) >= 1.8);
        let off_houses = plan.buildings.iter().all(|b| {
            let (dx, dz) = (x - b.cx, z - b.cz);
            let (c, s) = (b.angle.cos(), b.angle.sin());
            let (u, v) = (dx * c + dz * s, -dx * s + dz * c);
            u.abs() > b.hu + 0.8 || v.abs() > b.hv + 0.8
        });
        off_fixtures && off_houses
    };
    let ok = |x: f64, z: f64| {
        let (fx, fz) = (spot[2].cos(), spot[2].sin());
        free(x, z) && free(x + fx * TALK_FRONT_M, z + fz * TALK_FRONT_M)
    };
    for ring in 0..6 {
        let r = ring as f64 * 1.0;
        let n = if ring == 0 { 1 } else { 12 };
        for k in 0..n {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            let (x, z) = (spot[0] + r * a.cos(), spot[1] + r * a.sin());
            if ok(x, z) {
                return [x, z, spot[2]];
            }
        }
    }
    spot
}

fn post_spot_raw(plan: &TownPlan, kind: &str, nth: usize) -> Option<[f64; 3]> {
    let c = plan.centre;
    let near_centre = |x: f64, z: f64| (x - c[0]).hypot(z - c[1]);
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
        let (side, out) = if round % 2 == 0 { (1.4, 1.2) } else { (-1.4, 1.2) };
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
        Some([f.x - dz * side, f.z + dx * side, f.yaw + std::f64::consts::PI])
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

struct BuiltGiver {
    id: String,
    model: AnimatedModel,
    face: Vec<(String, f32)>,
    scale: f32,
}

struct Built {
    people: String,
    givers: Vec<BuiltGiver>,
    seconds: f32,
}

/// A quest person standing in the world.
#[derive(Clone, Debug)]
pub struct Giver {
    pub id: String,
    pub name: String,
    pub entity: EntityId,
    pub feet: Vec3,
    pub yaw_deg: f32,
    pub town: String,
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

/// A drawn town waiting for its people to be dressed.
struct Waiting {
    place: String,
    planned: Arc<Planned>,
}

/// A quest person about to be put at their post (one a frame).
struct Coming {
    person: Person,
    town: String,
    feet: Vec3,
    yaw_deg: f32,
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
    pick: &mut Dice,
    own: &BTreeMap<String, String>,
) -> Vec<Wear> {
    ids.iter()
        .map(|id| Wear {
            id: id.clone(),
            colour: own
                .get(id)
                .cloned()
                .or_else(|| spec.colours.get(id).and_then(|c| pick.pick(c)).cloned()),
        })
        .collect()
}

/// A look's hair and colours, rolled from `seed`.
pub(crate) fn rolled_look(base: &Base, body: Body, seed: u64, hair: Option<&str>) -> Look {
    let mut d = Dice(seed);
    let pieces = |kind: &str| -> Vec<String> { base.pieces(kind).map(|p| p.id.clone()).collect() };
    let hairs = pieces("hair");
    let beards = pieces("beard");
    let hair_colours = base.palette("hair");
    let skin = base.palette("skin");
    Look {
        body,
        height_m: base.height_m(),
        face_seed: seed,
        face: character::random_face(base, &mut Dice(seed ^ 0xface)),
        skin_tone: d.normal().clamp(-2.0, 2.0) * 0.15,
        hair: d.pick(&hairs).cloned().unwrap_or_default(),
        beard: if body == Body::M && d.unit() < 0.5 {
            d.pick(&beards).cloned().unwrap_or_default()
        } else {
            String::new()
        },
        hair_colour: hair
            .map(str::to_string)
            .or_else(|| d.pick(&hair_colours).cloned())
            .unwrap_or_else(|| "#3b2618".into()),
        skin_colour: d.pick(&skin).cloned().unwrap_or_default(),
        eye_colour: String::new(),
    }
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

/// Dress one base at a time on the town's background thread.
fn build(
    root: PathBuf,
    spec: Arc<FolkSpec>,
    people: String,
    givers: Vec<Person>,
) -> Result<Built, String> {
    let started = std::time::Instant::now();
    let assets = crate::bodies::assets(&root);
    let mut out_givers = vec![];
    for ((race, body), mine) in by_base(&givers) {
        let mut clips: BTreeSet<String> = (mine.iter())
            .map(|p| spec.clip_of(&spec.givers[&p.id].pose))
            .collect();
        clips.remove("idle");
        let base = Base::find(&root, race, body).map_err(|e| e.to_string())?;
        let mut model = base.crowd_model().map_err(|e| e.to_string())?;
        bake_poses(&mut model, &assets, &clips)?;
        let mut wardrobe = Wardrobe::new(&base.garments(), Arc::new(model));
        for p in mine {
            let g = &spec.givers[&p.id];
            let seed = p.id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
            });
            let wear = wear_of(&spec, &g.wear, &mut Dice(seed), &g.colours);
            let mut m = wardrobe.dress(&wear).map_err(|e| e.to_string())?;
            let look = rolled_look(&base, body, seed, Some(&g.hair));
            character::dress(&mut m, &base, &look).map_err(|e| e.to_string())?;
            out_givers.push(BuiltGiver {
                id: p.id.clone(),
                model: m,
                face: character::face_weights(&base, &look),
                scale: base.scale(&look),
            });
        }
    }
    Ok(Built {
        people,
        givers: out_givers,
        seconds: started.elapsed().as_secs_f32(),
    })
}

/// Files the town's people need that are not there: the work clips' pack
/// and every garment a person wears, on each people's bases (both bodies).
/// The game does not start without them.
pub fn missing_files(root: &Path, spec: &FolkSpec) -> Vec<PathBuf> {
    let mut out = vec![];
    let pack = crate::bodies::assets(root).join(WORK_CLIPS);
    if !pack.is_file() {
        out.push(pack);
    }
    let wear: BTreeSet<&String> = spec.givers.values().flat_map(|g| g.wear.iter()).collect();
    let peoples: BTreeSet<&String> = spec.peoples.values().collect();
    for p in peoples {
        for b in ["f", "m"] {
            let dir = crate::bodies::metahumans(root)
                .join("peoples")
                .join(format!("{p}-{b}"))
                .join("garments");
            for g in &wear {
                for ext in ["glb", "json"] {
                    let f = dir.join(format!("{g}.{ext}"));
                    if !f.is_file() {
                        out.push(f);
                    }
                }
            }
        }
    }
    out
}

/// The towns' people with a function, in the world.
pub struct Folk {
    root: PathBuf,
    spec: Arc<FolkSpec>,
    book: Arc<QuestBook>,
    /// Dressed models of the people with a function, per town drawn.
    giver_models: BTreeMap<String, Vec<BuiltGiver>>,
    /// Towns whose people are being dressed (on a thread).
    building: BTreeMap<String, Receiver<Result<Built, String>>>,
    waiting: Vec<Waiting>,
    /// People on their way to their posts.
    coming: Vec<Coming>,
    givers: Vec<Giver>,
    /// Towns whose watch was handed out (once: the guards stay with the
    /// host, asleep while nobody is near), and watches not yet taken.
    watched: BTreeSet<String>,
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
            giver_models: BTreeMap::new(),
            building: BTreeMap::new(),
            waiting: vec![],
            coming: vec![],
            givers: vec![],
            watched: BTreeSet::new(),
            new_watches: vec![],
            dressed_s: BTreeMap::new(),
        })
    }

    pub fn spec(&self) -> &FolkSpec {
        &self.spec
    }

    /// A town was drawn: its people with a function stand at their posts as
    /// soon as they are dressed. A town with nobody in it dresses nothing.
    pub fn town_drawn(&mut self, place: &str, planned: Arc<Planned>) -> Result<(), String> {
        if let Some(w) = self.spec.watch.get(place) {
            if self.watched.insert(place.to_string()) {
                let taken: Vec<[f64; 2]> = (self.book.people_of(place))
                    .filter_map(|p| post_spot(&planned.plan, &p.post))
                    .map(|s| [s[0], s[1]])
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
        if self.book.people_of(place).next().is_none() {
            return Ok(());
        }
        let culture = planned.plan.culture.name.clone();
        let people = self
            .spec
            .peoples
            .get(&culture)
            .cloned()
            .ok_or_else(|| format!("townsfolk.json: unknown culture {culture} ({place})"))?;
        // Only this town's people are dressed: each is a full character
        // (about half a gigabyte while dressed), and a people's towns hold
        // a dozen and more of them between vendors and quest givers.
        if !self.giver_models.contains_key(place) && !self.building.contains_key(place) {
            let (tx, rx) = channel();
            let (root, spec) = (self.root.clone(), self.spec.clone());
            let givers: Vec<Person> = self.book.people_of(place).cloned().collect();
            let who = people.clone();
            engine::parallel::spawn_background(format!("townsfolk {people}"), move || {
                let _ = tx.send(build(root, spec, who, givers));
            })
            .map_err(|e| e.to_string())?;
            self.building.insert(place.to_string(), rx);
        }
        self.waiting.push(Waiting {
            place: place.to_string(),
            planned,
        });
        Ok(())
    }

    /// Takes in people dressed meanwhile and stands those of waiting towns
    /// at their posts, one a frame.
    pub fn tick(
        &mut self,
        world: &mut World,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> EngineResult<()> {
        let mut done = vec![];
        for (p, rx) in &self.building {
            match rx.try_recv() {
                Ok(r) => done.push((p.clone(), r)),
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(_) => done.push((
                    p.clone(),
                    Err(format!("dressing the {p} townsfolk stopped")),
                )),
            }
        }
        for (place, r) in done {
            self.building.remove(&place);
            let built = r.map_err(EngineError::InvalidValue)?;
            self.dressed_s.insert(built.people.clone(), built.seconds);
            self.giver_models.insert(place, built.givers);
        }
        let mut i = 0;
        while i < self.waiting.len() {
            if self.giver_models.contains_key(&self.waiting[i].place) {
                let w = self.waiting.remove(i);
                self.put_out(w, ground)?;
            } else {
                i += 1;
            }
        }
        // One person a frame: each is a full character.
        if let Some(c) = self.coming.pop() {
            self.stand_giver(world, c)?;
        }
        Ok(())
    }

    /// Puts a quest person at their post.
    fn stand_giver(&mut self, world: &mut World, c: Coming) -> EngineResult<()> {
        let p = &c.person;
        let models = self.giver_models.get(&c.town);
        let g = models
            .and_then(|m| m.iter().find(|g| g.id == p.id))
            .ok_or_else(|| EngineError::InvalidValue(format!("{} was not dressed", p.id)))?;
        let feet = c.feet;
        let e = world.spawn_animated(
            g.model.clone(),
            Place::new(feet.x, feet.y, feet.z)
                .with_yaw_deg(c.yaw_deg)
                .with_scale(g.scale),
        )?;
        for (m, wgt) in &g.face {
            world.set_morph_weight(e, m, *wgt)?;
        }
        let clip = self.spec.clip_of(&self.spec.givers[&p.id].pose);
        world.play_animation(e, &clip)?;
        world.set_label(
            e,
            Label::new(p.name.clone())
                .size(15.0)
                .color(rgb(240, 222, 180)),
        )?;
        self.givers.push(Giver {
            id: p.id.clone(),
            name: p.name.clone(),
            entity: e,
            feet,
            yaw_deg: c.yaw_deg,
            town: c.town,
        });
        Ok(())
    }

    /// The town's people with a function go to their posts.
    fn put_out(&mut self, w: Waiting, ground: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
        let plan = &w.planned.plan;
        let people: Vec<Person> = self.book.people_of(&w.place).cloned().collect();
        for p in people {
            let StandingPost { spot, deck } = resolve_post(plan, &p.post).ok_or_else(|| {
                EngineError::InvalidValue(format!(
                    "quests.json: {} stands at the {} of {}, which has none",
                    p.id, p.post, w.place
                ))
            })?;
            let (x, z) = (spot[0] as f32, spot[1] as f32);
            let y = if let Some(n) = deck {
                crate::pineward::keeper_height(plan, n, ground).ok_or_else(|| {
                    EngineError::InvalidValue(format!("Pineward post {n} has no floor"))
                })?
            } else {
                let ground = ground(x, z);
                plan.harbour
                    .as_ref()
                    .and_then(|h| h.floor(x.into(), z.into()))
                    .map_or(ground, |y| ground.max(y as f32))
            };
            self.coming.push(Coming {
                person: p,
                town: w.place.clone(),
                feet: Vec3::new(x, y, z),
                yaw_deg: plan_yaw_deg(spot[2]),
            });
        }
        Ok(())
    }

    /// A town was taken out of the world (everyone went far): its people
    /// go too. They come back with the town.
    pub fn town_gone(&mut self, world: &mut World, place: &str) {
        self.waiting.retain(|w| w.place != place);
        self.coming.retain(|c| c.town != place);
        for g in self.givers.iter().filter(|g| g.town == place) {
            world.despawn(g.entity);
        }
        self.givers.retain(|g| g.town != place);
        // Their dressed models go too; the town dresses them again when it comes back.
        self.giver_models.remove(place);
    }

    /// Town watches whose posts were found since the last call: the host
    /// puts their guards in the world (main.rs).
    pub fn take_watches(&mut self) -> Vec<NewWatch> {
        std::mem::take(&mut self.new_watches)
    }

    /// The people with a function standing in the world.
    pub fn givers(&self) -> &[Giver] {
        &self.givers
    }

    /// The towns whose people stand in the world.
    pub fn towns(&self) -> BTreeSet<&str> {
        self.givers.iter().map(|g| g.town.as_str()).collect()
    }

    /// True while a people's persons are being dressed.
    pub fn dressing(&self) -> bool {
        !self.building.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_areas::world::WorldMap;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn pineward_merchants_share_a_town_but_keep_their_own_bases() {
        let file: solvane_rules::quests::QuestFile =
            crate::data_file::read_json(&root().join("../data/world/veridia/quests.json")).unwrap();
        let spec = FolkSpec::load(&root()).unwrap();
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
        let data = root().join("../data");
        let area = crate::land::game_area().unwrap();
        let land = crate::land::game_continent(&data, area, 8.0).unwrap();
        crate::towns::MapTowns::new(Arc::new(land))
    }

    #[test]
    #[ignore = "slow: plans every town with people on the real land"]
    fn every_quest_person_has_a_look_and_a_post_in_their_town() {
        let spec = FolkSpec::load(&root()).unwrap();
        let rules = solvane_rules::Rules::load(root().join("../data")).unwrap();
        let book =
            QuestBook::load(root().join("../data/world/veridia/quests.json"), &rules).unwrap();
        spec.check_givers(&book).unwrap();
        let map = WorldMap::load(&root().join("../data"), "veridia").unwrap();
        let towns = game_towns();
        let names: BTreeSet<String> = book.all_people().map(|p| p.town.clone()).collect();
        let mut missing = vec![];
        for town in names {
            let place = map
                .places
                .iter()
                .find(|p| p.id == town)
                .expect("a map place");
            let culture = place.culture.clone().unwrap_or_default();
            assert!(spec.peoples.contains_key(&culture), "{town}: {culture}");
            let planned = towns.plan_of(&town).expect("the game plans the town");
            let mut stood: Vec<(&str, [f64; 3])> = vec![];
            for p in book.people_of(&town) {
                match post_spot(&planned.plan, &p.post) {
                    None => missing.push(format!("{} has no {} in {town}", p.id, p.post)),
                    Some(s) => {
                        for (o, t) in &stood {
                            let d = (s[0] - t[0]).hypot(s[1] - t[1]);
                            assert!(d >= 1.5, "{} stands {d:.1} m from {o} in {town}", p.id);
                        }
                        stood.push((p.id.as_str(), s));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "{}", missing.join("; "));
    }
    /// Every town watch names a guard of the town's own faction and finds
    /// all its posts in the town's plan; guards stand apart, in the town.
    #[test]
    #[ignore = "slow"]
    fn every_town_watch_finds_its_posts() {
        let spec = FolkSpec::load(&root()).unwrap();
        let rules = solvane_rules::Rules::load(root().join("../data")).unwrap();
        let map = WorldMap::load(&root().join("../data"), "veridia").unwrap();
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
                QuestBook::load(root().join("../data/world/veridia/quests.json"), &rules).unwrap();
            let taken: Vec<[f64; 2]> = (book.people_of(town))
                .filter_map(|p| post_spot(&plan, &p.post))
                .map(|s| [s[0], s[1]])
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
            for (i, (a, _)) in posts.iter().enumerate() {
                assert!((a[0] - centre[0]).hypot(a[1] - centre[1]) < radius);
                if let Some(ar) = plan.fortress.as_ref().and_then(|f| f.arena.as_ref()) {
                    let rim = ar.floor + ar.tiers as f64 * ar.tread;
                    assert!(
                        (a[0] - ar.x).hypot(a[1] - ar.z) > rim + 1.0,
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
                        (a[0] - t[0]).hypot(a[1] - t[1]) >= 3.0,
                        "{town}: a guard on a quest person's post"
                    );
                }
                for (b, _) in &posts[i + 1..] {
                    assert!(
                        (a[0] - b[0]).hypot(a[1] - b[1]) > 1.5,
                        "{town}: guards on top of each other"
                    );
                }
            }
        }
    }
}

