//! Scan the dressed sites together with their moving parts at spawn.
//! The default budget misses the instanced crossings and most of the litter.
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_game::dungeon::{spawn_dungeon, DungeonLooks, DungeonProps};
use std::path::Path;

#[test]
#[ignore = "slow: load and scan Cinderwick's underground meshes"]
fn cinderwick_sewers_do_not_flicker() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let data = root.join("../data");
    for id in ["underways", "cinderwick_under_vaults"] {
        let mut world = World::new();
        let w = Warren::load(&data.join("dungeons"), id).unwrap();
        let looks = DungeonLooks::load(&data.join("looks/dungeons"), id).unwrap();
        let props = DungeonProps::load(&looks, &root.join("assets/props")).unwrap();
        // These sites place all their props relative to chamber floors.
        let land = |_, _| panic!("A surface prop in {id} needs the actual terrain height");
        let _shown =
            spawn_dungeon(&mut world, &w, &looks, &props, &land, &Default::default()).unwrap();
        let report = world.find_z_fighting_with(&WorldScan {
            skip_under_terrain: false,
            max_triangles: 40_000_000,
            ..Default::default()
        });
        eprintln!("{id} {}", report.summary(12));
        assert!(
            report.triangles > 0 && report.notes.is_empty(),
            "{id} incomplete scan"
        );
        report.assert_clean();
    }
}
