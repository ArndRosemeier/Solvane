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

#[test]
fn ui_clicks_go_through_hit_areas() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut bad = vec![];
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
    for p in files {
        if p.file_name().is_some_and(|n| n == "click_rule.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (n, l) in lines.iter().enumerate() {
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
