//! Reading the data files and writing what the player keeps.

use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

/// `path` read and parsed as `T`. An error names the file and what was wrong.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("{}: cannot read: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Every `<name>.json` of the folder `dir`, by its name: for data that many
/// people change at once, where each thing has a file of its own.
pub fn read_folder<T: DeserializeOwned>(dir: &Path) -> Result<BTreeMap<String, T>, String> {
    let fail = |e: std::io::Error| format!("{}: cannot list: {e}", dir.display());
    let mut all = BTreeMap::new();
    for entry in std::fs::read_dir(dir).map_err(fail)? {
        let path = entry.map_err(fail)?.path();
        if path.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let name = path.file_stem().and_then(|s| s.to_str());
        let name = name.ok_or_else(|| format!("{}: a name that is no text", path.display()))?;
        all.insert(name.to_owned(), read_json(&path)?);
    }
    if all.is_empty() {
        return Err(format!("{}: no .json file in it", dir.display()));
    }
    Ok(all)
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
