//! The dungeon files in data/dungeons pass their checks against the land.
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::Warren;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use solvane_base::flat;
use std::sync::Arc;

#[test]
#[ignore = "slow: 1893 ms here, over the 100 ms fast-test limit"]
fn gnollcrag_warrens_fits_its_hill() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "gnollcrag_warrens").expect("warren");
    let map = WorldMap::load(solvane_base::repo::data(), "veridia").expect("map");
    let place = map
        .places
        .iter()
        .find(|p| p.id == w.file.place)
        .expect("its place is on the map");
    let yard = w.file.site.yard.at;
    assert!(flat::dist(place.at, yard) < 5.0, "the place is the yard");
    let patch = Arc::new(Area::load(&solvane_base::repo::data().join("areas"), "suncoast_patch").expect("patch"));
    let c = Continent::new(map, Some(patch), 8.0);
    let problems = w.problems(|x, z| w.shape_height(x, z, c.height(x, z)));
    assert!(problems.is_empty(), "{problems:#?}");
    // The rope bridge leads over the ravine: its middle has the drop under
    // it, and nowhere does its deck run inside the ground.
    let ground = |x: f32, y: f32, z: f32| {
        let land = w.shape_height(x, z, c.height(x, z));
        let mut g = y.min(land);
        while g > y - 30.0 && w.open([x, g, z]) > 0.0 {
            g -= 0.1;
        }
        g
    };
    assert!(!w.file.bridges.is_empty(), "the ravine has its bridge");
    for b in &w.file.bridges {
        let mut drop: f32 = 0.0;
        for k in 0..=40 {
            let p = b.deck(k as f32 / 40.0);
            let g = ground(p[0], p[1] + 0.5, p[2]);
            assert!(
                g < p[1] + 0.25,
                "{}: deck under the ground at {p:?} (ground {g})",
                b.id
            );
            drop = drop.max(p[1] - g);
        }
        println!(
            "{}: {:.1} m long, {drop:.1} m drop under it",
            b.id,
            b.length_m()
        );
        assert!(drop > 5.0, "{}: only {drop} m under it", b.id);
    }
    // The road goes up into the yard without a bank or a step.
    let g = &w.file.site.gorge;
    let (dx, dz) = (yard[0] - g.from[0], yard[2] - g.from[2]);
    let len = dx.hypot(dz);
    let at = |m: f32| {
        let (x, z) = (g.from[0] + dx * m / len, g.from[2] + dz * m / len);
        w.shape_height(x, z, c.height(x, z))
    };
    for m in -20..len as i32 {
        let (here, next) = (at(m as f32), at(m as f32 + 1.0));
        assert!((next - here).abs() < 0.3, "a step {m} m up the gorge: {here} to {next}");
    }
    assert!((at(len) - yard[1]).abs() < 0.1, "it ends at {}, the yard is at {}", at(len), yard[1]);
}

/// The rock at each end of the mouth's doorway is cut exactly to the
/// doorway's outline (less the overlap): just inside it is air, just
/// outside it is rock, all the way round.
#[test]
fn the_mouth_is_cut_to_its_doorway() {
    use solvane_areas::dungeon::{DOOR_SQUARENESS, GATE_OVERLAP_M, GATE_SUNK_M};
    let data = solvane_base::repo::data();
    let w = Warren::load(&data.join("dungeons"), "gnollcrag_warrens").unwrap();
    let g = &w.file().gates[0];
    for end in [&g.outside, &g.inside] {
        let [sin, cos] = flat::toward(end.yaw_deg);
        let across = [cos, -sin];
        let (a, b) = (
            g.width_m * 0.5 - GATE_OVERLAP_M,
            g.height_m * 0.5 - GATE_OVERLAP_M,
        );
        let mid = g.height_m * 0.5 - GATE_SUNK_M;
        for i in 0..48 {
            let t = i as f32 / 48.0 * std::f32::consts::TAU;
            let (c, s) = (t.cos(), t.sin());
            let e = 2.0 / DOOR_SQUARENESS;
            let (x, y) = (
                c.signum() * c.abs().powf(e) * a,
                mid + s.signum() * s.abs().powf(e) * b,
            );
            if y < 0.3 {
                continue; // under the floor
            }
            let at = |k: f32| {
                [
                    end.at[0] + across[0] * x * k,
                    end.at[1] + mid + (y - mid) * k,
                    end.at[2] + across[1] * x * k,
                ]
            };
            assert!(
                w.open(at(0.9)) > 0.0,
                "air just inside the outline at {t:.2}"
            );
            assert!(
                w.open(at(1.1)) < 0.0,
                "rock just outside the outline at {t:.2}"
            );
        }
    }
}

/// The rock the diggers left standing (beds, blocks, lumps, pillars) never
/// closes a way: along every tunnel, and from every tunnel's end into the
/// middle of the chamber it opens into, a lane a character and the camera
/// behind it need stays open.
#[test]
#[ignore = "slow: up to 83 ms here, too close to the 100 ms fast-test limit"]
fn the_dug_rock_leaves_every_way_open() {
    use solvane_areas::dungeon::PieceKind;
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "gnollcrag_warrens").unwrap();
    let mut bad = vec![];
    let mut check = |what: &str, c: [f32; 3], ux: f32, uz: f32, half: f32| {
        let lane = (half - 0.9).clamp(0.4, 1.2);
        for side in [-lane, 0.0, lane] {
            for up in [0.9f32, 1.8, 2.8] {
                let p = [c[0] - uz * side, c[1] + up, c[2] + ux * side];
                if w.open(p) <= 0.05 {
                    bad.push(format!(
                        "{what}: rock at {p:?} (side {side}, up {up}, open {:.2})",
                        w.open(p)
                    ));
                }
            }
        }
    };
    let pieces = &w.file().pieces;
    let chambers: Vec<_> = pieces
        .iter()
        .filter_map(|d| match &d.kind {
            PieceKind::Chamber { at, size, .. } => Some((d.id.clone(), *at, *size)),
            _ => None,
        })
        .collect();
    for d in pieces {
        let PieceKind::Tunnel {
            points, width_m, ..
        } = &d.kind
        else {
            continue;
        };
        for seg in points.windows(2) {
            let (dx, dz) = (seg[1][0] - seg[0][0], seg[1][2] - seg[0][2]);
            let len = dx.hypot(dz);
            let n = (len / 0.5).ceil() as usize;
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let c = [
                    seg[0][0] + dx * t,
                    seg[0][1] + (seg[1][1] - seg[0][1]) * t,
                    seg[0][2] + dz * t,
                ];
                let floor = w.floor_below([c[0], c[1] + 1.5, c[2]], 3.0).unwrap_or(c[1]);
                check(
                    &d.id,
                    [c[0], floor, c[2]],
                    dx / len,
                    dz / len,
                    width_m * 0.5,
                );
            }
        }
        // Into each chamber its ends open into, as far as its middle.
        let ends = [points[0], points[points.len() - 1]];
        for (end, other) in [(ends[0], ends[1]), (ends[1], ends[0])] {
            for (id, at, size) in &chambers {
                // The end that leads away from the room has its own room to open into.
                if flat::dist(end, *at) > flat::dist(other, *at) + 4.0 {
                    continue;
                }
                let (dx, dz) = (at[0] - end[0], at[2] - end[2]);
                let len = dx.hypot(dz);
                if len < 0.1 || len > size[0].max(size[2]) * 1.3 || (end[1] - at[1]).abs() > 1.0 {
                    continue;
                }
                let n = (len / 0.5).ceil() as usize;
                for i in 0..=n {
                    let t = i as f32 / n as f32;
                    let q = [
                        end[0] + dx * t,
                        end[1] + (at[1] - end[1]) * t,
                        end[2] + dz * t,
                    ];
                    let floor = w.floor_below([q[0], q[1] + 2.0, q[2]], 4.0).unwrap_or(q[1]);
                    check(
                        &format!("{} into {id}", d.id),
                        [q[0], floor, q[2]],
                        dx / len,
                        dz / len,
                        2.0,
                    );
                }
            }
        }
    }
    bad.dedup_by(|a, b| a.split(':').next() == b.split(':').next());
    assert!(bad.is_empty(), "{} closed: {bad:#?}", bad.len());
}

#[test]
fn no_brazier_or_fire_stands_in_the_water() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "gnollcrag_warrens").unwrap();
    for s in w.light_spots() {
        if let Some(level) = w.water_level(s.at[0], s.at[2]) {
            assert!(
                s.kind == solvane_areas::dungeon::LightKind::Torch || level < s.at[1] - 0.05,
                "{:?} at {:?} stands in water up to {level}",
                s.kind,
                s.at
            );
        }
    }
}

fn strewn() -> solvane_areas::litter::Strewn {
    let file = solvane_base::repo::data().join("looks/dungeons/strewn.json");
    solvane_areas::litter::Strewn::load(&file).unwrap()
}

/// Arnd (2026-12-21): stones and bones hung in the air in the Pale
/// Conclave's tunnels, laid on shelves jutting from the walls.
#[test]
#[ignore = "slow"]
fn no_litter_of_the_pale_conclave_lies_on_a_shelf() {
    use solvane_areas::litter::{litter, SHELF_MIN_M};
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "vault_of_the_pale_conclave").unwrap();
    let shelves: Vec<_> = litter(&w, &strewn())
        .into_iter()
        .filter(|l| {
            let [x, y, z] = l.at;
            (1..=5).any(|i| w.open([x, y - SHELF_MIN_M * i as f32 / 5.0, z]) > 0.0)
        })
        .collect();
    assert!(shelves.is_empty(), "on shelves: {shelves:?}");
}

#[test]
#[ignore = "slow"]
fn gnollcrag_floors_are_strewn_with_litter() {
    use solvane_areas::litter::{litter, LitterKind};
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "gnollcrag_warrens").unwrap();
    let t = std::time::Instant::now();
    let all = litter(&w, &strewn());
    let took = t.elapsed();
    let count = |k: LitterKind| all.iter().filter(|l| l.kind == k).count();
    println!("{} pieces in {took:?}", all.len());
    assert!(count(LitterKind::Chip) > 1000, "chips everywhere");
    assert!(count(LitterKind::Block) > 20, "blocks at the walls");
    let things = all.iter().filter(|l| matches!(l.kind, LitterKind::Thing(_))).count();
    assert!(things > 50, "{things} bones and the like");
    for l in &all {
        assert!(w.drawn_open([l.at[0], l.at[1] + 0.1, l.at[2]]) > 0.0, "{l:?} lies in the rock");
        assert!(w.drawn_open([l.at[0], l.at[1] - 0.02, l.at[2]]) < 0.0, "{l:?} hangs in the air");
        if let Some(level) = w.water_level(l.at[0], l.at[2]) {
            assert!(level < l.at[1], "{l:?} lies in water");
        }
    }
}

#[test]
fn shattered_fang_climbs_follow_daylight_both_ways() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "ziggurat_of_the_shattered_fang").unwrap();
    let t = w.file().terraces.as_ref().unwrap();
    let [x, y, z] = t.summit;
    assert_eq!(t.climbs.len(), 2);
    for [dx, dz] in &t.climbs {
        for i in 0..=t.run() as usize {
            let r = t.half_m + i as f32;
            let floor = y - (y - t.lowest()) * i as f32 / t.run();
            for side in [-4., 0., 4.] {
                let px = x + r * *dx as f32 + side * *dz as f32;
                let pz = z + r * *dz as f32 - side * *dx as f32;
                assert!((w.shape_height(px, pz, 50.) - floor).abs() < 0.02);
                assert!(w.carve([px, floor + 1., pz], -1.) < 0.);
                assert!(w.carve([px, floor - 0.6, pz], 0.6) > 0.);
            }
        }
    }
    assert_eq!(w.shape_height(x, z, 50.), y);
    assert_eq!(w.shape_height(x + 300., z, 50.), 50.);
}
