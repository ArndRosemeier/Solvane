//! Calibration scene: stone from up close.
//!
//! Engine's `materials_up_close` scene (a rubble wall beside a flagstone
//! court, low morning sun, a wide view and then one from half a metre),
//! dressed with Solvane's generated texture sets from
//! `calibration/assets/textures/`. `CLOSEUP_TEXTURES=texgen` uses Engine's
//! own generated layers instead, for the side-by-side;
//! `ENGINE_CLOSEUP_VIEW=wide|near|block` holds one view (`block`: the two
//! dressed blocks from a step away). Edges are worn and corners grimy
//! (Engine's weathering); `CLOSEUP_WEAR=off` shows the clean stone.
use engine::prelude::*;
use std::path::PathBuf;

const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets");
/// Seconds the wide view is held before the near one (when not fixed).
const WIDE_SECONDS: f32 = 1.2;
/// Metres one tile of a generated set covers.
const TILE_METRES: f32 = 3.0;

/// A texture set made by `tools/texture_maps.py`: albedo, normal with height
/// in alpha, occlusion-roughness, the layout Engine's texgen layers use.
fn texture_set(name: &str) -> EngineResult<TextureLayer> {
    TextureLayer::load(
        PathBuf::from(ASSETS).join("textures").join(name),
        TILE_METRES,
    )
}

fn dressed(mut mesh: Mesh, layer: &TextureLayer, roughness: f32) -> EngineResult<Mesh> {
    layer.apply_triplanar(&mut mesh)?;
    mesh.set_surface_material(SurfaceMaterial {
        roughness,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(mesh)
}

fn main() -> EngineResult<()> {
    let view = std::env::var("ENGINE_CLOSEUP_VIEW").unwrap_or_default();
    let photo = std::env::var("CLOSEUP_TEXTURES").as_deref() != Ok("texgen");
    let (wall, floor) = if photo {
        (texture_set("rubble")?, texture_set("flagstone")?)
    } else {
        (
            (*texture_layer(MedievalLayer::Rubble)).clone(),
            (*texture_layer(MedievalLayer::Flagstone)).clone(),
        )
    };
    let block = if photo {
        texture_set("ashlar")?
    } else {
        (*texture_layer(NaturalLayer::Limestone)).clone()
    };
    let wear = std::env::var("CLOSEUP_WEAR").as_deref() != Ok("off");
    let settings = Settings::default().vsync(false);
    Engine::run_with_settings("closeup", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(9.0)));
            if wear {
                world.set_weathering(Weathering::new(0.7, 0.8)?.edge_width(0.06)?);
            }
            let court = Shape::box_at((0.0, -0.1, 20.0), (60.0, 0.2, 60.0), rgb(255, 255, 255))?;
            world.spawn(dressed(court, &floor, 0.6)?);
            let w = Shape::box_at((-2.0, 2.0, 15.0), (0.8, 4.0, 40.0), rgb(255, 255, 255))?;
            world.spawn(dressed(w, &wall, 0.8)?);
            let b = Shape::box_at((1.5, 0.45, 4.0), (1.2, 0.9, 1.0), rgb(255, 255, 255))?;
            world.spawn(dressed(b, &block, 0.7)?);
            let top = Shape::box_at((1.4, 1.1, 4.1), (0.7, 0.4, 0.6), rgb(255, 255, 255))?;
            world.spawn(dressed(top, &block, 0.7)?);
        }
        let near = match view.as_str() {
            "near" => true,
            "wide" | "block" => false,
            _ => frame.time > WIDE_SECONDS,
        };
        if view == "block" {
            world.look_first_person(Vec3::new(0.2, 1.8, 2.2), 35.0, -32.0);
        } else if near {
            world.look_first_person(Vec3::new(-0.9, 1.5, 3.0), -60.0, -12.0);
        } else {
            world.look_first_person(Vec3::new(0.2, 1.7, 0.0), -12.0, -9.0);
        }
        world.report("view", if near { "near" } else { "wide" });
        world.report("textures", if photo { "generated" } else { "texgen" });
        Ok(())
    })
}
