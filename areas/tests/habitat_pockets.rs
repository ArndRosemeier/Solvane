//! Fast unit tests for `HabitatPocketPlan`, `HabitatTerrainSpec`, spatial
//! buckets, watertight bowls, and safety guards over Veridia.

use std::collections::BTreeSet;
use std::sync::Arc;

use solvane_areas::continent::Continent;
use solvane_areas::places::{
    CampPad, HabitatPocketPlan, HabitatTerrainSpec, PlacedPocket, PocketKinds,
    ResolvedHabitatTerrain, HABITAT_KINDS,
};
use solvane_areas::world::WorldMap;
use solvane_areas::Area;

#[test]
fn pocket_kinds_has_all_17_habitat_kinds_and_4_camp_stages_typed() {
    let kinds = PocketKinds::load(solvane_base::repo::data()).unwrap();
    assert_eq!(
        kinds.kinds.len(),
        21,
        "expected 17 habitat kinds + 4 camp stages"
    );
    let habitat: BTreeSet<&str> = kinds
        .kinds
        .iter()
        .filter(|(_, v)| !v.stage)
        .map(|(k, _)| k.as_str())
        .collect();
    let expected: BTreeSet<&str> = HABITAT_KINDS.into_iter().collect();
    assert_eq!(habitat, expected);
    let stages: BTreeSet<&str> = kinds
        .kinds
        .iter()
        .filter(|(_, v)| v.stage)
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(
        stages,
        BTreeSet::from(["bandit_hide", "bivouac", "watch_post", "waycamp"])
    );
    // Spot-check typed terrain specs.
    assert!(matches!(
        kinds.kinds["tor"].terrain,
        HabitatTerrainSpec::Mound { .. }
    ));
    assert!(matches!(
        kinds.kinds["gully"].terrain,
        HabitatTerrainSpec::Cut { .. }
    ));
    assert!(matches!(
        kinds.kinds["pond"].terrain,
        HabitatTerrainSpec::Bowl { .. }
    ));
    assert_eq!(kinds.kinds["waycamp"].terrain, HabitatTerrainSpec::Pad);
}

#[test]
#[ignore = "slow: 595 ms here, over the 100 ms fast-test limit"]
fn spatial_buckets_match_brute_force_and_shapes_are_watertight_and_safe() {
    let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
    let area =
        Arc::new(Area::load(&solvane_base::repo::data().join("areas"), &map.maps[0].id).unwrap());
    let base = Continent::new(map, Some(area.clone()), 16.0);
    let kinds = PocketKinds::load(solvane_base::repo::data()).unwrap();

    // Synthesize one pocket of each of the 17 habitat kinds at clear dry open points
    // outside the Suncoast patch so every terrain/paint/water/den branch is exercised.
    let mut placed = Vec::new();
    let mut x = 1400.0f32;
    let mut z = 1400.0f32;
    for (i, &kind) in HABITAT_KINDS.iter().enumerate() {
        let mut p = [x, z];
        for step in 0..400 {
            let cand = [x + (step % 20) as f32 * 55.0, z + (step / 20) as f32 * 55.0];
            if base.map.on_land(cand)
                && base.outside_patch(cand[0], cand[1]) > 150.0
                && base.coast_distance(cand[0], cand[1]) > 80.0
                && base
                    .road_at(cand[0], cand[1])
                    .is_none_or(|r| r.distance > 60.0)
                && base
                    .river_at(cand[0], cand[1])
                    .is_none_or(|r| r.distance > 60.0)
                && base.water_level(cand[0], cand[1]).is_none()
            {
                p = cand;
                break;
            }
        }
        x += 120.0;
        if i % 5 == 4 {
            x = 1400.0;
            z += 160.0;
        }
        let spec = &kinds.kinds[kind];
        placed.push(PlacedPocket {
            id: format!("test_{kind}_{i}"),
            kind: kind.into(),
            region: "suncoast_downs".into(),
            at: p,
            radius_m: (spec.size_m[0] + spec.size_m[1]) * 0.5,
            width_m: spec.width_m.map(|w| (w[0] + w[1]) * 0.5),
            yaw_deg: (i as f32 * 37.0) % 360.0,
            seed: 1000 + i as u32,
            den: i % 2 == 0,
        });
    }
    let pads = vec![CampPad {
        at: [placed[0].at[0] + 90.0, placed[0].at[1] + 90.0],
        radius_m: 12.0,
    }];

    let plan = Arc::new(HabitatPocketPlan::compile(&base, &placed, &kinds, &pads));
    assert_eq!(plan.pockets.len(), HABITAT_KINDS.len());

    // 1. Spatial bucket queries (`overlaps` and `in_tile`) match brute-force identically.
    for pk in &plan.pockets {
        for (ox, oz) in [(0.0, 0.0), (15.0, -12.0), (-20.0, 18.0)] {
            let qx = pk.at[0] + ox;
            let qz = pk.at[1] + oz;
            let mut got: Vec<&str> = plan.overlaps(qx, qz).map(|p| p.id.as_str()).collect();
            got.sort_unstable();
            let mut brute: Vec<&str> = plan
                .pockets
                .iter()
                .filter(|p| {
                    qx >= p.aabb[0] && qx <= p.aabb[2] && qz >= p.aabb[1] && qz <= p.aabb[3]
                })
                .map(|p| p.id.as_str())
                .collect();
            brute.sort_unstable();
            assert_eq!(got, brute, "overlaps mismatch at ({qx}, {qz})");
        }
    }
    let tile_min = [1300.0, 1300.0];
    let tile_max = [1700.0, 1700.0];
    let got_tile = plan.in_tile(tile_min, tile_max);
    let brute_tile: Vec<usize> = plan
        .pockets
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            p.aabb[2] >= tile_min[0]
                && p.aabb[0] <= tile_max[0]
                && p.aabb[3] >= tile_min[1]
                && p.aabb[1] <= tile_max[1]
        })
        .map(|(i, _)| i)
        .collect();
    assert_eq!(got_tile, brute_tile, "in_tile mismatch vs brute-force");

    // 2. Verify terrain shapes (tor plateau, barrow dome, gully cut, watertight bowls).
    for pk in &plan.pockets {
        let [px, pz] = pk.at;
        let base_h = base.height(px, pz);
        let shaped_h = plan.shape_height(px, pz, base_h);
        match pk.kind.as_str() {
            "tor" | "barrow" => assert!(
                shaped_h > base_h + 1.5,
                "{} should raise terrain (base={base_h:.2}, shaped={shaped_h:.2})",
                pk.kind
            ),
            "gully" | "dry_wash" => assert!(
                shaped_h < base_h - 0.8,
                "{} should carve trough (base={base_h:.2}, shaped={shaped_h:.2})",
                pk.kind
            ),
            "pond" | "spring" | "waterhole" => {
                let wy = plan
                    .water_level(px, pz)
                    .expect("bowl kind must report water_level at center");
                assert!(
                    shaped_h < wy - 0.1,
                    "{} bed ({shaped_h:.2}) must lie below water_y ({wy:.2})",
                    pk.kind
                );
                // Check rim ring AND the entire 1.20 * r water-mask boundary lie
                // strictly above water_y (watertight, zero square cell clipping).
                let br = pk.bowl_radius();
                for ring in [0.96f32, 1.20] {
                    for k in 0..24 {
                        let a = k as f32 * std::f32::consts::TAU / 24.0;
                        let rx = px + br * ring * a.cos();
                        let rz = pz + br * ring * a.sin();
                        let rh = plan.shape_height(rx, rz, base.height(rx, rz));
                        assert!(
                            rh > wy + 0.12,
                            "{} leaked at ring={ring} k={k}: rh={rh:.2} <= wy+0.12 ({:.2})",
                            pk.kind,
                            wy + 0.12
                        );
                    }
                }
                if pk.kind == "spring" {
                    assert!(matches!(
                        pk.terrain,
                        ResolvedHabitatTerrain::Bowl { runnel_m, .. } if runnel_m >= 12.0
                    ));
                }
            }
            _ => {}
        }
    }

    // 3. Attach onto Continent and verify patch, road, and river height invariance!
    let mut road_before = Vec::new();
    for r in &base.roads {
        for &p in r.line.iter().step_by(4) {
            road_before.push((r.id.clone(), p, base.height(p[0], p[1])));
        }
    }
    let mut river_before = Vec::new();
    for r in &base.rivers {
        for &p in r.line.iter().step_by(4) {
            river_before.push((r.id.clone(), p, base.height(p[0], p[1])));
        }
    }

    let shaped = base.with_habitat_pockets(plan);
    // Suncoast patch must stay completely untouched.
    for &(sx, sz) in &[(0.0, 0.0), (120.0, -80.0), (-200.0, 150.0)] {
        assert_eq!(shaped.height(sx, sz), area.height(sx, sz));
    }
    // Every road and river centerline point stays identically untouched.
    for (id, p, h0) in road_before {
        let h1 = shaped.height(p[0], p[1]);
        assert!(
            (h1 - h0).abs() < 1e-4,
            "road {id} at {p:?} shifted by {:.4} m",
            h1 - h0
        );
    }
    for (id, p, h0) in river_before {
        let h1 = shaped.height(p[0], p[1]);
        assert!(
            (h1 - h0).abs() < 1e-4,
            "river {id} at {p:?} shifted by {:.4} m",
            h1 - h0
        );
    }
}

#[test]
#[ignore = "slow: 1329 ms here, over the 100 ms fast-test limit"]
fn plan_pockets_never_lands_on_farmland() {
    use solvane_areas::life::{LifeData, LifeLand};
    use solvane_areas::places::{on_any_farmland, plan_pockets};

    struct StubLand<'a>(&'a Continent);
    impl LifeLand for StubLand<'_> {
        fn habitat(&self, x: f32, z: f32) -> Option<&'static str> {
            let h = self.0.height(x, z);
            if h < 1.5 || self.0.water_level(x, z).is_some() {
                return None;
            }
            let n = solvane_areas::noise::fbm2(0x1337, x * 0.008, z * 0.008, 2);
            Some(if n > 0.2 {
                "wood"
            } else if n > 0.0 {
                "wood_edge"
            } else {
                "meadow"
            })
        }
    }

    let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
    let area =
        Arc::new(Area::load(&solvane_base::repo::data().join("areas"), &map.maps[0].id).unwrap());
    let continent = Continent::new(map, Some(area), 16.0);
    let life = LifeData::load(solvane_base::repo::data(), &continent.map).unwrap();
    let mixes = life
        .regions
        .iter()
        .map(|(k, v)| (k.clone(), (v.pockets.clone(), v.clump.clone())))
        .collect();
    let pockets = plan_pockets(
        &continent,
        &StubLand(&continent),
        &life.kinds,
        &mixes,
        &[],
        continent.map.seed,
    )
    .unwrap();
    assert!(
        pockets.len() >= 200,
        "expected >= 200 planned habitat pockets across Veridia, got {}",
        pockets.len()
    );
    for pk in &pockets {
        let kind = &life.kinds.kinds[&pk.kind];
        assert!(
            !on_any_farmland(&continent, pk.at, 0.0),
            "pocket {} ({}) at {:?} landed on farmland or inside town farmland reach",
            pk.id,
            pk.kind,
            pk.at
        );
        let check_r = if kind.rules.field_edge {
            (pk.radius_m.min(30.0) * 0.55).max(3.5)
        } else {
            pk.radius_m.min(30.0)
        };
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            let q = [pk.at[0] + check_r * a.cos(), pk.at[1] + check_r * a.sin()];
            assert!(
                !continent.is_farmland(q[0], q[1]) && continent.field_at(q[0], q[1]) <= 0.01,
                "pocket {} ({}) rim at {:?} overlaps region farmland",
                pk.id,
                pk.kind,
                q
            );
        }
    }
}
