//! The Crocodile Bend Sinkhole: a bank of the river that fell in, with the
//! roots of its willows still hanging down the hole.
use super::forms::dimmed;
use super::hewn::{axes, block, SPLIT};
use super::low_shift::hung;
use super::wild::{egg, fallen};
use super::works::{drift, roof_over, wooden, Works};
use super::*;
use solvane_areas::noise::Rng;

fn bark() -> Color {
    rgb(150, 122, 90)
}
fn pale_root() -> Color {
    rgb(196, 164, 122)
}
fn leaf() -> [Color; 2] {
    [rgb(150, 188, 84), rgb(104, 148, 62)]
}
fn mud() -> [Color; 2] {
    [rgb(126, 104, 78), rgb(92, 76, 58)]
}
fn pebble() -> [Color; 2] {
    [rgb(172, 158, 134), rgb(118, 106, 90)]
}
fn bone() -> Color {
    rgb(226, 214, 186)
}
/// Daylight that came in through the river.
const GREEN: [u8; 3] = [48, 255, 158];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    slide(&mut k)?;
    hole(&mut k)?;
    for (id, n, r) in [("willow_cellar", 10, 0.42), ("green_hall", 7, 0.3), ("old_bank", 7, 0.36)] {
        roots(&mut k, id, n, r)?;
    }
    for (id, n) in [("sinkhole", 10), ("willow_cellar", 7), ("hatchery", 6), ("green_hall", 9), ("old_bank", 13)] {
        cobbles(&mut k, id, n)?;
    }
    clutch(&mut k)?;
    timber(&mut k)?;
    larder(&mut k)?;
    water_light(&mut k)?;
    nook(&mut k)?;
    kettle(&mut k)?;
    toll(&mut k)?;
    Ok(k.art)
}

/// River stones: every one round, no two of a size, half in the bank.
fn stones(m: &mut Mesh, at: Vec3, spread: [f32; 2], n: usize, size: [f32; 2], rng: &mut Rng, held: impl Fn(Vec3) -> bool) -> EngineResult<()> {
    for i in 0..n {
        let a = i as f32 * 2.4 + rng.f32() * 0.5;
        let t = ((i as f32 + 0.5) / n as f32).sqrt();
        let r = rng.range(size) * (1.15 - 0.5 * t);
        let p = at + Vec3::new(a.sin() * t * spread[0], 0., a.cos() * t * spread[1]);
        let h = r * rng.range([1., 1.5]);
        if !held(p) {
            continue;
        }
        let tint = dimmed(pebble()[i % 2], rng.range([0.72, 1.2]));
        let [low, high] = [rng.range([0.84, 0.95]), rng.range([0.76, 0.92])];
        turned(
            m,
            p - Y * (h * 0.32 + 0.05),
            [(0., r * 0.35, 0.), (h * 0.14, r * low * 0.86, 0.), (h * 0.36, r, 0.), (h * 0.6, r * 0.97, 0.), (h * 0.82, r * high * 0.8, 0.), (h * 0.95, r * 0.42, 0.), (h, 0., 0.)],
            12,
            tint,
        )?;
    }
    Ok(())
}

/// Willow tresses hung from `top`: a cord of root with leaves down it.
fn tress(m: &mut Mesh, top: Vec3, long: f32, green: bool, rng: &mut Rng) -> EngineResult<()> {
    let sway = Vec3::new(rng.range([-0.35, 0.35]), 0., rng.range([-0.35, 0.35]));
    let at = |t: f32| top + sway * (t * 2.6).sin() - Y * long * t;
    let tint = if green { leaf()[1] } else { dimmed(pale_root(), rng.range([0.7, 1.05])) };
    let path: [(Vec3, f32); 5] = std::array::from_fn(|i| {
        let t = i as f32 / 4.;
        (at(t), if green { 0.014 } else { 0.034 * (1. - 0.75 * t) })
    });
    root(m, path, 0.3, tint)?;
    if !green {
        return Ok(());
    }
    let n = (long * 7.) as usize;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let a = i as f32 * 2.4;
        let out = Vec3::new(a.sin(), -1.5, a.cos()).normalize();
        let p = at(t);
        let side = out.cross(Y).normalize_or(X) * 0.024;
        let (reach, tint) = (rng.range([0.17, 0.27]), dimmed(leaf()[i % 2], rng.range([0.85, 1.15])));
        let ids = [p, p + out * reach * 0.45 + side, p + out * reach, p + out * reach * 0.45 - side]
            .map(|q| {
                let id = m.add_point(q)?;
                m.set_point_color(id, tint)?;
                Ok::<_, EngineError>(id)
            })
            .into_iter()
            .collect::<EngineResult<Vec<_>>>()?;
        m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        m.add_quad(ids[3], ids[2], ids[1], ids[0])?;
    }
    Ok(())
}

/// The way the crocodiles go in: a chute of mud under a willow's roots.
fn slide(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    for side in BOTH {
        let foot = Vec3::new(side * 3.9, -0.5, 1.8);
        root(
            &mut m.enamel,
            [
                (foot, 0.5),
                (foot + Vec3::new(-side * 0.1, 2.2, 0.3), 0.42),
                (Vec3::new(side * 2.4, 4.7, 2.3), 0.36),
                (Vec3::new(side * 0.4, 5.9, 2.5 + 0.3 * side), 0.3),
                (Vec3::new(-side * 1.6, 6.6, 2.1), 0.16),
            ],
            1.,
            bark(),
        )?;
        m.stops.push((foot + Y * 1.4, Vec3::new(0.42, 1.4, 0.42)));
        for i in 0..5 {
            let top = Vec3::new(side * (1. + 0.62 * i as f32), 5.4 - 0.3 * i as f32, 2.35);
            let long = k.rng.range([0.8, 1.9]);
            tress(&mut m.cloth, top, long, false, &mut k.rng)?;
        }
        stones(&mut m.stone, Vec3::new(side * 5., 0., 4.2), [1.5, 1.9], 13, [0.16, 0.46], &mut k.rng, |_| true)?;
    }
    wooden(&mut m.cloth)?;
    k.lay(m, places)
}

/// The hole itself: tresses all round its rim, and one great willow that slid
/// down whole and lies against the side.
fn hole(k: &mut Works) -> EngineResult<()> {
    let room = k.room("sinkhole")?;
    let mut roots = Mesh::new();
    let mut leaves = Mesh::new();
    let rim = 12.2;
    for i in 0..46 {
        let a = TAU * (i as f32 + k.rng.f32() * 0.7) / 46.;
        let look = Vec3::new(a.sin(), 0., a.cos());
        let Some(edge) = room.wall(Y * rim, look, 30.) else { continue };
        let top = edge - look * k.rng.range([0.05, 0.5]) + Y * k.rng.range([0., 1.]);
        let green = i % 3 != 0;
        let long = k.rng.range(if green { [3.2, 7.4] } else { [5., 9.6] });
        let bunch = if green { 5 } else { 2 };
        for j in 0..bunch {
            let off = look.cross(Y) * (j as f32 - bunch as f32 * 0.5) * 0.24;
            let mesh = if green { &mut leaves } else { &mut roots };
            // Rooted in the rim, wherever that is behind it.
            if let Some(hit) = room.wall(top + off, look, 6.) {
                let tint = if green { leaf()[1] } else { pale_root() };
                root(mesh, [(hit + look * 0.2 + Y * 0.1, 0.05), (top + off + look * 0.02, 0.03)], 0.3, tint)?;
            }
            tress(mesh, top + off, long * k.rng.range([0.7, 1.]), green, &mut k.rng)?;
        }
    }
    wooden(&mut roots)?;
    k.show(roots, vec![room.place()]);
    k.show(leaves, vec![room.place()]);
    if let Some(foot) = k.feet(&room, 12, 2.6, 4.2).first().copied() {
        let mut m = Casting::default();
        let lean = Vec3::new(0.8, 9.2, -2.9);
        root(&mut m.enamel, [(Y * -0.3, 0.75), (Vec3::new(0.2, 2.4, -0.5), 0.6), (Vec3::new(0.7, 5.4, -1.5), 0.52), (lean, 0.38)], 1., bark())?;
        for i in 0..7 {
            let a = TAU * i as f32 / 7.;
            let d = Vec3::new(a.sin(), 0., a.cos());
            let long = k.rng.range([1.2, 2.3]);
            root(&mut m.enamel, [(Y * 1.1, 0.34), (d * long * 0.5 + Y * 0.42, 0.24), (d * long - Y * 0.25, 0.09)], 0.9, dimmed(bark(), 0.9))?;
        }
        m.stops.push((Y * 1.5, Vec3::new(0.6, 1.5, 0.6)));
        k.lay(m, vec![foot.place(&room)])?;
    }
    Ok(())
}

/// Willow roots through the roof, thick ones to the floor, thin ones to
/// nowhere.
pub(super) fn roots(k: &mut Works, id: &str, n: usize, r: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    let mut hung = Mesh::new();
    for foot in k.feet(&room, n, 1.5, 3.5) {
        let top = foot.at * 0.55 + foot.out * 0.6;
        let top = top.with_y(roof_over(&room, top.x, top.z) + 0.6);
        let thick = r * k.rng.range([0.7, 1.25]);
        let side = foot.out.cross(Y) * k.rng.range([-0.9, 0.9]);
        let path = [
            (top, thick * 1.1),
            (top.lerp(foot.at, 0.32) + side * 0.7, thick),
            (top.lerp(foot.at, 0.68) - side * 0.5, thick * 0.85),
            (foot.at + Y * 0.3, thick * 0.9),
            (foot.at - foot.out * 0.9 - Y * 0.35, thick * 0.4),
        ];
        root(&mut m.enamel, path, 1., pale_root())?;
        for i in 0..4 {
            let a = TAU * (i as f32 + k.rng.f32()) / 4.;
            let d = Vec3::new(a.sin(), 0., a.cos());
            let long = k.rng.range([0.8, 1.9]);
            root(&mut m.enamel, [(path[3].0 + Y * 0.7, thick * 0.5), (foot.at + d * long * 0.5 + Y * 0.2, thick * 0.36), (foot.at + d * long - Y * 0.2, 0.03)], 0.7, dimmed(pale_root(), 0.88))?;
        }
        m.stops.push((foot.at + Y * 1.3, Vec3::new(thick, 1.3, thick)));
        for _ in 0..6 {
            let p = top + Vec3::new(k.rng.range([-2., 2.]), 0., k.rng.range([-2., 2.]));
            let up = roof_over(&room, p.x, p.z);
            if room.air(p.with_y(up - 0.4)) <= 0. {
                continue;
            }
            // Over heads, wherever they hang.
            let long = k.rng.range([0.9, 3.2]).min(up - 2.9);
            if long > 0.5 {
                tress(&mut hung, p.with_y(up + 0.25), long, false, &mut k.rng)?;
            }
        }
    }
    wooden(&mut hung)?;
    k.show(hung, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// Banks of round stones and mud along the walls.
fn cobbles(k: &mut Works, id: &str, n: usize) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut heaps = Mesh::new();
    let mut slops = Mesh::new();
    for (i, foot) in k.feet(&room, n, 0.7, 2.6).into_iter().enumerate() {
        let wide = k.rng.range([1.1, 1.9]);
        stones(&mut heaps, foot.at, [wide, wide * 0.8], 12 + (i * 3) % 7, [0.12, 0.42], &mut k.rng, |p| room.air(p - Y * 0.3) <= 0.)?;
        if i % 2 == 0 {
            let at = foot.at + foot.out * 0.7;
            drift(&mut slops, at, [wide * 1.25, wide], k.rng.range([0.14, 0.3]), 900 + i as u64, mud())?;
        }
    }
    super::hewn::stone_of("pudding_stone", 1.4, &mut heaps)?;
    super::finish::carved()?.apply_scaled(&mut slops, 2.4)?;
    k.show(heaps, vec![room.place()]);
    k.show(slops, vec![room.place()]);
    Ok(())
}

/// Mounds of rotting reed with the eggs half out of them.
fn clutch(k: &mut Works) -> EngineResult<()> {
    for (id, n, step) in [("hatchery", 9, 1), ("old_bank", 11, 5)] {
        let room = k.room(id)?;
        for (i, foot) in k.feet(&room, n, 1.9, 3.3).into_iter().step_by(step).enumerate() {
            let mut m = Casting::default();
            let r = k.rng.range([0.95, 1.3]);
            drift(&mut m.cloth, Vec3::ZERO, [r, r * 0.94], 0.62, 40 + i as u64, mud())?;
            for j in 0..26 {
                let a = j as f32 * 2.4;
                let d = Vec3::new(a.sin(), 0., a.cos());
                let t = k.rng.range([0.3, 0.92]);
                let y = 0.62 * (1. - t).powf(1.35) - 0.04 - 0.08 * t;
                let c = d * r * t + Y * y;
                let along = (d.cross(Y) + d * k.rng.range([-0.5, 0.5]) - Y * 0.1).normalize() * k.rng.range([0.25, 0.5]);
                root(&mut m.enamel, [(c - along, 0.014), (c + Y * 0.03, 0.022), (c + along - Y * 0.05, 0.008)], 0.2, dimmed(rgb(178, 164, 96), k.rng.range([0.65, 1.])))?;
            }
            for j in 0..7 {
                let a = TAU * j as f32 / 7. + i as f32;
                let t = if j == 0 { 0. } else { 0.42 };
                // Half in the mound, whose side falls away from its middle.
                let y = 0.62 * (1f32 - t).powf(1.35) - 0.14 - 0.12 * t;
                let p = Vec3::new(a.sin() * r * t, y, a.cos() * r * t);
                egg(&mut m.stone, p, 0.3, (i + j) % 3 == 0, rgb(240, 236, 214))?;
            }
            m.stops.push((Y * 0.25, Vec3::new(r * 0.7, 0.25, r * 0.7)));
            k.lay(m, vec![foot.place(&room)])?;
        }
    }
    Ok(())
}

/// What the river brought: whole trees, stripped, where the flood left them.
fn timber(k: &mut Works) -> EngineResult<()> {
    for (id, n) in [("green_hall", 7), ("old_bank", 8), ("sinkhole", 9)] {
        let room = k.room(id)?;
        for foot in k.feet(&room, n, 1.7, 4.2).into_iter().skip(1).step_by(3) {
            let mut m = Casting::default();
            let along = foot.out.cross(Y);
            let long = k.rng.range([2.2, 3.4]);
            let (a, b) = (foot.at - along * long + Y * 0.26, foot.at + along * long + foot.out * 0.5 + Y * 0.5);
            if room.air(a + Y * 0.4) < 0.3 || room.air(b + Y * 0.4) < 0.3 {
                continue;
            }
            fallen(&mut m.enamel, a, b, 0.36, rgb(206, 190, 162), &mut k.rng)?;
            let steps = 5;
            for i in 0..steps {
                let p = a.lerp(b, (i as f32 + 0.5) / steps as f32);
                m.stops.push((p.with_y(0.3), Vec3::new(0.36, 0.32, 0.36)));
            }
            k.lay(m, vec![room.place()])?;
        }
    }
    Ok(())
}

/// Oxen that came down to drink: ribs standing out of the stones.
fn larder(k: &mut Works) -> EngineResult<()> {
    for (id, n) in [("old_bank", 9), ("green_hall", 8)] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        let mut mesh = Mesh::new();
        for i in 0..8 {
            let z = -0.84 + 0.23 * i as f32;
            let swell = 0.72 + 0.28 * (PI * (i as f32 + 1.) / 9.).sin();
            for side in BOTH {
                let broken = (i * 3 + (side > 0.) as usize) % 7 == 0;
                let tip = if broken { 0.6 } else { 1. };
                let p = |x: f32, y: f32| Vec3::new(side * x * swell, y * swell, z + 0.05 * y);
                root(&mut mesh, [(p(0.05, 0.05), 0.04), (p(0.55, 0.32 * tip), 0.042), (p(0.62, 0.8 * tip), 0.034), (p(0.36, 1.12 * tip), 0.016)], 0.15, bone())?;
            }
            boss(&mut mesh, Vec3::new(0., 0.06, z), 0.1, dimmed(bone(), 0.9))?;
        }
        // The skull and its horns, a little way off.
        let c = Vec3::new(0.25, 0.03, 1.7);
        root(&mut mesh, [(c - Z * 0.3, 0.19), (c, 0.2), (c + Z * 0.32 - Y * 0.06, 0.12), (c + Z * 0.52 - Y * 0.1, 0.09)], 0.1, bone())?;
        for side in BOTH {
            root(&mut mesh, [(c - Z * 0.24 + X * side * 0.12, 0.06), (c - Z * 0.3 + X * side * 0.45 + Y * 0.05, 0.05), (c - Z * 0.1 + X * side * 0.72 + Y * 0.3, 0.012)], 0.1, dimmed(bone(), 0.72))?;
        }
        super::hewn::stone_of("pudding_stone", 3., &mut mesh)?;
        m.stops.push((Y * 0.4, Vec3::new(0.5, 0.4, 0.8)));
        let places: Vec<Place> = k.feet(&room, n, 2.7, 3.6).iter().step_by(4).map(|f| f.place(&room)).collect();
        k.show(mesh, places.clone());
        k.lay(m, places)?;
    }
    Ok(())
}

/// Green light out of the water and on the roofs over it, white down the hole.
fn water_light(k: &mut Works) -> EngineResult<()> {
    let green = rgb(GREEN[0], GREEN[1], GREEN[2]);
    for (id, deep, pool, reach) in [("green_hall", "green_deep", 0, 15.), ("old_bank", "bank_deep", 1, 19.)] {
        let (room, deep) = (k.room(id)?, k.room(deep)?);
        let level = k.w.file().pools.get(pool).map(|p| p.level).ok_or_else(|| bad("the green light needs its water"))?;
        for (x, z) in [(-0.45, -0.3), (0.4, 0.35), (0.1, -0.1)] {
            let p = deep.mid + Vec3::new(x * deep.size.x, 0., z * deep.size.z);
            k.light(Lamp::point(p.with_y(level + 0.45), green, 13., reach));
        }
        let lift = room.mid.y + room.size.y * 0.55;
        k.light(Lamp::point(deep.mid.with_y(lift), green, 5., reach));
    }
    // The spring behind the hatchery's wall warms its clutches, and shines through a crack or two.
    k.light(Lamp::point(Vec3::new(1882.6, -7.7, -1403.4), rgb(255, 160, 92), 11., 10.));
    let room = k.room("willow_cellar")?;
    let top = roof_over(&room, 0., 0.);
    k.light(Lamp::spot(room.place().to_matrix().transform_point3(Y * (top - 0.4)), -Y, 24., rgb(206, 236, 168), 300., 30.));
    Ok(())
}

/// A boot that stands at `foot` and points along `ahead`.
fn wader(m: &mut Mesh, foot: Vec3, ahead: Vec3, tint: Color) -> EngineResult<()> {
    let p = |along: f32, up: f32| foot + ahead * along + Y * up;
    root(m, [(p(-0.01, 0.4), 0.105), (p(0., 0.2), 0.08), (p(0.02, 0.09), 0.088), (p(0.13, 0.07), 0.074), (p(0.24, 0.055), 0.052)], 0.15, tint)?;
    // Its sole, and the dark one looks into from above.
    add_turned_box(m, p(0.09, 0.012), [ahead.cross(Y), Y, ahead], Vec3::new(0.075, 0.014, 0.18), dimmed(tint, 0.45))?;
    boss(m, p(-0.01, 0.38), 0.09, dimmed(tint, 0.2))
}

/// Where the angler sits: a bench, rods against the wall, a lamp, and the
/// ten boots that he still has.
fn nook(k: &mut Works) -> EngineResult<()> {
    let room = k.room("anglers_nook")?;
    let mut m = Casting::default();
    let feet = k.feet(&room, 11, 0.7, 2.4);
    let [seat, shelf, ..] = feet[..] else {
        return Err(bad("the angler's nook has no wall to sit against"));
    };
    let plank = |m: &mut Mesh, at: Vec3, along: Vec3, half: [f32; 2]| add_turned_box(m, at, [along, Y, along.cross(Y)], Vec3::new(half[0], 0.035, half[1]), dimmed(bark(), 1.1));
    let along = seat.out.cross(Y);
    for s in BOTH {
        block(&mut m.stone, seat.at + along * s * 0.7 + Y * 0.18, axes(17. * s), Vec3::new(0.2, 0.25, 0.2), pebble()[1], SPLIT, &mut k.rng)?;
    }
    plank(&mut m.enamel, seat.at + Y * 0.46, along, [1., 0.24])?;
    m.stops.push((seat.at + Y * 0.25, Vec3::new(0.6, 0.25, 0.4)));
    let hook = seat.at + seat.out * 0.7;
    let roof = roof_over(&room, hook.x, hook.z);
    hung(&mut m, hook.with_y(roof + 0.1), (roof - 2.4).max(0.1), (8., 9.))?;
    // Ten boots in two rows. No two of them are a pair.
    let along = shelf.out.cross(Y);
    for row in 0..2 {
        let y = 0.12 + 0.62 * row as f32;
        plank(&mut m.enamel, shelf.at + Y * y, along, [0.95, 0.22])?;
        for i in 0..5 {
            let tint = dimmed([rgb(120, 82, 52), rgb(84, 66, 54), rgb(138, 106, 66)][(i + row) % 3], k.rng.range([0.8, 1.1]));
            wader(&mut m.cloth, shelf.at + along * (i as f32 - 2.) * 0.36 + Y * (y + 0.036) - shelf.out * 0.06, shelf.out, tint)?;
        }
    }
    for s in BOTH {
        beam(&mut m.enamel, shelf.at + along * s * 0.9 - Y * 0.1, shelf.at + along * s * 0.9 + Y * 0.8, 0.07, bark())?;
    }
    m.stops.push((shelf.at + Y * 0.55, Vec3::new(0.7, 0.55, 0.45)));
    // Rods, one of them bitten through.
    if let Some(foot) = feet.get(2) {
        for i in 0..4 {
            let at = foot.at + foot.out.cross(Y) * (i as f32 - 1.5) * 0.22;
            let long = if i == 2 { 1.1 } else { 2.5 };
            root(&mut m.enamel, [(at - Y * 0.05, 0.022), (at + Y * long * 0.5 - foot.out * 0.1, 0.016), (at + Y * long - foot.out * 0.42, 0.007)], 0.1, dimmed(rgb(196, 160, 96), k.rng.range([0.7, 1.1])))?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// Why the caves are warm: a spring that comes up nearly boiling, and eggs
/// that somebody large has pushed as close to it as they will go.
fn kettle(k: &mut Works) -> EngineResult<()> {
    let room = k.room("kettle")?;
    let mut m = Casting::default();
    for (i, foot) in k.feet(&room, 13, 1.1, 2.6).into_iter().enumerate() {
        if i % 2 == 0 {
            stones(&mut m.stone, foot.at, [1., 0.7], 9, [0.12, 0.36], &mut k.rng, |_| true)?;
        }
    }
    for i in 0..9 {
        let a = 0.5 + i as f32 * 0.42;
        let p = Vec3::new(a.sin(), 0., a.cos()) * (3.5 + 0.3 * (i % 2) as f32);
        if let (Some(at), false) = (room.floor(p), room.on_a_way(p, 1.5)) {
            egg(&mut m.stone, at - Y * 0.05, k.rng.range([0.34, 0.46]), i % 4 == 3, rgb(244, 226, 188))?;
        }
    }
    m.lamps.push((Vec3::new(-3.2, 0.4, -2.5), rgb(255, 168, 96), 14., 11.));
    m.lamps.push((Vec3::new(0., 3.6, 0.), rgb(255, 214, 170), 5., 9.));
    k.lay(m, vec![room.place()])
}

/// Coins in a heap, and what has rolled off it.
pub(super) fn hoard(m: &mut Casting, at: Vec3, half: [f32; 2], high: f32, tints: [Color; 2], rng: &mut Rng) -> EngineResult<()> {
    drift(&mut m.bronze, at, half, high, rng.next_u64(), tints)?;
    for _ in 0..34 {
        let a = rng.range([0., TAU]);
        let far = rng.range([0.1, 1.25]);
        let p = at + Vec3::new(a.sin() * half[0], 0., a.cos() * half[1]) * far;
        let y = (high * (1. - far).max(0.).powf(1.35)).max(0.012);
        let up = Vec3::new(rng.range([-0.4, 0.4]), 1., rng.range([-0.4, 0.4])).normalize();
        let side = up.cross(Z).normalize();
        add_turned_box(&mut m.bronze, p + Y * y, [side, up, side.cross(up)], Vec3::new(0.03, 0.006, 0.03), tints[0])?;
    }
    Ok(())
}

/// The strongroom of a toll-gang, let down whole when the bank went: its
/// piers, its counter, its board, and the takings of 409 all over the floor.
fn toll(k: &mut Works) -> EngineResult<()> {
    let room = k.room("toll_cellar")?;
    let mut m = Casting::default();
    // Cut stone, which no river rolled round.
    let mut piers = Mesh::new();
    let feet = k.feet(&room, 12, 0.6, 2.5);
    for (i, foot) in feet.iter().enumerate() {
        let along = foot.out.cross(Y);
        // It came down a little crooked.
        let lean = (Y + along * k.rng.range([-0.05, 0.05])).normalize();
        let high = if i % 4 == 3 { 2 } else { 5 };
        for course in 0..high {
            let half = Vec3::new(0.42 + 0.05 * (course % 2) as f32, 0.31, 0.36);
            let c = foot.at + lean * (0.28 + 0.62 * course as f32);
            block(&mut piers, c, [lean.cross(foot.out).normalize(), lean, foot.out], half, rgb(206, 200, 184), SPLIT, &mut k.rng)?;
        }
        let half = 0.31 * high as f32;
        m.stops.push((foot.at + Y * half, Vec3::new(0.42, half, 0.42)));
    }
    let Some(foot) = feet.get(feet.len() / 2) else { return Err(bad("the toll cellar has no walls")) };
    let along = foot.out.cross(Y);
    let desk = foot.at + foot.out * 1.5;
    for (at, half) in [(Y * 0.98, Vec3::new(1.2, 0.05, 0.36)), (Y * 0.46, Vec3::new(1.05, 0.48, 0.28))] {
        add_turned_box(&mut m.enamel, desk + at, [along, Y, foot.out], half, dimmed(bark(), 0.8))?;
    }
    m.stops.push((desk + Y * 0.5, Vec3::new(0.8, 0.5, 0.8)));
    let gold = [rgb(255, 206, 96), rgb(196, 138, 48)];
    for (off, half, high) in [(foot.out * 1.1 + along * 0.7, [0.75, 0.6], 0.26), (foot.out * 0.9 - along * 0.9, [0.5, 0.42], 0.17)] {
        if let Some(at) = room.floor(desk + off) {
            hoard(&mut m, at, half, high, gold, &mut k.rng)?;
        }
    }
    let lamp = desk + Y * 1.03 + along * 0.8;
    super::low_shift::lamp(&mut m, lamp, false)?;
    // Foxfire has moved in where the water dripped.
    m.lamps.push((Y * 2.6, rgb(176, 236, 196), 7., 10.));
    super::hewn::stone_of("limestone", 1.3, &mut piers)?;
    k.show(piers, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn river_stones_lie_in_the_bank_and_stay_in_their_heap() {
        let mut m = Mesh::new();
        stones(&mut m, Vec3::ZERO, [1.5, 1.], 12, [0.15, 0.4], &mut Rng::new(3), |_| true).unwrap();
        let (lo, hi) = m.bounds().unwrap();
        assert!(lo.y < 0. && hi.y < 0.7 && hi.x < 2.2 && hi.z < 1.7, "{lo} {hi}");
    }
}
