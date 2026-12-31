//! The Griffin Shelf: nests on ledges over four hundred metres of air, the
//! bent pines that hold on there, the jumping-off timbers of the flying
//! school, the rangers' hide, and inside the rock the sling that carried
//! every fallen chick back up.
use super::cooper_den::lantern;
use super::forms::dimmed;
use super::hewn::{axes, block, tumbled, Dress, SPLIT};
use super::sea_cliff::scatter;
use super::ship::rag;
use super::wild::{egg, feather, nest};
use super::works::{decking, drift, drift_top, foot_along, roof_over, rope, wooden, Works};
use super::*;
use engine::vegetation::{wild_plant_model, WildPlant};
use solvane_areas::noise::Rng;
use std::f32::consts::FRAC_PI_2;

fn limestone() -> [Color; 2] {
    [rgb(250, 246, 236), rgb(222, 216, 204)]
}
/// Branches the wind has bleached.
fn silver_wood() -> Color {
    rgb(172, 156, 136)
}
fn hewn_pine() -> Color {
    rgb(168, 118, 76)
}
fn plume() -> [Color; 2] {
    [rgb(206, 158, 96), rgb(92, 66, 48)]
}
fn eggshell() -> Color {
    rgb(232, 214, 178)
}
const ROUGH: Dress = Dress { chip_m: 0.35, worn: 1. };

pub(super) fn prepare(mut k: Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<Art> {
    k.bleached = true;
    post(&mut k)?;
    wind_hall(&mut k)?;
    for (id, n, r) in [("lower_shelf", 7, 1.5), ("flying_school", 9, 1.8), ("feather_cave", 6, 1.3), ("old_nest", 7, 1.5)] {
        nests(&mut k, id, n, r)?;
    }
    jumps(&mut k)?;
    hide(&mut k)?;
    hoard(&mut k)?;
    crates(&mut k)?;
    crown(&mut k)?;
    landing(&mut k)?;
    lift(&mut k)?;
    bunks(&mut k)?;
    lines(&mut k, land)?;
    pines(&mut k, land)?;
    for (id, n) in [("wind_hall", 10), ("lower_shelf", 14), ("flying_school", 26), ("feather_cave", 60), ("crown_nest", 26), ("old_nest", 30), ("landing", 16), ("lift_room", 6)] {
        let room = k.room(id)?;
        let mut m = Mesh::new();
        scatter(&mut k, &room, n, &mut m, [0.45, 1.05], plume())?;
        wooden(&mut m)?;
        k.show(m, vec![room.place()]);
    }
    lanterns(&mut k)?;
    fins(&mut k, land)?;
    alpines(&mut k, land)?;
    Ok(k.art)
}

/// The thieves' lanterns on chains from the roof, and the one the rangers left.
fn lanterns(k: &mut Works) -> EngineResult<()> {
    let hung = [
        ("wind_hall", vec![Vec3::new(1.8, 0., 1.)]),
        ("feather_cave", vec![Vec3::new(-3.8, 0., -2.6), Vec3::new(4.2, 0., 3.4)]),
        ("hide", vec![Vec3::new(0.6, 0., 0.2)]),
    ];
    for (id, spots) in hung {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for p in spots {
            lantern(&mut m, &room, p, 2.7)?;
        }
        // Tallow, not embers: the limestone stays pale.
        for lamp in &mut m.lamps {
            lamp.1 = rgb(255, 216, 164);
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// The ledges under the open sky, and how many plants grow on each.
const LEDGES: [(&str, usize); 5] = [("lower_shelf", 46), ("flying_school", 60), ("crown_nest", 90), ("old_nest", 44), ("landing", 30)];

/// Beds of limestone that weather out along the ledges: low clints in the
/// floor, and round the landward half of the crown a broken wall of fins.
fn fins(k: &mut Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
    for (id, _) in LEDGES {
        let room = k.room(id)?;
        let c = room.place().position;
        let ground = |p: Vec3| p + Y * (land(c.x + p.x, c.z + p.z) - c.y);
        let mut m = Casting::default();
        for _ in 0..if id == "crown_nest" { 26 } else { 12 } {
            let (a, t) = (k.rng.range([0., TAU]), k.rng.range([0.45, 0.95]));
            let p = Vec3::new(a.sin() * room.size.x, 0., a.cos() * room.size.z) * t;
            let half = Vec3::new(k.rng.range([0.6, 1.5]), k.rng.range([0.2, 0.3]), k.rng.range([0.4, 0.8]));
            if !room.on_a_way(p, half.x + 0.9) {
                let turn = axes(24. + k.rng.range([-7., 7.]));
                block(&mut m.stone, ground(p) - Y * (half.y - k.rng.range([0.06, 0.16])), turn, half, limestone()[1], ROUGH, &mut k.rng)?;
            }
        }
        for i in 0..if id == "crown_nest" { 19 } else { 0 } {
            let a = PI * (-0.6 + 1.2 * (i as f32 + k.rng.range([-0.3, 0.3])) / 18.);
            let p = Vec3::new(a.sin() * room.size.x, 0., a.cos() * room.size.z) * k.rng.range([0.9, 1.02]);
            if room.on_a_way(p, 2.4) {
                continue;
            }
            let half = Vec3::new(k.rng.range([0.45, 1.2]), k.rng.range([0.7, 1.5]), k.rng.range([0.3, 0.55]));
            let mid = ground(p) + Y * half.y * 0.45;
            let lean = tumbled(24., &mut k.rng);
            block(&mut m.stone, mid, lean, half, limestone()[i % 2], ROUGH, &mut k.rng)?;
            m.stops.push((mid, Vec3::new(half.z.max(0.5), half.y, half.z.max(0.5))));
        }
        k.lay(m, vec![Place::new(c.x, c.y, c.z)])?;
    }
    Ok(())
}

/// What flowers in the cracks. No grass: that grows only where the wind blows.
fn alpines(k: &mut Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
    let kinds = [WildPlant::Heather, WildPlant::MountainAvens, WildPlant::Saxifrage, WildPlant::Crowberry, WildPlant::Edelweiss, WildPlant::Gentian];
    let mut places: [Vec<Place>; 6] = Default::default();
    for (id, n) in LEDGES {
        let room = k.room(id)?;
        let c = room.place().position;
        let mut left = n;
        while left > 0 {
            // They stand together, most of them near the edges.
            let (a, t) = (k.rng.range([0., TAU]), k.rng.range([0.3, 1.]).sqrt());
            let heart = Vec3::new(a.sin() * room.size.x, 0., a.cos() * room.size.z) * t;
            let (kind, some) = ((k.rng.f32() * 6.) as usize % 6, k.rng.range([3., 7.]) as usize);
            left = left.saturating_sub(some);
            for _ in 0..some {
                let p = heart + Vec3::new(k.rng.range([-0.9, 0.9]), 0., k.rng.range([-0.9, 0.9]));
                let (x, z) = (c.x + p.x, c.z + p.z);
                let y = land(x, z);
                // Not over the lip, and not up the wall behind.
                if room.on_a_way(p, 1.3) || (y - c.y).abs() > 0.5 {
                    continue;
                }
                let turn = k.rng.range([0., 360.]);
                places[kind].push(Place::new(x, y - 0.03, z).with_yaw_deg(turn).with_scale(k.rng.range([0.75, 1.35])));
            }
        }
    }
    for (i, places) in places.into_iter().enumerate().filter(|(_, p)| !p.is_empty()) {
        k.show(wild_plant_model(kinds[i], i as u32 % 2)?.mid, places);
    }
    Ok(())
}

/// The rangers' way in: two posts, a lintel with a notch for every bird that
/// fledged, a bell, and the hand-line.
fn post(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    for side in BOTH {
        let foot = Vec3::new(side * 3.35, -0.5, 2.);
        beam(&mut m.enamel, foot, foot + Vec3::new(side * -0.12, 5.8, 0.), 0.42, hewn_pine())?;
        beam(&mut m.enamel, foot + Vec3::new(side * 1.3, 0., 0.2), foot + Vec3::new(0., 3.2, 0.1), 0.24, dimmed(hewn_pine(), 0.8))?;
        m.stops.push((foot + Y * 2., Vec3::new(0.3, 2., 0.3)));
        for i in 0..4 {
            hoop(&mut m.enamel, foot + Vec3::new(side * -0.11, 4.9 + 0.09 * i as f32, 0.), X, Z, 0.32, 0.06, rgb(196, 166, 116))?;
        }
        // The line in along the wall, on pins.
        rope(&mut m.enamel, foot + Vec3::new(side * -0.3, 1.6, 0.), Vec3::new(side * 2.5, 1.2, -6.), 0.2, 0.035)?;
    }
    let y = 5.05;
    beam(&mut m.enamel, Vec3::new(-4.4, y, 2.), Vec3::new(4.4, y + 0.1, 2.), 0.46, dimmed(hewn_pine(), 1.1))?;
    for i in 0..36 {
        let x = -2.9 + 0.165 * i as f32;
        let deep = if i % 5 == 4 { 0.34 } else { 0.22 };
        beam(&mut m.enamel, Vec3::new(x, y - deep * 0.5, 2.235), Vec3::new(x + 0.02, y + deep * 0.6, 2.235), 0.035, dimmed(hewn_pine(), 0.35))?;
    }
    for (i, x) in [-3.7, -3.4, 3.5, 3.8].into_iter().enumerate() {
        let top = Vec3::new(x, y - 0.1, 2.3);
        rope(&mut m.enamel, top, top - Y * 0.5, 0., 0.02)?;
        for j in 0..3 {
            let lean = Vec3::new(0.18 * (j as f32 - 1.), -1., 0.04).normalize();
            let at = top - Y * (0.86 - 0.04 * (j + i % 2) as f32) + X * 0.07 * (j as f32 - 1.);
            feather(&mut m.cloth, at, [lean, Z], 0.75, plume())?;
        }
    }
    let bell = Vec3::new(2.3, y - 1.25, 2.);
    turned(
        &mut m.bronze,
        bell,
        [(0., 0.34, 0.), (0.06, 0.36, 0.), (0.2, 0.26, 0.), (0.45, 0.2, 0.), (0.56, 0.12, 0.), (0.6, 0.03, 0.)],
        18,
        gold(),
    )?;
    rope(&mut m.enamel, bell + Y * 0.58, bell + Y * 1.1, 0., 0.03)?;
    k.lay(m, places)
}

/// The gap the wind comes through: stones the rangers hung in it to hear it by.
fn wind_hall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("wind_hall")?;
    let mut m = Casting::default();
    for i in 0..13 {
        let a = i as f32 * 2.4;
        let r = 0.72 * ((i as f32 + 0.5) / 13.).sqrt();
        let p = Vec3::new(a.sin() * r * room.size.x, 0., a.cos() * r * room.size.z);
        let roof = roof_over(&room, p.x, p.z);
        let long = k.rng.range([0.5, 1.15]);
        let foot = roof - k.rng.range([0.9, 2.6]) - long;
        if foot < 3. {
            continue;
        }
        rope(&mut m.enamel, p + Y * (roof + 0.15), p + Y * (foot + long), 0., 0.018)?;
        let half = Vec3::new(0.11, long * 0.5, 0.06);
        block(&mut m.stone, p + Y * (foot + long * 0.5), axes(k.rng.range([0., 180.])), half, limestone()[i % 2], SPLIT, &mut k.rng)?;
        hoop(&mut m.enamel, p + Y * (foot + long - 0.08), X, Z, 0.13, 0.03, rgb(196, 166, 116))?;
    }
    for foot in k.feet(&room, 9, 0.9, 3.5) {
        let half = Vec3::new(k.rng.range([0.5, 1.]), k.rng.range([0.6, 1.5]), k.rng.range([0.4, 0.8]));
        let c = foot.at + Y * half.y * 0.6;
        block(&mut m.stone, c, axes(k.rng.range([0., 180.])), half, limestone()[0], ROUGH, &mut k.rng)?;
        m.stops.push((c, Vec3::new(half.z, half.y, half.z)));
    }
    k.lay(m, vec![room.place()])
}

/// Nests of whole branches along a room's walls.
fn nests(k: &mut Works, id: &str, n: usize, r: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let feet = k.feet(&room, n, r * 1.2, r + 3.);
    for kind in 0..2 {
        let places: Vec<Place> = feet.iter().skip(kind).step_by(2).map(|f| f.place(&room)).collect();
        let r = r * [1., 0.8][kind];
        let mut m = Casting::default();
        nest(&mut m, Vec3::ZERO, r, r * 0.62, silver_wood(), &mut k.rng)?;
        for j in 0..3 {
            let a = 2.1 * j as f32 + kind as f32;
            let p = Vec3::new(a.sin(), 0., a.cos()) * r * 0.4 + Y * r * 0.28;
            egg(&mut m.stone, p, 0.52, kind == 1 || j == 1, eggshell())?;
        }
        k.lay(m, places)?;
    }
    Ok(())
}

/// Timbers run out over the drop, worn by claws: from these they jump.
fn jumps(k: &mut Works) -> EngineResult<()> {
    for (id, n) in [("flying_school", 9), ("lower_shelf", 7), ("crown_nest", 7), ("old_nest", 7)] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for i in 0..n {
            // The seaward half: the ledge ends there, in the open.
            let a = PI * (0.62 + 0.76 * (i as f32 + 0.5) / n as f32);
            let look = Vec3::new(a.sin(), 0., a.cos());
            let lip = look * Vec3::new(room.size.x, 0., room.size.z) * 0.92;
            if room.on_a_way(lip, 2.6) {
                continue;
            }
            let side = look.cross(Y);
            let out = k.rng.range([1.6, 3.4]);
            let from = lip - look * 2.2 + Y * 0.12;
            let to = lip + look * out + Y * k.rng.range([0.1, 0.7]);
            let r = k.rng.range([0.16, 0.24]);
            root(&mut m.enamel, [(from, r), (lip + Y * 0.24, r * 0.95), (to, r * 0.6)], 0.7, silver_wood())?;
            for j in 0..7 {
                let t = 0.06 + 0.08 * j as f32;
                let p = (lip + Y * 0.24).lerp(to, t) + Y * r * (0.93 - 0.35 * t);
                beam(&mut m.enamel, p - side * 0.1, p + side * 0.08 + look * 0.12, 0.02, rgb(228, 206, 170))?;
            }
            for s in BOTH {
                let c = lip - look * 1.3 + side * s * 0.42 + Y * 0.12;
                block(&mut m.stone, c, axes(k.rng.range([0., 180.])), Vec3::new(0.32, 0.26, 0.28), limestone()[1], ROUGH, &mut k.rng)?;
            }
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// Where the rangers lie to watch: hurdles, a bench, and the log of names.
fn hide(k: &mut Works) -> EngineResult<()> {
    let room = k.room("flying_school")?;
    let feet = k.feet(&room, 16, 1., 3.4);
    let Some(foot) = feet.iter().max_by(|a, b| a.at.z.total_cmp(&b.at.z)) else {
        return Err(bad("the rangers find no room for their hide"));
    };
    let mut m = Casting::default();
    for x in BOTH {
        beam(&mut m.enamel, Vec3::new(x * 1.5, -0.3, 0.7), Vec3::new(x * 1.45, 2.3, 0.6), 0.16, hewn_pine())?;
        beam(&mut m.enamel, Vec3::new(x * 1.5, 2.3, 0.65), Vec3::new(x * 1.5, 2.6, -0.9), 0.13, hewn_pine())?;
    }
    for i in 0..9 {
        let z = 0.75 - 0.19 * i as f32;
        beam(&mut m.enamel, Vec3::new(-1.8, 2.36 + 0.04 * i as f32, z), Vec3::new(1.8, 2.4 + 0.035 * i as f32, z + 0.05), 0.11, silver_wood())?;
    }
    decking(&mut m.enamel, Vec3::new(-1.1, 0.48, -0.1), Vec3::new(1.1, 0.48, -0.1), 0.42, 0., hewn_pine(), &mut k.rng)?;
    rag(&mut m.cloth, Vec3::new(-1.45, 2.2, 0.62), Vec3::new(0.4, 2.22, 0.62), 0.9, 812)?;
    m.stops.push((Y * 0.3, Vec3::new(1.2, 0.3, 0.3)));
    m.stops.push((Vec3::new(-1.5, 1.1, 0.65), Vec3::new(0.12, 1.1, 0.12)));
    m.stops.push((Vec3::new(1.5, 1.1, 0.65), Vec3::new(0.12, 1.1, 0.12)));
    k.lay(m, vec![foot.place(&room)])
}

/// The feather cave: years of moult and what the young ones were fed.
fn hoard(k: &mut Works) -> EngineResult<()> {
    let room = k.room("feather_cave")?;
    let mut m = Mesh::new();
    for (i, foot) in k.feet(&room, 9, 1., 3.2).into_iter().enumerate() {
        let half = [k.rng.range([1.5, 2.6]), k.rng.range([1.2, 1.9])];
        let tints = [rgb(222, 196, 150), rgb(134, 98, 66)];
        let high = k.rng.range([0.5, 1.1]);
        drift(&mut m, foot.at, half, high, 820 + i as u64, tints)?;
        for _ in 0..12 {
            // On the drift itself, by one of its own points.
            let spot = [(k.rng.f32() * 6.) as usize, (k.rng.f32() * 22.) as usize];
            let p = drift_top(foot.at, half, high, 820 + i as u64, spot) - Y * 0.03;
            let b = k.rng.range([0., TAU]);
            let dir = Vec3::new(b.sin(), k.rng.range([-0.1, 0.5]), b.cos()).normalize();
            let up = (Y - dir * dir.y).normalize();
            let long = k.rng.range([0.5, 1.2]);
            feather(&mut m, p, [dir, up], long, plume())?;
        }
    }
    super::finish::cloth()?.apply_triplanar(&mut m)?;
    k.show(m, vec![room.place()]);
    Ok(())
}

/// A crate `half` its size, open at the top, with straw and eggs in it.
fn crate_of_eggs(m: &mut Casting, foot: Vec3, half: Vec3, eggs: usize, rng: &mut Rng) -> EngineResult<()> {
    for side in 0..4 {
        let turn = Quat::from_rotation_y(FRAC_PI_2 * side as f32);
        let (deep, wide) = if side % 2 == 0 { (half.z, half.x) } else { (half.x, half.z) };
        for i in 0..4 {
            let y = half.y * (0.25 + 0.5 * i as f32);
            let tint = dimmed(hewn_pine(), rng.range([0.72, 1.]));
            let out = turn * Vec3::new(0., 0., deep);
            let along = turn * Vec3::new(wide + 0.03, 0., 0.);
            beam(&mut m.enamel, foot + out + Y * y - along, foot + out + Y * y + along, half.y * 0.43, tint)?;
        }
    }
    drift(&mut m.enamel, foot + Y * half.y * 0.9, [half.x * 0.62, half.z * 0.62], half.y * 0.5, rng.next_u64(), [rgb(214, 184, 116), rgb(176, 142, 84)])?;
    for i in 0..eggs {
        let a = TAU * i as f32 / eggs as f32 + 0.4;
        let p = foot + Vec3::new(a.sin() * half.x, 0., a.cos() * half.z) * 0.42 + Y * half.y * 0.98;
        egg(&mut m.stone, p, 0.5, false, eggshell())?;
    }
    m.stops.push((foot + Y * half.y, half + Vec3::splat(0.04)));
    Ok(())
}

/// What Halfrope came for, packed for Valenport.
fn crates(k: &mut Works) -> EngineResult<()> {
    let room = k.room("feather_cave")?;
    let feet = k.feet(&room, 13, 1.1, 3.4);
    let mut places: Vec<Place> = feet.iter().map(|f| f.place(&room)).collect();
    places.truncate(3);
    let mut m = Casting::default();
    crate_of_eggs(&mut m, Vec3::new(-0.62, 0., 0.), Vec3::new(0.52, 0.36, 0.44), 3, &mut k.rng)?;
    crate_of_eggs(&mut m, Vec3::new(0.62, 0., 0.12), Vec3::new(0.46, 0.4, 0.42), 2, &mut k.rng)?;
    k.lay(m, places)
}

/// What came down from the ledge above: a hen's last nest, the rock it stood
/// on, and the thieves' line that somebody hoped would hold.
fn landing(k: &mut Works) -> EngineResult<()> {
    let room = k.room("landing")?;
    let mut m = Casting::default();
    for foot in k.feet(&room, 11, 1.1, 2.6) {
        let half = Vec3::new(k.rng.range([0.45, 0.95]), k.rng.range([0.3, 0.8]), k.rng.range([0.4, 0.7]));
        let c = foot.at + Y * half.y * 0.5;
        block(&mut m.stone, c, axes(k.rng.range([0., 180.])), half, limestone()[0], ROUGH, &mut k.rng)?;
        m.stops.push((c, Vec3::new(half.z, half.y, half.z)));
    }
    for i in 0..15 {
        let a = i as f32 * 2.4;
        let p = Vec3::new(a.sin(), 0., a.cos()) * k.rng.range([2.2, 4.8]);
        if room.on_a_way(p, 1.6) {
            continue;
        }
        let b = k.rng.range([0., TAU]);
        let half = Vec3::new(b.sin(), 0., b.cos()) * k.rng.range([0.5, 1.3]);
        let r = k.rng.range([0.04, 0.09]);
        root(&mut m.enamel, [(p - half - Y * 0.24, r), (p + Y * r, r), (p + half - Y * 0.24, r * 0.6)], 0.8, silver_wood())?;
    }
    k.lay(m, vec![room.place()])
}

/// The carrying-house: the sling that brought every fallen chick back up,
/// on its frame, and the poles two rangers bore it on.
fn lift(k: &mut Works) -> EngineResult<()> {
    let room = k.room("lift_room")?;
    let feet = k.feet(&room, 12, 1.25, 2.4);
    let Some((first, rest)) = feet.split_first() else {
        return Err(bad("the rangers find no room for their sling"));
    };
    let mut m = Casting::default();
    for x in BOTH {
        beam(&mut m.enamel, Vec3::new(x * 1.2, -0.3, 0.), Vec3::new(x * 1.05, 2.9, 0.), 0.17, hewn_pine())?;
        beam(&mut m.enamel, Vec3::new(x * 1.18, -0.2, -0.7), Vec3::new(x * 1.09, 1.7, -0.04), 0.11, hewn_pine())?;
        m.stops.push((Vec3::new(x * 1.12, 1.4, -0.1), Vec3::new(0.12, 1.4, 0.2)));
    }
    beam(&mut m.enamel, Vec3::new(-1.4, 2.86, 0.), Vec3::new(1.4, 2.9, 0.), 0.2, dimmed(hewn_pine(), 1.1))?;
    hoop(&mut m.bronze, Vec3::new(0., 2.62, 0.), X, Y, 0.15, 0.05, rgb(120, 112, 104))?;
    let rim = Vec3::new(0., 1.05, 0.);
    for (i, d) in [Vec3::new(0.62, 0., 0.4), Vec3::new(-0.62, 0., 0.4), Vec3::new(0.62, 0., -0.4), Vec3::new(-0.62, 0., -0.4)].into_iter().enumerate() {
        rope(&mut m.enamel, rim + d, Vec3::new(0., 2.5, 0.), 0.03 * i as f32, 0.022)?;
    }
    for (i, r) in [0.74, 0.7, 0.6, 0.42].into_iter().enumerate() {
        hoop(&mut m.enamel, rim - Y * 0.13 * i as f32, X, Z, r, 0.06, rgb(188, 156, 104))?;
    }
    for i in 0..14 {
        let a = TAU * i as f32 / 14.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        beam(&mut m.enamel, rim + d * 0.74, rim + d * 0.36 - Y * 0.42, 0.03, rgb(168, 134, 86))?;
    }
    m.stops.push((Vec3::new(0., 0.85, 0.), Vec3::new(0.5, 0.3, 0.5)));
    let place = first.place(&room);
    k.lay(m, vec![place])?;
    // The poles and the coils along the other walls.
    let mut m = Casting::default();
    for x in [-0.2, 0.15] {
        beam(&mut m.enamel, Vec3::new(x - 0.2, -0.3, 0.07), Vec3::new(x + 0.1, 2.7, -0.55), 0.07, hewn_pine())?;
    }
    // (The lowest turns lie under the floor, which is not level at a wall.)
    for i in 0..9 {
        hoop(&mut m.enamel, Vec3::new(0.75, 0.055 * i as f32 - 0.2, 0.1), X, Z, 0.34 - 0.012 * i as f32, 0.055, rgb(190, 160, 108))?;
    }
    let places = rest.iter().step_by(2).take(2).map(|f| f.place(&room)).collect();
    k.lay(m, places)
}

/// The rangers' night room beside the school: two bunks, and a feather of
/// every year in the order they fell.
fn bunks(k: &mut Works) -> EngineResult<()> {
    let room = k.room("hide")?;
    let feet = k.feet(&room, 14, 0.75, 1.9);
    if feet.is_empty() {
        return Err(bad("the rangers find no room for their bunks"));
    }
    let mut m = Casting::default();
    for x in BOTH {
        beam(&mut m.enamel, Vec3::new(x * 0.92, -0.2, 0.28), Vec3::new(x * 0.92, 1.9, 0.28), 0.1, hewn_pine())?;
        beam(&mut m.enamel, Vec3::new(x * 0.92, -0.2, -0.38), Vec3::new(x * 0.92, 1.9, -0.38), 0.1, hewn_pine())?;
    }
    for y in [0.42, 1.36] {
        decking(&mut m.enamel, Vec3::new(-0.95, y, -0.05), Vec3::new(0.95, y, -0.05), 0.74, 0., hewn_pine(), &mut k.rng)?;
    }
    rag(&mut m.cloth, Vec3::new(-0.8, 1.42, 0.36), Vec3::new(0.35, 1.42, 0.36), 0.55, 841)?;
    m.stops.push((Vec3::new(0., 0.95, -0.05), Vec3::new(0.98, 0.95, 0.4)));
    k.lay(m, vec![feet[0].place(&room)])?;
    let Some(foot) = feet.last().filter(|_| feet.len() > 2) else { return Ok(()) };
    let mut m = Casting::default();
    beam(&mut m.enamel, Vec3::new(-0.9, 1.5, -0.3), Vec3::new(0.9, 1.52, -0.3), 0.16, hewn_pine())?;
    for i in 0..9 {
        let long = 0.34 + 0.05 * i as f32;
        feather(&mut m.cloth, Vec3::new(-0.78 + 0.195 * i as f32, 1.5, -0.216), [-Y, Z], long, plume())?;
    }
    for x in BOTH {
        beam(&mut m.enamel, Vec3::new(x * 0.8, -0.2, -0.3), Vec3::new(x * 0.8, 1.5, -0.3), 0.08, hewn_pine())?;
    }
    k.lay(m, vec![foot.place(&room)])
}

/// The seaward side of the way from the shelf to the school, from pin to pin.
const LINE: [[f32; 2]; 9] = [
    [-1312.8, -2973.2],
    [-1310.3, -2976.4],
    [-1307.9, -2979.6],
    [-1305.5, -2982.8],
    [-1302.6, -2986.8],
    [-1299.4, -2988.6],
    [-1296.2, -2990.2],
    [-1293., -2991.8],
    [-1289.8, -2993.4],
];
/// The span that somebody trusted.
const PARTED: usize = 4;

/// The thieves' hand-line along the drop, on iron pins, and the one span of it
/// that parted.
fn lines(k: &mut Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
    let from = Vec3::new(LINE[0][0], land(LINE[0][0], LINE[0][1]), LINE[0][1]);
    let mut m = Casting::default();
    let mut tops = vec![];
    for [x, z] in LINE {
        let foot = Vec3::new(x, land(x, z), z) - from;
        let lean = Vec3::new(k.rng.range([-0.09, 0.09]), 1.05, k.rng.range([-0.09, 0.09]));
        beam(&mut m.bronze, foot - Y * 0.4, foot + lean, 0.06, rgb(134, 118, 104))?;
        hoop(&mut m.bronze, foot + lean, X, Y, 0.07, 0.025, rgb(134, 118, 104))?;
        m.stops.push((foot + Y * 0.5, Vec3::new(0.06, 0.55, 0.06)));
        tops.push(foot + lean);
    }
    for (i, pair) in tops.windows(2).enumerate() {
        if i == PARTED {
            // Both ends hang where they fell.
            for (top, back) in [(pair[0], pair[1]), (pair[1], pair[0])] {
                let toward = (back - top).normalize() * 0.5;
                rope(&mut m.enamel, top, top + toward - Y * 1.02, -0.06, 0.028)?;
            }
            continue;
        }
        rope(&mut m.enamel, pair[0], pair[1], k.rng.range([0.12, 0.3]), 0.028)?;
    }
    k.lay(m, vec![Place::new(from.x, from.y, from.z)])
}

/// The old hen's nest: forty years of branches on a table of rock, with the
/// flags of three expeditions woven in.
fn crown(k: &mut Works) -> EngineResult<()> {
    let room = k.room("crown_nest")?;
    let feet = k.feet(&room, 18, 3.8, 6.4);
    // Furthest out to sea.
    let Some(foot) = feet.iter().min_by(|a, b| a.at.z.total_cmp(&b.at.z)) else {
        return Err(bad("the crown nest finds no room"));
    };
    let mut m = Casting::default();
    for i in 0..11 {
        let a = TAU * i as f32 / 11.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        let half = Vec3::new(1.05, k.rng.range([0.45, 0.7]), 0.85);
        block(&mut m.stone, d * 2.9 + Y * 0.35, axes(a.to_degrees() + k.rng.range([-9., 9.])), half, limestone()[i % 2], ROUGH, &mut k.rng)?;
    }
    m.stops.push((Y * 0.45, Vec3::new(3., 0.45, 3.)));
    nest(&mut m, Y * 0.6, 3.1, 1.5, silver_wood(), &mut k.rng)?;
    for i in 0..3 {
        let a = 2.1 * i as f32;
        egg(&mut m.stone, Vec3::new(a.sin(), 0., a.cos()) * 0.85 + Y * 1.3, 0.85, false, dimmed(eggshell(), 1.05))?;
    }
    for (i, (x, z, h, tint)) in [(-2.7, -1.2, 4.6, [150u8, 46, 40]), (2.5, -1.7, 5.4, [64, 88, 132]), (0.4, -3., 3.8, [158, 128, 58])].into_iter().enumerate() {
        let (foot, top) = (Vec3::new(x, 0.6, z), Vec3::new(x * 1.25, h, z * 1.2));
        beam(&mut m.enamel, foot, top, 0.11, hewn_pine())?;
        let mut flag = Mesh::new();
        let arm = top + Vec3::new(1.25, -0.1, 0.35);
        beam(&mut m.enamel, top - Y * 0.12, arm, 0.05, hewn_pine())?;
        rag(&mut flag, top - Y * 0.14, arm - Y * 0.02, 1.7, 830 + i as u64)?;
        let dye = rgb(tint[0], tint[1], tint[2]);
        flag.paint_all(dye);
        m.cloth.append_translated(&flag, Vec3::ZERO)?;
    }
    k.lay(m, vec![foot.place(&room)])
}

/// Pines that grew the way the wind let them, in the cracks at the back of
/// every ledge.
fn pines(k: &mut Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
    let kinds = [0u32, 1].map(|i| tree_model(TreeSpecies::StonePine, i));
    let mut places: [Vec<Place>; 2] = Default::default();
    for (id, n) in [("lower_shelf", 9), ("flying_school", 11), ("crown_nest", 11), ("old_nest", 8)] {
        // The ledges lie open: their wall leans back, and ends at the crag's top.
        let room = k.room(id)?.under_sky(land);
        for (i, _) in k.feet(&room, n, 0.35, 3.3).into_iter().enumerate() {
            // Out of the wall over the ledge, not on the floor of it.
            let a = TAU * (i as f32 + k.rng.f32()) / n as f32;
            let up = k.rng.range([2.6, 7.5]);
            let Some(foot) = foot_along(&room, Y * up, Vec3::new(a.sin(), 0., a.cos()), -0.25) else { continue };
            let mut p = foot.place(&room);
            p.position = room.place().to_matrix().transform_point3(foot.at + Y * (up - 0.3));
            let size = k.rng.range([0.24, 0.42]);
            places[i % 2].push(p.with_pitch_deg(k.rng.range([14., 34.])).with_scale(size));
        }
    }
    for (model, places) in kinds.into_iter().zip(places) {
        k.show(model?.mid, places);
    }
    Ok(())
}
