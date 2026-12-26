//! Calibration scene: whole sets of clothes and armour on the peoples' bases,
//! dressed as the game dresses a player, side by side on worn paving.
//!
//! `WARDROBE_KITS=<weight>:<tier>,...` (`base`, `cloth`, `leather`, `chain`,
//! `plate`; default one of each) and `WARDROBE_BASES=<people>-<f|m>,...`
//! (default `human-m`): every base in every kit, one row.
//! `WARDROBE_WEAR=<garment>+<garment>...,...` adds outfits by their garments
//! (`tailored/tunic+tailored/jerkin`), for a character who wears no whole set.
//! `WARDROBE_CLIP=<clip>` is what they do (default `idle`), any clip of
//! data/looks/clips.json; a verify run's `--shots` picks the moment. `WARDROBE_YAW` turns the people (0 faces the camera).
//! `WARDROBE_NEAR=<metres>` is the camera's distance to the row's middle and
//! `WARDROBE_EYE=<metres>` the height it looks at. `WARDROBE_HOUR` is the
//! time of day.
//! `WARDROBE_HOLD=<main>[+<off>],...` (`longsword_1h:3+shield_kite:3`; item base
//! and metal) puts weapons in their hands, in turn, as `WARDROBE_STYLE`
//! (`one_hand_shield`, ..., data/looks/clips.json) holds them.
use engine::env;
use engine::prelude::*;

use solvane_base::rng::Rng;
use solvane_game::bodies;
use solvane_game::character::{self, roll_face, Base};
use solvane_game::clips::{ClipBook, StyleHolds};
use solvane_game::held::{hand_local, place_of, read_model};
use solvane_game::humanoids::bake;
use solvane_game::items_look::ItemLooks;
use solvane_game::outfit::{kit, Wardrobe, Wear};
use solvane_rules::save::{Body, Look};
use std::path::PathBuf;
use std::sync::Arc;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../game");
const TEXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/textures");
const SPACING_M: f32 = 0.95;
/// A long lens, as for a portrait: no one at the row's end is drawn wide.
const LENS_DEG: f32 = 20.0;

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

/// The base as it comes, with the hair and beard it was made with.
fn plain_look(base: &Base) -> Look {
    let piece = |kind: &str| base.look.default.get(kind).cloned().unwrap_or_default();
    let mut look = Look {
        body: if base.look.body == "f" { Body::F } else { Body::M },
        height_m: base.height_m(),
        face_seed: 1,
        persona: Default::default(),
        face: Default::default(),
        skin_tone: 0.0,
        hair: piece("hair"),
        beard: piece("beard"),
        hair_colour: None,
        skin_colour: None,
        eye_colour: None,
        brows: String::new(),
        complexion: String::new(),
    };
    // A face of its own, so headgear is seen on heads that differ.
    roll_face(base, &mut look, false, &mut Rng::raw(7));
    look
}

/// What is in a pair of hands: the bone, where on it, and the item's meshes.
type InHand = (&'static str, Place, Vec<Mesh>);

/// `<item base>:<metal>` for the main hand, and after a `+` for the other.
fn hold(text: &str, model: &AnimatedModel, holds: &StyleHolds) -> EngineResult<Vec<InHand>> {
    let root = PathBuf::from(GAME);
    let looks = ItemLooks::load(root.join("../data/looks/items.json")).map_err(bad)?;
    let mut out = vec![];
    let hands = [("r", "hand_r", holds.main), ("l", "hand_l", holds.off)];
    for (item, (side, bone, hold)) in text.split('+').zip(hands) {
        let (base, tier) = item.split_once(':').unwrap_or((item, "1"));
        let file = looks
            .held_model(base, tier.parse().map_err(bad)?)
            .ok_or_else(|| bad(format!("no held item {base}")))?;
        let held = read_model(&root, &file).map_err(bad)?;
        let grip = held.marks.get("grip").ok_or_else(|| bad("no grip mark"))?;
        let mut hold = hold.unwrap_or_default();
        hold.strap &= held.marks.contains_key("strap");
        let local = hand_local(model, side, grip, &hold, held.marks.get("strap"))
            .ok_or_else(|| bad(format!("no fingers on {bone}")))?;
        out.push((bone, place_of(local), held.parts));
    }
    Ok(out)
}

/// The holds of `WARDROBE_STYLE`.
fn style_holds() -> EngineResult<StyleHolds> {
    let style = env::text("WARDROBE_STYLE").unwrap_or_else(|| "one_hand_shield".into());
    let book = ClipBook::load(PathBuf::from(GAME).join("../data/looks/clips.json")).map_err(bad)?;
    book.holds
        .get(&style)
        .copied()
        .ok_or_else(|| bad(format!("no style {style}")))
}

/// A flagstone yard before a rubble wall.
fn yard(world: &mut World) -> EngineResult<()> {
    let stones = PathBuf::from(TEXTURES);
    for (center, size, set) in [
        ((0.0, -0.1, 0.0), (40.0, 0.2, 40.0), "flagstone"),
        ((0.0, 2.0, -3.2), (40.0, 4.4, 0.8), "rubble"),
    ] {
        let mut stone = Shape::box_at(center, size, rgb(215, 212, 206))?;
        TextureLayer::load(stones.join(set), 3.0)?.apply_triplanar(&mut stone)?;
        stone.set_surface_material(SurfaceMaterial {
            roughness: 0.85,
            ..SurfaceMaterial::DEFAULT
        });
        world.spawn(stone);
    }
    Ok(())
}

/// The outfits asked for, by kit and by garment, each with its label.
fn outfits(looks: &ItemLooks) -> EngineResult<Vec<(String, Vec<Wear>)>> {
    let own = env::text("WARDROBE_WEAR").unwrap_or_default();
    let kits = env::text("WARDROBE_KITS").unwrap_or_else(|| match own.is_empty() {
        true => "base:1,cloth:1,leather:1,chain:1,plate:1".into(),
        false => String::new(),
    });
    let mut out = vec![];
    for k in kits.split(',').filter(|k| !k.is_empty()) {
        let (weight, tier) = k.split_once(':').unwrap_or((k, "1"));
        out.push((k.to_owned(), kit(looks, weight, tier.parse().map_err(bad)?)?));
    }
    for list in own.split(',').filter(|l| !l.is_empty()) {
        let garments = std::iter::once("briefs").chain(list.split('+'));
        let wear = garments.map(|g| Wear::plain(g.to_owned(), None)).collect();
        out.push((list.to_owned(), wear));
    }
    Ok(out)
}

/// Every base in every outfit, dressed and able to play `clip`: the label and the body.
fn cast(clip: &str) -> EngineResult<Vec<(String, Arc<AnimatedModel>)>> {
    let root = PathBuf::from(GAME);
    let looks = ItemLooks::load(root.join("../data/looks/items.json")).map_err(bad)?;
    let bases = Base::all(&root)?;
    let ids = env::text("WARDROBE_BASES").unwrap_or_else(|| "human-m".into());
    let outfits = outfits(&looks)?;
    let book = ClipBook::load(root.join("../data/looks/clips.json")).map_err(bad)?;
    let mut out = vec![];
    for id in ids.split(',') {
        let base = bases.get(id).ok_or_else(|| bad(format!("no base {id}")))?;
        let mut body = base.model()?;
        character::dress(&mut body, base, &plain_look(base))?;
        if body.find_clip(clip).is_none() {
            let wanted = [clip.to_owned()].into();
            bake(&mut body, &bodies::assets(&root), &book, wanted).map_err(bad)?;
        }
        let body = Arc::new(body);
        for (k, wear) in &outfits {
            let dressed = Wardrobe::new(&base.garments(), body.clone())
                .strained_by([clip.to_owned()])
                .dress(wear)?;
            out.push((format!("{id} {k}"), Arc::new(dressed)));
        }
    }
    Ok(out)
}

fn main() -> EngineResult<()> {
    let num = |k: &str, d: f32| env::number::<f32>(k).unwrap_or(d);
    let (yaw, eye) = (num("WARDROBE_YAW", 0.0), num("WARDROBE_EYE", 0.95));
    let hour = num("WARDROBE_HOUR", 15.5);
    let clip = env::text("WARDROBE_CLIP").unwrap_or_else(|| "idle".into());
    let cast = cast(&clip)?;
    let width = cast.len() as f32 * SPACING_M;
    let holds = style_holds()?;
    let items = env::text("WARDROBE_HOLD").unwrap_or_default();
    let items: Vec<&str> = items.split(',').filter(|t| !t.is_empty()).collect();
    let mut held = vec![];
    for (i, (_, body)) in cast.iter().enumerate() {
        held.push(match items.len() {
            0 => vec![],
            n => hold(items[i % n], body, &holds)?,
        });
    }
    let near = num("WARDROBE_NEAR", (width * 1.62 + 0.4).max(6.4));
    let settings = Settings::default().vsync(false);
    Engine::run_with_settings("wardrobe", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_camera_lens(LENS_DEG, 0.05);
            yard(world)?;
            for (i, (label, body)) in cast.iter().enumerate() {
                let x = (i as f32 + 0.5) * SPACING_M - width * 0.5;
                let place = Place::new(x, 0.0, 0.0).with_yaw_deg(yaw);
                let who = world.spawn_animated_shared(body.clone(), place)?;
                if body.find_clip(&clip).is_none() {
                    return Err(bad(format!("{label} has no clip {clip}")));
                }
                world.play_animation(who, &clip)?;
                for (bone, local, parts) in &held[i] {
                    for part in parts {
                        let e = world.spawn(part.clone());
                        world.attach_to_bone(e, who, bone, *local)?;
                    }
                }
            }
            world.report("dressed", cast.len());
        }
        world.look_orbit(Vec3::new(0.0, eye, 0.0), near, 90.0, 3.0);
        Ok(())
    })
}
