//! Old Mariner's Barrow: every captain lies under his own ship. She was turned
//! over and let into the chalk: her keel runs along the roof, her ribs come down
//! to the walls, and his crew's bones lie on the rowing benches below.
use super::forms::{dimmed, hoop};
use super::hewn::{block, SPLIT};
use super::works::{roof_over, rope, Works};
use super::room::Room;
use super::*;

fn oak() -> Color {
    rgb(150, 120, 90)
}
fn tarred() -> Color {
    rgb(92, 78, 66)
}
fn hemp() -> Color {
    rgb(196, 166, 118)
}
fn chalk() -> Color {
    rgb(232, 230, 220)
}
fn bone() -> Color {
    rgb(224, 212, 182)
}
/// A flame that burns where nothing can: under water, or under a captain's keel.
fn sea_light() -> Color {
    rgb(128, 214, 206)
}

/// A captain's grave: his room, where his bier stands and the way its foot looks (degrees in
/// the room), where his lantern hangs, and the benches: middle, and half as long.
struct Grave {
    room: &'static str,
    bier: [f32; 2],
    looks: f32,
    lantern: f32,
    benches: &'static [([f32; 2], f32)],
    /// Planks that rotted away, as a share.
    gone: f32,
}

const GRAVES: [Grave; 5] = [
    Grave { room: "fork", bier: [0., -7.], looks: 0., lantern: 0.5, benches: &[([-3.9, -2.9], 2.1), ([3.9, -2.9], 2.1)], gone: 0.09 },
    Grave { room: "keel_watch", bier: [5.5, 2.6], looks: -90., lantern: -1.5, benches: &[([-4.7, 3.4], 2.2), ([-4.7, -3.4], 2.2), ([4.6, -4.4], 1.9)], gone: 0.07 },
    Grave { room: "chalk_shelf", bier: [0., -7.9], looks: 0., lantern: 1.5, benches: &[([4.4, 3.7], 2.1), ([-4.1, -4.3], 1.9), ([-4.5, 3.8], 2.1)], gone: 0.11 },
    Grave { room: "stern", bier: [0., 7.9], looks: 180., lantern: 0.5, benches: &[([-4.6, 3.2], 2.1), ([4.5, 3.8], 1.9), ([-4.5, -4.3], 2.1)], gone: 0.06 },
    Grave { room: "boarding", bier: [-1.7, 5.6], looks: 180., lantern: -0.5, benches: &[([-5., 2.5], 2.1), ([-4.9, -3.2], 2.1)], gone: 0.04 },
];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    for g in &GRAVES {
        let room = k.room(g.room)?;
        hull(&mut k, &room, g)?;
        lantern(&mut k, &room, g.lantern)?;
        bier(&mut k, &room, g)?;
        for &(at, half) in g.benches {
            bench(&mut k, &room, at, half)?;
        }
    }
    cats_berth(&mut k)?;
    crawl_props(&mut k)?;
    first_words(&mut k)?;
    Ok(k.art)
}

/// Metres between two ribs, points on one, and how far in from the rock she lies.
const EVERY_M: f32 = 1.55;
const SPOTS: usize = 23;
const OFF_M: f32 = 0.24;
/// Below this the wall is bare chalk.
const GUNWALE_M: f32 = 2.5;

type Rib = [Option<Vec3>; SPOTS];

/// How far the rock stands from the ribs' middle at `z`, by the angle. Nothing where a way opens.
fn reaches(room: &Room, z: f32) -> [Option<f32>; SPOTS] {
    let eye = Vec3::new(0., GUNWALE_M, z);
    std::array::from_fn(|i| {
        let hit = room.wall(eye, spoke(i), room.size.x + room.size.y)?;
        let near = hit.x.abs() < room.size.x + 0.9 && hit.y < room.size.y + 1.2;
        near.then(|| hit.distance(eye))
    })
}

fn spoke(i: usize) -> Vec3 {
    let a = PI * i as f32 / (SPOTS - 1) as f32;
    X * a.cos() + Y * a.sin()
}

/// Her ribs, one curve each from gunwale to gunwale. A shipwright's line is fair: it goes past
/// the rock's bumps and never through them, so each point takes the nearest rock round it.
fn fair_ribs(room: &Room, zs: &[f32]) -> Vec<(f32, Rib)> {
    // Rock between two ribs counts as well.
    let far: Vec<_> = zs.iter().map(|&z| [-0.5, 0., 0.5].map(|by| reaches(room, z + by * EVERY_M))).collect();
    let round = |i: usize, by: usize| i.saturating_sub(by)..(i + by + 1).min(SPOTS);
    zs.iter()
        .zip(&far)
        .map(|(&z, rows)| {
            let least: [Option<f32>; SPOTS] = std::array::from_fn(|i| rows.iter().flat_map(|row| round(i, 2).filter_map(|j| row[j])).reduce(f32::min));
            let line = std::array::from_fn(|i| {
                let near: Vec<f32> = round(i, 2).filter_map(|j| least[j]).collect();
                let reach = near.iter().sum::<f32>() / near.len().max(1) as f32;
                let at = Vec3::new(0., GUNWALE_M, z) + spoke(i) * (reach - OFF_M);
                // Over a way she runs on, high enough to walk under.
                (!near.is_empty() && (rows[1][i].is_some() || at.y > 4.9)).then_some(at)
            });
            (z, line)
        })
        .collect()
}

/// Her ribs, the planks outside them, the keel, and what has come down.
fn hull(k: &mut Works, room: &Room, g: &Grave) -> EngineResult<()> {
    let mut m = Casting::default();
    let far = room.size.z - 2.;
    let count = (far * 2. / EVERY_M).floor() as usize;
    let zs: Vec<f32> = (0..=count).map(|i| -far + 2. * far * i as f32 / count as f32).collect();
    let ribs = fair_ribs(room, &zs);
    for (_, line) in &ribs {
        let tone = dimmed(oak(), k.rng.range([0.75, 1.05]));
        for (i, pair) in line.windows(2).enumerate() {
            if let [Some(a), Some(b)] = pair {
                if a.distance(*b) < 1.9 {
                    // Heavier at the turn of the bilge than at the gunwale.
                    let low = (i as f32 / (SPOTS - 2) as f32 - 0.5).abs() * 2.;
                    beam(&mut m.enamel, *a, *b, 0.3 - 0.06 * low, tone)?;
                }
            }
        }
    }
    for pair in ribs.windows(2) {
        let [(_, a), (_, b)] = pair else { continue };
        for i in 0..SPOTS - 1 {
            let [Some(p), Some(q), Some(r), Some(s)] = [a[i], a[i + 1], b[i + 1], b[i]] else { continue };
            if p.distance(q) > 1.9 || s.distance(r) > 1.9 || p.distance(s) > EVERY_M * 1.7 || k.rng.f32() < g.gone {
                continue;
            }
            strake(&mut m.enamel, [p, q, r, s], i, k)?;
        }
    }
    // Her keel, on the ribs' heads, and the keelson under it.
    let ridge: Vec<Vec3> = ribs.iter().map(|(z, line)| line[SPOTS / 2].unwrap_or(Vec3::new(0., roof_over(room, 0., *z) - 0.36, *z)) - Y * 0.12).collect();
    for pair in ridge.windows(2) {
        beam(&mut m.enamel, pair[0], pair[1], 0.46, tarred())?;
    }
    // Two ribs lost their feet: a prop holds each, set at a slant.
    let mut props: Vec<Vec3> = vec![];
    for (i, side) in (1..count).flat_map(|i| [(i, 3), (i, SPOTS - 4)]) {
        let (z, line) = &ribs[i];
        let Some(head) = line[side] else { continue };
        let foot = Vec3::new(head.x - head.x.signum() * 0.35, -0.2, *z);
        let bench = g.benches.iter().any(|&([x, bz], half)| (foot.x - x).abs() < 2. && (foot.z - bz).abs() < half + 0.9);
        let bier = foot.distance(Vec3::new(g.bier[0], foot.y, g.bier[1])) < 2.6;
        let beside = props.iter().any(|p| p.distance(foot) < 6.);
        if props.len() == 2 || bench || bier || beside || room.on_a_way(foot, 3.2) || room.floor(foot.with_y(0.)).is_none() || taken(k, room, foot, 1.5) {
            continue;
        }
        props.push(foot);
        beam(&mut m.enamel, foot, head + X * head.x.signum() * 0.1, 0.24, tarred())?;
        m.stops.push((foot.with_y(1.1), Vec3::new(0.16, 1.1, 0.16)));
        for j in 0..3 {
            hoop(&mut m.cloth, head.lerp(foot, 0.12) - Y * 0.08 * j as f32, X, Z, 0.19, 0.05, dimmed(hemp(), 0.8))?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// Whether somebody of the place stands or lies within `berth` of a spot of the room.
fn taken(k: &Works, room: &Room, p: Vec3, berth: f32) -> bool {
    let at = room.place().to_matrix().transform_point3(p);
    k.w.fittings.fixtures.iter().any(|f| Vec3::from_array(f.at).distance(at) < berth + 1.)
}

/// One length of plank outside two ribs. Each laps over the one below it.
fn strake(m: &mut Mesh, [p, q, r, s]: [Vec3; 4], row: usize, k: &mut Works) -> EngineResult<()> {
    let mid = (p + q + r + s) * 0.25;
    let out = (q - p).cross(s - p).normalize_or(Y);
    let out = if out.dot(mid - Vec3::new(0., GUNWALE_M, mid.z)) > 0. { out } else { -out };
    let up = row.min(SPOTS - 2 - row);
    let dirt = k.rng.range([0.6, 1.]);
    let tint = tarred().lerp(oak(), (up as f32 * 0.03 + k.rng.range([0., 0.3])).min(0.6));
    // Behind the ribs, its lower edge standing in over the next.
    let lap = [0.085, 0.05];
    let quad = if row < SPOTS / 2 { [p + out * lap[1], q + out * lap[0], r + out * lap[0], s + out * lap[1]] } else { [p + out * lap[0], q + out * lap[1], r + out * lap[1], s + out * lap[0]] };
    let face = (quad[1] - quad[0]).cross(quad[3] - quad[0]);
    let quad = if face.dot(out) < 0. { quad } else { [quad[3], quad[2], quad[1], quad[0]] };
    sheet(m, quad, dimmed(tint, dirt))
}

/// The captain's light: it hangs from the keel and burns as if under water.
fn lantern(k: &mut Works, room: &Room, z: f32) -> EngineResult<()> {
    let mut m = Casting::default();
    let top = Vec3::new(0., roof_over(room, 0., z) - 0.15, z);
    let c = Vec3::new(0., 3.35, z);
    m.chain(top, c + Y * 0.5, 0.075, iron())?;
    turned(&mut m.bronze, c + Y * 0.26, [(0., 0.2, 0.), (0.04, 0.22, 0.), (0.13, 0.12, 0.), (0.24, 0.03, 0.), (0.26, 0., 0.)], 12, iron())?;
    turned(&mut m.bronze, c - Y * 0.32, [(0., 0.04, 0.), (0.04, 0.16, 0.), (0.08, 0.21, 0.), (0.1, 0.21, 0.), (0.105, 0., 0.)], 12, iron())?;
    for i in 0..6 {
        let a = TAU * i as f32 / 6.;
        let d = Vec3::new(a.cos(), 0., a.sin()) * 0.185;
        beam(&mut m.bronze, c + d - Y * 0.24, c + d + Y * 0.28, 0.024, dimmed(gold(), 0.7))?;
    }
    turned(&mut m.light, c - Y * 0.21, [(0., 0.03, 0.), (0.08, 0.1, 0.), (0.2, 0.12, 0.), (0.32, 0.07, 0.), (0.42, 0., 0.)], 12, sea_light())?;
    m.lamps.push((c - Y * 0.3, sea_light(), 5.4, 13.));
    k.lay(m, vec![room.place()])
}

/// Where the captain lies when nobody comes: a slab of dressed chalk, his carved chair at its
/// head, two oars crossed behind it, his sounding lead and a coil of line at its foot.
fn bier(k: &mut Works, room: &Room, g: &Grave) -> EngineResult<()> {
    let mut m = Casting::default();
    let axes = [X, Y, Z];
    let mut slab = Mesh::new();
    block(&mut slab, Vec3::new(0., 0.24, 0.), axes, Vec3::new(1.05, 0.3, 0.5), chalk(), SPLIT, &mut k.rng)?;
    block(&mut slab, Vec3::new(0., 0.62, 0.), axes, Vec3::new(1.2, 0.09, 0.62), dimmed(chalk(), 0.92), SPLIT, &mut k.rng)?;
    m.solid(&slab);
    m.stone.append_translated(&slab, Vec3::ZERO)?;
    // The chair: posts that end in a wave, a high back, no seat left to speak of.
    let back = -1.05;
    for s in BOTH {
        root(&mut m.enamel, [(Vec3::new(s * 0.44, -0.2, back), 0.09), (Vec3::new(s * 0.44, 1.5, back - 0.05), 0.085), (Vec3::new(s * 0.5, 2.1, back - 0.02), 0.07), (Vec3::new(s * 0.72, 2.3, back + 0.05), 0.035)], 0.2, oak())?;
        beam(&mut m.enamel, Vec3::new(s * 0.44, 1., back), Vec3::new(s * 0.44, 0.98, back + 0.42), 0.1, oak())?;
        // Oars, their blades up.
        let (foot, head) = (Vec3::new(s * 1.35, -0.1, back - 0.1), Vec3::new(-s * 0.35, 2.75, back - 0.28 - 0.09 * s));
        oar(&mut m.enamel, foot, head, dimmed(oak(), 0.9))?;
    }
    for i in 0..6 {
        let y = 0.72 + 0.24 * i as f32;
        let bow = 0.03 * (i % 2) as f32;
        add_turned_box(&mut m.enamel, Vec3::new(0., y, back - 0.04 - bow), axes, Vec3::new(0.43, 0.108, 0.028), dimmed(oak(), k.rng.range([0.72, 1.])))?;
    }
    hoop(&mut m.enamel, Vec3::new(0., 1.62, back + 0.03), X, Y, 0.2, 0.05, dimmed(gold(), 0.75))?;
    // A coil of line, and the lead that hangs on it.
    for i in 0..4 {
        hoop(&mut m.cloth, Vec3::new(-0.95, 0.045 + 0.075 * i as f32, 1.05), X, Z, 0.36 - 0.02 * (i % 2) as f32, 0.08, dimmed(hemp(), 0.82 + 0.06 * i as f32))?;
    }
    let lead = Vec3::new(0.95, -0.02, 0.95);
    turned(&mut m.bronze, lead, [(0., 0.15, 0.), (0.05, 0.17, 0.), (0.34, 0.09, 0.), (0.4, 0.05, 0.), (0.42, 0., 0.)], 14, rgb(120, 122, 126))?;
    hoop(&mut m.bronze, lead + Y * 0.46, X, Y, 0.06, 0.03, rgb(120, 122, 126))?;
    // What the captain keeps for candles.
    for (i, (x, z)) in [(-1.35, -0.2), (-1.2, 0.18), (1.32, -0.25), (1.42, 0.12), (1.22, 0.3), (-1.42, 0.4)].into_iter().enumerate() {
        let h = 0.12 + 0.07 * ((i * 5) % 4) as f32;
        turned(&mut m.cloth, Vec3::new(x, -0.03, z), [(0., 0.075, 0.), (0.03, 0.055, 0.), (h, 0.045, 0.), (h + 0.01, 0., 0.)], 9, rgb(236, 222, 184))?;
        turned(&mut m.light, Vec3::new(x, h - 0.01, z), [(0., 0.012, 0.), (0.03, 0.02, 0.), (0.09, 0., 0.)], 7, warm())?;
    }
    for s in BOTH {
        m.lamps.push((Vec3::new(s * 1.3, 0.75, 0.1), warm(), 3.4, 8.));
    }
    let mut at = room.place();
    let floor = room.floor(Vec3::new(g.bier[0], 0., g.bier[1])).ok_or_else(|| bad(format!("{}: no floor under the bier", g.room)))?;
    at.position = at.to_matrix().transform_point3(floor);
    let yaw = at.yaw_degrees + g.looks;
    k.lay(m, vec![at.with_yaw_deg(yaw)])
}

fn oar(m: &mut Mesh, foot: Vec3, head: Vec3, tint: Color) -> EngineResult<()> {
    root(m, [(foot, 0.032), (foot.lerp(head, 0.5), 0.036), (foot.lerp(head, 0.8), 0.036), (head, 0.03)], 0., tint)?;
    let along = (head - foot).normalize();
    let side = along.cross(Z).normalize_or(X);
    let long = foot.distance(head) * 0.13;
    add_turned_box(m, foot.lerp(head, 0.87), [side, along, side.cross(along)], Vec3::new(0.085, long, 0.014), dimmed(tint, 0.9))
}

/// A rowing bench on two trestles along the wall, with an oar before it, and one of the crew
/// who has nobody left to get up for.
fn bench(k: &mut Works, room: &Room, [x, z]: [f32; 2], half: f32) -> EngineResult<()> {
    let mut m = Casting::default();
    let mut part = Mesh::new();
    for s in BOTH {
        add_turned_box(&mut part, Vec3::new(s * 0.135, 0.46, k.rng.range([-0.04, 0.04])), [X, Y, Z], Vec3::new(0.125, 0.035, half), dimmed(oak(), k.rng.range([0.7, 1.])))?;
        let z = s * (half - 0.32);
        beam(&mut part, Vec3::new(-0.2, 0.39, z), Vec3::new(0.2, 0.39, z), 0.08, tarred())?;
        for t in BOTH {
            beam(&mut part, Vec3::new(t * 0.08, 0.4, z), Vec3::new(t * 0.2, -0.15, z), 0.08, tarred())?;
        }
    }
    m.solid(&part);
    m.enamel.append_translated(&part, Vec3::ZERO)?;
    let inward = -x.signum();
    // The oar rests on the bench with its loom and on the floor with its blade.
    oar(&mut m.enamel, Vec3::new(-inward * 0.1, 0.54, -half * 0.75), Vec3::new(inward * 0.62, 0.05, half * 1.05), dimmed(oak(), 1.05))?;
    // On a long bench two of them, head to foot.
    if half > 2. {
        rower(&mut m.cloth, k, half - 1.)?;
        rower(&mut m.cloth, k, 0.85 - half)?;
    } else {
        rower(&mut m.cloth, k, -half * 0.2)?;
    }
    let mut at = room.place();
    let floor = room.floor(Vec3::new(x, 0., z)).ok_or_else(|| bad(format!("no floor under a bench at {x} {z}")))?;
    at.position = at.to_matrix().transform_point3(floor);
    k.lay(m, vec![at])
}

/// Long bones and a skull laid out on the bench as he lay down.
fn rower(m: &mut Mesh, k: &mut Works, from: f32) -> EngineResult<()> {
    let y = 0.52;
    turned(m, Vec3::new(0.02, y - 0.02, from + 0.72), [(0., 0.05, 0.), (0.04, 0.09, 0.), (0.12, 0.105, 0.), (0.18, 0.07, 0.), (0.205, 0., 0.)], 11, bone())?;
    for i in 0..6 {
        let z = from + 0.5 - 0.075 * i as f32;
        let wide = 0.13 - 0.008 * i as f32;
        root(m, [(Vec3::new(-wide, y - 0.02, z), 0.011), (Vec3::new(-wide * 0.7, y + 0.11, z + 0.01), 0.012), (Vec3::new(wide * 0.7, y + 0.11, z + 0.01), 0.012), (Vec3::new(wide, y - 0.02, z), 0.011)], 0., dimmed(bone(), k.rng.range([0.85, 1.])))?;
    }
    for s in BOTH {
        let leg = |z: f32| Vec3::new(s * 0.08, y + 0.022, z);
        for (a, b) in [(from - 0.02, from - 0.4), (from - 0.44, from - 0.8)] {
            root(m, [(leg(a), 0.03), (leg(a + (b - a) * 0.15), 0.018), (leg(a + (b - a) * 0.85), 0.018), (leg(b), 0.028)], 0., dimmed(bone(), k.rng.range([0.85, 1.])))?;
        }
    }
    Ok(())
}

/// The ship's cat, in a small lead coffin of its own, its bowl beside it. Nobody robbed it.
fn cats_berth(k: &mut Works) -> EngineResult<()> {
    let room = k.room("cats_berth")?;
    let lead = rgb(134, 138, 142);
    let mut m = Casting::default();
    let on_floor = |x: f32, z: f32| room.floor(Vec3::new(x, 0., z)).unwrap_or(Vec3::new(x, 0., z));
    let c = on_floor(1.1, 0.);
    let mut plinth = Mesh::new();
    block(&mut plinth, c + Y * 0.16, [X, Y, Z], Vec3::new(0.42, 0.24, 0.62), chalk(), SPLIT, &mut k.rng)?;
    m.solid(&plinth);
    m.stone.append_translated(&plinth, Vec3::ZERO)?;
    // The coffin is open, and lined with a coat.
    let y = 0.43;
    add_turned_box(&mut m.bronze, c + Y * y, [X, Y, Z], Vec3::new(0.26, 0.03, 0.44), lead)?;
    for s in BOTH {
        add_turned_box(&mut m.bronze, c + Vec3::new(s * 0.25, y + 0.11, 0.), [X, Y, Z], Vec3::new(0.018, 0.1, 0.45), lead)?;
        add_turned_box(&mut m.bronze, c + Vec3::new(0., y + 0.11, s * 0.44), [X, Y, Z], Vec3::new(0.235, 0.1, 0.018), lead)?;
    }
    turned(&mut m.cloth, c + Y * (y + 0.02), [(0., 0.2, 0.), (0.05, 0.22, 0.), (0.09, 0.16, 0.), (0.1, 0., 0.)], 14, rgb(74, 88, 112))?;
    curled_cat(&mut m.cloth, c + Y * (y + 0.12))?;
    // Fish bones, still brought to it, and the bowl.
    turned(&mut m.stone, on_floor(0.35, 0.45) - Y * 0.02, [(0., 0.1, 0.), (0.03, 0.13, 0.), (0.08, 0.15, 0.), (0.085, 0.12, 0.), (0.04, 0., 0.)], 14, rgb(150, 116, 84))?;
    for (i, [x, z]) in [[0.9, -1.], [1.5, -0.85], [0.9, 1.1], [1.6, 0.9]].into_iter().enumerate() {
        let h = 0.1 + 0.06 * (i % 3) as f32;
        let foot = on_floor(x, z);
        turned(&mut m.cloth, foot - Y * 0.03, [(0., 0.07, 0.), (0.03, 0.05, 0.), (h, 0.042, 0.), (h + 0.01, 0., 0.)], 9, rgb(236, 222, 184))?;
        turned(&mut m.light, foot + Y * (h - 0.03), [(0., 0.012, 0.), (0.03, 0.02, 0.), (0.09, 0., 0.)], 7, warm())?;
    }
    m.lamps.push((c + Vec3::new(-0.5, 1.2, 0.), warm(), 3.4, 6.5));
    k.lay(m, vec![room.place()])
}

/// It sleeps, nose under tail, as it has for a long time.
fn curled_cat(m: &mut Mesh, c: Vec3) -> EngineResult<()> {
    let fur = rgb(196, 128, 66);
    let spot = |a: f32, r: f32, y: f32| c + Vec3::new(a.cos() * r, y, a.sin() * r * 1.25);
    let body: [(Vec3, f32); 7] = std::array::from_fn(|i| {
        let t = i as f32 / 6.;
        (spot(0.4 + 3.9 * t, 0.1, 0.02), 0.05 + 0.045 * (PI * (0.12 + 0.8 * t)).sin())
    });
    root(m, body, 0., fur)?;
    let tail: [(Vec3, f32); 6] = std::array::from_fn(|i| {
        let t = i as f32 / 5.;
        (spot(4.4 + 2.1 * t, 0.165 - 0.02 * t, -0.03), 0.026 - 0.008 * t)
    });
    root(m, tail, 0., dimmed(fur, 0.75))?;
    let head = spot(0.1, 0.14, 0.03);
    turned(m, head - Y * 0.055, [(0., 0.02, 0.), (0.025, 0.052, 0.), (0.06, 0.06, 0.), (0.095, 0.04, 0.), (0.112, 0., 0.)], 12, fur)?;
    for s in BOTH {
        rib(m, [(head + Vec3::new(s * 0.032, 0.03, 0.), 0.02), (head + Vec3::new(s * 0.04, 0.085, 0.005), 0.002)], dimmed(fur, 0.8))?;
    }
    Ok(())
}

/// Whoever dug the crawl left their props, and one spade.
fn crawl_props(k: &mut Works) -> EngineResult<()> {
    let room = k.room("robbers_hoard")?;
    let mut m = Casting::default();
    for s in BOTH {
        let z = s * room.size.z * 0.42;
        let top = roof_over(&room, 0., z).min(room.size.y) - 0.1;
        let Some([a, b]) = room.wall(Vec3::new(0., 1.2, z), X, 9.).zip(room.wall(Vec3::new(0., 1.2, z), -X, 9.)).map(|(a, b)| [a.x - 0.25, b.x + 0.25]) else { continue };
        for x in [a, b] {
            let foot = Vec3::new(x, 0., z);
            if room.on_a_way(foot, 1.9) {
                continue;
            }
            let high = roof_over(&room, x, z).min(top);
            beam(&mut m.enamel, foot - Y * 0.2, foot + Y * (high + 0.1), 0.2, tarred())?;
            m.stops.push((foot + Y * 1., Vec3::new(0.12, 1., 0.12)));
        }
    }
    let spade = Vec3::new(-1.1, 0., room.size.z * 0.55);
    if let Some(p) = room.floor(spade) {
        beam(&mut m.enamel, p - Y * 0.05, p + Vec3::new(0.1, 1.25, 0.05), 0.045, oak())?;
        add_turned_box(&mut m.bronze, p + Y * 0.1, [X, Y, Z], Vec3::new(0.11, 0.16, 0.012), iron())?;
    }
    m.lamps.push((Vec3::new(0., 1.6, 0.), warm(), 5., 8.));
    k.lay(m, vec![room.place()])
}

/// What the pilots' brotherhood cut over the way in to the graves, for whoever can read.
const LAW: &str = "Down with the captain, down with the crew";

fn first_words(k: &mut Works) -> EngineResult<()> {
    let room = k.room("landing")?;
    // The way to the graves leaves to the side the fork lies on.
    let fork = k.room("fork")?;
    let to = room.place().to_matrix().inverse().transform_point3(fork.mid);
    let look = X * to.x.signum();
    // The wall is hollow and leans in, so the board hangs clear of the nearest rock behind it.
    let half = [2.9, 0.38];
    let behind = |x: f32, y: f32| room.wall(Vec3::new(0., y, 0.2 + x), look, 14.).map(|p| p.x.abs());
    let near = [-half[0], -1.4, 0., 1.4, half[0]].into_iter().flat_map(|x| [5.1 - half[1], 5.1 + half[1]].map(|y| behind(x, y))).flatten().reduce(f32::min);
    let Some(near) = near else { return Err(bad("the barrow's law needs the wall over the way to the graves")) };
    let over = Vec3::new(look.x * near, 5.1, 0.2);
    let mut m = Casting::default();
    // Made facing +z, as lettering is, and turned to face the room: a ship's name board.
    for i in 0..2 {
        add_turned_box(&mut m.enamel, Y * (half[1] * (i as f32 - 0.5)), [X, Y, Z], Vec3::new(half[0] - 0.12 * i as f32, half[1] * 0.49, 0.06), dimmed(oak(), 0.8 + 0.12 * i as f32))?;
    }
    for s in BOTH {
        rope(&mut m.cloth, Vec3::new(s * 2.2, 0.3, 0.03), Vec3::new(s * 2.05, 1.3, -0.5), 0., 0.035)?;
        beam(&mut m.enamel, Vec3::new(s * 1.7, 0., -0.03), Vec3::new(s * 1.7, 0., -1.9), 0.14, tarred())?;
    }
    let words = Inscription::new(SignFont::Noble, 5.4, 0.32).raised(LAW, 0.02, dimmed(gold(), 1.1))?;
    m.bronze.append_translated(&words, Z * 0.062)?;
    m.lamps.push((Vec3::new(0., -0.9, 1.6), warm(), 2.4, 6.));
    let mut at = room.place();
    at.position = at.to_matrix().transform_point3(over - look * 0.12);
    let yaw = at.yaw_degrees + flat::yaw_of(-look);
    k.lay(m, vec![at.with_yaw_deg(yaw)])
}
