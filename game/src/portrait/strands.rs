//! Hair made of strands. The hair files share one smooth atlas; these maps
//! (`tools/hair/strands.py`) have its layout and take its place while
//! dressing. The closed layers under the cards and of a beard end in single
//! strands instead of a cut edge.
use engine::anim::SkinMesh;
use engine::AlbedoMap;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

struct Strands {
    lock: AlbedoMap,
    core: AlbedoMap,
    relief: AlbedoMap,
    orm: AlbedoMap,
}

fn maps() -> &'static Strands {
    static MAPS: OnceLock<Strands> = OnceLock::new();
    MAPS.get_or_init(|| {
        let read = |png: &[u8]| {
            let picture = image::load_from_memory(png)
                .expect("a strand map")
                .into_rgba8();
            let (width, height) = picture.dimensions();
            AlbedoMap {
                width,
                height,
                rgba: picture.into_raw().into(),
            }
        };
        Strands {
            lock: read(include_bytes!("../../../assets/hair/lock.png")),
            core: read(include_bytes!("../../../assets/hair/core.png")),
            relief: read(include_bytes!("../../../assets/hair/relief.png")),
            orm: read(include_bytes!("../../../assets/hair/orm.png")),
        }
    })
}

/// Where a closed layer still covers all: its strands' own coverage (0.34 and
/// up) times this is over what Engine draws as solid.
const CLOSED: f32 = 3.0;

/// Gives a piece of hair its strands. Other meshes, and pieces with maps of
/// their own kind (leaves, a crest), stay as they are.
pub(super) fn comb(mesh: &mut SkinMesh) {
    if mesh.albedo.is_none() || mesh.maps.orm.is_none() {
        return;
    }
    match mesh.material.as_str() {
        "hair" => mesh.albedo = Some(maps().lock.clone()),
        "hair_core" => {
            mesh.albedo = Some(maps().core.clone());
            thin_edges(mesh, [0.0, 0.95, 1.9]);
        }
        "beard" | "mustache" => {
            if let Some(map) = &mut mesh.albedo {
                rank_strands(map);
            }
            // A beard is small: it keeps its outline and only frays.
            thin_edges(mesh, [0.62, 1.7, 2.6]);
            return;
        }
        _ => return,
    }
    mesh.maps.normal = Some(maps().relief.clone());
    mesh.maps.orm = Some(maps().orm.clone());
}

/// A closed map says nothing of which strand goes first where the layer
/// thins: the dark ones between the others do.
fn rank_strands(map: &mut AlbedoMap) {
    for texel in map.rgba.chunks_exact_mut(4).filter(|t| t[3] == 255) {
        let light = texel[1] as f32 / 255.0;
        texel[3] = (255.0 * (0.34 + 0.66 * engine::ease::smoothstep(0.30, 0.80, light))) as u8;
    }
}

/// `rim`: coverage by distance from the layer's edge, in rows of its mesh.
fn thin_edges(mesh: &mut SkinMesh, rim: [f32; 3]) {
    let mut first: HashMap<[i32; 3], u32> = HashMap::new();
    let weld: Vec<u32> = (mesh.positions.iter().enumerate())
        .map(|(i, p)| {
            *first
                .entry((*p * 1e5).round().as_ivec3().to_array())
                .or_insert(i as u32)
        })
        .collect();
    let mut edges: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for t in mesh.indices.chunks_exact(3) {
        let t = [t[0], t[1], t[2]].map(|i| weld[i as usize]);
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if a != b {
                *edges.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
    }
    let mut row = vec![rim.len(); weld.len()];
    for (&(a, b), _) in edges.iter().filter(|(_, faces)| **faces == 1) {
        row[a as usize] = 0;
        row[b as usize] = 0;
    }
    for reach in 1..rim.len() {
        for &(a, b) in edges.keys() {
            for (from, to) in [(a, b), (b, a)] {
                if row[from as usize] == reach - 1 && row[to as usize] > reach {
                    row[to as usize] = reach;
                }
            }
        }
    }
    if mesh.colors.len() != mesh.positions.len() {
        return;
    }
    for (c, w) in mesh.colors.iter_mut().zip(&weld) {
        c.w = rim.get(row[*w as usize]).copied().unwrap_or(CLOSED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::prelude::*;

    fn blank(material: &str, albedo: Option<AlbedoMap>) -> SkinMesh {
        SkinMesh {
            positions: vec![].into(),
            normals: vec![].into(),
            colors: vec![].into(),
            uvs: vec![].into(),
            joints: vec![].into(),
            weights: vec![].into(),
            indices: vec![].into(),
            double_sided: false,
            albedo,
            maps: Default::default(),
            morphs: vec![],
            material: material.into(),
            push: vec![].into(),
        }
    }

    #[test]
    fn a_closed_layer_frays_at_its_edge_and_covers_inside_it() {
        // A sheet of 9 x 9 points, each quad with points of its own (a seam everywhere).
        let mut mesh = blank("hair_core", None);
        for q in 0..64u32 {
            let (x, y) = ((q % 8) as f32, (q / 8) as f32);
            let n = mesh.positions.len() as u32;
            let corners = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)];
            mesh.positions
                .extend(corners.map(|(a, b)| Vec3::new(x + a, y + b, 0.0) * 0.01));
            mesh.colors.extend([engine::glam::Vec4::ONE; 4]);
            mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| n + i));
        }
        thin_edges(&mut mesh, [0.0, 0.95, 1.9]);
        for (p, c) in mesh.positions.iter().zip(mesh.colors.iter()) {
            let x = (p.x * 100.0).round().min(8.0 - (p.x * 100.0).round());
            let y = (p.y * 100.0).round().min(8.0 - (p.y * 100.0).round());
            let expected = [0.0, 0.95, 1.9, CLOSED, CLOSED][x.min(y) as usize];
            assert_eq!(c.w, expected, "at {p}");
        }
    }

    #[test]
    fn only_the_shared_hair_takes_the_strand_maps() {
        let plain = || AlbedoMap {
            width: 2,
            height: 1,
            rgba: vec![9, 9, 9, 255, 250, 250, 250, 255].into(),
        };
        let piece = |material: &str| {
            let mut mesh = blank(material, Some(plain()));
            mesh.maps.orm = Some(plain());
            comb(&mut mesh);
            mesh.albedo.unwrap()
        };
        assert_eq!(piece("hair").width, maps().lock.width);
        assert_eq!(piece("leaves").rgba[..], plain().rgba[..]);
        let beard = piece("beard");
        assert!(
            beard.rgba[3] < beard.rgba[7],
            "the dark between strands goes first"
        );
    }
}
