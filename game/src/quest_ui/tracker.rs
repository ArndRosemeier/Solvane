//! A small glass list below the player and party frames. Only navigation is
//! local. Read every visible objective from the player's current journal.
use super::*;
use crate::field_guide::BADGE_QUEST;
use engine::ui_skin::Glyph;
use pages::Pages;
use solvane_rules::quests::{Active, Lead, QuestDef};

const PER_PAGE: usize = 3;
const HEADER: f32 = 40.;
const TITLE: f32 = 34.;
const GAP: f32 = 4.;
const WITH_DETAIL: f32 = 38.;

/// Reserve each remaining title, arrow and count before spending space on
/// directions. The full journal line stays available on hover.
fn detail_limit(remaining: f32, rows: usize, focused: bool) -> f32 {
    let reserved = (rows - 1) as f32 * (TITLE + GAP);
    (remaining - reserved - WITH_DETAIL).clamp(0., if focused { 78. } else { 40. })
}

impl Pages {
    /// The map and the list share one choice, including before the player
    /// opens the book and after their chosen quest leaves the log.
    pub(super) fn preferred<'a>(&self, log: &'a QuestLog, leads: &[Lead<'a>]) -> Option<&'a str> {
        let active = |id: &str| log.active.get_key_value(id).map(|(id, _)| id.as_str());
        let lead = |id: &str| leads.iter().map(|l| l.quest.id.as_str()).find(|l| *l == id);
        self.tracked
            .as_deref()
            .and_then(|id| active(id).or_else(|| lead(id)))
            .or_else(|| active(BADGE_QUEST))
            .or_else(|| log.active.keys().next().map(String::as_str))
            .or_else(|| leads.first().map(|l| l.quest.id.as_str()))
    }

    pub(super) fn toggle_tracking(&mut self, id: &str) {
        self.tracked = (self.tracked.as_deref() != Some(id)).then(|| id.to_owned());
        self.hud_page = 0;
    }

    fn visible<'a>(&self, log: &'a QuestLog, leads: &'a [Lead<'a>]) -> impl Iterator<Item = &'a str> {
        let first = self.preferred(log, leads);
        first
            .into_iter()
            .chain(
                log.active
                    .keys()
                    .map(String::as_str)
                    .chain(leads.iter().map(|l| l.quest.id.as_str()))
                    .filter(move |id| Some(*id) != first),
            )
            .skip(self.hud_page * PER_PAGE)
            .take(if self.folded { 0 } else { PER_PAGE })
    }

    fn header(&mut self, ui: &SkinUi, rect: Rect, what: &str, count: usize, key: &str) {
        let pages = count.div_ceil(PER_PAGE);
        self.hud_page = self.hud_page.min(pages - 1);
        let hit = ui.hit_rect("active-quests", rect);
        if hit.clicked {
            self.folded = !self.folded;
        }
        ui.glass_panel(rect, [12., 4., 12., 4.]);
        let left = rect.left_center();
        ui.label(
            left + vec2(20., 0.),
            Align2::CENTER_CENTER,
            if self.folded { "+" } else { "−" },
            "field",
        );
        ui.label(
            left + vec2(38., 0.),
            Align2::LEFT_CENTER,
            &format!("{what} · {count}"),
            "name",
        );
        if hit.hovered {
            let action = if self.folded {
                "Show active quests"
            } else {
                "Fold active quests"
            };
            ui.tooltip(
                "tracker-tip",
                rect.right_top() + vec2(12., 0.),
                &Tooltip {
                    title: action,
                    title_color: None,
                    lines: &[(&crate::top_bar::titled("Quest journal", key), "tip")],
                    width: 226.,
                },
            );
        }
        if self.folded || pages == 1 {
            return;
        }
        let centre = rect.right_center() - vec2(55., 0.);
        for (glyph, x, delta, tip) in [
            ("<", -34., pages - 1, "Previous quests"),
            (">", 34., 1, "Next quests"),
        ] {
            let hit = ui.round_button(
                ("tracker-page", glyph),
                centre + vec2(x, 0.),
                13.,
                Glyph::Text(glyph),
                "",
            );
            if hit.clicked {
                self.hud_page = (self.hud_page + delta) % pages;
            }
            if hit.hovered {
                ui.tooltip(
                    ("tracker-tip", glyph),
                    rect.right_top() + vec2(12., 0.),
                    &Tooltip {
                        title: tip,
                        title_color: None,
                        lines: &[],
                        width: 200.,
                    },
                );
            }
        }
        ui.label(
            centre,
            Align2::CENTER_CENTER,
            &format!("{}/{}", self.hud_page + 1, pages),
            "number",
        );
    }
}

impl QuestUi {
    /// HUD only. Like the minimap, it leaves Escape and movement to play.
    pub fn draw_tracker(
        &mut self,
        frame: &Frame,
        book: &QuestBook,
        log: &QuestLog,
        access: Access<'_>,
        compass: &Compass,
        area: Option<Rect>,
    ) {
        self.progress.retain(|n| log.active.contains_key(&n.quest));
        self.tracker_end = area.map_or(0., |a| a.top());
        let leads = self.hud_leads(book, log, access);
        let count = log.active.len() + leads.len();
        if self.open() || count == 0 {
            return;
        }
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, frame.time).design_height(900.);
        self.draw_count(&ui, frame.dt);
        let Some(area) = area else { return };
        let header = Rect::from_min_size(area.min, vec2(area.width(), HEADER));
        let what = if leads.is_empty() { "Active quests" } else { "Quests" };
        self.pages.header(&ui, header, what, count, &self.key);
        let mut at = header.left_bottom() + vec2(0., GAP);
        let rows = (count - self.pages.hud_page * PER_PAGE).min(PER_PAGE);
        let first = self.pages.preferred(log, &leads);
        let mut clicked = None;
        for (i, id) in self.pages.visible(log, &leads).enumerate() {
            let lead = leads.iter().find(|l| l.quest.id == id);
            let line = lead.map_or_else(|| book.journal_line(log, id), |l| Some(self.see(book.person(&l.quest.giver)?)));
            let Some((q, line)) = book.quest(id).zip(line) else {
                continue;
            };
            let pinned = self.pages.tracked.as_deref() == Some(id);
            let focused = first == Some(id);
            let (brief, status, color) = match lead {
                Some(l) => (line.as_str(), leads::due(l), "value"),
                None => objective(q, &log.active[id], &line),
            };
            let stop = compass::next_stop(book, log, lead, id);
            let guide = self.guides.get(id);
            let led = guide.map(|g| format!("{}\n{brief}", g.line()));
            let brief = led.as_deref().unwrap_or(brief);
            let width = area.width() - 28.;
            let limit = detail_limit(area.bottom() - at.y, rows - i, focused);
            let text = (ui.paragraph_height(width, "…", "tip") <= limit)
                .then(|| shorten(brief, |s| ui.paragraph_height(width, s, "tip") <= limit));
            let height = text.as_ref().map_or(TITLE, |s| {
                WITH_DETAIL + ui.paragraph_height(width, s, "tip")
            });
            let rect = Rect::from_min_size(at, vec2(area.width(), height));
            let hit = ui.hit_rect(("tracker-row", id), rect);
            ui.glass_panel(rect, [6.; 4]);
            let pin = at + vec2(19., 17.);
            if focused {
                ui.map_pin(pin, MapPin::Quest, 1.);
            } else {
                ui.pips(pin, 1, usize::from(hit.hovered));
            }
            let mut room = area.width() - 54. - ui.text_width(&status, color);
            let toward = match guide {
                Some(g) => g.bearing(compass.feet, compass.yaw),
                None => stop.and_then(|stop| compass.bearing(stop)),
            };
            if let Some(deg) = toward {
                room -= 28.;
                ui.map_pin(pin + vec2(room + 30., 0.), MapPin::Pointer(deg), 1.);
            }
            let style = if ui.text_width(&q.title, "name") <= room {
                "name"
            } else {
                "stat_value"
            };
            let title = shorten(&q.title, |s| ui.text_width(s, style) <= room);
            ui.label(pin + vec2(16., 0.), Align2::LEFT_CENTER, &title, style);
            ui.label(
                rect.right_top() + vec2(-14., 17.),
                Align2::RIGHT_CENTER,
                &status,
                color,
            );
            if let Some(text) = text {
                ui.paragraph(at + vec2(14., 28.), width, &text, "tip");
            }
            if hit.hovered {
                let action = if pinned {
                    "Click to resume automatic tracking."
                } else {
                    "Click to track this quest."
                };
                ui.tooltip(
                    ("tracker-help", id),
                    rect.right_top() + vec2(12., 0.),
                    &Tooltip {
                        title: &q.title,
                        title_color: None,
                        lines: &[(&line, "tip"), (action, "value")],
                        width: area.width(),
                    },
                );
            }
            if hit.clicked {
                clicked = Some(id);
            }
            at.y = rect.bottom() + GAP;
        }
        self.tracker_end = at.y;
        if let Some(id) = clicked {
            self.pages.toggle_tracking(id);
        }
    }
}

/// Keep counts beside the title so long directions cannot hide progress.
fn objective<'a>(q: &'a QuestDef, a: &Active, line: &'a str) -> (&'a str, String, &'static str) {
    if a.ready(q) {
        (line, "Ready".into(), "good")
    } else if let Some(step) = q.steps.get(a.step).filter(|s| s.count > 1) {
        (&step.text, format!("{}/{}", a.have, step.count), "count")
    } else {
        (line, format!("Lv {}", q.level), "value")
    }
}

/// Find the last whole word that fits, including space for the ellipsis.
pub(super) fn shorten(text: &str, fits: impl Fn(&str) -> bool) -> std::borrow::Cow<'_, str> {
    if fits(text) {
        return text.into();
    }
    let ends: Vec<_> = text
        .match_indices(char::is_whitespace)
        .map(|(at, _)| at)
        .collect();
    let n = ends.partition_point(|&end| fits(&format!("{}…", &text[..end])));
    let end = if n == 0 { 0 } else { ends[n - 1] };
    format!("{}…", &text[..end]).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_quest_titles_fit_between_the_party_and_the_log() {
        use crate::combat_hud::{left_column, party_row};
        for seats in 0..=3 {
            let area = left_column(seats);
            assert!(area.left() > 0. && area.right() < 360. && area.top() > 250.);
            for i in 0..seats {
                assert!(!area.intersects(party_row(i)));
            }
            for count in 1..=PER_PAGE {
                let mut y = area.top() + HEADER;
                for i in 0..count {
                    y += GAP;
                    let limit = detail_limit(area.bottom() - y, count - i, i == 0);
                    if seats == 0 || count == 1 {
                        assert_eq!(limit, if i == 0 { 78. } else { 40. });
                    }
                    y += if limit < 20. {
                        TITLE
                    } else {
                        WITH_DETAIL + limit
                    };
                }
                assert!(y <= area.bottom(), "{seats} seats, {count} rows end at {y}");
            }
        }
    }

    #[test]
    fn tracking_and_folding_share_the_live_log_without_losing_a_page() {
        let mut pages = Pages::default();
        let mut log = QuestLog::default();
        let rows = |p: &Pages, l: &QuestLog| p.visible(l, &[]).map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(pages.preferred(&log, &[]), None);
        for id in ["a", "b", "c", BADGE_QUEST] {
            log.active.insert(id.to_owned(), Active::default());
        }
        assert_eq!(rows(&pages, &log), [BADGE_QUEST, "a", "b"]);
        pages.hud_page = 1;
        assert_eq!(rows(&pages, &log), ["c"]);
        pages.toggle_tracking("c");
        assert_eq!(rows(&pages, &log), ["c", "a", "b"]);
        pages.folded = true;
        assert!(rows(&pages, &log).is_empty());
        assert_eq!(pages.preferred(&log, &[]), Some("c"));
        pages.folded = false;
        pages.toggle_tracking("c");
        assert_eq!(pages.preferred(&log, &[]), Some(BADGE_QUEST));
        pages.toggle_tracking("c");
        log.active.remove("c");
        assert_eq!(rows(&pages, &log), [BADGE_QUEST, "a", "b"]);
        log.active.remove(BADGE_QUEST);
        assert_eq!(pages.preferred(&log, &[]), Some("a"));
    }

    #[test]
    fn a_counted_step_gives_way_to_the_patrol_and_then_the_return_trip() {
        let data = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(data.join("world/veridia/quests.json"), &rules).unwrap();
        let mut log = QuestLog::default();
        let id = "a_runners_boots";
        let q = book.quest(id).unwrap();
        let row = |log: &QuestLog| {
            let line = book.journal_line(log, id).unwrap();
            let (brief, status, _) = objective(q, &log.active[id], &line);
            (brief.to_owned(), status)
        };
        log.active.insert(
            id.into(),
            Active {
                have: 2,
                ..Default::default()
            },
        );
        assert_eq!(row(&log), (q.steps[0].text.clone(), "2/3".into()));
        log.active.get_mut(id).unwrap().step = 1;
        assert_eq!(row(&log).0, q.objectives["flats"].text);
        log.active
            .get_mut(id)
            .unwrap()
            .progress
            .insert("flats".into(), 1);
        assert_eq!(row(&log), (q.back.clone(), "Ready".into()));
    }

    #[test]
    fn short_directions_fit_at_word_boundaries() {
        let fit = |s: &str| s.chars().count() <= 14;
        assert_eq!(shorten("See Rissa.", fit), "See Rissa.");
        assert_eq!(shorten("Visit Néra at the inn.", fit), "Visit Néra at…");
        assert_eq!(shorten("Unbreakableword", fit), "…");
    }
}
