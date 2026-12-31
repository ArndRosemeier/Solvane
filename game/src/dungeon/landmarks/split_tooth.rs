//! Split-Tooth Ravine: a cleft roofed with fallen pines and silk, the bears'
//! den in its side, and what the widow has put by for the winter.
use super::forms::dimmed;
use super::hewn::{axes, block};
use super::low_shift::hung;
use super::room::Room;
use super::wild::{across, cocoon, fallen, nest, web};
use super::works::{jar, roof_over, Works};
use super::*;
use solvane_areas::noise::Rng;

fn granite() -> [Color; 2] {
    [rgb(214, 220, 232), rgb(164, 170, 184)]
}
/// Pines that fell long enough ago to lose their bark.
fn grey_pine() -> Color {
    rgb(184, 174, 162)
}
fn honey() -> Color {
    rgb(206, 136, 62)
}

/// How far each open room is strung over: (room, trunks, webs, catch).
const CLEFTS: [(&str, usize, usize, usize); 3] = [("first_cleft", 6, 2, 1), ("larder", 7, 4, 11), ("widows_court", 9, 4, 6)];

pub(super) fn prepare(mut k: Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<Art> {
    wedge(&mut k)?;
    let mut silk = Mesh::new();
    let hub = k.room("larder")?.mid;
    for (id, trunks, webs, catch) in CLEFTS {
        roofed(&mut k, id, [trunks, webs, catch], land, &mut silk, hub)?;
    }
    corridors(&mut k, land, &mut silk, hub)?;
    den(&mut k)?;
    winter_den(&mut k)?;
    old_crack(&mut k, &mut silk, hub)?;
    honey_hall(&mut k)?;
    perch(&mut k)?;
    dowry(&mut k, &mut silk, hub)?;
    cellar(&mut k, &mut silk, hub)?;
    court(&mut k, land, &mut silk, hub)?;
    super::finish::cloth()?.apply_triplanar(&mut silk)?;
    // A mesh is drawn by how far its place is: the silk's is among its rooms.
    k.show(silk, vec![Place::new(hub.x, hub.y, hub.z)]);
    boulders(&mut k)?;
    Ok(k.art)
}

/// The room's own metres into those about `hub`, for silk that is one mesh.
fn gather(silk: &mut Mesh, part: &Mesh, room: &Room, hub: Vec3) -> EngineResult<()> {
    // The open rooms and the cellar lie square to the world.
    debug_assert_eq!(room.place().yaw_degrees, 0.);
    silk.append_translated(part, room.mid - hub)
}

/// The boulder that came down with the ridge and stuck: one walks in under it.
fn wedge(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    let tilted = |yaw: f32, roll: f32| {
        let [x, _, z] = axes(yaw);
        let r = roll.to_radians();
        [x * r.cos() + Y * r.sin(), Y * r.cos() - x * r.sin(), z]
    };
    let rough = super::hewn::Dress { chip_m: 0.5, worn: 1. };
    for (side, high, roll) in [(-1., 3.6, 7.), (1., 3.1, -9.)] {
        let c = Vec3::new(side * 4.5, high - 0.8, 2.4);
        let half = Vec3::new(1.15, high, 1.7);
        block(&mut m.stone, c, tilted(6. * side, roll), half, granite()[(side > 0.) as usize], rough, &mut k.rng)?;
        m.stops.push((c, half * Vec3::new(0.95, 1., 1.)));
    }
    block(&mut m.stone, Vec3::new(0.3, 7.5, 2.7), tilted(14., 11.), Vec3::new(4.3, 1.85, 2.7), granite()[1], rough, &mut k.rng)?;
    block(&mut m.stone, Vec3::new(-3.6, 9.2, 1.2), tilted(-22., -18.), Vec3::new(1.9, 0.9, 1.6), granite()[0], rough, &mut k.rng)?;
    // Rangers leave honey where rangers have to pass.
    for (i, (x, z, h)) in [(-3., 5.2, 0.5), (-3.45, 4.75, 0.36), (-2.75, 4.7, 0.3)].into_iter().enumerate() {
        jar(&mut m.bronze, Vec3::new(x, 0., z), h, i == 1, honey())?;
    }
    k.lay(m, places)
}

/// Pines across a cleft, webs between them, the catch below.
fn roofed(k: &mut Works, id: &str, [trunks, webs, catch]: [usize; 3], land: &dyn Fn(f32, f32) -> f32, silk: &mut Mesh, hub: Vec3) -> EngineResult<()> {
    let room = k.room(id)?.under_sky(land);
    let mut logs = Mesh::new();
    let mut part = Mesh::new();
    let mut lines: Vec<[Vec3; 2]> = vec![];
    let top = room.size.y;
    for i in 0..trunks {
        let t = (i as f32 + 0.5) / trunks as f32 * 2. - 1.;
        let off = Vec3::new(t * room.size.x * 0.7, 0., k.rng.range([-0.2, 0.2]) * room.size.z);
        let up = top * [0.52, 0.74, 0.62][i % 3];
        let bearing = 8. + 44. * (i as f32 * 1.7).sin();
        let Some([mut a, mut b]) = across(&room, up, off, bearing) else { continue };
        a.y += k.rng.range([-0.8, 2.6]);
        b.y -= k.rng.range([-0.4, 1.8]);
        if i % 2 == 0 {
            std::mem::swap(&mut a, &mut b);
        }
        fallen(&mut logs, a, b, k.rng.range([0.26, 0.5]), dimmed(grey_pine(), k.rng.range([0.8, 1.15])), &mut k.rng)?;
        lines.push([a, b]);
    }
    if lines.len() < 2 {
        return Err(bad(format!("{id}: no trunk reaches across")));
    }
    super::finish::old_bone()?.apply_scaled(&mut logs, 1.7)?;
    k.show(logs, vec![room.place()]);
    for i in 0..webs {
        let [a, b] = lines[(i * 2 + 1) % lines.len()];
        let c = a.lerp(b, 0.3 + 0.4 * (i % 2) as f32) - Y * 1.9;
        let u = (b - a).with_y(0.).normalize();
        let size = k.rng.range([1.7, 2.6]);
        // Leaning a little out of the upright, as webs do.
        let lean = (Y + u.cross(Y) * 0.25).normalize();
        web(&mut part, c, [u * size, lean * size * 0.9], 1.35, 0.16, &mut k.rng)?;
        // Tied to its trunk by lines of their own.
        for x in [-0.55, 0.5] {
            let on = c + Y * 1.9 + (b - a).normalize() * x * size;
            root(&mut part, [(on, 0.024), (on.lerp(c, 0.5), 0.016), (c, 0.02)], 0., super::wild::silk())?;
        }
    }
    for i in 0..catch {
        let [a, b] = lines[i % lines.len()];
        let at = a.lerp(b, 0.2 + 0.6 * k.rng.f32());
        let long = k.rng.range([1.2, 2.5]);
        // Above heads, whoever walks under.
        let foot = k.rng.range([2.9, 4.8]).min(at.y - long - 0.6);
        if foot > 2.6 && room.air(at.with_y(foot)) > 0.8 {
            cocoon(&mut part, at, foot, long, long * 0.24, &mut k.rng)?;
        }
    }
    gather(silk, &part, &room, hub)
}

/// The narrow clefts between: a trunk or a web every few metres.
fn corridors(k: &mut Works, land: &dyn Fn(f32, f32) -> f32, silk: &mut Mesh, hub: Vec3) -> EngineResult<()> {
    let room = k.room("larder")?.under_sky(land);
    let mut logs = Mesh::new();
    let mut part = Mesh::new();
    for piece in &k.w.file().pieces {
        let PieceKind::Tunnel { points, .. } = &piece.kind else { continue };
        if !["first_cleft_to_larder", "larder_to_widows_court"].contains(&piece.id.as_str()) {
            continue;
        }
        for (i, ends) in points.windows(2).enumerate() {
            let [a, b] = [ends[0], ends[1]].map(|p| Vec3::from_array(p) - room.mid);
            let run = (b - a).with_y(0.);
            let n = (run.length() / 6.).max(1.) as usize;
            let side = run.normalize().cross(Y);
            for j in 0..n {
                let c = a.lerp(b, (j as f32 + 0.5) / n as f32) + Y * (5.4 + 1.3 * ((i + j) % 3) as f32);
                let (Some(p), Some(q)) = (room.wall(c, side, 14.), room.wall(c, -side, 14.)) else { continue };
                // No web spans the wide places.
                if (i + j) % 2 == 0 || p.distance(q) > 12. {
                    fallen(&mut logs, p + side * 0.5 + Y * k.rng.range([0., 1.4]), q - side * 0.5, k.rng.range([0.2, 0.34]), grey_pine(), &mut k.rng)?;
                } else {
                    let size = (p.distance(q) * 0.42).min(2.4);
                    web(&mut part, p.lerp(q, 0.5), [side * size, Y * size * 0.8], 1.22, 0.22, &mut k.rng)?;
                    // Its own lines on to the walls, wherever they are.
                    let eye = p.lerp(q, 0.5);
                    for (s, up) in [(1., 0.45), (1., -0.3), (-1., 0.4), (-1., -0.35)] {
                        let look = (side * s + Y * up).normalize();
                        let Some(hit) = room.wall(eye, look, 14.) else { continue };
                        root(&mut part, [(eye, 0.02), (eye.lerp(hit, 0.5) - Y * 0.08, 0.016), (hit + look * 0.9, 0.024)], 0., super::wild::silk())?;
                    }
                }
            }
        }
    }
    // What day there is falls on the web over the way.
    k.light(Lamp::point(Vec3::new(-1122.5, 238.2, -2499.), rgb(206, 220, 236), 12., 13.));
    super::finish::old_bone()?.apply_scaled(&mut logs, 1.7)?;
    k.show(logs, vec![room.place()]);
    gather(silk, &part, &room, hub)
}

/// The bears' den: beds of bracken, a rubbing post, and years of honey pots.
fn den(k: &mut Works) -> EngineResult<()> {
    let room = k.room("bears_den")?;
    let mut m = Casting::default();
    let feet = k.feet(&room, 13, 1.9, 4.2);
    for (i, foot) in feet.iter().enumerate() {
        match i % 3 {
            0 => {
                nest(&mut m, foot.at + foot.out * 0.3, k.rng.range([1.25, 1.6]), 0.4, bough(), &mut k.rng)?;
            }
            1 => {
                for j in 0..6 {
                    let a = j as f32 * 2.1;
                    let p = foot.at - foot.out * 0.8 + Vec3::new(a.sin(), 0., a.cos()) * (0.18 + 0.11 * j as f32);
                    jar(&mut m.stone, p, k.rng.range([0.28, 0.46]), j % 3 != 0, dimmed(honey(), k.rng.range([0.7, 1.1])))?;
                }
            }
            _ => {
                let p = foot.at - foot.out * 0.6;
                let high = k.rng.range([2., 2.9]);
                root(&mut m.enamel, [(p - Y * 0.3, 0.36), (p + Y * high * 0.5 + foot.out * 0.1, 0.3), (p + Y * high, 0.26)], 0.8, grey_pine())?;
                // Rubbed bright at the height of a bear's back.
                for j in 0..5 {
                    let y = 1.05 + 0.14 * j as f32;
                    let s = foot.out.cross(Y) * (0.12 - 0.05 * j as f32);
                    let face = p + foot.out * 0.33;
                    beam(&mut m.enamel, face + s + Y * y, face + s * 0.4 + Y * (y + 0.5), 0.035, rgb(226, 192, 140))?;
                }
                m.stops.push((p + Y * high * 0.5, Vec3::new(0.32, high * 0.5, 0.32)));
            }
        }
    }
    k.lay(m, vec![room.place()])?;
    // A little of what lies behind the clawed slab.
    combs(k, "bears_den", [5.5, -4.], 2)
}

/// Old Honeycomb's own room: one great bed of boughs and two small ones, the
/// pots of every summer, and comb in the roof that nobody can reach.
fn winter_den(k: &mut Works) -> EngineResult<()> {
    super::croc::roots(k, "winter_den", 8, 0.26)?;
    let room = k.room("winter_den")?;
    let mut m = Casting::default();
    for (x, z, r) in [(1.5, -6., 2.7), (-7., 2.8, 1.5), (7.5, 4.6, 1.3)] {
        let at = room.floor(Vec3::new(x, 0., z)).ok_or_else(|| bad("the winter den has lost its floor"))?;
        nest(&mut m, at, r, 0.24 + r * 0.13, bough(), &mut k.rng)?;
    }
    for (i, foot) in k.feet(&room, 15, 1., 3.4).into_iter().enumerate().skip(1).step_by(3) {
        for j in 0..5 {
            let along = foot.out.cross(Y) * (j as f32 - 2.) * 0.42;
            let p = foot.at + along - foot.out * (0.2 + 0.3 * k.rng.f32());
            jar(&mut m.stone, p, k.rng.range([0.3, 0.52]), (i + j) % 4 != 0, dimmed(honey(), k.rng.range([0.7, 1.1])))?;
        }
    }
    // The day comes down by the roots.
    m.lamps.push((Vec3::new(-3., 8.4, 1.5), rgb(222, 228, 226), 15., 17.));
    k.lay(m, vec![room.place()])?;
    combs(k, "winter_den", [6.5, -5.], 3)
}

fn bough() -> Color {
    rgb(150, 122, 92)
}

/// Wild comb under a room's roof round `[x, z]`, `n` tongues in a row and
/// two rows, as warm as a lamp.
fn combs(k: &mut Works, id: &str, [x, z]: [f32; 2], n: usize) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut wax = Mesh::new();
    let mut m = Casting::default();
    let mut low = f32::MAX;
    for i in 0..n * 2 {
        let p = Vec3::new(x + (i % n) as f32 * 0.55, 0., z + (i / n) as f32 * 0.95 + 0.3 * (i % 2) as f32);
        if room.air(p + Y * 2.4) < 0.3 {
            continue;
        }
        let roof = roof_over(&room, p.x, p.z);
        let long = k.rng.range([0.7, 1.5]).min(roof - 2.8);
        if long > 0.4 {
            comb(&mut wax, p + Y * (roof + 0.15), Z, long * 0.42, long, &mut k.rng)?;
            low = low.min(roof - long);
        }
    }
    if wax.face_count() == 0 {
        return Err(bad(format!("{id}: no roof over the comb")));
    }
    wax.smooth_normals(50.);
    super::finish::cloth()?.apply_triplanar(&mut wax)?;
    wax.set_surface_material(super::super::glow(0.045));
    k.show(wax, vec![room.place()]);
    m.lamps.push((Vec3::new(x + 0.3, low - 0.5, z + 0.5), rgb(255, 206, 132), 12., 12.));
    k.lay(m, vec![room.place()])
}

/// Where the two halves meet: the spiders hang the crack with silk from
/// their end, and the bears take it down again from theirs.
fn old_crack(k: &mut Works, silk: &mut Mesh, hub: Vec3) -> EngineResult<()> {
    let room = k.room("larder")?;
    let line = k.w.file().pieces.iter().find(|p| p.id == "old_crack");
    let Some(PieceKind::Tunnel { points, .. }) = line.map(|p| &p.kind) else {
        return Err(bad("the old crack is no passage"));
    };
    let mut marks = Mesh::new();
    let mut part = Mesh::new();
    for (i, ends) in points.windows(2).enumerate() {
        let [a, b] = [ends[0], ends[1]].map(|p| Vec3::from_array(p) - room.mid);
        let side = (b - a).with_y(0.).normalize().cross(Y);
        let n = ((b - a).length() / 5.).max(1.) as usize;
        for j in 0..n {
            let s = if (i + j) % 2 == 0 { 1. } else { -1. };
            let c = a.lerp(b, (j as f32 + 0.5) / n as f32) + Y * 1.9;
            let Some(hit) = room.wall(c, side * s, 8.) else { continue };
            let along = side.cross(Y);
            if i >= 3 {
                let torn = if i == 3 { 0.6 } else { 0.15 };
                let eye = hit - side * s * 0.45 + Y * 0.5;
                web(&mut part, eye, [along * 1.5, (Y - side * s * 0.25).normalize() * 1.4], 1.4, torn, &mut k.rng)?;
            } else if i > 0 {
                // Four claws, drawn down the rock.
                for claw in 0..4 {
                    let p = hit + along * (claw as f32 * 0.13 - 0.2) + Y * (0.7 - 0.06 * claw as f32);
                    beam(&mut marks, p, p - Y * 0.9 + along * 0.22, 0.05, rgb(226, 222, 212))?;
                }
            }
        }
    }
    k.show(marks, vec![room.place()]);
    // The roof has split over the place they fight for.
    if let Some(p) = points.get(3) {
        k.light(Lamp::point(Vec3::from_array(*p) + Y * 4.6, rgb(206, 220, 232), 15., 14.));
    }
    gather(silk, &part, &room, hub)
}

/// A tongue of comb hanging at `top`, `wide` to each side along `u`, its
/// cells light and dark.
fn comb(m: &mut Mesh, top: Vec3, u: Vec3, wide: f32, long: f32, rng: &mut Rng) -> EngineResult<()> {
    let n = u.cross(Y);
    let mid = top - Y * long * 0.42;
    let size = long / 17.;
    let (lobe, lean) = (rng.range([0., TAU]), rng.range([-0.12, 0.12]));
    // How far out in the comb a place is, 1 at its rim: broad under the roof, narrow at its tip.
    let out = |x: f32, y: f32| {
        let v = y / (long * 0.58);
        let h = (x / wide - lean * v) / (1. + 0.28 * v);
        let a = h.atan2(v);
        h.hypot(v) / (1. + 0.07 * (3. * a + lobe).sin() + 0.04 * (7. * a - lobe).sin())
    };
    // The cells stand point up in rows, every second row half a cell aside.
    let at = |i: i32, j: i32| {
        let aside = if j.rem_euclid(2) == 1 { 0.5 } else { 0. };
        ((i as f32 + aside) * size * 3f32.sqrt(), j as f32 * size * 1.5)
    };
    let there = |i: i32, j: i32| out(at(i, j).0, at(i, j).1) < 1.;
    let (wax, honey, brood) = (rgb(236, 190, 104), rgb(196, 112, 24), rgb(96, 56, 24));
    for (i, j) in (-20..=20).flat_map(|j| (-20..=20).map(move |i| (i, j))) {
        if !there(i, j) {
            continue;
        }
        let (x, y) = at(i, j);
        let thick = long * (0.05 + 0.08 * (1. - out(x, y).powi(2)).max(0.).sqrt());
        let filled = rng.range([0., 1.]) < 0.55;
        let deep = thick - size * if filled { 0.12 } else { 0.7 };
        let tint = if filled { honey } else { brood };
        let corner = |k: usize, r: f32, z: f32| {
            let (s, c) = (TAU * (k as f32 + 0.5) / 6.).sin_cos();
            mid + u * (x + c * r * size) + Y * (y + s * r * size) + n * z
        };
        for face in BOTH {
            let mut ring = |r: f32, z: f32, tint| -> EngineResult<Vec<PointId>> {
                (0..6)
                    .map(|k| {
                        let id = m.add_point(corner(k, r, face * z))?;
                        m.set_point_color(id, tint)?;
                        Ok(id)
                    })
                    .collect()
            };
            let (rim, lip, bed) = (ring(1.02, thick, wax)?, ring(0.8, thick, wax)?, ring(0.74, deep, tint)?);
            let mut quad = |q: [PointId; 4]| {
                let [a, b, c, d] = q;
                if face > 0. { m.add_quad(a, b, c, d) } else { m.add_quad(d, c, b, a) }
            };
            for k in 0..6 {
                let l = (k + 1) % 6;
                quad([rim[k], rim[l], lip[l], lip[k]])?;
                quad([lip[k], lip[l], bed[l], bed[k]])?;
            }
            quad([bed[0], bed[1], bed[2], bed[3]])?;
            quad([bed[0], bed[3], bed[4], bed[5]])?;
        }
        // The rim of the whole comb: a wall wherever no other cell stands beside this one.
        let odd = j.rem_euclid(2);
        let beside = [(i + odd, j + 1), (i + odd - 1, j + 1), (i - 1, j), (i + odd - 1, j - 1), (i + odd, j - 1), (i + 1, j)];
        for (k, _) in beside.iter().enumerate().filter(|(_, b)| !there(b.0, b.1)) {
            let l = (k + 1) % 6;
            let mut p = |k: usize, z: f32| -> EngineResult<PointId> {
                let id = m.add_point(corner(k, 1.02, z))?;
                m.set_point_color(id, wax)?;
                Ok(id)
            };
            let q = [p(k, thick)?, p(k, -thick)?, p(l, -thick)?, p(l, thick)?];
            m.add_quad(q[0], q[1], q[2], q[3])?;
        }
    }
    Ok(())
}

/// What the bears really guard: a hall of wild comb, as warm as a kitchen.
fn honey_hall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("honey_hall")?;
    let mut combs = Mesh::new();
    let mut m = Casting::default();
    let turn = 24f32.to_radians();
    let u = Vec3::new(turn.cos(), 0., turn.sin());
    let n = u.cross(Y);
    for row in 0..9 {
        for col in 0..3 {
            let p = n * (row as f32 - 4.) * 1.25 + u * ((col as f32 - 1.) * 2.7 + 0.5 * (row % 2) as f32);
            if room.air(p + Y * 1.8) < 0.7 {
                continue;
            }
            let roof = roof_over(&room, p.x, p.z);
            let long = (roof - 2.9).min(k.rng.range([1.3, 2.7]));
            if long > 0.7 {
                comb(&mut combs, p + Y * (roof + 0.12), u, long * 0.42, long, &mut k.rng)?;
            }
        }
    }
    combs.smooth_normals(50.);
    super::finish::cloth()?.apply_triplanar(&mut combs)?;
    combs.set_surface_material(super::super::glow(0.045));
    k.show(combs, vec![room.place()]);
    // Pots under the drips. A ranger's hand set these; a bear drinks from them.
    for (i, foot) in k.feet(&room, 7, 0.8, 2.6).into_iter().enumerate() {
        for j in 0..3 {
            let p = foot.at + foot.out.cross(Y) * (j as f32 - 1.) * 0.55 - foot.out * 0.25 * (j % 2) as f32;
            jar(&mut m.stone, p, k.rng.range([0.34, 0.6]), (i + j) % 5 == 0, dimmed(honey(), k.rng.range([0.9, 1.2])))?;
        }
    }
    m.lamps.push((Y * 2.9, rgb(255, 208, 136), 15., 13.));
    k.lay(m, vec![room.place()])
}

/// The rangers' watch over the cleft: a bench, a table and a lamp.
fn perch(k: &mut Works) -> EngineResult<()> {
    let room = k.room("rangers_perch")?;
    let mut m = Casting::default();
    let feet = k.feet(&room, 9, 0.75, 2.6);
    let Some(foot) = feet.first() else { return Err(bad("the rangers' perch has no wall to sit against")) };
    let along = foot.out.cross(Y);
    let pine = dimmed(rgb(198, 160, 112), 0.8);
    for s in BOTH {
        let p = foot.at + along * s * 0.75;
        block(&mut m.stone, p + Y * 0.17, axes(20. * s), Vec3::new(0.2, 0.25, 0.2), granite()[1], super::hewn::SPLIT, &mut k.rng)?;
    }
    add_turned_box(&mut m.enamel, foot.at + Y * 0.45, [along, Y, foot.out], Vec3::new(1.1, 0.045, 0.24), pine)?;
    m.stops.push((foot.at + Y * 0.25, Vec3::new(0.7, 0.25, 0.4)));
    // The lamp hangs from the roof before it.
    let hook = foot.at + foot.out * 0.5;
    let roof = roof_over(&room, hook.x, hook.z);
    hung(&mut m, hook.with_y(roof + 0.1), (roof - 2.4).max(0.1), (7., 9.))?;
    if let Some(next) = feet.get(1) {
        // A stump for a table, and what is left of supper.
        root(&mut m.enamel, [(next.at - Y * 0.1, 0.34), (next.at + Y * 0.3, 0.3), (next.at + Y * 0.58, 0.31)], 0.3, grey_pine())?;
        boss(&mut m.enamel, next.at + Y * 0.57, 0.3, pine)?;
        jar(&mut m.bronze, next.at + Y * 0.84, 0.26, false, honey())?;
        m.stops.push((next.at + Y * 0.4, Vec3::new(0.3, 0.45, 0.3)));
    }
    k.lay(m, vec![room.place()])
}

/// Nine husbands, nine wedding gifts: each wrapped, tied and never opened.
fn dowry(k: &mut Works, silk: &mut Mesh, hub: Vec3) -> EngineResult<()> {
    let room = k.room("dowry")?;
    let mut m = Casting::default();
    let mut part = Mesh::new();
    for (i, foot) in k.feet(&room, 14, 0.9, 2.5).into_iter().take(9).enumerate() {
        let along = foot.out.cross(Y);
        let half = Vec3::new(0.42, k.rng.range([0.3, 0.5]), 0.36);
        block(&mut m.stone, foot.at + Y * half.y * 0.8, [along, Y, foot.out], half, granite()[i % 2], super::hewn::SPLIT, &mut k.rng)?;
        m.stops.push((foot.at + Y * half.y * 0.8, half));
        let size = k.rng.range([0.2, 0.32]);
        let at = foot.at + Y * (half.y * 1.8 + size * 0.8);
        boss(&mut part, at, size, super::wild::silk())?;
        for ribbon in [along, foot.out] {
            hoop(&mut part, at, Y, ribbon, size * 1.01, 0.045, super::wild::red_silk())?;
        }
        for s in BOTH {
            hoop(&mut part, at + Y * (size + 0.05) + along * s * 0.09, along, Y, 0.09, 0.035, super::wild::red_silk())?;
        }
    }
    m.lamps.push((Y * 3.2, rgb(255, 206, 142), 11., 10.));
    k.lay(m, vec![room.place()])?;
    gather(silk, &part, &room, hub)
}

/// Where the eggs hang, each with a light of its own.
fn cellar(k: &mut Works, silk: &mut Mesh, hub: Vec3) -> EngineResult<()> {
    let room = k.room("silk_cellar")?;
    let mut part = Mesh::new();
    let mut eggs = Mesh::new();
    for i in 0..34 {
        let a = i as f32 * 2.4;
        let r = room.size.x * 0.78 * ((i as f32 + 0.5) / 34.).sqrt();
        let p = Vec3::new(a.sin() * r, 0., a.cos() * r);
        let roof = roof_over(&room, p.x, p.z);
        let hang = roof - 0.3 - k.rng.range([0.5, 2.4]);
        if hang < 3. {
            continue;
        }
        let size = k.rng.range([0.26, 0.52]);
        root(&mut part, [(p + Y * (roof + 0.1), 0.02), (p + Y * (roof + hang) * 0.5, 0.011), (p + Y * hang, 0.02)], 0., super::wild::silk())?;
        boss(&mut eggs, p + Y * (hang - size * 0.8), size, rgb(255, 208, 134))?;
        for j in 0..3 {
            let b = TAU * j as f32 / 3. + a;
            let (u, v) = (Vec3::new(b.cos(), 0.3, b.sin()).normalize(), Vec3::new(-0.3 * b.cos(), 1., -0.3 * b.sin()).normalize());
            hoop(&mut part, p + Y * (hang - size * 0.8), u, v, size * 1.02, 0.02, super::wild::silk())?;
        }
        if i % 9 == 4 {
            let at = room.place().to_matrix().transform_point3(p + Y * (hang - size * 2.2));
            k.light(Lamp::point(at, rgb(255, 206, 142), 3.5, 9.));
        }
    }
    super::finish::cloth()?.apply_triplanar(&mut eggs)?;
    eggs.set_surface_material(super::super::glow(0.03));
    k.show(eggs, vec![room.place()]);
    for i in 0..5 {
        let a = TAU * (i as f32 + 0.3) / 5.;
        let look = Vec3::new(a.sin(), 0., a.cos());
        let Some(hit) = room.wall(Y * 2.6, look, 30.) else { continue };
        let c = hit - look * 0.75;
        if !room.on_a_way(c.with_y(0.), 3.4) {
            web(&mut part, c, [look.cross(Y) * 1.7, (Y * 0.94 - look * 0.3) * 1.6], 1.3, 0.1, &mut k.rng)?;
        }
    }
    gather(silk, &part, &room, hub)
}

/// The two halves of the tooth, and the widow's own web between them.
fn court(k: &mut Works, land: &dyn Fn(f32, f32) -> f32, silk: &mut Mesh, hub: Vec3) -> EngineResult<()> {
    let room = k.room("widows_court")?.under_sky(land);
    let back = -room.size.z * 0.56;
    let mut m = Casting::default();
    let rough = super::hewn::Dress { chip_m: 0.7, worn: 1. };
    for (side, high, lean) in [(-1., 8.2, 10f32), (1., 7., -13.)] {
        let r = lean.to_radians();
        let x = X * r.cos() + Y * r.sin();
        let up = Y * r.cos() - X * r.sin();
        let c = Vec3::new(side * 6.3, high * 0.5 - 0.7, back);
        let half = Vec3::new(1.9, high * 0.5 + 0.4, 1.7);
        block(&mut m.stone, c, [x, up, Z], half, granite()[(side < 0.) as usize], rough, &mut k.rng)?;
        block(&mut m.stone, c + Vec3::new(side * 1.6, -high * 0.3, 1.5), axes(31. * side), Vec3::new(1.2, 1.1, 1.), granite()[0], rough, &mut k.rng)?;
        m.stops.push((c.with_y(1.8), Vec3::new(2.1, 1.8, 1.7)));
    }
    k.lay(m, vec![room.place()])?;
    let mut part = Mesh::new();
    web(&mut part, Vec3::new(0., 5.2, back + 0.2), [X * 4.7, (Y - Z * 0.12) * 4.2], 1.25, 0.05, &mut k.rng)?;
    // Lines from the web's corners into the walls, and the dew's light.
    for (x, y) in [(-4.6, 8.4), (4.4, 8.), (-5., 2.2), (5., 2.)] {
        let from = Vec3::new(x, y, back + 0.1);
        let look = Vec3::new(x.signum(), 0.3, 0.5).normalize();
        if let Some(hit) = room.wall(from, look, 40.) {
            root(&mut part, [(from, 0.03), (from.lerp(hit, 0.5) - Y * 0.5, 0.022), (hit + look * 0.3, 0.03)], 0., super::wild::silk())?;
        }
    }
    gather(silk, &part, &room, hub)?;
    let lit = room.place().to_matrix().transform_point3(Vec3::new(0., 12., back + 6.));
    k.light(Lamp::spot(lit, Vec3::new(0., -0.75, -0.65).normalize(), 22., rgb(196, 220, 255), 260., 34.));
    Ok(())
}

/// Flat-faced blocks off the walls, bedded at their feet.
fn boulders(k: &mut Works) -> EngineResult<()> {
    let rough = super::hewn::Dress { chip_m: 0.3, worn: 1. };
    for (id, n) in [("first_cleft", 9), ("larder", 11), ("widows_court", 13), ("bears_den", 6), ("winter_den", 7), ("silk_cellar", 6)] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for (i, foot) in k.feet(&room, n, 0.9, 3.6).into_iter().enumerate() {
            let half = Vec3::new(k.rng.range([0.5, 1.3]), k.rng.range([0.35, 0.95]), k.rng.range([0.45, 1.]));
            let c = foot.at + Y * half.y * 0.55;
            let [x, _, z] = axes(k.rng.range([0., 180.]));
            let tip = k.rng.range([-0.22, 0.22]);
            let (x, up) = ((x + Y * tip).normalize(), (Y - x * tip).normalize());
            block(&mut m.stone, c, [x, up, z], half, granite()[i % 2], rough, &mut k.rng)?;
            m.stops.push((c, Vec3::new(half.x.min(half.z), half.y * 0.9, half.x.min(half.z))));
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}
