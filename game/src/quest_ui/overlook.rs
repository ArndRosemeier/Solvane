//! A private sketch in the journal. Only the local camera can find this
//! landmark. Keeping it off the map's proximity list also keeps a party
//! member walking overhead from finding it for everyone.

use super::*;
use crate::world_map::Charting;
use engine::egui::Pos2;
use engine::ui_skin::Book;

const ID: &str = "underways_broken_parapet";
const TITLE: &str = "One lit window";

#[derive(Default, Debug, PartialEq)]
pub(super) enum Sketch {
    #[default]
    Hidden,
    Closed,
    Open,
}

impl QuestUi {
    /// The chart belongs to this character even on a guest. A host sheet
    /// refresh can replace the guest's kit, but never their chart.
    pub fn note_overlook(&mut self, chart: &mut Charting, at: Option<[f32; 2]>) -> Option<String> {
        self.sketch
            .observe(chart, at)
            .then(|| format!("{TITLE} · Sketch added to your journal ({})", self.key))
    }
}

impl Sketch {
    pub(super) fn tab_width(&self) -> f32 {
        if *self == Self::Hidden {
            0.
        } else {
            108.
        }
    }

    fn observe(&mut self, chart: &mut Charting, at: Option<[f32; 2]>) -> bool {
        if *self != Self::Hidden {
            return false;
        }
        if chart.chart.places.contains(ID) {
            *self = Self::Closed;
            return false;
        }
        if at.is_some_and(|point| chart.mark_found(ID, point, 2.)) {
            *self = Self::Closed;
            return true;
        }
        false
    }

    pub(super) fn draw(&mut self, ui: &SkinUi, page: &Book, factions: Rect) -> bool {
        if *self == Self::Hidden {
            return false;
        }
        let open = *self == Self::Open;
        let tab = Rect::from_min_size(factions.min - vec2(self.tab_width(), 0.), vec2(100., 38.));
        let label = if open { "Quests" } else { "Sketch" };
        let hit = ui.button("journal-sketch", tab, label, ButtonKind::Normal, true);
        if hit.hovered {
            let hint = if open {
                "Return to the quest list"
            } else {
                "View your drawing from the Underways"
            };
            ui.tooltip(
                "sketch-tip",
                tab.right_bottom(),
                &Tooltip {
                    title: label,
                    title_color: None,
                    lines: &[(hint, "quiet")],
                    width: 270.,
                },
            );
        }
        if hit.clicked {
            *self = if open { Self::Closed } else { Self::Open };
        }
        if *self != Self::Open {
            return false;
        }
        let l = page.left.min + vec2(56., 44.);
        let w = page.left.width() - 112.;
        let r = page.right.min + vec2(56., 44.);
        ui.ink_label(page, l, Align2::LEFT_TOP, "Sketch", "ink_title", 0., 0.);
        ui.ink_label(
            page,
            l + vec2(0., 64.),
            Align2::LEFT_TOP,
            "Crooked Drains",
            "ink_label",
            0.1,
            0.,
        );
        ui.ink_rule(page, l + vec2(0., 100.), l + vec2(w, 100.), 0.1);
        let (height, _) = ui.ink_text(page, l + vec2(0., 120.), w,
            "The white stone at the break in the rail is worn smooth. I leaned over it and saw a tower far below the drains. One window was burning.",
            "ink_body", 0.2);
        ui.ink_text(
            page,
            l + vec2(0., 146. + height),
            w,
            "I found no stair down. Who keeps a light there?",
            "ink_note",
            0.4,
        );
        ui.ink_label(page, r, Align2::LEFT_TOP, TITLE, "ink_title", 0., 0.);
        tower(ui, page, r + vec2(0., 80.), page.right.width() - 112.);
        true
    }
}

/// Pen strokes in a square on the right page. The broken foreground
/// frames the spire and the one amber arch on its face.
fn tower(ui: &SkinUi, page: &Book, origin: Pos2, width: f32) {
    let scale = width.min(page.right.height() - 176.) / 100.;
    let pen = |path: &[(f32, f32)], weight, color, start| {
        let points: Vec<_> = path
            .iter()
            .map(|&(x, y)| origin + vec2(x, y) * scale)
            .collect();
        ui.ink_stroke(page, &points, weight, color, None, start, 0.45);
    };
    for side in [-1., 1.] {
        let x = |v| 50. + side * v;
        for i in [0., 2., 5., 9., 12.] {
            let z = x(26. + i);
            pen(
                &[(z, 6. + i), (z - side, 32.), (z, 57. + i)],
                1.,
                "ink_line",
                0.,
            );
        }
        pen(&[(50., 14.), (x(6.), 29.), (x(16.), 45.)], 2.1, "ink", 0.1);
        pen(
            &[(x(13.), 45.), (x(12.), 70.), (x(12.5), 96.)],
            1.8,
            "ink",
            0.2,
        );
        pen(&[(x(9.), 46.), (x(8.5), 87.)], 1., "ink_soft", 0.2);
        pen(
            &[
                (x(49.), 62.),
                (x(23.), 73.),
                (x(17.), 74.),
                (x(20.), 78.),
                (x(15.), 81.),
                (x(18.), 94.),
            ],
            2.4,
            "ink",
            0.3,
        );
        pen(
            &[(x(47.), 68.), (x(33.), 75.), (x(19.), 79.)],
            1.4,
            "ink_soft",
            0.3,
        );
        for i in [0., 3., 6., 9., 12.] {
            pen(
                &[(x(32. + i), 76. - i * 0.4), (x(24. + i), 87.)],
                1.,
                "ink_soft",
                0.4,
            );
        }
    }
    pen(
        &[(50., 7.), (50., 15.), (53., 32.), (56., 45.)],
        1.5,
        "ink",
        0.1,
    );
    for y in [45., 47., 65.] {
        pen(&[(34., y), (52., y + 1.), (66., y)], 2., "ink", 0.2);
    }
    pen(
        &[
            (45., 62.),
            (45., 54.),
            (50., 50.),
            (55., 54.),
            (55., 62.),
            (45., 62.),
        ],
        2.,
        "ink",
        0.45,
    );
    pen(
        &[(47., 60.), (48., 55.), (50., 53.), (52., 55.), (53., 60.)],
        4.,
        "ember",
        0.6,
    );
    pen(&[(50., 56.), (50., 60.)], 5., "ember", 0.6);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_personal_sighting_unlocks_the_sketch_and_it_survives_reload() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let map = solvane_areas::world::WorldMap::load(&data, "veridia").unwrap();
        let mut chart = Charting::new(&map, &data).unwrap();
        let mut sketch = Sketch::default();
        let at = [-1455., 3442.];
        chart.update_found(&[(1, at, 0.)]);
        assert!(!sketch.observe(&mut chart, None));
        assert_eq!(sketch, Sketch::Hidden);
        assert!(sketch.observe(&mut chart, Some(at)));
        assert!(!sketch.observe(&mut chart, Some(at)));
        let mut restored = Charting::new(&map, &data).unwrap();
        restored.load(&chart.save());
        let mut journal = Sketch::default();
        assert!(!journal.observe(&mut restored, None));
        assert_eq!(journal, Sketch::Closed);
    }
}
