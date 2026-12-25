//! The Grand Athenaeum's rotunda as a place: its storeys, its spiral stairs,
//! and the four round galleries under it that tell of the dungeons. The
//! masonry is the town's (`game/src/towns/landmarks/athenaeum/cellars.rs`);
//! here is what the land, the host and everyone who walks must agree on.
//! Nobody lives down there, so it is no dungeon: no camps, no map pin.
use crate::destinations::Spot;
use serde::Deserialize;
use solvane_base::flat::{self, Frame};
use std::collections::BTreeSet;
use std::path::Path;

/// From one floor of the hall to the next, above and below the ground, m.
pub const STOREY_M: f32 = 6.2;
/// Floors under the ground.
pub const FLOORS: usize = 4;
/// The highest gallery over the ground.
const TOP: i32 = 2;
/// Pictures on each floor under the ground.
pub const BAYS: usize = 8;
/// How far the paving of the hall lies over the hill, m.
pub const SILL_M: f32 = 0.14;
/// The inner face of the wall, m from the middle.
pub const WALL_M: f32 = 16.8;
/// The inner edge of every gallery.
pub const RIM_M: f32 = 9.;
/// The two sides of the stairs.
pub const STAIR_M: [f32; 2] = [6.15, 8.91];
/// The hall is drawn and climbed in this many equal slices.
pub const SLICES: usize = 96;
/// Slices one flight takes.
pub const FLIGHT: usize = 42;
/// The first and the last slice of the gap in the ground floor over the
/// stairs down. The rest of that flight lies deep enough to walk under it.
pub const GAP: [usize; 2] = [45, 69];
/// A picture hangs a little to one side of its bay, its plaque to the other.
pub const PICTURE_ASIDE_M: f32 = 1.6;

/// Paintings on each storey over the ground.
pub const PAINTINGS: usize = 6;
/// A painting up there hangs this far to one side of its bay's middle.
pub const PAINTING_ASIDE_M: f32 = 1.39;

/// The rock stands back behind the wall's inner face and stops inside the
/// wall (which is 0.6 m thick), so it never shows, m.
const RADIUS_M: f32 = WALL_M + 0.3;
/// Rock taken out below the deepest paving, m.
const BED_M: f32 = 0.5;
/// How far under someone's feet a floor is still theirs, and how far over
/// them (they stand in a step), m.
const REACH_M: [f32; 2] = [3., 0.75];

/// Slice `i` turned round the middle, radians from the door.
pub fn turn(i: f32) -> f32 {
    i * std::f32::consts::TAU / SLICES as f32
}

/// The slice at which the flight up from `level` begins (0 the ground floor,
/// -1 the first cellar). Every flight ends half a turn on, less a landing.
pub fn foot(level: i32) -> usize {
    if [0, -1, -3].contains(&level) {
        27
    } else {
        75
    }
}

/// The slices of the landing that joins the flights to the gallery of `level`.
pub fn landing(level: i32) -> std::ops::Range<usize> {
    let first = match level {
        0 => GAP[1],
        1.. => (foot(level - 1) + FLIGHT) % SLICES,
        _ => foot(level) - 6,
    };
    first..first + 6
}

/// One dungeon's place on the wall.
#[derive(Clone, Debug)]
pub struct Picture {
    /// Its id in `bestiary.json`, and the name of its picture file.
    pub dungeon: String,
    pub name: String,
    pub levels: [u32; 2],
    /// What the plaque beside it tells.
    pub history: String,
    /// Where the dungeonometer's gate comes out, where the dungeon's own way
    /// in does not say.
    pub exit: Option<Spot>,
    /// 0 for the first floor under the ground.
    pub floor: usize,
    pub bay: usize,
}

impl Picture {
    /// The middle of its bay, radians round from the door.
    pub fn bay_turn(bay: usize) -> f32 {
        turn((bay * 12 + 6) as f32)
    }

    /// The middle of the picture itself.
    pub fn turn(&self) -> f32 {
        Self::bay_turn(self.bay) + PICTURE_ASIDE_M / WALL_M
    }

    /// On the floor `off_m` from the wall before the picture, in the hall's
    /// own metres: x, height over the paving of the ground floor, z.
    pub fn before(&self, off_m: f32) -> [f32; 3] {
        let (s, c) = self.turn().sin_cos();
        let r = WALL_M - off_m;
        [s * r, -((self.floor + 1) as f32) * STOREY_M, c * r]
    }
}

/// What hangs under the Athenaeum, `athenaeum_cellars.json` of a world.
#[derive(Clone, Debug)]
pub struct Gallery {
    /// The name of each floor, the first one under the ground first.
    pub floors: Vec<String>,
    pub pictures: Vec<Picture>,
}

impl Gallery {
    pub fn load(data: &Path, world: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Work {
            dungeon: String,
            history: String,
            #[serde(default)]
            exit: Option<Spot>,
        }
        #[derive(Deserialize)]
        struct Floor {
            name: String,
            works: Vec<Work>,
        }
        #[derive(Deserialize)]
        struct File {
            floors: Vec<Floor>,
        }
        #[derive(Deserialize)]
        struct Dungeon {
            id: String,
            name: String,
            levels: [u32; 2],
        }
        #[derive(Deserialize)]
        struct Bestiary {
            dungeons: Vec<Dungeon>,
        }
        let file: File = solvane_base::files::read_json(
            &data.join(format!("world/{world}/athenaeum_cellars.json")),
        )?;
        let known: Bestiary = solvane_base::files::read_json(&data.join("bestiary.json"))?;
        if file.floors.len() != FLOORS || file.floors.iter().any(|f| f.works.len() != BAYS) {
            return Err(format!(
                "The Athenaeum's cellars need {FLOORS} floors of {BAYS} pictures"
            ));
        }
        let mut hung = BTreeSet::new();
        let mut gallery = Gallery {
            floors: vec![],
            pictures: vec![],
        };
        for (floor, f) in file.floors.into_iter().enumerate() {
            gallery.floors.push(f.name);
            for (bay, w) in f.works.into_iter().enumerate() {
                let d = known.dungeons.iter().find(|d| d.id == w.dungeon);
                let d =
                    d.ok_or_else(|| format!("athenaeum_cellars.json: no dungeon {:?}", w.dungeon))?;
                if !hung.insert(w.dungeon.clone()) {
                    return Err(format!(
                        "athenaeum_cellars.json: {:?} hangs twice",
                        w.dungeon
                    ));
                }
                gallery.pictures.push(Picture {
                    dungeon: w.dungeon,
                    name: d.name.clone(),
                    levels: d.levels,
                    history: w.history,
                    exit: w.exit,
                    floor,
                    bay,
                });
            }
        }
        Ok(gallery)
    }
}

/// One of the hall's great paintings of Veridia, from the ground floor up
/// (`athenaeum.json` of a world, in the order they hang).
#[derive(Clone, Debug, Deserialize)]
pub struct Painting {
    pub id: String,
    pub title: String,
    /// Where the dungeonometer's gate comes out. Left out for a city with a
    /// consulate at the Circle of Nations: before that city's own gate.
    #[serde(default)]
    pub exit: Option<Spot>,
    #[serde(skip)]
    level: usize,
    #[serde(skip)]
    bay: usize,
}

impl Painting {
    pub fn load_all(data: &Path, world: &str) -> Result<Vec<Self>, String> {
        let mut all: Vec<Self> =
            solvane_base::files::read_json(&data.join(format!("world/{world}/athenaeum.json")))?;
        if all.len() != PAINTINGS * (TOP as usize + 1) {
            return Err(format!(
                "The Athenaeum needs {PAINTINGS} paintings on each storey"
            ));
        }
        for (i, p) in all.iter_mut().enumerate() {
            (p.level, p.bay) = (i / PAINTINGS, i % PAINTINGS);
            if p.exit.is_none() && !crate::embassies::CITIES.contains(&p.id.as_str()) {
                return Err(format!(
                    "athenaeum.json: {:?} has no consulate and needs an exit",
                    p.id
                ));
            }
        }
        Ok(all)
    }

    /// On the floor `off_m` from the wall before it, in the hall's own metres.
    pub fn before(&self, off_m: f32) -> [f32; 3] {
        let bay = std::f32::consts::TAU / PAINTINGS as f32;
        let (s, c) = ((self.bay as f32 + 0.5) * bay + PAINTING_ASIDE_M / WALL_M).sin_cos();
        let r = WALL_M - off_m;
        [s * r, self.level as f32 * STOREY_M, c * r]
    }
}

/// The hall over its surveyed foundation ([`crate::embassies`]).
#[derive(Clone, Copy, Debug)]
pub struct Cellars {
    /// The middle of the hall on the levelled hill.
    pub centre: [f32; 3],
}

impl Cellars {
    fn frame(&self) -> Frame<f32> {
        Frame::new(self.centre, crate::embassies::ARCHIVE_BEARING)
    }

    /// The height of the paving of the ground floor.
    pub fn paving(&self) -> f32 {
        self.centre[1] + SILL_M
    }

    /// From the hall's own metres (its door towards +z) into the world.
    pub fn to_world(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        let [wx, wz] = self.frame().to_world([x, z]);
        [wx, self.paving() + y, wz]
    }

    /// The middle of the brass compass on the deepest floor.
    pub fn compass(&self) -> [f32; 3] {
        self.to_world([0., -(FLOORS as f32) * STOREY_M, 0.])
    }

    /// The height of the deepest cut.
    pub fn bottom(&self) -> f32 {
        self.paving() - FLOORS as f32 * STOREY_M - BED_M
    }

    /// How far inside the shaft `p` is (metres; negative in the rock). It
    /// has no top of its own: above the hill there is nothing to take out.
    pub fn open(&self, p: [f32; 3]) -> f32 {
        (RADIUS_M - flat::dist(p, self.centre)).min(p[1] - self.bottom())
    }

    /// The land's density (positive in the ground) with the shaft taken out.
    pub fn carve(&self, p: [f32; 3], ground: f32) -> f32 {
        ground.min(-self.open(p))
    }

    /// The deepest cut under a rectangle of the land, if it reaches the shaft.
    pub fn carved_below(&self, min: [f32; 2], max: [f32; 2]) -> Option<f32> {
        let [x, _, z] = self.centre;
        let r = RADIUS_M + 1.;
        let meets = x + r >= min[0] && x - r <= max[0] && z + r >= min[1] && z - r <= max[1];
        meets.then(|| self.bottom() - 2.)
    }

    /// Whether a point is down in the cellars, under the paving of the hall.
    pub fn holds(&self, p: [f32; 3]) -> bool {
        p[1] < self.centre[1] && self.open(p) > 0.
    }

    /// The floor or stair of the hall under someone's feet, on any storey.
    pub fn deck(&self, feet: [f32; 3]) -> Option<f32> {
        let r = flat::dist(feet, self.centre);
        if r > WALL_M {
            return None;
        }
        let over = feet[1] - self.paving();
        if !(-(FLOORS as f32) * STOREY_M - 1. ..TOP as f32 * STOREY_M + REACH_M[0]).contains(&over)
        {
            return None;
        }
        let [x, z] = self.frame().to_own(feet);
        let slice = x.atan2(z).rem_euclid(std::f32::consts::TAU) / turn(1.);
        let under =
            Self::decks(r, slice).filter(|h| (-REACH_M[1]..REACH_M[0]).contains(&(over - h)));
        under.max_by(f32::total_cmp).map(|h| self.paving() + h)
    }

    /// Every floor and stair over one spot of the plan, as heights over the
    /// paving of the ground floor.
    fn decks(r: f32, slice: f32) -> impl Iterator<Item = f32> {
        let on_stairs = (STAIR_M[0]..=STAIR_M[1]).contains(&r);
        // How far past slice `first`, going round. What meets shares its edge.
        const EDGE: f32 = 0.02;
        let past =
            move |first: usize| (slice - first as f32 + EDGE).rem_euclid(SLICES as f32) - EDGE;
        let floors = (-(FLOORS as i32)..=TOP).filter(move |&level| {
            let gap = on_stairs && past(GAP[0]) < (GAP[1] - GAP[0]) as f32;
            match level {
                0 => !gap,
                l if l == -(FLOORS as i32) => true,
                l => r > STAIR_M[1] || r >= STAIR_M[0] && past(landing(l).start) <= 6. + EDGE,
            }
        });
        let flights = (-(FLOORS as i32)..TOP).filter_map(move |level| {
            let up = past(foot(level)) / FLIGHT as f32;
            (on_stairs && past(foot(level)) <= FLIGHT as f32 + EDGE)
                .then_some((level as f32 + up) * STOREY_M)
        });
        floors.map(|l| l as f32 * STOREY_M).chain(flights)
    }

    /// The ways through the hall for whoever walks after someone: a ring on
    /// every storey and the middle of every flight. Rings and flights share
    /// their points where they meet.
    pub fn lanes(&self) -> Vec<Vec<[f32; 3]>> {
        const RING_M: f32 = 12.4;
        let at = |i: usize, r: f32, y: f32| {
            let (s, c) = turn((i % SLICES) as f32).sin_cos();
            self.to_world([s * r, y, c * r])
        };
        let mid = (STAIR_M[0] + STAIR_M[1]) * 0.5;
        let mut lanes = vec![];
        for level in -(FLOORS as i32)..=TOP {
            let y = level as f32 * STOREY_M;
            lanes.push((0..=SLICES / 3).map(|k| at(k * 3, RING_M, y)).collect());
            // From the ring over the landing to the foot and the head.
            let join = landing(level).start + 3;
            if level != 0 {
                let (a, b) = (landing(level).start, landing(level).end);
                lanes.push(vec![at(join, RING_M, y), at(join, mid, y)]);
                if level < TOP {
                    lanes.push(vec![at(join, mid, y), at(b, mid, y)]);
                }
                lanes.push(vec![at(join, mid, y), at(a, mid, y)]);
            } else {
                lanes.push(vec![
                    at(join, RING_M, y),
                    at(join, mid, y),
                    at(GAP[1], mid, y),
                ]);
                lanes.push(vec![at(24, RING_M, y), at(24, mid, y), at(27, mid, y)]);
            }
            if level < TOP {
                let first = foot(level);
                lanes.push(
                    (0..=FLIGHT / 3)
                        .map(|k| {
                            at(
                                first + k * 3,
                                mid,
                                y + k as f32 * 3. / FLIGHT as f32 * STOREY_M,
                            )
                        })
                        .collect(),
                );
            }
        }
        lanes
    }

    /// Where the walk through the storeys begins: the foot of the stairs up
    /// (`up`) or the head of the stairs down, on the ground floor.
    pub fn stairs_from_ground(&self, up: bool) -> [f32; 3] {
        let (s, c) = turn(if up { 24. } else { 72. }).sin_cos();
        let mid = (STAIR_M[0] + STAIR_M[1]) * 0.5;
        self.to_world([s * mid, 0., c * mid])
    }

    /// Whether these feet stand in the hall on another storey than the ground
    /// floor.
    pub fn off_the_ground(&self, feet: [f32; 3]) -> bool {
        self.deck(feet)
            .is_some_and(|y| (y - self.paving()).abs() > 0.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hall() -> Cellars {
        Cellars {
            centre: [-1700., 12.5, 3300.],
        }
    }

    #[test]
    fn every_storey_has_its_floor_and_the_flights_lead_from_one_to_the_next() {
        let c = hall();
        let at = |i: f32, r: f32, y: f32| {
            let (s, k) = turn(i).sin_cos();
            c.deck(c.to_world([s * r, y, k * r]))
                .map(|y| y - c.paving())
        };
        let near = |a: Option<f32>, b: f32| a.is_some_and(|a| (a - b).abs() < 0.02);
        for level in -(FLOORS as i32)..=TOP {
            let y = level as f32 * STOREY_M;
            assert!(near(at(50., 13., y + 0.1), y), "ring {level}");
            let l = landing(level);
            assert!(
                near(at(l.start as f32 + 3., 7.5, y + 0.1), y),
                "landing {level}"
            );
            if level < TOP {
                // The flight up leaves this landing and ends at the next.
                let top = foot(level) + FLIGHT;
                assert_eq!(
                    top % SLICES,
                    landing(level + 1).start,
                    "flight up from {level}"
                );
                assert_eq!(
                    foot(level),
                    landing(level).end * usize::from(level != 0) + 27 * usize::from(level == 0)
                );
                assert!(near(at((foot(level) + 21) as f32, 7.5, y + 3.1), y + 3.1));
            }
        }
        // The gap over the stairs down, and the well in the middle.
        assert!(near(at(60., 7.5, -1.4), -9. / 42. * STOREY_M));
        assert_eq!(at(60., 3., -3.), None);
        assert!(near(at(60., 3., 0.), 0.));
        assert_eq!(at(60., 17.2, 0.), None);
    }

    #[test]
    fn everyone_who_follows_can_walk_every_lane() {
        let c = hall();
        for p in c.lanes().iter().flatten() {
            let y = c.deck(*p).unwrap_or_else(|| panic!("no floor at {p:?}"));
            assert!((y - p[1]).abs() < 0.05, "{p:?} floats over {y}");
        }
        assert!(!c.off_the_ground(c.stairs_from_ground(true)));
        assert!(!c.off_the_ground(c.stairs_from_ground(false)));
    }

    #[test]
    fn every_dungeon_hangs_once_and_the_deeper_the_worse() {
        let g = Gallery::load(&solvane_base::repo::data(), "veridia").unwrap();
        let bestiary: serde_json::Value =
            solvane_base::files::read_json(&solvane_base::repo::data().join("bestiary.json"))
                .unwrap();
        for d in bestiary["dungeons"].as_array().unwrap() {
            let id = d["id"].as_str().unwrap();
            assert!(
                g.pictures.iter().any(|p| p.dungeon == id),
                "{id} has no picture"
            );
            let file = format!("props/athenaeum/cellars/{id}.jpg");
            assert!(
                solvane_base::repo::game()
                    .join("assets")
                    .join(file)
                    .is_file(),
                "{id}"
            );
        }
        let first = |f: usize| {
            g.pictures
                .iter()
                .filter(move |p| p.floor == f)
                .map(|p| p.levels[1])
        };
        for f in 1..FLOORS {
            assert!(first(f).sum::<u32>() > first(f - 1).sum::<u32>());
        }
    }

    #[test]
    fn the_shaft_is_open_to_its_bed_and_leaves_the_hill_round_it() {
        let c = hall();
        assert!(c.bottom() < 12.5 - FLOORS as f32 * STOREY_M);
        for y in [12.4, 0., c.bottom() + 0.2] {
            assert!(c.carve([-1700., y, 3300.], 12.5 - y) < 0., "{y}");
            assert!(c.carve([-1700. + RADIUS_M + 0.2, y, 3300.], 12.5 - y) > 0.);
            assert!(c.holds([-1690., y, 3305.]));
        }
        assert!(c.carve([-1700., c.bottom() - 0.2, 3300.], 30.) > 0.);
        assert!(!c.holds([-1700., 13., 3300.]));
        assert_eq!(c.carved_below([-1600., 3300.], [-1500., 3400.]), None);
        assert!(c.carved_below([-1720., 3310.], [-1710., 3400.]).unwrap() < c.bottom());
    }
}
