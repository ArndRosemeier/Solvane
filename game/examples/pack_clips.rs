//! Packs the Mixamo clip library (Actors' clip library folder: `index.json`
//! and `clips/*.bin`) into the encrypted file the game ships
//! (`assets/mixamo/clips.pack`, see `solvane_game::cliplib`).
//!
//! `cargo run --release -p solvane_game --example pack_clips -- <library folder> <out.pack>`

use std::path::{Path, PathBuf};

fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(&p, base, out)?;
        } else {
            let rel = p.strip_prefix(base).unwrap();
            let name: Vec<String> = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            let data = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            out.push((name.join("/"), data));
        }
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [lib, out] = args.as_slice() else {
        return Err("usage: pack_clips <library folder> <out.pack>".into());
    };
    let lib = Path::new(lib);
    if !lib.join(solvane_game::cliplib::INDEX).is_file() {
        return Err(format!(
            "{}: no {} here",
            lib.display(),
            solvane_game::cliplib::INDEX
        ));
    }
    let mut files = vec![];
    walk(lib, lib, &mut files)?;
    let pack = solvane_game::cliplib::seal(&files)?;
    std::fs::write(out, &pack).map_err(|e| format!("{out}: {e}"))?;
    let back = solvane_game::cliplib::open_files(&pack)?;
    assert_eq!(back.len(), files.len());
    println!("{} files, {} bytes -> {out}", files.len(), pack.len());
    Ok(())
}
