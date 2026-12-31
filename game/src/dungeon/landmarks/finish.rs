//! The surfaces of the castings, loaded once and shared by every dungeon.
//! Each is made pale, for the parts bring their own colours.
use super::*;
use std::sync::{Arc, OnceLock};

type Kept = OnceLock<Arc<TextureLayer>>;

pub(crate) fn bronze() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "relic_bronze", 1.1)
}

pub(crate) fn cloth() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "relic_cloth", 0.9)
}

/// Living coral: pores and crusts, fine enough for a hand's breadth.
pub(super) fn coral() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "reef_wall", 1.3)
}

/// Carved and glazed stone: horns, fangs, tiles.
pub(crate) fn carved() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "granite", 2.2)
}

/// The Frost-Thane's hewn basalt, rime and rune cuts and all.
pub(super) fn rimed_basalt() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "thane_wall", 3.6)
}

/// Old ice, for what the wind has carved in the Sky-Roost.
pub(crate) fn old_ice() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "roost_wall", 3.4)
}

/// The dry, scaled skin a dragon leaves behind.
pub(super) fn shed_skin() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "dragon_husk", 2.6)
}

/// Bone that has lain in the frost for an age.
pub(super) fn old_bone() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "old_bone", 2.2)
}

/// Veined sea marble, for the drowned academy.
pub(crate) fn marble() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "marble_face", 3.1)
}

/// The same marble dressed smooth, and bronze burnished as gilding: what the
/// carvers of Sylvaris work in.
pub(crate) fn carved_marble() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    dressed(&KEPT, marble()?, 0.35, 0.45)
}
pub(crate) fn gilding() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    dressed(&KEPT, bronze()?, 0.25, 0.3)
}

/// `rough` with only so much of its relief and of its picture's contrast, so
/// that the pits of old bronze do not show as rust on new gold.
fn dressed(place: &'static Kept, rough: Arc<TextureLayer>, relief: f32, contrast: f32) -> EngineResult<Arc<TextureLayer>> {
    Ok(place
        .get_or_init(|| {
            let mut layer = (*rough).clone();
            layer.normal_scale *= relief;
            let mut texels = layer.albedo.texels().to_vec();
            for c in texels.chunks_exact_mut(4) {
                for v in &mut c[..3] {
                    *v = (238. + (f32::from(*v) - PALE) * contrast).clamp(0., 255.) as u8;
                }
            }
            layer.albedo = texels.into();
            Arc::new(layer)
        })
        .clone())
}

/// The street slabs of Sylvaris.
pub(crate) fn alabaster() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "alabaster_flags", 4.2)
}

/// The Palace of the Thirteenth Hour: milk glass engraved with thistles, its
/// midnight floors and the damask of its chairs.
pub(crate) fn etched_glass() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "palace_etched_glass", 1.1)
}
pub(crate) fn midnight_glass() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "palace_midnight_glass", 2.6)
}
pub(crate) fn damask() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "palace_ivory_damask", 0.8)
}
/// Polished walnut and old gold leaf, for what one stands close to.
pub(crate) fn walnut() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "palace_walnut", 1.3)
}
pub(crate) fn gold_leaf() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "palace_gilt", 0.9)
}

/// Engraved silver, black in the grooves: the academy's ribs and frames.
pub(super) fn silver() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "tarnished_silver", 1.3)
}

/// Shelves and desks that stood in salt water.
pub(crate) fn oak() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "library_oak", 1.6)
}

/// Hand-made brick, for the arches of old cellars.
pub(super) fn brick() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "thornwall_brick", 2.4)
}

/// Weathered limestone: footings, copings, tombs.
pub(super) fn limestone() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "limestone", 1.7)
}

/// Iron that has rusted and been painted over and rusted again.
pub(super) fn pitted_iron() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "fieldstone_face", 0.8)
}

/// Split bark, for roots as thick as a man.
pub(crate) fn bark() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "bark", 1.5)
}

/// What is fine and soft and lies in heaps: meal, flour, lime.
pub(super) fn meal() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "pocket_ash_soft", 2.1)
}

/// Honeycomb the wild bees built for themselves.
pub(super) fn comb() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: Kept = Kept::new();
    kept(&KEPT, "wild_comb", 0.8)
}

fn kept(place: &'static Kept, set: &str, tile_m: f32) -> EngineResult<Arc<TextureLayer>> {
    if let Some(layer) = place.get() {
        return Ok(layer.clone());
    }
    let dir = crate::land::textures_dir().join(set);
    let mut layer = crate::material_assets::layer(dir, tile_m)?;
    pale(&mut layer.albedo);
    Ok(place.get_or_init(|| Arc::new(layer)).clone())
}

/// Mean brightness of the pale maps, of 255.
const PALE: f32 = 212.;

/// Take the colour out of a picture and lift it to [`PALE`], its light and
/// dark kept.
fn pale(rgba: &mut [u8]) {
    let grey = |c: &[u8]| c[0] as f32 * 0.3 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11;
    let texels = (rgba.len() / 4).max(1) as f32;
    let mean = rgba.chunks_exact(4).map(grey).sum::<f32>() / texels;
    let lift = PALE / mean.max(1.);
    for c in rgba.chunks_exact_mut(4) {
        let g = grey(c);
        for v in &mut c[..3] {
            *v = ((g + (*v as f32 - g) * 0.45) * lift).min(255.) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn pale_maps_keep_their_light_and_dark() {
        let mut maps = [60, 50, 30, 255, 120, 100, 60, 255];
        super::pale(&mut maps);
        assert!(maps[0] > 100 && maps[4] > maps[0], "{maps:?}");
        assert_eq!((maps[3], maps[7]), (255, 255));
    }
}
