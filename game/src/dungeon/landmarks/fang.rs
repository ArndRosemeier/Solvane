//! A single stepped earthwork supports all the art. Origin at the summit,
//! west towards the old channel. Geometry and wear are baked on the land worker.
use super::super::{hoist, weather};
use super::*;
use solvane_areas::{dungeon::Terraces, noise::Rng};

mod current;
mod procession;
mod temple;
pub(crate) use current::material;
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn jade() -> Color {
    rgb(56, 158, 124)
}
fn bone() -> Color {
    rgb(244, 214, 158)
}
fn lava() -> Color {
    rgb(109, 66, 54)
}

pub(in crate::dungeon) fn prepare(
    w: &Warren,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<(Live, Vec<super::Bed>)> {
    let t = w
        .file()
        .terraces
        .as_ref()
        .ok_or_else(|| bad("serpent gate needs terraces"))?;
    let [x, y, z] = t.summit;
    let site = Place::new(x, y, z);
    let mut m = Casting::default();
    let mut rng = Rng::new(w.file().seed);
    for tier in 0..=t.steps {
        course(&mut m, t, tier, &mut rng)?;
    }
    let mouth = Vec3::from_array(w.file().site.yard.at) - site.position;
    maw(&mut m, mouth)?;
    procession::road(&mut m, mouth, &mut rng)?;
    procession::stair(&mut m, t, &mut rng)?;
    let mut flow = current::channels(t, &mut rng)?;
    temple::sanctuary(&mut m, &mut flow, w, site.position, &mut rng)?;
    weather::ruin().apply_scaled(&mut m.stone, 5.3)?;
    weather::metal().apply_scaled(&mut m.bronze, 2.4)?;
    weather::canvas().apply_scaled(&mut m.enamel, 1.8)?;
    let beds = m
        .beds
        .iter()
        .map(|&(at, r)| (site.position + at, r))
        .collect();
    m.publish(vec![site], batches, lamps, solids)?;
    let flow = Live {
        mesh: flow.prepare(),
        at: site,
        name: "reverse current",
        material: material(),
    };
    Ok((flow, beds))
}

// Recess every other course and break the joints. Leave the two climbs,
// the daylight breach and the old river mouth open through the facing.
fn course(m: &mut Casting, t: &Terraces, tier: u8, rng: &mut Rng) -> EngineResult<()> {
    let r = t.half_m + tier as f32 * t.tread_m;
    let top = -(tier as f32) * t.rise_m;
    let outer = tier == t.steps;
    let drop = if outer {
        t.lowest() - t.foot_y
    } else {
        t.rise_m
    };
    let rows = if outer { 7 } else { 2 };
    let h = drop / rows as f32;
    for out in [-X, Z, X, -Z] {
        // Each unbroken run of facing is laid on its own, then made solid
        // as far as its stone reaches: the wall below, the coping on top.
        let mut runs: Vec<(Mesh, Mesh)> = vec![];
        let side = out.cross(Y);
        let ascends = t.climbs.contains(&[out.x as i8, out.z as i8]);
        let gap = if outer && out == -X {
            7.4
        } else if !outer && ascends {
            10.
        } else {
            0.
        };
        for row in 0..rows {
            let mut a = -r - 2.;
            let mut run = 0;
            while a < r + 2. {
                let mut b = (a + rng.range([3.8, 8.2])).min(r + 2.);
                // No sliver of a stone at the end of a run or before an opening.
                if r + 2. - b < 1.5 {
                    b = r + 2.;
                }
                if a < -gap && b > -gap - 1.5 {
                    b = -gap;
                }
                if a >= -gap && a < gap {
                    a = gap;
                    run += 1;
                    continue;
                }
                if tier + 1 == t.steps && out == X {
                    if a < -80. && b > -81.5 {
                        b = -80.;
                    }
                    if (-80. ..-66.).contains(&a) {
                        a = -66.;
                        run += 1;
                        continue;
                    }
                }
                if runs.len() <= run {
                    runs.push(Default::default());
                }
                let (wall, coping) = &mut runs[run];
                let u = (a + b) * 0.5;
                let depth = if outer { 3.8 } else { 2.6 };
                // Two sides cross at every corner: one lies 2 cm lower.
                let lap = 0.02 * out.x.abs();
                let base = Y * (top - lap - h * (row as f32 + 0.5)) + side * u;
                // Rows overlap a little: stones above each other never stand
                // equally far out.
                let bulge = (rng.range([-0.14, 0.53]) / 0.03).round() * 0.03;
                let proud = bulge + 0.075 * row as f32;
                let face = base + out * (depth + r + proud);
                let c = [
                    lava(),
                    rgb(131, 74, 59),
                    rgb(100, 62, 54),
                    rgb(149, 85, 61),
                    rgb(103, 71, 63),
                ][(rng.f32() * 4.99) as usize];
                let width = (b - a).max(0.1);
                // Nor do two of them end in one plane beside an opening.
                let joint = 0.01 + 0.02 * (row % 2) as f32;
                add_turned_box(
                    wall,
                    face - out * 2.,
                    [out, Y, side],
                    v(2., h * 0.506, (width * 0.5 - joint).max(0.02)),
                    c,
                )?;
                if row == 0 {
                    if outer {
                        let p = face - Y * 0.35;
                        add_turned_box(
                            coping,
                            p,
                            [out, Y, side],
                            v(0.61, 1.3, (width * 0.5 - 0.04).max(0.02)),
                            jade(),
                        )?;
                        for k in BOTH {
                            let q = p + out * 0.69 + Y * 1.24 * k;
                            beam(
                                &mut m.bronze,
                                q - side * width * 0.5,
                                q + side * width * 0.5,
                                0.18,
                                gold(),
                            )?;
                        }
                        if width > 3. {
                            hoop(&mut m.bronze, p + out * 0.65, Y, side, 0.93, 0.22, gold())?;
                        }
                    }
                    let ledge = face + Y * (h * 0.5 - 0.44);
                    add_turned_box(
                        coping,
                        ledge - out * 1.95,
                        [out, Y, side],
                        v(2.24, 0.5, (width * 0.5 - 0.02).max(0.02)),
                        if rng.f32() < 0.25 {
                            rgb(68, 95, 75)
                        } else {
                            jade()
                        },
                    )?;
                    let p = ledge + out * 0.34;
                    if width > 3. {
                        let d = side * (width * 0.42);
                        for k in BOTH {
                            beam(&mut m.bronze, p + k * d, p + Y * 0.37, 0.11, gold())?;
                            beam(&mut m.bronze, p + k * d, p - Y * 0.37, 0.11, gold())?;
                        }
                    }
                    if rng.f32() < 0.7 && width > 2.2 {
                        ivy(m, p + Y * 0.46, rng, side)?;
                    }
                }
                if outer && row == 3 && width > 3. {
                    outer_rib(m, face + out * 0.38, c)?;
                }
                a = b;
            }
        }
        for (wall, coping) in runs {
            m.solid(&wall);
            m.solid(&coping);
            m.stone.append_translated(&wall, Vec3::ZERO)?;
            m.enamel.append_translated(&coping, Vec3::ZERO)?;
        }
    }
    Ok(())
}

/// A rib of the outermost wall: it comes down to the wall's foot.
fn outer_rib(m: &mut Casting, a: Vec3, c: Color) -> EngineResult<()> {
    let mut post = Mesh::new();
    rib(
        &mut post,
        [
            (a - Y * 13., 1.54),
            (a + Y * 10., 0.91),
            (a + Y * 12., 1.23),
        ],
        c,
    )?;
    m.solid(&post);
    m.stone.append_translated(&post, Vec3::ZERO)
}

fn ivy(m: &mut Casting, edge: Vec3, rng: &mut Rng, side: Vec3) -> EngineResult<()> {
    let out = side.cross(Y);
    for j in 0..4 {
        let count = rng.range([4., 19.]) as usize;
        let mut a = edge + side * (j as f32 * 0.35);
        for i in 0..count {
            // (In and out by the link: strands that cross would lie in one plane.)
            let b = a - Y * 0.38
                + side * rng.range([-0.22, 0.22])
                + out * (0.03 * ((i + j) % 3) as f32 - 0.03);
            let d = side * if i % 2 == 0 { 1. } else { -1. };
            let color = if rng.f32() < 0.4 {
                rgb(137, 153, 49)
            } else {
                rgb(66, 109, 38)
            };
            rib(
                &mut m.enamel,
                [(a, 0.12), (b, 0.085), (b + d * 0.34 - Y * 0.25, 0.02)],
                color,
            )?;
            a = b;
        }
    }
    Ok(())
}

fn maw(m: &mut Casting, p: Vec3) -> EngineResult<()> {
    for k in BOTH {
        let s = Z * k;
        let face = |x, h, w| p + X * x + Y * h + s * w;
        for j in 0..7 {
            let h = j as f32;
            let a = face(3., 1.85 + 3.46 * h, 10.7 + 0.42 * h);
            m.stone.add_box(a, v(8., 3.6, 7.3 + 0.88 * h), lava())?;
            for i in 0..3 {
                // (The scales overlap: the middle one lies out over its neighbours.)
                let out = if i == 1 {
                    Y * 0.02 - X * 0.012
                } else {
                    Vec3::ZERO
                };
                let b = a - X * 4.1 + s * (i as f32 - 1.) * 2.35 + out;
                rib(
                    &mut m.enamel,
                    [
                        (b + Y * 1.9, 1.33),
                        (b - X * 0.5, 1.55),
                        (b - Y * 2.35, 0.12),
                    ],
                    if (i + j) % 3 == 0 {
                        jade()
                    } else {
                        rgb(95, 112, 81)
                    },
                )?;
            }
        }
        m.stops.push((face(2., 9., 10.8), v(4.5, 9., 3.55)));
        mask(m, p, s)?;
        for j in 0..6 {
            let a = face(-6.3, 14.4, 0.58 + j as f32 * 1.07);
            rib(
                &mut m.enamel,
                [
                    (a, 0.84),
                    (a - Y * 1.4, 0.53),
                    (a - Y * (2.6 + (j % 3) as f32 * 0.55), 0.05),
                ],
                bone(),
            )?;
        }
        let root = face(-3., 14.6, 7.5);
        rib(
            &mut m.bronze,
            [
                (root + Y * 2., 3.),
                (root, 2.59),
                (root - Y * 1.52 - X * 0.72, 2.05),
            ],
            gold(),
        )?;
        let tooth =
            |u: f32| root - X * (u * 11. - u * u * 5.) - Y * u * 13.9 + s * (2.6 * u - 3.4 * u * u);
        for j in 0..9 {
            let u = j as f32 / 9.;
            let r = |q: f32| 2.22 * (1. - q * q) + 0.04;
            let end = u + 1. / 9.;
            rib(
                &mut m.enamel,
                [
                    (tooth(u), r(u)),
                    (tooth(u + 0.036), r(u) * 0.985),
                    (tooth(end), r(end) * 0.946),
                ],
                if j % 3 == 1 {
                    rgb(215, 180, 123)
                } else {
                    bone()
                },
            )?;
        }
        m.stops.push((tooth(0.84), v(0.88, 2., 0.86)));
        for i in 0..3 {
            let a = face(-12. - 9. * i as f32, 0., 10.4 + 1.6 * i as f32);
            temple::bowl(m, a, 3.8 - i as f32 * 0.67)?;
        }
    }
    for j in 0..4 {
        m.stone.add_box(
            p + Y * (13.7 + 3.4 * j as f32) + X * (1. + j as f32),
            v(13., 3.6, 17. + 2. * j as f32),
            lava(),
        )?;
    }
    for i in -3i32..=3 {
        let f = i as f32;
        let b = p - X * (5. - 0.21 * f * f) + Y * (19.5 - 0.29 * f * f) + Z * f * 2.;
        rib(
            &mut m.stone,
            [(b + X * 4., 3.), (b, 2.7), (b - X * 3.5 - Y, 1.7)],
            rgb(155, 132, 94),
        )?;
        if i.abs() == 2 {
            rib(
                &mut m.enamel,
                [(b - X * 4., 0.96), (b - X * 3.6 + Y, 0.8)],
                iron(),
            )?;
        }
    }
    Ok(())
}

fn mask(m: &mut Casting, p: Vec3, s: Vec3) -> EngineResult<()> {
    let face = |x: f32, h: f32, w: f32| p + X * x + Y * h + s * w;
    let brow = face(-2., 18., 10.4);
    rib(
        &mut m.stone,
        [
            (face(1., 11., 16.6), 2.6),
            (brow, 4.7),
            (face(-4., 19., 2.8), 4.3),
        ],
        rgb(143, 118, 83),
    )?;
    let eye = brow - X * 3.5;
    for (r, dx, c) in [
        (3.5, 0., iron()),
        (3.12, -0.36, gold()),
        (2.74, -0.65, jade()),
    ] {
        hoop(&mut m.bronze, eye + X * dx, Y, Z, r, 0.65, c)?;
    }
    let socket = eye - X * 1.35;
    rib(
        &mut m.enamel,
        [(socket + X * 1.1, 2.86), (socket, 2.61)],
        rgb(49, 31, 20),
    )?;
    let line = (s + Y * 0.52).normalize();
    let lid = (Y - s * 0.52).normalize();
    let c = socket - X * 0.16;
    rib(
        &mut m.light,
        [(c - line * 1.95, 0.12), (c, 0.56), (c + line * 1.9, 0.08)],
        rgb(255, 104, 19),
    )?;
    rib(
        &mut m.bronze,
        [
            (c - line * 3. - lid * 0.4, 0.51),
            (c - lid * 1.63, 0.76),
            (c + line * 3., 0.46),
        ],
        gold(),
    )?;
    let crest = c + lid * 2.35 - X;
    for i in -3..=4 {
        let at = crest + line * 1.43 * i as f32;
        add_turned_box(
            &mut m.stone,
            at,
            [X, lid, X.cross(lid)],
            v(2.42, 1.98, 0.695),
            if i % 2 == 0 {
                rgb(141, 108, 73)
            } else {
                rgb(120, 98, 72)
            },
        )?;
    }
    let cheek = face(-4., 12.4, 14.);
    rib(
        &mut m.enamel,
        [
            (c - line * 2.1 - Y * 2., 1.32),
            (cheek, 3.54),
            (cheek + s * 3., 2.78),
        ],
        jade(),
    )?;
    for r in [1.32, 2.35] {
        hoop(&mut m.bronze, cheek - X * 3.12, Y, Z, r, 0.38, gold())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(stops: &[(Vec3, Vec3)], floor: (Vec3, Vec3), from: Vec3, go: Vec3) -> Vec<Vec3> {
        let mut world = World::new();
        for &(c, half) in stops.iter().chain([&floor]) {
            world
                .add_collider_box(Place::new(c.x, c.y, c.z), half)
                .unwrap();
        }
        let id = world.spawn_pivot(Place::new(from.x, from.y + 0.06, from.z));
        world.add_character(id, Character::default()).unwrap();
        (0..150)
            .map(|_| {
                world.walk(id, go).unwrap();
                world.tick_physics(1. / 60.);
                let c = world.character(id).unwrap();
                if c.grounded {
                    c.feet
                } else {
                    Vec3::NAN
                }
            })
            .collect()
    }

    /// The facing stands proud of the step in the land: a walker below
    /// meets its stone, one above walks out onto the coping.
    #[test]
    fn the_facing_stops_walkers_below_and_carries_them_above() {
        let t = Terraces {
            summit: [0., 0., 0.],
            half_m: 10.,
            tread_m: 10.,
            rise_m: 4.,
            steps: 1,
            foot_y: -12.,
            climbs: vec![],
            open: vec![],
            exits: vec![],
        };
        let mut m = Casting::default();
        course(&mut m, &t, 0, &mut Rng::new(7)).unwrap();
        let radius = Character::default().radius;
        let below = (Vec3::new(0., -4.5, 0.), Vec3::new(40., 0.5, 40.));
        let end = walk(&m.stops, below, Vec3::new(20., -4., 0.), -X * 4.);
        let x = end.last().unwrap().x - radius;
        // Every stone's face is between 12.46 and 13.2 m out.
        assert!((12.45..13.3).contains(&x), "stopped at {x}");
        let above = (Vec3::new(-5., -0.5, 0.), Vec3::new(15., 0.5, 40.));
        let path = walk(&m.stops, above, Vec3::new(5., 0., 0.), X * 4.);
        let on_coping = path.iter().find(|p| p.x > 12.3).unwrap();
        assert!(on_coping.y > -0.1, "fell through the coping at {on_coping}");
    }
}
