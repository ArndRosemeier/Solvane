//! The Ash-Well Cisterns: the jibs and buckets of the first well of
//! Grom-Vash, the water-carriers' strainers, the Concord's vaults and the
//! horses they cut under the waterline.
use super::forms::dimmed;
use super::hewn::{axes, block, posed, stone_of, SPLIT};
use super::ship::rag;
use super::undercroft::oculus;
use super::works::{
    arch, decking, doorway, drift, foot_along, jar, roof_over, rope, wooden, Works,
};
use super::*;

fn ochre() -> [Color; 2] {
    [rgb(255, 246, 232), rgb(226, 206, 190)]
}
fn clay() -> Color {
    rgb(222, 138, 104)
}
fn grey_wood() -> Color {
    rgb(150, 128, 104)
}
fn hide() -> Color {
    rgb(112, 74, 52)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    mouth(&mut k)?;
    well(&mut k)?;
    strainers(&mut k)?;
    first_cistern(&mut k)?;
    little_well(&mut k)?;
    horses(&mut k)?;
    dry_cistern(&mut k)?;
    ash(&mut k)?;
    Ok(k.art)
}

/// The arch the water-carriers went in by, a jar on either side.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    let rng = &mut k.rng;
    for side in BOTH {
        let mut pier = Mesh::new();
        for i in 0..3 {
            let c = Vec3::new(side * 3.55, 0.42 + 0.86 * i as f32, 3.2);
            block(
                &mut pier,
                c,
                axes(0.),
                Vec3::new(0.62, 0.42, 0.62),
                ochre()[i % 2],
                SPLIT,
                rng,
            )?;
        }
        m.solid(&pier);
        m.stone.append_translated(&pier, Vec3::ZERO)?;
        jar(
            &mut m.stone,
            Vec3::new(side * 3.7, 0., 1.6),
            1.3,
            side > 0.,
            clay(),
        )?;
    }
    arch(
        &mut m.stone,
        Vec3::new(0., 2.6, 3.2),
        X,
        [3.5, 3.],
        [0.8, 1.1],
        ochre(),
        rng,
    )?;
    k.lay(m, places)
}

/// A leather bucket on its bail, the rope's end at `top`.
fn bucket(m: &mut Casting, top: Vec3, r: f32) -> EngineResult<()> {
    let foot = top - Y * r * 3.9;
    let tall = r * 2.1;
    turned(
        &mut m.enamel,
        foot,
        [
            (0., r * 0.2, 0.),
            (0.02, r * 0.76, 0.),
            (tall * 0.5, r * 0.9, 0.),
            (tall, r, 0.),
            (tall * 0.97, r * 0.88, 0.),
            (tall * 0.3, r * 0.74, 0.),
            (tall * 0.28, r * 0.1, 0.),
        ],
        14,
        hide(),
    )?;
    for t in [0.16, 0.9] {
        hoop(
            &mut m.bronze,
            foot + Y * tall * t,
            X,
            Z,
            r * (0.86 + 0.15 * t),
            0.05,
            iron(),
        )?;
    }
    for side in BOTH {
        let ear = foot + Y * tall * 0.94 + X * side * r;
        root(
            &mut m.enamel,
            [
                (ear, 0.025),
                (ear + Y * r * 1.1 - X * side * r * 0.2, 0.025),
                (top, 0.03),
            ],
            0.2,
            grey_wood(),
        )?;
    }
    Ok(())
}

/// A jib out of the shaft's wall with its rope `long` metres down. Its back
/// is the wall, it reaches along +z.
fn jib(m: &mut Casting, long: f32, reach: f32) -> EngineResult<()> {
    let tip = Vec3::new(0., 0.34, reach);
    beam(
        &mut m.enamel,
        Vec3::new(0., 0., -1.4),
        tip,
        0.36,
        grey_wood(),
    )?;
    beam(
        &mut m.enamel,
        Vec3::new(0., -2.5, -0.5),
        Vec3::new(0., 0.1, reach * 0.56),
        0.24,
        dimmed(grey_wood(), 0.8),
    )?;
    for i in 0..5 {
        let z = reach - 0.9 + 0.09 * i as f32;
        hoop(
            &mut m.enamel,
            Vec3::new(0., 0.34 * z / reach, z),
            X,
            Y,
            0.27,
            0.07,
            rgb(196, 166, 116),
        )?;
    }
    let from = tip - Z * 0.55 - Y * 0.14;
    rope(&mut m.enamel, from, from - Y * long, 0., 0.035)?;
    bucket(m, from - Y * long, 0.36)
}

fn well(k: &mut Works) -> EngineResult<()> {
    let room = k.room("ash_well")?;
    // (Up the shaft, how long the rope is, how far the arm reaches, its bearing.)
    for (up, long, reach, bearing) in [
        (21.5, 6.2, 4.6, 38f32),
        (22.4, 14.4, 4.2, 118.),
        (20.6, 10.8, 5., 205.),
        (18.4, 3.4, 3.4, 292.),
        (22., 17.6, 5.2, 334.),
    ] {
        let a = bearing.to_radians();
        let Some(mut foot) = foot_along(&room, Y * up, Vec3::new(a.sin(), 0., a.cos()), 0.) else {
            continue;
        };
        foot.at.y = up;
        let mut m = Casting::default();
        jib(&mut m, long, reach)?;
        if reach > 5. {
            // What is left of the platform the drawers stood on.
            for side in BOTH {
                let x = 1.5 * side;
                beam(
                    &mut m.enamel,
                    Vec3::new(x, 0.02, -1.3),
                    Vec3::new(x, 0.02, 3.2),
                    0.26,
                    dimmed(grey_wood(), 0.9),
                )?;
            }
            decking(
                &mut m.enamel,
                Vec3::new(0., 0.22, 0.),
                Vec3::new(0., 0.22, 2.9),
                3.7,
                0.24,
                grey_wood(),
                &mut k.rng,
            )?;
        }
        k.lay(m, vec![foot.place(&room)])?;
    }
    let mut m = Casting::default();
    for (dir, y, bore) in [
        (-X, 0., [5., 5.4]),
        (X, 0., [4.5, 4.5]),
        (-Z, 13., [5., 5.]),
        (Z, 13., [6., 5.5]),
    ] {
        doorway(&mut m, &room, dir, y, bore, ochre(), &mut k.rng)?;
    }
    k.lay(m, vec![room.place()])?;
    dry_roots(k)?;
    jars(k, "ash_well", 7, 1.15)
}

/// Thorn roots that came over the rim for the water.
fn dry_roots(k: &mut Works) -> EngineResult<()> {
    let room = k.room("ash_well")?;
    let mut m = Mesh::new();
    for i in 0..11 {
        let a = TAU * (i as f32 + k.rng.range([-0.3, 0.3])) / 11.;
        let look = Vec3::new(a.sin(), 0., a.cos());
        let Some(foot) = foot_along(&room, Y * 22.5, look, 0.1) else {
            continue;
        };
        let side = foot.out.cross(Y);
        let long = k.rng.range([2.2, 6.5]);
        let r = k.rng.range([0.05, 0.12]);
        let path: [(Vec3, f32); 6] = std::array::from_fn(|j| {
            let t = j as f32 / 5.;
            let sway = side * (t * 4.2 + i as f32).sin() * 0.4 * t;
            let p = foot.at + Y * (23.4 - long * t) + sway + foot.out * (0.25 * t - 0.3 * (1. - t));
            (p, r * (1. - 0.8 * t))
        });
        root(&mut m, path, 0.7, rgb(150, 122, 92))?;
    }
    wooden(&mut m)?;
    k.show(m, vec![room.place()]);
    Ok(())
}

/// Jars in families along a room's walls, `most` metres tall.
fn jars(k: &mut Works, id: &str, n: usize, inset: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let feet = k.feet(&room, n, inset, 4.2);
    let mut kinds: [Vec<Place>; 2] = Default::default();
    for (i, foot) in feet.into_iter().enumerate() {
        kinds[i % 2].push(foot.place(&room));
    }
    for (kind, places) in kinds.into_iter().enumerate() {
        let mut m = Casting::default();
        let family = [
            (Vec3::new(-0.62, 0., -0.1), 1.75, false),
            (Vec3::new(0.55, 0., 0.05), 1.2, kind == 1),
            (Vec3::new(0.05, 0., 0.72), 0.7, true),
            (Vec3::new(-1.35, 0., 0.45), 0.52, false),
        ];
        for (i, (p, h, broken)) in family.into_iter().enumerate().skip(kind) {
            let shade = k.rng.range([0.78, 1.05]);
            jar(&mut m.stone, p, h, broken, dimmed(clay(), shade))?;
            if i < 2 {
                m.stops
                    .push((p + Y * h * 0.45, Vec3::new(h * 0.3, h * 0.45, h * 0.3)));
            }
        }
        k.lay(m, places)?;
    }
    Ok(())
}

/// Cloths the well water was poured through, a bowl under every one.
fn strainers(k: &mut Works) -> EngineResult<()> {
    let room = k.room("strainers")?;
    let mut m = Casting::default();
    for (i, z) in [-8.6, -5.8, 3.4, 6.2].into_iter().enumerate() {
        for side in BOTH {
            let (near, far) = (
                Vec3::new(side * 3.1, 0., z),
                Vec3::new(side * 6.6, 0., z + 0.4 * side),
            );
            if [near, far]
                .iter()
                .any(|p| room.on_a_way(*p, 3.2) || room.air(*p + Y) < 0.3)
            {
                continue;
            }
            let high = 4.4 + 0.25 * (i % 3) as f32;
            for p in [near, far] {
                beam(
                    &mut m.enamel,
                    p - Y * 0.2,
                    p + Y * (high + 0.35),
                    0.17,
                    grey_wood(),
                )?;
                m.stops.push((p + Y * 1.4, Vec3::new(0.14, 1.4, 0.14)));
            }
            let (a, b) = (near + Y * high, far + Y * high);
            beam(
                &mut m.enamel,
                a - X * side * 0.4,
                b + X * side * 0.4,
                0.13,
                grey_wood(),
            )?;
            rag(
                &mut m.cloth,
                a - Y * 0.05,
                b - Y * 0.05,
                2.3,
                40 + i as u64 * 2 + (side > 0.) as u64,
            )?;
            let bowl = near.lerp(far, 0.5) + Z * 0.1;
            jar(&mut m.stone, bowl, 1.15, true, clay())?;
            m.stops.push((bowl + Y * 0.4, Vec3::new(0.36, 0.42, 0.36)));
        }
    }
    k.lay(m, vec![room.place()])
}

/// Four arches at the crossing, and the pipe that still runs.
fn first_cistern(k: &mut Works) -> EngineResult<()> {
    let room = k.room("first_cistern")?;
    let mut m = Casting::default();
    let half = room.size.x * 0.45;
    for (dir, along) in [(X, Z), (-X, Z), (Z, X), (-Z, X)] {
        let at = dir * (half + 0.55) + Y * 4.9;
        let roof = roof_over(&room, at.x, at.z);
        arch(
            &mut m.stone,
            at,
            along,
            [half - 0.1, (roof - 5.4).max(2.)],
            [0.95, 0.9],
            ochre(),
            &mut k.rng,
        )?;
        for side in BOTH {
            let mut pier = Mesh::new();
            for i in 0..5 {
                let c = dir * (half + 0.55)
                    + along * side * (half - 0.05)
                    + Y * (0.45 + 0.95 * i as f32);
                let h = Vec3::new(0.55, 0.46, 0.55);
                block(&mut pier, c, axes(0.), h, ochre()[i % 2], SPLIT, &mut k.rng)?;
            }
            m.solid(&pier);
            m.stone.append_translated(&pier, Vec3::ZERO)?;
        }
    }
    // The spout: a trough of three stones out of the dead end of an arm.
    if let Some(hit) = room.wall(Y * 5.6, -X, 40.) {
        let c = hit + X * 0.55;
        block(
            &mut m.stone,
            c - Y * 0.3,
            axes(0.),
            Vec3::new(1.2, 0.22, 1.1),
            ochre()[1],
            SPLIT,
            &mut k.rng,
        )?;
        for side in BOTH {
            block(
                &mut m.stone,
                c + Z * side * 0.95 + Y * 0.2,
                axes(0.),
                Vec3::new(1.24, 0.34, 0.24),
                ochre()[0],
                SPLIT,
                &mut k.rng,
            )?;
        }
        k.pour(&room, "first_water", [c + X * 1.12 + Y * 0.02, X], 1.3, 1.1)?;
        m.lamps
            .push((c + X * 3. - Y * 1.5, rgb(170, 206, 220), 9., 13.));
    }
    k.lay(m, vec![room.place()])
}

/// One beam across the top, one bucket, still on its way down.
fn little_well(k: &mut Works) -> EngineResult<()> {
    let room = k.room("little_well")?;
    let mut m = Casting::default();
    let up = Y * 15.5;
    if let (Some(a), Some(b)) = (room.wall(up, X, 20.), room.wall(up, -X, 20.)) {
        beam(&mut m.enamel, a + X * 0.8, b - X * 0.8, 0.42, grey_wood())?;
        for i in 0..7 {
            hoop(
                &mut m.enamel,
                up + X * (0.55 + 0.085 * i as f32),
                Y,
                Z,
                0.3,
                0.075,
                rgb(196, 166, 116),
            )?;
        }
        let from = up + X * 0.8 - Y * 0.25;
        rope(&mut m.enamel, from, from - Y * 9.6, 0., 0.04)?;
        bucket(&mut m, from - Y * 9.6, 0.42)?;
    }
    k.lay(m, vec![room.place()])
}

/// The Concord's masons cut horses on the back wall of the sluice basin,
/// belly-deep: whoever drains it sees them wade.
fn horses(k: &mut Works) -> EngineResult<()> {
    let room = k.room("horse_vault")?;
    let root = crate::bodies::assets(&crate::game_root());
    let file = root.join("wildmesh3d/horse.glb");
    let back = room
        .wall(Vec3::new(0., 1.2, -7.), -Z, 12.)
        .ok_or_else(|| bad("the horse vault has lost its back wall"))?;
    for (i, (x, clip, at_s, tall)) in [(-2.5, "G0_Walk", 0.35, 5.), (2.6, "Idle_02", 0.6, 4.7)]
        .into_iter()
        .enumerate()
    {
        let mut cut = posed((&file, &root), clip, at_s, 1., ochre()[i % 2])?;
        let Some((lo, hi)) = cut.bounds() else {
            continue;
        };
        let size = tall / (hi.y - lo.y);
        stone_of("well_bands", 6. / size, &mut cut)?;
        // Seen from the side and cut a hand deep: the wall is its far half.
        let mut at = room.place();
        at.position =
            at.to_matrix()
                .transform_point3(Vec3::new(x, -2.75 - lo.y * size, back.z + 0.06));
        at.yaw_degrees += if i == 1 { -90. } else { 90. };
        let at = at.with_stretch(Vec3::new(0.3, 1., 1.) * size);
        k.show(cut, vec![at]);
    }
    let mut m = Casting::default();
    for i in 0..9 {
        let x = -4.9 + 1.22 * i as f32;
        let c = Vec3::new(x, 0.02, -4.55);
        block(
            &mut m.stone,
            c,
            axes(0.),
            Vec3::new(0.59, 0.2, 0.34),
            ochre()[i % 2],
            SPLIT,
            &mut k.rng,
        )?;
    }
    m.lamps
        .push((Vec3::new(0., 3.2, -5.6), rgb(255, 214, 160), 20., 13.));
    k.lay(m, vec![room.place()])
}

/// Pillars with heads and feet, an eye in the roof, marks of old water.
fn dry_cistern(k: &mut Works) -> EngineResult<()> {
    let room = k.room("dry_cistern")?;
    let hall = super::hewn::Hall::of(k.w, "dry_cistern")?;
    let mut m = Casting::default();
    for (i, p) in hall.pillars.iter().enumerate() {
        let foot = Vec3::new(p[0], 0., p[1]);
        let roof = roof_over(&room, p[0] + 2.2, p[1]);
        for (y, r, h) in [
            (0.3, 1.95, 0.36),
            (roof - 2., 1.9, 0.3),
            (roof - 1.35, 2.25, 0.34),
            (roof - 0.62, 2.7, 0.38),
        ] {
            for j in 0..10 {
                let yaw = 36. * j as f32 + 7. * i as f32;
                let [side, _, out] = axes(yaw);
                let half = Vec3::new(r * 0.325, h, 0.45);
                let y = y + 0.011 * (j % 2) as f32;
                block(
                    &mut m.stone,
                    foot + out * (r - 0.4) + Y * y,
                    [side, Y, out],
                    half,
                    ochre()[j % 2],
                    SPLIT,
                    &mut k.rng,
                )?;
            }
        }
        m.stops.push((foot + Y * 0.33, Vec3::new(1.75, 0.33, 1.75)));
        // Lime where the water stood, year after year a little lower.
        for (j, y) in [6.4, 5.1, 4.3, 2.7].into_iter().enumerate() {
            hoop(
                &mut m.stone,
                foot + Y * y,
                X,
                Z,
                1.62,
                0.07 + 0.03 * (j % 2) as f32,
                rgb(255, 255, 255),
            )?;
        }
    }
    let roof = roof_over(&room, 0., 0.);
    oculus(
        &mut m,
        roof - 0.4,
        roof + 0.3,
        rgb(255, 226, 176),
        &mut k.rng,
    )?;
    k.lay(m, vec![room.place()])?;
    let lit = room.place().to_matrix().transform_point3(Y * (roof - 0.5));
    k.light(Lamp::spot(lit, -Y, 30., rgb(255, 224, 178), 520., 30.));
    jars(k, "dry_cistern", 11, 1.3)
}

/// Ash off the desert, blown down every shaft and into every corner.
fn ash(k: &mut Works) -> EngineResult<()> {
    for (id, n, big) in [
        ("ash_well", 9, 1.),
        ("strainers", 6, 0.7),
        ("little_well", 5, 0.8),
        ("horse_vault", 6, 0.7),
        ("dry_cistern", 13, 1.25),
    ] {
        let room = k.room(id)?;
        let mut m = Mesh::new();
        for (i, foot) in k.feet(&room, n, 0.7 * big, 3.).into_iter().enumerate() {
            let half = [k.rng.range([1.5, 2.7]) * big, k.rng.range([1.2, 2.]) * big];
            let high = k.rng.range([0.5, 1.15]) * big;
            let tints = [rgb(236, 238, 246), rgb(188, 190, 200)];
            drift(&mut m, foot.at, half, high, 90 + i as u64, tints)?;
        }
        stone_of("well_ash", 3.2, &mut m)?;
        k.show(m, vec![room.place()]);
    }
    Ok(())
}
