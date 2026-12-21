//! A private sketch in the journal. Only the local camera can find this
//! landmark. Keeping it off the map's proximity list also keeps a party
//! member walking overhead from finding it for everyone.

use super::*;
use crate::world_map::Charting;
use engine::egui::Pos2;
use engine::ui_skin::Book;

const ID: &str = "underways_broken_parapet";
const TITLE: &str = "One lit window";

const WINDOW: &str = "underways_signal_room";

#[derive(Default, Debug, PartialEq)]
pub(super) struct Sketch {
    open: bool,
    parapet: bool,
    window: bool,
}

impl QuestUi {
    /// Only the local chart can remember a view. The order of the two
    /// observations is free, even for an arrival through the farm well.
    pub fn note_overlook(
        &mut self,
        chart: &mut Charting,
        high: Option<[f32; 2]>,
        low: Option<[f32; 2]>,
    ) -> Option<String> {
        self.sketch.observe(chart, high, low).then(|| {
            let action = if self.sketch.window && self.sketch.parapet {
                "Two views of one tower · Sketch completed"
            } else {
                "Sketch added to your journal"
            };
            format!("{action} ({})", self.key)
        })
    }
}

impl Sketch {
    fn hidden(&self) -> bool {
        !self.parapet && !self.window
    }

    pub(super) fn tab_width(&self) -> f32 {
        if self.hidden() {
            0.
        } else {
            108.
        }
    }

    fn observe(
        &mut self,
        chart: &mut Charting,
        high: Option<[f32; 2]>,
        low: Option<[f32; 2]>,
    ) -> bool {
        let mut fresh = false;
        for (id, seen, at) in [
            (ID, &mut self.parapet, high),
            (WINDOW, &mut self.window, low),
        ] {
            if *seen {
                continue;
            }
            if chart.chart.places.contains(id) {
                *seen = true;
            } else if at.is_some_and(|point| chart.mark_found(id, point, 2.)) {
                *seen = true;
                fresh = true;
            }
        }
        fresh
    }

    pub(super) fn draw(&mut self, ui: &SkinUi, page: &Book, factions: Rect) -> bool {
        if self.hidden() {
            return false;
        }
        let open = self.open;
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
            self.open = !open;
        }
        if !self.open {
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
            if self.window {
                "The keeper’s window"
            } else {
                "Crooked Drains"
            },
            "ink_label",
            0.1,
            0.,
        );
        ui.ink_rule(page, l + vec2(0., 100.), l + vec2(w, 100.), 0.1);
        let (height, _) = ui.ink_text(page, l + vec2(0., 120.), w,
            if self.window {
                "From the signal room I looked back up the shaft. Between the cables, a strip of white marble caught the light. The rail was broken in one place."
            } else { "The white stone at the break in the rail is worn smooth. I leaned over it and saw a tower far below the drains. One window was burning." },
            "ink_body", 0.2);
        ui.ink_text(
            page,
            l + vec2(0., 146. + height),
            w,
            match (self.parapet,self.window) {
                (true,true) => "I laid the two drawings over one another. The gap lines up with the lamp. The keeper has been warning the market all this time.",
                (_,true) => "How do I reach that rail? The keeper says to follow the spoons past the rat court.",
                _ => "I found no stair down. Who keeps a light there?",
            },
            "ink_note",
            0.4,
        );
        let (heading, draw) = if self.window {
            ("Above the signal", reverse as fn(&SkinUi, &Book, Pos2, f32))
        } else {
            (TITLE, tower as fn(&SkinUi, &Book, Pos2, f32))
        };
        ui.ink_label(page, r, Align2::LEFT_TOP, heading, "ink_title", 0., 0.);
        draw(ui, page, r + vec2(0., 80.), page.right.width() - 112.);
        true
    }
}

/// Perspective from inside the arched window. The forged straps and
/// pivot frame the tiny broken rail high between the suspension cables.
fn reverse(ui: &SkinUi, page: &Book, origin: Pos2, width: f32) {
    let scale = width.min(page.right.height() - 176.) / 100.;
    let pen = |path: &[(f32, f32)], weight, color| {
        let points: Vec<_> = path
            .iter()
            .map(|&(x, y)| origin + vec2(x, y) * scale)
            .collect();
        ui.ink_stroke(page, &points, weight, color, None, 0.3, 0.55);
    };
    for side in [-1., 1.] {
        let x = |d| 50. + side * d;
        for r in [38., 43.] {
            pen(
                &[
                    (x(r), 91.),
                    (x(r), 30.),
                    (x(r * 0.8), 14.),
                    (x(r * 0.46), 5.),
                    (50., 2.),
                ],
                2.,
                "ink",
            );
        }
        pen(
            &[(x(38.), 54.), (x(29.), 43.), (x(8.), 35.), (x(3.), 35.)],
            2.,
            "ink",
        );
        pen(&[(x(3.), 32.), (x(19.), 35.), (x(37.), 45.)], 1., "ink");
        for i in 1..=4 {
            let d = i as f32 * 6.;
            let h = 32. + (d - 4.) * 0.22;
            pen(&[(x(d), h + 3.), (x(d), h - 4.)], 1.2, "ink");
            pen(&[(x(d), h - 4.), (x(d + 6.), h - 2.7)], 1.2, "ink");
        }
        for d in [12., 24.] {
            pen(
                &[(x(d), 32. + d * 0.24), (x(d + 3.), 10. + d * 0.27)],
                0.8,
                "ink",
            );
        }
    }
    for i in 0..6 {
        let h = 42. + i as f32 * 7.;
        pen(
            &[(12., h), (28., h - 2.), (28., h + 2.), (12., h + 4.)],
            1.8,
            "ember",
        );
    }
    pen(&[(3., 93.), (34., 89.), (72., 90.), (97., 94.)], 2.5, "ink");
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
        assert!(!sketch.observe(&mut chart, None, None));
        assert!(sketch.hidden());
        assert!(sketch.observe(&mut chart, Some(at), None));
        assert!(!sketch.observe(&mut chart, Some(at), None));
        let mut restored = Charting::new(&map, &data).unwrap();
        restored.load(&chart.save());
        let mut journal = Sketch::default();
        assert!(!journal.observe(&mut restored, None, None));
        assert!(journal.parapet && !journal.open && !journal.window);
        let below = Some([-1551., 3442.]);
        assert!(journal.observe(&mut restored, None, below));
        assert!(journal.window && journal.parapet);
        let mut visitor = Charting::new(&map, &data).unwrap();
        let mut sketch = Sketch::default();
        assert!(sketch.observe(&mut visitor, None, below));
        assert!(!sketch.parapet && sketch.window);
        assert!(sketch.observe(&mut visitor, Some(at), None));
        assert!(!sketch.observe(&mut visitor, None, below));
    }
}
