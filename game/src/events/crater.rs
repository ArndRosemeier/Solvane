//! What lies in a fallen star's crater: its splinters standing in a cracked
//! shell of dark crust, cracks of light in the ground, and round the rim
//! the slabs and clods the blow broke out of the land.
use crate::dungeon::landmarks::hewn::{block, splinter, stone_of, SPLIT};
use engine::mesh::PreparedMesh;
use engine::particles::{ParticleBlend, ParticleShape, ParticleSilhouette, SizeOverLife};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::noise::Rng;
use solvane_base::crater::Crater;

/// Slabs of the rim, and small broken stuff from the rim outwards.
const SLABS: usize = 44;
const CLODS: usize = 90;
const CRUMBS: usize = 420;

/// The meshes, in metres from the crater's floor under its middle: with
/// each, whether it stops walkers and whether it is lit by the star.
pub struct Made {
    /// Where that point is in the world.
    pub foot: Vec3,
    pub parts: Vec<(PreparedMesh, bool, bool)>,
}

/// The axes of a piece whose own y leans `lean` radians from the upright
/// towards the heading `yaw`, turned about itself by `spin`.
fn leaning(yaw: f32, lean: f32, spin: f32) -> [Vec3; 3] {
    let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(lean) * Quat::from_rotation_y(spin);
    [Vec3::X, Vec3::Y, Vec3::Z].map(|a| q * a)
}

pub fn build(land: &Continent, crater: &Crater) -> EngineResult<Made> {
    let mut rng = Rng::new(u64::from(crater.seed) ^ 0xC7A7E7);
    let [x, z] = crater.at;
    let floor = land.drawn_height(x, z);
    let ground = |p: Vec3| land.drawn_height(x + p.x, z + p.z) - floor;
    // A point `out` radii from the middle towards `yaw` (radians), on the ground.
    let on = |yaw: f32, out: f32| {
        let p = Vec3::new(yaw.sin(), 0.0, yaw.cos()) * out * crater.radius_m;
        p.with_y(ground(p))
    };
    let turn = |rng: &mut Rng| rng.range([0.0, std::f32::consts::TAU]);

    let star = star(&mut rng)?;

    // The crust it wore: broken plates that fell off it and lie about.
    let mut crust = Mesh::new();
    for _ in 0..15 {
        let yaw = turn(&mut rng);
        let out = rng.range([0.7, 2.6]);
        let foot = Vec3::new(yaw.sin(), 0.0, yaw.cos()) * out;
        let half = Vec3::new(
            rng.range([0.14, 0.5]),
            rng.range([0.16, 0.55]),
            rng.range([0.05, 0.12]),
        );
        let lean = rng.range([0.8, 1.5]);
        let foot = foot.with_y(ground(foot) + half.y * lean.cos() * 0.5 + half.z * 0.4);
        let shade = rgb(58, 54, 60).lerp(rgb(104, 98, 104), rng.f32());
        block(
            &mut crust,
            foot,
            leaning(yaw, lean, rng.range([-0.6, 0.6])),
            half,
            shade,
            SPLIT,
            &mut rng,
        )?;
    }
    stone_of("basalt_face", 1.6, &mut crust)?;

    // Slabs of the bedrock, snapped and tipped outwards round the rim.
    let mut slabs = Mesh::new();
    for i in 0..SLABS {
        let yaw = (i as f32 + rng.range([-0.4, 0.4])) * std::f32::consts::TAU / SLABS as f32;
        // Most are small; a few big ones break the line of the rim.
        let big = rng.f32().powi(3);
        let half = Vec3::new(
            0.22 + 0.85 * big,
            0.2 + 0.7 * big,
            rng.range([0.06, 0.12]) + 0.1 * big,
        ) * Vec3::new(rng.range([0.7, 1.4]), rng.range([0.7, 1.4]), 1.0);
        let foot = on(yaw, rng.range([0.84, 1.3]));
        let lean = rng.range([0.7, 1.45]);
        let shade = rgb(120, 112, 104).lerp(rgb(186, 178, 168), rng.f32());
        let at = foot + Vec3::Y * (half.y * lean.cos() * rng.range([0.15, 0.6]));
        block(
            &mut slabs,
            at,
            leaning(yaw, lean, rng.range([-0.5, 0.5])),
            half,
            shade,
            SPLIT,
            &mut rng,
        )?;
    }
    stone_of("split_granite", 2.0, &mut slabs)?;

    // Clods of earth, and crumbs thrown out along the rays.
    let mut clods = Mesh::new();
    for i in 0..CLODS + CRUMBS {
        let big = i < CLODS;
        let yaw = turn(&mut rng);
        let out = if big {
            rng.range([0.8, 1.6])
        } else {
            0.5 + 2.4 * rng.f32() * rng.f32() + rng.f32() * 0.5
        };
        let s = if big {
            rng.range([0.18, 0.46])
        } else {
            rng.range([0.035, 0.14])
        };
        let half = Vec3::new(
            s * rng.range([0.7, 1.4]),
            s * rng.range([0.5, 0.9]),
            s * rng.range([0.6, 1.2]),
        );
        let shade = rgb(62, 47, 36).lerp(rgb(118, 100, 82), rng.f32());
        let at = on(yaw, out) + Vec3::Y * half.y * 0.45;
        block(
            &mut clods,
            at,
            leaning(turn(&mut rng), rng.range([0.0, 0.5]), 0.0),
            half,
            shade,
            SPLIT,
            &mut rng,
        )?;
    }
    stone_of("trodden_earth", 1.2, &mut clods)?;

    let mut parts = vec![
        (star.prepare(), true, true),
        (crust.prepare(), true, false),
        (slabs.prepare(), true, false),
        (clods.prepare(), false, false),
    ];
    let cracks = cracks(crater, &ground, &mut rng)?;
    if cracks.face_count() > 0 {
        parts.push((cracks.prepare(), false, true));
    }
    Ok(Made {
        foot: Vec3::new(x, floor, z),
        parts,
    })
}

/// The star itself: one leaning blade of crystal with a flank like a saw,
/// higher than the rim, in a ring of its own shards. Lengths in metres.
fn star(rng: &mut Rng) -> EngineResult<Mesh> {
    const LONG: f32 = 6.4;
    let mut m = Mesh::new();
    let shades = [rgb(34, 84, 176), rgb(176, 214, 250)];
    let (yaw, lean) = (rng.range([0.0, std::f32::consts::TAU]), 0.34);
    let body = leaning(yaw, lean, 0.4);
    let foot = Vec3::Y * -0.7 - body[1].with_y(0.0) * 1.2;
    splinter(&mut m, foot, body, (LONG, 1.45), shades, rng)?;
    // Its teeth: they grow out of the blade, all the way up, ever smaller.
    for i in 0..26 {
        let up = 0.1 + 0.72 * (i as f32 + rng.f32()) / 26.0;
        let round = yaw + rng.range([-2.4, 2.4]);
        let size = (1.0 - up) * rng.range([0.75, 1.15]);
        let out = Vec3::new(round.sin(), 0.0, round.cos());
        let at = foot + body[1] * (LONG * up) + out * 0.26 * (1.0 - up);
        // Along the blade, splayed a little away from it.
        let splay = Quat::from_axis_angle(Vec3::Y.cross(out).normalize(), rng.range([0.12, 0.5]));
        splinter(
            &mut m,
            at,
            body.map(|a| splay * a),
            (0.5 + 1.9 * size, 0.14 + 0.54 * size),
            shades,
            rng,
        )?;
    }
    for i in 0..13 {
        let yaw = i as f32 * 0.483 + rng.range([-0.2, 0.2]);
        let foot = Vec3::new(yaw.sin(), 0.0, yaw.cos()) * rng.range([0.5, 1.5]) - Vec3::Y * 0.12;
        let size = (rng.range([0.25, 1.1]), rng.range([0.1, 0.34]));
        splinter(
            &mut m,
            foot,
            leaning(yaw, rng.range([0.3, 1.2]), 0.0),
            size,
            shades,
            rng,
        )?;
    }
    Ok(m)
}

/// A crack still to be drawn: from where, its heading, how long and wide,
/// and how often it has forked.
struct Crack {
    from: Vec3,
    yaw: f32,
    long: f32,
    wide: f32,
    forks: u32,
}

/// Light in the cracks of the bowl, running out from under the star in
/// sharp turns, thinner the farther it gets.
fn cracks(crater: &Crater, ground: &dyn Fn(Vec3) -> f32, rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut todo: Vec<Crack> = (0..9)
        .map(|i| {
            let yaw = (i as f32 + rng.range([-0.35, 0.35])) * std::f32::consts::TAU / 9.0;
            let from = Vec3::new(yaw.sin(), 0.0, yaw.cos()) * rng.range([0.6, 1.6]);
            let long = crater.radius_m * rng.range([0.25, 0.6]);
            Crack {
                from,
                yaw,
                long,
                wide: rng.range([0.05, 0.1]),
                forks: 0,
            }
        })
        .collect();
    let lift = |p: Vec3| p.with_y(ground(p) + 0.035);
    while let Some(c) = todo.pop() {
        let (mut at, mut yaw, mut gone) = (c.from, c.yaw, 0.0);
        let mut edge: Option<[engine::PointId; 2]> = None;
        while gone < c.long {
            let left = 1.0 - gone / c.long;
            // Broken ground: straight for a hand's length or an arm's, then a turn.
            yaw = c.yaw + (yaw - c.yaw) * 0.4 + rng.range([-0.85, 0.85]);
            let step = rng.range([0.12, 0.5]);
            let ahead = Vec3::new(yaw.sin(), 0.0, yaw.cos());
            let side =
                Vec3::new(ahead.z, 0.0, -ahead.x) * c.wide * 0.5 * left * rng.range([0.6, 1.3]);
            let shade = rgb(60, 120, 230).lerp(rgb(200, 228, 255), left);
            let here = [m.add_point(lift(at - side))?, m.add_point(lift(at + side))?];
            for id in here {
                m.set_point_color(id, shade)?;
            }
            if let Some(old) = edge {
                m.add_quad(old[0], here[0], here[1], old[1])?;
            }
            edge = Some(here);
            if c.forks < 2 && rng.f32() < 0.3 {
                let turn = rng.range([0.5, 1.1]) * if rng.f32() < 0.5 { -1.0 } else { 1.0 };
                todo.push(Crack {
                    from: at,
                    yaw: yaw + turn,
                    long: (c.long - gone) * rng.range([0.3, 0.6]),
                    wide: c.wide * left * 0.7,
                    forks: c.forks + 1,
                });
            }
            at += ahead * step;
            gone += step;
        }
    }
    Ok(m)
}

/// The thin smoke that stands over a star while it burns, to be seen from
/// a good way off.
pub fn smoke(foot: Vec3) -> ParticleEmitter {
    ParticleEmitter::new(foot + Vec3::Y * 1.2)
        .with_silhouette(ParticleSilhouette::Puff)
        // Lit by the sky, not of itself: a pale thread by day, dark at night.
        .with_blend(ParticleBlend::Alpha)
        .with_shape(ParticleShape::Sphere)
        .with_velocity(Vec3::new(0.35, 2.1, 0.2))
        .with_spread(Vec3::new(0.35, 0.4, 0.35))
        .with_color(rgb(120, 126, 140).with_alpha(0.34))
        .with_secondary_color(rgb(98, 104, 118).with_alpha(0.0))
        .with_size(0.9)
        .with_size_variation(0.4)
        .with_size_over_life(SizeOverLife::Expand)
        .with_turbulence(0.5)
        .with_lifetime(11.0)
        .with_rate(5.0)
}

/// Embers of the burnt earth, drifting up with the smoke.
pub fn embers(foot: Vec3, crater: &Crater) -> ParticleEmitter {
    ParticleEmitter::new(foot + Vec3::Y * 0.8)
        .with_shape(ParticleShape::Ring)
        .with_blend(ParticleBlend::Additive)
        .with_velocity(Vec3::new(0.3, 1.3, 0.15))
        .with_spread(Vec3::new(0.3, 0.1, 0.3) * crater.radius_m)
        .with_color(rgb(255, 150, 70))
        .with_secondary_color(rgb(255, 92, 40))
        .with_size(0.035)
        .with_size_variation(0.5)
        .with_emissive_intensity(5.0)
        .with_turbulence(1.1)
        .with_lifetime(4.5)
        .with_rate(9.0)
}
