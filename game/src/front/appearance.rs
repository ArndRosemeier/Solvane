//! Two levels of detail. A named build or a roll gives a starting point,
//! and a small set of related controls is always within reach.
use super::*;
use crate::physique;

pub(crate) const GROUPS: [(&str, &[&str]); 4] = [
    (
        "Shape",
        &[
            "face.width",
            "face.length",
            "jaw.width",
            "cheekbones",
            "cheeks",
            "face.feminine",
        ],
    ),
    (
        "Eyes",
        &[
            "eyes.size",
            "eyes.spacing",
            "eyes.height",
            "eyes.tilt",
            "brows.height",
            "brows.ridge",
        ],
    ),
    (
        "Profile",
        &[
            "nose.width",
            "nose.length",
            "nose.bridge",
            "chin.length",
            "chin.forward",
            "forehead.height",
        ],
    ),
    (
        "Details",
        &["mouth.width", "lips.fullness", "ears.size", "ears.out"],
    ),
];

fn caption(id: &str) -> String {
    match id {
        "face.feminine" => "Softness".into(),
        "chin.forward" => "Chin projection".into(),
        "ears.out" => "Ear angle".into(),
        "cheeks" => "Cheek fullness".into(),
        _ => title_case(id),
    }
}

fn swatches(
    ui: &SkinUi,
    right: Rect,
    label: &str,
    colours: &[Srgb],
    current: &mut Option<Srgb>,
    y: f32,
) {
    ui.label(
        pos2(right.min.x + 30.0, y + 8.0),
        Align2::LEFT_CENTER,
        label,
        "caption",
    );
    let pitch = (226.0 / colours.len().saturating_sub(1).max(1) as f32).min(37.0);
    for (i, &c) in colours.iter().enumerate() {
        let [r, g, b] = c.0;
        let at = pos2(right.min.x + 104.0 + i as f32 * pitch, y + 8.0);
        if ui
            .swatch(
                (label, i),
                at,
                (pitch * 0.425).min(13.0),
                Color32::from_rgb(r, g, b),
                *current == Some(c),
            )
            .clicked
        {
            *current = Some(c);
        }
    }
}

fn groom_label(piece: &crate::character::HairPiece) -> String {
    piece
        .label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| groom_name(&piece.id))
}

fn groom(ui: &SkinUi, base: &Base, right: Rect, kind: &str, current: &mut String, y: f32) -> bool {
    let pieces = base.creator_pieces(kind);
    if pieces.is_empty() {
        return false;
    }
    let i = pieces
        .iter()
        .position(|p| p.id == *current)
        .map_or(0, |i| i + 1);
    let shown = if i == 0 {
        "None".into()
    } else {
        groom_label(pieces[i - 1])
    };
    if let Some(next) = stepper(
        ui,
        right,
        &title_case(kind),
        &shown,
        (i, pieces.len() + 1),
        y,
    ) {
        *current = if next == 0 {
            String::new()
        } else {
            pieces[next - 1].id.clone()
        };
    }
    true
}

/// A row that steps through a ring of `at.1` choices from number `at.0`;
/// answers the new number when the player steps.
fn stepper(
    ui: &SkinUi,
    right: Rect,
    label: &str,
    shown: &str,
    at: (usize, usize),
    y: f32,
) -> Option<usize> {
    let (i, count) = at;
    let pos = |x| pos2(right.min.x + x, y + 15.0);
    ui.label(pos(30.0), Align2::LEFT_CENTER, label, "caption");
    ui.label(pos(218.0), Align2::CENTER_CENTER, shown, "value");
    let mut next = None;
    for (step, x, sign) in [(count - 1, 110.0, "<"), (1, 310.0, ">")] {
        let rect = Rect::from_min_size(pos2(right.min.x + x, y), vec2(30.0, 30.0));
        if ui
            .button((label, sign), rect, sign, ButtonKind::Normal, true)
            .clicked
        {
            next = Some((i + step) % count);
        }
    }
    next
}

/// The choices that are no sliders: a whole face to start from, the skin, the brows.
fn whole_face(ui: &SkinUi, base: &Base, right: Rect, look: &mut Look) {
    use crate::character::{features, skins::Skins};
    let own = look.face.keys().all(|k| !k.starts_with("feature."));
    let face = features::chosen(&look.face);
    let shown = match face {
        Some(i) => format!("Face {}", i + 2),
        None if own => "Face 1".into(),
        None => "A mix".into(),
    };
    let i = face.map_or(0, |i| i + 1);
    if let Some(next) = stepper(
        ui,
        right,
        "Features",
        &shown,
        (i, features::TRAITS + 1),
        379.0,
    ) {
        features::choose(&mut look.face, next.checked_sub(1));
    }
    let scans: Vec<&str> = Skins::get().offered(look.body).collect();
    let i = scans
        .iter()
        .position(|s| *s == look.complexion)
        .map_or(0, |i| i + 1);
    let shown = format!("Skin {}", i + 1);
    if let Some(next) = stepper(ui, right, "Texture", &shown, (i, scans.len() + 1), 413.0) {
        look.complexion = next
            .checked_sub(1)
            .map(|i| scans[i].to_string())
            .unwrap_or_default();
    }
    let brows: Vec<_> = base.pieces("eyebrows").collect();
    if brows.is_empty() {
        return;
    }
    let first = base.look.default.get("eyebrows");
    let worn = if look.brows.is_empty() {
        first
    } else {
        Some(&look.brows)
    };
    let i = brows.iter().position(|b| Some(&b.id) == worn).unwrap_or(0);
    if let Some(next) = stepper(
        ui,
        right,
        "Brows",
        &groom_label(brows[i]),
        (i, brows.len()),
        447.0,
    ) {
        look.brows = brows[next].id.clone();
    }
}

/// One page of the face: its sliders and, on Details, the other choices.
fn face_sliders(ui: &SkinUi, base: &Base, right: Rect, page: usize, look: &mut Look) {
    let (title, names) = GROUPS[page];
    for (i, name) in names.iter().enumerate() {
        let Some(f) = base.look.face.iter().find(|f| f.slider == *name) else {
            continue;
        };
        let mut v = look.face.get(*name).copied().unwrap_or(f.mean);
        let (lo, hi) = (f.min.min(f.max), f.min.max(f.max));
        let k = ((v - lo) / (hi - lo).max(1e-4)).clamp(0.0, 1.0);
        let row = Rect::from_min_size(
            pos2(right.min.x + 30.0, 197.0 + i as f32 * 46.0),
            vec2(310.0, 40.0),
        );
        let shown = format!("{}%", (k * 100.0).round() as i32);
        if ui.slider(("face", name), row, &caption(name), &shown, &mut v, lo..=hi) {
            look.face.insert((*name).into(), v);
        }
    }
    if title == "Details" {
        whole_face(ui, base, right, look);
    }
}

/// The page of the face sliders called `name`, in any case.
pub(super) fn page_named(name: &str) -> Option<usize> {
    GROUPS
        .iter()
        .position(|(g, _)| g.eq_ignore_ascii_case(name))
}

impl State {
    pub(super) fn framing(&mut self, ui: &SkinUi) {
        let cx = ui.size().x * 0.5;
        let portrait = if self.section == 2 { PERSONA_ZOOM } else { 1.0 };
        for (i, (label, zoom)) in [("Portrait", portrait), ("Figure", 0.0)]
            .into_iter()
            .enumerate()
        {
            let rect =
                Rect::from_min_size(pos2(cx - 127.0 + i as f32 * 131.0, 36.0), vec2(123.0, 40.0));
            let kind = if (self.zoom - zoom).abs() < 0.01 {
                ButtonKind::Primary
            } else {
                ButtonKind::Normal
            };
            if ui.button(("framing", i), rect, label, kind, true).clicked {
                self.zoom = zoom;
            }
        }
        for (x, label, amount) in [(-173.0, "-", -0.16), (135.0, "+", 0.16)] {
            if ui
                .button(
                    ("zoom", label),
                    Rect::from_min_size(pos2(cx + x, 37.0), vec2(38.0, 38.0)),
                    label,
                    ButtonKind::Normal,
                    true,
                )
                .clicked
            {
                self.zoom = (self.zoom + amount).clamp(0.0, 1.10);
            }
        }
        ui.label(
            pos2(cx, 878.0),
            Align2::CENTER_CENTER,
            "Drag to turn   ·   Scroll to zoom",
            "quiet",
        );
    }

    pub(super) fn appearance(&mut self, ui: &SkinUi) {
        let right = Rect::from_min_size(pos2(ui.size().x - 400.0, 40.0), vec2(370.0, 800.0));
        ui.titled_panel(right, "Appearance");
        let row = |y| Rect::from_min_size(pos2(right.min.x + 30.0, y), vec2(310.0, 40.0));
        let button = |i: usize, y| {
            Rect::from_min_size(
                pos2(right.min.x + 30.0 + 160.0 * i as f32, y),
                vec2(150.0, 36.0),
            )
        };
        if ui.choice(
            "appearance",
            row(92.0),
            &["Face", "Body", "Persona"],
            &mut self.section,
        ) {
            self.zoom = match self.section {
                1 => 0.0,
                2 => PERSONA_ZOOM,
                _ => 1.0,
            };
            self.show.face.cancel();
            self.still = false;
        }
        if self.section == 2 {
            self.persona(ui, right);
            return;
        }
        let base = self.base(&self.draft.people, self.draft.look.body);
        if self.section == 0 {
            ui.choice(
                "features",
                row(144.0),
                &GROUPS.map(|g| g.0),
                &mut self.face_page,
            );
            face_sliders(ui, &base, right, self.face_page, &mut self.draft.look);
            if ui
                .button(
                    "reset_features",
                    button(0, 484.0),
                    "Reset group",
                    ButtonKind::Normal,
                    true,
                )
                .clicked
            {
                for name in GROUPS[self.face_page].1 {
                    self.draft.look.face.remove(*name);
                }
            }
            if ui
                .button(
                    "random_face",
                    button(1, 484.0),
                    "Random face",
                    ButtonKind::Normal,
                    true,
                )
                .clicked
            {
                self.previous = Some(self.draft.look.clone());
                self.random_face();
            }
            let look = &mut self.draft.look;
            let mut skins = base.palette("skin");
            if let Some(&c) = base.look.colours.get("skin") {
                if !skins.contains(&c) {
                    skins.push(c);
                }
            }
            swatches(ui, right, "Skin", &skins, &mut look.skin_colour, 542.0);
            let tone = if look.skin_tone.abs() < 0.005 {
                "Native".into()
            } else {
                format!("{:+.0}%", look.skin_tone * 100.0)
            };
            ui.slider(
                "tone",
                row(573.0),
                "Skin tone",
                &tone,
                &mut look.skin_tone,
                -1.0..=1.0,
            );
            let people = self.looks.peoples.get(&self.draft.people);
            if let Some(p) = people {
                swatches(
                    ui,
                    right,
                    "Eyes",
                    &p.eye_colours,
                    &mut look.eye_colour,
                    632.0,
                );
            }
            let mut y = 666.0;
            if groom(ui, &base, right, "hair", &mut look.hair, y) {
                y += 36.0;
            }
            if groom(ui, &base, right, "beard", &mut look.beard, y) {
                y += 36.0;
            }
            let colours = hair_colours(&base, people);
            swatches(ui, right, "Dye", &colours, &mut look.hair_colour, y + 8.0);
            self.draft.hair_colour = colours
                .iter()
                .position(|c| Some(*c) == look.hair_colour)
                .unwrap_or_default();
        } else {
            let look = &mut self.draft.look;
            let [lo, hi] = self.rules.character.races[&self.draft.people].height_m;
            let height = format!("{:.2} m", look.height_m);
            ui.slider(
                "height",
                row(148.0),
                "Height",
                &height,
                &mut look.height_m,
                lo..=hi,
            );
            ui.label(
                pos2(right.center().x, 215.0),
                Align2::CENTER_CENTER,
                "Build",
                "caption",
            );
            let mut values = physique::weights(look);
            for (i, (label, preset)) in physique::PRESETS.into_iter().enumerate() {
                let rect = if i == 0 {
                    row(234.0)
                } else {
                    button((i - 1) % 2, 280.0 + 42.0 * ((i - 1) / 2) as f32)
                };
                let kind = if values == preset {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Normal
                };
                if ui.button(("build", i), rect, label, kind, true).clicked {
                    values = preset;
                }
            }
            for (i, word) in ["Shoulders", "Chest", "Waist", "Hips", "Thighs"]
                .iter()
                .enumerate()
            {
                let text = format!("{:+.0}%", values[i] * 100.0);
                ui.slider(
                    ("build_slider", i),
                    row(378.0 + 51.0 * i as f32),
                    word,
                    &text,
                    &mut values[i],
                    -1.0..=1.0,
                );
            }
            physique::set(look, values);
            let card = Rect::from_min_size(pos2(right.min.x + 22.0, 639.0), vec2(326.0, 119.0));
            ui.card("lore", card, false);
            if let Some(p) = self.looks.peoples.get(&self.draft.people) {
                ui.paragraph(card.min + vec2(13.0, 10.0), 300.0, &p.lore, "body");
            }
        }
        if ui
            .button(
                "surprise",
                button(0, 777.0),
                "Surprise me",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            self.previous = Some(self.draft.look.clone());
            self.surprise();
        }
        if ui
            .button(
                "undo_surprise",
                button(1, 777.0),
                "Undo roll",
                ButtonKind::Normal,
                self.previous.is_some(),
            )
            .clicked
        {
            if let Some(mut old) = self.previous.take() {
                old.persona = self.draft.look.persona;
                self.draft.look = old;
                self.draft.hair_colour =
                    hair_colours(&base, self.looks.peoples.get(&self.draft.people))
                        .iter()
                        .position(|c| Some(*c) == self.draft.look.hair_colour)
                        .unwrap_or_default();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portrait_lens_survives_aiming_and_eases_up_to_the_face() {
        let mut world = World::new();
        for height in [0.95, 1.8, 2.8] {
            let mut room = Showroom {
                height,
                ..Default::default()
            };
            room.camera(&mut world, 0.0, 0.0);
            let wide = world.camera().fov_y_degrees();
            room.camera(&mut world, 0.08, 1.0);
            let midway = world.camera().fov_y_degrees();
            room.camera(&mut world, 2.0, 1.0);
            let close = world.camera().fov_y_degrees();
            assert!(wide > midway && midway > close);
            assert!(close < wide / 3.0);
            assert!((world.camera().target().y - 0.12 - 0.895 * height).abs() < 0.001);
        }
    }

    #[test]
    fn short_and_long_beards_have_distinct_names() {
        assert_ne!(groom_name("Beard_S_Full"), groom_name("Beard_L_Full"));
        assert_ne!(groom_name("Beard_S_Curly"), groom_name("Beard_M_Curly"));
    }

    #[test]
    fn groom_label_honors_explicit_label_and_keeps_legacy_names_distinct() {
        let piece = |id: &str, label: Option<&str>| crate::character::HairPiece {
            id: id.into(),
            kind: "beard".into(),
            file: format!("hair/{id}.glb"),
            label: label.map(str::to_string),
        };
        assert_eq!(
            groom_label(&piece("Beard_Dwarf_TwinBraids", Some("Twin braids"))),
            "Twin braids"
        );
        assert_eq!(
            groom_label(&piece("Beard_Noble_VanDyke", Some("Van Dyke"))),
            "Van Dyke"
        );
        assert_eq!(
            groom_label(&piece("Beard_Dwarf_RoyalRinged", Some("Ringed royal"))),
            "Ringed royal"
        );
        assert_eq!(
            groom_label(&piece("Beard_Noble_Tailored", Some("Tailored short"))),
            "Tailored short"
        );
        assert_eq!(groom_label(&piece("Beard_S_Full", None)), "Short full");
        assert_eq!(groom_label(&piece("Beard_L_Full", Some("  "))), "Long full");
    }

    #[test]
    fn showroom_keeps_scene_occlusion_in_both_views() {
        let mut world = World::new();
        let mut room = Showroom::default();
        for setting in [Some(AmbientOcclusion::new(0.7, 0.6).unwrap()), None] {
            world.set_ambient_occlusion(setting);
            for (time, zoom) in [(0.0, 0.0), (1.0, 1.0), (2.0, 0.0)] {
                room.camera(&mut world, time, zoom);
                assert_eq!(world.ambient_occlusion(), setting);
            }
        }
        // The original override ran in Front::frame, outside the camera.
        // Lighting belongs to the scene even while the creator is open.
        for source in [include_str!("../front.rs"), include_str!("../scrying.rs")] {
            assert!(!source.contains("set_ambient_occlusion"));
        }
    }

    #[test]
    fn each_feature_has_one_home() {
        let ids: std::collections::BTreeSet<_> =
            GROUPS.iter().flat_map(|(_, ids)| ids.iter()).collect();
        assert_eq!(ids.len(), 22);
        assert!(GROUPS.iter().all(|(_, ids)| ids.len() <= 6));
        assert_eq!(
            GROUPS.iter().map(|(_, ids)| ids.len()).sum::<usize>(),
            ids.len()
        );
    }
    #[test]
    fn scripted_builds_use_the_same_presets_as_the_controls() {
        assert_eq!(
            Step::preview("elf").unwrap(),
            Step::Preview("elf".into(), None)
        );
        for (name, values) in physique::PRESETS {
            let shot = format!("dwarf:{}", name.to_lowercase());
            assert_eq!(
                Step::preview(&shot).unwrap(),
                Step::Preview("dwarf".into(), Some(values))
            );
        }
        assert!(Step::preview("elf:missing").is_err());
    }
}
