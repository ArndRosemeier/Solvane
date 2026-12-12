//! The journal reads the same live standing as the local watch. Only
//! navigation is kept here, so changed reputations and guest updates show up immediately.
use super::*;
use crate::host::Host;
use engine::ui_skin::{Book, InkMark};
use solvane_rules::society::{FactionDef, Guards};

const PER_PAGE: usize = 10;

fn reaction(guards: Guards) -> &'static str {
    match guards {
        Guards::Aid => "Their guards will help you against their enemies.",
        Guards::Ignore => "Their guards will let you pass.",
        Guards::Watch => "Their guards watch you closely but let you pass.",
        Guards::Warn => "Their guards warn you away. Stay close and they will attack.",
        Guards::Attack => "Their guards attack on sight.",
    }
}

pub(super) fn score(value: f32) -> String {
    if value == 0. {
        "0".into()
    } else if value.fract() == 0. {
        format!("{value:+.0}")
    } else {
        format!("{value:+.1}")
    }
}

#[derive(Default)]
pub(super) struct FactionPage {
    pub(super) open: bool,
    selected: usize,
    selected_id: Option<&'static str>,
    lowest_first: bool,
}

impl FactionPage {
    fn page(&self) -> usize {
        self.selected / PER_PAGE
    }

    fn turn(&mut self, forward: bool, count: usize) {
        let next = if forward {
            self.page() + 1
        } else {
            self.page().saturating_sub(1)
        };
        if next != self.page() && next * PER_PAGE < count {
            self.selected = next * PER_PAGE;
        }
    }

    pub(super) fn select(&mut self, rules: &Rules, faction: &str) {
        self.lowest_first = false;
        self.selected_id = None;
        self.selected = rules
            .factions
            .factions
            .iter()
            .position(|f| f.id == faction)
            .unwrap_or_default();
        self.open = true;
    }

    pub(super) fn draw(&mut self, ui: &SkinUi, page: &Book, host: &Host, who: PlayerId, key: &str) {
        let rules = host.rules();
        let mut rows: Vec<_> = rules
            .factions
            .factions
            .iter()
            .map(|f| (f, host.standing_of(who, &f.id)))
            .collect();
        if rows.is_empty() {
            return;
        }
        let l = page.left.min + vec2(56., 44.);
        let w = page.left.width() - 112.;
        ui.ink_label(
            page,
            l,
            Align2::LEFT_TOP,
            &crate::top_bar::titled("Factions", key),
            "ink_title",
            0.,
            0.,
        );
        let sort = Rect::from_min_size(l + vec2(0., 44.), vec2(w, 32.));
        let sort_hit = ui.hit_rect("faction-order", sort);
        if sort_hit.clicked {
            self.lowest_first = !self.lowest_first;
            self.selected = 0;
        }
        if self.lowest_first {
            rows.sort_by(|a, b| a.1.total_cmp(&b.1));
            // A live quest reward can reorder this page while it is open.
            if !sort_hit.clicked {
                if let Some(id) = self.selected_id {
                    self.selected = rows
                        .iter()
                        .position(|(f, _)| f.id == id)
                        .unwrap_or_default();
                }
            }
        }
        let which = if self.lowest_first {
            "Lowest first"
        } else {
            "All factions"
        };
        ui.ink_label(
            page,
            sort.left_center(),
            Align2::LEFT_CENTER,
            which,
            "ink_sub",
            0.05,
            0.,
        );
        ui.ink_label(
            page,
            sort.right_center(),
            Align2::RIGHT_CENTER,
            if self.lowest_first {
                "Reset order"
            } else {
                "Sort by standing"
            },
            if sort_hit.hovered {
                "ink_label"
            } else {
                "ink_note"
            },
            0.05,
            0.,
        );
        ui.ink_rule(page, sort.left_bottom(), sort.right_bottom(), 0.08);
        let y = page.left.max.y - 83.;
        let prev = ui.button(
            "factions-prev",
            Rect::from_min_size(pos2(l.x, y), vec2(114., 37.)),
            "Previous",
            ButtonKind::Normal,
            self.page() > 0,
        );
        let next = ui.button(
            "factions-next",
            Rect::from_min_size(pos2(l.x + w - 114., y), vec2(114., 37.)),
            "Next",
            ButtonKind::Normal,
            (self.page() + 1) * PER_PAGE < rows.len(),
        );
        let wheel = ui.wheel_rect("factions-pages", page.left).wheel.y;
        if prev.clicked || wheel > 0. {
            self.turn(false, rows.len());
        }
        if next.clicked || wheel < 0. {
            self.turn(true, rows.len());
        }
        ui.ink_label(
            page,
            pos2(l.x + w / 2., y + 18.),
            Align2::CENTER_CENTER,
            &format!("{} / {}", self.page() + 1, rows.len().div_ceil(PER_PAGE)),
            "ink_label",
            0.1,
            0.,
        );
        let first = self.page() * PER_PAGE;
        let h = (y - l.y - 94.) / PER_PAGE as f32;
        for (i, (f, value)) in rows.iter().skip(first).take(PER_PAGE).enumerate() {
            let row = Rect::from_min_size(l + vec2(0., 82. + i as f32 * h), vec2(w, h));
            let hit = ui.hit_rect(("standing", &f.id), row);
            if hit.clicked {
                self.selected = first + i;
            }
            let picked = self.selected == first + i;
            let at = row.left_center();
            let start = 0.08 + i as f32 * 0.025;
            if picked {
                ui.ink_mark(page, at + vec2(4., 0.), InkMark::Arrow(90.), start);
            }
            ui.ink_label(
                page,
                at + vec2(23., 0.),
                Align2::LEFT_CENTER,
                &f.name,
                if picked || hit.hovered {
                    "ink_note"
                } else {
                    "ink_body"
                },
                start,
                0.,
            );
            let danger = matches!(rules.tier_of(*value).guards, Guards::Attack | Guards::Warn);
            ui.ink_label(
                page,
                row.right_center(),
                Align2::RIGHT_CENTER,
                &score(*value),
                if danger { "ink_note" } else { "ink_label" },
                start,
                0.,
            );
        }
        let (f, value) = rows[self.selected];
        self.selected_id = Some(&f.id);
        detail(ui, page, rules, f, value);
    }
}

fn detail(ui: &SkinUi, page: &Book, rules: &Rules, f: &FactionDef, value: f32) {
    let r = page.right.min + vec2(54., 44.);
    let w = page.right.width() - 108.;
    let tier = rules.tier_of(value);
    let alliance = rules
        .factions
        .alliances
        .iter()
        .find(|a| a.id == f.alliance)
        .map_or("", |a| a.name.as_str());
    let title = ["ink_title", "ink_region", "ink_place"]
        .into_iter()
        .find(|s| ui.text_width(&f.name, s) <= w)
        .unwrap_or("ink_label");
    let label = |y, text: &str, style: &str| {
        ui.ink_label(
            page,
            r + vec2(0., y),
            Align2::LEFT_TOP,
            text,
            style,
            0.1,
            0.,
        );
    };
    let rule = |y| ui.ink_rule(page, r + vec2(0., y), r + vec2(w, y), 0.1);
    label(0., &f.name, title);
    label(44., alliance, "ink_sub");
    rule(78.);
    label(
        97.,
        &format!("{}   {}", tier.name, score(value)),
        "ink_place",
    );
    ui.ink_text(
        page,
        r + vec2(0., 133.),
        w,
        reaction(tier.guards),
        "ink_body",
        0.12,
    );
    if let Some(next) = rules.factions.tiers.iter().rev().find(|t| t.min > value) {
        label(
            189.,
            &format!("Next standing at {}  ·  {}", score(next.min), next.name),
            "ink_sub",
        );
    } else {
        label(189., "You have reached their highest regard.", "ink_sub");
    }
    rule(227.);
    let mut y = 241.;
    for (heading, ids) in [("Allies", &f.allies), ("Enemies", &f.enemies)] {
        label(y, heading, "ink_label");
        let text = if ids.is_empty() {
            "None known".to_string()
        } else {
            ids.iter()
                .map(|id| rules.faction(id).map_or(id.as_str(), |d| d.name.as_str()))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let (h, _) = ui.ink_text(page, r + vec2(0., y + 29.), w, &text, "ink_body", 0.16);
        y += 46. + h;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn faction_pages_reach_the_last_row_and_stop_at_both_ends() {
        let mut page = FactionPage::default();
        for n in [1, PER_PAGE, PER_PAGE + 1, 47] {
            page.selected = 0;
            for _ in 0..n {
                page.turn(true, n);
            }
            assert_eq!(page.selected, ((n - 1) / PER_PAGE) * PER_PAGE);
            for _ in 0..n {
                page.turn(false, n);
            }
            assert_eq!(page.selected, 0);
        }
        assert_eq!(score(-749.5), "-749.5");
        assert_ne!(reaction(Guards::Watch), reaction(Guards::Warn));
    }
}
