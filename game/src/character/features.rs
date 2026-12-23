//! Face shapes. A base has one face, and its sliders move it by a millimetre
//! or two. `features.bin` holds how [`TRAITS`] real MetaHuman faces differ from it, so
//! a mix of them is a new person: bones, nose, mouth and eyes at once.
//!
//! The mix is part of the look (`feature.00` ... in `Look::face`; a face
//! without them is the base's own) and is worked into the head once, while
//! dressing. Everything that sits on the head goes with it: hair, brows,
//! beard, tusks, horns and headgear ([`Shift`]). Nothing is left to do while playing.
//!
//! The file is made by Actors (`apps/viewer/scripts/mh-features.mjs`) and names
//! vertices by their place in `character.glb`: make both anew together.
use super::{missing, Base};
use engine::anim::SkinMesh;
use engine::glam::Quat;
use engine::prelude::*;
use solvane_base::rng::Rng;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

/// How many faces a base's `features.bin` mixes.
pub const TRAITS: usize = 20;
/// How far a random face goes from the people's middle (1: as far as the real ones).
const SPREAD: f32 = 0.95;
/// No single trait of a random face goes further.
const MOST: f32 = 1.7;
/// One trait at this weight, alone, is the real face it was taken from.
const WHOLE: f32 = 4.36;

/// Where a base's vertices begin in `character.glb`, by the mesh that holds them.
const PARTS: [(&str, usize, usize); 5] = [
    ("head", 32334, 12227),
    ("teeth", 44561, 3347),
    ("eyeL", 47908, 386),
    ("eyeR", 48294, 386),
    ("lashes", 48680, 1560),
];

pub fn key(trait_no: usize) -> String {
    format!("feature.{trait_no:02}")
}

/// Rolls a mix of the real faces into `face`.
pub(super) fn roll(face: &mut BTreeMap<String, f32>, dice: &mut Rng) {
    for i in 0..TRAITS {
        face.insert(key(i), (dice.normal() * SPREAD).clamp(-MOST, MOST));
    }
}

/// Puts one of the real faces into `face`, `None` the base's own.
pub fn choose(face: &mut BTreeMap<String, f32>, which: Option<usize>) {
    face.retain(|k, _| !k.starts_with("feature."));
    if let Some(i) = which {
        face.insert(key(i), WHOLE * 0.85);
    }
}

/// The real face `face` was put to by [`choose`], if it is one.
pub fn chosen(face: &BTreeMap<String, f32>) -> Option<usize> {
    let mut mixed = face.keys().filter(|k| k.starts_with("feature."));
    let only = mixed.next()?;
    mixed.next().is_none().then(|| only[8..].parse().ok())?
}

/// What of a face is worked into the head: a new mix needs a new dressing.
pub fn stamp(face: &BTreeMap<String, f32>) -> String {
    let mixed = face
        .range("feature.".to_string()..)
        .take_while(|(k, _)| k.starts_with("feature."));
    mixed.map(|(k, v)| format!("{}:{v:.2},", &k[8..])).collect()
}

pub(super) fn path(base: &Base) -> PathBuf {
    base.dir.join("features.bin")
}

/// The offsets of a mix, one for each vertex of [`PARTS`] in the file's order.
fn mix(data: &[u8], weights: &[f32; TRAITS]) -> Option<Vec<Vec3>> {
    let word = |i: usize| Some(u32::from_le_bytes(data.get(i..i + 4)?.try_into().ok()?) as usize);
    let first = PARTS[0].1;
    let end = PARTS[4].1 + PARTS[4].2;
    let n = word(12)?;
    let table = 16 + n * 2;
    let one = 4 + n * 6;
    if data.get(..4)? != b"FEA1" || word(4)? != TRAITS || data.len() < table + TRAITS * one {
        return None;
    }
    let mut out = vec![Vec3::ZERO; end - first];
    for (t, &weight) in weights.iter().enumerate().filter(|(_, w)| **w != 0.0) {
        let part = &data[table + t * one..][..one];
        let k = weight * f32::from_le_bytes(part[..4].try_into().ok()?);
        for (at, d) in data[16..table]
            .chunks_exact(2)
            .zip(part[4..].chunks_exact(6))
        {
            let v = u16::from_le_bytes([at[0], at[1]]) as usize;
            // The body keeps its shape: the head's own rim is at rest there.
            if v < first {
                continue;
            }
            let axis = |i: usize| i16::from_le_bytes([d[i], d[i + 1]]) as f32;
            *out.get_mut(v - first)? += Vec3::new(axis(0), axis(2), axis(4)) * k;
        }
    }
    Some(out)
}

/// How the head's surface moved, for whatever sits on it.
pub struct Shift {
    /// Head points as they were and how each moved, by [`CELL`].
    near: HashMap<[i32; 3], Vec<(Vec3, Vec3)>>,
    /// A thin choice of them, for what hangs further off.
    far: Vec<(Vec3, Vec3)>,
}

const CELL: f32 = 0.006;
/// Beyond this from the head nothing moves.
const REACH: f32 = 0.10;

fn cell(p: Vec3, size: f32) -> [i32; 3] {
    (p / size).floor().as_ivec3().to_array()
}

/// The mean of the moves, nearer points counting far more.
fn blend<'a>(p: Vec3, points: impl Iterator<Item = &'a (Vec3, Vec3)>) -> Option<(Vec3, f32)> {
    let (mut sum, mut weight, mut nearest) = (Vec3::ZERO, 0.0, f32::MAX);
    for (at, d) in points {
        let d2 = p.distance_squared(*at);
        nearest = nearest.min(d2);
        let w = 1.0 / (d2 + 1e-8).powi(2);
        sum += *d * w;
        weight += w;
    }
    (weight > 0.0).then(|| (sum / weight, nearest.sqrt()))
}

impl Shift {
    fn new(points: impl Iterator<Item = (Vec3, Vec3)>) -> Shift {
        let mut near: HashMap<[i32; 3], Vec<(Vec3, Vec3)>> = HashMap::new();
        let mut thin: BTreeMap<[i32; 3], (Vec3, Vec3)> = BTreeMap::new();
        for (p, d) in points {
            near.entry(cell(p, CELL)).or_default().push((p, d));
            thin.entry(cell(p, 0.014)).or_insert((p, d));
        }
        Shift {
            near,
            far: thin.into_values().collect(),
        }
    }

    /// How a point on or about the head moves.
    pub fn at(&self, p: Vec3) -> Vec3 {
        let [x, y, z] = cell(p, CELL);
        let around = (0..27).filter_map(|i| {
            self.near
                .get(&[x + i % 3 - 1, y + i / 3 % 3 - 1, z + i / 9 - 1])
        });
        if let Some((d, _)) = blend(p, around.flatten()) {
            return d;
        }
        blend(p, self.far.iter()).map_or(Vec3::ZERO, |(d, gap)| {
            d * (1.0 - engine::ease::smoothstep(0.02, REACH, gap))
        })
    }

    /// Takes a piece on the head along.
    pub fn carry(&self, mesh: &mut SkinMesh) {
        let (lo, hi) = self
            .far
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(a, b), (p, _)| {
                (a.min(*p), b.max(*p))
            });
        let (lo, hi) = (lo - REACH, hi + REACH);
        let inside = |p: &Vec3| p.cmpge(lo).all() && p.cmple(hi).all();
        if mesh.positions.iter().any(inside) {
            for p in mesh.positions.iter_mut().filter(|p| inside(p)) {
                *p += self.at(*p);
            }
        }
    }
}

/// The direction of the surface at each vertex, seams closed.
fn facing(positions: &[Vec3], weld: &[usize], indices: &[u32]) -> Vec<Vec3> {
    let mut sum = vec![Vec3::ZERO; positions.len()];
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
        let n = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        for v in [a, b, c] {
            sum[weld[v]] += n;
        }
    }
    weld.iter().map(|&w| sum[w].normalize_or_zero()).collect()
}

/// Moves a mesh and turns its normals (which hold finer detail than the
/// mesh) as far as the surface under them turned.
fn reshape(mesh: &mut SkinMesh, moves: &[Vec3]) {
    let mut first: HashMap<[i32; 3], usize> = HashMap::new();
    let weld: Vec<usize> = (mesh.positions.iter().enumerate())
        .map(|(i, p)| {
            *first
                .entry((*p * 1e5).round().as_ivec3().to_array())
                .or_insert(i)
        })
        .collect();
    let before = facing(&mesh.positions, &weld, &mesh.indices);
    for (p, d) in mesh.positions.iter_mut().zip(moves) {
        *p += *d;
    }
    let after = facing(&mesh.positions, &weld, &mesh.indices);
    for (n, (a, b)) in mesh.normals.iter_mut().zip(before.iter().zip(&after)) {
        if *a != Vec3::ZERO && *b != Vec3::ZERO {
            *n = (Quat::from_rotation_arc(*a, *b) * *n).normalize_or(*n);
        }
    }
}

/// An eyeball stays round: it moves and grows as a whole. The creator's eyes
/// have more points than the file knows, so the fit is taken from the file's.
fn fit_eye(mesh: &mut SkinMesh, moves: &[Vec3]) {
    let known = &mesh.positions[..moves.len()];
    let n = moves.len() as f32;
    let centre = known.iter().sum::<Vec3>() / n;
    let shift = moves.iter().sum::<Vec3>() / n;
    let (mut along, mut size) = (0.0, 0.0);
    for (p, d) in known.iter().zip(moves) {
        along += (*p - centre).dot(*d - shift);
        size += (*p - centre).length_squared();
    }
    let grow = 1.0 + along / size.max(1e-12);
    for p in mesh.positions.iter_mut() {
        *p = centre + shift + (*p - centre) * grow;
    }
}

/// A lid closes onto the lower one wherever that now is: what it lands on
/// has moved otherwise than the lid itself.
fn follow_lids(model: &mut AnimatedModel, before: &[Vec3], moves: &[Vec3]) {
    let Some(blink) = model.morph_targets.iter().position(|n| n == "blink") else {
        return;
    };
    let Some(head) = model.meshes.iter().find(|m| m.material == "head") else {
        return;
    };
    let Some(lid) = head.morphs.iter().find(|m| m.target == blink) else {
        return;
    };
    let mut rests = vec![true; before.len()];
    for (&v, d) in lid.vertices.iter().zip(&lid.positions) {
        rests[v as usize] = d.length_squared() < 1e-6;
    }
    let still = Shift::new(
        (0..before.len())
            .filter(|&i| rests[i])
            .map(|i| (before[i], moves[i])),
    );
    let lashes = PARTS[4].1 - PARTS[0].1;
    for mesh in &mut model.meshes {
        let (from, own): (Vec<Vec3>, &[Vec3]) = match mesh.material.as_str() {
            "head" => (before.to_vec(), moves),
            "lashes" => {
                let own = &moves[lashes..];
                (
                    mesh.positions
                        .iter()
                        .zip(own)
                        .map(|(p, d)| *p - *d)
                        .collect(),
                    own,
                )
            }
            _ => continue,
        };
        let Some(lid) = mesh.morphs.iter_mut().find(|m| m.target == blink) else {
            continue;
        };
        for (&v, d) in lid.vertices.iter().zip(&mut lid.positions) {
            let v = v as usize;
            // The deeper the fold, the more it goes with the ground it closes on.
            let share = (d.length() / 0.006).min(1.0);
            *d += (still.at(from[v] + *d) - own[v]) * share;
        }
    }
}

/// Works the look's face shape into the head and everything already on it.
/// The answer takes along what is put on later (`None`: the base's own face).
pub(super) fn shape(
    model: &mut AnimatedModel,
    base: &Base,
    face: &BTreeMap<String, f32>,
) -> EngineResult<Option<Shift>> {
    let weights: [f32; TRAITS] = std::array::from_fn(|i| {
        face.get(&key(i))
            .copied()
            .unwrap_or(0.0)
            .clamp(-WHOLE, WHOLE)
    });
    if weights.iter().all(|w| *w == 0.0) {
        return Ok(None);
    }
    let file = path(base);
    let data = std::fs::read(&file).map_err(|_| missing(&file, "a base's face shapes"))?;
    let unfit = || {
        EngineError::Model(format!(
            "{} does not match character.glb: make it anew with Actors' mh-features.mjs",
            file.display()
        ))
    };
    let moves = mix(&data, &weights).ok_or_else(unfit)?;
    let of = |start: usize, count: usize| &moves[start - PARTS[0].1..][..count];
    let head = model
        .meshes
        .iter()
        .find(|m| m.material == "head")
        .ok_or_else(unfit)?;
    if head.positions.len() != PARTS[0].2 {
        return Err(unfit());
    }
    let before = head.positions.to_vec();
    let shift = Shift::new(before.iter().copied().zip(moves.iter().copied()));
    for mesh in &mut model.meshes {
        let part = PARTS.iter().find(|p| p.0 == mesh.material);
        match part {
            Some((name, start, count)) if name.starts_with("eye") => {
                if mesh.positions.len() < *count {
                    return Err(unfit());
                }
                fit_eye(mesh, of(*start, *count));
            }
            Some((_, start, count)) => {
                if mesh.positions.len() != *count {
                    return Err(unfit());
                }
                reshape(mesh, of(*start, *count));
            }
            None if mesh.material == "skin_body" => {}
            None => shift.carry(mesh),
        }
    }
    follow_lids(model, &before, &moves);
    Ok(Some(shift))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file whose trait `t` moves vertex `head + t` by one millimetre up.
    fn file() -> Vec<u8> {
        let first = PARTS[0].1;
        let mut out = b"FEA1".to_vec();
        for n in [TRAITS, 0, TRAITS] {
            out.extend((n as u32).to_le_bytes());
        }
        for i in 0..TRAITS {
            out.extend(((first + i) as u16).to_le_bytes());
        }
        for t in 0..TRAITS {
            out.extend(1e-3f32.to_le_bytes());
            for i in 0..TRAITS {
                for step in [0i16, i16::from(i == t), 0] {
                    out.extend(step.to_le_bytes());
                }
            }
        }
        out
    }

    #[test]
    fn a_mix_adds_the_traits_and_refuses_a_file_of_another_shape() {
        let mut weights = [0.0; TRAITS];
        (weights[2], weights[5]) = (1.5, -2.0);
        let moves = mix(&file(), &weights).expect("a whole file");
        assert!((moves[2] - Vec3::Y * 1.5e-3).length() < 1e-7);
        assert!((moves[5] + Vec3::Y * 2e-3).length() < 1e-7);
        assert_eq!(moves[3], Vec3::ZERO);
        let whole = file();
        assert!(
            mix(&whole[..whole.len() - 1], &weights).is_none(),
            "cut short"
        );
        assert!(mix(b"FEA2", &weights).is_none());
    }

    #[test]
    fn a_chosen_face_is_known_again_and_a_rolled_one_is_a_mix() {
        let mut face = BTreeMap::from([("jaw.width".to_string(), 0.4)]);
        assert_eq!((chosen(&face), stamp(&face)), (None, String::new()));
        for i in [0, 7, TRAITS - 1] {
            choose(&mut face, Some(i));
            assert_eq!(chosen(&face), Some(i));
            assert!(!stamp(&face).is_empty());
        }
        roll(&mut face, &mut Rng::raw(3));
        assert_eq!(chosen(&face), None);
        assert_eq!(
            face.keys().filter(|k| k.starts_with("feature.")).count(),
            TRAITS
        );
        assert!(face.iter().all(|(_, w)| w.abs() <= MOST));
        choose(&mut face, None);
        assert_eq!(
            face,
            BTreeMap::from([("jaw.width".to_string(), 0.4)]),
            "the sliders stay"
        );
    }

    #[test]
    fn what_sits_on_the_head_goes_along_and_what_hangs_far_off_stays() {
        // A plate of skin that moved 5 mm up on its right half.
        let plate =
            (0..40).flat_map(|x| (0..40).map(move |z| Vec3::new(x as f32, 0.0, z as f32) * 0.004));
        let shift = Shift::new(plate.map(|p| (p, Vec3::Y * if p.x > 0.08 { 0.005 } else { 0.0 })));
        let near =
            |p: Vec3, up: f32| assert!((shift.at(p).y - up).abs() < 4e-4, "{p}: {}", shift.at(p));
        near(Vec3::new(0.12, 0.002, 0.08), 0.005);
        near(Vec3::new(0.02, 0.002, 0.08), 0.0);
        near(Vec3::new(0.12, 0.015, 0.08), 0.005);
        assert_eq!(shift.at(Vec3::new(0.12, 0.3, 0.08)), Vec3::ZERO);
    }

    #[test]
    #[ignore = "slow: reads and dresses every base"]
    fn random_faces_of_every_base_are_different_people() {
        let root = std::path::Path::new(solvane_base::repo::game());
        for base in Base::all(root).unwrap().values() {
            let raw = base.model().unwrap();
            let heads: Vec<Vec<Vec3>> = (1..=6)
                .map(|seed| {
                    let mut face = BTreeMap::new();
                    roll(&mut face, &mut Rng::raw(seed));
                    let mut model = raw.clone();
                    let shift = shape(&mut model, base, &face).unwrap().expect("a new face");
                    let head = model.meshes.iter().find(|m| m.material == "head").unwrap();
                    assert!(head.positions.iter().all(|p| p.is_finite()));
                    assert!(
                        shift.far.iter().all(|(_, d)| d.length() < 0.04),
                        "{}",
                        base.dir.display()
                    );
                    head.positions.to_vec()
                })
                .collect();
            let size = base.height_m() / 1.75;
            for (i, a) in heads.iter().enumerate() {
                for b in &heads[..i] {
                    let n = a.len() as f32;
                    // The place of the whole head does not make a face.
                    let away = a.iter().zip(b).map(|(a, b)| *a - *b).sum::<Vec3>() / n;
                    let off = a
                        .iter()
                        .zip(b)
                        .map(|(a, b)| (*a - *b - away).length_squared())
                        .sum::<f32>()
                        / n;
                    // Before the features it was 1.2 mm.
                    assert!(
                        off.sqrt() > 0.0025 * size,
                        "{}: {} mm",
                        base.dir.display(),
                        off.sqrt() * 1e3
                    );
                }
            }
        }
    }
}
