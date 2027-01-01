//! The small things a place hides ([`Hides`]): a stone in a wall that comes out, a board in a chest
//! with something under it, words scratched into a wall, a wire across the way. Each is its own
//! clue: ragged pale mortar and its crumbs, a worn edge and a finger's notch, the letters, the glint of the wire.
//!
//! Everything is made in the secret's own frame: its foot, +Z out of the wall.
use super::clues::Floor;
use super::false_wall::Paint;
use crate::dungeon::landmarks::forms::{beam, dimmed, root};
use crate::dungeon::landmarks::hewn::{block, stone_of, Dress};
use crate::dungeon::weather;
use engine::prelude::*;
use solvane_areas::dungeon::{ChestLook, Hides, Secret, STONE_UP_M, WIRE_UP_M, WRITING_UP_M};
use solvane_areas::noise::Rng;
use solvane_base::rng::name_hash;

const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
/// How far the patch of masonry round a loose stone stands out of the wall, and the back of the
/// hole in it: before the rock, whose face is not quite flat.
const PATCH_OUT_M: f32 = 0.17;
const HOLE_BACK_M: f32 = 0.05;
const INTO_WALL_M: f32 = 0.3;
/// Half the loose stone.
const STONE: Vec2 = Vec2::new(0.2, 0.105);
const JOINT_M: f32 = 0.012;
const PALE: [u8; 3] = [226, 216, 196];

/// What there is to see of a small find.
pub(super) struct Find {
    /// What stands there and never moves.
    pub stands: Vec<Mesh>,
    /// What comes out or up: shut, and open.
    pub moves: Option<(Mesh, [Place; 2])>,
    /// Half the box that stops a body, on the floor. None where nothing stands out.
    pub half: Option<Vec3>,
    /// What gives it away.
    pub sign: Mesh,
}

impl Find {
    /// `within`: the chest a false bottom is in. `words`: what is written.
    pub fn make(secret: &Secret, paint: &Paint, within: Option<ChestLook>, words: &str, floor: Floor) -> EngineResult<Self> {
        let mut rng = Rng::new(name_hash(0xf1d5, &secret.id));
        match secret.is {
            Hides::Wall => Err(EngineError::InvalidValue(format!("{}: a false wall is no small find", secret.id))),
            Hides::Stone => stone(paint, floor, &mut rng),
            Hides::Bottom => {
                let look = within.ok_or_else(|| EngineError::InvalidValue(format!("{}: a false bottom in no chest", secret.id)))?;
                bottom(look, &mut rng)
            }
            Hides::Writing => writing(paint, words, &mut rng),
            Hides::Tripwire => wire(secret.wide_m, floor, &mut rng),
            Hides::Pit | Hides::Snare | Hides::Web => super::traps::make(secret.is, 0),
        }
    }

    /// Where a click on it lands, over its foot, and how near counts.
    pub fn seen(is: Hides) -> (f32, f32) {
        match is {
            Hides::Stone | Hides::Wall => (STONE_UP_M, 0.5),
            Hides::Bottom => (0.2, 0.3),
            Hides::Writing => (WRITING_UP_M, 0.8),
            Hides::Tripwire => (WIRE_UP_M, 0.4),
            Hides::Pit => (0.1, 1.6),
            Hides::Snare => (0.1, 0.6),
            Hides::Web => (0.1, 1.),
        }
    }
}

fn shade(paint: &Paint, by: f32) -> Color {
    let [r, g, b] = paint.tint;
    Color { r: r * by, g: g * by, b: b * by, a: 1. }
}

/// A flat strip on the plane `z`, seen from +Z.
fn strip(m: &mut Mesh, [x0, x1]: [f32; 2], [y0, y1]: [f32; 2], z: f32, color: Color) -> EngineResult<()> {
    let p = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| m.add_point(Vec3::new(x, y, z)));
    let [a, b, c, d] = p;
    let p = [a?, b?, c?, d?];
    for id in p {
        m.set_point_color(id, color)?;
    }
    m.add_quad(p[0], p[1], p[2], p[3])
}

/// Three courses of stones let into the wall, the middle one of which is loose.
fn stone(paint: &Paint, floor: Floor, rng: &mut Rng) -> EngineResult<Find> {
    let rough = Dress { chip_m: 0.03, worn: 0.75 };
    let (mut wall, mut loose, mut sign) = (Mesh::new(), Mesh::new(), Mesh::new());
    let deep = (PATCH_OUT_M + INTO_WALL_M) * 0.5;
    let tall = STONE.y + JOINT_M * 0.5;
    let put = |m: &mut Mesh, [x0, x1]: [f32; 2], y: f32, half_y: f32, rng: &mut Rng| {
        let out = rng.range([-0.025, 0.012]);
        let c = Vec3::new((x0 + x1) * 0.5, y, PATCH_OUT_M - deep + out);
        block(m, c, AXES, Vec3::new((x1 - x0) * 0.5 - JOINT_M * 0.5, half_y - JOINT_M * 0.5, deep), shade(paint, rng.range([0.78, 1.])), rough, rng)
    };
    for course in [-2_i32, -1, 1, 2] {
        // Fewer and shorter towards the top and the foot, as a mason patches a hole.
        let wide = if course.abs() == 2 { 0.36 } else { 0.56 } + rng.range([-0.05, 0.05]);
        let half = tall - 0.012 * (course.abs() - 1) as f32;
        let y = STONE_UP_M + course.signum() as f32 * (tall + half + (course.abs() - 1) as f32 * tall * 2.);
        let split = rng.range([-0.12, 0.12]);
        put(&mut wall, [-wide, split], y, half, rng)?;
        put(&mut wall, [split, wide], y, half, rng)?;
    }
    let edge = STONE.x + JOINT_M * 0.5;
    for side in [-1., 1.] {
        let far = edge + rng.range([0.24, 0.36]);
        put(&mut wall, if side < 0. { [-far, -edge] } else { [edge, far] }, STONE_UP_M, tall, rng)?;
    }
    // Nothing but dark is behind it.
    let mut hole = Mesh::new();
    strip(&mut hole, [-edge, edge], [STONE_UP_M - tall, STONE_UP_M + tall], HOLE_BACK_M, rgb(9, 8, 7))?;
    // The loose one, about its own middle: a little farther out than its neighbours.
    let half = Vec3::new(STONE.x, STONE.y, 0.075);
    block(&mut loose, Vec3::ZERO, AXES, half, shade(paint, 1.08), Dress { chip_m: 0.02, worn: 0.9 }, rng)?;
    for m in [&mut wall, &mut loose] {
        stone_of(&paint.set, paint.tile_m, m)?;
    }
    let front = PATCH_OUT_M + 0.016;
    let shut = Place::new(0., STONE_UP_M, front - half.z);
    let out = Place::new(rng.range([0.24, 0.4]), half.y + 0.01, PATCH_OUT_M + 0.32).with_yaw_deg(rng.range([20., 60.]));
    mortar(&mut sign, Vec2::new(edge, tall), floor, rng)?;
    let half = Vec3::new(0.5, STONE_UP_M * 0.5 + 0.2, PATCH_OUT_M);
    Ok(Find { stands: vec![wall, hole], moves: Some((loose, [shut, out])), half: Some(half), sign })
}

/// The joints round the loose stone, `half` its hole: free of the dirt that fills the others, with
/// broken remains of pale mortar in them, and crumbs of it on the floor below.
fn mortar(m: &mut Mesh, half: Vec2, floor: Floor, rng: &mut Rng) -> EngineResult<()> {
    let pale = |rng: &mut Rng| dimmed(rgb(PALE[0], PALE[1], PALE[2]), rng.range([0.34, 0.68]));
    let mid = Vec2::new(0., STONE_UP_M);
    let corners = [Vec2::new(-half.x, -half.y), Vec2::new(half.x, -half.y), half, Vec2::new(-half.x, half.y)];
    for (i, &a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % 4];
        let (along, long) = ((b - a).normalize(), a.distance(b));
        let out = Vec2::new(along.y, -along.x);
        let mut from = rng.range([0., 0.02]);
        while from < long {
            let to = (from + rng.range([0.012, 0.055])).min(long);
            let color = pale(rng);
            // Ragged: every corner of a piece lies where it likes.
            let mut corner = |d: f32, side: f32| {
                let p = mid + a + along * d + out * side * rng.range([0.0015, 0.0075]);
                m.add_point(Vec3::new(p.x, p.y, PATCH_OUT_M + 0.014))
            };
            let p = [corner(from, 1.)?, corner(to, 1.)?, corner(to, -1.)?, corner(from, -1.)?];
            for id in p {
                m.set_point_color(id, color)?;
            }
            m.add_quad(p[0], p[1], p[2], p[3])?;
            from = to + rng.range([0., 0.03]);
        }
    }
    for _ in 0..22 {
        let (x, z) = (rng.range([-0.3, 0.3]) * rng.f32().sqrt(), PATCH_OUT_M + 0.03 + rng.range([0., 0.2]) * rng.f32());
        let size = rng.range([0.005, 0.014]);
        let turned = Quat::from_rotation_y(rng.range([0., 3.]));
        let axes = AXES.map(|a| turned * a);
        let half = Vec3::new(size, size * 0.6, size * 0.8);
        block(m, Vec3::new(x, floor(x, z) + half.y * 0.6, z), axes, half, pale(rng), Dress { chip_m: 0.002, worn: 0.9 }, rng)?;
    }
    Ok(())
}

/// A board that lies a hand too high in the chest.
fn bottom(look: ChestLook, rng: &mut Rng) -> EngineResult<Find> {
    const UP_M: f32 = 0.17;
    // Half the room inside, at that height (see `chests.rs`).
    let [w, d] = match look {
        ChestLook::SeaChest => [0.41, 0.2],
        ChestLook::Crate => [0.41, 0.24],
        ChestLook::Coffer => [0.388, 0.2],
        _ => return Err(EngineError::InvalidValue(format!("no false bottom fits a {look:?}"))),
    };
    let t = 0.011;
    let (mut board, mut sign) = (Mesh::new(), Mesh::new());
    let dye = match look {
        ChestLook::Coffer => rgb(150, 142, 126),
        _ => rgb(128, 102, 74),
    };
    for (z0, z1) in [(0., 0.46), (0.47, 1.)] {
        let half = Vec3::new(w - 0.004, t, (z1 - z0) * d - 0.002);
        block(&mut board, Vec3::new(0., 0., (z0 + z1) * d), AXES, half, dimmed(dye, rng.range([0.85, 1.05])), Dress { chip_m: 0.008, worn: 0.7 }, rng)?;
    }
    match look {
        ChestLook::Coffer => stone_of("limestone", 1.3, &mut board)?,
        ChestLook::Crate => stone_of("sawn_pine", 1.4, &mut board)?,
        _ => weather::wood().apply_scaled(&mut board, 1.1)?,
    }
    // A hole for a finger, where one sees it over the chest's front, and the pale lines nails have
    // drawn round it.
    let on = UP_M + t;
    let flat = |m: &mut Mesh, c: Vec2, r: Vec2, up: f32, color: Color| -> EngineResult<()> {
        const SIDES: usize = 12;
        let mid = m.add_point(Vec3::new(c.x, up, c.y))?;
        m.set_point_color(mid, color)?;
        let ring: Vec<PointId> = (0..SIDES)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / SIDES as f32;
                let p = m.add_point(Vec3::new(c.x + r.x * a.sin(), up, c.y + r.y * a.cos()))?;
                m.set_point_color(p, color)?;
                Ok(p)
            })
            .collect::<EngineResult<_>>()?;
        (0..SIDES).try_for_each(|i| m.add_triangle(mid, ring[i], ring[(i + 1) % SIDES]))
    };
    let pale = rgb(PALE[0], PALE[1], PALE[2]);
    for _ in 0..11 {
        let c = Vec2::new(rng.range([-0.11, 0.11]), rng.range([-0.1, 0.04]));
        flat(&mut sign, c, Vec2::new(rng.range([0.0012, 0.0028]), rng.range([0.02, 0.06])), on + 0.004, dimmed(pale, rng.range([0.26, 0.5])))?;
    }
    flat(&mut sign, Vec2::new(0., -0.03), Vec2::new(0.034, 0.026), on + 0.006, rgb(14, 11, 8))?;
    // It lifts at the front and leans on the back.
    let shut = Place::new(0., UP_M, -d);
    Ok(Find { stands: vec![], moves: Some((board, [shut, shut.with_pitch_deg(-76.)])), half: None, sign })
}

/// Words on a stone of the wall that somebody has rubbed smooth.
fn writing(paint: &Paint, words: &str, rng: &mut Rng) -> EngineResult<Find> {
    const OUT_M: f32 = 0.09;
    let half = Vec3::new(0.72, 0.3, (OUT_M + INTO_WALL_M) * 0.5);
    let mut slab = Mesh::new();
    block(&mut slab, Vec3::new(0., WRITING_UP_M, OUT_M - half.z), AXES, half, shade(paint, 0.72), Dress { chip_m: 0.05, worn: 0.9 }, rng)?;
    stone_of(&paint.set, paint.tile_m, &mut slab)?;
    // Broken over two lines where it is long.
    let middle = words.len() / 2;
    let gap = words.match_indices(' ').map(|(i, _)| i).min_by_key(|i| i.abs_diff(middle)).filter(|_| words.chars().count() > 22);
    let lines: Vec<&str> = gap.map_or(vec![words], |i| vec![&words[..i], &words[i + 1..]]);
    let mut sign = Mesh::new();
    let tall = 0.17;
    for (i, line) in lines.iter().enumerate() {
        let letters = Inscription::new(SignFont::Runic, 1.24, tall).raised(line, 0.006, dimmed(rgb(PALE[0], PALE[1], PALE[2]), 0.85))?;
        let y = WRITING_UP_M + ((lines.len() - 1) as f32 * 0.5 - i as f32) * (tall + 0.04);
        sign.append_translated(&letters, Vec3::new(0., y, OUT_M + 0.003))?;
    }
    Ok(Find { stands: vec![slab], moves: None, half: None, sign })
}

/// A wire between two pegs, with old tins on it.
fn wire(wide: f32, floor: Floor, rng: &mut Rng) -> EngineResult<Find> {
    let (mut pegs, mut sign) = (Mesh::new(), Mesh::new());
    let end = wide * 0.5 - 0.12;
    let foot = |x: f32| floor(x, 0.).clamp(-0.5, 0.5);
    for side in [-1., 1.] {
        let x = side * end;
        let top = Vec3::new(x, foot(x).max(0.) + WIRE_UP_M + 0.07, 0.);
        beam(&mut pegs, Vec3::new(x + side * 0.04, foot(x) - 0.2, 0.02), top, 0.045, dimmed(rgb(112, 86, 58), rng.range([0.8, 1.])))?;
    }
    weather::wood().apply_scaled(&mut pegs, 0.6)?;
    let at = |x: f32| {
        let t = (x / end + 1.) * 0.5;
        let hangs = 0.03 * (1. - (2. * t - 1.).powi(2));
        Vec3::new(x, foot(x).max(0.) * 0.5 + WIRE_UP_M - hangs, 0.)
    };
    let steel = rgb(206, 204, 192);
    root(&mut sign, std::array::from_fn::<_, 9, _>(|i| (at(end * (i as f32 / 4. - 1.)), 0.0035)), 0., steel)?;
    // Three tins close to one wall: they make the noise.
    for i in 0..3 {
        let x = end - 0.2 - 0.11 * i as f32;
        let tin = Shape::cylinder(at(x) - Vec3::Y * 0.06, Vec3::Y, 0.026, 0.07, 10, dimmed(rgb(150, 122, 92), rng.range([0.6, 1.])))?;
        sign.append_translated(&tin, Vec3::ZERO)?;
    }
    Ok(Find { stands: vec![pegs], moves: None, half: None, sign })
}

/// Each small find on a wall or a floor of its own, 3 m apart, shut and in the row behind open: in
/// the lining named first in `SIGHT_OF`.
pub(super) fn show(art: &mut crate::towns::landmarks::Art, at: Place, paint: &Paint) -> EngineResult<()> {
    let all = [Hides::Stone, Hides::Bottom, Hides::Writing, Hides::Tripwire];
    for (i, is) in all.into_iter().enumerate() {
        for open in [false, true] {
            let foot = at.position + Vec3::new(3. * i as f32, 0., if open { -5. } else { 0. });
            let place = Place::new(foot.x, foot.y, foot.z);
            let within = (is == Hides::Bottom).then_some(ChestLook::SeaChest);
            let secret = Secret { id: format!("shown_{is:?}"), is, within: None, at: foot.to_array(), yaw_deg: 0., wide_m: 2.6, distance_m: 5., clues: vec![], rock_m: [0.; 3], opened_by: None };
            let find = Find::make(&secret, paint, within, "Osk counts the crates twice", &|_, _| 0.)?;
            if matches!(is, Hides::Stone | Hides::Writing) {
                let mut wall = Shape::box_at((0., 1.4, -0.2), (2.7, 2.8, 0.4), shade(paint, 1.))?;
                stone_of(&paint.set, paint.tile_m, &mut wall)?;
                art.add(wall, place);
            }
            for m in find.stands {
                art.add(m, place);
            }
            if let Some(chest) = within {
                super::chests::show_one(art, chest, 3, place, true)?;
            }
            if let Some((mesh, lies)) = find.moves {
                art.add(mesh, super::leaves::hung(place, super::Motion::Slide(lies)).at(if open { 1. } else { 0. }));
            }
            if !open || is == Hides::Writing {
                art.add(find.sign, place);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::delves::false_wall::Paints;

    fn find(is: Hides, within: Option<ChestLook>) -> Find {
        let paints = Paints::load(solvane_base::repo::data()).unwrap();
        let secret = Secret { id: "f".into(), is, within: None, at: [0.; 3], yaw_deg: 0., wide_m: 3., distance_m: 5., clues: vec![], rock_m: [0.; 3], opened_by: None };
        Find::make(&secret, paints.of("natural").unwrap(), within, "Osk counts the crates twice", &|_, _| 0.).unwrap()
    }

    /// Whoever looks at it from the room sees its sign, and nothing of the wall lies before that.
    #[test]
    #[ignore = "slow: reads the paint of the walls"]
    fn every_small_find_shows_its_sign() {
        for (is, within) in [(Hides::Stone, None), (Hides::Writing, None), (Hides::Tripwire, None), (Hides::Bottom, Some(ChestLook::Crate)), (Hides::Bottom, Some(ChestLook::Coffer))] {
            let f = find(is, within);
            let (up, _) = Find::seen(is);
            let (lo, hi) = f.sign.bounds().unwrap();
            assert!((lo.y..=hi.y + 0.05).contains(&up), "{is:?}: a click at {up} for a sign from {lo} to {hi}");
            if matches!(is, Hides::Stone | Hides::Writing) {
                let front = f.stands.iter().filter_map(Mesh::bounds).map(|(_, hi)| hi.z).fold(0., f32::max);
                assert!(hi.z >= front - 0.002, "{is:?}: its sign at {} lies in its stone at {front}", hi.z);
            }
        }
    }
}
