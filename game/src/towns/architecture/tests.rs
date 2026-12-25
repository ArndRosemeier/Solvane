use super::*;
use engine::settlement::{
    rng::Rng,
    town::{make_building, BuildingKind, TownSite},
};
use solvane_areas::world::WorldMap;

fn preset(styles: Vec<Street>) -> Styles {
    Styles {
        crafts: styles.into_iter().map(Construction::from).collect(),
        coiled: false,
    }
}

#[test]
fn lower_streets_and_mixed_quarters_follow_their_builders() {
    let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
    let at = |id| {
        let p = map.places.iter().find(|p| p.id == id).unwrap();
        Styles::new(&map.town_recipe(p).unwrap().unwrap())
    };
    assert!(at("solkara").coiled);
    assert!(!at("verdant_landing").coiled);
    use Street::*;
    for (id, style) in [
        ("sylvaris", Crystal),
        ("vael_root", Arbor),
        ("morrow", Eclipse),
        ("khaz_durn", StoneHall),
        ("kraghold", Longhouse),
        ("sulfur_basin", Longhouse),
        ("the_last_fire", Longhouse),
        ("oakhaven", Timber),
        ("cinderwick", Still),
        ("grom_vash", WarTent),
        ("verdant_landing", Terrace),
        ("aunties_acre", Quay),
    ] {
        assert_eq!(at(id).crafts, [style.into()], "{id}");
    }
    assert_eq!(
        at("valenport").crafts,
        [Local, StoneHall, Crystal].map(Construction::from)
    );
}

#[test]
fn future_hamlets_and_private_plots_need_no_capital() {
    let mut map: WorldMap = serde_json::from_str(include_str!(
        "../../../../areas/tests/fixtures/town_palette.json"
    ))
    .unwrap();
    for (culture, style) in [("sylvan", Street::Arbor), ("elf", Street::Crystal)] {
        let p = &mut map.places[0];
        p.size = Some("hamlet".into());
        p.culture = Some(culture.into());
        p.districts[0].culture = "human".into();
        let p = &map.places[0];
        let recipe = map.town_recipe(p).unwrap().unwrap();
        assert_eq!(
            Styles::new(&recipe).crafts,
            [style, Street::Local].map(Construction::from)
        );
        assert_eq!(
            super::super::town_site(&map, p, &|_, _| 0.)
                .unwrap()
                .culture
                .name,
            culture
        );
    }
}

#[test]
fn neighbouring_buildings_and_door_thresholds_stay_put() {
    let site = TownSite::new(1, 0., 0., 2., &|_, _| 3.);
    let inn = make_building(
        0,
        BuildingKind::Inn,
        7.,
        6.,
        0.,
        -1.,
        1.,
        0.,
        5.,
        4.,
        false,
        false,
        false,
        1,
        &site,
        &mut Rng::new(3),
    );
    let styles = preset(vec![Street::Local, Street::Crystal, Street::Arbor]);
    let mut plots = vec![inn.clone(); 3];
    for (i, b) in plots.iter_mut().enumerate() {
        b.style.people = i;
    }
    let entry = |b: &TownBuilding| {
        let shell = house_shape(b);
        let wall = &shell.storeys[0].walls[0];
        let door = wall.opens.iter().find(|o| o.door).unwrap();
        (wall.b0, door.s0, door.s1, door.t1)
    };
    styles.shape(&mut plots);
    assert_eq!(plots[0], inn);
    assert_eq!(plots[1].wall, WallKind::Plaster);
    assert_eq!(plots[2].wall, WallKind::Plaster);
    for b in &plots[1..] {
        assert_eq!(b.door, inn.door);
        assert_eq!(b.poly, inn.poly);
        assert_eq!(entry(b), entry(&inn));
        assert_eq!(b.roof, RoofKind::Hip);
    }
}

#[test]
fn both_perch_roofs_clear_the_loft_and_fit_the_turn() -> EngineResult<()> {
    for style in [Style::Crystal, Style::Arbor] {
        let mut batch = Batch::default();
        batch.perch(style, Place::new(23., 8., 0.).with_yaw_deg(90.), 1)?;
        let crystal = style == Style::Crystal;
        assert_eq!(batch.glass.face_count() > 0, crystal);
        assert_eq!(batch.leaves.is_empty(), crystal);
        for mesh in [&batch.frame, &batch.wood, &batch.glass, &batch.glow] {
            if mesh.point_count() == 0 {
                continue;
            }
            let (lo, hi) = mesh.bounds().unwrap();
            assert!(lo.y > 10.58 && lo.x > 20.7 && hi.x < 25.3);
            let built = mesh.build();
            assert!(built.normals.iter().all(|n| n.is_finite()));
            assert!(built.positions.iter().all(|p| p.is_finite()));
        }
    }
    Ok(())
}

#[test]
fn glass_and_plants_leave_with_their_host_town() -> EngineResult<()> {
    use crate::towns::{landmarks::TownMaterials, Here};
    let mut world = World::new();
    let mut cache = TownMaterials::default();
    let initial = world.entity_count();
    for _ in 0..2 {
        let mut here = Here::default();
        let mut art = Art::default();
        let mut batch = Batch::default();
        batch.perch(Style::Crystal, Place::default(), 0)?;
        batch.publish(&mut art, Place::default())?;
        let leaf = Mesh::ball(Vec3::Y, 0.25, rgb(82, 127, 54))?;
        art.crowns(vec![(leaf.prepare(), 240.)], vec![Place::default()]);
        while !art.spawn_some(&mut world, &mut here, &mut cache, 1)? {}
        assert!(!here.spawned.panes.is_empty());
        assert!(!here.spawned.sets.is_empty());
        assert!(here.take_out_some(&mut world, None, None, f32::INFINITY));
        assert_eq!(world.entity_count(), initial);
    }
    Ok(())
}

#[test]
fn door_arch_preserves_the_opening_in_both_styles() -> EngineResult<()> {
    let site = TownSite::new(1, 0., 0., 2., &|_, _| 3.);
    let b = make_building(
        0,
        BuildingKind::Cottage,
        0.,
        0.,
        1.,
        0.,
        0.,
        1.,
        3.65,
        3.05,
        false,
        false,
        false,
        1,
        &site,
        &mut Rng::new(18),
    );
    let mut shell = house_shape(&b);
    shell.storeys.truncate(1);
    let floor = &mut shell.storeys[0];
    floor.walls.truncate(1);
    let front = &mut floor.walls[0];
    front.opens.retain(|o| o.door);
    let door = front.opens[0];
    let left = (front.a0 + door.s0) as f32;
    let right = (front.a0 + door.s1) as f32;
    for style in [Style::Arbor, Style::Crystal] {
        let mut batch = Batch::default();
        batch.surrounds(style, &shell, Vec3::ZERO, Vec3::X, Vec3::Z)?;
        let frame = if style == Style::Arbor {
            &batch.wood
        } else {
            &batch.frame
        };
        assert!(frame.face_count() > 0);
        for mesh in [frame, &batch.glow] {
            for p in mesh.build().positions {
                assert!(p.y >= door.t1 as f32 || p.x <= left || p.x >= right);
            }
        }
    }
    Ok(())
}

#[test]
fn curved_walls_of_crystal_turn_at_free_corners_and_stop_at_shared_sides() -> EngineResult<()> {
    curved_walls_turn(Style::Crystal)
}

#[test]
fn curved_walls_of_an_arbor_turn_at_free_corners_and_stop_at_shared_sides() -> EngineResult<()> {
    curved_walls_turn(Style::Arbor)
}

fn curved_walls_turn(style: Style) -> EngineResult<()> {
    let site = TownSite::new(1, 0., 0., 2., &|_, _| 3.);
    let mut b = make_building(
        0,
        BuildingKind::Cottage,
        0.,
        0.,
        1.,
        0.,
        0.,
        1.,
        3.65,
        3.05,
        false,
        false,
        false,
        1,
        &site,
        &mut Rng::new(18),
    );
    b.style.people = 0;
    // A shared wall of one storey is the lower half of one of two.
    for (attached, floors) in [(true, 2), (false, 1), (false, 2)] {
        b.attached = attached;
        b.floors = floors;
        preset(vec![if style == Style::Crystal {
            Street::Crystal
        } else {
            Street::Arbor
        }])
        .shape(std::slice::from_mut(&mut b));
        let shell = house_shape(&b);
        let mut batch = Batch::default();
        batch.facade(style, &b, &shell, Vec3::ZERO, Vec3::X, Vec3::Z, &[])?;
        let body = if style == Style::Arbor {
            batch.wood
        } else {
            batch.frame
        };
        let mesh = body.build();
        assert!(mesh.normals.iter().all(|n| n.is_finite()));
        let half = b.hu as f32;
        let depth = b.hv as f32;
        let front = &shell.storeys[0].walls[0];
        let door = front.opens.iter().find(|o| o.door).unwrap();
        let l = (front.a0 + door.s0) as f32;
        let r = (front.a0 + door.s1) as f32;
        let mut turn = false;
        let mut flare = false;
        for p in mesh.positions {
            assert!(p.is_finite());
            if attached {
                assert!(p.x.abs() <= half + 0.001);
            }
            if p.z <= -depth && p.y > 0. && p.y < door.t1 as f32 - 0.001 {
                // The reveal is splayed 14 mm into the doorway.
                assert!(p.x <= l + 0.015 || p.x >= r - 0.015);
            }
            turn |= p.x > half + 0.07 && p.z < -depth - 0.07;
            flare |= p.y >= shell.top as f32 - 0.001 && p.z < -depth - 0.75;
        }
        assert_eq!(turn, !attached);
        assert!(flare);
    }
    Ok(())
}

#[test]
fn shared_roof_profiles_clear_real_rooms() -> EngineResult<()> {
    use Street::*;
    let site = TownSite::new(1, 0., 0., 2., &|_, _| 0.);
    for style in [
        StoneHall, Longhouse, Eclipse, Terrace, Still, WarTent, Timber, Quay,
    ] {
        let mut b = make_building(
            0,
            BuildingKind::Cottage,
            0.,
            0.,
            1.,
            0.,
            0.,
            1.,
            4.,
            3.,
            true,
            false,
            false,
            1,
            &site,
            &mut Rng::new(18),
        );
        b.seed = 6;
        b.style.hoist = false;
        if style == WarTent {
            b.cover = RoofCover::Flat;
            b.pitch = 0.;
        }
        let old = house_shape(&b);
        let door = |shape: &engine::settlement::building::HouseShape| {
            let wall = &shape.storeys[0].walls[0];
            let hole = wall.opens.iter().find(|o| o.door).unwrap();
            (wall.b0, hole.s0, hole.s1, hole.t1)
        };
        let styles = preset(vec![style]);
        styles.shape(std::slice::from_mut(&mut b));
        assert_eq!(styles.style(&b), style);
        if style == Still {
            assert!(b.cover == RoofCover::Copper);
            assert!(Profile::new(style, &b, &[]).still());
            assert!(!Profile::new(style, &b, &[b.id]).still());
            assert_eq!(CopperRoof::choose(&b, true), CopperRoof::Industrial);
            let mut plot = b.clone();
            for (seed, role) in [(7, CopperRoof::Lantern), (9, CopperRoof::Loft)] {
                plot.seed = seed;
                assert_eq!(CopperRoof::choose(&plot, false), role);
            }
        }
        if style == WarTent {
            let mut tower = b.clone();
            tower.seed = 10;
            let shell = house_shape(&tower);
            let mut watch = Batch::default();
            watch.roofline(
                Profile::new(style, &tower, &[]),
                &tower,
                &shell,
                Vec3::ZERO,
                Vec3::X,
                Vec3::Z,
            )?;
            let (_, hi) = watch.masonry.bounds().unwrap();
            assert!(hi.y > shell.top as f32 + 8.);
            let mut count = 0;
            for mesh in [
                watch.masonry,
                watch.wood,
                watch.frame,
                watch.hide,
                watch.glow,
            ] {
                count += mesh.face_count();
                assert!(mesh.build().positions.iter().all(|p| p.is_finite()
                    && p.x.abs() < tower.hu as f32
                    && p.y > shell.top as f32 - 0.1));
            }
            assert!(count < 2000, "{count} faces in a single tower");
        }
        let shell = house_shape(&b);
        assert_eq!(door(&old), door(&shell), "{style:?}");
        let mut batch = Batch::default();
        batch.roofline(
            Profile::new(style, &b, &[]),
            &b,
            &shell,
            Vec3::ZERO,
            Vec3::X,
            Vec3::Z,
        )?;
        let mut faces = 0;
        for mesh in [
            batch.masonry,
            batch.frame,
            batch.wood,
            batch.glow,
            batch.hide,
        ] {
            faces += mesh.face_count();
            if mesh.point_count() == 0 {
                continue;
            }
            for p in mesh.build().positions {
                assert!(
                    p.is_finite() && p.y > 2.35 && p.x.abs() < b.hu as f32,
                    "{style:?}: {p:?}"
                );
            }
        }
        assert!(faces > 0 && faces < 2000, "{style:?}: {faces}");
    }
    Ok(())
}

#[test]
fn street_supports_clear_offset_doors_on_shared_plots() -> EngineResult<()> {
    use Street::*;
    let site = TownSite::new(1, 0., 0., 2., &|_, _| 0.);
    let mut b = make_building(
        0,
        BuildingKind::Cottage,
        0.,
        0.,
        1.,
        0.,
        0.,
        1.,
        4.,
        3.,
        true,
        false,
        false,
        1,
        &site,
        &mut Rng::new(18),
    );
    b.attached = true;
    b.floors = 2;
    b.style.hoist = false;
    for style in [
        StoneHall, Longhouse, Eclipse, Terrace, Still, WarTent, Timber, Quay,
    ] {
        let mut b = b.clone();
        preset(vec![style]).shape(std::slice::from_mut(&mut b));
        for offset in [0.17, 1.9, 4.35] {
            let mut shell = house_shape(&b);
            let wall = &mut shell.storeys[0].walls[0];
            wall.opens.retain(|o| o.door);
            let o = &mut wall.opens[0];
            o.s1 = o.s1 - o.s0 + offset;
            o.s0 = offset;
            let (left, right, top) = (
                (wall.a0 + o.s0) as f32,
                (wall.a0 + o.s1) as f32,
                o.t1 as f32,
            );
            let mut batch = Batch::default();
            batch.frontage(
                Profile::new(style, &b, &[]),
                &b,
                &shell,
                Vec3::ZERO,
                (Vec3::X, Vec3::Z),
                &mut Overhangs::default(),
            )?;
            let mut faces = 0;
            for mesh in [batch.masonry, batch.frame, batch.wood, batch.hide] {
                faces += mesh.face_count();
                if mesh.point_count() == 0 {
                    continue;
                }
                let geometry = mesh.build();
                for tri in geometry.indices.chunks_exact(3) {
                    let points = [0, 1, 2].map(|i| geometry.positions[tri[i] as usize]);
                    assert!(
                        points
                            .iter()
                            .all(|p| p.is_finite() && p.x.abs() <= b.hu as f32 + 0.001),
                        "{style:?} {points:?}"
                    );
                    assert!(
                        points.iter().all(|p| p.z > 0.)
                            || points.iter().all(|p| p.y >= top)
                            || points.iter().all(|p| p.x <= left)
                            || points.iter().all(|p| p.x >= right),
                        "{style:?} blocked {offset} {points:?}"
                    );
                }
            }
            assert!(faces > 0 && faces < 2000, "{style:?} {faces}");
        }
    }
    Ok(())
}

#[test]
fn three_streets_read_below_the_eaves() -> EngineResult<()> {
    use Street::*;
    let site = TownSite::new(1, 0., 0., 2., &|_, _| 0.);
    for style in [Still, WarTent, Terrace] {
        let mut b = make_building(
            0,
            BuildingKind::Cottage,
            0.,
            0.,
            1.,
            0.,
            0.,
            1.,
            4.,
            3.2,
            false,
            false,
            false,
            1,
            &site,
            &mut Rng::new(18),
        );
        b.floors = 1;
        b.floor_h = 3.65;
        b.style.hoist = false;
        b.style.side_steps = 0;
        b.seed = 6;
        preset(vec![style]).shape(std::slice::from_mut(&mut b));
        let shell = house_shape(&b);
        let mut batch = Batch::default();
        batch.frontage(
            Profile::new(style, &b, &[]),
            &b,
            &shell,
            Vec3::ZERO,
            (Vec3::X, Vec3::Z),
            &mut Overhangs::default(),
        )?;
        let front = shell.storeys[0].front as f32;
        if style == Terrace {
            assert_eq!(batch.hide.face_count(), 0);
            let (lo, _) = batch.masonry.bounds().unwrap();
            assert!(lo.z < front - 0.52, "cornice");
        } else {
            let (lo, hi) = batch.hide.bounds().unwrap();
            assert!(lo.y > 2.25 && hi.y < b.floor_h as f32 && lo.z < front - 0.9);
            assert!(batch.hide.build().normals.iter().all(|n| n.is_finite()));
        }
        let (lo, hi) = batch.frame.bounds().unwrap();
        if style == Still {
            assert!(hi.y > shell.top as f32 && lo.y < 0.24, "feed to receiver");
        } else {
            assert!(hi.y <= shell.top as f32 + 0.1);
        }
    }
    Ok(())
}

#[test]
fn the_same_hide_fits_a_quay_shop_and_an_orc_home() -> EngineResult<()> {
    use engine::settlement::building::{roof_at, roof_rise};
    let site = TownSite::new(1, 0., 0., 2., &|_, _| 0.);
    for (half, depth, attached, seed) in [
        (2.1, 2.4, true, 6),
        (4.6, 3.2, false, 51),
        (5.1, 4.2, false, 2049),
        (3.3, 5.2, true, 4097),
        (6.7, 7.5, true, 97),
    ] {
        let mut b = make_building(
            0,
            BuildingKind::Cottage,
            0.,
            0.,
            1.,
            0.,
            0.,
            1.,
            half,
            depth,
            attached,
            false,
            false,
            1,
            &site,
            &mut Rng::new(18),
        );
        b.style.hoist = false;
        b.seed = seed;
        let old = b.clone();
        let mut other = b.clone();
        let mixed = Construction {
            street: Street::Quay,
            supports: Street::WarTent,
            walls: Some(solvane_areas::world::WallFabric::TimberOnStone),
            roof: RoofCraft::Hide,
            entrance: Entrance::Arcade,
        };
        Styles {
            crafts: vec![mixed],
            coiled: false,
        }
        .shape(std::slice::from_mut(&mut other));
        let homes = preset(vec![Street::WarTent]);
        homes.shape(std::slice::from_mut(&mut b));
        assert_eq!((b.roof, b.cover), (RoofKind::Gable, RoofCover::Shingle));
        assert_eq!(b.door, old.door);
        assert_eq!(b.poly, old.poly);
        assert_eq!(
            (other.roof, other.cover, other.pitch),
            (b.roof, b.cover, b.pitch)
        );
        assert_eq!(other.wall, WallKind::Timber);
        assert!(other.style.stone_base);
        let mut shop = Batch::default();
        shop.frontage(
            Profile::new(mixed, &other, &[]),
            &other,
            &house_shape(&other),
            Vec3::ZERO,
            (Vec3::X, Vec3::Z),
            &mut Overhangs::default(),
        )?;
        assert!(shop.masonry.face_count() > 0 && shop.wood.face_count() > 0);
        let shell = house_shape(&b);
        let profile = Profile::new(Street::WarTent, &b, &[]);
        let mut batch = Batch::default();
        batch.roofline(profile, &b, &shell, Vec3::ZERO, Vec3::X, Vec3::Z)?;
        let (lo, hi) = batch.hide.bounds().unwrap();
        assert!(lo.z < shell.front as f32 && hi.z > shell.back as f32);
        assert!(hi.y > (shell.top + roof_rise(&b, shell.front, shell.back)) as f32 + 0.4);
        assert!(hi.x > half as f32 * 0.85 && lo.x < -half as f32 * 0.85);
        let faces = batch.wood.face_count()
            + batch.hide.face_count()
            + batch.frame.face_count()
            + batch.masonry.face_count();
        assert!(faces < 2000, "{faces} faces");
        for mesh in [&batch.wood, &batch.hide, &batch.frame, &batch.masonry] {
            let built = mesh.build();
            assert!(built.normals.iter().all(|n| n.is_finite()));
            for p in built.positions {
                assert!(p.is_finite());
                if attached {
                    assert!(p.x.abs() < half as f32);
                }
            }
        }
        // Exclude the gable infill and the hanging hem.
        for p in batch.hide.build().positions {
            if p.z.abs() < depth as f32 && p.x.abs() < hi.x - 0.01 {
                assert!(
                    p.y > roof_at(&b, &shell, p.x as f64, p.z as f64) as f32,
                    "{p:?}"
                );
            }
        }
        let mut untouched = old.clone();
        untouched.trade = "ruler".into();
        let before = untouched.clone();
        homes.shape(std::slice::from_mut(&mut untouched));
        assert_eq!(untouched, before);
    }
    Ok(())
}

#[test]
fn copper_workshops_fit_the_party_walls_and_respect_reserved_roofs() -> EngineResult<()> {
    let site = TownSite::new(1, 0., 0., 2., &|_, _| 0.);
    for (width, depth, seed) in [
        (2.25, 2.25, 0),
        (3.8, 2.7, 9),
        (6.1, 5.3, 196),
        (5.4, 4., 204),
    ] {
        let mut b = make_building(
            0,
            BuildingKind::Cottage,
            0.,
            0.,
            1.,
            0.,
            0.,
            1.,
            width,
            depth,
            true,
            false,
            false,
            1,
            &site,
            &mut Rng::new(18),
        );
        b.style.hoist = false;
        b.seed = seed;
        preset(vec![Street::Still]).shape(std::slice::from_mut(&mut b));
        let shell = house_shape(&b);
        let mut batch = Batch::default();
        for reserved in [true, false] {
            let ids = [b.id];
            let profile = Profile::new(Street::Still, &b, if reserved { &ids } else { &[] });
            batch.roofline(profile, &b, &shell, Vec3::ZERO, Vec3::X, Vec3::Z)?;
            if reserved {
                assert_eq!(
                    batch.frame.face_count() + batch.wood.face_count() + batch.glow.face_count(),
                    0
                );
                assert!(batch.vents.is_empty());
            } else {
                assert_eq!(batch.vents.len(), usize::from(profile.still()));
                assert!(batch.glow.face_count() > 0 && batch.wood.face_count() > 0);
            }
        }
        let mut faces = 0;
        for mesh in [batch.frame, batch.wood, batch.glow] {
            faces += mesh.face_count();
            let built = mesh.build();
            assert!(built.normals.iter().all(|n| n.is_finite()));
            for p in built.positions {
                assert!(
                    p.is_finite() && p.x.abs() < width as f32 && p.y > shell.top as f32 - 0.24,
                    "{seed} {p:?}"
                );
            }
        }
        assert!(faces < 2000, "{seed} {faces}");
    }
    Ok(())
}

#[test]
#[ignore = "slow: measure the crossings against the actual street surface"]
fn cinderwick_service_walks_leave_headroom_over_the_lane() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = std::sync::Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    let towns = crate::towns::MapTowns::new(land.clone());
    let town = towns.plan_of("cinderwick").unwrap();
    let [x, z] = town.plan.centre;
    let mut count = 0;
    let mut space = Overhangs::new(&town.plan);
    for span in &town.spans {
        let mut batch = Batch::default();
        batch.common(&town.plan, span, &mut space)?;
        if batch.hide.face_count() > 0 {
            continue;
        } // Market flags on the narrow passages.
        count += 1;
        let mut faces = 0;
        for mesh in [batch.frame, batch.wood, batch.glow] {
            faces += mesh.face_count();
            for p in mesh.build().positions {
                let clear = p.y - land.height(x as f32 + p.x, z as f32 + p.z);
                assert!(clear > 2.65, "{} leaves {clear} metres", span.first);
            }
        }
        assert!(faces < 2000, "{faces} faces");
    }
    eprintln!("{count} service crossings on {} spans", town.spans.len());
    assert!(count >= 2 && count < town.spans.len());
    let place = land
        .map
        .places
        .iter()
        .find(|p| p.id == "cinderwick")
        .unwrap();
    let styles = Styles::new(&land.map.town_recipe(place).unwrap().unwrap());
    let art = Art::prepare(&place.id, &town.plan, &land)?.unwrap();
    let services = space.count();
    let mut candidates = 0;
    for b in &town.plan.buildings {
        if styles.style(b) != Street::Still || b.floors < 2 {
            continue;
        }
        candidates += 1;
        let base = Vec3::new((b.cx - x) as f32, b.floor_y as f32, (b.cz - z) as f32);
        let profile = Profile::new(styles.crafts[b.style.people], b, &art.industrial_roofs);
        Batch::default().frontage(profile, b, &house_shape(b), base, plot_axes(b), &mut space)?;
    }
    let bays = space.count() - services;
    eprintln!("{bays} projecting bays on {candidates} upper-storey plots");
    assert!(bays > 0 && bays <= candidates);
    Ok(())
}

#[test]
#[ignore = "slow: build each populated settlement and test the actual openings"]
fn local_work_reaches_each_street_and_clears_the_walk() -> EngineResult<()> {
    use solvane_areas::world::LocalWork;
    let data = solvane_base::repo::data();
    let land = std::sync::Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    let towns = crate::towns::MapTowns::new(land.clone());
    let mut missing = vec![];
    let mut visited = 0;
    for place in &land.map.places {
        let Some(work) = place.local_work else {
            continue;
        };
        visited += 1;
        let town = towns.plan_of(&place.id).unwrap();
        let [x, z] = town.plan.centre;
        let mut space = Overhangs::new(&town.plan);
        for span in &town.spans {
            Batch::default().common(&town.plan, span, &mut space)?;
        }
        let mut covered = 0;
        let mut inns = 0;
        let mut vents = 0;
        for b in &town.plan.buildings {
            let at = Vec3::new((b.cx - x) as f32, b.floor_y as f32, (b.cz - z) as f32);
            let mut batch = Batch::default();
            let (u, v) = plot_axes(b);
            if b.form == BuildingForm::Burrow {
                batch.bower(b, at, u, -v, Some(work), &mut space)?;
                if work == LocalWork::Orchard {
                    assert!(!batch.leaves.is_empty());
                }
            } else {
                batch.provide(work, b, &house_shape(b), at, (u, v), &mut space)?;
            }
            if batch.wood.face_count() == 0 {
                continue;
            }
            covered += 1;
            vents += batch.vents.len();
            inns += usize::from(b.kind == BuildingKind::Inn);
            let mut faces = 0;
            for mesh in [batch.wood, batch.frame, batch.glow, batch.hide] {
                faces += mesh.face_count();
                if mesh.face_count() == 0 {
                    continue;
                }
                let built = mesh.build();
                for p in built.positions {
                    let d = p - at;
                    let clear = if b.form == BuildingForm::Burrow {
                        d.dot(u).abs() > 1.1 || d.y > 1.91
                    } else {
                        d.y > 2.32
                    };
                    assert!(p.is_finite() && clear, "{} {} {d:?}", place.id, b.id);
                }
            }
            assert!(faces < 1700, "{work:?} {faces}");
        }
        eprintln!(
            "{}: {covered} covered, {inns} inns, {vents} vents",
            place.id
        );
        if covered < 2
            || (work != LocalWork::HopFarm && inns == 0)
            || (work == LocalWork::HotSprings && vents == 0)
        {
            missing.push(&place.id);
        }
    }
    assert!(visited >= 11);
    assert!(missing.is_empty(), "{missing:?}");
    Ok(())
}

/// A town's pieces round its middle: what they are, their meshes and places.
type Pieces = Vec<(String, engine::mesh::PreparedMesh, Place)>;

/// Each town as the game draws it: Engine's houses, rooms and walls, this
/// module's trim, the landmarks and the outposts of its country, handed to
/// `check` with the town's id and middle and the bare land. `FLICKER_TOWN=<id>` does one.
fn each_town(
    mut check: impl FnMut(&str, Vec3, Pieces, &std::sync::Arc<crate::land::Land>) -> EngineResult<()>,
) -> EngineResult<()> {
    use crate::towns::landmarks::Art;
    use engine::settlement::draw::{engine_mesh, town_pieces_with};
    let only = engine::env::text("FLICKER_TOWN");
    let data = solvane_base::repo::data();
    let land = std::sync::Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    let towns = crate::towns::MapTowns::new(land.clone());
    let earth = std::sync::Arc::new(crate::land::columns::bare(
        land.clone(),
        crate::land::game_area()?,
    ));
    for t in &towns.towns {
        let place = &land.map.places[t.place];
        if only.as_ref().is_some_and(|o| *o != place.id) {
            continue;
        }
        let town = towns.plan_of(&place.id).unwrap();
        let [x, z] = town.plan.centre;
        let y = land.height(x as f32, z as f32);
        let middle = Vec3::new(x as f32, y, z as f32);
        let mut pieces = Pieces::new();
        let height = |x: f64, z: f64| land.height(x as f32, z as f32) as f64;
        for p in town_pieces_with(&town.plan, &height, 64., true, true, true) {
            let [px, py, pz] = p.origin;
            let at = Place::new((px - x) as f32, py as f32 - y, (pz - z) as f32);
            let mesh = engine_mesh(&p.near, p.mat, 0.)?;
            pieces.push((format!("house {:?}", p.mat), mesh.prepare(), at));
        }
        crate::flicker::notes();
        let mut art = Art::prepare(&place.id, &town.plan, &land)?;
        let landmarks = art.as_ref().map_or(0, |a| a.near().count());
        t.architecture
            .prepare(&town.plan, &town.spans, place.local_work, &mut art)?;
        for (k, (mut at, mesh)) in art.iter().flat_map(Art::near).enumerate() {
            at.position -= middle;
            let name = if k < landmarks { "landmark" } else { "trim" };
            pieces.push((name.into(), mesh.clone(), at));
        }
        check(&place.id, middle, pieces, &earth)?;
    }
    Ok(())
}

#[test]
#[ignore = "slow: builds every town twice over"]
fn no_face_of_a_town_flickers() -> EngineResult<()> {
    use crate::flicker;
    // The feet of piers and quays, well down in the sea.
    const UNDER_WATER: f32 = -1.;
    let mut causes = 0;
    each_town(|id, middle, pieces, earth| {
        let notes = flicker::notes();
        let mut world = World::new();
        for (name, mesh, at) in pieces {
            let piece = world.place_prepared(mesh, at)?;
            world.set_name(piece, name);
        }
        let found = flicker::Flickers::in_world(&world, &notes, middle, "house", |p| {
            earth.solid(p) || p.y < UNDER_WATER
        });
        causes += found.print(id, (60, 0.9));
        let all = engine::world::WorldScan {
            max_triangles: 60_000_000,
            ..Default::default()
        };
        causes += crate::faults::inside_out(id, &world, &all, (&notes, middle));
        Ok(())
    })?;
    assert_eq!(
        causes, 0,
        "causes of faces that fight over the same place, and bodies inside out (printed above)"
    );
    Ok(())
}

/// Nothing bigger than a hand hangs in the air by more than a hand's width. What shines by itself (flames, lamps' glass) may.
#[test]
#[ignore = "slow: builds every town"]
fn nothing_of_a_town_hangs_in_the_air() -> EngineResult<()> {
    let mut hanging = 0;
    each_town(|id, middle, pieces, earth| {
        let notes = crate::flicker::notes();
        let earth = earth.clone();
        let mut check = engine::floating::FloatCheck::new(move |p| earth.solid(p + middle));
        for (name, mesh, at) in pieces {
            check.add_built(name, mesh.built().clone(), at.to_matrix());
        }
        let found = check.run();
        for i in found.hanging().filter(|i| i.size() > 0.1) {
            let by = crate::flicker::makers(&notes, i.lo + middle, i.hi + middle);
            // Joints between great stones, a leaf before a wall: they are
            // printed, but only a gap one sees is a fault. Ships are afloat.
            // A flower head stands a hand above the turf it grows from.
            let near = if i.size() < 0.15 { 0.2 } else { 0.15 };
            let gap = i.nearest.is_none_or(|n| n > near);
            // The founders of Khaz Durn wear their belt under their mail.
            let belt = id == "khaz_durn" && by.is_empty() && i.size() < 1.3;
            hanging += usize::from(gap && !belt && !by.contains("ships.rs"));
            let mut of: Vec<_> = i.sources.iter().map(|s| found.source_name(*s)).collect();
            of.dedup();
            println!(
                "{id}: {:.2} m across at {:.2} (world {:.1}), {} triangles, next {:?}, ground {:?} below, {of:?} [{by}]",
                i.size(), i.centre(), i.centre() + middle, i.triangles, i.nearest, i.drop
            );
        }
        Ok(())
    })?;
    assert_eq!(hanging, 0, "things that hang in the air (printed above)");
    Ok(())
}
