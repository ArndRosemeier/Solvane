//! The Ash-Well Cisterns: the jibs and buckets of the first well of
//! Grom-Vash, the water-carriers' strainers, the Concord's vaults and the
//! horses they cut under the waterline.
use super::forms::dimmed;
use super::hewn::{axes, block, petrified, posed, stone_of, tumbled, SPLIT};
use super::ship::rag;
use super::undercroft::oculus;
use super::works::{
    arch, decking, doorway, drift, foot_along, jar, roof_over, rope, wooden, Onto, Stream, Works,
};
use super::*;

fn ochre() -> [Color; 2] {
    [rgb(255, 246, 232), rgb(226, 206, 190)]
}
fn clay() -> Color {
    rgb(222, 138, 104)
}
/// What the wind lays down in ripples; the tint makes it ash.
const ASH: &str = "beach_sand";

fn grey_wood() -> Color {
    rgb(150, 128, 104)
}
fn hide() -> Color {
    rgb(112, 74, 52)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    // Wood that dried under a desert sky.
    k.bleached = true;
    mouth(&mut k)?;
    well(&mut k)?;
    strainers(&mut k)?;
    first_cistern(&mut k)?;
    little_well(&mut k)?;
    horses(&mut k)?;
    dry_cistern(&mut k)?;
    rag_line(&mut k)?;
    broken_wall(&mut k)?;
    feature(&mut k)?;
    masons_loft(&mut k)?;
    first_dig(&mut k)?;
    ash(&mut k)?;
    Ok(k.art)
}

/// The arch the water-carriers went in by, a jar on either side.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    let rng = &mut k.rng;
    for side in BOTH {
        let mut pier = Mesh::new();
        for i in 0..3 {
            let c = Vec3::new(side * 3.55, 0.42 + 0.86 * i as f32, 3.2);
            block(&mut pier, c, axes(0.), Vec3::new(0.62, 0.42, 0.62), ochre()[i % 2], SPLIT, rng)?;
        }
        m.solid(&pier);
        m.stone.append_translated(&pier, Vec3::ZERO)?;
        jar(&mut m.stone, Vec3::new(side * 3.7, 0., 1.6), 1.3, side > 0., clay())?;
    }
    arch(&mut m.stone, Vec3::new(0., 2.6, 3.2), X, [3.5, 3.], [0.8, 1.1], ochre(), rng)?;
    k.lay(m, places)
}

/// A leather bucket on its bail, the rope's end at `top`.
fn bucket(m: &mut Casting, top: Vec3, r: f32) -> EngineResult<()> {
    let foot = top - Y * r * 3.9;
    let tall = r * 2.1;
    turned(
        &mut m.enamel,
        foot,
        [
            (0., r * 0.2, 0.),
            (0.02, r * 0.76, 0.),
            (tall * 0.5, r * 0.9, 0.),
            (tall, r, 0.),
            (tall * 0.97, r * 0.88, 0.),
            (tall * 0.3, r * 0.74, 0.),
            (tall * 0.28, r * 0.1, 0.),
        ],
        14,
        hide(),
    )?;
    for t in [0.16, 0.9] {
        hoop(&mut m.bronze, foot + Y * tall * t, X, Z, r * (0.86 + 0.15 * t), 0.05, iron())?;
    }
    for side in BOTH {
        let ear = foot + Y * tall * 0.94 + X * side * r;
        root(&mut m.enamel, [(ear, 0.025), (ear + Y * r * 1.1 - X * side * r * 0.2, 0.025), (top, 0.03)], 0.2, grey_wood())?;
    }
    Ok(())
}

/// A jib out of the shaft's wall with its rope `long` metres down. Its back
/// is the wall, it reaches along +z.
fn jib(m: &mut Casting, long: f32, reach: f32) -> EngineResult<()> {
    let tip = Vec3::new(0., 0.34, reach);
    beam(&mut m.enamel, Vec3::new(0., 0., -1.4), tip, 0.36, grey_wood())?;
    beam(&mut m.enamel, Vec3::new(0., -2.5, -0.5), Vec3::new(0., 0.1, reach * 0.56), 0.24, dimmed(grey_wood(), 0.8))?;
    for i in 0..5 {
        let z = reach - 0.9 + 0.09 * i as f32;
        hoop(&mut m.enamel, Vec3::new(0., 0.34 * z / reach, z), X, Y, 0.27, 0.07, rgb(196, 166, 116))?;
    }
    let from = tip - Z * 0.55 - Y * 0.14;
    rope(&mut m.enamel, from, from - Y * long, 0., 0.035)?;
    bucket(m, from - Y * long, 0.36)
}

fn well(k: &mut Works) -> EngineResult<()> {
    let room = k.room("ash_well")?;
    // (Up the shaft, how long the rope is, how far the arm reaches, its bearing.)
    for (up, long, reach, bearing) in [
        (21.5, 6.2, 4.6, 38f32),
        (22.4, 14.4, 4.2, 118.),
        (20.6, 10.8, 5., 205.),
        (18.4, 3.4, 3.4, 292.),
        (22., 17.6, 5.2, 334.),
    ] {
        let a = bearing.to_radians();
        let Some(mut foot) = foot_along(&room, Y * up, Vec3::new(a.sin(), 0., a.cos()), 0.) else {
            continue;
        };
        foot.at.y = up;
        let mut m = Casting::default();
        jib(&mut m, long, reach)?;
        if reach > 5. {
            // What is left of the platform the drawers stood on.
            for side in BOTH {
                let x = 1.5 * side;
                beam(&mut m.enamel, Vec3::new(x, 0.02, -1.3), Vec3::new(x, 0.02, 3.2), 0.26, dimmed(grey_wood(), 0.9))?;
            }
            decking(&mut m.enamel, Vec3::new(0., 0.22, 0.), Vec3::new(0., 0.22, 2.9), 3.7, 0.24, grey_wood(), &mut k.rng)?;
        }
        k.lay(m, vec![foot.place(&room)])?;
    }
    let mut m = Casting::default();
    for (dir, y, bore) in [(-X, 0., [5., 5.4]), (X, 0., [4.5, 4.5]), (-Z, 13., [5., 5.]), (Z, 13., [6., 5.5])] {
        doorway(&mut m, &room, dir, y, bore, ochre(), &mut k.rng)?;
    }
    k.lay(m, vec![room.place()])?;
    dry_roots(k)?;
    jars(k, "ash_well", 7, 1.15)
}

/// Thorn roots that came over the rim for the water.
fn dry_roots(k: &mut Works) -> EngineResult<()> {
    let room = k.room("ash_well")?;
    let mut m = Mesh::new();
    for i in 0..11 {
        let a = TAU * (i as f32 + k.rng.range([-0.3, 0.3])) / 11.;
        let look = Vec3::new(a.sin(), 0., a.cos());
        let Some(foot) = foot_along(&room, Y * 22.5, look, 0.1) else { continue };
        let side = foot.out.cross(Y);
        let long = k.rng.range([2.2, 6.5]);
        let r = k.rng.range([0.05, 0.12]);
        let path: [(Vec3, f32); 6] = std::array::from_fn(|j| {
            let t = j as f32 / 5.;
            let sway = side * (t * 4.2 + i as f32).sin() * 0.4 * t;
            let p = foot.at + Y * (23.4 - long * t) + sway + foot.out * (0.25 * t - 0.3 * (1. - t));
            (p, r * (1. - 0.8 * t))
        });
        root(&mut m, path, 0.7, rgb(150, 122, 92))?;
    }
    wooden(&mut m)?;
    k.show(m, vec![room.place()]);
    Ok(())
}

/// Jars in families along a room's walls, `most` metres tall.
fn jars(k: &mut Works, id: &str, n: usize, inset: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let feet = k.feet(&room, n, inset, 4.2);
    let mut kinds: [Vec<Place>; 2] = Default::default();
    for (i, foot) in feet.into_iter().enumerate() {
        kinds[i % 2].push(foot.place(&room));
    }
    for (kind, places) in kinds.into_iter().enumerate() {
        let mut m = Casting::default();
        let family = [
            (Vec3::new(-0.62, 0., -0.1), 1.75, false),
            (Vec3::new(0.55, 0., 0.05), 1.2, kind == 1),
            (Vec3::new(0.05, 0., 0.72), 0.7, true),
            (Vec3::new(-1.35, 0., 0.45), 0.52, false),
        ];
        for (i, (p, h, broken)) in family.into_iter().enumerate().skip(kind) {
            let shade = k.rng.range([0.78, 1.05]);
            jar(&mut m.stone, p - Y * 0.06, h, broken, dimmed(clay(), shade))?;
            if i < 2 {
                m.stops.push((p + Y * h * 0.45, Vec3::new(h * 0.3, h * 0.45, h * 0.3)));
            }
        }
        k.lay(m, places)?;
    }
    Ok(())
}

/// Cloths the well water was poured through, a bowl under every one.
fn strainers(k: &mut Works) -> EngineResult<()> {
    let room = k.room("strainers")?;
    let mut m = Casting::default();
    for (i, z) in [-8.6, -5.8, 3.4, 6.2].into_iter().enumerate() {
        for side in BOTH {
            let (near, far) = (Vec3::new(side * 3.1, 0., z), Vec3::new(side * 6.6, 0., z + 0.4 * side));
            if [near, far].iter().any(|p| room.on_a_way(*p, 3.2) || room.air(*p + Y) < 0.3) {
                continue;
            }
            let high = 4.4 + 0.25 * (i % 3) as f32;
            for p in [near, far] {
                beam(&mut m.enamel, p - Y * 0.2, p + Y * (high + 0.35), 0.17, grey_wood())?;
                m.stops.push((p + Y * 1.4, Vec3::new(0.14, 1.4, 0.14)));
            }
            let (a, b) = (near + Y * high, far + Y * high);
            beam(&mut m.enamel, a - X * side * 0.4, b + X * side * 0.4, 0.13, grey_wood())?;
            rag(&mut m.cloth, a - Y * 0.05, b - Y * 0.05, 2.3, 40 + i as u64 * 2 + (side > 0.) as u64)?;
            let bowl = near.lerp(far, 0.5) + Z * 0.1;
            jar(&mut m.stone, bowl, 1.15, true, clay())?;
            m.stops.push((bowl + Y * 0.4, Vec3::new(0.36, 0.42, 0.36)));
        }
    }
    k.lay(m, vec![room.place()])
}

/// Four arches at the crossing, and the pipe that still runs.
fn first_cistern(k: &mut Works) -> EngineResult<()> {
    let room = k.room("first_cistern")?;
    let mut m = Casting::default();
    let half = room.size.x * 0.45;
    for (dir, along) in [(X, Z), (-X, Z), (Z, X), (-Z, X)] {
        let at = dir * (half + 0.55) + Y * 4.9;
        let roof = roof_over(&room, at.x, at.z);
        arch(&mut m.stone, at, along, [half - 0.1, (roof - 5.4).max(2.)], [0.95, 0.9], ochre(), &mut k.rng)?;
        for side in BOTH {
            let mut pier = Mesh::new();
            for i in 0..5 {
                let c = dir * (half + 0.55) + along * side * (half - 0.05) + Y * (0.45 + 0.95 * i as f32);
                let h = Vec3::new(0.55, 0.46, 0.55);
                block(&mut pier, c, axes(0.), h, ochre()[i % 2], SPLIT, &mut k.rng)?;
            }
            m.solid(&pier);
            m.stone.append_translated(&pier, Vec3::ZERO)?;
        }
    }
    // The spout: a trough of three stones out of the dead end of an arm.
    if let Some(hit) = room.wall(Y * 5.6, -X, 40.) {
        let c = hit + X * 0.55;
        block(&mut m.stone, c - Y * 0.3, axes(0.), Vec3::new(1.2, 0.22, 1.1), ochre()[1], SPLIT, &mut k.rng)?;
        for side in BOTH {
            block(&mut m.stone, c + Z * side * 0.95 + Y * 0.2, axes(0.), Vec3::new(1.24, 0.34, 0.24), ochre()[0], SPLIT, &mut k.rng)?;
        }
        let lip = c + X * 1.12 + Y * 0.02;
        k.pour(&room, Stream { lip, dir: X, width: 1.3, speed: 1.1, fed: true, onto: Onto::Pool("first_water") })?;
        m.lamps.push((c + X * 3. - Y * 1.5, rgb(170, 206, 220), 9., 13.));
    }
    k.lay(m, vec![room.place()])
}

/// One beam across the top, one bucket, still on its way down.
fn little_well(k: &mut Works) -> EngineResult<()> {
    let room = k.room("little_well")?;
    let mut m = Casting::default();
    let up = Y * 15.5;
    if let (Some(a), Some(b)) = (room.wall(up, X, 20.), room.wall(up, -X, 20.)) {
        beam(&mut m.enamel, a + X * 0.8, b - X * 0.8, 0.42, grey_wood())?;
        for i in 0..7 {
            hoop(&mut m.enamel, up + X * (0.55 + 0.085 * i as f32), Y, Z, 0.3, 0.075, rgb(196, 166, 116))?;
        }
        let from = up + X * 0.8 - Y * 0.25;
        rope(&mut m.enamel, from, from - Y * 9.6, 0., 0.04)?;
        bucket(&mut m, from - Y * 9.6, 0.42)?;
    }
    k.lay(m, vec![room.place()])
}

/// The Concord's masons cut horses on the back wall of the sluice basin,
/// belly-deep: whoever drains it sees them wade.
fn horses(k: &mut Works) -> EngineResult<()> {
    let room = k.room("horse_vault")?;
    let root = crate::bodies::assets(&crate::game_root());
    let file = root.join("wildmesh3d/horse.glb");
    let back = room
        .wall(Vec3::new(0., 1.2, -7.), -Z, 12.)
        .ok_or_else(|| bad("the horse vault has lost its back wall"))?;
    for (i, (x, clip, at_s, tall)) in [(-2.5, "G0_Walk", 0.35, 5.), (2.6, "Idle_02", 0.6, 4.7)]
        .into_iter()
        .enumerate()
    {
        let mut cut = posed((&file, &root), clip, at_s, 1., ochre()[i % 2])?;
        let Some((lo, hi)) = cut.bounds() else { continue };
        let size = tall / (hi.y - lo.y);
        stone_of("well_bands", 6. / size, &mut cut)?;
        // Seen from the side and cut a hand deep: the wall is its far half.
        let mut at = room.place();
        at.position = at.to_matrix().transform_point3(Vec3::new(x, -2.75 - lo.y * size, back.z + 0.06));
        at.yaw_degrees += if i == 1 { -90. } else { 90. };
        let at = at.with_stretch(Vec3::new(0.3, 1., 1.) * size);
        k.show(cut, vec![at]);
    }
    let mut m = Casting::default();
    for i in 0..9 {
        let x = -4.9 + 1.22 * i as f32;
        let c = Vec3::new(x, 0.02, -4.55);
        block(&mut m.stone, c, axes(0.), Vec3::new(0.59, 0.2, 0.34), ochre()[i % 2], SPLIT, &mut k.rng)?;
    }
    m.lamps.push((Vec3::new(0., 3.2, -5.6), rgb(255, 214, 160), 20., 13.));
    k.lay(m, vec![room.place()])?;
    // The oathbreakers' stock: water by the jar.
    jars(k, "horse_vault", 4, 1.2)
}

/// Pillars with heads and feet, an eye in the roof, marks of old water.
fn dry_cistern(k: &mut Works) -> EngineResult<()> {
    let room = k.room("dry_cistern")?;
    let hall = super::hewn::Hall::of(k.w, "dry_cistern")?;
    let mut m = Casting::default();
    for (i, p) in hall.pillars.iter().enumerate() {
        let foot = Vec3::new(p[0], 0., p[1]);
        let roof = roof_over(&room, p[0] + 2.2, p[1]);
        for (y, r, h) in [(0.3, 1.95, 0.36), (roof - 2., 1.9, 0.3), (roof - 1.35, 2.25, 0.34), (roof - 0.62, 2.7, 0.38)] {
            for j in 0..10 {
                let yaw = 36. * j as f32 + 7. * i as f32;
                let [side, _, out] = axes(yaw);
                let half = Vec3::new(r * 0.325, h, 0.45);
                let y = y + 0.011 * (j % 2) as f32;
                block(&mut m.stone, foot + out * (r - 0.4) + Y * y, [side, Y, out], half, ochre()[j % 2], SPLIT, &mut k.rng)?;
            }
        }
        m.stops.push((foot + Y * 0.33, Vec3::new(1.75, 0.33, 1.75)));
        // Lime where the water stood, year after year a little lower.
        for (j, y) in [6.4, 5.1, 4.3, 2.7].into_iter().enumerate() {
            hoop(&mut m.stone, foot + Y * y, X, Z, 1.62, 0.07 + 0.03 * (j % 2) as f32, rgb(255, 255, 255))?;
        }
    }
    let roof = roof_over(&room, 0., 0.);
    oculus(&mut m, roof - 0.4, roof + 0.3, rgb(255, 226, 176), &mut k.rng)?;
    k.lay(m, vec![room.place()])?;
    let lit = room.place().to_matrix().transform_point3(Y * (roof - 0.5));
    k.light(Lamp::spot(lit, -Y, 30., rgb(255, 224, 178), 520., 30.));
    jars(k, "dry_cistern", 11, 1.3)
}

/// Where the deserters go over the ash, in shares of the dry cistern's half
/// width: from the gate to the cleaners' climb. Nothing that lies in the ash
/// notices whoever stays on it (`data/encounters/ash_well_cisterns.json`).
const LINE: [[f32; 2]; 7] =
    [[-0.95, -0.235], [-0.74, -0.16], [-0.5, -0.08], [0., 0.032], [0.45, -0.13], [0.8, -0.36], [0.97, -0.49]];

/// Boards and flat stones trodden into the ash, a stake with a red rag every
/// few steps.
fn rag_line(k: &mut Works) -> EngineResult<()> {
    let room = k.room("dry_cistern")?;
    let mut m = Casting::default();
    let mut rags = Mesh::new();
    let line = LINE.map(|[x, z]| Vec3::new(x * room.size.x, 0., z * room.size.z));
    let (mut walked, mut stake) = (0., 1);
    for ends in line.windows(2) {
        let run = ends[1] - ends[0];
        let dir = run.normalize();
        let side = dir.cross(Y);
        let steps = (run.length() / 0.62) as usize;
        for i in 0..steps {
            let p = ends[0] + run * ((i as f32 + 0.5) / steps as f32) + side * k.rng.range([-0.14, 0.14]);
            let skew = (side + dir * k.rng.range([-0.3, 0.3])).normalize();
            let half = k.rng.range([0.6, 0.85]);
            if k.rng.f32() < 0.24 {
                let flat = [skew, Y, skew.cross(Y)];
                block(&mut m.stone, p + Y * 0.02, flat, Vec3::new(half * 0.8, 0.07, 0.25), ochre()[i % 2], SPLIT, &mut k.rng)?;
            } else {
                let tint = dimmed(grey_wood(), k.rng.range([0.75, 1.1]));
                beam(&mut m.enamel, p - skew * half + Y * 0.03, p + skew * half + Y * k.rng.range([0.03, 0.07]), 0.2, tint)?;
            }
            walked += run.length() / steps as f32;
            if walked > stake as f32 * 2.7 {
                let out = side * if stake % 2 == 0 { 1.25 } else { -1.25 };
                flagged(&mut m.enamel, &mut rags, p + out, 1.35, k)?;
                stake += 1;
            }
        }
    }
    super::finish::cloth()?.apply_triplanar(&mut rags)?;
    k.show(rags, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// A stake driven in askew, `high` metres, with a strip of red cloth knotted to it.
fn flagged(wood: &mut Mesh, cloth: &mut Mesh, foot: Vec3, high: f32, k: &mut Works) -> EngineResult<()> {
    let lean = Vec3::new(k.rng.range([-0.16, 0.16]), 0., k.rng.range([-0.16, 0.16]));
    let top = foot + Y * high + lean;
    beam(wood, foot - Y * 0.4 - lean * 0.3, top, 0.075, dimmed(grey_wood(), k.rng.range([0.6, 0.9])))?;
    let knot = foot.lerp(top, 0.9);
    hoop(cloth, knot, X, Z, 0.07, 0.035, rgb(168, 34, 26))?;
    for i in 0..3 {
        let a = k.rng.f32() * TAU;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let long = k.rng.range([0.35, 0.62]);
        let red = dimmed(rgb(178, 38, 28), k.rng.range([0.6, 1.1]));
        let path = [(knot, 0.03), (knot + out * 0.09 - Y * long * 0.35, 0.05), (knot + out * 0.1 - Y * long, 0.018)];
        root(cloth, path, 0.1 * i as f32, red)?;
    }
    Ok(())
}

/// Where the wall of the dry cistern split: its blocks lie where they fell.
fn broken_wall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("dry_cistern")?;
    let mut m = Casting::default();
    // The way down, out of the middle of the hall's southeast side.
    let out = Vec3::new(15., 0., 9.).normalize();
    let side = out.cross(Y);
    let gap = Vec3::new(14.6, 0., 13.);
    for i in 0..26 {
        let s = if i % 2 == 0 { 1. } else { -1. };
        let p = gap + side * s * k.rng.range([2.9, 6.]) - out * k.rng.range([-0.4, 3.8]);
        let Some(p) = room.floor(p) else { continue };
        let half = Vec3::new(k.rng.range([0.3, 0.75]), k.rng.range([0.22, 0.42]), k.rng.range([0.3, 0.55]));
        block(&mut m.stone, p + Y * half.y * 0.55, tumbled(24., &mut k.rng), half, ochre()[i % 2], SPLIT, &mut k.rng)?;
        if half.x > 0.6 {
            m.stops.push((p + Y * half.y * 0.5, half * 0.8));
        }
    }
    k.lay(m, vec![room.place()])
}

/// The crack the masons built over: slabs that slid, the skins of a scorpion
/// that has outgrown every one of them, and what it could not eat.
fn feature(k: &mut Works) -> EngineResult<()> {
    let room = k.room("the_feature")?;
    let mut m = Casting::default();
    for (i, foot) in k.feet(&room, 11, 1.2, 4.2).into_iter().enumerate() {
        let side = foot.out.cross(Y);
        let lean = (Y * 0.86 - foot.out * k.rng.range([0.35, 0.6]) + side * k.rng.range([-0.3, 0.3])).normalize();
        let flat = side.cross(lean).normalize();
        let half = Vec3::new(k.rng.range([0.9, 2.]), k.rng.range([1.6, 3.8]), k.rng.range([0.3, 0.6]));
        let across = lean.cross(flat);
        let at = foot.at + Y * half.y * 0.62;
        block(&mut m.stone, at, [across, lean, flat], half, dimmed(ochre()[i % 2], 0.9), SPLIT, &mut k.rng)?;
        m.stops.push((at, Vec3::new(half.x * 0.7, half.y * 0.8, half.x * 0.7)));
    }
    // Its old skins, the newest the largest.
    for (i, foot) in k.feet(&room, 6, 3.3, 4.).into_iter().enumerate() {
        let size = [1.1, 1.5, 0.9, 1.9, 1.3, 1.][i % 6];
        let husk = petrified("creature_canyon_scorpion_giant", "Death", 30., size, rgb(255, 240, 214))?;
        let Some((lo, _)) = husk.bounds() else { continue };
        let mut at = foot.place(&room);
        at.position.y -= lo.y + 0.03;
        at.yaw_degrees += k.rng.range([-70., 70.]);
        k.show(husk, vec![at]);
    }
    // The hoard: buckets, jars, a shield. It drags everything home once.
    let heap = Vec3::new(room.size.x * 0.44, 0., room.size.z * 0.5);
    drift(&mut m.stone, heap, [2.4, 1.9], 0.5, 0x4a, [rgb(236, 238, 246), rgb(188, 190, 200)])?;
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let p = heap + Vec3::new(a.sin(), 0., a.cos()) * (0.5 + 0.17 * i as f32);
        if i % 3 == 0 {
            bucket(&mut m, p + Y * 1.42, 0.36)?;
        } else {
            jar(&mut m.stone, p - Y * 0.04, k.rng.range([0.5, 0.95]), i % 2 == 0, dimmed(clay(), k.rng.range([0.7, 1.])))?;
        }
    }
    // Star-ash keeps a little of the light it fell with.
    for (x, z) in [(-0.35, -0.3), (0.3, 0.2), (-0.1, 0.55)] {
        m.lamps.push((Vec3::new(x * room.size.x, 3.4, z * room.size.z), rgb(158, 168, 255), 4.5, 13.));
    }
    m.lamps.push((heap + Y * 1.3 - X * 1.4, rgb(255, 186, 110), 5., 7.));
    k.lay(m, vec![room.place()])
}

/// The gallery the masons kept for themselves: a bench at the wall, horses in
/// chalk, and a window over the vault where they cut the real ones.
fn masons_loft(k: &mut Works) -> EngineResult<()> {
    let room = k.room("masons_loft")?;
    let mut m = Casting::default();
    let (w, d) = (room.size.x, room.size.z);
    let bench = Vec3::new(-w * 0.12, 0., -d + 0.75);
    for off in [-0.3, 0., 0.3] {
        let y = 0.92;
        beam(&mut m.enamel, bench + Vec3::new(-2.2, y, off), bench + Vec3::new(2.2, y, off), 0.27, dimmed(grey_wood(), k.rng.range([0.8, 1.1])))?;
    }
    for x in [-1.9, 1.9] {
        for z in [-0.3, 0.3] {
            beam(&mut m.enamel, bench + Vec3::new(x, -0.05, z), bench + Vec3::new(x, 0.9, z), 0.14, dimmed(grey_wood(), 0.7))?;
        }
    }
    m.stops.push((bench + Y * 0.5, Vec3::new(2.25, 0.5, 0.45)));
    // A stone half squared, chisels beside it.
    block(&mut m.stone, bench + Vec3::new(-1.1, 1.2, 0.), axes(8.), Vec3::new(0.42, 0.17, 0.26), ochre()[0], SPLIT, &mut k.rng)?;
    for i in 0..6 {
        let p = bench + Vec3::new(-0.2 + 0.24 * i as f32, 1.075, k.rng.range([-0.15, 0.1]));
        let to = p + Vec3::new(k.rng.range([-0.06, 0.06]), 0., 0.26);
        beam(&mut m.bronze, p, to, 0.028, iron())?;
        beam(&mut m.enamel, to, to + Z * 0.12, 0.045, grey_wood())?;
    }
    // Horses drawn on the wall, until one of them was right.
    let root = crate::bodies::assets(&crate::game_root());
    let file = root.join("wildmesh3d/horse.glb");
    if let Some(back) = room.wall(Y * 1.9 + X * w * 0.45, -Z, 12.) {
        for (i, (x, clip, at_s, tall)) in [(w * 0.62, "G0_Walk", 0.35, 1.2), (w * 0.28, "Idle_02", 0.6, 0.95)].into_iter().enumerate() {
            let chalk = posed((&file, &root), clip, at_s, 1., rgb(244, 240, 228))?;
            let Some((lo, hi)) = chalk.bounds() else { continue };
            let size = tall / (hi.y - lo.y);
            let mut at = room.place();
            at.position = at.to_matrix().transform_point3(Vec3::new(x, 1.7 - lo.y * size, back.z + 0.02));
            at.yaw_degrees += if i == 1 { -90. } else { 90. };
            k.show(chalk, vec![at.with_stretch(Vec3::new(0.05, 1., 1.) * size)]);
        }
    }
    m.lamps.push((bench + Vec3::new(1.4, 1.9, 0.9), rgb(255, 214, 160), 4., 7.));
    k.lay(m, vec![room.place()])
}

/// Behind the masons' wall: the hole as Vash Iron-Tusk dug it, the picks that
/// broke, and what she went on with.
fn first_dig(k: &mut Works) -> EngineResult<()> {
    let room = k.room("first_dig")?;
    let mut m = Casting::default();
    if let Some(foot) = foot_along(&room, Y * 1.2, Vec3::new(-1., 0., 0.5).normalize(), 0.45) {
        let side = foot.out.cross(Y);
        for s in BOTH {
            let head = foot.at + side * s * 0.45 + Y * 1.12 - foot.out * 0.12;
            beam(&mut m.enamel, foot.at + side * s * 0.38 + foot.out * 0.3 - Y * 0.03, head, 0.06, grey_wood())?;
            // One arm of the head is gone.
            let tip = head + side * s * 0.4 - Y * 0.1;
            root(&mut m.bronze, [(head - side * s * 0.1, 0.05), (head.lerp(tip, 0.5) + Y * 0.02, 0.04), (tip, 0.012)], 0., iron())?;
        }
    }
    // The tusk, broken off short.
    let stone = Vec3::new(room.size.x * 0.42, 0., 0.7);
    // (The dug floor is uneven: the block goes down to the lowest of it.)
    let low = [(-0.75, -0.6), (-0.75, 0.6), (0.75, -0.6), (0.75, 0.6), (0., 0.)]
        .into_iter()
        .filter_map(|(x, z)| room.floor(stone + Vec3::new(x, 0., z)))
        .fold(0f32, |low, on| low.min(on.y));
    let half = (0.44 - low) * 0.5 + 0.04;
    block(&mut m.stone, stone + Y * (0.44 - half), axes(24.), Vec3::new(0.75, half, 0.42), ochre()[0], SPLIT, &mut k.rng)?;
    m.stops.push((stone + Y * (0.42 - half), Vec3::new(0.6, half, 0.4)));
    let mut ivory = Mesh::new();
    let on = stone + Y * 0.44;
    let curve: [(Vec3, f32); 9] = std::array::from_fn(|i| {
        let t = i as f32 / 8.;
        let a = 0.5 + 1.75 * t;
        (on + Vec3::new(-0.62 * a.cos(), 0.12 - 0.04 * t, 0.62 * a.sin() - 0.42), 0.13 * (1. - 0.86 * t * t))
    });
    root(&mut ivory, curve, 0., rgb(244, 232, 200))?;
    super::finish::old_bone()?.apply_scaled(&mut ivory, 0.7)?;
    k.show(ivory, vec![room.place()]);
    turned(&mut m.bronze, stone + Vec3::new(-1.15, 0.0, 0.25), [(0., 0.12, 0.), (0.05, 0.22, 0.), (0.16, 0.34, 0.), (0.18, 0.33, 0.), (0.08, 0.2, 0.), (0.06, 0., 0.)], 18, gold())?;
    m.lamps.push((stone + Vec3::new(-0.6, 1.1, 0.5), rgb(255, 170, 96), 6., 7.));
    k.lay(m, vec![room.place()])
}

/// Ash off the desert, blown down every shaft and into every corner.
fn ash(k: &mut Works) -> EngineResult<()> {
    for (id, n, big) in [("ash_well", 9, 1.), ("strainers", 6, 0.7), ("little_well", 5, 0.8), ("horse_vault", 6, 0.7), ("dry_cistern", 13, 1.25), ("the_feature", 9, 1.1)] {
        let room = k.room(id)?;
        let mut m = Mesh::new();
        for (i, foot) in k.feet(&room, n, 0.7 * big, 3.).into_iter().enumerate() {
            let half = [k.rng.range([1.5, 2.7]) * big, k.rng.range([1.2, 2.]) * big];
            let high = k.rng.range([0.5, 1.15]) * big;
            let tints = [rgb(226, 230, 244), rgb(164, 166, 180)];
            drift(&mut m, foot.at, half, high, 90 + i as u64, tints)?;
        }
        stone_of(ASH, 3.2, &mut m)?;
        k.show(m, vec![room.place()]);
    }
    deep_ash(k, "dry_cistern", &LINE)?;
    deep_ash(k, "the_feature", &[])
}

/// Ash as deep as a man's knee over a whole floor, in low waves. It thins out
/// along `line` (in shares of the room) and in the ways, where people walk.
fn deep_ash(k: &mut Works, id: &str, line: &[[f32; 2]]) -> EngineResult<()> {
    const STEP: f32 = 0.75;
    let room = k.room(id)?;
    let line: Vec<Vec3> = line.iter().map(|[x, z]| Vec3::new(x * room.size.x, 0., z * room.size.z)).collect();
    let noise = Noise::new(k.rng.next_u64() as u32);
    let fbm = |x: f32, z: f32, size: f32| noise.fbm2(x / size, z / size, 3, 2., 0.5);
    let deep = |x: f32, z: f32| {
        let p = Vec3::new(x, 0., z);
        let off = (line.windows(2))
            .map(|l| {
                let run = l[1] - l[0];
                p.distance(l[0] + run * ((p - l[0]).dot(run) / run.length_squared()).clamp(0., 1.))
            })
            .fold(9., f32::min);
        let waves = fbm(x, z, 6.) * 0.3 + fbm(x + 90., z, 1.4) * 0.06;
        let bank = engine::ease::smoothstep(0.7, 2.2, off);
        (0.24 + waves).clamp(0.12, 0.46) * bank - 0.2 * (1. - bank)
    };
    let mut m = Mesh::new();
    let reach = [room.size.x + 2., room.size.z + 2.];
    let n = reach.map(|r| (2. * r / STEP) as usize);
    let at = |i: usize, j: usize| Vec3::new(i as f32 * STEP - reach[0], 0., j as f32 * STEP - reach[1]);
    let mut ids = std::collections::HashMap::new();
    for i in 0..n[0] {
        for j in 0..n[1] {
            let corners = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
            // Only over the room's own floor, and into the foot of its walls.
            if corners.iter().all(|(a, b)| room.air(at(*a, *b) + Y * 0.7) < 0.05)
                || corners.iter().any(|(a, b)| room.air(at(*a, *b) - Y * 0.6) > 0.)
            {
                continue;
            }
            let mut quad = Vec::with_capacity(4);
            for c in corners {
                if let Some(id) = ids.get(&c) {
                    quad.push(*id);
                    continue;
                }
                let p = at(c.0, c.1);
                let id = m.add_point(p.with_y(deep(p.x, p.z)))?;
                let slope = |d: Vec3| (deep(p.x + d.x, p.z + d.z) - deep(p.x - d.x, p.z - d.z)) / 0.6;
                m.set_point_normal(id, Vec3::new(-slope(X * 0.3), 1., -slope(Z * 0.3)).normalize())?;
                let t = (0.5 + fbm(p.x, p.z + 90., 3.3)).clamp(0., 1.);
                m.set_point_color(id, rgb(226, 230, 244).lerp(rgb(164, 166, 180), t))?;
                ids.insert(c, id);
                quad.push(id);
            }
            m.add_quad(quad[0], quad[1], quad[2], quad[3])?;
        }
    }
    stone_of(ASH, 3.4, &mut m)?;
    k.show(m, vec![room.place()]);
    Ok(())
}
