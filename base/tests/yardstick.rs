//! A piece of work that never changes. `tools/fast_tests.py` times it to learn how much slower than
//! an agent's cloud machine the one it runs on is, and judges the times of all other tests by that.
//! Who changes this work measures `YARDSTICK_S` there anew.

use std::collections::BTreeMap;

#[test]
fn a_piece_of_work_that_never_changes() {
    // What the game's own tests spend their time on: data read, kept under names and copied, and sums.
    let rows: BTreeMap<String, Vec<f32>> = (0..1500).map(|i| (format!("row_{:04}", i * 7919 % 1500), vec![i as f32 * 0.5; 12])).collect();
    let text = serde_json::to_string(&rows).unwrap();
    let back: BTreeMap<String, Vec<f32>> = serde_json::from_str(&text).unwrap();
    let copies = vec![back.clone(); 4];
    let sum: f32 = copies.iter().flat_map(|c| c.values()).flatten().map(|v| (v * 0.01).sin().abs().sqrt()).sum();
    assert!(back == rows && sum > 0.);
}
