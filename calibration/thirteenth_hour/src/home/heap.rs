//! All that stands on one side of the room, sorted by what it is made of:
//! one mesh of its wood, one of its gilding and so on, however many things
//! that is. What came with pictures of its own joins what has the same ones.
use super::kit::{Kit, Sets};
use super::{Files, Made, Make};
use engine::mesh::BuiltMesh;
use engine::prelude::*;
use std::collections::BTreeMap;

/// What the palace's models call their materials, and what those are here.
#[derive(Clone, Copy)]
enum Stuff {
    Wood,
    Fine,
    Gilt,
    Cloth,
    Glow,
    Silver,
    Crystal,
    /// A picture of its own, by what is on it.
    Pictured(u64),
}

/// The materials without pictures: what they are made of and their colour
/// there (none: the file's own).
fn stuff(name: &str) -> (Stuff, Option<Color>) {
    match name {
        "walnut" => (Stuff::Wood, Some(rgb(255, 196, 156))),
        "wood" => (Stuff::Wood, Some(rgb(255, 226, 190))),
        "gilt" | "brass" => (Stuff::Gilt, Some(rgb(255, 236, 190))),
        "copper" => (Stuff::Gilt, Some(rgb(255, 156, 112))),
        "damask" => (Stuff::Cloth, Some(rgb(150, 42, 46))),
        "linen" => (Stuff::Cloth, Some(rgb(250, 236, 212))),
        "sash" => (Stuff::Cloth, Some(rgb(176, 62, 70))),
        "etched" => (Stuff::Fine, Some(rgb(46, 92, 96))),
        "china" => (Stuff::Fine, Some(rgb(238, 228, 208))),
        "enamel" => (Stuff::Fine, Some(rgb(34, 62, 86))),
        "cast" => (Stuff::Fine, Some(rgb(48, 44, 46))),
        "silver" | "mirror" => (Stuff::Silver, Some(rgb(206, 206, 204))),
        "crystal" => (Stuff::Crystal, None),
        "flame" => (Stuff::Glow, Some(rgb(255, 190, 96))),
        _ => (Stuff::Fine, None),
    }
}

/// Where a thing's foot is, how it is turned and how large it is.
#[derive(Clone, Copy)]
pub(super) struct Stood {
    pub at: Vec3,
    pub turn: Quat,
    pub size: f32,
}

struct Part {
    stuff: Stuff,
    /// Whether a thing's own tint is meant for this part of it.
    takes_tint: bool,
    mesh: BuiltMesh,
}

/// A model file, read once however often it stands about.
pub(super) struct Read {
    parts: Vec<Part>,
    pub bounds: (Vec3, Vec3),
}

/// More points than this no small thing needs from where one walks.
const POINTS: usize = 3000;

#[derive(Default)]
pub(super) struct Heap {
    kit: Kit,
    silver: Mesh,
    crystal: Mesh,
    /// An empty mesh with the maps on, and what gathers on a copy of it.
    pictured: BTreeMap<u64, [Mesh; 2]>,
}

#[cfg(test)]
impl Read {
    /// Where faces of the model itself lie in one plane, also inside it.
    pub fn own_clashes(&self) -> Vec<Vec3> {
        use engine::zfight::{Options, ZFightCheck};
        let mut check = ZFightCheck::new().options(Options { buried: true, ..Default::default() });
        for part in &self.parts {
            check.add_built("part", &part.mesh, Mat4::IDENTITY);
        }
        check.run().fighting().map(|c| c.at.as_vec3()).collect()
    }
}

impl Heap {
    pub fn model(&mut self, files: Files<'_>, name: &str) -> EngineResult<Read> {
        let path = files.assets.join(format!("{name}.glb"));
        let scene = Model::load_scene_with(&path, files.assets, &EngineLimits::default())?;
        let bounds = scene.bounds().ok_or_else(|| EngineError::InvalidValue(format!("{name} is empty")))?;
        let all: usize = scene.parts.iter().map(|m| m.build().vertex_count()).sum();
        let cloth = scene.materials.iter().any(|m| m == "damask");
        let mut parts = vec![];
        for (mut mesh, name) in scene.parts.into_iter().zip(&scene.materials) {
            mesh.limit_texture_size(512);
            // Not the flat ones: leaves and pages have no points to spare.
            if all > POINTS && mesh.face_count() > 400 {
                mesh = mesh.simplified(POINTS as f32 / all as f32);
            }
            let picture = mesh.albedo().filter(|a| a.width * a.height > 1).map(|a| a.rgba.content_hash());
            let (stuff, color) = match picture {
                Some(key) => (Stuff::Pictured(key), None),
                None => stuff(name),
            };
            if let Some(color) = color {
                mesh.paint_all(color);
            }
            parts.push(Part { stuff, takes_tint: !cloth || name == "damask", mesh: mesh.build() });
            if let Some(key) = picture {
                let blank = empty(&mesh)?;
                self.pictured.entry(key).or_insert([blank.clone(), blank]);
            }
        }
        Ok(Read { parts, bounds })
    }

    /// Sets a model down.
    pub fn stand(&mut self, model: &Read, place: Stood, tint: Option<Color>) -> EngineResult<()> {
        for part in &model.parts {
            let into = match part.stuff {
                Stuff::Wood => &mut self.kit.wood,
                Stuff::Fine => &mut self.kit.fine,
                Stuff::Gilt => &mut self.kit.gilt,
                Stuff::Cloth => &mut self.kit.cloth,
                Stuff::Glow => &mut self.kit.glow,
                Stuff::Silver => &mut self.silver,
                Stuff::Crystal => &mut self.crystal,
                Stuff::Pictured(key) => &mut self.pictured.get_mut(&key).expect("made with the model")[1],
            };
            set_down(into, &part.mesh, place, tint.filter(|_| part.takes_tint))?;
        }
        Ok(())
    }

    /// Sets down what was made in the workshop.
    pub fn lay(&mut self, kit: &Kit, place: Stood) -> EngineResult<Option<(Vec3, Vec3)>> {
        let mut span: Option<(Vec3, Vec3)> = None;
        for (from, into) in kit.parts().into_iter().zip(self.kit.parts_mut()) {
            if let Some((a, b)) = from.bounds() {
                span = Some(span.map_or((a, b), |(c, d)| (a.min(c), b.max(d))));
                set_down(into, &from.build(), place, None)?;
            }
        }
        Ok(span)
    }

    /// Hands over what has gathered, and starts anew.
    pub fn finish(&mut self, sets: &Sets, made: &mut Made) -> EngineResult<()> {
        std::mem::take(&mut self.kit).into(sets, made, Place::default(), true)?;
        for (mesh, metallic, roughness) in [(&mut self.silver, 0.8, 0.22), (&mut self.crystal, 0., 0.06)] {
            let mut mesh = std::mem::take(mesh);
            mesh.set_surface_material(SurfaceMaterial { metallic, roughness, ..Default::default() });
            made.add(mesh, Place::default(), Make::Plain, true);
        }
        for [blank, gathered] in self.pictured.values_mut() {
            let mesh = std::mem::replace(gathered, blank.clone());
            made.add(mesh, Place::default(), Make::Plain, true);
        }
        Ok(())
    }
}

/// A mesh without points that looks like `like`.
fn empty(like: &Mesh) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    if let Some(map) = like.albedo() {
        m.set_albedo_map(map.clone())?;
    }
    if let Some(maps) = like.material_maps() {
        m.set_material_maps(maps.clone())?;
    }
    m.set_surface_material(like.surface_material());
    Ok(m)
}

/// `from`, stood at `place`, becomes part of `into`.
fn set_down(into: &mut Mesh, from: &BuiltMesh, place: Stood, tint: Option<Color>) -> EngineResult<()> {
    let Stood { at, turn, size } = place;
    let mut ids = Vec::with_capacity(from.positions.len());
    for i in 0..from.positions.len() {
        let id = into.add_point(at + turn * (from.positions[i] * size))?;
        into.set_point_normal(id, (turn * from.normals[i]).normalize_or(turn * Vec3::Y))?;
        into.set_point_uv(id, from.uvs[i])?;
        let c = from.colors[i];
        let color = tint.map_or(Color { r: c.x, g: c.y, b: c.z, a: c.w }, |t| t.with_alpha(c.w));
        into.set_point_color(id, color)?;
        ids.push(id);
    }
    for t in from.indices.as_chunks::<3>().0 {
        into.add_triangle(ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize])?;
    }
    Ok(())
}
