use super::*;
use crate::{
    dungeon::DungeonLooks,
    encounters::{CreatureLooks, EncountersFile},
};
use std::{collections::BTreeSet, path::PathBuf, sync::Arc};

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}
fn sun() -> Warren {
    Warren::load(&data().join("dungeons"), "hollow_sun").unwrap()
}

#[test]
fn the_two_gates_lead_into_one_connected_network() {
    let w = Arc::new(sun());
    let pins = crate::attractions::hollow_map_places(std::slice::from_ref(&w));
    assert_eq!(pins.len(), 2);
    assert_ne!(pins[0].id, pins[1].id);
    assert_ne!(pins[0].at, pins[1].at);
    for m in w.mouths() {
        let [x, _, z] = m.at;
        assert!(w.entrance_lane(x, z) && w.hollow_exclusion(x, z));
    }
    let mut rooms = Vec::new();
    let mut ends = Vec::new();
    for p in &w.file().pieces {
        match &p.kind {
            PieceKind::Chamber { at, .. } => rooms.push(*at),
            PieceKind::Tunnel {
                points, daylight, ..
            } => ends.push((points[0], *points.last().unwrap(), *daylight)),
            _ => panic!("add a connectivity check for {}", p.id),
        }
    }
    assert!(rooms.len() >= 25);
    let gateways: Vec<_> = ends.iter().filter(|e| e.2).map(|e| e.1).collect();
    assert_eq!(gateways.len(), 2);
    assert_ne!(gateways[0], gateways[1]);
    // Bidirectional links, including a way out from every boss. Removing
    // either entrance leaves the whole network reachable from the other.
    for start in gateways {
        let mut seen = vec![start];
        let mut i = 0;
        while i < seen.len() {
            for &(a, b, daylight) in &ends {
                if daylight {
                    continue;
                }
                assert!(rooms.contains(&a) && rooms.contains(&b));
                for (u, v) in [(a, b), (b, a)] {
                    if seen[i] == u && !seen.contains(&v) {
                        seen.push(v);
                    }
                }
            }
            i += 1;
        }
        assert_eq!(seen.len(), rooms.len());
    }
    let mut bad = w.file().clone();
    bad.entrances[1].tunnel = "black_sun".into();
    assert!(Warren::new(bad).is_err());
}

#[test]
fn a_relic_and_a_champion_for_each_wing() {
    let w = sun();
    let rules = super::super::host_rules();
    let def = rules
        .bestiary
        .dungeons
        .iter()
        .find(|d| d.id == w.id())
        .unwrap();
    assert_eq!(def.levels, [5, 25]);
    let book = EncountersFile::load(&data().join("encounters.json")).unwrap();
    let models = CreatureLooks::load(&data().join("looks/creatures.json")).unwrap();
    let camps = book.dungeon_camps(&w, rules, &models).unwrap();
    let mut champions = BTreeSet::new();
    assert_eq!(w.file().wings.len(), def.wings.len());
    for (wing, range) in w.file().wings.iter().zip(&def.wings) {
        assert_eq!((&wing.name, wing.levels), (&range.name, range.levels));
    }
    for camp in &camps {
        let p = [camp.at[0], camp.y.unwrap() + 1., camp.at[1]];
        let label = w.wing_label(p).unwrap();
        let wing = def
            .wings
            .iter()
            .find(|wing| label.starts_with(&wing.name))
            .unwrap();
        for mob in &camp.mobs {
            assert!(
                (wing.levels[0]..=wing.levels[1]).contains(&mob.level),
                "{}",
                camp.name
            );
            if let Ok(boss) = rules.boss(&mob.creature) {
                assert_eq!(boss.dungeon.as_deref(), Some(w.id()));
                let drop = rules
                    .loot
                    .seeded_items
                    .iter()
                    .find(|r| r.source == boss.id)
                    .unwrap();
                rules.roll_seeded(&drop.id, 16).unwrap();
                champions.insert(label);
            }
        }
    }
    assert_eq!(champions.len(), 5);
}

#[test]
#[ignore = "slow: full terrain, carving, camp clearance and both approaches"]
fn walk_the_hollow_sun() {
    let c = crate::land::game_continent(&data(), crate::land::game_area().unwrap(), 8.).unwrap();
    let w = c.dungeons.iter().find(|w| w.id() == "hollow_sun").unwrap();
    let issues = w.problems(|x, z| c.height(x, z));
    assert!(issues.is_empty(), "{issues:?}");
    let look = DungeonLooks::for_warren(&data().join("looks/dungeons"), w).unwrap();
    let mut batch = super::super::DressingBatch::default();
    batch
        .prepare(w, &look, &|x, z| c.height(x, z), &BTreeSet::new())
        .unwrap();
    let plan = batch.pending.front().unwrap();
    let solid_free = |p: Vec3| {
        for (pose, half) in &plan.solids {
            let d = pose.to_matrix().inverse().transform_point3(p).abs() - *half;
            assert!(
                d.x > 0.38 || d.z > 0.38 || d.y > 0.85,
                "{p:?} blocked by {pose:?}"
            );
        }
    };
    for m in w.mouths() {
        let mut y = m.at[1];
        for i in -3..=25 {
            let x = m.at[0] - m.axis[0] * i as f32;
            let z = m.at[2] - m.axis[1] * i as f32;
            let h = c.height(x, z);
            assert!((h - y).abs() < 0.7, "{}: {i} {h} {y}", m.name);
            solid_free(Vec3::new(x, h + 1., z));
            y = h;
        }
    }
    for piece in &w.file().pieces {
        let PieceKind::Tunnel { points, .. } = &piece.kind else {
            continue;
        };
        let mut last = None::<f32>;
        for segment in points.windows(2) {
            let [a, b] = [segment[0], segment[1]].map(Vec3::from_array);
            let steps = a.distance(b).ceil() as usize;
            for k in 0..=steps {
                let p = a.lerp(b, k as f32 / steps as f32);
                let floor = w.floor_below((p + Y * 1.5).to_array(), 3.).unwrap();
                if let Some(y) = last {
                    assert!((floor - y).abs() < 0.72, "{} {p:?} {floor} {y}", piece.id);
                }
                last = Some(floor);
                let feet = Vec3::new(p.x, floor, p.z);
                for h in [1., 2.55] {
                    assert!(
                        w.open((feet + Y * h).to_array()) > 0.45,
                        "{} {p:?}",
                        piece.id
                    );
                }
                solid_free(feet + Y);
            }
        }
    }
}
