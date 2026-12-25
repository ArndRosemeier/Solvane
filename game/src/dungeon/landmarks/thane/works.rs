//! The gate, the wall walk over the fjord, and the rooms where the hall's
//! work is done.
use super::*;
use halls::barrel;

/// Seen from the yard, +x into the mountain: the road runs up between the
/// ribs of the dragon whose skull is the gate's lintel.
pub(super) fn skull_gate(r: &mut Room) -> EngineResult<()> {
    let Room { m, rng, bones, .. } = r;
    for k in BOTH {
        for (x, z, wide, h) in [
            (3.4, 9.4, 3.2, 14.),
            (0.2, 12.2, 2.4, 8.5),
            (6.8, 12.6, 3.4, 17.),
        ] {
            m.columns(
                v(x, -0.5, k * z),
                wide,
                h,
                v(0., 0., k * 0.8),
                rng,
                basalt(),
            )?;
        }
        for i in 0..4 {
            let x = -3.4 - 3.7 * i as f32;
            let h = 8.8 - i as f32 * 1.1;
            let foot = v(x, -1.2, k * (6.2 + 0.25 * i as f32));
            root(
                bones,
                [
                    (foot, 0.62),
                    (foot + v(-0.3, h * 0.42, k * 1.7), 0.6),
                    (foot + v(-0.7, h * 0.82, k * 0.9), 0.44),
                    (foot + v(-1.1, h * 1.12, -k * 1.9), 0.2),
                    (foot + v(-1.3, h * 1.16, -k * 3.1), 0.04),
                ],
                0.35,
                bone(),
            )?;
            m.stops.push((foot + Y * 2.4, v(0.6, 2.4, 0.7)));
        }
    }
    for k in BOTH {
        r.fire_basket(v(-1.8, 0., k * 5.1), 3.8, 1.2)?;
    }
    Ok(())
}

/// Behind the gate: the portcullis hangs over the way in, and the south wall
/// carries what tried to come through it.
pub(super) fn gate_of_skulls(r: &mut Room, _: &Warren, _: Place) -> EngineResult<()> {
    {
        let Room { m, rng, .. } = r;
        for i in -5..=5 {
            let z = i as f32 * 0.98;
            beam(
                &mut m.bronze,
                v(-13.2, 17.4, z),
                v(-13.2, 9.6, z),
                0.34,
                steel(),
            )?;
            spike(
                &mut m.bronze,
                &[(v(-13.2, 9.7, z), 0.24), (v(-13.2, 8.7, z), 0.02)],
                (i + 9) as u64,
                steel(),
            )?;
        }
        for y in [10.8, 13., 15.2] {
            beam(
                &mut m.bronze,
                v(-13.2, y, -5.4),
                v(-13.2, y, 5.4),
                0.42,
                steel(),
            )?;
        }
        for k in BOTH {
            m.chain(
                v(-12.4, 17.6, k * 5.8),
                v(-12.4, 2.2, k * 7.6),
                0.36,
                steel(),
            )?;
            m.stone_block(v(-12.6, 0.8, k * 7.9), v(1.1, 1., 0.9), rng, dark())?;
            hoop(
                &mut m.bronze,
                v(-12.4, 2.1, k * 7.9),
                X,
                Y,
                0.55,
                0.2,
                steel(),
            )?;
        }
        // The rack: three shelves of basalt on brackets.
        for (j, y) in [1.5, 5.1, 8.7].into_iter().enumerate() {
            let c = v(1.5, y, 10.7);
            m.stone_block(c, v(9.4 - j as f32 * 1.6, 0.34, 1.3), rng, basalt())?;
            for i in -2..=2 {
                let x = 1.5 + i as f32 * (4. - 0.7 * j as f32);
                let low = v(x, y - 1.5, 11.9);
                rib(
                    &mut m.stone,
                    [
                        (low, 0.2),
                        (v(x, y - 0.5, 11.3), 0.42),
                        (v(x, y - 0.1, 10.), 0.3),
                    ],
                    dark(),
                )?;
            }
        }
        for (x, z) in [(-7.5, -10.3), (9.5, -10.2)] {
            m.columns(v(x, 0., z), 1.9, 7., Vec3::ZERO, rng, basalt())?;
        }
    }
    r.fire_basket(v(-6., 0., 5.4), 3.6, 1.15)?;
    r.fire_basket(v(9.6, 0., 6.2), 3.6, 1.15)
}

/// The line of the wall walk, west to east.
fn walk(w: &Warren) -> Vec<Vec3> {
    let mut line = vec![];
    for id in [
        "west_bastion_to_middle_bastion",
        "middle_bastion_to_east_bastion",
    ] {
        for p in w.file().pieces.iter().filter(|p| p.id == id) {
            if let PieceKind::Tunnel { points, .. } = &p.kind {
                line.extend(points.iter().map(|p| Vec3::from_array(*p)));
            }
        }
    }
    line.dedup();
    line
}

/// Away from the mountain at `p`: square to the walk there, down the slope.
fn outward(line: &[Vec3], p: Vec3) -> Vec3 {
    let mut sum = Vec3::ZERO;
    for s in line.windows(2) {
        let d = s[1] - s[0];
        let t = ((p - s[0]).dot(d) / d.length_squared()).clamp(0., 1.);
        let near = s[0].lerp(s[1], t).distance(p);
        sum += v(-d.z, 0., d.x).normalize() / (1. + near * near);
    }
    sum.normalize()
}

/// A bastion's own fire and flag; the parapet runs on round it.
pub(super) fn bastion(r: &mut Room, w: &Warren, at: Place) -> EngineResult<()> {
    let line = walk(w);
    let out = outward(&line, at.position);
    let side = v(-out.z, 0., out.x);
    r.fire_basket(out * 6.4 + side * 4.4, 4., 1.35)?;
    let Room { m, rng, .. } = r;
    let pole = out * 7.6 - side * 4.2;
    m.stone_block(pole + Y * 0.3, v(0.8, 0.7, 0.8), rng, dark())?;
    beam(&mut m.enamel, pole, pole + Y * 9.4, 0.34, oak())?;
    m.banner(pole + Y * 9. + out * 0.3, 0., 2., rgb(104, 42, 32))?;
    Ok(())
}

/// The parapet and its merlons along the outer edge of the walk and round
/// the three bastions.
pub(super) fn ramparts(r: &mut Room, w: &Warren, yard: Vec3) -> EngineResult<()> {
    let line = walk(w);
    let Room { m, rng, .. } = r;
    let rooms: Vec<(Vec3, f32)> = (w.file().pieces.iter())
        .filter(|p| p.id.ends_with("_bastion") && !p.id.contains("_to_"))
        .filter_map(|p| match &p.kind {
            PieceKind::Chamber { at, size, .. } => Some((Vec3::from_array(*at), size[0])),
            _ => None,
        })
        .collect();
    let mut stones: Vec<(Vec3, Vec3, f32)> = vec![];
    for s in line.windows(2) {
        let (d, long) = ((s[1] - s[0]).normalize(), s[0].distance(s[1]));
        let out = v(-d.z, 0., d.x);
        let n = (long / 2.1).round().max(1.);
        for i in 0..n as usize {
            let p = s[0] + d * ((i as f32 + 0.5) * long / n) + out * 5.4;
            if rooms.iter().all(|(c, r)| flat::dist(*c, p) > r + 1.6) {
                stones.push((p, d, long / n * 0.5));
            }
        }
    }
    for (c, r) in &rooms {
        let n = (TAU * (r + 0.9) / 2.1).round() as usize;
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let out = v(a.cos(), 0., a.sin());
            let p = *c + out * (r + 0.9);
            let on_walk = line.windows(2).any(|s| {
                let d = s[1] - s[0];
                let t = ((p - s[0]).dot(d) / d.length_squared()).clamp(0., 1.);
                s[0].lerp(s[1], t).distance(p) < 5.2
            });
            if out.dot(outward(&line, *c)) > 0.05 && !on_walk {
                stones.push((p, v(-out.z, 0., out.x), 1.05));
            }
        }
    }
    for (i, (p, along, half)) in stones.into_iter().enumerate() {
        let out = v(along.z, 0., -along.x);
        let p = p - yard;
        let merlon = i % 2 == 0;
        // Weather and dragons have taken a few of the tops.
        let top = if merlon {
            if rng.f32() < 0.16 {
                1.5
            } else {
                rng.range([2.7, 3.1])
            }
        } else {
            rng.range([1., 1.15])
        };
        let axes = [along, Y, out];
        // Feet at depths of their own, so no two undersides share a plane.
        let foot = 1.6 + 0.07 * (i % 5) as f32;
        let c = p + Y * (top - foot) * 0.5 + out * rng.range([-0.08, 0.08]);
        let h = v(half - 0.03, (top + foot) * 0.5, 0.72);
        let shade = forms::dimmed(basalt(), rng.range([0.8, 1.1]));
        block(&mut m.stone, c, axes, h, 0.13, rng, shade)?;
        m.turned
            .push((Place::new(c.x, c.y, c.z).with_yaw_deg(flat::yaw_of(out)), h));
        if merlon && top > 2. {
            block(
                &mut m.stone,
                p + Y * (top + 0.1),
                axes,
                v(half + 0.1, 0.2, 0.92),
                0.09,
                rng,
                dark(),
            )?;
        }
    }
    Ok(())
}

/// Two tiers of bunks behind the piers on both sides, racks of axes between.
pub(super) fn barracks(r: &mut Room, _: &Warren, _: Place) -> EngineResult<()> {
    let furs = [rgb(118, 106, 92), rgb(84, 76, 70), rgb(150, 146, 138)];
    {
        let Room { m, rng, .. } = r;
        for k in BOTH {
            for i in -2..=2 {
                let z = i as f32 * 7.;
                for (j, y) in [1.35, 3.75].into_iter().enumerate() {
                    let c = v(k * 12.9, y, z);
                    m.timber(c, v(1.75, 0.17, 2.85), rng, oak())?;
                    let fur = furs[(i + 2 + j as i32) as usize % 3];
                    heap(
                        &mut m.cloth,
                        c + v(0., 0.12, 0.3),
                        1.7,
                        0.42,
                        (i + 20 + j as i32 * 7) as u64,
                        fur,
                    )?;
                    block(
                        &mut m.enamel,
                        c + v(k * 0.2, 0.45, -2.2),
                        [X, Y, Z],
                        v(1.1, 0.3, 0.42),
                        0.12,
                        rng,
                        rgb(146, 128, 104),
                    )?;
                }
                for z2 in [-2.7, 2.7] {
                    m.timber(v(k * 11.35, 2.4, z + z2), v(0.2, 2.6, 0.2), rng, oak())?;
                }
            }
            for z in [-9.5, 9.5] {
                rack(m, v(k * 6.6, 0., z), k, rng)?;
            }
        }
        // The whetstone: a wheel as tall as a man, in its trough.
        m.stone_block(v(0., 0.35, 0.), v(0.9, 0.6, 1.9), rng, dark())?;
        m.stone.append_translated(
            &Shape::cylinder((0., 1.7, 0.), (1., 0., 0.), 1.55, 0.84, 28, basalt())?,
            Vec3::ZERO,
        )?;
        for k in BOTH {
            m.timber(v(k * 1.05, 0.95, 0.), v(0.22, 1.1, 0.3), rng, oak())?;
        }
        beam(
            &mut m.bronze,
            v(-1.5, 1.7, 0.),
            v(1.9, 1.7, 0.),
            0.24,
            steel(),
        )?;
    }
    r.fire_basket(v(-5.4, 0., -15.2), 3.4, 1.15)?;
    r.fire_basket(v(5.4, 0., 15.2), 3.4, 1.15)
}

fn rack(m: &mut Casting, foot: Vec3, side: f32, rng: &mut Rng) -> EngineResult<()> {
    for z in [-2.6, 2.6] {
        m.timber(foot + v(0., 1.7, z), v(0.24, 1.9, 0.24), rng, oak())?;
        beam(
            &mut m.enamel,
            foot + v(-side * 1.5, 0., z),
            foot + v(0., 2.6, z),
            0.26,
            oak(),
        )?;
    }
    beam(
        &mut m.enamel,
        foot + v(0., 3.3, -3.1),
        foot + v(0., 3.3, 3.1),
        0.36,
        oak(),
    )?;
    beam(
        &mut m.enamel,
        foot + v(-side * 0.8, 0.5, -3.),
        foot + v(-side * 0.8, 0.5, 3.),
        0.26,
        oak(),
    )?;
    for i in 0..3 {
        let z = (i as f32 - 1.) * 1.75;
        let (low, high) = (
            foot + v(-side * 1.35, 0.1, z),
            foot + v(-side * 0.16, 5., z),
        );
        beam(&mut m.enamel, low, high, 0.2, rgb(88, 70, 56))?;
        let way = (high - low).normalize();
        let out = way.cross(Z);
        let head = high - way * 0.7;
        for k in if i == 1 { &BOTH[..] } else { &BOTH[1..] } {
            for (reach, tall, thick) in [(0.42, 0.42, 0.15), (0.86, 0.74, 0.1), (1.2, 1.02, 0.045)]
            {
                let c = head + Z * (*k * reach);
                block(
                    &mut m.bronze,
                    c,
                    [out, way, Z],
                    v(thick, tall, 0.24),
                    0.02,
                    rng,
                    rgb(128, 134, 146),
                )?;
            }
        }
    }
    m.stops
        .push((foot + v(-side * 0.6, 1.6, 0.), v(0.95, 1.7, 3.)));
    Ok(())
}

/// The smiths' pit: three furnaces with their stacks, a crucible on chains
/// over the middle, drifts of chips, and four aprons of cool stone.
pub(super) fn foundry(r: &mut Room, _: &Warren, _: Place) -> EngineResult<()> {
    for a in [100f32, 158., -62.] {
        let d = Vec2::from_angle(a.to_radians());
        furnace(r, v(d.x, 0., d.y))?;
    }
    let Room { m, loose, rng, .. } = r;
    for k in 0..4 {
        let d = Vec2::from_angle(PI * 0.25 + TAU * k as f32 / 4.) * 10.4;
        let c = v(d.x, 0., d.y);
        turned(
            &mut m.stone,
            c - Y * 0.5,
            [
                (0., 3., 0.),
                (0.72, 2.95, 0.),
                (0.86, 2.8, 0.),
                (0.86, 2.2, 0.),
                (0.9, 2.1, 0.),
            ],
            8,
            basalt(),
        )?;
        for turn in [0f32, 45.] {
            m.turned.push((
                Place::new(c.x, 0.2, c.z).with_yaw_deg(turn),
                v(2.1, 0.2, 2.1),
            ));
        }
    }
    // The crucible.
    let pot = v(0., 11., 0.);
    turned(
        &mut m.bronze,
        pot,
        [
            (0., 0.9, 0.),
            (0.3, 1.5, 0.),
            (1.4, 2.15, 0.),
            (3., 2.4, 0.),
            (3.2, 2.62, 0.),
            (3.5, 2.6, 0.),
            (3.5, 2.3, 0.),
            (2.9, 2.15, 0.),
        ],
        28,
        steel(),
    )?;
    turned(
        &mut m.light,
        pot + Y * 2.76,
        [(0., 2.1, 0.), (0.18, 2.12, 0.), (0.2, 0.4, 0.)],
        28,
        rgb(255, 150, 52),
    )?;
    m.lamps.push((pot + Y * 5., fire(), 16., 20.));
    // What the pot spills over the anvil, and the anvil's own cold runes.
    m.lamps.push((v(0., 8.2, 5.2), fire(), 26., 17.));
    m.lamps.push((v(0., 3.4, 3.6), rgb(140, 200, 255), 7., 8.));
    for k in 0..4 {
        let d = Vec2::from_angle(TAU * k as f32 / 4. + 0.3) * 2.55;
        let grip = pot + v(d.x, 3.1, d.y);
        m.chain(v(d.x * 0.5, 23.6, d.y * 0.5), grip, 0.4, steel())?;
    }
    for z in [-1.4, 1.4] {
        beam(
            &mut m.bronze,
            v(-14.5, 23.4, z),
            v(14.5, 23.4, z),
            0.9,
            steel(),
        )?;
    }
    // Drifts of chips swept against the wall.
    for (a, out, wide) in [
        (75f32, 16.4, 3.4),
        (128., 16.8, 4.),
        (182., 17., 3.2),
        (-86., 16.8, 3.4),
        (-32., 17., 3.6),
        (50., 17.2, 3.),
    ] {
        let d = Vec2::from_angle(a.to_radians()) * out;
        heap(
            loose,
            v(d.x, -0.1, d.y),
            wide,
            wide * rng.range([0.34, 0.48]),
            a.to_bits() as u64,
            rgb(214, 206, 200),
        )?;
    }
    // The quenching trough.
    let t = v(-13.2, 0., 4.8);
    m.stone_block(t + v(0., 0.5, -2.7), v(1.3, 0.8, 0.3), rng, dark())?;
    m.stone_block(t + v(0., 0.5, 2.7), v(1.3, 0.8, 0.3), rng, dark())?;
    for k in BOTH {
        m.stone_block(t + v(k * 1.05, 0.5, 0.), v(0.28, 0.76, 2.5), rng, dark())?;
    }
    m.stops.push((t + Y * 0.5, v(1., 0.6, 2.5)));
    Ok(())
}

/// A furnace against the wall in direction `d`: jambs, a lintel with the
/// smith's mark, and a stack that narrows up to the roof.
fn furnace(r: &mut Room, d: Vec3) -> EngineResult<()> {
    let side = v(-d.z, 0., d.x);
    let c = d * 17.6;
    let axes = [side, Y, d];
    {
        let Room { m, rng, .. } = r;
        for k in BOTH {
            for j in 0..4 {
                let at =
                    c + side * (k * 3.3) + Y * (0.6 + j as f32 * 1.36) + d * rng.range([-0.1, 0.1]);
                block(
                    &mut m.stone,
                    at,
                    axes,
                    v(1.15, 0.69, 2.2),
                    0.14,
                    rng,
                    if j % 2 == 0 { basalt() } else { dark() },
                )?;
            }
            let at = c + side * (k * 3.3) + Y * 2.8;
            m.turned.push((
                Place::new(at.x, at.y, at.z).with_yaw_deg(flat::yaw_of(d)),
                v(1.15, 2.9, 2.2),
            ));
        }
        block(
            &mut m.stone,
            c + Y * 6.4 - d * 0.15,
            axes,
            v(4.8, 0.95, 2.4),
            0.2,
            rng,
            basalt(),
        )?;
        for j in 0..7 {
            let t = j as f32 / 6.;
            let half = v(4. - 1.9 * t, 1.22, 2.1 - 0.6 * t);
            block(
                &mut m.stone,
                c + Y * (8.3 + 2.4 * j as f32) + d * (0.5 + 0.7 * t),
                axes,
                half,
                0.2,
                rng,
                if j % 2 == 0 { dark() } else { basalt() },
            )?;
        }
        block(
            &mut m.stone,
            c + Y * 0.1,
            axes,
            v(2.4, 0.4, 2.3),
            0.1,
            rng,
            dark(),
        )?;
        let hearth = c + Y * 0.3;
        m.turned.push((
            Place::new(hearth.x, 1.5, hearth.z).with_yaw_deg(flat::yaw_of(d)),
            v(2.3, 1.5, 2.),
        ));
        m.beds.push((c + Y * 0.62 - d * 0.3, 1.75));
        // The back of the hearth glows.
        block(
            &mut m.light,
            c + Y * 2.2 + d * 1.9,
            axes,
            v(2.1, 1.7, 0.2),
            0.3,
            rng,
            rgb(232, 92, 28),
        )?;
        m.lamps.push((c - d * 3.2 + Y * 3.2, fire(), 17., 21.));
    }
    r.runes(c + Y * 6.5 - d * 2.56, side, Y, -d, 0.95, 4)
}

/// Ingots of runesteel, stacked crosswise, with the light still in them.
pub(super) fn vault(r: &mut Room, _: &Warren, _: Place) -> EngineResult<()> {
    let Room { m, rng, .. } = r;
    for (x, z, rows) in [(4.6, 0., 5), (1., -5., 3), (1.4, 5., 4)] {
        for j in 0..rows {
            let across = j % 2 == 0;
            for i in 0..3 {
                let off = (i as f32 - 1.) * 0.78;
                let (dx, dz, half) = if across {
                    (0., off, v(1.2, 0.2, 0.33))
                } else {
                    (off, 0., v(0.33, 0.2, 1.2))
                };
                let c = v(x + dx, 0.24 + j as f32 * 0.43, z + dz);
                block(
                    &mut m.bronze,
                    c,
                    [X, Y, Z],
                    half,
                    0.07,
                    rng,
                    rgb(120, 134, 158),
                )?;
            }
            let y = 0.45 + j as f32 * 0.43;
            if j + 1 < rows {
                block(
                    &mut m.light,
                    v(x, y, z),
                    [X, Y, Z],
                    v(0.8, 0.02, 0.8),
                    0.01,
                    rng,
                    rune(),
                )?;
            }
        }
        m.stops.push((v(x, 1., z), v(1.25, 1.1, 1.25)));
    }
    m.lamps.push((v(1.5, 3.2, 0.), rune(), 6., 10.));
    Ok(())
}

/// The cellar under the hall: barrels a man could live in.
pub(super) fn undercroft(r: &mut Room, _: &Warren, _: Place) -> EngineResult<()> {
    let Room { m, rng, .. } = r;
    for (x, z) in [
        (1.5, -6.2),
        (5., -6.4),
        (8.6, -6.1),
        (-10., 6.),
        (-6.6, 6.3),
        (9.6, 6.1),
    ] {
        let (wide, h) = (rng.range([1.3, 1.5]), rng.range([2.9, 3.4]));
        barrel(m, v(x, -0.05, z), wide, h)?;
        m.stops
            .push((v(x, h * 0.5, z), v(wide * 0.85, h * 0.5, wide * 0.85)));
    }
    Ok(())
}
