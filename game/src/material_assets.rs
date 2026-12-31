//! Runtime maps for the 3D world. Keep the original art in the repository.
//! Use 512 by default. A world asset can opt into a larger size here when
//! its close view needs it, with the asset and visible detail documented.
//! All layers in one painted-ground array must have the same size.
//! UI, illustrations, shadow maps and render targets have separate needs.

use engine::prelude::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const DEFAULT_SIDE: u32 = 512;
/// Models that keep larger maps. The Great Tun of Brambleford Vale is a cask of
/// 4.6 m that one stands in: at 512 its staves blur into one another two steps
/// away. 9 MB more, only while somebody is near it.
const LARGER: &[(&str, u32)] = &[("prop_great_tun.glb", 1024)];

fn side(path: &Path) -> u32 {
    LARGER.iter().find(|(file, _)| path.ends_with(file)).map_or(DEFAULT_SIDE, |(_, side)| *side)
}

/// The texture set in `dir`. Its pictures are read once in a run: dozens of
/// things are cut from the same stone, and reading one takes far longer than
/// cutting. What stays is packed, and most of it lies on the disk
/// ([`engine::mesh::MapBytes::pack`]).
pub(crate) fn layer(dir: impl AsRef<Path>, tile_m: f32) -> EngineResult<TextureLayer> {
    type Set = Arc<Mutex<Option<TextureLayer>>>;
    static SETS: Mutex<BTreeMap<PathBuf, Set>> = Mutex::new(BTreeMap::new());
    let dir = dir.as_ref();
    let set = SETS.lock().unwrap_or_else(|e| e.into_inner()).entry(dir.to_path_buf()).or_default().clone();
    // (Who asks for one that is being read waits for it.)
    let mut set = set.lock().unwrap_or_else(|e| e.into_inner());
    let layer = match &*set {
        Some(layer) => layer.clone(),
        None => {
            let mut layer = TextureLayer::load(dir, tile_m)?;
            layer.limit_texture_size(DEFAULT_SIDE);
            set.insert(layer).clone()
        }
    };
    Ok(TextureLayer { tile_metres: tile_m, ..layer })
}

pub(crate) fn mesh(path: impl AsRef<Path>, root: &Path) -> EngineResult<Mesh> {
    let mut mesh = Model::load_with(path, root, &EngineLimits::default())?;
    mesh.limit_texture_size(DEFAULT_SIDE);
    Ok(mesh)
}

pub(crate) fn scene(path: &Path, root: &Path) -> EngineResult<ModelScene> {
    let mut scene = Model::load_scene_with(path, root, &EngineLimits::default())?;
    for part in &mut scene.parts {
        part.limit_texture_size(side(path));
    }
    Ok(scene)
}

/// Dozens of things are cut from one stone while the player waits.
#[test]
#[ignore = "slow: reads a stone's pictures"]
fn a_texture_set_is_read_once_and_keeps_each_ones_scale() {
    let dir = solvane_base::repo::game().join("../calibration/assets/textures/concord_face");
    let [a, b] = [1.4, 0.7].map(|tile_m| layer(&dir, tile_m).unwrap());
    assert_eq!([a.tile_metres, b.tile_metres], [1.4, 0.7]);
    assert!(a.albedo.shares_with(&b.albedo) && a.normal.shares_with(&b.normal) && a.orm.shares_with(&b.orm));
    assert!(layer(dir.join("no such set"), 1.).is_err());
}

#[test]
#[ignore = "slow: loads and filters the Concord column and tiled stone"]
fn concord_materials_keep_their_channels_and_tile_scale() {
    let game = solvane_base::repo::game();
    let props = game.join("assets/props");
    let path = props.join("pockets/prop_concord_column_drum.glb");
    let side = DEFAULT_SIDE;
    let bytes = (side * side * 4) as usize;
    // The single-mesh path imports the first base colour. Scene props
    // retain the other channels and a separate mesh per material.
    let column = mesh(&path, &props).unwrap();
    let base = column.albedo().unwrap();
    assert_eq!((base.width, base.height), (side, side));
    let full = scene(&path, &props).unwrap();
    assert!(!full.parts.is_empty());
    for part in &full.parts {
        let maps = part.material_maps().unwrap();
        for map in [
            part.albedo().unwrap(),
            maps.normal.as_ref().unwrap(),
            maps.orm.as_ref().unwrap(),
        ] {
            assert_eq!((map.width, map.height), (side, side));
            assert_eq!(map.rgba.len(), bytes);
        }
    }
    let wall = layer(
        game.join("../calibration/assets/textures/concord_face"),
        1.4,
    )
    .unwrap();
    assert_eq!(wall.tile_metres, 1.4);
    assert_eq!(wall.size, side);
    for pixels in [&wall.albedo, &wall.normal, &wall.orm] {
        assert_eq!(pixels.len(), bytes);
    }
}
