//! The public promenade, winding up round the pendulum.
use super::*;
use engine::architecture::Walkway;

const PIVOT: Vec3 = Vec3::new(220., BASE, 402.);

pub(super) fn build(w: &mut Carving) -> EngineResult<()> {
    let mut path = vec![(Vec3::new(207., BASE, 380.5), 4.)];
    for j in 0..=160 {
        let t = j as f32 / 160.;
        let a = t * TAU * 2.5;
        let at = PIVOT + Vec3::new(-a.cos() * 13., 32. * t, a.sin() * 13.);
        path.push((at, 4.));
        if j % 10 == 0 {
            // Arms that bow under the walk and rest on the mast.
            let hub = PIVOT + Y * (32. * t - 5.);
            let inward = (hub - at).with_y(0.).normalize();
            let arm = bend(at - inward * 1.7 - Y * 0.62, at + inward * 6. - Y * 4.6, hub, 8);
            rib(&mut w.marble, &tapered(&arm, 0.13, 0.32), ivory())?;
            let below: Vec<_> = arm.iter().map(|p| *p - Y * 0.24).collect();
            rib(&mut w.gilt, &tapered(&below, 0.05, 0.08), gold())?;
        }
    }
    path.extend([
        (Vec3::new(235., BASE + 32., 395.), 4.),
        (Vec3::new(240., BASE + 32., 387.5), 4.),
        // On to the round floor, a hair under it.
        (Vec3::new(243., BASE + 32., 383.), 4.),
    ]);
    // The landing between the two wells leans on the mast, over the walk.
    for x in [217.5, 225.5] {
        let hub = PIVOT + Y * 12.2;
        let end = Vec3::new(x, BASE + 15.25, 379.);
        let arm = bend(hub, hub.lerp(end, 0.45) + Y * 1.9, end, 8);
        rib(&mut w.marble, &tapered(&arm, 0.3, 0.2), ivory())?;
        let below: Vec<_> = arm.iter().map(|p| *p - Y * 0.27).collect();
        rib(&mut w.gilt, &tapered(&below, 0.07, 0.05), gold())?;
    }
    let walk = Walkway::new(&path)?;
    // The last place lies on the round floor, which has its own edge.
    promenade(w, &walk, 0.6, 1, rgb(150, 206, 255))?;
    mast(w)?;
    pendulum(w)
}

/// What carries the promenade: a shaft with two gilded vines round it.
fn mast(w: &mut Carving) -> EngineResult<()> {
    let at = |h: f32| PIVOT + Y * h;
    rib(&mut w.solid, &[(at(-12.), 0.65), (at(40.), 0.65)], ivory())?;
    let mut shaft = vec![(at(-15.5), 0.02), (at(-13.), 0.3), (at(-11.5), 0.62)];
    for k in 0..6 {
        let h = -10. + 8. * k as f32;
        shaft.extend([(at(h), 0.72), (at(h + 0.5), 0.5), (at(h + 7.4), 0.46)]);
    }
    shaft.extend([(at(38.4), 0.8), (at(39.2), 0.74), (at(40.), 0.3), (at(45.), 0.02)]);
    rib(&mut w.marble, &shaft, ivory())?;
    for k in 0..6 {
        hoop(&mut w.gilt, at(-9.75 + 8. * k as f32), 0.64, 0.07, Quat::IDENTITY, gold())?;
    }
    hoop(&mut w.gilt, at(39.), 0.8, 0.09, Quat::IDENTITY, gold())?;
    for s in 0..2 {
        let vine: Vec<_> = (0..=140)
            .map(|i| {
                let turn = Vec2::from_angle(i as f32 * TAU / 20. + s as f32 * TAU / 2.) * 0.56;
                (at(-10. + 48. * i as f32 / 140.) + Vec3::new(turn.x, 0., turn.y), 0.07)
            })
            .collect();
        rib(&mut w.gilt, &vine, gold())?;
    }
    Ok(())
}

/// The great crystal round the mast, with threads of light in it.
fn pendulum(w: &mut Carving) -> EngineResult<()> {
    let mut pane = Mesh::new();
    const RINGS: [[f32; 2]; 7] = [[-6., 0.5], [0., 1.25], [6.5, 2.1], [14., 2.75], [21., 2.2], [27.5, 1.3], [33., 0.5]];
    const SIDES: usize = 8;
    let at = |i: usize, k: usize| {
        let [h, r] = RINGS[i];
        let a = TAU * (k as f32 + 0.5 * (i % 2) as f32) / SIDES as f32;
        PIVOT + Vec3::new(a.cos() * r, h, a.sin() * r)
    };
    let tints = [rgba(150, 206, 255, 120), rgba(186, 170, 255, 112), rgba(196, 232, 255, 96)];
    for i in 0..RINGS.len() - 1 {
        for k in 0..SIDES {
            // Every other ring is turned by half a side, so the cut is of triangles.
            let (a, b, c, d) = (at(i, k), at(i, k + 1), at(i + 1, k), at(i + 1, k + 1));
            let two = if i % 2 == 0 { [[a, b, c], [b, d, c]] } else { [[a, d, c], [a, b, d]] };
            for (j, t) in two.into_iter().enumerate() {
                facet(&mut pane, t, tints[(i + k + j) % 3])?;
            }
        }
    }
    w.panes.push(pane);
    for [h, r] in RINGS.into_iter().skip(1).step_by(2) {
        hoop(&mut w.gilt, PIVOT + Y * h, r + 0.05, 0.075, Quat::IDENTITY, gold())?;
        spokes(&mut w.gilt, PIVOT + Y * h, r + 0.05, 0.05)?;
    }
    for s in 0..4 {
        let thread: Vec<_> = (0..=30)
            .map(|i| {
                let t = i as f32 / 30.;
                let turn = Vec2::from_angle(t * TAU * 1.5 + s as f32 * TAU / 4.) * (0.62 + 0.75 * (t * std::f32::consts::PI).sin());
                (PIVOT + Vec3::new(turn.x, -4. + 35. * t, turn.y), 0.05)
            })
            .collect();
        rib(&mut w.light, &thread, rgb(176, 220, 255))?;
    }
    Ok(())
}
