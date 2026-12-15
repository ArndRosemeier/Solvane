//! Saved temperament above, temporary performances below.
use super::*;
use crate::face::{Expression, PREVIEWS};
use solvane_rules::save::Disposition::{self, *};

const MOODS: [(Disposition, &str, &str); 7] = [
    (Balanced, "Balanced", "An easy gaze and a hint of a smile."),
    (Warm, "Warm", "Quick to smile, even at a stranger."),
    (Stoic, "Stoic", "Little gives away what lies within."),
    (Stern, "Stern", "A steady frown and a watchful gaze."),
    (
        Mischievous,
        "Mischievous",
        "One corner of the mouth curls up.",
    ),
    (
        Melancholic,
        "Melancholic",
        "A quiet sadness lingers in the eyes.",
    ),
    (Fierce, "Fierce", "A simmering scowl, quick to flare."),
];

pub(super) fn parse(text: &str) -> Option<(Disposition, Option<Expression>)> {
    let (name, gesture) = text
        .split_once(':')
        .map_or((text, None), |(a, b)| (a, Some(b)));
    let mood = MOODS
        .iter()
        .find(|(_, s, _)| s.eq_ignore_ascii_case(name))?
        .0;
    let expression = match gesture {
        None => None,
        Some(g) => Some(PREVIEWS.iter().find(|(_, s)| s.eq_ignore_ascii_case(g))?.0),
    };
    Some((mood, expression))
}

impl State {
    pub(super) fn persona(&mut self, ui: &SkinUi, right: Rect) {
        let cx = right.center().x;
        let row = |y, h| Rect::from_min_size(pos2(cx - 155., y), vec2(310., h));
        let pair = |i: usize, y: f32| {
            Rect::from_min_size(
                pos2(cx - 155. + 160. * (i % 2) as f32, y + 44. * (i / 2) as f32),
                vec2(150., 39.),
            )
        };
        // Keep the lettering the same size when selected, including the
        // longest names. The standard primary button uses a larger font.
        let button = |id, rect: Rect, label: &str, selected| {
            let kind = if selected {
                ButtonKind::Primary
            } else {
                ButtonKind::Normal
            };
            let hit = ui.button(id, rect, "", kind, true);
            let font = if selected {
                "button_primary_small"
            } else {
                "button"
            };
            let offset = if hit.pressed { 1.5 } else { 0.0 };
            ui.label(
                rect.center() + vec2(0., offset),
                Align2::CENTER_CENTER,
                label,
                font,
            );
            hit
        };
        let persona = &mut self.draft.look.persona;
        let face = &mut self.show.face;

        ui.label(
            pos2(cx, 160.),
            Align2::CENTER_CENTER,
            "Disposition",
            "button_primary_small",
        );
        for (i, (mood, label, _)) in MOODS.into_iter().enumerate() {
            let rect = if i == 0 {
                row(181., 39.)
            } else {
                pair(i - 1, 225.)
            };
            if button(("mood", i), rect, label, mood == persona.disposition).clicked {
                persona.disposition = mood;
                face.cancel();
                self.still = false;
            }
        }
        let (_, _, description) = MOODS.iter().find(|p| p.0 == persona.disposition).unwrap();
        ui.label(pos2(cx, 376.), Align2::CENTER_CENTER, description, "quiet");
        let mut v = f32::from(persona.expressiveness);
        if ui.slider(
            "expressiveness",
            row(398., 40.),
            "Expressiveness",
            &format!("{}%", persona.expressiveness),
            &mut v,
            0.0..=100.0,
        ) {
            persona.expressiveness = v.round() as u8;
            self.still = false;
            face.cancel();
        }
        ui.label(
            pos2(cx, 484.),
            Align2::CENTER_CENTER,
            "Try an expression",
            "button_primary_small",
        );
        ui.label(
            pos2(cx, 510.),
            Align2::CENTER_CENTER,
            "Click to play   ·   Hold to linger",
            "quiet",
        );
        let (mut pressed, mut clicked) = (None, None);
        for (i, (expression, label)) in PREVIEWS.into_iter().enumerate() {
            let hit = button(
                ("expression", i),
                pair(i, 534.),
                label,
                face.active() == Some(expression),
            );
            if hit.pressed {
                pressed = Some(expression);
            }
            if hit.clicked {
                clicked = Some(expression);
            }
        }
        if pressed.is_some() || clicked.is_some() {
            self.still = false;
        }
        face.input(pressed, clicked);
        let mut view = usize::from(self.still);
        if ui.choice(
            "portrait_motion",
            row(771., 40.),
            &["Live", "Still"],
            &mut view,
        ) {
            self.still = view == 1;
            face.cancel();
        }
    }
}

#[test]
fn the_demo_uses_the_same_dispositions_and_expressions_as_the_buttons() {
    for (mood, name, _) in MOODS {
        for (gesture, label) in PREVIEWS {
            let step = Step::preview(&format!("human:{name}:{label}")).unwrap();
            assert_eq!(step, Step::Persona("human".into(), mood, Some(gesture)));
        }
    }
    assert!(Step::preview("human:warm:missing").is_err());
}
