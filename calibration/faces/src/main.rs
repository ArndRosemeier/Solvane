//! Random faces of each people side by side, dressed as the game dresses
//! them: do they differ, and do they look good?
//!
//! `FACES=human-f,orc-m` (default: every base), `FACES_N=5` faces a row,
//! `FACES_SEED=1`, `FACES_VIEW=front|half|side`. Each base holds the camera
//! for `FACES_HOLD=6` frames, so base `i` is on screen at frame `6 * i + 5`.
//! `FACES_WEAR=knight-helmet` puts a garment on them.
//! `FACES_BLINK=1` shuts their eyes (0 to 1).
//! `FACES_PLAIN=1` gives a row one hair, dye and skin: only the face differs.
//! `FACES_SLIDERS=jaw.width,cheeks` shows each slider's two ends side by side
//! instead, on the people's middle face (open the window wide).
use engine::prelude::*;
use solvane_base::rng::Rng;
use solvane_game::character::{dress, face_weights, roll_face, Base, PEOPLES};
use solvane_game::outfit::{Wardrobe, Wear};
use solvane_rules::save::{Body, Look};

fn random_look(base: &Base, seed: u64, plain: bool) -> Look {
    let body = if base.look.body == "f" {
        Body::F
    } else {
        Body::M
    };
    let mut d = Rng::raw(seed);
    let first = |kind: &str| base.look.default.get(kind).cloned().unwrap_or_default();
    let mut look = Look {
        body,
        height_m: base.height_m(),
        face_seed: seed,
        persona: Default::default(),
        face: Default::default(),
        skin_tone: 0.0,
        hair: base
            .portrait
            .hair
            .get(body.id())
            .cloned()
            .unwrap_or_else(|| first("hair")),
        beard: String::new(),
        hair_colour: base.palette("hair").get(1).copied(),
        skin_colour: base.look.colours.get("skin").copied(),
        brows: String::new(),
        complexion: String::new(),
        eye_colour: base.palette("iris").first().copied(),
    };
    roll_face(base, &mut look, false, &mut d);
    if !plain {
        look.skin_tone = (d.f32() - 0.5) * 0.8;
        let hairs: Vec<String> = base
            .creator_pieces("hair")
            .into_iter()
            .map(|h| h.id.clone())
            .collect();
        look.hair = d.pick(&hairs).cloned().unwrap_or_default();
        if body == Body::M {
            let beards: Vec<String> = base.pieces("beard").map(|h| h.id.clone()).collect();
            look.beard = d.pick(&beards).cloned().unwrap_or_default();
        }
        look.hair_colour = d.pick(&base.palette("hair")).copied();
        look.skin_colour = d.pick(&base.palette("skin")).copied();
        look.eye_colour = d.pick(&base.palette("iris")).copied();
    }
    look
}

fn number(name: &str, default: u64) -> u64 {
    match std::env::var(name) {
        Ok(v) => v
            .parse()
            .unwrap_or_else(|_| panic!("{name} is not a number: {v}")),
        Err(_) => default,
    }
}

/// Height the lens sees, degrees.
const LENS_DEG: f32 = 9.0;
/// From one people's row to the next: farther than the camera sees.
const ROW_M: f32 = 14.0;

struct Row {
    middle: Vec3,
    eye_level: f32,
    head: f32,
}

fn main() -> EngineResult<()> {
    let root = std::path::Path::new(solvane_base::repo::game());
    let bases = Base::all(root)?;
    let wanted = std::env::var("FACES").unwrap_or_else(|_| {
        PEOPLES
            .iter()
            .flat_map(|p| [format!("{p}-f"), format!("{p}-m")])
            .collect::<Vec<_>>()
            .join(",")
    });
    let sliders: Vec<String> = std::env::var("FACES_SLIDERS")
        .map(|s| s.split(',').map(str::to_string).collect())
        .unwrap_or_default();
    let n = if sliders.is_empty() {
        number("FACES_N", 5)
    } else {
        2 * sliders.len() as u64
    };
    let first_seed = number("FACES_SEED", 1);
    let hold = number("FACES_HOLD", 6);
    let plain = std::env::var_os("FACES_PLAIN").is_some();
    let turn: f32 = match std::env::var("FACES_VIEW").as_deref() {
        Err(_) | Ok("front") => 0.0,
        Ok("half") => 40.0,
        Ok("side") => 85.0,
        Ok(other) => panic!("FACES_VIEW is front, half or side, not {other}"),
    };
    let blink: Option<f32> = std::env::var("FACES_BLINK")
        .ok()
        .map(|v| v.parse().expect("FACES_BLINK: 0 to 1"));
    let worn = std::env::var("FACES_WEAR").ok();
    let mut rows = vec![];
    for (r, id) in wanted.split(',').enumerate() {
        let base = bases
            .get(id)
            .ok_or_else(|| EngineError::InvalidValue(format!("no base {id}")))?;
        let raw = base.model()?;
        for k in 0..n {
            let mut look = random_look(base, first_seed + k, plain);
            if let Some(name) = sliders.get(k as usize / 2) {
                look = random_look(base, first_seed, true);
                let f = base
                    .look
                    .face
                    .iter()
                    .find(|f| &f.slider == name)
                    .expect("a face slider");
                look.face = [(name.clone(), if k % 2 == 0 { f.min } else { f.max })].into();
            }
            println!(
                "faces: {id} {}: skin {:?}, brows {:?}",
                first_seed + k,
                look.complexion,
                look.brows
            );
            let mut model = match &worn {
                Some(id) => {
                    let mut wardrobe =
                        Wardrobe::new(&base.garments(), std::sync::Arc::new(raw.clone()));
                    wardrobe.dress(&[Wear::plain(id.clone(), None)])?
                }
                None => raw.clone(),
            };
            dress(&mut model, base, &look)?;
            model.clips.clear();
            model.meshes.retain(|m| m.material != "skin_body");
            rows.push((r, k, face_weights(base, &look), model));
        }
    }
    let mut views: Vec<Row> = vec![];
    let mut frame = 0u64;
    Engine::run_with_settings("Faces", Settings::default().vsync(false), move |w, f| {
        if f.first {
            // A key from the side and little fill, as in the character room.
            w.set_sun(Vec3::new(-0.62, 0.60, 0.70), 0.17);
            w.set_clear_color(rgb(118, 124, 132));
            w.set_camera_lens(LENS_DEG, 0.02);
            w.set_view_distance(ROW_M * 0.9)?;
            for (r, k, weights, model) in rows.drain(..) {
                let eye = model
                    .meshes
                    .iter()
                    .find(|m| m.material == "eyeL")
                    .expect("eye");
                let level = eye
                    .indices
                    .iter()
                    .map(|i| eye.positions[*i as usize].y)
                    .sum::<f32>()
                    / eye.indices.len() as f32;
                let head = model
                    .meshes
                    .iter()
                    .find(|m| m.material == "head")
                    .expect("head");
                let top = head
                    .indices
                    .iter()
                    .map(|i| head.positions[*i as usize].y)
                    .fold(0., f32::max);
                let tall = (top - level) * 2.0;
                let x = (k as f32 - (n as f32 - 1.) * 0.5) * tall * 0.98;
                let z = r as f32 * -ROW_M;
                if k == 0 {
                    views.push(Row {
                        middle: Vec3::new(0., level, z),
                        eye_level: level,
                        head: tall,
                    });
                }
                let id = w.spawn_animated(model, Place::new(x, 0., z).with_yaw_deg(turn))?;
                if let Some(shut) = blink {
                    w.set_morph_weight(id, "blink", shut)?;
                }
                for (name, value) in weights {
                    w.set_morph_weight(id, &name, value)?;
                }
            }
        }
        let row = &views[(frame / hold) as usize % views.len()];
        let at = Vec3::new(0., row.eye_level + 0.02 * row.head, row.middle.z);
        // A long lens, so the heads at the ends of the row are not turned.
        let distance = row.head * 1.5 / (2.0 * (LENS_DEG * 0.5).to_radians().tan());
        w.look_at_up(at + Vec3::Z * distance, at, Vec3::Y);
        frame += 1;
        Ok(())
    })
}
