//! Long hair lies on a cape. Hair is made for a bare body: it hangs down the
//! neck and the back just where a cape lies, so its locks came out through the
//! cloth here and there like dark holes. Hair that reaches down over the cape
//! is laid on its outside, in the order its layers have, and goes with it.
//! Only down the back: in front the locks hang into the collar and stay there.
use engine::anim::SkinMesh;
use engine::ease::smoothstep;
use engine::glam::{IVec3, Vec3};
use std::collections::BTreeMap;

/// The width (metres) of the cape on the body it was made on: the lengths
/// below are for that size, and grow and shrink with the wearer.
const MADE_WIDTH: f32 = 0.707;
/// Hair reaching this far below the cape's collar is long.
const LONG: f32 = 0.08;
/// How deep under the cape hair is still brought out, and what of its height
/// over the cape is left as it is.
const DEEP: f32 = 0.09;
const CLEAR: f32 = 0.03;
/// The lowest hair lies this high over the cape.
const LIES: f32 = 0.006;

fn is_hair(material: &str) -> bool {
    let kind = material.split(':').next().unwrap_or_default();
    matches!(kind, "hair" | "hair_core" | "scalp")
}

/// Lays long hair on the cape, if both are worn.
pub(crate) fn lay(meshes: &mut [SkinMesh]) {
    let worn = |m: &&SkinMesh| m.material == "mantle" && !m.indices.is_empty();
    let Some(cape) = meshes.iter().find(worn).cloned() else {
        return;
    };
    let reach = |axis: fn(&Vec3) -> f32| {
        let all = || cape.positions.iter().map(axis);
        (
            all().fold(f32::MAX, f32::min),
            all().fold(f32::MIN, f32::max),
        )
    };
    let (left, right) = reach(|p| p.x);
    let collar = reach(|p| p.y).1;
    let size = (right - left) / MADE_WIDTH;
    let hair = || (0..meshes.len()).filter(|&i| is_hair(&meshes[i].material));
    let lowest = hair()
        .flat_map(|i| meshes[i].positions.iter().map(|p| p.y))
        .fold(f32::MAX, f32::min);
    if lowest > collar - LONG * size {
        return;
    }
    let cloth = Cloth::new(&cape, DEEP * size);
    let hair: Vec<usize> = hair().collect();
    for i in hair {
        let m = &mut meshes[i];
        for v in 0..m.positions.len() {
            let p = m.positions[v];
            let Some((q, n, by)) = cloth.near(p) else {
                continue;
            };
            let high = (p - q).dot(n);
            let aside = (p - q - n * high).length();
            // Fades out beside the cape and far under it.
            let on = (1.0 - smoothstep(0.03 * size, DEEP * size, aside))
                * (1.0 - smoothstep(0.75 * DEEP * size, DEEP * size, -high))
                * smoothstep(0.0, 0.35, -n.z);
            let (deep, clear, lies) = (-DEEP * size, CLEAR * size, LIES * size);
            if on <= 0.0 {
                continue;
            }
            if high < clear {
                let t = ((high - deep) / (clear - deep)).max(0.0);
                m.positions[v] = p + n * ((lies + (clear - lies) * t - high) * on);
            }
            // Below the collar it goes with the cape, not with the neck.
            let with = on * smoothstep(0.0, LONG * size, collar - p.y);
            let cape_goes = (cape.joints[by], cape.weights[by]);
            (m.joints[v], m.weights[v]) = between((m.joints[v], m.weights[v]), cape_goes, with);
        }
    }
}

type Skin = ([u16; 4], [f32; 4]);

/// The four strongest joints of `a` and `b`, mixed.
fn between(a: Skin, b: Skin, t: f32) -> Skin {
    let mut all: BTreeMap<u16, f32> = BTreeMap::new();
    for (skin, share) in [(a, 1.0 - t), (b, t)] {
        for k in 0..4 {
            *all.entry(skin.0[k]).or_default() += skin.1[k] * share;
        }
    }
    let mut all: Vec<(u16, f32)> = all.into_iter().collect();
    all.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.cmp(&y.0)));
    all.resize(4, (all[0].0, 0.0));
    let sum: f32 = all.iter().map(|x| x.1).sum::<f32>().max(1e-6);
    (
        [0, 1, 2, 3].map(|k| all[k].0),
        [0, 1, 2, 3].map(|k| all[k].1 / sum),
    )
}

/// The cape's points in cells, to find what lies nearest.
struct Cloth<'a> {
    cape: &'a SkinMesh,
    cell: f32,
    cells: BTreeMap<[i32; 3], Vec<u32>>,
}

impl<'a> Cloth<'a> {
    fn new(cape: &'a SkinMesh, cell: f32) -> Self {
        let mut cells: BTreeMap<[i32; 3], Vec<u32>> = BTreeMap::new();
        for (i, p) in cape.positions.iter().enumerate() {
            let at = (*p / cell).floor().as_ivec3().to_array();
            cells.entry(at).or_default().push(i as u32);
        }
        Cloth { cape, cell, cells }
    }

    /// Place and outward direction of the cape near `p`, smoothed over the
    /// points about as near as the nearest, and that nearest point.
    fn near(&self, p: Vec3) -> Option<(Vec3, Vec3, usize)> {
        let at = (p / self.cell).floor().as_ivec3();
        let mut found: Vec<(f32, usize)> = vec![];
        for i in 0..27 {
            let c = at + IVec3::new(i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1);
            for &k in self.cells.get(&c.to_array()).map_or(&[][..], Vec::as_slice) {
                found.push((self.cape.positions[k as usize].distance(p), k as usize));
            }
        }
        let &(least, by) = found.iter().min_by(|a, b| a.0.total_cmp(&b.0))?;
        let wide = least + 0.12 * self.cell;
        let (mut q, mut n, mut sum) = (Vec3::ZERO, Vec3::ZERO, 0.0);
        for (d, k) in found {
            let w = (wide - d).max(0.0);
            q += self.cape.positions[k] * w;
            n += self.cape.normals[k] * w;
            sum += w;
        }
        Some((q / sum, n.try_normalize()?, by))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A back as wide as a cape is: a sheet facing -Z at `z`, from `y0` up to `y1`.
    fn sheet(material: &str, z: f32, y0: f32, y1: f32, joint: u16) -> SkinMesh {
        let across = 24;
        let mut positions = vec![];
        for y in 0..=20 {
            for x in 0..=across {
                positions.push(Vec3::new(
                    MADE_WIDTH * (x as f32 / across as f32 - 0.5),
                    y0 + (y1 - y0) * y as f32 / 20.0,
                    z,
                ));
            }
        }
        let n = positions.len();
        SkinMesh {
            material: material.into(),
            positions: positions.into(),
            normals: vec![Vec3::NEG_Z; n].into(),
            indices: vec![0, 1, 2].into(),
            colors: vec![].into(),
            uvs: vec![].into(),
            joints: vec![[joint, 0, 0, 0]; n].into(),
            weights: vec![[1.0, 0.0, 0.0, 0.0]; n].into(),
            double_sided: true,
            albedo: None,
            maps: Default::default(),
            morphs: vec![],
            push: vec![].into(),
        }
    }

    #[test]
    fn long_hair_lies_on_the_cape_and_short_hair_stays_in_the_collar() {
        let cape = || sheet("mantle", -0.1, 1.3, 1.6, 7);
        let under = |y0| sheet("hair", -0.08, y0, 1.75, 3);
        let mut worn = vec![under(1.2), sheet("hair_core", -0.09, 1.2, 1.75, 3), cape()];
        lay(&mut worn);
        for (p, q) in worn[0].positions.iter().zip(worn[1].positions.iter()) {
            if (1.32..1.58).contains(&p.y) {
                assert!(p.z < -0.1 && q.z < p.z, "{p} {q}: outside, in their order");
            }
            if p.y > 1.72 {
                assert_eq!(p.z, -0.08, "on the head nothing moves");
            }
        }
        let low =
            (0..worn[0].positions.len()).filter(|&v| (1.32..1.5).contains(&worn[0].positions[v].y));
        for v in low {
            assert_eq!(worn[0].joints[v][0], 7, "it goes with the cape");
        }
        let mut short = vec![under(1.55), cape()];
        lay(&mut short);
        assert_eq!(short[0].positions, under(1.55).positions);
    }
}
