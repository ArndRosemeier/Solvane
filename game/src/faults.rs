//! What is wrong with a dressed scene that stands in a world of its own:
//! things that hang in the air and faces that share a plane. Tests only.
use crate::{encounters::CreatureLooks, life_camps::WorldLife};
use engine::{
    floating::Island,
    glam::Vec3Swizzles as _,
    prelude::*,
    world::{FloatScan, WalkThroughScan, WorldScan},
};
use solvane_areas::{
    continent::Continent, dungeon::Warren, pockets::PocketPlan, world::WorldMap, Area,
};
use solvane_base::flat;
use std::{
    cell::{Cell, RefCell},
    sync::Arc,
};

/// The one thing a run is for (`FLICKER_TOWN=solkara`), or all without the switch.
/// A name that fits nothing fails the test when this goes: it would check nothing
/// and pass, and "no fault found" would be a lie.
pub(crate) struct Only {
    switch: &'static str,
    name: Option<String>,
    /// Whether a part of the name is enough.
    part: bool,
    fitted: Cell<bool>,
    seen: RefCell<Vec<String>>,
}

impl Only {
    /// The switch gives a whole name.
    pub(crate) fn whole(switch: &'static str) -> Self {
        Self::new(switch, engine::env::text(switch), false)
    }

    /// The switch gives a part of a name.
    pub(crate) fn part(switch: &'static str) -> Self {
        Self::new(switch, engine::env::text(switch), true)
    }

    fn new(switch: &'static str, name: Option<String>, part: bool) -> Self {
        let (fitted, seen) = (Cell::new(false), RefCell::default());
        Self {
            switch,
            name,
            part,
            fitted,
            seen,
        }
    }

    /// Whether the run is for one thing alone.
    pub(crate) fn is_set(&self) -> bool {
        self.name.is_some()
    }

    pub(crate) fn wants(&self, name: &str) -> bool {
        let Some(only) = &self.name else { return true };
        let fits = if self.part {
            name.contains(only)
        } else {
            name == only
        };
        if fits {
            self.fitted.set(true);
        } else {
            self.seen.borrow_mut().push(name.into());
        }
        fits
    }
}

impl Drop for Only {
    fn drop(&mut self) {
        if let (Some(name), false, false) =
            (&self.name, self.fitted.get(), std::thread::panicking())
        {
            panic!(
                "{}={name} fits nothing here, so nothing was checked. There are: {}",
                self.switch,
                self.seen.borrow().join(", ")
            );
        }
    }
}

#[test]
#[should_panic(expected = "nothing was checked")]
fn a_name_that_fits_nothing_fails_the_test() {
    let named = |name: &str| Only::new("A_TOWN", Some(name.into()), true);
    assert!(named("kar").wants("solkara"));
    assert!(!named("iron_gate").wants("khaz_durn"));
}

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
        + inside_out(name, world, &scan, (&[], Vec3::ZERO), ground)
}

/// Prints which closed bodies in `world` are drawn inside out (one looks
/// through their front into a hollow) and which open strips (a rim, a kerb)
/// show their back to who looks down at them, a line for each cause with the
/// biggest of them, and says how many there are. `notes` know who drew what was
/// built on the spot; their frame is the world's plus `shift`. `rock` says
/// whether a point of the world lies in the land or in a cave's rock.
pub(crate) fn inside_out(
    name: &str,
    world: &World,
    scan: &WorldScan,
    (notes, shift): (&[crate::flicker::Note], Vec3),
    rock: &dyn Fn(Vec3) -> bool,
) -> usize {
    /// Less than this of a piece is a fold of its relief, not a turned strip.
    const FOLD: f32 = 0.12;
    let mut turned = world.find_turned_over(scan, rock);
    turned.shells.retain(|s| s.share >= FOLD);
    let kinds = [
        ("inside out", world.find_inside_out(scan)),
        ("seen from behind", turned),
    ];
    for (what, found) in &kinds {
        let mut causes = std::collections::BTreeMap::<String, (usize, _)>::new();
        // (Biggest first.)
        for s in &found.shells {
            let makers = crate::flicker::makers(notes, s.lo + shift, s.hi + shift);
            let cause = format!("{} [{makers}]", found.source_name(s.source));
            causes.entry(cause).or_insert((0, *s)).0 += 1;
        }
        for (cause, (many, s)) in causes {
            println!(
                "{name}: {many} {what}, {:.2} at {:.1}, {} triangles, {:.0} % of its piece, of {cause}",
                s.hi - s.lo,
                s.centre() + shift,
                s.triangles,
                s.share * 100.,
            );
        }
    }
    kinds.iter().map(|(_, found)| found.shells.len()).sum()
}

/// Whether somebody who stands on the `rock` near `p` could look down at it:
/// at a vault over a hall nobody can, and it is drawn from below only.
pub(crate) fn seen_from_above(rock: &dyn Fn(Vec3) -> bool, p: Vec3) -> bool {
    /// How high over the floor the camera gets behind a walker (m).
    const EYE_M: i32 = 4;
    let floor_under =
        |q: Vec3| !rock(q) && (1..=EYE_M * 2).any(|k| rock(q - Vec3::Y * k as f32 * 0.5));
    [0., 1.5, 4., 8.].iter().any(|far| {
        (0..8).any(|k| {
            let (sin, cos) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            floor_under(p + Vec3::new(sin * far, 0., cos * far))
        })
    })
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

/// What one still walks through, by the kind of scene and the name of the
/// thing: the most spots of it in one place. The numbers may only go down.
/// Made by `tools/walk_through_known.py` from what the slow tests print.
const KNOWN: &str = include_str!("faults/walked_through.json");

/// A thing's name without the number of its level or mesh, so that the same
/// thing has the same name in every place and every run.
fn kind_of(source: &str) -> &str {
    if source.starts_with("LOD set") || source.starts_with("entity ") {
        return "unnamed";
    }
    source
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .trim_end()
}

/// Prints what one can walk or swim through in `world` though it looks solid,
/// and says how many such spots there are beyond those known for scenes of
/// this kind ([`KNOWN`]): a new thing without a body is always one. What gives
/// way on purpose says so with `World::set_passable`.
pub(crate) fn walk_through(
    (scene, name): (&str, &str),
    world: &mut World,
    ground: &(dyn Fn(Vec3) -> bool + Sync),
    scan: WorldScan,
) -> usize {
    use std::collections::BTreeMap;
    let known: BTreeMap<String, BTreeMap<String, usize>> =
        serde_json::from_str(KNOWN).expect("a table of numbers");
    let most = |kind: &str| {
        known
            .get(scene)
            .and_then(|k| k.get(kind))
            .copied()
            .unwrap_or(0)
    };
    let found = world.find_walk_through_with(&WalkThroughScan {
        world: scan,
        ground: Some(ground),
        ..Default::default()
    });
    for note in &found.notes {
        println!("{name}: {note}");
    }
    if engine::env::flag("SPOTS", false) {
        for s in found.spots.iter().take(25) {
            println!(
                "  {:.2} at {:.1} of {}",
                s.hi - s.lo,
                s.centre(),
                found.source_name(s.source)
            );
        }
    }
    // (Biggest first, a line for each kind of thing.)
    let mut kinds = BTreeMap::<&str, (usize, engine::walk_through::Spot)>::new();
    for s in &found.spots {
        kinds
            .entry(kind_of(found.source_name(s.source)))
            .or_insert((0, *s))
            .0 += 1;
    }
    let mut beyond = 0;
    for (kind, (many, s)) in kinds {
        let more = many.saturating_sub(most(kind));
        beyond += more;
        println!(
            "{scene}/{name}: {many} walked through ({more} new), {:.2} at {:.1} of {kind}",
            s.hi - s.lo,
            s.centre(),
        );
    }
    beyond
        + found
            .notes
            .iter()
            .filter(|n| n.starts_with("stopped"))
            .count()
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
