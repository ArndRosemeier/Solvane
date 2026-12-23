//! The colossi: two emperors of stone, each the height of a tower, who
//! watched the harbour mouth. One still stands off the quay's seaward end.
//! The other broke at the waist long ago: his legs stand on the shore across
//! the water, his head lies in the shallows beside them. Both are fitted to
//! the harbour as planned: off the quay, clear of the piers and the sea wall.
//! Models: AssetGenerator `prop_colossus_*` (game/assets/props/valenport).

use super::super::super::Art;
use super::fit::Ground;
use super::stone::{cut, fine, Stonework, FAR_M, NEAR_M};
use engine::prelude::*;
use engine::settlement::harbour::HarbourPlan;
use engine::settlement::town::{dist_to_line, TownPlan};
use solvane_base::flat;

const DIR: &str = "valenport";
/// The round foot a plinth needs, m.
const FOOT_R: f32 = 9.5;
/// The plinth's lower step and its die, m across.
const STEP: f32 = 17.;
const DIE: f32 = 13.5;
/// The lower step's top and the plinth's top over the quay, m.
const STEP_RISE: f32 = 1.8;
const RISE: f32 = 8.5;
/// The deepest water a plinth is founded in, m (a height, below the sea).
const DEEPEST: f32 = -4.5;
/// The far shore is looked for this far out from the quay, m.
const ACROSS: f32 = 90.;
/// What the statues measure: half across, high, half deep, m.
const EMPEROR: Vec3 = Vec3::new(3.7, 30., 3.1);
const LEGS: Vec3 = Vec3::new(3.5, 16., 2.6);
const HEAD: Vec3 = Vec3::new(2.5, 5., 2.4);
/// The fallen head is shown a little over life size: it lies nearest the eye.
const HEAD_SCALE: f32 = 1.35;
/// Half a ship's length at scale 1, m.
const SHIP: f32 = 14.;

/// Where the colossi stand.
pub(super) struct Sites {
    /// The whole emperor, off the quay's seaward end.
    pub(super) whole: Vec2,
    /// The broken one, on the shore across the harbour mouth.
    pub(super) broken: Vec2,
    /// Where both look: out between them to the sea.
    pub(super) facing: Vec2,
    /// The fallen head, in the shallows by the broken one.
    pub(super) head: Vec2,
}

fn point(line: &[f64], i: usize) -> Vec2 {
    Vec2::new(line[i * 2] as f32, line[i * 2 + 1] as f32)
}

/// The harbour as the colossi find it: the plan and the ships at anchor.
pub(super) struct Harbour<'a> {
    pub(super) plan: &'a HarbourPlan,
    pub(super) ships: &'a [Place],
}

/// Whether something `r` m round at `p` keeps off every ship's swing.
fn off_ships(ships: &[Place], p: Vec2, r: f32) -> bool {
    let room = |s: &Place| (Vec2::new(s.position.x, s.position.z) - p).length() - SHIP * s.scale;
    ships.iter().all(|s| room(s) >= r + 2.)
}

/// Whether a plinth at `p` keeps off the town, the quay, the piers, the
/// sea wall and the ships, in water shallow enough to found it.
pub(super) fn open(harbour: &Harbour, ground: &Ground, p: Vec2) -> bool {
    let h = harbour.plan;
    if !off_ships(harbour.ships, p, FOOT_R) {
        return false;
    }
    let (x, z) = (p.x as f64, p.y as f64);
    let off_piers = h.piers.iter().all(|q| {
        dist_to_line(&[q.x0, q.z0, q.x1, q.z1], x, z) as f32 >= FOOT_R + q.half as f32 + 3.
    });
    let off_mole = h.mole.len() < 4 || dist_to_line(&h.mole, x, z) as f32 >= FOOT_R + 4.;
    off_piers && off_mole && ground.clear(p) >= FOOT_R && ground.foot(p, FOOT_R) > DEEPEST
}

/// The quay's front points from its seaward end inward, with the way on past
/// that end: the end with the deeper water off it.
fn from_the_sea(h: &HarbourPlan, ground: &Ground) -> Option<(Vec<usize>, Vec2)> {
    let n = (h.edge.len() / 2).min(h.out.len() / 2);
    if n < 2 {
        return None;
    }
    let past =
        |end: usize, next: usize| (point(&h.edge, end) - point(&h.edge, next)).normalize_or_zero();
    let depth = |end: usize, next: usize| {
        ground.height(point(&h.edge, end) + past(end, next) * 45. + point(&h.out, end) * 35.)
    };
    Some(if depth(0, 1) <= depth(n - 1, n - 2) {
        ((0..n).collect(), past(0, 1))
    } else {
        ((0..n).rev().collect(), past(n - 1, n - 2))
    })
}

/// The first land straight out from a quay point, within [`ACROSS`].
fn far_shore(ground: &Ground, from: Vec2, out: Vec2) -> Option<Vec2> {
    let mut t = 10.;
    while t <= ACROSS {
        let p = from + out * t;
        if ground.height(p) > 0.25 {
            // A few steps on, so the plinth stands on the shore, not its edge.
            return Some(p + out * 4.);
        }
        t += 1.;
    }
    None
}

/// The head's bed: shallow water a little way off the broken one, by choice
/// on the side of the mouth, where the quay sees it.
fn head_bed(ground: &Ground, ships: &[Place], broken: Vec2, mouth: Vec2) -> Vec2 {
    let mut best = (f32::MAX, broken + mouth * 13.);
    for k in 0..16 {
        let a = k as f32 * std::f32::consts::TAU / 16.;
        let dir = Vec2::new(a.cos(), a.sin());
        for r in [12., 14.5, 17.] {
            let p = broken + dir * r;
            let score = (ground.height(p) + 1.4).abs() - 1.5 * dir.dot(mouth);
            if score < best.0 && off_ships(ships, p, HEAD.x * HEAD_SCALE) {
                best = (score, p);
            }
        }
    }
    best.1
}

pub(super) fn survey(plan: &TownPlan, ground: &Ground, ships: &[Place]) -> Option<Sites> {
    let h = plan.harbour.as_ref()?;
    let harbour = Harbour { plan: h, ships };
    let (order, past) = from_the_sea(h, ground)?;
    let end = point(&h.edge, order[0]);
    let whole = (6..=22)
        .map(|k| end + past * (k as f32 * 2.) - point(&h.out, order[0]))
        .find(|p| open(&harbour, ground, *p))?;
    // The mouth's other side: the first shore a quay point looks at across
    // the water, counted in from the sea.
    let broken = order
        .iter()
        .filter_map(|i| far_shore(ground, point(&h.edge, *i), point(&h.out, *i)))
        .find(|p| open(&harbour, ground, *p) && (*p - whole).length() > STEP * 2.)?;
    let centre = Vec2::new(plan.centre[0] as f32, plan.centre[1] as f32);
    let mut facing = (broken - whole).perp().normalize_or_zero();
    if facing.dot(whole - centre) < 0. {
        facing = -facing;
    }
    let mouth = ((whole - broken).normalize_or_zero() + facing).normalize_or_zero();
    Some(Sites {
        whole,
        broken,
        facing,
        head: head_bed(ground, ships, broken, mouth),
    })
}

/// A statue's levels of detail, aged like the stone it stands on.
fn statue(id: &str) -> EngineResult<Vec<(Mesh, f32)>> {
    let root = crate::pockets::props_dir();
    let mut levels = Vec::with_capacity(3);
    for (suffix, reach) in [("", NEAR_M), ("_lod1", 520.), ("_lod2", FAR_M)] {
        let file = root.join(DIR).join(format!("{id}{suffix}.glb"));
        let mut mesh = crate::material_assets::mesh(file, &root)?;
        mesh.set_growth(Growth {
            moss: 0.4,
            lichen: 0.6,
            stains: 0.9,
        })?;
        levels.push((mesh, reach));
    }
    Ok(levels)
}

/// A stepped plinth at `p` whose front looks along `facing`, founded on the
/// sea bed; `worn` breaks its upper edge and lets more grow on it. Returns
/// where a statue stands on it.
fn plinth(
    ground: &Ground,
    (p, facing): (Vec2, Vec2),
    quay_y: f32,
    worn: bool,
    art: &mut Art,
    seed: u32,
) -> EngineResult<Place> {
    let yaw = flat::yaw_of(facing);
    let base = ground.foot(p, FOOT_R).min(-0.6) - 0.8;
    let at = Place::new(p.x, base, p.y).with_yaw_deg(yaw);
    let (step, top) = (quay_y + STEP_RISE - base, quay_y + RISE - base);
    let mut stone = Stonework::new(seed);
    stone.ashlar(Vec3::ZERO, Vec3::new(STEP, step, STEP), &cut(0.))?;
    stone.ashlar(
        Vec3::Y * step,
        Vec3::new(DIE, top - step - 1.3, DIE),
        &cut(0.),
    )?;
    let lip = if worn { 0.5 } else { 0. };
    stone.ashlar(
        Vec3::Y * (top - 1.3),
        Vec3::new(DIE + 1.5, 1.3, DIE + 1.5),
        &fine(lip),
    )?;
    for (out, along) in [
        (Vec3::Z, Vec3::X),
        (Vec3::X, Vec3::Z),
        (Vec3::NEG_Z, Vec3::X),
        (Vec3::NEG_X, Vec3::Z),
    ] {
        let edge = out * (STEP * 0.5) + Vec3::Y * step;
        stone.sod(
            edge - along * (STEP * 0.5),
            edge + along * (STEP * 0.5),
            out,
            (STEP - DIE) * 0.5,
        );
        // Ivy up the die's back and sides; the worn one wears it all round.
        if worn || out != Vec3::Z {
            let foot = out * (DIE * 0.5 + 0.08) + Vec3::Y * step;
            stone.climb(foot, along, out, [DIE * 0.85, top - step - 1.5]);
        }
        if worn {
            let hem = out * (DIE * 0.5 + 0.75) + Vec3::Y * top;
            stone.trail(hem - along * (DIE * 0.4), hem + along * (DIE * 0.4), out);
        }
    }
    stone.publish(art, at)?;
    for (half, high) in [(STEP * 0.5, [0., step]), (DIE * 0.5, [step, top])] {
        let middle = base + (high[0] + high[1]) * 0.5;
        let size = Vec3::new(half, (high[1] - high[0]) * 0.5, half);
        art.solid(Place::new(p.x, middle, p.y).with_yaw_deg(yaw), size);
    }
    Ok(Place::new(p.x, base + top, p.y).with_yaw_deg(yaw))
}

/// Stands a statue of half extents `size` (its height whole) at `at`.
fn stand(art: &mut Art, id: &str, at: Place, size: Vec3) -> EngineResult<()> {
    art.levels(statue(id)?, at);
    let p = at.position;
    art.solid(
        Place::new(p.x, p.y + size.y * 0.5, p.z).with_yaw_deg(at.yaw_degrees),
        Vec3::new(size.x, size.y * 0.5, size.z),
    );
    Ok(())
}

pub(super) fn build(
    plan: &TownPlan,
    ground: &Ground,
    ships: &[Place],
    art: &mut Art,
) -> EngineResult<()> {
    let sites = survey(plan, ground, ships).ok_or_else(|| {
        EngineError::InvalidValue(
            "the colossi need open water off the quay's end and a shore across the harbour mouth"
                .into(),
        )
    })?;
    let quay_y = plan.harbour.as_ref().map_or(0., |h| h.quay_y as f32);
    let seed = plan.seed ^ 0xC0_1055;
    let whole = plinth(
        ground,
        (sites.whole, sites.facing),
        quay_y,
        false,
        art,
        seed,
    )?;
    stand(art, "prop_colossus_emperor", whole, EMPEROR)?;
    let broken = plinth(
        ground,
        (sites.broken, sites.facing),
        quay_y,
        true,
        art,
        seed ^ 0x9E37,
    )?;
    stand(art, "prop_colossus_legs", broken, LEGS)?;
    // The head came down face to the sky and has lain in the bay since.
    // More of it stands out of the water than in.
    let bed = ground.height(sites.head).max(-1.5) - 0.1;
    let turn = flat::yaw_of(sites.facing) + 140.;
    let head = Place::new(sites.head.x, bed, sites.head.y)
        .with_yaw_deg(turn)
        .with_pitch_deg(-58.)
        .with_roll_deg(17.)
        .with_scale(HEAD_SCALE);
    art.levels(statue("prop_colossus_head")?, head);
    let half = HEAD * Vec3::new(1., 0.45, 1.) * HEAD_SCALE;
    art.solid(Place::new(sites.head.x, bed + half.y, sites.head.y), half);
    Ok(())
}
