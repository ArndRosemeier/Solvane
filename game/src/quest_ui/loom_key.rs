//! The Loom-Key's page in the journal: the key drawn in its four parts, each
//! inked in once its piece is found, and what is known of where the others
//! lie (`endgame.json` seals and their leads).

use super::*;
use engine::ui_skin::Book;
use solvane_rules::endgame::SealDef;

const NUMERALS: [&str; 4] = ["I", "II", "III", "IV"];
const FOUND: &str = "In your keeping.";
const WHOLE: &str = "Forged. It is one key again.";
const UNKNOWN: &str = "Nobody has found out yet where this one lies.";

/// The page is there from the first step of the story, or from the first
/// piece, whoever found that one without a word from Tivik.
fn known(rules: &Rules, book: &QuestBook, log: &QuestLog) -> bool {
    !log.seals.is_empty() || book.begun(log, &rules.endgame.access.story)
}

/// What the page says of one piece.
fn word<'a>(seal: &'a SealDef, book: &QuestBook, log: &QuestLog) -> &'a str {
    if log.seals.contains(&seal.id) {
        return FOUND;
    }
    let lead = seal.lead.as_ref().filter(|l| book.begun(log, &l.quest));
    lead.map_or(UNKNOWN, |l| &l.text)
}

/// How far the key is, under its name.
fn state(rules: &Rules, log: &QuestLog) -> String {
    let access = &rules.endgame.access;
    if log.done.contains(&access.forged_by) {
        return WHOLE.into();
    }
    let have = access
        .seals
        .iter()
        .filter(|s| log.seals.contains(&s.id))
        .count();
    format!("{have} of {} pieces", access.seals.len())
}

impl QuestUi {
    /// The tab, and the page when it is open (then the quests are not drawn).
    pub(super) fn key_page(
        &mut self,
        ui: &SkinUi,
        page: &Book,
        factions: Rect,
        book: &QuestBook,
        log: &QuestLog,
    ) -> bool {
        if !known(self.rules, book, log) {
            self.key_open = false;
            return false;
        }
        let full = Rect::from_min_size(factions.min + vec2(0., 44.), vec2(factions.width(), 36.));
        if self.key_open {
            if ui
                .button("journal-key", full, "Quests", ButtonKind::Normal, true)
                .clicked
            {
                self.key_open = false;
            }
        } else {
            let tab = Rect::from_min_size(full.min - vec2(46., 0.), vec2(38., 36.));
            let hit = ui.button("journal-key", tab, "", ButtonKind::Normal, true);
            icon(ui, page, tab);
            if hit.hovered {
                let tip = Tooltip {
                    title: "The Loom-Key",
                    title_color: None,
                    lines: &[("See which pieces you have", "quiet")],
                    width: 240.,
                };
                ui.tooltip("key-tip", tab.right_bottom(), &tip);
            }
            self.key_open = hit.clicked;
            return false;
        }
        let seals = &self.rules.endgame.access.seals;
        let l = page.left.min + vec2(56., 44.);
        let w = page.left.width() - 112.;
        ui.ink_label(
            page,
            l,
            Align2::LEFT_TOP,
            "The Loom-Key",
            "ink_region",
            0.,
            0.,
        );
        ui.ink_label(
            page,
            l + vec2(0., 48.),
            Align2::LEFT_TOP,
            &state(self.rules, log),
            "ink_sub",
            0.1,
            0.,
        );
        let mut y = 100.;
        for (seal, numeral) in seals.iter().zip(NUMERALS) {
            let at = l + vec2(0., y);
            ui.ink_rule(page, at, at + vec2(w, 0.), 0.15);
            ui.ink_label(
                page,
                at + vec2(0., 12.),
                Align2::LEFT_TOP,
                numeral,
                "ink_label",
                0.15,
                0.,
            );
            ui.ink_label(
                page,
                at + vec2(44., 12.),
                Align2::LEFT_TOP,
                &seal.name,
                "ink_label",
                0.15,
                0.,
            );
            let (h, _) = ui.ink_text(
                page,
                at + vec2(44., 44.),
                w - 44.,
                word(seal, book, log),
                "ink_note",
                0.25,
            );
            y += 44. + h + 16.;
        }
        let r = page.right.shrink2(vec2(56., 18.));
        draw_key(ui, page, r, seals, log);
        true
    }
}

fn icon(ui: &SkinUi, page: &Book, tab: Rect) {
    let c = tab.center();
    let ring: Vec<_> = circle((-7., 0.), 5.)
        .into_iter()
        .map(|(x, y)| c + vec2(x, y))
        .collect();
    let line = |a: (f32, f32), b: (f32, f32)| {
        ui.ink_stroke(
            page,
            &[c + vec2(a.0, a.1), c + vec2(b.0, b.1)],
            2.,
            "brass_hi",
            None,
            0.,
            0.1,
        );
    };
    ui.ink_stroke(page, &ring, 2., "brass_hi", None, 0., 0.1);
    line((-2., 0.), (13., 0.));
    line((8., 0.), (8., 5.));
    line((12., 0.), (12., 6.));
}

fn circle(at: (f32, f32), r: f32) -> Vec<(f32, f32)> {
    (0..=20)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 20.;
            (at.0 + r * a.sin(), at.1 - r * a.cos())
        })
        .collect()
}

/// The picture of a piece, or of the whole key as a faint `trace`. All are cut
/// from one sheet (`calibration/journal/cut_key.py`), so they lie on each other.
fn picture(piece: &str) -> String {
    format!("img/loom_key/{piece}.webp")
}

/// Width of the sheet over its height.
const SHEET: f32 = 262. / 1142.;
/// How far down the sheet each piece's numeral stands, from the first seal to the last.
const NUMERAL_AT: [f32; 4] = [0.88, 0.63, 0.38, 0.17];

/// The whole key as a trace, and over it in ink the pieces found.
fn draw_key(ui: &SkinUi, page: &Book, r: Rect, seals: &[SealDef], log: &QuestLog) {
    let sheet = Rect::from_center_size(r.center(), vec2(r.height() * SHEET, r.height()));
    ui.ink_image(page, sheet, &picture("trace"), 0.1, 0.8);
    for ((seal, numeral), down) in seals.iter().zip(NUMERALS).zip(NUMERAL_AT) {
        let has = log.seals.contains(&seal.id);
        if has {
            ui.ink_image(page, sheet, &picture(&seal.id), 0.6, 1.2);
        }
        let at = pos2(sheet.min.x - 36., sheet.min.y + sheet.height() * down);
        ui.ink_label(
            page,
            at,
            Align2::CENTER_CENTER,
            numeral,
            if has { "ink_label" } else { "ink_note" },
            0.4,
            0.,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_is_unknown_until_its_quest_and_kept_once_earned() {
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(
            solvane_base::repo::data().join("world/veridia/quests.json"),
            rules,
        )
        .unwrap();
        let seals = &rules.endgame.access.seals;
        assert_eq!(seals.len(), NUMERALS.len());
        for piece in seals.iter().map(|s| s.id.as_str()).chain(["trace"]) {
            assert!(
                crate::game_root().join("ui").join(picture(piece)).is_file(),
                "no picture of {piece}"
            );
        }
        let mut log = QuestLog::default();
        assert!(!known(rules, &book, &log));
        assert!(seals.iter().all(|s| word(s, &book, &log) == UNKNOWN));
        book.accept(&mut log, &rules.endgame.access.story, 60)
            .unwrap();
        assert!(known(rules, &book, &log));
        let forge = &seals[0];
        let lead = forge.lead.as_ref().unwrap();
        log.done.insert(lead.quest.clone());
        assert_eq!(word(forge, &book, &log), lead.text);
        // Somebody who beat him without a word from Tivik has the page too.
        let mut stray = QuestLog::default();
        book.on_seal(&mut stray, &forge.id);
        assert!(known(rules, &book, &stray));
        assert_eq!(word(forge, &book, &stray), FOUND);
        assert_eq!(state(rules, &stray), "1 of 4 pieces");
        stray.done.insert(rules.endgame.access.forged_by.clone());
        assert_eq!(state(rules, &stray), WHOLE);
    }
}
