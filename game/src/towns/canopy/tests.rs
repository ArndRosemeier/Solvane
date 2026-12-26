use super::*;
use crate::towns::{MapTowns, NearTowns};
use std::sync::Arc;

#[test]
#[ignore = "slow: build both Emerald Reach capitals, their physical decks and water"]
fn canopy_towns_keep_the_upper_floor_and_release_the_river() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    let rules = solvane_rules::test_rules();
    let book =
        solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), &rules)
            .unwrap();
    let towns = Arc::new(MapTowns::new(land.clone()));
    assert_eq!(land.groves.len(), 2);
    let encounters =
        crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    let gate = crate::gate::Land::new(land.clone(), towns.clone(), &encounters);
    let list = solvane_areas::destinations::Destinations::load(&data, "veridia").unwrap();
    let list = crate::gate::with_found(list, &land, &encounters, &rules.bestiary.bosses);
    check_well_stops(&land, &towns, &gate)?;
    let mut world = World::new();
    let mut stream = NearTowns::new(towns.clone());
    let count = world.entity_count();
    for site in &land.groves {
        let id = &land.map.places[site.town].id;
        let spot = list
            .destinations
            .iter()
            .find(|d| d.spot.place.as_ref() == Some(id) && d.spot.spot.as_deref() == Some("canopy"))
            .unwrap();
        let feet = Vec3::from_array(gate.start(&spot.spot).unwrap().at);
        let district = District::new(*site, &land);
        let sites = district.sites()?;
        check_banks(&district, &sites, &land);
        let cold = MapTowns::new(land.clone());
        assert!((cold.restore_floor(feet.to_array()) - feet.y).abs() < 0.05);
        let ground = land.drawn_height(feet.x, feet.z);
        assert!(feet.y - ground > 20.);
        assert!((cold.restore_floor([feet.x, ground, feet.z]) - ground).abs() < 0.05);
        assert_eq!(
            stream.draw_now(&mut world, feet)?.as_deref(),
            Some(id.as_str())
        );
        check_river(&world, &land, *site)?;
        assert_eq!(world.fx_volumes().len(), 12);
        assert!(!world.solid_blocks(feet, 0.35));
        let deck = towns
            .canopies
            .iter()
            .find(|d| d.site.town == site.town)
            .unwrap();
        check_approach(&world, deck, &land)?;
        assert_eq!(&towns.district_at(feet.to_array()).unwrap().id, id);
        assert!(towns.district_at([feet.x, ground, feet.z]).is_none());
        let trunk = deck.origin() + sites[0].base.position + Vec3::Y * 10.;
        assert!(towns.blocks_sight(trunk - Vec3::X * 10., trunk + Vec3::X * 10.));
        let town = towns.plan_of(id).unwrap();
        let (market, _) = crate::gate::market_spot(&town.plan).unwrap();
        let [x, _, z] = site.entry;
        let [mx, mz] = market.map(|v| v as f32);
        let streets = towns.walk_at([mx, mz]).expect("market street");
        assert!(
            streets.path([mx, mz], [x, z], 500_000).is_some(),
            "no walk from {id} market"
        );
        let posts = crate::townsfolk::town_posts(&town.plan, &book, id, &land.map).unwrap();
        let place = &land.map.places[site.town];
        let mut visited = 0;
        for (person, post) in posts {
            if person.venue().is_none() {
                continue;
            }
            visited += 1;
            let [x, z, yaw] = post.spot;
            let y = post.height(Some(&town.plan), &|x, z| land.height(x, z))?;
            let stand = Vec3::new(x as f32, y, z as f32);
            let stop = list
                .destinations
                .iter()
                .find(|d| {
                    d.spot.place.as_ref() == Some(id) && d.spot.spot.as_ref() == Some(&person.post)
                })
                .expect("venue destination");
            let visit = Vec3::from_array(gate.start(&stop.spot).unwrap().at);
            let face = Vec3::new(yaw.cos() as f32, 0., yaw.sin() as f32);
            assert!(visit.distance(stand + face * crate::townsfolk::TALK_FRONT_M as f32) < 0.06);
            for pos in [stand, visit] {
                assert!(!world.solid_blocks(pos, 0.35), "{} at {pos:?}", person.id);
                assert!((cold.restore_floor(pos.to_array()) - y).abs() < 0.05);
            }
            check_journey(&world, &towns, deck, visit, &person.id)?;
        }
        if site.style == Style::Crystal {
            assert_eq!(visited, 0, "upper venues are hostile");
            for venue in &place.venues {
                let key = format!("venue:{}", venue.id);
                let stop = list
                    .destinations
                    .iter()
                    .find(|d| {
                        d.spot.place.as_ref() == Some(id) && d.spot.spot.as_ref() == Some(&key)
                    })
                    .unwrap();
                let visit = Vec3::from_array(gate.start(&stop.spot).unwrap().at);
                assert!(!world.solid_blocks(visit, 0.35), "{key} at {visit:?}");
                check_journey(&world, &towns, deck, visit, &key)?;
            }
        } else {
            assert_eq!(visited, place.venues.len());
            assert!(visited >= 7);
        }
        if site.style == Style::Arbor {
            // The ring below is a shorter crossing. Force a trip up each
            // spiral by choosing the actual crest instead of a nearby shop.
            let mut climbs = 0;
            for line in deck.warm()?.network.walks() {
                let top = *line.iter().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
                if top.y > line.first().unwrap().y.max(line.last().unwrap().y) + 10. {
                    check_journey(&world, &towns, deck, top, "high walk")?;
                    climbs += 1;
                }
            }
            assert_eq!(climbs, 3);
        }
        check_settling(&mut world, feet, id)?;
        for _ in 0..10000 {
            stream.update(&mut world, &[Vec3::new(-30000., 0., -30000.)])?;
            if !stream.take_gone().is_empty() {
                break;
            }
        }
        assert_eq!(world.entity_count(), count);
        assert!(world.still_waters().is_empty());
        assert_eq!(world.fx_volumes().len(), 0);
        assert_eq!(world.particles_mut().running(), 0);
    }
    Ok(())
}

fn check_approach(world: &World, d: &District, land: &Continent) -> EngineResult<()> {
    let a = Vec3::from_array(d.site.entry);
    let target = d.sites()?[0].terrace.center + d.origin();
    let direction = (target - a).with_y(0.).normalize();
    let b = target - direction * 32.;
    let floor = &d.warm()?.floor;
    // Follow the centre by finding the opening underfoot at each step.
    // The span bows sideways, so look both sides of the previous sample.
    let side = Vec3::Y.cross(direction);
    let mut off = 0.;
    let n = (a.distance(b) * 2.) as usize;
    for i in 1..n {
        let p = a.lerp(b, i as f32 / n as f32);
        let mut hits = Vec::new();
        for j in -12..=12 {
            let shift = off + j as f32 * 0.25;
            let q = p + side * shift - d.origin();
            if let Some(y) = floor.height_at(q.x, q.z, q.y - 1., q.y + 7.) {
                hits.push((shift, q.with_y(y) + d.origin()));
            }
        }
        assert!(!hits.is_empty(), "lost climbing street at {p:?}");
        let (x, feet) = hits[hits.len() / 2];
        off = x;
        assert!((d.floor(feet.to_array(), false).unwrap() - feet.y).abs() < 0.05);
        let ground = land.drawn_height(feet.x, feet.z);
        assert!(
            ground <= feet.y + 0.25,
            "ground {ground} through ascent at {feet:?}"
        );
        assert!(
            !world.solid_blocks(feet, 0.32),
            "blocked ascent at {feet:?}"
        );
    }
    Ok(())
}

fn check_river(world: &World, land: &Continent, site: Grove) -> EngineResult<()> {
    use solvane_areas::continent::canopy::FALLS;
    let pools = world.still_waters();
    assert_eq!(pools.len(), FALLS.len() + 1);
    for drop in FALLS {
        for fall in river::sheets(site, drop, 1) {
            let lip = fall.lip;
            let impact = fall.impact()?;
            for side in [-0.3, 0., 0.3] {
                let x = lip.x + side * fall.width;
                for p in [lip + Vec3::Z * 1.5, impact] {
                    let y = pools
                        .iter()
                        .find_map(|(_, pool)| pool.surface_at(x, p.z))
                        .expect("unbroken river");
                    assert!((y - p.y).abs() < 0.01, "sheet at {p:?}, pool at {y}, x {x}");
                    assert_eq!(land.water_level(x, p.z), Some(y));
                }
            }
        }
    }
    Ok(())
}

fn check_journey(
    world: &World,
    towns: &Arc<MapTowns>,
    d: &District,
    visit: Vec3,
    id: &str,
) -> EngineResult<()> {
    super::super::district_tests::round_trip(world, towns, d.site.entry, visit, id, |p| {
        d.floor(p, false)
    })
}

fn check_banks(district: &District, sites: &[city::Site], land: &Continent) {
    let site = &district.site;
    if site.style == Style::Arbor {
        let heart = district.origin() + city::HEART;
        for x in [-23., 0., 23.] {
            for z in [-23., 0., 23.] {
                let p = heart + Vec3::new(x, 0., z);
                let ground = land.height(p.x, p.z);
                assert!(ground > site.level(p.z) + 2., "wet heart tree at {p:?}");
            }
        }
    }
    for tree in sites {
        let root = district.origin() + tree.base.position;
        for l in tree
            .tree
            .limbs()
            .iter()
            .filter(|l| l.kind == great_tree::LimbKind::Root)
        {
            let tip = root + l.joints.last().unwrap().center;
            assert!(
                land.height(tip.x, tip.z) >= tip.y,
                "exposed root tip {tip:?}"
            );
        }
        assert!(
            land.height(root.x, root.z) >= root.y,
            "floating root at {root:?}"
        );
    }
}

#[test]
#[ignore = "slow: survey the full Emerald Reach canopy"]
fn sylvaris_survey() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = crate::land::game_continent(&data, crate::land::game_area()?, 8.)?;
    let site = *land
        .groves
        .iter()
        .find(|g| matches!(g.style, Style::Crystal))
        .unwrap();
    let d = District::new(site, &land);
    let b = d.prepare(&land)?;
    let mut world = World::new();
    world.add_solids(b.solids)?;
    for (solid, mesh) in [b.deck.unwrap(), b.wells.unwrap().0] {
        let id = world.place_prepared(mesh, b.at)?;
        world.add_body(id, Body::fixed().shape(solid))?;
    }
    let mut failed = false;
    for w in &d.city.wells {
        assert!(
            w.lip.y > w.foot.y + 4.,
            "{} from {:?} to {:?}",
            w.name,
            w.foot,
            w.lip
        );
        for i in 0..=100 {
            let p = w.foot.lerp(w.lip, i as f32 * 0.01);
            if world.solid_blocks(p, 0.42)
                || (p.y > w.foot.y + 2.1 && d.floor(p.to_array(), false).is_some())
            {
                eprintln!("blocked shaft at {p:?}");
                failed = true;
                break;
            }
        }
        if let Err(e) = ride(&mut world, w) {
            eprintln!("ride {e}");
            failed = true;
        }
        if w.free_standing {
            continue;
        }
        let dir = w.outward;
        for j in -1..=1 {
            let foot = w.lip - dir * 20. - Vec3::Y * 1.84 + w.side() * j as f32;
            let good = (0..=50).all(|i| {
                let t = i as f32 * 0.25;
                let p = foot - dir * t + Vec3::Y * (1.84 * ((7. - t) / 5.).clamp(0., 1.));
                !world.solid_blocks(p, 0.42) && (j != 0 || d.floor(p.to_array(), false).is_some())
            });
            assert!(good, "blocked exit {} at {j}", w.name);
        }
    }
    let rules = solvane_rules::test_rules();
    for i in 0..=248 {
        let t = i as f32 * 0.25;
        let x = 144. + t - (t - 12.5).clamp(0., 10.);
        let z = 384. - (t - 12.5).clamp(0., 10.);
        let y = 101. + 1.84 * ((x - 145.) / 5.).clamp(0., 1.);
        let at = d.origin() + Vec3::new(x, y, z);
        if world.solid_blocks(at, 0.42) || d.floor(at.to_array(), false).is_none() {
            eprintln!("blocked summit approach {at:?}");
            failed = true;
        }
    }
    for lock in crate::sylvaris::locks() {
        for local in [lock.source, lock.gate] {
            let p = d.origin() + Vec3::from_array(local);
            if world.solid_blocks(p, 0.4) || d.floor(p.to_array(), false).is_none() {
                eprintln!("bad lock {} {p:?}", lock.id);
                failed = true;
            }
        }
    }
    for cache in crate::sylvaris::treasure(&land, &rules).unwrap() {
        let p = Vec3::from_array(cache.at);
        if d.floor(cache.at, false).is_none()
            || world.solid_blocks(p, 0.42)
            || d.city.fields.covers(cache.at)
        {
            eprintln!("bad cache {} {p:?}", cache.id);
            failed = true;
        }
    }
    let mut camps = Vec::new();
    crate::sylvaris::populate(&land, &mut camps);
    let looks = crate::encounters::CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
    for c in camps {
        crate::encounters::check_camp(&c, &rules, &looks).unwrap();
        if let Some(e) = patrol_off_the_decks(&c, &d, &world) {
            eprintln!("bad patrol {} {e}", c.id);
            failed = true;
        }
        // Every mob where the game puts it (`Camp::home`: a patrol's in its
        // file), on the floor the game finds there while loading.
        for k in 0..c.mobs.len() {
            let ([x, z], near) = c.home(k);
            let y = near.unwrap_or_else(|| land.height(x, z));
            let p = Vec3::new(x, y, z);
            if world.solid_blocks(p, 0.4)
                || d.city.fields.covers(p.to_array())
                || land.height(x, z) > y + 0.25
                || (near.is_some() && d.floor(p.to_array(), true).is_none())
            {
                eprintln!("bad camp {} {p:?}", c.id);
                failed = true;
            }
        }
    }
    for j in 0..=96 {
        let p = d.origin() + Vec3::new(4., -52. + j as f32 / 6., 19. + j as f32 / 3.);
        if land.height(p.x, p.z) > p.y + 0.2 {
            eprintln!("rock on stair {p:?}");
            failed = true;
            break;
        }
    }
    assert!(!failed);
    Ok(())
}

/// Where a patrol on the decks would leave them: every half metre of its way,
/// both ways, each mob at its place in the file (or turned about) must stand
/// on a deck near the head's height, clear of solids and of the fields.
fn patrol_off_the_decks(
    c: &crate::encounters::Camp,
    d: &District,
    world: &World,
) -> Option<String> {
    let p = c.patrol.as_ref()?;
    let floors = p.floors.as_ref()?;
    let bend = |i: usize| Vec3::new(c.at[0] + p.route[i][0], floors[i], c.at[1] + p.route[i][1]);
    for i in 0..p.route.len() - 1 {
        let (a, b) = (bend(i), bend(i + 1));
        let steps = (a.distance(b) / 0.5).ceil() as usize;
        for k in 0..=steps {
            let head = a.lerp(b, k as f32 / steps as f32);
            for way in [b - a, a - b] {
                let fwd = Vec3::new(way.x, 0., way.z).normalize();
                let right = Vec3::new(-fwd.z, 0., fwd.x);
                for (m, sign) in c.mobs.iter().flat_map(|m| [(m, 1.), (m, -1.)]) {
                    let at = head + (right * m.at[0] - fwd * m.at[1]) * sign;
                    let Some(h) = d.floor((at + Vec3::Y * 0.4).to_array(), false) else {
                        return Some(format!("no deck at {at:?}, bend {i}, place {:?}", m.at));
                    };
                    let feet = Vec3::new(at.x, h, at.z);
                    if (h - head.y).abs() > 1.
                        || world.solid_blocks(feet, 0.4)
                        || d.city.fields.covers(feet.to_array())
                    {
                        return Some(format!("blocked at {feet:?}, bend {i}, place {:?}", m.at));
                    }
                }
            }
        }
    }
    None
}

fn ride(world: &mut World, w: &crate::sylvaris::Well) -> EngineResult<()> {
    let me = world.spawn(Shape::box_at(
        (0., 0.9, 0.),
        (0.6, 1.8, 0.6),
        rgb(255, 255, 255),
    )?);
    let at = w.foot + Vec3::Y * 0.1;
    world.set_place(me, Place::new(at.x, at.y, at.z))?;
    world.add_character(me, Character::default().swims().climb(Climb::default()))?;
    let ride = crate::transit::Ride {
        ceiling: w.lip.y + 1.35,
        held: true,
        pulse: false,
    };
    for _ in 0..480 {
        ride.apply(world, me)?;
        world.tick_physics(1. / 60.);
    }
    let top = world.character(me).unwrap().feet;
    for _ in 0..90 {
        if (world.character(me).unwrap().feet - w.lip).dot(-w.outward) < 3.25 {
            ride.apply(world, me)?;
        }
        world.walk(me, -w.outward * 5.)?;
        world.tick_physics(1. / 60.);
    }
    let exit = world.character(me).unwrap().feet;
    world.despawn(me);
    if top.y < w.lip.y || (exit.y - w.lip.y).abs() > 0.25 || (exit - w.lip).dot(-w.outward) < 6. {
        return Err(EngineError::InvalidValue(format!(
            "top {top:?} exit {exit:?}"
        )));
    }
    Ok(())
}

fn check_settling(world: &mut World, feet: Vec3, id: &str) -> EngineResult<()> {
    let me = world.spawn(Shape::box_at(
        (0., 0.9, 0.),
        (0.6, 1.8, 0.6),
        rgb(255, 255, 255),
    )?);
    world.set_place(me, Place::new(feet.x, feet.y + 0.05, feet.z))?;
    world.add_character(me, Character::default().swims().climb(Climb::default()))?;
    for _ in 0..45 {
        world.walk(me, Vec3::ZERO)?;
        world.tick_physics(1. / 60.);
    }
    let y = world.world_transform(me)?.w_axis.y;
    assert!(
        (y - feet.y).abs() < 0.22,
        "{id} feet {feet:?} settled at {y}"
    );
    world.despawn(me);
    Ok(())
}

fn check_well_stops(
    land: &Continent,
    towns: &MapTowns,
    gate: &crate::gate::Land,
) -> EngineResult<()> {
    let city = crate::sylvaris::City::survey(land);
    let stops = crate::sylvaris::well_stops(land);
    assert_eq!(stops.len(), 10);
    for (well, stop) in city.wells.iter().zip(stops) {
        let start = gate.start(&stop.spot).unwrap();
        assert_eq!(towns.well_name(start.at), Some(well.name));
        let high = well.foot.lerp(well.lip, 0.6);
        assert_eq!(towns.restore_floor(high.to_array()), high.y);
    }
    Ok(())
}

/// The wells, the summit and the palace of the resonance are drawn from boxes
/// laid on each other: no two of their faces may share a plane.
#[test]
#[ignore = "slow: surveys Sylvaris on the whole continent"]
fn no_face_of_the_wells_flickers() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = crate::land::game_continent(&data, crate::land::game_area()?, 8.)?;
    let city = crate::sylvaris::City::survey(&land);
    let w = wells::build(&city)?.expect("Sylvaris has wells");
    let mut check = engine::zfight::ZFightCheck::new();
    for (name, mesh) in [("deck", w.deck), ("glow", w.glow), ("veil", w.skin)] {
        check.add_built(name, mesh.built(), Mat4::IDENTITY);
    }
    for mesh in &w.carved.opaque {
        check.add_built("carving", mesh.built(), Mat4::IDENTITY);
    }
    let found = check.run();
    println!("{}", found.summary(40));
    let worst: f64 = found.spots(2.).iter().map(|s| s.area).fold(0., f64::max);
    assert!(worst < 0.1, "{worst:.2} m² of the wells flickers");
    Ok(())
}

/// All that is built of the two cities in the trees, with the trees as they
/// stand close by and as they are drawn from afar: nothing hangs in the air,
/// no two faces share a plane, nothing is inside out.
#[test]
#[ignore = "slow: builds both canopy cities on the whole continent"]
fn no_canopy_city_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    crate::flicker::notes();
    let only = engine::env::text("FLICKER_TOWN");
    let mut faults = 0;
    for site in &land.groves {
        let id = &land.map.places[site.town].id;
        if only.as_ref().is_some_and(|o| o != id) {
            continue;
        }
        let b = District::new(*site, &land).prepare(&land)?;
        let at = b.at.to_matrix();
        let mut pieces = vec![];
        let built = (b.deck.iter().map(|(_, m)| ("deck", m)))
            .chain(
                b.wells
                    .iter()
                    .flat_map(|((_, deck), glow, _)| [("wells", deck), ("glow", glow)]),
            )
            .chain(b.opaque.iter().enumerate().map(|(k, m)| {
                // The ivy comes last of what the city hands over, before our own piece.
                let ivy = k + 2 == b.opaque.len();
                (if ivy { "ivy" } else { "built" }, m)
            }))
            .chain(b.panes.iter().map(|m| ("pane", m)));
        for (k, (name, mesh)) in built.enumerate() {
            pieces.push((format!("{name} {k}"), mesh.built().clone(), at));
        }
        for (far, seen) in [(false, "close by"), (true, "from afar")] {
            let mut all = pieces.clone();
            for (k, (levels, at)) in b.trees.iter().enumerate() {
                let (mesh, _) = &levels[if far { levels.len() - 1 } else { 0 }];
                all.push((format!("tree {k}"), mesh.built().clone(), at.to_matrix()));
            }
            faults += city_faults(&format!("{id} {seen}"), all, &land, !far);
        }
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}

/// Prints and counts what is wrong with a city's pieces.
fn city_faults(
    name: &str,
    pieces: Vec<(String, engine::mesh::BuiltMesh, Mat4)>,
    land: &Arc<Continent>,
    close: bool,
) -> usize {
    // The city stands far above the land, and a height costs a lot: only what
    // comes near the land's height in its cell asks for the exact one.
    let ground = land.clone();
    let cells = std::sync::Mutex::new(std::collections::HashMap::new());
    let mut float = engine::floating::FloatCheck::new(move |p| {
        let cell = [(p.x / 4.).floor() as i32, (p.z / 4.).floor() as i32];
        let known = cells.lock().unwrap().get(&cell).copied();
        let near = known.unwrap_or_else(|| {
            let h = ground.height(cell[0] as f32 * 4. + 2., cell[1] as f32 * 4. + 2.);
            cells.lock().unwrap().insert(cell, h);
            h
        });
        p.y < near + 15. && p.y <= ground.drawn_height(p.x, p.z)
    });
    let mut flicker = engine::zfight::ZFightCheck::new();
    let mut faults = 0;
    for (piece, mesh, at) in pieces {
        if close {
            let found = engine::inside_out::find(&mesh);
            if !found.is_empty() {
                faults += 1;
                println!("{name}: {piece} has {} bodies inside out", found.len());
            }
            flicker.add_built(piece.clone(), &mesh, at);
        }
        float.add_built(piece, mesh, at);
    }
    if close {
        let found = flicker.run();
        for s in found
            .spots(0.5)
            .iter()
            .filter(|s| !s.same_look && s.area > 0.02)
        {
            faults += 1;
            let of = s.sources.map(|k| found.source_name(k));
            println!(
                "{name}: {:.2} m² flickers at {:.2} facing {:.1} {of:?}",
                s.area, s.at, s.normal
            );
        }
    }
    let found = float.run();
    // Leaves need not touch: a strand of ivy is a row of cards, a crown a
    // cloud of them. The fragment between the two broken wells is held by them.
    let broken = crate::sylvaris::City::survey(land);
    let broken = |c: Vec3| {
        let mut wells = broken.wells.iter();
        wells.any(|w| w.free_standing && !w.loft && !w.gallery && c.distance(w.lip) < 14.)
    };
    let meant = |i: &engine::floating::Island| {
        let all = |of: &str| {
            i.sources
                .iter()
                .all(|s| found.source_name(*s).starts_with(of))
        };
        all("ivy") || (all("tree") && i.triangles < 40) || broken(i.centre())
    };
    for i in found.hanging().filter(|i| i.size() > 0.3 && !meant(i)) {
        faults += 1;
        let of: Vec<_> = i
            .sources
            .iter()
            .take(3)
            .map(|s| found.source_name(*s))
            .collect();
        println!(
            "{name}: {:.2} hangs at {:.2}, {} triangles, next {:?}, ground {:?} below {of:?}",
            i.hi - i.lo,
            i.centre(),
            i.triangles,
            i.nearest,
            i.drop
        );
    }
    faults
}

/// The summit and the palace by themselves: no two faces fight over one
/// place, no body is inside out, and nothing hangs in the air unheld.
#[test]
#[ignore = "slow: carves the summit of Sylvaris and searches it for faults"]
fn no_face_of_the_summit_flickers_and_nothing_hangs() -> EngineResult<()> {
    use crate::flicker;
    let done = carvings()?;
    let notes = flicker::notes();
    let mut world = World::new();
    let mut check = engine::floating::FloatCheck::new(|_| false);
    let count: usize = done.opaque.iter().chain(&done.panes).chain(&done.stained).map(|m| m.triangle_count()).sum();
    println!("{count} triangles");
    for (name, mesh) in ["marble", "paving", "night", "gilt", "light"].into_iter().zip(done.opaque) {
        check.add_built(name, mesh.built().clone(), Mat4::IDENTITY);
        let id = world.place_prepared(mesh, Place::default())?;
        world.set_name(id, name);
    }
    // A pair of shutters as they stand closed in the gallery.
    for (x, turn) in [(-1.5, 0.), (1.5, 180.)] {
        for mesh in shutter::Shutter::prepare()?.carved {
            let id = world.place_prepared(mesh, Place::new(x, 0., -60.).with_yaw_deg(turn))?;
            world.set_name(id, "shutter");
        }
    }
    let found = flicker::Flickers::in_world(&world, &notes, Vec3::ZERO, "carving", |_| false);
    let mut causes = found.print("summit", (60, 0.9));
    let all = engine::world::WorldScan { max_triangles: 60_000_000, ..Default::default() };
    causes += crate::faults::inside_out("summit", &world, &all, (&notes, Vec3::ZERO));
    let found = check.run();
    let mut hanging = 0;
    for i in found.hanging().filter(|i| i.size() > 0.1 && i.nearest.is_none_or(|n| n > 0.02)) {
        let by = flicker::makers(&notes, i.lo, i.hi);
        println!("{:.2} m across at {:.2}, next {:?} [{by}]", i.size(), i.centre(), i.nearest);
        // The summit and the palace themselves are held by the city's terraces.
        hanging += usize::from(i.size() < 20.);
    }
    assert_eq!((causes, hanging), (0, 0), "faults (printed above)");
    Ok(())
}
