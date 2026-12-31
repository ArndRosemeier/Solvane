//! The Drowned Dynamo: an engine as tall as a house that stands in black
//! water and still turns out current, and the rooms of the eighteen who mind
//! it. They went down for one shift: a clock with their tags, a table laid for
//! supper, bunks nobody was relieved to.
use super::forms::{dimmed, lathe};
use super::hewn::{block, stone_of, SAWN, SPLIT};
use super::room::Room;
use super::works::{cord, decking, foot_along, roof_over, Foot, Works};
use super::*;
use solvane_areas::noise::Rng;

/// The floor of the hall is the bottom of its water: over it the quays, and
/// the gallery that runs round the hall.
const QUAY: f32 = 0.76;
const GALLERY: f32 = 4.96;
/// Half across and along the basin, and the inner edge of the gallery.
const BASIN: [f32; 2] = [8.4, 9.9];
const EDGE: [f32; 2] = [12.4, 13.9];
/// How many went down.
const HANDS: usize = 18;

fn rust() -> Color {
    rgb(126, 92, 74)
}
fn steel() -> Color {
    rgb(96, 92, 90)
}
/// Bronze that has stood in salt water.
fn green() -> Color {
    rgb(96, 128, 112)
}
fn copper() -> Color {
    rgb(236, 170, 124)
}
fn rubber() -> Color {
    rgb(50, 45, 43)
}
fn china() -> Color {
    rgb(222, 214, 198)
}
fn deal() -> Color {
    rgb(186, 156, 120)
}
fn amber() -> Color {
    rgb(255, 172, 86)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    engine(&mut k)?;
    quays(&mut k)?;
    clocking_in(&mut k)?;
    mess(&mut k)?;
    winding_shop(&mut k)?;
    pump(&mut k)?;
    bunks(&mut k)?;
    offices(&mut k)?;
    super::timekeeper::prepare(&mut k)?;
    switchboard(&mut k)?;
    Ok(k.art)
}

/// Hand a casting over with what of it is copper (`lens`) in worn copper.
fn lay(k: &mut Works, mut m: Casting, places: Vec<Place>) -> EngineResult<()> {
    let mut wire = std::mem::take(&mut m.lens);
    if wire.face_count() > 0 && !places.is_empty() {
        stone_of("aged_brass", 0.8, &mut wire)?;
        wire.set_surface_material(SurfaceMaterial { metallic: 0.35, roughness: 0.42, ..Default::default() });
        k.show(wire, places.clone());
    }
    k.lay(m, places)
}

/// The wall that a look from the middle of a room meets, `inset` before it.
fn at_wall(room: &Room, look: [f32; 2], inset: f32) -> EngineResult<Foot> {
    let look = Vec3::new(look[0], 0., look[1]).normalize();
    foot_along(room, Y * 1.2, look, inset).ok_or_else(|| bad("the night shift needs a wall there"))
}

/// A lamp in a cage of wire, hanging by its hook from `hook`.
fn caged(m: &mut Casting, hook: Vec3, power: f32, reach: f32) -> EngineResult<()> {
    let foot = hook - Y * 0.52;
    turned(&mut m.bronze, foot + Y * 0.34, [(0., 0.12, 0.), (0.04, 0.12, 0.), (0.1, 0.05, 0.), (0.18, 0.02, 0.)], 10, steel())?;
    turned(&mut m.bronze, foot - Y * 0.02, [(0., 0.03, 0.), (0.03, 0.11, 0.), (0.05, 0.11, 0.)], 10, steel())?;
    turned(&mut m.light, foot + Y * 0.04, [(0., 0.05, 0.), (0.08, 0.075, 0.), (0.2, 0.07, 0.), (0.29, 0.03, 0.)], 10, dimmed(amber(), 0.8))?;
    for i in 0..6 {
        let (s, c) = (TAU * i as f32 / 6.).sin_cos();
        let out = Vec3::new(s, 0., c) * 0.108;
        beam(&mut m.bronze, foot + out + Y * 0.02, foot + out + Y * 0.35, 0.013, steel())?;
    }
    hoop(&mut m.bronze, foot + Y * 0.19, X, Z, 0.112, 0.012, steel())?;
    m.lamps.push((foot + Y * 0.18, amber(), power, reach));
    Ok(())
}

/// A lamp on a bracket on the wall behind (-z), 2.5 m up.
fn wall_lamp(m: &mut Casting, power: f32, reach: f32) -> EngineResult<()> {
    let arm = Vec3::new(0., 2.78, 0.3);
    beam(&mut m.bronze, arm - Z * 1.3, arm, 0.05, rust())?;
    beam(&mut m.bronze, arm - Z * 1.1 - Y * 0.42, arm - Z * 0.12, 0.035, rust())?;
    caged(m, arm + Y * 0.01, power, reach)
}

/// A wheel to turn a valve by: its hub, the way of its axle, its size.
fn handwheel(m: &mut Mesh, at: Vec3, axle: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    let a = axle.any_orthonormal_vector();
    let b = axle.cross(a);
    hoop(m, at, a, b, r, r * 0.2, tint)?;
    for i in 0..5 {
        let (s, c) = (TAU * i as f32 / 5.).sin_cos();
        beam(m, at + axle * 0.004, at + (a * s + b * c) * r, r * 0.13, tint)?;
    }
    lathe(m, at - axle * 0.05, [axle, a], &[(0., r * 0.2, 0.), (0.09, r * 0.2, 0.), (0.12, r * 0.1, 0.)], 8, |_| dimmed(tint, 0.8))
}

/// Discs of white china on an iron pin, along `up` from `foot`.
fn insulator(m: &mut Mesh, foot: Vec3, up: Vec3, h: f32) -> EngineResult<()> {
    let mut form = vec![(0., 0.05, 0.)];
    let n = (h / 0.085).round() as usize;
    for i in 0..n {
        let y = 0.02 + 0.085 * i as f32;
        form.extend([(y, 0.06, 0.), (y + 0.02, 0.13, 0.), (y + 0.045, 0.12, 0.), (y + 0.06, 0.06, 0.)]);
    }
    form.push((h + 0.05, 0.03, 0.));
    lathe(m, foot, [up, up.any_orthonormal_vector()], &form, 14, |s| dimmed(china(), 0.86 + 0.05 * (s % 3) as f32))
}

/// Wire wound on wire: a drum along `axis`, bellied, each turn to be seen.
fn winding(m: &mut Mesh, foot: Vec3, axis: Vec3, [r, h]: [f32; 2], tint: Color) -> EngineResult<()> {
    let turns = (h / 0.075).round().max(3.) as usize;
    let step = h / turns as f32;
    let mut form = vec![(0., r * 0.7, 0.)];
    for i in 0..turns {
        let y = step * i as f32;
        let belly = r * (0.86 + 0.14 * (PI * (i as f32 + 0.5) / turns as f32).sin());
        form.extend([(y + step * 0.08, belly - 0.022, 0.), (y + step * 0.35, belly, 0.), (y + step * 0.7, belly, 0.), (y + step * 0.95, belly - 0.022, 0.)]);
    }
    form.push((h, r * 0.7, 0.));
    lathe(m, foot, [axis, axis.any_orthonormal_vector()], &form, 16, |s| dimmed(tint, 0.82 + 0.06 * (s % 4) as f32))
}

/// The dynamo: twenty-eight windings of copper between ribs of green bronze,
/// a belt round its middle, a crown of brushes, eight legs in the water.
fn engine(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    // Legs and the feet they stand on.
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        block(&mut m.stone, out * 2.35 + Y * 0.08, [out.cross(Y), Y, out], Vec3::new(0.42, 0.3, 0.42), rgb(150, 148, 140), SPLIT, &mut k.rng)?;
        turned(&mut m.bronze, out * 2.35 + Y * 0.36, [(0., 0.3, 0.), (0.08, 0.3, 0.), (0.12, 0.2, 0.), (0.95, 0.17, 0.), (1.0, 0.26, 0.), (1.16, 0.26, 0.)], 12, dimmed(rust(), 0.85))?;
        let b = TAU * (i as f32 + 1.5) / 8.;
        let next = Vec3::new(b.sin(), 0., b.cos());
        beam(&mut m.bronze, out * 2.35 + Y * 0.66, next * 2.35 + Y * 1.2, 0.09, dimmed(rust(), 0.7))?;
        m.stops.push((out * 2.35 + Y * 0.75, Vec3::new(0.32, 0.75, 0.32)));
    }
    // The pan under it, the belt round it and the plate over it.
    turned(&mut m.bronze, Y * 1.42, [(0., 1.3, 0.), (0.1, 2.5, 0.), (0.2, 2.72, 0.), (0.34, 2.72, 0.), (0.36, 2.2, 0.)], 40, dimmed(green(), 0.8))?;
    turned(&mut m.bronze, Y * 2.72, [(0., 3.02, 0.), (0.05, 3.36, 0.), (0.12, 3.42, 0.), (0.58, 3.42, 0.), (0.65, 3.36, 0.), (0.7, 3.02, 0.)], 48, green())?;
    for y in [2.8, 3.34] {
        hoop(&mut m.bronze, Y * y, X, Z, 3.4, 0.09, dimmed(rust(), 0.9))?;
    }
    let ribs = 14;
    for i in 0..ribs {
        let a = TAU * i as f32 / ribs as f32;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let b = a + PI / ribs as f32;
        let mid = Vec3::new(b.sin(), 0., b.cos());
        // Below the belt the windings lean in, above it they lean further.
        winding(&mut m.lens, mid * 2.42 + Y * 1.76, (Y + mid * 0.42).normalize(), [0.44, 1.0], dimmed(copper(), 0.72))?;
        winding(&mut m.lens, mid * 2.92 + Y * 3.38, (Y - mid * 0.5).normalize(), [0.5, 1.15], copper())?;
        for [p, q] in [[(2.62, 1.7), (3.32, 2.75)], [(3.34, 3.36), (3.05, 4.1)], [(3.05, 4.1), (2.2, 4.72)]] {
            beam(&mut m.bronze, out * p.0 + Y * p.1, out * q.0 + Y * q.1, 0.24, dimmed(green(), 0.8 + 0.15 * (i % 3) as f32))?;
        }
        boss(&mut m.bronze, out * 3.42 + Y * 3.06, 0.12, dimmed(rust(), 0.8))?;
        if i % 2 == 0 {
            boss(&mut m.bronze, out * 3.05 + Y * 4.12, 0.17, dimmed(green(), 0.75))?;
        }
    }
    // Two trunnions as thick as a barrel.
    for s in BOTH {
        lathe(&mut m.bronze, X * s * 3.36 + Y * 3.07, [X * s, Y], &[(0., 0.56, 0.), (0.2, 0.56, 0.), (0.22, 0.42, 0.), (0.46, 0.4, 0.), (0.47, 0.5, 0.), (0.6, 0.5, 0.), (0.62, 0.2, 0.), (0.76, 0.16, 0.)], 18, |_| dimmed(rust(), 0.9))?;
    }
    // The dark within, so that nobody looks through it.
    turned(&mut m.bronze, Y * 1.7, [(0., 1.95, 0.), (1.1, 2.3, 0.), (1.9, 2.4, 0.), (3.0, 1.7, 0.)], 24, rgb(44, 40, 38))?;
    crown(&mut m)?;
    let top = roof_over(&room, 0., 0.);
    turned(&mut m.bronze, Y * 7.3, [(0., 0.24, 0.), (top - 7.1, 0.24, 0.)], 14, dimmed(steel(), 0.8))?;
    // One body for the whole of it, as round as boxes get.
    for deg in [0., 30., 60.] {
        m.turned.push((Place::new(0., 3.4, 0.).with_yaw_deg(deg), Vec3::new(3.3, 1.95, 0.95)));
        m.turned.push((Place::new(0., 3.4, 0.).with_yaw_deg(deg + 90.), Vec3::new(3.3, 1.95, 0.95)));
    }
    m.lamps.push((Vec3::new(0., 5.6, 4.4), rgb(190, 206, 214), 1.1, 9.));
    lay(k, m, vec![room.place()])?;
    feeders(k, &room)
}

/// What sits on the engine: a drum of brushes, four pots and the top bearing.
fn crown(m: &mut Casting) -> EngineResult<()> {
    turned(&mut m.bronze, Y * 4.62, [(0., 2.3, 0.), (0.1, 2.34, 0.), (0.22, 2.3, 0.), (0.26, 1.5, 0.), (0.7, 1.28, 0.), (0.74, 1.46, 0.), (0.92, 1.46, 0.), (0.96, 0.9, 0.)], 36, green())?;
    winding(&mut m.lens, Y * 5.56, Y, [0.92, 0.72], dimmed(copper(), 0.9))?;
    turned(&mut m.bronze, Y * 6.26, [(0., 1.0, 0.), (0.08, 1.12, 0.), (0.3, 1.12, 0.), (0.36, 0.9, 0.), (0.62, 0.72, 0.), (0.64, 0.5, 0.), (1.02, 0.42, 0.), (1.06, 0.52, 0.), (1.2, 0.52, 0.), (1.24, 0.3, 0.)], 28, dimmed(green(), 0.9))?;
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        turned(&mut m.bronze, out * 1.72 + Y * 4.84, [(0., 0.36, 0.), (0.1, 0.36, 0.), (0.14, 0.27, 0.), (0.9, 0.25, 0.), (0.94, 0.33, 0.), (1.06, 0.33, 0.), (1.2, 0.14, 0.)], 14, dimmed(rust(), 0.95))?;
        beam(&mut m.bronze, out * 1.72 + Y * 5.86, out * 0.8 + Y * 6.4, 0.16, dimmed(rust(), 0.8))?;
        insulator(&mut m.stone, out * 1.72 + Y * 6.0, Y, 0.34)?;
    }
    for i in 0..10 {
        let (s, c) = (TAU * i as f32 / 10.).sin_cos();
        turned(&mut m.bronze, Vec3::new(s, 0., c) * 2.05 + Y * 4.86, [(0., 0.085, 0.), (0.07, 0.085, 0.), (0.08, 0.045, 0.), (0.14, 0.045, 0.)], 6, dimmed(rust(), 0.8))?;
    }
    Ok(())
}

/// The cables from the engine's four pots up to brackets on the walls, in
/// bundles, and from bracket to bracket round the hall.
fn feeders(k: &mut Works, room: &Room) -> EngineResult<()> {
    let mut m = Casting::default();
    let mut black = Mesh::new();
    for (i, [x, z]) in [[1., 0.62], [1., -0.62], [-1., -0.62], [-1., 0.62]].into_iter().enumerate() {
        let from = Vec3::new(x * 1.216, 6.42, z.signum() * 1.216);
        let look = Vec3::new(x, 0., z).normalize();
        let Some(hit) = room.wall(Y * 8.4, look, 40.) else { continue };
        let arm = hit - look * 1.5;
        beam(&mut m.bronze, hit + look * 0.3, arm, 0.22, dimmed(rust(), 0.85))?;
        beam(&mut m.bronze, hit + look * 0.3 - Y * 1.3, arm + look * 0.35 - Y * 0.08, 0.14, dimmed(rust(), 0.7))?;
        let side = look.cross(Y);
        for (j, s) in [-0.32, 0., 0.32].into_iter().enumerate() {
            let pin = arm + look * (0.12 + 0.4 * j as f32) + side * s * 0.3 + Y * 0.1;
            insulator(&mut m.stone, pin, Y, 0.42)?;
            cord(&mut black, from + side * s * 0.4, pin + Y * 0.46, [1.1 + 0.25 * j as f32, 0.05], dimmed(rubber(), 0.9 + 0.12 * j as f32))?;
        }
        // On to the wall's own cable, which hangs down it.
        let down = hit - look * 0.16 + side * 0.5;
        cord(&mut black, arm + look * 0.52 + Y * 0.5, down - Y * 1.8, [0.5, 0.06], rubber())?;
        k.light(Lamp::point(room.place().to_matrix().transform_point3(arm - Y * 0.5 - look * 0.4), amber(), if i % 2 == 0 { 1.5 } else { 1.1 }, 8.5).shadows(false));
        caged(&mut m, arm - Y * 0.1 - look * 0.05, 0.5, 3.)?;
    }
    black.set_surface_material(SurfaceMaterial { roughness: 0.6, ..Default::default() });
    k.show(black, vec![room.place()]);
    lay(k, m, vec![room.place()])
}

/// A line round the hall `half` across and along, as steps of about a metre.
fn round(half: [f32; 2]) -> Vec<Vec3> {
    let [x, z] = half;
    let corners = [[-x, -z], [x, -z], [x, z], [-x, z], [-x, -z]].map(|[x, z]| Vec3::new(x, 0., z));
    let mut line = vec![];
    for ends in corners.windows(2) {
        let n = ends[0].distance(ends[1]).round();
        line.extend((0..n as usize).map(|i| ends[0].lerp(ends[1], i as f32 / n)));
    }
    line.push(corners[0]);
    line
}

/// The edge of the quays: bollards, a rail with gaps, drums of cable, lamps.
/// Round the gallery a rail wherever there is a floor behind it.
fn quays(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    // The gallery's rail: a post where one can stand, a bar from post to post.
    let posts: Vec<_> = (round([EDGE[0] + 0.3, EDGE[1] + 0.3]).into_iter())
        .map(|p| room.floor(p + Y * GALLERY).filter(|f| !room.on_a_way(*f, 2.9)))
        .collect();
    for ends in posts.windows(2) {
        let [Some(a), Some(b)] = ends else { continue };
        for y in [0.55, 1.04] {
            beam(&mut m.bronze, *a + Y * y, *b + Y * (y + 0.004), 0.055, rust())?;
        }
        let mid = (*a + *b) * 0.5;
        m.turned.push((Place::new(mid.x, mid.y + 0.54, mid.z).with_yaw_deg(flat::yaw_along_x(*b - *a)), Vec3::new(a.distance(*b) * 0.5, 0.54, 0.05)));
    }
    for (i, p) in posts.iter().enumerate().take(posts.len() - 1) {
        let Some(p) = p else { continue };
        turned(&mut m.bronze, *p - Y * 0.1, [(0., 0.09, 0.), (0.13, 0.09, 0.), (0.14, 0.035, 0.), (1.12, 0.032, 0.), (1.14, 0.055, 0.), (1.2, 0.03, 0.)], 8, dimmed(rust(), 0.85 + 0.1 * (i % 2) as f32))?;
    }
    // Bollards along the water, with a chain from one to the next here and there.
    let bollards: Vec<_> = (round([BASIN[0] + 0.55, BASIN[1] + 0.55]).into_iter().step_by(4))
        .map(|p| room.floor(p + Y * QUAY).filter(|f| !room.on_a_way(*f, 3.1)))
        .collect();
    for (i, p) in bollards.iter().enumerate() {
        let Some(p) = p else { continue };
        turned(&mut m.bronze, *p - Y * 0.08, [(0., 0.27, 0.), (0.12, 0.27, 0.), (0.14, 0.17, 0.), (0.55, 0.15, 0.), (0.62, 0.25, 0.), (0.74, 0.27, 0.), (0.82, 0.16, 0.)], 14, dimmed(steel(), 0.75))?;
        m.stops.push((*p + Y * 0.37, Vec3::new(0.24, 0.37, 0.24)));
        if let (true, Some(Some(q))) = (i % 3 == 0, bollards.get(i + 1)) {
            cord(&mut m.bronze, *p + Y * 0.5, *q + Y * 0.5, [0.24, 0.03], dimmed(rust(), 0.7))?;
        }
    }
    lay(k, m, vec![room.place()])?;
    // Along the walls under the gallery.
    let quay = |x: f32, z: f32| room.floor(Vec3::new(x, QUAY, z)).ok_or_else(|| bad(format!("no quay at {x}, {z}")));
    let mut m = Casting::default();
    for (x, z, r, deg) in [(-11.3, -5.2, 0.78, 84.), (11.2, -7.4, 0.62, 100.), (11.4, 8.4, 0.8, 78.)] {
        drum(&mut m, quay(x, z)?, r, deg, &mut k.rng)?;
    }
    for (x, z) in [(-11.0, -7.2), (11.2, 6.2), (7.4, 12.8), (-6.8, -12.6)] {
        coil_down(&mut m, quay(x, z)?, k.rng.range([0.42, 0.62]))?;
    }
    for (x, z) in [(-10.9, 4.4), (11.7, -13.0)] {
        lamp_post(&mut m, quay(x, z)?)?;
    }
    lay(k, m, vec![room.place()])
}

/// A lamp in its cage on a post of iron.
fn lamp_post(m: &mut Casting, at: Vec3) -> EngineResult<()> {
    turned(&mut m.bronze, at - Y * 0.08, [(0., 0.22, 0.), (0.12, 0.2, 0.), (0.2, 0.08, 0.), (2.5, 0.05, 0.), (2.52, 0.09, 0.), (2.58, 0.04, 0.)], 10, rust())?;
    beam(&mut m.bronze, at + Y * 2.44, at + Vec3::new(0.34, 2.5, 0.), 0.045, rust())?;
    m.stops.push((at + Y * 1.2, Vec3::new(0.12, 1.2, 0.12)));
    caged(m, at + Vec3::new(0.32, 2.5, 0.), 2.4, 10.)
}

/// A wooden drum of cable on its rims, chocked.
fn drum(m: &mut Casting, at: Vec3, r: f32, deg: f32, rng: &mut Rng) -> EngineResult<()> {
    let (s, c) = deg.to_radians().sin_cos();
    let [u, v] = [Vec3::new(c, 0., -s), Vec3::new(s, 0., c)];
    let wide = r * 0.62;
    for k in BOTH {
        let rim = at + v * k * wide + Y * (r - 0.02);
        lathe(&mut m.enamel, rim - v * 0.045, [v, u], &[(0., 0.05, 0.), (0.001, r, 0.), (0.089, r, 0.), (0.09, 0.05, 0.)], 26, |i| dimmed(deal(), 0.72 + 0.12 * (i % 3) as f32))?;
        hoop(&mut m.bronze, rim, u, Y, r + 0.004, 0.05, dimmed(rust(), 0.8))?;
        let chock = at + v * k * wide + u * r * 0.62;
        beam(&mut m.enamel, chock - Y * 0.12, chock + Y * rng.range([0.12, 0.16]), 0.16, dimmed(deal(), 0.8))?;
    }
    winding(&mut m.bronze, at - v * (wide - 0.05) + Y * (r - 0.02), v, [r * 0.8, wide * 2. - 0.1], rubber())?;
    m.turned.push((Place::new(at.x, at.y + r, at.z).with_yaw_deg(deg), Vec3::new(r * 0.86, r, wide + 0.05)));
    Ok(())
}

/// Cable laid down in a ring, turn on turn.
fn coil_down(m: &mut Casting, at: Vec3, r: f32) -> EngineResult<()> {
    for i in 0..5 {
        let r = r * (1. - 0.07 * (i % 3) as f32);
        let aside = Vec3::new(0.03 * (i % 2) as f32, 0.035 + 0.062 * i as f32, 0.02 * (i % 3) as f32);
        hoop(&mut m.bronze, at + aside, X, Z, r, 0.066, dimmed(rubber(), 0.85 + 0.1 * (i % 2) as f32))?;
    }
    m.stops.push((at + Y * 0.17, Vec3::new(r * 0.85, 0.17, r * 0.85)));
    Ok(())
}

/// The first room: the punch clock and the rack where eighteen tags hang and
/// none was taken off, coats on their hooks.
fn clocking_in(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_0")?;
    // (The rooms are turned about: +x here is west in the world's sense.)
    let mut m = Casting::default();
    let back = -0.42;
    // The clock: a case as tall as a man, a brass face, the slot for the card.
    m.enamel.add_box(Vec3::new(0., 0.95, back + 0.18), Vec3::new(0.62, 2.1, 0.4), dimmed(deal(), 0.75))?;
    for (y, w) in [(0.1, 0.78), (1.98, 0.8), (2.1, 0.66)] {
        m.enamel.add_box(Vec3::new(0., y, back + 0.2), Vec3::new(w, 0.13, 0.52), dimmed(deal(), 0.6))?;
    }
    let face = Vec3::new(0., 1.56, back + 0.385);
    lathe(&mut m.lens, face, [Z, Y], &[(0., 0.27, 0.), (0.04, 0.27, 0.), (0.05, 0.22, 0.)], 24, |_| dimmed(copper(), 0.8))?;
    lathe(&mut m.stone, face + Z * 0.03, [Z, Y], &[(0., 0.215, 0.), (0.03, 0.215, 0.), (0.031, 0.004, 0.)], 24, |_| china())?;
    for (deg, long) in [(12f32, 0.17), (232., 0.11)] {
        let (s, c) = deg.to_radians().sin_cos();
        beam(&mut m.bronze, face + Z * 0.066, face + Vec3::new(s * long, c * long, 0.066), 0.018, rgb(40, 34, 32))?;
    }
    m.lens.add_box(Vec3::new(0., 1.12, back + 0.41), Vec3::new(0.26, 0.09, 0.1), dimmed(copper(), 0.7))?;
    beam(&mut m.bronze, Vec3::new(0.36, 1.2, back + 0.2), Vec3::new(0.52, 0.98, back + 0.46), 0.05, rust())?;
    boss(&mut m.enamel, Vec3::new(0.52, 0.98, back + 0.46), 0.055, rgb(120, 48, 36))?;
    m.stops.push((Vec3::new(0., 1.05, back + 0.2), Vec3::new(0.4, 1.05, 0.28)));
    // The rack beside it.
    m.enamel.add_box(Vec3::new(1.45, 1.35, back + 0.05), Vec3::new(1.5, 1.3, 0.07), dimmed(deal(), 0.7))?;
    for y in [0.68, 2.02] {
        m.enamel.add_box(Vec3::new(1.45, y, back + 0.09), Vec3::new(1.62, 0.09, 0.14), dimmed(deal(), 0.55))?;
    }
    for i in 0..HANDS {
        let hook = Vec3::new(0.87 + 0.232 * (i % 6) as f32, 1.86 - 0.4 * (i / 6) as f32, back + 0.1);
        beam(&mut m.bronze, hook - Z * 0.03, hook + Z * 0.05, 0.016, steel())?;
        lathe(&mut m.lens, hook + Vec3::new(0., -0.1, 0.018), [Z, Y], &[(0., 0.085, 0.), (0.012, 0.085, 0.), (0.013, 0.003, 0.)], 14, |_| dimmed(copper(), 0.75 + 0.1 * (i % 3) as f32))?;
    }
    m.stops.push((Vec3::new(1.45, 1.3, back + 0.05), Vec3::new(0.8, 0.8, 0.1)));
    let clock = at_wall(&room, [0.78, 0.62], 0.42)?.place(&room);
    lay(k, m, vec![clock])?;
    // Coats and a bench along the other side, and the lamps.
    let mut m = Casting::default();
    m.enamel.add_box(Vec3::new(0., 1.82, -0.36), Vec3::new(3.4, 0.16, 0.07), dimmed(deal(), 0.65))?;
    for i in 0..9 {
        let p = Vec3::new(-1.52 + 0.38 * i as f32, 1.8, -0.3);
        beam(&mut m.bronze, p - Z * 0.03, p + Vec3::new(0., 0.05, 0.1), 0.022, steel())?;
        if i % 4 != 3 {
            // A coat that hangs from its loop: shoulders, and a hem that swings out.
            let long = k.rng.range([0.85, 1.1]);
            let tint = dimmed(rgb(92, 88, 82), k.rng.range([0.6, 1.]));
            turned(&mut m.cloth, p + Z * 0.02 - Y * long, [(0., 0.15, 0.03), (long * 0.4, 0.12, 0.02), (long * 0.8, 0.125, 0.01), (long * 0.94, 0.05, 0.), (long, 0.02, 0.)], 14, tint)?;
        }
    }
    bench(&mut m, Vec3::new(0., 0., 0.12), 3.2, 0., &mut k.rng)?;
    let coats = at_wall(&room, [-0.93, 0.36], 0.4)?.place(&room);
    lay(k, m, vec![coats])?;
    let mut m = Casting::default();
    wall_lamp(&mut m, 2.6, 11.)?;
    let lamps = [[-0.9, -0.42], [0.6, 0.86]].map(|l| at_wall(&room, l, 0.3).map(|f| f.place(&room)));
    let lamps = lamps.into_iter().collect::<EngineResult<Vec<_>>>()?;
    lay(k, m, lamps)
}

/// A bench of one plank on two feet, its middle at `at`.
fn bench(m: &mut Casting, at: Vec3, long: f32, deg: f32, rng: &mut Rng) -> EngineResult<()> {
    let (s, c) = deg.to_radians().sin_cos();
    let [u, v] = [Vec3::new(c, 0., -s), Vec3::new(s, 0., c)];
    for k in BOTH {
        let foot = at + u * k * (long * 0.5 - 0.3);
        add_turned_box(&mut m.enamel, foot + Y * 0.17, [u, Y, v], Vec3::new(0.04, 0.26, 0.15), dimmed(deal(), 0.7))?;
    }
    let lift = Y * 0.455;
    add_turned_box(&mut m.enamel, at + lift, [u, (Y + v * rng.range([-0.02, 0.02])).normalize(), v], Vec3::new(long * 0.5, 0.028, 0.17), deal())?;
    m.turned.push((Place::new(at.x, at.y + 0.24, at.z).with_yaw_deg(deg), Vec3::new(long * 0.5, 0.24, 0.17)));
    Ok(())
}

/// A bowl with a spoon beside it.
fn bowl(m: &mut Casting, at: Vec3, rng: &mut Rng) -> EngineResult<()> {
    turned(&mut m.stone, at, [(0., 0.06, 0.), (0.015, 0.07, 0.), (0.075, 0.125, 0.), (0.08, 0.118, 0.), (0.03, 0.07, 0.), (0.029, 0.003, 0.)], 14, dimmed(rgb(196, 178, 150), rng.range([0.7, 1.])))?;
    let a = rng.range([-0.4, 0.4]);
    let (s, c) = a.sin_cos();
    let spoon = at + Vec3::new(0.19, 0.008, 0.);
    beam(&mut m.bronze, spoon - Vec3::new(s, 0., c) * 0.07, spoon + Vec3::new(s, 0., c) * 0.08, 0.014, china())
}

/// The mess: one long table laid for eighteen, and a chair at its head with a
/// bowl that has always gone cold.
fn mess(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let mut m = Casting::default();
    let long = 6.6;
    for s in [-1., 0., 1.] {
        for z in BOTH {
            beam(&mut m.enamel, Vec3::new(s * 2.8 - 0.05, -0.1, z * 0.38), Vec3::new(s * 2.8 + 0.05, 0.7, z * 0.3), 0.13, dimmed(deal(), 0.65))?;
        }
        beam(&mut m.enamel, Vec3::new(s * 2.8, 0.68, -0.46), Vec3::new(s * 2.8, 0.68, 0.46), 0.1, dimmed(deal(), 0.6))?;
    }
    for z in [-0.375, -0.125, 0.125, 0.375] {
        let tip = k.rng.range([-0.006, 0.006]);
        m.enamel.add_box(Vec3::new(k.rng.range([-0.06, 0.06]), 0.76 + tip, z), Vec3::new(long, 0.06, 0.238), dimmed(deal(), k.rng.range([0.72, 1.])))?;
    }
    for i in 0..HANDS {
        let z = if i % 2 == 0 { -0.32 } else { 0.32 };
        bowl(&mut m, Vec3::new(-2.96 + 0.74 * (i / 2) as f32, 0.794, z), &mut k.rng)?;
    }
    // The last place, at the head.
    let head = Vec3::new(-3.1 + 0.0, 0.796, 0.);
    bowl(&mut m, head, &mut k.rng)?;
    m.stops.push((Y * 0.4, Vec3::new(long * 0.5, 0.4, 0.5)));
    for z in BOTH {
        bench(&mut m, Vec3::new(0., 0., z * 0.98), 6.2, 0., &mut k.rng)?;
    }
    chair(&mut m, Vec3::new(-4.05, 0., 0.))?;
    // Lamps over the table.
    for x in [-1.9, 1.9] {
        let top = roof_over(&room, x, 0.);
        cord(&mut m.bronze, Vec3::new(x, top + 0.1, 0.), Vec3::new(x, 2.75, 0.), [0., 0.014], rubber())?;
        caged(&mut m, Vec3::new(x, 2.8, 0.), 2.1, 9.)?;
    }
    lay(k, m, vec![room.place()])?;
    // The kettle on its stove, cold.
    let mut m = Casting::default();
    m.bronze.add_box(Y * 0.48, Vec3::new(1.5, 0.7, 0.8), steel())?;
    m.bronze.add_box(Y * 0.86, Vec3::new(1.62, 0.07, 0.9), dimmed(steel(), 0.8))?;
    for x in BOTH {
        for z in BOTH {
            beam(&mut m.bronze, Vec3::new(x * 0.64, -0.08, z * 0.32), Vec3::new(x * 0.62, 0.18, z * 0.3), 0.09, dimmed(steel(), 0.7))?;
        }
        m.bronze.add_box(Vec3::new(x * 0.36, 0.5, 0.41), Vec3::new(0.5, 0.36, 0.05), dimmed(rust(), 0.8))?;
        boss(&mut m.bronze, Vec3::new(x * 0.16, 0.52, 0.46), 0.03, steel())?;
    }
    turned(&mut m.bronze, Vec3::new(-0.36, 0.9, 0.), [(0., 0.26, 0.), (0.06, 0.34, 0.), (0.4, 0.35, 0.), (0.44, 0.38, 0.), (0.46, 0.33, 0.), (0.32, 0.31, 0.), (0.3, 0.004, 0.)], 20, dimmed(rust(), 0.7))?;
    turned(&mut m.lens, Vec3::new(0.42, 0.9, -0.05), [(0., 0.15, 0.), (0.16, 0.17, 0.), (0.24, 0.1, 0.), (0.27, 0.03, 0.)], 16, dimmed(copper(), 0.8))?;
    let flue = roof_over(&room, 0., 0.).min(5.);
    turned(&mut m.bronze, Vec3::new(0., 0.88, -0.28), [(0., 0.13, 0.), (0.1, 0.13, 0.), (0.12, 0.1, 0.), (flue, 0.1, 0.)], 12, dimmed(steel(), 0.7))?;
    m.stops.push((Y * 0.5, Vec3::new(0.8, 0.5, 0.45)));
    let stove = at_wall(&room, [-0.75, 0.66], 0.72)?.place(&room);
    lay(k, m, vec![stove])
}

/// A chair with arms, looking along +x.
fn chair(m: &mut Casting, at: Vec3) -> EngineResult<()> {
    for x in BOTH {
        for z in BOTH {
            let up = if x < 0. { 1.16 } else { 0.665 };
            beam(&mut m.enamel, at + Vec3::new(x * 0.24, -0.06, z * 0.25), at + Vec3::new(x * 0.25, up, z * 0.25), 0.06, dimmed(deal(), 0.7))?;
        }
        beam(&mut m.enamel, at + Vec3::new(-0.27, 0.68, x * 0.256), at + Vec3::new(0.3, 0.68, x * 0.256), 0.055, dimmed(deal(), 0.8))?;
    }
    m.enamel.add_box(at + Y * 0.45, Vec3::new(0.54, 0.05, 0.56), deal())?;
    for y in [0.74, 0.92, 1.08] {
        m.enamel.add_box(at + Vec3::new(-0.262, y, 0.), Vec3::new(0.03, 0.1, 0.5), dimmed(deal(), 0.85))?;
    }
    m.stops.push((at + Y * 0.5, Vec3::new(0.3, 0.5, 0.3)));
    Ok(())
}

/// The winding shop: a lathe where a coil is half wound, drums along the
/// walls, finished coils on the floor.
fn winding_shop(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_4")?;
    let mut m = Casting::default();
    // The bed of the lathe, two heads, the coil between them.
    for x in BOTH {
        m.bronze.add_box(Vec3::new(x * 1.3, 0.36, 0.), Vec3::new(0.3, 0.9, 0.62), steel())?;
        m.bronze.add_box(Vec3::new(x * 1.32, 1.12, 0.), Vec3::new(0.34, 0.5, 0.4), dimmed(steel(), 0.8))?;
    }
    for z in BOTH {
        beam(&mut m.bronze, Vec3::new(-1.6, 0.84, z * 0.2), Vec3::new(1.6, 0.84, z * 0.2), 0.12, dimmed(rust(), 0.9))?;
    }
    lathe(&mut m.bronze, Vec3::new(-1.2, 1.22, 0.), [X, Y], &[(0., 0.05, 0.), (2.4, 0.05, 0.)], 10, |_| steel())?;
    winding(&mut m.lens, Vec3::new(-0.62, 1.22, 0.), X, [0.34, 0.82], copper())?;
    for x in [-0.66, 0.24] {
        lathe(&mut m.enamel, Vec3::new(x, 1.22, 0.), [X, Y], &[(0., 0.05, 0.), (0.001, 0.44, 0.), (0.045, 0.44, 0.), (0.046, 0.05, 0.)], 20, |_| dimmed(deal(), 0.8))?;
    }
    handwheel(&mut m.bronze, Vec3::new(1.62, 1.2, 0.), X, 0.42, dimmed(rust(), 0.9))?;
    m.stops.push((Y * 0.72, Vec3::new(1.65, 0.72, 0.45)));
    // The wire it is wound from comes off a drum behind it.
    drum(&mut m, Vec3::new(0.3, 0., 1.7), 0.6, 90., &mut k.rng)?;
    cord(&mut m.lens, Vec3::new(0.1, 1.54, 0.05), Vec3::new(0.3, 1.04, 1.64), [0.05, 0.016], copper())?;
    let mut at = room.place();
    at.position = at.to_matrix().transform_point3(Vec3::new(4.2, 0., 1.2));
    lay(k, m, vec![at.with_yaw_deg(room.place().yaw_degrees + 76.)])?;
    let feet = k.feet(&room, 15, 1.05, 3.1);
    let mut m = Casting::default();
    drum(&mut m, Vec3::ZERO, 0.86, 90., &mut k.rng)?;
    let drums: Vec<_> = feet.iter().step_by(4).take(3).map(|f| f.place(&room)).collect();
    lay(k, m, drums)?;
    let mut m = Casting::default();
    for (x, z, r, tint) in [(-0.5, 0., 0.36, copper()), (0.38, -0.12, 0.42, dimmed(copper(), 0.75)), (0.1, 0.72, 0.3, dimmed(copper(), 0.9))] {
        winding(&mut m.lens, Vec3::new(x, -0.02, z), Y, [r, 0.34], tint)?;
        m.stops.push((Vec3::new(x, 0.17, z), Vec3::new(r * 0.8, 0.17, r * 0.8)));
    }
    winding(&mut m.lens, Vec3::new(-0.06, 0.33, -0.08), Y, [0.34, 0.3], dimmed(copper(), 0.85))?;
    let coils: Vec<_> = feet.iter().skip(2).step_by(4).take(2).map(|f| f.place(&room)).collect();
    lay(k, m, coils)?;
    let racks: Vec<_> = feet.iter().skip(10).step_by(3).take(2).map(|f| f.place(&room)).collect();
    spools(k, racks)?;
    hung_over_the_work(k, &room)?;
    let mut m = Casting::default();
    wall_lamp(&mut m, 2.7, 11.)?;
    let feet = k.feet(&room, 15, 0.3, 2.6);
    let lamps: Vec<_> = feet.iter().skip(1).step_by(4).take(3).map(|f| f.place(&room)).collect();
    lay(k, m, lamps)
}

/// A rack of spools along the wall: three boards, the wire on them thick and thin.
fn spools(k: &mut Works, racks: Vec<Place>) -> EngineResult<()> {
    let mut m = Casting::default();
    for x in BOTH {
        for z in BOTH {
            beam(&mut m.enamel, Vec3::new(x * 1.2, -0.1, z * 0.24 - 0.5), Vec3::new(x * 1.2, 2.1, z * 0.24 - 0.5), 0.09, dimmed(deal(), 0.75))?;
        }
    }
    for y in [0.32, 1.02, 1.72] {
        m.enamel.add_box(Vec3::new(0., y, -0.5), Vec3::new(2.56, 0.06, 0.56), dimmed(deal(), k.rng.range([0.75, 1.])))?;
        let mut x = -1.0;
        while x < 0.95 {
            let (r, h) = (k.rng.range([0.1, 0.17]), k.rng.range([0.2, 0.36]));
            if k.rng.chance(0.8) {
                let foot = Vec3::new(x + r, y + 0.025, k.rng.range([-0.56, -0.44]));
                turned(&mut m.enamel, foot, [(0., r + 0.03, 0.), (0.03, r + 0.03, 0.), (0.031, 0.03, 0.)], 16, dimmed(deal(), 0.8))?;
                let tint = [copper(), dimmed(copper(), 0.7), dimmed(copper(), 0.88)][(k.rng.f32() * 3.) as usize % 3];
                winding(&mut m.lens, foot + Y * 0.028, Y, [r, h], tint)?;
                turned(&mut m.enamel, foot + Y * (h + 0.022), [(0., 0.03, 0.), (0.001, r + 0.03, 0.), (0.03, r + 0.03, 0.), (0.031, 0.02, 0.)], 16, dimmed(deal(), 0.8))?;
            }
            x += 2. * r + 0.12;
        }
    }
    m.stops.push((Vec3::new(0., 1., -0.5), Vec3::new(1.26, 1., 0.3)));
    lay(k, m, racks)
}

/// Two lamps over the lathe, and a finished coil in its slings on the hoist.
fn hung_over_the_work(k: &mut Works, room: &Room) -> EngineResult<()> {
    let mut m = Casting::default();
    for (x, z) in [(3.4, -0.4), (4.4, 2.8)] {
        let top = roof_over(room, x, z);
        cord(&mut m.bronze, Vec3::new(x, top + 0.1, z), Vec3::new(x, 2.75, z), [0., 0.014], rubber())?;
        caged(&mut m, Vec3::new(x, 2.8, z), 2.6, 9.)?;
    }
    let at = Vec3::new(1.2, 0.8, -2.2);
    let top = roof_over(room, at.x, at.z);
    winding(&mut m.lens, at, Y, [0.56, 0.62], copper())?;
    for y in [-0.03, 0.62] {
        turned(&mut m.bronze, at + Y * y, [(0., 0.05, 0.), (0.001, 0.5, 0.), (0.035, 0.5, 0.), (0.036, 0.05, 0.)], 20, dimmed(rust(), 0.9))?;
    }
    let hook = at + Y * 1.5;
    for i in 0..3 {
        let (s, c) = (TAU * i as f32 / 3.).sin_cos();
        cord(&mut m.bronze, at + Vec3::new(s * 0.44, 0.64, c * 0.44), hook, [0., 0.018], steel())?;
    }
    turned(&mut m.bronze, hook - Y * 0.04, [(0., 0.05, 0.), (0.1, 0.09, 0.), (0.3, 0.13, 0.), (0.42, 0.05, 0.)], 12, dimmed(rust(), 0.9))?;
    cord(&mut m.bronze, hook + Y * 0.34, Vec3::new(at.x, top + 0.1, at.z), [0., 0.03], steel())?;
    m.stops.push((at + Y * 0.1, Vec3::new(0.48, 0.9, 0.48)));
    lay(k, m, vec![room.place()])
}

/// The pump that lost: two barrels, their rods, valves, and the pipe that
/// goes up into the roof.
fn pump(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_5")?;
    let mut m = Casting::default();
    let at = Vec3::new(4.9, 0., 0.6);
    m.stone.add_box(at + Y * 0.12, Vec3::new(1.9, 0.5, 3.), rgb(150, 148, 140))?;
    for z in BOTH {
        let p = at + Z * z * 0.85;
        turned(&mut m.bronze, p + Y * 0.36, [(0., 0.6, 0.), (0.12, 0.6, 0.), (0.14, 0.46, 0.), (1.5, 0.46, 0.), (1.52, 0.6, 0.), (1.66, 0.6, 0.), (1.7, 0.3, 0.), (1.86, 0.2, 0.)], 22, green())?;
        for i in 0..8 {
            let (s, c) = (TAU * i as f32 / 8.).sin_cos();
            boss(&mut m.bronze, p + Vec3::new(s * 0.53, 2.03, c * 0.53), 0.05, dimmed(rust(), 0.8))?;
        }
        turned(&mut m.bronze, p + Y * 2.1, [(0., 0.08, 0.), (0.9 + 0.35 * z, 0.08, 0.)], 10, steel())?;
        beam(&mut m.bronze, p + Y * (3. + 0.35 * z), at + Y * 3.02, 0.16, dimmed(rust(), 0.9))?;
        m.stops.push((p + Y * 1.1, Vec3::new(0.48, 1.1, 0.48)));
    }
    // The post the beam rocks on, and the main.
    beam(&mut m.bronze, at + X * 0.02, at + Vec3::new(0.02, 3.1, 0.), 0.26, dimmed(rust(), 0.8))?;
    let top = roof_over(&room, at.x + 1., at.z);
    turned(&mut m.bronze, at + Vec3::new(1., 0.2, 0.), [(0., 0.34, 0.), (0.1, 0.34, 0.), (0.12, 0.25, 0.), (1.6, 0.25, 0.), (1.62, 0.34, 0.), (1.76, 0.34, 0.), (1.78, 0.25, 0.), (top, 0.25, 0.)], 16, dimmed(green(), 0.85))?;
    m.stops.push((at + Vec3::new(1., 1.5, 0.), Vec3::new(0.26, 1.5, 0.26)));
    for (y, z) in [(1.25, -0.02), (2.5, 0.5)] {
        handwheel(&mut m.bronze, at + Vec3::new(0.56, y, z * 0.3), -X, 0.24, rgb(132, 56, 42))?;
        beam(&mut m.bronze, at + Vec3::new(0.56, y, z * 0.3), at + Vec3::new(0.9, y, z * 0.3), 0.07, steel())?;
    }
    for (x, z, power) in [(2.7, -0.9, 2.8), (-3., 1.8, 2.2)] {
        let top = roof_over(&room, x, z);
        cord(&mut m.bronze, Vec3::new(x, top + 0.1, z), Vec3::new(x, 3.15, z), [0., 0.014], rubber())?;
        caged(&mut m, Vec3::new(x, 3.2, z), power, 10.)?;
    }
    lay(k, m, vec![room.place()])?;
    let mut m = Casting::default();
    wall_lamp(&mut m, 2.6, 10.)?;
    let lamp = at_wall(&room, [0.85, 0.72], 0.3)?.place(&room);
    lay(k, m, vec![lamp])
}

/// Bunks for eighteen, two high, a few still made.
fn bunks(k: &mut Works) -> EngineResult<()> {
    let room = k.room("bunk_room")?;
    // Not before the loose brick, nor where the office was walled off.
    let kept = |f: &Foot| [Vec3::new(3.9, 0., 5.4), Vec3::new(-5.6, 0., -1.4)].iter().all(|p| flat::dist(f.at, *p) > 2.1);
    let feet: Vec<_> = k.feet(&room, 17, 0.62, 3.1).into_iter().filter(|f| kept(f)).collect();
    if feet.len() < 5 {
        return Err(bad("the bunk room has no walls for its bunks"));
    }
    let along: Vec<_> = feet.iter().take(HANDS / 2).map(|f| (f.at, f.place(&room))).collect();
    let mut stand: Vec<Place> = along.iter().map(|(_, p)| *p).collect();
    // The rest stand free, clear of the ways through.
    let free = [([-3.2, -4.2], 4.), ([3., -3.4], -3.), ([3., -5.8], 5.), ([-3.4, 3.], -6.), ([3.2, 2.9], 2.)];
    for ([x, z], turn) in free {
        let at = Vec3::new(x, 0., z);
        if along.iter().any(|(b, _)| flat::dist(*b, at) < 2.3) {
            continue;
        }
        let mut place = room.place();
        place.position = place.to_matrix().transform_point3(at);
        stand.push(place.with_yaw_deg(room.place().yaw_degrees + turn));
    }
    for (i, place) in stand.into_iter().enumerate() {
        let mut m = Casting::default();
        for x in BOTH {
            for z in BOTH {
                beam(&mut m.enamel, Vec3::new(x * 0.98, -0.1, z * 0.4), Vec3::new(x * 0.98, 1.95, z * 0.4), 0.09, dimmed(deal(), 0.7))?;
            }
        }
        for (j, y) in [0.45, 1.35].into_iter().enumerate() {
            for z in BOTH {
                beam(&mut m.enamel, Vec3::new(-1., y - 0.05, z * 0.39), Vec3::new(1., y - 0.05, z * 0.39), 0.08, dimmed(deal(), 0.8))?;
            }
            decking(&mut m.enamel, Vec3::new(-0.93, y + 0.03, 0.), Vec3::new(0.93, y + 0.03, 0.), 0.8, 0., deal(), &mut k.rng)?;
            // A blanket, folded or thrown back.
            let tint = dimmed([rgb(108, 96, 84), rgb(84, 92, 96), rgb(112, 84, 70)][(i + j) % 3], k.rng.range([0.7, 1.]));
            let half = if (i + j) % 3 == 0 { Vec3::new(0.24, 0.07, 0.3) } else { Vec3::new(0.86, 0.045, 0.34) };
            add_turned_box(&mut m.cloth, Vec3::new(half.x - 0.88, y + 0.1 + half.y * 0.5, 0.), [X, Y, Z], half, tint)?;
        }
        m.stops.push((Y * 0.95, Vec3::new(1.02, 0.95, 0.42)));
        lay(k, m, vec![place])?;
    }
    let mut m = Casting::default();
    for z in [-3.2, 3.4] {
        let top = roof_over(&room, 0., z);
        cord(&mut m.bronze, Vec3::new(0., top + 0.1, z), Vec3::new(0., 2.85, z), [0., 0.014], rubber())?;
        caged(&mut m, Vec3::new(0., 2.9, z), 1.7, 8.)?;
    }
    lay(k, m, vec![room.place()])
}

/// The two rooms nobody was told about: the paymaster's and the cook's.
fn offices(k: &mut Works) -> EngineResult<()> {
    let room = k.room("pay_office")?;
    let mut m = Casting::default();
    // A desk with a slope, the safe beside it, the chair pushed back.
    for x in BOTH {
        m.enamel.add_box(Vec3::new(x * 0.62, 0.34, 0.), Vec3::new(0.42, 0.84, 0.66), dimmed(deal(), 0.62))?;
        for y in [0.2, 0.44, 0.66] {
            boss(&mut m.lens, Vec3::new(x * 0.62, y, 0.345), 0.024, copper())?;
        }
    }
    m.enamel.add_box(Y * 0.79, Vec3::new(1.8, 0.07, 0.8), dimmed(deal(), 0.8))?;
    m.cloth.add_box(Vec3::new(-0.2, 0.84, 0.05), Vec3::new(0.5, 0.05, 0.36), rgb(116, 104, 84))?;
    turned(&mut m.lens, Vec3::new(0.6, 0.826, -0.12), [(0., 0.09, 0.), (0.02, 0.09, 0.), (0.03, 0.02, 0.), (0.34, 0.016, 0.), (0.35, 0.09, 0.), (0.44, 0.06, 0.)], 12, dimmed(copper(), 0.7))?;
    m.lamps.push((Vec3::new(0.6, 1.5, 0.3), amber(), 1.3, 6.));
    turned(&mut m.light, Vec3::new(0.6, 1.262, -0.12), [(0., 0.045, 0.), (0.05, 0.035, 0.), (0.1, 0.006, 0.)], 10, dimmed(amber(), 0.7))?;
    m.stops.push((Y * 0.42, Vec3::new(0.92, 0.42, 0.42)));
    m.bronze.add_box(Vec3::new(1.55, 0.5, -0.02), Vec3::new(0.8, 1.2, 0.7), dimmed(steel(), 0.8))?;
    handwheel(&mut m.bronze, Vec3::new(1.55, 0.62, 0.4), Z, 0.13, rust())?;
    m.stops.push((Vec3::new(1.55, 0.55, 0.), Vec3::new(0.42, 0.55, 0.36)));
    let desk = at_wall(&room, [-0.2, -1.], 0.75)?.place(&room);
    lay(k, m, vec![desk])?;
    let room = k.room("larder")?;
    let mut m = Casting::default();
    for x in BOTH {
        beam(&mut m.enamel, Vec3::new(x * 0.95, -0.1, 0.18), Vec3::new(x * 0.95, 1.9, 0.18), 0.08, dimmed(deal(), 0.7))?;
        beam(&mut m.enamel, Vec3::new(x * 0.95, -0.1, -0.18), Vec3::new(x * 0.95, 1.9, -0.18), 0.08, dimmed(deal(), 0.7))?;
    }
    for (j, y) in [0.36, 0.98, 1.6].into_iter().enumerate() {
        m.enamel.add_box(Vec3::new(0., y, 0.), Vec3::new(2.06, 0.05, 0.46), dimmed(deal(), 0.8 + 0.07 * j as f32))?;
        for i in 0..6 {
            if !k.rng.chance(0.75) {
                continue;
            }
            let p = Vec3::new(-0.78 + 0.31 * i as f32, y + 0.022, k.rng.range([-0.05, 0.05]));
            let (r, h) = (k.rng.range([0.09, 0.13]), k.rng.range([0.18, 0.3]));
            turned(&mut m.stone, p, [(0., r * 0.7, 0.), (h * 0.4, r, 0.), (h * 0.8, r * 0.85, 0.), (h * 0.9, r * 0.6, 0.), (h, r * 0.7, 0.), (h + 0.01, 0.004, 0.)], 12, dimmed(rgb(190, 146, 112), k.rng.range([0.6, 1.])))?;
        }
    }
    m.stops.push((Y * 0.9, Vec3::new(1.02, 0.9, 0.24)));
    let feet = k.feet(&room, 9, 0.42, 2.2);
    let shelves: Vec<_> = feet.iter().step_by(3).take(2).map(|f| f.place(&room)).collect();
    lay(k, m, shelves)?;
    let mut m = Casting::default();
    let top = roof_over(&room, 0., 0.);
    cord(&mut m.bronze, Y * (top + 0.1), Y * 2.6, [0., 0.012], rubber())?;
    caged(&mut m, Y * 2.65, 1.3, 6.)?;
    // Strings of onions from the roof.
    for (x, z) in [(1.2, 0.9), (0.7, -1.3), (-1.1, 1.1)] {
        let top = roof_over(&room, x, z);
        cord(&mut m.enamel, Vec3::new(x, top + 0.1, z), Vec3::new(x, 2.05, z), [0., 0.012], rgb(150, 126, 88))?;
        for i in 0..9 {
            let a = 2.4 * i as f32;
            boss(&mut m.stone, Vec3::new(x + a.sin() * 0.06, 2.1 + 0.075 * i as f32, z + a.cos() * 0.06), 0.055, dimmed(rgb(208, 150, 96), 0.75 + 0.1 * (i % 3) as f32))?;
        }
    }
    lay(k, m, vec![room.place()])
}

/// The board by the timekeeper's wheel: slate, dials, and knife switches, all
/// of them closed.
fn switchboard(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_6")?;
    let mut m = Casting::default();
    for x in [-1.62, 0., 1.62] {
        beam(&mut m.bronze, Vec3::new(x, -0.1, -0.3), Vec3::new(x, 2.7, -0.3), 0.14, dimmed(rust(), 0.85))?;
    }
    for x in BOTH {
        block(&mut m.stone, Vec3::new(x * 0.81, 1.55, -0.16), [X, Y, Z], Vec3::new(0.77, 0.95, 0.05), rgb(112, 116, 120), SAWN, &mut k.rng)?;
    }
    let front = -0.1;
    for i in 0..6 {
        let x = -1.35 + 0.54 * i as f32;
        let dial = Vec3::new(x, 2.2, front);
        lathe(&mut m.lens, dial, [Z, Y], &[(0., 0.17, 0.), (0.07, 0.17, 0.), (0.08, 0.14, 0.)], 18, |_| dimmed(copper(), 0.75))?;
        lathe(&mut m.stone, dial + Z * 0.056, [Z, Y], &[(0., 0.138, 0.), (0.03, 0.138, 0.), (0.031, 0.003, 0.)], 18, |_| china())?;
        let (s, c) = (k.rng.range([0.7, 1.2])).sin_cos();
        beam(&mut m.bronze, dial + Z * 0.092, dial + Vec3::new(s * 0.11, c * 0.11, 0.092), 0.012, rgb(150, 40, 30))?;
        // The switch: two jaws, the blade in them, the handle down.
        for y in [1.15, 1.6] {
            m.lens.add_box(Vec3::new(x, y, front + 0.05), Vec3::new(0.12, 0.09, 0.1), dimmed(copper(), 0.8))?;
        }
        beam(&mut m.lens, Vec3::new(x, 1.13, front + 0.115), Vec3::new(x, 1.66, front + 0.115), 0.045, copper())?;
        beam(&mut m.enamel, Vec3::new(x, 1.12, front + 0.12), Vec3::new(x, 0.95, front + 0.24), 0.05, rgb(60, 42, 36))?;
    }
    m.stops.push((Vec3::new(0., 1.3, -0.2), Vec3::new(1.7, 1.3, 0.2)));
    m.lamps.push((Vec3::new(0., 2.7, 1.3), rgb(196, 214, 230), 1.2, 7.));
    let board = at_wall(&room, [-0.66, 0.75], 0.5)?.place(&room);
    lay(k, m, vec![board.clone()])?;
    let mut m = Casting::default();
    wall_lamp(&mut m, 2.6, 12.)?;
    let feet = [[0.75, -0.66], [-0.8, -0.6], [0.72, 0.7]].map(|l| at_wall(&room, l, 0.3).map(|f| f.place(&room)));
    lay(k, m, feet.into_iter().collect::<EngineResult<Vec<_>>>()?)?;
    let mut m = Casting::default();
    for (x, z) in [(-5.2, 2.6), (5.2, 2.6), (-5.4, -4.2), (5.4, -4.2)] {
        let top = roof_over(&room, x, z);
        cord(&mut m.bronze, Vec3::new(x, top + 0.1, z), Vec3::new(x, 3.55, z), [0., 0.014], rubber())?;
        caged(&mut m, Vec3::new(x, 3.6, z), 3.2, 13.)?;
    }
    lay(k, m, vec![room.place()])?;
    cells(k, &room, board.position)
}

/// What the engine fills when nobody draws on it: jars of acid on racks along
/// the walls, joined pole to pole, and the cables from them to the wheel.
fn cells(k: &mut Works, room: &Room, board: Vec3) -> EngineResult<()> {
    let frame = room.place().to_matrix();
    let taken = |f: &Foot| flat::dist(frame.transform_point3(f.at), board) < 3.6;
    let feet: Vec<_> = k.feet(room, 19, 0.62, 3.4).into_iter().filter(|f| !taken(f)).collect();
    if feet.len() < 5 {
        return Err(bad("the timekeeper's room has no walls for its cells"));
    }
    for (i, f) in feet.iter().step_by(2).take(5).enumerate() {
        let mut m = Casting::default();
        for x in BOTH {
            for z in BOTH {
                beam(&mut m.enamel, Vec3::new(x * 1.12, -0.1, z * 0.26), Vec3::new(x * 1.12, 1.12, z * 0.26), 0.1, dimmed(deal(), 0.7))?;
            }
        }
        for y in [0.3, 1.1] {
            m.enamel.add_box(Y * y, Vec3::new(2.5, 0.08, 0.72), dimmed(deal(), 0.85))?;
            let mut last: Option<Vec3> = None;
            for j in 0..6 {
                let foot = Vec3::new(-1. + 0.4 * j as f32, y + 0.035, k.rng.range([-0.05, 0.05]));
                if k.rng.chance(0.12) {
                    last = None;
                    continue;
                }
                let glaze = dimmed(rgb(150, 122, 92), k.rng.range([0.7, 1.1]).min(1.));
                turned(&mut m.stone, foot, [(0., 0.14, 0.), (0.02, 0.155, 0.), (0.4, 0.15, 0.), (0.44, 0.12, 0.), (0.47, 0.13, 0.), (0.471, 0.03, 0.)], 14, glaze)?;
                let pole = foot + Y * 0.56;
                turned(&mut m.lens, foot + Y * 0.45, [(0., 0.035, 0.), (0.11, 0.03, 0.), (0.13, 0.05, 0.), (0.15, 0.02, 0.)], 8, copper())?;
                if let Some(a) = last {
                    cord(&mut m.lens, a, pole, [-0.05, 0.016], dimmed(copper(), 0.8))?;
                }
                last = Some(pole);
            }
        }
        // Up the wall and over to the axle.
        let top = Vec3::new(0.9 - 0.3 * i as f32, 3.6, -0.5);
        insulator(&mut m.stone, top, Z, 0.3)?;
        cord(&mut m.bronze, Vec3::new(top.x, 1.6, -0.1), top + Z * 0.3, [0.05, 0.03], rubber())?;
        m.stops.push((Y * 0.8, Vec3::new(1.25, 0.8, 0.36)));
        let place = f.place(room);
        let hub = (frame.inverse() * place.to_matrix()).inverse().transform_point3(super::timekeeper::axle());
        cord(&mut m.bronze, top + Z * 0.3, hub, [0.7, 0.03], rubber())?;
        lay(k, m, vec![place])?;
    }
    Ok(())
}
