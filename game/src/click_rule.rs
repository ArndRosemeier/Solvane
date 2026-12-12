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

use std::path::Path;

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

/// What a window does through `ui.window`, never by hand.
const BY_HAND: [&str; 2] = [".block(", "Key::Escape)"];

/// Files of another owner, moved over by them (neon's pockets: Solvane issue 253).
const NOT_YET: [&str; 1] = ["pockets.rs"];

/// How many lines above a read its `raw pointer:` note may stand.
const NOTE_REACH: usize = 8;

/// Whether `code` calls one of [`RAW`]. Looks only where a call opens (each
/// `(`), so the whole source is scanned once: this test must stay under
/// 100 ms in CI's unoptimised build.
fn reads_a_button(code: &str) -> bool {
    code.match_indices('(').any(|(at, _)| {
        let before = &code[..=at];
        RAW.iter().any(|r| before.ends_with(r))
    })
}

fn sources() -> Vec<std::path::PathBuf> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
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
        if name == "click_rule.rs" || NOT_YET.contains(&name) {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap();
        if !BY_HAND.iter().any(|r| text.contains(r)) {
            continue;
        }
        for (n, l) in text.lines().enumerate() {
            let code = l.split("//").next().unwrap_or("");
            if BY_HAND.iter().any(|r| code.contains(r)) {
                bad.push(format!("{}:{}: {}", p.display(), n + 1, l.trim()));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "a window floor or Escape by hand; use ui.window(Window::titled/book/glass/bare(..)) \
         (its `closed` is the close button or Escape) and frame.ui.escape_for_game():\n{}",
        bad.join("\n")
    );
}

#[test]
fn ui_clicks_go_through_hit_areas() {
    let mut bad = vec![];
    for p in sources() {
        if p.file_name().is_some_and(|n| n == "click_rule.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap();
        // Search the whole text for each call (fast), then look at its line.
        let mut hits: Vec<usize> = RAW
            .iter()
            .flat_map(|r| text.match_indices(r).map(|(i, _)| i))
            .collect();
        if hits.is_empty() {
            continue;
        }
        hits.sort_unstable();
        let lines: Vec<&str> = text.lines().collect();
        let mut starts = vec![0usize];
        starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
        let mut last = usize::MAX;
        for at in hits {
            let n = starts.partition_point(|s| *s <= at) - 1;
            if n == last {
                continue;
            }
            last = n;
            let l = lines[n];
            let code = l.split("//").next().unwrap_or("");
            if !reads_a_button(code) {
                continue;
            }
            let noted = lines[n.saturating_sub(NOTE_REACH)..=n]
                .iter()
                .any(|l| l.contains("raw pointer:"));
            if !noted {
                bad.push(format!("{}:{}: {}", p.display(), n + 1, l.trim()));
            }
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
