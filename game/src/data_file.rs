//! Reading the game's data files (`data/*.json`, looks, tables): one place
//! for "read it, parse it, and name the file in any error", so every loader
//! fails the same clear way.

use serde::de::DeserializeOwned;
use std::path::Path;

/// `path` read and parsed as `T`; an error names the file and what was wrong.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}
