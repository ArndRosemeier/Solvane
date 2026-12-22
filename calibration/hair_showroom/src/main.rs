//! Four repeatable views per style, five frames per view. Freeze clip playback
//! so a change of pose cannot disguise changes in coverage between builds.
use engine::prelude::*;
use solvane_game::character::{dress, Base};
use solvane_rules::save::{Body, Look};

fn main() -> EngineResult<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game");
    let bases = Base::all(&root)?;
    let styles = std::env::var("HAIR_STYLES")
        .unwrap_or_else(|_| "L_Straight,M_BobStraight,S_Casual,S_SlickBack,S_Clean,S_Messy".into());
    let mut subjects = vec![];
    for style in styles.split(',') {
        let (target, style) = style.split_once('/').unwrap_or(("", style));
        let hair = format!("Hair_{style}");
        let fits = |b: &&Base| b.pieces("hair").any(|h| h.id == hair);
        let base = if !target.is_empty() {
            bases.get(target)
        } else {
            bases
                .get("human-f")
                .filter(fits)
                .or_else(|| bases.get("human-m").filter(fits))
                .or_else(|| bases.values().find(fits))
        }
        .ok_or_else(|| EngineError::InvalidValue(format!("Unknown style {style}")))?;
        let mut model = base.model()?;
        let look = Look {
            body: if base.look.body == "f" {
                Body::F
            } else {
                Body::M
            },
            height_m: base.height_m(),
            face_seed: 1,
            persona: Default::default(),
            face: Default::default(),
            skin_tone: 0.,
            hair,
            beard: String::new(),
            hair_colour: Some(engine::srgb::Srgb([0x58, 0x36, 0x22])),
            skin_colour: None,
            brows: String::new(),
            complexion: String::new(),
            eye_colour: None,
        };
        dress(&mut model, base, &look)?;
        model.clips.clear();
        model.meshes.retain(|m| m.material != "skin_body");
        let head = model
            .meshes
            .iter()
            .find(|m| m.material == "head")
            .expect("head");
        let top = head
            .indices
            .iter()
            .map(|i| head.positions[*i as usize].y)
            .fold(f32::NEG_INFINITY, f32::max);
        let eye = model
            .meshes
            .iter()
            .find(|m| m.material == "eyeL")
            .expect("left eye");
        let p = eye
            .indices
            .iter()
            .map(|i| eye.positions[*i as usize])
            .sum::<Vec3>()
            / eye.indices.len() as f32;
        let size = top - p.y;
        let tall = matches!(
            style,
            "L_AfroCurly" | "M_Mohawk" | "S_UpdoBuns" | "S_Updo" | "S_UpdoBraids"
        );
        let focus = Vec3::new(
            0.,
            p.y + if tall { 0.5 } else { 0.19 } * size,
            p.z - 0.8 * size,
        );
        subjects.push((
            format!("{target}/{}", look.hair),
            solvane_game::character::face_weights(base, &look),
            model,
            focus,
            size * if tall { 8.4 } else { 6.1 },
        ));
    }
    let mut i = 0;
    let mut views = vec![];
    let msaa = std::env::var_os("HAIR_MSAA").is_some();
    Engine::run_with_settings(
        "Hair",
        Settings::default()
            .vsync(false)
            .taa(!msaa)
            .msaa(if msaa { 4 } else { 1 }),
        move |w, f| {
            if f.first {
                w.set_sun(Vec3::new(0.65, 0.82, 0.46), 0.38);
                w.set_clear_color(rgb(163, 177, 188));
                w.set_camera_lens(31., 0.015);
                // The next display head must stay out of three-quarter shots.
                w.set_view_distance(2.)?;
                for (k, (style, weights, m, p, distance)) in subjects.drain(..).enumerate() {
                    w.check(
                        format!("{style} scalp folded"),
                        !m.meshes.iter().any(|m| m.material == "scalp"),
                    );
                    for layer in ["hair", "hair_core"] {
                        w.check(
                            format!("{style} {layer}"),
                            m.meshes.iter().any(|m| {
                                m.material == layer
                                    && m.maps.look.strands > 0.
                                    && !m.indices.is_empty()
                            }),
                        );
                    }
                    let offset = Vec3::new(3., 0., 2.) * k as f32;
                    let id = w.spawn_animated(m, Place::new(offset.x, 0., offset.z))?;
                    for (name, value) in weights {
                        w.set_morph_weight(id, &name, value)?;
                    }
                    let center = p + offset;
                    for d in [
                        Vec3::Z,
                        Vec3::new(0.84, 0.26, 0.84),
                        Vec3::new(0.3, 1., -0.25),
                        Vec3::new(-1., 0.06, 0.12),
                    ] {
                        views.push((center + d.normalize() * distance, center));
                    }
                }
            }
            let (a, b) = views[(i / 5) % views.len()];
            w.look_at_up(a, b, Vec3::Y);
            i += 1;
            Ok(())
        },
    )
}
