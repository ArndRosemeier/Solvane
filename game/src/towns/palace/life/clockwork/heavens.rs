//! The rings that turn over the crown and the sun that swings in the sun stair.
use super::*;

pub(super) const RINGS: usize = 5;
/// The crown's floor from the rotunda's (`thirteenth_hour.json`), and how high
/// over it the rings have their middle.
const CROWN: Vec3 = Vec3::new(0., 112., 0.);
const OVER_M: f32 = 8.46 + 25.;
/// Each ring's radius, how its plane lies, the axis in that plane it turns
/// round, seconds a turn, and seconds a round of the light it carries.
const RING: [(f32, Vec3, Vec3, f64, f64); RINGS] = [
    (17.4, Vec3::X, Vec3::Y, 89., 47.),
    (15.5, Vec3::Y, Vec3::X, -55., -61.),
    (13.6, Vec3::Z, Vec3::new(0.6, 0.8, 0.), 34., 29.),
    (11.7, Vec3::Y, Vec3::Z, -21., 37.),
    (9.8, Vec3::X, Vec3::new(0., 0.8, 0.6), 13., -23.),
];

fn turn(seconds: f64, period: f64) -> f32 {
    ((seconds / period).rem_euclid(1.) * std::f64::consts::TAU) as f32
}

/// A closed ring round Y.
fn ring_of(m: &mut Mesh, r: f32, gauge: f32) -> EngineResult<()> {
    let n = 72;
    let path: Vec<_> = (0..=n).map(|i| (Quat::from_rotation_y(TAU * i as f32 / n as f32) * X * r, gauge)).collect();
    rib(m, &path, gold())
}

/// The mast with the lamp in the middle, then the rings. Returns the first ring.
pub(super) fn orrery(cast: &mut Cast, crown: Vec3) -> EngineResult<usize> {
    let c = crown + Y * OVER_M;
    let mut mast = Piece::default();
    rib(&mut mast.metal, &[(-Y * 18.6, 0.5), (-Y * 17., 0.34), (Y * 19., 0.3), (Y * 24., 0.05)], gold())?;
    mast.glow.append_translated(&Mesh::ball(Vec3::ZERO, 2.38, light())?, Vec3::ZERO)?;
    for up in [-2.6, 2.6] {
        rib(&mut mast.metal, &[(Y * (up - 0.35), 0.35), (Y * up, 0.9), (Y * (up + 0.35), 0.35)], gold())?;
    }
    cast.add(mast.join(0.72)?, at(c));
    let mut first = None;
    for (k, &(r, ..)) in RING.iter().enumerate() {
        let mut m = Piece::default();
        for s in [-1., 1.] {
            ring_of(&mut m.metal, r + s * 0.36, 0.2)?;
        }
        for i in 0..26 {
            let v = Quat::from_rotation_y(TAU * i as f32 / 26.) * X;
            // Every other tie sticks out like a tooth, so that one sees it turn.
            let end = if i % 2 == 0 { 0.62 } else { 0.4 };
            rib(&mut m.metal, &[(v * (r - end), 0.12), (v * (r + end), 0.12)], gold())?;
        }
        for (n, size) in [(0, 0.86), (3, 0.5), (4, 0.34)] {
            let p = Quat::from_rotation_y(TAU * n as f32 / 7.) * X * r;
            m.glow.append_translated(&Mesh::ball(p, size, light())?, Vec3::ZERO)?;
        }
        let id = cast.add(m.join(0.72)?, ring(k, crown - CROWN, 0.));
        first.get_or_insert(id);
    }
    Ok(first.expect("there are rings"))
}

pub(super) fn ring(k: usize, origin: Vec3, seconds: f64) -> Place {
    let (_, normal, axis, period, round) = RING[k];
    let q = Quat::from_axis_angle(axis, turn(seconds, period)) * Quat::from_rotation_arc(Y, normal) * Quat::from_rotation_y(turn(seconds, round));
    at(origin + CROWN + Y * OVER_M).with_rotation(q)
}

/// A rod of 44 m swings in 13 s, all by itself.
pub(super) const SWING_S: f64 = 13.;
const ROD_M: f32 = 44.;
const REACH: f32 = 0.235;
/// In the middle of the sun stair, over its highest landing.
const HEAD: Vec3 = Vec3::new(-25., 71., -102.);
/// It swings from the landing at the fork towards the one across.
fn aside() -> Vec3 {
    Vec3::new(-1., 0., 1.).normalize()
}
/// Its trail: width and brightness of each line, and seconds between its
/// points. The broad ones end first, so that it runs out to a point.
pub(super) const TRAIL: [(f32, f32, f64); 3] = [(2.4, 0.04, 0.05), (1.2, 0.07, 0.09), (0.35, 0.14, 0.14)];
pub(super) const TRAIL_POINTS: usize = 12;

fn lean(seconds: f64) -> f32 {
    REACH * turn(seconds, SWING_S).sin()
}

/// The middle of the sun at its end, from the rotunda.
pub(super) fn bob(seconds: f64) -> Vec3 {
    let (s, c) = lean(seconds).sin_cos();
    HEAD + (aside() * s - Y * c) * ROD_M
}

pub(super) fn hang(origin: Vec3, seconds: f64) -> Place {
    // Its own X lies along the swing.
    let q = Quat::from_axis_angle(Z, lean(seconds));
    at(origin + HEAD).with_rotation(Quat::from_rotation_arc(X, aside()) * q)
}

/// The yoke it hangs from, and itself. Returns its number.
pub(super) fn pendulum(cast: &mut Cast, origin: Vec3) -> EngineResult<usize> {
    let mut yoke = Mesh::new();
    // Two arms reach in from the glass wall north of the stair.
    let wall = Vec3::new(0., 0., -28.);
    for s in [-1., 1.] {
        let u = X * s * 1.52;
        let arm = bend(wall + u - Y * 11., wall + u, u - Z * 0.4, 13);
        rib(&mut yoke, &tapered(&arm, 0.08, 0.42), rgb(34, 45, 70))?;
        rib(&mut yoke, &[(u + Y * 0.42 - Z * 0.4, 0.2), (u + Y * 0.42 - Z * 9., 0.2)], gold())?;
    }
    rib(&mut yoke, &[(-X * 2.1, 0.12), (-X * 1.9, 0.3), (X * 1.9, 0.3), (X * 2.1, 0.12)], gold())?;
    yoke.set_surface_material(SurfaceMaterial { metallic: 0.6, roughness: 0.25, ..Default::default() });
    cast.add(yoke.prepare(), at(origin + HEAD));

    let mut sun = Piece::default();
    let c = -Y * ROD_M;
    rib(&mut sun.metal, &[(Y * 1.1, 0.1), (Y * 0.5, 0.42), (-Y * 0.6, 0.42), (-Y * 1.4, 0.2), (c + Y * 7., 0.17), (c + Y * 5.4, 0.42), (c + Y * 3.6, 0.3)], gold())?;
    sun.glow.append_translated(&Mesh::ball(c, 2., light())?, Vec3::ZERO)?;
    // Its rays lie in the plane it swings in, long ones between short ones.
    for i in 0..26 {
        let v = Quat::from_rotation_z(TAU * i as f32 / 26.) * -Y;
        let (long, wide) = if i % 2 == 0 { (6.4, 0.34) } else { (4.5, 0.22) };
        rib(&mut sun.metal, &[(c + v * 2.75, wide * 0.6), (c + v * 3.5, wide), (c + v * long, 0.03)], gold())?;
    }
    for (r, gauge) in [(2.72, 0.24), (3.4, 0.13)] {
        let ring: Vec<_> = (0..=48).map(|i| (c + Quat::from_rotation_z(TAU * i as f32 / 48.) * X * r, gauge)).collect();
        rib(&mut sun.metal, &ring, gold())?;
    }
    // A cage across, or it would be a line from the side.
    for k in 0..3 {
        let q = Quat::from_rotation_y(TAU * (k as f32 * 2. + 1.) / 12.);
        let ring: Vec<_> = (0..=40).map(|i| (c + q * (Quat::from_rotation_z(TAU * i as f32 / 40.) * X * 2.5), 0.09)).collect();
        rib(&mut sun.metal, &ring, gold())?;
    }
    Ok(cast.add(sun.join(0.72)?, hang(origin, 0.)))
}

/// The wheel over the pendulum lets a tooth go at the end of every swing.
pub(super) fn escaped(seconds: f64) -> f64 {
    let beat = SWING_S * 0.5;
    let t = seconds / beat + 0.5;
    t.floor() + f64::from(solvane_base::ease::ease((t.fract() * 14.) as f32))
}

pub(super) fn escapement() -> Vec3 {
    HEAD - Z * 5.2
}
