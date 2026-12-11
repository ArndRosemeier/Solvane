//! The people of the towns: Engine's `settlement::life` says who lives in a
//! town and where each is at every hour, Engine's `Townsfolk` draws them; this
//! dresses them (`data/townsfolk.json`): the town's people's MetaHuman bases
//! with the work clips (RBStudio, `assets/rbstudio/clips.pack`) and a few
//! Mixamo ones baked on, in garments of the role their job wears, a crowd
//! per dressed look. It also stands the quests' named people
//! (`data/world/<world>/quests.json`) at their posts.
//!
//! Dressing a people's looks takes seconds (clips baked onto two bodies,
//! garments bound), so it runs on a thread when the first town of that people
//! is drawn; the town's folk appear once their looks are ready.
//!
//! No stand-ins: a missing base, garment, clip or post is an error that names it.

use crate::character::{self, Base, Dice};
use crate::clipbake;
use crate::cliplib;
use crate::items_look::ItemLooks;
use crate::musicians::{self, Band, Instrument, MusicSpec, PlayerModel};
use crate::outfit::{Wardrobe, Wear};
use crate::towns::Planned;
use actors_core::ClipLibraryClips;
use engine::prelude::*;
use engine::settlement::interior::{plan_interior, InteriorFloor, InteriorSpotKind, InteriorUse};
use engine::settlement::life::{pose, Job, TownLife};
use engine::settlement::town::{BuildingKind, FixtureKind, TownPlan};
use engine::townsfolk::plan_yaw_deg;
use serde::Deserialize;
use solvane_rules::quests::{Person, QuestBook};
use solvane_rules::save::{Body, Look};
use solvane_song::Music;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

/// The work clips' pack, under `assets/`.
pub const WORK_CLIPS: &str = "rbstudio/clips.pack";

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Near {
    pub metres: f32,
    pub per_look: usize,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Role {
    pub jobs: Vec<String>,
    pub variants: usize,
    /// Outfits (garment ids); variant `v` wears `wear[v % len]`.
    pub wear: Vec<Vec<String>>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct GiverLook {
    pub wear: Vec<String>,
    #[serde(default)]
    pub colours: BTreeMap<String, String>,
    /// Hair colour (sRGB hex).
    pub hair: String,
    /// A life pose (`data/townsfolk.json` poses) or "idle".
    pub pose: String,
}

/// `data/townsfolk.json`.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FolkSpec {
    #[serde(default)]
    pub note: String,
    pub share: f64,
    pub walk_mps: f32,
    pub near: Near,
    pub far_m: f32,
    /// The map's culture -> the people whose bases dress its folk.
    pub peoples: BTreeMap<String, String>,
    pub roles: BTreeMap<String, Role>,
    pub colours: BTreeMap<String, Vec<String>>,
    pub poses: BTreeMap<String, String>,
    pub givers: BTreeMap<String, GiverLook>,
    /// The towns' bands (musicians.rs).
    pub musicians: MusicSpec,
}

impl FolkSpec {
    pub fn load(root: &Path) -> Result<FolkSpec, String> {
        let path = root.join("../data/townsfolk.json");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let spec: FolkSpec =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        spec.check()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(spec)
    }

    /// Every job has a role, every life pose a clip, every role an outfit.
    pub fn check(&self) -> Result<(), String> {
        if !(self.share > 0.0 && self.share <= 1.0) {
            return Err(format!("share {} is not in (0, 1]", self.share));
        }
        for job in Job::ALL {
            let n = (self.roles.values())
                .filter(|r| r.jobs.iter().any(|j| j == job.key()))
                .count();
            if n != 1 {
                return Err(format!("job {} is in {n} roles (must be one)", job.key()));
            }
        }
        for (name, r) in &self.roles {
            if r.variants == 0 || r.wear.is_empty() || r.wear.iter().any(|w| w.is_empty()) {
                return Err(format!("role {name}: needs variants and outfits"));
            }
            for j in &r.jobs {
                if !Job::ALL.iter().any(|x| x.key() == j) {
                    return Err(format!("role {name}: no job {j}"));
                }
            }
        }
        for p in pose::ALL {
            if p != pose::IDLE && !self.poses.contains_key(p) {
                return Err(format!("no clip for the pose {p}"));
            }
        }
        for p in self.poses.keys() {
            if !pose::ALL.contains(&p.as_str()) {
                return Err(format!("poses: {p} is not one of Engine's life poses"));
            }
        }
        for (id, g) in &self.givers {
            if g.pose != "idle" && !self.poses.contains_key(&g.pose) {
                return Err(format!("giver {id}: no pose {}", g.pose));
            }
        }
        Ok(())
    }

    /// The role a job wears.
    pub fn role_of(&self, job: Job) -> &str {
        (self.roles.iter())
            .find(|(_, r)| r.jobs.iter().any(|j| j == job.key()))
            .map(|(k, _)| k.as_str())
            .expect("checked: every job has a role")
    }

    /// The clip a pose plays ("idle": the body's own).
    pub fn clip_of(&self, p: &str) -> String {
        if p == pose::IDLE {
            return "idle".into();
        }
        self.poses.get(p).cloned().unwrap_or_else(|| p.to_string())
    }

    /// Every quest person has a look, and every look a person.
    pub fn check_givers(&self, book: &QuestBook) -> Result<(), String> {
        for p in book.all_people() {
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
    post_spot_raw(plan, post).map(|s| clear_spot(plan, s))
}

/// Where a band of `n` stands `aside` metres beside a post: the nearest
/// spot where every player (`musicians::standing`) and the listeners' place
/// before them are off fixtures and out of houses, facing as the post does.
pub fn band_spot(
    plan: &TownPlan,
    post: &str,
    aside: f64,
    n: usize,
    spacing: f32,
) -> Option<[f64; 3]> {
    let s = post_spot_raw(plan, post)?;
    let (sx, sz) = (-s[2].sin(), s[2].cos());
    let want = [s[0] + sx * aside, s[1] + sz * aside, s[2]];
    let free = |x: f64, z: f64| {
        // A stall is wider than a well: keep well off every fixture.
        let off_fixtures = (plan.fixtures.iter()).all(|f| (f.x - x).hypot(f.z - z) >= 2.6);
        let off_houses = plan.buildings.iter().all(|b| {
            let (dx, dz) = (x - b.cx, z - b.cz);
            let (c, s) = (b.angle.cos(), b.angle.sin());
            let (u, v) = (dx * c + dz * s, -dx * s + dz * c);
            u.abs() > b.hu + 0.8 || v.abs() > b.hv + 0.8
        });
        off_fixtures && off_houses
    };
    let ok = |x: f64, z: f64| {
        let (fx, fz) = (want[2].cos(), want[2].sin());
        musicians::standing([x, z, want[2]], n, spacing)
            .iter()
            .all(|(px, pz, _)| free(*px as f64, *pz as f64))
            && free(x + fx * 3.0, z + fz * 3.0)
    };
    for ring in 0..=10 {
        let r = ring as f64;
        let steps = if ring == 0 { 1 } else { 16 };
        for k in 0..steps {
            let a = k as f64 / steps as f64 * std::f64::consts::TAU;
            let (x, z) = (want[0] + r * a.cos(), want[1] + r * a.sin());
            if ok(x, z) {
                return Some([x, z, want[2]]);
            }
        }
    }
    None
}

/// Where a band of `n` plays inside the town's inn, if it stands open and
/// has a place for a bard: the first by the hearth (the room's `Play`
/// spot), the others on free floor beside, `spacing` apart, clear of the
/// seats and of the keeper's ways to the tables, all facing the room.
/// Feet in the world and the yaw (degrees) of each.
pub fn band_inside(plan: &TownPlan, n: usize, spacing: f32) -> Option<Vec<(Vec3, f32)>> {
    let b = crate::towns::open_buildings(plan).find(|b| b.kind == BuildingKind::Inn)?;
    let room = plan_interior(b, InteriorUse::Own);
    let play = (room.spots.iter())
        .find(|s| s.storey == 0 && s.kind == InteriorSpotKind::Play)
        .copied()?;
    let floor = InteriorFloor::new(&room, 0);
    let g = room.storeys[0];
    let mid = [(g.a0 + g.a1) / 2.0, (g.b0 + g.b1) / 2.0];
    let seg = |p: [f64; 2], a: [f64; 2], c: [f64; 2]| {
        let (vx, vz) = (c[0] - a[0], c[1] - a[1]);
        let t = (((p[0] - a[0]) * vx + (p[1] - a[1]) * vz) / (vx * vx + vz * vz).max(1e-9))
            .clamp(0.0, 1.0);
        (p[0] - a[0] - vx * t).hypot(p[1] - a[1] - vz * t)
    };
    // Room for a body with an instrument, away from where others sit,
    // stand and walk.
    let ok = |a: f64, bb: f64| {
        (0..8).all(|k| {
            let t = k as f64 * std::f64::consts::FRAC_PI_4;
            floor.free(a + 0.25 * t.cos(), bb + 0.25 * t.sin())
        }) && (room.spots.iter()).all(|s| {
            s.storey != 0 || s.kind == InteriorSpotKind::Play || (s.a - a).hypot(s.b - bb) >= 0.9
        }) && (room.routes.iter().filter(|r| r.storey == 0))
            .all(|r| r.points.windows(2).all(|w| seg([a, bb], w[0], w[1]) >= 0.6))
    };
    let mut free: Vec<[f64; 2]> = vec![];
    let reach = 4.0;
    let steps = (reach / 0.2) as i64;
    for i in -steps..=steps {
        for j in -steps..=steps {
            let (a, bb) = (play.a + i as f64 * 0.2, play.b + j as f64 * 0.2);
            if (a - play.a).hypot(bb - play.b) <= reach && ok(a, bb) {
                free.push([a, bb]);
            }
        }
    }
    free.sort_by(|p, q| {
        (p[0] - play.a)
            .hypot(p[1] - play.b)
            .total_cmp(&(q[0] - play.a).hypot(q[1] - play.b))
    });
    let mut at: Vec<[f64; 2]> = vec![];
    for p in free {
        if at.len() < n && (at.iter()).all(|q| (p[0] - q[0]).hypot(p[1] - q[1]) >= spacing as f64) {
            at.push(p);
        }
    }
    if at.len() < n {
        return None;
    }
    let (ux, uz) = (b.angle.cos(), b.angle.sin());
    Some(
        at.into_iter()
            .map(|[a, bb]| {
                // Facing the middle of the room.
                let (da, db) = (mid[0] - a, mid[1] - bb);
                let (dx, dz) = (ux * da + b.vx * db, uz * da + b.vz * db);
                (
                    crate::towns::in_building(b, a, g.y, bb),
                    (dx.atan2(dz)).to_degrees() as f32,
                )
            })
            .collect(),
    )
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

fn post_spot_raw(plan: &TownPlan, post: &str) -> Option<[f64; 3]> {
    let c = plan.centre;
    let near_centre = |x: f64, z: f64| (x - c[0]).hypot(z - c[1]);
    let building = |kind: BuildingKind| {
        let b = (plan.buildings.iter())
            .filter(|b| b.kind == kind)
            .min_by(|a, b| near_centre(a.cx, a.cz).total_cmp(&near_centre(b.cx, b.cz)))?;
        // Out before the door, a little to its side, facing the street.
        let [x, z, yaw] = b.door;
        let (side_x, side_z) = (-yaw.sin(), yaw.cos());
        Some([
            x + yaw.cos() * 1.2 + side_x * 1.4,
            z + yaw.sin() * 1.2 + side_z * 1.4,
            yaw,
        ])
    };
    let fixture = |kind: FixtureKind| {
        let f = (plan.fixtures.iter())
            .filter(|f| f.kind == kind)
            .min_by(|a, b| near_centre(a.x, a.z).total_cmp(&near_centre(b.x, b.z)))?;
        // Beside it, facing away from it (towards whoever comes to talk).
        let (dx, dz) = (f.yaw.cos(), f.yaw.sin());
        Some([f.x - dz * 1.5, f.z + dx * 1.5, f.yaw + std::f64::consts::PI])
    };
    match post {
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
        "market" => {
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
            let g = plan.wall.as_ref()?.gates.first()?;
            // Inside the gate, at the road's side, facing the road.
            let (dx, dz) = (g.angle.cos(), g.angle.sin());
            let (x, z) = (g.x - dx * 5.0 - dz * 2.6, g.z - dz * 5.0 + dx * 2.6);
            Some([x, z, (dx).atan2(-dz)])
        }
        _ => None,
    }
}

/// One dressed look as the thread made it.
struct BuiltLook {
    role: String,
    body: Body,
    variant: usize,
    /// Ready to add: its far model is simplified on the dressing thread.
    look: PersonLook,
}

struct BuiltGiver {
    id: String,
    model: AnimatedModel,
    face: Vec<(String, f32)>,
    scale: f32,
}

struct Built {
    people: String,
    looks: Vec<BuiltLook>,
    givers: Vec<BuiltGiver>,
    /// The band's players, in `musicians.players` order.
    musicians: Vec<BuiltGiver>,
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

/// A drawn town waiting for its people's looks and its day plan.
struct Waiting {
    place: String,
    people: String,
    planned: Arc<Planned>,
    /// Who lives there and the streets they walk, from its own thread.
    life: Receiver<TownLife>,
    ready: Option<TownLife>,
}

/// A quest person about to be put at their post (one a frame).
struct Coming {
    person: Person,
    people: String,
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

/// Dresses every look of `people` and its quest persons (on a thread).
fn build(
    root: PathBuf,
    spec: Arc<FolkSpec>,
    people: String,
    givers: Vec<Person>,
    instruments: Instruments,
) -> Result<Built, String> {
    let started = std::time::Instant::now();
    let assets = crate::bodies::assets(&root);
    let mut clips: BTreeSet<String> = spec.poses.values().cloned().collect();
    // The musicians' own: putting the instrument down, resting.
    clips.insert(spec.musicians.handling.clip.clone());
    clips.extend(
        spec.musicians
            .bands
            .iter()
            .flat_map(|b| b.rest_clips.iter().cloned()),
    );
    clips.remove("idle");
    let mut looks = vec![];
    let mut out_givers = vec![];
    let mut players: Vec<Option<BuiltGiver>> =
        spec.musicians.players.iter().map(|_| None).collect();
    for body in [Body::F, Body::M] {
        let base = Base::find(&root, &people, body).map_err(|e| e.to_string())?;
        let path = base.dir.join(&base.file);
        let mut model = AnimatedModel::load_with(&path, &base.dir, &EngineLimits::default())
            .map_err(|e| e.to_string())?;
        bake_poses(&mut model, &assets, &clips)?;
        let mut wardrobe = Wardrobe::new(&base.garments(), Arc::new(model));
        let mut n = 0u64;
        for (role, r) in &spec.roles {
            for v in 0..r.variants {
                n += 1;
                let seed = crate::character::Dice(
                    (people.len() as u64) << 40
                        ^ (body == Body::M) as u64
                        ^ n.wrapping_mul(0x9E37_79B9),
                )
                .roll();
                let mut pick = Dice(seed ^ 0xc0105);
                let wear = wear_of(
                    &spec,
                    &r.wear[v % r.wear.len()],
                    &mut pick,
                    &BTreeMap::new(),
                );
                let mut m = wardrobe.dress(&wear).map_err(|e| e.to_string())?;
                let look = rolled_look(&base, body, seed, None);
                character::dress(&mut m, &base, &look).map_err(|e| e.to_string())?;
                let mut look = PersonLook::new(Arc::new(m), "idle", "walk")
                    .walk_speed(spec.walk_mps)
                    .near(spec.near.metres, spec.near.per_look)
                    .far(spec.far_m);
                for p in spec.poses.keys() {
                    look = look.pose(p.clone(), spec.clip_of(p));
                }
                looks.push(BuiltLook {
                    role: role.clone(),
                    body,
                    variant: v,
                    look: look.prepare_far(),
                });
            }
        }
        for p in givers.iter().filter(|p| p.body == body.id()) {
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
        for (i, p) in spec.musicians.players.iter().enumerate() {
            if p.body != body.id() {
                continue;
            }
            let seed = Dice((people.len() as u64) << 32 ^ 0x5049_4550 ^ (i as u64) << 8).roll();
            let wear = wear_of(&spec, &p.wear, &mut Dice(seed), &p.colours);
            let mut m = wardrobe.dress(&wear).map_err(|e| e.to_string())?;
            let look = rolled_look(&base, body, seed, None);
            character::dress(&mut m, &base, &look).map_err(|e| e.to_string())?;
            // The arms' pose for each instrument this player holds.
            let scale = base.scale(&look);
            for kind in spec
                .musicians
                .bands
                .iter()
                .filter_map(|b| b.instruments.get(i))
            {
                if m.clips
                    .iter()
                    .any(|c| c.name == musicians::hold_clip_name(kind))
                {
                    continue;
                }
                let (hold, inst) = (&spec.musicians.holds[kind], &instruments[kind]);
                let posed = musicians::pose(&m, &inst.marks, hold, kind, scale)?;
                m.clips.push(musicians::hold_clip(&m, kind, &posed)?);
            }
            players[i] = Some(BuiltGiver {
                id: format!("musician {i}"),
                model: m,
                face: character::face_weights(&base, &look),
                scale,
            });
        }
    }
    Ok(Built {
        people,
        looks,
        givers: out_givers,
        musicians: players
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or("a musician has a body that is neither f nor m")?,
        seconds: started.elapsed().as_secs_f32(),
    })
}

/// A band of `people` dressed and its instruments, without a town (the
/// `musicians` calibration scene). The spec is `data/townsfolk.json` as read.
#[allow(clippy::type_complexity)]
pub fn band_models(
    root: &Path,
    people: &str,
) -> Result<(FolkSpec, Vec<PlayerModel>, Instruments), String> {
    let spec = FolkSpec::load(root)?;
    let music = Music::load(&root.join("../data/music.json"))?;
    spec.musicians.check(&music)?;
    let instruments = load_instruments(root, &spec.musicians)?;
    // Only the band: no roles to dress, no work clips to bake.
    let mut lean = spec.clone();
    lean.roles.clear();
    lean.poses.clear();
    let built = build(
        root.to_path_buf(),
        Arc::new(lean),
        people.to_string(),
        vec![],
        instruments.clone(),
    )?;
    let players = (built.musicians.into_iter())
        .map(|m| PlayerModel {
            model: Arc::new(m.model),
            face: m.face,
            scale: m.scale,
        })
        .collect();
    Ok((spec, players, instruments))
}

/// Files the townsfolk need that are not there: the work clips' pack and
/// every garment the roles and the named people wear, on each people's
/// bases (both bodies). The game does not start without them.
pub fn missing_files(root: &Path, spec: &FolkSpec) -> Vec<PathBuf> {
    let mut out = vec![];
    let pack = crate::bodies::assets(root).join(WORK_CLIPS);
    if !pack.is_file() {
        out.push(pack);
    }
    let mut wear: BTreeSet<&String> = spec
        .roles
        .values()
        .flat_map(|r| r.wear.iter().flatten())
        .collect();
    wear.extend(spec.givers.values().flat_map(|g| g.wear.iter()));
    wear.extend(spec.musicians.players.iter().flat_map(|p| p.wear.iter()));
    match instrument_files(root, &spec.musicians) {
        Ok(files) => out.extend(
            files
                .values()
                .map(|f| root.join(f))
                .filter(|f| !f.is_file()),
        ),
        Err(_) => out.push(root.join("../data/looks/items.json")),
    }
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

/// The bands' instruments by kind.
pub type Instruments = Arc<BTreeMap<String, Arc<Instrument>>>;

/// Loads every instrument the bands hold.
fn load_instruments(root: &Path, spec: &MusicSpec) -> Result<Instruments, String> {
    let mut out = BTreeMap::new();
    for (kind, file) in instrument_files(root, spec)? {
        let inst = Instrument::load(root, &file, &spec.holds[&kind]).map_err(|e| e.to_string())?;
        out.insert(kind, Arc::new(inst));
    }
    Ok(Arc::new(out))
}

/// The model file of every instrument the bands hold (from the game folder).
fn instrument_files(root: &Path, spec: &MusicSpec) -> Result<BTreeMap<String, String>, String> {
    let looks = ItemLooks::load(root.join("../data/looks/items.json"))?;
    spec.holds
        .keys()
        .map(|k| {
            let file = (looks.held_model(k, spec.tier))
                .or_else(|| looks.prop_model(k, spec.tier))
                .ok_or_else(|| format!("data/looks/items.json: no model for a {k}"))?;
            Ok((k.clone(), file))
        })
        .collect()
}

/// A band's place in a drawn town.
struct BandSite {
    town: String,
    people: String,
    /// Index into `musicians.bands`.
    band: usize,
    places: Vec<(Vec3, f32)>,
    out: Option<Band>,
    /// The day last decided, and who of the band comes that day.
    day: Option<(u64, Option<Vec<usize>>)>,
}

/// The towns' people and the quests' named people, in the world.
pub struct Folk {
    root: PathBuf,
    spec: Arc<FolkSpec>,
    book: Arc<QuestBook>,
    engine: Townsfolk,
    /// Looks ready, per people: (role, body, variant) -> look.
    looks: BTreeMap<String, BTreeMap<(String, Body, usize), LookId>>,
    /// Dressed looks on their way into the world, per people.
    #[allow(clippy::type_complexity)]
    adding: Vec<(
        String,
        Vec<BuiltLook>,
        BTreeMap<(String, Body, usize), LookId>,
    )>,
    /// Givers' models ready, per people.
    giver_models: BTreeMap<String, Vec<BuiltGiver>>,
    building: BTreeMap<String, Receiver<Result<Built, String>>>,
    waiting: Vec<Waiting>,
    /// Quest people on their way to their posts.
    coming: Vec<Coming>,
    towns: BTreeMap<String, LifeTownId>,
    givers: Vec<Giver>,
    /// Seconds each people's looks took to dress (for the verify report).
    pub dressed_s: BTreeMap<String, f32>,
    music: Arc<Music>,
    instruments: Instruments,
    /// The band's players ready, per people.
    players: BTreeMap<String, Vec<PlayerModel>>,
    bands: Vec<BandSite>,
}

impl Folk {
    /// `hour_s`: real seconds a game hour lasts (walks are timed by it).
    pub fn new(
        root: &Path,
        spec: FolkSpec,
        book: Arc<QuestBook>,
        hour_s: f64,
    ) -> Result<Folk, String> {
        spec.check_givers(&book)?;
        let music = Music::load(&root.join("../data/music.json"))?;
        spec.musicians
            .check(&music)
            .map_err(|e| format!("data/townsfolk.json: {e}"))?;
        Ok(Folk {
            music: Arc::new(music),
            instruments: load_instruments(root, &spec.musicians)?,
            players: BTreeMap::new(),
            bands: vec![],
            root: root.to_path_buf(),
            spec: Arc::new(spec),
            book,
            engine: Townsfolk::new(hour_s),
            looks: BTreeMap::new(),
            adding: vec![],
            giver_models: BTreeMap::new(),
            building: BTreeMap::new(),
            waiting: vec![],
            coming: vec![],
            towns: BTreeMap::new(),
            givers: vec![],
            dressed_s: BTreeMap::new(),
        })
    }

    pub fn spec(&self) -> &FolkSpec {
        &self.spec
    }

    /// A town was drawn: its folk come as soon as its people's looks are dressed.
    pub fn town_drawn(&mut self, place: &str, planned: Arc<Planned>) -> Result<(), String> {
        let culture = planned.plan.culture.name.clone();
        let people = self.spec.peoples.get(&culture).cloned().ok_or_else(|| {
            format!("townsfolk.json: no people dresses the folk of {culture} towns ({place})")
        })?;
        let adding = self.adding.iter().any(|a| a.0 == people);
        if !self.looks.contains_key(&people) && !self.building.contains_key(&people) && !adding {
            let (tx, rx) = channel();
            let (root, spec) = (self.root.clone(), self.spec.clone());
            let givers: Vec<Person> = (self.book.all_people())
                .filter(|p| p.people == people)
                .cloned()
                .collect();
            let who = people.clone();
            let instruments = self.instruments.clone();
            std::thread::Builder::new()
                .name(format!("townsfolk {people}"))
                .spawn(move || {
                    let _ = tx.send(build(root, spec, who, givers, instruments));
                })
                .map_err(|e| e.to_string())?;
            self.building.insert(people.clone(), rx);
        }
        // Who lives in the town, the streets as ways and its open rooms:
        // planned beside the game, never in a frame.
        let (tx, life) = channel();
        let (plan, share) = (planned.clone(), self.spec.share);
        std::thread::Builder::new()
            .name(format!("town life {place}"))
            .spawn(move || {
                engine::parallel::background_thread();
                let mut life = TownLife::new(&plan.plan, plan.plan.seed, share);
                // Open buildings are drawn with their insides: the people
                // who go in are seen at their places.
                life.open_rooms(&plan.plan);
                let _ = tx.send(life);
            })
            .map_err(|e| e.to_string())?;
        self.waiting.push(Waiting {
            place: place.to_string(),
            people,
            planned,
            life,
            ready: None,
        });
        Ok(())
    }

    /// Takes in looks dressed meanwhile, puts waiting towns' folk out and
    /// moves everyone to where `hours` (game hours since day 0) has them.
    pub fn tick(
        &mut self,
        world: &mut World,
        hours: f64,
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
        for (p, r) in done {
            self.building.remove(&p);
            let built = r.map_err(EngineError::InvalidValue)?;
            self.take(built)?;
        }
        self.add_looks(world)?;
        let mut i = 0;
        while i < self.waiting.len() {
            let w = &mut self.waiting[i];
            if w.ready.is_none() {
                match w.life.try_recv() {
                    Ok(life) => w.ready = Some(life),
                    Err(std::sync::mpsc::TryRecvError::Empty) => {}
                    Err(_) => {
                        return Err(EngineError::InvalidValue(format!(
                            "planning the people of {} stopped",
                            w.place
                        )))
                    }
                }
            }
            if w.ready.is_some() && self.looks.contains_key(&w.people) {
                let w = self.waiting.remove(i);
                self.put_out(world, w, ground)?;
            } else {
                i += 1;
            }
        }
        // One quest person a frame: each is a full character.
        if let Some(c) = self.coming.pop() {
            self.stand_giver(world, c)?;
        }
        self.engine.tick(world, hours, ground)
    }

    /// Adds one dressed look to the world a frame (each is a crowd); a
    /// people whose looks are all in is ready for its towns.
    fn add_looks(&mut self, world: &mut World) -> EngineResult<()> {
        let Some((_, waiting, ids)) = self.adding.first_mut() else {
            return Ok(());
        };
        if let Some(l) = waiting.pop() {
            let id = self.engine.add_look(world, l.look)?;
            ids.insert((l.role, l.body, l.variant), id);
        }
        if waiting.is_empty() {
            let (people, _, ids) = self.adding.remove(0);
            self.looks.insert(people, ids);
        }
        Ok(())
    }

    fn take(&mut self, built: Built) -> EngineResult<String> {
        // The looks go to the world one a frame (`add_looks`); the town's
        // people come out once all are in.
        self.adding
            .push((built.people.clone(), built.looks, BTreeMap::new()));
        self.dressed_s.insert(built.people.clone(), built.seconds);
        self.giver_models.insert(built.people.clone(), built.givers);
        self.players.insert(
            built.people.clone(),
            (built.musicians.into_iter())
                .map(|m| PlayerModel {
                    model: Arc::new(m.model),
                    face: m.face,
                    scale: m.scale,
                })
                .collect(),
        );
        Ok(built.people)
    }

    /// Puts a quest person at their post.
    fn stand_giver(&mut self, world: &mut World, c: Coming) -> EngineResult<()> {
        let p = &c.person;
        let models = self.giver_models.get(&c.people);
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

    fn put_out(
        &mut self,
        world: &mut World,
        w: Waiting,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> EngineResult<()> {
        let plan = &w.planned.plan;
        let life = w.ready.expect("put out once its life is planned");
        let ids = &self.looks[&w.people];
        let looks = (life.residents.iter())
            .map(|r| {
                let role = self.spec.role_of(r.job).to_string();
                let body = if r.female { Body::F } else { Body::M };
                let v = r.seed as usize % self.spec.roles[&role].variants;
                ids.get(&(role.clone(), body, v)).copied().ok_or_else(|| {
                    EngineError::InvalidValue(format!("no {role} look for {}", body.id()))
                })
            })
            .collect::<EngineResult<Vec<_>>>()?;
        let id = self.engine.add_town(world, life, looks)?;
        self.towns.insert(w.place.clone(), id);
        // The quest persons of this town at their posts.
        let people: Vec<Person> = self.book.people_of(&w.place).cloned().collect();
        for p in people {
            let spot = post_spot(plan, &p.post).ok_or_else(|| {
                EngineError::InvalidValue(format!(
                    "quests.json: {} stands at the {} of {}, which has none",
                    p.id, p.post, w.place
                ))
            })?;
            let (x, z) = (spot[0] as f32, spot[1] as f32);
            self.coming.push(Coming {
                person: p,
                people: w.people.clone(),
                town: w.place.clone(),
                feet: Vec3::new(x, ground(x, z), z),
                yaw_deg: plan_yaw_deg(spot[2]),
            });
        }
        // Where the town's band plays: each band whose post the town has.
        let m = &self.spec.musicians;
        for (i, b) in m.bands.iter().enumerate() {
            let n = b.size();
            // By the hearth where the house stands open, else before it.
            let inside = (b.inside)
                .then(|| band_inside(plan, n, m.spacing_inside_m))
                .flatten();
            if let Some(places) = inside {
                self.bands.push(BandSite {
                    town: w.place.clone(),
                    people: w.people.clone(),
                    band: i,
                    places,
                    out: None,
                    day: None,
                });
                continue;
            }
            let Some(spot) = band_spot(plan, &b.post, b.aside_m as f64, n, m.spacing_m) else {
                crate::glog!(
                    "solvane: {} has no free place by its {} for a band",
                    w.place,
                    b.post
                );
                continue;
            };
            let places = musicians::standing(spot, n, m.spacing_m)
                .into_iter()
                .map(|(x, z, yaw)| (Vec3::new(x, ground(x, z), z), yaw))
                .collect();
            self.bands.push(BandSite {
                town: w.place.clone(),
                people: w.people.clone(),
                band: i,
                places,
                out: None,
                day: None,
            });
        }
        Ok(())
    }

    /// A town was taken out of the world (everyone went far): its folk,
    /// quest people and band go too. They come back with the town.
    pub fn town_gone(&mut self, world: &mut World, place: &str) {
        self.waiting.retain(|w| w.place != place);
        self.coming.retain(|c| c.town != place);
        if let Some(id) = self.towns.remove(place) {
            self.engine.remove_town(world, id);
        }
        for g in self.givers.iter().filter(|g| g.town == place) {
            world.despawn(g.entity);
        }
        self.givers.retain(|g| g.town != place);
        for site in self.bands.iter_mut().filter(|b| b.town == place) {
            if let Some(b) = site.out.take() {
                b.despawn(world);
            }
        }
        self.bands.retain(|b| b.town != place);
    }

    /// The bands: out in their hours on the days they come, playing pieces
    /// when someone is near (`ears`), gone after their hours once the
    /// instruments are down. `hour` is the hour of the day, `day` the
    /// world's day, `now` the world's seconds. `every_day`: every band
    /// comes whatever the day (the musicians demo). `level`: a factor on
    /// the bands' volume (the player's level over the effects bus they
    /// play on, see `main.rs`).
    #[allow(clippy::too_many_arguments)]
    pub fn tick_music(
        &mut self,
        world: &mut World,
        hour: f32,
        day: u64,
        now: f32,
        ears: Vec3,
        every_day: bool,
        level: f32,
    ) -> EngineResult<()> {
        let spec = &self.spec.musicians;
        let mut came = false;
        for site in &mut self.bands {
            let band = &spec.bands[site.band];
            let on = MusicSpec::plays_at(band, hour);
            if on && site.out.is_none() {
                if site.day.as_ref().is_none_or(|(d, _)| *d != day) {
                    let who = if every_day {
                        let all = musicians::BandSpec {
                            days: 1.0,
                            ..band.clone()
                        };
                        all.who(&site.town, day)
                    } else {
                        band.who(&site.town, day)
                    };
                    site.day = Some((day, who));
                }
                if let Some((_, Some(who))) = &site.day {
                    site.out = Some(Band::new(band, &site.town, now, who.clone()));
                }
            }
            let Some(b) = site.out.as_mut() else { continue };
            if !b.complete() {
                // One player a frame, over all towns: no frame carries a whole band.
                if !came {
                    let players = self.players.get(&site.people).ok_or_else(|| {
                        EngineError::InvalidValue(format!(
                            "the {} musicians were not dressed",
                            site.people
                        ))
                    })?;
                    b.add_next(world, spec, players, &self.instruments, &site.places)?;
                    came = true;
                }
                continue;
            }
            b.tick(world, spec, &self.music, now, ears, on, level)?;
            if !on && b.is_resting() {
                if let Some(b) = site.out.take() {
                    b.despawn(world);
                }
            }
        }
        Ok(())
    }

    /// The bands that are out now.
    pub fn bands(&self) -> impl Iterator<Item = &Band> {
        (self.bands.iter())
            .filter_map(|s| s.out.as_ref())
            .filter(|b| b.complete())
    }

    /// How much of a playing band is heard at `at`, 0 to 1, by the reach of
    /// the bands' sound (`music.pieces.world`). The background music makes
    /// way by this much (soundtrack.rs, `live`).
    pub fn band_heard(&self, at: Vec3) -> f32 {
        let heard = &self.music.pieces.world;
        (self.bands().filter(|b| b.is_playing()))
            .map(|b| {
                let far = (b.at().distance(at) - heard.near_m) / (heard.range_m - heard.near_m);
                1.0 - far.clamp(0.0, 1.0)
            })
            .fold(0.0, f32::max)
    }

    /// The quest persons standing in the world.
    pub fn givers(&self) -> &[Giver] {
        &self.givers
    }

    /// (people, drawn outdoors, walking) over every town.
    pub fn counts(&self) -> (usize, usize, usize) {
        self.engine.counts()
    }

    /// The towns whose folk are out.
    /// How many people are seen inside open buildings (at a seat in the
    /// inn, behind a counter, in a pew).
    pub fn seen_indoors(&self) -> usize {
        (self.towns.values())
            .flat_map(|t| self.engine.people(*t))
            .filter(|p| p.building.is_some() && !p.inside)
            .count()
    }

    pub fn towns(&self) -> impl Iterator<Item = &str> {
        self.towns.keys().map(String::as_str)
    }

    /// True while a people's looks are being dressed.
    pub fn dressing(&self) -> bool {
        !self.building.is_empty()
    }

    /// The engine's townsfolk (people's places and doings).
    pub fn engine(&self) -> &Townsfolk {
        &self.engine
    }

    /// The life id of a town's folk.
    pub fn town(&self, place: &str) -> Option<LifeTownId> {
        self.towns.get(place).copied()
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
    fn the_townsfolk_file_fits_engines_jobs_and_poses() {
        let spec = FolkSpec::load(&root()).expect("townsfolk.json loads");
        assert!(spec.roles.len() >= 3);
        assert_eq!(spec.role_of(Job::Guard), "guard");
    }

    #[test]
    fn every_quest_person_has_a_look_and_a_post_in_their_town() {
        let spec = FolkSpec::load(&root()).unwrap();
        let rules = solvane_rules::Rules::load(root().join("../data")).unwrap();
        let book =
            QuestBook::load(root().join("../data/world/veridia/quests.json"), &rules).unwrap();
        spec.check_givers(&book).unwrap();
        let map = WorldMap::load(&root().join("../data"), "veridia").unwrap();
        let flat = |_: f64, _: f64| 0.0;
        let towns: BTreeSet<String> = book.all_people().map(|p| p.town.clone()).collect();
        for town in towns {
            let place = map
                .places
                .iter()
                .find(|p| p.id == town)
                .expect("a map place");
            let culture = place.culture.clone().unwrap_or_default();
            assert!(spec.peoples.contains_key(&culture), "{town}: {culture}");
            let site = crate::towns::town_site(&map, place, &flat).expect("a town site");
            let plan = engine::settlement::town::plan_town(&site);
            for p in book.people_of(&town) {
                assert!(
                    post_spot(&plan, &p.post).is_some(),
                    "{} has no {} in {town}",
                    p.id,
                    p.post
                );
            }
            // An inn that stands open has room for the band by its hearth,
            // each player on free floor of their own.
            let m = &spec.musicians;
            let open_inn = crate::towns::open_buildings(&plan)
                .find(|b| b.kind == BuildingKind::Inn)
                .map(|b| plan_interior(b, InteriorUse::Own));
            if let Some(room) = open_inn {
                let bard = (room.spots.iter()).any(|s| s.kind == InteriorSpotKind::Play);
                let n = (m.bands.iter().filter(|b| b.inside))
                    .map(|b| b.size())
                    .max()
                    .unwrap_or(0);
                let places = band_inside(&plan, n, m.spacing_inside_m);
                assert_eq!(places.is_some(), bard, "{town}: the band by the hearth");
                for (i, a) in places.iter().flatten().enumerate() {
                    for b in places.iter().flatten().skip(i + 1) {
                        assert!(a.0.distance(b.0) >= m.spacing_inside_m - 0.01);
                    }
                }
            }
        }
    }
}
