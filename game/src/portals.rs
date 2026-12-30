//! Dungeon gates retain their live view. A long journey uses one local
//! material and a covered flight, with no view into a streaming town.
//! The host owns embassy crossings. Engine owns spell and cave crossings.

mod approach;
mod flight;
pub use flight::flight_shader;
mod journey;
mod step_in;
use solvane_base::flat;
use crate::host::{DoorEnd, DoorLook, Doorway, Event, TravelNode};
use crate::intent::PlayerId;
use crate::rng::hash_unit32 as hash;
use engine::glam::Vec2;
use engine::prelude::*;
use journey::Flight;
pub(crate) use journey::way_through;
pub use journey::REVEAL_S;
use serde::Deserialize;
use solvane_areas::world::WorldMap;
use solvane_rules::data::TravelNetwork;
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};
use std::path::Path;

/// How round the opening is: 2 is an ellipse, higher is fuller at the
/// shoulders and the sill (room for the feet).
/// The doorway outline (a superellipse power); a dungeon gate's rock is cut
/// to the same outline (`solvane_areas::dungeon`).
const SQUARENESS: f32 = solvane_areas::dungeon::DOOR_SQUARENESS;
/// Points round the opening's edge.
const EDGE_POINTS: usize = 72;

#[derive(Clone, Debug, Deserialize)]
pub struct PortalLooks {
    pub journeys: journey::Journeys,
    pub doorway: DoorwaySize,
    pub looks: Looks,
    pub nodes: NodeLooks,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DoorwaySize {
    pub width_m: f32,
    pub height_m: f32,
    /// How far the opening reaches below the sill (into uneven ground).
    pub sunk_m: f32,
    pub open_s: f32,
    pub close_s: f32,
    pub close_sound: String,
    /// A doorway's far side is drawn only while the player is this near
    /// (Engine `set_portal_view_distance`); farther away it shows `far`.
    pub view_m: f32,
    pub far: FarColours,
}

/// What each kind of doorway shows where its far side is not drawn.
#[derive(Clone, Debug, Deserialize)]
pub struct FarColours {
    pub ley: FarColour,
    pub grove: FarColour,
    pub cave: FarColour,
}

impl FarColours {
    fn of(&self, look: DoorLook) -> &FarColour {
        match look {
            DoorLook::Ley | DoorLook::Embassy => &self.ley,
            DoorLook::Grove => &self.grove,
            DoorLook::Cave => &self.cave,
        }
    }
}

/// An opening's colour from afar: sRGB at the middle and at the edge,
/// times `glow` (linear light; bloom from about 1).
#[derive(Clone, Debug, Deserialize)]
pub struct FarColour {
    pub centre: [u8; 3],
    pub edge: [u8; 3],
    pub glow: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Looks {
    pub ley: LeyLook,
    pub grove: GroveLook,
}

/// A wizard's doorway: rings of ley light, a turning lattice and crystal
/// shards orbiting outside it.
#[derive(Clone, Debug, Deserialize)]
pub struct LeyLook {
    pub fx: String,
    pub rim: [u8; 3],
    pub rim_glow: f32,
    pub core: [u8; 3],
    pub core_glow: f32,
    pub lattice: [u8; 3],
    pub lattice_glow: f32,
    pub zigs: usize,
    pub shards: usize,
    pub shard_m: f32,
    pub shard_glow: f32,
    pub turn_dps: f32,
}

/// A druid's doorway: a rim of twisted roots grown from the ground, one
/// bright vein of light inside it.
#[derive(Clone, Debug, Deserialize)]
pub struct GroveLook {
    pub fx: String,
    pub bark: [u8; 3],
    pub bark_light: [u8; 3],
    pub rim_m: f32,
    pub roots: usize,
    pub vein: [u8; 3],
    pub vein_glow: f32,
    pub turn_dps: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NodeLooks {
    pub way_spire: SpireLook,
    pub star_circle: CircleLook,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SpireLook {
    /// The arrival doorway stands this far south of the spire, facing it.
    pub door_m: f32,
    pub stone: [u8; 3],
    pub iron: [u8; 3],
    pub ley: [u8; 3],
    pub ley_glow: f32,
    pub crystal: [u8; 3],
    pub crystal_glow: f32,
    pub lamp: f32,
    /// Round steps: radius and height, from the bottom.
    pub plinth: Vec<[f32; 2]>,
    /// Square tiers of the tower: width and height, from the bottom.
    pub tiers: Vec<[f32; 2]>,
    /// Fallen blocks in the grass round it.
    pub fallen: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CircleLook {
    pub door_m: f32,
    pub stones: usize,
    pub ring_m: f32,
    pub stone_m: [f32; 2],
    pub disc_m: f32,
    pub disc: [u8; 3],
    pub star: [u8; 3],
    pub star_glow: f32,
    pub lamp: f32,
}

impl PortalLooks {
    pub fn load(path: &Path) -> Result<Self, String> {
        let looks: Self = solvane_base::files::read_json(path)?;
        looks.journeys.check()?;
        Ok(looks)
    }
}

fn col(c: [u8; 3]) -> Color {
    rgb(c[0], c[1], c[2])
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> Color {
    col(blend(a, b, t))
}

fn blend(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

/// The map's Way-Spires and Star-Circles as travel nodes: each with its
/// arrival doorway `door_m` south of it, facing the landmark.
pub fn travel_nodes(
    map: &WorldMap,
    rules: &Rules,
    looks: &PortalLooks,
    height: impl Fn(f32, f32) -> f32,
) -> Vec<TravelNode> {
    let travel = &rules.world.travel;
    map.places
        .iter()
        .filter_map(|p| {
            let (network, door_m, net) = match p.kind.as_str() {
                "way_spire" => (
                    TravelNetwork::WaySpires,
                    looks.nodes.way_spire.door_m,
                    &travel.way_spires,
                ),
                "star_circle" => (
                    TravelNetwork::StarCircles,
                    looks.nodes.star_circle.door_m,
                    &travel.star_circles,
                ),
                _ => return None,
            };
            let region = p.region.strip_prefix("the_").unwrap_or(&p.region);
            let (x, z) = (p.at[0], p.at[1] + door_m);
            Some(TravelNode {
                id: p.id.clone(),
                name: p.name.clone(),
                network,
                at: [p.at[0], p.at[1]],
                door: [x, height(x, z), z],
                // Faces north (-Z), towards the node.
                door_yaw: 180.0,
                broken: net.broken.iter().any(|b| b == region),
            })
        })
        .collect()
}

// ------------------------------------------------------------------ shapes

/// A point on the opening's edge, `t` radians round from the right, scaled.
fn edge(w: f32, h: f32, t: f32, scale: f32) -> Vec2 {
    let e = 2.0 / SQUARENESS;
    let (c, s) = (t.cos(), t.sin());
    Vec2::new(
        c.signum() * c.abs().powf(e) * w * 0.5 * scale,
        s.signum() * s.abs().powf(e) * h * 0.5 * scale,
    )
}

/// The outward direction of the edge at `t` (in the opening's plane).
fn edge_out(w: f32, h: f32, t: f32) -> Vec2 {
    let a = edge(w, h, t - 0.01, 1.0);
    let b = edge(w, h, t + 0.01, 1.0);
    let along = (b - a).normalize_or_zero();
    Vec2::new(along.y, -along.x)
}

/// The opening: a flat fan facing local +Z, its middle at the origin.
fn opening_mesh(w: f32, h: f32, far: &FarColour) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mid = m.add_point((0.0, 0.0, 0.0))?;
    m.set_point_color(mid, rgb(0, 0, 0))?;
    let ring: Vec<_> = (0..EDGE_POINTS)
        .map(|i| {
            let p = edge(w, h, i as f32 / EDGE_POINTS as f32 * TAU, 1.0);
            let id = m.add_point((p.x, p.y, 0.0))?;
            m.set_point_color(id, rgb(0, 0, 0))?;
            Ok(id)
        })
        .collect::<EngineResult<_>>()?;
    for i in 0..EDGE_POINTS {
        // Counter-clockwise seen from +Z: the front.
        m.add_triangle(mid, ring[i], ring[(i + 1) % EDGE_POINTS])?;
    }
    m.opening_colour(col(far.centre), col(far.edge), far.glow)
}

/// A quad whose front faces `out`, whatever order its corners come in.
fn quad_out(m: &mut Mesh, p: [Vec3; 4], c: [Color; 4], out: Vec3) -> EngineResult<()> {
    let n = (p[1] - p[0]).cross(p[2] - p[0]);
    let order = if n.dot(out) >= 0.0 {
        [0, 1, 2, 3]
    } else {
        [3, 2, 1, 0]
    };
    let mut ids = [None; 4];
    for (k, &i) in order.iter().enumerate() {
        let id = m.add_point(p[i])?;
        m.set_point_color(id, c[i])?;
        ids[k] = Some(id);
    }
    let [a, b, cc, d] = ids.map(|i| i.expect("set above"));
    m.add_quad(a, b, cc, d)
}

/// A tube along `path` with a radius per point (`closed`: joined round).
fn tube(
    m: &mut Mesh,
    path: &[Vec3],
    radii: &[f32],
    closed: bool,
    sides: usize,
    color: impl Fn(usize, usize) -> Color,
) -> EngineResult<()> {
    let n = path.len();
    let tangent = |i: usize| {
        let (a, b) = if closed {
            (path[(i + n - 1) % n], path[(i + 1) % n])
        } else {
            (path[i.saturating_sub(1)], path[(i + 1).min(n - 1)])
        };
        (b - a).normalize_or(Vec3::Y)
    };
    let rings: Vec<Vec<Vec3>> = (0..n)
        .map(|i| {
            let t = tangent(i);
            let up = if t.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
            let b = t.cross(up).normalize();
            let nn = b.cross(t);
            (0..sides)
                .map(|j| {
                    let a = j as f32 / sides as f32 * TAU;
                    path[i] + (nn * a.cos() + b * a.sin()) * radii[i]
                })
                .collect()
        })
        .collect();
    let segs = if closed { n } else { n - 1 };
    for i in 0..segs {
        let k = (i + 1) % n;
        for j in 0..sides {
            let l = (j + 1) % sides;
            let p = [rings[i][j], rings[i][l], rings[k][l], rings[k][j]];
            let mid = (path[i] + path[k]) * 0.5;
            let out = (p[0] + p[1] + p[2] + p[3]) * 0.25 - mid;
            let c = color(i, j);
            quad_out(m, p, [c, c, color(k, l), color(k, j)], out)?;
        }
    }
    Ok(())
}

/// The roots that run from the druid's rim down into the ground: each a
/// path and its radius per point, in the opening's frame.
fn root_paths(look: &GroveLook, w: f32, h: f32, seed: u32) -> Vec<(Vec<Vec3>, Vec<f32>)> {
    (0..look.roots)
        .map(|r| {
            let side = if r % 2 == 0 { 1.0 } else { -1.0 };
            let k = hash(seed.wrapping_add(r as u32 * 31));
            let t = -PI * 0.5 + side * (0.25 + 0.9 * k);
            let start = edge(w, h, t, 1.0) + edge_out(w, h, t) * look.rim_m;
            let away = Vec2::new(side * (0.6 + 1.1 * hash(r as u32 + 99)), 0.0);
            let depth = (hash(r as u32 + 7) - 0.5) * 1.6;
            let steps = 14;
            let mut path = vec![];
            let mut radii = vec![];
            for s in 0..=steps {
                let f = s as f32 / steps as f32;
                let p = start + away * f;
                let y = start.y + (-h * 0.5 - 0.35 - start.y) * f.powf(0.7);
                path.push(Vec3::new(
                    p.x,
                    y,
                    depth * f + (f * 9.0 + r as f32).sin() * 0.06,
                ));
                radii.push(look.rim_m * (0.75 - 0.55 * f));
            }
            (path, radii)
        })
        .collect()
}

/// The druid's rim: two roots twisted round the edge, and roots that run
/// from its lower half down into the ground. In the opening's frame.
fn grove_rim(look: &GroveLook, w: f32, h: f32, seed: u32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let n = 120;
    for strand in 0..2 {
        let mut path = Vec::with_capacity(n);
        let mut radii = Vec::with_capacity(n);
        for i in 0..n {
            let t = i as f32 / n as f32 * TAU;
            let e = edge(w, h, t, 1.0);
            let o = edge_out(w, h, t);
            let twist = t * 5.0 + strand as f32 * PI;
            let reach = look.rim_m * 0.75;
            let p = e + o * (look.rim_m * 0.9 + twist.cos() * reach);
            path.push(Vec3::new(p.x, p.y, twist.sin() * reach));
            let knot = 1.0 + 0.35 * (t * 7.0 + strand as f32 * 2.0 + seed as f32).sin().max(0.0);
            radii.push(look.rim_m * 0.55 * knot);
        }
        tube(&mut m, &path, &radii, true, 7, |i, _| {
            mix(
                look.bark,
                look.bark_light,
                hash(seed ^ (i as u32 * 7 + strand)) * 0.5,
            )
        })?;
    }
    // Roots from the lower half into the ground (the sill is at -h/2).
    for (r, (path, radii)) in root_paths(look, w, h, seed).into_iter().enumerate() {
        tube(&mut m, &path, &radii, false, 6, |i, _| {
            mix(
                look.bark,
                look.bark_light,
                hash(seed ^ (i as u32 * 13 + r as u32)) * 0.4,
            )
        })?;
    }
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.92,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(m)
}

// ---------------------------------------------------------------- doorways

/// One end of a doorway in Engine.
struct EndShown {
    surface: Option<EntityId>,
    obscured: bool,
    opening: EntityId,
    /// The opening's other face (a doorway that stands free: Engine's
    /// openings have one face each).
    back: Option<EntityId>,
    rim: Option<EntityId>,
    lines: Vec<FxLineId>,
    fx: Option<FxHandle>,
    /// The opening's middle, and how it stands ([`Doorway::stands`]).
    mid: Vec3,
    turn: Quat,
}

struct Shown {
    door: Doorway,
    ends: [EndShown; 2],
    portal: PortalId,
    /// The portal of the two back faces: in from behind one end, out behind
    /// the other.
    back: Option<PortalId>,
    /// The front and back portals stepped aside for the camera (`clear_view`).
    aside: [bool; 2],
    /// The opening's width and height.
    size: (f32, f32),
    born: f32,
    closing: Option<f32>,
    seed: u32,
}

/// The doorways in Engine, and the far ends being loaded.
pub struct Portals {
    looks: PortalLooks,
    fx: BTreeMap<&'static str, Fx>,
    close: Sound,
    embassy: PreparedMesh,
    surface: PreparedMesh,
    materials: BTreeMap<String, CustomMaterialId>,
    approach: approach::Approach,
    flight: Flight,
    flight_shader: UiShader,
    step: step_in::StepIn,
    step_shader: UiShader,
    shown: Vec<Shown>,
    /// The far end of a portal being cast (its eye point).
    channel: Option<Vec3>,
    /// Towns and terrain share these destinations. Mutate only via Portals::set_far_views.
    far_views: Vec<Vec3>,
    /// Doorways opened and crossings, for verify reports.
    pub opened: u32,
    pub closed: u32,
}

/// The name of a gate's tunnel surface. It lies in the plane of the gate's
/// opening, which is never drawn, so the look sweep lets the pair be.
pub(crate) const TUNNEL: &str = "gate tunnel";

impl Portals {
    /// `fx_dir`: game/assets/fx (the effect files and their sounds).
    pub fn load(looks: PortalLooks, fx_dir: &Path) -> EngineResult<Self> {
        let mut fx = BTreeMap::new();
        fx.insert(
            DoorLook::Ley.key(),
            Fx::load(fx_dir.join(format!("{}.json", looks.looks.ley.fx)))?,
        );
        fx.insert(
            DoorLook::Grove.key(),
            Fx::load(fx_dir.join(format!("{}.json", looks.looks.grove.fx)))?,
        );
        let close = Sound::load(fx_dir.join(&looks.doorway.close_sound))?;
        let gate = &looks.doorway;
        let embassy = opening_mesh(gate.width_m, gate.height_m, &gate.far.ley)?.prepare();
        let surface = journey::surface(gate.width_m, gate.height_m)?;
        Ok(Self {
            surface,
            materials: BTreeMap::new(),
            approach: approach::Approach::default(),
            flight: Flight::default(),
            flight_shader: flight_shader()?,
            step: step_in::StepIn::default(),
            step_shader: crate::pictures::step_in_shader()?,
            looks,
            embassy,
            fx,
            close,
            shown: vec![],
            channel: None,
            far_views: vec![],
            opened: 0,
            closed: 0,
        })
    }

    pub fn looks(&self) -> &PortalLooks {
        &self.looks
    }

    /// Doorways standing in Engine now.
    pub fn open_count(&self) -> usize {
        self.shown.len()
    }

    /// Where the far ends load: the eye of someone just through each one.
    fn far_eye(end: &DoorEnd) -> Vec3 {
        let [sin, cos] = flat::toward(end.yaw_deg);
        Vec3::from_array(end.at) + Vec3::new(sin, 0.0, cos) * 2.0 + Vec3::Y * 1.7
    }

    /// Stream towns at the same destinations requested from Engine.
    pub fn far_eyes(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.far_views.iter().copied()
    }

    /// Preload a cast (or what lies beyond the picture one stands before)
    /// first, then the closest doorway's destination. Only the first view
    /// gets painted ground, grass and sun shadows. Match
    /// Engine's reach (`World::far_view_pull_m`: the view distance plus a
    /// lead, so the far side is in when it is drawn) so a permanent cave
    /// cannot keep distant towns loaded.
    fn destinations<'a>(
        eye: Vec3,
        reach: f32,
        channel: Option<Vec3>,
        openings: impl Iterator<Item = [&'a DoorEnd; 2]>,
    ) -> Vec<Vec3> {
        let mut doors: Vec<_> = openings
            .filter_map(|ends| {
                let [near, far] = ends.map(|end| eye.distance(Vec3::from_array(end.at)));
                let (distance, other) = if near <= far {
                    (near, ends[1])
                } else {
                    (far, ends[0])
                };
                (distance <= reach).then_some((distance, other))
            })
            .collect();
        doors.sort_by(|a, b| a.0.total_cmp(&b.0));
        channel
            .into_iter()
            .chain(doors.into_iter().map(|(_, end)| Self::far_eye(end)))
            .take(engine::MAX_FAR_VIEWS)
            .collect()
    }

    fn set_far_views(&mut self, world: &mut World) -> EngineResult<()> {
        let eyes = Self::destinations(
            world.portal_view_from().unwrap_or(world.camera().eye()),
            world.far_view_pull_m(),
            self.channel.or(self.step.ahead()),
            self.shown
                .iter()
                .filter(|s| s.door.look == DoorLook::Cave)
                .map(|s| [&s.door.near, &s.door.far]),
        );
        if eyes != self.far_views {
            world.set_far_views(&eyes)?;
            self.far_views = eyes;
        }
        Ok(())
    }

    /// The host's portal events, and `me` releasing (a flight home).
    pub fn on_event(
        &mut self,
        world: &mut World,
        e: &Event,
        me: PlayerId,
        now: f32,
    ) -> EngineResult<()> {
        match e {
            Event::Released { who } | Event::Unstuck { who } if *who == me => self.wake_at_home(world),
            Event::PictureRefused { who, .. } if *who == me => self.picture_refused(),
            Event::PortalChannel { far, .. } => {
                self.channel = Some(Self::far_eye(far));
                self.set_far_views(world)?;
            }
            Event::PortalFizzled { .. } => {
                self.channel = None;
                self.set_far_views(world)?;
            }
            Event::DoorOpened(d) => {
                if self.shown.iter().any(|s| s.door == *d) {
                    return Ok(()); // A second snapshot can repeat an open door.
                }
                if d.until.is_some() {
                    self.channel = None;
                }
                self.open(world, d, now)?;
                self.set_far_views(world)?;
            }
            Event::DoorClosed { id } => {
                if let Some(s) = self.shown.iter_mut().find(|s| s.door.id == *id) {
                    if s.closing.is_none() {
                        s.closing = Some(now);
                        // Nobody crosses a closing door.
                        world.set_portal_teleport(s.portal, false)?;
                        if let Some(back) = s.back {
                            world.set_portal_teleport(back, false)?;
                        }
                        for end in &s.ends {
                            world.play_sound(&self.close, PlaySound::at(end.mid).volume(0.8));
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn open(&mut self, world: &mut World, d: &Doorway, now: f32) -> EngineResult<()> {
        let size = &self.looks.doorway;
        let (w, h) = d
            .size
            .map_or((size.width_m, size.height_m), |s| (s[0], s[1]));
        let embassy = d.look == DoorLook::Embassy;
        let seed = d.id.wrapping_mul(2_654_435_761);
        let far = size.far.of(d.look).clone();
        let material = match self.looks.journeys.recipe(d) {
            Some(key) => Some(if let Some(&m) = self.materials.get(key) {
                m
            } else {
                let m = world.add_material(self.looks.material(key))?;
                self.materials.insert(key.to_owned(), m);
                m
            }),
            None if d.look == DoorLook::Cave => None,
            None => {
                return Err(EngineError::InvalidValue(format!(
                    "Uncharted embassy at {:?}",
                    d.far.at
                )))
            }
        };
        let mut ends = vec![];
        for (end, turn) in [&d.near, &d.far].into_iter().zip(d.stands()) {
            let up = turn * Vec3::Y;
            // A dungeon's gate sits in rock cut to its outline at the
            // dungeon's sink (solvane_areas::dungeon::GATE_SUNK_M).
            let sunk = if d.look == DoorLook::Cave {
                solvane_areas::dungeon::GATE_SUNK_M
            } else {
                size.sunk_m
            };
            let mid = Vec3::from_array(end.at) + up * (h * 0.5 - sunk);
            let place = stood(mid, turn, if embassy { 1. } else { 0.02 });
            let opening = if embassy {
                world.place_prepared(self.embassy.clone(), place)?
            } else {
                world.place(opening_mesh(w, h, &far)?, place)?
            };
            // A spell's doorway stands free, so it has a back: a second
            // opening facing the other way. A dungeon's mouth sits in rock.
            let back = match d.look {
                DoorLook::Ley | DoorLook::Grove => Some(world.place(
                    opening_mesh(w, h, &far)?,
                    place.with_rotation(turn * Quat::from_rotation_y(PI)),
                )?),
                DoorLook::Cave | DoorLook::Embassy => None,
            };
            let rim = match d.look {
                DoorLook::Grove => {
                    Some(world.place(grove_rim(&self.looks.looks.grove, w, h, seed)?, place)?)
                }
                DoorLook::Ley | DoorLook::Cave | DoorLook::Embassy => None,
            };
            // The effect's light and sound, its motes at the sill (a cave
            // mouth has none).
            let at = Vec3::from_array(end.at) + up * 1.08;
            let fx = self
                .fx
                .get(d.look.key())
                .and_then(|fx| world.play_fx(fx, FxPlay::points(at, at).power(1.0)).ok());
            let surface = if let Some(mat) = material {
                let id = world.place_prepared(self.surface.clone(), place)?;
                world.set_custom_material(id, mat)?;
                world.set_casts_shadow(id, false)?;
                world.set_name(id, TUNNEL);
                Some(id)
            } else {
                None
            };
            ends.push(EndShown {
                surface,
                obscured: false,
                opening,
                back,
                rim,
                lines: vec![],
                fx,
                mid,
                turn,
            });
        }
        let ends: [EndShown; 2] = ends
            .try_into()
            .map_err(|_| EngineError::InvalidValue("two ends".into()))?;
        let portal = world.create_portal(
            ends[0].opening,
            ends[1].opening,
            if embassy {
                PortalSettings::VIEW_ONLY
            } else {
                PortalSettings::TELEPORTING
            },
        )?;
        if material.is_some() {
            world.set_portal_enabled(portal, false)?;
        }
        // Not crossable until it has opened; a dungeon's mouth stands open
        // from the start.
        let standing = d.until.is_none() && d.look == DoorLook::Cave;
        world.set_portal_teleport(portal, standing)?;
        let back = match (ends[0].back, ends[1].back) {
            (Some(a), Some(b)) => {
                let back = world.create_portal(a, b, PortalSettings::TELEPORTING)?;
                world.set_portal_teleport(back, standing)?;
                world.set_portal_enabled(back, false)?;
                Some(back)
            }
            _ => None,
        };
        self.shown.push(Shown {
            door: d.clone(),
            ends,
            portal,
            back,
            aside: [embassy, false],
            size: (w, h),
            born: if standing {
                now - self.looks.doorway.open_s
            } else {
                now
            },
            closing: None,
            seed,
        });
        self.opened += 1;
        Ok(())
    }

    /// Opens and closes the doorways and turns their rims (every frame).
    pub fn update(&mut self, world: &mut World, now: f32) -> EngineResult<()> {
        let size = self.looks.doorway.clone();
        let mut gone = vec![];
        for (k, s) in self.shown.iter_mut().enumerate() {
            if s.door.look == DoorLook::Embassy {
                continue; // Static, crossed on the host. Never enable Engine teleport.
            }
            let grow = ((now - s.born) / size.open_s.max(0.01)).clamp(0.0, 1.0);
            let shrink = s.closing.map_or(1.0, |c| {
                1.0 - ((now - c) / size.close_s.max(0.01)).clamp(0.0, 1.0)
            });
            if shrink <= 0.0 {
                gone.push(k);
                continue;
            }
            // Ease out on opening (a fast start that settles), in on closing.
            let g = crate::bar_ui::ease_out(grow);
            let scale = (g * shrink * shrink).max(0.02);
            if grow >= 1.0 && s.closing.is_none() {
                world.set_portal_teleport(s.portal, true)?;
                if let Some(back) = s.back {
                    world.set_portal_teleport(back, true)?;
                }
            }
            for end in &mut s.ends {
                let place = stood(end.mid, end.turn, scale);
                world.set_place(end.opening, place)?;
                if let Some(id) = end.surface {
                    if !end.obscured {
                        world.set_place(id, place)?;
                    }
                }
                if let Some(b) = end.back {
                    world.set_place(b, place.with_rotation(end.turn * Quat::from_rotation_y(PI)))?;
                }
                if let Some(r) = end.rim {
                    world.set_place(r, place)?;
                }
            }
            let lines = rim_lines(&self.looks, s.door.look, now - s.born, scale, s.seed);
            for end in &mut s.ends {
                let frame = Mat4::from_rotation_translation(end.turn, end.mid);
                let world_lines: Vec<FxLine> = lines
                    .iter()
                    .map(|l| {
                        let mut l = l.clone();
                        for p in &mut l.points {
                            *p = frame.transform_point3(*p);
                        }
                        l.opacity *= (g * shrink).clamp(0.0, 1.0);
                        l.width = l.width.max(0.0006);
                        l
                    })
                    .collect();
                let fl = world.fx_lines_mut();
                if end.lines.len() != world_lines.len() {
                    for id in end.lines.drain(..) {
                        fl.remove(id);
                    }
                    for l in world_lines {
                        end.lines.push(fl.spawn(l)?);
                    }
                } else {
                    for (id, l) in end.lines.iter().zip(world_lines) {
                        if let Some(slot) = fl.get_mut(*id) {
                            *slot = l;
                        }
                    }
                }
            }
        }
        for k in gone.into_iter().rev() {
            let s = self.shown.remove(k);
            world.destroy_portal(s.portal)?;
            if let Some(back) = s.back {
                world.destroy_portal(back)?;
            }
            for end in s.ends {
                world.despawn(end.opening);
                if let Some(id) = end.surface {
                    world.despawn(id);
                }
                if let Some(b) = end.back {
                    world.despawn(b);
                }
                if let Some(r) = end.rim {
                    world.despawn(r);
                }
                for id in end.lines {
                    world.fx_lines_mut().remove(id);
                }
                if let Some(h) = end.fx {
                    world.stop_fx(h);
                }
            }
            self.closed += 1;
        }
        // (Every frame: the camera moves, and with it which doorway is near.)
        self.set_far_views(world)
    }

    /// Keeps the camera's own player in sight (every frame, after the
    /// camera is placed). The camera follows on foot: just after a crossing
    /// it still stands behind the doorway the player came out of, and the
    /// face of the doorway turned to it would show the other end's land
    /// instead of the player. That face steps aside until the camera has
    /// come through too.
    ///
    /// Only live views use the player's distance cutoff. A local tunnel
    /// surface is visible at ordinary mesh distances.
    pub fn clear_view(&mut self, world: &mut World, chest: Vec3) -> EngineResult<()> {
        world.set_portal_view_distance(Some(self.looks.doorway.view_m))?;
        world.set_portal_view_from(Some(chest))?;
        let eye = world.camera().eye();
        for s in &mut self.shown {
            if s.door.look != DoorLook::Cave {
                for end in &mut s.ends {
                    let blocked = view_through(end.mid, end.turn, s.size, eye, chest).is_some();
                    if blocked != end.obscured {
                        if let Some(id) = end.surface {
                            let scale = if blocked { 0.0001 } else { 1. };
                            world.set_place(id, stood(end.mid, end.turn, scale))?;
                        }
                        end.obscured = blocked;
                    }
                }
                continue;
            }
            // The side of the doorway the eye is on, when the player is
            // seen through it.
            let eye_in_front =
                (s.ends.iter()).find_map(|end| view_through(end.mid, end.turn, s.size, eye, chest));
            let portals = [(Some(s.portal), true), (s.back, false)];
            for (k, (portal, front)) in portals.into_iter().enumerate() {
                let Some(portal) = portal else { continue };
                let aside = eye_in_front == Some(front);
                if aside != s.aside[k] {
                    world.set_portal_enabled(portal, !aside)?;
                    s.aside[k] = aside;
                }
            }
        }
        Ok(())
    }
}

/// A place with its rotation and scale.
fn stood(at: Vec3, turn: Quat, scale: f32) -> Place {
    Place::new(at.x, at.y, at.z).with_rotation(turn).with_scale(scale)
}

/// Whether the line from `eye` to `target` goes through a doorway (its
/// middle `mid`, standing as `turn` has it, `size` wide and high, with room for a
/// body round the line): `Some(true)` when the eye is on the doorway's
/// front side, `Some(false)` behind it. `None` when both are on one side or
/// the line passes beside it.
fn view_through(
    mid: Vec3,
    turn: Quat,
    size: (f32, f32),
    eye: Vec3,
    target: Vec3,
) -> Option<bool> {
    /// Half a body beside the line, and a body's length above and below.
    const BESIDE_M: f32 = 0.6;
    const ABOVE_M: f32 = 1.1;
    let (out, right, up) = (turn * Vec3::Z, turn * Vec3::X, turn * Vec3::Y);
    let (a, b) = ((eye - mid).dot(out), (target - mid).dot(out));
    if (a > 0.0) == (b > 0.0) {
        return None;
    }
    let hit = eye + (target - eye) * (a / (a - b)) - mid;
    (hit.dot(right).abs() <= size.0 * 0.5 + BESIDE_M && hit.dot(up).abs() <= size.1 * 0.5 + ABOVE_M)
        .then_some(a > 0.0)
}

/// Light running round a ring: bright crests that travel, `0.25..1`.
fn crests(t: f32, age: f32, count: f32, speed: f32) -> f32 {
    let a = (0.5 + 0.5 * (TAU * (t * count - age * speed)).cos()).powi(8);
    let b = (0.5 + 0.5 * (TAU * (t * (count - 1.0) + age * speed * 0.7 + 0.3)).cos()).powi(10);
    0.25 + 0.75 * a.max(b * 0.8)
}

/// A ring of the opening's shape cut into `segs` lines, each as bright as
/// `light(t)` at its middle (t 0..1 round the ring), so light can run round
/// it. `k(t)`: its size there (1 is the opening's edge).
#[allow(clippy::too_many_arguments)]
fn lit_ring(
    w: f32,
    h: f32,
    k: impl Fn(f32) -> f32,
    z: f32,
    segs: usize,
    color: Color,
    width: f32,
    glow: f32,
    light: impl Fn(f32) -> f32,
) -> Vec<FxLine> {
    (0..segs)
        .map(|s| {
            let pts: Vec<Vec3> = (0..=3)
                .map(|j| {
                    let t = (s as f32 + j as f32 / 3.0) / segs as f32;
                    let p = edge(w, h, t * TAU, k(t));
                    Vec3::new(p.x, p.y, z)
                })
                .collect();
            let mid = (s as f32 + 0.5) / segs as f32;
            FxLine::open(pts, color)
                .width(width)
                .glow(glow * light(mid))
        })
        .collect()
}

/// A spark or mote: a small diamond of light at `c`, `r` across, turned by `spin`.
fn mote(c: Vec3, r: f32, spin: f32, color: Color, glow: f32, opacity: f32) -> FxLine {
    let a = Vec3::new(spin.cos(), spin.sin(), 0.0) * r;
    let b = Vec3::new(-spin.sin(), spin.cos(), 0.0) * r * 0.55;
    FxLine::closed(vec![c + a, c + b, c - a, c - b], color)
        .width(r * 0.35)
        .glow(glow)
        .opacity(opacity.clamp(0.0, 1.0))
}

/// The glowing lines of a doorway's rim in its own frame (the opening's
/// middle at the origin, facing +Z), `age` seconds after it opened. Always
/// the same number of lines for a look (they are moved, not respawned):
/// light runs round the rings, the lattice turns and breathes, shards orbit
/// with trails, sigils kindle and fade round it, sparks spiral off; a
/// druid's sap rises up the roots and motes drift off the rim.
fn rim_lines(looks: &PortalLooks, look: DoorLook, age: f32, scale: f32, seed: u32) -> Vec<FxLine> {
    if look == DoorLook::Cave {
        return vec![];
    }
    let (w, h) = (looks.doorway.width_m, looks.doorway.height_m);
    let sc = scale;
    let mut out = vec![];
    match look {
        DoorLook::Ley => {
            let l = &looks.looks.ley;
            // The outer ring: light running round it both ways.
            out.extend(lit_ring(
                w,
                h,
                |_| 1.03 * sc,
                0.0,
                48,
                col(l.rim),
                0.03 * sc,
                l.rim_glow,
                |t| crests(t, age, 3.0, 0.35),
            ));
            // The inner edge shivers and flickers.
            out.extend(lit_ring(
                w,
                h,
                |t| (0.995 + 0.006 * (t * 40.0 + age * 7.0).sin()) * sc,
                0.0,
                36,
                col(l.core),
                0.012 * sc,
                l.core_glow,
                |t| 0.55 + 0.45 * crests(t, age * 1.7 + 2.0, 5.0, -0.5),
            ));
            // Two lattice bands turning against each other, breathing in and out.
            let turn = (l.turn_dps * age).to_radians();
            for (dir, phase) in [(1.0f32, 0.0f32), (-1.0, PI / l.zigs.max(1) as f32)] {
                let breathe = 0.02 * (age * 1.6 + phase * 9.0).sin();
                let pts: Vec<Vec3> = (0..l.zigs * 2)
                    .map(|i| {
                        let t = i as f32 / (l.zigs * 2) as f32 * TAU + phase + dir * turn * 2.2;
                        let k = if i % 2 == 0 { 1.04 } else { 1.095 + breathe };
                        let p = edge(w, h, t, k * sc);
                        Vec3::new(p.x, p.y, 0.01 * dir)
                    })
                    .collect();
                let pulse = 0.75 + 0.25 * (age * 2.3 + dir).sin();
                out.push(
                    FxLine::closed(pts, col(l.lattice))
                        .width(0.005 * sc)
                        .glow(l.lattice_glow * pulse),
                );
            }
            // Crystal shards orbiting outside the rim, each with a fading trail.
            for k in 0..l.shards {
                let speed = 1.8 + 0.6 * hash(seed + k as u32 * 3);
                let t0 = k as f32 / l.shards as f32 * TAU + hash(seed + k as u32) * 0.4;
                let t = t0 + turn * speed;
                let lift = 0.32 + 0.08 * (age * 1.3 + k as f32).sin();
                let at = |t: f32| {
                    let e = edge(w, h, t, 1.0) + edge_out(w, h, t) * lift;
                    Vec3::new(e.x, e.y, (age * 0.9 + k as f32 * 1.7).sin() * 0.12) * sc
                };
                let c = at(t);
                let o = edge_out(w, h, t);
                let (r, len) = (l.shard_m * sc, l.shard_m * 2.4 * sc);
                let spin = age * 3.0 + k as f32;
                let along = Vec3::new(o.x, o.y, 0.0);
                let side = Vec3::new(-o.y, o.x, 0.0) * spin.cos() + Vec3::Z * spin.sin();
                let flat = Vec3::new(-o.y, o.x, 0.0) * spin.sin() - Vec3::Z * spin.cos();
                let flare = 0.7 + 0.6 * (age * 4.0 + k as f32 * 2.1).sin().max(0.0).powi(4);
                for across in [side, flat] {
                    let pts = vec![
                        c + along * len,
                        c + across * r,
                        c - along * len * 0.6,
                        c - across * r,
                    ];
                    out.push(
                        FxLine::closed(pts, col(l.core))
                            .width(0.007 * sc)
                            .glow(l.shard_glow * flare),
                    );
                }
                // The trail follows the orbit back and thins and fades
                // to nothing, a comet's tail rather than a stick.
                let back = -l.turn_dps.signum() * 0.03;
                const TRAIL: usize = 10;
                for j in 1..TRAIL {
                    let f = 1.0 - j as f32 / TRAIL as f32;
                    out.push(
                        FxLine::open(
                            vec![at(t + back * (j - 1) as f32), at(t + back * j as f32)],
                            col(l.rim),
                        )
                        .width(0.008 * f * sc)
                        .glow(l.shard_glow * 0.6 * f)
                        .opacity(0.8 * f),
                    );
                }
            }
            // Sigils kindling round the rim: small runes that grow, turn and fade.
            for k in 0..6u32 {
                let cyc = age / 3.2 + k as f32 / 6.0;
                let (p, cycle) = (cyc.fract(), cyc.floor() as u32);
                let t = hash(seed ^ (k * 977 + cycle * 131)) * TAU;
                let e = edge(w, h, t, 1.0) + edge_out(w, h, t) * (0.5 + 0.25 * p);
                let c = Vec3::new(e.x, e.y, 0.05) * sc;
                let r = (0.05 + 0.09 * p) * sc;
                let pts = shapes::star(c, Vec3::Z, r, 5, 2, age * 1.5 + k as f32);
                out.push(
                    FxLine::closed(pts, col(l.lattice))
                        .width(0.006 * sc)
                        .glow(l.lattice_glow * 1.6)
                        .opacity((p * PI).sin()),
                );
            }
            // Sparks spiralling off the rim.
            for k in 0..14u32 {
                let cyc = age / 1.4 + hash(seed + k * 7);
                let (p, cycle) = (cyc.fract(), cyc.floor() as u32);
                let t = hash(seed ^ (k * 389 + cycle * 53)) * TAU + p * 0.6;
                let e = edge(w, h, t, 1.0) + edge_out(w, h, t) * (0.05 + 0.6 * p);
                let c = Vec3::new(e.x, e.y + 0.25 * p, 0.1 * p) * sc;
                let tint = if k % 3 == 0 { col(l.core) } else { col(l.rim) };
                out.push(mote(
                    c,
                    0.025 * sc,
                    age * 6.0 + k as f32,
                    tint,
                    l.shard_glow,
                    1.0 - p,
                ));
            }
        }
        DoorLook::Grove => {
            let g = &looks.looks.grove;
            // The bright vein inside the roots: slow waves of light, like breath.
            out.extend(lit_ring(
                w,
                h,
                |t| (0.99 + 0.004 * (t * 30.0 + age * 2.0).sin()) * sc,
                0.0,
                40,
                col(g.vein),
                0.014 * sc,
                g.vein_glow,
                |t| crests(t, age, 2.0, 0.18),
            ));
            // Sap rising up the roots out of the ground into the rim.
            for (path, radii) in root_paths(g, w, h, seed) {
                let n = path.len();
                let lift = |i: usize| (path[i] + Vec3::Z * radii[i] * 1.02) * sc;
                for s in 0..n - 1 {
                    let f = 1.0 - (s as f32 + 0.5) / (n - 1) as f32;
                    let pulse = (0.5 + 0.5 * (TAU * (f * 1.2 - age * 0.45)).cos()).powi(10);
                    out.push(
                        FxLine::open(vec![lift(s), lift(s + 1)], col(g.vein))
                            .width(0.01 * sc)
                            .glow(g.vein_glow * (0.15 + 1.2 * pulse)),
                    );
                }
            }
            // Star motes drifting round the rim and up off it.
            let turn = (g.turn_dps * age).to_radians();
            for k in 0..16u32 {
                let p = (age / 4.0 + hash(seed + k * 11)).fract();
                let t = k as f32 / 16.0 * TAU + turn * if k % 2 == 0 { 1.0 } else { -1.3 };
                let e = edge(w, h, t, 1.0 + g.rim_m * 0.6) + edge_out(w, h, t) * (0.05 + 0.3 * p);
                let c = Vec3::new(e.x, e.y + 0.4 * p, 0.18 + 0.1 * (age + k as f32).sin()) * sc;
                let twinkle = 0.6 + 0.8 * (age * 5.0 + k as f32 * 1.9).sin().max(0.0).powi(3);
                out.push(mote(
                    c,
                    0.035 * sc,
                    age * 2.0 + k as f32,
                    col(g.vein),
                    g.vein_glow * 1.4 * twinkle,
                    (p * PI).sin(),
                ));
            }
        }
        DoorLook::Cave | DoorLook::Embassy => {}
    }
    out
}

// ---------------------------------------------------------------- monuments

/// Stone for the monuments: the concord stone, near and far.
pub struct Stone {
    face: TextureLayer,
    ashlar: TextureLayer,
}

impl Stone {
    pub fn load(textures: &Path) -> EngineResult<Self> {
        Ok(Self {
            face: crate::material_assets::layer(textures.join("concord_face"), 1.4)?,
            ashlar: crate::material_assets::layer(textures.join("concord_ashlar"), 4.5)?,
        })
    }
}

fn finish(mut m: Mesh, layer: &TextureLayer, tile: f32, rough: f32) -> EngineResult<Mesh> {
    layer.apply_scaled(&mut m, tile)?;
    m.set_surface_material(SurfaceMaterial {
        roughness: rough,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(m)
}

/// The monuments of every node, solid. Returns how many were built.
pub fn spawn_monuments(
    world: &mut World,
    looks: &PortalLooks,
    stone: &Stone,
    nodes: &[TravelNode],
    height: impl Fn(f32, f32) -> f32,
) -> EngineResult<usize> {
    let spires: Vec<RockModel> =
        build_all(&[0u32, 1, 2], |&k| rock_model(RockShape::Spire, 40 + k))?;
    let mut n = 0;
    for node in nodes {
        let ground = height(node.at[0], node.at[1]);
        let at = Vec3::new(node.at[0], ground, node.at[1]);
        match node.network {
            TravelNetwork::WaySpires => {
                way_spire(world, &looks.nodes.way_spire, stone, at, node.broken)?
            }
            TravelNetwork::StarCircles => {
                star_circle(world, &looks.nodes.star_circle, stone, &spires, at, &height)?
            }
            // A GM gate destination is a spot in the world as it is.
            TravelNetwork::Destinations => continue,
        }
        n += 1;
    }
    Ok(n)
}

fn way_spire(
    world: &mut World,
    l: &SpireLook,
    stone: &Stone,
    at: Vec3,
    broken: bool,
) -> EngineResult<()> {
    let white = col(l.stone);
    // Round stepped plinth; the lowest step reaches down into the ground.
    let mut y = 0.0;
    for (i, &[r, h]) in l.plinth.iter().enumerate() {
        let below = if i == 0 { 1.5 } else { 0.0 };
        let mesh = Shape::cylinder(
            (0.0, y + (h - below) * 0.5, 0.0),
            (0.0, 1.0, 0.0),
            r,
            h + below,
            64,
            white,
        )?;
        let e = world.place(
            finish(mesh, &stone.ashlar, 4.5, 0.8)?,
            Place::new(at.x, at.y, at.z),
        )?;
        world.add_body(e, Body::fixed())?;
        y += h;
    }
    // Square tiers of cut blocks, dark iron bands between them.
    let spec = Masonry {
        missing: 0.0,
        ruin: if broken { 0.6 } else { 0.0 },
        chipped: 0.25,
        ..Masonry::default()
    };
    let mut top = 0.0;
    for (i, &[w, h]) in l.tiers.iter().enumerate() {
        let size = Vec3::new(w, h, w);
        let near = finish(
            masonry_box(size, &spec, 70 + i as u32)?,
            &stone.face,
            1.4,
            0.8,
        )?;
        let mut far = Mesh::new();
        far.add_box((0.0, h * 0.5, 0.0), size, white)?;
        let far = finish(far, &stone.ashlar, 4.5, 0.85)?;
        let foot = Place::new(at.x, at.y + y, at.z).with_tint(white);
        world.spawn_lod_at(
            vec![LodLevel::new(near, 160.0), LodLevel::new(far, 6000.0)],
            &[foot],
        )?;
        world.add_collider_box(Place::new(at.x, at.y + y + h * 0.5, at.z), size * 0.5)?;
        // Ley light running up the four corners.
        for (cx, cz) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            let c = Vec3::new(cx * (w * 0.5 + 0.04), 0.0, cz * (w * 0.5 + 0.04));
            let pts: Vec<Vec3> = (0..=8)
                .map(|k| at + c + Vec3::Y * (y + 0.3 + (h - 0.6) * k as f32 / 8.0))
                .collect();
            world
                .fx_lines_mut()
                .spawn(FxLine::open(pts, col(l.ley)).width(0.05).glow(l.ley_glow))?;
        }
        y += h;
        top = y;
        if i + 1 < l.tiers.len() {
            let band = Vec3::new(w + 0.3, 0.5, w + 0.3);
            let mut m = Mesh::new();
            m.add_box((0.0, 0.0, 0.0), band, col(l.iron))?;
            m.set_surface_material(SurfaceMaterial {
                roughness: 0.45,
                metallic: 0.85,
                ..SurfaceMaterial::DEFAULT
            });
            world.place(m, Place::new(at.x, at.y + y, at.z))?;
            let ring = shapes::polygon(
                at + Vec3::Y * (y + 0.27),
                Vec3::Y,
                (w + 0.32) * 0.5 * 2f32.sqrt(),
                4,
                PI / 4.0,
            );
            world.fx_lines_mut().spawn(
                FxLine::closed(ring, col(l.ley))
                    .width(0.035)
                    .glow(l.ley_glow),
            )?;
        }
    }
    // The crown: a crystal over the top (none on a broken spire).
    if !broken {
        let mut m = Mesh::new();
        let (r, hh) = (0.8, 1.6);
        let c = Vec3::new(0.0, top + 2.6, 0.0);
        let tips = [c + Vec3::Y * hh, c - Vec3::Y * hh];
        let waist: Vec<Vec3> = (0..6)
            .map(|k| {
                c + Vec3::new(
                    (k as f32 * TAU / 6.0).cos() * r,
                    0.0,
                    (k as f32 * TAU / 6.0).sin() * r,
                )
            })
            .collect();
        for tip in tips {
            for k in 0..6 {
                let (a, b) = (waist[k], waist[(k + 1) % 6]);
                let out = (a + b + tip) / 3.0 - c;
                let n = (b - a).cross(tip - a);
                let (p, q) = if n.dot(out) >= 0.0 { (a, b) } else { (b, a) };
                let ids = [p, q, tip].map(|v| {
                    let id = m.add_point(v).expect("finite");
                    m.set_point_color(id, col(l.crystal)).expect("just added");
                    id
                });
                m.add_triangle(ids[0], ids[1], ids[2])?;
            }
        }
        m.set_surface_material(SurfaceMaterial {
            roughness: 0.15,
            emission: l.crystal_glow,
            ..SurfaceMaterial::DEFAULT
        });
        world.place(m, Place::new(at.x, at.y, at.z))?;
        world.add_lamp(Lamp::point(at + c, col(l.crystal), l.lamp, 30.0))?;
    }
    // Fallen blocks in the grass, none on the path to the south.
    for k in 0..l.fallen {
        let a = PI * 0.25 + hash(k as u32 * 17 + 3) * PI * 1.5 + PI * 0.5;
        let d = 8.0 + hash(k as u32 * 5 + 1) * 3.5;
        let size = Vec3::new(
            1.2 + hash(k as u32) * 0.8,
            0.7 + hash(k as u32 + 50) * 0.4,
            0.8 + hash(k as u32 + 9) * 0.5,
        );
        let block = finish(
            masonry_box(size, &spec, 90 + k as u32)?,
            &stone.face,
            1.4,
            0.85,
        )?;
        let (x, z) = (at.x + a.sin() * d, at.z - a.cos() * d);
        world.place(
            block,
            Place::new(x, at.y - 0.25, z)
                .with_yaw_deg(hash(k as u32 + 77) * 360.0)
                .with_roll_deg((hash(k as u32 + 11) - 0.5) * 30.0)
                .with_tint(white),
        )?;
    }
    Ok(())
}

fn star_circle(
    world: &mut World,
    l: &CircleLook,
    stone: &Stone,
    spires: &[RockModel],
    at: Vec3,
    height: &impl Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    // Standing stones round the ring, a half step turned so none blocks the
    // door's view from the south.
    let mut by_model: Vec<Vec<Place>> = vec![vec![]; spires.len()];
    for k in 0..l.stones {
        let a = (k as f32 + 0.5) / l.stones as f32 * TAU;
        let (x, z) = (at.x + a.sin() * l.ring_m, at.z + a.cos() * l.ring_m);
        let m = k % spires.len();
        let rock = &spires[m];
        let want = l.stone_m[0] + (l.stone_m[1] - l.stone_m[0]) * hash(k as u32 * 3 + 5);
        let s = want / rock.height.max(0.1);
        let y = height(x, z) - 0.4;
        let yaw = a.to_degrees() + 180.0 + (hash(k as u32) - 0.5) * 30.0;
        by_model[m].push(
            Place::new(x, y, z)
                .with_yaw_deg(yaw)
                .with_roll_deg((hash(k as u32 + 40) - 0.5) * 8.0)
                .with_scale(s),
        );
        let r = rock.radius * s * 0.55;
        world.add_collider_box(
            Place::new(x, y + want * 0.5, z).with_yaw_deg(yaw),
            Vec3::new(r, want * 0.5, r),
        )?;
    }
    for (m, places) in by_model.iter().enumerate() {
        if !places.is_empty() {
            world.spawn_lod_at(spires[m].lod_levels(), places)?;
        }
    }
    // The carved star disc in the middle.
    let disc = Shape::cylinder(
        (0.0, -0.1, 0.0),
        (0.0, 1.0, 0.0),
        l.disc_m,
        0.8,
        64,
        col(l.disc),
    )?;
    let e = world.place(
        finish(disc, &stone.face, 1.4, 0.85)?,
        Place::new(at.x, at.y, at.z),
    )?;
    world.add_body(e, Body::fixed())?;
    let top = at + Vec3::Y * 0.32;
    let fl = world.fx_lines_mut();
    fl.spawn(
        FxLine::closed(
            shapes::star(top, Vec3::Y, l.disc_m * 0.82, 7, 3, 0.0),
            col(l.star),
        )
        .width(0.03)
        .glow(l.star_glow),
    )?;
    fl.spawn(
        FxLine::closed(
            shapes::polygon(top, Vec3::Y, l.disc_m * 0.93, 64, 0.0),
            col(l.star),
        )
        .width(0.025)
        .glow(l.star_glow),
    )?;
    world.add_lamp(Lamp::point(at + Vec3::Y * 1.2, col(l.star), l.lamp, 12.0))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::upward;

    fn end(x: f32) -> DoorEnd {
        DoorEnd {
            at: [x, 0., 0.],
            yaw_deg: 0.,
        }
    }

    #[test]
    #[ignore = "slow: load both spell sounds and build three complete portal scenes"]
    fn only_caves_show_the_far_side_and_spells_cross_from_either_face() {
        let game = solvane_base::repo::game();
        let looks = PortalLooks::load(&game.join("../data/looks/portals.json")).unwrap();
        for (look, direction) in [
            (DoorLook::Ley, 1.),
            (DoorLook::Grove, -1.),
            (DoorLook::Cave, 1.),
        ] {
            let cave = look == DoorLook::Cave;
            let mut world = World::new();
            let mut gates = Portals::load(looks.clone(), &game.join("assets/fx")).unwrap();
            let door = Doorway {
                id: 1,
                near_up: upward(),
                near: end(0.),
                far: end(500.),
                by: None,
                to: None,
                until: (!cave).then_some(50.),
                size: None,
                look,
            };
            gates
                .on_event(&mut world, &Event::DoorOpened(door), PlayerId(0), 0.)
                .unwrap();
            gates.update(&mut world, 2.).unwrap();
            assert_eq!(gates.far_eyes().count(), usize::from(cave));
            let mut chest = Vec3::new(0., 1., 0.15 * direction);
            let mut yaw = 0.;
            assert!(gates
                .travel(&mut world, &mut chest, &mut yaw, false)
                .unwrap()
                .is_none());
            chest.z *= -1.;
            assert!(gates
                .travel(&mut world, &mut chest, &mut yaw, false)
                .unwrap()
                .is_some());
            assert!((chest.x - 500.).abs() < 0.1);
            assert!(world.portals().iter().all(|p| p.is_enabled() == cave));
            assert_eq!(gates.travelling(), !cave);
            assert_eq!(world.loading_shown(), !cave);
            if !cave {
                for _ in 0..3 {
                    assert!(!gates.landed(&mut world, chest, true, 0.016));
                }
                assert!(!world.loading_shown());
                assert!(gates.travelling());
                assert!(gates.landed(&mut world, chest, true, 0.6));
                assert!(!gates.travelling());
            }
        }
    }

    #[test]
    fn one_who_was_stuck_flies_covered_as_one_released_does() {
        let game = solvane_base::repo::game();
        let looks = PortalLooks::load(&game.join("../data/looks/portals.json")).unwrap();
        let mut world = World::new();
        let mut gates = Portals::load(looks, &game.join("assets/fx")).unwrap();
        for (who, flies) in [(PlayerId(1), false), (PlayerId(0), true)] {
            gates.on_event(&mut world, &Event::Unstuck { who }, PlayerId(0), 0.).unwrap();
            assert_eq!(gates.travelling(), flies);
        }
    }

    #[test]
    fn releasing_flies_home_covered_and_only_for_the_one_released() {
        let game = solvane_base::repo::game();
        let looks = PortalLooks::load(&game.join("../data/looks/portals.json")).unwrap();
        let mut world = World::new();
        let mut gates = Portals::load(looks, &game.join("assets/fx")).unwrap();
        let me = PlayerId(0);
        let other = Event::Released { who: PlayerId(1) };
        gates.on_event(&mut world, &other, me, 0.).unwrap();
        assert!(!gates.travelling() && !world.loading_shown());
        gates
            .on_event(&mut world, &Event::Released { who: me }, me, 0.)
            .unwrap();
        assert!(gates.travelling() && world.loading_shown());
        // Home is far off: the cover stays until the land there is in.
        let home = Vec3::new(300., 0., 400.);
        assert!(!gates.landed(&mut world, home, false, 1.));
        for _ in 0..3 {
            assert!(!gates.landed(&mut world, home, true, 0.016));
        }
        assert!(!world.loading_shown());
        assert!(gates.landed(&mut world, home, true, REVEAL_S));
        assert!(!gates.travelling());
    }

    #[test]
    fn only_the_host_can_authorize_an_embassy_step() {
        // Guest, render and game loop never choose a travel destination or
        // open a permanent pair. Only host motion can authorize that step.
        let game = include_str!("play_loop.rs");
        for sibling in [game, include_str!("coop.rs"), include_str!("host_net.rs")] {
            assert!(!sibling.contains(".embassy_step("));
            assert!(!sibling.contains(".register_door("));
        }
        assert!(game.contains("host.report_motion("));
        assert!(game.contains("host.embassy_facing(to)"));
    }

    #[test]
    fn distant_gates_release_towns_and_terrain_from_either_side() {
        let reach = 10. + engine::FAR_VIEW_LEAD_M;
        let (a, b) = (end(0.), end(4. * reach));
        let views =
            |x: f32| Portals::destinations(Vec3::X * x, reach, None, [[&a, &b]].into_iter());
        assert_eq!(views(reach), [Portals::far_eye(&b)]);
        assert!(views(reach + 1.).is_empty());
        assert_eq!(views(4. * reach), [Portals::far_eye(&a)]);
        assert!(views(5. * reach + 1.).is_empty());

        let main = concat!(include_str!("main.rs"), include_str!("play_loop.rs"));
        assert!(main.contains("near_towns.extend(doorways.far_eyes())"));
        for src in [main, include_str!("towns.rs")] {
            assert!(!src.contains(".set_far_views("));
            assert!(!src.contains("FAR_VIEW_PULL_M"));
        }
    }

    #[test]
    fn a_cast_precedes_the_nearest_opening_within_the_view_budget() {
        let doors: Vec<_> = (1..=engine::MAX_FAR_VIEWS)
            .rev()
            .map(|i| [end(i as f32), end(2000. + i as f32)])
            .collect();
        let cast = Vec3::Z * 5000.;
        let openings = doors.iter().map(|[a, b]| [a, b]);
        let views = Portals::destinations(Vec3::ZERO, 300., Some(cast), openings);
        assert_eq!(views.len(), engine::MAX_FAR_VIEWS);
        assert_eq!(views[0], cast);
        for (i, view) in views.iter().enumerate().skip(1) {
            assert_eq!(*view, Portals::far_eye(&end(2000. + i as f32)));
        }
    }

    #[test]
    fn a_doorway_between_camera_and_player_is_found_from_either_side() {
        let (mid, size) = (Vec3::new(10.0, 1.5, 5.0), (2.4, 3.4));
        let front = mid + Vec3::Z * 3.0;
        let behind = mid - Vec3::Z * 0.5;
        // The doorway faces +Z (yaw 0).
        assert_eq!(view_through(mid, Quat::IDENTITY, size, front, behind), Some(true));
        assert_eq!(view_through(mid, Quat::IDENTITY, size, behind, front), Some(false));
        // Both on one side, or the line passes beside the doorway.
        assert_eq!(view_through(mid, Quat::IDENTITY, size, front, front + Vec3::X), None);
        let beside = Vec3::X * 4.0;
        assert_eq!(
            view_through(mid, Quat::IDENTITY, size, front + beside, behind + beside),
            None
        );
        // Turned a quarter: it faces +X.
        let (east, west) = (mid + Vec3::X * 2.0, mid - Vec3::X * 2.0);
        assert_eq!(view_through(mid, Quat::from_rotation_y(PI * 0.5), size, east, west), Some(true));
        assert_eq!(
            view_through(mid, Quat::from_rotation_y(PI * 0.5), size, front + Vec3::X, behind + Vec3::X),
            None
        );
    }
}
