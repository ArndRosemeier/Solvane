//! Behind the ice: the sappers' camp under the mountain and the tunnel they dug up from it,
//! and the hole where a guest sat down to count the gold.
use super::*;

/// How thick the giants' pit props are, half across (m).
const PROP_M: f32 = 0.3;

/// Two posts and a lintel laid on them, dressed as giants dress stone: `mid` between the feet,
/// `side` across the way, the posts `half` m from the middle and `high` m tall.
fn frame(m: &mut Casting, mid: Vec3, side: Vec3, half: f32, high: f32, thick: f32, rng: &mut Rng) -> EngineResult<()> {
    let along = v(-side.z, 0., side.x);
    for k in BOTH {
        // Set a hand deep into the floor, and each a little out of true.
        let foot = mid + side * (k * half);
        let h = v(thick, high * 0.5 + 0.2, thick * rng.range([0.9, 1.15]));
        let c = foot + Y * (high * 0.5 - 0.2);
        let shade = forms::dimmed(slate(), rng.range([0.8, 1.05]));
        block(&mut m.stone, c, [side, Y, along], h, 0.09, rng, shade)?;
        m.turned.push((Place::new(c.x, c.y, c.z).with_yaw_deg(flat::yaw_of(along)), h));
    }
    let c = mid + Y * (high + thick * 0.9);
    block(&mut m.stone, c, [side, Y, along], v(half + thick * 1.6, thick * 0.95, thick * 1.1), 0.1, rng, forms::dimmed(slate(), 0.95))
}

/// Where the second company waited for the drum.
pub(super) fn camp(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    let Room { m, rng, .. } = &mut *r;
    frame(m, v(0., 0., -0.6), X, 8.1, 7.6, 0.55, rng)?;
    // What they dug out and had no time to carry off.
    for (x, z, wide, h, seed) in [(-7.4, -9.6, 2.6, 1.7, 3), (7.8, 9.8, 2.8, 2.1, 5), (-8.4, 0.6, 1.8, 0.9, 8)] {
        blocks::heap(&mut m.stone, v(x, 0., z), wide, h, seed, forms::dimmed(slate(), 0.9))?;
        m.stops.push((v(x, h * 0.3, z), v(wide * 0.45, h * 0.3, wide * 0.45)));
    }
    // The soup, as it froze.
    boss(&mut m.enamel, v(3.6, 0.72, 0.44), 0.74, ice())?;
    // Seats for four round the kettle; one of them never got up.
    for (x, z) in [(1.4, 1.9), (5.6, -1.6), (1.6, -1.6)] {
        m.stone_block(v(x, 0.42, z), v(0.72, 0.5, 0.62), rng, slate())?;
    }
    for (p, power) in [(v(-1.6, 3.4, 1.6), 9.), (v(5.8, 3., 5.2), 6.), (v(4.8, 3., -6.8), 6.)] {
        m.lamps.push((p, violet(), power, 12.));
    }
    for (x, z) in [(-8.2, 8.8), (8.3, -4.6), (0.6, 10.2)] {
        m.crystal(v(x, 0., z), 0.9, violet())?;
    }
    for (x, z, h) in [(-5., -4., 2.6), (3., 7., 2.1), (6., -7., 3.), (-2., 4., 1.8)] {
        r.icicle(v(x, 9.6, z), h, 0.4)?;
    }
    Ok(())
}

/// The way up: a frame every dozen metres, as they dug. The last stretch, behind the ice of the
/// gallery, they left as it was: a hammer would have been heard.
pub(super) fn climb(r: &mut Room, w: &Warren, yard: Vec3) -> EngineResult<()> {
    let Room { m, rng, .. } = r;
    for p in w.file().pieces.iter().filter(|p| p.id == "siege_climb") {
        let PieceKind::Tunnel { points, width_m, .. } = &p.kind else { continue };
        let line: Vec<Vec3> = points.iter().map(|p| Vec3::from_array(*p)).collect();
        for (i, s) in line[1..line.len() - 2].windows(2).enumerate() {
            let long = s[0].distance(s[1]);
            let d = v(s[1].x - s[0].x, 0., s[1].z - s[0].z).normalize();
            let n = (long / 12.).round().max(1.);
            for k in 0..n as i32 {
                let at = s[0].lerp(s[1], (k as f32 + 0.5) / n);
                let floor = w.drawn_floor(at.x, at.y + 1., at.z).ok_or_else(|| bad(format!("no floor under a pit prop at {at}")))?;
                let mid = v(at.x, floor, at.z) - yard;
                frame(m, mid, v(-d.z, 0., d.x), width_m * 0.5 - 0.45, 4.6, PROP_M, rng)?;
                if (i as i32 + k) % 2 == 0 {
                    m.lamps.push((mid + Y * 3.6, violet(), 4., 10.));
                    boss(&mut m.light, mid + Y * 4.4, 0.16, violet())?;
                }
            }
        }
    }
    Ok(())
}

/// He sat down on what he had carried off and began to count.
pub(super) fn nook(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    r.dunes(Vec2::new(4.2, 3.6), &[[2.6, -1.6, 2.4, 0.9], [-2.4, 2.2, 2., 0.6], [3., 1.8, 1.8, 0.5]], &|_| 0.)?;
    let root = crate::game_root();
    let file = root.join("assets/creatures/creature_risen_skeleton_bleached.glb");
    let mut dead = hewn::posed((&file, &root), "Death", 2., 1., rgb(206, 200, 186))?;
    finish::old_bone()?.apply_scaled(&mut dead, 1.1)?;
    r.bones.append_translated(&dead, v(1., 0.02, -1.4))?;
    r.m.lamps.push((v(0.6, 1.9, -0.4), treasure(), 5., 7.));
    r.m.crystal(v(-3.6, 0., -1.8), 0.5, violet())?;
    Ok(())
}
