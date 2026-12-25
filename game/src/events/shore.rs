//! What lies on the bed of a shore the lowest tide bares ([`Shore`]): a cave
//! in a reef of leaning sheets with a floor of shells, an old ship on its side, and the
//! weed-hung ledges round them. It is always there and under water at any
//! other time, but for the tops of the rocks and a few ribs of the wreck.
use crate::dungeon::landmarks::hewn::{block, stone_of, Dress, SPLIT};
use crate::land::strand;
use engine::living_lights::{GlowCeiling, PreparedCeiling};
use engine::mesh::PreparedMesh;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::noise::Rng;
use solvane_rules::happenings::Shore;
use std::collections::HashSet;
use std::f32::consts::TAU;

/// The chamber: half its width, how deep it goes in behind the chest, and
/// its height, metres. It is open to the front.
const HALF_W: f32 = 2.9;
const BACK: f32 = 2.6;
const HIGH: f32 = 3.0;
/// How far the sheets of rock lean over, and a block's length along the
/// strike and up the sheet.
const LEAN: f32 = 0.38;
const JOINT: [f32; 2] = [1.7, 1.15];
/// Ledges in a ring round the cave.
const LEDGES: usize = 13;
/// The wreck is this many times the old hulls of Salvage Beach.
const SHIP: f32 = 2.5;
/// Rock the sea works on, and where the block above has gone: one rough break.
const TORN: Dress = Dress {
    chip_m: 0.16,
    worn: 0.7,
};
const SNAPPED: Dress = Dress {
    chip_m: 0.55,
    worn: 0.9,
};

/// One mesh in the world, and whether it stops walkers.
pub type Part = (PreparedMesh, Place, bool);

/// The things of a shore by what they are made of.
#[derive(Default)]
struct Bed {
    rock: Mesh,
    weed: Mesh,
    /// Undersides of the cave's roof, for the lights that cling there.
    roof: Vec<Vec3>,
}

/// A point of the cave: across, up and out through its mouth.
struct Frame {
    foot: Vec3,
    across: Vec3,
    out: Vec3,
}

impl Frame {
    fn at(&self, p: Vec3) -> Vec3 {
        self.across * p.x + Vec3::Y * p.y + self.out * p.z
    }

    /// The axes of a slab turned within the cave's own.
    fn turned(&self, q: Quat) -> [Vec3; 3] {
        [Vec3::X, Vec3::Y, Vec3::Z].map(|a| self.at(q * a))
    }
}

/// Sea-lights under the cave's roof: they glow by themselves, tide or no tide.
const LIGHT: (u8, u8, u8) = (96, 214, 196);

pub struct Built {
    pub parts: Vec<Part>,
    pub lights: PreparedCeiling,
    pub lamp: Lamp,
}

pub fn build(land: &Continent, shore: &Shore) -> EngineResult<Built> {
    let [x, z, yaw] = shore.cave;
    let mut rng = Rng::new(solvane_base::rng::name_hash(0x5EA, &shore.id));
    let [ox, oz] = solvane_base::flat::toward(yaw);
    let out = Vec3::new(ox, 0., oz);
    let frame = Frame {
        foot: Vec3::new(x, land.drawn_height(x, z), z),
        across: Vec3::Y.cross(out),
        out,
    };
    let ground = |p: Vec3| land.drawn_height(x + p.x, z + p.z) - frame.foot.y;

    let mut bed = Bed::default();
    let cave = Reef {
        mid: Vec3::ZERO,
        reach: [8.4, 8.8],
        high: 5.6,
        hollow: true,
    };
    reef(&mut bed, &frame, &cave, &ground, &mut rng)?;
    let wreck = Vec3::new(shore.wreck[0] - x, 0., shore.wreck[1] - z);
    for i in 0..LEDGES {
        let turn = (i as f32 + rng.range([-0.3, 0.3])) * TAU / LEDGES as f32;
        let p = Vec3::new(turn.sin(), 0., turn.cos()) * rng.range([13., 34.]);
        // The way in and the ship keep clear.
        let [side, ahead] = [p.dot(frame.across), p.dot(out)];
        if (side.abs() < 4.5 && ahead > 0.) || p.distance(wreck) < 13. {
            continue;
        }
        let low = Reef {
            mid: p,
            reach: [rng.range([2., 5.]), rng.range([1.2, 2.8])],
            high: rng.range([0.9, 2.3]),
            hollow: false,
        };
        reef(&mut bed, &frame, &low, &ground, &mut rng)?;
    }
    stone_of("granite", 2.4, &mut bed.rock)?;
    bed.rock.set_growth(Growth {
        moss: 0.16,
        lichen: 0.16,
        stains: 0.55,
    })?;
    strand::weed_cloth(&mut bed.weed)?;

    let here = Place::new(frame.foot.x, frame.foot.y, frame.foot.z);
    let mut parts = vec![
        (bed.rock.prepare(), here, true),
        (bed.weed.prepare(), here, false),
    ];
    ship(&mut parts, land, shore, &mut rng)?;
    litter(&mut parts, land, &frame, &mut rng)?;
    let (r, g, b) = LIGHT;
    let lights = GlowCeiling {
        color: rgb(r, g, b),
        glow: 5.0,
        thread_m: 0.16,
        worms_per_lamp: 0,
        ..GlowCeiling::new(bed.roof.iter().map(|&p| frame.foot + p).collect())
    }
    .prepare()?;
    let lamp = Lamp::point(
        frame.foot + frame.at(Vec3::new(0.3, HIGH - 0.7, 0.4)),
        rgb(r, g, b),
        1.6,
        9.0,
    )
    .shadows(false);
    Ok(Built {
        parts,
        lights,
        lamp,
    })
}

/// A heap of rock on the bed: sheets standing on edge along the one strike
/// of the shore, jointed into blocks, every top a rough break.
struct Reef {
    /// Its middle, how far it reaches along the strike and across it, and
    /// how high its crown stands over the bed.
    mid: Vec3,
    reach: [f32; 2],
    high: f32,
    /// A chamber is left open under the crown.
    hollow: bool,
}

impl Reef {
    /// How high the rock stands at `p`, in the cave's own axes from its middle.
    fn crown(&self, p: Vec3) -> f32 {
        let far = (p.x / self.reach[1]).powi(2) + (p.z / self.reach[0]).powi(2);
        self.high * (1. - far)
    }

    /// Whether the chamber is there: straight-sided below, drawn together
    /// above, and open to the front.
    fn open(&self, p: Vec3) -> bool {
        let lean = (p.y / HIGH).max(0.).powi(3);
        self.hollow && p.z > -BACK && p.y < HIGH && p.x.abs() < HALF_W * (1. - 0.45 * lean)
    }
}

/// One sheet: where it lies across the strike, its joints' shift, and how
/// much of the crown each length of it keeps.
struct Sheet {
    mid: f32,
    half: f32,
    shift: [f32; 2],
    keeps: Vec<f32>,
}

fn reef(
    bed: &mut Bed,
    f: &Frame,
    r: &Reef,
    ground: &dyn Fn(Vec3) -> f32,
    rng: &mut Rng,
) -> EngineResult<()> {
    let axes = f.turned(Quat::from_rotation_z(LEAN));
    // The same axes seen from the cave, to work in its own metres.
    let own = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| Quat::from_rotation_z(LEAN) * a);
    let foot = ground(r.mid);
    let wide = r.reach[1] + 2.;
    let lengths = (2. * r.reach[0] / JOINT[0]) as usize + 2;
    let mut sheets = vec![];
    let mut from = -wide;
    while from < wide {
        let half = rng.range([0.2, 0.52]);
        // A hard sheet is left standing where its neighbours broke away.
        let proud = if rng.f32() < 0.4 {
            [0.85, 1.12]
        } else {
            [0.45, 0.85]
        };
        sheets.push(Sheet {
            mid: from + half,
            half,
            shift: [rng.range([0., JOINT[0]]), rng.range([0., JOINT[1]])],
            keeps: (0..lengths).map(|_| rng.range(proud)).collect(),
        });
        from += half * 2.;
    }
    let spot = |s: &Sheet, u: usize, v: i32| {
        let along = u as f32 * JOINT[0] + s.shift[0] - r.reach[0] - JOINT[0] * 0.5;
        own[2] * along + own[1] * (v as f32 * JOINT[1] + s.shift[1]) + own[0] * s.mid
    };
    let stood = |k: usize, u: usize, v: i32| {
        let Some(s) = sheets.get(k).filter(|s| u < s.keeps.len()) else {
            return false;
        };
        let p = spot(s, u, v);
        p.y < r.crown(p) * s.keeps[u] - JOINT[1] * 0.3 && !r.open(p)
    };
    let rows = -2..=(r.high / JOINT[1]) as i32 + 3;
    // What no other block holds up came down long ago.
    let mut held = HashSet::new();
    let mut next: Vec<_> = (0..sheets.len())
        .flat_map(|k| (0..lengths).map(move |u| (k, u, -2)))
        .collect();
    while let Some((k, u, v)) = next.pop() {
        if !rows.contains(&v) || !stood(k, u, v) || !held.insert((k, u, v)) {
            continue;
        }
        next.extend([
            (k, u.wrapping_sub(1), v),
            (k, u + 1, v),
            (k, u, v - 1),
            (k, u, v + 1),
        ]);
        // Sheets lie shifted: a block bears on those it really lies against.
        let [z, y] = sheets[k].shift;
        next.extend(
            [k.wrapping_sub(1), k + 1]
                .into_iter()
                .filter(|k| {
                    sheets.get(*k).is_some_and(|s| {
                        (s.shift[0] - z).abs() < JOINT[0] * 0.7
                            && (s.shift[1] - y).abs() < JOINT[1] * 0.7
                    })
                })
                .map(|k| (k, u, v)),
        );
    }
    let rock = |k: usize, u: usize, v: i32| held.contains(&(k, u, v));
    for (k, s) in sheets.iter().enumerate() {
        for u in 0..s.keeps.len() {
            for v in rows.clone() {
                if !rock(k, u, v) {
                    continue;
                }
                let (top, side) = (
                    !rock(k, u, v + 1),
                    [k.wrapping_sub(1), k + 1].map(|k| !rock(k, u, v)),
                );
                // (And the one below the top, which bears it: the sheets' joints open on it.)
                let ends = !rock(k, u.wrapping_sub(1), v)
                    || !rock(k, u + 1, v)
                    || !rock(k, u, v - 1)
                    || !rock(k, u, v + 2);
                if !(top || side[0] || side[1] || ends) {
                    continue;
                }
                // Each joint is open, and no face lies in the plane of the one above.
                let odd = (u as i32 + v).rem_euclid(2) as f32;
                let under = v > 0 && r.open(spot(s, u, v - 1));
                let h = Vec3::new(
                    s.half * 1.04,
                    JOINT[1] * rng.range([0.5, 0.54]),
                    JOINT[0] * (rng.range([0.485, 0.497]) - 0.01 * odd),
                );
                let p = spot(s, u, v)
                    + own[1] * rng.range([-0.08, 0.08])
                    + own[0] * ((odd - 0.5) * 0.07);
                let c = r.mid + f.at(p) + Vec3::Y * foot;
                let dye = rgb(150, 146, 140).lerp(rgb(214, 206, 194), rng.f32());
                block(
                    &mut bed.rock,
                    c,
                    axes,
                    h,
                    dye,
                    if top { SNAPPED } else { TORN },
                    rng,
                )?;
                for _ in 0..if under { 7 } else { 0 } {
                    let on = axes[0] * rng.range([-h.x, h.x]) + axes[2] * rng.range([-h.z, h.z]);
                    bed.roof.push(c + on * 0.7 - axes[1] * h.y);
                }
                for (out, bare) in [(-1f32, side[0]), (1., side[1])] {
                    if top && bare && p.y > 0.3 && rng.f32() < 0.6 {
                        fringe(
                            &mut bed.weed,
                            c + axes[1] * h.y * 0.86,
                            axes[0] * out,
                            axes[2],
                            [h.x, h.z * 0.85],
                            p.y.min(1.3),
                            rng,
                        )?;
                    }
                }
            }
        }
    }
    // What has come down since lies about its foot.
    for _ in 0..(r.reach[0] * 5.) as usize {
        let turn = rng.range([0., TAU]);
        let far = rng.range([0.75, 1.35]);
        let p = Vec3::new(
            turn.sin() * r.reach[1] * far,
            0.,
            turn.cos() * r.reach[0] * far,
        );
        if r.hollow && p.z > 0. && p.x.abs() < HALF_W * 0.7 {
            continue;
        }
        rubble(bed, r.mid + f.at(p), rng.range([0.08, 0.42]), ground, rng)?;
    }
    Ok(())
}

/// A stone lying where it fell.
fn rubble(
    bed: &mut Bed,
    p: Vec3,
    s: f32,
    ground: &dyn Fn(Vec3) -> f32,
    rng: &mut Rng,
) -> EngineResult<()> {
    let q =
        Quat::from_rotation_y(rng.range([0., TAU])) * Quat::from_rotation_x(rng.range([-0.4, 0.4]));
    let h = Vec3::new(s * rng.range([0.8, 1.5]), s * rng.range([0.35, 0.7]), s);
    let dye = rgb(140, 138, 134).lerp(rgb(200, 192, 182), rng.f32());
    let c = p.with_y(ground(p) + h.y * 0.5);
    block(
        &mut bed.rock,
        c,
        [Vec3::X, Vec3::Y, Vec3::Z].map(|a| q * a),
        h,
        dye,
        SPLIT,
        rng,
    )
}

/// Weed on the top edge of a rock, hanging down its face: `face` looks out
/// of the rock, the edge runs `reach[1]` each way along `along` and lies
/// `reach[0]` out from `top`. It hangs limp, as weed does out of the water.
fn fringe(
    m: &mut Mesh,
    top: Vec3,
    face: Vec3,
    along: Vec3,
    reach: [f32; 2],
    drop: f32,
    rng: &mut Rng,
) -> EngineResult<()> {
    let flat = face.with_y(0.).normalize_or(Vec3::X);
    let dyes = [
        rgb(128, 98, 58),
        rgb(96, 84, 46),
        rgb(150, 116, 66),
        rgb(84, 92, 52),
        rgb(118, 74, 56),
    ];
    let count = (reach[1] * 2. * 13.) as usize;
    let thick = rng.range([0.35, 1.]);
    for _ in 0..count {
        if rng.f32() > thick {
            continue;
        }
        let dye = dyes[(rng.next_u64() % 5) as usize].lerp(rgb(40, 34, 22), rng.range([0., 0.5]));
        let root = top
            + along * rng.range([-reach[1], reach[1]])
            + face * reach[0] * rng.range([0.2, 0.9]);
        let long = drop.min(1.5) * rng.range([0.25, 1.]);
        let wide = rng.range([0.02, 0.055]);
        let over = top + face * (reach[0] + rng.range([0.03, 0.12]));
        let edge = root + flat * (over - root).dot(flat).max(0.);
        let sway = along * rng.range([-0.12, 0.12]);
        let path = [
            root + Vec3::Y * 0.05,
            edge + Vec3::Y * 0.03,
            edge + flat * 0.05 + sway * 0.4 - Vec3::Y * long * 0.4,
            edge + flat * 0.03 + sway - Vec3::Y * long,
        ];
        strand::blade(m, &path, wide, along.normalize_or(Vec3::X), dye)?;
    }
    Ok(())
}

/// The ship, on her side with her ribs open, and what fell out of her.
fn ship(parts: &mut Vec<Part>, land: &Continent, shore: &Shore, rng: &mut Rng) -> EngineResult<()> {
    let [x, z, yaw] = shore.wreck;
    let on = |x: f32, z: f32| land.drawn_height(x, z);
    // The hull is built along its own x.
    let at = Place::new(x, on(x, z) + 0.1, z)
        .with_yaw_deg(yaw - 90.)
        .with_roll_deg(3.)
        .with_pitch_deg(17.)
        .with_scale(SHIP);
    parts.push((strand::hulk()?.prepare(), at, true));
    for k in 0..9 {
        let p = Vec3::new(x, 0., z) + Vec3::new(rng.range([-11., 11.]), 0., rng.range([-9., 9.]));
        let place = Place::new(p.x, on(p.x, p.z), p.z)
            .with_yaw_deg(rng.range([0., 360.]))
            .with_scale(rng.range([1.2, 2.]));
        parts.push((strand::timber(k)?.prepare(), place, false));
    }
    Ok(())
}

/// Shells, pebbles and heaps of weed on the floor of the cave and round it.
fn litter(parts: &mut Vec<Part>, land: &Continent, f: &Frame, rng: &mut Rng) -> EngineResult<()> {
    for k in 0..64 {
        let near = k < 22;
        let p = if near {
            f.at(Vec3::new(
                rng.range([-2.3, 2.3]),
                0.,
                rng.range([-BACK, 9.5]),
            ))
        } else {
            let turn = rng.range([0., TAU]);
            Vec3::new(turn.sin(), 0., turn.cos()) * rng.range([5., 32.])
        };
        let (x, z) = (f.foot.x + p.x, f.foot.z + p.z);
        let mesh = match k % 4 {
            0 | 1 => strand::shells(k)?,
            2 => strand::shingle(k)?,
            _ => strand::weed(k)?,
        };
        let size = rng.range([0.9, 1.6]);
        parts.push((
            mesh.prepare(),
            Place::new(x, land.drawn_height(x, z), z)
                .with_yaw_deg(rng.range([0., 360.]))
                .with_scale(size),
            false,
        ));
    }
    Ok(())
}

/// Every shore of the data is one the sea can leave: its cave and its ship
/// lie under water and fall dry, one walks to them from the beach, and no
/// harbour is near enough to lose its water.
#[test]
#[ignore = "slow: shapes the whole continent"]
fn every_shore_falls_dry_at_the_lowest_tide_and_no_harbour_does() {
    let land = crate::land::game_continent(
        &solvane_base::repo::data(),
        crate::land::game_area().unwrap(),
        8.,
    )
    .unwrap();
    let tide = &solvane_rules::test_rules().events.tide;
    let sea = land.map.frame.sea_level_m;
    let height = |p: [f32; 2]| land.drawn_height(p[0], p[1]) - sea;
    for s in &tide.shores {
        let id = &s.id;
        for (what, [x, z, _]) in [("cave", s.cave), ("wreck", s.wreck)] {
            let h = height([x, z]);
            assert!(h < -0.9, "{id}: the {what} is never under water ({h})");
            assert!(
                h > 0.35 - tide.drops_m,
                "{id}: the {what} stays under water ({h})"
            );
            assert_eq!(
                land.water_level(x, z),
                Some(sea),
                "{id}: the {what} is not in the sea"
            );
        }
        let [x, z, yaw] = s.cave;
        let way = solvane_base::flat::toward(yaw);
        let mut last = height([x, z]);
        for step in 1..=60 {
            let h = height([x + way[0] * step as f32, z + way[1] * step as f32]);
            assert!(
                (h - last).abs() < 0.7,
                "{id}: a step of {} m, {step} m out of the cave",
                h - last
            );
            assert!(
                h > 0.2 - tide.drops_m,
                "{id}: the way out goes under water after {step} m"
            );
            last = h;
        }
        assert!(
            last > 0.3,
            "{id}: the way out does not reach the beach ({last})"
        );
        let town = (land.map.places.iter().filter(|p| p.kind == "settlement"))
            .map(|p| solvane_base::flat::dist(p.at, [x, z]) - p.footprint_m.unwrap_or(0.))
            .fold(f32::INFINITY, f32::min);
        assert!(
            town > tide.reach_m[1],
            "{id}: a harbour {town} m away would lose its water"
        );
    }
}
