//! Calibration scene: one square kilometre of the Suncoast Downs, generated
//! from `data/areas` (the area strategy's first proof, 2026-12-06).
//!
//! The authored map (`maps/suncoast_patch.json`: the road, Beacon Hill's
//! tower, the Broken Aqueduct) and the biome and POI recipes go through the
//! `areas` crate; this scene only draws what it planned, on Engine's streamed
//! world, the same terrain path the game will use.
//!
//! Views (`PATCH_VIEW`):
//! - `hero` (default): the Broken Aqueduct from the road, the hand spot's
//!   own camera, for the paint-over comparison;
//! - `audit`: the walking audit. Every `PATCH_AUDIT_FRAMES` frames the camera
//!   jumps to another seeded spot of the patch, at a player's follow camera,
//!   and reports whether a POI and the landmark are in view
//!   (`audit_<n>_poi`, `audit_<n>_landmark`, and the shares over all shots).
//!
//! Run: `cargo run --release -p patch`. Verify runs: see `calibration/README.md`.
use engine::glam::{Mat3, Vec2};
use engine::prelude::*;
use engine::stream::{StreamSettings, Tile, WorldGenerator, WorldStream};
use solvane_areas::{data::PartShape, data::ScatterRule, noise, Area, Piece};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

const WIDTH: u32 = 1376;
const HEIGHT: u32 = 768;
const FOV_Y: f32 = 50.0;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

// ------------------------------------------------------------------ meshes

/// Adds a flat quad facing `want` (the winding is fixed to match).
fn quad(mesh: &mut Mesh, m: &Mat4, p: [Vec3; 4], want: Vec3, color: Color) -> EngineResult<()> {
    let w: Vec<Vec3> = p.iter().map(|v| m.transform_point3(*v)).collect();
    let n = m.transform_vector3(want).normalize_or_zero();
    let face = (w[1] - w[0]).cross(w[2] - w[0]);
    let order: [usize; 4] = if face.dot(n) >= 0.0 { [0, 1, 2, 3] } else { [3, 2, 1, 0] };
    let mut ids = Vec::with_capacity(4);
    for &i in &order {
        let id = mesh.add_point(w[i])?;
        mesh.set_point_normal(id, n)?;
        mesh.set_point_color(id, color)?;
        ids.push(id);
    }
    mesh.add_face(&ids)
}

/// A box from y 0 to `s.y`, centred in x and z.
fn add_box(mesh: &mut Mesh, m: &Mat4, s: Vec3, color: Color) -> EngineResult<()> {
    let (x, z) = (s.x * 0.5, s.z * 0.5);
    let c = |a: f32, b: f32, cc: f32| Vec3::new(a, b, cc);
    let y = s.y;
    quad(mesh, m, [c(-x, y, -z), c(x, y, -z), c(x, y, z), c(-x, y, z)], Vec3::Y, color)?;
    quad(mesh, m, [c(-x, 0.0, -z), c(x, 0.0, -z), c(x, 0.0, z), c(-x, 0.0, z)], -Vec3::Y, color)?;
    quad(mesh, m, [c(-x, 0.0, z), c(x, 0.0, z), c(x, y, z), c(-x, y, z)], Vec3::Z, color)?;
    quad(mesh, m, [c(-x, 0.0, -z), c(x, 0.0, -z), c(x, y, -z), c(-x, y, -z)], -Vec3::Z, color)?;
    quad(mesh, m, [c(x, 0.0, -z), c(x, 0.0, z), c(x, y, z), c(x, y, -z)], Vec3::X, color)?;
    quad(mesh, m, [c(-x, 0.0, -z), c(-x, 0.0, z), c(-x, y, z), c(-x, y, -z)], -Vec3::X, color)
}

/// A cylinder along y from 0 to `s.y`, diameters `s.x` and `s.z`.
fn add_cylinder(mesh: &mut Mesh, m: &Mat4, s: Vec3, color: Color) -> EngineResult<()> {
    let sides = 18;
    let (rx, rz, h) = (s.x * 0.5, s.z * 0.5, s.y);
    let at = |i: u32| {
        let a = i as f32 / sides as f32 * std::f32::consts::TAU;
        (a.cos() * rx, a.sin() * rz, Vec3::new(a.cos(), 0.0, a.sin()))
    };
    let nm = Mat3::from_mat4(*m).inverse().transpose();
    for i in 0..sides {
        let (x0, z0, n0) = at(i);
        let (x1, z1, n1) = at(i + 1);
        let p = [
            Vec3::new(x0, 0.0, z0),
            Vec3::new(x1, 0.0, z1),
            Vec3::new(x1, h, z1),
            Vec3::new(x0, h, z0),
        ];
        let w: Vec<Vec3> = p.iter().map(|v| m.transform_point3(*v)).collect();
        let n = [nm * n0, nm * n1, nm * n1, nm * n0].map(|v| v.normalize_or_zero());
        let face = (w[1] - w[0]).cross(w[2] - w[0]);
        let order: [usize; 4] = if face.dot(n[0] + n[1]) >= 0.0 { [0, 1, 2, 3] } else { [3, 2, 1, 0] };
        let mut ids = Vec::with_capacity(4);
        for &j in &order {
            let id = mesh.add_point(w[j])?;
            mesh.set_point_normal(id, n[j])?;
            mesh.set_point_color(id, color)?;
            ids.push(id);
        }
        mesh.add_face(&ids)?;
        for (y, want) in [(h, Vec3::Y), (0.0, -Vec3::Y)] {
            let tri = [Vec3::new(0.0, y, 0.0), Vec3::new(x0, y, z0), Vec3::new(x1, y, z1)];
            let w: Vec<Vec3> = tri.iter().map(|v| m.transform_point3(*v)).collect();
            let n = m.transform_vector3(want).normalize_or_zero();
            let ids: Vec<PointId> = if (w[1] - w[0]).cross(w[2] - w[0]).dot(n) >= 0.0 {
                vec![0, 1, 2]
            } else {
                vec![2, 1, 0]
            }
            .into_iter()
            .map(|j| {
                let id = mesh.add_point(w[j])?;
                mesh.set_point_normal(id, n)?;
                mesh.set_point_color(id, color)?;
                Ok(id)
            })
            .collect::<EngineResult<_>>()?;
            mesh.add_face(&ids)?;
        }
    }
    Ok(())
}

/// An arch block `s.x` wide (the clear span), `s.y` tall, `s.z` deep, with
/// a half-round opening springing from its foot.
fn add_arch(mesh: &mut Mesh, m: &Mat4, s: Vec3, color: Color) -> EngineResult<()> {
    let (hw, h, hd) = (s.x * 0.5, s.y, s.z * 0.5);
    let r = hw;
    // Angles from the left springing (pi) to the right (0), with the
    // corners of the block so its outline stays square.
    let mut angles: Vec<f32> = (0..=24).map(|i| std::f32::consts::PI * (1.0 - i as f32 / 24.0)).collect();
    angles.push(h.atan2(-hw));
    angles.push(h.atan2(hw));
    angles.sort_by(|a, b| b.total_cmp(a));
    let outer = |a: f32| {
        let (sn, cs) = a.sin_cos();
        let mut t = f32::MAX;
        if cs.abs() > 1e-5 {
            t = t.min(hw / cs.abs());
        }
        if sn > 1e-5 {
            t = t.min(h / sn);
        }
        Vec3::new(cs * t, sn * t, 0.0)
    };
    for w in angles.windows(2) {
        let (a0, a1) = (w[0], w[1]);
        let p0 = Vec3::new(a0.cos() * r, a0.sin() * r, 0.0);
        let p1 = Vec3::new(a1.cos() * r, a1.sin() * r, 0.0);
        let (q0, q1) = (outer(a0), outer(a1));
        for (z, want) in [(hd, Vec3::Z), (-hd, -Vec3::Z)] {
            let zz = Vec3::new(0.0, 0.0, z);
            quad(mesh, m, [p0 + zz, p1 + zz, q1 + zz, q0 + zz], want, color)?;
        }
        // The underside of the arch, facing in.
        let mid = -(Vec3::new(((a0 + a1) * 0.5).cos(), ((a0 + a1) * 0.5).sin(), 0.0));
        quad(
            mesh,
            m,
            [p0 + Vec3::Z * hd, p1 + Vec3::Z * hd, p1 - Vec3::Z * hd, p0 - Vec3::Z * hd],
            mid,
            color,
        )?;
    }
    let c = Vec3::new;
    quad(mesh, m, [c(-hw, h, -hd), c(hw, h, -hd), c(hw, h, hd), c(-hw, h, hd)], Vec3::Y, color)?;
    quad(mesh, m, [c(hw, 0.0, -hd), c(hw, 0.0, hd), c(hw, h, hd), c(hw, h, -hd)], Vec3::X, color)?;
    quad(mesh, m, [c(-hw, 0.0, -hd), c(-hw, 0.0, hd), c(-hw, h, hd), c(-hw, h, -hd)], -Vec3::X, color)
}

/// The transform of a piece: foot at its place, turned, leaning, scaled.
/// Pieces that lie down are turned about their middle and rest on the
/// ground with their thickness.
fn piece_matrix(p: &Piece, size: Vec3, origin: Vec3) -> (Mat4, Vec3) {
    let s = Vec3::from(p.scale) * size;
    let rot = Mat4::from_rotation_y(p.yaw_deg.to_radians())
        * Mat4::from_rotation_x(p.pitch_deg.to_radians())
        * Mat4::from_rotation_z(p.roll_deg.to_radians());
    let foot = Vec3::from(p.pos) - origin;
    if p.roll_deg.abs() > 45.0 {
        let lift = Vec3::Y * (s.x * 0.5);
        let m = Mat4::from_translation(foot + lift) * rot * Mat4::from_translation(-Vec3::Y * s.y * 0.5);
        (m, s)
    } else {
        (Mat4::from_translation(foot) * rot, s)
    }
}

// ----------------------------------------------------------------- textures

struct Looks {
    layers: BTreeMap<String, (TextureLayer, f32, f32)>,
}

impl Looks {
    fn load() -> EngineResult<Self> {
        let dir = root().join("../assets/textures");
        let mut layers = BTreeMap::new();
        // name: (folder, tile metres, roughness)
        for (name, tile, rough) in [
            ("limestone", 2.0, 0.85),
            ("ashlar", 4.0, 0.85),
            ("concord_ashlar", 4.5, 0.85),
            ("rubble", 3.0, 0.9),
            ("flagstone", 3.0, 0.85),
            ("bark", 2.0, 0.9),
        ] {
            layers.insert(name.to_string(), (TextureLayer::load(dir.join(name), tile)?, tile, rough));
        }
        Ok(Self { layers })
    }

    fn finish(&self, mut mesh: Mesh, material: &str) -> EngineResult<Mesh> {
        if let Some((layer, tile, rough)) = self.layers.get(material) {
            layer.apply_scaled(&mut mesh, *tile)?;
            mesh.set_surface_material(SurfaceMaterial { roughness: *rough, ..SurfaceMaterial::DEFAULT });
        }
        Ok(mesh)
    }
}

// ------------------------------------------------------------------- world

/// The LOD models scattered and placed: trees and rocks.
#[derive(Clone, Default)]
struct Models {
    trees: BTreeMap<String, Vec<LodId>>,
    rocks: BTreeMap<String, Vec<LodId>>,
}

impl Models {
    fn pick(&self, area: &Area, part: &str, k: u64) -> Option<LodId> {
        let def = area.parts.parts.get(part)?;
        let set = match def.shape {
            PartShape::Tree => self.trees.get(def.tree.as_deref()?)?,
            PartShape::Rock => self.rocks.get(def.rock.as_deref()?)?,
            _ => return None,
        };
        (!set.is_empty()).then(|| set[(k % set.len() as u64) as usize])
    }
}

fn build_models(world: &mut World) -> EngineResult<Models> {
    let mut m = Models::default();
    let cyp = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Cypress, k))?;
    let oak = build_all(&[0u32, 1], |&k| tree_model(TreeSpecies::Oak, k))?;
    let shrub = build_all(&[0u32, 1, 2], |&k| shrub_model(k))?;
    for (name, set) in [("cypress", cyp), ("oak", oak), ("shrub", shrub)] {
        let ids = set.iter().map(|t| world.spawn_lod(t.lod_levels())).collect::<EngineResult<Vec<_>>>()?;
        m.trees.insert(name.into(), ids);
    }
    for (name, shape) in [
        ("boulder", RockShape::Boulder),
        ("block", RockShape::Block),
        ("slab", RockShape::Slab),
        ("spire", RockShape::Spire),
    ] {
        let set = build_all(&[0u32, 1, 2], |&k| rock_model(shape, k + 11))?;
        let ids = set.iter().map(|r| world.spawn_lod(r.lod_levels())).collect::<EngineResult<Vec<_>>>()?;
        m.rocks.insert(name.into(), ids);
    }
    Ok(m)
}

/// Engine place of a model piece (a tree or a rock).
fn model_place(p: &Piece, size: Vec3) -> Place {
    Place::new(p.pos[0], p.pos[1], p.pos[2])
        .with_yaw_deg(p.yaw_deg)
        .with_pitch_deg(p.pitch_deg)
        .with_roll_deg(p.roll_deg)
        .with_stretch(Vec3::from(p.scale) * size)
}

struct Downs {
    area: Arc<Area>,
    models: Models,
}

impl Downs {
    /// Is the point in one of this rule's clumps?
    fn in_clump(&self, rule: &ScatterRule, x: f32, z: f32) -> bool {
        if rule.coverage >= 1.0 || rule.patch_m <= 0.0 {
            return true;
        }
        let seed = self.area.seed() ^ rule.id.len() as u64 * 0x9E37;
        let v = noise::fbm2(seed, x / (rule.patch_m * 2.5), z / (rule.patch_m * 2.5), 3) * 0.5 + 0.5;
        v > 1.0 - rule.coverage * 1.4
    }
}

impl WorldGenerator for Downs {
    fn height(&self, x: f32, z: f32) -> f32 {
        self.area.height(x, z)
    }

    fn ground_cover(&self, x: f32, z: f32) -> Option<GroundCover> {
        Some(GroundCover { green: self.area.cover(x, z).green, snow_line: 1.0e4 })
    }

    fn grain(&self, x: f32, z: f32) -> f32 {
        self.area.grain(x, z)
    }

    fn has_water(&self) -> bool {
        false
    }

    fn populate(&self, tile: &mut Tile) -> EngineResult<()> {
        let (min, max) = (tile.min(), tile.max());
        let area = &self.area;
        for (ri, rule) in area.biome.scatter.iter().enumerate() {
            let def = &area.parts.parts[&rule.part];
            let size = Vec3::from(def.size);
            let places = Scatter::new(tile.seed() ^ (ri as u32 + 1).wrapping_mul(0x9E37_79B9))
                .rect(min.x, min.y, max.x, max.y)
                .spacing(rule.spacing_m)
                .density(rule.density)
                .scale_range(rule.scale[0], rule.scale[1])
                .on_ground(|x, z| area.height(x, z) - 0.15)
                .only_where(|x, z| self.in_clump(rule, x, z) && area.allows(rule, x, z))
                .places()?;
            for (i, p) in places.into_iter().enumerate() {
                let Some(model) = self.models.pick(area, &rule.part, i as u64 ^ tile.seed() as u64) else {
                    continue;
                };
                let place = if def.shape == PartShape::Rock {
                    // Rocks are sized by their part and sunk a quarter.
                    let s = p.scale;
                    let at = p.position - Vec3::Y * size.y * s * 0.25;
                    Place::new(at.x, at.y, at.z).with_yaw_deg(p.yaw_degrees).with_stretch(size * s)
                } else {
                    p
                };
                tile.place(model, place);
            }
        }
        Ok(())
    }
}

/// The pieces that are built meshes (not trees or rocks), merged into one
/// mesh per material and per group (a POI, a hand spot, a landmark), so
/// each texture is held once per group.
fn spawn_pieces(world: &mut World, area: &Area, models: &Models, looks: &Looks) -> EngineResult<usize> {
    let mut groups: Vec<(&str, Vec<&Piece>)> = vec![];
    for (id, p) in area.landmark_pieces.iter().chain(area.hand_pieces.iter()) {
        groups.push((id, p.iter().collect()));
    }
    for p in &area.pois {
        groups.push((&p.recipe, p.pieces.iter().collect()));
    }
    // Field walls and hedgerows: one group per 128 m square, so each merged
    // mesh stays small enough to cull.
    let mut tiles: BTreeMap<(i32, i32), Vec<&Piece>> = BTreeMap::new();
    for p in &area.bounds {
        tiles.entry(((p.pos[0] / 128.0).floor() as i32, (p.pos[2] / 128.0).floor() as i32)).or_default().push(p);
    }
    groups.extend(tiles.into_values().map(|v| ("bounds", v)));
    let mut model_places: BTreeMap<LodId, Vec<Place>> = BTreeMap::new();
    let mut meshes = 0;
    for (gi, (_, pieces)) in groups.iter().enumerate() {
        let Some(first) = pieces.first() else { continue };
        let origin = Vec3::from(first.pos);
        let mut by_material: BTreeMap<String, Mesh> = BTreeMap::new();
        for (k, p) in pieces.iter().enumerate() {
            let def = &area.parts.parts[&p.part];
            let size = Vec3::from(def.size);
            if matches!(def.shape, PartShape::Tree | PartShape::Rock) {
                if let Some(model) = models.pick(area, &p.part, (gi * 31 + k) as u64) {
                    let size = if def.shape == PartShape::Tree { Vec3::ONE } else { size };
                    model_places.entry(model).or_default().push(model_place(p, size));
                }
                continue;
            }
            let material = def.material.clone().unwrap_or_else(|| "limestone".into());
            let mesh = by_material.entry(material).or_default();
            let color = rgb(235, 232, 226);
            match def.shape {
                PartShape::Box => {
                    let (m, s) = piece_matrix(p, size, origin);
                    add_box(mesh, &m, s, color)?;
                }
                PartShape::Cylinder => {
                    let (m, s) = piece_matrix(p, size, origin);
                    add_cylinder(mesh, &m, s, color)?;
                }
                PartShape::Arch => {
                    let (m, s) = piece_matrix(p, size, origin);
                    add_arch(mesh, &m, s, color)?;
                }
                PartShape::Tree | PartShape::Rock => {}
            }
        }
        for (material, mesh) in by_material {
            if mesh.face_count() == 0 {
                continue;
            }
            let mut mesh = looks.finish(mesh, &material)?;
            if let Some(&[moss, lichen, stains]) = area.parts.age.get(&material) {
                mesh.set_growth(Growth { moss, lichen, stains })?;
            }
            let id = world.spawn(mesh);
            world.set_place(id, Place::new(origin.x, origin.y, origin.z))?;
            meshes += 1;
        }
    }
    for (model, places) in model_places {
        world.set_lod_places(model, &places)?;
    }
    Ok(meshes)
}

/// The road: a ribbon of flagstones laid on the ground, in 100 m pieces.
fn spawn_road(world: &mut World, area: &Area, looks: &Looks) -> EngineResult<()> {
    for road in &area.map.roads {
        let mut samples = vec![];
        for w in road.points.windows(2) {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let n = ((b - a).length() / 1.0).ceil() as usize;
            for i in 0..n {
                samples.push(a + (b - a) * (i as f32 / n as f32));
            }
        }
        samples.push(Vec2::from(*road.points.last().unwrap_or(&[0.0, 0.0])));
        let half = road.width_m * 0.5;
        for chunk in samples.windows(2).collect::<Vec<_>>().chunks(100) {
            let origin = chunk[0][0];
            let o3 = Vec3::new(origin.x, area.height(origin.x, origin.y), origin.y);
            let mut mesh = Mesh::new();
            for w in chunk {
                let (a, b) = (w[0], w[1]);
                let d = (b - a).normalize_or_zero();
                let side = Vec2::new(-d.y, d.x) * half;
                let at = |p: Vec2| Vec3::new(p.x, area.height(p.x, p.y) + 0.07, p.y) - o3;
                let ps = [at(a - side), at(a + side), at(b + side), at(b - side)];
                quad(&mut mesh, &Mat4::IDENTITY, ps, Vec3::Y, rgb(225, 220, 210))?;
            }
            let mesh = looks.finish(mesh, &road.material)?;
            let id = world.spawn(mesh);
            world.set_place(id, Place::new(o3.x, o3.y, o3.z))?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ camera

fn yaw_pitch(from: Vec3, to: Vec3) -> (f32, f32) {
    let d = to - from;
    let yaw = d.x.atan2(d.z).to_degrees();
    let pitch = d.y.atan2(Vec2::new(d.x, d.z).length()).to_degrees();
    (yaw, pitch)
}

/// A seeded player spot for audit shot `n`: on walkable ground, off the
/// pieces, with a facing.
fn audit_spot(area: &Area, n: u32) -> (Vec3, f32) {
    let b = area.map.bounds;
    let mut k = 0;
    loop {
        let h = noise::hash3(area.seed() ^ 0xA0D17, n as i64, k);
        let x = b[0] + 40.0 + noise::unit(h) * (b[2] - b[0] - 80.0);
        let z = b[1] + 40.0 + noise::unit(h.rotate_left(20)) * (b[3] - b[1] - 80.0);
        let yaw = noise::unit(h.rotate_left(40)) * 360.0;
        k += 1;
        if area.slope(x, z) < 0.4 || k > 50 {
            return (Vec3::new(x, area.height(x, z), z), yaw);
        }
    }
}

/// Is a point in view of the camera (inside the frame and not hidden by
/// the ground or a piece)?
fn in_view(world: &World, eye: Vec3, yaw: f32, pitch: f32, target: Vec3, max: f32) -> bool {
    let d = target - eye;
    let dist = d.length();
    if dist > max || dist < 1.0 {
        return false;
    }
    let (ty, tp) = yaw_pitch(eye, target);
    let half_h = FOV_Y * 0.5 * WIDTH as f32 / HEIGHT as f32;
    let dy = ((ty - yaw + 540.0) % 360.0) - 180.0;
    if dy.abs() > half_h * 0.9 || (tp - pitch).abs() > FOV_Y * 0.45 {
        return false;
    }
    match world.cast_ray(eye, d / dist, dist) {
        Some(hit) => hit.distance > dist - 4.0,
        None => true,
    }
}

fn main() -> EngineResult<()> {
    let data = root().join("../../data/areas");
    let area = Arc::new(Area::load(&data, "suncoast_patch").map_err(|e| EngineError::InvalidValue(e.to_string()))?);
    let view = setting("PATCH_VIEW").unwrap_or_else(|| "hero".into());
    let hour = setting("PATCH_HOUR").and_then(|h| h.parse::<f32>().ok()).unwrap_or(16.5);
    let audit_frames = setting("PATCH_AUDIT_FRAMES").and_then(|h| h.parse::<u64>().ok()).unwrap_or(40);
    let settings = Settings::default().window(WIDTH, HEIGHT).vsync(false).quality(Quality::High);
    let mut audit = (0u32, 0u32, 0u32); // shots, with a POI, with the landmark
    let mut shot_cam: Option<(Vec3, f32, f32)> = None;
    let mut frame_no: u64 = 0;
    Engine::run_with_settings("Solvane calibration: Suncoast Downs patch", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_eye_adaptation(Some(EyeAdaptation::default()));
            world.set_weathering(Weathering::new(0.6, 0.7)?.edge_width(0.05)?);
            world.set_view_distance(4000.0)?;
            world.set_camera_lens(FOV_Y, 0.1);
            let looks = Looks::load()?;
            let models = build_models(world)?;
            let meshes = spawn_pieces(world, &area, &models, &looks)?;
            spawn_road(world, &area, &looks)?;
            let dry = area.dry_ground_rgb();
            let chalk = area.rock_rgb();
            let flowers = area.biome.ground.flowers;
            let stream = WorldStream::new(Downs { area: area.clone(), models }, StreamSettings::default())
                .with_terrain(move |t| {
                    // Steep banks break through to the chalk underneath.
                    t.with_color(rgb(chalk[0], chalk[1], chalk[2]))
                        .with_dry_ground(rgb(dry[0], dry[1], dry[2]))
                        .with_flowers(flowers)
                        .with_grass(Some(Grass { height: 0.45, density: 2.0, distance: 60.0 }))
                });
            world.set_stream(Some(stream))?;
            world.report("pois", area.pois.len());
            world.report("piece_meshes", meshes);
            world.report("sight_coverage", area.sight_coverage());
        }

        // The camera.
        let this_frame = frame_no;
        frame_no += 1;
        let (eye, yaw, pitch) = if view == "audit" {
            let n = (this_frame / audit_frames) as u32;
            let (feet, face) = audit_spot(&area, n);
            let back = Vec3::new(face.to_radians().sin(), 0.0, face.to_radians().cos());
            let mut eye = feet - back * 5.5 + Vec3::Y * 2.8;
            eye.y = eye.y.max(area.height(eye.x, eye.z) + 1.0);
            let (y, p) = yaw_pitch(eye, feet + back * 30.0 + Vec3::Y * 1.6);
            (eye, y, p)
        } else {
            let mut v = area.map.hand_spots[0].view.clone().expect("the hand spot has a view");
            // PATCH_EYE / PATCH_LOOK = "x,z,height above ground": another camera.
            let three = |name: &str| {
                setting(name).and_then(|s| {
                    let n: Vec<f32> = s.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                    (n.len() == 3).then(|| [n[0], n[1], n[2]])
                })
            };
            if let Some([x, z, h]) = three("PATCH_EYE") {
                (v.eye, v.eye_height_m) = ([x, z], h);
            }
            if let Some([x, z, h]) = three("PATCH_LOOK") {
                (v.look_at, v.look_height_m) = ([x, z], h);
            }
            let eye = Vec3::new(v.eye[0], area.height(v.eye[0], v.eye[1]) + v.eye_height_m, v.eye[1]);
            let at = Vec3::new(v.look_at[0], area.height(v.look_at[0], v.look_at[1]) + v.look_height_m, v.look_at[1]);
            let (y, p) = yaw_pitch(eye, at);
            (eye, y, p)
        };
        world.look_first_person(eye, yaw, pitch);
        if frame.first || shot_cam.is_none_or(|c| c.0 != eye) {
            world.prepare_stream(20.0);
            shot_cam = Some((eye, yaw, pitch));
        }

        // The walking audit: judge each spot just before the camera moves on.
        if view == "audit" && this_frame % audit_frames == audit_frames - 2 {
            let n = (this_frame / audit_frames) as u32;
            let sight = area.map.pois.sight_m;
            let poi = area.sight_points().iter().any(|p| {
                let t = Vec3::new(p[0], area.height(p[0], p[1]) + 1.2, p[1]);
                in_view(world, eye, yaw, pitch, t, sight)
            });
            let landmark = area.map.landmarks.iter().any(|l| {
                let t = Vec3::new(l.at[0], area.height(l.at[0], l.at[1]) + 12.0, l.at[1]);
                in_view(world, eye, yaw, pitch, t, 3000.0)
            });
            audit.0 += 1;
            audit.1 += poi as u32;
            audit.2 += landmark as u32;
            world.report(format!("audit_{n}_poi"), poi);
            world.report(format!("audit_{n}_landmark"), landmark);
            world.report("audit_shots", audit.0);
            world.report("audit_poi_share", audit.1 as f32 / audit.0 as f32);
            world.report("audit_landmark_share", audit.2 as f32 / audit.0 as f32);
        }
        world.check("camera above the ground", eye.y > area.height(eye.x, eye.z));
        Ok(())
    })
}
