//! Landmarks belong to their town. Build on its worker, add a slice per
//! frame, and keep every handle in the same eviction list as the houses.

use super::{
    effects::{Exposure, When},
    DoorSite, Here, Moment,
};
use engine::prelude::*;
use engine::settlement::solids::SolidBox;
use engine::settlement::town::TownPlan;
use engine::solids::Solid;
use solvane_areas::continent::Continent;
use solvane_base::flat;

pub(super) mod athenaeum;
mod balloon;
mod bazaar;
mod embassy;
pub(super) mod circle;
mod brambleford;
mod cinderwick;
pub(super) use cinderwick::{galley, pay_chest, quays};
pub(crate) use cinderwick::wheel as flywheel;
mod concord;
pub(super) mod solkara;
pub(super) use solkara::step_bounds;
pub(super) use concord::Concord;
mod geyser;
mod grom_vash;
pub(super) use grom_vash::gong::handle as war_gong;
pub(crate) mod holds;
mod lava_run;
pub(crate) mod machines;
mod stonework;
pub(crate) mod valenport;
pub(crate) use valenport::shore;

use brambleford::towpath;

/// Whether a landmark keeps plants and loose stone off this spot.
pub(crate) fn clears(x: f32, z: f32) -> bool {
    let p = Vec2::new(x, z);
    brambleford::clears(x, z) || geyser::clears(p) || balloon::clears(p) || solkara::dial::clears(p)
}

/// How far a landmark has worn or scalded the ground bare here (0..1).
pub(super) fn worn(x: f32, z: f32) -> f32 {
    towpath(x, z).max(geyser::scald(Vec2::new(x, z)))
}

/// One landmark by its name, its foot at `at`, for [`super::Sight`].
pub(super) fn sight(name: &str, at: Place, art: &mut Art) -> EngineResult<()> {
    match name {
        "steam_clock" => cinderwick::clock::raise(art, at),
        "merry_go_round" => brambleford::carousel::raise(art, at, 0.2),
        "pay_chest" => pay_chest::show(art, at),
        "door_walls" => crate::dungeon::delves::show_walls(art, at),
        "ambushes" => crate::dungeon::delves::show_ambushes(art, at),
        "traps" => crate::dungeon::delves::show_traps(art, at),
        "webs" => crate::dungeon::delves::show_webs(art, at),
        "secrets" => crate::dungeon::delves::show_secrets(art, at),
        "dungeon_chests" => crate::dungeon::delves::show_chests(art, at),
        "balloon" => balloon::raise(art, at, 0.2),
        "war_gong" => grom_vash::gong::raise(art, at),
        "geyser" => geyser::raise(art, Vec2::new(at.position.x, at.position.z), |_, _| 0.),
        "sundial" => solkara::dial::raise(art, Place { position: at.position + Vec3::Y * 0.16, ..at }, 0.16),
        "ore_mine" => holds::forge::mine::build(art, at),
        _ => Err(EngineError::InvalidValue(format!("no landmark {name:?}"))),
    }
}

/// Keep the same mineral variation across new quays and ancient ruins.
/// Each site can still apply its own weathering after this base finish.
pub(crate) fn limestone(mesh: &mut Mesh) -> EngineResult<()> {
    mesh.set_surface_material(SurfaceMaterial::STONE.with_variation(48., 5.));
    texture_layer(FacadeLayer::Limestone).apply_triplanar(mesh)
}

// One frame for all cross beams, stringers, rail spans and inclined colliders.
// a and b are on the centreline. Lift is measured normal to the span.
pub(crate) fn span(a: Vec3, b: Vec3, lift: f32) -> Place {
    let d = b - a;
    let mut p = Place::default()
        .with_yaw_deg(flat::yaw_of(d))
        .with_pitch_deg(-d.y.atan2(d.x.hypot(d.z)).to_degrees());
    p.position = (a + b) * 0.5 + p.to_matrix().transform_vector3(Vec3::Y * lift);
    p
}

pub(crate) fn beam(m: &mut Mesh, a: Vec3, b: Vec3, size: f32, color: Color) -> EngineResult<()> {
    let frame = span(a, b, 0.0);
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| frame.to_matrix().transform_vector3(v));
    let half = Vec3::new(size, size, a.distance(b) + 0.015) * 0.5;
    crate::dungeon::add_turned_box(m, frame.position, axes, half, color)
}

// The water pass draws translucent faces only. Vertex alpha carries
// depth in metres at the spring material's one-metre depth scale.
fn wet(mesh: &mut Mesh, at: Vec3, depth: f32) -> EngineResult<engine::mesh::PointId> {
    let point = mesh.add_point(at)?;
    mesh.set_point_color(
        point,
        Color::rgba(166, 215, 208, (depth.clamp(0.01, 0.9) * 255.) as u8),
    )?;
    Ok(point)
}

/// One analytic water material for the lifetime of this world's town stream.
/// Materials belong to the world and are shared across visits to every town.
#[derive(Default)]
pub(super) struct TownMaterials {
    spring: Option<engine::texture::WaterMaterialId>,
    glass: Option<CustomMaterialId>,
    stained: Option<CustomMaterialId>,
    lava: Option<CustomMaterialId>,
    pub(super) oils: Option<CustomMaterialId>,
    pub(super) resonance: Option<u8>,
    pub(super) ascension: Option<CustomMaterialId>,
    falls: Option<engine_waterfalls::WaterfallMaterial>,
}

impl TownMaterials {
    pub(super) fn well_light(&mut self, world: &mut World) -> EngineResult<CustomMaterialId> {
        Ok(match self.ascension {
            Some(id) => id,
            None => *self.ascension.insert(world.add_material(super::canopy::ascension())?),
        })
    }

    pub(super) fn install_fall(
        &mut self,
        world: &mut World,
        here: &mut Here,
        fall: engine_waterfalls::PreparedFall,
    ) -> EngineResult<()> {
        let material = match &self.falls {
            Some(m) => m,
            None => self.falls.insert(engine_waterfalls::WaterfallMaterial::register(world)?),
        };
        here.falls.push(material.install(world, fall)?);
        Ok(())
    }

    pub(super) fn glass(&mut self, world: &mut World) -> EngineResult<CustomMaterialId> {
        if let Some(id) = self.glass {
            return Ok(id);
        }
        let id = world.add_material(engine_canopy::glass())?;
        self.glass = Some(id);
        Ok(id)
    }

    /// Crystal with light behind it, glowing in its own colours.
    pub(super) fn stained(&mut self, world: &mut World) -> EngineResult<CustomMaterialId> {
        if let Some(id) = self.stained {
            return Ok(id);
        }
        let id = world.add_material(engine_canopy::stained_glass())?;
        self.stained = Some(id);
        Ok(id)
    }

    fn oils(&mut self, world: &mut World) -> EngineResult<CustomMaterialId> {
        if let Some(id) = self.oils {
            return Ok(id);
        }
        let id = world.add_material(crate::pictures::oil())?;
        self.oils = Some(id);
        Ok(id)
    }

    fn lava(&mut self, world: &mut World) -> EngineResult<CustomMaterialId> {
        if let Some(id) = self.lava {
            return Ok(id);
        }
        let id = world.add_material(lava_run::skin())?;
        self.lava = Some(id);
        Ok(id)
    }

    fn bind_spring(&mut self, world: &mut World, id: EntityId) -> EngineResult<()> {
        let material = match self.spring {
            Some(m) => m,
            None => {
                let m = world.create_water_material(engine::texture::WaterMaterialDesc {
                    shallow: rgb(72, 143, 138),
                    deep: rgb(20, 80, 85),
                    depth_scale_m: 1.,
                    wave_length_m: 0.57,
                    wave_steepness: 0.268,
                    wave_speed_m_s: 0.16,
                    foam_width_m: 0.075,
                    glint: 0.42,
                })?;
                self.spring = Some(m);
                m
            }
        };
        world.set_entity_material(id, Some(engine::world::SurfaceMaterialRef::Water(material)))
    }
}

/// Mutate only via Art::add, Art::solid and Art::wheel during preparation,
/// then drain via Art::spawn_some. Neither callers nor recipes own handles.
#[derive(Default, engine_shelf::Keep)]
pub(crate) struct Art {
    // Plot ids reserved by the harbour. Consumed on the planning worker.
    pub(super) industrial_roofs: Vec<usize>,
    archive: Option<athenaeum::Desk>,
    galley: Option<Box<galley::Logbook>>,
    rounds: Option<Box<quays::Rounds>>,
    canopy: Option<Box<super::canopy::Build>>,
    pub(super) palace: Option<Box<super::palace::Build>>,
    meshes: Vec<(Pieces, Place, Motion)>,
    // The batch in `meshes` that holds every piece with its own levels of
    // detail. Mutate only via Art::levels.
    sets: Option<usize>,
    glass: Vec<(PreparedMesh, Place)>,
    /// Lava in its channels, drawn by the volcano's own shader.
    lava: Vec<(PreparedMesh, Place)>,
    /// Canvases that wake (`crate::pictures`).
    oils: Vec<(PreparedMesh, Place)>,
    crowns: Vec<(Vec<(PreparedMesh, f32)>, Vec<Place>)>,
    homes: Vec<Home>,
    // Mutate only via Art::emitter and Art::spawn_some.
    /// Sources: when they run, and how white if they are spray.
    effects: Vec<(ParticleEmitter, Option<When>, Option<f32>)>,
    fixtures: Vec<(Lamp, Exposure)>,
    // Mutate only via Art::voice, Art::strike and Art::spawn_some.
    voices: Vec<(&'static str, Vec3)>,
    strikes: Vec<Strike>,
    // Install each GPU cascade after its pools. Active handles live in Here.
    falls: Vec<engine_waterfalls::PreparedFall>,
    // Still water and optional short trickles below the GPU drop minimum.
    springs: Vec<(Option<PreparedMesh>, Place, Vec<ParticleEmitter>, Vec<StillWater>)>,
    leaves: Option<(Vec<(PreparedMesh, f32)>, Place)>,
    solids: Vec<(Place, Vec3)>,
    // Mutate only via outpost. Each remote cluster gets its own walk raster.
    outposts: Vec<Vec<(Place, Vec3)>>,
    pub(crate) lamps: Vec<Vec3>,
    pub(crate) steam: Vec<Vec3>,
    pub(super) lanterns: Vec<Vec3>,
    pub(crate) doors: Vec<DoorSite>,
}

#[derive(engine_shelf::Keep)]
enum Pieces {
    /// With a solid, whoever stands on it rides along.
    Moving(PreparedMesh, Option<SolidMesh>),
    Fixed(Vec<Part>),
}

/// About how long the boxes along a piece are (m).
pub(super) const CELL_M: f32 = 0.35;

#[derive(engine_shelf::Keep)]
struct Part {
    at: Place,
    /// What stops a walker where the landmark's own boxes leave it open:
    /// filled by [`Art::close_gaps`].
    bodies: Vec<Solid>,
    levels: Vec<(PreparedMesh, f32)>,
    detail: bool,
    /// Also the floor of the homes that stand on it, seen from indoors
    /// when every door is shut.
    indoors: bool,
}

enum Location {
    Shared,
    Inside(RoomId),
    Outside,
}

impl Part {
    fn spawn(self, world: &mut World, here: &mut Here, location: Location) -> EngineResult<()> {
        let id = world.spawn_lod_prepared(self.levels)?;
        here.spawned.sets.push(id);
        world.set_lod_places(id, &[self.at])?;
        world.set_lod_detail_unload(id, true)?;
        if !self.bodies.is_empty() {
            here.spawned.bodies.push(world.add_solids(self.bodies)?);
        }
        for e in world.lod_levels(id)? {
            world.set_name(e, "landmark");
            if self.detail {
                world.set_casts_shadow(e, false)?;
            }
            match location {
                Location::Inside(room) => world.set_room(e, Some(room))?,
                Location::Outside => world.set_exterior(e, true)?,
                Location::Shared => {}
            }
        }
        Ok(())
    }
}

#[derive(engine_shelf::Keep)]
struct Home {
    at: Place,
    space: Room,
    door: DoorSite,
    shell: Vec<(PreparedMesh, f32)>,
    trim: Vec<(PreparedMesh, f32)>,
    inside: [PreparedMesh; 2],
    /// What stops a walker where the boxes laid by hand leave it open.
    bodies: Vec<Solid>,
}

impl DoorSite {
    /// Whether the middle of a body lies in the way in, a step before or
    /// behind the sill.
    fn bars(&self, solid: &Solid) -> bool {
        let (Solid::Box { center, .. } | Solid::Post { foot: center, .. }) = *solid;
        let d = Quat::from_rotation_y(-self.yaw_deg.to_radians()) * (center - self.at);
        d.x.abs() < self.width * 0.5 && d.z.abs() < 0.9 && (0. ..self.height).contains(&d.y)
    }
}

impl Home {
    fn spawn(self, world: &mut World, here: &mut Here) -> EngineResult<()> {
        let room = world.add_room(Room {
            center: self.at.to_matrix().transform_point3(self.space.center),
            rotation: Quat::from_rotation_y(self.at.yaw_degrees.to_radians()),
            ..self.space
        })?;
        here.cottages.push(room);
        // The door is the only way to look in or out: the walls are solid
        // behind the panes, whose glow and daylight are painted on both sides.
        let d = self.door;
        let normal = Quat::from_rotation_y(d.yaw_deg.to_radians()) * Vec3::Z;
        let id = world.add_opening(
            Opening::rect(room, None, d.at, normal, d.width, d.height),
            true,
        )?;
        here.spawned.doors.push((d.at, id));
        here.spawned.bodies.push(world.add_solids(self.bodies)?);
        // The enclosing walls and window frames are seen from both sides.
        Part {
            at: self.at,
            levels: self.shell,
            detail: false,
            indoors: true,
            bodies: vec![],
        }
        .spawn(world, here, Location::Shared)?;
        Part {
            at: self.at,
            levels: self.trim,
            detail: true,
            indoors: true,
            bodies: vec![],
        }
        .spawn(world, here, Location::Shared)?;
        for mesh in self.inside {
            Part {
                at: self.at,
                levels: vec![(mesh, 70.)],
                detail: false,
                indoors: true,
                bodies: vec![],
            }
            .spawn(world, here, Location::Inside(room))?;
        }
        Ok(())
    }
}

impl Art {
    pub(super) fn canopy(build: super::canopy::Build) -> Self {
        Self { canopy: Some(Box::new(build)), ..Self::default() }
    }

    pub(super) fn prepare(
        id: &str,
        plan: &TownPlan,
        land: &Continent,
    ) -> EngineResult<Option<Self>> {
        let mut art = Self::default();
        if let Some(site) = land.holds.iter().find(|h| land.map.places[h.town].id == id) {
            holds::build(*site, &land.map.places[site.town].venues, &mut art)?;
            return Ok(Some(art));
        }
        match id {
            "valenport" => valenport::build(plan, land, &mut art)?,
            "solkara" => solkara::build(land, &mut art)?,
            "cinderwick" => {
                cinderwick::build(plan, land, &mut art)?;
                if let Some(bridge) = Concord::find(land) {
                    bridge.build(&mut art, land)?;
                }
            }
            "grom_vash" => grom_vash::build(plan, land, &mut art)?,
            "brambleford" => brambleford::build(plan, land, &mut art)?,
            "sulfur_basin" => geyser::build(land, &mut art)?,
            "wayfarers_rest" => balloon::build(land, &mut art)?,
            _ => return Ok(None),
        }
        Ok(Some(art))
    }

    pub(super) fn glass(&mut self, mesh: Mesh, place: Place) {
        for (offset, part, _) in mesh.spatial_parts(32., 0.) {
            let mut at = place;
            at.position = place.to_matrix().transform_point3(offset);
            self.glass.push((part.prepare(), at));
        }
    }

    /// A canvas of the Athenaeum.
    pub(super) fn oil(&mut self, mesh: Mesh, place: Place) {
        self.oils.push((mesh.prepare(), place));
    }

    /// One worker-built model for the whole stand. Root positions are
    /// local to the landmark, with individual heights in metres.
    pub(super) fn plant(
        &mut self,
        at: Place,
        species: TreeSpecies,
        variant: u32,
        roots: Vec<(Vec3, f32)>,
    ) -> EngineResult<()> {
        if !roots.is_empty() {
            let tree = engine::vegetation::tree_model(species, variant)?;
            let frame = at.to_matrix();
            let places = roots
                .into_iter()
                .enumerate()
                .map(|(i, (p, h))| {
                    let p = frame.transform_point3(p);
                    Place::new(p.x, p.y, p.z)
                        .with_scale(h / tree.height)
                        .with_yaw_deg(i as f32 * 137.5)
                })
                .collect();
            self.crowns(
                vec![(tree.mid.prepare(), 98.), (tree.far.prepare(), 700.)],
                places,
            );
        }
        Ok(())
    }

    pub(super) fn crowns(&mut self, levels: Vec<(PreparedMesh, f32)>, places: Vec<Place>) {
        self.crowns.push((levels, places));
    }

    pub(crate) fn add(&mut self, mesh: Mesh, place: Place) {
        self.fixed(mesh, place, false);
    }

    /// A deck that is the floor of the homes on it too: it stays drawn while
    /// the camera is in one of them with the door shut.
    pub(crate) fn deck(&mut self, mesh: Mesh, place: Place) {
        self.split(mesh, place, false, true);
    }

    pub(crate) fn home(
        &mut self,
        at: Place,
        space: Room,
        door: DoorSite,
        [shell, trim, lining, furniture]: [Mesh; 4],
    ) {
        #[cfg(test)]
        crate::flicker::placed(at);
        let far = shell.simplified(0.35);
        // The panes that glow at night go as far as the walls.
        let panes = trim.simplified(0.35);
        self.homes.push(Home {
            shell: vec![(shell.prepare(), 185.), (far.prepare(), 850.)],
            at,
            space,
            door,
            trim: vec![(trim.prepare(), 120.), (panes.prepare(), 850.)],
            inside: [lining.prepare(), furniture.prepare()],
            bodies: vec![],
        });
    }

    // Keep material batches on the worker, split their draw bounds into
    // local cells. Only explicitly disposable decoration loses its shadow.
    fn fixed(&mut self, mesh: Mesh, place: Place, detail: bool) {
        self.split(mesh, place, detail, false);
    }

    fn split(&mut self, mesh: Mesh, place: Place, detail: bool, indoors: bool) {
        #[cfg(test)]
        crate::flicker::placed(place);
        let mut parts = Vec::new();
        for (offset, part, _) in mesh.spatial_parts(48., 0.) {
            let mut at = place;
            at.position = place.to_matrix().transform_point3(offset);
            let mut levels = Vec::new();
            if !detail && part.face_count() > 2500 {
                let far = part.simplified(0.35);
                levels.push((part.prepare(), 265.));
                levels.push((far.prepare(), 2400.));
            } else {
                levels.push((part.prepare(), if detail { 95. } else { 2400. }));
            }
            parts.push(Part { at, levels, detail, indoors, bodies: vec![] });
        }
        if !parts.is_empty() {
            self.meshes
                .push((Pieces::Fixed(parts), place, Motion::Still));
        }
    }

    /// One piece with its own levels of detail, nearest first: for work too
    /// big to thin out by itself (stone drawn block by block near by). All
    /// such pieces share one batch, so they arrive a few a frame under the
    /// same vertex cap as every other fixed piece.
    fn levels(&mut self, levels: Vec<(Mesh, f32)>, at: Place) {
        #[cfg(test)]
        crate::flicker::placed(at);
        let levels = levels.into_iter().map(|(m, reach)| (m.prepare(), reach)).collect();
        let part = Part { at, levels, detail: false, indoors: false, bodies: vec![] };
        let batch = *self.sets.get_or_insert_with(|| {
            self.meshes.push((Pieces::Fixed(Vec::new()), at, Motion::Still));
            self.meshes.len() - 1
        });
        if let (Pieces::Fixed(parts), _, _) = &mut self.meshes[batch] {
            parts.push(part);
        }
    }

    /// Every piece as one meets it close by, for a check of the whole town.
    /// Of pieces that take each other's place only the first set is in it.
    #[cfg(test)]
    pub(super) fn near(&self) -> impl Iterator<Item = (Place, &PreparedMesh)> {
        let instead = |m: &Motion| match m {
            Motion::Galley(d) => *d == galley::Detail::Auction,
            Motion::Quay(_, quays::Part::Dinner(i)) => *i > 0,
            _ => false,
        };
        let there = self.meshes.iter().filter(move |(_, _, m)| !instead(m));
        let fixed = there.flat_map(|(pieces, at, _)| match pieces {
            Pieces::Fixed(parts) => {
                parts.iter().filter_map(|p| Some((p.at, &p.levels.first()?.0))).collect()
            }
            Pieces::Moving(m, _) => vec![(*at, m)],
        });
        let homes = self.homes.iter().flat_map(|h| {
            let [a, b] = &h.inside;
            [&h.shell[0].0, &h.trim[0].0, a, b].map(|m| (h.at, m))
        });
        // Glass is stored separately for its shader, but still depth-tests
        // against the rest of the town (notably the Athenaeum's arches).
        // Keep architectural trim appended later at the end of the iterator.
        let glass = self.glass.iter().map(|(mesh, at)| (*at, mesh));
        homes.chain(glass).chain(fixed)
    }

    /// Fixed pieces in all batches: each is one set of levels in the world.
    #[cfg(test)]
    fn parts(&self) -> usize {
        self.meshes
            .iter()
            .map(|(pieces, _, _)| match pieces {
                Pieces::Fixed(parts) => parts.len(),
                Pieces::Moving(..) => 1,
            })
            .sum()
    }

    /// Triangles in the nearest level of every fixed piece.
    #[cfg(test)]
    fn faces(&self) -> usize {
        let near = |p: &Part| p.levels.first().map_or(0, |(m, _)| m.triangle_count());
        self.meshes
            .iter()
            .map(|(pieces, _, _)| match pieces {
                Pieces::Fixed(parts) => parts.iter().map(near).sum(),
                Pieces::Moving(m, _) => m.triangle_count(),
            })
            .sum()
    }

    // One trained canopy per town, prepared with the buildings and
    // evicted through the same list as the settlement's wild ivy.
    fn ivy(&mut self, model: IvyModel, at: Place) {
        self.leaves = Some((vec![(model.near.prepare(), 50.), (model.far.prepare(), 260.)], at));
    }

    /// A finished model of the game's props, its foot at `at`, solid to
    /// walkers where it is more than a step high.
    fn prop(&mut self, file: &str, at: Place) -> EngineResult<()> {
        let root = crate::pockets::props_dir();
        let mesh = crate::material_assets::mesh(root.join(file), &root)?;
        if let Some((a, b)) = mesh.bounds() {
            let half = (b - a) * 0.5 * at.scale;
            if half.y > 0.3 {
                let position = at.to_matrix().transform_point3((a + b) * 0.5);
                self.solid(Place { position, scale: 1., ..at }, half * Vec3::new(0.9, 1., 0.9));
            }
        }
        self.fixed(mesh, at, false);
        Ok(())
    }

    pub(crate) fn solid(&mut self, place: Place, half: Vec3) {
        self.solids.push((place, half));
    }

    fn emitter(&mut self, emitter: ParticleEmitter) {
        self.effects.push((emitter, None, None));
    }

    /// A lasting sound at `at`: a kind of `ambience.emitters` in data/sounds.json.
    fn voice(&mut self, kind: &'static str, at: Vec3) {
        self.voices.push((kind, at));
    }

    /// A sound each time the world's clock enters `when`: a name of
    /// `ambience.landmarks` in data/sounds.json.
    fn strike(&mut self, name: &'static str, at: Vec3, when: When) {
        self.strikes.push(Strike { name, at, when, on: None });
    }

    /// A source that runs only while the world's clock says so.
    fn emitter_when(&mut self, emitter: ParticleEmitter, when: When) {
        self.effects.push((emitter, Some(when), None));
    }

    /// Spray by the world's clock: light comes through it, so it is white
    /// against the sun too, and as dim as the night at night.
    fn spray_when(&mut self, emitter: ParticleEmitter, white: f32, when: When) {
        self.effects.push((emitter, Some(when), Some(white)));
    }

    fn spring(
        &mut self,
        falls: Mesh,
        place: Place,
        spray: Vec<ParticleEmitter>,
        pools: Vec<StillWater>,
    ) {
        let falls = (falls.point_count() > 0).then(|| falls.prepare());
        self.springs.push((falls, place, spray, pools));
    }

    fn wheel(&mut self, mesh: Mesh, place: Place, degrees_per_sec: f32) {
        self.animate(mesh, place, Motion::Spin(degrees_per_sec));
    }

    fn animate(&mut self, mesh: Mesh, place: Place, motion: Motion) {
        #[cfg(test)]
        crate::flicker::placed(place);
        self.meshes
            .push((Pieces::Moving(mesh.prepare(), None), place, motion));
    }

    /// A moving floor: `solid` is what one meets of `mesh`, in its frame.
    fn ride(&mut self, mesh: Mesh, solid: Mesh, place: Place, motion: Motion) -> EngineResult<()> {
        #[cfg(test)]
        crate::flicker::placed(place);
        let solid = SolidMesh::new(&solid.prepare(), &place)?;
        self.meshes.push((Pieces::Moving(mesh.prepare(), Some(solid)), place, motion));
        Ok(())
    }

    fn outpost(&mut self, draw: impl FnOnce(&mut Self) -> EngineResult<()>) -> EngineResult<()> {
        let start = self.solids.len();
        draw(self)?;
        if self.solids.len() > start {
            self.outposts.push(self.solids.split_off(start));
        }
        Ok(())
    }

    pub(crate) fn boxes(solids: &[(Place, Vec3)]) -> impl Iterator<Item = SolidBox> + '_ {
        solids.iter().map(|(p, h)| SolidBox {
            center: p.position.to_array().map(f64::from),
            half: h.to_array().map(f64::from),
            yaw_deg: p.yaw_degrees.into(),
            pitch_deg: -f64::from(p.pitch_degrees),
        })
    }

    #[cfg(test)]
    fn cover(&self) -> impl Iterator<Item = SolidBox> + '_ {
        Self::boxes(&self.solids).chain(self.outposts.iter().flat_map(|post| Self::boxes(post)))
    }

    /// The bodies `close_gaps` read off its fixed parts.
    fn bodies(&self) -> impl Iterator<Item = &Solid> {
        let fixed = self.meshes.iter().filter_map(|(pieces, _, _)| match pieces {
            Pieces::Fixed(parts) => Some(parts),
            Pieces::Moving(..) => None,
        });
        fixed.flatten().flat_map(|part| &part.bodies)
    }

    /// Keep a single sparse sight index. A rectangular town walk grid that
    /// spans every isolated outpost would mask the field map between them.
    pub(super) fn prepare_cover(
        &self,
        mut solids: Vec<SolidBox>,
        floor: impl Fn(f32, f32) -> f32,
    ) -> super::PreparedCover {
        use crate::nav::WalkMap;
        use std::sync::Arc;
        solids.extend(Self::boxes(&self.solids));
        let mut walk = Vec::with_capacity(self.outposts.len() + 1);
        walk.push(Arc::new(WalkMap::town(&solids, &floor)));
        for post in &self.outposts {
            let start = solids.len();
            solids.extend(Self::boxes(post));
            walk.push(Arc::new(WalkMap::town(&solids[start..], &floor)));
        }
        // The 2D walk grid below must remain independent of the elevated streets.
        if let Some(canopy) = &self.canopy {
            solids.extend(canopy.cover());
        }
        if let Some(house) = &self.palace {
            solids.extend(house.cover());
        }
        super::PreparedCover {
            sight: crate::space::TownCover::new(solids),
            walk,
        }
    }

    /// Reads bodies off everything drawn that stands still, where neither the
    /// boxes laid by hand here nor those of the `town` stop a walker. Slow: on
    /// the town's worker, once everything is laid.
    pub(super) fn close_gaps(
        &mut self,
        town: Vec<SolidBox>,
        land: &Continent,
    ) -> EngineResult<()> {
        use engine::solids::gaps::Gaps;
        let canopy = self.canopy.iter().flat_map(|c| c.cover());
        let town = town.into_iter().chain(canopy).map(|b| {
            let [x, y, z] = b.center.map(|v| v as f32);
            let at = Place::new(x, y, z).with_yaw_deg(b.yaw_deg as f32).with_pitch_deg(-b.pitch_deg as f32);
            (at, Vec3::from_array(b.half.map(|v| v as f32)))
        });
        let laid = self.solids.iter().chain(self.outposts.iter().flatten()).copied();
        let height = |x: f32, z: f32| land.drawn_height(x, z);
        // (The cellars of the Athenaeum, a sewer's shaft.)
        let hollow = |p: Vec3| {
            let at = p.to_array();
            land.cellars().is_some_and(|c| c.open(at) > 0.)
                || land.dungeons.iter().any(|w| w.covers(p.x, p.z) && w.drawn_open(at) > 0.)
        };
        self.close(&Gaps::on_land(town.chain(laid), &height).but_open(&hollow))
    }

    fn close(&mut self, gaps: &engine::solids::gaps::Gaps) -> EngineResult<()> {
        use engine::solids::fit::fit;
        if let Some(canopy) = &mut self.canopy {
            canopy.close_gaps(gaps)?;
        }
        for home in &mut self.homes {
            let drawn = home.shell.first().into_iter().chain(home.trim.first()).map(|(mesh, _)| mesh);
            let drawn: Vec<_> = drawn.chain(&home.inside).collect();
            let bodies = build_all(&drawn, |mesh| Ok(gaps.close(&fit(mesh.built(), CELL_M), &home.at)))?;
            home.bodies = bodies.into_iter().flatten().filter(|b| !home.door.bars(b)).collect();
        }
        let parts = self.meshes.iter_mut().filter_map(|(pieces, _, _)| match pieces {
            Pieces::Fixed(parts) => Some(parts),
            Pieces::Moving(..) => None,
        });
        let mut parts: Vec<&mut Part> = parts.flatten().collect();
        let bodies = build_all(&parts, |part| {
            let near = part.levels.first();
            Ok(near.map_or(vec![], |(mesh, _)| gaps.close(&fit(mesh.built(), CELL_M), &part.at)))
        })?;
        for (part, bodies) in parts.iter_mut().zip(bodies) {
            part.bodies = bodies;
        }
        Ok(())
    }

    pub(super) fn spawn_some(
        &mut self,
        world: &mut World,
        here: &mut Here,
        materials: &mut TownMaterials,
        limit: usize,
    ) -> EngineResult<bool> {
        if let Some(build) = &mut self.canopy {
            if !build.spawn_some(world, here, materials)? {
                return Ok(false);
            }
            self.canopy = None;
        }
        if let Some(house) = &mut self.palace {
            if !house.spawn_some(world, here, materials)? {
                return Ok(false);
            }
            self.palace = None;
        }
        if let Some(rounds) = self.rounds.take() {
            here.rounds = Some(rounds);
        }
        here.voices.append(&mut self.voices);
        here.strikes.append(&mut self.strikes);
        if let Some(book) = self.galley.take() {
            here.galley = Some(book);
        }
        if let Some(desk) = self.archive.take() {
            here.reader = Some(desk.spawn(world, here)?);
            return Ok(false);
        }
        if self.solids.is_empty() {
            self.solids = self.outposts.pop().unwrap_or_default();
        }
        if !self.solids.is_empty() {
            for _ in 0..limit.max(1) {
                let Some((p, h)) = self.solids.pop() else {
                    break;
                };
                here.spawned.solids.push(world.add_collider_box(p, h)?);
            }
            return Ok(false);
        }
        if let Some((levels, places)) = self.crowns.pop() {
            let id = world.spawn_lod_prepared(levels)?;
            here.spawned.sets.push(id);
            world.set_lod_places(id, &places)?;
            world.set_lod_detail_unload(id, true)?;
            return Ok(false);
        }
        if !self.glass.is_empty() {
            let material = materials.glass(world)?;
            for _ in 0..4 {
                let Some((mesh, at)) = self.glass.pop() else { break };
                here.shine(world, mesh, at, material)?;
            }
            return Ok(false);
        }
        if let Some((mesh, at)) = self.oils.pop() {
            let material = materials.oils(world)?;
            here.shine(world, mesh, at, material)?;
            return Ok(false);
        }
        if let Some((mesh, at)) = self.lava.pop() {
            let material = materials.lava(world)?;
            here.shine(world, mesh, at, material)?;
            // (One sinks into it, and burns.)
            if let Some(lava) = here.spawned.panes.last() {
                world.set_passable(*lava, true)?;
            }
            return Ok(false);
        }
        if let Some((levels, at)) = self.leaves.take() {
            let id = world.spawn_lod_prepared(levels)?;
            here.spawned.sets.push(id);
            world.set_lod_places(id, &[at])?;
            return Ok(false);
        }
        if !self.fixtures.is_empty() {
            for _ in 0..limit.max(1) {
                let Some((lamp, exposure)) = self.fixtures.pop() else { break };
                here.effects.fixture(world, lamp, exposure)?;
            }
            return Ok(false);
        }
        if let Some((emitter, when, spray)) = self.effects.pop() {
            here.effects.timed(world, emitter, 240., when, spray)?;
            return Ok(false);
        }
        if let Some((falls, place, spray, pools)) = self.springs.pop() {
            if let Some(mesh) = falls {
                let id = world.place_prepared(mesh, place)?;
                here.spawned.panes.push(id);
                materials.bind_spring(world, id)?;
            }
            for pool in pools {
                here.still.push(world.add_still_water(pool)?);
            }
            for emitter in spray {
                here.effects.add(world, emitter, 240.)?;
            }
            return Ok(false);
        }
        if let Some(fall) = self.falls.pop() {
            materials.install_fall(world, here, fall)?;
            return Ok(false);
        }
        if let Some(home) = self.homes.pop() {
            home.spawn(world, here)?;
            return Ok(false);
        }
        if let Some((Pieces::Fixed(parts), _, _)) = self.meshes.last_mut() {
            // One material at a time, with a cap for small, sparse cells.
            let mut vertices = 0;
            for _ in 0..8 {
                let Some(part) = parts.pop() else {
                    break;
                };
                vertices += part
                    .levels
                    .iter()
                    .map(|(m, _)| m.vertex_count())
                    .sum::<usize>();
                let location = if part.indoors { Location::Shared } else { Location::Outside };
                part.spawn(world, here, location)?;
                if vertices >= 50000 || world.picture_budget_spent() {
                    break;
                }
            }
            if parts.is_empty() {
                self.meshes.pop();
            }
        } else if let Some((Pieces::Moving(mesh, solid), place, motion)) = self.meshes.pop() {
            here.piece_in_motion(world, (mesh, solid), place, motion)?;
        }
        Ok(self.meshes.is_empty())
    }
}

impl Here {
    /// A piece that moves by the clock, by a dial or by a quest.
    fn piece_in_motion(
        &mut self,
        world: &mut World,
        (mesh, solid): (PreparedMesh, Option<SolidMesh>),
        place: Place,
        motion: Motion,
    ) -> EngineResult<()> {
        // Until the first host snapshot, show the surveyed pose so a
        // restored sight never flicks back to the start of its travel.
        let (initial, phase) = match motion {
            Motion::Dial(part) => {
                let t = self.tide.0.unwrap_or(1.);
                (part.pose(place, t), t)
            }
            _ => (place, 0.),
        };
        let id = world.place_prepared(mesh, initial)?;
        if let Motion::Dial(part) = motion {
            part.sync_sight(world, id, self.tide.0)?;
        }
        world.set_name(id, "moving piece");
        self.spawned.panes.push(id);
        if let Some(solid) = solid {
            world.add_body(id, Body::kinematic().shape(BodyShape::Solid(solid)))?;
        }
        if let Motion::Quay(index, part) = motion {
            self.rounds.as_mut().expect("quay without rounds").register(world, id, place, index, part)?;
        } else if let Motion::Galley(detail) = motion {
            self.galley.as_mut().expect("galley without log").register(world, id, detail)?;
        } else if !matches!(motion, Motion::Still) {
            self.wheels.push(Wheel {
                id,
                place,
                motion,
                phase,
            });
        }
        Ok(())
    }
}

#[derive(Clone, Copy, engine_shelf::Keep)]
enum Motion {
    Still,
    Spin(f32),
    Revolve(f32),
    Float,
    Cargo,
    Cable,
    Dial(Instrument),
    Galley(galley::Detail),
    Quay(usize, quays::Part),
    /// Where it is follows from the world's clock alone, so everyone in a
    /// party sees the same, and it is right again after a reload. The number
    /// tells pieces that share a course apart.
    Timed(Course, f32),
}

/// A sound at the start of a stretch of the world's clock.
#[derive(engine_shelf::Keep)]
pub(super) struct Strike {
    name: &'static str,
    at: Vec3,
    when: When,
    /// Whether it was in that stretch when last asked. A town drawn in the
    /// middle of one does not strike.
    on: Option<bool>,
}

impl Strike {
    pub(super) fn heard(&mut self, now: Moment) -> Option<(&'static str, Vec3)> {
        let on = (self.when)(now);
        let begins = self.on.replace(on) == Some(false) && on;
        begins.then_some((self.name, self.at))
    }
}

/// The place of a moving piece at a moment, from the place it was built at.
type Course = fn(Place, Moment, f32) -> Place;

/// One clock for both moving parts, even when they arrive on different
/// frames. Mutate only via TideDial::advance from the host's permanent clue.
#[derive(Default)]
pub(super) struct TideDial(Option<f32>);

impl TideDial {
    pub(super) fn advance(&mut self, open: bool, dt: f32) -> f32 {
        let t = match (self.0, open) {
            (_, false) => 0.,
            // Rejoining, reloading or streaming the pier back in never
            // replays an interaction the observer did not witness.
            (None, true) => 1.,
            (Some(t), true) => (t + dt.max(0.) / 1.65).min(1.),
        };
        self.0 = Some(t);
        t
    }
}

#[derive(Clone, Copy, engine_shelf::Keep)]
enum Instrument {
    Hand,
    Glimmer(Vec3), // inspection pier origin, in world space
}

impl Instrument {
    const FIRST_LIGHT: f32 = 0.48;

    fn pose(self, mut at: Place, t: f32) -> Place {
        let ease = engine::ease::ease::<f32>;
        match self {
            Self::Hand => {
                // Zero yaw is the surveyed bearing. The arm is modelled
                // relative to the axle, so the counterweight travels too.
                at.yaw_degrees += 76. * (1. - ease(t / 0.58));
                at
            }
            Self::Glimmer(_) => {
                // First appears in the fork, then slips beneath it.
                let drift = ease((t - 0.58) / 0.42);
                at.position += Vec3::new(1.12, -0.61, 0.) * drift;
                at.with_scale(ease((t - Self::FIRST_LIGHT) / 0.13).max(0.001))
            }
        }
    }
}

/// Mutate only via Wheel::advance while the owning town is drawn.
pub(super) struct Wheel {
    id: EntityId,
    place: Place,
    motion: Motion,
    phase: f32,
}

impl Wheel {
    pub(super) fn advance(
        &mut self,
        world: &mut World,
        dt: f32,
        tide: f32,
        now: Moment,
    ) -> EngineResult<()> {
        let mut next = self.place;
        match self.motion {
            Motion::Dial(part) => {
                // The observer can leave or return after the dial has stopped.
                part.sync_sight(world, self.id, Some(tide))?;
                if self.phase == tide {
                    return Ok(());
                }
                self.phase = tide;
                next = part.pose(self.place, tide);
            }
            _ if dt <= 0.
                || self.place.position.distance_squared(world.camera().eye()) > 300. * 300. =>
            {
                return Ok(())
            }
            Motion::Still | Motion::Galley(_) | Motion::Quay(..) => return Ok(()),
            Motion::Timed(course, k) => next = course(self.place, now, k),
            Motion::Float => {
                self.phase = (self.phase + dt * 0.94).rem_euclid(std::f32::consts::TAU);
                next.position.y += self.phase.sin() * 0.075;
            }
            Motion::Revolve(rate) => {
                self.phase = (self.phase + rate * dt).rem_euclid(360.);
                next.yaw_degrees += self.phase;
            }
            Motion::Spin(rate) => {
                self.phase = (self.phase + rate * dt).rem_euclid(360.);
                next.roll_degrees += self.phase;
            }
            Motion::Cargo | Motion::Cable => {
                self.phase = (self.phase + dt).rem_euclid(11.);
                let (lift, length) = bazaar::travel(self.phase);
                if matches!(self.motion, Motion::Cable) {
                    next.stretch.y = length;
                } else {
                    next.position.y += lift;
                }
            }
        }
        world.set_place(self.id, next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strike_sounds_once_as_its_time_begins() {
        let at = |hours| Moment { hours, seconds: 0., ..Moment::default() };
        let whistle = || Strike { name: "steam_whistle", at: Vec3::Y, when: Moment::striking, on: None };
        let mut clock = whistle();
        let heard = [9.99, 10., 10.01, 10.5, 11.].map(|h| clock.heard(at(h)).is_some());
        assert_eq!(heard, [false, true, false, false, true]);
        assert!(whistle().heard(at(10.01)).is_none(), "whoever arrives late hears the next one");
    }

    #[test]
    fn tide_hand_aligns_before_the_glimmer_parts_and_never_replays_on_reload() {
        let mut clock = TideDial::default();
        let hub = Place::new(9., 4., 1.);
        let ray = Place::new(8., 4.6, 12.);
        let hand = |t| Instrument::Hand.pose(hub, t);
        let light = |t| Instrument::Glimmer(Vec3::ZERO).pose(ray, t);
        let closed = clock.advance(false, 10.);
        let turn = clock.advance(true, 0.4);
        assert!(hand(closed).yaw_degrees > hand(turn).yaw_degrees);
        assert!(hand(turn).yaw_degrees > 0.);
        assert_eq!(hand(turn).position, hub.position);
        assert_eq!(clock.advance(true, 0.), turn, "paused");
        assert_eq!(light(turn).position, ray.position);
        let aligned = clock.advance(true, 0.65);
        assert_eq!(hand(aligned).yaw_degrees, 0.);
        let done = clock.advance(true, 1.);
        assert!(light(done).position.y < light(aligned).position.y);
        assert!(light(done).position.x > light(aligned).position.x);
        assert_eq!(clock.advance(true, 10.), done);
        let restored = TideDial::default().advance(true, 0.);
        assert_eq!(restored, done);
        assert_eq!(hand(restored).yaw_degrees, 0.);
        assert_eq!(light(restored).position, light(done).position);
        let play = include_str!("../play_loop.rs");
        assert!(play.contains("host.mechanism_open(solvane_game::towns::TIDE_DIAL)"));
        let art = include_str!("landmarks/concord/refuge/instruments.rs");
        assert!(!art.contains("set_place(") && !art.contains("mechanism_open("));
    }

    #[test]
    fn distant_beds_have_independent_bounds_and_cast_no_shadows() {
        let mut art = Art::default();
        let mut mesh = Mesh::new();
        for x in [5., 185.] {
            crate::land::quad(
                &mut mesh,
                &Mat4::from_translation(Vec3::X * x),
                [Vec3::ZERO, Vec3::Z, Vec3::X + Vec3::Z, Vec3::X],
                Vec3::Y,
                Color::rgb(200, 100, 10),
            )
            .unwrap();
        }
        art.fixed(mesh, Place::default(), true);
        let mut world = World::new();
        let mut here = Here::default();
        let mut cache = TownMaterials::default();
        while !art
            .spawn_some(&mut world, &mut here, &mut cache, 1)
            .unwrap()
        {}
        assert_eq!(here.spawned.sets.len(), 2);
        for &id in &here.spawned.sets {
            for e in world.lod_levels(id).unwrap() {
                assert!(!world.entity(e).unwrap().casts_shadow());
            }
        }
        assert!(here.take_out_some(&mut world, None, None, f32::INFINITY));
    }

    #[test]
    fn spring_water_reuses_its_material_and_leaves_no_spray() {
        let mut world = World::new();
        let mut cache = TownMaterials::default();
        let initial = world.entity_count();
        let mut last = None;
        for _ in 0..2 {
            let mut here = Here::default();
            let mut art = Art::default();
            let mut mesh = Mesh::new();
            crate::land::quad(
                &mut mesh,
                &Mat4::IDENTITY,
                [Vec3::ZERO, Vec3::Z, Vec3::X + Vec3::Z, Vec3::X],
                Vec3::Y,
                Color::rgba(100, 200, 200, 80),
            )
            .unwrap();
            let pool = StillWater::fill(1., Vec2::ZERO, Vec2::ONE, 0.25, |_, _| Some(0.)).unwrap();
            art.spring(
                mesh,
                Place::default(),
                vec![ParticleEmitter::new(Vec3::ZERO)],
                vec![pool],
            );
            while !art
                .spawn_some(&mut world, &mut here, &mut cache, 1)
                .unwrap()
            {}
            assert_eq!(world.entity_count(), initial + 1);
            assert_eq!(
                world.still_waters().len(),
                1,
                "the pool is Engine still water"
            );
            assert_eq!(world.particles_mut().running(), 1);
            let material = cache.spring.unwrap();
            assert_eq!(last.unwrap_or(material), material);
            last = Some(material);
            assert!(here.take_out_some(&mut world, None, None, f32::INFINITY));
            assert_eq!(world.entity_count(), initial);
            assert_eq!(world.still_waters().len(), 0, "the pool left with the town");
            assert_eq!(world.particles_mut().running(), 0);
        }
    }

    #[test]
    fn distant_outposts_leave_the_intervening_land_grid_in_charge() {
        let mut art = Art::default();
        for x in [-750., 740.] {
            art.outpost(|post| {
                post.solid(Place::new(x, 1., 0.), Vec3::ONE);
                Ok(())
            })
            .unwrap();
        }
        art.solid(Place::new(0., 1., 0.), Vec3::ONE);
        let cover = art.prepare_cover(vec![], |_, _| 0.);
        for x in [-750., 0., 740.] {
            assert!(cover
                .walk
                .iter()
                .any(|map| map.inside(x, 0.) && map.blocked(x, 0.)));
            assert!(cover
                .sight
                .blocks(Vec3::new(x, 0., 0.), Vec3::new(x, 3., 0.)));
        }
        assert!(cover.walk.iter().all(|map| !map.inside(300., 0.)));
    }

    #[test]
    fn landmark_solids_feed_both_sight_and_movement() {
        let mut art = Art::default();
        let p = Place::new(1., 2., 3.).with_yaw_deg(72.).with_pitch_deg(23.);
        art.solid(p, Vec3::new(4., 5., 6.));
        let b = art.cover().next().unwrap();
        assert_eq!(b.center, [1., 2., 3.]);
        assert_eq!(b.half, [4., 5., 6.]);
        assert_eq!((b.yaw_deg, b.pitch_deg), (72., -23.));
        for src in [
            include_str!("landmarks/solkara.rs"),
            include_str!("landmarks/solkara/relief.rs"),
            include_str!("landmarks/solkara/garden.rs"),
            include_str!("landmarks/solkara/lights.rs"),
            include_str!("landmarks/solkara/dial.rs"),
            include_str!("landmarks/machines.rs"),
            include_str!("landmarks/geyser.rs"),
            include_str!("landmarks/cinderwick/clock.rs"),
            include_str!("landmarks/holds/forge/mine.rs"),
            include_str!("landmarks/concord.rs"),
            include_str!("landmarks/concord/refuge.rs"),
            include_str!("landmarks/concord/storm.rs"),
            include_str!("landmarks/concord/mended.rs"),
            include_str!("landmarks/concord/mended/gallery.rs"),
            include_str!("landmarks/concord/mended/ruin.rs"),
            include_str!("landmarks/concord/mended/works.rs"),
            include_str!("landmarks/concord/mended/yard.rs"),
            include_str!("landmarks/concord/teeth.rs"),
            include_str!("landmarks/concord/refuge/instruments.rs"),
            include_str!("landmarks/cinderwick.rs"),
            include_str!("landmarks/cinderwick/galley.rs"),
            include_str!("landmarks/cinderwick/galley/counter.rs"),
            include_str!("landmarks/cinderwick/galley/sign.rs"),
            include_str!("landmarks/cinderwick/galley/hull.rs"),
            include_str!("landmarks/bazaar.rs"),
            include_str!("landmarks/valenport/street/market.rs"),
            include_str!("landmarks/cinderwick/quays/cargo.rs"),
            include_str!("landmarks/cinderwick/quays/props.rs"),
            include_str!("landmarks/cinderwick/trail.rs"),
            include_str!("landmarks/cinderwick/trail/cove.rs"),
            include_str!("landmarks/cinderwick/trail/cove/chest.rs"),
            include_str!("landmarks/cinderwick/trail/springs.rs"),
            include_str!("landmarks/cinderwick/trail/strand.rs"),
            include_str!("landmarks/cinderwick/trail/roost.rs"),
            include_str!("landmarks/cinderwick/trail/works.rs"),
            include_str!("landmarks/brambleford.rs"),
            include_str!("landmarks/brambleford/bank.rs"),
            include_str!("landmarks/brambleford/carousel.rs"),
            include_str!("landmarks/brambleford/garden.rs"),
            include_str!("landmarks/valenport.rs"),
            include_str!("landmarks/valenport/gate.rs"),
            include_str!("landmarks/valenport/street.rs"),
            include_str!("landmarks/valenport/street/shutters.rs"),
            include_str!("landmarks/valenport/ships.rs"),
            include_str!("landmarks/valenport/ships/quay.rs"),
            include_str!("landmarks/valenport/shore.rs"),
            include_str!("landmarks/grom_vash.rs"),
            include_str!("landmarks/grom_vash/crown.rs"),
            include_str!("landmarks/grom_vash/landing.rs"),
            include_str!("landmarks/grom_vash/tents.rs"),
            include_str!("../pineward.rs"),
        ] {
            assert!(!src.contains("add_collider_box(") && !src.contains("place_prepared("));
        }
    }

    pub(super) fn check_quay(towns: &crate::towns::MapTowns, plan: &TownPlan, land: &Continent, art: &Art) {
        use engine::settlement::solids::town_solids_on;
        let height = |x: f64, z: f64| land.height(x as f32, z as f32) as f64;
        let mut solids = town_solids_on(plan, true, &height);
        solids.extend(art.cover());
        let cover = crate::space::TownCover::new(solids);
        let h = plan.harbour.as_ref().unwrap();
        for prop in &plan.farmland.props {
            let [x, z] = prop.at();
            assert!(h.floor(x, z).is_none(), "farm prop in port at {x},{z}");
        }
        let lane = plan.harbour_way().unwrap();
        if let Some(wall) = &plan.wall {
            assert!(wall.gates.iter().any(|g| std::ptr::eq(&plan.streets[g.road], lane)));
        }
        for p in lane.pts.windows(4).step_by(2) {
            for j in 0..32 {
                let t = j as f64 / 32.;
                let x = p[0] + (p[2] - p[0]) * t;
                let z = p[1] + (p[3] - p[1]) * t;
                if let Some(wall) = &plan.wall {
                    assert!(!engine::settlement::town_wall::wall_blocks(wall, x, z, 0.6));
                }
                let y = h.floor(x, z).unwrap_or_else(|| height(x, z));
                let at = Vec3::new(x as f32, y as f32, z as f32);
                assert!(
                    !cover.blocks(at + Vec3::Y * 0.4, at + Vec3::Y * 1.8),
                    "blocked at {at:?}"
                );
            }
        }
        let support = |x: f64, z: f64| {
            // Collision, restore and live movement all use f32 world coordinates.
            // Quantise before resolving the surface at a pier or breakwater edge.
            let (x, z) = (x as f32, z as f32);
            let y = h.floor(x.into(), z.into()).unwrap() as f32;
            let at = Vec3::new(x, y, z);
            let actual = towns.body_y(at.to_array(), 1.7);
            assert!(
                (actual - y).abs() < 0.03,
                "height at {at:?}, body {actual}, terrain {}, quay {}, shore {}",
                land.height(x, z), h.quay_y, land.coast_distance(x, z)
            );
            assert!(
                cover.blocks(at + Vec3::Y * 0.05, at - Vec3::Y * 0.05),
                "hole at {at:?}"
            );
            assert!(
                (towns.restore_floor(at.to_array()) - y).abs() < 0.03,
                "load at {at:?}"
            );
        };
        // A ray must meet stone even on the end seams. Check the
        // physical surface there independently of which side a saved
        // position rounds to at f32 precision.
        for i in [0, h.edge.len() - 2] {
            for j in 1..100 {
                let t = j as f64 / 100.;
                let coord = |k: usize| (h.edge[k] + (h.back[k] - h.edge[k]) * t) as f32;
                let at = Vec3::new(coord(i), h.quay_y as f32, coord(i + 1));
                assert!(
                    cover.blocks(at + Vec3::Y * 0.05, at - Vec3::Y * 0.05),
                    "end at {at:?}"
                );
            }
        }
        for (a, b) in h
            .edge
            .windows(4)
            .step_by(2)
            .zip(h.back.windows(4).step_by(2))
        {
            for j in 1..10 {
                let s = j as f64 / 10.;
                for k in 1..20 {
                    let t = k as f64 / 20.;
                    let coord = |i: usize| {
                        let e = a[i] + (a[i + 2] - a[i]) * s;
                        let back = b[i] + (b[i + 2] - b[i]) * s;
                        e + (back - e) * t
                    };
                    support(coord(0), coord(1));
                }
            }
        }
        assert!(!h.piers.is_empty());
        for p in &h.piers {
            for j in 0..=80 {
                let t = j as f64 / 81.;
                let x = p.x0 + (p.x1 - p.x0) * t;
                let z = p.z0 + (p.z1 - p.z0) * t;
                support(x, z);
                assert!(height(x, z) < 0., "dry pier at {x},{z}");
            }
            assert!(towns.restore_floor([p.x1 as f32, 0., p.z1 as f32]) < 0.);
        }
    }

    #[test]
    #[ignore = "slow: builds the real Sylvaris inlet and harbour at walking resolution"]
    fn moon_tide_harbor_reaches_open_water_from_sylvaris_market() {
        let data = solvane_base::repo::data();
        let land = crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let land = std::sync::Arc::new(land);
        let towns = crate::towns::MapTowns::new(land.clone());
        let town = towns.plan_of("sylvaris").unwrap();
        let plan = &town.plan;
        let h = plan.harbour.as_ref().expect("Moon-Tide Harbor");
        let art = Art::prepare("sylvaris", plan, &land).unwrap().unwrap_or_default();
        let pin = land.map.places.iter().find(|p| p.id == "moon_tide_harbor").unwrap();
        let [a, b] = h.approach();
        println!("{} piers, approach {a:?} to {b:?}", h.piers.len());
        assert!((pin.at[0] - a[0] as f32).hypot(pin.at[1] - a[1] as f32) < 40.);
        check_quay(&towns, plan, &land, &art);
    }

    fn check_port(towns: &crate::towns::MapTowns, plan: &TownPlan, land: &Continent, art: &Art) {
        check_quay(towns, plan, land, art);
        assert!(plan.wall.is_some());
        let mut plants = std::collections::BTreeMap::new();
        shore::plant(
            towns,
            land,
            Vec2::new(-2730., -630.),
            Vec2::new(-2540., -555.),
            |kind, _, _| {
                *plants.entry(kind).or_insert(0usize) += 1;
            },
        );
        eprintln!("Valenport shoreline {plants:?}");
        assert!(plants.contains_key("slab") && plants.contains_key("cypress"));
        assert_eq!(art.lanterns.len(), 4);
        println!("valenport: {} pieces in {} batches", art.parts(), art.meshes.len());
        assert!(art.meshes.len() <= 24, "harbour batch budget");
        // The old empire's stone comes as about 150 pieces with their own
        // levels in one batch, and about 130 solids (piers, columns, plinths,
        // the Rotunda's sides, the old wall's bays).
        assert!(art.parts() <= 280, "harbour and old stone piece budget");
        assert!(
            art.solids.len() > 29 && art.solids.len() < 215,
            "gate, piers, ships and the old stone"
        );
        // The last bank once closed the mouth between two wet samples.
        let valen = land.rivers.iter().find(|r| r.id == "valen").unwrap();
        let end = valen.line.len();
        let [a, b] = [valen.line[end - 2], valen.line[end - 1]];
        assert!(land.coast_distance(b[0], b[1]) < 0.);
        for i in 0..=100 {
            let t = i as f32 / 100.;
            let x = a[0] + (b[0] - a[0]) * t;
            let z = a[1] + (b[1] - a[1]) * t;
            assert!(
                land.height(x, z) < land.water_level(x, z).unwrap(),
                "bank at {x},{z}"
            );
        }
    }

    #[test]
    #[ignore = "slow: builds Veridia and the three actual town plans"]
    fn veridia_landmarks_have_solid_roots_and_open_approaches() {
        use crate::towns::MapTowns;
        use solvane_areas::{pockets::PocketPlan, Area};
        use std::sync::Arc;
        let data = solvane_base::repo::data();
        let area = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let land = crate::land::game_continent(&data, area, 8.).unwrap();
        let pockets = PocketPlan::load(&data, "veridia", &land).unwrap();
        let land = Arc::new(land.with_pockets(Arc::new(pockets)));
        let towns = MapTowns::new(land.clone());
        for (name, min_parts, min_solids) in [
            ("brambleford", 8, 6),
            ("grom_vash", 8, 7),
            ("valenport", 12, 27),
        ] {
            let town = towns.plan_of(name).unwrap();
            let art = Art::prepare(name, &town.plan, &land).unwrap().unwrap();
            println!(
                "{name}: {} parts, {} solids",
                art.meshes.len(),
                art.solids.len()
            );
            assert!(
                art.meshes.len() >= min_parts && art.cover().count() >= min_solids,
                "{name}"
            );
            assert_eq!(
                art.meshes.iter().filter(|(_, _, s)| matches!(s, Motion::Spin(_))).count(),
                usize::from(name == "brambleford")
            );
            if name == "valenport" {
                check_port(&towns, &town.plan, &land, &art);
            }
            let doors = crate::towns::InsideLights::of(&town.plan).doors;
            assert!(!doors.is_empty());
            for (p, h) in &art.solids {
                assert!(h.min_element() > 0. && p.position.is_finite());
                let local = p.to_matrix().inverse();
                for door in &doors {
                    let [u, v] = flat::toward(door.yaw_deg);
                    for d in [0., 1., 2., 3.] {
                        let at = door.at + Vec3::Y - Vec3::new(u, 0., v) * d;
                        let v = local.transform_point3(at).abs() - *h;
                        assert!(v.max_element() > 0.5, "{name}: entrance at {at:?} blocked");
                    }
                }
            }
        }
    }
}
