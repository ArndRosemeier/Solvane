//! Runtime maps for the 3D world. Keep the original art in the repository.
//! Use 512 by default. A world asset can opt into a larger size here when
//! its close view needs it, with the asset and visible detail documented.
//! All layers in one painted-ground array must have the same size.
//! UI, illustrations, shadow maps and render targets have separate needs.

use engine::prelude::*;
use std::path::Path;

const DEFAULT_SIDE: u32 = 512;

pub(crate) fn layer(dir: impl AsRef<Path>, tile_m: f32) -> EngineResult<TextureLayer> {
    let mut layer = TextureLayer::load(dir, tile_m)?;
    layer.limit_texture_size(DEFAULT_SIDE);
    Ok(layer)
}

pub(crate) fn mesh(path: impl AsRef<Path>, root: &Path) -> EngineResult<Mesh> {
    let mut mesh = Model::load_with(path, root, &EngineLimits::default())?;
    mesh.limit_texture_size(DEFAULT_SIDE);
    Ok(mesh)
}

pub(crate) fn scene(path: &Path, root: &Path) -> EngineResult<ModelScene> {
    let mut scene = Model::load_scene_with(path, root, &EngineLimits::default())?;
    for part in &mut scene.parts {
        part.limit_texture_size(DEFAULT_SIDE);
    }
    Ok(scene)
}

#[test]
#[ignore = "slow: loads and filters the Concord column and tiled stone"]
fn concord_materials_keep_their_channels_and_tile_scale() {
    let game = Path::new(env!("CARGO_MANIFEST_DIR"));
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
