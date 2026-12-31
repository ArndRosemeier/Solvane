//! The body of a mob that waits under the roof (`host_hangs.rs`): it clings there back down, falls
//! the right way up and climbs back later. Threads that glitter hang below it, and give its place
//! away to everybody who looks up. Who has no claws (`ai.json` `hangs.on_a_rope`) hangs from a rope
//! round its waist, the right way up. A fire eater (`hangs.fire_eaters`) hangs by its feet like a
//! bat, and cinders fall from its mouth; `lamps_low.rs` turns the lamps down round it. For some the
//! roof is the floor (`hangs.upside_down`): nothing holds them there. In the open land one hangs
//! head down on a thread that comes from a giant's crown, with what it has caught beside it. Every seat
//! works all of this out for itself from one flag.
use crate::fx::viewer_m;
use engine::ease::smoothstep;
use engine::prelude::*;
use engine::rng::SplitMix64;
use solvane_rules::crew::HangAi;
use solvane_rules::UnitId;

/// Its feet reach so far into the roof's rough face (m).
const GRIP_M: f32 = 0.06;
/// The longest thread ends so high over the floor (m): over everybody's head, and in view.
const ENDS_M: f32 = 2.1;
const THREADS: usize = 4;
/// Threads this near the viewer sway.
const SWAY_M: f32 = 30.;
/// Half as thick as a thread is, and as a drop on it (m).
const THIN_M: f32 = 0.004;
const DROP_M: f32 = 0.013;

/// So far off (m) it hangs over another spot.
const MOVED_M: f32 = 1.5;

/// How high over the floor (m) the feet of whoever hangs from a rope are, and how much of the rope
/// is over its head at the least.
const FEET_M: f32 = 2.9;
const ROPE_M: f32 = 0.7;

/// What holds it up there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Claws,
    Rope,
    Feet,
    Nothing,
    /// A thread from a crown, in the open land.
    Silk,
}

impl By {
    pub fn of(ai: &HangAi, has: impl Fn(&str) -> bool) -> Self {
        if ai.fire_eaters.tags.iter().any(|tag| has(tag)) {
            Self::Feet
        } else if ai.roped(&has) {
            Self::Rope
        } else if ai.upside_down.iter().any(|tag| has(tag)) {
            Self::Nothing
        } else {
            Self::Claws
        }
    }
}

/// Sparks run along the silk, a few at a time.
const LOOK: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let along = m.world_pos.y * 5.0 + m.world_pos.x * 3.0 + m.world_pos.z * 4.0;
    let spark = pow(max(sin(along - m.time * 1.1) * sin(along * 0.37 + m.time * 0.7), 0.0), 9.0);
    o.emission = base.color.rgb * (0.16 + 3.2 * spark);
    return o;
}
"#;

/// Cinders on their way down: of a column of beads one glows after the other, and none for a while.
const CINDERS: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let column = floor(m.uv.x + 0.5);
    let fall = fract(m.uv.y * 0.31 + m.time * (0.5 + 0.09 * column) + column * 0.37);
    let lit = smoothstep(0.93, 0.985, fall) * (1.0 - smoothstep(0.985, 1.0, fall));
    o.color = vec4<f32>(0.02, 0.012, 0.01, base.color.a);
    o.emission = vec3<f32>(1.0, 0.36, 0.08) * (9.0 * lit);
    return o;
}
"#;

/// The looks all threads and cinders of the world share.
#[derive(Default)]
pub struct Threads {
    silk: Option<CustomMaterialId>,
    cinders: Option<CustomMaterialId>,
}

impl Threads {
    fn look(&mut self, world: &mut World, by: By) -> EngineResult<Option<CustomMaterialId>> {
        let (slot, name, code) = match by {
            By::Claws | By::Silk => (&mut self.silk, "roof thread", LOOK),
            By::Feet => (&mut self.cinders, "falling cinders", CINDERS),
            By::Rope | By::Nothing => return Ok(None),
        };
        if slot.is_none() {
            *slot = Some(world.add_material(CustomMaterial::new(name, code))?);
        }
        Ok(*slot)
    }
}

/// Where one body is between its roof and the floor.
#[derive(Default)]
pub struct Hung {
    /// The spot of the floor it hangs over, and the roof there.
    roof: Option<(Vec2, f32)>,
    /// 0 under the roof, 1 on the floor.
    down: Option<f32>,
    silk: Option<(EntityId, Place)>,
    clock: f32,
}

impl Hung {
    /// The place of the body whose feet the host has at `place` on the floor. `(unit, up)`: who it
    /// is, and whether it waits under the roof now; `tall`: its height; `roof`: asked for once.
    #[allow(clippy::too_many_arguments)]
    pub fn pose(&mut self, world: &mut World, threads: &mut Threads, (ai, by): (&HangAi, By), (unit, up): (UnitId, bool), place: Place, tall: f32, dt: f32, roof: impl FnOnce() -> Option<f32>) -> EngineResult<Place> {
        let at = place.position;
        // It has come to another place: what hung over the last one goes.
        if up && self.roof.is_some_and(|(over, _)| over.distance(Vec2::new(at.x, at.z)) > MOVED_M) {
            self.remove(world);
            self.roof = None;
        }
        // (On its way from one place to the next it may have no roof over it at all.)
        if !up && self.roof.is_none() {
            self.down = Some(1.);
            return Ok(place);
        }
        let (over, roof) = match self.roof {
            Some(known) => known,
            None => (Vec2::new(at.x, at.z), roof().ok_or_else(|| EngineError::InvalidValue(format!("whoever hangs at {at} has no roof over it")))?),
        };
        self.roof = Some((over, roof));
        // Whoever joins later finds it where it is.
        let to = if up { 0. } else { 1. };
        let from = self.down.unwrap_or(to);
        let step = dt / if up { ai.climbs_s } else { ai.drops_s };
        let down = from + (to - from).clamp(-step, step);
        self.down = Some(down);
        self.clock += dt;
        if self.silk.is_none() && down < 1. && by != By::Nothing {
            let mesh = match by {
                By::Claws => silk(unit as u64, roof, at.y)?,
                By::Feet => cinders(unit as u64, roof - tall * 0.9 - at.y, tall * 0.9)?,
                By::Rope => rope(roof - feet_on_a_rope(at.y, roof, tall) - tall * 0.56)?,
                By::Silk => larder(unit as u64, roof - at.y)?,
                By::Nothing => return Err(EngineError::InvalidValue("nothing holds it".into())),
            };
            let hangs_at = Place::new(at.x, roof, at.z);
            let silk = world.place(mesh, hangs_at)?;
            world.set_passable(silk, true)?;
            if let Some(look) = threads.look(world, by)? {
                world.set_custom_material(silk, look)?;
            }
            self.silk = Some((silk, hangs_at));
        }
        if by == By::Feet && !up {
            // Its cinders come from it, not from the roof.
            if let Some((cinders, _)) = self.silk.take() {
                world.despawn(cinders);
            }
        }
        if let Some((silk, hangs_at)) = self.silk.filter(|_| by != By::Feet).filter(|_| viewer_m(world, at) < SWAY_M) {
            // The one that lets go sets them swinging.
            let swing = 1.2 + 9. * (down * (1. - down)) * 4.;
            // (A rope hangs still under its load.)
            let swing = match by {
                By::Rope => swing - 1.2,
                // (So long a thread swings far at its end.)
                By::Silk => swing * 0.05,
                _ => swing,
            };
            let (a, b) = ((self.clock * 0.9 + unit as f32).sin(), (self.clock * 1.3 + unit as f32 * 2.).sin());
            world.set_place(silk, hangs_at.with_pitch_deg(a * swing).with_roll_deg(b * swing * 0.7))?;
        }
        Ok(between(by, place, roof, tall, down))
    }

    /// It has no floor under its feet.
    pub fn off_the_floor(&self) -> bool {
        self.down.is_some_and(|d| d < 1.)
    }

    /// The threads go with the body.
    pub fn remove(&mut self, world: &mut World) {
        if let Some((silk, _)) = self.silk.take() {
            world.despawn(silk);
        }
    }
}

/// A body `tall` metres high that stands at `floor`, when it is so far `down` from `roof`. It falls
/// faster and faster, and turns over in the first half if it clung there.
pub fn between(by: By, floor: Place, roof: f32, tall: f32, down: f32) -> Place {
    if down >= 1. {
        return floor;
    }
    if by == By::Rope {
        let (feet, low) = (feet_on_a_rope(floor.position.y, roof, tall), floor.position.y);
        let mut p = floor;
        p.position.y = feet + (low - feet) * down * down;
        return p;
    }
    if by == By::Silk {
        // Head down, back outward; its hind feet hold the thread.
        let turned = 1. - smoothstep(0.1, 0.8, down);
        let mut p = floor.with_pitch_deg(82. * turned);
        p.position.y += (roof - tall - floor.position.y) * (1. - down * down);
        return p;
    }
    let turned = 180. * (1. - smoothstep(0.08, 0.6, down));
    let (up, half) = (floor.position.y, tall * 0.5);
    let middle = (roof + GRIP_M - half) + (up + half - (roof + GRIP_M - half)) * down * down;
    let mut p = floor.with_roll_deg(turned);
    // (It turns about its middle, not about its feet.)
    p.position -= p.to_matrix().transform_vector3(Vec3::Y).normalize() * half;
    p.position.y += middle - up;
    p
}

/// How high the feet are of a body `tall` metres high on a rope between `floor` and `roof`.
fn feet_on_a_rope(floor: f32, roof: f32, tall: f32) -> f32 {
    (floor + FEET_M).min(roof - ROPE_M - tall)
}

/// A rope `long` metres down to a waist, with a loop round that. Its origin is where it hangs from.
fn rope(long: f32) -> EngineResult<Mesh> {
    let hemp = rgb(176, 146, 100);
    let mut m = Mesh::new();
    let knot = Vec3::new(0., 0.12 - long, -0.17);
    rod(&mut m, Vec3::new(0., 0.35, -0.17), knot, 0.018, hemp)?;
    bead(&mut m, knot, 0.055, hemp)?;
    let at = |i: usize| {
        let a = std::f32::consts::TAU * i as f32 / 9.;
        Vec3::new(a.sin() * 0.19, -long, -a.cos() * 0.17)
    };
    for i in 0..9 {
        rod(&mut m, at(i), at(i + 1), 0.018, hemp)?;
    }
    rod(&mut m, knot, at(0), 0.018, hemp)?;
    Ok(m)
}

/// The threads below one of them, of different lengths, with drops on them that catch the light.
/// Its origin is where they hang from.
fn silk(seed: u64, roof: f32, floor: f32) -> EngineResult<Mesh> {
    let mut rng = SplitMix64::new(0x5117 ^ seed);
    let mut within = |lo: f32, hi: f32| rng.range(lo, hi);
    let longest = (roof - floor - ENDS_M).max(1.);
    let mut m = Mesh::new();
    let pale = rgb(214, 230, 244);
    for i in 0..THREADS {
        let round = i as f32 / THREADS as f32 * std::f32::consts::TAU + within(-0.4, 0.4);
        let out = within(0.12, 0.42);
        let (x, z) = (round.sin() * out, round.cos() * out);
        let long = if i == 0 { longest } else { longest * within(0.4, 0.85) };
        let foot = Vec3::new(x + within(-0.06, 0.06), -long, z + within(-0.06, 0.06));
        // (Its upper end is in the rock.)
        let head = Vec3::new(x, 0.35, z);
        rod(&mut m, head, foot, THIN_M, pale)?;
        let mut at = within(0.3, 0.6);
        while at < long {
            bead(&mut m, head.lerp(foot, (at + 0.35) / (long + 0.35)), DROP_M * within(0.6, 1.2), pale)?;
            at += within(0.18, 0.55);
        }
        bead(&mut m, foot, DROP_M * 1.5, pale)?;
    }
    Ok(m)
}

/// How far up a crown's thread goes (m), and how thick one is that has to be seen from afar.
const CROWN_M: f32 = 34.;
const STOUT_M: f32 = 0.011;

/// A thread from a crown down to one that hangs `high` over the ground, and beside it on threads of
/// their own what it has caught, wrapped up. Its origin is where the body hangs.
fn larder(seed: u64, high: f32) -> EngineResult<Mesh> {
    let mut rng = SplitMix64::new(0x1A4D ^ seed);
    let mut within = |lo: f32, hi: f32| rng.range(lo, hi);
    let (pale, wrapped) = (rgb(226, 224, 206), rgb(196, 184, 150));
    let mut m = Mesh::new();
    let mut thread = |m: &mut Mesh, foot: Vec3, up: f32, half: f32| -> EngineResult<()> {
        let head = Vec3::new(foot.x * 0.4, foot.y + up, foot.z * 0.4);
        rod(m, head, foot, half, pale)?;
        let mut at = within(0.4, 1.0);
        while at < up * 0.6 {
            bead(m, foot.lerp(head, at / up), DROP_M * within(1.0, 1.8), pale)?;
            at += within(0.5, 1.6);
        }
        Ok(())
    };
    thread(&mut m, Vec3::ZERO, CROWN_M, STOUT_M)?;
    let mut rng = SplitMix64::new(0x1A4E ^ seed);
    let first = rng.range(0., std::f32::consts::TAU);
    for i in 0..3 {
        let round = first + i as f32 * 2.1 + rng.range(-0.3, 0.3);
        let out = rng.range(1.4, 3.4);
        let long = rng.range(0.32, 0.62);
        // Over everybody's head, and none as low as the one that waits.
        let foot = Vec3::new(round.sin() * out, rng.range(3.6, high.max(4.)) - high, round.cos() * out);
        thread(&mut m, foot + Vec3::Y * long, CROWN_M - rng.range(2., 9.), THIN_M * 1.6)?;
        cocoon(&mut m, foot, long, rng.range(0.13, 0.2), wrapped)?;
    }
    Ok(m)
}

/// Something wrapped in silk, `long` metres each way from its middle and `wide` at its widest.
fn cocoon(m: &mut Mesh, middle: Vec3, long: f32, wide: f32, c: Color) -> EngineResult<()> {
    const ROUND: usize = 9;
    const RINGS: usize = 8;
    let mut rings: Vec<Vec<PointId>> = Vec::new();
    for r in 0..=RINGS {
        let t = r as f32 / RINGS as f32;
        // Fuller below, drawn in where the threads were wound tight.
        let girth = (t * std::f32::consts::PI).sin().max(0.02).powf(0.7) * (1.15 - 0.35 * t) * if r % 2 == 1 { 0.93 } else { 1.0 };
        let y = middle.y + long * (2. * t - 1.);
        let ring = (0..ROUND).map(|i| {
            let a = std::f32::consts::TAU * (i as f32 + 0.5 * (r % 2) as f32) / ROUND as f32;
            dot(m, Vec3::new(middle.x + a.sin() * wide * girth, y, middle.z + a.cos() * wide * girth), c)
        });
        rings.push(ring.collect::<EngineResult<_>>()?);
    }
    for pair in rings.windows(2) {
        for i in 0..ROUND {
            let j = (i + 1) % ROUND;
            m.add_quad(pair[0][i], pair[0][j], pair[1][j], pair[1][i])?;
        }
    }
    Ok(())
}

/// Columns of beads from under a mouth `below` the roof down to the floor, `long` metres:
/// `uv` says to the shader which column a bead is of and how high it is.
fn cinders(seed: u64, long: f32, below: f32) -> EngineResult<Mesh> {
    let mut rng = SplitMix64::new(0xc1de ^ seed);
    let mut m = Mesh::new();
    for column in 0..5 {
        let (x, z) = (rng.range(-0.35, 0.35), rng.range(-0.35, 0.35));
        for i in 0..(long / 0.11) as usize {
            let y = 0.11 * i as f32;
            let r = 0.016 * rng.range(0.6, 1.3);
            let made = bead(&mut m, Vec3::new(x + rng.range(-0.03, 0.03), -below - y, z + rng.range(-0.03, 0.03)), r, rgb(20, 12, 10))?;
            for p in made {
                m.set_point_uv(p, [column as f32, y])?;
            }
        }
    }
    Ok(m)
}

fn rod(m: &mut Mesh, a: Vec3, b: Vec3, half: f32, c: Color) -> EngineResult<()> {
    let corners = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].map(|d| d * half);
    let mut ring = |at: Vec3| -> EngineResult<Vec<PointId>> {
        corners.iter().map(|d| dot(m, at + *d, c)).collect()
    };
    let (top, foot) = (ring(a)?, ring(b)?);
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.add_quad(top[i], top[j], foot[j], foot[i])?;
    }
    Ok(())
}

fn bead(m: &mut Mesh, at: Vec3, half: f32, c: Color) -> EngineResult<Vec<PointId>> {
    let ring: Vec<PointId> = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].iter().map(|d| dot(m, at + *d * half, c)).collect::<EngineResult<_>>()?;
    let (top, foot) = (dot(m, at + Vec3::Y * half * 1.4, c)?, dot(m, at - Vec3::Y * half * 1.4, c)?);
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.add_triangle(top, ring[j], ring[i])?;
        m.add_triangle(foot, ring[i], ring[j])?;
    }
    Ok([ring, vec![top, foot]].concat())
}

fn dot(m: &mut Mesh, at: Vec3, c: Color) -> EngineResult<PointId> {
    let p = m.add_point(at)?;
    m.set_point_color(p, c)?;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_clings_to_the_roof_and_lands_on_its_feet() {
        let floor = Place::new(3., 10., 5.).with_yaw_deg(40.).with_scale(1.5);
        let feet = |p: Place| p.to_matrix().transform_point3(Vec3::ZERO);
        let back = |p: Place| p.to_matrix().transform_point3(Vec3::Y * (1. / 1.5));
        let up = between(By::Claws, floor, 17., 1., 0.);
        assert!((feet(up).y - 17. - GRIP_M).abs() < 0.01 && (back(up).y - 16. - GRIP_M).abs() < 0.01, "{up:?}");
        assert!((feet(up).x - 3.).abs() < 0.01 && (feet(up).z - 5.).abs() < 0.01);
        assert_eq!(feet(between(By::Claws, floor, 17., 1., 1.)), feet(floor));
        let mut last = f32::INFINITY;
        for k in 0..=50 {
            let p = between(By::Claws, floor, 17., 1., k as f32 / 50.);
            let middle = (feet(p) + back(p)) * 0.5;
            assert!(middle.y < last && feet(p).y.min(back(p).y) > 9.99, "{k}: {middle}");
            last = middle.y;
        }
    }

    #[test]
    fn whoever_hangs_from_a_rope_hangs_upright_over_a_head_and_under_the_roof() {
        let floor = Place::new(0., 10., 0.);
        for roof in [14.6, 17., 26.] {
            let up = between(By::Rope, floor, roof, 1.8, 0.);
            assert_eq!((up.roll_degrees, up.pitch_degrees), (0., 0.));
            assert!(up.position.y >= 12. && up.position.y + 1.8 + ROPE_M <= roof + 0.01, "{roof}: {up:?}");
        }
        assert_eq!(between(By::Rope, floor, 17., 1.8, 1.).position, floor.position);
    }

    #[test]
    fn on_silk_it_hangs_head_down_in_the_open_and_its_larder_hangs_over_every_head() {
        let floor = Place::new(4., 10., 1.);
        let up = between(By::Silk, floor, 17., 1., 0.);
        assert!(up.pitch_degrees > 60. && (up.position.y - 16.).abs() < 0.01, "{up:?}");
        assert_eq!(between(By::Silk, floor, 17., 1., 1.).position, floor.position);
        for seed in 0..20 {
            let built = larder(seed, 6.).unwrap().build();
            let (low, high) = built.positions.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p[1]), h.max(p[1])));
            assert!(low + 6. > 2.6 && high > 30., "{seed}: {low} {high}");
        }
    }

    #[test]
    fn the_threads_end_over_a_head_and_begin_in_the_rock() {
        for roof in [4.5, 7., 20.] {
            let built = silk(3, roof, 0.).unwrap().build();
            let (low, high) = built.positions.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p[1]), h.max(p[1])));
            assert!((roof + low - ENDS_M).abs() < 0.1 && high > 0.3, "{roof}: {low} {high}");
        }
    }
}
