//! Garments made once, on the body of `human-m`, and carried to every other
//! body as it is dressed (`assets/metahuman/tailored/`, made by
//! `tools/garments/tailor.py` from generated 3D models).
//!
//! All people bases have the same skin points in the same order, so what lies
//! over a patch of the one body has its place over the same patch of any
//! other: each garment point moves, turns and grows with the skin round it.
//! Everything here runs on the dressing worker.
use super::{Garment, GarmentFile, Path, PathBuf, Tint, Wear};
use crate::character::PEOPLES;
use crate::portrait::Portrait;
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
    /// Closes over the ears, whatever their length (a cap lets them out).
    #[serde(default)]
    over_ears: bool,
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
    /// The gilding of higher tiers (`Wear::ornate`).
    #[serde(default)]
    ornament: f32,
}

/// How the mesh of a long garment that hangs from the belt is named.
const SKIRT: &str = " skirt";

/// Where and how a tailored garment takes its dyes.
#[derive(Clone)]
pub(super) struct Dyes {
    mask: Arc<image::RgbImage>,
    mean: Mean,
    strength: f32,
    pub(super) swing: bool,
    pub(super) strap: bool,
    pub(super) over_ears: bool,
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
    /// The head's points on the ears, and where they and their normals are on
    /// the reference body.
    ears: Vec<(u32, Vec3, Vec3)>,
}

impl Carrier {
    /// `metahuman`: the folder that holds `tailored/`.
    pub(super) fn new(metahuman: &Path, body: &AnimatedModel) -> EngineResult<Self> {
        let [skin, head] = reference_files(metahuman);
        let (mut pairs, mut ears) = (vec![], vec![]);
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
            let out = outward(&from, mesh);
            let ear = |i: usize| material == "head" && on_ear(from[i]);
            // Headwear lies on the skull. Carried by an elf's ears it had wings.
            add_pairs(&mut pairs, &from, &out, mesh, |i| !ear(i));
            ears.extend(
                (0..from.len())
                    .filter(|&i| ear(i))
                    .map(|i| (i as u32, from[i], out[i])),
            );
        }
        let mut cells: HashMap<IVec3, Vec<u32>> = HashMap::new();
        for (i, p) in pairs.iter().enumerate() {
            cells.entry(cell(p.from)).or_default().push(i as u32);
        }
        Ok(Self { pairs, cells, ears })
    }

    /// Lays long ears under what closes over them: `head` gets ears of the
    /// reference body's shape, which every such garment was made round.
    pub(super) fn tuck_ears(&self, head: &mut SkinMesh) {
        let mut found = Vec::new();
        for &(i, p, n) in &self.ears {
            let c = self.carry(p, n, &mut found);
            head.positions[i as usize] = c.at;
            head.normals[i as usize] = c.normal;
        }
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
        let hangs = |m: &SkinMesh| m.material.ends_with(SKIRT);
        let skirt = (near && model.meshes.iter().any(hangs)).then(|| {
            let mut skirt = model.clone();
            skirt.meshes.retain(hangs);
            model.meshes.retain(|m| !hangs(m));
            skirt
        });
        let body_vertices = body
            .meshes
            .iter()
            .find(|m| m.material.starts_with(super::BODY_MATERIAL))
            .map_or(0, |m| m.positions.len());
        Ok(Garment {
            model,
            skirt,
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
                over_ears: side.over_ears,
            }),
        })
    }
}

/// The people whose base this garments folder belongs to.
fn people(dir: &Path) -> Option<&'static str> {
    let (people, body) = dir.parent()?.file_name()?.to_str()?.rsplit_once('-')?;
    let known = PEOPLES.iter().copied().find(|&p| p == people);
    known.filter(|_| matches!(body, "f" | "m"))
}

/// The dyes of a tailored garment: what the wearer chose, and for the undyed
/// tunic under everything the colours of the wearer's people.
pub(super) fn house(w: &Wear, dir: &Path) -> EngineResult<(Option<Srgb>, Option<Srgb>)> {
    if w.id != "tailored/tunic" || w.colour.is_some() {
        return Ok((w.colour, w.trim));
    }
    let Some(people) = people(dir) else {
        return Ok((None, None));
    };
    let p = Portrait::for_people(people)?;
    Ok((Some(p.tunic), Some(p.trim)))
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

/// Whether a point of the reference head lies on an ear, off the skull.
fn on_ear(p: Vec3) -> bool {
    p.x.abs() > 0.077 && (1.64..1.72).contains(&p.y) && (-0.036..0.008).contains(&p.z)
}

/// The way out of the reference skin at each of its points (none where no
/// face uses it), by the faces of `mesh`.
fn outward(from: &[Vec3], mesh: &SkinMesh) -> Vec<Vec3> {
    let mut out = vec![Vec3::ZERO; from.len()];
    for t in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| from[i as usize]);
        let n = (b - a).cross(c - a);
        for &i in t {
            out[i as usize] += n;
        }
    }
    out.iter().map(|n| n.normalize_or_zero()).collect()
}

fn add_pairs(
    pairs: &mut Vec<Pair>,
    from: &[Vec3],
    out: &[Vec3],
    mesh: &SkinMesh,
    counts: impl Fn(usize) -> bool,
) {
    let normals = mesh.sound_normals();
    for i in (0..from.len()).step_by(EVERY) {
        // A point no face uses has no way out of the skin.
        if out[i] == Vec3::ZERO || !counts(i) {
            continue;
        }
        pairs.push(Pair {
            from: from[i],
            out_from: out[i],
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
    let twin = |list: &[Vec3]| {
        list.iter()
            .copied()
            .chain(list.iter().map(flip))
            .collect::<Vec<_>>()
    };
    mesh.positions = twin(&mesh.positions).into();
    mesh.normals = twin(&mesh.normals).into();
    let faces: Vec<u32> = mesh
        .indices
        .chunks_exact(3)
        .flat_map(|t| [t[0] + n, t[2] + n, t[1] + n])
        .collect();
    mesh.indices = mesh
        .indices
        .iter()
        .copied()
        .chain(faces)
        .collect::<Vec<_>>()
        .into();
    mesh.uvs = mesh.uvs.repeat(2).into();
    mesh.colors = mesh.colors.repeat(2).into();
}

impl Dyes {
    /// Colours what of `mesh` takes a dye: its own light and dark in the new
    /// colour. Buckles, lining and lacing stay as they are. An `ornate` piece
    /// shows its borders and emblems in the trim's colour.
    pub(super) fn apply(
        &self,
        mesh: &mut SkinMesh,
        dye: Option<Srgb>,
        trim: Option<Srgb>,
        ornate: bool,
    ) {
        let Some(map) = mesh.albedo.as_mut() else {
            return;
        };
        if dye.is_none() && trim.is_none() {
            return;
        }
        let linear: [f32; 256] = std::array::from_fn(|i| srgb::to_linear(i as f32 / 255.0));
        let wanted = [
            (dye, self.mean.dye, self.strength),
            (trim.or(dye), self.mean.trim, self.strength),
            (trim.filter(|_| ornate), self.mean.ornament, 1.0),
        ]
        .map(|(c, mean, strength)| {
            c.filter(|_| mean > 0.0)
                .map(|c| (Vec3::from(c.linear()) / mean, strength))
        });
        let mut texels = map.rgba.texels().into_owned();
        let (mw, mh) = self.mask.dimensions();
        for (i, p) in texels.chunks_exact_mut(4).enumerate() {
            let (x, y) = (i as u32 % map.width, i as u32 / map.width);
            let m = self.mask.get_pixel(x * mw / map.width, y * mh / map.height);
            let own = Vec3::new(
                linear[p[0] as usize],
                linear[p[1] as usize],
                linear[p[2] as usize],
            );
            let light = super::luminance(own);
            let mut c = own;
            for (k, colour) in wanted.iter().enumerate() {
                if let Some((colour, strength)) = colour {
                    // From `c`, not `own`: the ornament lies over the dyes.
                    let share = m.0[k] as f32 / 255.0 * strength;
                    c = c.lerp(*colour * light, share);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn dyes(mask: [u8; 3], strength: f32) -> Dyes {
        Dyes {
            mask: Arc::new(image::RgbImage::from_pixel(1, 1, image::Rgb(mask))),
            mean: Mean {
                dye: 0.2,
                trim: 0.2,
                ornament: 0.2,
            },
            strength,
            swing: false,
            strap: false,
            over_ears: false,
        }
    }

    fn cloth(texel: u8) -> SkinMesh {
        SkinMesh {
            material: "tunic".into(),
            positions: vec![
                Vec3::new(0.1, 1.0, 0.2),
                Vec3::new(0.2, 1.0, 0.2),
                Vec3::new(0.1, 1.2, 0.2),
            ]
            .into(),
            normals: vec![Vec3::Z; 3].into(),
            indices: vec![0, 1, 2].into(),
            colors: vec![].into(),
            uvs: vec![].into(),
            joints: vec![].into(),
            weights: vec![].into(),
            double_sided: false,
            albedo: Some(AlbedoMap {
                width: 1,
                height: 1,
                rgba: vec![texel, texel, texel, 255].into(),
            }),
            maps: Default::default(),
            morphs: vec![],
            push: vec![].into(),
        }
    }

    fn texel(mesh: &SkinMesh) -> [u8; 4] {
        let texels = mesh.albedo.as_ref().unwrap().rgba.texels();
        [texels[0], texels[1], texels[2], texels[3]]
    }

    #[test]
    fn a_dye_colours_only_what_the_mask_gives_it() {
        let red = Some(Srgb([200, 30, 30]));
        let blue = Some(Srgb([30, 30, 200]));
        let grey = (srgb::from_linear(0.2) * 255.0).round() as u8;
        let made = |mask, dye, trim, ornate| {
            let mut m = cloth(grey);
            dyes(mask, 1.0).apply(&mut m, dye, trim, ornate);
            texel(&m)
        };
        let worn = |mask, dye, trim| made(mask, dye, trim, false);
        // As bright as the mean of what takes the dye: the dye itself.
        let main = worn([255, 0, 0], red, blue);
        assert!(
            main[0].abs_diff(200) < 4 && main[2].abs_diff(30) < 4,
            "{main:?}"
        );
        let edge = worn([0, 255, 0], red, blue);
        assert!(
            edge[2].abs_diff(200) < 4 && edge[0].abs_diff(30) < 4,
            "{edge:?}"
        );
        assert_eq!(worn([0, 0, 0], red, blue), [grey, grey, grey, 255]);
        assert_eq!(worn([255, 0, 0], None, None), [grey, grey, grey, 255]);
        // One colour alone dyes the trim as well.
        assert_eq!(worn([0, 255, 0], red, None), main);
        // The ornament lies over the dye, and only on what is ornate.
        assert_eq!(made([255, 0, 255], red, blue, true), edge);
        assert_eq!(made([255, 0, 255], red, blue, false), main);
    }

    #[test]
    fn the_right_hand_twin_faces_out_too() {
        let mut m = cloth(100);
        mirror(&mut m);
        assert_eq!((m.positions.len(), m.indices.len()), (6, 6));
        for t in m.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.positions[i as usize]);
            assert!((b - a).cross(c - a).z > 0.0);
        }
    }

    #[test]
    fn only_the_bare_tunic_wears_the_colours_of_its_people() {
        let dir = Path::new("peoples/orc-f/garments");
        let tunic = Wear::plain("tailored/tunic".into(), None);
        assert!(matches!(house(&tunic, dir), Ok((Some(_), Some(_)))));
        assert_eq!(
            house(&tunic, Path::new("metahuman/garments")).unwrap(),
            (None, None)
        );
        let hose = Wear::plain("tailored/hose".into(), None);
        assert_eq!(house(&hose, dir).unwrap(), (None, None));
        let dyed = Wear::plain("tailored/tunic".into(), Some(Srgb([1, 2, 3])));
        assert_eq!(house(&dyed, dir).unwrap(), (Some(Srgb([1, 2, 3])), None));
    }

    /// Also says so when `body.bin` no longer names the bases' skin points in
    /// their order (a new export of the bases).
    #[test]
    #[ignore = "slow: loads two bases and carries a garment to them"]
    fn a_garment_carried_to_its_own_body_stays_where_it_was() {
        let bases = crate::character::Base::all(solvane_base::repo::game()).unwrap();
        let metahuman = crate::bodies::metahumans(solvane_base::repo::game());
        let file = crate::character::load_model(
            files(&metahuman, "tailored/hauberk")[0].clone(),
            &metahuman,
        )
        .unwrap();
        let made = &file.meshes[0].positions;
        let on = |base: &str| {
            let body = bases[base].model().unwrap();
            let carrier = Carrier::new(&metahuman, &body).unwrap();
            let worn = carrier
                .garment(&metahuman, "tailored/hauberk", &body, false)
                .unwrap();
            worn.model.meshes[0].positions.clone()
        };
        let own = on("human-m");
        let off = made
            .iter()
            .zip(own.iter())
            .map(|(a, b)| a.distance(*b))
            .fold(0.0, f32::max);
        assert!(off < 0.002, "{off} m off on the body it was made on");
        let high = |p: &[Vec3]| p.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!(high(&on("goblin-m")) < 0.8 * high(&own));
    }
}
