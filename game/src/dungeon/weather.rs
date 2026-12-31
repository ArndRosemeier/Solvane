//! Salt exposure for coastal ruins. Use the same pits, grain and relief as
//! the base materials. Bake the finish once on the preparation worker.
use engine::texgen::{self, MedievalLayer, TextureLayer};
use solvane_areas::noise::smoothstep;
use std::sync::OnceLock;

pub(super) fn wood() -> &'static TextureLayer {
    static WOOD: OnceLock<TextureLayer> = OnceLock::new();
    WOOD.get_or_init(|| age(MedievalLayer::Oak))
}

/// The same old wood with its grain upright.
pub(super) fn standing_wood() -> &'static TextureLayer {
    static WOOD: OnceLock<TextureLayer> = OnceLock::new();
    WOOD.get_or_init(|| crate::towns::landmarks::machines::grain_upright(wood()))
}

pub(super) fn metal() -> &'static TextureLayer {
    static METAL: OnceLock<TextureLayer> = OnceLock::new();
    METAL.get_or_init(|| age(MedievalLayer::Iron))
}

pub(super) fn canvas() -> &'static TextureLayer {
    static CANVAS: OnceLock<TextureLayer> = OnceLock::new();
    CANVAS.get_or_init(|| age(MedievalLayer::Hide))
}

pub(super) fn ruin() -> &'static TextureLayer {
    static RUIN: OnceLock<TextureLayer> = OnceLock::new();
    RUIN.get_or_init(|| age(MedievalLayer::Limewash))
}

fn age(material: MedievalLayer) -> TextureLayer {
    let mut layer = (*texgen::layer(material)).clone();
    let iron = texgen::layer(MedievalLayer::Iron);
    // The corrosion mask is periodic. Re-use it at two scales so that salt
    // collects in broken patches as well as flecks in the actual wood grain.
    let side = layer.size as usize;
    let rust = |x: usize, y: usize| {
        let i = 4 * ((y % side) * side + x % side);
        smoothstep(0., 44., iron.albedo[i] as f32 - iron.albedo[i + 2] as f32)
    };
    for (i, (c, orm)) in layer
        .albedo
        .chunks_exact_mut(4)
        .zip(layer.orm.chunks_exact_mut(4))
        .enumerate()
    {
        let (x, y) = (i % side, i / side);
        let patch = rust(x, y);
        let grain = rust(x * 4 + 33, y * 4 + 195);
        let stain = (patch * 0.78 + grain * 0.42).clamp(0., 1.);
        let pit = 1. - orm[0] as f32 / 255.;
        let [r, g, b] = match material {
            MedievalLayer::Iron => {
                // Leave the alloy visible on struck faces. Oxide is rough,
                // cold and dark, most visible in the recesses.
                let a = (stain + pit * 0.7).min(1.);
                let spec = 244. + (c[2] as f32 - 80.) * 2.4;
                orm[1] = (133. + a * 113.) as u8;
                [spec - 183. * a, spec - 63. * a, spec - 35. * a]
            }
            MedievalLayer::Limewash => {
                let v = 204. + (c[0] as f32 - 200.) * 1.15 - grain * 90.;
                let moss = (patch * 0.86 + pit * 0.8).min(1.);
                orm[1] = (220. - moss * 95.) as u8;
                [v - 123. * moss, v - 38. * moss, v - 115. * moss]
            }
            MedievalLayer::Oak => {
                let v = (c[0] as f32 - 153.) * 1.75 + 185. - 89. * stain;
                let salt =
                    smoothstep(0.54, 0.74, stain) * (1. - pit) * (1. - smoothstep(0.76, 1., stain));
                orm[1] = (225. - 117. * stain + 100. * salt) as u8;
                [v + 67. * salt, v - 7. + 92. * salt, v - 14. + 109. * salt]
            }
            _ => {
                let v = 188. + (c[0] as f32 - 129.) * 0.67 - stain * 103.;
                orm[1] = 247;
                [v, v, v]
            }
        };
        c[..3].copy_from_slice(&[r as u8, g as u8, b as u8]);
    }
    layer.normal_scale = 1.45;
    layer
}
