//! The screenshot keys: F10 takes the window as it is, Shift+F10 the world
//! alone (no HUD, windows, names over heads or floating numbers). The
//! pictures go to `Pictures/Solvane` (`SOLVANE_SCREENSHOTS` names another
//! folder) as `solvane-0001.png`, `solvane-0002.png`, ... Engine writes them
//! on a background thread, so a shot costs the frame only the GPU's copy.
//! A short note says where each one went, or why it failed.

use engine::egui::{self, pos2};
use engine::prelude::*;
use std::path::{Path, PathBuf};

/// How long the note under the top of the screen stays (seconds).
const NOTE_S: f32 = 4.0;

/// The screenshot keys and the note after each picture.
#[derive(Default)]
pub struct Screenshots {
    folder: Option<PathBuf>,
    /// The number of the last picture in the folder (read once, at the first shot).
    last: Option<u32>,
    /// What the last picture came to, and when it was told.
    note: Option<(String, f32)>,
}

impl Screenshots {
    /// Every frame, on the title, the front end and in play: take a shot on
    /// F10 or Shift+F10, show how the last one went.
    pub fn frame(&mut self, world: &mut World, frame: &Frame, skin: &UiSkin) {
        let (pressed, shift) = frame
            .ui
            .ctx()
            .input(|i| (i.key_pressed(egui::Key::F10), i.modifiers.shift));
        if pressed {
            let path = self.next_path();
            let shot = Screenshot::new(&path).in_background();
            world.take_screenshot(if shift { shot.without_ui() } else { shot });
        }
        for written in world.take_written_screenshots() {
            let text = match written {
                Ok(path) => format!("Screenshot saved: {}", path.display()),
                Err(error) => {
                    crate::glog!("solvane: screenshot failed: {error}");
                    format!("Screenshot failed: {error}")
                }
            };
            self.note = Some((text, frame.time));
        }
        if let Some((text, at)) = &self.note {
            let age = frame.time - at;
            if age < NOTE_S {
                let ui = frame.ui.skin(skin, frame.time).design_height(900.0);
                ui.toast(pos2(ui.size().x * 0.5, 120.0), text, age);
            } else {
                self.note = None;
            }
        }
    }

    /// The next free `solvane-NNNN.png` in the screenshot folder.
    fn next_path(&mut self) -> PathBuf {
        let folder = self.folder.get_or_insert_with(folder).clone();
        let n = *self.last.get_or_insert_with(|| highest_number(&folder)) + 1;
        self.last = Some(n);
        folder.join(file_name(n))
    }
}

/// `SOLVANE_SCREENSHOTS`, else the user's Pictures folder, `Solvane` in it.
pub fn folder() -> PathBuf {
    if let Some(p) = std::env::var_os("SOLVANE_SCREENSHOTS").filter(|p| !p.is_empty()) {
        return PathBuf::from(p);
    }
    if let Some(p) = std::env::var_os("XDG_PICTURES_DIR").filter(|p| !p.is_empty()) {
        return PathBuf::from(p).join("Solvane");
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .filter(|p| !p.is_empty())
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    home.join("Pictures").join("Solvane")
}

fn file_name(n: u32) -> String {
    format!("solvane-{n:04}.png")
}

/// The number of a picture's file name, if it is one of ours.
fn number_of(name: &str) -> Option<u32> {
    name.strip_prefix("solvane-")?
        .strip_suffix(".png")?
        .parse()
        .ok()
}

/// The highest picture number already in `folder` (0 if none, or no folder yet).
fn highest_number(folder: &Path) -> u32 {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return 0;
    };
    entries
        .filter_map(|e| number_of(&e.ok()?.file_name().to_string_lossy()))
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_count_on_from_the_highest_number_in_the_folder() {
        assert_eq!(number_of(&file_name(7)), Some(7));
        assert_eq!(number_of(&file_name(12345)), Some(12345));
        assert_eq!(number_of("solvane-0007.jpg"), None);
        assert_eq!(number_of("holiday.png"), None);
        assert_eq!(number_of("solvane-.png"), None);
        assert_eq!(highest_number(Path::new("/no/such/folder/for/shots")), 0);
    }
}
