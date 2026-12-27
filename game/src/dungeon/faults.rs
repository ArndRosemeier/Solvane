//! What is built and laid in every dungeon, held against the rock as the
//! voxels draw it: nothing hangs in the air, no two faces share a plane.
//! `DUNGEON=<id>` checks one alone.
use super::{PreparedCave, DungeonLooks, DungeonProps, Warren};
use engine::prelude::*;
use engine::solids::Solid;
use solvane_areas::dungeon::PieceKind;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The middle and half size of a room where things are meant to float.
type Aloft = (Vec3, Vec3);
type Pieces = Vec<(String, PreparedMesh, Place)>;

/// What stops a walker in a dungeon: the boxes laid by hand, and the bodies
/// read off its props and its built things.
struct Stops {
    laid: Vec<(Place, Vec3)>,
    read: Vec<Solid>,
    /// The props that give way on purpose.
    soft: Vec<String>,
    /// Whether anyone can come near a point.
    walked: Box<dyn Fn(Vec3) -> bool + Send + Sync>,
    /// A realm's stone counts by itself: its many columns end a finger's
    /// breadth out of the ground, and other places have no such leave.
    realm: bool,
}

/// Hands `check` each dungeon's id, its middle, its pieces about that middle,
/// whether a point there lies in rock or earth, its weightless rooms, and what
/// stops a walker, about that middle too.
fn each_dungeon(
    mut check: impl FnMut(
        &str,
        Vec3,
        Pieces,
        Arc<dyn Fn(Vec3) -> bool + Send + Sync>,
        &[Aloft],
        Stops,
    ) -> EngineResult<()>,
) -> EngineResult<()> {
    let only = crate::faults::Only::whole("DUNGEON");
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
        if !only.wants(w.id()) {
            continue;
        }
        let looks = DungeonLooks::for_warren(&data.join("looks/dungeons"), w)?;
        let props = DungeonProps::load(&looks, &models)?;
        crate::flicker::notes();
        let cave = PreparedCave::prepare(w, &looks, &|x, z| land.drawn_height(x, z), &Default::default())?;
        let mut all: Vec<(String, &PreparedMesh, Place)> = vec![];
        for (name, places) in &cave.stands {
            for mesh in &props.meshes[name] {
                all.extend(places.iter().map(|at| (called(name, w, at.position), mesh, *at)));
            }
        }
        for (k, (mesh, places)) in cave.glows.iter().enumerate() {
            all.extend(places.iter().map(|at| (format!("built {k}"), mesh, *at)));
        }
        for (k, wheel) in cave.rotors.iter().enumerate() {
            let (mesh, at) = wheel.part();
            all.push((format!("wheel {k}"), mesh, at));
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
                (name, mesh.clone(), at)
            })
            .collect();
        let realm = w.realm().is_some();
        let (ways, id, w, earth) = (w.clone(), w.id().to_owned(), w.clone(), earth.clone());
        let rock = move |p: Vec3| in_rock(&w, &earth, p + middle);
        let walked = Box::new(move |p: Vec3| super::stops::walked(&ways, p + middle));
        let mut stops = Stops { laid: cave.solids.clone(), read: cave.bodies.clone(), soft: vec![], walked, realm };
        stops.soft.extend(props.bodies.iter().filter(|(_, b)| b.is_empty()).map(|(name, _)| name.clone()));
        for (name, places) in &cave.stands {
            stops.read.extend(crate::prop_bodies::solids(&props.bodies[name], places));
        }
        stops.laid.iter_mut().for_each(|(at, _)| at.position -= middle);
        for s in &mut stops.read {
            match s {
                Solid::Post { foot, .. } => *foot -= middle,
                Solid::Box { center, .. } => *center -= middle,
            }
        }
        check(&id, middle, pieces, Arc::new(rock), &aloft, stops)?;
    }
    Ok(())
}

/// What a thing set at `p` goes by: a boat or a lily pad, on the water with no
/// floor near, is `afloat`.
fn called(name: &str, w: &Warren, p: Vec3) -> String {
    let deep = w.drawn_open([p.x, p.y - 0.3, p.z]) > 0.;
    let floats = w.water_level(p.x, p.z).is_some_and(|l| deep && (-0.05..0.5).contains(&(l - p.y)));
    if floats { format!("afloat {name}") } else { name.to_owned() }
}

/// Under the land the voxels' own surface counts, over it the land's.
fn in_rock(w: &Warren, earth: &crate::land::Land, p: Vec3) -> bool {
    earth.solid(p) || (p.y < earth.drawn_height(p.x, p.z) && w.drawn_open(p.to_array()) <= 0.)
}

/// A box on the ground: its middle, half sizes and yaw.
type Block = (Vec3, Vec3, f32);

/// The shortest way over the ground that takes `b` out of the upright box
/// `a`, or none where they stand apart.
fn way_out(a: &Block, b: &Block) -> Option<Vec3> {
    if a.1.y + b.1.y <= (a.0.y - b.0.y).abs() {
        return None;
    }
    let axes = |k: &Block| [Vec3::X, Vec3::Z].map(|v| Quat::from_rotation_y(k.2.to_radians()) * v);
    let ([ax, az], [bx, bz]) = (axes(a), axes(b));
    let ways = [ax, az, bx, bz].map(|along| {
        let half = |x: Vec3, z: Vec3, h: Vec3| x.dot(along).abs() * h.x + z.dot(along).abs() * h.z;
        let off = (b.0 - a.0).dot(along);
        along * off.signum() * (half(ax, az, a.1) + half(bx, bz, b.1) - off.abs()).max(0.)
    });
    let way = ways.into_iter().min_by(|a, b| a.length().total_cmp(&b.length()))?;
    (way.length() > 0.).then_some(way)
}

#[test]
fn a_box_is_led_out_of_another_the_short_way() {
    let a = (Vec3::ZERO, Vec3::new(2., 1., 1.), 0.);
    let way = way_out(&a, &(Vec3::new(0.4, 0., 1.5), Vec3::ONE, 0.)).unwrap();
    assert!((way - Vec3::Z * 0.5).length() < 1e-5, "{way}");
    assert!(way_out(&a, &(Vec3::new(3.3, 0., 2.3), Vec3::ONE, 45.)).is_none());
    assert!(way_out(&a, &(Vec3::Y * 2.1, Vec3::ONE, 30.)).is_none());
}

/// Furniture and creatures keep out of the altars, chests and reliquaries of its room.
#[test]
#[ignore = "slow: dresses every dungeon and loads its props"]
fn nothing_stands_in_an_altar_or_a_chest() -> EngineResult<()> {
    use solvane_areas::dungeon::FixtureKind;
    const DEEP_M: f32 = 0.06;
    /// Half as wide as a stout creature.
    const BODY_M: f32 = 0.8;
    let only = crate::faults::Only::whole("DUNGEON");
    let data = solvane_base::repo::data();
    let models = solvane_base::repo::game().join("assets/props");
    let land = crate::land::game_continent(&data, crate::land::game_area()?, 8.)?;
    let camps = crate::encounters::EncountersFile::load(&data.join("encounters.json")).map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    let mut stuck = 0;
    for w in &land.dungeons {
        if !only.wants(w.id()) {
            continue;
        }
        let of_delve = w.delve().into_iter().flat_map(|d| &d.fixtures);
        let fixed: Vec<(&str, Block)> = (w.fittings.fixtures.iter().chain(of_delve))
            .filter_map(|fx| {
                let half = match fx.kind {
                    FixtureKind::KeySource { lever: None, .. } | FixtureKind::Reliquary { .. } => Vec3::new(0.75, 0.6, 0.4),
                    FixtureKind::Chest { .. } => Vec3::new(0.463, 0.22, 0.284),
                    _ => return None,
                };
                Some((fx.id.as_str(), (Vec3::from_array(fx.at) + Vec3::Y * half.y, half, fx.yaw_deg)))
            })
            .collect();
        if fixed.is_empty() {
            continue;
        }
        let looks = DungeonLooks::for_warren(&data.join("looks/dungeons"), w)?;
        let props = DungeonProps::load(&looks, &models)?;
        let cave = PreparedCave::prepare(w, &looks, &|x, z| land.drawn_height(x, z), &Default::default())?;
        let mut blocks: Vec<(String, Block)> = vec![];
        for (name, places) in &cave.stands {
            let (lo, hi) = (props.meshes[name].iter().flat_map(|m| &m.built().positions))
                .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            for at in places {
                let size = at.stretch * at.scale;
                let half = (hi - lo) * 0.5 * size;
                let turn = Quat::from_rotation_y(at.yaw_degrees.to_radians());
                let block = (at.position + turn * ((hi + lo) * 0.5 * size), half, at.yaw_degrees);
                blocks.push((name.clone(), block));
            }
        }
        for camp in camps.maps.get(w.id()).iter().flat_map(|m| &m.camps) {
            for (i, mob) in camp.mobs.iter().enumerate() {
                let ([x, z], Some(y)) = camp.home(i) else { continue };
                blocks.push((mob.creature.clone(), (Vec3::new(x, y + 1., z), Vec3::new(BODY_M, 1., BODY_M), 0.)));
            }
        }
        for ((name, block), (id, f)) in blocks.iter().flat_map(|b| fixed.iter().map(move |f| (b, f))) {
            if let Some(way) = way_out(block, f).filter(|way| way.length() > DEEP_M) {
                stuck += 1;
                println!("{}: {name} at {:.1} stands in {id}, which is out of it {way:.2} further", w.id(), block.0);
            }
        }
    }
    assert_eq!(stuck, 0, "props that stand in an altar or a chest (printed above)");
    Ok(())
}

#[test]
#[ignore = "slow: carves the continent's dungeons and builds their wonders"]
fn no_wonder_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    let only = crate::faults::Only::whole("DUNGEON");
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
        if file.places.is_empty() || !only.wants(w.id()) {
            continue;
        }
        let warrens = vec![w.clone()];
        let prepared = crate::wonders::prepare(&file, &warrens).unwrap();
        let mut world = World::new();
        crate::wonders::Wonders::spawn(&mut world, prepared, warrens)?;
        let (rock, scan) = (|p: Vec3| in_rock(w, &earth, p), engine::world::WorldScan::default());
        // The rim of a crack in a roof is made for the eye below it.
        let no_eye_above = |p: Vec3| rock(p) || !crate::faults::seen_from_above(&rock, p);
        faults += crate::faults::hanging(w.id(), &world, &rock, scan)
            + crate::faults::flickering(w.id(), &world, &rock, scan, 0.02)
            + crate::faults::inside_out(w.id(), &world, &scan, (&[], Vec3::ZERO), &no_eye_above);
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
    each_dungeon(|id, middle, pieces, rock, aloft, _| {
        let mut check = engine::floating::FloatCheck::new(move |p| rock(p));
        // (Turning parts are fish too, and mill wheels have their own axles.)
        let free = |name: &str| name.starts_with("afloat ") || name.starts_with("wheel ");
        for (name, mesh, at) in pieces.into_iter().filter(|(name, ..)| !free(name)) {
            check.add_built(name, wood_of(mesh.built().clone()), at.to_matrix());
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

/// How far the ground lies below the corners of a thing's foot: a wide lamp set
/// by the height under its middle alone hangs on the downhill side.
#[test]
#[ignore = "slow: dresses every dungeon of Veridia"]
fn what_stands_in_a_dungeon_stands_on_all_of_its_foot() -> EngineResult<()> {
    let mut hanging = 0;
    each_dungeon(|id, middle, pieces, rock, _, _| {
        // The points of every whole thing: a prop may be made of several meshes.
        let mut things: BTreeMap<(String, [u32; 3]), Vec<Vec3>> = BTreeMap::new();
        for (name, mesh, at) in pieces {
            // What the game builds on the spot, and what is laid askew.
            let at = at.to_matrix();
            if name == "ring" || name.contains(' ') || at.y_axis.normalize().y < 0.999 {
                continue;
            }
            let mesh = mesh.built();
            let spot = at.w_axis.truncate().to_array().map(f32::to_bits);
            things.entry((name, spot)).or_default().extend(mesh.positions.iter().map(|p| at.transform_point3(*p)));
        }
        for ((name, spot), all) in things {
            let foot = all.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            let gaps: Vec<f32> = (all.iter().filter(|p| p.y < foot + 0.03))
                .filter_map(|p| {
                    let mut down = (0..30).map(|k| k as f32 * 0.02);
                    down.find(|d| rock(*p - Vec3::Y * *d))
                })
                .collect();
            // (Nothing under it for 60 cm: it floats or stands on something else.)
            let Some(most) = gaps.iter().copied().reduce(f32::max) else { continue };
            let least = gaps.iter().copied().fold(f32::MAX, f32::min);
            // (A dip narrower than the measuring points may stay under it.)
            if most > 0.15 {
                hanging += 1;
                let at = Vec3::from_array(spot.map(f32::from_bits)) + middle;
                println!("{id}: {name} at {at:.1}: {least:.2} to {most:.2} m under its foot");
            }
        }
        Ok(())
    })?;
    assert_eq!(hanging, 0, "things with air under their foot (printed above)");
    Ok(())
}

#[test]
#[ignore = "slow: dresses every dungeon of Veridia"]
fn no_face_of_a_dungeon_flickers() -> EngineResult<()> {
    let (mut worst, mut causes) = ((0., String::new()), 0);
    each_dungeon(|id, middle, pieces, rock, _, _| {
        let notes = crate::flicker::notes();
        // (In a world, which knows every piece's texture and tint: two surfaces
        // of one colour and different stuff flicker too.)
        let mut world = World::new();
        for (name, mesh, at) in pieces {
            let piece = world.place_prepared(mesh, at)?;
            world.set_name(piece, name);
        }
        let scan = engine::world::WorldScan {
            max_triangles: 40_000_000,
            ..Default::default()
        };
        let found = world.find_z_fighting_with(&scan);
        assert!(found.notes.is_empty(), "{id}: {:?}", found.notes);
        println!("{id}, places from {middle}: {}", found.summary(25));
        causes += crate::flicker::Flickers::in_world(&world, &notes, middle, "-", |_| false).print(id, (120, 0.9));
        let no_eye_above = |p: Vec3| rock(p) || !crate::faults::seen_from_above(&*rock, p);
        causes += crate::faults::inside_out(id, &world, &scan, (&notes, middle), &no_eye_above);
        for s in found.spots(2.) {
            if s.area > worst.0 {
                worst = (s.area, id.to_owned());
            }
        }
        Ok(())
    })?;
    // (A strip a hand high between two terrace stones may stay.)
    assert!(worst.0 < 0.3, "{:.2} m² flickers in {}", worst.0, worst.1);
    // (Many small ones of one cause: the collars round every pillar of a cellar.)
    assert_eq!(causes, 0, "causes with too many flickering pairs, and bodies inside out, listed above");
    Ok(())
}

#[test]
#[ignore = "slow: builds the keep, the abbey and the estate"]
fn no_built_site_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    use super::{keep, thornwall, veyn};
    use crate::host::{Host, OpenGround};
    let bad = |e: String| EngineError::InvalidValue(e);
    let only = crate::faults::Only::whole("DUNGEON");
    let data = solvane_base::repo::data();
    let land = crate::land::game_continent(&data, crate::land::game_area()?, 8.)?;
    let mut faults = 0;
    for site in ["keep", "veyn", "thornwall"] {
        if !only.wants(site) {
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
        let ground = |p: Vec3| p.y <= land.drawn_height(p.x, p.z);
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
    faults += crate::faults::inside_out(site, world, &scan, (&[], Vec3::ZERO), ground);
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

/// Whatever looks solid stops who comes.
#[test]
#[ignore = "slow: dresses every dungeon of Veridia"]
fn nothing_solid_in_a_dungeon_is_walked_through() -> EngineResult<()> {
    let mut faults = 0;
    each_dungeon(|id, middle, pieces, rock, _, solids| {
        let mut world = World::new();
        for (name, mesh, at) in pieces {
            let piece = world.place_prepared(mesh, at)?;
            world.set_passable(piece, solids.soft.iter().any(|s| name.trim_start_matches("afloat ") == s))?;
            let name = if solids.realm { format!("realm {name}") } else { name };
            world.set_name(piece, name);
        }
        println!("{id}: {} boxes laid by hand, {} read off what is drawn", solids.laid.len(), solids.read.len());
        let mut squares: BTreeMap<[i32; 3], usize> = BTreeMap::new();
        for s in &solids.read {
            let c = match *s { Solid::Post { foot, .. } => foot, Solid::Box { center, .. } => center };
            *squares.entry([c.x, c.y, c.z].map(|v| (v / 24.).floor() as i32)).or_default() += 1;
        }
        println!("{id}: at most {:?} in 24 m", squares.values().max());
        for (at, half) in solids.laid {
            world.add_collider_box(at, half)?;
        }
        world.add_solids(solids.read)?;
        let scan = engine::world::WorldScan { max_triangles: 40_000_000, ..Default::default() };
        println!("{id}, places from {middle}");
        faults += crate::faults::walk_through(("dungeon", id), &mut world, &|p| !(solids.walked)(p) || rock(p), scan);
        Ok(())
    })?;
    assert_eq!(faults, 0, "things one walks through, printed above");
    Ok(())
}
