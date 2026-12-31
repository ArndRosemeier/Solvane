//! Behind the ice: the sappers' camp under the mountain and the tunnel they dug up from it,
//! and the hole where a guest sat down to count the gold.
use super::*;

/// What comes through a yard of old ice.
fn daylight() -> Color {
    rgb(178, 206, 236)
}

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
    kettle(m, v(3.6, 0., 0.44))?;
    // Seats for four round the kettle; one of them never got up.
    for (x, z) in [(1.4, 1.9), (5.6, -1.6), (1.6, -1.6)] {
        m.stone_block(v(x, 0.42, z), v(0.72, 0.5, 0.62), rng, slate())?;
    }
    // The ice lets a grey day through; violet stays close to the crystals.
    for (p, power) in [(v(-1.6, 4.6, 1.6), 8.), (v(4.8, 4., -4.8), 5.)] {
        m.lamps.push((p, daylight(), power, 13.));
    }
    for p in [v(7.4, 1.6, -4.2), v(-7.4, 1.6, 8.), v(0.6, 1.6, 9.4)] {
        m.lamps.push((p, violet(), 3., 6.));
    }
    for (x, z) in [(-8.2, 8.8), (8.3, -4.6), (0.6, 10.2)] {
        m.crystal(v(x, 0., z), 0.9, violet())?;
    }
    for (x, z, h) in [(-5., -4., 2.6), (3., 7., 2.1), (6., -7., 3.), (-2., 4., 1.8)] {
        r.icicle(v(x, 9.6, z), h, 0.4)?;
    }
    Ok(())
}

/// A kettle for a company of giants, and the soup in it as it froze, ladle and all.
fn kettle(m: &mut Casting, foot: Vec3) -> EngineResult<()> {
    let iron = rgb(74, 72, 78);
    let wall = [(0.34, 0.05, 0.), (0.36, 0.62, 0.), (0.62, 1.02, 0.), (1.05, 1.16, 0.), (1.42, 1.08, 0.), (1.5, 1.22, 0.), (1.6, 1.22, 0.), (1.6, 1.04, 0.), (1.3, 1.02, 0.), (1.24, 0.04, 0.)];
    turned(&mut m.bronze, foot, wall, 28, iron)?;
    turned(&mut m.enamel, foot, [(1.28, 1.05, 0.), (1.4, 1.02, 0.), (1.45, 0.62, 0.), (1.5, 0.03, 0.)], 24, forms::dimmed(ice(), 0.8))?;
    for a in [30f32, 150., 270.] {
        let d = round(a, 1.);
        beam(&mut m.bronze, foot + d * 0.95 - Y * 0.1, foot + d * 0.74 + Y * 0.72, 0.17, iron)?;
        hoop(&mut m.bronze, foot + round(a + 60., 1.24) + Y * 1.18, round(a + 60., 1.), Y, 0.17, 0.05, iron)?;
    }
    beam(&mut m.bronze, foot + v(0.2, 1.3, 0.1), foot + v(1.15, 2.7, 0.5), 0.09, forms::dimmed(bone(), 0.6))?;
    m.stops.push((foot + Y * 0.8, v(1.05, 0.8, 1.05)));
    Ok(())
}

/// How far the open way reaches from `mid` to the side `out`, `up` metres over its floor.
fn reach(w: &Warren, mid: Vec3, out: Vec3, up: f32) -> f32 {
    let open = |far: f32| w.drawn_open((mid + out * far + Y * up).to_array()) > 0.;
    (1..60).map(|i| i as f32 * 0.1).take_while(|far| open(*far)).last().unwrap_or(0.)
}

/// Two props that lean with the walls of a dug way and a beam wedged between their heads.
fn leaning(m: &mut Casting, w: &Warren, (mid, yard): (Vec3, Vec3), side: Vec3, rng: &mut Rng) -> EngineResult<()> {
    const HEAD_M: f32 = 3.7;
    let along = v(-side.z, 0., side.x);
    let mut heads = [Vec3::ZERO; 2];
    for (i, k) in BOTH.into_iter().enumerate() {
        let out = side * k;
        let far = |up: f32| reach(w, mid + yard, out, up) - PROP_M * 0.7;
        let (foot, head) = (mid + out * far(0.5) - Y * 0.25, mid + out * far(HEAD_M) + Y * HEAD_M);
        let up = (head - foot).normalize();
        let x = up.cross(along).normalize();
        let half = v(PROP_M, foot.distance(head) * 0.5, PROP_M * rng.range([0.9, 1.15]));
        let c = (foot + head) * 0.5;
        let shade = forms::dimmed(slate(), rng.range([0.85, 1.1]));
        block(&mut m.stone, c, [x, up, along], half, 0.09, rng, shade)?;
        let turn = Quat::from_mat3(&engine::glam::Mat3::from_cols(x, up, x.cross(up)));
        m.turned.push((Place::new(c.x, c.y, c.z).with_rotation(turn), half));
        heads[i] = head;
    }
    let across = (heads[1] - heads[0]).normalize();
    let up = along.cross(across).normalize();
    let up = if up.y < 0. { -up } else { up };
    let half = v(heads[0].distance(heads[1]) * 0.5 + 0.45, PROP_M * 0.95, PROP_M * 1.1);
    block(&mut m.stone, (heads[0] + heads[1]) * 0.5 + Y * PROP_M * 0.8, [across, up, along], half, 0.1, rng, forms::dimmed(slate(), 0.95))
}

/// The way up: a frame every dozen metres, as they dug. The last stretch, behind the ice of the
/// gallery, they left as it was: a hammer would have been heard.
pub(super) fn climb(r: &mut Room, w: &Warren, yard: Vec3) -> EngineResult<()> {
    let Room { m, rng, .. } = r;
    for p in w.file().pieces.iter().filter(|p| p.id == "siege_climb") {
        let PieceKind::Tunnel { points, .. } = &p.kind else { continue };
        let line: Vec<Vec3> = points.iter().map(|p| Vec3::from_array(*p)).collect();
        for (i, s) in line[1..line.len() - 2].windows(2).enumerate() {
            let long = s[0].distance(s[1]);
            let d = v(s[1].x - s[0].x, 0., s[1].z - s[0].z).normalize();
            let n = (long / 12.).round().max(1.);
            for k in 0..n as i32 {
                let at = s[0].lerp(s[1], (k as f32 + 0.5) / n);
                let floor = w.drawn_floor(at.x, at.y + 1., at.z).ok_or_else(|| bad(format!("no floor under a pit prop at {at}")))?;
                let mid = v(at.x, floor, at.z) - yard;
                leaning(m, w, (mid, yard), v(-d.z, 0., d.x), rng)?;
                if (i as i32 + k) % 2 == 0 {
                    m.lamps.push((mid + Y * 3., violet(), 2.5, 8.));
                    boss(&mut m.light, mid + Y * 3.6, 0.16, violet())?;
                }
            }
        }
    }
    Ok(())
}

/// He sat down on what he had carried off and began to count.
pub(super) fn nook(r: &mut Room, _: &Warren, _: Vec3) -> EngineResult<()> {
    r.dunes(Vec2::new(4.2, 4.2), &[[1.4, -2.9, 2.2, 0.8], [-2.4, -2.3, 1.9, 0.55], [3., 2.7, 1.5, 0.4]], &|_| 0.)?;
    let root = crate::game_root();
    let file = root.join("assets/creatures/creature_risen_skeleton_bleached.glb");
    let mut dead = hewn::posed((&file, &root), "Death", 2., 1., rgb(206, 200, 186))?;
    finish::old_bone()?.apply_scaled(&mut dead, 1.1)?;
    r.bones.append_translated(&dead, v(0.2, 0.02, -1.5))?;
    tally(r, v(-1., 0., -3.75))?;
    r.m.lamps.push((v(2., 1.3, -1.9), treasure(), 3., 3.6));
    r.m.lamps.push((v(-0.8, 3., 1.), daylight(), 4., 8.));
    r.m.crystal(v(-3.4, 0., 0.2), 0.5, violet())?;
    Ok(())
}

/// Sheets of ice against the wall, and on them how far he got: strokes in fives.
fn tally(r: &mut Room, foot: Vec3) -> EngineResult<()> {
    let Room { m, rng, .. } = r;
    for (i, (x, high)) in [(-0.95, 1.05), (0.1, 1.3), (1.1, 0.9)].into_iter().enumerate() {
        let c = foot + v(x, high - 0.1, 0.05 * i as f32);
        block(&mut m.enamel, c, [X, Y, Z], v(0.5, high, 0.13), 0.05, rng, ice())?;
        m.stops.push((c, v(0.5, high, 0.13)));
        let face = c.z + 0.128;
        let mut stroke = |a: Vec2, b: Vec2| beam(&mut m.stone, v(c.x + a.x, a.y, face), v(c.x + b.x, b.y, face), 0.022, forms::dimmed(slate(), 0.42));
        let rows = ((high * 2. - 0.7) / 0.27) as i32;
        for row in 0..rows {
            for five in 0..3 {
                let (x, y) = (-0.38 + 0.27 * five as f32, 0.45 + 0.27 * row as f32);
                // The last sheet ends in the middle of a line.
                if i == 2 && row == 0 && five == 1 {
                    break;
                }
                for k in 0..4 {
                    let at = x + 0.045 * k as f32;
                    stroke(Vec2::new(at, y), Vec2::new(at + rng.range([-0.012, 0.012]), y + rng.range([0.15, 0.19])))?;
                }
                stroke(Vec2::new(x - 0.025, y + 0.03), Vec2::new(x + 0.165, y + 0.15))?;
            }
        }
    }
    Ok(())
}
