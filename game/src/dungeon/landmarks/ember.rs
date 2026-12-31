//! Emberweb Rift: a crack of melt down the middle of a tall cleft, broken
//! basalt at its walls, grey silk slung over it, and red silk where the queen
//! sits: her funnel hangs from the kiln's roof down to what it was wound on.
use super::super::delves::fissure;
use super::hewn::{axes, column};
use super::wild::{across, cocoon, egg, red_silk, silk, web};
use super::works::{roof_over, Works};
use super::*;
use solvane_areas::noise::Rng;

fn basalt() -> [Color; 2] {
    [rgb(236, 214, 204), rgb(196, 172, 164)]
}
/// What the melt throws on the walls.
fn heat() -> Color {
    rgb(255, 116, 48)
}

/// The stone of the walls, seen face on.
pub(super) const STONE: &str = "basalt_face";
/// The melt in a seam, half as wide as it lies open.
const SEAM_M: f32 = 0.27;
/// Metres of a plate of crust on it, how much lies open between them, and how
/// brightly it shines: a little more than a vent that sleeps.
const SKIN: [f32; 3] = [0.55, 0., 0.7];
const GLOW: f32 = 3.2;
const LAMP_EVERY_M: f32 = 6.5;

/// The seams, each in the metres of a room: (room, points across and along).
const SEAMS: [(&str, &[[f32; 2]]); 5] = [
    ("rift", &[[0.6, -23.], [-0.9, -14.], [0.9, -6.], [0.2, 4.], [-0.7, 10.], [0.6, 16.], [-0.3, 22.], [0.4, 28.]]),
    ("rift", &[[0.9, -6.], [3.2, -3.5], [4.6, 0.5]]),
    ("rift", &[[-0.7, 10.], [-3.6, 8.2], [-5., 4.6]]),
    ("kiln", &[[10., -2.8], [6.4, -4.6], [3.6, -7.], [-0.5, -5.4], [-4.6, -6.2], [-8.4, -3.6]]),
    ("larder", &[[-3.8, 2.6], [-1.4, 3.4], [1.2, 2.2], [3.6, 3.6]]),
];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    for (id, line) in SEAMS {
        crack(&mut k, id, line)?;
    }
    for (id, n) in [("porch", 9), ("loom", 7), ("rift", 34), ("larder", 9), ("kiln", 20)] {
        broken_columns(&mut k, id, n, basalt())?;
    }
    cleft_silk(&mut k)?;
    larder(&mut k)?;
    funnel(&mut k)?;
    Ok(k.art)
}

fn crack(k: &mut Works, id: &str, line: &[[f32; 2]]) -> EngineResult<()> {
    let w = k.w;
    let room = k.room(id)?;
    let at = room.place().to_matrix();
    let line: Vec<Vec3> = line.iter().map(|p| at.transform_point3(Vec3::new(p[0], 0., p[1]))).collect();
    // A vent has a star of cracks of its own: the seam runs up to it.
    let keep: Vec<(Vec3, f32)> = (w.fittings.hazards.iter())
        .map(|h| (Vec3::from_array(h.center), h.radius_m * 0.72))
        .collect();
    let floor = |x: f32, z: f32| w.drawn_floor(x, room.mid.y, z).filter(|y| (y - room.mid.y).abs() < 0.5);
    let [melt, mut slabs] = fissure::seam(&line, SEAM_M, &keep, &floor, &mut k.rng)?;
    let place = Place::new(line[0].x, line[0].y, line[0].z);
    super::hewn::stone_of(STONE, 1.4, &mut slabs)?;
    k.show(slabs, vec![place]);
    let material = crate::volcano::skin("ember seam", GLOW, SKIN);
    k.art.live.push(Live { mesh: melt.prepare(), at: place, name: "ember seam", material });
    let mut due = LAMP_EVERY_M * 0.5;
    for ends in line.windows(2) {
        let long = ends[0].distance(ends[1]);
        while due < long {
            let p = ends[0].lerp(ends[1], due / long);
            k.light(Lamp::point(p + Y * 0.9, heat(), 2.6, 11.).shadows(false));
            due += LAMP_EVERY_M;
        }
        due -= long;
    }
    Ok(())
}

/// Columns that came off the walls: they stand in ranks at their feet,
/// highest at the back, one or two fallen before them.
pub(super) fn broken_columns(k: &mut Works, id: &str, n: usize, basalt: [Color; 2]) -> EngineResult<()> {
    let room = k.room(id)?;
    let taken: Vec<Vec3> = {
        let back = room.place().to_matrix().inverse();
        k.w.fittings.fixtures.iter().map(|f| back.transform_point3(Vec3::from_array(f.at))).collect()
    };
    let mut m = Casting::default();
    for foot in k.feet(&room, n, 0.35, 3.1) {
        if taken.iter().any(|p| p.distance(foot.at) < 3.2) {
            continue;
        }
        let side = foot.out.cross(Y);
        let yaw = flat::yaw_of(foot.out);
        for i in 0..6 {
            let (row, col) = (i / 3, i % 3);
            let r = k.rng.range([0.26, 0.42]);
            let p = foot.at + side * (col as f32 - 1. + 0.5 * row as f32) * 0.78 + foot.out * (row as f32 * 0.66 - 0.1) - Y * 0.3;
            let high = k.rng.range([1.3, 3.2]) * if row == 0 { 1. } else { 0.42 } + 0.3;
            let lean = k.rng.range([-0.1, 0.04]);
            let [x, _, z] = axes(yaw + k.rng.range([-9., 9.]));
            let up = (Y + foot.out * lean).normalize();
            let z = (z - up * z.dot(up)).normalize();
            column(&mut m.stone, p, [x, up, z], [r, high], basalt[(i + col) % 2], &mut k.rng)?;
            m.stops.push((p + up * high * 0.45, Vec3::new(r * 0.95, high * 0.45, r * 0.95)));
        }
        if k.rng.chance(0.4) {
            let r = k.rng.range([0.2, 0.32]);
            let along = (side + foot.out * k.rng.range([-0.4, 0.4])).normalize();
            let p = foot.at + foot.out * 1.5 - along * 0.8 + Y * r * 0.75;
            let across = along.cross(Y).normalize();
            column(&mut m.stone, p, [across, along, across.cross(along)], [r, k.rng.range([1.2, 1.9])], basalt[1], &mut k.rng)?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// A thread through `path`, in the colour of its silk.
fn thread<const N: usize>(m: &mut Mesh, path: [Vec3; N], r: f32, color: Color) -> EngineResult<()> {
    let end = (N - 1) as f32;
    let mut i = 0.;
    let path = path.map(|p| {
        // Thickest where it is made fast.
        let hold = (2. * i / end - 1.).abs();
        i += 1.;
        (p, r * (0.7 + 0.6 * hold * hold))
    });
    root(m, path, 0., color)
}

/// Old silk slung between two walls: threads side by side from `a` to `b`
/// (each the two ends of an edge), hanging `slack` low, tied to each other and
/// torn, with shreds that trail from it.
/// Gives back a spot of its middle thread, for what hangs from it.
fn hammock(m: &mut Mesh, a: [Vec3; 2], b: [Vec3; 2], slack: f32, color: Color, rng: &mut Rng) -> EngineResult<Vec3> {
    const THREADS: usize = 27;
    const TIES: usize = 11;
    let mut spots = [[Vec3::ZERO; TIES]; THREADS];
    for (i, line) in spots.iter_mut().enumerate() {
        let t = i as f32 / (THREADS - 1) as f32;
        // Drawn together in the middle, as cloth is that hangs by its corners.
        let low = slack * rng.range([0.72, 1.2]);
        let (p, q) = (a[0].lerp(a[1], t), b[0].lerp(b[1], t));
        let mid = (a[0] + a[1] + b[0] + b[1]) * 0.25;
        for (j, spot) in line.iter_mut().enumerate() {
            let s = j as f32 / (TIES - 1) as f32;
            let sag = 4. * s * (1. - s);
            let on = p.lerp(q, s);
            *spot = on.lerp(Vec3::new(on.x, on.y, on.z + (mid.z - on.z) * 0.4), sag) - Y * low * sag;
        }
        thread(m, *line, if i % 9 == 0 { 0.017 } else { 0.008 }, color)?;
    }
    for i in 1..THREADS {
        for j in 1..TIES - 1 {
            if rng.chance(0.3) {
                continue;
            }
            let (p, q) = (spots[i - 1][j], spots[i][j + rng.chance(0.3) as usize]);
            thread(m, [p, p.lerp(q, 0.5) - Y * 0.05, q], 0.006, color)?;
        }
        if i % 3 == 1 {
            let p = spots[i][rng.count([2, TIES as u32 - 3]) as usize];
            let long = rng.range([0.8, 2.6]);
            let drift = Vec3::new(rng.range([-0.3, 0.3]), 0., rng.range([-0.3, 0.3]));
            thread(m, [p, p - Y * long * 0.5 + drift * 0.4, p - Y * long + drift], 0.008, color)?;
        }
    }
    Ok(spots[THREADS / 2][rng.count([4, 6]) as usize])
}

/// The silk over the cleft: hammocks one above the other from wall to wall,
/// a round web between them, and what was caught.
fn cleft_silk(k: &mut Works) -> EngineResult<()> {
    let room = k.room("rift")?;
    let mut part = Mesh::new();
    for (i, along) in [-21., -14.5, -7., 0.5, 7.5, 14., 20.5].into_iter().enumerate() {
        let up = [9.6, 13.2, 11.2][i % 3];
        let edge = |z: f32, y: f32| across(&room, y, Z * z, 90.);
        let wide = k.rng.range([1.8, 3.4]);
        let (Some([a0, b0]), Some([a1, b1])) = (edge(along - wide, up), edge(along + wide, up + k.rng.range([-0.9, 0.9]))) else { continue };
        let slack = a0.distance(b0) * k.rng.range([0.13, 0.24]);
        let hook = hammock(&mut part, [a0, a1], [b0, b1], slack, silk(), &mut k.rng)?;
        if i % 2 == 1 {
            let c = a0.lerp(b0, 0.5) + Y * 3.4;
            let size = (a0.distance(b0) * 0.36).min(3.2);
            web(&mut part, c, [X * size, (Y + Z * 0.2).normalize() * size * 0.85], 1.2, 0.2, &mut k.rng)?;
            // Its own lines on to the walls, wherever they are.
            for (x, y) in [(1f32, 0.4), (1., -0.25), (-1., 0.45), (-1., -0.2), (0.25, 1.), (-0.3, 1.)] {
                let look = Vec3::new(x, y, 0.).normalize();
                if let Some(hit) = room.wall(c, look, 22.) {
                    thread(&mut part, [c, c.lerp(hit, 0.5) - Y * 0.1, hit + look * 0.4], 0.016, silk())?;
                }
            }
        } else {
            let from = hook;
            let long = k.rng.range([1.3, 2.1]);
            // Over the heads of those on the floor.
            thread(&mut part, [from, from - Y * 0.5, from - Y * 1.2], 0.03, silk())?;
            cocoon(&mut part, from - Y, from.y - long - 1.6, long, long * 0.25, &mut k.rng)?;
        }
    }
    // Grey rags down the ledge's lip, where it is climbed.
    for i in 0..26 {
        let z = -24. + 48. * (i as f32 + k.rng.f32()) / 26.;
        let side = if i % 2 == 0 { X } else { -X };
        let Some(hit) = room.wall(Vec3::new(0., 5., z), side, 14.) else { continue };
        let long = k.rng.range([0.9, 2.6]);
        for j in 0..4 {
            let p = hit - side * 0.05 + Z * (j as f32 * 0.16 - 0.24) + Y * k.rng.range([0., 0.5]);
            thread(&mut part, [p + side * 0.3, p - side * 0.1 - Y * long * 0.5, p - side * 0.05 - Y * long * k.rng.range([0.7, 1.])], 0.011, silk())?;
        }
    }
    super::finish::cloth()?.apply_triplanar(&mut part)?;
    k.show(part, vec![room.place()]);
    Ok(())
}

/// What the brood is fed on, hung where it is warm, and the shells of those
/// that have hatched.
fn larder(k: &mut Works) -> EngineResult<()> {
    let room = k.room("larder")?;
    let mut part = Mesh::new();
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let r = room.size.x * 0.62 * ((i as f32 + 0.6) / 9.).sqrt();
        let p = Vec3::new(a.sin() * r, 0., a.cos() * r);
        let roof = roof_over(&room, p.x, p.z);
        let long = k.rng.range([1.2, 2.]);
        let foot = k.rng.range([2.5, 3.4]);
        if roof - long < foot + 0.4 {
            continue;
        }
        cocoon(&mut part, p + Y * (roof + 0.1), foot, long, long * 0.25, &mut k.rng)?;
    }
    super::finish::cloth()?.apply_triplanar(&mut part)?;
    k.show(part, vec![room.place()]);
    for (id, n) in [("larder", 7), ("kiln", 11), ("rift", 13)] {
        let room = k.room(id)?;
        let mut shells = Mesh::new();
        for foot in k.feet(&room, n, 1.5, 2.6) {
            for _ in 0..k.rng.count([2, 5]) {
                let off = Vec3::new(k.rng.range([-0.7, 0.7]), 0., k.rng.range([-0.7, 0.7]));
                if let Some(p) = room.floor(foot.at + off) {
                    egg(&mut shells, p - Y * 0.04, k.rng.range([0.34, 0.56]), true, rgb(226, 160, 96))?;
                }
            }
        }
        super::finish::cloth()?.apply_triplanar(&mut shells)?;
        k.show(shells, vec![room.place()]);
    }
    Ok(())
}

/// The queen's funnel: wide as the kiln's roof at the top, its throat at the
/// back wall, over the trunk.
fn funnel(k: &mut Works) -> EngineResult<()> {
    const SPOKES: usize = 62;
    const RINGS: usize = 19;
    let room = k.room("kiln")?;
    let mut part = Mesh::new();
    let turns: Vec<f32> = (0..SPOKES).map(|i| TAU * (i as f32 + k.rng.range([-0.3, 0.3])) / SPOKES as f32).collect();
    // The line down its middle, and how wide it is there: 0 at the rim.
    let middle = |t: f32| Vec3::new(-3.4, 11.2, 0.4).lerp(Vec3::new(-9.8, 2.5, 1.6), t) - Y * 1.6 * (PI * t).sin();
    let radius = |t: f32| 0.55 + 5.4 * (1. - t).powf(1.9);
    let spot = |i: usize, t: f32, stretch: f32| {
        let look = Vec3::new(turns[i % SPOKES].sin(), 0., turns[i % SPOKES].cos());
        let c = middle(t);
        let r = radius(t) * stretch;
        let free = room.wall(c, look, r + 1.).map_or(r, |hit| (hit - c).dot(look) - 0.12);
        c + look * r.min(free).max(0.2)
    };
    let stretch: Vec<f32> = (0..SPOKES).map(|_| k.rng.range([0.93, 1.07])).collect();
    let knot = |i: usize, ring: usize| spot(i, ring as f32 / RINGS as f32, stretch[i % SPOKES]);
    for i in 0..SPOKES {
        let path: [Vec3; RINGS + 1] = std::array::from_fn(|j| knot(i, j));
        thread(&mut part, path, if i % 5 == 0 { 0.028 } else { 0.014 }, red_silk())?;
        // Made fast to the rock over its rim.
        let look = (path[0] - middle(0.)).with_y(0.).normalize_or(X) + Y * k.rng.range([0.25, 0.9]);
        if let Some(hit) = room.wall(path[0], look.normalize(), 14.) {
            let end = hit + look.normalize() * 0.3;
            thread(&mut part, [path[0], path[0].lerp(end, 0.5) - Y * 0.15, end], 0.022, red_silk())?;
        }
    }
    // Round and round from spoke to spoke, tied where they cross.
    for ring in 0..RINGS {
        for i in 0..SPOKES {
            if k.rng.chance(0.14) {
                continue;
            }
            let (p, q) = (knot(i, ring), knot(i + 1, ring + k.rng.chance(0.25) as usize));
            let sag = (middle(ring as f32 / RINGS as f32) - p).with_y(0.) * 0.03;
            thread(&mut part, [p, p.lerp(q, 0.5) + sag - Y * 0.05, q], 0.011, red_silk())?;
        }
    }
    // Red lines from the funnel across to the other walls.
    for deg in [70f32, 98., 128., 20., 160.] {
        let look = Vec3::new(deg.to_radians().sin(), -0.12, deg.to_radians().cos()).normalize();
        let near = |i: &usize| (turns[*i].sin() * look.x + turns[*i].cos() * look.z) as f64;
        let Some(spoke) = (0..SPOKES).max_by(|a, b| near(a).total_cmp(&near(b))) else { continue };
        let from = knot(spoke, 2);
        if let Some(hit) = room.wall(from, look, 30.) {
            for s in [-0.35, 0., 0.4] {
                let end = hit + Y * s * 2. + look * 0.3;
                thread(&mut part, [from, from.lerp(end, 0.35) - Y * 0.8, from.lerp(end, 0.7) - Y * 0.7, end], 0.02, red_silk())?;
            }
        }
    }
    super::finish::cloth()?.apply_triplanar(&mut part)?;
    k.show(part, vec![room.place()]);
    let lit = room.place().to_matrix();
    k.light(Lamp::point(lit.transform_point3(middle(0.45)), rgb(255, 74, 40), 5., 13.).shadows(false));
    k.light(Lamp::point(lit.transform_point3(Vec3::new(4., 5., 2.)), heat(), 3., 16.));
    Ok(())
}
