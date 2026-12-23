//! Garments made once, on the body of `human-m`, and carried to every other
//! body as it is dressed (`assets/metahuman/tailored/`, made by
//! `tools/garments/tailor.py` from generated 3D models).
//!
//! All people bases have the same skin points in the same order, so what lies
//! over a patch of the one body has its place over the same patch of any
//! other: each garment point moves, turns and grows with the skin round it.
//! Everything here runs on the dressing worker.
use super::{Garment, GarmentFile, Path, PathBuf, Tint};
use engine::anim::SkinMesh;
use engine::glam::{IVec3, Mat3, Vec3};
use engine::prelude::*;
use engine::srgb::{self, Srgb};
use engine::AlbedoMap;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;

/// What a tailored garment's id starts with in the data files.
pub(crate) const PREFIX: &str = "tailored/";

/// Skin points that decide where one garment point goes.
const NEAR: usize = 40;
/// Every so many skin points are enough to carry a garment by.
const EVERY: usize = 3;
/// A second shell this far (metres) out of the skin tells which way is out.
const SHELL: f32 = 0.03;
const CELL: f32 = 0.05;

/// The sidecar of a tailored garment.
#[derive(Deserialize, Debug, Clone)]
struct Side {
    layer: f32,
    /// Mean linear brightness of what takes the dye and the trim's dye.
    mean: Mean,
    /// Skin points a closed glove or boot covers in every pose.
    hides: Vec<u32>,
    /// Drawn for the left side only: the right one is its mirror image.
    #[serde(default)]
    mirror: bool,
    /// Moves with this joint alone (a helmet).
    #[serde(default)]
    joint: Option<String>,
    /// Its skirt swings as cloth on players.
    #[serde(default)]
    swing: bool,
    /// How much of a dye it takes (steel less than cloth).
    #[serde(default = "whole")]
    strength: f32,
    #[serde(default)]
    cloth: bool,
    /// Slung over the others (a belt): nothing under it is left out.
    #[serde(default)]
    strap: bool,
}

fn whole() -> f32 {
    1.0
}

#[derive(Deserialize, Debug, Clone, Copy, Default)]
struct Mean {
    #[serde(default)]
    dye: f32,
    #[serde(default)]
    trim: f32,
}

/// Where and how a tailored garment takes its dyes.
#[derive(Clone)]
pub(super) struct Dyes {
    mask: Arc<image::RgbImage>,
    mean: Mean,
    strength: f32,
    pub(super) swing: bool,
    pub(super) strap: bool,
}

/// `<id>.glb`, `<id>.json` and `<id>.dye.jpg` under the MetaHuman folder.
pub(crate) fn files(metahuman: &Path, id: &str) -> [PathBuf; 3] {
    ["glb", "json", "dye.jpg"].map(|end| metahuman.join(format!("{id}.{end}")))
}

/// The body the garments were made on: its skin's points, body then head.
pub(crate) fn reference_files(metahuman: &Path) -> [PathBuf; 2] {
    ["body.bin", "head.bin"].map(|f| metahuman.join("tailored").join(f))
}

fn invalid(what: String) -> EngineError {
    EngineError::InvalidValue(what)
}

fn read_points(path: &Path) -> EngineResult<Vec<Vec3>> {
    let bytes = std::fs::read(path)
        .map_err(|e| invalid(format!("missing garment asset {}: {e}", path.display())))?;
    let number = |b: &[u8]| f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    Ok(bytes
        .chunks_exact(12)
        .map(|b| Vec3::new(number(b), number(&b[4..]), number(&b[8..])))
        .collect())
}

/// One skin point of the reference body and the same point of this body.
struct Pair {
    from: Vec3,
    out_from: Vec3,
    to: Vec3,
    out_to: Vec3,
    joints: [u16; 4],
    weights: [f32; 4],
}

/// What carries garments from the reference body to one other body.
pub(super) struct Carrier {
    pairs: Vec<Pair>,
    cells: HashMap<IVec3, Vec<u32>>,
}

impl Carrier {
    /// `metahuman`: the folder that holds `tailored/`.
    pub(super) fn new(metahuman: &Path, body: &AnimatedModel) -> EngineResult<Self> {
        let [skin, head] = reference_files(metahuman);
        let mut pairs = vec![];
        for (path, material) in [(skin, "skin_body"), (head, "head")] {
            let from = read_points(&path)?;
            let mesh = body
                .meshes
                .iter()
                .find(|m| m.material == material)
                .ok_or_else(|| invalid(format!("a body without `{material}` to dress")))?;
            if mesh.positions.len() != from.len() {
                // The single-body export has a head of its own. Its neck is
                // part of the body's skin, which then carries the headwear.
                if material == "head" {
                    continue;
                }
                return Err(invalid(format!(
                    "{} has {} points, this body's skin {}: it belongs to other bases",
                    path.display(),
                    from.len(),
                    mesh.positions.len()
                )));
            }
            add_pairs(&mut pairs, &from, mesh);
        }
        let mut cells: HashMap<IVec3, Vec<u32>> = HashMap::new();
        for (i, p) in pairs.iter().enumerate() {
            cells.entry(cell(p.from)).or_default().push(i as u32);
        }
        Ok(Self { pairs, cells })
    }

    /// The [`NEAR`] nearest skin points of the reference body, nearest first.
    fn near(&self, p: Vec3, found: &mut Vec<(f32, u32)>) {
        for reach in 1..=12 {
            found.clear();
            let c = cell(p);
            for x in -reach..=reach {
                for y in -reach..=reach {
                    for z in -reach..=reach {
                        let Some(ids) = self.cells.get(&(c + IVec3::new(x, y, z))) else {
                            continue;
                        };
                        found.extend(
                            ids.iter()
                                .map(|&i| (self.pairs[i as usize].from.distance_squared(p), i)),
                        );
                    }
                }
            }
            // Whole only as far as the cells looked at reach.
            let sure = (reach as f32 * CELL).powi(2);
            if found.len() >= NEAR {
                found.select_nth_unstable_by(NEAR - 1, |a, b| a.0.total_cmp(&b.0));
                if found[NEAR - 1].0 <= sure {
                    found.truncate(NEAR);
                    break;
                }
            }
        }
        found.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        found.truncate(NEAR);
    }

    /// Where `p` with normal `n` beside the reference body lies beside this
    /// one, and the joints it follows.
    fn carry(&self, p: Vec3, n: Vec3, found: &mut Vec<(f32, u32)>) -> Carried {
        self.near(p, found);
        let reach = found.last().map_or(1.0, |f| f.0).max(1e-8) * 1.05;
        let weight = |d: f32| (1.0 - d / reach).powi(2);
        let (mut total, mut from, mut to) = (0.0, Vec3::ZERO, Vec3::ZERO);
        for &(d, i) in found.iter() {
            let (w, pair) = (weight(d), &self.pairs[i as usize]);
            total += w;
            from += pair.from * w;
            to += pair.to * w;
        }
        let (from, to) = (from / total, to / total);
        let (mut a, mut b) = (0.0f32, 0.0f32);
        for &(d, i) in found.iter() {
            let (w, pair) = (weight(d), &self.pairs[i as usize]);
            a += w * pair.from.distance_squared(from);
            b += w * pair.to.distance_squared(to);
        }
        let grow = (b / a.max(1e-12)).sqrt();
        // The least squares turn and stretch of the patch and its outer
        // shell, held a little to an even growth.
        let outer = |m: Vec3, v: Vec3| Mat3::from_cols(m * v.x, m * v.y, m * v.z);
        let (mut cross, mut own) = (Mat3::ZERO, Mat3::ZERO);
        for &(d, i) in found.iter() {
            let (w, pair) = (weight(d) / total, &self.pairs[i as usize]);
            let (q, r) = (pair.from - from, pair.to - to);
            cross += outer(r, q) * w;
            own += outer(q, q) * w;
            let (q, r) = (pair.out_from * SHELL, pair.out_to * SHELL * grow);
            cross += outer(r, q) * w;
            own += outer(q, q) * w;
        }
        let hold = 0.05 * (own.x_axis.x + own.y_axis.y + own.z_axis.z) / 3.0;
        cross += Mat3::from_diagonal(Vec3::splat(hold * grow));
        own += Mat3::from_diagonal(Vec3::splat(hold));
        let m = cross * own.inverse();
        let first = &self.pairs[found[0].1 as usize];
        Carried {
            at: to + m * (p - from),
            normal: (m.inverse().transpose() * n).normalize_or(n),
            joints: first.joints,
            weights: first.weights,
        }
    }

    /// `mesh` as it lies on this body, on this body's joints.
    fn carry_mesh(&self, mesh: &mut SkinMesh) {
        let mut found = Vec::new();
        let carried: Vec<Carried> = mesh
            .positions
            .iter()
            .zip(mesh.normals.iter())
            .map(|(&p, &n)| self.carry(p, n, &mut found))
            .collect();
        mesh.positions = carried.iter().map(|c| c.at).collect::<Vec<_>>().into();
        mesh.normals = carried.iter().map(|c| c.normal).collect::<Vec<_>>().into();
        mesh.joints = carried.iter().map(|c| c.joints).collect::<Vec<_>>().into();
        mesh.weights = carried.iter().map(|c| c.weights).collect::<Vec<_>>().into();
    }

    /// The garment `id` (`tailored/...`) for `body`. `near`: for a player, whom
    /// one sees up close, with the big pieces' maps at their full size.
    pub(super) fn garment(
        &self,
        metahuman: &Path,
        id: &str,
        body: &AnimatedModel,
        near: bool,
    ) -> EngineResult<Garment> {
        let [glb, json, dye] = files(metahuman, id);
        for p in [&glb, &json, &dye] {
            if !p.is_file() {
                return Err(invalid(format!(
                    "missing garment asset {} (tools/garments/tailor.py makes it)",
                    p.display()
                )));
            }
        }
        let side: Side = solvane_base::files::read_json(&json).map_err(invalid)?;
        let mut model = if near {
            crate::character::load_close_up(&glb, metahuman)?
        } else {
            crate::character::load_model(&glb, metahuman)?
        };
        for mesh in &mut model.meshes {
            if side.mirror {
                mirror(mesh);
            }
            self.carry_mesh(mesh);
            if side.cloth {
                mesh.maps.look = SurfaceLook::cloth([0.053, 0.043, 0.037]);
            }
        }
        model.skeleton = body.skeleton.clone();
        model.bind_local = body.bind_local.clone();
        if let Some(name) = &side.joint {
            let joint = body
                .skeleton
                .joint_index(name)
                .ok_or_else(|| invalid(format!("{id}: no joint `{name}` to ride on")))?;
            for mesh in &mut model.meshes {
                let n = mesh.positions.len();
                mesh.joints = vec![[joint as u16, 0, 0, 0]; n].into();
                mesh.weights = vec![[1.0, 0.0, 0.0, 0.0]; n].into();
            }
        }
        let mask = image::open(&dye)
            .map_err(|e| invalid(format!("{}: {e}", dye.display())))?
            .into_rgb8();
        let body_vertices = body
            .meshes
            .iter()
            .find(|m| m.material.starts_with(super::BODY_MATERIAL))
            .map_or(0, |m| m.positions.len());
        Ok(Garment {
            model,
            file: GarmentFile {
                layer: side.layer,
                tint: Tint {
                    colour: Srgb([255; 3]),
                    mean_lum: 1.0,
                },
                hides: side.hides,
                body_vertices,
            },
            dyes: Some(Dyes {
                mask: Arc::new(mask),
                mean: side.mean,
                strength: side.strength,
                swing: side.swing,
                strap: side.strap,
            }),
        })
    }
}

struct Carried {
    at: Vec3,
    normal: Vec3,
    joints: [u16; 4],
    weights: [f32; 4],
}

fn cell(p: Vec3) -> IVec3 {
    (p / CELL).floor().as_ivec3()
}

fn add_pairs(pairs: &mut Vec<Pair>, from: &[Vec3], mesh: &SkinMesh) {
    let mut out = vec![Vec3::ZERO; from.len()];
    for t in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| from[i as usize]);
        let n = (b - a).cross(c - a);
        for &i in t {
            out[i as usize] += n;
        }
    }
    let normals = mesh.sound_normals();
    for i in (0..from.len()).step_by(EVERY) {
        // A point no face uses has no way out of the skin.
        let Some(out_from) = out[i].try_normalize() else {
            continue;
        };
        pairs.push(Pair {
            from: from[i],
            out_from,
            to: mesh.positions[i],
            out_to: normals[i],
            joints: mesh.joints[i],
            weights: mesh.weights[i],
        });
    }
}

/// Adds the right-hand twin of a piece made for the left side.
fn mirror(mesh: &mut SkinMesh) {
    let n = mesh.positions.len() as u32;
    let flip = |v: &Vec3| Vec3::new(-v.x, v.y, v.z);
    let twin = |list: &[Vec3]| list.iter().copied().chain(list.iter().map(flip)).collect::<Vec<_>>();
    mesh.positions = twin(&mesh.positions).into();
    mesh.normals = twin(&mesh.normals).into();
    let faces: Vec<u32> = mesh
        .indices
        .chunks_exact(3)
        .flat_map(|t| [t[0] + n, t[2] + n, t[1] + n])
        .collect();
    mesh.indices = mesh.indices.iter().copied().chain(faces).collect::<Vec<_>>().into();
    mesh.uvs = mesh.uvs.repeat(2).into();
    mesh.colors = mesh.colors.repeat(2).into();
}

impl Dyes {
    /// Colours what of `mesh` takes a dye: its own light and dark in the new
    /// colour. Buckles, lining and lacing stay as they are.
    pub(super) fn apply(&self, mesh: &mut SkinMesh, dye: Option<Srgb>, trim: Option<Srgb>) {
        let Some(map) = mesh.albedo.as_mut() else {
            return;
        };
        if dye.is_none() && trim.is_none() {
            return;
        }
        let linear: [f32; 256] = std::array::from_fn(|i| srgb::to_linear(i as f32 / 255.0));
        let wanted = [(dye, self.mean.dye), (trim.or(dye), self.mean.trim)]
            .map(|(c, mean)| c.filter(|_| mean > 0.0).map(|c| Vec3::from(c.linear()) / mean));
        let mut texels = map.rgba.texels().into_owned();
        let (mw, mh) = self.mask.dimensions();
        for (i, p) in texels.chunks_exact_mut(4).enumerate() {
            let (x, y) = (i as u32 % map.width, i as u32 / map.width);
            let m = self.mask.get_pixel(x * mw / map.width, y * mh / map.height);
            let own = Vec3::new(linear[p[0] as usize], linear[p[1] as usize], linear[p[2] as usize]);
            let light = super::luminance(own);
            let mut c = own;
            for (k, colour) in wanted.iter().enumerate() {
                if let Some(colour) = colour {
                    let share = m.0[k] as f32 / 255.0 * self.strength;
                    c += (*colour * light - own) * share;
                }
            }
            for (p, c) in p.iter_mut().zip(c.to_array()) {
                *p = (srgb::from_linear(c.clamp(0.0, 1.0)) * 255.0).round() as u8;
            }
        }
        *map = AlbedoMap {
            width: map.width,
            height: map.height,
            rgba: texels.into(),
        };
    }
}
