//! What is wrong with a dressed scene that stands in a world of its own:
//! things that hang in the air and faces that share a plane. Tests only.
use crate::{encounters::CreatureLooks, life_camps::WorldLife};
use engine::{
    floating::Island,
    glam::Vec3Swizzles as _,
    prelude::*,
    world::{FloatScan, WorldScan},
};
use solvane_areas::{
    continent::Continent, dungeon::Warren, pockets::PocketPlan, world::WorldMap, Area,
};
use solvane_base::flat;
use std::sync::Arc;

/// Veridia with its dungeons and small places, and the life planned on it.
pub(crate) fn living_land() -> EngineResult<(Arc<Area>, Arc<Continent>, WorldLife)> {
    let data = solvane_base::repo::data();
    let mut looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
    crate::humanoids::HumanoidSpec::load(&data)
        .unwrap()
        .register(&mut looks);
    let map = WorldMap::load(&data, "veridia").unwrap();
    let area = Arc::new(Area::load(&data.join("areas"), &map.maps[0].id).unwrap());
    let warrens = Warren::load_all(&data.join("dungeons")).unwrap();
    let base = crate::land::continent(&data, "veridia", Some(area.clone()), 8.0)?
        .with_dungeons(warrens.into_iter().map(Arc::new).collect());
    let pockets = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());
    let continent = Arc::new(base.with_pockets(pockets));
    let land = crate::ambient::CritterLand {
        area: area.clone(),
        continent: continent.clone(),
    };
    let rules = solvane_rules::test_rules();
    let (life, _) = crate::life_camps::fixed_camps(&data, &land, rules, &looks).unwrap();
    Ok((area, continent, life))
}

/// How far something must be from everything else to hang in the air (m).
const GAP_M: f32 = 0.07;

/// Prints what hangs, flickers or is inside out in `world` and returns how much of it nobody
/// could overlook. `ground` says whether a point lies in the ground (or on
/// water that carries).
pub(crate) fn count(name: &str, world: &World, ground: &(dyn Fn(Vec3) -> bool + Sync)) -> usize {
    count_round(name, world, ground, WorldScan::default())
}

/// [`count`], of what `scan` takes in alone.
pub(crate) fn count_round(
    name: &str,
    world: &World,
    ground: &(dyn Fn(Vec3) -> bool + Sync),
    scan: WorldScan,
) -> usize {
    hanging(name, world, ground, scan)
        + flickering(name, world, ground, scan, 0.02)
        + inside_out(name, world, &scan)
}

/// Prints which closed bodies in `world` are drawn inside out (one looks
/// through their front into a hollow), and says how many.
pub(crate) fn inside_out(name: &str, world: &World, scan: &WorldScan) -> usize {
    let found = world.find_inside_out(scan);
    for s in &found.shells {
        println!(
            "{name}: {:.2} is inside out at {:.1}, {} triangles of {}",
            s.hi - s.lo,
            s.centre(),
            s.triangles,
            found.source_name(s.source),
        );
    }
    found.shells.len()
}

/// Prints what hangs in `world`, and says how much it is.
pub(crate) fn hanging(
    name: &str,
    world: &World,
    ground: &(dyn Fn(Vec3) -> bool + Sync),
    scan: WorldScan,
) -> usize {
    let mut faults = 0;
    let hanging = world.find_floating_with(&FloatScan {
        ground: Some(ground),
        world: scan,
        ..Default::default()
    });
    for note in &hanging.notes {
        println!("{name}: {note}");
        faults += usize::from(note.starts_with("stopped"));
    }
    // (A glow-worm's silk or a rope's loose end is thinner than an eye sees,
    // and a leaf two fingers from its twig is a leaf on its twig.)
    // What lies across the rim of the scan may rest on something beyond it.
    let whole = |i: &Island| match (scan.centre, scan.radius) {
        (Some(c), Some(r)) => flat::dist(c, i.centre()) + i.size() * 0.5 < r,
        _ => true,
    };
    let seen = |i: &&Island| {
        let wide = (i.hi - i.lo).xz().max_element();
        whole(i) && i.size() > 0.1 && wide > 0.06 && i.nearest.is_none_or(|n| n > GAP_M)
    };
    for i in hanging.hanging().filter(seen) {
        faults += 1;
        println!(
            "{name}: {:.2} hangs at {:.1}, {} triangles of {}, next {:?}, ground {:?} below",
            i.hi - i.lo,
            i.centre(),
            i.triangles,
            hanging.source_name(i.sources[0]),
            i.nearest,
            i.drop
        );
    }
    faults
}

/// Prints what flickers in `world` over more than `least` square metres, and
/// says how many such spots there are.
pub(crate) fn flickering(
    name: &str,
    world: &World,
    ground: &(dyn Fn(Vec3) -> bool + Sync),
    scan: WorldScan,
    least: f64,
) -> usize {
    let mut faults = 0;
    let flicker = world.find_z_fighting_with(&scan);
    let seen = |s: &engine::zfight::Clash| {
        !s.same_look && s.area > least && !ground((s.at + s.normal * 0.05).as_vec3())
    };
    for s in flicker.spots(2.).iter().filter(|s| seen(s)) {
        faults += 1;
        let hex = s.colors.map(engine::zfight::hex);
        println!(
            "{name}: {:.2} m² flickers at {:.2} facing {:.1}, {hex:?}, {:?}",
            s.area,
            s.at,
            s.normal,
            s.sources.map(|i| flicker.source_name(i)),
        );
    }
    faults
}
