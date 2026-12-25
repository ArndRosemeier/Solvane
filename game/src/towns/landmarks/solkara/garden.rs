//! Mineral springs on the sea side of the stair, and a second run of
//! baths beside the east fork. The water circuit belongs to the model.
use super::*;
use engine_waterfalls::Waterfall;

pub(super) fn baths(s: &mut Site<'_>) -> EngineResult<()> {
    let mut stone = Mesh::new();

    let mut still = Vec::new();
    // Build upstream so every lip clears both the bank and its outlet.
    for chain in [
        [(-13., 23., 3.8), (-15., 30., 3.5), (-18., 36., 3.2)],
        [(24., 96., 3.6), (30., 100., 3.4), (36., 103., 3.3)],
    ] {
        let mut lower: Option<Vec3> = None;
        let mut basins = Vec::new();
        for (x, z, r) in chain {
            let at = s.ground(x, z);
            let mut bottom = at.y;
            let mut level = at.y + 0.6;
            for k in 0..16 {
                let a = k as f32 * TAU / 16.;
                let y = s.ground(x + a.sin() * r, z + a.cos() * r).y;
                bottom = bottom.min(y - 1.);
                level = level.max(y + 0.6);
            }
            if let Some(q) = lower {
                level = level.max(q.y + 1.67);
            }
            let top = at.with_y(level);
            let direction = lower.map(|q| (q - top).with_y(0.).normalize());
            let width = if r > 3.35 { 1.42 } else { 1.15 };
            let (pool, lip) = cinderwick::bowl(
                &mut stone,
                s.at.position,
                top,
                r,
                bottom,
                direction,
                width * 0.5,
            )?;
            let fall = lip.zip(lower).map(|(lip, q)| {
                // Aim inside the near bank, leaving room downstream for the wake.
                let run = (top.lerp(q, 0.76) - lip).with_y(0.);
                let drop_m = top.y - q.y;
                Waterfall {
                    lip: s.at.position + lip,
                    direction: Vec2::new(run.x, run.z),
                    width,
                    drop_m,
                    speed: run.length() / (2. * drop_m / 9.81).sqrt(),
                    seed: x.to_bits() ^ z.to_bits().rotate_left(11),
                }
            });
            basins.push((pool, fall));
            for k in 0..4 {
                let c = s.at.position + top.with_y((bottom + level) * 0.5);
                let pose = Place::new(c.x, c.y, c.z).with_yaw_deg(k as f32 * 45.);
                s.art
                    .solid(pose, v(r * 0.92, (level - bottom) * 0.5, r * 0.38));
            }
            if r > 3.4 || r < 3.34 {
                s.art.steam.push(s.at.position + top);
            }
            lower = Some(top);
        }
        let mut chain = basins.into_iter().peekable();
        while let Some((pool, outgoing)) = chain.next() {
            let incoming = chain.peek().and_then(|(_, fall)| *fall);
            still.push(Waterfall::join_pool(
                pool,
                incoming.as_slice(),
                outgoing.as_slice(),
                |_| (Vec2::ZERO, 0.),
            )?);
            if let Some(fall) = outgoing {
                s.art.falls.push(fall.prepare()?);
            }
        }
    }
    texture_layer(NaturalLayer::Limestone).apply_scaled(&mut stone, 1.19)?;
    stone.set_growth(Growth {
        moss: 0.165,
        lichen: 0.06,
        stains: 0.58,
    })?;
    s.art.spring(Mesh::new(), s.at, Vec::new(), still);
    s.art.add(stone, s.at);

    for (i, (x, z, height)) in [
        (-12., 16., 5.2),
        (-10., 33., 7.1),
        (-19., 25., 8.6),
        (-16., 42., 5.8),
        (11., 32., 6.4),
        (16., 36., 9.2),
        (12., 58., 7.3),
        (33., 93., 6.4),
        (18., 99., 7.7),
        (43., 107., 5.4),
        (39., 109., 8.8),
    ]
    .into_iter()
    .enumerate()
    {
        if i % 4 == 0 {
            s.publish_leaves();
        }
        let p = s.ground(x, z);
        palm(s, p, height)?;
    }
    s.publish_leaves();
    for (x, z) in [(12., 19.), (-13., 54.), (23., 105.)] {
        shade(s, x, z)?;
    }
    Ok(())
}

// The midrib arches up and then down. Split the tips along the lower
// half of each frond. The young leaves near the crown are more upright.
fn palm(s: &mut Site<'_>, foot: Vec3, h: f32) -> EngineResult<()> {
    let lean = v(foot.x.cos(), 0., foot.z.sin()) * 0.63;
    let trunk = |t: f32| foot + Vec3::Y * (t * h - 0.2) + lean * t * t;
    for i in 0..12 {
        let p = trunk(i as f32 / 12.);
        let q = trunk((i + 1) as f32 / 12.);
        let r = 0.26 - i as f32 * 0.008;
        drum(
            &mut s.leaves,
            (p + q) * 0.5,
            q - p,
            r,
            p.distance(q) + 0.04,
            rgb(114, 75, 47),
        )?;
        drum(&mut s.leaves, q, q - p, r + 0.038, 0.074, rgb(174, 123, 66))?;
    }
    s.solid(foot - Vec3::Y * 0.2, v(0.52, h, 0.52));
    for i in 0..17 {
        let a = i as f32 * 2.4 + foot.x;
        let n = v(a.sin(), 0., a.cos());
        let w = Vec3::Y.cross(n);
        let len = (0.32 + 0.11 * a.cos().abs()) * h;
        let shoot = (i % 4) as f32 / 3.;
        let mid = |t: f32| {
            let rise = t * (1.01 + shoot) - t * t * 1.51;
            trunk(1.) + (n * (t * (1. - 0.42 * shoot)) + Vec3::Y * rise) * len
        };
        let dye = rgb(41, 96, 38).lerp(rgb(168, 189, 47), 0.69 * shoot);
        for k in 0..9 {
            let t = k as f32 / 9.;
            let u = (k + 1) as f32 / 9.;
            let p = mid(t);
            let q = mid(u);
            for sign in [-1., 1.] {
                let side = w * sign;
                let tip = |f: f32| {
                    let breadth = (0.04 + 0.093 * (3.13 * f).sin()) * len;
                    mid(f) + (side + n * 0.61 - Vec3::Y * 0.44) * breadth
                };
                let normal = Vec3::Y + side * 0.44 + n * (3.02 * t - 1.01 - shoot);
                let blade = [p, q, tip(u), tip(t + 0.018)];
                for face in [normal, -normal] {
                    quad(&mut s.leaves, &Mat4::IDENTITY, blade, face, dye)?;
                }
            }
        }
    }
    for i in 0..7 {
        let a = i as f32 * 2.4;
        let n = v(a.cos(), 0., a.sin());
        let p = trunk(1.) + n * 0.25 - Vec3::Y * 0.17;
        drum(
            &mut s.leaves,
            p,
            n - Vec3::Y,
            0.135,
            0.32,
            rgb(211, 123, 25),
        )?;
    }
    Ok(())
}

// Trailing flowers take hold where runoff crosses the lip.
pub(super) fn cascade(s: &mut Site<'_>, p: Vec3, n: Vec3) -> EngineResult<()> {
    let w = Vec3::Y.cross(n);
    for k in -4..=4 {
        let phase = k as f32 * 4.12 + p.x;
        let root = p + w * (0.21 * k as f32);
        let lip = root + n * 2.1;
        beam(&mut s.leaves, root, lip, 0.086, rgb(64, 87, 28))?;
        let count = 11 + (phase.cos().abs() * 22.) as usize;
        let stem = |i: usize| {
            let t = i as f32;
            lip + w * (0.18 * (phase + t * 0.46).sin()) - Vec3::Y * (t * 0.187)
        };
        for j in 0..count {
            let a = stem(j);
            let b = stem(j + 1);
            let side = if j % 2 == 0 { w } else { -w };
            let dye = if j % 9 == 2 {
                rgb(239, 157, 36)
            } else {
                rgb(112, 145, 41)
            };
            beam(&mut s.leaves, a, b, 0.029, rgb(52, 94, 31))?;
            let points = [a, a + side * 0.23 + n * 0.16, b + side * 0.31 + n * 0.13, b];
            for sign in [-1., 1.] {
                quad(
                    &mut s.leaves,
                    &Mat4::IDENTITY,
                    points,
                    (n + Vec3::Y) * sign,
                    dye,
                )?;
            }
        }
    }
    Ok(())
}

fn shade(s: &mut Site<'_>, x: f32, z: f32) -> EngineResult<()> {
    let mut roof = s.ground(x, z).y + 3.35;
    for dx in [-2., 2.] {
        for dz in [-2.9, 2.9] {
            roof = roof.max(s.ground(x + dx, z + dz).y + 3.15);
        }
    }
    for dx in [-2., 2.] {
        for dz in [-2.9, 2.9] {
            let base = s.ground(x + dx, z + dz) - Vec3::Y * 0.46;
            let h = roof - base.y;
            s.masonry(base, v(0.43, h, 0.43), oxblood())?;
            block(
                &mut s.bronze,
                base + Vec3::Y * (h - 0.19),
                v(0.56, 0.18, 0.56),
                gold(),
            )?;
        }
    }
    for side in [-1., 1.] {
        beam(
            &mut s.bronze,
            v(x - 2.4, roof, z + side * 2.9),
            v(x + 2.4, roof, z + side * 2.9),
            0.13,
            gold(),
        )?;
        beam(
            &mut s.bronze,
            v(x + side * 2., roof, z - 3.3),
            v(x + side * 2., roof, z + 3.3),
            0.13,
            gold(),
        )?;
    }
    for i in 0..12 {
        let a = z - 3.3 + i as f32 * 0.55;
        let dye = if i % 3 == 0 {
            rgb(218, 139, 43)
        } else {
            rgb(152, 49, 25)
        };
        let p = |j: i32, at: f32| {
            let d = j as f32 * 0.62;
            v(x + d, roof + 0.16 * d * d - 0.56, at)
        };
        for j in -4..4 {
            let strip = [p(j, a), p(j + 1, a), p(j + 1, a + 0.55), p(j, a + 0.55)];
            for side in [-1., 1.] {
                quad(&mut s.leaves, &Mat4::IDENTITY, strip, Vec3::Y * side, dye)?;
            }
        }
    }
    Ok(())
}
