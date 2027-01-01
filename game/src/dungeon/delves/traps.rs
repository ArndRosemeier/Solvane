//! Pits, snares and webs in the open land (`areas/src/life/traps.rs`, docs/overland/traps.md): what of
//! them is seen. A pit is a mat of branches under what lies about where it was dug ([`Cover`]), more
//! even than the ground round it, sagging a little, with some of the earth out of the hole beside. A snare is a pale loop held open by two forked twigs, its line on a bent sapling. A web
//! hangs between two saplings, and its moths are in `moths.rs`.
//!
//! Where snow lies, a crust of snow covers the pit instead: it has sunk a little and shows blue in its
//! cracks, and what came out of the hole is a bank of snow.
//!
//! Each is one of a few models, stood on the slope by its [`Place`]: many share a mesh. The rules
//! are those of anything hidden ([`Hides`]), with the host's own part in `host_traps.rs`.
use super::clues::Clues;
use super::finds::Find;
use super::moths::{self, Roost};
use super::{DelveSetPlan, FixtureRule, PreparedFixture, PreparedFixtureKind, SiteRules};
use crate::dungeon::landmarks::briar::parts::leaf;
use crate::dungeon::landmarks::forms::{dimmed, root};
use crate::dungeon::landmarks::hewn::{block, tumbled, Dress};
use crate::dungeon::weather;
use crate::host::traps::{moths_of, Trap};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::{Hides, Secret};
use solvane_areas::life::traps::{Hidden, HiddenIs, TrapKind};
use solvane_areas::noise::Rng;
use solvane_areas::pits::{DEEP_M, RADIUS_M};
use std::f32::consts::TAU;

/// So many models of each kind.
const LOOKS: u32 = 3;
/// How far the mat reaches over the rim of the hole (m), and how far it sags in the middle.
const LAPS_M: f32 = 0.75;
const SAGS_M: f32 = 0.08;
/// Its edge dips under the ground so far (m): the land's voxels fall away a little beside a hole.
const DIPS_M: f32 = 0.26;
/// So far past the mat's edge a few stalks lie about (m).
const STREWN_M: f32 = 0.6;
/// From how much green on (`Continent::look_at`) a pit is hidden under grass.
const MEADOW: f32 = 0.35;

/// What a pit is hidden under: what lies about there anyway.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cover {
    /// Cut grass on sods, in a meadow. It lies, and has wilted a little: that gives it away.
    Grass,
    /// Dead leaves and straw, on bare or dry ground and in a cave.
    Litter,
    /// Snow blown over it. It has sunk, and is blue in its cracks.
    Snow,
}

impl Cover {
    fn at(c: &Continent, [x, z]: [f32; 2]) -> Self {
        if c.snow_lies(x, z) > 0.5 { Self::Snow } else if c.look_at(x, z).0 >= MEADOW { Self::Grass } else { Self::Litter }
    }

    /// How many leaves, and how many stalks.
    fn strewn(self) -> [usize; 2] {
        match self {
            Self::Grass => [40, 3800],
            Self::Litter => [950, 260],
            Self::Snow => [0, 0],
        }
    }

    fn stalk(self, rng: &mut Rng) -> Color {
        let of = match self {
            Self::Grass => [rgb(128, 158, 62), rgb(110, 146, 54), rgb(150, 162, 76), rgb(172, 166, 96)],
            Self::Litter | Self::Snow => [rgb(176, 156, 96); 4],
        };
        dimmed(of[rng.range([0., 3.99]) as usize], rng.range([0.6, 1.]))
    }

    fn ground(self, rng: &mut Rng) -> Color {
        match self {
            Self::Grass => dimmed(rgb(94, 114, 46), rng.range([0.7, 1.])),
            Self::Litter => dimmed(rgb(92, 68, 46), rng.range([0.6, 1.])),
            Self::Snow => snow(rng),
        }
    }

    /// What came out of the hole.
    fn dug(self, rng: &mut Rng) -> Color {
        if self == Self::Snow { snow(rng) } else { earth(rng) }
    }
}
/// The loop: half as wide as it is (m).
const LOOP_M: f32 = 0.34;
/// Where the tip of the bent sapling hangs over the peg, before the loop.
const TIP: Vec3 = Vec3::new(0.1, 1.15, -1.15);

fn polar(a: f32, r: f32, y: f32) -> Vec3 {
    Vec3::new(a.sin() * r, y, a.cos() * r)
}

/// How high the mat lies `r` metres from its middle.
fn mat_up(r: f32) -> f32 {
    let t = (r / RADIUS_M).min(1.);
    0.1 - SAGS_M * (1. - t * t) - (0.1 + DIPS_M) * ((r - RADIUS_M) / LAPS_M).clamp(0., 1.).powi(2)
}

fn dead_leaf(rng: &mut Rng) -> Color {
    let of = [rgb(128, 92, 58), rgb(110, 80, 54), rgb(142, 112, 74), rgb(92, 70, 50), rgb(124, 104, 74)];
    dimmed(of[rng.range([0., 4.99]) as usize], rng.range([0.6, 1.]))
}

pub(super) fn earth(rng: &mut Rng) -> Color {
    dimmed(rgb(158, 152, 142), rng.range([0.7, 1.]))
}

/// What is strewn over the branches.
fn mat(cover: Cover, rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    const SIDES: usize = 28;
    let far = RADIUS_M + LAPS_M;
    let ragged: Vec<f32> = (0..SIDES).map(|_| rng.range([0.8, 1.1])).collect();
    let mut under: Vec<engine::mesh::PointId> = vec![];
    let mid = m.add_point(Vec3::Y * (mat_up(0.) - 0.02))?;
    m.set_point_color(mid, cover.ground(rng))?;
    for ring in 1..=5 {
        let points = (0..SIDES)
            .map(|i| {
                let r = far * ring as f32 / 5. * if ring == 5 { ragged[i] } else { 1. };
                let p = m.add_point(polar(TAU * i as f32 / SIDES as f32, r, mat_up(r) - 0.02 + rng.range([-0.02, 0.02])))?;
                m.set_point_color(p, cover.ground(rng))?;
                Ok::<_, EngineError>(p)
            })
            .collect::<EngineResult<Vec<_>>>()?;
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            if ring == 1 {
                m.add_triangle(mid, points[i], points[j])?;
            } else {
                m.add_quad(under[i], points[i], points[j], under[j])?;
            }
        }
        under = points;
    }
    let mut strew = |n: usize, size: [[f32; 2]; 2], straw: bool, rng: &mut Rng| -> EngineResult<()> {
        for _ in 0..n {
            // Some lie past its edge, thinner and thinner, so that no line shows where it ends.
            let r = if straw && rng.range([0., 1.]) < 0.2 {
                far + STREWN_M * rng.range([0., 1.]).powi(2)
            } else {
                far * 1.04 * rng.range([0., 1.]).sqrt()
            };
            let (round, turn) = (rng.range([0., TAU]), rng.range([0., TAU]));
            let up = if r > far { rng.range([0.02, 0.07]) } else { mat_up(r) + rng.range([0., 0.035]) };
            let p = polar(round, r, up);
            // It lies along the mat, or the falling rim would swallow it.
            let falls = if r > far { 0. } else { (mat_up(r + 0.05) - mat_up(r - 0.05)) / 0.1 * (turn - round).cos() };
            let way = polar(turn, 1., falls + rng.range([-0.08, if straw { 0.22 } else { 0.4 }])).normalize();
            let c = if straw { cover.stalk(rng) } else { dead_leaf(rng) };
            leaf(&mut m, p, way, [rng.range(size[0]), rng.range(size[1])], c)?;
        }
        Ok(())
    };
    let [leaves, stalks] = cover.strewn();
    strew(leaves, [[0.12, 0.22], [0.08, 0.15]], false, rng)?;
    strew(stalks, [[0.2, 0.42], [0.008, 0.022]], true, rng)?;
    Ok(m)
}

/// The colour of blown snow, and of what one sees in a crack of it.
fn snow(rng: &mut Rng) -> Color {
    dimmed(rgb(236, 242, 250), rng.range([0.88, 1.]))
}
fn blue(rng: &mut Rng) -> Color {
    dimmed(rgb(122, 160, 196), rng.range([0.8, 1.1]))
}

/// How high the crust lies `r` metres from its middle: it sinks more than a mat does.
fn crust_up(r: f32) -> f32 {
    mat_up(r) - 0.07 * (1. - (r / RADIUS_M).min(1.).powi(2)) - 0.05
}

/// Snow blown over a hole: a sheet that has cracked into plates, with the blue of the depth between them.
fn crust(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let far = RADIUS_M + LAPS_M;
    // The middles of the plates, no two close together.
    let mut middles: Vec<Vec2> = vec![];
    for _ in 0..600 {
        let p = polar(rng.range([0., TAU]), far * rng.range([0., 1.]).sqrt(), 0.);
        let p = Vec2::new(p.x, p.z);
        if middles.iter().all(|q| q.distance(p) > 0.46) {
            middles.push(p);
        }
    }
    const SIDES: usize = 26;
    let edge: Vec<Vec2> = (0..SIDES)
        .map(|i| {
            let p = polar(TAU * i as f32 / SIDES as f32, far * rng.range([0.93, 1.07]), 0.);
            Vec2::new(p.x, p.z)
        })
        .collect();
    let mut plate = |around: &[Vec2], low: f32, tilt: Vec2, colour: Color| -> EngineResult<()> {
        let mid = around.iter().sum::<Vec2>() / around.len() as f32;
        let mut point = |p: Vec2| {
            let id = m.add_point(Vec3::new(p.x, crust_up(p.length()) - low + tilt.dot(p - mid), p.y))?;
            m.set_point_color(id, colour)?;
            Ok::<_, EngineError>(id)
        };
        let hub = point(mid)?;
        let ids = around.iter().map(|p| point(*p)).collect::<EngineResult<Vec<_>>>()?;
        for (i, id) in ids.iter().enumerate() {
            m.add_triangle(hub, *id, ids[(i + 1) % ids.len()])?;
        }
        Ok(())
    };
    for own in &middles {
        // Its share of the round: what lies nearer to it than to any other.
        let mut around = edge.clone();
        for other in middles.iter().filter(|q| *q != own) {
            around = nearer(&around, *own, *other, 0.);
        }
        if around.len() < 3 {
            continue;
        }
        plate(&around, 0.045, Vec2::ZERO, blue(rng))?;
        for other in middles.iter().filter(|q| *q != own) {
            // Some cracks have blown shut again.
            let gap = if rng.range([0., 1.]) < 0.4 { 0.001 } else { rng.range([0.006, 0.03]) };
            around = nearer(&around, *own, *other, gap);
        }
        if around.len() >= 3 {
            plate(&around, 0., Vec2::new(rng.range([-0.05, 0.05]), rng.range([-0.05, 0.05])), snow(rng))?;
        }
    }
    texture_layer(NaturalLayer::Snow).apply_triplanar(&mut m)?;
    Ok(m)
}

/// The part of `around` that lies nearer to `own` than to `other`, by `gap` metres off the line between.
fn nearer(around: &[Vec2], own: Vec2, other: Vec2, gap: f32) -> Vec<Vec2> {
    let way = (other - own).normalize_or_zero();
    let line = (own + other) * 0.5;
    let past = |p: Vec2| (p - line).dot(way) + gap;
    let mut kept = vec![];
    for (i, p) in around.iter().enumerate() {
        let q = around[(i + 1) % around.len()];
        let (a, b) = (past(*p), past(q));
        if a <= 0. {
            kept.push(*p);
        }
        if (a < 0.) != (b < 0.) && a != b {
            kept.push(p.lerp(q, a / (a - b)));
        }
    }
    kept
}

/// Broken plates of the crust that stand up along its rim.
fn plates(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let rough = Dress { chip_m: 0.03, worn: 1. };
    for i in 0..17 {
        let a = TAU * (i as f32 + rng.range([-0.35, 0.35])) / 17.;
        let p = polar(a, RADIUS_M + LAPS_M * rng.range([0.2, 1.]), 0.03);
        let half = Vec3::new(rng.range([0.09, 0.24]), 0.022, rng.range([0.07, 0.16]));
        block(&mut m, p, tumbled(24., rng), half, snow(rng), rough, rng)?;
    }
    texture_layer(NaturalLayer::Snow).apply_triplanar(&mut m)?;
    Ok(m)
}

/// The ends of the branches it lies on: some look out at the rim, fewer from under grass.
fn branch_ends(cover: Cover, rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let (ends, from) = if cover == Cover::Grass { (5, 1.25) } else { (9, 1.) };
    for i in 0..ends {
        let a = TAU * (i as f32 + rng.range([-0.4, 0.4])) / ends as f32;
        let (from, to) = (RADIUS_M * from, RADIUS_M + LAPS_M * 0.6 + rng.range([0.05, 0.4]));
        let mid = (from + to) * 0.5;
        let thick = rng.range([0.016, 0.034]);
        let bend = rng.range([-0.07, 0.07]);
        let path = [
            (polar(a, from, mat_up(from) - 0.01), thick * 1.1),
            (polar(a + bend, mid, mat_up(mid).max(0.05) + 0.045), thick),
            (polar(a, to, rng.range([0.05, 0.12])), thick * 0.75),
        ];
        root(&mut m, path, 0.35, dimmed(rgb(214, 186, 150), rng.range([0.75, 1.])))?;
    }
    weather::wood().apply_scaled(&mut m, 0.5)?;
    Ok(m)
}

/// The earth that came out of the hole, thrown to one side: what was not carried off. A low bank
/// of crumbs, with clods and a few stones on it and round it, and grass thrown over it in a meadow.
fn spoil(cover: Cover, rng: &mut Rng) -> EngineResult<Vec<Mesh>> {
    const LONG: usize = 26;
    const WIDE: usize = 9;
    let mut m = Mesh::new();
    // `side` along the rim from -1 to 1, `out` from the hole outwards from 0 to 1.
    let spot = |side: f32, out: f32, up: f32| polar(side * 0.5, RADIUS_M + LAPS_M * 0.75 + out * 0.8, up);
    let bank = |side: f32, out: f32| 0.16 * (1. - side.abs().powf(1.6)).max(0.) * (out * std::f32::consts::PI).sin().max(0.).powf(0.8);
    let mut rows: Vec<Vec<engine::mesh::PointId>> = vec![];
    for i in 0..=LONG {
        let row = (0..=WIDE).map(|k| {
            let edge = i == 0 || i == LONG || k == 0 || k == WIDE;
            let (side, out) = (i as f32 / LONG as f32 * 2. - 1., k as f32 / WIDE as f32);
            let shift = |rng: &mut Rng, by: f32| rng.range([-by, by]);
            let up = if edge { -0.03 } else { bank(side, out) * rng.range([0.72, 1.2]) + shift(rng, 0.012) };
            let p = m.add_point(spot(side + shift(rng, 0.02), out + shift(rng, 0.03), up))?;
            m.set_point_color(p, cover.dug(rng))?;
            Ok::<_, EngineError>(p)
        });
        rows.push(row.collect::<EngineResult<_>>()?);
    }
    for (a, b) in rows.iter().zip(&rows[1..]) {
        for k in 0..WIDE {
            m.add_quad(a[k], a[k + 1], b[k + 1], b[k])?;
        }
    }
    let rough = Dress { chip_m: 0.03, worn: 1. };
    for _ in 0..55 {
        let (side, out) = (rng.range([-1.1, 1.1]), rng.range([-0.1, 1.25]));
        let half = rng.range([0.12, 0.3]).powi(2) * 0.9;
        let p = spot(side, out, bank(side, out.clamp(0., 1.)) + half * 0.3);
        let c = if cover != Cover::Snow && rng.range([0., 1.]) < 0.15 { dimmed(rgb(150, 144, 134), rng.range([0.7, 1.])) } else { cover.dug(rng) };
        block(&mut m, p, tumbled(35., rng), Vec3::new(half * 1.25, half * 0.8, half), c, rough, rng)?;
    }
    if cover == Cover::Snow {
        texture_layer(NaturalLayer::Snow).apply_triplanar(&mut m)?;
        return Ok(vec![m]);
    }
    texture_layer(GroundLayer::Dirt).apply_triplanar(&mut m)?;
    // Its own mesh: on the earth's it would wear the earth's picture.
    let mut thrown = Mesh::new();
    for _ in 0..if cover == Cover::Grass { 420 } else { 40 } {
        let (side, out) = (rng.range([-1.1, 1.1]), rng.range([0., 1.1]));
        let way = polar(rng.range([0., TAU]), 1., rng.range([-0.1, 0.25])).normalize();
        let size = [rng.range([0.18, 0.36]), rng.range([0.008, 0.02])];
        leaf(&mut thrown, spot(side, out, bank(side, out.min(1.)) + rng.range([0.01, 0.04])), way, size, cover.stalk(rng))?;
    }
    Ok(vec![m, thrown])
}

/// The loop on the ground with the end of its line, about its own middle.
fn noose(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let rope = rgb(196, 176, 132);
    let ring: [(Vec3, f32); 17] = std::array::from_fn(|i| {
        let a = TAU * i as f32 / 16.;
        (polar(a, LOOP_M * (1. + 0.05 * (3. * a).sin()), 0.05 + 0.02 * (2. * a).cos()), 0.008)
    });
    root(&mut m, ring, 0., rope)?;
    // The knot, and the line to the peg.
    let knot = ring[8].0;
    root(&mut m, [(knot - Vec3::X * 0.02, 0.014), (knot, 0.018), (knot + Vec3::X * 0.02, 0.014)], 0., dimmed(rope, 0.85))?;
    let peg = Vec3::new(TIP.x, 0.2, TIP.z + 0.03);
    root(&mut m, [(knot, 0.008), (knot.lerp(peg, 0.5) + Vec3::new(rng.range([-0.06, 0.06]), -0.06, 0.), 0.008), (peg, 0.008)], 0., rope)?;
    Ok(m)
}

/// The sapling somebody bent down, and the peg that holds it.
fn sapling(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let bark = rgb(206, 178, 142);
    let foot = Vec3::new(TIP.x + rng.range([-0.2, 0.2]), -0.25, TIP.z - 1.25);
    let up = |t: f32, y: f32| Vec3::new(foot.x + (TIP.x - foot.x) * t, y, foot.z + (TIP.z - foot.z) * t);
    let stem = [(foot, 0.042), (up(0.02, 0.7), 0.036), (up(0.25, 1.55), 0.028), (up(0.65, 1.7), 0.02), (TIP, 0.011)];
    root(&mut m, stem, 0.3, bark)?;
    for t in [0.2, 0.4, 0.55, 0.75, 0.9] {
        let p = up(t, 1.5 + 0.2 * (1. - (t * 2. - 1.1f32).powi(2)));
        let way = Vec3::new(rng.range([-1., 1.]), rng.range([0.1, 0.7]), rng.range([-0.3, 0.6])).normalize();
        let end = p + way * rng.range([0.2, 0.42]);
        root(&mut m, [(p, 0.01), (p.lerp(end, 0.5) + Vec3::Y * 0.03, 0.007), (end, 0.004)], 0., bark)?;
    }
    // Two pegs, one hooked into the other, with the line of the sapling on the upper one.
    let hook = Vec3::new(TIP.x, 0.2, TIP.z);
    root(&mut m, [(hook - Vec3::Y * 0.4, 0.024), (hook, 0.022), (hook + Vec3::Y * 0.07, 0.018)], 0., rgb(188, 154, 108))?;
    root(&mut m, [(hook + Vec3::new(-0.09, 0.03, 0.02), 0.014), (hook + Vec3::new(0.09, 0.045, 0.02), 0.014)], 0., rgb(196, 164, 118))?;
    weather::wood().apply_scaled(&mut m, 0.4)?;
    root(&mut m, [(TIP, 0.007), (TIP.lerp(hook, 0.5), 0.007), (hook + Vec3::Y * 0.05, 0.007)], 0., rgb(196, 176, 132))?;
    Ok(m)
}

/// The forked twigs that hold the loop open, and leaves strewn to hide it.
fn twigs(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for side in [-1., 1.] {
        let foot = Vec3::new(side * (LOOP_M + 0.015), -0.08, 0.04);
        let fork = foot + Vec3::new(side * 0.02, 0.14, 0.);
        let bark = dimmed(rgb(140, 112, 82), rng.range([0.8, 1.]));
        root(&mut m, [(foot, 0.011), (fork, 0.01)], 0., bark)?;
        for z in [-1., 1.] {
            root(&mut m, [(fork, 0.009), (fork + Vec3::new(side * 0.02, 0.1, z * 0.05), 0.006)], 0., bark)?;
        }
    }
    for _ in 0..26 {
        let p = polar(rng.range([0., TAU]), LOOP_M * rng.range([0.2, 1.7]), 0.02);
        leaf(&mut m, p, polar(rng.range([0., TAU]), 1., rng.range([0., 0.3])).normalize(), [rng.range([0.09, 0.15]), rng.range([0.05, 0.09])], dead_leaf(rng))?;
    }
    Ok(m)
}

/// One look of a pit, a snare or a web.
pub(super) fn make(is: Hides, look: u32) -> EngineResult<Find> {
    make_of(is, Cover::Litter, look)
}

/// The same, with what a pit is hidden under.
fn make_of(is: Hides, cover: Cover, look: u32) -> EngineResult<Find> {
    let mut rng = Rng::new(0x9175 + u64::from(look));
    let still = Place::new(0., 0., 0.);
    if is == Hides::Web {
        return Ok(Find { stands: vec![moths::posts(&mut rng)?], moves: None, half: None, sign: moths::fine(look)? });
    }
    if is == Hides::Pit {
        // On the floor of the hole it is a heap, narrower than it was.
        let down = Place::new(0., 0.16 - DEEP_M, 0.).with_yaw_deg(24.).with_scale(0.54);
        if cover == Cover::Snow {
            return Ok(Find { stands: spoil(cover, &mut rng)?, moves: Some((crust(&mut rng)?, [still, down])), half: None, sign: plates(&mut rng)? });
        }
        return Ok(Find { stands: spoil(cover, &mut rng)?, moves: Some((mat(cover, &mut rng)?, [still, down])), half: None, sign: branch_ends(cover, &mut rng)? });
    }
    // Up at the tip of the sapling, that sprang back.
    let up = Place::new(TIP.x, TIP.y - 0.45, TIP.z + 0.15).with_pitch_deg(-80.);
    Ok(Find { stands: vec![sapling(&mut rng)?], moves: Some((noose(&mut rng)?, [still, up])), half: None, sign: twigs(&mut rng)? })
}

/// How the ground rises: metres a metre, to the east and to the south.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Slope(pub Vec2);

impl Slope {
    /// Round `p`, over `far` metres to every side.
    pub fn at(c: &Continent, [x, z]: [f32; 2], far: f32) -> Self {
        let rises = |dx: f32, dz: f32| (c.drawn_height(x + dx, z + dz) - c.drawn_height(x - dx, z - dz)) / (2. * far);
        Self(Vec2::new(rises(far, 0.), rises(0., far)))
    }

    /// How a thing turned by `yaw_deg` is tipped to lie on it, in its own frame.
    fn tips(self, yaw_deg: f32) -> Quat {
        let own = Quat::from_rotation_y(-yaw_deg.to_radians());
        Quat::from_rotation_arc(Vec3::Y, own * Vec3::new(-self.0.x, 1., -self.0.y).normalize())
    }
}

fn turn_of(p: Place) -> Quat {
    Quat::from_euler(engine::glam::EulerRot::YXZ, p.yaw_degrees.to_radians(), p.pitch_degrees.to_radians(), p.roll_degrees.to_radians())
}

/// `p`, in the frame of a thing that stands at `base`, as it lies in the world.
pub(super) fn on_ground(base: Place, p: Place, slope: Slope) -> Place {
    let all = Quat::from_rotation_y(base.yaw_degrees.to_radians()) * slope.tips(base.yaw_degrees);
    let mut out = p.with_rotation(all * turn_of(p));
    out.position = base.position + all * p.position;
    out
}

/// `p` tipped with the ground, still in the frame of a thing turned by `yaw_deg`.
fn on_slope(p: Place, slope: Slope, yaw_deg: f32) -> Place {
    let tips = slope.tips(yaw_deg);
    let mut out = p.with_rotation(tips * turn_of(p));
    out.position = tips * p.position;
    out
}

/// What the prompt says, and what opens.
fn words(is: Hides, cover: Cover) -> [&'static str; 2] {
    match is {
        Hides::Pit if cover == Cover::Snow => ["Break the snow in", "Pit"],
        Hides::Pit => ["Pull the branches away", "Pit"],
        Hides::Web => ["Cut the web", "Web"],
        _ => ["Spring the snare", "Snare"],
    }
}

impl DelveSetPlan {
    /// The pits, snares and webs of the land, for the host and for the eye. Each is a site of its own.
    pub fn add_traps(&mut self, c: &Continent, hidden: &[Hidden]) -> EngineResult<()> {
        let looks = |is, cover| -> EngineResult<Vec<_>> {
            (0..LOOKS)
                .map(|i| {
                    let f = make_of(is, cover, i)?;
                    let stands: Vec<_> = f.stands.into_iter().map(Mesh::prepare).collect();
                    Ok((stands, f.moves.map(|(m, lies)| (m.prepare(), lies)), f.sign.prepare()))
                })
                .collect()
        };
        let (meadow, bare) = (looks(Hides::Pit, Cover::Grass)?, looks(Hides::Pit, Cover::Litter)?);
        // Snow lies in few lands.
        let in_snow = |h: &Hidden| h.is == HiddenIs::Trap(TrapKind::Pit) && Cover::at(c, h.at) == Cover::Snow;
        let snowed = if hidden.iter().any(in_snow) { looks(Hides::Pit, Cover::Snow)? } else { vec![] };
        let snares = looks(Hides::Snare, Cover::Litter)?;
        // Few lands have webs.
        let webs = match hidden.iter().any(|h| h.moths.is_some()) {
            true => Some((looks(Hides::Web, Cover::Litter)?, Moths::make()?)),
            false => None,
        };
        for h in hidden {
            let HiddenIs::Trap(kind) = h.is else { continue };
            let cover = Cover::at(c, h.at);
            let (is, made) = match (kind, &webs) {
                (TrapKind::Pit, _) if cover == Cover::Snow => (Hides::Pit, &snowed),
                (TrapKind::Pit, _) if cover == Cover::Grass => (Hides::Pit, &meadow),
                (TrapKind::Pit, _) => (Hides::Pit, &bare),
                (TrapKind::Snare, _) => (Hides::Snare, &snares),
                (TrapKind::Web, Some((w, _))) => (Hides::Web, w),
                (TrapKind::Web, None) => return Err(EngineError::InvalidValue(format!("{}: a web without moths", h.id))),
            };
            let [x, z] = h.at;
            let at = [x, c.drawn_height(x, z), z];
            let look = (h.seed % LOOKS) as usize;
            let made = &made[look];
            let secret = Secret { id: h.id.clone(), is, within: None, at, yaw_deg: h.yaw_deg, wide_m: 0., distance_m: is.notices_m(), clues: vec![], rock_m: [0.; 3], opened_by: None };
            let slope = Slope::at(c, h.at, RADIUS_M);
            let base = Place::new(at[0], at[1], at[2]).with_yaw_deg(h.yaw_deg);
            let lies = |p: Place| on_slope(p, slope, h.yaw_deg);
            for mesh in &made.0 {
                self.scenery.push((mesh.clone(), on_ground(base, Place::new(0., 0., 0.), slope)));
            }
            self.fixtures.push(PreparedFixture {
                id: h.id.clone(),
                at: Vec3::from_array(at),
                yaw_deg: h.yaw_deg,
                kind: PreparedFixtureKind::Hidden { is, moves: made.1.as_ref().map(|(m, own)| (m.clone(), own.map(lies))) },
            });
            self.clues.push(Clues::lying(&secret, made.2.clone(), lies(Place::new(0., 0., 0.))));
            let [label, name] = words(is, cover).map(str::to_owned);
            let mut site = SiteRules::new(&h.id, 1, vec![], &[], &[]);
            site.fixtures.push(FixtureRule::Hidden { id: h.id.clone(), at, is, label, name });
            site.secrets.push(secret);
            let mut moths = None;
            if let (Hides::Web, Some((_, m))) = (is, &webs) {
                let web = on_ground(base, Place::new(0., 0., 0.), slope);
                let foot = self.stand_moths(h, c, web, m, look)?;
                site.fixtures.push(FixtureRule::Moths { id: moths_of(&h.id), at: foot });
                moths = Some(foot);
            }
            site.traps.push(Trap { id: h.id.clone(), is, at, yaw_deg: h.yaw_deg, moths, camp: h.camp.clone() });
            self.rules.sites.push(site);
        }
        Ok(())
    }

    /// The stump before the web `h`, with its moths. Where it stands.
    fn stand_moths(&mut self, h: &Hidden, c: &Continent, web: Place, m: &Moths, look: usize) -> EngineResult<[f32; 3]> {
        let (roost, foot) = Roost::make(h, c, web, &m.stump, m.dusty[look].clone())?;
        for mesh in &m.stump {
            for b in engine::solids::fit::fit(&mesh.build(), 0.4) {
                let mut place = foot;
                place.position = foot.to_matrix().transform_point3(b.center);
                self.solids.push((place, b.half));
            }
        }
        self.scenery.extend(m.drawn.iter().map(|d| (d.clone(), foot)));
        self.roosts.push(roost);
        self.fixtures.push(PreparedFixture { id: moths_of(&h.id), at: foot.position, yaw_deg: foot.yaw_degrees, kind: PreparedFixtureKind::Moths });
        Ok(foot.position.to_array())
    }
}

/// What all webs share: the stump of the moths, and a web's dust in each look.
struct Moths {
    stump: Vec<Mesh>,
    drawn: Vec<PreparedMesh>,
    dusty: Vec<PreparedMesh>,
}

impl Moths {
    fn make() -> EngineResult<Self> {
        let stump = moths::stump()?;
        let drawn = stump.iter().cloned().map(Mesh::prepare).collect();
        let dusty = (0..LOOKS).map(|i| Ok(moths::dusty(i)?.prepare())).collect::<EngineResult<_>>()?;
        Ok(Self { stump, drawn, dusty })
    }
}

/// A pit on bare ground, a snare, a pit in a meadow and one under snow as they lie, and behind them both sprung: `SIGHT=traps`.
pub(crate) fn show(art: &mut crate::towns::landmarks::Art, at: Place) -> EngineResult<()> {
    // The crust sinks, and there is no hole in the paved square: it lies higher there.
    for (i, (is, cover)) in [(Hides::Pit, Cover::Litter), (Hides::Snare, Cover::Litter), (Hides::Pit, Cover::Grass), (Hides::Pit, Cover::Snow)].into_iter().enumerate() {
        for open in [false, true] {
            let place = Place { position: at.position + Vec3::new(5. * i as f32, if cover == Cover::Snow { 0.16 } else { 0.01 }, if open { -6. } else { 0. }), ..at };
            let find = make_of(is, cover, i as u32)?;
            for m in find.stands {
                art.add(m, place);
            }
            let (mesh, lies) = find.moves.expect("both kinds move");
            // There is no hole in the paved square: the heap lies on it.
            let lies = lies.map(|p| Place { position: p.position.max(Vec3::new(-9., 0., -9.)), ..p });
            art.add(mesh, super::leaves::hung(place, super::Motion::Slide(lies)).at(if open { 1. } else { 0. }));
            if !open {
                art.add(find.sign, place);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mat_lies_along_the_slope_whichever_way_it_is_turned() {
        for (slope, yaw) in [(Vec2::new(0.3, 0.), 0.), (Vec2::new(-0.2, 0.25), 70.), (Vec2::new(0.1, -0.3), 200.)] {
            let lies = on_slope(Place::new(0., 0., 0.), Slope(slope), yaw);
            let up = super::super::leaves::on(Place::new(0., 0., 0.).with_yaw_deg(yaw), lies).to_matrix().transform_vector3(Vec3::Y);
            let ground = Vec3::new(-slope.x, 1., -slope.y).normalize();
            assert!(up.distance(ground) < 0.02, "{slope} {yaw}: {up} on {ground}");
            let whole = on_ground(Place::new(0., 0., 0.).with_yaw_deg(yaw), Place::new(0., 0., 0.), Slope(slope));
            assert!(whole.to_matrix().transform_vector3(Vec3::Y).distance(ground) < 0.001);
        }
    }
}
