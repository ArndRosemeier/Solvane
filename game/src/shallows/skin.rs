//! The living surfaces of the reef: photographed polyps, leathery blades and
//! overgrown rock, laid over the shapes and tinted by their own colours. The
//! maps are read once and shared by every colony.
use crate::land::textures_dir;
use engine::prelude::*;
use std::sync::OnceLock;

type Layer = OnceLock<Result<TextureLayer, String>>;

fn layer(cell: &'static Layer, set: &str, tile_m: f32) -> EngineResult<&'static TextureLayer> {
    cell.get_or_init(|| {
        crate::material_assets::layer(textures_dir().join(set), tile_m).map_err(|e| e.to_string())
    })
    .as_ref()
    .map_err(|e| EngineError::InvalidValue(format!("reef texture {set}: {e}")))
}

/// Corals and sponges: round forms under a skin of polyps. The finest tips
/// give a little in the surge.
pub(crate) fn coral(mut mesh: Mesh) -> EngineResult<Mesh> {
    static POLYPS: Layer = OnceLock::new();
    mesh.smooth_normals(50.);
    layer(&POLYPS, "coral_polyps", 0.55)?.apply_triplanar(&mut mesh)?;
    Ok(mesh)
}

/// Kelp and sea grass, `height` metres tall: the blades swing `reach` metres
/// at the tip and stand still at the holdfast.
pub(crate) fn blades(mut mesh: Mesh, height: f32, reach: f32) -> EngineResult<Mesh> {
    static BLADE: Layer = OnceLock::new();
    mesh.smooth_normals(75.);
    layer(&BLADE, "kelp_blade", 0.34)?.apply_triplanar(&mut mesh)?;
    mesh.sway_in_current(|p| reach * (p.y / height).clamp(0., 1.).powf(1.4));
    Ok(mesh)
}

/// The sea's rock, grown over with pink crusts, turf and barnacles.
pub(crate) fn rock(mesh: &mut Mesh) -> EngineResult<()> {
    static ROCK: Layer = OnceLock::new();
    layer(&ROCK, "reef_rock", 2.8)?.apply_triplanar(mesh)
}
