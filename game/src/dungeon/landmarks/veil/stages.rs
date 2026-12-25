//! What the smiths of the flame work with, as large as they need it: the
//! toll gate with its scales, the drop hammers over their anvils, the anvil
//! that holds the first chain, and the gutters in which gold runs uphill.
use super::city::{iron, patina, Built};
use super::hall::{anvil, arches, canals, hammer, inlay};
use super::ironwork::{bronze, cast_body, girder};
use super::*;
use crate::dungeon::landmarks::forms::{beam, hoop, lathe, turned};
use crate::dungeon::landmarks::hewn::{axes, block, SAWN, SPLIT};
use solvane_areas::dungeon::PieceKind;

/// What light the gold gives.
pub(super) fn lit() -> Color {
    rgb(255, 178, 84)
}

/// The gold on them, hot.
pub(super) fn poured(k: usize) -> Color {
    [rgb(214, 118, 28), rgb(238, 160, 58)][k % 2]
}

/// All of them. Gives back where gold rises out of a basin.
pub(super) fn raise(w: &Warren, realm: &Realm, batches: &mut Batch, lamps: &mut Vec<Lamp>, solids: &mut Stops) -> EngineResult<Vec<Vec3>> {
    let mut rng = Rng::new(w.file().seed ^ 0x57A6);
    let room = |id: &str| w.chamber_spot(id, [0.; 2]).map(|(p, _)| Vec3::from_array(p)).map_err(bad);
    let mut put = |b: Built, stops, at: Place| set_down((b, stops), at, (&mut *batches, &mut *lamps, &mut *solids));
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
    let (mut b, stops) = arches(w, hall, &mut rng)?;
    inlay(&mut b, &mut rng)?;
    put(b, stops, Place::new(hall.x, hall.y, hall.z))?;
    let basin = hall + v(-17., 0., 10.);
    let mut b = Built::default();
    turned(&mut b.stone, Y * -0.6, [(0., 4.4, 0.), (1.15, 4.4, 0.), (1.35, 4.1, 0.)], 14, dimmed(basalt(), 0.7))?;
    hoop(&mut b.bronze, Y * 0.72, X, Z, 3.9, 0.34, patina(&mut rng))?;
    turned(&mut b.fire, Y * 0.5, [(0., 3.7, 0.), (0.3, 3.7, 0.)], 24, poured(0))?;
    b.lamps.push((Y * 5., lit(), 60., 28.));
    put(b, vec![(Y * 0.4, v(3.6, 0.6, 3.6))], Place::new(basin.x, basin.y, basin.z))?;
    let top = room("anchor")?;
    let (mut b, stops) = anvil(ANVIL_M, &mut rng)?;
    fetter(&mut b, ANVIL_M, &mut rng)?;
    put(b, stops, Place::new(top.x, top.y, top.z + ANVIL_BACK_M).with_yaw_deg(24.))?;
    let origin = v(realm.at[0], 0., realm.at[1]);
    Ok(vec![basin - origin + Y * 0.6])
}

/// Sets something built down at `at`: what is drawn, its lamps, and what
/// stops who walks into it.
fn set_down((b, stops): Piece, at: Place, (batches, lamps, solids): (&mut Batch, &mut Vec<Lamp>, &mut Stops)) -> EngineResult<()> {
    let m = at.to_matrix();
    lamps.extend(b.lamps.iter().map(|&(p, c, power, reach)| Lamp::point(m.transform_point3(p), c, power, reach)));
    solids.extend(stops.iter().map(|&(c, half)| {
        let mut stop = at;
        stop.position = m.transform_point3(c);
        (stop, half)
    }));
    b.publish(vec![at], batches)
}

/// The gold in the hall's canals and round the great anvil, with what holds
/// it in. `gold` gets it, from the middle of the realm.
pub(super) fn spill(w: &Warren, realm: &Realm, gold: &mut Mesh, (batches, lamps, solids): (&mut Batch, &mut Vec<Lamp>, &mut Stops)) -> EngineResult<()> {
    let seed = w.file().seed ^ 0x5B11;
    let mut rng = Rng::new(seed);
    let room = |id: &str| w.chamber_spot(id, [0.; 2]).map(|(p, _)| Vec3::from_array(p)).map_err(bad);
    let (hall, top) = (room("hammer_hall")?, room("anchor")?);
    let place = |p: Vec3| Place::new(p.x, p.y, p.z);
    set_down(canals(realm, hall, gold, &mut rng)?, place(hall), (&mut *batches, &mut *lamps, &mut *solids))?;
    summit::pool(gold, Vec2::new(top.x, top.z) - Vec2::from(realm.at) + Vec2::Y * ANVIL_BACK_M, seed, |p| {
        w.realm_height(p.x + realm.at[0], p.y + realm.at[1]).unwrap_or(top.y)
    })?;
    set_down(summit::edge(&mut rng)?, place(top), (batches, lamps, solids))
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

/// Something built, and what stops who walks into it: middles and halves.
pub(super) type Piece = (Built, Vec<(Vec3, Vec3)>);

/// The shackle of the chain on the great anvil, and what has run from it.
fn fetter(b: &mut Built, t: f32, rng: &mut Rng) -> EngineResult<()> {
    hoop(&mut b.bronze, v(-t * 0.1, t * 1.02, 0.), X, Y, t * 0.24, t * 0.1, rgb(150, 106, 52))?;
    for s in BOTH {
        b.lamps.push((v(-t * 0.1, t * 0.8, s * t * 0.7), lit(), 42., 24.));
        for _ in 0..9 {
            // Down the edge of the table, each run as long as it lasted.
            let (x, down) = (rng.range([-0.56, 0.5]) * t, rng.range([0.05, 0.24]) * t);
            let from = v(x, t * 1.002, s * t * 0.286);
            block(&mut b.fire, from - Y * down * 0.5, [X, Y, Z], v(rng.range([0.05, 0.13]), down * 0.5, 0.09), poured(1), SAWN, rng)?;
        }
    }
    // It lies in the hollows of the table too.
    for _ in 0..7 {
        let at = v(rng.range([-0.5, 0.42]) * t, t * 1.001, rng.range([-0.2, 0.2]) * t);
        block(&mut b.fire, at, axes(rng.range([0., 180.])), v(rng.range([0.2, 0.7]), 0.035, rng.range([0.06, 0.2])), poured(1), SAWN, rng)?;
    }
    Ok(())
}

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
        girder(&mut b.bronze, tail, tip, Vec2::new(0.42, 0.52), Y, rng)?;
        // A shield over the hinge, green with age.
        cast_body(&mut b.bronze, hinge + Y * 0.45, &[([0., 0.95, 0.95], patina(rng)), ([0.35, 0.95, 0.95], patina(rng)), ([0.6, 0.6, 0.6], bronze(rng)), ([1.2, 0.34, 0.34], bronze(rng)), ([1.6, 0.42, 0.42], patina(rng))])?;
        // Bronze runs up the corners of either tower.
        for (x, z) in [(-1., 1.), (1., 1.)] {
            let at = foot + v(x * 2.86, 0.2, z * 2.72);
            girder(&mut b.bronze, at, at + Y * 5.7, Vec2::splat(0.34), -Z, rng)?;
        }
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
                let wide = [0.3, 0.1, -0.1, -0.3];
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
