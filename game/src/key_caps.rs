//! Keys in the words that name them. A line carries its keys in brackets
//! (`Hold [W] to move.`) and draws each as a small key, so the eye finds
//! what to press before it has read the sentence.
use engine::egui::{vec2, Align2, Pos2, Rect};
use engine::prelude::*;

/// The key as a line carries it.
pub fn cap(key: Key) -> String {
    format!("[{}]", crate::top_bar::key_name(key))
}

/// The line cut into words and keys, in order: (text, is it a key).
fn pieces(line: &str) -> Vec<(&str, bool)> {
    let mut out = vec![];
    let mut rest = line;
    // A bound bracket key reads `[[]` or `[]]`: look for the end after one character.
    while let Some((open, close)) = rest.find('[').and_then(|a| {
        let from = a + 1 + rest[a + 1..].chars().next()?.len_utf8();
        Some((a, from + rest[from..].find(']')?))
    }) {
        if open > 0 {
            out.push((&rest[..open], false));
        }
        out.push((&rest[open + 1..close], true));
        rest = &rest[close + 1..];
    }
    if !rest.is_empty() {
        out.push((rest, false));
    }
    out
}

const PAD: f32 = 7.;
const HEIGHT: f32 = 20.;

/// How wide a piece is drawn, with the gap beside a key.
fn width(ui: &SkinUi, (text, key): (&str, bool), style: &str) -> f32 {
    let w = ui.text_width(text, style);
    if key { (w + 2. * PAD).max(HEIGHT) + 2. } else { w }
}

/// Draws `line` from its left end `at` (middle of its height).
pub fn draw(ui: &SkinUi, at: Pos2, line: &str, style: &str) {
    let mut x = at.x;
    for piece @ (text, key) in pieces(line) {
        let w = width(ui, piece, style);
        if key {
            let from = Pos2::new(x + 1., at.y - HEIGHT * 0.5);
            let rect = Rect::from_min_size(from, vec2(w - 2., HEIGHT));
            ui.glass_panel(rect, [4.; 4]);
            let gold = ui.skin().color("brass_hi");
            ui.label_colored(rect.center(), Align2::CENTER_CENTER, text, style, gold);
        } else {
            ui.label(Pos2::new(x, at.y), Align2::LEFT_CENTER, text, style);
        }
        x += w;
    }
}

/// What `key` (its name) does to the thing in reach, over the action bar:
/// the one prompt for people, desks, vaults, shops and things to inspect.
pub fn prompt(ui: &SkinUi, key: &str, action: &str) {
    line(ui, &format!("[{key}]  {action}"));
}

/// A line in the place of a prompt, where there is nothing to press: what one reads there.
pub fn line(ui: &SkinUi, line: &str) {
    if ui.page_open() {
        return; // a window has the screen, and the key is its own
    }
    let wide: f32 = pieces(line).into_iter().map(|p| width(ui, p, "tip")).sum();
    let size = ui.size();
    draw(ui, Pos2::new((size.x - wide) * 0.5, size.y - 190.), line, "tip");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_splits_into_words_and_keys_and_keeps_bracket_keys() {
        assert_eq!(
            pieces("Hold [W] or [S]."),
            [("Hold ", false), ("W", true), (" or ", false), ("S", true), (".", false)]
        );
        assert_eq!(pieces("Press [[] now"), [("Press ", false), ("[", true), (" now", false)]);
        assert_eq!(pieces("Press []]"), [("Press ", false), ("]", true)]);
        assert_eq!(pieces("No key [here"), [("No key [here", false)]);
        assert_eq!(pieces(&cap(Key::W)), [("W", true)]);
    }
}
