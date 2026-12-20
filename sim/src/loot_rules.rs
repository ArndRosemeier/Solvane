//! loot-rules: every rule of item creation, read from the code and the data
//! files, as the JSON the overview page (tools/loot_page/index.html) shows.
//!
//!   cargo run --release -p solvane_sim --bin loot-rules -- --out tools/loot_page/loot-rules.json
//!
//! Options: --data DIR (default: the repo's data/), --out FILE (default: stdout).
//! See systems/LOOT.md, "Tools", for publishing the page.

use solvane_rules::Rules;
use std::path::PathBuf;

fn run() -> Result<(), String> {
    let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    let mut data = root.join("data");
    let mut out = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--data" => data = PathBuf::from(val()?),
            "--out" => out = Some(PathBuf::from(val()?)),
            "--help" | "-h" => {
                println!("see the comment at the top of sim/src/loot_rules.rs");
                return Ok(());
            }
            _ => return Err(format!("unknown option `{a}`")),
        }
    }
    let rules = Rules::load(&data).map_err(|e| e.to_string())?;
    let mut digest = rules.loot_digest().map_err(|e| e.to_string())?;
    let version =
        std::fs::read_to_string(root.join("VERSION")).map_err(|e| format!("VERSION: {e}"))?;
    digest["version"] = serde_json::json!(version.trim());
    let text = serde_json::to_string_pretty(&digest).map_err(|e| e.to_string())?;
    match out {
        Some(path) => {
            std::fs::write(&path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))
        }
        None => {
            println!("{text}");
            Ok(())
        }
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("loot-rules: {e}");
        std::process::exit(1);
    }
}
