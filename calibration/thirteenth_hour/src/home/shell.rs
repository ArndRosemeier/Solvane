//! The body of the room: parquet over every side, brass where two of them
//! meet, the enamel and gilding seen from outside, and the glass passage.
use super::kit::{chance, gilding, knob, shade, wire, Kit, Sets};
use super::windows::{self, ground_by, Window};
use super::{at, brass, Files, Made, Make};
use crate::room::{self, Side, HALF, LEVEL, PASSAGE, PORCH, REACH, ROUND};
use engine::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// How thick the walls are.
const THICK: f32 = 0.45;
/// The dark border along the joint of two floors.
const BORDER: f32 = 0.42;

#[derive(Clone, Copy)]
struct Spot {
    p: Vec3,
    up: Vec3,
    uv: Vec2,
}

impl Spot {
    fn toward(self, o: Self, t: f32) -> Self {
        Self {
            p: self.p.lerp(o.p, t),
            up: self.up.lerp(o.up, t).normalize(),
            uv: self.uv.lerp(o.uv, t),
        }
    }
}

/// What is left of a patch of floor beside a round window.
fn beside(patch: Vec<Spot>, window: &Window) -> Vec<Spot> {
    let off = |s: &Spot| s.p.distance(window.mid) - window.r;
    let mut out = vec![];
    for (i, &a) in patch.iter().enumerate() {
        let b = patch[(i + 1) % patch.len()];
        let (da, db) = (off(&a), off(&b));
        if da >= 0. {
            out.push(a);
        }
        if (da < 0.) != (db < 0.) {
            out.push(a.toward(b, da / (da - db)));
        }
    }
    out
}

/// Lines over a side, no farther apart than the clipped windows need.
fn lines() -> Vec<f32> {
    let marks = {
        let mut v = room::lines();
        v.extend([BORDER - REACH, REACH - BORDER]);
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        v
    };
    let mut out = vec![marks[0]];
    for pair in marks.windows(2) {
        let n = ((pair[1] - pair[0]) / 0.5).ceil() as usize;
        out.extend((1..=n).map(|i| pair[0] + (pair[1] - pair[0]) * i as f32 / n as f32));
    }
    out
}

/// Puts a patch down, looking along `sign` times its up, `down` below the ground.
fn lay(m: &mut Mesh, patch: &[Spot], sign: f32, down: f32, color: Color) -> EngineResult<()> {
    if patch.len() < 3 {
        return Ok(());
    }
    let mut ids = patch
        .iter()
        .map(|s| {
            let id = m.add_point(s.p - s.up * down)?;
            m.set_point_normal(id, s.up * sign)?;
            m.set_point_uv(id, s.uv.to_array())?;
            m.set_point_color(id, color)?;
            Ok(id)
        })
        .collect::<EngineResult<Vec<_>>>()?;
    if sign < 0. {
        ids.reverse();
    }
    // A clipped corner may leave two points in one place.
    if ids.len() == 4 {
        return m.add_face(&ids);
    }
    for i in 1..ids.len() - 1 {
        m.add_triangle(ids[0], ids[i], ids[i + 1])?;
    }
    Ok(())
}

struct Skins {
    parquet: Mesh,
    tiles: Mesh,
    enamel: Mesh,
}

fn skins(windows: &[Window]) -> EngineResult<Skins> {
    let mut skins = Skins { parquet: Mesh::new(), tiles: Mesh::new(), enamel: Mesh::new() };
    let lines = lines();
    for (k, side) in Side::ALL.into_iter().enumerate() {
        let spot = |i: usize, j: usize| {
            let (p, up) = side.at(lines[i], lines[j]);
            Spot { p, up, uv: Vec2::new(lines[i], lines[j]) }
        };
        // Each side was laid by itself: a shade of its own.
        let tone = [196, 180, 0, 170, 188, 176][k] as u8;
        for j in 1..lines.len() {
            for i in 1..lines.len() {
                let mid = Vec2::new(lines[i - 1] + lines[i], lines[j - 1] + lines[j]) * 0.5;
                if room::cut_by_porch(side.at(mid.x, mid.y).0) {
                    continue;
                }
                let mut patch = vec![spot(i - 1, j - 1), spot(i, j - 1), spot(i, j), spot(i - 1, j)];
                // Counter-clockwise from above: `right` runs to the walker's right.
                for window in windows {
                    if patch.iter().any(|s| s.p.distance(window.mid) < window.r) {
                        patch = beside(patch, window);
                    }
                }
                let border = mid.abs().max_element() > REACH - BORDER;
                let worn = chance((mid.x * 0.7).round() as i32 as u32 ^ ((mid.y * 0.7).round() as i32 as u32) << 9);
                let f = 0.9 + worn * 0.14;
                let color = if border {
                    rgb(96, 70, 66)
                } else {
                    let t = |v: f32| (v * f).min(255.) as u8;
                    rgb(t(f32::from(tone)), t(f32::from(tone) * 1.02), t(f32::from(tone) * 1.16))
                };
                if side == Side::NORTH && !border {
                    // Clay, for wet feet and spilt water.
                    lay(&mut skins.tiles, &patch, 1., 0., shade((206, 172, 132), (i * 31 + j) as u32, 0.12))?;
                } else {
                    lay(&mut skins.parquet, &patch, 1., 0., color)?;
                }
                // The outside: midnight enamel, a little uneven like all enamel.
                let seed = (k * 4096 + j * 64 + i) as u32;
                lay(&mut skins.enamel, &patch, -1., THICK, shade((44, 66, 108), seed, 0.16))?;
            }
        }
    }
    for m in [&mut skins.parquet, &mut skins.tiles] {
        m.map_uvs(|[u, v]| [u, -v]);
    }
    Ok(skins)
}

/// Brass let into the joint of two floors, and vines in the curves beside it.
fn joints(kit: &mut Kit, windows: &[Window]) -> EngineResult<()> {
    let free = |p: Vec3, more: f32| {
        !room::cut_by_porch(p) && windows.iter().all(|w| w.mid.distance(p) > w.r + more)
    };
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    for k in 0..3 {
        let (along, a, b) = (axes[k], axes[(k + 1) % 3], axes[(k + 2) % 3]);
        for (s, t) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            let edge = |x: f32| ground_by(along * x + (a * s + b * t) * HALF);
            for off in [-BORDER, 0., BORDER] {
                let mut run = vec![];
                for i in 0..=90 {
                    let x = (i as f32 / 45. - 1.) * 9.9;
                    let across = (a * s - b * t).normalize() * off;
                    let (p, up) = ground_by(edge(x).0 + across);
                    if free(p, 0.12) {
                        run.push((p, up, if off == 0. { 0.05 } else { 0.022 }));
                    }
                    if !free(p, 0.12) || i == 90 {
                        if run.len() > 2 {
                            super::kit::ribbon(&mut kit.gilt, &run, brass())?;
                        }
                        run.clear();
                    }
                }
            }
            vines(kit, along, (a * s + b * t) * HALF, false, &free)?;
        }
    }
    Ok(())
}

/// Gold leaf let into a curve to both sides of its joint: a vine that winds
/// between two lines, curled into every bend, as far as no window is.
fn vines(kit: &mut Kit, along: Vec3, out: Vec3, outside: bool, free: &dyn Fn(Vec3, f32) -> bool) -> EngineResult<()> {
    const BEND: f32 = 0.86;
    let gold = rgb(214, 150, 62);
    let broad = if outside { 2.6 } else { 1.7 };
    // `y` runs over the curve: turn the way out about the edge.
    let on = |x: f32, y: f32| ground_by(along * x + Quat::from_axis_angle(along, y / ROUND) * out);
    for side in [-1f32, 1.] {
        let line = |x: f32, y: f32| on(x, side * (1.62 + y));
        let mut draw = |spots: &[(f32, f32)], half: &dyn Fn(f32) -> f32| -> EngineResult<()> {
            let n = spots.len() as f32;
            let mut run = vec![];
            for (i, &(x, y)) in spots.iter().enumerate() {
                let (p, up) = line(x, y);
                let open = free(p, 0.24);
                if open {
                    // Outside it lies on the enamel and looks the other way.
                    let (p, up) = if outside { (p - up * THICK, -up) } else { (p, up) };
                    run.push((p, up, half(i as f32 / n) * broad));
                }
                if !open || i + 1 == spots.len() {
                    if run.len() > 2 {
                        super::kit::ribbon(if outside { &mut kit.gilt } else { &mut kit.fine }, &run, gold)?;
                    }
                    run.clear();
                }
            }
            Ok(())
        };
        let steps = (6.88 * 2. / 0.11) as usize;
        let row = |y: &dyn Fn(f32) -> f32| -> Vec<_> {
            (0..=steps).map(|i| -6.88 + i as f32 * 0.11).map(|x| (x, y(x))).collect()
        };
        for y in [-0.47, 0.47] {
            draw(&row(&move |_| y), &|_| 0.016)?;
        }
        draw(&row(&|x| 0.24 * (x / BEND * std::f32::consts::PI).sin()), &|_| 0.02)?;
        for k in -8i32..8 {
            // The stem swings up in every other bend; the curl fills the hollow under it.
            let up = if k.rem_euclid(2) == 0 { 1f32 } else { -1. };
            let mid = ((k as f32 + 0.5) * BEND, -0.1 * up);
            let curl: Vec<_> = (0..=26)
                .map(|i| {
                    let t = i as f32 / 26.;
                    let r = 0.29 * (1. - t).powf(0.75) + 0.035;
                    let a = up * (std::f32::consts::PI * 0.94 - t * TAU * 1.35);
                    (mid.0 + r * a.cos() * 1.1, mid.1 + r * a.sin())
                })
                .collect();
            draw(&curl, &|t| 0.021 - 0.009 * t)?;
            // Its berry, and three leaves off the stem.
            let berry: Vec<_> = (0..5).map(|i| (mid.0 + 0.045 * (i as f32 * 0.5 - 1.), mid.1)).collect();
            draw(&berry, &|t| 0.045 * (1. - (t * 2.5 - 1.).powi(2) * 0.8).max(0.1))?;
            for (from, way) in [(-0.36f32, 0.6f32), (0.05, 1.3), (0.38, 2.3)] {
                let foot = (mid.0 + from, 0.24 * up * ((from / BEND + 0.5) * std::f32::consts::PI).sin());
                let leaf: Vec<_> = (0..6)
                    .map(|i| {
                        let t = i as f32 / 5. * 0.17;
                        (foot.0 + way.cos() * t, (foot.1 + up * way.sin() * t).clamp(-0.43, 0.43))
                    })
                    .collect();
                draw(&leaf, &|t| 0.034 * (t * std::f32::consts::PI * 1.15).sin().max(0.08))?;
            }
        }
    }
    Ok(())
}

/// A carpet along stations of (middle, up, way across), `half` wide.
pub(super) fn strip(stations: &[(Vec3, Vec3, Vec3)], half: f32, tile: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut last: Option<[_; 2]> = None;
    let mut run = 0.;
    for (i, &(p, up, across)) in stations.iter().enumerate() {
        if i > 0 {
            run += p.distance(stations[i - 1].0);
        }
        let mut edge = |s: f32| -> EngineResult<_> {
            let id = m.add_point(p + across * half * s + up * 0.011)?;
            m.set_point_normal(id, up)?;
            m.set_point_uv(id, [0.5 + s * 0.5, run / tile])?;
            m.set_point_color(id, rgb(255, 255, 255))?;
            Ok(id)
        };
        let pair = [edge(-1.)?, edge(1.)?];
        if let Some([a, b]) = last.replace(pair) {
            m.add_quad(a, b, pair[1], pair[0])?;
        }
    }
    m.set_surface_material(SurfaceMaterial { roughness: 0.96, ..Default::default() });
    Ok(m)
}

/// Where the long runner goes: right round the room, over four floors, a
/// little to the porch's side of the middle.
const RUNNER_AHEAD: f32 = 3.4;
const RUNNER_HALF: f32 = 0.85;

fn runner(files: Files<'_>, made: &mut Made) -> EngineResult<()> {
    let mut way = vec![];
    // Up the west side, over the floor, down the east side and home.
    let sides = [
        (Side::ENTRANCE, 0),
        (Side::WEST, 1),
        (Side::FLOOR, 0),
        (Side::EAST, 2),
    ];
    for (side, kind) in sides {
        for i in 0..64 {
            let t = REACH * (i as f32 / 32. - 1.);
            let (p, up) = match kind {
                0 => side.at(t, -RUNNER_AHEAD),
                1 => side.at(-RUNNER_AHEAD, -t),
                _ => side.at(RUNNER_AHEAD, t),
            };
            way.push((p, up, Vec3::Z));
        }
    }
    way.push(way[0]);
    let round = way.windows(2).map(|w| w[0].0.distance(w[1].0)).sum::<f32>();
    let mut m = strip(&way, RUNNER_HALF, round / 44.)?;
    super::kit::paint(&mut m, files, "runner.jpg")?;
    made.add(m, Place::default(), Make::Plain, true);
    // Through the passage, to the doormat.
    let path: Vec<_> = room::passage()
        .into_iter()
        .map(|(p, w)| {
            let ahead = Vec3::new(w.x, 0., w.y);
            (Vec3::new(p.x, HALF, p.y), Vec3::NEG_Y, ahead.cross(Vec3::NEG_Y))
        })
        .collect();
    let mut m = strip(&path, 0.8, round / 44.)?;
    super::kit::paint(&mut m, files, "runner.jpg")?;
    made.add(m, Place::default(), Make::Plain, true);
    Ok(())
}

/// Four corners in ring order as one looks at them.
fn quad(m: &mut Mesh, q: [Vec3; 4], color: Color, both: bool) -> EngineResult<()> {
    let ids = q
        .iter()
        .zip([[2.5, 0.], [2.5, 0.], [2.5, 1.], [2.5, 1.]])
        .map(|(&p, uv)| {
            let id = m.add_point(p)?;
            m.set_point_color(id, color)?;
            m.set_point_uv(id, uv)?;
            Ok(id)
        })
        .collect::<EngineResult<Vec<_>>>()?;
    m.add_face(&ids)?;
    if both {
        let mut ids = q
            .iter()
            .zip([[2.5, 0.], [2.5, 0.], [2.5, 1.], [2.5, 1.]])
            .map(|(&p, uv)| {
                let id = m.add_point(p)?;
                m.set_point_color(id, color)?;
                m.set_point_uv(id, uv)?;
                Ok(id)
            })
            .collect::<EngineResult<Vec<_>>>()?;
        ids.reverse();
        m.add_face(&ids)?;
    }
    Ok(())
}

/// The cross section of the glass passage: (across, over its floor), from
/// one foot over the top to the other.
fn vault() -> Vec<Vec2> {
    let mut half = vec![Vec2::new(PASSAGE, 0.), Vec2::new(PASSAGE, 1.05), Vec2::new(PASSAGE, 2.3)];
    half.extend((1..=5).map(|i| {
        let (s, c) = (FRAC_PI_2 * i as f32 / 5.).sin_cos();
        Vec2::new(PASSAGE * c, 2.3 + 1.7 * s)
    }));
    let back: Vec<_> = half.iter().rev().skip(1).map(|p| Vec2::new(-p.x, p.y)).collect();
    half.extend(back);
    half
}

/// The passage from the arch's window: brass bows, glass between them, a
/// floor of the same parquet, ending as a porch in the room.
fn passage(kit: &mut Kit, parquet: &mut Mesh, enamel: &mut Mesh, clear: &mut Mesh, made: &mut Made) -> EngineResult<()> {
    let mut way = room::passage();
    // More stations in the straight run into the room.
    let end = way.pop().expect("has an end");
    let from = way[way.len() - 1].0;
    for z in [HALF + THICK, HALF - 0.26] {
        way.push((Vec2::new(from.x, z), end.1));
    }
    let outside = way.len() - 1;
    way.push(end);
    let spot = |(p, w): (Vec2, Vec2), s: Vec2| Vec3::new(p.x + w.y * s.x, HALF - s.y, p.y - w.x * s.x);
    let bow = vault();
    let mut run = 0.;
    for (i, &station) in way.iter().enumerate() {
        let bowed = i % 4 == 0 && i < outside || i == outside - 1;
        if bowed {
            let line: Vec<_> = bow.iter().map(|&s| spot(station, s * Vec2::new(1.02, 1.01))).collect();
            wire(&mut kit.gilt, &line, 0.055, brass())?;
            let jewel = spot(station, Vec2::new(0., 3.86));
            kit.glow.append_translated(&Shape::ball(jewel, 0.09, rgb(255, 208, 140))?, Vec3::ZERO)?;
            if i % 8 == 0 {
                made.lights.push(super::Light { at: spot(station, Vec2::new(0., 3.4)), bright: 5., reach: 6., color: rgb(255, 208, 140) });
            }
        }
        if i == 0 {
            continue;
        }
        let before = way[i - 1];
        let next = run + before.0.distance(station.0);
        floor_piece(parquet, enamel, [spot(before, Vec2::ZERO), spot(station, Vec2::ZERO)], [before.1, station.1], [run, next], i <= outside)?;
        run = next;
        if i < outside {
            for (k, pair) in bow.windows(2).enumerate() {
                let q = [spot(before, pair[0]), spot(station, pair[0]), spot(station, pair[1]), spot(before, pair[1])];
                let low = k == 0 || k + 2 == bow.len();
                quad(clear, q, if low { rgba(104, 168, 190, 70) } else { rgba(186, 214, 226, 40) }, true)?;
            }
        }
    }
    for (x, h, r) in [(PASSAGE, 1.05, 0.045), (PASSAGE, 2.3, 0.045), (PASSAGE, 0.05, 0.07)] {
        for s in [-1., 1.] {
            let line: Vec<_> = way[..outside].iter().map(|&w| spot(w, Vec2::new(x * s, h))).collect();
            wire(&mut kit.gilt, &line, r, brass())?;
        }
    }
    porch(kit, clear, made)
}

/// One length of the passage's floor: boards above, enamel below and beside.
fn floor_piece(parquet: &mut Mesh, enamel: &mut Mesh, p: [Vec3; 2], way: [Vec2; 2], run: [f32; 2], outside: bool) -> EngineResult<()> {
    let right = |w: Vec2| Vec3::new(w.y, 0., -w.x);
    let edge = |k: usize, s: f32| p[k] + right(way[k]) * s * PASSAGE;
    let mut ids = vec![];
    // They hang: seen from the sky it would run the other way round.
    for (k, s) in [(0, -1.), (0, 1.), (1, 1.), (1, -1.)] {
        let id = parquet.add_point(edge(k, s))?;
        parquet.set_point_normal(id, Vec3::NEG_Y)?;
        parquet.set_point_uv(id, [s * PASSAGE, run[k]])?;
        parquet.set_point_color(id, rgb(190, 192, 214))?;
        ids.push(id);
    }
    parquet.add_face(&ids)?;
    if outside {
        let up = Vec3::Y * 0.3;
        let blue = rgb(44, 66, 108);
        quad(enamel, [edge(0, 1.) + up, edge(1, 1.) + up, edge(1, -1.) + up, edge(0, -1.) + up], blue, false)?;
        quad(enamel, [edge(0, -1.) + up, edge(1, -1.) + up, edge(1, -1.), edge(0, -1.)], blue, false)?;
        quad(enamel, [edge(1, 1.) + up, edge(0, 1.) + up, edge(0, 1.), edge(1, 1.)], blue, false)?;
    }
    Ok(())
}

/// The dormer the passage ends in: two glass cheeks, a barrel roof and a
/// brass front, open toward the room.
fn porch(kit: &mut Kit, clear: &mut Mesh, made: &mut Made) -> EngineResult<()> {
    // Where the ground's curve stands so high over the floor of the porch.
    let back = |h: f32| LEVEL + (ROUND * ROUND - (ROUND - h) * (ROUND - h)).max(0.).sqrt();
    let v = |x: f32, h: f32, z: f32| Vec3::new(x, HALF - h, z);
    let green = rgba(150, 196, 200, 22);
    for s in [-1f32, 1.] {
        let x = s * PASSAGE;
        for i in 0..8 {
            let (a, b) = (PORCH * i as f32 / 8., PORCH * (i as f32 + 1.) / 8.);
            quad(clear, [v(x, a, LEVEL), v(x, a, back(a)), v(x, b, back(b)), v(x, b, LEVEL)], green, true)?;
        }
        let foot: Vec<_> = (0..=10).map(|i| {
            let h = PORCH * i as f32 / 10.;
            v(x, h, back(h))
        }).collect();
        wire(&mut kit.gilt, &foot, 0.05, brass())?;
        // The posts of its front, turned, each with a lamp.
        super::kit::bar(&mut kit.gilt, &[
            (v(x, 0., LEVEL), 0.13), (v(x, 0.12, LEVEL), 0.12), (v(x, 0.2, LEVEL), 0.06),
            (v(x, 1.5, LEVEL), 0.05), (v(x, 1.56, LEVEL), 0.09), (v(x, 1.62, LEVEL), 0.05),
            (v(x, PORCH - 0.12, LEVEL), 0.06), (v(x, PORCH, LEVEL), 0.12),
        ], 10, brass())?;
        let lamp = v(x, PORCH + 0.24, LEVEL);
        kit.glow.append_translated(&Shape::ball(lamp, 0.17, rgb(255, 206, 140))?, Vec3::ZERO)?;
        made.lights.push(super::Light { at: lamp + Vec3::new(0., -0.3, -0.3), bright: 7., reach: 6., color: rgb(255, 206, 140) });
        wire(&mut kit.gilt, &[v(x, PORCH, LEVEL), v(x, PORCH, back(PORCH))], 0.05, brass())?;
        for t in [0.33, 0.66] {
            let z = LEVEL + (back(PORCH) - LEVEL) * t;
            let low = PORCH.min(ROUND - (ROUND * ROUND - (z - LEVEL) * (z - LEVEL)).max(0.).sqrt());
            wire(&mut kit.gilt, &[v(x, low, z), v(x, PORCH, z)], 0.03, brass())?;
        }
    }
    let arch = |t: f32| {
        let (s, c) = (std::f32::consts::PI * t).sin_cos();
        Vec2::new(PASSAGE * c, PORCH + 0.9 * s)
    };
    for i in 0..12 {
        let (a, b) = (arch(i as f32 / 12.), arch((i as f32 + 1.) / 12.));
        quad(clear, [v(a.x, a.y, LEVEL), v(a.x, a.y, back(a.y)), v(b.x, b.y, back(b.y)), v(b.x, b.y, LEVEL)], green, true)?;
        if i % 3 == 0 && i > 0 {
            wire(&mut kit.gilt, &[v(a.x, a.y, LEVEL), v(a.x, a.y, back(a.y))], 0.026, brass())?;
        }
    }
    let front: Vec<_> = (0..=24).map(|i| arch(i as f32 / 24.)).map(|p| v(p.x, p.y, LEVEL)).collect();
    wire(&mut kit.gilt, &front, 0.055, brass())?;
    Ok(())
}

/// The wall's thickness round the porch's opening.
fn jambs(m: &mut Mesh) -> EngineResult<()> {
    let spot = |x: f32, h: f32| {
        let z = LEVEL + (ROUND * ROUND - (ROUND - h) * (ROUND - h)).max(0.).sqrt();
        let (p, up) = ground_by(Vec3::new(x, HALF - h, z));
        [p, p - up * THICK]
    };
    let wood = rgb(150, 104, 78);
    for i in 0..10 {
        let (a, b) = (PORCH * i as f32 / 10., PORCH * (i as f32 + 1.) / 10.);
        for s in [-1f32, 1.] {
            let ([p, q], [r, t]) = (spot(s * PASSAGE, a), spot(s * PASSAGE, b));
            let face = if s > 0. { [p, r, t, q] } else { [p, q, t, r] };
            quad(m, face, wood, false)?;
        }
    }
    for i in 0..4 {
        let x = |i: usize| PASSAGE * (i as f32 / 2. - 1.);
        let ([p, q], [r, t]) = (spot(x(i), PORCH), spot(x(i + 1), PORCH));
        quad(m, [p, r, t, q], wood, false)?;
    }
    Ok(())
}

/// A bell of enamel with gilded ribs over the body and a drop of the same
/// under it, so that it hangs in the air like a lantern.
fn crowns(enamel: &mut Mesh, kit: &mut Kit) -> EngineResult<()> {
    const N: usize = 48;
    // Half its width, how high, and how square it still is.
    let bell = [
        (7.3f32, 0f32, 6f32), (7.36, 0.3, 6.), (6.9, 0.55, 5.5), (6.5, 1.0, 5.), (5.6, 2.1, 4.), (4.3, 3.2, 3.2),
        (3.0, 4.1, 2.6), (2.0, 5.1, 2.2), (1.3, 6.5, 2.), (0.85, 8.2, 2.), (0.5, 10.2, 2.), (0.16, 12.4, 2.),
    ];
    for (sign, tall) in [(1f32, 1f32), (-1., 1.2)] {
        let spot = |k: usize, i: usize, out: f32| {
            let (half, high, square) = bell[k];
            let (s, c) = (TAU * i as f32 / N as f32).sin_cos();
            let r = (half + out) / (c.abs().powf(square) + s.abs().powf(square)).powf(1. / square);
            Vec3::new(c * r, sign * (HALF + THICK - 0.04 + high * tall), s * r)
        };
        for k in 1..bell.len() {
            for i in 0..N {
                let q = [spot(k - 1, i + 1, 0.), spot(k - 1, i, 0.), spot(k, i, 0.), spot(k, i + 1, 0.)];
                let q = if sign > 0. { q } else { [q[1], q[0], q[3], q[2]] };
                quad(enamel, q, shade(if k < 3 { (196, 150, 84) } else { (40, 60, 104) }, (k * N + i / 3) as u32, 0.18), false)?;
            }
        }
        for i in (0..N).step_by(3) {
            let rib: Vec<_> = (3..bell.len()).map(|k| (spot(k, i, 0.02), if i % 6 == 0 { 0.09 } else { 0.05 })).collect();
            super::kit::bar(&mut kit.gilt, &rib, 6, brass())?;
        }
        for k in [3, 6, 8, 10] {
            let ring: Vec<_> = (0..=N).map(|i| spot(k, i, 0.05)).collect();
            wire(&mut kit.gilt, &ring, if k == 3 { 0.12 } else { 0.08 }, brass())?;
        }
        let tip = Vec3::Y * sign * (HALF + THICK + 12.3 * tall);
        for (up, r) in [(0.1, 0.42), (0.8, 0.26), (1.3, 0.16)] {
            knob(&mut kit.gilt, tip + Vec3::Y * sign * up, r)?;
        }
        super::kit::bar(&mut kit.gilt, &[(tip, 0.1), (tip + Vec3::Y * sign * 3.4, 0.015)], 8, brass())?;
        // Lamps under the eaves: it can be seen at night.
        for i in (0..N).step_by(6) {
            let p = spot(1, i, 0.16);
            kit.glow.append_translated(&Shape::ball(p, 0.16, rgb(255, 208, 140))?, Vec3::ZERO)?;
        }
    }
    Ok(())
}

/// Gilded bands about the body and vines of gold leaf over its rounded
/// edges, between its windows.
fn bands(kit: &mut Kit, windows: &[Window]) -> EngineResult<()> {
    let clear = |p: Vec3| {
        let porch = p.x.abs() < PASSAGE + 0.5 && p.z > LEVEL && p.y > HALF - 4.7;
        !porch && windows.iter().all(|w| w.mid.distance(p) > w.r + 0.3)
    };
    for (axis, a, b) in [(Vec3::X, Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z, Vec3::X)] {
        for (s, t) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            vines(kit, axis, (a * s + b * t) * HALF, true, &|p, more| clear(p) && windows.iter().all(|w| w.mid.distance(p) > w.r + 0.3 + more))?;
        }
        for off in [-5.1f32, 5.1] {
            let mut run: Vec<Vec3> = vec![];
            for i in 0..=240 {
                let (s, c) = (TAU * i as f32 / 240.).sin_cos();
                let (p, up) = ground_by((a * c + b * s) * 40. / c.abs().max(s.abs()).max(0.1) * 0.3 + axis * off);
                let open = clear(p);
                if open {
                    run.push(p - up * (THICK + 0.02));
                }
                if !open || i == 240 {
                    if run.len() > 2 {
                        wire(&mut kit.gilt, &run, 0.13, gilding())?;
                    }
                    run.clear();
                }
            }
        }
    }
    Ok(())
}

pub(super) fn build(files: Files<'_>, made: &mut Made) -> EngineResult<()> {
    let sets = Sets::load(files)?;
    let all = windows::all();
    let mut skins = skins(&all)?;
    let mut inside = Kit::default();
    let mut outside = Kit::default();
    let mut clear = Mesh::new();
    joints(&mut inside, &all)?;
    windows::build(&all, &mut outside, made)?;
    let mut wood = Mesh::new();
    for window in &all {
        window.reveal(&mut wood, THICK, gilding())?;
    }
    sets.parquet.apply_scaled(&mut wood, 2.)?;
    made.add(wood, Place::default(), Make::Plain, false);
    passage(&mut outside, &mut skins.parquet, &mut skins.enamel, &mut clear, made)?;
    jambs(&mut skins.enamel)?;
    crowns(&mut skins.enamel, &mut outside)?;
    bands(&mut outside, &all)?;
    runner(files, made)?;
    skins.parquet.map_uvs(|[u, v]| [u / 2.4, v / 2.4]);
    sets.parquet.apply_uv(&mut skins.parquet)?;
    skins.tiles.map_uvs(|[u, v]| [u / 2.4, v / 2.4]);
    sets.tiles.apply_uv(&mut skins.tiles)?;
    for m in [&mut skins.parquet, &mut skins.tiles] {
        m.set_surface_material(SurfaceMaterial { roughness: 1., ..Default::default() });
    }
    skins.enamel.set_surface_material(SurfaceMaterial { metallic: 0.4, roughness: 0.24, ..Default::default() });
    // The floors are seen through the windows from outside too.
    made.add(skins.parquet, Place::default(), Make::Plain, false);
    made.add(skins.tiles, Place::default(), Make::Plain, false);
    made.add(skins.enamel, Place::default(), Make::Plain, false);
    for (p, part, _) in clear.spatial_parts(8., 0.) {
        made.add(part, at(p), Make::Clear, false);
    }
    inside.into(&sets, made, Place::default(), true)?;
    outside.into(&sets, made, Place::default(), false)
}
