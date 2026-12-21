//! The screenshot keys: F10 takes the window as it is, Shift+F10 the world
//! alone (no HUD, windows, names over heads or floating numbers). The
//! pictures go to `Pictures/Solvane` (`SOLVANE_SCREENSHOTS` names another
//! folder) as `solvane-0001.png`, `solvane-0002.png`, ... Engine writes them
//! on a background thread, so a shot costs the frame only the GPU's copy.
//! A camera shutter sounds (`ui.shutter` in data/sounds.json), and a notice
//! over everything else says where each picture went, or why it failed.

use crate::sounds::UiSound;
use engine::egui::{self, pos2};
use engine::prelude::*;
use std::path::{Path, PathBuf};

/// How long the notice stays (seconds).
const NOTE_S: f32 = 4.0;

/// The screenshot keys and the notice after each picture.
pub struct Screenshots {
    folder: Option<PathBuf>,
    /// The number of the last picture in the folder (read once, at the first shot).
    last: Option<u32>,
    /// What the last picture came to (title, detail), and when it was told.
    note: Option<(String, String, f32)>,
    /// The shutter sound, decoded on a background thread at start.
    shutter: UiSound,
}

impl Screenshots {
    /// Starts decoding the shutter sound (the game folder is `root`).
    pub fn new(root: &Path) -> EngineResult<Self> {
        Ok(Screenshots {
            folder: None,
            last: None,
            note: None,
            shutter: UiSound::start(root, "shutter")?,
        })
    }

    /// Every frame, on the title, the front end and in play: take a shot on
    /// F10 or Shift+F10, show how the last one went.
    pub fn frame(&mut self, world: &mut World, frame: &Frame, skin: &UiSkin) -> EngineResult<()> {
        self.shutter.poll()?;
        if let Some(shift) = f10_pressed(frame) {
            let path = self.next_path();
            let shot = Screenshot::new(&path).in_background();
            world.take_screenshot(if shift { shot.without_ui() } else { shot });
            // The middle of its pitch range: every shot sounds the same.
            self.shutter.play(world, 1.0, 0.5);
        }
        for written in world.take_written_screenshots() {
            self.note = Some(match written {
                Ok(path) => (
                    "Screenshot saved".into(),
                    path.display().to_string(),
                    frame.time,
                ),
                Err(error) => {
                    crate::glog!("solvane: screenshot failed: {error}");
                    ("Screenshot failed".into(), error.to_string(), frame.time)
                }
            });
        }
        if let Some((title, detail, at)) = &self.note {
            let age = frame.time - at;
            if age < NOTE_S {
                // Above every window and the HUD, whatever is drawn after it.
                let ui = frame.ui.skin(skin, frame.time).design_height(900.0);
                let top = ui.above();
                top.notice(pos2(ui.size().x * 0.5, 130.0), title, detail, age, NOTE_S);
            } else {
                self.note = None;
            }
        }
        Ok(())
    }

    /// The next free `solvane-NNNN.png` in the screenshot folder.
    fn next_path(&mut self) -> PathBuf {
        let folder = self.folder.get_or_insert_with(folder).clone();
        let n = *self.last.get_or_insert_with(|| highest_number(&folder)) + 1;
        self.last = Some(n);
        folder.join(file_name(n))
    }
}

/// F10 pressed this frame: `Some(shift held with it)`. Shift is read from
/// the key's own event, so a quick Shift+F10 inside one frame still counts.
fn f10_pressed(frame: &Frame) -> Option<bool> {
    frame.ui.ctx().input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Key {
                key: egui::Key::F10,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } => Some(modifiers.shift),
            _ => None,
        })
    })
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
