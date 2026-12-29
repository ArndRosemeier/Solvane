//! The pictures of the Grand Athenaeum: oil that wakes as one comes near and
//! that one walks into. One canvas for all of them: a picture and, beside it,
//! how near each spot of it is (`<id>.depth.jpg`, made by
//! `tools/athenaeum/depth.py`) are everything a picture brings along. The way
//! in and out again is `portals/step_in.rs`, who may go `host_dungeonometer.rs`.

mod behind;

use behind::Painted;
use engine::brush::BRUSH_WGSL;
use engine::prelude::*;

/// Every canvas (metres; `CANVAS` in `canvas.wgsl`).
pub const CANVAS_M: [f32; 2] = [6.76, 4.44];

fn shader(own: &str) -> String {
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
}

/// A picture as the flight into it needs it: the canvas and, below it, the
/// land behind the near things.
pub struct Way {
    pub size: [u32; 2],
    pub texels: Vec<u8>,
    /// Its colours all together, linear, as bright as the brightest is 1.
    pub tone: [f32; 3],
    /// Where the land goes on farthest (metres of canvas from its middle).
    pub ahead: [f32; 2],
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
        let size = [paint.width(), paint.height() * 2];
        let mut texels = paint.into_raw();
        texels.extend(near.into_raw());
        Ok(Self { size, texels })
    }
}

impl Way {
    pub fn load(id: &str) -> EngineResult<Self> {
        Ok(Self::of(Canvas::load(id)?))
    }

    fn of(canvas: Canvas) -> Self {
        let Canvas { size: [w, both], mut texels } = canvas;
        let (paint, near) = texels.split_at(texels.len() / 2);
        let painted = Painted {
            size: [w as usize, both as usize / 2],
            color: paint.chunks_exact(4).map(|p| [0, 1, 2].map(|k| engine::srgb::to_linear(p[k] as f32 / 255.))).collect(),
            near: near.chunks_exact(4).map(|p| p[0] as f32 / 255.).collect(),
        };
        let sum = painted.color.iter().fold([0f32; 3], |a, c| [0, 1, 2].map(|k| a[k] + c[k]));
        let most = sum.iter().fold(1e-6f32, |a, b| a.max(*b));
        let ahead = farthest(&painted);
        let bare = behind::behind(&painted);
        let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
        texels.extend(bare.color.iter().flat_map(|c| {
            let [r, g, b] = c.map(|v| byte(engine::srgb::from_linear(v)));
            [r, g, b, 255]
        }));
        texels.extend(bare.near.iter().flat_map(|n| [byte(*n), byte(*n), byte(*n), 255]));
        Self { size: [w, both * 2], texels, tone: sum.map(|s| s / most), ahead }
    }
}

/// The widest view into the distance round the middle of a picture.
fn farthest(p: &Painted) -> [f32; 2] {
    let size = p.size.map(|s| s as f32);
    let reach = (0.09 * size[0]) as usize;
    let near_at = |u: f32, v: f32| {
        let [x, y] = [(u * size[0]) as usize, (v * size[1]) as usize];
        let rows = y.saturating_sub(reach)..(y + reach).min(p.size[1]);
        let sum: f32 = rows.map(|y| p.near[y * p.size[0] + x - reach..][..2 * reach].iter().sum::<f32>()).sum();
        sum / (4 * reach * reach) as f32 + 0.15 * (u - 0.5).hypot(v - 0.5)
    };
    let spots = (-3..=3).flat_map(|i| (-2..=2).map(move |j| [0.5 + 0.05 * i as f32, 0.5 + 0.06 * j as f32]));
    let best = spots.min_by(|a, b| near_at(a[0], a[1]).total_cmp(&near_at(b[0], b[1])));
    best.map_or([0.; 2], |[u, v]| [(u - 0.5) * CANVAS_M[0], (0.5 - v) * CANVAS_M[1]])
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
