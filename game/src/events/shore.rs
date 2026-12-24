//! What lies on the bed of a shore the lowest tide bares ([`Shore`]): a cave
//! of tilted slabs with a floor of shells, an old ship on its side, and the
//! weed-hung ledges round them. It is always there and under water at any
//! other time, but for the tops of the rocks and a few ribs of the wreck.
use crate::dungeon::landmarks::hewn::{self, block, stone_of, Dress, SPLIT};
use crate::land::strand;
use engine::mesh::PreparedMesh;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::noise::Rng;
use solvane_rules::happenings::Shore;
use std::f32::consts::TAU;

/// The chamber: half its width, how deep it goes in behind the chest and how
/// far its walls reach out before it, and its height, metres.
const HALF_W: f32 = 2.7;
const BACK: f32 = 2.4;
const FRONT: f32 = 5.4;
const HIGH: f32 = 3.1;
/// Ledges in a ring round the cave.
const LEDGES: usize = 13;
/// The wreck is this many times the old hulls of Salvage Beach.
const SHIP: f32 = 2.5;
/// Rock the sea works on: big breaks, hardly an edge left whole.
const TORN: Dress = Dress { chip_m: 0.45, worn: 0.9 };

/// One mesh in the world, and whether it stops walkers.
pub type Part = (PreparedMesh, Place, bool);

/// The things of a shore by what they are made of.
#[derive(Default)]
struct Bed {
    rock: Mesh,
    weed: Mesh,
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

pub fn build(land: &Continent, shore: &Shore) -> EngineResult<Vec<Part>> {
    let [x, z, yaw] = shore.cave;
    let mut rng = Rng::new(solvane_base::rng::name_hash(0x5EA, &shore.id));
    let [ox, oz] = solvane_base::flat::toward(yaw);
    let out = Vec3::new(ox, 0., oz);
    let frame = Frame { foot: Vec3::new(x, land.drawn_height(x, z), z), across: Vec3::Y.cross(out), out };
    let ground = |p: Vec3| land.drawn_height(x + p.x, z + p.z) - frame.foot.y;

    let mut bed = Bed::default();
    cave(&mut bed, &frame, &ground, &mut rng)?;
    let wreck = Vec3::new(shore.wreck[0] - x, 0., shore.wreck[1] - z);
    for i in 0..LEDGES {
        let turn = (i as f32 + rng.range([-0.3, 0.3])) * TAU / LEDGES as f32;
        let p = Vec3::new(turn.sin(), 0., turn.cos()) * rng.range([10., 34.]);
        // The way in and the ship keep clear.
        let [side, ahead] = [p.dot(frame.across), p.dot(out)];
        if (side.abs() < 4.5 && ahead > 0.) || p.distance(wreck) < 13. {
            continue;
        }
        ledge(&mut bed, &frame, p, &ground, &mut rng)?;
    }
    stone_of("basalt_face", 2.6, &mut bed.rock)?;
    bed.rock.set_growth(Growth { moss: 0.3, lichen: 0.12, stains: 0.6 })?;
    strand::weed_cloth(&mut bed.weed)?;

    let here = Place::new(frame.foot.x, frame.foot.y, frame.foot.z);
    let mut parts = vec![(bed.rock.prepare(), here, true), (bed.weed.prepare(), here, false)];
    ship(&mut parts, land, shore, &mut rng)?;
    litter(&mut parts, land, &frame, &mut rng)?;
    Ok(parts)
}

/// A cleft between standing sheets of rock, roofed by slabs that fell across it.
fn cave(bed: &mut Bed, f: &Frame, ground: &dyn Fn(Vec3) -> f32, rng: &mut Rng) -> EngineResult<()> {
    let wet = |rng: &mut Rng| rgb(74, 76, 78).lerp(rgb(138, 134, 128), rng.f32());
    for side in [-1f32, 1.] {
        // Sheets on edge along the cleft: the inner one carries the roof, the
        // outer ones have broken lower and lower.
        let mut from = HALF_W;
        for k in 0..4 {
            let half = rng.range([0.32, 0.6]);
            let mut along = -BACK - rng.range([0.6, 1.8]);
            while along < FRONT - 0.7 * k as f32 {
                let long = rng.range([1.3, 2.5]);
                let high = if k == 0 { HIGH + rng.range([-0.1, 0.35]) } else { (HIGH - 0.75 * k as f32) * rng.range([0.55, 1.15]) };
                let c = Vec3::new(side * (from + half), 0., along + long * 0.5);
                let foot = ground(f.at(c)) - 0.6;
                let lean = Quat::from_rotation_z(-side * rng.range([0.02, 0.11]) * (1. + k as f32))
                    * Quat::from_rotation_y(rng.range([-0.05, 0.05]));
                let h = Vec3::new(half * 1.04, (high - foot) * 0.5, long * 0.5 * 0.985);
                let c = c.with_y((high + foot) * 0.5 + rng.range([-0.05, 0.05]));
                let (dye, axes) = (wet(rng), f.turned(lean));
                block(&mut bed.rock, f.at(c), axes, h, dye, TORN, rng)?;
                if rng.f32() < 0.75 {
                    let top = f.at(c) + axes[1] * h.y * 0.94;
                    fringe(&mut bed.weed, top, axes[0] * side, axes[2], [h.x, h.z], high * 0.55, rng)?;
                }
                along += long;
            }
            from += half * 2. + rng.range([-0.05, 0.12]);
        }
    }
    // The end wall: sheets across, one behind the other.
    for k in 0..3 {
        let w = rng.range([1.5, 2.2]);
        let c = Vec3::new((k as f32 - 1.) * 1.9 + rng.range([-0.2, 0.2]), HIGH * 0.42, -BACK - 0.5 - 0.35 * (k % 2) as f32);
        let q = Quat::from_rotation_x(rng.range([-0.12, 0.02])) * Quat::from_rotation_y(rng.range([-0.16, 0.16]));
        let dye = wet(rng);
        block(&mut bed.rock, f.at(c), f.turned(q), Vec3::new(w, HIGH * 0.62, 0.45), dye, TORN, rng)?;
    }
    // The roof: slabs lying over from wall to wall, each on the last one's
    // edge, with a crack of sky between two of them.
    let mut along = -BACK - 0.9;
    for k in 0..5 {
        let half = rng.range([0.85, 1.25]);
        let thick = rng.range([0.26, 0.42]);
        let step = if k == 3 { 0.35 } else { -0.2 };
        let c = Vec3::new(rng.range([-0.35, 0.35]), HIGH + 0.5 + thick + 0.28 * (k % 2) as f32, along + half);
        let q = Quat::from_rotation_z(rng.range([-0.09, 0.09]))
            * Quat::from_rotation_x(rng.range([-0.1, 0.1]))
            * Quat::from_rotation_y(rng.range([-0.16, 0.16]));
        let (dye, axes) = (wet(rng), f.turned(q));
        let h = Vec3::new(HALF_W + rng.range([0.8, 1.5]), thick, half);
        block(&mut bed.rock, f.at(c), axes, h, dye, TORN, rng)?;
        for end in [-1f32, 1.] {
            let edge = f.at(c) + axes[2] * end * h.z * 0.93 + axes[1] * h.y * 0.8;
            fringe(&mut bed.weed, edge, axes[2] * end, axes[0], [0.1, h.x * 0.85], 1.1, rng)?;
        }
        along += half * 2. + step;
    }
    // What has come down since lies before the walls.
    for _ in 0..26 {
        let side = if rng.f32() < 0.5 { -1. } else { 1. };
        let s = rng.range([0.12, 0.5]);
        let p = Vec3::new(side * (HALF_W + rng.range([-0.55, 3.8])), 0., rng.range([-BACK, FRONT + 3.]));
        let p = f.at(p);
        rubble(bed, p, s, ground, rng)?;
    }
    Ok(())
}

/// A stone lying where it fell.
fn rubble(bed: &mut Bed, p: Vec3, s: f32, ground: &dyn Fn(Vec3) -> f32, rng: &mut Rng) -> EngineResult<()> {
    let q = Quat::from_rotation_y(rng.range([0., TAU])) * Quat::from_rotation_x(rng.range([-0.4, 0.4]));
    let h = Vec3::new(s * rng.range([0.8, 1.5]), s * rng.range([0.35, 0.7]), s);
    let dye = rgb(80, 82, 82).lerp(rgb(132, 128, 122), rng.f32());
    let c = p.with_y(ground(p) + h.y * 0.5);
    block(&mut bed.rock, c, [Vec3::X, Vec3::Y, Vec3::Z].map(|a| q * a), h, dye, SPLIT, rng)
}

/// A low reef: a few sheets of the cave's own strike, snapped at all heights.
fn ledge(bed: &mut Bed, f: &Frame, p: Vec3, ground: &dyn Fn(Vec3) -> f32, rng: &mut Rng) -> EngineResult<()> {
    let count = 3 + (rng.f32() * 4.) as usize;
    let mut off = -0.5 * count as f32;
    let tilt = Quat::from_rotation_z(rng.range([0.25, 0.5]));
    for _ in 0..count {
        let half = rng.range([0.22, 0.55]);
        let long = rng.range([0.8, 2.6]);
        let high = rng.range([0.35, 1.5]);
        let c = p + f.across * (off + half) + f.out * rng.range([-1.1, 1.1]);
        let foot = ground(c);
        let q = tilt * Quat::from_rotation_y(rng.range([-0.07, 0.07]));
        let axes = f.turned(q);
        let h = Vec3::new(half, high * 0.5 + 0.5, long);
        let c = c.with_y(foot + high * 0.5 - 0.5);
        let dye = rgb(72, 76, 76).lerp(rgb(128, 126, 120), rng.f32());
        block(&mut bed.rock, c, axes, h, dye, TORN, rng)?;
        for side in [-1f32, 1.] {
            fringe(&mut bed.weed, c + axes[1] * h.y * 0.92, axes[0] * side, axes[2], [half, long * 0.9], high, rng)?;
        }
        off += half * 2. + 0.05;
    }
    for _ in 0..7 {
        let q = p + Vec3::new(rng.range([-3., 3.]), 0., rng.range([-3., 3.]));
        rubble(bed, q, rng.range([0.08, 0.3]), ground, rng)?;
    }
    Ok(())
}

/// Weed on the top edge of a rock, hanging down its face: `face` looks out
/// of the rock, the edge runs `reach[1]` each way along `along` and lies
/// `reach[0]` out from `top`. It hangs limp, as weed does out of the water.
fn fringe(m: &mut Mesh, top: Vec3, face: Vec3, along: Vec3, reach: [f32; 2], drop: f32, rng: &mut Rng) -> EngineResult<()> {
    let flat = face.with_y(0.).normalize_or(Vec3::X);
    let dyes = [rgb(128, 98, 58), rgb(96, 84, 46), rgb(150, 116, 66), rgb(84, 92, 52), rgb(118, 74, 56)];
    let count = (reach[1] * 2. * 13.) as usize;
    let thick = rng.range([0.35, 1.]);
    for _ in 0..count {
        if rng.f32() > thick {
            continue;
        }
        let dye = dyes[(rng.next_u64() % 5) as usize].lerp(rgb(40, 34, 22), rng.range([0., 0.5]));
        let root = top + along * rng.range([-reach[1], reach[1]]) + face * reach[0] * rng.range([0.2, 0.9]);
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
    let at = Place::new(x, on(x, z) + 0.1, z).with_yaw_deg(yaw - 90.).with_roll_deg(3.).with_pitch_deg(17.).with_scale(SHIP);
    parts.push((strand::hulk()?.prepare(), at, true));
    for k in 0..9 {
        let p = Vec3::new(x, 0., z) + Vec3::new(rng.range([-11., 11.]), 0., rng.range([-9., 9.]));
        let place = Place::new(p.x, on(p.x, p.z), p.z).with_yaw_deg(rng.range([0., 360.])).with_scale(rng.range([1.2, 2.]));
        parts.push((strand::timber(k)?.prepare(), place, false));
    }
    Ok(())
}

/// Shells, pebbles and heaps of weed on the floor of the cave and round it.
fn litter(parts: &mut Vec<Part>, land: &Continent, f: &Frame, rng: &mut Rng) -> EngineResult<()> {
    for k in 0..64 {
        let near = k < 22;
        let p = if near {
            f.at(Vec3::new(rng.range([-2.3, 2.3]), 0., rng.range([-BACK, FRONT + 4.])))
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
        parts.push((mesh.prepare(), Place::new(x, land.drawn_height(x, z), z).with_yaw_deg(rng.range([0., 360.])).with_scale(size), false));
    }
    Ok(())
}

/// The chest: its body and its lid, shut and open.
pub fn chest(foot: Vec3, yaw_deg: f32) -> EngineResult<[(PreparedMesh, [Place; 2]); 2]> {
    let props = crate::pockets::props_dir();
    let model = |part: &str| {
        crate::material_assets::mesh(props.join(format!("dungeon/prop_dungeon_chest_{part}.glb")), &props).map(|m| m.prepare())
    };
    let turn = hewn::axes(yaw_deg);
    let base = Place::new(foot.x, foot.y, foot.z).with_yaw_deg(yaw_deg);
    let hinge = foot + Vec3::Y * 0.44 - turn[2] * 0.275;
    let shut = Place::new(hinge.x, hinge.y, hinge.z).with_yaw_deg(yaw_deg);
    Ok([(model("base")?, [base; 2]), (model("lid")?, [shut, shut.with_pitch_deg(-100.)])])
}

/// Every shore of the data is one the sea can leave: its cave and its ship
/// lie under water and fall dry, one walks to them from the beach, and no
/// harbour is near enough to lose its water.
#[test]
#[ignore = "slow: shapes the whole continent"]
fn every_shore_falls_dry_at_the_lowest_tide_and_no_harbour_does() {
    let land = crate::land::game_continent(&solvane_base::repo::data(), crate::land::game_area().unwrap(), 8.).unwrap();
    let tide = &solvane_rules::test_rules().events.tide;
    let sea = land.map.frame.sea_level_m;
    let height = |p: [f32; 2]| land.drawn_height(p[0], p[1]) - sea;
    for s in &tide.shores {
        let id = &s.id;
        for (what, [x, z, _]) in [("cave", s.cave), ("wreck", s.wreck)] {
            let h = height([x, z]);
            assert!(h < -0.9, "{id}: the {what} is never under water ({h})");
            assert!(h > 0.35 - tide.drops_m, "{id}: the {what} stays under water ({h})");
            assert_eq!(land.water_level(x, z), Some(sea), "{id}: the {what} is not in the sea");
        }
        let [x, z, yaw] = s.cave;
        let way = solvane_base::flat::toward(yaw);
        let mut last = height([x, z]);
        for step in 1..=60 {
            let h = height([x + way[0] * step as f32, z + way[1] * step as f32]);
            assert!((h - last).abs() < 0.7, "{id}: a step of {} m, {step} m out of the cave", h - last);
            assert!(h > 0.2 - tide.drops_m, "{id}: the way out goes under water after {step} m");
            last = h;
        }
        assert!(last > 0.3, "{id}: the way out does not reach the beach ({last})");
        let town = (land.map.places.iter().filter(|p| p.kind == "settlement"))
            .map(|p| solvane_base::flat::dist(p.at, [x, z]) - p.footprint_m.unwrap_or(0.))
            .fold(f32::INFINITY, f32::min);
        assert!(town > tide.reach_m[1], "{id}: a harbour {town} m away would lose its water");
    }
}
