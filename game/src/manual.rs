//! Open the edition shipped with this game. Never send player data to a website.
use std::path::{Path, PathBuf};
use std::process::Command;

fn page(game: &Path) -> PathBuf {
    game.with_file_name("website").join("manual.html")
}

pub fn check() -> Result<PathBuf, String> {
    let path = page(&crate::game_root());
    for name in [
        "manual.html",
        "manual.js",
        "manual-data.js",
        "callings.js",
        "manual.css",
    ] {
        let file = path.with_file_name(name);
        if !file.is_file() {
            return Err(format!("Missing manual file at {}", file.display()));
        }
    }
    Ok(path)
}

pub fn open() -> Result<(), String> {
    let path = check()?;
    // A native opener takes a single path argument, including any spaces.
    // Avoid a command shell. Do not block a live co-op session on the browser.
    let opener = if cfg!(target_os = "windows") {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = Command::new(opener)
        .arg(&path)
        .spawn()
        .map_err(|e| format!("Could not open the manual ({e}). Open {}", path.display()))?;
    engine::parallel::spawn_background("manual", move || {
        let _ = child.wait();
    })
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[test]
fn manual_lives_beside_the_game_folder_even_in_a_portable_install() {
    let root = Path::new("Player folder").join("current");
    assert_eq!(page(&root.join("game")), root.join("website/manual.html"));
}
