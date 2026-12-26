//! The crown observatory: a round floor open to the west, seven petals of
//! stone and crystal round its east, and the lantern they carry.
use super::*;

/// The fight for the crown needs its whole floor.
const R: f32 = 14.;
const PETALS: f32 = 11.9;
/// The lantern's middle over the floor.
const LANTERN: f32 = 14.2;

pub(super) fn build(w: &mut Carving) -> EngineResult<()> {
    // A hair over the promenade and the well's collar, which both end on it.
    let top = Vec3::new(247., BASE + 32. + PROUD, 374.);
    let plan = round(R, 48);
    level(&mut w.solid, top, &plan, true, ivory())?;
    level(&mut w.solid, top - Y, &plan, false, ivory())?;
    moulding(&mut w.solid, top, &plan, &[Vec2::ZERO, Vec2::new(0., -1.)], ivory())?;
    terrace(w, top, &plan, 1.1)?;
    let (mut pane, mut stained) = (Mesh::new(), Mesh::new());
    pendant(w, &mut pane, top - Y * 1.1, &plan, 4, 15.)?;
    dial(w, top)?;
    let rays: Vec<_> = (-3..=3).map(|i| Vec2::from_angle(i as f32 * TAU / 12.)).map(|r| Vec3::new(r.x, 0., r.y)).collect();
    for ray in &rays {
        petal(w, &mut stained, top + *ray * PETALS, *ray)?;
    }
    // A balustrade between them, a hand inside the edge.
    let rail: Vec<_> = (-18..=18).map(|i| Vec2::from_angle(i as f32 * TAU / 72.) * (R - 0.35)).map(|r| top + Vec3::new(r.x, 0., r.y)).collect();
    balustrade(w, &rail)?;
    lantern(w, &mut stained, top + Y * LANTERN, &rays)?;
    w.panes.push(pane);
    w.stained.push(stained);
    Ok(())
}

/// The heavens let into the floor.
fn dial(w: &mut Carving, top: Vec3) -> EngineResult<()> {
    let at = top + Y * PROUD;
    inlay(&mut w.night, at, &round(10.6, 48), 1.1, night())?;
    inlay(&mut w.night, at, &round(1.9, 24), 1.88, night())?;
    let over = at + Y * PROUD;
    for (r, wide) in [(10.72, 0.12), (9.5, 0.1), (6.3, 0.09), (5.9, 0.05), (2.02, 0.12)] {
        inlay(&mut w.gilt, over, &round(r, 48), wide, gold())?;
    }
    for i in 0..16 {
        let ray = Vec2::from_angle((i as f32 + 0.5) * TAU / 16.);
        let p = |r: f32| at + Vec3::new(ray.x * r, 0., ray.y * r);
        if i % 2 == 0 {
            strip(&mut w.night, p(2.1), p(5.7), [0.9, 0.04], night())?;
            strip(&mut w.gilt, p(6.4), p(9.35), [0.05, 0.05], gold())?;
        } else {
            strip(&mut w.gilt, p(2.1), p(5.6), [0.34, 0.03], gold())?;
            strip(&mut w.night, p(6.4), p(9.3), [0.05, 0.5], night())?;
        }
    }
    // The hours on the dark band.
    for i in 0..24 {
        let ray = Vec2::from_angle(i as f32 * TAU / 24.);
        let p = |r: f32| at + Y * PROUD + Vec3::new(ray.x * r, 0., ray.y * r);
        strip(&mut w.gilt, p(9.75), p(if i % 6 == 0 { 10.5 } else { 10.15 }), [0.07, 0.14], gold())?;
    }
    Ok(())
}

/// Where a petal's spine goes: so far out from its foot, and so high.
const SPINE: [[f32; 2]; 7] = [[-0.1, -0.3], [0.45, 1.5], [1., 3.8], [1.15, 6.4], [0.45, 9.], [-1.5, 11.3], [-4.2, 12.9]];

fn spine(t: f32) -> Vec2 {
    let p = |i: isize| Vec2::from_array(SPINE[i.clamp(0, SPINE.len() as isize - 1) as usize]);
    let x = t * (SPINE.len() - 1) as f32;
    let i = (x as isize).min(SPINE.len() as isize - 2);
    let t = x - i as f32;
    let (a, b, c, d) = (p(i - 1), p(i), p(i + 1), p(i + 2));
    (b * 2. + (c - a) * t + (a * 2. - b * 5. + c * 4. - d) * t * t + (b * 3. - a - c * 3. + d) * t * t * t) * 0.5
}

/// A leaf of marble taller than a house, curling in over the floor. Its
/// heart is crystal that the evening shines through.
fn petal(w: &mut Carving, pane: &mut Mesh, foot: Vec3, ray: Vec3) -> EngineResult<()> {
    const N: usize = 18;
    w.solid.add_box(foot + Y * 3., Vec3::new(1.3, 10., 1.3), ivory())?;
    let side = Y.cross(ray);
    let wide = |t: f32| 0.66 * (1. - t) + 1.42 * (std::f32::consts::PI * t.powf(0.85)).sin() * (1. - 0.3 * t) + 0.03;
    // `u` across the leaf (-1 to 1), `d` how far behind its hollow face.
    let at = |i: usize, u: f32, d: f32| {
        let t = i as f32 / N as f32;
        let c = spine(t);
        let turn = (spine((t + 0.02).min(1.)) - spine((t - 0.02).max(0.))).normalize();
        let back = ray * turn.y - Y * turn.x;
        foot + ray * c.x + Y * c.y + side * u * wide(t) + back * (d - 0.42 * u * u * wide(t))
    };
    let back_at = |i: usize| (at(i, 0., 1.) - at(i, 0., 0.)).normalize();
    const HEART: std::ops::Range<usize> = 3..15;
    for i in 0..N {
        let thick = |i: usize| 0.2 * (1. - 0.7 * i as f32 / N as f32);
        let out = back_at(i);
        for s in [-1., 1.] {
            let mut strips = vec![(0.55, 1.)];
            if !HEART.contains(&i) {
                strips.push((0., 0.55));
            }
            for (a, b) in strips {
                let (a, b) = (a * s, b * s);
                quad(&mut w.marble, [at(i, a, 0.), at(i, b, 0.), at(i + 1, b, 0.), at(i + 1, a, 0.)], -out, ivory())?;
                quad(&mut w.marble, [at(i, a, thick(i)), at(i, b, thick(i)), at(i + 1, b, thick(i + 1)), at(i + 1, a, thick(i + 1))], out, ivory())?;
            }
            if HEART.contains(&i) {
                let tint = [rgba(170, 110, 255, 165), rgba(112, 156, 255, 150), rgba(206, 150, 255, 140)];
                let (a, b, c, d) = (at(i, 0., 0.14), at(i, 0.55 * s, 0.1), at(i + 1, 0.55 * s, 0.1), at(i + 1, 0., 0.14));
                let (a, b, c, d) = if i % 2 == 0 { (a, b, c, d) } else { (b, a, d, c) };
                facet(pane, [a, b, c], tint[i % 3])?;
                facet(pane, [a, c, d], tint[(i + 1) % 3])?;
            }
        }
    }
    let line = |u: f32, d: f32, from: f32, to: f32, range: std::ops::RangeInclusive<usize>| {
        let points: Vec<_> = range.map(|i| at(i, u, d)).collect();
        tapered(&points, from, to)
    };
    for s in [-1., 1.] {
        rib(&mut w.marble, &line(s, 0.09, 0.2, 0.035, 0..=N), ivory())?;
        rib(&mut w.gilt, &line(0.55 * s, 0.05, 0.07, 0.04, 3..=15), gold())?;
        // Barbs along the rim, like a wing's first feathers.
        for k in 0..7 {
            let i = 2 + 2 * k;
            let up = (at(i + 1, s, 0.) - at(i, s, 0.)).normalize();
            let root = at(i, 0.8 * s, 0.13);
            let long = 2.5 - 0.2 * k as f32;
            let path = bend(root, root + side * s * 0.5 + up * long * 0.45, root + side * s * 0.42 + up * long + back_at(i) * 0.4, 6);
            let barb: Vec<_> = path.iter().enumerate().map(|(j, &p)| (p, Vec2::new(0.02 + 0.3 * (0.35 + j as f32 / 6. * 2.7).sin().max(0.), 0.05))).collect();
            bar(&mut w.marble, &barb, 6, back_at(i), ivory())?;
        }
    }
    // Veins run through the crystal from its spine.
    rib(&mut w.gilt, &line(0., 0.12, 0.06, 0.03, 3..=15), gold())?;
    for i in (4..14).step_by(3) {
        for s in [-1., 1.] {
            rib(&mut w.gilt, &[(at(i, 0., 0.12), 0.03), (at(i + 1, 0.55 * s, 0.06), 0.02)], gold())?;
        }
    }
    // Its foot: a turned base with a collar, broader than the hard post.
    let v = Vec2::new;
    let base = foot - Y * PROUD;
    moulding(&mut w.marble, base, &round(0.8, 12), &[v(0., 0.95), v(0.12, 0.8), v(0.12, 0.62), v(0.02, 0.5), v(0.1, 0.3), v(0.3, 0.2), v(0.34, 0.)], ivory())?;
    level(&mut w.marble, base + Y * 0.95, &round(0.8, 12), true, ivory())?;
    hoop(&mut w.gilt, base + Y * 0.52, 0.86, 0.06, Quat::IDENTITY, gold())
}

/// Cut crystal in a cage of gold rings that long went round it.
fn lantern(w: &mut Carving, pane: &mut Mesh, c: Vec3, rays: &[Vec3]) -> EngineResult<()> {
    shard(pane, c + Y * 2.6, c - Y * 3.8, 1.25, 8, rgba(176, 140, 255, 140))?;
    shard(pane, c + Y * 1.7, c - Y * 2.2, 0.75, 6, rgba(150, 196, 255, 130))?;
    rib(&mut w.light, &[(c + Y * 1.4, 0.03), (c + Y * 0.5, 0.36), (c - Y * 1.8, 0.02)], rgb(214, 180, 255))?;
    for (r, tilt) in [(2.1, Quat::from_rotation_x(0.5)), (2.35, Quat::from_rotation_x(-0.75)), (2.6, Quat::from_rotation_z(1.2))] {
        hoop(&mut w.gilt, c, r, 0.075, tilt, gold())?;
    }
    // The spindle and the axles they turn on.
    rib(&mut w.gilt, &[(c + Y * 2.6, 0.06), (c - Y * 0.2, 0.05)], gold())?;
    spokes(&mut w.gilt, c, 2.63, 0.045)?;
    let crest = c + Y * 2.75;
    hoop(&mut w.gilt, crest, 0.9, 0.09, Quat::IDENTITY, gold())?;
    rib(&mut w.gilt, &[(c + Y * 2.45, 0.05), (crest, 0.34), (crest + Y * 0.6, 0.14), (crest + Y * 3.4, 0.015)], gold())?;
    let end = spine(1.);
    for ray in rays {
        // From the tip of each petal, over the rings.
        let tip = c - Y * LANTERN + *ray * (PETALS + end.x) + Y * end.y;
        let path = bend(tip + *ray * 0.35 + Y * 0.02, c + *ray * 4.6 + Y * 4., crest + *ray * 0.2, 10);
        rib(&mut w.gilt, &tapered(&path, 0.12, 0.07), gold())?;
        shard(pane, tip + *ray * 0.3 - Y * 0.1, tip + *ray * 0.3 - Y * 1.5, 0.16, 5, rgba(180, 170, 255, 140))?;
    }
    Ok(())
}
