//! The game moves its bodies itself, so a walk or a run has to stay in its
//! place: one that carries the body along jumps back at every round.

use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Three numbers of a list of places, the `i`th.
fn place(file: &mut std::fs::File, doc: &Value, bin: u64, acc: &Value, i: u64) -> [f32; 3] {
    let view = &doc["bufferViews"][acc["bufferView"].as_u64().unwrap() as usize];
    let offset = |v: &Value| v["byteOffset"].as_u64().unwrap_or(0);
    let stride = view["byteStride"].as_u64().unwrap_or(12);
    let at = bin + offset(view) + offset(acc) + i * stride;
    let mut raw = [0; 12];
    file.seek(SeekFrom::Start(at)).unwrap();
    file.read_exact(&mut raw).unwrap();
    [0, 4, 8].map(|k| f32::from_le_bytes(raw[k..k + 4].try_into().unwrap()))
}

/// How far any joint of these clips ends from where it began, with its name.
fn carried(path: &Path, clips: &[String]) -> Vec<(String, f32)> {
    let mut file = std::fs::File::open(path).unwrap();
    let mut head = [0; 20];
    file.read_exact(&mut head).unwrap();
    let long = u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize;
    let mut json = vec![0; long];
    file.read_exact(&mut json).unwrap();
    let doc: Value = serde_json::from_slice(&json).unwrap();
    let bin = 28 + long as u64;
    let mut out = vec![];
    for clip in doc["animations"].as_array().unwrap() {
        let name = clip["name"].as_str().unwrap_or("");
        if !clips.iter().any(|c| c == name) {
            continue;
        }
        for ch in clip["channels"].as_array().unwrap() {
            if ch["target"]["path"] != "translation" {
                continue;
            }
            let sampler = &clip["samplers"][ch["sampler"].as_u64().unwrap() as usize];
            let acc = &doc["accessors"][sampler["output"].as_u64().unwrap() as usize];
            let last = acc["count"].as_u64().unwrap() - 1;
            let [a, b] = [0, last].map(|i| place(&mut file, &doc, bin, acc, i));
            let far = (0..3).map(|k| (b[k] - a[k]).powi(2)).sum::<f32>().sqrt();
            out.push((name.to_string(), far));
        }
    }
    out
}

/// The library's animals; what AssetGenerator makes walks in its place.
fn walks_and_runs() -> BTreeMap<PathBuf, Vec<String>> {
    let mut all: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    let mut add = |file: &Value, clip: &Value| {
        let (Some(file), Some(clip)) = (file.as_str(), clip.as_str()) else {
            return;
        };
        if let Some((_, name)) = file.rsplit_once("wildmesh3d/") {
            let path = solvane_base::repo::assets().join("wildmesh3d").join(name);
            all.entry(path).or_default().push(clip.to_string());
        }
    };
    let data = solvane_base::repo::data();
    let looks: Value = solvane_base::files::read_json(&data.join("looks/creatures.json")).unwrap();
    for model in looks["models"].as_object().unwrap().values() {
        add(&model["file"], &model["clips"]["walk"]);
        add(&model["file"], &model["clips"]["run"]);
    }
    let herds: Value = solvane_base::files::read_json(&data.join("animals.json")).unwrap();
    for stock in herds["stock"].as_object().unwrap().values() {
        add(&stock["file"], &stock["walk"]);
        for coat in stock["coats"].as_array().into_iter().flatten() {
            add(&coat["file"], &stock["walk"]);
        }
    }
    all
}

#[test]
#[ignore = "slow: reads the lists of every animal file (half a second)"]
fn no_walk_or_run_carries_its_body_away() {
    let all = walks_and_runs();
    assert!(all.len() > 20, "{} files", all.len());
    for (path, clips) in all {
        for (clip, far) in carried(&path, &clips) {
            let file = path.display();
            // A paw may set down a little beside; tools/animals/stay.py holds
            // a clip that travels.
            assert!(far < 0.3, "{file}: {clip} ends {far:.2} m from its start");
        }
    }
}
