//! The area's own pieces (landmarks, hand-placed sets, POIs, field walls):
//! their masonry, ivy and walls are made on the loading thread, then go into
//! the world one model a time ([`Stonework::make`]).

use super::*;

/// What goes in, on its way to [`Stonework`].
pub(super) type Coming = Pieces<Stonework, Models>;
/// A model's levels, each with how far it is drawn.
type Levels = Vec<(PreparedMesh, f32)>;

/// What of the pieces waits for the last of them: the trees and rocks are
/// placed as LOD instances at the end.
#[derive(Default)]
pub(super) struct Stonework {
    model_places: BTreeMap<LodId, Vec<Place>>,
    walls: BTreeMap<String, WallSet>,
    meshes: usize,
    /// What stops walkers at the placed trees and rocks.
    solids: Vec<Solid>,
    hulls: Vec<(Solid, SolidHull, Place)>,
}

/// A landmark, a hand-placed set, a POI, or the field walls of one 128 m
/// square: merged meshes per material (so each texture is held once per
/// group), masonry, and what is placed as copies of a model.
#[derive(Default)]
struct Group {
    /// Trees and rocks: which part, which of its models, where.
    models: Vec<(String, u64, Place)>,
    /// Pieces of dry-stone wall: which of its sections.
    walls: Vec<(u64, Piece, Vec3)>,
    masonry: Vec<Vec<(Levels, Place)>>,
    merged: Vec<(PreparedMesh, Place)>,
    /// What stops walkers at walls and masonry.
    boxes: Vec<(Place, Vec3)>,
}

/// The pieces that go in together.
fn groups(area: &Area) -> Vec<Vec<Piece>> {
    let sets = area.landmark_pieces.values().chain(area.hand_pieces.values());
    let pois = area.pois.iter().map(|p| &p.pieces);
    // Field walls and hedgerows: one group per 128 m square, so each merged
    // mesh stays small enough to cull.
    let mut tiles: BTreeMap<(i32, i32), Vec<Piece>> = BTreeMap::new();
    for p in &area.bounds {
        let tile = |v: f32| (v / 128.0).floor() as i32;
        tiles.entry((tile(p.pos[0]), tile(p.pos[2]))).or_default().push(p.clone());
    }
    sets.chain(pois).cloned().chain(tiles.into_values()).collect()
}

impl Stonework {
    /// Everything that takes time, on the loading thread. `walls`: a wall
    /// part the land lays by itself. `solid`: the pieces stop walkers.
    pub(super) fn make(area: &Arc<Area>, looks: &Looks, walls: Option<&str>, solid: bool) -> EngineResult<Coming> {
        let groups: Vec<(usize, Vec<Piece>)> = groups(area).into_iter().enumerate().collect();
        let made = engine::parallel::on_background_threads(|| build_all(&groups, |(gi, g)| Group::make(area, looks, *gi, g, solid)))?;
        let mut coming = Pieces::new(Stonework::default());
        let is_wall = |part: &&str| area.parts.parts.get(*part).is_some_and(|d| d.shape == PartShape::Wall);
        let laid = made.iter().flat_map(|g| g.walls.iter().map(|w| w.1.part.as_str()));
        let parts: std::collections::BTreeSet<&str> = walls.into_iter().chain(laid).filter(is_wall).collect();
        for part in parts {
            WallSet::make(area, looks, part, &mut coming)?;
        }
        for group in made {
            group.put(area, solid, &mut coming);
        }
        Ok(coming)
    }

    /// The wall sections of `part`, with the part's size; `None` if it is
    /// not a wall (or was not made).
    pub(super) fn wall_set(&self, area: &Area, part: &str) -> Option<(WallSet, Vec3)> {
        Some((self.walls.get(part)?.clone(), Vec3::from(area.parts.parts.get(part)?.size)))
    }

    /// Places the trees, rocks and wall stretches; returns the merged meshes made.
    pub(super) fn finish(self, world: &mut World) -> EngineResult<usize> {
        for (model, places) in self.model_places {
            world.set_lod_places(model, &places)?;
        }
        // The placed trees and rocks stop walkers, like the scattered ones.
        if !self.solids.is_empty() {
            world.add_solids(self.solids)?;
        }
        if !self.hulls.is_empty() {
            world.add_hulls(self.hulls)?;
        }
        Ok(self.meshes)
    }

    /// One tree or rock of the pieces.
    fn stand(&mut self, models: &Models, model: LodId, place: Place, solid: bool) {
        self.model_places.entry(model).or_default().push(place);
        if !solid {
            return;
        }
        let solids = models.solids(model, &place);
        match models.footing.get(&model) {
            Some(Footing::Rock { hull, .. }) => {
                self.hulls.extend(solids.into_iter().map(|s| (s, hull.clone(), place)));
            }
            _ => self.solids.extend(solids),
        }
    }
}

impl Group {
    fn make(area: &Area, looks: &Looks, gi: usize, pieces: &[Piece], solid: bool) -> EngineResult<Group> {
        let mut group = Group::default();
        let Some(first) = pieces.first() else {
            return Ok(group);
        };
        let origin = Vec3::from(first.pos);
        let mut by_material: BTreeMap<String, Mesh> = BTreeMap::new();
        for (k, p) in pieces.iter().enumerate() {
            let def = &area.parts.parts[&p.part];
            let size = Vec3::from(def.size);
            let of_model = (gi * 31 + k) as u64;
            if matches!(def.shape, PartShape::Tree | PartShape::Rock) {
                let size = if def.shape == PartShape::Tree { Vec3::ONE } else { size };
                group.models.push((p.part.clone(), of_model, model_place(p, size)));
                continue;
            }
            if def.shape == PartShape::Wall {
                group.walls.push((of_model, p.clone(), size));
                if solid {
                    let s = Vec3::from(p.scale) * size;
                    let mid = Vec3::from(p.pos) + Vec3::Y * s.y * 0.5;
                    let place = Place::new(mid.x, mid.y, mid.z).with_yaw_deg(p.yaw_deg);
                    group.boxes.push((place, s * Vec3::new(0.5, 0.5, 0.42)));
                }
                continue;
            }
            let material = material_of(def);
            if let Some(look) = def.masonry.as_deref().filter(|_| p.roll_deg.abs() <= 45.0) {
                group.masonry.push(masonry(area, looks, p, def, [look, &material], (gi * 131 + k) as u32)?);
                if solid && def.shape == PartShape::Box {
                    group.boxes.push(masonry_box_solid(p, size));
                }
                continue;
            }
            let mesh = by_material.entry(material).or_default();
            let color = rgb(235, 232, 226);
            let (m, s) = piece_matrix(p, size, origin);
            match def.shape {
                PartShape::Box => add_box(mesh, &m, s, color)?,
                PartShape::Cylinder => add_cylinder(mesh, &m, s, color)?,
                PartShape::Arch => add_arch(mesh, &m, s, color)?,
                PartShape::Tree | PartShape::Rock | PartShape::Wall => {}
            }
        }
        for (material, mesh) in by_material {
            if mesh.face_count() == 0 {
                continue;
            }
            let mut mesh = looks.finish(mesh, &material)?;
            if let Some(age) = age_of(area, &material) {
                mesh.set_growth(age)?;
            }
            group.merged.push((mesh.prepare(), Place::new(origin.x, origin.y, origin.z)));
        }
        Ok(group)
    }

    fn put(self, area: &Arc<Area>, solid: bool, coming: &mut Coming) {
        let Group { models, walls, masonry, merged, boxes } = self;
        for piece in masonry {
            for (n, (levels, place)) in piece.into_iter().enumerate() {
                coming.put(vertices(&levels), move |world, _, made| {
                    let id = world.spawn_lod_prepared(levels)?;
                    // (Its stone. What grows on it is no mesh of its own.)
                    made.meshes += usize::from(n == 0);
                    world.set_lod_places(id, &[place])
                });
            }
        }
        for (mesh, place) in merged {
            coming.put(mesh.vertex_count(), move |world, _, made| {
                let id = world.place_prepared(mesh, place)?;
                made.meshes += 1;
                match solid {
                    true => world.add_body(id, Body::fixed().shape(BodyShape::Mesh)),
                    false => Ok(()),
                }
            });
        }
        let area = area.clone();
        coming.put(0, move |world, known, made| {
            for (place, half) in boxes {
                world.add_collider_box(place, half)?;
            }
            for (part, k, place) in models {
                if let Some(model) = known.pick(&area, &part, k) {
                    made.stand(known, model, place, solid);
                }
            }
            for (k, p, size) in walls {
                let (model, place) = made.walls[&p.part].place(&p, size, k);
                made.model_places.entry(model).or_default().push(place);
            }
            Ok(())
        });
    }
}

fn vertices(levels: &Levels) -> usize {
    levels.iter().map(|(mesh, _)| mesh.vertex_count()).sum()
}

fn ready(levels: Vec<LodLevel>) -> Levels {
    levels.into_iter().map(|l| (l.mesh.prepare(), l.max_distance)).collect()
}

fn material_of(def: &PartDef) -> String {
    def.material.clone().unwrap_or_else(|| "limestone".into())
}

fn age_of(area: &Area, material: &str) -> Option<Growth> {
    let &[moss, lichen, stains] = area.parts.age.get(material)?;
    Some(Growth { moss, lichen, stains })
}

/// Distance (m) out to which masonry is drawn block by block.
const MASONRY_NEAR_M: f32 = 140.0;

/// A piece built of cut blocks near by (Engine masonry) in the first of the
/// `materials` and as its plain textured shape from afar in the second, at
/// the piece's foot; then the ivy and the ledge's growth on it.
fn masonry(area: &Area, looks: &Looks, p: &Piece, def: &PartDef, materials: [&str; 2], seed: u32) -> EngineResult<Vec<(Levels, Place)>> {
    let s = Vec3::from(p.scale) * Vec3::from(def.size);
    // Few holes: from afar a missing block reads as a dark window.
    let spec = Masonry {
        missing: 0.004,
        ruin: def.ruin.unwrap_or(0.0).clamp(0.0, 1.0),
        ..Masonry::default()
    };
    let near = match def.shape {
        PartShape::Arch => masonry_arch(s, &spec, seed)?,
        _ => masonry_box(s, &spec, seed)?,
    };
    let mut far = Mesh::new();
    let color = rgb(235, 232, 226);
    match def.shape {
        PartShape::Arch => add_arch(&mut far, &Mat4::IDENTITY, s, color)?,
        _ => add_box(&mut far, &Mat4::IDENTITY, s, color)?,
    }
    let ledge = match (def.shape, def.ledge) {
        (PartShape::Box, Some(cover)) if cover > 0.0 => masonry_ledge(&near, s, cover, def.ledge_depth, seed),
        _ => None,
    };
    let ivy = def.ivy.and_then(|[climb, hang]| masonry_ivy(def.shape, s, climb, hang, seed));
    let [look, material] = materials;
    let mut near = looks.finish(near, look)?;
    let mut far = looks.finish(far, material)?;
    if let Some(age) = age_of(area, material) {
        near.set_growth(age)?;
        far.set_growth(age)?;
    }
    let bare = Place::new(p.pos[0], p.pos[1], p.pos[2])
        .with_yaw_deg(p.yaw_deg)
        .with_pitch_deg(p.pitch_deg)
        .with_roll_deg(p.roll_deg);
    let tinted = def.tint.map_or(bare, |[r, g, b]| bare.with_tint(rgb(r, g, b)));
    let stone = vec![(near.prepare(), MASONRY_NEAR_M), (far.prepare(), 5000.0)];
    let growth = [ivy.map(|i| i.lod_levels()), ledge.map(|l| l.lod_levels())];
    let growth = growth.into_iter().flatten().map(|levels| (ready(levels), bare));
    Ok(std::iter::once((stone, tinted)).chain(growth).collect())
}

/// What stops a walker at a masonry box of a part of this size.
fn masonry_box_solid(p: &Piece, size: Vec3) -> (Place, Vec3) {
    let s = Vec3::from(p.scale) * size;
    let turn = Mat4::from_rotation_y(p.yaw_deg.to_radians()) * Mat4::from_rotation_x(p.pitch_deg.to_radians());
    let at = Vec3::from(p.pos) + turn.transform_vector3(Vec3::Y * s.y * 0.5);
    let place = Place::new(at.x, at.y, at.z)
        .with_yaw_deg(p.yaw_deg)
        .with_pitch_deg(p.pitch_deg)
        .with_roll_deg(p.roll_deg);
    (place, s * 0.5)
}

/// Moss over the lips and grass along the top edges of a masonry box of
/// size `s` (its own frame: foot at y = 0, centred), rooted on its stone
/// `near` so nothing stands over a fallen block. `depth`: how far the top
/// runs back from each lip (an impost ledge round its pier); none: the
/// whole top is open and only the two long edges grow.
pub(crate) fn masonry_ledge(
    near: &Mesh,
    s: Vec3,
    cover: f32,
    depth: Option<f32>,
    seed: u32,
) -> Option<LedgeModel> {
    let (hw, hd, y) = (s.x * 0.5, s.z * 0.5, s.y);
    // A narrow ledge holds short grass; an open top holds weeds.
    let (tuft_height, tufts_per_m) = if depth.is_some() {
        (0.3, 3.5)
    } else {
        (0.9, 6.0)
    };
    let mut g = LedgeGrowth::new(
        Ledge {
            cover: cover.min(1.0),
            tuft_height,
            tufts_per_m,
            ..Ledge::default()
        },
        seed ^ 0x1ED6E,
    );
    let long = [
        ([Vec3::new(-hw, y, hd), Vec3::new(hw, y, hd)], Vec3::Z, s.z),
        (
            [Vec3::new(hw, y, -hd), Vec3::new(-hw, y, -hd)],
            -Vec3::Z,
            s.z,
        ),
    ];
    let short = [
        ([Vec3::new(hw, y, hd), Vec3::new(hw, y, -hd)], Vec3::X, s.x),
        (
            [Vec3::new(-hw, y, -hd), Vec3::new(-hw, y, hd)],
            -Vec3::X,
            s.x,
        ),
    ];
    match depth {
        Some(d) => {
            for (edge, out, _) in long.iter().chain(short.iter()) {
                g.edge(edge, *out, d);
            }
        }
        None => {
            // Each long edge grows half the open top.
            for (edge, out, across) in long.iter() {
                g.edge(edge, *out, across * 0.5);
            }
        }
    }
    g.settle_on(near);
    g.build().ok()
}

/// Ivy on a masonry piece of size `s` (its own frame: foot at y = 0,
/// centred): each standing face climbed with chance `climb`, each long top
/// edge or arch ring hung with chance `hang`. None when nothing grows.
fn masonry_ivy(shape: PartShape, s: Vec3, climb: f32, hang: f32, seed: u32) -> Option<IvyModel> {
    let roll = |k: u32| (noise::hash3(seed as u64 ^ 0x1A7, k as i64, 0) % 10_000) as f32 / 10_000.0;
    let mut ivy = IvyGrowth::new(Ivy::default(), seed);
    let mut grown = false;
    let (hw, hd) = (s.x * 0.5, s.z * 0.5);
    let lift = 0.02;
    if shape == PartShape::Box {
        for (k, (foot, along, out, width)) in [
            (Vec3::new(0.0, 0.0, hd + lift), Vec3::X, Vec3::Z, s.x),
            (Vec3::new(0.0, 0.0, -hd - lift), -Vec3::X, -Vec3::Z, s.x),
            (Vec3::new(hw + lift, 0.0, 0.0), -Vec3::Z, Vec3::X, s.z),
            (Vec3::new(-hw - lift, 0.0, 0.0), Vec3::Z, -Vec3::X, s.z),
        ]
        .into_iter()
        .enumerate()
        {
            if roll(k as u32) < climb {
                ivy.climb(foot, along, out, width, s.y);
                grown = true;
            }
            // Strands over the long top edges (a deck's parapets).
            if out.z != 0.0 && roll(10 + k as u32) < hang {
                let z = out.z * (hd + lift);
                ivy.hang(&[Vec3::new(-hw, s.y, z), Vec3::new(hw, s.y, z)], out);
                grown = true;
            }
        }
    } else if shape == PartShape::Arch {
        // From the ring near the crown, on either face.
        for (k, out) in [Vec3::Z, -Vec3::Z].into_iter().enumerate() {
            if roll(20 + k as u32) < hang {
                let z = out.z * (hd - 0.15);
                let ring: Vec<Vec3> = (0..=6)
                    .map(|i| {
                        let a = std::f32::consts::PI * (0.3 + 0.4 * i as f32 / 6.0);
                        Vec3::new(a.cos() * hw, a.sin() * hw, z)
                    })
                    .collect();
                ivy.hang(&ring, out);
                grown = true;
            }
        }
    }
    grown.then(|| ivy.build().ok()).flatten()
}

/// Dry-stone wall sections for one wall part: a few seeds at each of a few
/// heights, so a stretch on a slope (sunk at its low end) is stretched by
/// little. Built once, placed as LOD instances.
#[derive(Clone)]
pub struct WallSet {
    /// (height to the coping top, models of that height).
    classes: Vec<(f32, Vec<LodId>)>,
    length: f32,
}

impl WallSet {
    const HEIGHTS: [f32; 5] = [1.05, 1.35, 1.75, 2.3, 3.0];
    const SEEDS: u32 = 3;
    const LENGTH_M: f32 = 2.5;

    /// The sections of the wall part `part`, on their way into the world.
    fn make(area: &Area, looks: &Looks, part: &str, coming: &mut Coming) -> EngineResult<()> {
        let def = &area.parts.parts[part];
        let material = material_of(def);
        let age = age_of(area, &material);
        let sections: Vec<(usize, u32)> = (0..Self::HEIGHTS.len()).flat_map(|h| (0..Self::SEEDS).map(move |k| (h, k))).collect();
        let build = |&(class, k): &(usize, u32)| {
            let spec = WallSpec {
                base_width: def.size[2] * 1.1,
                top_width: def.size[2] * 0.72,
                tint: def.tint.map_or(Color::WHITE, |[r, g, b]| rgb(r, g, b)),
                ..WallSpec::default()
            };
            let spec = spec.height(Self::HEIGHTS[class]).length(Self::LENGTH_M);
            let mut section = drystone_wall_with(&spec, class as u32 * 10 + k, None)?;
            for level in section.levels_mut() {
                *level = looks.finish(std::mem::take(level), &material)?;
                if let Some(age) = age {
                    level.set_growth(age)?;
                }
            }
            Ok((class, ready(section.lod_levels())))
        };
        let made: Vec<(usize, Levels)> = engine::parallel::on_background_threads(|| build_all(&sections, build))?;
        let empty = WallSet {
            classes: Self::HEIGHTS.iter().map(|&h| (h, vec![])).collect(),
            length: Self::LENGTH_M,
        };
        coming.made.walls.insert(part.into(), empty);
        for (class, levels) in made {
            let part = part.to_string();
            coming.put(vertices(&levels), move |world, _, made| {
                let id = world.spawn_lod_prepared(levels)?;
                let set = made.walls.get_mut(&part).expect("its wall set");
                set.classes[class].1.push(id);
                Ok(())
            });
        }
        Ok(())
    }

    /// The section and place for a wall piece: the lowest height class that
    /// needs no more than a little stretch, then stretched to fit exactly.
    pub fn place(&self, p: &Piece, size: Vec3, k: u64) -> (LodId, Place) {
        let s = Vec3::from(p.scale) * size;
        let (h, ids) = self
            .classes
            .iter()
            .find(|c| c.0 * 1.12 >= s.y)
            .unwrap_or_else(|| self.classes.last().expect("classes"));
        let id = ids[(k % ids.len() as u64) as usize];
        let stretch = Vec3::new(s.x / self.length, s.y / h, p.scale[2]);
        (
            id,
            Place::new(p.pos[0], p.pos[1], p.pos[2])
                .with_yaw_deg(p.yaw_deg)
                .with_stretch(stretch),
        )
    }
}
