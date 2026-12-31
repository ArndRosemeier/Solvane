//! Star-Circle Barrow: a ring of great stones round a wound in the earth. Its
//! passages, with sap in the stones on one side and black roots on the other,
//! the nine beds whose sleepers got up, the tenth whose sleeper did not, the
//! window for the midwinter sun, the last clean sap and the badger's den.
//! What stands in the rooms themselves is in [`super::graves`].
use super::forms::dimmed;
use super::graves::Slab;
use super::hewn::{axes, block, petrified, SAWN, SPLIT};
use super::works::{drift, foot_along, jar, roof_over, standing_wood, Works};
use super::*;
use solvane_areas::dungeon::Warren;

/// The passages of the ring, and whether the sap still runs there.
const RING: [(&str, bool); 6] = [
    ("east_ring", true),
    ("east_ring_2", true),
    ("north_ring", true),
    ("dark_ring", false),
    ("west_ring", false),
    ("west_ring_2", false),
];
/// From stone to stone along a passage (m), and how clear another way's mouth is kept.
const STEP_M: f32 = 3.3;
const MOUTH_M: f32 = 3.9;
/// How many of the singers got up.
const NINE: usize = 9;

fn grey() -> [Color; 2] {
    [rgb(246, 246, 238), rgb(204, 210, 192)]
}
fn linen() -> Color {
    rgb(244, 236, 216)
}
fn sap() -> Color {
    rgb(255, 164, 38)
}
fn earth() -> [Color; 2] {
    [rgb(176, 148, 112), rgb(138, 114, 86)]
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    for (id, living) in RING {
        ring_stones(&mut k, id, living)?;
    }
    dead_trees(&mut k)?;
    nine_beds(&mut k)?;
    tenth_bed(&mut k)?;
    sun_window(&mut k)?;
    clean_sap(&mut k)?;
    badgers_den(&mut k)?;
    Ok(k.art)
}

/// The middle line of a passage.
fn line(w: &Warren, id: &str) -> EngineResult<Vec<Vec3>> {
    let piece = w.file().pieces.iter().find(|p| p.id == id).map(|p| &p.kind);
    let Some(PieceKind::Tunnel { points, .. }) = piece else {
        return Err(bad(format!("the barrow has no passage {id}")));
    };
    Ok(points.iter().map(|p| Vec3::from_array(*p)).collect())
}

/// Whether `p` stands in the mouth of another passage, or in a room.
fn elsewhere(w: &Warren, id: &str, p: Vec3) -> bool {
    w.file().pieces.iter().filter(|q| q.id != id).any(|q| match &q.kind {
        PieceKind::Tunnel { points, .. } => points.windows(2).any(|e| {
            let [a, b] = [e[0], e[1]].map(Vec3::from_array);
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            let near = a.lerp(b, t);
            (near.y - p.y).abs() < 3. && flat::dist(near, p) < MOUTH_M
        }),
        PieceKind::Chamber { at, size, .. } => (p.x - at[0]).abs() < size[0] + 1.2 && (p.z - at[2]).abs() < size[2] + 1.2 && (p.y - at[1]).abs() < size[1],
        _ => false,
    })
}

/// Where a level look from `from` along `out` meets the rock of the world.
fn rock(w: &Warren, from: Vec3, out: Vec3) -> Option<Vec3> {
    let open = |t: f32| w.open((from + out * t).to_array()) > 0.;
    let t = (1..60).map(|i| i as f32 * 0.1).find(|t| !open(*t))?;
    open(0.).then(|| from + out * t)
}

/// Stones shoulder to shoulder down both walls of a passage, in the world's
/// own metres from its first point.
fn ring_stones(k: &mut Works, id: &str, living: bool) -> EngineResult<()> {
    let points = line(k.w, id)?;
    let from = points[0];
    let (mut m, mut picture) = (Casting::default(), Mesh::new());
    let mut n = 0;
    for ends in points.windows(2) {
        let [a, b] = [ends[0], ends[1]];
        let long = flat::dist(a, b);
        let along = ((b - a) * Vec3::new(1., 0., 1.)).normalize();
        for i in 0..(long / STEP_M) as usize {
            let p = a.lerp(b, (i as f32 + 0.5) * STEP_M / long);
            for e in BOTH {
                n += 1;
                let out = along.cross(Y) * e;
                let Some(wall) = rock(k.w, p + Y * 1.4, out).filter(|h| flat::dist(*h, p) < 3.6) else { continue };
                let foot = wall - out * 0.2;
                let Some(floor) = k.w.drawn_floor(foot.x - out.x * 0.3, p.y, foot.z - out.z * 0.3) else { continue };
                if BOTH.iter().any(|s| elsewhere(k.w, id, foot + along * *s * 0.9)) {
                    continue;
                }
                stone(k, &mut m, &mut picture, [foot.with_y(floor) - from, out], living, n)?;
            }
        }
    }
    let at = vec![Place::new(from.x, from.y, from.z)];
    carved(k, picture, at.clone())?;
    k.lay(m, at)
}

/// One stone of the ring with its back to `out`. Every third one gives light.
fn stone(k: &mut Works, m: &mut Casting, picture: &mut Mesh, [foot, out]: [Vec3; 2], living: bool, n: usize) -> EngineResult<()> {
    let rng = &mut k.rng;
    let high = rng.range([3.1, 4.3]);
    let up = (Y - out * rng.range([-0.01, 0.05]) + Y.cross(out) * rng.range([-0.05, 0.05])).normalize();
    let inward = up.cross(Y.cross(out)).normalize();
    let slab = Slab { foot, side: up.cross(inward).normalize(), up, out: inward, h: Vec3::new(rng.range([0.8, 1.2]), high * 0.5, rng.range([0.24, 0.32])) };
    m.orthostat(&slab, picture, rng)?;
    if rng.f32() < 0.7 {
        m.climber(&slab, living, n % 3 == 0, rng)?;
    }
    if !living && n % 4 == 0 {
        // Rot has a light of its own, like wood that decays in the dark.
        m.lamps.push((foot + Y * 1.1 - out * 1.1, rgb(150, 176, 120), 0.9, 6.));
    }
    Ok(())
}

/// The spirals on the stones' faces.
fn carved(k: &mut Works, mut picture: Mesh, at: Vec<Place>) -> EngineResult<()> {
    if picture.face_count() > 0 {
        crate::material_assets::layer(crate::land::textures_dir().join("spiral_stone"), 1.)?.apply_uv(&mut picture)?;
        k.show(picture, at);
    }
    Ok(())
}

/// Wardens that the rot has finished with. They stand as the living ones do.
fn dead_trees(k: &mut Works) -> EngineResult<()> {
    // In a room: how many, and how far out of its wall.
    let mut places = vec![];
    for (id, n) in [("sour_cell", 4), ("rot_cell", 4), ("heart", 5)] {
        let room = k.room(id)?;
        let feet = k.feet_in(&room, 17, 1.9, 4.4);
        // Those of the heart stand on its dead side.
        let feet: Vec<_> = feet.into_iter().filter(|f| id != "heart" || f.at.x < -4.).collect();
        if feet.len() < n {
            return Err(bad(format!("{id} has room for {} dead trees, not {n}", feet.len())));
        }
        for i in 0..n {
            let mut at = feet[i * feet.len() / n].place(&room);
            at.yaw_degrees += k.rng.range([-25., 25.]);
            places.push(at);
        }
    }
    for (clip, at_s, turn) in [("Idle", 0., 0), ("Idle", 1.1, 1), ("Release", 0.2, 2)] {
        let mut dead = petrified("creature_briar_spriggan", clip, at_s, 1.6, rgb(120, 112, 110))?;
        standing_wood(&mut dead)?;
        let these: Vec<Place> = places.iter().skip(turn).step_by(3).map(|p| { let mut p = *p; p.position.y -= 0.04; p }).collect();
        k.show(dead, these.clone());
        let mut stop = Casting::default();
        stop.stops.push((Y * 1.1, Vec3::new(0.45, 1.1, 0.4)));
        k.lay(stop, these)?;
    }
    Ok(())
}

/// A bed of flat stones on edge, a slab in it and a small headstone. +z is where its feet lie.
fn bed(k: &mut Works, m: &mut Casting) -> EngineResult<()> {
    let tint = |k: &mut Works| grey()[0].lerp(grey()[1], k.rng.f32());
    for e in BOTH {
        let c = tint(k);
        block(&mut m.stone, Vec3::new(e * 0.62, 0.16, 0.1), axes(k.rng.range([-2., 2.])), Vec3::new(0.09, 0.32, 1.06), c, SPLIT, &mut k.rng)?;
        let c = tint(k);
        block(&mut m.stone, Vec3::new(0., 0.14, 0.1 + e * 1.12), axes(k.rng.range([-2., 2.])), Vec3::new(0.52, 0.28, 0.09), c, SPLIT, &mut k.rng)?;
    }
    let c = tint(k);
    block(&mut m.stone, Vec3::new(0., 0.08, 0.1), axes(0.), Vec3::new(0.52, 0.16, 1.02), c, SAWN, &mut k.rng)?;
    m.stops.push((Vec3::new(0., 0.24, 0.1), Vec3::new(0.7, 0.24, 1.2)));
    let c = tint(k);
    let high = k.rng.range([0.6, 0.85]);
    block(&mut m.stone, Vec3::new(0., high - 0.2, -1.32), axes(k.rng.range([-4., 4.])), Vec3::new(0.42, high, 0.12), c, SPLIT, &mut k.rng)?;
    m.stops.push((Vec3::new(0., high - 0.1, -1.32), Vec3::new(0.42, high, 0.14)));
    Ok(())
}

/// Nine beds, each with its linen thrown back by somebody who got up.
fn nine_beds(k: &mut Works) -> EngineResult<()> {
    let room = k.room("beds")?;
    let feet = k.feet_in(&room, 15, 2.6, 3.4);
    if feet.len() < NINE {
        return Err(bad(format!("there is room for {} of the nine beds", feet.len())));
    }
    for foot in feet.into_iter().take(NINE) {
        let mut m = Casting::default();
        bed(k, &mut m)?;
        let seed = k.rng.next_u64();
        // Half on the slab, half over its side.
        drift(&mut m.cloth, Vec3::new(0.12, 0.25, 0.55), [0.42, 0.6], 0.2, seed, [linen(), dimmed(linen(), 0.72)])?;
        drift(&mut m.cloth, Vec3::new(1.0, 0.03, 0.7), [0.34, 0.5], 0.14, seed ^ 5, [linen(), dimmed(linen(), 0.66)])?;
        if k.rng.f32() < 0.5 {
            m.antler(Vec3::new(-0.05, 0.22, -0.7), &mut k.rng)?;
        }
        k.lay(m, vec![foot.place(&room)])?;
    }
    Ok(())
}

/// The tenth, who heard them start and stayed where they lay.
fn tenth_bed(k: &mut Works) -> EngineResult<()> {
    let room = k.room("tenth_cell")?;
    let back = foot_along(&room, Y * 1.2, Vec3::new(0.35, 0., -1.).normalize(), 1.9).ok_or_else(|| bad("the tenth has no wall to lie at"))?;
    let mut m = Casting::default();
    bed(k, &mut m)?;
    m.sleeper(Vec3::new(0., 0.24, 0.1), 1.85, &mut k.rng)?;
    m.lamps.push((Vec3::new(0., 2.4, 0.6), sap(), 1.8, 7.));
    k.lay(m, vec![back.place(&room)])
}

/// Two uprights and a lintel before the drop into the heart, where the
/// midwinter sun went through.
fn sun_window(k: &mut Works) -> EngineResult<()> {
    let room = k.room("sun_sill")?;
    let mut m = Casting::default();
    for e in BOTH {
        let mut side = Mesh::new();
        block(&mut side, Vec3::new(e * 2.55, 1.9, -3.4), axes(e * 4.), Vec3::new(0.42, 2.2, 0.5), grey()[0], SPLIT, &mut k.rng)?;
        m.solid(&side);
        m.stone.append_translated(&side, Vec3::ZERO)?;
    }
    let top = (roof_over(&room, 0., -3.4) - 0.3).min(4.5);
    block(&mut m.stone, Vec3::new(0., top, -3.4), axes(0.), Vec3::new(2.95, 0.36, 0.58), grey()[1], SPLIT, &mut k.rng)?;
    // What comes in at the low door still reaches the sill.
    m.lamps.push((Vec3::new(0., 2.6, -1.4), rgb(255, 226, 170), 3.2, 12.));
    m.lamps.push((Vec3::new(0., 3., -7.4), rgb(255, 226, 170), 5., 17.));
    k.lay(m, vec![room.place()])
}

/// The druids' store: jars of sap from the years before, one of them broken.
fn clean_sap(k: &mut Works) -> EngineResult<()> {
    let room = k.room("sap_store")?;
    let mut m = Casting::default();
    for (i, foot) in k.feet_in(&room, 13, 0.75, 3.1).into_iter().enumerate() {
        let high = k.rng.range([0.7, 1.05]);
        let broken = i % 4 == 2;
        jar(&mut m.enamel, foot.at, high, broken, dimmed(rgb(196, 142, 92), k.rng.range([0.85, 1.1])))?;
        m.stops.push((foot.at + Y * high * 0.5, Vec3::new(high * 0.34, high * 0.5, high * 0.34)));
        if broken {
            // (What ran out has gone dull: a pool of light on the floor looks like a hole.)
            turned(&mut m.enamel, foot.at + foot.out * 0.7, [(-0.02, 0.62, 0.05), (0.02, 0.5, 0.05), (0.035, 0.02, 0.)], 18, dimmed(sap(), 0.6))?;
        } else {
            // It glows round the wax of its lid.
            turned(&mut m.light, foot.at + Y * high * 0.95, [(0., high * 0.2, 0.), (0.03, high * 0.17, 0.), (0.04, 0.01, 0.)], 14, sap())?;
        }
    }
    m.lamps.push((Vec3::new(0., 1.5, -1.2), sap(), 4.5, 10.));
    k.lay(m, vec![room.place()])
}

/// Dry earth, bedding, and roots through the roof.
fn badgers_den(k: &mut Works) -> EngineResult<()> {
    let room = k.room("den")?;
    let mut m = Casting::default();
    let straw = [rgb(214, 186, 126), rgb(168, 140, 90)];
    let seed = k.rng.next_u64();
    drift(&mut m.cloth, Vec3::new(-2.2, 0., -1.2), [1.7, 1.4], 0.42, seed, straw)?;
    for (i, foot) in k.feet_in(&room, 9, 0.6, 3.).into_iter().enumerate() {
        drift(&mut m.stone, foot.at, [0.9, 0.6], 0.35, seed ^ i as u64, earth())?;
    }
    for i in 0..11 {
        let a = i as f32 * 2.399;
        let r = 0.6 + 0.28 * i as f32;
        let (x, z) = (a.sin() * r, a.cos() * r);
        let top = roof_over(&room, x, z);
        if room.on_a_way(Vec3::new(x, 0., z), 1.) && top < 3.6 {
            continue;
        }
        let long = k.rng.range([0.5, 1.3]);
        let mut off = || Vec3::new(k.rng.range([-0.2, 0.2]), 0., k.rng.range([-0.2, 0.2]));
        let head = Vec3::new(x, top + 0.2, z);
        let path = [(head, 0.07), (head - Y * (0.2 + long * 0.35) + off(), 0.05), (head - Y * (0.2 + long * 0.7) + off(), 0.03), (head - Y * (0.2 + long) + off(), 0.008)];
        root(&mut m.enamel, path, 0.4, rgb(150, 122, 90))?;
    }
    m.lamps.push((Vec3::new(1., 2.6, 0.6), rgb(224, 196, 150), 1.5, 8.));
    k.lay(m, vec![room.place()])
}
