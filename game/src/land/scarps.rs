//! Broken rock on a district's scarps. The terrain carries the wall, but
//! its voxels round every edge. Flat-faced blocks with sharp edges lie in
//! courses on each sheer run, bedded into the face: the planes and
//! corners that say rock. One solid mesh per tile, built on its worker.
use super::{outcrops, wall_rock::WallRock};
use crate::dungeon::landmarks::hewn::Cut;
use engine::{prelude::*, stream::Tile};
use solvane_areas::{
    continent::Continent,
    noise::{hash3, Rng},
    recipes::{CLIFF, ROLES},
};
use std::{collections::BTreeMap, f32::consts::TAU};

/// One cell of the lattice clads the stretch of wall whose middle lies in it.
const CELL: f32 = 9.;
/// The lowest sheer run that gets slabs, metres.
const LEAST: f32 = 6.;
const STEP: f32 = 0.5;
/// Rise per step that counts as sheer (a weak bed's slope and its ledge do not).
const SHEER: f32 = 1.2 * STEP;
/// Slabs keep this far from a passage's line, so its mouths stay open.
const MOUTH: f32 = 10.;

/// A sheer run of a face: the middle of its foot line, the way up the
/// slope and the heights of its foot and its top.
#[derive(Clone, Copy, Debug)]
struct Run {
    mid: Vec2,
    uphill: Vec2,
    foot: f32,
    top: f32,
}

/// The owner is the tile containing the run's middle, so a run is clad
/// once whatever the tile size.
pub fn stream(
    land: &Continent,
    tile: &mut Tile,
    roles: &[Option<[usize; ROLES]>],
    layers: &[WallRock],
    reserved: impl Fn(f32, f32) -> bool,
) -> EngineResult<()> {
    let (min, max) = (tile.min(), tile.max());
    let near = |b: &[f32; 4]| min.x <= b[2] && max.x >= b[0] && min.y <= b[3] && max.y >= b[1];
    if layers.is_empty() || !land.districts.iter().any(|d| near(&d.bbox)) {
        return Ok(());
    }
    let height = |x: f32, z: f32| land.height(x, z);
    let mut groups = BTreeMap::new();
    let origin = tile.centre();
    let start = (min / CELL).floor().as_i64vec2();
    let end = (max / CELL).ceil().as_i64vec2();
    for i in start.x..end.x {
        for j in start.y..end.y {
            let Some(run) = survey(&height, i, j) else {
                continue;
            };
            let (x, z) = (run.mid.x, run.mid.y);
            if !tile.contains(x, z) || land.on_passage(x, z, MOUTH) {
                continue;
            }
            // A wall is one rock (`Continent::rock_region`), as its paint is.
            let region = land.rock_region(x, z);
            let Some(indices) = roles.get(region).copied().flatten() else {
                continue;
            };
            if !outcrops::clear(land, x, z, &reserved) {
                continue;
            }
            let mut rng = Rng::new(hash3(land.map.seed ^ 0x5ca2, i, j));
            let mesh = groups.entry(indices[CLIFF]).or_insert_with(Mesh::new);
            clad(mesh, &mut rng, &height, run, origin)?;
        }
    }
    for (layer, mut mesh) in groups {
        // The wall's own set at the wall's own scale, its beds level.
        layers[layer].apply_triplanar(&mut mesh)?;
        mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(163.));
        mesh.set_growth(Growth {
            moss: 0.,
            lichen: 0.1,
            stains: 0.15,
        })?;
        tile.spawn_solid(mesh, Place::new(origin.x, 0., origin.y));
    }
    Ok(())
}

/// The sheer run whose middle lies in cell `(i, j)`, if one does.
fn survey(height: &impl Fn(f32, f32) -> f32, i: i64, j: i64) -> Option<Run> {
    let base = Vec2::new(i as f32, j as f32) * CELL;
    // No wall crosses a cell whose corners and middle lie level.
    let spots = [(0., 0.), (1., 0.), (0., 1.), (1., 1.), (0.5, 0.5)];
    let (lo, hi) = spots.iter().fold((f32::MAX, f32::MIN), |(lo, hi), (u, v)| {
        let h = height(base.x + u * CELL, base.y + v * CELL);
        (lo.min(h), hi.max(h))
    });
    if hi - lo < LEAST {
        return None;
    }
    let mut best: Option<(f32, Vec2, Vec2)> = None;
    for a in 0..3 {
        for b in 0..3 {
            let p = base + Vec2::new(a as f32 + 0.5, b as f32 + 0.5) * (CELL / 3.);
            let g = Vec2::new(
                height(p.x + 1.5, p.y) - height(p.x - 1.5, p.y),
                height(p.x, p.y + 1.5) - height(p.x, p.y - 1.5),
            ) / 3.;
            let grade = g.length();
            if grade > 1.6 && best.is_none_or(|(most, ..)| grade > most) {
                best = Some((grade, p, g / grade));
            }
        }
    }
    let (_, probe, uphill) = best?;
    // The profile up the slope through the probe, and its sheer steps.
    let n = (2. * CELL / STEP) as usize;
    let at = |k: usize| probe + uphill * (k as f32 * STEP - CELL);
    let h: Vec<f32> = (0..=n).map(|k| height(at(k).x, at(k).y)).collect();
    let sheer = |k: usize| h[k + 1] - h[k] > SHEER;
    let mid = n / 2;
    let seed = (0..=4)
        .flat_map(|d| [mid.saturating_sub(d), (mid + d).min(n - 1)])
        .find(|&k| sheer(k))?;
    let (mut lo, mut hi) = (seed, seed + 1);
    while lo > 0 && sheer(lo - 1) {
        lo -= 1;
    }
    while hi < n && sheer(hi) {
        hi += 1;
    }
    if h[hi] - h[lo] < LEAST {
        return None;
    }
    let middle = (at(lo) + at(hi)) * 0.5;
    let inside = middle.cmpge(base).all() && middle.cmplt(base + CELL).all();
    inside.then_some(Run {
        mid: middle,
        uphill,
        foot: h[lo],
        top: h[hi],
    })
}

/// Courses of blocks up the run, as rock breaks along its beds: each
/// block a few flat faces between two bedding planes and two joints,
/// standing a little out of the wall where the wall stands at its own
/// height. Many places stay bare, so the wall shows between them.
fn clad(
    mesh: &mut Mesh,
    rng: &mut Rng,
    height: &impl Fn(f32, f32) -> f32,
    run: Run,
    origin: Vec2,
) -> EngineResult<()> {
    let uphill = Vec3::new(run.uphill.x, 0., run.uphill.y);
    let right = Vec3::Y.cross(uphill);
    // The beds dip the same way through the whole run.
    let dip = Vec2::new(rng.range([-0.05, 0.05]), rng.range([-0.03, 0.03]));
    // Two runs that meet at a corner under one flat rim each keep a rim of
    // their own, or their top beds would lie in one plane.
    let own = engine::rng::hash2i(77, run.mid.x as i32, run.mid.y as i32);
    let rim = RIM + 0.15 * (own as f32 / u32::MAX as f32);
    let mut y = run.foot - 0.5;
    while y < run.top - 1.5 {
        let rise = rng.range([2.2, 5.]).min(run.top - y + 0.4);
        let mut along = -CELL * 0.5 - rng.range([0., 3.]);
        // Neighbours run into each other at a skewed joint: where their feet
        // or tops would lie in one plane, the later one's is a finger lower.
        let mut last = (f32::MIN, f32::MIN);
        while along < CELL * 0.5 {
            let width = rng.range([3., 7.5]);
            let centre = along + width * 0.5;
            along += width;
            if !rng.chance(0.62) {
                continue;
            }
            // Where the wall stands at the block's middle height.
            let column = run.mid + Vec2::new(right.x, right.z) * centre;
            let level = y + rise * 0.5;
            let Some(t) = (-12..=12).map(|k| k as f32 * STEP).find(|&t| {
                let q = column + run.uphill * t;
                height(q.x, q.y) >= level
            }) else {
                continue;
            };
            let q = column + run.uphill * t;
            // The wall stands behind the whole block, to its top: a block
            // of the top course otherwise stands over the rim as a tooth,
            // and one at a wall's corner hangs half in the air.
            let behind = [-0.85, 0., 0.85].map(|side| {
                let p = q + Vec2::new(right.x, right.z) * (side * width * 0.5) + run.uphill * BEDDED;
                height(p.x, p.y)
            });
            let rise = rise.min(behind.into_iter().fold(f32::MAX, f32::min) - rim - y);
            if rise < LEAST_RISE {
                continue;
            }
            // (All beds of a run are parallel: where one passes the run's middle tells it.)
            let dipped = dip.x * centre + dip.y * t;
            let apart = |level: f32, last: f32| if (level - dipped - last).abs() < 0.015 { level - 0.03 } else { level };
            let (foot, top) = (apart(y, last.0), apart(y + rise, last.1));
            last = (foot - dipped, top - dipped);
            let out = rng.range([0.35, 1.]) + rng.range([0., 0.6]);
            let block = Block {
                at: Vec3::new(q.x - origin.x, foot, q.y - origin.y),
                right,
                up: Vec3::Y,
                uphill,
                half: width * 0.5,
                rise: top - foot,
                out,
                deep: out + BEDDED,
                back: false,
                turn: rng.range([-0.1, 0.1]),
                lean: 0.07 + rng.range([-0.03, 0.03]),
                skew: [rng.range([-0.25, 0.25]), rng.range([-0.25, 0.25])],
                chip: rng.range([0.15, 0.5]) + if rng.chance(0.3) { 0.5 } else { 0. },
                dip,
                // The set is the rock's colour: a block only varies in lightness.
                color: rgb(226, 226, 226).lerp(rgb(255, 255, 255), rng.range([0., 1.])),
            };
            block.draw(mesh)?;
        }
        y += rise;
    }
    Ok(())
}

/// How far a block is bedded into the wall behind its face, metres.
const BEDDED: f32 = 1.2;
/// A block's top stays at least this far under the land behind it, metres.
const RIM: f32 = 0.3;
/// A block lower than this is left out, metres.
const LEAST_RISE: f32 = 1.6;

/// One block of a course, in the frame of its face: `right` along the
/// wall, up, and `uphill` into it. `at` is the foot of its face's middle.
struct Block {
    at: Vec3,
    right: Vec3,
    up: Vec3,
    uphill: Vec3,
    half: f32,
    rise: f32,
    /// How far the face stands out of the wall.
    out: f32,
    /// From the face to the back, metres.
    deep: f32,
    /// Whether the back is drawn: a block in a wall has none to show.
    back: bool,
    /// The face's turn and backward lean, as slopes.
    turn: f32,
    lean: f32,
    /// How each end joint runs out of square, as a slope.
    skew: [f32; 2],
    /// The broken top edge: how far down the face and back along the top.
    chip: f32,
    dip: Vec2,
    color: Color,
}

impl Block {
    /// A corner: `side` 0 left or 1 right, `up` metres above the foot,
    /// `z` metres into the wall from the face (the face itself at None).
    fn corner(&self, side: usize, up: f32, z: Option<f32>) -> Vec3 {
        let sx = side as f32 * 2. - 1.;
        let face = -self.out + sx * self.half * self.turn + (up - self.rise * 0.5) * self.lean;
        let z = z.map_or(face, |z| face + z);
        let x = sx * self.half + (z + self.out) * self.skew[side];
        // Top and bottom are the same bedding plane, a bed apart.
        let y = up + self.dip.x * x + self.dip.y * z;
        self.at + self.right * x + self.up * y + self.uphill * z
    }

    /// Its faces, each counter-clockwise as seen from outside.
    fn faces(&self) -> Vec<Vec<Vec3>> {
        let chip = self.chip.min(self.rise * 0.4);
        let deep = self.deep;
        // Per side: foot and brow of the face, front and back of the top, back of the foot.
        let ring = |side| {
            [
                self.corner(side, 0., None),
                self.corner(side, self.rise - chip, None),
                self.corner(side, self.rise, Some(chip * 0.7)),
                self.corner(side, self.rise, Some(deep)),
                self.corner(side, 0., Some(deep)),
            ]
        };
        let (l, r) = (ring(0), ring(1));
        // Face, broken edge, top, foot, then the two joints: each a flat
        // five-sided end.
        let mut faces = vec![
            vec![l[0], l[1], r[1], r[0]],
            vec![l[1], l[2], r[2], r[1]],
            vec![l[2], l[3], r[3], r[2]],
            vec![l[0], r[0], r[4], l[4]],
            vec![r[0], r[1], r[2], r[4]],
            vec![r[2], r[3], r[4]],
            vec![l[4], l[2], l[1], l[0]],
            vec![l[4], l[3], l[2]],
        ];
        if self.back {
            faces.push(vec![l[4], r[4], r[3], l[3]]);
        }
        faces
    }

    fn draw(&self, mesh: &mut Mesh) -> EngineResult<()> {
        for face in self.faces() {
            let mut ids = Vec::with_capacity(4);
            for point in face {
                let id = mesh.add_point(point)?;
                mesh.set_point_color(id, self.color)?;
                ids.push(id);
            }
            mesh.add_face(&ids)?;
        }
        Ok(())
    }
}

/// What broke off a block as it came down: a slanting break across its top
/// and a few corners. Whole, it read as a hut or a bunker from afar, all
/// right angles and a level roof (the Bloodsteppe, 2026-12-26).
fn broken(kind: Fallen, whole: &Block, rng: &mut Rng) -> Cut {
    let mut cut = Cut::of(whole.faces());
    let first = rng.range([0., TAU]);
    let toward = |turn: f32, up: f32| Vec3::new((first + turn).cos(), up, (first + turn).sin());
    match kind {
        Fallen::Block => {
            // Its top goes down to two sides from a ridge out of the middle.
            cut.knock(toward(0., rng.range([1.5, 2.6])), rng.range([0.2, 0.3]));
            cut.knock(toward(rng.range([2.2, 3.4]), rng.range([0.5, 1.2])), rng.range([0.22, 0.34]));
            cut.knock(toward(rng.range([4., 5.2]), rng.range([-0.1, 0.35])), rng.range([0.12, 0.24]));
            cut.knock(toward(rng.range([0.8, 1.8]), rng.range([-0.1, 0.2])), rng.range([0.06, 0.18]));
        }
        Fallen::Slab => {
            cut.knock(toward(0., rng.range([0., 0.25])), rng.range([0.12, 0.26]));
            cut.knock(toward(rng.range([1.5, 2.6]), rng.range([0., 0.3])), rng.range([0.1, 0.22]));
            cut.knock(toward(rng.range([3.6, 5.]), rng.range([0.3, 0.8])), rng.range([0.08, 0.16]));
        }
        Fallen::Rubble => {
            cut.knock(toward(0., rng.range([0.5, 1.2])), rng.range([0.1, 0.22]));
            cut.knock(toward(rng.range([2., 4.]), rng.range([-0.1, 0.4])), rng.range([0.08, 0.2]));
        }
    }
    cut
}

/// How far a fallen block goes on under the ground, metres.
const ROOT: f32 = 1.1;

/// What lies fallen from a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fallen {
    /// A block as it stood in the face, a man's height or less.
    Block,
    /// A bed's slab, lying flat.
    Slab,
    /// A piece a hand's width to a foot's length: what a floor is strewn with.
    Rubble,
}

/// A block fallen from a face, lying loose: the same flat faces between
/// two beds and two joints, [`broken`], tipped as it came to rest and sunk in
/// until no corner of its foot hangs in the air. Built round the middle of
/// its footprint with the ground at 0. With the mesh: how far it reaches
/// from its middle, and its top.
pub fn fallen(kind: Fallen, seed: u64) -> EngineResult<(Mesh, f32, f32)> {
    let slab = kind == Fallen::Slab;
    // (The first two keep the stream of numbers they were made with.)
    let mut rng = Rng::new(hash3(0xFA11, seed as i64, kind as i64));
    let (half, rise, deep) = match kind {
        Fallen::Slab => (rng.range([1.1, 1.9]), rng.range([0.45, 0.8]), rng.range([1.6, 2.6])),
        Fallen::Block => (rng.range([0.8, 1.4]), rng.range([1., 1.7]), rng.range([1.3, 2.1])),
        Fallen::Rubble => (rng.range([0.2, 0.42]), rng.range([0.22, 0.5]), rng.range([0.3, 0.7])),
    };
    // A small piece is rooted less deep.
    let root = if kind == Fallen::Rubble { 0.35 } else { ROOT };
    // Tipped a little about both level axes (a slab lies flatter).
    let most = if slab { 0.2 } else { 0.38 };
    let turn = Quat::from_rotation_z(rng.range([-most, most])) * Quat::from_rotation_x(rng.range([-most, most]));
    // It goes on into the ground, so it also lies in a slope (and when
    // the scatter makes it larger) with nothing of its foot in the air.
    let block = |at: Vec3| Block {
        at,
        right: turn * Vec3::X,
        up: turn * Vec3::Y,
        uphill: turn * Vec3::Z,
        half,
        rise: rise + root,
        out: deep * 0.5,
        deep,
        back: true,
        turn: 0.08,
        lean: 0.06,
        skew: [0.2, -0.15],
        chip: if slab { 0.2 } else { 0.45 },
        dip: Vec2::ZERO,
        color: rgb(236, 236, 236),
    };
    // Where it lies when its foot's highest corner is just under the ground.
    let rough = block(Vec3::ZERO);
    let foot = [(0, None), (1, None), (0, Some(deep)), (1, Some(deep))].map(|(side, z)| rough.corner(side, 0., z));
    let middle = foot.iter().sum::<Vec3>() / 4.;
    let sunk = foot.iter().map(|p| p.y).fold(f32::MIN, f32::max) + root;
    let whole = block(Vec3::new(-middle.x, -sunk, -middle.z));
    let faces = whole.faces().len();
    let mut mesh = Mesh::new();
    // Fresh breaks are a little lighter than the old beds and joints.
    let shade = |face| if face < faces { whole.color } else { rgb(252, 252, 252) };
    broken(kind, &whole, &mut rng).lay(&mut mesh, Vec3::ZERO, [Vec3::X, Vec3::Y, Vec3::Z], shade)?;
    let (min, max) = mesh
        .bounds()
        .ok_or_else(|| EngineError::InvalidValue("a fallen block has no points".into()))?;
    let reach = min.x.abs().max(max.x).max(min.z.abs()).max(max.z);
    Ok((mesh, reach, max.y))
}

#[cfg(test)]
/// A wall 30 m high along z, its foot at x = 20, with a little batter.
fn wall(x: f32, _z: f32) -> f32 {
    ((x - 20.) / 0.07).clamp(0., 30.)
}

#[test]
fn a_sheer_run_is_clad_once_with_blocks_bedded_in_its_face() -> EngineResult<()> {
    let mut runs = 0;
    for i in 0..6 {
        let Some(run) = survey(&wall, i, 0) else {
            continue;
        };
        runs += 1;
        assert!((run.foot, run.top) == (0., 30.), "the whole run: {run:?}");
        assert!(run.uphill.x > 0.99 && (20.0..22.2).contains(&run.mid.x));
        let mut mesh = Mesh::new();
        clad(&mut mesh, &mut Rng::new(7), &wall, run, Vec2::ZERO)?;
        let model = mesh.build();
        assert!(model.positions.len() > 100, "courses up the wall");
        for p in &model.positions {
            let out = 20. + p.y.clamp(0., 30.) * 0.07 - p.x;
            assert!(p.is_finite() && (-2.6..2.6).contains(&out), "{p} stands {out} m out");
        }
        assert!(model.positions.iter().any(|p| p.x < 19.6), "blocks stand out of the face");
        // Every face looks outward: away from the wall, up, down or along it.
        for (p, n) in model.positions.iter().zip(&model.normals) {
            assert!(n.x < 0.5, "a face at {p} looks into the wall: {n}");
        }
        assert!(model.positions.iter().any(|p| p.y > 26.), "up to the top");
        let over = model.positions.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        assert!(over <= 30., "a block stands {} m over the rim: a tooth", over - 30.);
    }
    assert_eq!(runs, 1, "one cell owns the stretch");
    // A fallen block is whole, flat-faced and lies in the ground.
    use Fallen::{Block as B, Rubble, Slab};
    for (kind, seed) in [(B, 11), (B, 12), (Slab, 11), (Slab, 13), (Rubble, 11), (Rubble, 12), (Rubble, 13)] {
        let (mesh, reach, top) = fallen(kind, seed)?;
        let model = mesh.build();
        let middle = model.positions.iter().sum::<Vec3>() / model.positions.len() as f32;
        for (p, n) in model.positions.iter().zip(&model.normals) {
            assert!(n.dot(*p - middle) > 0., "a face at {p} looks into the block: {n}");
        }
        let low = model.positions.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        if kind == Rubble {
            // Small enough to lie by a tunnel's wall and be stepped over.
            assert!(low < -0.3 && top > 0.12 && top < 0.75, "it lies in the ground: {low} to {top}");
            assert!((0.2..0.95).contains(&reach), "reach {reach}");
        } else {
            assert!(low < -1. && top > 0.3 && top < 2.6, "it lies in the ground: {low} to {top}");
            assert!((0.8..3.4).contains(&reach), "reach {reach}");
        }
        assert!(model.positions.len() <= 110, "a few flat faces: {}", model.positions.len());
    }
    assert!(survey(&|x, _| x * 0.5, 2, 0).is_none(), "a slope is no wall");
    Ok(())
}

/// White blocks and white paint stood in the black wall of the mesa by the
/// Shattered Shoals, where two regions weigh the same (2026-12-24).
#[test]
#[ignore = "slow: builds the continent with its landforms"]
fn a_mesa_is_painted_in_the_rock_of_its_blocks_from_end_to_end() -> EngineResult<()> {
    let (area, land, _) = crate::faults::living_land()?;
    let roles = super::palette(&area, Some(&land))?.expect("painted land").roles;
    let cliff_of = |r: usize| roles.get(r).copied().flatten().map(|idx| idx[CLIFF]);
    let mut rocks = BTreeMap::new();
    let (mut walls, mut mixed) = (0, vec![]);
    for (i, j) in (-120..120).flat_map(|i| (-120..120).map(move |j| (i, j))) {
        let (x, z) = (-938. + i as f32 * 2.5, 1528. + j as f32 * 2.5);
        let Some(own) = land.raised_by(x, z).and_then(cliff_of) else {
            continue;
        };
        if land.slope(x, z) < 1.6 {
            continue;
        }
        assert_eq!(cliff_of(land.rock_region(x, z)), Some(own), "the blocks at {x}, {z}");
        walls += 1;
        *rocks.entry(own).or_insert(0) += 1;
        let paint = land.paint(x, z, &roles);
        let other = (0..roles.len()).filter_map(cliff_of).filter(|&s| s != own);
        if other.map(|s| paint[s]).fold(0., f32::max) > 0.1 {
            mixed.push((x, z));
        }
    }
    println!("{walls} steep points, by rock: {rocks:?}, painted in another: {mixed:?}");
    assert!(walls > 200, "only {walls} steep points");
    assert!(mixed.is_empty(), "{} points painted in another rock", mixed.len());
    Ok(())
}
