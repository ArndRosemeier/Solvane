//! The second page of the augment book. The path marked as active always
//! comes from the live host or its mirror, never from the last button click.

use super::{pos2, vec2, Align2, AugmentUi, BookView, ButtonKind, Intent, Rect, SkinUi};
use crate::host::MasteryState;
use solvane_rules::data::MasteryDef;

impl AugmentUi {
    pub(super) fn mastery_page(
        &mut self,
        ui: &SkinUi,
        v: &BookView,
        out: &mut Vec<Intent>,
    ) -> bool {
        let w = ui.size().x;
        let ready = v.mastery.state == MasteryState::Ready;
        let first = v.mastery.current.is_none() && ready;
        let (label, style) = if self.paths {
            ("Back to augments", ButtonKind::Normal)
        } else if first {
            ("Choose mastery", ButtonKind::Primary)
        } else {
            ("Mastery paths", ButtonKind::Normal)
        };
        let switch = Rect::from_center_size(pos2(w - 215., 52.), vec2(228., 46.));
        if ui
            .button("mastery-page", switch, label, style, !self.confirm)
            .clicked
        {
            self.paths = !self.paths;
            self.pet_info.close();
        }
        if !self.paths {
            if let Some(path) = v.mastery.current {
                ui.label(
                    pos2(switch.center().x, 93.),
                    Align2::CENTER_CENTER,
                    &path.name,
                    "small",
                );
            }
            return false;
        }
        let Ok(class) = self.rules.class(v.class) else {
            self.paths = false;
            return false;
        };
        ui.label(
            pos2(60., 52.),
            Align2::LEFT_CENTER,
            "Mastery paths",
            "title",
        );
        let text = v.mastery.state.reason().unwrap_or_else(|| {
            "Choose one path. All its tiers up to your level take effect together.".into()
        });
        ui.label(pos2(62., 92.), Align2::LEFT_CENTER, &text, "body");
        let width = ((w - 96.) / class.masteries.len() as f32).min(488.);
        let left = (w - width * class.masteries.len() as f32) * 0.5;
        for (i, path) in class.masteries.iter().enumerate() {
            let at = pos2(left + width * i as f32 + 7., 132.);
            let panel = Rect::from_min_size(at, vec2(width - 14., 650.));
            if path_card(ui, v, panel, path) {
                out.push(Intent::Mastery(path.id.clone()));
            }
        }
        if v.mastery.state == MasteryState::Meditate {
            let sit = Rect::from_center_size(pos2(w * 0.5, 835.), vec2(240., 46.));
            if ui
                .button("mastery-rest", sit, "Meditate", ButtonKind::Normal, true)
                .clicked
            {
                out.push(Intent::Meditate);
            }
        } else {
            ui.label(
                pos2(w * 0.5, 835.),
                Align2::CENTER_CENTER,
                "Meditate between fights to switch paths for free.",
                "quiet",
            );
        }
        true
    }
}

fn path_card(ui: &SkinUi, v: &BookView, panel: Rect, path: &MasteryDef) -> bool {
    let active = v.mastery.current.is_some_and(|p| p.id == path.id);
    let at = panel.min;
    let x = at.x + 30.;
    let width = panel.width() - 60.;
    let heading = if active { "Active path" } else { "Path" };
    ui.titled_panel(panel, &format!("{heading} · {}", path.role));
    ui.paragraph(pos2(x, at.y + 65.), width, &path.name, "heading");
    for (i, tier) in path.tiers.iter().enumerate() {
        let y = at.y + 138. + i as f32 * 145.;
        let open = tier.level <= v.sheet.level;
        let level = match (active, open) {
            (true, true) => format!("Level {} · active", tier.level),
            (_, false) => format!("Level {} · locked", tier.level),
            _ => format!("Level {}", tier.level),
        };
        ui.label_faded(
            pos2(x, y),
            Align2::LEFT_TOP,
            &level,
            "heading",
            if open { 1. } else { 0.6 },
        );
        ui.paragraph(
            pos2(x, y + 34.),
            width,
            &tier.text,
            if open { "body" } else { "quiet" },
        );
    }
    let button = Rect::from_center_size(
        pos2(panel.center().x, panel.max.y - 52.),
        vec2(width.min(232.), 48.),
    );
    let label = if active {
        "Following"
    } else {
        "Follow this path"
    };
    ui.button(
        ("mastery-path", &path.id),
        button,
        label,
        ButtonKind::Primary,
        !active && v.mastery.state == MasteryState::Ready,
    )
    .clicked
}
