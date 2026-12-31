//! The wards under Saint Veyn: a bell on a bracket over every bed, linen
//! screens between them, the tanks of the washhouse, and the night bell in
//! its frame, which has nobody left to call but the dead.
use super::bellkeeper::cast_bell;
use super::forms::{dimmed, hoop, turned};
use super::hewn::{axes, block, SAWN};
use super::room::Room;
use super::works::{cord, rope, Works};
use super::*;

fn oak() -> Color {
    rgb(126, 104, 84)
}
fn brass() -> Color {
    rgb(206, 166, 96)
}
fn sheet() -> Color {
    rgb(206, 202, 192)
}
fn lavender() -> Color {
    rgb(142, 118, 176)
}
/// The lamps of the wards burn a tincture, not oil.
fn tincture() -> Color {
    rgb(214, 190, 255)
}
/// Warm light where somebody still keeps a candle.
fn candle() -> Color {
    rgb(255, 196, 124)
}

/// Where the beds stand along the long ward's own +z: against its -x wall and its +x wall
/// (`data/encounters/saint_veyn_wards.json` and the look file lay the pallets there).
const BEDS: [&[f32]; 2] = [&[-12.9, -10.2, -7.5, -4.8, 4.8, 7.5, 10.2, 12.9], &[-13.4, -5.6, -2.9, -0.2, 2.5, 5.2, 7.9, 10.6, 13.3]];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    ward(&mut k)?;
    tanks(&mut k)?;
    night_bell(&mut k)?;
    first_bed(&mut k)?;
    Ok(k.art)
}

/// The floor under a spot, wherever the voxels drew it.
fn ground(room: &Room, what: &str, p: Vec3) -> EngineResult<Vec3> {
    let found = [0., 0.4, -0.4].into_iter().find_map(|y| room.floor(p.with_y(y)));
    found.ok_or_else(|| bad(format!("{what} has no floor at {p}")))
}

/// Cloth that hangs from the line `a` to `b` and is `drop` long, in folds, with two faces.
fn hung(m: &mut Mesh, a: Vec3, b: Vec3, drop: f32, color: Color, seed: f32) -> EngineResult<()> {
    const ACROSS: usize = 18;
    const DOWN: usize = 5;
    let along = b - a;
    let out = along.cross(Y).normalize();
    for face in BOTH {
        let mut ids = Vec::with_capacity((ACROSS + 1) * (DOWN + 1));
        for j in 0..=DOWN {
            let t = j as f32 / DOWN as f32;
            for i in 0..=ACROSS {
                let s = i as f32 / ACROSS as f32;
                let fold = (s * 23. + seed).sin() * 0.035 * (0.35 + t) + (s * 9. + seed * 2.).sin() * 0.02 * t;
                let sag = -0.05 * (s * 4. * std::f32::consts::PI).sin().abs() * (1. - t) - 0.05 * (s * 7. + seed).sin() * t;
                let p = a + along * s + out * (fold + face * 0.006) + Y * (sag - drop * t);
                // The lavender band of the abbey near the hem, and what has soaked up from below.
                let tint = if j == DOWN - 1 { color.lerp(lavender(), 0.75) } else { dimmed(color, 1. - 0.22 * t * t) };
                let id = m.add_point(p)?;
                m.set_point_color(id, tint)?;
                ids.push(id);
            }
        }
        for j in 0..DOWN {
            for i in 0..ACROSS {
                let q = |j: usize, i: usize| ids[j * (ACROSS + 1) + i];
                if face > 0. {
                    m.add_quad(q(j, i), q(j + 1, i), q(j + 1, i + 1), q(j, i + 1))?;
                } else {
                    m.add_quad(q(j, i), q(j, i + 1), q(j + 1, i + 1), q(j + 1, i))?;
                }
            }
        }
    }
    Ok(())
}

/// Two rows of beds: a bell and its cord over each, a screen between every other two, and
/// lamps on chains down the middle.
fn ward(k: &mut Works) -> EngineResult<()> {
    let room = k.room("long_ward")?;
    let mut m = Casting::default();
    for (s, beds) in BOTH.into_iter().zip(BEDS) {
        for (i, &z) in beds.iter().enumerate() {
            let Some(wall) = room.wall(Vec3::new(s * 5., 2.35, z), X * s, 6.) else {
                return Err(bad(format!("no wall over the bed at {z}")));
            };
            let arm = wall - X * s * 0.62;
            beam(&mut m.bronze, wall + X * s * 0.15, arm, 0.05, iron())?;
            beam(&mut m.bronze, wall + X * s * 0.12 - Y * 0.34, arm + X * s * 0.12, 0.035, iron())?;
            // Some have lost theirs.
            if (i * 5 + usize::from(s > 0.)) % 7 != 3 {
                let r = 0.12;
                cast_bell(&mut m.bronze, arm - Y * 0.27, r, 0.21, dimmed(brass(), k.rng.range([0.6, 1.05])))?;
                cord(&mut m.cloth, arm - Y * 0.24, arm - Y * k.rng.range([1.35, 1.6]) + X * s * 0.1, [0.02, 0.011], rgb(150, 132, 150))?;
            }
            if i % 2 == 1 && i + 1 < beds.len() && (beds[i + 1] - z) < 3. {
                screen(&mut m, &room, s, z + (beds[i + 1] - z) * 0.5, i as f32)?;
            }
        }
    }
    for z in [-10.5f32, -3.5, 3.5, 10.5] {
        let top = super::works::roof_over(&room, 0., z);
        let p = Vec3::new(0., 3.7, z);
        beam(&mut m.bronze, Vec3::new(0., top + 0.2, z), p + Y * 0.55, 0.03, iron())?;
        hoop(&mut m.bronze, p, X, Z, 0.42, 0.06, dimmed(brass(), 0.7))?;
        for i in 0..3 {
            let a = std::f32::consts::TAU * i as f32 / 3.;
            let d = Vec3::new(a.cos(), 0., a.sin());
            beam(&mut m.bronze, p + d * 0.42, p + Y * 0.55, 0.022, iron())?;
            turned(&mut m.lens, p + d * 0.42 - Y * 0.12, [(0., 0.01, 0.), (0.02, 0.07, 0.), (0.12, 0.085, 0.), (0.2, 0.06, 0.), (0.2, 0.05, 0.), (0.14, 0.004, 0.)], 10, tincture())?;
            turned(&mut m.light, p + d * 0.42 + Y * 0.1, [(0., 0.006, 0.), (0.03, 0.02, 0.), (0.11, 0.002, 0.)], 6, tincture())?;
        }
        m.lamps.push((p - Y * 0.35, tincture(), 9., 11.));
    }
    k.lay(m, vec![room.place()])
}

/// A linen screen on two posts, from the wall `s` out between two beds.
fn screen(m: &mut Casting, room: &Room, s: f32, z: f32, seed: f32) -> EngineResult<()> {
    let Some(wall) = room.wall(Vec3::new(s * 5., 1.2, z), X * s, 6.) else {
        return Err(bad(format!("no wall behind the screen at {z}")));
    };
    // The wall leans back over its foot, so ask no farther out than the floor goes.
    let near = s * (wall.x.abs() - 0.3).min(8.);
    let far = near - s * 2.1;
    let at = |x: f32, y: f32| Vec3::new(x, y, z);
    for x in [near, far] {
        let foot = ground(room, "a screen", at(x, 0.))?;
        beam(&mut m.enamel, foot, at(x, 1.86), 0.06, oak())?;
        beam(&mut m.enamel, foot + Vec3::new(0., 0.04, -0.27), foot + Vec3::new(0., 0.04, 0.27), 0.06, dimmed(oak(), 0.8))?;
    }
    beam(&mut m.enamel, at(near, 1.8), at(far, 1.8), 0.045, oak())?;
    hung(&mut m.cloth, at(near - s * 0.06, 1.77), at(far + s * 0.06, 1.77), 1.45, sheet(), seed)?;
    let half = (near - far).abs() * 0.5;
    m.stops.push((at((near + far) * 0.5, 0.93), Vec3::new(half + 0.04, 0.93, 0.06)));
    Ok(())
}

/// Two stone tanks of what the sheets were washed in, and the wash over them, never dry.
fn tanks(k: &mut Works) -> EngineResult<()> {
    let room = k.room("washhouse")?;
    let mut m = Casting::default();
    let stone = rgb(176, 172, 166);
    for (i, z) in [-4.2f32, 3.4].into_iter().enumerate() {
        let c = ground(&room, "a tank", Vec3::new(3.9, 0., z))?;
        let (hx, hz, high) = (1.35, 2.35, 0.94);
        for s in BOTH {
            for j in 0..3 {
                let part = hz * 2. / 3.;
                let p = c + Vec3::new(s * hx, high * 0.5 - 0.05, -hz + part * (j as f32 + 0.5));
                block(&mut m.stone, p, axes(0.), Vec3::new(0.17, high * 0.5 + 0.05, part * 0.5 - 0.008), dimmed(stone, k.rng.range([0.72, 1.])), SAWN, &mut k.rng)?;
            }
            let p = c + Vec3::new(0., high * 0.5 - 0.05, s * hz);
            block(&mut m.stone, p, axes(0.), Vec3::new(hx - 0.18, high * 0.5 + 0.03, 0.17), dimmed(stone, 0.85), SAWN, &mut k.rng)?;
            // A washing board, worn in ribs.
            for j in 0..7 {
                let x = -0.5 + 0.17 * j as f32 + 0.05 * s;
                beam(&mut m.enamel, c + Vec3::new(x, high - 0.3, s * (hz - 0.5)), c + Vec3::new(x, high + 0.18, s * (hz - 0.02)), 0.05, dimmed(oak(), 0.7 + 0.04 * j as f32))?;
            }
        }
        // The lye has gone violet and has a skin on it.
        block(&mut m.lens, c + Y * (high - 0.34), axes(0.), Vec3::new(hx - 0.16, 0.05, hz - 0.16), rgb(84, 62, 96), SAWN, &mut k.rng)?;
        m.stops.push((c + Y * high * 0.5, Vec3::new(hx + 0.18, high * 0.5, hz + 0.18)));
        // Two lines across, over a tall head.
        for (n, dz) in [-1.1f32, 0.9].into_iter().enumerate() {
            let y = 4.15 + 0.12 * n as f32;
            let Some(wall) = room.wall(Vec3::new(3., 3.4, z + dz), X, 9.) else {
                return Err(bad("the washhouse has no wall for its lines"));
            };
            // From a ring in the wall to a hook in the vault: the other wall is a doorway.
            let hook = Vec3::new(0.7, super::works::roof_over(&room, 0.7, z + dz) + 0.1, z + dz);
            rope(&mut m.cloth, wall.with_y(y) + X * 0.2, Vec3::new(1.2, y, z + dz), 0.06, 0.014)?;
            rope(&mut m.cloth, Vec3::new(1.2, y, z + dz), hook, 0., 0.014)?;
            for (j, x) in [2.2f32, 4.1].into_iter().enumerate() {
                let at = Vec3::new(x, y - 0.08, z + dz);
                hung(&mut m.cloth, at, at + X * 1.55, 1.5 + 0.12 * ((i + j) % 2) as f32, dimmed(sheet(), 0.92 - 0.1 * (j as f32)), (i * 4 + n * 2 + j) as f32)?;
            }
        }
        m.lamps.push((c + Vec3::new(-0.6, 2.4, 0.), tincture(), 6., 8.));
    }
    k.lay(m, vec![room.place()])
}

/// The night bell: four oak posts with their braces, a headstock, the bell over the middle of
/// the room, and the cord of every bed in the ward tied to its clapper.
fn night_bell(k: &mut Works) -> EngineResult<()> {
    let room = k.room("night_office")?;
    let mut m = Casting::default();
    const OUT: f32 = 3.1;
    const HEAD: f32 = 5.3;
    for x in BOTH {
        for z in BOTH {
            let foot = ground(&room, "the bell frame", Vec3::new(x * OUT, 0., z * OUT))?;
            block(&mut m.stone, foot + Y * 0.16, axes(0.), Vec3::new(0.36, 0.2, 0.36), rgb(184, 178, 170), SAWN, &mut k.rng)?;
            beam(&mut m.enamel, foot + Y * 0.3, Vec3::new(x * (OUT - 0.5), HEAD, z * (OUT - 0.5)), 0.34, dimmed(oak(), 0.8))?;
            for d in [Vec3::new(-x, 0., 0.), Vec3::new(0., 0., -z)] {
                let p = Vec3::new(x * (OUT - 0.42), HEAD - 0.9, z * (OUT - 0.42));
                beam(&mut m.enamel, p, p + d * 0.95 + Y * 0.9, 0.17, dimmed(oak(), 0.7))?;
            }
            m.stops.push((foot + Y * 1.4, Vec3::new(0.36, 1.4, 0.36)));
        }
        let r = OUT - 0.2;
        beam(&mut m.enamel, Vec3::new(x * (OUT - 0.5), HEAD, -r), Vec3::new(x * (OUT - 0.5), HEAD, r), 0.32, dimmed(oak(), 0.85))?;
        beam(&mut m.enamel, Vec3::new(-r, HEAD + 0.28, x * (OUT - 0.5)), Vec3::new(r, HEAD + 0.28, x * (OUT - 0.5)), 0.28, dimmed(oak(), 0.85))?;
    }
    beam(&mut m.enamel, Vec3::new(-OUT + 0.2, HEAD + 0.52, 0.), Vec3::new(OUT - 0.2, HEAD + 0.52, 0.), 0.42, dimmed(oak(), 0.72))?;
    let lip = Y * 3.25;
    cast_bell(&mut m.bronze, lip, 1.12, 1.85, brass())?;
    for x in BOTH {
        beam(&mut m.bronze, Vec3::new(x * 0.22, 5.0, 0.), Vec3::new(x * 0.3, HEAD + 0.75, 0.), 0.07, iron())?;
    }
    // The clapper, muffled in a sheet since the patients were found to sleep badly.
    beam(&mut m.bronze, lip + Y * 1.4, lip + Y * 0.1, 0.07, iron())?;
    turned(&mut m.cloth, lip - Y * 0.24, [(0., 0.03, 0.), (0.03, 0.13, 0.), (0.16, 0.18, 0.), (0.3, 0.14, 0.), (0.38, 0.07, 0.), (0.46, 0.08, 0.)], 12, sheet())?;
    // Cords from it into the walls, one for each row of beds.
    for i in 0..10 {
        let a = 0.35 + std::f32::consts::TAU * i as f32 / 10.;
        let d = Vec3::new(a.cos(), 0., a.sin());
        let Some(wall) = room.wall(Vec3::new(0., 3.9, 0.) + d * 3., d, 8.) else { continue };
        cord(&mut m.cloth, lip + Y * 0.02 + d * 0.1, wall + d * 0.2, [0.35 + 0.05 * (i % 3) as f32, 0.013], rgb(150, 128, 156))?;
    }
    for (x, z) in [(-5.6f32, 4.4f32), (5.8, -3.6), (4.6, 5.2)] {
        let p = ground(&room, "a night light", Vec3::new(x, 0., z))?;
        turned(&mut m.bronze, p, [(0., 0.2, 0.), (0.04, 0.2, 0.), (0.09, 0.05, 0.), (1.15, 0.035, 0.), (1.2, 0.12, 0.), (1.24, 0.13, 0.), (1.24, 0.01, 0.)], 12, dimmed(brass(), 0.75))?;
        turned(&mut m.lens, p + Y * 1.23, [(0., 0.045, 0.), (0.22, 0.04, 0.), (0.225, 0.004, 0.)], 9, rgb(230, 220, 196))?;
        turned(&mut m.light, p + Y * 1.47, [(0., 0.006, 0.), (0.03, 0.02, 0.), (0.11, 0.002, 0.)], 6, candle())?;
        m.stops.push((p + Y * 0.6, Vec3::new(0.16, 0.6, 0.16)));
        m.lamps.push((p + Y * 1.85, candle(), 9., 10.));
    }
    k.lay(m, vec![room.place()])
}

/// The first bed of the abbey: Veyn's own hands made it for a stranger, and it is made still.
fn first_bed(k: &mut Works) -> EngineResult<()> {
    let room = k.room("first_sickroom")?;
    let mut m = Casting::default();
    let at = ground(&room, "the first bed", Vec3::new(-1.6, 0., 1.2))?;
    block(&mut m.stone, at + Y * 0.24, axes(0.), Vec3::new(0.62, 0.27, 1.16), rgb(214, 206, 190), SAWN, &mut k.rng)?;
    block(&mut m.stone, at + Vec3::new(0., 0.62, 1.22), axes(0.), Vec3::new(0.66, 0.66, 0.13), rgb(208, 200, 184), SAWN, &mut k.rng)?;
    block(&mut m.cloth, at + Y * 0.57, axes(0.), Vec3::new(0.54, 0.07, 1.06), sheet(), SAWN, &mut k.rng)?;
    block(&mut m.cloth, at + Vec3::new(0., 0.635, -0.3), axes(0.), Vec3::new(0.56, 0.03, 0.72), lavender(), SAWN, &mut k.rng)?;
    block(&mut m.cloth, at + Vec3::new(0., 0.69, 0.82), axes(0.), Vec3::new(0.36, 0.07, 0.17), sheet(), SAWN, &mut k.rng)?;
    m.stops.push((at + Y * 0.4, Vec3::new(0.66, 0.42, 1.3)));
    // Lavender hangs to dry on a line, as it did when there was one patient.
    let y = 3.05;
    let ends = BOTH.map(|s| room.wall(Vec3::new(0., y, 1.), X * s, 7.));
    if let [Some(l), Some(r)] = ends {
        rope(&mut m.cloth, l - X * 0.2, r + X * 0.2, 0.12, 0.013)?;
        for i in 0..9 {
            let t = (i as f32 + 0.6) / 9.6;
            let p = l.lerp(r, t) - Y * (0.48 * t * (1. - t) + 0.02);
            for j in 0..6 {
                let a = std::f32::consts::TAU * j as f32 / 6. + i as f32;
                let d = Vec3::new(a.cos(), 0., a.sin()) * 0.075;
                beam(&mut m.enamel, p, p - Y * 0.24 + d, 0.014, rgb(112, 122, 84))?;
                beam(&mut m.cloth, p - Y * 0.24 + d, p - Y * 0.43 + d * 1.25, 0.036, dimmed(lavender(), k.rng.range([0.75, 1.1])))?;
            }
        }
    }
    let p = at + Vec3::new(1.0, 0., 0.9);
    turned(&mut m.lens, p, [(0., 0.07, 0.), (0.3, 0.06, 0.), (0.31, 0.004, 0.)], 10, rgb(232, 222, 198))?;
    turned(&mut m.light, p + Y * 0.32, [(0., 0.006, 0.), (0.03, 0.02, 0.), (0.11, 0.002, 0.)], 6, candle())?;
    m.lamps.push((p + Vec3::new(0.3, 1.3, -0.4), candle(), 11., 10.));
    k.lay(m, vec![room.place()])
}
