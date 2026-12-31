//! Every dungeon as its walkers know it (`nav/caves.rs`): from each room to each other one.
//! `DUNGEON=<id>` surveys one alone.
use super::{furnish, DungeonLooks, DungeonProps, PreparedCave};
use crate::nav::caves::{Cave, CaveMap, Caves};
use crate::nav::caves::tests::rim;
use crate::nav::CaveStore;
use solvane_areas::dungeon::{PieceKind, Warren};
use solvane_base::flat;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Instant;

/// The rooms one gets to from no other, out of which one gets nowhere or in which nobody stands,
/// with the reason. One that is not here fails, and so does one that is here and can be reached.
/// `<room> > <room>`: a walk that sticks on the way, where the host's own help has to do
/// (`host_snag.rs`: who gets nowhere slips past).
const APART: &str = include_str!("apart.json");

/// How tall the walker is, as the standalone server has it (m).
const TALL_M: f32 = crate::standalone::TALL_M;

struct Room<'a> {
    id: &'a str,
    at: [f32; 3],
}

fn rooms(w: &Warren) -> impl Iterator<Item = Room<'_>> {
    w.file().pieces.iter().filter_map(|p| match &p.kind {
        PieceKind::Chamber { at, .. } => Some(Room { id: &p.id, at: *at }),
        _ => None,
    })
}

/// Walks by the maps, a quarter of a metre a time: whether it comes to `goal`.
fn walks(caves: &mut Caves, rests: &dyn Fn([f32; 3]) -> [f32; 3], from: [f32; 3], goal: [f32; 3], most_m: f32) -> Result<(), String> {
    let (mut at, mut far) = (from, 0.);
    caves.clear(1);
    while far < most_m {
        let to = caves.steer(1, at, goal, goal).ok_or_else(|| format!("off the map at {at:.1?}"))?;
        let d = flat::dist(at, to);
        if d < 0.05 {
            return if flat::dist(at, goal) < 1. { Ok(()) } else { Err(format!("stands still at {at:.1?}")) };
        }
        let s = (0.25 / d).min(1.);
        at = rests([at[0] + (to[0] - at[0]) * s, at[1], at[2] + (to[2] - at[2]) * s]);
        far += d * s;
    }
    Err(format!("still under way at {at:.1?} after {most_m} m"))
}

#[test]
#[ignore = "slow: furnishes every dungeon and walks from each room of it to each other"]
fn a_mob_gets_from_every_room_to_every_other() {
    let only = crate::faults::Only::whole("DUNGEON");
    let data = solvane_base::repo::data();
    let apart: BTreeMap<String, BTreeMap<String, String>> = serde_json::from_str(APART).unwrap();
    let land = crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
    let mut wrong = vec![];
    let (mut all_ms, mut all_bytes) = (0, 0);
    for w in land.dungeons.iter().filter(|w| only.wants(w.id())) {
        let looks = DungeonLooks::for_warren(&data.join("looks/dungeons"), w).unwrap();
        let props = DungeonProps::load(&looks, &solvane_base::repo::game().join("assets/props")).unwrap();
        let cave = PreparedCave::prepare(w, &looks, &|x, z| land.drawn_height(x, z), &Default::default()).unwrap();
        let stops = furnish::stops_of(w, &cave, &props);
        let began = Instant::now();
        let map = Arc::new(CaveMap::of(w, &|x, z| land.drawn_height(x, z), stops));
        let (cells, bytes) = map.size();
        let ms = began.elapsed().as_millis();
        (all_ms, all_bytes) = (all_ms + ms, all_bytes + bytes);
        let live = Cave::new(map.clone());
        let store = Arc::new(CaveStore::new(1));
        store.put(0, map.clone());
        let mut caves = Caves::default();
        caves.share(store);
        let known = apart.get(w.id()).cloned().unwrap_or_default();
        let (mut stands, mut lost) = (vec![], BTreeSet::new());
        for r in rooms(w) {
            // (A table or a statue may stand in the middle of it, or water.)
            match map.near([r.at[0], r.at[1] + 0.5, r.at[2]], 20).or_else(|| map.over(r.at)) {
                Some(cell) => stands.push((r.id, cell)),
                None if known.contains_key(r.id) => {}
                None => wrong.push(format!("{}: nobody stands in {}", w.id(), r.id)),
            }
        }
        let (mut longest, mut slowest, mut walked) = (0f32, 0, 0);
        // How many rooms each gets to and is got to from.
        let mut met: BTreeMap<&str, [usize; 2]> = stands.iter().map(|s| (s.0, [0; 2])).collect();
        for (i, &(from, a)) in stands.iter().enumerate() {
            for (j, &(to, b)) in stands.iter().enumerate().filter(|(j, _)| *j != i) {
                let began = Instant::now();
                let way = live.way(a, b);
                slowest = slowest.max(began.elapsed().as_micros());
                let Some(way) = way else {
                    lost.insert((from, to));
                    continue;
                };
                met.get_mut(from).unwrap()[0] += 1;
                met.get_mut(to).unwrap()[1] += 1;
                longest = longest.max(way.m);
                // Every room is walked out of and into, not every pair.
                if (i + 1) % stands.len() == j || (j + 1) % stands.len() == i {
                    walked += 1;
                    if let Err(why) = walks(&mut caves, &|[x, y, z]| [x, super::body_y(&land, x, z, y, TALL_M), z], map.place(a), map.place(b), way.m * 1.3 + 5.) {
                        if known.contains_key(&format!("{from} > {to}")) {
                            continue;
                        }
                        wrong.push(format!("{}: from {from} to {to} ({:.0} m) it {why}", w.id(), way.m));
                    }
                }
            }
        }
        let most = met.values().map(|m| m[0] + m[1]).max().unwrap_or(0);
        for (room, [out, into]) in &met {
            let cut_off = out + into < most;
            if cut_off != known.contains_key(*room) {
                wrong.push(format!("{}: {room} gets to {out} rooms and is got to from {into} of {}; {:?}", w.id(), stands.len() - 1, rim(&map, stands.iter().find(|s| s.0 == *room).unwrap().1)));
            }
        }
        for gone in known.keys().filter(|k| !k.contains('>') && !rooms(w).any(|r| r.id == **k)) {
            wrong.push(format!("{}: apart.json names {gone}, which is no room of it", w.id()));
        }
        println!(
            "{}: {} rooms, {cells} places to stand, {} kB, made in {ms} ms, longest way {longest:.0} m, slowest search {slowest} us, {walked} walked, {} pairs without a way",
            w.id(), stands.len(), bytes / 1024, lost.len(),
        );
    }
    println!("all: {all_ms} ms, {} kB", all_bytes / 1024);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
