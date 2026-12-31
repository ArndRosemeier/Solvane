//! Greybough Deep: an old she-bear and her young under a tree that died standing.
//! Its roots straddle the way in, the claws of every size of bear have been at
//! them, and inside they hold the roof up round the place where she sleeps.
//! Behind it lie the two places nobody was meant to find: a honey thief's camp,
//! and the seat where somebody once crowned the winter.
use super::briarjaw::{barked, bed, bent, hanging, pillar, soft, tuft};
use super::forms::{dimmed, lathe, skinned};
use super::room::Room;
use super::works::{foot_along, roof_over, Works};
use super::*;

/// Dead wood, and the same where bears have sharpened their claws on it.
const BARK: fn() -> Color = || rgb(196, 188, 174);
const BARE: fn() -> Color = || rgb(214, 196, 166);
fn heather() -> Color {
    rgb(146, 92, 142)
}
/// Trodden earth, and wood where a claw went in.
fn mud() -> Color {
    rgb(66, 54, 44)
}
fn gouged() -> Color {
    rgb(116, 80, 50)
}

/// Roots that carry the roof: the room and where in it, in shares of its half
/// width and depth. Round the sleeper, off the ways past her.
const ROOTS: [(&str, [f32; 2], f32); 8] = [
    ("room_3", [-0.62, -0.5], 1.5),
    ("room_3", [-0.66, 0.46], 1.35),
    ("room_3", [-0.2, 0.72], 1.2),
    ("room_3", [0.46, 0.58], 1.3),
    ("room_3", [-0.2, -0.74], 1.15),
    ("room_0", [-0.48, 0.28], 0.8),
    ("room_1", [-0.6, 0.5], 0.8),
    ("room_1", [0.1, -0.62], 0.75),
];
/// How many beds a room has, and how large they are.
const BEDS: [(&str, usize, f32); 3] = [("room_0", 5, 1.1), ("room_1", 9, 1.35), ("room_3", 11, 1.3)];
/// How far over the ground the claws of one of each age reach, and how broad its paw is.
const REACH: [(f32, f32); 3] = [(1.3, 0.16), (2.3, 0.26), (4.3, 0.5)];

pub(super) fn prepare(mut k: Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<Art> {
    k.bleached = true;
    tree(&mut k, land)?;
    for (id, at, thick) in ROOTS {
        let room = k.room(id)?;
        pillar(&mut k, &room, Vec3::new(at[0] * room.size.x, 0., at[1] * room.size.z), thick, [BARK(), BARE()])?;
    }
    for (id, n, size) in BEDS {
        beds(&mut k, id, n, size)?;
    }
    for id in ["room_0", "room_1", "room_3", "honey_cleft", "thiefs_camp"] {
        hanging(&mut k, id, BARK())?;
    }
    scratching_floor(&mut k)?;
    her_bed(&mut k)?;
    combs(&mut k)?;
    seats(&mut k)?;
    daylight(&mut k)?;
    Ok(k.art)
}

/// Five furrows down a round post, from `top` over its foot, as broad as a paw.
fn clawed(m: &mut Mesh, foot: Vec3, r: f32, out: Vec3, [top, broad]: [f32; 2], k: &mut Works) -> EngineResult<()> {
    let side = out.cross(Y);
    let lean = k.rng.range([-0.25, 0.25]);
    for i in 0..5 {
        let across = (i as f32 / 4. - 0.5) * broad;
        let long = broad * k.rng.range([1.7, 2.6]);
        let on = |across: f32, y: f32| {
            let turn = (across / r).clamp(-1.2, 1.2);
            foot + (out * turn.cos() + side * turn.sin()) * r + Y * y
        };
        let deep = 0.012 + broad * 0.05;
        // It bites, digs and lets go.
        let (from, to) = (on(across, top - k.rng.range([0., 0.12])), on(across + lean * long, top - long));
        root(m, [(from, deep * 0.35), (from.lerp(to, 0.3), deep), (from.lerp(to, 0.7), deep * 0.8), (to, deep * 0.12)], 0., gouged())?;
    }
    Ok(())
}

/// A bare post that a whole family has stood up against.
fn scratching_post(k: &mut Works, m: &mut Casting, foot: Vec3, r: f32, high: f32, out: Vec3) -> EngineResult<()> {
    let sway = Vec3::new(k.rng.range([-0.12, 0.12]), 0., k.rng.range([-0.12, 0.12]));
    let at = |t: f32| foot + Y * (high * t);
    root(&mut m.bronze, [(at(0.) - Y * 0.7, r * 1.35), (at(0.12), r), (at(0.5), r), (at(0.85), r), (at(1.) + sway, r * 0.9)], 0.1, BARE())?;
    let side = out.cross(Y);
    for (reach, broad) in REACH.into_iter().filter(|(reach, _)| *reach < high - 0.2) {
        for _ in 0..3 {
            let turn = k.rng.range([-0.7, 0.7]);
            let face = out * turn.cos() + side * turn.sin();
            let top = reach * k.rng.range([0.82, 1.06]);
            clawed(&mut m.lens, foot, r * 1.02, face, [top, broad], k)?;
        }
    }
    m.stops.push((foot + Y * high * 0.5, Vec3::new(r * 0.8, high * 0.5, r * 0.8)));
    Ok(())
}

/// A pad, five toes and five claws trodden into soft earth, `size` across, on
/// ground that looks along `up`: level pads on a slope stood out of it like slabs.
/// They have no side to speak of: one of 3 cm caught the light, and the tracks
/// lay on the earth like biscuits.
fn print(m: &mut Mesh, at: Vec3, [ahead, up]: [Vec3; 2], size: f32) -> EngineResult<()> {
    let ahead = (ahead - up * ahead.dot(up)).normalize();
    let side = up.cross(ahead);
    let mut pad = |p: Vec3, r: f32, high: f32| {
        let profile = [(-0.003, r, 0.), (high, r * 0.96, 0.), (high + 0.002, r * 0.6, 0.)];
        lathe(m, p, [up, ahead], &profile, 12, |_| mud())
    };
    for (i, off) in [-0.26f32, 0., 0.26].into_iter().enumerate() {
        pad(at + side * off * size - ahead * off.abs() * 0.35 * size, size * 0.24, 0.004 + 0.002 * i as f32)?;
    }
    for i in 0..5 {
        let a = (i as f32 - 2.) * 0.42;
        let toe = at + (ahead * a.cos() + side * a.sin()) * size * 0.52;
        pad(toe, size * 0.1, 0.01)?;
        let claw = toe + ahead * size * 0.2;
        pad(claw, size * 0.032, 0.009)?;
    }
    Ok(())
}

/// The tracks of one walking from `from` to `to`, where the ground is level enough.
pub(super) fn tracks(m: &mut Mesh, [from, to]: [Vec3; 2], size: f32, ground: impl Fn(Vec3) -> Option<Vec3>) -> EngineResult<()> {
    let run = (to - from).with_y(0.);
    let ahead = run.normalize();
    let side = Y.cross(ahead);
    let stride = size * 1.7;
    for i in 0..(run.length() / stride) as usize {
        let left = if i % 2 == 0 { 1. } else { -1. };
        let p = from + ahead * stride * i as f32 + side * left * size * 0.55;
        let level = |d: Vec3| ground(p + d).map(|q| q.y);
        let half = size * 0.5;
        let (Some(at), Some(a), Some(b)) = (ground(p), level(ahead * half), level(-ahead * half)) else { continue };
        let (Some(c), Some(d)) = (level(side * half), level(-side * half)) else { continue };
        if (a - b).abs().max((c - d).abs()) < 0.12 {
            let up = (Y * size - ahead * (a - b) - side * (c - d)).normalize();
            print(m, at, [(ahead + side * left * 0.12).normalize(), up], size)?;
        }
    }
    Ok(())
}

/// The tree over the way in: dead for longer than anybody has a name for, and
/// its roots down on both sides of the hole.
fn tree(k: &mut Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
    let Some(mouth) = k.w.mouths().next().map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw())) else { return Ok(()) };
    let half = 4.25;
    let to_world = mouth.to_matrix();
    let ground = |x: f32, z: f32| {
        let p = to_world.transform_point3(Vec3::new(x, 0., z));
        land(p.x, p.z) - mouth.position.y
    };
    const FAR: f32 = 13.5;
    let foot = (0..8).map(|i| Vec2::from_angle(i as f32 * TAU / 8.) * 2.2).map(|d| ground(d.x, FAR + d.y)).fold(f32::INFINITY, f32::min);
    let base = Vec3::new(0., foot, FAR);
    let mut m = Casting::default();
    let high = 17.;
    // A trunk of a dozen strands grown together, snapped off at the top.
    const N: usize = 9;
    for j in 0..12 {
        let turn = TAU * j as f32 / 12. + k.rng.range([-0.12, 0.12]);
        let r = k.rng.range([0.72, 1.]);
        let top = high * k.rng.range([0.8, 1.08]);
        let wound = k.rng.range([0.5, 0.9]);
        let path: [(Vec3, f32); N] = std::array::from_fn(|i| {
            let t = i as f32 / (N - 1) as f32;
            let out = 1.75 * (1. - 0.5 * t) + 1.7 * (1. - t).powi(5);
            let a = turn + wound * t;
            let at = base + Vec3::new(a.sin() * out + 1.1 * t * t, (top + 0.4) * t, a.cos() * out);
            // Its foot is in the ground, wherever that is under it.
            let down = if i == 0 { (at.y - ground(at.x, at.z)).max(0.) + 1.8 } else { 0. };
            (at - Y * down, r * (1.05 - 0.72 * t))
        });
        root(&mut m.enamel, path, 0.8, dimmed(BARK(), k.rng.range([0.7, 1.05])))?;
    }
    m.stops.push((base + Y * 5., Vec3::new(2., 7., 2.)));
    boughs(k, &mut m, base, high)?;
    // Down over the lip on both sides, thick as a bear, and into the yard.
    for i in 0..12 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let wide = half + 0.7 + 1.05 * (i / 2) as f32 + k.rng.range([-0.1, 0.25]);
        let r = k.rng.range([0.3, 0.62]) * if i < 4 { 1. } else { 0.7 };
        let lip = ground(side * wide * 0.7, 6.).max(6.);
        // The bank comes forward on both sides, and they with it.
        let z = 1.2 - 0.75 * (i / 2) as f32;
        let mut path = [
            (base + Vec3::new(side * 1.3, 0.6, -1.2), r * 1.5),
            (Vec3::new(side * wide * 0.62, (lip + foot) * 0.5 + 0.5, 8.6), r * 1.3),
            (Vec3::new(side * wide * 0.82, lip + 0.25, 5.4), r * 1.15),
            (Vec3::new(side * (wide + 0.2), 4.4, z + 1.2), r),
            (Vec3::new(side * (wide + 0.5), 1.6, z), r * 0.9),
            (Vec3::new(side * (wide + 1.1), -1.6, z - 1.3), r * 0.55),
        ];
        // The first four stand free beside the hole, the rest crawl down the bank.
        for (p, r) in path[1..5].iter_mut().filter(|_| i >= 4) {
            p.y = ground(p.x, p.z) + *r * 0.35;
        }
        root(&mut m.enamel, bent(path), 0.8, dimmed(BARK(), k.rng.range([0.66, 1.05])))?;
        if i < 4 {
            m.stops.push((Vec3::new(side * (wide + 0.4), 1.6, z), Vec3::new(r, 1.8, r)));
        }
    }
    // Thin ones across the top, over any rider's head.
    for _ in 0..26 {
        let x = k.rng.range([-0.8, 0.8]) * half;
        let long = k.rng.range([0.7, 2.]);
        // Out of the rock over the way, where there is some under the turf.
        let z = k.rng.range([3., 10.]);
        let rock = |y: &f32| k.w.open(to_world.transform_point3(Vec3::new(x, *y, z)).to_array()) <= 0.;
        let Some(roof) = (16..48).map(|i| i as f32 * 0.25).find(rock).filter(|y| ground(x, z) > y + 0.6) else { continue };
        let top = Vec3::new(x, roof + 0.35, z);
        let sway = Vec3::new(k.rng.range([-0.4, 0.4]), 0., k.rng.range([-0.3, 0.3]));
        root(&mut m.enamel, [(top, 0.09), (top - Y * long * 0.6 + sway, 0.06), (top - Y * (0.5 + long) + sway * 0.4, 0.012)], 0.4, dimmed(BARK(), 0.75))?;
    }
    let grown = barked(&mut m.enamel)?;
    k.show(grown, vec![mouth]);
    scratching_post(k, &mut m, Vec3::new(-half + 0.35, 0., -0.8), 0.36, 5.4, Vec3::new(0.5, 0., -0.86))?;
    let w = k.w;
    let inverse = to_world.inverse();
    let floor = |p: Vec3| {
        let v = to_world.transform_point3(p);
        w.drawn_floor(v.x, mouth.position.y + 0.3, v.z).map(|y| inverse.transform_point3(v.with_y(y)))
    };
    tracks(&mut m.lens, [Vec3::new(1.4, 0., -3.6), Vec3::new(0.4, 0., 9.)], 0.62, floor)?;
    tracks(&mut m.lens, [Vec3::new(-1.3, 0., -3.), Vec3::new(-0.9, 0., 9.)], 0.24, floor)?;
    worn(&mut m.bronze)?;
    bare(k, &mut m, mouth);
    k.lay(m, vec![mouth])
}

/// Bare boughs, most of them broken.
fn boughs(k: &mut Works, m: &mut Casting, base: Vec3, high: f32) -> EngineResult<()> {
    for i in 0..11 {
        let turn = i as f32 * 2.4 + k.rng.range([-0.3, 0.3]);
        let out = Vec3::new(turn.sin(), 0., turn.cos());
        let at = k.rng.range([0.42, 0.95]);
        let long = k.rng.range([3., 8.5]) * (1.25 - at * 0.6);
        let r = 0.42 * (1.2 - at) + 0.12;
        let from = base + Y * high * at + X * 1.1 * at * at + out * 0.6;
        let droop = k.rng.range([-0.1, 0.5]);
        let turned_by = out.cross(Y) * k.rng.range([-0.35, 0.35]);
        let p = |t: f32| from + (out + turned_by * t) * long * t + Y * long * (droop * t + 0.25 * (t * 7.).sin() * 0.3);
        let path = [(p(0.), r * 1.3), (p(0.25), r), (p(0.5), r * 0.72), (p(0.78), r * 0.45), (p(1.), r * 0.12)];
        root(&mut m.enamel, path, 0.6, dimmed(BARK(), k.rng.range([0.7, 1.05])))?;
        // From the points the bough is sure to go through.
        for (q, _) in &path[1..4] {
            let q = *q;
            let twig = (out * 0.5 + turned_by.normalize_or(X) * k.rng.range([-1., 1.]) + Y * k.rng.range([0.1, 0.9])).normalize() * long * 0.28;
            root(&mut m.enamel, [(q, r * 0.35), (q + twig * 0.5 + Y * 0.1, r * 0.22), (q + twig, 0.015)], 0.4, dimmed(BARK(), 0.85))?;
        }
    }
    Ok(())
}

/// What keeps the colour it was made in: wood without its bark, and what claws and paws left.
fn bare(k: &mut Works, m: &mut Casting, at: Place) {
    for mesh in [&mut m.bronze, &mut m.lens] {
        k.show(std::mem::take(mesh), vec![at]);
    }
}

/// Wood without its bark.
fn worn(m: &mut Mesh) -> EngineResult<()> {
    if m.face_count() > 0 {
        super::finish::old_bone()?.apply_scaled(m, 0.9)?;
    }
    Ok(())
}

fn beds(k: &mut Works, id: &str, n: usize, size: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    for (i, foot) in k.feet(&room, n, 1.9 * size, 3.4).into_iter().enumerate() {
        let s = size * k.rng.range([0.85, 1.1]);
        bed(&mut m, foot.at, s, 0x6eab ^ (i as u64) << 3 ^ n as u64, [rgb(150, 166, 158), rgb(126, 114, 78), rgb(84, 78, 56)], k)?;
    }
    soft(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// The first room: posts with the marks of three ages of bear, and the prints
/// of the oldest going on into the dark.
fn scratching_floor(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_0")?;
    let mut m = Casting::default();
    let mut stood = 0;
    for foot in k.feet(&room, 9, 0.95, 3.6) {
        let high = roof_over(&room, foot.at.x, foot.at.z) + 0.6;
        if high > 3. && stood < 4 {
            let r = k.rng.range([0.26, 0.4]);
            scratching_post(k, &mut m, foot.at, r, high, foot.out)?;
            stood += 1;
        }
    }
    let local = room.place().to_matrix().inverse();
    let [from, to] = [[-524., -1784.], [-539., -1774.6]].map(|[x, z]| local.transform_point3(Vec3::new(x, room.mid.y, z)));
    tracks(&mut m.lens, [from, to], 0.62, |p| room.floor(p))?;
    worn(&mut m.bronze)?;
    bare(k, &mut m, room.place());
    k.lay(m, vec![room.place()])
}

/// Where she lies: a hollow as wide as a cottage, and heather that has seeded
/// itself from her back all round it.
fn her_bed(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let place = room.place();
    let mut m = Casting::default();
    let at = Vec3::new(-5.5, 0., 1.);
    let rim: [(Vec3, f32); 14] = std::array::from_fn(|i| {
        let a = 0.5 + TAU * 0.8 * i as f32 / 13.;
        let r = 4.3 + 0.35 * (a * 3.).sin();
        (at + Vec3::new(a.sin() * r, 0.02, a.cos() * r * 0.85), if i == 0 || i == 13 { 0.05 } else { 0.16 + 0.05 * (a * 5.).sin() })
    });
    root(&mut m.stone, rim, 0.35, rgb(168, 180, 178))?;
    let mut on = Mesh::new();
    for i in 0..90 {
        let a = i as f32 * 2.4;
        let r = 3.4 + 4.6 * (i as f32 / 90.).sqrt();
        let p = at + Vec3::new(a.sin() * r, 0., a.cos() * r * 0.85);
        let Some(p) = room.floor(p).filter(|p| room.air(*p + Y * 0.8) > 0.5) else { continue };
        sprig(&mut on, p, k.rng.range([0.22, 0.46]), k)?;
    }
    k.show(on, vec![place]);
    for i in 0..5 {
        let a = 1. + i as f32 * 1.1;
        let from = at + Vec3::new(a.sin(), 0., a.cos()) * 4.6;
        let round = Vec3::new(a.cos(), 0., -a.sin());
        tracks(&mut m.lens, [from, from + round * 4.], 0.62, |p| room.floor(p))?;
    }
    bare(k, &mut m, place);
    soft(&mut m.cloth)?;
    k.lay(m, vec![place])
}

/// A sprig of heather, `h` tall: thin stalks with their bells along the upper half.
fn sprig(m: &mut Mesh, foot: Vec3, h: f32, k: &mut Works) -> EngineResult<()> {
    for _ in 0..11 {
        let a = k.rng.f32() * TAU;
        let out = Vec3::new(a.sin(), 0., a.cos()) * h * k.rng.range([0.25, 0.7]);
        let tip = foot + out + Y * h * k.rng.range([0.7, 1.05]);
        let mid = foot + out * 0.4 + Y * h * 0.55;
        root(m, [(foot - Y * 0.05, 0.012), (mid, 0.01), (tip, 0.004)], 0., rgb(88, 92, 58))?;
        for j in 0..5 {
            let p = mid.lerp(tip, j as f32 / 4.);
            let bell = dimmed(heather(), k.rng.range([0.75, 1.2]));
            root(m, [(p, 0.012), (p + Y * 0.03 + out * 0.05, 0.018), (p + Y * 0.055, 0.006)], 0., bell)?;
        }
    }
    Ok(())
}

/// One tongue of comb: a flat slab that hangs from `top` and is thickest there.
fn tongue(m: &mut Mesh, top: Vec3, [wide, long, thick]: [f32; 3], out: Vec3, color: Color) -> EngineResult<()> {
    const RINGS: usize = 9;
    const SIDES: usize = 14;
    let side = out.cross(Y);
    skinned(m, [RINGS, SIDES], |i| dimmed(color, 0.92 + 0.12 * (i as f32 * 1.7).sin()), |i, j| {
        // From its tip up to where it hangs.
        let t = 1. - i as f32 / (RINGS - 1) as f32;
        let w = wide * (1. - t * t).max(0.02).sqrt() * (0.86 + 0.14 * (t * 9.).sin());
        let a = TAU * j as f32 / SIDES as f32;
        top - Y * long * t + side * (a.cos() * w) + out * (-a.sin() * thick * (1. - 0.5 * t))
    })
}

/// The honey cleft: combs as tall as a man, one behind the other up both walls,
/// licked down to the wood as high as a bear can reach.
fn combs(k: &mut Works) -> EngineResult<()> {
    let room = k.room("honey_cleft")?;
    let mut wax = Mesh::new();
    let mut spilt = Mesh::new();
    for row in 0..4 {
        let y = 3.6 + 2.3 * row as f32;
        for i in 0..13 {
            let a = TAU * (i as f32 + 0.5 * (row % 2) as f32 + k.rng.range([-0.2, 0.2])) / 13.;
            let look = Vec3::new(a.sin(), 0., a.cos());
            let Some(hit) = room.wall(Y * y, look, 14.) else { continue };
            if k.rng.f32() < 0.22 {
                continue;
            }
            for j in 0..(2. + k.rng.f32() * 3.) as usize {
                let top = hit - look * (0.12 + 0.24 * j as f32) + look.cross(Y) * k.rng.range([-0.3, 0.3]) + Y * k.rng.range([0.1, 0.6]);
                let long = k.rng.range([1.4, 3.1]) * (1. - 0.12 * j as f32);
                let tint = rgb(255, 250, 232).lerp(rgb(214, 190, 150), k.rng.f32());
                tongue(&mut wax, top, [long * k.rng.range([0.34, 0.5]), long, 0.1], look, tint)?;
                // A thread of honey that never quite lets go.
                if k.rng.f32() < 0.35 {
                    let tip = top - Y * long;
                    let hangs = k.rng.range([0.5, 1.1]);
                    root(&mut spilt, [(tip + Y * 0.05, 0.03), (tip - Y * 0.25, 0.011), (tip - Y * (hangs - 0.09), 0.013), (tip - Y * hangs, 0.028), (tip - Y * (hangs + 0.05), 0.003)], 0., rgb(236, 172, 70))?;
                }
            }
        }
    }
    super::finish::comb()?.apply_triplanar(&mut wax)?;
    k.show(wax, vec![room.place()]);
    k.show(spilt, vec![room.place()]);
    let at = room.place().to_matrix();
    for (x, y, z) in [(-0.35, 4.6, 0.25), (0.3, 7.2, -0.3)] {
        k.light(Lamp::point(at.transform_point3(Vec3::new(x * room.size.x, y, z * room.size.z)), rgb(255, 184, 84), 3.2, 11.));
    }
    Ok(())
}

/// The winter's seat: seven stones round a cut room, a bear's skull with its
/// ring of bronze on each, and an eighth with a place worn into it and heather on it.
fn seats(k: &mut Works) -> EngineResult<()> {
    let room = k.room("winter_seat")?;
    let mut m = Casting::default();
    let props = crate::pockets::props_dir();
    let skull = crate::material_assets::mesh(props.join("litter/sculpt_loose_beast_skull.glb"), &props)?;
    let mut skulls = vec![];
    let mut rock = Mesh::new();
    for (i, foot) in seat_feet(&room).into_iter().enumerate() {
        let at = foot.at;
        turned(&mut rock, at, [(-0.2, 0.62, 0.), (0.16, 0.62, 0.), (0.2, 0.46, 0.02), (0.98, 0.4, 0.02), (1.02, 0.56, 0.), (1.16, 0.58, 0.), (1.17, 0.4, 0.)], 16, rgb(206, 202, 192))?;
        m.stops.push((at + Y * 0.58, Vec3::new(0.45, 0.6, 0.45)));
        if i == EMPTY {
            for _ in 0..9 {
                let a = k.rng.f32() * TAU;
                let p = at + Y * 1.16 + Vec3::new(a.sin(), 0., a.cos()) * k.rng.range([0.05, 0.34]);
                sprig(&mut m.cloth, p, 0.3, k)?;
            }
            continue;
        }
        let mut on = foot.place(&room).with_scale(k.rng.range([1.75, 2.1]));
        on.position.y += 1.165;
        skulls.push(on);
        // The torc lies round the skull, open to the front, a knob at each end.
        let gold = dimmed(rgb(212, 160, 84), k.rng.range([0.8, 1.05]));
        let ring: [(Vec3, f32); 13] = std::array::from_fn(|j| {
            let a = 0.5 + (TAU - 1.) * j as f32 / 12.;
            (at + Y * 1.2 + (foot.out * a.cos() + foot.out.cross(Y) * a.sin()) * 0.44, 0.036)
        });
        root(&mut m.lens, ring, 0., gold)?;
        for end in [ring[0].0, ring[12].0] {
            boss(&mut m.lens, end, 0.066, gold)?;
        }
    }
    super::finish::limestone()?.apply_scaled(&mut rock, 0.7)?;
    k.show(rock, vec![room.place()]);
    super::finish::bronze()?.apply_scaled(&mut m.lens, 0.5)?;
    k.show(skull, skulls);
    let torcs = std::mem::take(&mut m.lens);
    k.show(torcs, vec![room.place()]);
    let sprigs = std::mem::take(&mut m.cloth);
    k.show(sprigs, vec![room.place()]);
    let top = room.place().to_matrix().transform_point3(Y * (roof_over(&room, 0., 0.) - 0.4));
    k.light(day(top, 48., 70., 14.));
    k.lay(m, vec![room.place()])
}

/// A shaft of daylight: it falls through leaves, so it has no edge as a lamp's has.
fn day(from: Vec3, wide: f32, power: f32, reach: f32) -> Lamp {
    let mut lamp = Lamp::spot(from, -Y, wide, rgb(226, 230, 214), power, reach);
    if let LampShape::Spot { softness, .. } = &mut lamp.shape {
        *softness = 1.;
    }
    lamp
}

/// Which seat still waits.
const EMPTY: usize = 5;

/// Eight places along the walls, none in the door.
fn seat_feet(room: &Room) -> Vec<super::works::Foot> {
    (0..10)
        .filter_map(|i| {
            let a = TAU * (i as f32 + 0.5) / 10.;
            foot_along(room, Y * 1.2, Vec3::new(a.sin(), 0., a.cos()), 1.05)
        })
        .filter(|foot| !room.on_a_way(foot.at, 1.9))
        .take(8)
        .collect()
}

/// Where the roof has fallen in, and the day that comes down on her.
fn daylight(k: &mut Works) -> EngineResult<()> {
    for (id, at, power, wide) in [("room_3", [-0.2, 0.06], 260., 34.), ("room_3", [0.42, -0.3], 120., 18.), ("room_1", [0.1, 0.2], 130., 50.)] {
        let room = k.room(id)?;
        let p = Vec3::new(at[0] * room.size.x, 0., at[1] * room.size.z);
        let lit = room.place().to_matrix().transform_point3(p.with_y(roof_over(&room, p.x, p.z) - 0.5));
        k.light(day(lit, wide, power, 34.));
    }
    // Hair and heather where she squeezes past.
    let room = k.room("room_3")?;
    let mut m = Casting::default();
    for i in 0..16 {
        let a = TAU * (i as f32 + 0.5) / 16.;
        let look = Vec3::new(a.sin(), 0., a.cos());
        let Some(hit) = room.wall(Y * k.rng.range([1.2, 2.1]), look, 40.) else { continue };
        if !room.on_a_way(hit, 2.5) {
            tuft(&mut m.cloth, hit - look * 0.04, 0.12, k)?;
        }
    }
    soft(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}
