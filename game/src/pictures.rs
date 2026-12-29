//! The pictures of the Grand Athenaeum: oil that wakes as one comes near and
//! that one walks into. One canvas for all of them: a picture and, beside it,
//! how near each spot of it is (`<id>.depth.jpg`, made by
//! `tools/athenaeum/depth.py`) are everything a picture brings along. The way
//! in and out again is `portals/step_in.rs`, who may go `host_dungeonometer.rs`.

use engine::brush::BRUSH_WGSL;
use engine::prelude::*;

/// Every canvas (metres; `CANVAS` in `canvas.wgsl`).
pub const CANVAS_M: [f32; 2] = [6.76, 4.44];

fn shader(own: &str) -> String {
    // TEMP-TRIAL
    if let Some(dir) = engine::env::path("PICTURE_WGSL") {
        let file = if own.contains("fn material") { "oil.wgsl" } else { "step_in.wgsl" };
        let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
        return [read("brush.wgsl"), read("canvas.wgsl"), read(file)].join("\n");
    }
    [BRUSH_WGSL, include_str!("pictures/canvas.wgsl"), own].join("\n")
}

/// The canvas in the hall. `params[0]`: see [`woken_by`].
pub fn oil() -> CustomMaterial {
    CustomMaterial::new("oil", shader(include_str!("pictures/oil.wgsl")))
}

/// Who wakes the pictures: the chest of the player, if they may go in.
pub fn woken_by(chest: Option<Vec3>) -> [f32; 4] {
    chest.map_or([0.; 4], |c| c.extend(1.).to_array())
}

/// The way in, painted over the screen.
pub fn step_in_shader() -> EngineResult<UiShader> {
    UiShader::pictured(&shader(include_str!("pictures/step_in.wgsl")))
}

/// A picture as both shaders read it: the paint above, the nearness below.
pub struct Canvas {
    pub size: [u32; 2],
    pub texels: Vec<u8>,
    /// Its colours all together, linear, as bright as the brightest is 1.
    pub tone: [f32; 3],
}

impl Canvas {
    /// `id`: a painting's, or `cellars/` and a dungeon's.
    pub fn load(id: &str) -> EngineResult<Self> {
        let read = |what: &str| {
            let path = crate::game_root().join(format!("assets/props/athenaeum/{id}{what}.jpg"));
            let image = image::open(&path);
            image.map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))
        };
        let (paint, near) = (read("")?.into_rgba8(), read(".depth")?.into_rgba8());
        if paint.dimensions() != near.dimensions() {
            return Err(EngineError::InvalidValue(format!("the depth of picture {id} has another size")));
        }
        let mut sum = [0f32; 3];
        for p in paint.pixels() {
            for (s, c) in sum.iter_mut().zip(p.0) {
                *s += engine::srgb::to_linear(c as f32 / 255.);
            }
        }
        let most = sum.iter().fold(1e-6f32, |a, b| a.max(*b));
        let size = [paint.width(), paint.height() * 2];
        let mut texels = paint.into_raw();
        texels.extend(near.into_raw());
        Ok(Self { size, texels, tone: sum.map(|s| s / most) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_canvas_and_the_way_into_it_are_valid_shaders() {
        oil().check().unwrap();
        step_in_shader().unwrap();
    }

    #[test]
    fn every_picture_has_its_depth() {
        let data = solvane_base::repo::data();
        let below = solvane_areas::cellars::Gallery::load(data, "veridia").unwrap();
        let above = solvane_areas::cellars::Painting::load_all(solvane_base::repo::data(), "veridia").unwrap();
        let ids = below.pictures.iter().map(|p| format!("cellars/{}", p.dungeon));
        for id in ids.chain(above.iter().map(|p| p.id.clone())) {
            for what in ["", ".depth"] {
                let path = crate::game_root().join(format!("assets/props/athenaeum/{id}{what}.jpg"));
                assert!(path.is_file(), "{} is missing: tools/athenaeum/depth.py", path.display());
            }
        }
    }
}
