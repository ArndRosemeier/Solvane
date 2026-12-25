//! Split-Tooth Ravine: a cleft roofed with fallen pines and silk, the bears'
//! den in its side, and what the widow has put by for the winter.
use super::forms::dimmed;
use super::hewn::{axes, block};
use super::room::Room;
use super::wild::{across, cocoon, fallen, web};
use super::works::{jar, roof_over, Works};
use super::*;

fn granite() -> [Color; 2] {
    [rgb(214, 220, 232), rgb(164, 170, 184)]
}
/// Pines that fell long enough ago to lose their bark.
fn grey_pine() -> Color {
    rgb(184, 174, 162)
}
fn honey() -> Color {
    rgb(206, 136, 62)
}

/// How far each open room is strung over: (room, trunks, webs, catch).
const CLEFTS: [(&str, usize, usize, usize); 3] = [
    ("first_cleft", 6, 2, 1),
    ("larder", 7, 4, 11),
    ("widows_court", 9, 4, 6),
];

pub(super) fn prepare(mut k: Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<Art> {
    wedge(&mut k)?;
    let mut silk = Mesh::new();
    let hub = k.room("larder")?.mid;
    for (id, trunks, webs, catch) in CLEFTS {
        roofed(&mut k, id, [trunks, webs, catch], land, &mut silk, hub)?;
    }
    corridors(&mut k, land, &mut silk, hub)?;
    den(&mut k)?;
    cellar(&mut k, &mut silk, hub)?;
    court(&mut k, land, &mut silk, hub)?;
    super::finish::cloth()?.apply_triplanar(&mut silk)?;
    // A mesh is drawn by how far its place is: the silk's is among its rooms.
    k.show(silk, vec![Place::new(hub.x, hub.y, hub.z)]);
    boulders(&mut k)?;
    Ok(k.art)
}

/// The room's own metres into those about `hub`, for silk that is one mesh.
fn gather(silk: &mut Mesh, part: &Mesh, room: &Room, hub: Vec3) -> EngineResult<()> {
    // The open rooms and the cellar lie square to the world.
    debug_assert_eq!(room.place().yaw_degrees, 0.);
    silk.append_translated(part, room.mid - hub)
}

/// The boulder that came down with the ridge and stuck: one walks in under it.
fn wedge(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    let tilted = |yaw: f32, roll: f32| {
        let [x, _, z] = axes(yaw);
        let r = roll.to_radians();
        [x * r.cos() + Y * r.sin(), Y * r.cos() - x * r.sin(), z]
    };
    let rough = super::hewn::Dress {
        chip_m: 0.5,
        worn: 1.,
    };
    for (side, high, roll) in [(-1., 3.6, 7.), (1., 3.1, -9.)] {
        let c = Vec3::new(side * 4.5, high - 0.8, 2.4);
        let half = Vec3::new(1.15, high, 1.7);
        block(
            &mut m.stone,
            c,
            tilted(6. * side, roll),
            half,
            granite()[(side > 0.) as usize],
            rough,
            &mut k.rng,
        )?;
        m.stops.push((c, half * Vec3::new(0.95, 1., 1.)));
    }
    block(
        &mut m.stone,
        Vec3::new(0.3, 7.5, 2.7),
        tilted(14., 11.),
        Vec3::new(4.3, 1.85, 2.7),
        granite()[1],
        rough,
        &mut k.rng,
    )?;
    block(
        &mut m.stone,
        Vec3::new(-3.6, 9.2, 1.2),
        tilted(-22., -18.),
        Vec3::new(1.9, 0.9, 1.6),
        granite()[0],
        rough,
        &mut k.rng,
    )?;
    // Rangers leave honey where rangers have to pass.
    for (i, (x, z, h)) in [(-3., 5.2, 0.5), (-3.45, 4.75, 0.36), (-2.75, 4.7, 0.3)]
        .into_iter()
        .enumerate()
    {
        jar(&mut m.bronze, Vec3::new(x, 0., z), h, i == 1, honey())?;
    }
    k.lay(m, places)
}

/// Pines across a cleft, webs between them, the catch below.
fn roofed(
    k: &mut Works,
    id: &str,
    [trunks, webs, catch]: [usize; 3],
    land: &dyn Fn(f32, f32) -> f32,
    silk: &mut Mesh,
    hub: Vec3,
) -> EngineResult<()> {
    let room = k.room(id)?.under_sky(land);
    let mut logs = Mesh::new();
    let mut part = Mesh::new();
    let mut lines: Vec<[Vec3; 2]> = vec![];
    let top = room.size.y;
    for i in 0..trunks {
        let t = (i as f32 + 0.5) / trunks as f32 * 2. - 1.;
        let off = Vec3::new(
            t * room.size.x * 0.7,
            0.,
            k.rng.range([-0.2, 0.2]) * room.size.z,
        );
        let up = top * [0.52, 0.74, 0.62][i % 3];
        let bearing = 8. + 44. * (i as f32 * 1.7).sin();
        let Some([mut a, mut b]) = across(&room, up, off, bearing) else {
            continue;
        };
        a.y += k.rng.range([-0.8, 2.6]);
        b.y -= k.rng.range([-0.4, 1.8]);
        if i % 2 == 0 {
            std::mem::swap(&mut a, &mut b);
        }
        fallen(
            &mut logs,
            a,
            b,
            k.rng.range([0.26, 0.5]),
            dimmed(grey_pine(), k.rng.range([0.8, 1.15])),
            &mut k.rng,
        )?;
        lines.push([a, b]);
    }
    if lines.len() < 2 {
        return Err(bad(format!("{id}: no trunk reaches across")));
    }
    super::finish::old_bone()?.apply_scaled(&mut logs, 1.7)?;
    k.show(logs, vec![room.place()]);
    for i in 0..webs {
        let [a, b] = lines[(i * 2 + 1) % lines.len()];
        let c = a.lerp(b, 0.3 + 0.4 * (i % 2) as f32) - Y * 1.9;
        let u = (b - a).with_y(0.).normalize();
        let size = k.rng.range([1.7, 2.6]);
        // Leaning a little out of the upright, as webs do.
        let lean = (Y + u.cross(Y) * 0.25).normalize();
        web(
            &mut part,
            c,
            [u * size, lean * size * 0.9],
            1.35,
            0.16,
            &mut k.rng,
        )?;
        // Tied to its trunk by lines of their own.
        for x in [-0.55, 0.5] {
            let on = c + Y * 1.9 + (b - a).normalize() * x * size;
            root(
                &mut part,
                [(on, 0.024), (on.lerp(c, 0.5), 0.016), (c, 0.02)],
                0.,
                super::wild::silk(),
            )?;
        }
    }
    for i in 0..catch {
        let [a, b] = lines[i % lines.len()];
        let at = a.lerp(b, 0.2 + 0.6 * k.rng.f32());
        let long = k.rng.range([1.2, 2.5]);
        // Above heads, whoever walks under.
        let foot = k.rng.range([2.9, 4.8]).min(at.y - long - 0.6);
        if foot > 2.6 && room.air(at.with_y(foot)) > 0.8 {
            cocoon(&mut part, at, foot, long, long * 0.24, &mut k.rng)?;
        }
    }
    gather(silk, &part, &room, hub)
}

/// The narrow clefts between: a trunk or a web every few metres.
fn corridors(
    k: &mut Works,
    land: &dyn Fn(f32, f32) -> f32,
    silk: &mut Mesh,
    hub: Vec3,
) -> EngineResult<()> {
    let room = k.room("larder")?.under_sky(land);
    let mut logs = Mesh::new();
    let mut part = Mesh::new();
    for piece in &k.w.file().pieces {
        let PieceKind::Tunnel { points, .. } = &piece.kind else {
            continue;
        };
        if !["first_cleft_to_larder", "larder_to_widows_court"].contains(&piece.id.as_str()) {
            continue;
        }
        for (i, ends) in points.windows(2).enumerate() {
            let [a, b] = [ends[0], ends[1]].map(|p| Vec3::from_array(p) - room.mid);
            let run = (b - a).with_y(0.);
            let n = (run.length() / 6.).max(1.) as usize;
            let side = run.normalize().cross(Y);
            for j in 0..n {
                let c =
                    a.lerp(b, (j as f32 + 0.5) / n as f32) + Y * (5.4 + 1.3 * ((i + j) % 3) as f32);
                let (Some(p), Some(q)) = (room.wall(c, side, 14.), room.wall(c, -side, 14.)) else {
                    continue;
                };
                // No web spans the wide places.
                if (i + j) % 2 == 0 || p.distance(q) > 12. {
                    fallen(
                        &mut logs,
                        p + side * 0.5 + Y * k.rng.range([0., 1.4]),
                        q - side * 0.5,
                        k.rng.range([0.2, 0.34]),
                        grey_pine(),
                        &mut k.rng,
                    )?;
                } else {
                    let size = (p.distance(q) * 0.42).min(2.4);
                    web(
                        &mut part,
                        p.lerp(q, 0.5),
                        [side * size, Y * size * 0.8],
                        1.22,
                        0.22,
                        &mut k.rng,
                    )?;
                    // Its own lines on to the walls, wherever they are.
                    let eye = p.lerp(q, 0.5);
                    for (s, up) in [(1., 0.45), (1., -0.3), (-1., 0.4), (-1., -0.35)] {
                        let look = (side * s + Y * up).normalize();
                        let Some(hit) = room.wall(eye, look, 14.) else {
                            continue;
                        };
                        root(
                            &mut part,
                            [
                                (eye, 0.02),
                                (eye.lerp(hit, 0.5) - Y * 0.08, 0.016),
                                (hit + look * 0.9, 0.024),
                            ],
                            0.,
                            super::wild::silk(),
                        )?;
                    }
                }
            }
        }
    }
    super::finish::old_bone()?.apply_scaled(&mut logs, 1.7)?;
    k.show(logs, vec![room.place()]);
    gather(silk, &part, &room, hub)
}

/// The bears' den: beds of bracken, a rubbing post, and years of honey pots.
fn den(k: &mut Works) -> EngineResult<()> {
    let room = k.room("bears_den")?;
    let mut m = Casting::default();
    let feet = k.feet(&room, 13, 1.9, 4.2);
    for (i, foot) in feet.iter().enumerate() {
        match i % 3 {
            0 => {
                let tints = [rgb(150, 106, 62), rgb(98, 72, 48)];
                super::works::drift(
                    &mut m.cloth,
                    foot.at + foot.out * 0.5,
                    [2., 1.6],
                    0.42,
                    700 + i as u64,
                    tints,
                )?;
            }
            1 => {
                for j in 0..6 {
                    let a = j as f32 * 2.1;
                    let p = foot.at - foot.out * 0.8
                        + Vec3::new(a.sin(), 0., a.cos()) * (0.18 + 0.11 * j as f32);
                    jar(
                        &mut m.stone,
                        p,
                        k.rng.range([0.28, 0.46]),
                        j % 3 != 0,
                        dimmed(honey(), k.rng.range([0.7, 1.1])),
                    )?;
                }
            }
            _ => {
                let p = foot.at - foot.out * 0.6;
                let high = k.rng.range([2., 2.9]);
                root(
                    &mut m.enamel,
                    [
                        (p - Y * 0.3, 0.36),
                        (p + Y * high * 0.5 + foot.out * 0.1, 0.3),
                        (p + Y * high, 0.26),
                    ],
                    0.8,
                    grey_pine(),
                )?;
                // Rubbed bright at the height of a bear's back.
                for j in 0..5 {
                    let y = 1.05 + 0.14 * j as f32;
                    let s = foot.out.cross(Y) * (0.12 - 0.05 * j as f32);
                    let face = p + foot.out * 0.33;
                    beam(
                        &mut m.enamel,
                        face + s + Y * y,
                        face + s * 0.4 + Y * (y + 0.5),
                        0.035,
                        rgb(226, 192, 140),
                    )?;
                }
                m.stops
                    .push((p + Y * high * 0.5, Vec3::new(0.32, high * 0.5, 0.32)));
            }
        }
    }
    k.lay(m, vec![room.place()])
}

/// Where the eggs hang, each with a light of its own.
fn cellar(k: &mut Works, silk: &mut Mesh, hub: Vec3) -> EngineResult<()> {
    let room = k.room("silk_cellar")?;
    let mut part = Mesh::new();
    let mut eggs = Mesh::new();
    for i in 0..34 {
        let a = i as f32 * 2.4;
        let r = room.size.x * 0.78 * ((i as f32 + 0.5) / 34.).sqrt();
        let p = Vec3::new(a.sin() * r, 0., a.cos() * r);
        let roof = roof_over(&room, p.x, p.z);
        let hang = roof - 0.3 - k.rng.range([0.5, 2.4]);
        if hang < 3. {
            continue;
        }
        let size = k.rng.range([0.26, 0.52]);
        root(
            &mut part,
            [
                (p + Y * (roof + 0.1), 0.02),
                (p + Y * (roof + hang) * 0.5, 0.011),
                (p + Y * hang, 0.02),
            ],
            0.,
            super::wild::silk(),
        )?;
        boss(
            &mut eggs,
            p + Y * (hang - size * 0.8),
            size,
            rgb(255, 208, 134),
        )?;
        for j in 0..3 {
            let b = TAU * j as f32 / 3. + a;
            let (u, v) = (
                Vec3::new(b.cos(), 0.3, b.sin()).normalize(),
                Vec3::new(-0.3 * b.cos(), 1., -0.3 * b.sin()).normalize(),
            );
            hoop(
                &mut part,
                p + Y * (hang - size * 0.8),
                u,
                v,
                size * 1.02,
                0.02,
                super::wild::silk(),
            )?;
        }
        if i % 9 == 4 {
            let at = room
                .place()
                .to_matrix()
                .transform_point3(p + Y * (hang - size * 2.2));
            k.light(Lamp::point(at, rgb(255, 206, 142), 3.5, 9.));
        }
    }
    super::finish::cloth()?.apply_triplanar(&mut eggs)?;
    eggs.set_surface_material(super::super::glow(0.03));
    k.show(eggs, vec![room.place()]);
    for i in 0..5 {
        let a = TAU * (i as f32 + 0.3) / 5.;
        let look = Vec3::new(a.sin(), 0., a.cos());
        let Some(hit) = room.wall(Y * 2.6, look, 30.) else {
            continue;
        };
        let c = hit - look * 0.75;
        if !room.on_a_way(c.with_y(0.), 3.4) {
            web(
                &mut part,
                c,
                [look.cross(Y) * 1.7, (Y * 0.94 - look * 0.3) * 1.6],
                1.3,
                0.1,
                &mut k.rng,
            )?;
        }
    }
    gather(silk, &part, &room, hub)
}

/// The two halves of the tooth, and the widow's own web between them.
fn court(
    k: &mut Works,
    land: &dyn Fn(f32, f32) -> f32,
    silk: &mut Mesh,
    hub: Vec3,
) -> EngineResult<()> {
    let room = k.room("widows_court")?.under_sky(land);
    let back = -room.size.z * 0.56;
    let mut m = Casting::default();
    let rough = super::hewn::Dress {
        chip_m: 0.7,
        worn: 1.,
    };
    for (side, high, lean) in [(-1., 8.2, 10f32), (1., 7., -13.)] {
        let r = lean.to_radians();
        let x = X * r.cos() + Y * r.sin();
        let up = Y * r.cos() - X * r.sin();
        let c = Vec3::new(side * 6.3, high * 0.5 - 0.7, back);
        let half = Vec3::new(1.9, high * 0.5 + 0.4, 1.7);
        block(
            &mut m.stone,
            c,
            [x, up, Z],
            half,
            granite()[(side < 0.) as usize],
            rough,
            &mut k.rng,
        )?;
        block(
            &mut m.stone,
            c + Vec3::new(side * 1.6, -high * 0.3, 1.5),
            axes(31. * side),
            Vec3::new(1.2, 1.1, 1.),
            granite()[0],
            rough,
            &mut k.rng,
        )?;
        m.stops.push((c.with_y(1.8), Vec3::new(2.1, 1.8, 1.7)));
    }
    k.lay(m, vec![room.place()])?;
    let mut part = Mesh::new();
    web(
        &mut part,
        Vec3::new(0., 5.2, back + 0.2),
        [X * 4.7, (Y - Z * 0.12) * 4.2],
        1.25,
        0.05,
        &mut k.rng,
    )?;
    // Lines from the web's corners into the walls, and the dew's light.
    for (x, y) in [(-4.6, 8.4), (4.4, 8.), (-5., 2.2), (5., 2.)] {
        let from = Vec3::new(x, y, back + 0.1);
        let look = Vec3::new(x.signum(), 0.3, 0.5).normalize();
        if let Some(hit) = room.wall(from, look, 40.) {
            root(
                &mut part,
                [
                    (from, 0.03),
                    (from.lerp(hit, 0.5) - Y * 0.5, 0.022),
                    (hit + look * 0.3, 0.03),
                ],
                0.,
                super::wild::silk(),
            )?;
        }
    }
    gather(silk, &part, &room, hub)?;
    let lit = room
        .place()
        .to_matrix()
        .transform_point3(Vec3::new(0., 12., back + 6.));
    k.light(Lamp::spot(
        lit,
        Vec3::new(0., -0.75, -0.65).normalize(),
        22.,
        rgb(196, 220, 255),
        260.,
        34.,
    ));
    Ok(())
}

/// Flat-faced blocks off the walls, bedded at their feet.
fn boulders(k: &mut Works) -> EngineResult<()> {
    let rough = super::hewn::Dress {
        chip_m: 0.3,
        worn: 1.,
    };
    for (id, n) in [
        ("first_cleft", 9),
        ("larder", 11),
        ("widows_court", 13),
        ("bears_den", 6),
        ("silk_cellar", 6),
    ] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for (i, foot) in k.feet(&room, n, 0.9, 3.6).into_iter().enumerate() {
            let half = Vec3::new(
                k.rng.range([0.5, 1.3]),
                k.rng.range([0.35, 0.95]),
                k.rng.range([0.45, 1.]),
            );
            let c = foot.at + Y * half.y * 0.55;
            let [x, _, z] = axes(k.rng.range([0., 180.]));
            let tip = k.rng.range([-0.22, 0.22]);
            let (x, up) = ((x + Y * tip).normalize(), (Y - x * tip).normalize());
            block(
                &mut m.stone,
                c,
                [x, up, z],
                half,
                granite()[i % 2],
                rough,
                &mut k.rng,
            )?;
            m.stops.push((
                c,
                Vec3::new(half.x.min(half.z), half.y * 0.9, half.x.min(half.z)),
            ));
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}
