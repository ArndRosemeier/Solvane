//! What lies about on a warren's floors: chips and rubble fallen from the
//! walls and roof, gathered at the walls' feet, the odd block, and the
//! things a place is strewn with by its stone ([`Strewn`]). Placed by rules
//! from the dug shape alone, so a new dungeon gets its litter without a
//! hand-laid list (Arnd's rule, 2026-12-11: almost nothing is smooth, and a
//! bare floor is an exception).
//!
//! The game draws them ([`Litter::kind`] picks the model) and leaves out
//! those that would stand in its props, fires and camps.

use crate::dungeon::{chamber_to_map, Drawn, PieceKind, Warren};
use crate::noise::{hash3, noise2, unit};
use crate::spread;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// How far apart the rules look at the floor (metres).
pub const STEP_M: f32 = 0.45;

/// How many looks share one reader of the drawn land.
const RUN: usize = 256;

/// How many such spots across a heap of one kind of thing is.
const HEAP_CELLS: i64 = 7;

/// Litter lies on the dug floor, at most this far above the piece's own
/// floor: never on a shelf of rock jutting from a wall at chest height.
pub const RAISED_MAX_M: f32 = 0.8;

/// Solid rock under a piece of litter at least this deep: a thinner shelf
/// is lost between the voxels, and its litter would hang in the air.
pub const SHELF_MIN_M: f32 = 1.25;

/// A thing that lies about in some places: a bone, a broken brick, a shell.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    /// Its model (the game's `assets/props/litter/<model>.glb`, `_lod1`, `_lod2`).
    pub model: String,
    /// How far across the model is as made, metres.
    pub across_m: f32,
    /// How far across one lies here, from the smallest to the largest.
    pub size_m: [f32; 2],
    /// How far it sinks into the floor, a share of its size.
    pub sink: f32,
    /// A round skull: it comes to rest on its side, its teeth or its back.
    #[serde(default)]
    pub rolls: bool,
}

/// What lies about by one kind of wall.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Strew {
    /// The share of a room's floor spots with something on them, about: more
    /// in its heaps, few between them. A passage has a fifth of it.
    pub share: f32,
    /// What, by weight.
    pub of: BTreeMap<String, f32>,
}

/// `data/looks/dungeons/strewn.json`: the things, and what each lining is
/// strewn with.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Strewn {
    pub things: BTreeMap<String, Thing>,
    /// Where a wall is not lined.
    pub natural: Strew,
    pub linings: BTreeMap<String, Strew>,
}

impl Strewn {
    /// Read and checked: every name has a thing, every share and weight counts.
    pub fn load(path: &Path) -> Result<Self, String> {
        let all: Self = solvane_base::files::read_json(path)?;
        let bad = |why: String| Err(format!("{}: {why}", path.display()));
        for (name, t) in &all.things {
            let [small, large] = t.size_m;
            if !(t.across_m > 0.0 && small > 0.0 && large >= small && (0.0..0.5).contains(&t.sink))
            {
                return bad(format!("{name}: a size or sink out of range"));
            }
        }
        for (lining, s) in all
            .linings
            .iter()
            .chain([(&"natural".to_owned(), &all.natural)])
        {
            if !(0.0..=0.25).contains(&s.share)
                || s.of.is_empty()
                || s.of.values().any(|w| *w <= 0.0)
            {
                return bad(format!("{lining}: a share or weight out of range"));
            }
            if let Some(name) = s.of.keys().find(|n| !all.things.contains_key(*n)) {
                return bad(format!("{lining}: no thing called {name:?}"));
            }
        }
        Ok(all)
    }
}

/// The strewing of one warren, room by room.
struct Ground<'a> {
    all: &'a Strewn,
    names: Vec<&'a str>,
    /// As [`Warren::linings`]: the last box that holds a point wins.
    boxes: Vec<(&'a Strew, [f32; 3], [f32; 3])>,
}

impl<'a> Ground<'a> {
    fn new(all: &'a Strewn, w: &Warren) -> Self {
        let of = |lining: &str| {
            all.linings
                .get(lining)
                .unwrap_or_else(|| panic!("strewn.json: nothing for {lining}"))
        };
        Self {
            all,
            names: all.things.keys().map(String::as_str).collect(),
            boxes: w
                .linings()
                .into_iter()
                .map(|(name, lo, hi)| (of(name), lo, hi))
                .collect(),
        }
    }

    fn at(&self, p: [f32; 3]) -> &'a Strew {
        let holds = |(_, lo, hi): &&(&Strew, [f32; 3], [f32; 3])| {
            (0..3).all(|k| (lo[k]..=hi[k]).contains(&p[k]))
        };
        self.boxes
            .iter()
            .rev()
            .find(holds)
            .map_or(&self.all.natural, |b| b.0)
    }

    /// The thing a throw of the dice (0..1) picks, by its place in the list.
    fn pick(&self, strew: &Strew, dice: f32) -> usize {
        let mut left = dice * strew.of.values().sum::<f32>();
        let mut name = "";
        for (n, weight) in &strew.of {
            name = n;
            left -= weight;
            if left < 0.0 {
                break;
            }
        }
        self.names
            .binary_search(&name)
            .expect("checked by Strewn::load")
    }
}

/// What a piece of litter is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LitterKind {
    /// A chip of rock, a hand across or less.
    Chip,
    /// A broken stone, a foot or two across.
    Rubble,
    /// A block fallen from the wall, knee high: only at a wall's foot.
    Block,
    /// One of [`Strewn::things`], by its place in that list.
    Thing(usize),
}

/// One piece of litter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Litter {
    /// The floor under its middle.
    pub at: [f32; 3],
    pub yaw_deg: f32,
    pub kind: LitterKind,
    /// Across, metres.
    pub size_m: f32,
    /// Which of the kind's models (0..).
    pub variant: u32,
    /// How far the floor under it rises per metre towards +x and +z.
    pub rise: [f32; 2],
}

/// The steepest floor loose things stay on (rise per metre, about 35
/// degrees): on more, such as the foot of a wall or a pillar, they roll off.
const REPOSE: f32 = 0.7;

/// The litter of `w`'s floors, in a fixed order for its seed.
pub fn litter(w: &Warren, strewn: &Strewn) -> Vec<Litter> {
    let ground = Ground::new(strewn, w);
    let seed = w.file().seed ^ 0x6c69_7474;
    // (Two guesses at one height in a cell are the same look.)
    let mut asked = BTreeSet::new();
    let looks: Vec<Look> = w
        .file()
        .pieces
        .iter()
        .flat_map(|piece| {
            let chamber = matches!(piece.kind, PieceKind::Chamber { .. });
            floor_guesses(&piece.kind)
                .into_iter()
                .map(move |guess| Look::new(seed, chamber, guess))
        })
        .filter(|look| asked.insert((look.cell, look.guess_y.to_bits())))
        .collect();
    // Finding a floor is a walk down through the dug shape: that is nearly
    // all of the work here, and each look's is its own. Looks side by side
    // ask for the same voxels, so they go in runs with one reader each.
    let floors = in_runs(w, &looks, |drawn, l| {
        floor_near(w, drawn, l.x, l.guess_y, l.z)
    });
    // The floors already looked at in each cell (pieces overlap where they
    // join): one look per floor, whichever piece finds it first.
    let mut seen: BTreeMap<(i64, i64), Vec<f32>> = BTreeMap::new();
    let first: Vec<(Look, f32)> = looks
        .into_iter()
        .zip(floors)
        .filter_map(|(look, floor)| {
            let floor = floor?;
            let floors = seen.entry(look.cell).or_default();
            if floors.iter().any(|f| (f - floor).abs() < 1.0) {
                return None;
            }
            floors.push(floor);
            Some((look, floor))
        })
        .collect();
    let found = in_runs(w, &first, |drawn, (look, floor)| {
        what_lies(w, drawn, &ground, seed, look, *floor)
    });
    found.into_iter().flatten().collect()
}

/// `ask` for every item, in order, runs of neighbours sharing what they
/// learnt of the drawn land.
fn in_runs<T: Sync, R: Send>(
    w: &Warren,
    items: &[T],
    ask: impl Fn(&Drawn, &T) -> R + Sync + Send,
) -> Vec<R> {
    let runs: Vec<&[T]> = items.chunks(RUN).collect();
    let answers = spread::map(&runs, |run| {
        let drawn = w.drawn();
        run.iter().map(|item| ask(&drawn, item)).collect::<Vec<R>>()
    });
    answers.into_iter().flatten().collect()
}

/// One spot of floor the rules look at.
struct Look {
    chamber: bool,
    /// The [`STEP_M`] cell of the plan it lies in, which decides all that
    /// chance decides about it.
    cell: (i64, i64),
    x: f32,
    z: f32,
    /// The piece's own floor there, roughly.
    guess_y: f32,
}

impl Look {
    fn new(seed: u64, chamber: bool, guess: [f32; 3]) -> Self {
        let cell @ (cx, cz) = (
            (guess[0] / STEP_M).floor() as i64,
            (guess[2] / STEP_M).floor() as i64,
        );
        let h = |k| chance(seed, cell, k);
        Look {
            chamber,
            cell,
            x: (cx as f32 + 0.15 + 0.7 * h(1)) * STEP_M,
            z: (cz as f32 + 0.15 + 0.7 * h(2)) * STEP_M,
            guess_y: guess[1],
        }
    }
}

/// The `k`th throw of the dice for a cell, 0..1.
fn chance(seed: u64, (cx, cz): (i64, i64), k: i64) -> f32 {
    unit(hash3(seed ^ k as u64, cx, cz))
}

/// What the rules lay on a spot of floor, if anything.
fn what_lies(
    w: &Warren,
    drawn: &Drawn,
    ground: &Ground,
    seed: u64,
    look: &Look,
    floor: f32,
) -> Option<Litter> {
    let Look { x, z, .. } = *look;
    let h = |k| chance(seed, look.cell, k);
    if w.water_level(x, z).is_some_and(|l| l > floor - 0.05) {
        return None;
    }
    if w.by_lava(x, floor, z, 0.1) {
        return None;
    }
    // Near a wall the open air a metre up is less than a metre.
    let wall = (1.0 - w.open([x, floor + 1.0, z]).clamp(0.0, 1.0)).powf(1.5);
    // Fall drifts in patches, not an even sprinkle.
    let patch = (0.5 + 0.9 * noise2(seed ^ 0x51, x * 0.33, z * 0.33)).clamp(0.15, 1.0);
    let roll = h(3);
    let mut at = 0.0;
    let mut pick = |p: f32| {
        let hit = roll >= at && roll < at + p;
        at += p;
        hit
    };
    let strew = ground.at([x, floor + 0.5, z]);
    // They lie in heaps with bare floor between them, a few strays apart.
    let heap = ((0.15 + noise2(seed ^ 0xb0, x * 0.35, z * 0.35)) / 0.35).clamp(0.0, 1.0);
    let things = strew.share * (0.12 + 1.6 * heap) * if look.chamber { 1.0 } else { 0.2 };
    let kind = if wall > 0.5 && pick(0.1 * patch) {
        LitterKind::Block
    } else if pick((0.03 + 0.35 * wall) * patch) {
        LitterKind::Rubble
    } else if pick(things) {
        // Most of a heap is one kind of thing.
        let (cx, cz) = look.cell;
        let of_the_heap = chance(
            seed,
            (cx.div_euclid(HEAP_CELLS), cz.div_euclid(HEAP_CELLS)),
            9,
        );
        LitterKind::Thing(ground.pick(strew, if h(8) < 0.65 { of_the_heap } else { h(7) }))
    } else if pick((0.12 + 0.6 * wall) * patch) {
        LitterKind::Chip
    } else {
        return None;
    };
    let r = h(4);
    let size_m = match kind {
        LitterKind::Chip => 0.1 + 0.2 * r * r,
        LitterKind::Rubble => 0.3 + 0.4 * r,
        LitterKind::Block => 0.7 + 0.6 * r,
        LitterKind::Thing(i) => {
            let [small, large] = ground.all.things[ground.names[i]].size_m;
            small + (large - small) * r * r // more small ones than large
        }
    };
    let rise = floor_rise(drawn, [x, floor, z], (size_m * 0.5).max(0.25));
    if rise[0].hypot(rise[1]) > REPOSE {
        return None;
    }
    Some(Litter {
        at: [x, floor, z],
        yaw_deg: h(5) * 360.0,
        kind,
        size_m,
        variant: (h(6) * 1000.0) as u32,
        rise,
    })
}

/// Points on a piece's floor as drawn (x, rough floor y, z), every
/// [`STEP_M`]: along and across a tunnel or cut, over a chamber. Shafts
/// (a ramp round a drop) get none.
fn floor_guesses(k: &PieceKind) -> Vec<[f32; 3]> {
    let mut out = vec![];
    match k {
        PieceKind::Tunnel {
            points, width_m, ..
        }
        | PieceKind::Cut { points, width_m } => {
            for seg in points.windows(2) {
                let (a, b) = (seg[0], seg[1]);
                let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
                let len = dx.hypot(dz);
                if len < 0.01 {
                    continue;
                }
                let (ux, uz) = (dx / len, dz / len);
                let half = width_m * 0.5 + 0.5;
                let mut t = 0.0;
                while t <= len {
                    let y = a[1] + (b[1] - a[1]) * t / len;
                    let mut s = -half;
                    while s <= half {
                        out.push([a[0] + ux * t - uz * s, y, a[2] + uz * t + ux * s]);
                        s += STEP_M;
                    }
                    t += STEP_M;
                }
            }
        }
        PieceKind::Chamber {
            at, size, yaw_deg, ..
        } => {
            let (hx, hz) = (size[0] + 0.5, size[2] + 0.5);
            let mut u = -hx;
            while u <= hx {
                let mut v = -hz;
                while v <= hz {
                    let (dx, dz) = chamber_to_map(*yaw_deg, [u, v]);
                    out.push([at[0] + dx, at[1], at[2] + dz]);
                    v += STEP_M;
                }
                u += STEP_M;
            }
        }
        PieceKind::Shaft { .. } => {}
    }
    out
}

/// The floor at (x, z) near height `y` (the piece's own floor there), or
/// `None`: rock there, a sliver too thin to lie on, or a shelf of the wall
/// (higher than [`RAISED_MAX_M`] over the floor, or on less than
/// [`SHELF_MIN_M`] of rock). A raised deck is a floor of its own.
fn floor_near(w: &Warren, drawn: &Drawn, x: f32, y: f32, z: f32) -> Option<f32> {
    let start = [1.6, 0.6, 2.6]
        .into_iter()
        .map(|d| y + d)
        .find(|&s| w.open([x, s, z]) > 0.05)?;
    let f = w.floor_below_by(drawn, [x, start, z], start - y + 1.5)?;
    // On a shelf the voxels do not draw it would hang in the air.
    if !w.on_raised_deck([x, f, z]) {
        drawn.floor(x, f, z)?;
    }
    let clear = [0.1, 0.3, 0.6]
        .iter()
        .all(|d| drawn.open([x, f + d, z]) > 0.02);
    let on_rock = || {
        f <= y + RAISED_MAX_M
            && (1..=5).all(|i| w.open([x, f - SHELF_MIN_M * i as f32 / 5.0, z]) <= 0.0)
    };
    (clear && (w.on_raised_deck([x, f, z]) || on_rock())).then_some(f)
}

/// How far the floor as drawn rises per metre towards +x and +z, measured
/// `reach` to either side of `at` (to one side beside a wall). Level where
/// no rock is drawn: a raised deck.
fn floor_rise(drawn: &Drawn, at: [f32; 3], reach: f32) -> [f32; 2] {
    let floor = |dx: f32, dz: f32| drawn.floor(at[0] + dx, at[1] + reach, at[2] + dz);
    [[1.0, 0.0], [0.0, 1.0]].map(|[ux, uz]| {
        let (up, down) = (
            floor(ux * reach, uz * reach),
            floor(-ux * reach, -uz * reach),
        );
        match (up, down) {
            (Some(a), Some(b)) => (a - b) / (2.0 * reach),
            (Some(a), None) => (a - at[1]) / reach,
            (None, Some(b)) => (at[1] - b) / reach,
            (None, None) => 0.0,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::WarrenFile;

    /// A shaft whose ramp is a shelf `thick_m` deep, starting at y = -10
    /// due south of the shaft's middle (0, 0).
    fn shaft(thick_m: f32) -> Warren {
        let file: WarrenFile = serde_json::from_value(serde_json::json!({
            "id": "s", "name": "S", "place": "s", "seed": 7,
            "site": {
                "gorge": { "from": [0, 0, -100], "to": [0, 0, -60], "width_m": [10, 20], "wall_steep": 2.5 },
                "yard": { "at": [0, 0, -60], "radius_m": 15, "wall_steep": 2.5 }
            },
            "pieces": [
                { "id": "s", "kind": "shaft", "at": [0, -30, 0], "radius_m": 12, "ramp_m": 5,
                  "ramp_from_y": -10, "ramp_to_y": -28, "turns": 1, "start_deg": 180,
                  "ramp_thick_m": thick_m }
            ]
        }))
        .unwrap();
        Warren::new(file).unwrap()
    }

    /// Stones hung 10 to 50 cm over the Hollow Sun's floors, set on the
    /// carve's own shape where the voxels draw the rock lower.
    #[test]
    fn a_floor_is_where_the_voxels_draw_it() {
        let w = shaft(3.0);
        let mut off = 0.0f32;
        let drawn = w.drawn_reader();
        for i in 0..40 {
            let (s, c) = (i as f32 * 0.157).sin_cos();
            for r in [2.3, 6.4, 9.7, 11.3] {
                let (x, z) = (r * s, r * c);
                let Some(f) = w.floor_below([x, -26.0, z], 6.0) else {
                    continue;
                };
                assert!(
                    w.drawn_open([x, f - 0.02, z]) < 0.0,
                    "in the air at {x} {f} {z}"
                );
                assert!(
                    w.drawn_open([x, f + 0.02, z]) > 0.0,
                    "in the rock at {x} {f} {z}"
                );
                assert_eq!(
                    drawn([x, f, z]),
                    w.drawn_open([x, f, z]),
                    "the reader remembers wrongly"
                );
                off = off.max(w.open([x, f, z]).abs());
            }
        }
        assert!(
            off > 0.05,
            "the carve and the voxels never differ here: {off}"
        );
    }

    #[test]
    fn a_room_is_strewn_from_its_own_list_by_weight() {
        let thing =
            serde_json::json!({ "model": "m", "across_m": 1.0, "size_m": [0.2, 0.4], "sink": 0.0 });
        let strewn: Strewn = serde_json::from_value(serde_json::json!({
            "things": { "bone": thing, "brick": thing, "shell": thing },
            "natural": { "share": 0.1, "of": { "bone": 1 } },
            "linings": { "kiln": { "share": 0.1, "of": { "brick": 3, "shell": 1 } } }
        }))
        .unwrap();
        let ground = Ground {
            all: &strewn,
            names: strewn.things.keys().map(String::as_str).collect(),
            boxes: vec![(&strewn.linings["kiln"], [0.0; 3], [9.0; 3])],
        };
        let at = |p, dice| ground.names[ground.pick(ground.at(p), dice)];
        assert_eq!(at([20.0, 1.0, 1.0], 0.99), "bone", "outside the room");
        assert_eq!(
            [0.0, 0.74, 0.76, 1.0].map(|d| at([1.0; 3], d)),
            ["brick", "brick", "shell", "shell"]
        );
    }

    #[test]
    fn litter_lies_on_the_floor_never_on_a_shelf_of_the_wall() {
        // A deep ramp at its own floor is floor.
        let deep = shaft(3.0);
        let near = |w: &Warren, x, y, z| floor_near(w, &w.drawn(), x, y, z);
        let f = near(&deep, 0.0, -10.0, -9.5).expect("the ramp is a floor");
        assert!((f + 10.0).abs() < 0.3, "{f}");
        // The same ramp 1.5 m over the floor looked for is a shelf.
        assert_eq!(near(&deep, 0.0, -11.5, -9.5), None);
        // A ramp too thin for the voxels to draw holds nothing.
        assert_eq!(near(&shaft(0.5), 0.0, -10.0, -9.5), None);
    }
}
