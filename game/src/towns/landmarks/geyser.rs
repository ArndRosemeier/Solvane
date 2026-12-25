//! The geyser beside Sulfur Basin: a mound of sinter in steps, pools on the
//! steps, colours that run from white to rust, and a column of water every
//! few minutes. It erupts by the world's clock, so a party sees it together.
use super::machines::{iron, steam, Bench};
use super::{Art, Moment, When};
use crate::dungeon::landmarks::forms::{beam, dimmed, hoop};
use crate::dungeon::landmarks::hewn::{self, Dress};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::noise::{fbm2, noise2, smoothstep};
use solvane_base::flat;
use std::f32::consts::TAU;

/// The vent on the map, and the way from it to the watchers' stand.
const VENT: Vec2 = Vec2::new(3021., -5561.);
const STAND_YAW: f32 = 48.;
const STAND_M: f32 = 15.5;

/// From one eruption to the next, in seconds a player lives.
const PERIOD_S: f64 = 210.;
/// It boils up, plays, and falls back.
const BREW_S: f64 = 14.;
const PLAY_S: f64 = 17.;

/// How far the mound reaches, how high it is, and how high its steps are.
const REACH: f32 = 12.5;
const HIGH: f32 = 2.1;
const STEP: f32 = 0.24;
const THROAT: f32 = 0.85;

fn since(now: Moment) -> f64 {
    now.seconds.rem_euclid(PERIOD_S)
}
fn brewing(now: Moment) -> bool {
    since(now) < BREW_S
}
fn playing(now: Moment) -> bool {
    (BREW_S..BREW_S + PLAY_S).contains(&since(now))
}
/// The strongest part: the column stands at its full height.
fn towering(now: Moment) -> bool {
    (BREW_S + 1.5..BREW_S + PLAY_S - 4.5).contains(&since(now))
}
fn roaring_on(now: Moment) -> bool {
    (BREW_S + 6.5..BREW_S + PLAY_S).contains(&since(now))
}
fn steaming(now: Moment) -> bool {
    since(now) < BREW_S + PLAY_S + 9.
}

/// A pool on the steps: where it lies from the vent, how wide it is.
const POOLS: [(Vec2, f32); 7] = [
    (Vec2::new(2.3, 1.7), 0.95),
    (Vec2::new(4.3, 3.4), 1.35),
    (Vec2::new(1.7, 4.5), 1.05),
    (Vec2::new(6.6, 2.0), 1.1),
    (Vec2::new(4.4, 6.6), 1.5),
    (Vec2::new(-3.6, 2.6), 0.8),
    (Vec2::new(7.7, 5.2), 1.2),
];

/// No plant and no loose stone on the sinter or before the stand.
pub(super) fn clears(p: Vec2) -> bool {
    let d = p - VENT;
    d.length_squared() < 21. * 21. && d.length() < REACH + 4.4
        || (d - stand()).length_squared() < 4.5 * 4.5
}

/// How bare the ground is by the mound (0..1): hot, salted earth where
/// nothing grows, out to a little past its foot.
pub(super) fn scald(p: Vec2) -> f32 {
    let d = p - VENT;
    if d.length_squared() > 21. * 21. {
        return 0.;
    }
    // The edge runs in and out, so the mound lies on no round plate.
    let r = d.length() + noise2(77, d.x * 0.45, d.y * 0.45) * 1.1;
    1. - smoothstep(REACH + 0.4, REACH + 3.2, r)
}

fn stand() -> Vec2 {
    let [x, z] = flat::toward(STAND_YAW);
    Vec2::new(x, z) * STAND_M
}

/// The mound over the bare ground at `d` from the vent, steps, pools and
/// throat worked in, and how far down its colours have run (0 at the vent).
struct Mound;

impl Mound {
    fn smooth(d: Vec2) -> f32 {
        let r = d.length();
        // Water has run further on one side than on the other.
        let r = r
            * (1.
                + 0.2 * noise2(71, d.x * 0.23, d.y * 0.23)
                + 0.05 * noise2(72, d.x * 0.9, d.y * 0.9));
        let cone = HIGH * 0.62 * (-(r / 2.9).powi(2)).exp();
        let skirt = HIGH * 0.38 * (1. - r / REACH).max(0.).powf(1.25);
        cone + skirt
    }

    /// Treads that hold water and risers that hang over a little.
    fn stepped(h: f32) -> f32 {
        let k = (h / STEP).floor();
        let f = h / STEP - k;
        // From the outer lip of a tread inwards it lies flat; then the next riser.
        let rise = ((f - 0.62) / 0.38).clamp(0., 1.);
        let lip = (1. - (f / 0.16).min(1.)) * 0.05;
        (k + engine::ease::s_curve(rise)) * STEP + if k > 0. { lip } else { 0. }
    }

    fn pool_level(i: usize) -> f32 {
        let (c, r) = POOLS[i];
        // As high as the lowest of its rim, so that nothing spills.
        let low = (0..16).map(|k| {
            let (s, co) = (TAU * k as f32 / 16.).sin_cos();
            Self::smooth(c + Vec2::new(co, s) * r * 0.8)
        });
        low.fold(f32::MAX, f32::min) + 0.1
    }

    fn height(d: Vec2) -> f32 {
        let r = d.length();
        let mut h = Self::stepped(Self::smooth(d)) + 0.02 * noise2(73, d.x * 3.1, d.y * 3.1);
        for (i, (c, wide)) in POOLS.into_iter().enumerate() {
            let ragged = wide * (1. + 0.16 * noise2(80 + i as u64, d.x * 1.3, d.y * 1.3));
            let u = d.distance(c) / ragged;
            if u < 1.3 {
                let level = Self::pool_level(i);
                let bowl = if u < 0.82 {
                    level - 0.34 * (1. - (u / 0.82).powi(2)).max(0.) - 0.03
                } else if u < 1. {
                    level + 0.055
                } else {
                    // The rim's outer side runs down into the steps.
                    let t = (u - 1.) / 0.3;
                    (level + 0.055) * (1. - t) + h * t
                };
                h = if u < 1. {
                    bowl
                } else {
                    h.max(bowl.min(h + 0.3))
                };
            }
        }
        // The throat.
        let mouth = THROAT * (1. + 0.12 * noise2(90, d.x * 2., d.y * 2.));
        if r < mouth {
            let t = 1. - r / mouth;
            h -= 2.6 * t.powf(0.55);
        } else if r < mouth + 0.35 {
            h += 0.16 * (1. - (r - mouth) / 0.35);
        }
        h - 0.3 * ((r - (REACH - 1.6)) / 1.6).clamp(0., 1.)
    }

    /// White sinter, then the mats that live in cooling water: yellow, orange, rust.
    fn dye(d: Vec2) -> Color {
        let r = d.length();
        for (c, wide) in POOLS {
            if d.distance(c) < wide * 0.8 {
                return rgb(176, 226, 224);
            }
        }
        if r < THROAT {
            return dimmed(rgb(150, 132, 112), 0.25 + 0.6 * r / THROAT);
        }
        // Runnels carry the colours outwards in tongues.
        let a = d.y.atan2(d.x);
        let tongue =
            noise2(74, a.cos() * 3.4, a.sin() * 3.4) + 0.5 * noise2(75, d.x * 0.7, d.y * 0.7);
        let t = (r / REACH + 0.26 * tongue).clamp(0., 1.);
        let bands = [
            (0., rgb(252, 246, 234)),
            (0.36, rgb(250, 238, 212)),
            (0.5, rgb(238, 210, 142)),
            (0.64, rgb(208, 146, 78)),
            (0.8, rgb(150, 90, 62)),
            (1., rgb(120, 104, 92)),
        ];
        let k = bands
            .iter()
            .rposition(|b| b.0 <= t)
            .unwrap_or(0)
            .min(bands.len() - 2);
        let (a, b) = (bands[k], bands[k + 1]);
        let dye = a.1.lerp(b.1, (t - a.0) / (b.0 - a.0));
        dimmed(
            dye,
            0.86 + 0.14 * fbm2(76, d.x * 2.2, d.y * 2.2, 3).abs().min(1.),
        )
    }
}

pub(super) fn build(land: &Continent, art: &mut Art) -> EngineResult<()> {
    raise(art, VENT, |x, z| land.drawn_height(x, z))
}

/// The geyser with its vent at `vent`, on ground as high as `ground` says.
pub(super) fn raise(
    art: &mut Art,
    vent: Vec2,
    ground: impl Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let foot = ground(vent.x, vent.y);
    let at = Place::new(vent.x, foot, vent.y);
    // The ground under the mound, evened out towards the vent so its steps are level.
    let bed = |d: Vec2| {
        let own = ground(vent.x + d.x, vent.y + d.y) - foot;
        own * ((d.length() - 5.) / (REACH - 6.)).clamp(0., 1.)
    };
    sinter(art, at, &bed)?;
    pools(art, at, &bed)?;
    water(art, at);
    let mut b = Bench::new(0x6E_7532);
    let p = stand();
    let level = ground(vent.x + p.x, vent.y + p.y) - foot;
    watchers(art, &mut b, at, Vec3::new(p.x, level, p.y))?;
    b.publish(art, at, "megalith_wall", 1.8)
}

fn sinter(art: &mut Art, at: Place, bed: &impl Fn(Vec2) -> f32) -> EngineResult<()> {
    let sectors = 180;
    let mut radii = vec![0.02_f32];
    while *radii.last().unwrap_or(&REACH) < REACH {
        let r = *radii.last().unwrap_or(&REACH);
        radii.push(r + 0.075 + 0.007 * r);
    }
    let mut m = Mesh::new();
    let mut rows = vec![];
    for &r in &radii {
        let mut row = Vec::with_capacity(sectors);
        for i in 0..sectors {
            let (s, c) = (TAU * i as f32 / sectors as f32).sin_cos();
            let d = Vec2::new(c, s) * r;
            let id = m.add_point(Vec3::new(d.x, bed(d) + Mound::height(d), d.y))?;
            m.set_point_color(id, Mound::dye(d))?;
            row.push(id);
        }
        rows.push(row);
    }
    for pair in rows.windows(2) {
        for i in 0..sectors {
            let j = (i + 1) % sectors;
            m.add_quad(pair[0][i], pair[0][j], pair[1][j], pair[1][i])?;
        }
    }
    hewn::stone_of("alkali_crust", 2.6, &mut m)?;
    // No snow lies on hot stone.
    m.set_sheds_snow(true);
    art.add(m, at);
    // One walks up the mound over rounds of its own height; the vent is shut off.
    for (r, h) in [(7.5, 0.42), (5.2, 0.72), (3.4, 1.05), (2.2, 1.5)] {
        for k in 0..4 {
            let pose = Place::new(at.position.x, at.position.y + h * 0.5 - 0.5, at.position.z)
                .with_yaw_deg(k as f32 * 45.);
            art.solid(pose, Vec3::new(r * 0.92, h * 0.5 + 0.5, r * 0.38));
        }
    }
    art.solid(
        Place {
            position: at.position + Vec3::Y * 2.,
            ..at
        },
        Vec3::new(0.95, 1.4, 0.95),
    );
    Ok(())
}

fn pools(art: &mut Art, at: Place, bed: &impl Fn(Vec2) -> f32) -> EngineResult<()> {
    let mut still = Vec::new();
    for (i, (c, r)) in POOLS.into_iter().enumerate() {
        const CELL: f32 = 0.12;
        let reach = (r * 1.3 / CELL).ceil() * CELL;
        let middle = Vec2::new(at.position.x + c.x, at.position.z + c.y);
        let level = at.position.y + bed(c) + Mound::pool_level(i);
        let floor = |x: f32, z: f32| {
            let d = Vec2::new(x - at.position.x, z - at.position.z);
            (d.distance(c) < r * 1.2).then(|| at.position.y + bed(d) + Mound::height(d))
        };
        still.push(StillWater::fill(
            level,
            middle - Vec2::splat(reach),
            middle + Vec2::splat(reach),
            CELL,
            floor,
        )?);
        if i % 3 == 0 {
            art.steam
                .push(at.position + Vec3::new(c.x, bed(c) + Mound::pool_level(i), c.y));
        }
    }
    art.spring(Mesh::new(), at, Vec::new(), still);
    Ok(())
}

/// How white torn water is by the light that comes through it. The other half of
/// every jet is its body, a little blue, lit from the sun's side alone: together
/// they stay white against the sun and yet have a bright and a shaded side.
const THROUGH: f32 = 1.7;
const BODY: f32 = 1.35;

/// A jet of torn water: `up` metres a second, `wide` how far it feathers out.
fn jet(
    vent: Vec3,
    up: f32,
    wide: f32,
    rate: f32,
    life: f32,
    [r, g, b]: [u8; 3],
) -> ParticleEmitter {
    ParticleEmitter::new(vent)
        .with_silhouette(ParticleSilhouette::Puff)
        .with_blend(ParticleBlend::Alpha)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(0.34, 0.2, 0.34))
        .with_velocity(Vec3::Y * up)
        .with_velocity_jitter(Vec3::new(wide, up * 0.22, wide))
        .with_acceleration(Vec3::new(0.35, -9.81, 0.15))
        .with_velocity_stretch(0.12)
        .with_lifetime(life)
        .with_size(0.2)
        .with_size_variation(0.9)
        .with_size_over_life(SizeOverLife::Expand)
        .with_color(rgba(r, g, b, 235))
        .with_secondary_color(rgba(r, g, b, 120))
        .with_lighting(0.)
        .with_rate(rate)
        .with_turbulence(1.6)
        .with_drag(0.04)
        .with_seed(up as u32 * 10 + r as u32)
}

/// Single drops, bright against the steam, that draw threads as they fly.
fn drops(vent: Vec3, up: f32, wide: f32, rate: f32, life: f32) -> ParticleEmitter {
    ParticleEmitter::new(vent + Vec3::Y * 0.5)
        .with_silhouette(ParticleSilhouette::SparkStreak)
        .with_blend(ParticleBlend::Alpha)
        .with_velocity(Vec3::Y * up)
        .with_velocity_jitter(Vec3::new(wide, up * 0.28, wide))
        .with_acceleration(Vec3::Y * -9.81)
        .with_velocity_stretch(0.05)
        .with_lifetime(life)
        .with_size(0.11)
        .with_size_variation(0.7)
        .with_color(rgba(248, 252, 255, 230))
        .with_secondary_color(rgba(226, 238, 250, 150))
        .with_lighting(0.)
        .with_rate(rate)
        .with_seed((up * 7. + wide) as u32)
}

/// Boiling up, the column in storeys, the drops that fall back round it, and the steam that leaves it.
fn water(art: &mut Art, at: Place) {
    let vent = at.position + Vec3::Y * (HIGH - 0.4);
    for (up, wide, rate, life, when) in [
        (5.2, 0.9, 150., 1.1, brewing as When),
        (9., 2.4, 240., 1.8, playing),
        (14., 1.9, 340., 2.6, playing),
        (19., 1.8, 400., 3.3, towering),
        (24., 1.9, 420., 3.9, towering),
    ] {
        art.spray_when(jet(vent, up, wide, rate, life, [255; 3]), THROUGH, when);
        let body = jet(vent, up, wide, rate, life, [186, 207, 228]);
        art.emitter_when(body.with_emissive_intensity(BODY).with_lighting(1.), when);
    }
    art.spray_when(drops(vent, 6., 1.4, 60., 1.4), THROUGH, brewing);
    art.spray_when(drops(vent, 15., 2.6, 420., 3.2), THROUGH, playing);
    art.spray_when(drops(vent, 22., 3.4, 520., 4.2), THROUGH, towering);
    // Steam: a little always; great clouds only where the wind has taken them off the water.
    let cloud = |off: Vec3, size: f32, up: Vec3, life: f32, rate: f32, thick: u8| {
        steam(vent + off, size, up)
            .with_spread(Vec3::splat(size * 0.5))
            .with_lifetime(life)
            .with_rate(rate)
            .with_color(rgba(255, 255, 255, thick))
            .with_secondary_color(rgba(255, 255, 255, 0))
            .with_lighting(0.3)
    };
    art.emitter(cloud(
        Vec3::ZERO,
        0.7,
        Vec3::new(0.3, 1.1, 0.2),
        2.4,
        6.,
        80,
    ));
    art.spray_when(
        cloud(Vec3::Y * 0.5, 1.1, Vec3::new(1.4, 1.6, 0.7), 4., 6., 90),
        1.4,
        steaming,
    );
    for (y, size) in [(6., 1.9), (12., 2.6), (18., 3.3)] {
        let off = Vec3::new(1.2, y, 0.6);
        art.spray_when(
            cloud(off, size, Vec3::new(3.4, 1.4, 1.7), 7., 8., 125),
            1.4,
            towering,
        );
    }
    // The roar of one take is shorter than the column stands.
    art.strike("geyser", vent, playing);
    art.strike("geyser", vent, roaring_on);
}

/// A timber stand with a rail for those who watch, and the giants' stone
/// with the picture of what happens to those who do not.
fn watchers(art: &mut Art, b: &mut Bench, at: Place, p: Vec3) -> EngineResult<()> {
    let [ox, oz] = flat::toward(STAND_YAW);
    let out = Vec3::new(ox, 0., oz);
    let side = Vec3::Y.cross(out);
    let on = |x: f32, y: f32, z: f32| p + side * x + Vec3::Y * y + out * z;
    let grey = rgb(206, 194, 178);
    let (wide, long, floor) = (2.6, 1.7, 0.42);
    // Boards on bearers on short posts.
    let n = 15;
    for i in 0..n {
        let x = -wide + 2. * wide * (i as f32 + 0.5) / n as f32;
        let sag = b.rng.range([-0.008, 0.008]);
        let half = Vec3::new(
            wide / n as f32 - 0.008,
            0.028,
            long + b.rng.range([-0.02, 0.06]),
        );
        let shade = b.rng.range([0.72, 1.]);
        hewn::block(
            &mut b.oak,
            on(x, floor + sag, 0.),
            [side, Vec3::Y, out],
            half,
            dimmed(grey, shade),
            Dress {
                chip_m: 0.015,
                worn: 0.5,
            },
            &mut b.rng,
        )?;
    }
    for z in [-1.25, 1.25] {
        b.timber(
            on(-wide - 0.1, floor - 0.1, z),
            on(wide + 0.1, floor - 0.1, z),
            0.15,
            dimmed(grey, 0.7),
        )?;
        for x in [-2.3, 0., 2.3] {
            b.timber(
                on(x, -0.9, z),
                on(x, floor - 0.12, z),
                0.2,
                dimmed(grey, 0.66),
            )?;
        }
    }
    let q = at.position + on(0., floor * 0.5 - 0.3, 0.);
    art.solid(
        Place::new(q.x, q.y, q.z).with_yaw_deg(STAND_YAW),
        Vec3::new(wide, floor * 0.5 + 0.328, long),
    );
    // The rail on the side of the vent and round both ends.
    let posts = [
        (-wide + 0.1, long - 0.15),
        (-wide + 0.1, -long + 0.1),
        (-0.9, -long + 0.1),
        (0.9, -long + 0.1),
        (wide - 0.1, -long + 0.1),
        (wide - 0.1, long - 0.15),
    ];
    for (x, z) in posts {
        b.timber(
            on(x, floor - 0.05, z),
            on(x, floor + 1.12, z),
            0.15,
            dimmed(grey, 0.8),
        )?;
        hoop(
            &mut b.coal,
            on(x, floor + 1., z),
            side,
            out,
            0.095,
            0.03,
            rgb(176, 148, 104),
        )?;
    }
    for pair in posts.windows(2) {
        let ((x0, z0), (x1, z1)) = (pair[0], pair[1]);
        for y in [0.55, 1.02] {
            b.timber(
                on(x0, floor + y, z0),
                on(x1, floor + y, z1),
                0.1,
                dimmed(grey, 0.92),
            )?;
        }
        let q = at.position + (on(x0, floor + 0.6, z0) + on(x1, floor + 0.6, z1)) * 0.5;
        let half = Vec3::new(
            (x1 - x0).abs() * 0.5 + 0.06,
            0.6,
            (z1 - z0).abs() * 0.5 + 0.06,
        );
        art.solid(Place::new(q.x, q.y, q.z).with_yaw_deg(STAND_YAW), half);
    }
    // A step up at the open side.
    hewn::block(
        &mut b.stone,
        on(0., 0.08, long + 0.35),
        [side, Vec3::Y, out],
        Vec3::new(0.7, 0.2, 0.28),
        rgb(206, 204, 200),
        Dress {
            chip_m: 0.05,
            worn: 0.8,
        },
        &mut b.rng,
    )?;
    warning(art, b, at, on(-wide - 1.7, 0., 0.3), out)
}

/// A slab as high as a man's chest: a mound, three jets, and somebody in the air.
fn warning(art: &mut Art, b: &mut Bench, at: Place, foot: Vec3, out: Vec3) -> EngineResult<()> {
    let up = (Vec3::Y + out * 0.07).normalize();
    let side = Vec3::Y.cross(out);
    let front = side.cross(up);
    let middle = foot + up * 0.72;
    let half = Vec3::new(0.62, 1.05, 0.2);
    hewn::block(
        &mut b.stone,
        middle,
        [side, up, front],
        half,
        rgb(188, 190, 194),
        Dress {
            chip_m: 0.14,
            worn: 0.95,
        },
        &mut b.rng,
    )?;
    let q = at.position + middle;
    art.solid(
        Place::new(q.x, q.y, q.z).with_yaw_deg(flat::yaw_to(Vec3::ZERO, out)),
        half + Vec3::new(0., 0., 0.06),
    );
    let on = |x: f32, y: f32| middle + front * (half.z + 0.004) + side * x + up * y;
    let mut line = |pts: &[(f32, f32)]| -> EngineResult<()> {
        for w in pts.windows(2) {
            beam(
                &mut b.alloy,
                on(w[0].0, w[0].1),
                on(w[1].0, w[1].1),
                0.036,
                rgb(255, 206, 120),
            )?;
        }
        Ok(())
    };
    line(&[
        (-0.42, -0.2),
        (-0.16, 0.),
        (-0.08, -0.06),
        (0.08, -0.06),
        (0.16, 0.),
        (0.42, -0.2),
    ])?;
    line(&[(0., 0.), (0., 0.36)])?;
    line(&[(-0.06, 0.), (-0.12, 0.28), (-0.26, 0.34), (-0.32, 0.22)])?;
    line(&[(0.06, 0.), (0.12, 0.28), (0.26, 0.34), (0.32, 0.22)])?;
    // Whoever stood there: head down, arms wide.
    line(&[(-0.14, 0.62), (0., 0.55), (0.14, 0.62)])?;
    line(&[(0., 0.5), (0., 0.7)])?;
    line(&[(-0.1, 0.82), (0., 0.7), (0.1, 0.82)])?;
    let head = on(0., 0.46);
    hoop(
        &mut b.alloy,
        head,
        side,
        up,
        0.045,
        0.024,
        rgb(255, 206, 120),
    )?;
    beam(&mut b.coal, on(-0.5, -0.36), on(0.5, -0.36), 0.03, iron())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Boiling, column and steam follow each other, and it rests far longer than it plays.
    #[test]
    fn it_boils_then_plays_then_rests() {
        let at = |seconds| Moment {
            hours: 12.,
            seconds,
            ..Moment::default()
        };
        assert!(brewing(at(3.)) && !playing(at(3.)));
        assert!(playing(at(15.)) && !towering(at(14.5)) && towering(at(20.)));
        assert!(steaming(at(38.)) && !playing(at(38.)));
        let playing_s = (0..PERIOD_S as u32)
            .filter(|s| playing(at(f64::from(*s))))
            .count();
        assert_eq!(playing_s, 17);
        assert!(playing(at(PERIOD_S * 7. + 20.)));
    }

    /// Every pool holds its water: its rim is over its level all the way round, its bed under it.
    #[test]
    fn every_pool_is_held_by_its_rim() {
        for (i, (c, r)) in POOLS.into_iter().enumerate() {
            let level = Mound::pool_level(i);
            assert!(Mound::height(c) < level - 0.2, "pool {i} is shallow");
            for k in 0..32 {
                let (s, co) = (TAU * k as f32 / 32.).sin_cos();
                let rim =
                    (30..63).map(|t| Mound::height(c + Vec2::new(co, s) * r * t as f32 / 50.));
                assert!(
                    rim.fold(f32::MIN, f32::max) > level + 0.02,
                    "pool {i} spills at {k}"
                );
            }
        }
    }
}
