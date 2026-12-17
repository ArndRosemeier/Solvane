use super::*;
use engine::settlement::{
    rng::Rng,
    town::{make_building, BuildingKind, TownSite},
};
use solvane_areas::world::WorldMap;

#[test]
fn lower_streets_and_mixed_quarters_follow_their_builders() {
    let map = WorldMap::load(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data"),
        "veridia",
    )
    .unwrap();
    let at = |id| {
        let p = map.places.iter().find(|p| p.id == id).unwrap();
        Styles::new(&map.town_recipe(p).unwrap().unwrap(), p)
    };
    assert_eq!(at("sylvaris").0, [Some(Style::Crystal)]);
    for id in ["vael_root", "morrow"] {
        assert_eq!(at(id).0, [Some(Style::Arbor)]);
    }
    assert_eq!(at("oakhaven").0, [None]);
    assert_eq!(at("valenport").0, [None, None, Some(Style::Crystal)]);
}

#[test]
fn future_hamlets_and_private_plots_need_no_capital() {
    let mut map: WorldMap = serde_json::from_str(include_str!(
        "../../../../areas/tests/fixtures/town_palette.json"
    ))
    .unwrap();
    for (culture, style) in [("sylvan", Style::Arbor), ("elf", Style::Crystal)] {
        let p = &mut map.places[0];
        p.size = Some("hamlet".into());
        p.culture = Some(culture.into());
        p.districts[0].culture = "human".into();
        let p = &map.places[0];
        let recipe = map.town_recipe(p).unwrap().unwrap();
        assert_eq!(Styles::new(&recipe, p).0, [Some(style), None]);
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
    let styles = Styles(vec![None, Some(Style::Crystal), Some(Style::Arbor)]);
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
fn curved_walls_turn_at_free_corners_and_stop_at_shared_sides() -> EngineResult<()> {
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
    for style in [Style::Crystal, Style::Arbor] {
        for attached in [true, false] {
            for floors in [1, 2] {
                b.attached = attached;
                b.floors = floors;
                Styles(vec![Some(style)]).shape(std::slice::from_mut(&mut b));
                let shell = house_shape(&b);
                let mut batch = Batch::default();
                batch.facade(style, &b, &shell, Vec3::ZERO, Vec3::X, Vec3::Z)?;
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
                        assert!(p.x <= l + 0.001 || p.x >= r - 0.001);
                    }
                    turn |= p.x > half + 0.07 && p.z < -depth - 0.07;
                    flare |= p.y >= shell.top as f32 - 0.001 && p.z < -depth - 0.75;
                }
                assert_eq!(turn, !attached);
                assert!(flare);
            }
        }
    }
    Ok(())
}
