//! The click rule (Arnd, 2026-12-11: closing the trade window opened the
//! map under it): a click belongs to what is drawn on top and to nothing
//! under it. Every click on the game's UI goes through a skin hit area
//! (`ui.button`, `ui.hit_rect`, `ui.hit_disc`, a widget's `Hit`), which
//! Engine stacks in drawing order; the world only sees `frame.input`,
//! which Engine empties while the UI has the pointer.
//!
//! Reading the mouse buttons straight from egui (`i.pointer.primary_clicked()`)
//! skips that: whatever lies under the pointer sees the click, through any
//! window. This test refuses such a read unless a `// raw pointer: <why>`
//! comment just above says why it is safe (a release that ends our own
//! drag, a right-click only counted on a hovered hit, a click sound).
//!
//! The window rule (Arnd, 2026-12-12: "a modal concept that is used
//! everywhere"): every window, book and question is an Engine
//! `ui.window(Window::..)`, which lays its floor, draws its frame and close
//! button and takes Escape when it is on top. So nothing here lays a floor
//! by hand (`ui.block`) or reads the Escape key itself: the game asks
//! `frame.ui.escape_for_game()`.
//!
//! The page rule (Arnd, 2026-12-27: the ability window "often collides with
//! other UI elements"): a window takes the screen. Engine clears what was
//! drawn before it, so a `ui.dim` just above `ui.window` is lost: the window
//! says how dark it gets (`Window::dim`).


/// egui pointer calls that read a button, whoever is on top.
const RAW: [&str; 14] = [
    "primary_clicked(",
    "secondary_clicked(",
    "middle_clicked(",
    "primary_pressed(",
    "primary_released(",
    "primary_down(",
    "secondary_down(",
    "any_click(",
    "any_pressed(",
    "any_released(",
    "any_down(",
    "button_clicked(",
    "button_pressed(",
    "button_down(",
];

/// What a window does through `ui.window`, never by hand. A hand-made egui
/// layer (`egui::Area`, `egui::Window`) lies outside the skin's input order:
/// it takes clicks over any window, so a text line is `ui.text_field`.
const BY_HAND: [&str; 4] = [".block(", "Key::Escape)", "egui::Area", "egui::Window"];

/// How many lines above a read its `raw pointer:` note may stand.
const NOTE_REACH: usize = 8;

// Four suffixes find every candidate with four scans. Only check the
// full name and nearby comment on matching lines, even in a large source.
const ENDINGS: [&str; 4] = ["_click", "_pressed(", "_released(", "_down("];

fn unguarded(text: &str) -> Vec<usize> {
    let mut bad = vec![];
    for suffix in ENDINGS {
        for (i, _) in text.match_indices(suffix) {
            let start = text[..i].rfind('\n').map_or(0, |p| p + 1);
            let line = text[start..].lines().next().unwrap();
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            if RAW.iter().any(|r| code.contains(r))
                && !line.contains("raw pointer:")
                && !text[..start]
                    .lines()
                    .rev()
                    .take(NOTE_REACH)
                    .any(|l| l.contains("raw pointer:"))
                && !bad.contains(&start)
            {
                bad.push(start);
            }
        }
    }
    bad
}

#[test]
fn suffixes_find_every_raw_call_and_respect_note_distance() {
    for call in RAW {
        let read = format!("ui.{});", call);
        assert_eq!(unguarded(&read), vec![0]);
        assert!(unguarded(&format!("// {read}")).is_empty());
        let note = format!("// raw pointer: own drag{}", "\n".repeat(NOTE_REACH));
        assert!(unguarded(&format!("{note}{read}")).is_empty());
        assert_eq!(unguarded(&format!("{note}\n{read}")).len(), 1);
    }
}

fn sources() -> Vec<std::path::PathBuf> {
    let src = solvane_base::repo::game().join("src");
    let mut files = vec![];
    let mut dirs = vec![src];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                files.push(p);
            }
        }
    }
    assert!(files.len() > 20, "found only {} sources", files.len());
    files
}

#[test]
fn windows_go_through_ui_window() {
    let mut bad = vec![];
    for p in sources() {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == "click_rule.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap();
        // Only the lines with a match (a line by line walk of every source
        // took this test past the 100 ms limit at opt-level 0).
        for r in BY_HAND {
            for (i, _) in text.match_indices(r) {
                let start = text[..i].rfind('\n').map_or(0, |p| p + 1);
                let l = text[start..].lines().next().unwrap_or("");
                let code = l.split("//").next().unwrap_or("");
                let n = text[..start].lines().count() + 1;
                let at = format!("{}:{}: {}", p.display(), n, l.trim());
                if code.contains(r) && !bad.contains(&at) {
                    bad.push(at);
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "a window floor, Escape or an egui layer by hand; use ui.window(Window::titled/book/glass/bare(..)) \
         (its `closed` is the close button or Escape), frame.ui.escape_for_game() and ui.text_field:\n{}",
        bad.join("\n")
    );
}

#[test]
fn a_window_says_itself_how_dark_it_gets_behind_it() {
    let mut bad = vec![];
    for p in sources() {
        let text = std::fs::read_to_string(&p).unwrap();
        for (i, _) in text.match_indices("ui.dim") {
            let near: Vec<&str> = text[i..].lines().take(4).collect();
            if near.iter().any(|l| l.contains(".window(")) && !p.ends_with("click_rule.rs") {
                bad.push(format!("{}:{}", p.display(), text[..i].lines().count()));
            }
        }
    }
    assert!(bad.is_empty(), "dimmed before the window, which clears it; use Window::dim:\n{}", bad.join("\n"));
}

#[test]
fn ui_clicks_go_through_hit_areas() {
    let mut bad = vec![];
    for p in sources() {
        if p.file_name().is_some_and(|n| n == "click_rule.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap();
        for offset in unguarded(&text) {
            let line = text[offset..].lines().next().unwrap();
            let number = text[..offset].lines().count() + 1;
            bad.push(format!("{}:{}: {}", p.display(), number, line.trim()));
        }
    }
    assert!(
        bad.is_empty(),
        "mouse buttons read straight from egui (a window on top would not stop it); \
         use a hit area (ui.hit_rect / ui.hit_disc / a widget's Hit), or explain \
         with `// raw pointer: <why>` above:\n{}",
        bad.join("\n")
    );
}
