//! What is built and laid in every dungeon, held against the rock as the
//! voxels draw it: nothing hangs in the air, no two faces share a plane.
//! `DUNGEON=<id>` checks one alone.
use super::{DressingBatch, DungeonLooks, DungeonProps};
use engine::prelude::*;
use engine::stream::WorldGenerator as _;
use std::sync::Arc;

type Pieces = Vec<(String, engine::mesh::BuiltMesh, Mat4)>;

/// Hands `check` each dungeon's id, its middle, its pieces about that middle
/// and whether a point there lies in rock or earth.
fn each_dungeon(
    mut check: impl FnMut(
        &str,
        Vec3,
        Pieces,
        Arc<dyn Fn(Vec3) -> bool + Send + Sync>,
    ) -> EngineResult<()>,
) -> EngineResult<()> {
    let only = engine::env::text("DUNGEON");
    let data = solvane_base::repo::data();
    let models = solvane_base::repo::game().join("assets/props");
    let land = Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    let earth = Arc::new(crate::land::columns::bare(
        land.clone(),
        crate::land::game_area()?,
    ));
    for w in &land.dungeons {
        if only.as_ref().is_some_and(|o| o != w.id()) {
            continue;
        }
        let looks = DungeonLooks::for_warren(&data.join("looks/dungeons"), w)?;
        let props = DungeonProps::load(&looks, &models)?;
        let mut batch = DressingBatch::default();
        batch.prepare(w, &looks, &|x, z| land.height(x, z), &Default::default())?;
        let cave = batch.pending.pop_front().expect("just prepared");
        let mut all: Vec<(String, &PreparedMesh, Place)> = vec![];
        for (name, places) in &cave.stands {
            for mesh in &props.meshes[name] {
                all.extend(places.iter().map(|at| (name.clone(), mesh, *at)));
            }
        }
        for (k, (mesh, places)) in cave.glows.iter().enumerate() {
            all.extend(places.iter().map(|at| (format!("built {k}"), mesh, *at)));
        }
        for (k, (mesh, at)) in cave.surfaces.iter().enumerate() {
            all.push((format!("surface {k}"), mesh, *at));
        }
        all.extend(
            cave.rings
                .iter()
                .map(|(mesh, at)| ("ring".to_owned(), mesh, *at)),
        );
        let Some((_, _, first)) = all.first() else {
            continue;
        };
        let middle = first.position.round();
        let pieces = (all.into_iter())
            .map(|(name, mesh, mut at)| {
                at.position -= middle;
                (name, mesh.built().clone(), at.to_matrix())
            })
            .collect();
        let (w, earth) = (w.clone(), earth.clone());
        // Under the land the voxels' own surface counts, over it the land's.
        let rock = move |p: Vec3| {
            let p = p + middle;
            earth.solid(p) || (p.y < earth.height(p.x, p.z) && w.drawn_open(p.to_array()) <= 0.)
        };
        check(cave.id.as_str(), middle, pieces, Arc::new(rock))?;
    }
    Ok(())
}

#[test]
#[ignore = "slow: dresses every dungeon of Veridia"]
fn nothing_of_a_dungeon_hangs_in_the_air() -> EngineResult<()> {
    let mut hanging = 0;
    each_dungeon(|id, middle, pieces, rock| {
        let mut check = engine::floating::FloatCheck::new(move |p| rock(p));
        for (name, mesh, at) in pieces {
            check.add_built(name, mesh, at);
        }
        let found = check.run();
        for i in found.hanging().filter(|i| i.size() > 0.1) {
            hanging += usize::from(i.nearest.is_none_or(|n| n > 0.15));
            let mut of: Vec<_> = i.sources.iter().map(|s| found.source_name(*s)).collect();
            of.dedup();
            println!(
                "{id}: {:.2} m across at {:.1}, {} triangles, next {:?}, ground {:?} below, {of:?} {:.2}",
                i.size(), i.centre() + middle, i.triangles, i.nearest, i.drop, i.hi - i.lo
            );
        }
        Ok(())
    })?;
    assert_eq!(hanging, 0, "things that hang in the air (printed above)");
    Ok(())
}

#[test]
#[ignore = "slow: dresses every dungeon of Veridia"]
fn no_face_of_a_dungeon_flickers() -> EngineResult<()> {
    let mut worst = (0., String::new());
    each_dungeon(|id, _, pieces, _| {
        let mut check = engine::zfight::ZFightCheck::new();
        for (name, mesh, at) in pieces {
            check.add_built(name, &mesh, at);
        }
        let found = check.run();
        println!("{id}: {}", found.summary(25));
        for s in found.spots(2.) {
            if s.area > worst.0 {
                worst = (s.area, id.to_owned());
            }
        }
        Ok(())
    })?;
    // (A strip a hand high between two terrace stones may stay.)
    assert!(worst.0 < 0.3, "{:.2} m² flickers in {}", worst.0, worst.1);
    Ok(())
}
