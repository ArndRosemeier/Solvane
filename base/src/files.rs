//! Reading the data files and writing what the player keeps.

use serde::de::DeserializeOwned;
use std::io::Write;
use std::path::{Path, PathBuf};

/// `path` read and parsed as `T`. An error names the file and what was wrong.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("{}: cannot read: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes `text` as the whole of `path` and keeps the last `backups`
/// versions beside it (`x.json.1` is the newest). It is written next to the
/// file, brought to the disk and then renamed, so after a crash or a power
/// cut the old file or the whole new one is there, never half of one.
pub fn write_whole(path: &Path, text: &str, backups: u32) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("Cannot save {}: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(fail)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::File::create(&tmp)
        .and_then(|mut f| {
            f.write_all(text.as_bytes())?;
            f.sync_all()
        })
        .map_err(fail)?;
    let backup = |n: u32| {
        let mut s = path.as_os_str().to_owned();
        s.push(format!(".{n}"));
        PathBuf::from(s)
    };
    if backups > 0 && path.exists() {
        for n in (1..backups).rev() {
            let from = backup(n);
            if from.exists() {
                std::fs::rename(&from, backup(n + 1)).map_err(fail)?;
            }
        }
        std::fs::copy(path, backup(1)).map_err(fail)?;
    }
    std::fs::rename(&tmp, path).map_err(fail)
}
