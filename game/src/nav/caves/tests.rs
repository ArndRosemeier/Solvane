use super::*;
use engine::glam::Vec3;

/// Rooms as boxes: x, z from and to, and the floor's height at (x, z). Where two lie over each
/// other they are storeys.
type Room = ([f32; 4], fn(f32) -> f32);
struct Drawn(Vec<Room>);

impl Drawn {
    fn floors(&self, x: f32, z: f32) -> impl Iterator<Item = f32> + '_ {
        self.0.iter().filter(move |([a, b, c, d], _)| (*a..*c).contains(&x) && (*b..*d).contains(&z)).map(move |(_, y)| y(x))
    }
}

impl Ground for Drawn {
    fn stand(&self, [x, y, z]: [f32; 3], up: f32, down: f32) -> Option<Foothold> {
        let y = self.floors(x, z).filter(|f| *f < y + up && *f > y - down).reduce(f32::max)?;
        Some(Foothold { y, swims: false, over: false })
    }
    fn air(&self, [x, y, z]: [f32; 3]) -> bool {
        self.floors(x, z).any(|f| f < y)
    }
}

/// A room, a passage that climbs 10 m along x, and a room above; a gallery over the first room
/// with an open side; and a lower hall under the second one, reached by nothing but a jump.
fn place() -> Arc<CaveMap> {
    let drawn = Drawn(vec![
        ([0., 0., 20., 20.], |_| 0.),
        ([20., 8., 50., 11.], |x| (x - 20.) / 3.),
        ([50., 0., 70., 12.], |_| 10.),
        ([70., 0., 80., 12.], |_| 7.5),
        ([4., 4., 8., 32.], |_| 12.),
    ]);
    let seeds = [[10., 0., 10.], [60., 10., 10.], [6., 12., 30.]];
    Arc::new(CaveMap::grown(&drawn, seeds.into_iter(), [[1., 0., 1.]].into_iter()))
}

/// Three rooms in a row on one level, at x 0, 24 and 48, each 16 m square; the passages between
/// them lie at the south and at the north end (z 1.5 and 14.5): nobody sees from the first into
/// the last. One comes in from the open land by [`DEN_MOUTH`]. For tests with a whole host.
pub(crate) fn den() -> Arc<CaveStore> {
    let rooms = Drawn(vec![
        ([0., 0., 16., 16.], |_| 0.),
        ([16., 0., 24., 3.], |_| 0.),
        ([24., 0., 40., 16.], |_| 0.),
        ([40., 13., 48., 16.], |_| 0.),
        ([48., 0., 64., 16.], |_| 0.),
    ]);
    let store = Arc::new(CaveStore::new(1));
    store.put(0, Arc::new(CaveMap::grown(&rooms, [[8., 0., 8.]].into_iter(), std::iter::once(DEN_MOUTH))));
    store
}
pub(crate) const DEN_MOUTH: [f32; 3] = [0.25, 0., 8.25];

/// Whether a spot of [`den`] is on its floors, half a metre off counted in.
pub(crate) fn in_den([x, _, z]: [f32; 3]) -> bool {
    let room = |a: f32, b: f32, c: f32, d: f32| (a - 0.5..=c + 0.5).contains(&x) && (b - 0.5..=d + 0.5).contains(&z);
    room(0., 0., 16., 16.) || room(16., 0., 24., 3.) || room(24., 0., 40., 16.) || room(40., 13., 48., 16.) || room(48., 0., 64., 16.)
}

fn metres(cave: &Cave, a: [f32; 3], b: [f32; 3]) -> Option<f32> {
    let [a, b] = [a, b].map(|p| cave.near(p).unwrap());
    cave.way(a, b).map(|w| w.m)
}

/// Walks by [`Caves::steer`] alone, half a metre a time, and says where it ends.
fn walk(caves: &mut Caves, map: &CaveMap, from: [f32; 3], goal: [f32; 3]) -> ([f32; 3], f32) {
    let (mut at, mut far) = (from, 0.0);
    for _ in 0..600 {
        let to = caves.steer(1, at, goal, goal).expect("on the map");
        let d = solvane_base::flat::dist(at, to);
        if d < 0.05 {
            break;
        }
        let s = (0.25 / d).min(1.0);
        let next = [at[0] + (to[0] - at[0]) * s, at[1], at[2] + (to[2] - at[2]) * s];
        let floor = map.near(next, NEAR_CELLS).expect("never off the floor");
        at = [next[0], map.place(floor)[1], next[2]];
        far += d * s;
    }
    (at, far)
}

const LOW: [f32; 3] = [2., 0., 18.];
const HIGH: [f32; 3] = [68., 10., 2.];

#[test]
#[ignore = "slow: walks a cave of several storeys, near 100 ms"]
fn one_walks_over_rooms_and_ramps_to_the_storey_that_was_meant() {
    let map = place();
    let cave = Cave::new(map.clone());
    let m = metres(&cave, LOW, HIGH).unwrap();
    // 18.6 + 31.6 + 19.2 as the crow walks, a little more on a grid.
    assert!((68.0..80.0).contains(&m), "{m}");
    // Right over the first room, but there is no way up.
    assert_eq!(metres(&cave, LOW, [6., 12., 6.]), None);
    let store = Arc::new(CaveStore::new(1));
    store.put(0, map.clone());
    let mut caves = Caves::default();
    caves.share(store);
    let (at, far) = walk(&mut caves, &map, LOW, HIGH);
    assert!(Vec3::from(at).distance(HIGH.into()) < 0.5, "{at:?}");
    assert!(far < m + 1.0, "{far} m for a way of {m} m");
    assert!(matches!(caves.between(None, LOW, HIGH), WayBetween::Metres(_)));
    assert_eq!(caves.between(None, LOW, [500., 0., 0.]), WayBetween::Unknown);
}

#[test]
fn a_shut_door_shuts_the_way_until_it_opens() {
    // Two small rooms and the passage between them, with a door in it.
    let drawn = Drawn(vec![([0., 0., 8., 8.], |_| 0.), ([8., 2., 14., 5.], |_| 0.), ([14., 0., 22., 8.], |_| 0.)]);
    let map = Arc::new(CaveMap::grown(&drawn, [[4., 0., 4.]].into_iter(), [[1., 0., 1.]].into_iter()));
    let (here, there) = ([4., 0., 3.5], [18., 0., 3.5]);
    let store = Arc::new(CaveStore::new(1));
    store.put(0, map.clone());
    let mut caves = Caves::default();
    caves.share(store);
    let open = caves.between(None, here, there);
    assert!(matches!(open, WayBetween::Metres(_)));
    caves.set_shut(vec![Solid::cuboid([11., 1.5, 3.5], [0.1, 1.5, 1.6], 0.)]);
    assert_eq!(caves.between(None, here, there), WayBetween::Shut);
    let (at, _) = walk(&mut caves, &map, here, there);
    assert_eq!(at, here, "it waits where it is");
    assert!(caves.stranded(1, there) && caves.shut_in(1));
    // This side of the door nothing changed.
    assert!(matches!(caves.between(None, here, [9.5, 0., 3.5]), WayBetween::Metres(_)));
    caves.set_shut(vec![]);
    assert!(!caves.active(1), "it looks again");
    assert_eq!(caves.between(None, here, there), open);
    assert!(Vec3::from(walk(&mut caves, &map, here, there).0).distance(there.into()) < 0.5);
}

#[test]
fn a_drop_is_jumped_down_and_never_up() {
    let map = place();
    let cave = Cave::new(map.clone());
    let below = [75., 7.5, 10.];
    let m = metres(&cave, HIGH, below).unwrap();
    assert!((14.0..22.0).contains(&m), "{m}");
    assert_eq!(metres(&cave, below, HIGH), None);
    // From the gallery into the room under it is too deep.
    assert_eq!(metres(&cave, [6., 12., 30.], LOW), None);
}

/// Small enough to be read off real rock: two chambers and a ramp between them.
// Over budget: it alone proves that the maps are read off carved rock and what stands in it.
#[test]
fn a_carved_place_has_its_floors_mapped_without_what_stands_on_them() {
    let file = serde_json::from_value(serde_json::json!({
        "id": "test_den", "name": "Test Den", "place": "test", "seed": 3,
        "site": {
            "yard": { "at": [0., 0., -40.], "radius_m": 4., "wall_steep": 2. },
            "gorge": { "from": [0., 0., -50.], "to": [0., 0., -40.], "width_m": [4., 4.], "wall_steep": 2. },
        },
        "pieces": [
            { "id": "low", "kind": "chamber", "at": [0., 0., 0.], "size": [4., 4., 4.], "pillars": [] },
            { "id": "ramp", "kind": "tunnel", "points": [[0., 0., 0.], [0., 3., 12.]], "width_m": 3., "height_m": 3.5 },
            { "id": "high", "kind": "chamber", "at": [0., 3., 14.], "size": [4., 4., 4.], "pillars": [] },
        ],
    }));
    let warren = Warren::new(file.unwrap()).unwrap();
    let (low, high) = ([0., 0., -1.], [0., 3., 15.]);
    let m = |solids: Vec<Solid>| metres(&Cave::new(Arc::new(CaveMap::of(&warren, &|_, _| 40., solids))), low, high);
    let crate_at = |x: f32, half: f32| Solid::cuboid([x, 1.5, 6.], [half, 1.5, 0.5], 0.);
    let past = m(vec![crate_at(0.8, 0.6)]).unwrap();
    assert!((15.5..19.0).contains(&past), "{past} m past a crate at the wall");
    assert_eq!(m(vec![crate_at(0., 1.6)]), None, "a crate that fills the passage");
}

/// How many floors one walks to from `from`, and the step up to the nearest one beside them that
/// one does not: why nobody gets out of there.
pub(crate) fn rim(map: &CaveMap, from: Cell) -> (usize, Option<f32>) {
    let mut seen = std::collections::BTreeSet::from([from]);
    let mut todo = vec![from];
    let mut up = f32::INFINITY;
    while let Some(f) = todo.pop() {
        let floor = &map.floors[f as usize];
        let c = map.column(map.tile_of(f), f);
        for (d, [i, j]) in AROUND.iter().enumerate() {
            if floor.links & (1 << d) != 0 {
                let to = map.beside(floor.on, [c[0] + i, c[1] + j]).expect("linked");
                if seen.insert(to) {
                    todo.push(to);
                }
                continue;
            }
            for k in 1..=3 {
                for g in map.floors_at([c[0] + i * k, c[1] + j * k]) {
                    let more = map.floors[g as usize].on.y - floor.on.y;
                    if more > 0. {
                        up = up.min(more);
                    }
                }
            }
        }
    }
    (seen.len(), Some(up).filter(|u| u.is_finite()))
}

/// A hall 30 m long with something across it at x 15, all but the last `gap` metres of it.
struct Barred {
    gap: f32,
    tall: bool,
}

impl Ground for Barred {
    fn stand(&self, [x, _, z]: [f32; 3], _: f32, _: f32) -> Option<Foothold> {
        let inside = (0. ..30.).contains(&x) && (0. ..12.).contains(&z);
        let over = (15. ..16.).contains(&x) && z < 12. - self.gap;
        (inside && !(over && self.tall)).then_some(Foothold { y: 0., swims: false, over })
    }
    fn air(&self, _: [f32; 3]) -> bool {
        false
    }
}

#[test]
fn a_low_thing_is_climbed_over_only_where_no_short_way_goes_round() {
    let (from, to) = ([10., 0., 6.], [20., 0., 6.]);
    let barred = |gap, tall| Arc::new(CaveMap::grown(&Barred { gap, tall }, [from, to].into_iter(), std::iter::empty()));
    let far = |map: &Arc<CaveMap>| {
        let store = Arc::new(CaveStore::new(1));
        store.put(0, map.clone());
        let mut caves = Caves::default();
        caves.share(store);
        let (at, far) = walk(&mut caves, map, from, to);
        assert!(Vec3::from(at).distance(to.into()) < 0.5, "{at:?}");
        far
    };
    // Right across all of the hall: over it, straight on.
    let across = far(&barred(0., false));
    assert!(across < 10.6, "{across}");
    // A gap 4 m aside: round it.
    let round = far(&barred(2., false));
    assert!((12.0..15.0).contains(&round), "{round}");
    // A tall one shuts the hall.
    assert_eq!(metres(&Cave::new(barred(0., true)), from, to), None);
}
