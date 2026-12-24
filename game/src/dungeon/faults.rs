//! What is built and laid in every dungeon, held against the rock as the
//! voxels draw it: nothing hangs in the air, no two faces share a plane.
//! `DUNGEON=<id>` checks one alone.
use super::{DressingBatch, DungeonLooks, DungeonProps, Warren};
use engine::prelude::*;
use engine::stream::WorldGenerator as _;
use solvane_areas::dungeon::PieceKind;
use std::sync::Arc;

/// The middle and half size of a room where things are meant to float.
type Aloft = (Vec3, Vec3);
type Pieces = Vec<(String, engine::mesh::BuiltMesh, Mat4)>;

/// Hands `check` each dungeon's id, its middle, its pieces about that middle,
/// whether a point there lies in rock or earth, and its weightless rooms.
fn each_dungeon(
    mut check: impl FnMut(
        &str,
        Vec3,
        Pieces,
        Arc<dyn Fn(Vec3) -> bool + Send + Sync>,
        &[Aloft],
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
        let aloft: Vec<Aloft> = (looks.landmarks.iter())
            .filter_map(|l| {
                let room = l.weightless()?;
                w.file().pieces.iter().find_map(|p| match &p.kind {
                    PieceKind::Chamber { at, size, .. } if p.id == room => {
                        let half = Vec3::from_array(*size);
                        Some((Vec3::from_array(*at) + Vec3::Y * half.y, half))
                    }
                    _ => None,
                })
            })
            .collect();
        let pieces = (all.into_iter())
            .map(|(name, mesh, mut at)| {
                at.position -= middle;
                (name, mesh.built().clone(), at.to_matrix())
            })
            .collect();
        let (w, earth) = (w.clone(), earth.clone());
        let rock = move |p: Vec3| in_rock(&w, &earth, p + middle);
        check(cave.id.as_str(), middle, pieces, Arc::new(rock), &aloft)?;
    }
    Ok(())
}

/// Under the land the voxels' own surface counts, over it the land's.
fn in_rock(w: &Warren, earth: &crate::land::Land, p: Vec3) -> bool {
    earth.solid(p) || (p.y < earth.height(p.x, p.z) && w.drawn_open(p.to_array()) <= 0.)
}

#[test]
#[ignore = "slow: carves the continent's dungeons and builds their wonders"]
fn no_wonder_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    let only = engine::env::text("DUNGEON");
    let data = solvane_base::repo::data();
    let land = Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    let earth = crate::land::columns::bare(land.clone(), crate::land::game_area()?);
    let mut faults = 0;
    for w in &land.dungeons {
        let mut file = crate::wonders::WondersFile::load(&data).unwrap();
        file.places.retain(|p| p.dungeon == w.id());
        if file.places.is_empty() || only.as_ref().is_some_and(|o| o != w.id()) {
            continue;
        }
        let warrens = vec![w.clone()];
        let prepared = crate::wonders::prepare(&file, &warrens).unwrap();
        let mut world = World::new();
        crate::wonders::Wonders::spawn(&mut world, prepared, warrens)?;
        faults += crate::faults::count(w.id(), &world, &|p| in_rock(w, &earth, p));
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}

/// A grown tree without its leaves: thousands of loose cards that need not
/// touch their twigs. Anything else as it is.
fn wood_of(mut mesh: engine::mesh::BuiltMesh) -> engine::mesh::BuiltMesh {
    // The profile Engine gives the bark of its trees.
    const BARK: f32 = 9.;
    let bark = |i: u32| mesh.surface_overrides.at_or(i as usize, mesh.surface).profile == BARK;
    let wood: Vec<u32> = (mesh.indices.chunks_exact(3))
        .filter(|t| bark(t[0]))
        .flatten()
        .copied()
        .collect();
    if !wood.is_empty() {
        mesh.opaque_index_count = wood.len();
        mesh.indices = wood;
    }
    mesh
}

#[test]
#[ignore = "slow: dresses every dungeon of Veridia"]
fn nothing_of_a_dungeon_hangs_in_the_air() -> EngineResult<()> {
    let mut hanging = 0;
    each_dungeon(|id, middle, pieces, rock, aloft| {
        let mut check = engine::floating::FloatCheck::new(move |p| rock(p));
        for (name, mesh, at) in pieces {
            check.add_built(name, wood_of(mesh), at);
        }
        let found = check.run();
        let magic = |p: Vec3| {
            (aloft.iter()).any(|(at, half)| (p + middle - *at).abs().cmple(*half + 1.).all())
        };
        for i in found.hanging().filter(|i| i.size() > 0.1 && !magic(i.centre())) {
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
    each_dungeon(|id, _, pieces, _, _| {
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

#[test]
#[ignore = "slow: builds the keep, the abbey and the estate"]
fn no_built_site_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    use super::{keep, thornwall, veyn};
    use crate::host::{Host, OpenGround};
    let bad = |e: String| EngineError::InvalidValue(e);
    let only = engine::env::text("DUNGEON");
    let data = solvane_base::repo::data();
    let land = crate::land::game_continent(&data, crate::land::game_area()?, 8.)?;
    let mut faults = 0;
    for site in ["keep", "veyn", "thornwall"] {
        if only.as_ref().is_some_and(|o| o != site) {
            continue;
        }
        let mut world = World::new();
        let mut host = Host::new(solvane_rules::test_rules(), OpenGround, site, vec![]);
        match site {
            "keep" => {
                let plan = keep::Plan::prepare(&land)?;
                plan.rules().install(&mut host).map_err(bad)?;
                plan.spawn(&mut world, &host)?;
            }
            "veyn" => {
                let plan = veyn::Plan::prepare(&land)?;
                plan.rules().install(&mut host).map_err(bad)?;
                plan.spawn(&mut world, &host)?;
            }
            _ => thornwall::Plan::prepare(&land)?.spawn(&mut world)?,
        }
        // The solids answer rays only once physics has run, and it rests in a
        // world where nothing moves (the estate has no doors).
        let ball = world.spawn(Shape::ball(Vec3::ZERO, 0.1, rgb(0, 0, 0))?);
        world.set_place(ball, Place::new(0., 900., 0.))?;
        world.add_body(ball, Body::dynamic())?;
        world.tick_physics(1. / 60.);
        world.despawn(ball);
        // Stones are open shells to the finder: what lies in a wall's own
        // solid is out of sight.
        let walled = |p: Vec3| {
            world
                .cast_ray(p, Vec3::Y, 0.01)
                .is_some_and(|hit| hit.distance == 0.)
        };
        let ground = |p: Vec3| p.y <= land.height(p.x, p.z);
        faults += report(site, &world, &walled, &ground);
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}

/// Prints what flickers and what hangs of a built site; how much of it is
/// more than one lets pass.
fn report(
    site: &str,
    world: &World,
    walled: &dyn Fn(Vec3) -> bool,
    ground: &(dyn Fn(Vec3) -> bool + Sync),
) -> usize {
    use engine::world::{FloatScan, WorldScan};
    let mut faults = 0;
    let scan = WorldScan {
        max_triangles: 16_000_000,
        ..Default::default()
    };
    let flicker = world.find_z_fighting_with(&scan);
    let mut spots = flicker.spots(0.5);
    let all = spots.len();
    spots.retain(|s| {
        let p = (s.at + s.normal * 0.03).as_vec3();
        // Mortar of two walls that cross: the stones of both stand before
        // it. And two shades nobody can tell apart.
        let [a, b] = s.colors;
        let alike = (0..3).all(|i| a[i].abs_diff(b[i]) <= 10);
        !s.same_look && !alike && !walled(p) && !ground(p)
    });
    println!("{site}: {} flickering spots in sight of {all}", spots.len());
    for s in spots.iter().filter(|s| s.area > 0.02) {
        faults += 1;
        let of = s.sources.map(|k| flicker.source_name(k));
        let hex = s.colors.map(engine::zfight::hex);
        println!(
            "{site}: {:.2} m² flickers at {:.2} facing {:.1}, {:.1} mm, {hex:?} {of:?}",
            s.area,
            s.at,
            s.normal,
            s.gap * 1000.
        );
    }
    let hanging = world.find_floating_with(&FloatScan {
        ground: Some(ground),
        world: scan,
        ..Default::default()
    });
    // The keep's loose quires, which spiral up to the bell, and the fire
    // in the abbey's bowl.
    let magic = |p: Vec3| {
        let near = |x, z, r| Vec2::new(p.x, p.z).distance(Vec2::new(x, z)) < r;
        site == "keep" && near(2150., 1901.8, 3.2) || site == "veyn" && near(3963.7, 1910.3, 1.)
    };
    for i in (hanging.hanging()).filter(|i| i.size() > 0.1 && !magic(i.centre())) {
        faults += usize::from(i.nearest.is_none_or(|n| n > 0.05));
        let of: Vec<_> = (i.sources.iter().take(2))
            .map(|s| hanging.source_name(*s))
            .collect();
        println!(
            "{site}: {:.2} hangs at {:.2}, {} triangles, next {:?}, ground {:?} below {of:?}",
            i.hi - i.lo,
            i.centre(),
            i.triangles,
            i.nearest,
            i.drop
        );
    }
    faults
}
