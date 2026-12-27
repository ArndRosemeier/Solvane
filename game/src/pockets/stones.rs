//! The loose rocks of the small places in the stone of the land they lie in.
//! A place names a shape (`lod:granite_block`); under walls of chalk or red
//! sandstone it is laid in that rock. Grey granite lay everywhere, a dark
//! heap in white and in red country alike.
use super::*;

/// Shapes that are laid in the stone of their region.
const LOOSE: [&str; 3] = ["granite_boulder", "granite_slab", "granite_block"];

/// The models of a shape by stone and family.
pub(super) type InStone = BTreeMap<(&'static str, &'static str), Vec<PreparedLod>>;

/// The granite boulders, slabs and blocks, and the last two in the other stones.
pub(super) fn jointed(
    textures_dir: &Path,
    granite: &TextureLayer,
) -> EngineResult<([Vec<PreparedLod>; 3], InStone)> {
    let shapes = |shape, seeds: &[u32]| build_all(seeds, |&s| rock_model_with(shape, s, None));
    let slabs = shapes(RockShape::Slab, &[611, 612, 613])?;
    let blocks = shapes(RockShape::Block, &[621, 622, 623])?;
    let others = [
        ("granite_slab", &slabs[..], 1.4),
        ("granite_block", &blocks[..], 1.3),
    ];
    let in_stone = prepare(textures_dir, others)?;
    let in_granite = |bare: Vec<RockModel>, tile_m: f32, scale_hint: f32| {
        bare.into_iter()
            .map(|mut r| {
                apply_rock_layer(&mut r, granite, tile_m, 0.86)?;
                Ok(prepare_rock_lod(r, scale_hint))
            })
            .collect::<EngineResult<Vec<_>>>()
    };
    let granite = [
        in_granite(shapes(RockShape::Boulder, &[601, 602])?, 2.0, 1.4)?,
        in_granite(slabs, 2.2, 1.4)?,
        in_granite(blocks, 2.0, 1.3)?,
    ];
    Ok((granite, in_stone))
}

/// Every loose shape in every stone but granite, which the plain families are.
fn prepare(
    textures_dir: &Path,
    shapes: [(&'static str, &[RockModel], f32); 2],
) -> EngineResult<InStone> {
    let mut out = InStone::new();
    for (set, tile_m) in crate::land::wall_stones() {
        let layer = crate::material_assets::layer(textures_dir.join(set), tile_m)?;
        for (family, bare, scale_hint) in shapes {
            let models = bare
                .iter()
                .map(|r| {
                    let mut r = r.clone();
                    apply_rock_layer(&mut r, &layer, tile_m, 0.86)?;
                    Ok(prepare_rock_lod(r, scale_hint))
                })
                .collect::<EngineResult<_>>()?;
            out.insert((set, family), models);
        }
    }
    Ok(out)
}

/// The shape that is laid for `family` under walls of `rock`, and the stone
/// it is laid in (none: as the family is). What breaks from a wall lies in
/// blocks: only granite has boulders worn round.
pub(super) fn laid(family: &'static str, rock: &str) -> (&'static str, Option<&'static str>) {
    let stone = crate::land::wall_stones().find(|&(set, _)| set == rock);
    match stone {
        Some((set, _)) if LOOSE.contains(&family) => match family {
            "granite_boulder" => ("granite_block", Some(set)),
            _ => (family, Some(set)),
        },
        _ => (family, None),
    }
}

/// The animal den of a land under walls of `rock`: red earth where the rock is
/// red sandstone, for no moss grows there, and the mossy one of the woods else.
pub(crate) fn den(rock: &str) -> &'static str {
    match rock {
        "red_sandstone" => "den_mouth_dry",
        _ => "den_mouth",
    }
}

/// The prop that is laid for `key` under walls of `rock`.
pub(super) fn prop_of_land(key: &'static str, rock: &str) -> &'static str {
    match key {
        "den_mouth" => den(rock),
        _ => key,
    }
}

#[test]
fn a_den_is_of_the_earth_of_its_land() {
    assert_eq!(prop_of_land("den_mouth", "red_sandstone"), "den_mouth_dry");
    assert_eq!(prop_of_land("den_mouth", "granite"), "den_mouth");
    assert_eq!(prop_of_land("bedroll", "red_sandstone"), "bedroll");
}

#[test]
fn a_loose_rock_is_laid_in_the_stone_of_its_land() {
    assert_eq!(laid("granite_slab", "granite"), ("granite_slab", None));
    assert_eq!(laid("granite_slab", "peat_bank"), ("granite_slab", None));
    assert_eq!(
        laid("granite_boulder", "chalk_cliff"),
        ("granite_block", Some("chalk_cliff"))
    );
    assert_eq!(laid("fern", "chalk_cliff"), ("fern", None));
}
