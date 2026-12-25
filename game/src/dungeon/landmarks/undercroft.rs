//! The Undercroft Cisterns: the vaults of the great cistern, the drowned
//! street's house fronts, the bone galleries and the last Valen king, who is
//! still in his chair. Each piece stands where the warren's rooms are.
use super::super::weather;
use super::hewn::{axes, block, stone_of, Hall, SAWN, SPLIT};
use super::*;
use solvane_areas::noise::{smoothstep, Rng};

const WALL: &str = "undercroft_wall";
const WALL_TILE_M: f32 = 3.4;
const TOMB: &str = "undercroft_ossuary_wall";
const TOMB_TILE_M: f32 = 3.;

fn timber() -> Color {
    rgb(124, 108, 92)
}
fn brick() -> Color {
    rgb(206, 128, 96)
}
fn verdigris() -> Color {
    rgb(104, 156, 138)
}
/// Limestone, greener towards the foot, where the water stood.
fn washed(above_m: f32, rng: &mut Rng) -> Color {
    let dry = [
        rgb(255, 246, 228),
        rgb(238, 226, 206),
        rgb(222, 212, 196),
        rgb(248, 232, 206),
    ];
    let c = dry[(rng.f32() * 3.99) as usize];
    let green = 1. - smoothstep(0.4, 3.6, above_m + rng.range([-0.5, 0.5]));
    let mix = |a: f32, b: f32| a + (b - a) * green * 0.55;
    let algae = rgb(120, 146, 112);
    Color {
        r: mix(c.r, algae.r),
        g: mix(c.g, algae.g),
        b: mix(c.b, algae.b),
        ..c
    }
}

pub(super) fn prepare(
    w: &Warren,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
    cold: &mut Vec<Bed>,
) -> EngineResult<()> {
    let mut rng = Rng::new(w.file().seed);
    let mut out: Out = (batches, lamps, solids, cold);
    cistern(w, &mut rng, &mut out)?;
    street(w, &mut rng, &mut out)?;
    baths(w, &mut rng, &mut out)?;
    wharf(w, &mut rng, &mut out)?;
    bones(w, &mut rng, &mut out)?;
    throne(w, &mut rng, &mut out)?;
    blue_lights(w, &mut out)
}

type Out<'a> = (
    &'a mut Batch,
    &'a mut Vec<Lamp>,
    &'a mut Stops,
    &'a mut Vec<Bed>,
);

/// Give the stone the walls' own texture and hand the casting over.
fn finish(mut m: Casting, set: &str, places: Vec<Place>, out: &mut Out) -> EngineResult<()> {
    if places.is_empty() {
        return Ok(());
    }
    stone_of(
        set,
        if set == TOMB {
            TOMB_TILE_M
        } else {
            WALL_TILE_M
        },
        &mut m.stone,
    )?;
    if m.enamel.face_count() > 0 {
        weather::wood().apply_scaled(&mut m.enamel, 2.2)?;
    }
    if m.bronze.face_count() > 0 {
        weather::metal().apply_scaled(&mut m.bronze, 1.6)?;
    }
    for p in &places {
        let at = p.to_matrix();
        out.3
            .extend(m.beds.iter().map(|&(v, r)| (at.transform_point3(v), r)));
    }
    m.publish(places, out.0, out.1, out.2)
}

/// Where the arches of the cistern spring, above its floor.
const SPRING_M: f32 = 8.6;
/// How far they rise from there.
const RISE_M: f32 = 5.2;

/// An arch's height over its springing, `t` from -1 to 1 across the span.
fn arch(t: f32) -> f32 {
    RISE_M * (1. - t * t).max(0.).sqrt()
}

/// The forest of columns: no two capitals from the same temple, a brick
/// vault over every bay.
fn cistern(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let room = Hall::of(w, "great_cistern")?;
    let mut kinds: [Vec<Place>; 4] = Default::default();
    for (i, p) in room.pillars.iter().enumerate() {
        kinds[(i * 5 + i / 4) % 4].push(room.place(Vec3::new(p[0], 0., p[1]), 90. * i as f32));
    }
    for (kind, places) in kinds.into_iter().enumerate() {
        finish(column(kind, rng)?, WALL, places, out)?;
    }
    // The lines the columns stand on, and the walls.
    let lines = |axis: usize, end: f32| {
        let mut v: Vec<f32> = room.pillars.iter().map(|p| p[axis]).collect();
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        v.insert(0, -end);
        v.push(end);
        v
    };
    let (xs, zs) = (lines(0, room.half.x), lines(1, room.half.z));
    let mut m = Casting::default();
    let (nx, nz) = (xs.len() - 1, zs.len() - 1);
    for (i, &x) in xs.iter().enumerate().take(nx).skip(1) {
        for (j, pair) in zs.windows(2).enumerate() {
            rib_arch(
                &mut m,
                Vec3::new(x, SPRING_M, 0.),
                Z,
                [pair[0], pair[1]],
                i + j,
                rng,
            )?;
        }
    }
    for (i, &z) in zs.iter().enumerate().take(nz).skip(1) {
        for (j, pair) in xs.windows(2).enumerate() {
            rib_arch(
                &mut m,
                Vec3::new(0., SPRING_M, z),
                X,
                [pair[0], pair[1]],
                i + j + 1,
                rng,
            )?;
        }
    }
    let mut vaults = Mesh::new();
    for a in xs.windows(2) {
        for b in zs.windows(2) {
            // The middle bay fell in long ago: daylight and rain come down.
            let eye = a[0] < 0. && a[1] > 0. && b[0] < 0. && b[1] > 0.;
            vault(&mut vaults, [a[0], a[1]], [b[0], b[1]], eye)?;
        }
    }
    stone_of(WALL, WALL_TILE_M, &mut vaults)?;
    out.0.push((vaults.prepare(), vec![room.home]));
    well_head(&mut m, room.half.y, rng)?;
    let lit = room.world(Y * (room.half.y - 0.6));
    out.1
        .push(Lamp::spot(lit, -Y, 30., rgb(190, 226, 232), 520., 34.));
    out.1
        .push(Lamp::point(lit - Y * 1.6, rgb(190, 226, 232), 5., 14.));
    finish(m, WALL, vec![room.home], out)
}

/// One of four columns brought from four older buildings.
fn column(kind: usize, rng: &mut Rng) -> EngineResult<Casting> {
    let mut m = Casting::default();
    let r = 1.5;
    let stone = &mut m.stone;
    let tint = [
        rgb(255, 246, 230),
        rgb(214, 224, 212),
        rgb(238, 214, 196),
        rgb(226, 226, 232),
    ][kind];
    // The foot: a plinth, or a block turned upside down to make up a height.
    let foot = [0.9, 1.5, 0.6, 1.9][kind];
    for i in 0..2 {
        let h = foot * 0.5;
        let half = 2.05 - 0.14 * i as f32;
        let c = Y * (h * (i as f32 + 0.5) - 0.02);
        let yaw = 2.5 * kind as f32 * (i as f32 - 0.5);
        block(
            stone,
            c,
            axes(yaw),
            Vec3::new(half, h * 0.5 + 0.02, half),
            tint,
            SPLIT,
            rng,
        )?;
    }
    turned(
        stone,
        Y * foot,
        [
            (-0.05, r * 1.24, 0.),
            (0.16, r * 1.27, 0.),
            (0.3, r * 1.18, 0.),
            (0.4, r * 1.06, 0.),
        ],
        28,
        tint,
    )?;
    let head = SPRING_M - 1.75;
    let flute = if kind == 1 || kind == 3 { 0.07 } else { 0. };
    let drums = [3, 1, 4, 2][kind];
    let tall = head - foot - 0.36;
    for i in 0..drums {
        let y0 = foot + 0.36 + tall * i as f32 / drums as f32;
        let h = tall / drums as f32;
        let slim = |t: f32| r * (1. - 0.09 * (i as f32 + t) / drums as f32);
        let c = washed(y0, rng);
        turned(
            stone,
            Vec3::new(0.02 * (i % 2) as f32, y0, -0.015 * (i % 3) as f32),
            [
                (0.012, slim(0.) - 0.05, 0.),
                (0.07, slim(0.05), flute),
                (h * 0.5, slim(0.5) + 0.02, flute),
                (h - 0.07, slim(0.95), flute),
                (h - 0.012, slim(1.) - 0.05, 0.),
            ],
            28,
            c,
        )?;
    }
    capital(stone, kind, head, r, tint, rng)?;
    // Where an iron cramp held it, and a tide line of rust under that.
    if kind == 0 || kind == 2 {
        for t in [0.34, 0.71] {
            hoop(
                &mut m.bronze,
                Y * (foot + tall * t),
                X,
                Z,
                r * 0.995,
                0.12,
                iron(),
            )?;
        }
    }
    Ok(m)
}

fn capital(
    m: &mut Mesh,
    kind: usize,
    y: f32,
    r: f32,
    tint: Color,
    rng: &mut Rng,
) -> EngineResult<()> {
    let top = 1.75;
    if kind == 2 {
        // A plain block, cut to the round below.
        turned(
            m,
            Y * y,
            [(0., r * 0.9, 0.), (0.12, r * 1.02, 0.), (0.7, r * 1.36, 0.)],
            28,
            tint,
        )?;
    } else {
        let bell = [r * 0.88, r * 0.94, r * 1.02, r * 1.3];
        turned(
            m,
            Y * y,
            [
                (0., bell[0], 0.),
                (0.1, bell[0] * 1.09, 0.),
                (0.2, bell[1], 0.),
                (0.7, bell[2], 0.),
                (1.12, bell[3], 0.),
            ],
            28,
            tint,
        )?;
    }
    if kind == 0 || kind == 3 {
        // Two rows of leaves, a good part of them broken off.
        for row in 0..2 {
            for i in 0..8 {
                if rng.f32() < 0.2 {
                    continue;
                }
                let a = TAU * (i as f32 + 0.5 * row as f32) / 8.;
                let d = Vec3::new(a.cos(), 0., a.sin());
                let foot = Y * (y + 0.18 + 0.36 * row as f32);
                let (r0, r1) = (r * 0.95, r * (1.2 + 0.1 * row as f32));
                rib(
                    m,
                    [
                        (foot + d * r0, 0.24),
                        (foot + Y * 0.32 + d * (r0 + 0.12), 0.27),
                        (foot + Y * 0.55 + d * r1, 0.19),
                        (foot + Y * 0.5 + d * (r1 + 0.16), 0.05),
                    ],
                    tint,
                )?;
            }
        }
    } else if kind == 1 {
        for (sx, sz) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let d = Vec3::new(sx, 0., sz).normalize();
            let at = Y * (y + 0.86) + d * r * 1.24;
            let side = d.cross(Y);
            for (turn, w) in [(0.31, 0.15), (0.13, 0.14)] {
                hoop(m, at, d, Y, turn, w, tint)?;
                hoop(m, at + side * 0.13, d, Y, turn * 0.96, w * 0.8, tint)?;
            }
        }
    }
    let h = top - 1.05;
    let c = Y * (y + 1.05 + h * 0.5);
    block(
        m,
        c,
        axes(1.5 * kind as f32),
        Vec3::new(1.85, h * 0.5, 1.85),
        tint,
        SAWN,
        rng,
    )
}

/// A brick arch from column to column, `from..to` along `along`.
fn rib_arch(
    m: &mut Casting,
    base: Vec3,
    along: Vec3,
    [from, to]: [f32; 2],
    seed: usize,
    rng: &mut Rng,
) -> EngineResult<()> {
    let (mid, half) = ((from + to) * 0.5, (to - from) * 0.5);
    let n = 17;
    // Neighbours along a line meet over a column: one is a little slimmer.
    let slim = 0.016 * (seed % 2) as f32;
    let at = |i: f32| {
        // Even steps round the arch, not along the ground.
        let t = -(PI * i / n as f32).cos();
        base + along * (mid + half * t) + Y * arch(t)
    };
    for i in 0..n {
        let (a, b) = (at(i as f32), at(i as f32 + 1.));
        let d = (b - a).normalize();
        let across = d.cross(along.cross(Y)).normalize();
        let up = if across.y < 0. { -across } else { across };
        let side = d.cross(up);
        let pale = (i + seed) % 4 == 0;
        // Pale stones stand proud, so that no two share a face.
        let half = Vec3::new(
            if pale { 0.78 } else { 0.72 } - slim,
            if pale { 0.5 } else { 0.46 },
            (b - a).length() * 0.5 + 0.01,
        );
        let c = (a + b) * 0.5 + up * 0.3;
        let color = if pale { washed(9., rng) } else { brick() };
        block(&mut m.stone, c, [side, up, d], half, color, SAWN, rng)?;
    }
    Ok(())
}

/// The shell over one bay, where two arches cross; with an `eye`, open in
/// the middle.
fn vault(m: &mut Mesh, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2], eye: bool) -> EngineResult<()> {
    const N: usize = 22;
    let lift = 0.42;
    let spot = |i: usize, j: usize| {
        let (u, v) = (i as f32 / N as f32 * 2. - 1., j as f32 / N as f32 * 2. - 1.);
        // Closer together near the springing, where the shell is steep.
        let ease = |t: f32| (t * PI * 0.5).sin();
        let (u, v) = (ease(u), ease(v));
        let y = SPRING_M + arch(u).max(arch(v)) + lift;
        Vec3::new(
            (x0 + x1 + (x1 - x0) * u) * 0.5,
            y,
            (z0 + z1 + (z1 - z0) * v) * 0.5,
        )
    };
    for i in 0..N {
        for j in 0..N {
            let p = [
                spot(i, j),
                spot(i + 1, j),
                spot(i + 1, j + 1),
                spot(i, j + 1),
            ];
            let mid = p.iter().sum::<Vec3>() * 0.25;
            if eye && Vec2::new(mid.x - (x0 + x1) * 0.5, mid.z - (z0 + z1) * 0.5).length() < EYE_M {
                continue;
            }
            let ids = p
                .iter()
                .map(|p| {
                    let id = m.add_point(*p)?;
                    m.set_point_color(id, rgb(232, 198, 172))?;
                    Ok(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            // Seen from below.
            m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        }
    }
    Ok(())
}

/// Half across the shaft over the middle of the cistern.
const EYE_M: f32 = 2.6;

/// The shaft down which the city once drew its water, a grate over it now.
fn well_head(m: &mut Casting, roof: f32, rng: &mut Rng) -> EngineResult<()> {
    let y = SPRING_M + RISE_M + 0.2;
    oculus(m, y, y.max(roof - 0.9), rgb(176, 208, 216), rng)
}

/// A round hole in a roof: three courses of stone from `y` up, a grate over
/// it, and the sky a street up behind that.
pub(super) fn oculus(
    m: &mut Casting,
    y: f32,
    grate: f32,
    sky: Color,
    rng: &mut Rng,
) -> EngineResult<()> {
    for row in 0..3 {
        for i in 0..14 {
            let a = TAU * (i as f32 + 0.5 * (row % 2) as f32) / 14.;
            let d = Vec3::new(a.cos(), 0., a.sin());
            // (Neighbours overlap inside the ring: every other one lies higher.)
            let up = y + 0.52 * row as f32 + 0.012 * (i % 2) as f32;
            let c = d * (EYE_M + 0.35 + 0.05 * row as f32) + Y * up;
            let half = Vec3::new(0.45, 0.25, EYE_M * PI / 14. + 0.08);
            block(
                &mut m.stone,
                c,
                [d, Y, d.cross(Y)],
                half,
                washed(9., rng),
                SPLIT,
                rng,
            )?;
        }
    }
    for i in -4..=4 {
        let x = i as f32 * 0.6;
        let long = (EYE_M * EYE_M - x * x).max(0.1).sqrt() + 0.3;
        for (a, b, dy) in [(X, Z, 0.), (Z, X, 0.09)] {
            let p = a * x + Y * (grate + dy);
            beam(&mut m.bronze, p - b * long, p + b * long, 0.1, iron())?;
        }
    }
    let rim = (0..24)
        .map(|i| {
            let a = TAU * i as f32 / 24.;
            let id = m
                .light
                .add_point(Vec3::new(a.cos(), 0., a.sin()) * (EYE_M + 0.2) + Y * (grate + 0.5))?;
            m.light.set_point_color(id, sky)?;
            Ok(id)
        })
        .collect::<EngineResult<Vec<_>>>()?;
    cap_down(&mut m.light, &rim)
}

/// How high the roof stands over a spot of a room, as it is drawn (the room's own metres).
fn roof_over(w: &Warren, room: &Hall, x: f32, z: f32) -> f32 {
    let mut y = 2.;
    while w.drawn_open(room.world(Vec3::new(x, y, z)).to_array()) > 0. && y < room.half.y + 4. {
        y += 0.1;
    }
    y
}

fn cap_down(m: &mut Mesh, ring: &[PointId]) -> EngineResult<()> {
    for i in 1..ring.len() - 1 {
        m.add_triangle(ring[0], ring[i], ring[i + 1])?;
    }
    Ok(())
}

/// A hole in a house front: its middle, half sizes, and what fills it.
struct Gap {
    at: [f32; 2],
    half: [f32; 2],
    fill: Fill,
}
#[derive(Clone, Copy, PartialEq)]
enum Fill {
    /// Walled up when the lower town was given up.
    Bricks,
    /// A door swollen shut in its frame.
    Door,
    Shutters,
    /// Nothing: the dark behind it.
    Dark,
}

const FRONT_M: f32 = 8.4;

/// The houses of Quay Street, two storeys under the new city's vaults.
fn street(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let room = Hall::of(w, "quay_street")?;
    let spots = room.wall_spots(w, FRONT_M + 0.35, FRONT_M * 0.8, 0.55);
    let mut kinds: [Vec<Place>; 4] = Default::default();
    for (i, p) in spots.into_iter().enumerate() {
        kinds[(i * 3 + i / 4) % 4].push(p);
    }
    for (kind, places) in kinds.into_iter().enumerate() {
        finish(front(kind, rng)?, WALL, places, out)?;
    }
    Ok(())
}

/// One house front, its middle at the foot, looking out along +z.
fn front(kind: usize, rng: &mut Rng) -> EngineResult<Casting> {
    let mut m = Casting::default();
    let gap = |x: f32, y: f32, a: f32, b: f32, fill| Gap {
        at: [x, y],
        half: [a, b],
        fill,
    };
    use Fill::{Bricks, Dark, Door, Shutters};
    let (tall, gaps) = match kind {
        0 => (
            8.7,
            vec![
                gap(-1.9, 1.55, 0.85, 1.55, Bricks),
                gap(1.7, 1.9, 0.65, 0.8, Shutters),
                gap(-2.2, 5.8, 0.6, 0.95, Dark),
                gap(0.2, 5.8, 0.6, 0.95, Shutters),
                gap(2.6, 5.8, 0.6, 0.95, Bricks),
            ],
        ),
        1 => (
            7.9,
            vec![
                gap(0., 1.9, 1.7, 1.9, Bricks),
                gap(-3., 1.8, 0.5, 0.7, Dark),
                gap(-1.7, 5.7, 0.75, 1.05, Shutters),
                gap(1.7, 5.7, 0.75, 1.05, Dark),
            ],
        ),
        2 => (
            9.1,
            vec![
                gap(2.1, 1.5, 0.8, 1.5, Door),
                gap(-1.6, 1.8, 1.2, 0.85, Bricks),
                gap(0., 6., 0.8, 1.35, Dark),
                gap(-2.8, 5.9, 0.55, 0.85, Shutters),
                gap(2.8, 5.9, 0.55, 0.85, Shutters),
            ],
        ),
        _ => (
            8.3,
            vec![
                gap(-2.3, 1.75, 1.05, 1.75, Dark),
                gap(0.6, 1.75, 1.05, 1.75, Bricks),
                gap(3.1, 1.9, 0.45, 0.7, Dark),
                gap(-1.2, 5.8, 0.6, 0.9, Bricks),
                gap(1.7, 5.8, 0.6, 0.9, Shutters),
            ],
        ),
    };
    let wide = FRONT_M * 0.5;
    // Courses of blocks round the openings.
    let row_h = 0.62;
    let rows = (tall / row_h) as usize;
    for row in 0..rows {
        let y = row_h * (row as f32 + 0.5);
        let mut cuts = vec![-wide];
        for g in &gaps {
            if (y - g.at[1]).abs() < g.half[1] + row_h * 0.35 {
                cuts.extend([g.at[0] - g.half[0], g.at[0] + g.half[0]]);
            }
        }
        cuts.push(wide);
        cuts.sort_by(f32::total_cmp);
        for run in cuts.chunks_exact(2) {
            let (mut a, end) = (run[0], run[1]);
            while end - a > 0.05 {
                let mut long = rng.range([0.7, 1.7]).min(end - a);
                if end - a - long < 0.4 {
                    long = end - a;
                }
                let proud =
                    (rng.range([0., 0.12]) / 0.02).round() * 0.02 + 0.006 * (row % 3) as f32;
                let half = Vec3::new(long * 0.5 - 0.012, row_h * 0.5 - 0.01, 0.55);
                let c = Vec3::new(a + long * 0.5, y, proud);
                block(&mut m.stone, c, axes(0.), half, washed(y, rng), SAWN, rng)?;
                a += long;
            }
        }
    }
    let top = rows as f32 * row_h;
    // String course and cornice.
    for (y, out, h) in [
        (3.98, 0.78, 0.15),
        (top + 0.16, 0.95, 0.2),
        (top + 0.5, 1.12, 0.16),
    ] {
        let c = Vec3::new(0., y, out - 0.6);
        let half = Vec3::new(wide + 0.02 + out * 0.03, h, 0.6);
        block(&mut m.stone, c, axes(0.), half, washed(y, rng), SAWN, rng)?;
    }
    for i in 0..9 {
        let c = Vec3::new((i as f32 - 4.) * 0.94, top - 0.12, 0.72);
        block(
            &mut m.stone,
            c,
            axes(0.),
            Vec3::new(0.16, 0.15, 0.24),
            washed(7., rng),
            SAWN,
            rng,
        )?;
    }
    for g in &gaps {
        opening(&mut m, g, rng)?;
    }
    if kind == 2 {
        balcony(&mut m, 4.55, 1.7)?;
    }
    if kind == 0 || kind == 3 {
        // The bracket of a trade nobody plies now.
        let p = Vec3::new(3.5, 3.3, 0.6);
        beam(&mut m.bronze, p, p + Z * 1.25, 0.075, iron())?;
        beam(&mut m.bronze, p - Y * 0.7, p + Z * 0.95, 0.07, iron())?;
        let board = p + Z * 0.75 - Y * 0.62;
        let turn = axes(4.);
        add_turned_box(
            &mut m.enamel,
            board,
            [turn[2], Y, -turn[0]],
            Vec3::new(0.42, 0.34, 0.035),
            verdigris(),
        )?;
    }
    m.stops.push((
        Vec3::new(0., tall * 0.5, 0.05),
        Vec3::new(wide, tall * 0.5, 0.62),
    ));
    Ok(m)
}

fn opening(m: &mut Casting, g: &Gap, rng: &mut Rng) -> EngineResult<()> {
    let [x, y] = g.at;
    let [a, b] = g.half;
    let c = Vec3::new(x, y, 0.);
    // Jambs, a sill and a lintel with its keystone.
    for k in BOTH {
        let p = c + X * k * (a + 0.13) + Z * 0.2;
        block(
            &mut m.stone,
            p,
            axes(0.),
            Vec3::new(0.14, b, 0.52),
            washed(y + 2., rng),
            SAWN,
            rng,
        )?;
    }
    let lintel = c + Y * (b + 0.2) + Z * 0.23;
    block(
        &mut m.stone,
        lintel,
        axes(0.),
        Vec3::new(a + 0.43, 0.2, 0.54),
        washed(y + 3., rng),
        SAWN,
        rng,
    )?;
    block(
        &mut m.stone,
        lintel + Y * 0.07 + Z * 0.06,
        axes(0.),
        Vec3::new(0.19, 0.31, 0.56),
        washed(9., rng),
        SAWN,
        rng,
    )?;
    if y - b > 0.4 {
        let sill = c - Y * (b + 0.1) + Z * 0.27;
        block(
            &mut m.stone,
            sill,
            axes(0.),
            Vec3::new(a + 0.34, 0.1, 0.56),
            washed(y, rng),
            SAWN,
            rng,
        )?;
    }
    let dark = rgb(26, 27, 25);
    add_turned_box(
        &mut m.stone,
        c - Z * 0.42,
        axes(0.),
        Vec3::new(a + 0.04, b + 0.04, 0.05),
        dark,
    )?;
    match g.fill {
        Fill::Dark => {
            // The frame hangs on, and one leaf of it.
            for t in [-0.02, 0.96] {
                let p = c + X * a * t;
                beam(&mut m.enamel, p - Y * b, p + Y * b * 0.9, 0.1, timber())?;
            }
        }
        Fill::Bricks => {
            let (w, h) = (0.42, 0.15);
            let rows = (b * 2. / h) as usize;
            // Somebody has had the top courses out again.
            let kept = rows - (rng.f32() * 4.) as usize;
            for r in 0..kept {
                let n = (a * 2. / w).ceil() as usize;
                for i in 0..=n {
                    let u = -a + w * (i as f32 + 0.5 * (r % 2) as f32 - 0.25);
                    let (lo, hi) = ((u - w * 0.5 + 0.008).max(-a), (u + w * 0.5 - 0.008).min(a));
                    if hi - lo < 0.05 {
                        continue;
                    }
                    let p = c
                        + X * (lo + hi) * 0.5
                        + Y * (h * (r as f32 + 0.5) - b)
                        + Z * rng.range([-0.16, -0.1]);
                    let shade = rng.range([0.72, 1.05]);
                    let col = forms::dimmed(brick(), shade);
                    add_turned_box(
                        &mut m.stone,
                        p,
                        axes(0.),
                        Vec3::new((hi - lo) * 0.5, h * 0.5 - 0.01, 0.14),
                        col,
                    )?;
                }
            }
        }
        Fill::Door | Fill::Shutters => {
            let leaves: &[f32] = if g.fill == Fill::Door {
                &[0.]
            } else {
                &[-1., 1.]
            };
            for &k in leaves {
                let half = if g.fill == Fill::Door { a } else { a * 0.5 };
                // One shutter hangs open on its lower hinge.
                let loose = k > 0. && rng.f32() < 0.6;
                let turn = if loose { axes(-38.) } else { axes(0.) };
                let mid = c + X * k * a * 0.5 + Z * if loose { 0.42 } else { -0.05 };
                let boards = (half * 2. / 0.24).round().max(2.) as usize;
                for i in 0..boards {
                    let u = ((i as f32 + 0.5) / boards as f32 - 0.5) * half * 2.;
                    let short = rng.range([0., 0.12]);
                    let p = mid + turn[0] * u - Y * short * 0.5;
                    let size = Vec3::new(half / boards as f32 - 0.008, b - 0.03 - short, 0.035);
                    add_turned_box(
                        &mut m.enamel,
                        p,
                        turn,
                        size,
                        forms::dimmed(timber(), rng.range([0.75, 1.1])),
                    )?;
                }
                for t in [-0.62, 0.62] {
                    let p = mid + Y * b * t + turn[2] * 0.055;
                    let size = Vec3::new(half * 0.96, 0.05, 0.022);
                    add_turned_box(&mut m.bronze, p, turn, size, iron())?;
                }
            }
        }
    }
    Ok(())
}

fn balcony(m: &mut Casting, y: f32, half: f32) -> EngineResult<()> {
    let deep = 1.35;
    for i in 0..5 {
        let x = (i as f32 - 2.) * half * 0.48;
        let p = Vec3::new(x, y - 0.105, 0.3);
        beam(&mut m.enamel, p, p + Z * (deep + 0.2), 0.16, timber())?;
    }
    for i in 0..6 {
        let p = Vec3::new(0., y + 0.01, 0.72 + 0.22 * i as f32);
        add_turned_box(
            &mut m.enamel,
            p,
            axes(0.),
            Vec3::new(half + 0.03 * (i % 2) as f32, 0.03, 0.1),
            timber(),
        )?;
    }
    let rail = Z * (0.5 + deep) + Y * (y + 1.);
    beam(
        &mut m.bronze,
        rail - X * half,
        rail + X * half,
        0.075,
        iron(),
    )?;
    for i in 0..15 {
        let p = rail + X * (i as f32 / 14. - 0.5) * half * 2.;
        beam(&mut m.bronze, p - Y * 0.98, p, 0.04, iron())?;
    }
    for k in BOTH {
        let p = Vec3::new(k * half, y + 1., 0.55);
        beam(&mut m.bronze, p, p + Z * (deep - 0.05), 0.073, iron())?;
    }
    Ok(())
}

/// The bath house: eight columns round a dry basin and its broken fountain.
fn baths(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let room = Hall::of(w, "old_baths")?;
    let mut m = Casting::default();
    let r = 5.2;
    for i in 0..24 {
        let a = TAU * (i as f32 + 0.5) / 24.;
        let d = Vec3::new(a.cos(), 0., a.sin());
        // The rim is broken where the drains took the water.
        if i % 11 == 3 {
            continue;
        }
        let half = Vec3::new(0.42, 0.34, r * PI / 24. + 0.03);
        let c = d * r + Y * 0.26;
        block(
            &mut m.stone,
            c,
            [d, Y, d.cross(Y)],
            half,
            washed(1.5, rng),
            SPLIT,
            rng,
        )?;
        let yaw = 90. - a.to_degrees();
        m.turned.push((
            Place::new(c.x, c.y, c.z).with_yaw_deg(yaw),
            Vec3::new(half.z, half.y, half.x),
        ));
    }
    for (y, r, h) in [(0., 1.25, 0.5), (1.75, 1.7, 0.4)] {
        turned(
            &mut m.stone,
            Y * y,
            [
                (-0.1, r * 0.75, 0.),
                (h * 0.3, r * 0.82, 0.),
                (h * 0.8, r * 1.1, 0.),
                (h, r * 1.12, 0.),
                (h * 1.04, r, 0.),
            ],
            26,
            washed(1. + y, rng),
        )?;
    }
    turned(
        &mut m.stone,
        Y * 0.4,
        [
            (0., 0.42, 0.),
            (0.5, 0.3, 0.),
            (1., 0.34, 0.),
            (1.45, 0.6, 0.),
        ],
        18,
        washed(1., rng),
    )?;
    m.stops.push((Y * 1.1, Vec3::new(1.2, 1.1, 1.2)));
    finish(m, WALL, vec![room.home], out)?;
    let mut spots = vec![];
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.;
        let p = Vec3::new(a.cos(), 0., a.sin()) * 9.;
        if w.open(room.world(p * 1.45 + Y * 1.5).to_array()) < 0. {
            spots.push(room.place(p, 0.));
        }
    }
    finish(slim_column(rng)?, WALL, spots, out)
}

/// A column of the old city, 6 m tall, as they stand in the baths.
fn slim_column(rng: &mut Rng) -> EngineResult<Casting> {
    let mut m = Casting::default();
    m.stone
        .add_box(Y * 0.1, Vec3::new(1.5, 0.5, 1.5), washed(0.5, rng))?;
    turned(
        &mut m.stone,
        Y * 0.35,
        [
            (-0.05, 0.66, 0.),
            (0.12, 0.7, 0.),
            (0.26, 0.6, 0.),
            (0.4, 0.52, 0.045),
            (2.6, 0.52, 0.045),
            (4.9, 0.45, 0.045),
            (5., 0.5, 0.),
            (5.3, 0.62, 0.),
            (5.6, 0.78, 0.),
        ],
        24,
        washed(3., rng),
    )?;
    block(
        &mut m.stone,
        Y * 6.18,
        axes(0.),
        Vec3::new(0.85, 0.24, 0.85),
        washed(7., rng),
        SAWN,
        rng,
    )?;
    m.stops.push((Y * 3., Vec3::new(0.55, 3., 0.55)));
    Ok(m)
}

/// The low tide wharf: the barred water gate the smugglers have the key to,
/// and the crane that empties their boats.
fn wharf(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let room = Hall::of(w, "low_tide_wharf")?;
    let mut m = Casting::default();
    let (r, spring) = (4.6, 4.2);
    // The gate's arch stands in the end wall, daylight behind its bars.
    let n = 15;
    for i in 0..n {
        let a = PI * (i as f32 + 0.5) / n as f32;
        let d = X * a.cos() + Y * a.sin();
        let half = Vec3::new(
            r * PI / n as f32 * 0.55,
            0.55,
            if i % 2 == 0 { 0.95 } else { 0.88 },
        );
        let c = Y * spring + d * (r + 0.5);
        block(
            &mut m.stone,
            c,
            [d.cross(Z), d, Z],
            half,
            washed(5., rng),
            SAWN,
            rng,
        )?;
    }
    for k in BOTH {
        for i in 0..5 {
            let h = spring / 5.;
            let c = X * k * (r + 0.5) + Y * h * (i as f32 + 0.5);
            let deep = if i % 2 == 0 { 0.92 } else { 0.86 };
            block(
                &mut m.stone,
                c,
                axes(0.),
                Vec3::new(0.62, h * 0.5, deep),
                washed(h * i as f32, rng),
                SAWN,
                rng,
            )?;
        }
    }
    for i in -6..=6 {
        let x = i as f32 * 0.68;
        let top = spring + (r * r - x * x).max(0.).sqrt();
        beam(
            &mut m.bronze,
            Vec3::new(x, -0.5, 0.2),
            Vec3::new(x, top, 0.2),
            0.14,
            iron(),
        )?;
    }
    for i in 0..5 {
        let y = 1.1 + 1.55 * i as f32;
        let x = if y > spring {
            (r * r - (y - spring).powi(2)).max(0.).sqrt()
        } else {
            r
        };
        beam(
            &mut m.bronze,
            Vec3::new(-x, y, 0.3),
            Vec3::new(x, y, 0.3),
            0.15,
            iron(),
        )?;
    }
    let day = rgb(150, 200, 222);
    let mut rim = vec![Vec3::new(-r, -0.5, -0.5), Vec3::new(r, -0.5, -0.5)];
    rim.extend((0..=16).map(|i| {
        let a = PI * i as f32 / 16.;
        Vec3::new(a.cos() * r, spring + a.sin() * r, -0.5)
    }));
    let ids = (rim.iter())
        .map(|p| {
            let id = m.light.add_point(*p)?;
            m.light.set_point_color(id, day)?;
            Ok(id)
        })
        .collect::<EngineResult<Vec<_>>>()?;
    cap_down(&mut m.light, &ids)?;
    m.lamps.push((Vec3::new(0., 4., 3.2), day, 9., 20.));
    m.stops.push((Y * 4., Vec3::new(r + 1., 4.5, 0.6)));
    let gate = room.place(Vec3::new(0., 0., -room.half.z + 0.35), 0.);
    finish(m, WALL, vec![gate], out)?;
    let ledge = room.half.x - 2.9;
    let cranes = [(1., 0.12), (1., -0.62)];
    let spots = (cranes.iter())
        .map(|&(k, t)| room.place(Vec3::new(k * ledge, 1.8, t * room.half.z), -90. * k))
        .collect();
    finish(crane()?, WALL, spots, out)
}

/// A quay crane: a post, a jib over the water, a net of casks.
fn crane() -> EngineResult<Casting> {
    let mut m = Casting::default();
    let wood = &mut m.enamel;
    beam(wood, -Y * 0.5, Y * 5.4, 0.42, timber())?;
    let tip = Vec3::new(0., 5.7, 4.9);
    beam(wood, Vec3::new(0., 5., -1.7), tip, 0.32, timber())?;
    beam(
        wood,
        Vec3::new(0., 2., 0.15),
        Vec3::new(0., 5.3, 2.9),
        0.26,
        timber(),
    )?;
    for k in BOTH {
        beam(
            wood,
            Vec3::new(k * 1.2, 0.1, 0.),
            Vec3::new(0., 1.7, 0.),
            0.2,
            timber(),
        )?;
        beam(
            wood,
            Vec3::new(0.04, 0.12, k * 1.2),
            Vec3::new(0.04, 1.6, 0.),
            0.19,
            timber(),
        )?;
    }
    let drum = Vec3::new(0., 1.2, -0.75);
    beam(wood, drum - X * 0.75, drum + X * 0.75, 0.34, timber())?;
    for k in BOTH {
        for i in 0..4 {
            let a = PI * (0.5 * i as f32 + 0.3);
            let d = Y * a.sin() + Z * a.cos();
            let hub = drum + X * k * 0.68;
            beam(wood, hub, hub + d * 0.62, 0.08, timber())?;
        }
    }
    let rope = rgb(150, 124, 88);
    beam(
        &mut m.cloth,
        drum + Y * 0.17,
        Vec3::new(0., 5.15, -1.5),
        0.05,
        rope,
    )?;
    let load = Vec3::new(0., 3.1, 4.8);
    beam(&mut m.cloth, tip - Y * 0.1, load + Y * 0.8, 0.06, rope)?;
    beam(
        &mut m.bronze,
        load + Y * 0.62,
        load + Y * 0.98,
        0.17,
        iron(),
    )?;
    for i in 0..10 {
        let a = TAU * i as f32 / 10.;
        let d = Vec3::new(a.cos(), 0., a.sin());
        beam(&mut m.cloth, load + Y * 0.7, load + d * 0.72, 0.04, rope)?;
        beam(
            &mut m.cloth,
            load + d * 0.72,
            load - Y * 0.75 + d * 0.3,
            0.04,
            rope,
        )?;
    }
    for (p, axis) in [
        (Vec3::new(-0.3, -0.3, 0.), Z),
        (Vec3::new(0.32, -0.28, 0.1), Z),
        (Vec3::new(0., 0.22, 0.02), X),
    ] {
        cask(&mut m, load + p, axis)?;
    }
    m.stops.push((Y * 1.5, Vec3::new(0.7, 1.5, 0.7)));
    Ok(m)
}

fn cask(m: &mut Casting, c: Vec3, axis: Vec3) -> EngineResult<()> {
    let at = |t: f32| c + axis * t;
    rib(
        &mut m.enamel,
        [
            (at(-0.4), 0.22),
            (at(-0.2), 0.27),
            (at(0.), 0.29),
            (at(0.2), 0.27),
            (at(0.4), 0.22),
        ],
        timber(),
    )?;
    let u = axis.any_orthonormal_vector();
    for t in [-0.27, 0.27] {
        hoop(&mut m.bronze, at(t), u, axis.cross(u), 0.265, 0.05, iron())?;
    }
    Ok(())
}

/// The bone galleries: niches packed to the arch, between ribs of stone.
fn bones(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let mut m = Casting::default();
    let (half, tall) = (1.6, 2.5);
    for k in BOTH {
        for i in 0..4 {
            let c = Vec3::new(k * (half + 0.24), 0.31 + 0.62 * i as f32, 0.1);
            block(
                &mut m.stone,
                c,
                axes(0.),
                Vec3::new(0.25, 0.3, 0.42),
                washed(5., rng),
                SAWN,
                rng,
            )?;
        }
    }
    for i in 0..9 {
        let a = PI * (i as f32 + 0.5) / 9.;
        let d = X * a.cos() + Y * a.sin();
        let c = Y * tall + d * (half + 0.24);
        let size = Vec3::new(
            half * PI / 9. * 0.6,
            0.25,
            if i % 2 == 0 { 0.44 } else { 0.4 },
        );
        block(
            &mut m.stone,
            c,
            [d.cross(Z), d, Z],
            size,
            washed(6., rng),
            SAWN,
            rng,
        )?;
    }
    block(
        &mut m.stone,
        Y * 0.12 + Z * 0.2,
        axes(0.),
        Vec3::new(half + 0.6, 0.16, 0.56),
        washed(4., rng),
        SAWN,
        rng,
    )?;
    // The bones stand in their arch a hand's breadth back.
    let mut heap = Mesh::new();
    let mut rim = vec![Vec3::new(-half, 0.2, 0.16), Vec3::new(half, 0.2, 0.16)];
    rim.extend((0..=14).map(|i| {
        let a = PI * i as f32 / 14.;
        Vec3::new(a.cos() * half, tall + a.sin() * half, 0.16)
    }));
    let ids = (rim.iter())
        .map(|p| heap.add_point(*p))
        .collect::<EngineResult<Vec<_>>>()?;
    cap_down(&mut heap, &ids)?;
    stone_of("undercroft_bones", 2.2, &mut heap)?;
    let mut places = Hall::of(w, "first_ossuary")?.wall_spots(w, 4.6, 3.6, 0.15);
    places.extend(Hall::of(w, "plague_shelf")?.wall_spots(w, 4.6, 3.6, 0.15));
    out.0.push((heap.prepare(), places.clone()));
    finish(m, TOMB, places, out)
}

/// Aurel the Fourth's chair on its three steps, and his house round him in
/// stone boxes with their likenesses on the lids.
fn throne(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let room = Hall::of(w, "kings_ward")?;
    let mut m = Casting::default();
    for i in 0..3 {
        let half = Vec3::new(5.2 - 1.1 * i as f32, 0.2, 3.9 - 0.9 * i as f32);
        let c = Y * (0.12 + 0.36 * i as f32) - Z * 0.15 * i as f32;
        block(&mut m.stone, c, axes(0.), half, washed(4., rng), SPLIT, rng)?;
        m.stops.push((c, half));
    }
    let seat = Y * 1.04 - Z * 0.6;
    let pale = rgb(246, 244, 236);
    let mut lay = |m: &mut Casting, c: Vec3, h: Vec3| {
        m.stops.push((seat + c, h));
        block(&mut m.stone, seat + c, axes(0.), h, pale, SAWN, rng)
    };
    lay(&mut m, Vec3::new(0., 0.55, 0.), Vec3::new(1.3, 0.55, 1.05))?;
    lay(
        &mut m,
        Vec3::new(0., 2.6, -1.05),
        Vec3::new(1.38, 2.6, 0.34),
    )?;
    for k in BOTH {
        lay(
            &mut m,
            Vec3::new(k * 1.42, 0.95, -0.02),
            Vec3::new(0.27, 0.95, 1.12),
        )?;
        lay(
            &mut m,
            Vec3::new(k * 1.62, 2.9, -1.07),
            Vec3::new(0.3, 2.9, 0.42),
        )?;
    }
    for k in BOTH {
        // Waves run down the arms, a finial like a ship's lantern on each post.
        let arm = seat + Vec3::new(k * 1.42, 1.92, 1.1);
        hoop(&mut m.bronze, arm - Y * 0.24, Y, Z, 0.24, 0.12, verdigris())?;
        let post = seat + Vec3::new(k * 1.62, 5.8, -1.07);
        turned(
            &mut m.bronze,
            post,
            [
                (0., 0.3, 0.),
                (0.12, 0.34, 0.),
                (0.25, 0.16, 0.),
                (0.45, 0.3, 0.),
                (0.8, 0.33, 0.),
                (1.1, 0.12, 0.),
                (1.5, 0.03, 0.),
            ],
            16,
            verdigris(),
        )?;
    }
    // The Valen sun going down behind the king's head.
    let sun = seat + Vec3::new(0., 5.1, -0.95);
    for i in 0..11 {
        let a = PI * i as f32 / 10.;
        let d = X * a.cos() + Y * a.sin();
        let long = if i % 2 == 0 { 2. } else { 1.45 };
        beam(
            &mut m.bronze,
            sun + d * 0.75,
            sun + d * long,
            0.13,
            verdigris(),
        )?;
    }
    hoop(&mut m.bronze, sun, X, Y, 0.72, 0.17, verdigris())?;
    relief(&mut m, seat - Z * 0.71, pale)?;
    // What grew on it.
    for _ in 0..70 {
        let k = if rng.f32() < 0.5 { -1. } else { 1. };
        let p = match (rng.f32() * 3.) as usize {
            0 => Vec3::new(rng.range([-1.2, 1.2]), rng.range([0.1, 1.]), 1.06),
            1 => Vec3::new(k * 1.7, rng.range([0.1, 1.5]), rng.range([-1., 1.])),
            _ => Vec3::new(
                k * 1.62 + rng.range([-0.25, 0.25]),
                rng.range([0.4, 3.4]),
                -0.64,
            ),
        };
        let size = rng.range([0.05, 0.13]);
        turned(
            &mut m.stone,
            seat + p - Y * size * 0.4,
            [
                (0., size, 0.),
                (size * 0.8, size * 0.75, size * 0.12),
                (size * 1.3, size * 0.4, 0.),
            ],
            9,
            rgb(255, 252, 240),
        )?;
    }
    m.lamps
        .push((seat + Vec3::new(0., 3.4, 2.8), rgb(122, 190, 226), 3., 10.));
    let back = -room.half.z * 0.56;
    finish(m, TOMB, vec![room.place(Vec3::new(0., 0., back), 0.)], out)?;
    // An old well of the upper town ends in the dome before his feet.
    let shaft = Vec3::new(0., 0., back + 2.6);
    let roof = roof_over(w, &room, shaft.x, shaft.z);
    let mut m = Casting::default();
    oculus(&mut m, roof - 0.35, roof + 0.2, rgb(150, 206, 232), rng)?;
    finish(m, TOMB, vec![room.place(shaft, 0.)], out)?;
    let lit = room.world(shaft + Y * (roof - 0.5));
    out.1
        .push(Lamp::spot(lit, -Y, 30., rgb(168, 216, 240), 380., 30.));
    chains(w, &room, out)?;
    gold_drift(w, &room, back, rng, out)?;
    tombs(w, &room, rng, out)
}

/// The king's ship under sail over three lines of sea, cut into his chair's
/// back: `at` is the middle of its foot, on the face, +z the room.
fn relief(m: &mut Casting, at: Vec3, tint: Color) -> EngineResult<()> {
    let p = |x: f32, y: f32| at + Vec3::new(x, y, 0.02);
    for row in 0..3 {
        let y = 1.75 + 0.24 * row as f32;
        for i in 0..6 {
            let x = -1.05 + 0.36 * i as f32 + 0.08 * row as f32;
            beam(&mut m.stone, p(x, y), p(x + 0.17, y + 0.12), 0.07, tint)?;
            beam(
                &mut m.stone,
                p(x + 0.17, y + 0.12),
                p(x + 0.34, y),
                0.065,
                tint,
            )?;
        }
    }
    let hull = [(-0.95, 3.0), (-0.62, 2.66), (0.55, 2.62), (1., 3.12)];
    for pair in hull.windows(2) {
        beam(
            &mut m.stone,
            p(pair[0].0, pair[0].1),
            p(pair[1].0, pair[1].1),
            0.13,
            tint,
        )?;
    }
    beam(&mut m.stone, p(-0.95, 3.02), p(1., 3.1), 0.08, tint)?;
    beam(&mut m.stone, p(-0.02, 3.06), p(-0.02, 4.72), 0.09, tint)?;
    for (y, half) in [(3.35, 0.78), (4.5, 0.6)] {
        beam(&mut m.stone, p(-half, y), p(half, y), 0.075, tint)?;
    }
    for i in 0..5 {
        let t = i as f32 / 4. * 2. - 1.;
        beam(
            &mut m.stone,
            p(t * 0.74, 3.38),
            p(t * 0.56, 4.47),
            0.055,
            tint,
        )?;
    }
    Ok(())
}

/// Chains that carried the ward's lamps, hanging from the dome.
fn chains(w: &Warren, room: &Hall, out: &mut Out) -> EngineResult<()> {
    let spots = [
        (-0.52, -0.2),
        (0.5, -0.32),
        (-0.3, 0.42),
        (0.36, 0.36),
        (0.62, 0.1),
        (-0.66, 0.16),
    ];
    for (kind, group) in spots.chunks(3).enumerate() {
        let mut m = Casting::default();
        let links = 22 + 9 * kind;
        for i in 0..links {
            let c = -Y * (0.05 + 0.27 * i as f32);
            let side = if i % 2 == 0 { X } else { Z };
            hoop(&mut m.bronze, c, side, Y * 1.45, 0.12, 0.045, iron())?;
        }
        // Three arms hold the ring that held the candles.
        let hub = -Y * (0.27 * links as f32 - 0.06);
        hoop(&mut m.bronze, hub - Y * 0.5, X, Z, 0.42, 0.07, iron())?;
        for i in 0..3 {
            let a = TAU * i as f32 / 3.;
            beam(
                &mut m.bronze,
                hub,
                hub - Y * 0.5 + Vec3::new(a.cos(), 0., a.sin()) * 0.42,
                0.03,
                iron(),
            )?;
        }
        let spots = (group.iter())
            .map(|&(u, v)| {
                let (x, z) = (u * room.half.x, v * room.half.z);
                room.place(Vec3::new(x, roof_over(w, room, x, z) + 0.1, z), 50. * u)
            })
            .collect();
        finish(m, TOMB, spots, out)?;
    }
    Ok(())
}

/// Coins under the water round the king's steps: his people still pay him.
fn gold_drift(
    w: &Warren,
    room: &Hall,
    back: f32,
    rng: &mut Rng,
    out: &mut Out,
) -> EngineResult<()> {
    let mut m = Casting::default();
    for i in 0..150 {
        let a = rng.f32() * PI;
        let far = 5.6 + 6. * rng.f32() * rng.f32();
        let p = Vec3::new(a.cos() * far, 0., back + a.sin() * far * 0.85);
        let at = room.world(p);
        let floor = w.drawn_floor(at.x, at.y, at.z).unwrap_or(at.y);
        let c = p + Y * (floor - at.y + 0.012 + 0.0012 * (i % 9) as f32);
        let r = rng.range([0.05, 0.085]);
        turned(
            &mut m.bronze,
            c,
            [(0., r, 0.), (0.016, r, 0.), (0.02, r * 0.85, 0.)],
            9,
            gold(),
        )?;
    }
    finish(m, TOMB, vec![room.home], out)
}

/// The iron stands whose flames burn blue: two rows on the way to the king,
/// and a ring round him.
fn blue_lights(w: &Warren, out: &mut Out) -> EngineResult<()> {
    let mut m = Casting::default();
    for i in 0..3 {
        let a = TAU * i as f32 / 3.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        beam(&mut m.bronze, d * 0.42 - Y * 0.1, Y * 0.62, 0.07, iron())?;
    }
    turned(
        &mut m.bronze,
        Y * 0.55,
        [
            (0., 0.06, 0.),
            (0.35, 0.045, 0.),
            (0.4, 0.085, 0.),
            (0.46, 0.045, 0.),
            (0.95, 0.05, 0.),
            (1.02, 0.2, 0.),
            (1.14, 0.25, 0.),
            (1.16, 0.2, 0.),
        ],
        12,
        iron(),
    )?;
    m.beds.push((Y * 1.68, 0.19));
    m.stops.push((Y * 0.85, Vec3::new(0.2, 0.85, 0.2)));
    let nave = Hall::of(w, "first_ossuary")?;
    let ward = Hall::of(w, "kings_ward")?;
    let mut places = vec![];
    for k in BOTH {
        for v in [-0.86, -0.6] {
            places.push(nave.place(Vec3::new(k * nave.half.x * 0.4, 0., v * nave.half.z), 0.));
        }
        for (u, v) in [(0.2, -0.38), (0.36, -0.5), (0.5, 0.28)] {
            places.push(ward.place(Vec3::new(k * u * ward.half.x, 0., v * ward.half.z), 0.));
        }
    }
    finish(m, TOMB, places, out)
}

fn tombs(w: &Warren, room: &Hall, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let mut m = Casting::default();
    let body = Y * 0.72;
    block(
        &mut m.stone,
        Y * 0.12,
        axes(0.),
        Vec3::new(1.12, 0.16, 2.05),
        washed(3., rng),
        SPLIT,
        rng,
    )?;
    block(
        &mut m.stone,
        body,
        axes(0.),
        Vec3::new(0.92, 0.5, 1.85),
        washed(4., rng),
        SAWN,
        rng,
    )?;
    block(
        &mut m.stone,
        Y * 1.33,
        axes(1.2),
        Vec3::new(1.04, 0.13, 1.97),
        washed(6., rng),
        SPLIT,
        rng,
    )?;
    for k in BOTH {
        for i in 0..4 {
            let c = body + X * k * 0.93 + Z * (i as f32 - 1.5) * 0.86;
            hoop(&mut m.stone, c, Y, Z, 0.27, 0.07, washed(5., rng))?;
            boss(&mut m.bronze, c + X * k * 0.02, 0.11, verdigris())?;
        }
    }
    m.stops.push((Y * 0.75, Vec3::new(1.05, 0.75, 1.95)));
    let mut places = vec![];
    for i in 0..10 {
        let a = TAU * (i as f32 + 0.5) / 10.;
        let p = Vec3::new(
            a.cos() * room.half.x * 0.76,
            0.,
            a.sin() * room.half.z * 0.74,
        );
        // Not in a doorway, not behind the throne.
        let door = [1.35, 1.6]
            .iter()
            .any(|t| w.open(room.world(p * *t + Y * 2.).to_array()) > 0.);
        if door || (a.sin() < -0.6) {
            continue;
        }
        places.push(room.place(p, 90. - a.to_degrees()));
    }
    let rest = Hall::of(w, "wardens_rest")?;
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.;
        let p = Vec3::new(a.cos() * 8.6, 0., a.sin() * 8.6);
        if w.open(rest.world(p * 1.6 + Y * 2.).to_array()) < 0. {
            places.push(rest.place(p, 90. - a.to_degrees()));
        }
    }
    finish(m, TOMB, places, out)
}
