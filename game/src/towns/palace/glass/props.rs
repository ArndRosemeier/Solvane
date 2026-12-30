//! What stands, hangs and grows in the palace: models of AssetGenerator
//! (`tools/props/palace.py` there writes them all) and Engine's own plants.
//! Each is read once, wears the palace's shared surfaces and is drawn as one
//! LOD set for all its places.
use super::*;
use crate::dungeon::landmarks::finish;
use engine::texgen::TextureLayer;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Model {
    Made(&'static str),
    Plant(WildPlant, u32),
    Shrub(u32),
    Fern(u32),
}

/// One material of a model at its distances, and every place it is drawn at.
#[derive(engine_shelf::Keep)]
pub(super) struct Set {
    name: String,
    levels: Vec<(PreparedMesh, f32)>,
    places: Vec<Place>,
    /// Too small for a shadow anybody would miss.
    small: bool,
    /// Leaves, and what swings aside on its hook: one walks through them.
    soft: bool,
}

impl Set {
    /// The sum of what `share` says each of its places draws.
    #[cfg(test)]
    pub fn drawn_with(&self, share: impl Fn(&[(PreparedMesh, f32)], Vec3) -> usize) -> usize {
        self.places.iter().map(|p| share(&self.levels, p.position)).sum()
    }
    /// Every level holds as before, up to where nobody sees it any more.
    fn only_to(&mut self, last: f32) {
        let mut from = 0.;
        self.levels.retain(|(_, end)| std::mem::replace(&mut from, *end) < last);
        if let Some((_, end)) = self.levels.last_mut() {
            *end = end.min(last);
        }
    }
    pub fn spawn(self, world: &mut World) -> EngineResult<LodId> {
        let id = self.show(world)?;
        world.set_lod_detail_unload(id, true)?;
        Ok(id)
    }
    /// The same with every level kept where a search for faults can read it.
    pub fn show(self, world: &mut World) -> EngineResult<LodId> {
        let id = world.spawn_lod_prepared(self.levels)?;
        world.set_lod_places(id, &self.places)?;
        for e in world.lod_levels(id)? {
            world.set_name(e, self.name.clone());
            world.set_exterior(e, true)?;
            if self.small {
                world.set_casts_shadow(e, false)?;
            }
            if self.soft {
                world.set_passable(e, true)?;
            }
        }
        Ok(id)
    }
}

#[derive(Default)]
pub(super) struct Props {
    all: Vec<(Model, bool, Vec<Place>)>,
    /// What comes now stands indoors, and is gone from outside.
    pub indoors: bool,
    /// Those that stop a walker, by the box round the model.
    bodies: Vec<(&'static str, bool, Place)>,
}

impl Props {
    fn add(&mut self, model: Model, place: Place) {
        let indoors = self.indoors;
        match (self.all.iter_mut()).find(|(m, inside, _)| *m == model && *inside == indoors) {
            Some((_, _, places)) => places.push(place),
            None => self.all.push((model, indoors, vec![place])),
        }
    }
    /// `id` at `p`, its front turned to `yaw`.
    pub fn put(&mut self, id: &'static str, p: Vec3, yaw: f32) {
        self.add(Model::Made(id), at(p).with_yaw_deg(yaw));
    }
    pub fn lay(&mut self, id: &'static str, place: Place) {
        self.add(Model::Made(id), place);
    }
    /// The same, with a body.
    pub fn stand(&mut self, id: &'static str, p: Vec3, yaw: f32) {
        self.stand_at(id, at(p).with_yaw_deg(yaw));
    }
    pub fn stand_at(&mut self, id: &'static str, place: Place) {
        self.bodies.push((id, self.indoors, place));
        self.add(Model::Made(id), place);
    }
    pub fn plant(&mut self, kind: WildPlant, variant: u32, place: Place) {
        self.add(Model::Plant(kind, variant), place);
    }
    pub fn shrub(&mut self, variant: u32, place: Place) {
        self.add(Model::Shrub(variant), place);
    }
    pub fn fern(&mut self, variant: u32, place: Place) {
        self.add(Model::Fern(variant), place);
    }

    /// Everything ready to draw, and the boxes that stop a walker (in the
    /// palace's own metres, as the places were given).
    pub fn finish(self, origin: Vec3) -> EngineResult<(Vec<Set>, Vec<(Place, Vec3)>)> {
        let bodies = self.bodies;
        let made: Vec<_> = build_all(&self.all, |(model, indoors, places)| {
            let mut places = places.clone();
            for p in &mut places {
                p.position += origin;
            }
            let (model, bounds, mut sets) = sets(*model, places)?;
            // (The last level of each holds to there.)
            let end = if *indoors { form::CLOSE_M } else { form::TRIM_M };
            sets.iter_mut().for_each(|set| set.only_to(end));
            Ok((model, bounds, *indoors, sets))
        })?;
        let mut out = Vec::new();
        let mut boxes = Vec::new();
        for one in made {
            let (model, bounds, inside, sets) = one;
            out.extend(sets);
            let its = |id, indoors| Model::Made(id) == model && indoors == inside;
            for (_, _, place) in bodies.iter().filter(|(id, indoors, _)| its(*id, *indoors)) {
                let (lo, hi) = bounds;
                let stretch = place.stretch * place.scale;
                let mut body = *place;
                body.position = place.to_matrix().transform_point3((lo + hi) * 0.5);
                body.stretch = Vec3::ONE;
                body.scale = 1.;
                boxes.push((body, (hi - lo) * 0.5 * stretch));
            }
        }
        Ok((out, boxes))
    }
}

type Bounds = (Vec3, Vec3);

fn sets(model: Model, places: Vec<Place>) -> EngineResult<(Model, Bounds, Vec<Set>)> {
    let grown = |tree: TreeModel| -> EngineResult<(Model, Bounds, Vec<Set>)> {
        let levels = tree.lod_levels_at(18., 60., 170.);
        let bounds = levels[0].mesh.bounds().unwrap_or_default();
        let levels = levels
            .into_iter()
            .map(|mut l| {
                l.mesh.limit_texture_size(512);
                (l.mesh.prepare(), l.max_distance)
            })
            .collect();
        Ok((
            model,
            bounds,
            vec![Set {
                name: format!("plant {model:?}"),
                levels,
                places: places.clone(),
                small: false,
                soft: true,
            }],
        ))
    };
    let id = match model {
        Model::Made(id) => id,
        Model::Plant(kind, variant) => return grown(wild_plant_model(kind, variant)?),
        Model::Shrub(variant) => return grown(shrub_model(variant)?),
        Model::Fern(variant) => return grown(fern_model(variant)?),
    };
    let parts = dressed(id)?;
    let (lo, hi) = parts
        .iter()
        .filter_map(Mesh::bounds)
        .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), (a, b)| {
            (lo.min(a), hi.max(b))
        });
    // How far off each level holds goes by the size of the thing.
    let size = (hi - lo).length();
    let sets = parts
        .into_iter()
        .map(|part| {
            let faces = part.face_count() as f32;
            let coarser = [0.3, 0.09, 0.025]
                .into_iter()
                .filter(|share| faces * share > 60.);
            let mut meshes = vec![part.clone().prepare()];
            meshes.extend(coarser.map(|share| part.simplified(share).prepare()));
            let ends = ends(size, meshes.len());
            let levels = meshes.into_iter().zip(ends).collect();
            Set {
                name: id.into(),
                levels,
                places: places.clone(),
                small: size < 0.7,
                soft: HUNG.contains(&id),
            }
        })
        .collect();
    Ok((model, (lo, hi), sets))
}

/// What hangs at head height.
const HUNG: [&str; 4] = ["lantern", "frying_pan", "saucepan", "sauteuse"];

/// To what distance each of `n` levels of a thing holds, in even steps from
/// where its detail stops to show to where the thing itself does.
fn ends(size: f32, n: usize) -> Vec<f32> {
    let (near, far) = ((size * 6.).clamp(3., 14.), (size * 200.).clamp(40., 650.));
    let step = |i: usize| near * (far / near).powf(i as f32 / (n.max(2) - 1) as f32);
    (0..n)
        .map(|i| if i + 1 == n { far } else { step(i) })
        .collect()
}

/// A model of the palace's folder in the palace's surfaces, one mesh for
/// each surface. Its materials with a name of [`shared`] are left plain in
/// the file; the others bring maps of their own.
pub(in crate::towns::palace) fn dressed(id: &str) -> EngineResult<Vec<Mesh>> {
    let root = crate::pockets::props_dir();
    let scene =
        crate::material_assets::scene(&root.join(format!("palace/palace_{id}.glb")), &root)?;
    let mut coats: Vec<(Coat, Mesh)> = Vec::new();
    let mut out = Vec::new();
    for (mut mesh, name) in scene.parts.into_iter().zip(&scene.materials) {
        let Some((coat, surface)) = shared(name) else {
            // (Engine takes a "leaf" for a tree's and lets it sway.)
            if mesh.surface_material().profile != 0. {
                mesh.set_surface_material(SurfaceMaterial {
                    roughness: 0.6,
                    ..SurfaceMaterial::DEFAULT
                });
            }
            out.push(mesh);
            continue;
        };
        mesh.set_surface_material(surface);
        match coats.iter_mut().find(|(c, _)| *c == coat) {
            Some((_, whole)) => whole.append_translated(&mesh, Vec3::ZERO)?,
            None => coats.push((coat, mesh)),
        }
    }
    for (coat, mut mesh) in coats {
        if let Some(layer) = coat.layer()? {
            layer.apply_triplanar(&mut mesh)?;
        }
        out.push(mesh);
    }
    Ok(out)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Coat {
    Metal,
    Glass,
    Wood,
    Cloth,
    China,
}

impl Coat {
    fn layer(self) -> EngineResult<Option<Arc<TextureLayer>>> {
        Ok(Some(match self {
            Coat::Metal => finish::gold_leaf()?,
            Coat::Glass => finish::etched_glass()?,
            Coat::Wood => finish::walnut()?,
            Coat::Cloth => finish::damask()?,
            Coat::China => return Ok(None),
        }))
    }
}

/// The surface that all pieces of one material share.
fn shared(name: &str) -> Option<(Coat, SurfaceMaterial)> {
    let of = |metallic, roughness| SurfaceMaterial {
        metallic,
        roughness,
        ..SurfaceMaterial::DEFAULT
    };
    Some(match name {
        "gilt" | "brass" => (Coat::Metal, of(0.72, 0.5)),
        "copper" => (Coat::Metal, of(0.74, 0.46)),
        "silver" | "steel" | "tin" => (Coat::Metal, of(0.8, 0.4)),
        "iron" | "cast" => (Coat::Metal, of(0.35, 0.85)),
        "etched" | "enamel" => (Coat::Glass, of(0.12, 0.6)),
        "walnut" | "wood" | "ebony" => (Coat::Wood, of(0., 0.7)),
        "linen" | "damask" => (Coat::Cloth, of(0., 1.)),
        "china" => (Coat::China, of(0.05, 0.2)),
        _ => return None,
    })
}

#[cfg(test)]
#[test]
fn the_levels_of_every_size_of_thing_follow_each_other() {
    for size in [0.02, 0.1, 0.5, 2., 9.] {
        for n in 1..=4 {
            let ends = ends(size, n);
            assert!(
                ends[0] >= 3. && ends.is_sorted_by(|a, b| a < b),
                "{size} m: {ends:?}"
            );
        }
    }
}
