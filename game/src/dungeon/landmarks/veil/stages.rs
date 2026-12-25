//! What the smiths of the flame work with, as large as they need it: the
//! toll gate with its scales, the drop hammers over their anvils, the anvil
//! that holds the first chain, and the gutters in which gold runs uphill.
use super::city::{iron, patina, Built};
use super::*;
use crate::dungeon::landmarks::forms::{beam, hoop, lathe, turned};
use crate::dungeon::landmarks::hewn::{axes, block, SAWN, SPLIT};
use solvane_areas::dungeon::PieceKind;

/// What light the gold gives.
fn lit() -> Color {
    rgb(255, 178, 84)
}

/// The gold on them, hot.
fn poured(k: usize) -> Color {
    [rgb(214, 118, 28), rgb(238, 160, 58)][k % 2]
}

/// All of them. Gives back where gold rises out of a basin.
pub(super) fn raise(w: &Warren, realm: &Realm, batches: &mut Batch, lamps: &mut Vec<Lamp>, solids: &mut Stops) -> EngineResult<Vec<Vec3>> {
    let mut rng = Rng::new(w.file().seed ^ 0x57A6);
    let room = |id: &str| w.chamber_spot(id, [0.; 2]).map(|(p, _)| Vec3::from_array(p)).map_err(bad);
    let mut put = |b: Built, stops: Vec<(Vec3, Vec3)>, at: Place| {
        let m = at.to_matrix();
        lamps.extend(b.lamps.iter().map(|&(p, c, power, reach)| Lamp::point(m.transform_point3(p), c, power, reach)));
        solids.extend(stops.iter().map(|&(c, half)| {
            let mut stop = at;
            stop.position = m.transform_point3(c);
            (stop, half)
        }));
        b.publish(vec![at], batches)
    };
    // The gate stands where the way leaves the court, and looks into it.
    let (court, ahead) = (room("toll_court")?, Vec3::from_array(TOLL_AHEAD));
    let out = (ahead - court).with_y(0.).normalize();
    let gate = court + out * 19.;
    let (b, stops) = scales(&mut rng)?;
    put(b, stops, Place::new(gate.x, gate.y, gate.z).with_yaw_deg(flat::yaw_of(-out)))?;
    let hall = room("hammer_hall")?;
    for (k, z) in [-15., 0., 15.].into_iter().enumerate() {
        let at = hall + v(18.5 - (z / 15.0f32).abs() * 3., 0., z);
        let (b, stops) = hammer([5.2, 7.6, 6.2][k], &mut rng)?;
        put(b, stops, Place::new(at.x, at.y, at.z).with_yaw_deg(-90. - z * 1.2))?;
    }
    let basin = hall + v(-17., 0., 10.);
    let mut b = Built::default();
    turned(&mut b.stone, Y * -0.6, [(0., 4.4, 0.), (1.15, 4.4, 0.), (1.35, 4.1, 0.)], 14, dimmed(basalt(), 0.7))?;
    hoop(&mut b.bronze, Y * 0.72, X, Z, 3.9, 0.34, patina(&mut rng))?;
    turned(&mut b.fire, Y * 0.5, [(0., 3.7, 0.), (0.3, 3.7, 0.)], 24, poured(0))?;
    b.lamps.push((Y * 5., lit(), 60., 28.));
    put(b, vec![(Y * 0.4, v(3.6, 0.6, 3.6))], Place::new(basin.x, basin.y, basin.z))?;
    let top = room("anchor")?;
    let (b, stops) = anvil(ANVIL_M, &mut rng)?;
    put(b, stops, Place::new(top.x, top.y, top.z + ANVIL_BACK_M).with_yaw_deg(24.))?;
    let origin = v(realm.at[0], 0., realm.at[1]);
    Ok(vec![basin - origin + Y * 0.6])
}

/// How high the anvil of the first chain is, and how far behind the middle
/// of its place it stands, seen by who comes up.
const ANVIL_M: f32 = 8.8;
const ANVIL_BACK_M: f32 = 3.;

/// Where the great chain is made fast, from the middle of the anvil's place.
pub(super) fn shackle() -> Vec3 {
    v(0., ANVIL_M * 0.98, ANVIL_BACK_M)
}

/// The first bend of the street behind the court.
const TOLL_AHEAD: [f32; 3] = [-11992., 80., 1018.];

type Piece = (Built, Vec<(Vec3, Vec3)>);

/// Two towers with an arm each, and a pan as big as a wagon on either arm:
/// what one wants to bring across lies in one of them against gold.
fn scales(rng: &mut Rng) -> EngineResult<Piece> {
    let (mut b, mut stops) = (Built::default(), vec![]);
    for (s, full) in [(-1., false), (1., true)] {
        let foot = X * s * 8.8;
        for (k, (y, half, tall)) in [(0., 3., 6.5), (6.5, 2.6, 5.5), (12., 2.1, 2.2)].into_iter().enumerate() {
            block(&mut b.stone, foot + Y * (y + tall * 0.5 - 0.3), [X, Y, Z], v(half, tall * 0.5 + 0.3, half * 0.9), dimmed(basalt(), rng.range([0.6, 0.85])), SPLIT, rng)?;
            let band = foot + Y * (y + tall - 0.2);
            block(&mut b.bronze, band, [X, Y, Z], v(half + 0.28, 0.3, half * 0.9 + 0.28), patina(rng), SAWN, rng)?;
            if k < 2 {
                for x in [-0.45, 0.45] {
                    let c = foot + v(x * half, y + tall * 0.45, half * 0.9 + 0.02);
                    block(&mut b.fire, c, [X, Y, Z], v(0.3, tall * 0.2, 0.07), rgb(206, 96, 24), SAWN, rng)?;
                    beam(&mut b.bronze, c + v(0., -tall * 0.2, 0.1), c + v(0., tall * 0.2, 0.1), 0.09, iron(rng))?;
                    for up in [-0.1, 0., 0.1] {
                        beam(&mut b.bronze, c + v(-0.4, tall * up, 0.13), c + v(0.4, tall * up, 0.13), 0.1, iron(rng))?;
                    }
                    block(&mut b.bronze, c + Y * (tall * 0.2 + 0.18), [X, Y, Z], v(0.5, 0.16, 0.26), patina(rng), SAWN, rng)?;
                }
            }
        }
        for c in [-1., 1.] {
            column(&mut b.stone, foot + v(c * 3.1, -0.6, 2.5), rng.range([4., 8.5]), 0.7, dimmed(basalt(), 0.7), rng)?;
        }
        stops.push((foot + Y * 7., v(3.2, 7.2, 3.)));
        // The arm: heavier on the side that hangs lower.
        let low = if full { 1.6 } else { 0. };
        let hinge = foot + v(0., 13.6, 1.);
        let tip = hinge + v(s * 7.4, 1.4 - low, 4.2);
        let tail = hinge - (tip - hinge) * 0.42;
        beam(&mut b.bronze, tail, tip, 0.95, patina(rng))?;
        beam(&mut b.bronze, hinge + Y * 1.7, tip.lerp(hinge, 0.2) + Y * 0.3, 0.3, iron(rng))?;
        beam(&mut b.bronze, hinge + Y * 1.7, tail + Y * 0.3, 0.3, iron(rng))?;
        turned(&mut b.bronze, hinge - Y * 1.4, [(0., 0.9, 0.), (2.6, 0.7, 0.), (3.3, 0.35, 0.)], 10, iron(rng))?;
        let pan = v(tip.x, 3.4 - low, tip.z);
        dish(&mut b, pan, full, rng)?;
        if full {
            b.lamps.push((pan + Y * 4., lit(), 45., 22.));
        }
        for k in 0..4 {
            let d = Vec2::from_angle(TAU * (k as f32 + 0.5) / 4.) * 3.05;
            small_chain(&mut b.bronze, tip - Y * 0.5, pan + v(d.x, 1.05, d.y), iron(rng))?;
        }
        stops.push((pan + Y * 0.6, v(2.6, 0.9, 2.6)));
    }
    // The lintel, high enough for the drake to have come through once.
    let y = 11.4;
    block(&mut b.stone, Y * y, [X, Y, Z], v(6.8, 0.8, 1.5), dimmed(basalt(), 0.75), SPLIT, rng)?;
    block(&mut b.bronze, Y * (y + 1.), [X, Y, Z], v(7., 0.24, 1.75), patina(rng), SAWN, rng)?;
    for k in 0..7 {
        let x = -5.4 + 1.8 * k as f32;
        beam(&mut b.bronze, v(x, y - 0.7, 0.), v(x, y - rng.range([2.2, 3.1]), 0.), 0.26, iron(rng))?;
    }
    Ok((b, stops))
}

/// A pan of bronze with its rim, empty or heaped with gold.
fn dish(b: &mut Built, foot: Vec3, full: bool, rng: &mut Rng) -> EngineResult<()> {
    let tint = patina(rng);
    let shape = [(0., 0.7, 0.), (0.12, 1.5, 0.), (0.5, 2.5, 0.), (1., 3.15, 0.), (1.16, 3.15, 0.), (1.16, 2.9, 0.), (0.72, 2.3, 0.)];
    turned(&mut b.bronze, foot, shape, 24, tint)?;
    hoop(&mut b.bronze, foot + Y * 1.08, X, Z, 3.18, 0.2, dimmed(tint, 0.8))?;
    if full {
        let heap = [(0.7, 2.75, 0.), (1.2, 2.5, 0.12), (1.75, 1.5, 0.1), (2.1, 0.5, 0.)];
        lathe(&mut b.fire, foot, [Y, X], &heap, 18, poured)?;
    }
    Ok(())
}

/// A chain of common links, straight from `a` to `b`.
fn small_chain(m: &mut Mesh, a: Vec3, b: Vec3, tint: Color) -> EngineResult<()> {
    const STEP_M: f32 = 0.42;
    let n = (a.distance(b) / STEP_M) as usize;
    let run = (b - a).normalize();
    let side = run.any_orthonormal_vector();
    let other = run.cross(side);
    for k in 0..n {
        let wide = if k % 2 == 0 { side } else { other };
        let (c, half) = (a + run * STEP_M * (k as f32 + 0.5), STEP_M * 0.66);
        for s in BOTH {
            beam(m, c + wide * s * 0.13 - run * half * 0.8, c + wide * s * 0.13 + run * half * 0.8, 0.069, tint)?;
            beam(m, c - wide * 0.17 + run * s * half * 0.8, c + wide * 0.17 + run * s * half * 0.8, 0.09, dimmed(tint, 0.9))?;
        }
    }
    Ok(())
}

/// What stiffens a rib from `a` to `b`: a thinner one `off` metres behind it,
/// lacing between the two, and a row of rivets on its outer face.
fn truss(m: &mut Mesh, a: Vec3, b: Vec3, off: f32, rng: &mut Rng) -> EngineResult<()> {
    let run = (b - a).normalize();
    let back = (-Z - run * (-Z).dot(run)).normalize() * off;
    let tint = patina(rng);
    beam(m, a + back, b + back, 0.42, dimmed(tint, 0.8))?;
    let n = (a.distance(b) / 1.3).max(1.) as usize;
    for k in 0..n {
        let (from, to) = (a.lerp(b, k as f32 / n as f32), a.lerp(b, (k + 1) as f32 / n as f32));
        let (from, to) = if k % 2 == 0 { (from, to + back) } else { (from + back, to) };
        beam(m, from, to, 0.2, iron(rng))?;
        let head = a.lerp(b, (k as f32 + 0.5) / n as f32) - back.normalize() * 0.5;
        for s in BOTH {
            block(m, head + X * s * 0.24, [X, Y, Z], Vec3::splat(0.11), iron(rng), SAWN, rng)?;
        }
    }
    Ok(())
}

/// A drop hammer: a frame of bronze ribs that leans over an anvil, and the
/// head on its shaft, `up` metres over the floor. The front looks along +z.
fn hammer(up: f32, rng: &mut Rng) -> EngineResult<Piece> {
    let (mut b, mut stops) = (Built::default(), vec![]);
    const TOP_M: f32 = 17.;
    for s in BOTH {
        // A rib in three straight pieces, footed in basalt behind the anvil.
        let line = [v(s * 4.6, 0.6, -5.), v(s * 4.2, 8., -5.2), v(s * 2.8, 13.8, -3.6), v(s * 0.7, TOP_M, 0.)];
        for (k, w) in line.windows(2).enumerate() {
            beam(&mut b.bronze, w[0], w[1], 1.1 - 0.12 * k as f32, patina(rng))?;
            hoop(&mut b.bronze, w[1], X, (w[1] - w[0]).cross(X).normalize(), 0.62, 0.26, iron(rng))?;
            truss(&mut b.bronze, w[0], w[1], 1.5 - 0.3 * k as f32, rng)?;
        }
        block(&mut b.stone, v(s * 4.6, 0.7, -5.), axes(s * 8.), v(1.25, 1.2, 1.4), dimmed(basalt(), 0.7), SPLIT, rng)?;
        stops.push((v(s * 4.6, 3., -5.), v(1.1, 3.4, 1.2)));
    }
    for (y, half) in [(8., 4.2), (13.8, 2.8)] {
        beam(&mut b.bronze, v(-half, y, -5.2 + (y - 8.) * 0.28), v(half, y, -5.2 + (y - 8.) * 0.28), 0.7, iron(rng))?;
    }
    turned(&mut b.bronze, v(0., TOP_M - 0.9, 0.), [(0., 1.3, 0.), (0.5, 1.6, 0.), (1.5, 1.6, 0.), (2.2, 0.8, 0.)], 12, patina(rng))?;
    // Shaft and head.
    lathe(&mut b.bronze, Y * (up + 2.6), [Y, X], &[(0., 0.62, 0.), (TOP_M - up - 3.2, 0.62, 0.)], 10, |k| dimmed(rgb(80, 74, 78), [1., 0.7][k % 2]))?;
    let head = Y * (up + 1.5);
    block(&mut b.bronze, head, [X, Y, Z], v(2.3, 1.25, 1.7), iron(rng), SPLIT, rng)?;
    block(&mut b.bronze, head + Y * 1.35, [X, Y, Z], v(1.5, 0.4, 1.2), patina(rng), SAWN, rng)?;
    for s in BOTH {
        block(&mut b.bronze, head + X * s * 2.2, [X, Y, Z], v(0.45, 0.8, 1.05), patina(rng), SAWN, rng)?;
        small_chain(&mut b.bronze, v(s * 1.4, TOP_M - 0.8, 0.5), head + v(s * 1.6, 1.25, 0.5), iron(rng))?;
    }
    block(&mut b.fire, head - Y * 1.27, [X, Y, Z], v(1.7, 0.08, 1.2), poured(0), SAWN, rng)?;
    let (small, hard) = anvil(2.5, rng)?;
    for (into, from) in [(&mut b.stone, small.stone), (&mut b.bronze, small.bronze), (&mut b.fire, small.fire)] {
        into.append_translated(&from, Vec3::ZERO)?;
    }
    // What lies on it, still hot.
    block(&mut b.fire, v(0.2, 2.62, 0.), axes(17.), v(1.1, 0.14, 0.2), poured(1), SAWN, rng)?;
    b.lamps.push((v(0., 3.6, 1.8), lit(), 30., 17.));
    stops.extend(hard);
    Ok((b, stops))
}

/// An anvil `tall` metres high on a block of basalt, its horn along +x.
fn anvil(tall: f32, rng: &mut Rng) -> EngineResult<Piece> {
    let mut b = Built::default();
    let t = tall;
    let dark = dimmed(rgb(92, 84, 84), rng.range([0.8, 1.]));
    turned(&mut b.stone, Y * -0.5, [(0., t * 0.72, 0.), (0.5 + t * 0.1, t * 0.7, 0.), (0.5 + t * 0.14, t * 0.64, 0.)], 9, dimmed(basalt(), 0.65))?;
    block(&mut b.bronze, Y * t * 0.22, [X, Y, Z], v(t * 0.5, t * 0.1, t * 0.34), dark, SPLIT, rng)?;
    block(&mut b.bronze, Y * t * 0.46, [X, Y, Z], v(t * 0.27, t * 0.17, t * 0.2), dimmed(dark, 0.85), SPLIT, rng)?;
    block(&mut b.bronze, v(-t * 0.08, t * 0.81, 0.), [X, Y, Z], v(t * 0.62, t * 0.19, t * 0.27), dark, SPLIT, rng)?;
    let horn = [(0., t * 0.24, 0.), (t * 0.3, t * 0.2, 0.), (t * 0.6, t * 0.12, 0.), (t * 0.78, t * 0.03, 0.)];
    lathe(&mut b.bronze, v(t * 0.5, t * 0.82, 0.), [X, Y], &horn, 12, |_| dimmed(dark, 0.92))?;
    if t > 4. {
        // The shackle of the chain, and what has run down from it.
        hoop(&mut b.bronze, v(-t * 0.1, t * 0.98, 0.), X, Y, t * 0.24, t * 0.1, rgb(214, 150, 66))?;
        for s in BOTH {
            b.lamps.push((v(-t * 0.1, t * 0.8, s * t * 0.7), lit(), 42., 24.));
        }
        for (x, z, down) in [(-0.4, 1., 0.3), (-0.16, 1., 0.5), (0.1, 1., 0.22), (-0.3, -1., 0.45), (0.2, -1., 0.3)] {
            let from = v(x * t, t * 1.005, z * t * 0.275);
            block(&mut b.fire, from - Y * down * t * 0.5, [X, Y, Z], v(0.12, down * t * 0.5, 0.07), poured(1), SAWN, rng)?;
        }
    }
    let stops = vec![(Y * t * 0.5, v(t * 0.6, t * 0.5, t * 0.34)), (Y * t * 0.08, v(t * 0.66, t * 0.12, t * 0.62))];
    Ok((b, stops))
}

/// The gutters on either side of the street from the court up to the
/// hammers: a trough between two kerbs. `gold` gets the ribbons in them, in
/// metres from the middle of the realm, drawn along the way up.
pub(super) fn gutters(w: &Warren, realm: &Realm, gold: &mut Mesh, batches: &mut Batch) -> EngineResult<()> {
    const STREET: [&str; 2] = ["toll_court_to_smith_square", "smith_square_to_hammer_hall"];
    const OFF_M: f32 = 3.1;
    const STEP_M: f32 = 1.1;
    let mut rng = Rng::new(w.file().seed ^ 0x6077);
    let mut kerb = Mesh::new();
    let ground = |p: Vec2| w.realm_height(p.x, p.y).unwrap_or(realm.lava_m);
    let origin = Vec2::from(realm.at);
    let rooms: Vec<(Vec2, f32)> = (w.file().pieces.iter())
        .filter_map(|p| match &p.kind {
            PieceKind::Chamber { at, size, .. } => Some((Vec2::new(at[0], at[2]), size[0])),
            _ => None,
        })
        .collect();
    for id in STREET {
        let line: Vec<Vec2> = (w.file().pieces.iter().filter(|p| p.id == id))
            .filter_map(|p| match &p.kind {
                PieceKind::Tunnel { points, .. } => Some(points),
                _ => None,
            })
            .flatten()
            .map(|p| Vec2::new(p[0], p[2]))
            .collect();
        if line.len() < 2 {
            return Err(bad(format!("the Veil of Flame has no street {id}")));
        }
        for s in BOTH {
            let mut row: Vec<(Vec2, Vec2)> = vec![];
            for leg in line.windows(2) {
                let run = (leg[1] - leg[0]).normalize();
                let n = (leg[0].distance(leg[1]) / STEP_M) as usize;
                row.extend((0..n).map(|k| (leg[0] + run * k as f32 * STEP_M + run.perp() * s * OFF_M, run)));
            }
            let mut rows: Vec<Vec<PointId>> = vec![];
            let mut down = 0.;
            for (p, run) in row {
                let h = ground(p);
                let side = run.perp();
                let level = [-1., 1.].iter().all(|d| (ground(p + side * d * 0.7) - h).abs() < 0.3);
                let kept = rooms.iter().all(|(c, r)| c.distance(p) > r * 0.92);
                if !level || !kept || h < realm.lava_m + 5. {
                    if rows.len() > 1 {
                        quads(gold, &rows)?;
                    }
                    rows.clear();
                    continue;
                }
                let at = p - origin;
                down += STEP_M;
                let wide = [-0.3, -0.1, 0.1, 0.3];
                let ribbon = wide.map(|d| {
                    let q = at + side * d;
                    put(gold, v(q.x, h + 0.17, q.y), Vec2::new(d, down), [1., d.abs(), 0.6])
                });
                rows.push(ribbon.into_iter().collect::<EngineResult<_>>()?);
                for d in BOTH {
                    let q = at + side * d * 0.48;
                    let turn = axes(flat::yaw_of(run) + rng.range([-3., 3.]));
                    let half = v(0.19, rng.range([0.3, 0.36]), STEP_M * 0.48);
                    block(&mut kerb, v(q.x, h, q.y), turn, half, dimmed(basalt(), rng.range([0.5, 0.85])), SPLIT, &mut rng)?;
                }
            }
            if rows.len() > 1 {
                quads(gold, &rows)?;
            }
        }
    }
    stone_of(STONE, 2.1, &mut kerb)?;
    batches.push((kerb.prepare(), vec![Place::new(realm.at[0], 0., realm.at[1])]));
    Ok(())
}
