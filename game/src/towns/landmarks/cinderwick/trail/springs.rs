//! Travertine accretes in shelves outside each vent. A broken lip runs
//! down into the next terrace. Shared samples keep the wet edges sealed.
use super::*;

pub(super) fn build(s: &mut Site<'_>) -> EngineResult<()> {
    let mut water = Mesh::new();
    let mut rock = Mesh::new();
    let mut spray = Vec::new();
    let mut still = Vec::new();
    // Two springs feed one low pool. Leave a dry spur at the marker.
    let mut levels: Vec<Vec3> = Vec::new();
    for (x, z, r, step, feeds) in [
        (-5.85, -0.14, 3.18, 0., None),
        (-1.28, -5.12, 3.65, 0.84, Some(0usize)),
        (3.99, -3.84, 2.1, 0., None),
        (7.02, -4.01, 1.43, 0.34, Some(2usize)),
        (4.32, -8.37, 3.54, 0.79, Some(2usize)),
    ] {
        let foot = s.ground(x, z);
        let mut low = foot.y;
        let mut high = foot.y;
        for i in 0..15 {
            let (d, e) = (i as f32 * TAU / 15.).sin_cos();
            let y = s.ground(x + r * d, z + r * e).y;
            low = low.min(y);
            high = high.max(y);
        }
        let down: Option<Vec3> = feeds.map(|i| levels[i]);
        let level = down.map_or(high + 0.38, |q| (q.y + step).max(high + 0.46));
        let top = v(x, level, z);
        levels.push(top);
        let floor = low - 0.64;
        pool(
            &mut rock,
            &mut water,
            &mut spray,
            &mut still,
            s.at.position,
            top,
            r,
            floor,
            down,
        )?;
        for i in 0..4 {
            s.art.solid(
                s.place(v(x, (level + low - 0.64) * 0.5, z))
                    .with_yaw_deg(i as f32 * 45.),
                v(r * 0.915, (level - low + 0.64) * 0.5, r * 0.378),
            );
        }
        if r > 2.5 {
            s.art.steam.push(s.at.position + top + Vec3::Y * 0.04);
        }
    }
    s.art.spring(water, s.at, spray, still);
    texture_layer(NaturalLayer::Limestone).apply_scaled(&mut rock, 1.15)?;
    rock.set_growth(Growth {
        moss: 0.115,
        lichen: 0.042,
        stains: 0.49,
    })?;
    s.art.add(rock, s.at);
    // Clinker breaks through the mineral terraces. The high bank screens
    // the rear of the works and the small stones follow the water downhill.
    strand::edge(
        s,
        &[
            (-10.42, -3.91, 2.4, 2.65),
            (-9.8, -7.95, 2.62, 3.81),
            (-6.1, -9.6, 2.11, 2.84),
            (-3.81, -9.41, 1.42, 2.43),
            (-0.15, -11.2, 2.86, 3.2),
            (4.1, -13.21, 2.65, 2.7),
            (7.95, -10.48, 2.34, 3.55),
            (8.64, -7.24, 1.86, 1.7),
            (9.05, -4.55, 1.18, 0.93),
            (6.6, -2.16, 1.14, 0.89),
            (2.88, -1.31, 0.95, 0.61),
            (2.37, -2.97, 0.81, 1.34),
            (-3.29, -2.22, 0.85, 0.77),
            (-8.75, 2.55, 1.24, 1.11),
            (-7.3, 3.48, 1., 0.46),
            (-4.2, 3.16, 0.94, 0.55),
            (-3.15, 2.58, 0.79, 0.62),
        ],
    )?;

    // Copper tap, fed through a buried return and an elevated boiler.
    let p = s.ground(-7.3, -5.7);
    block(
        &mut s.stone,
        p - Vec3::Y * 0.36,
        v(2.31, 1.05, 2.24),
        rgb(185, 162, 124),
    )?;
    s.solid(p - Vec3::Y * 0.36, v(2.31, 1.05, 2.24));
    let foot = p + Vec3::Y * 0.69;
    let valve = foot + Vec3::Y * 1.78;
    drum(
        &mut s.metal,
        foot + Vec3::Y * 1.21,
        Vec3::Y,
        0.92,
        2.42,
        copper(),
    )?;
    for (h, dye) in [
        (0.12, iron()),
        (0.33, brass()),
        (1.11, patina()),
        (2.21, brass()),
        (2.38, iron()),
    ] {
        let o = foot + Vec3::Y * h;
        drum(&mut s.metal, o, Vec3::Y, 1., 0.128, dye)?;
        for j in 0..14 {
            let (a, b) = (TAU * j as f32 / 14.).sin_cos();
            drum(
                &mut s.metal,
                o + v(a, 0., b),
                v(a, 0., b),
                0.041,
                0.058,
                iron(),
            )?;
        }
    }
    s.solid(foot, v(1.78, 2.42, 1.78));
    // Runs of oxide streak the vessel, especially below the seams.
    for i in 0..38 {
        let a = TAU * i as f32 / 38.;
        let n = v(a.cos(), 0., a.sin());
        let h = 0.061 + 0.445 * (a * 17.).sin().abs();
        let anchor = foot + n * 0.903 + Vec3::Y * (if i % 3 == 0 { 1.11 } else { 2.21 });
        drum(
            &mut s.metal,
            anchor - Vec3::Y * h * 0.5,
            Vec3::Y,
            0.043,
            h,
            if i % 4 == 0 {
                patina()
            } else {
                rgb(125, 69, 44)
            },
        )?;
    }
    let tap = valve + Vec3::Z * 5.9;
    bazaar::pipe(&mut s.metal, valve, tap, 0.247, copper())?;
    bazaar::pipe(&mut s.metal, tap, tap - Vec3::Y * 0.77, 0.247, patina())?;
    let joint = valve + Vec3::Z * 1.9;
    bazaar::pipe(&mut s.metal, joint, joint + Vec3::Y * 0.57, 0.091, brass())?;
    s.metal
        .append_translated(&super::super::wheel(0.41)?, joint + Vec3::Y * 0.57)?;
    let stack = foot + Vec3::Y * 6.31;
    bazaar::pipe(&mut s.metal, foot + Vec3::Y * 2.36, stack, 0.346, copper())?;
    s.art.steam.push(s.at.position + stack);
    Ok(())
}

fn axis(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}

fn profile(top: Vec3, r: f32, a: f32) -> (f32, f32) {
    let seed = top.x;
    let lobes = 0.105 * (3. * a + seed).cos()
        + 0.064 * (a * 5. - seed).sin()
        + 0.038 * (a * 11. + seed).sin();
    let flutes = 0.026 * (a * 27. + seed).cos();
    (r * (1. + lobes + flutes), flutes)
}

/// Shape the stone and return the still water and local spill point together.
/// The width of the weir follows the stream that will go through it.
pub(in crate::towns::landmarks) fn bowl(
    rock: &mut Mesh,
    origin: Vec3,
    top: Vec3,
    r: f32,
    floor: f32,
    outlet: Option<Vec3>,
    half_width: f32,
) -> EngineResult<(StillWater, Option<Vec3>)> {
    const N: usize = 96;
    let step = TAU / N as f32;
    let radius = |a| profile(top, r, a);
    let rim = |a: f32| {
        let n = axis(a);
        let (reach, flutes) = radius(a);
        let p = top + n * reach;
        // Cut a weir through the crest. The sheet can leave at pool height.
        let notch = outlet.map_or(0., |out| {
            (1. - ((n - out).length() * r - half_width).max(0.) / 0.22).max(0.)
        });
        let lip = (0.157 + 0.042 * (a * 9.).cos() + flutes) * (1. - notch) - 0.047 * notch;
        // Keep the flared base behind the falling water, even on the short drop.
        let flare = r.min(2.) * (0.39 + 0.11 * (a * 7. + top.z).sin()) * (1. - 0.78 * notch);
        let stain = (a * 18. + top.z).cos();
        let h = top.y - floor;
        [
            (p + n * flare * 1.22).with_y(floor),
            p + n * flare - Vec3::Y * h * (0.52 + flutes),
            p + n * flare * 0.81 - Vec3::Y * h * (0.36 + flutes * 1.3),
            p + n * flare * 0.29 - Vec3::Y * h * (0.29 + flutes),
            p + n * (0.09 + flutes * 2.) - Vec3::Y * (0.24 + stain * 0.056),
            p + n * 0.04 - Vec3::Y * 0.082,
            p - n * 0.04 + Vec3::Y * lip,
            p - n * 0.19 + Vec3::Y * (lip + 0.026),
            p - n * 0.37 - Vec3::Y * 0.073,
        ]
    };

    let cream = rgb(255, 244, 211);
    let ochre = rgb(190, 119, 51);
    // A real submerged floor shows through at the edge of the sheet.
    let bed = rock.add_point(top - Vec3::Y * BED)?;
    rock.set_point_color(bed, rgb(44, 94, 88))?;
    for i in 0..N {
        let a = i as f32 * step;
        let (p, q) = (rim(a), rim(a + step));
        let n = axis(a + step * 0.5);
        let stain = (0.45 + 0.36 * (a * 5.).sin() + 0.18 * (a * 28.).cos()).clamp(0., 1.);
        for k in 0..8 {
            let dye = cream.lerp(
                ochre,
                stain * [0.94, 0.74, 0.54, 0.73, 0.77, 0.41, 0.17, 0.34][k],
            );
            let normal = (p[k + 1] - p[k]).cross(q[k] - p[k]).normalize_or(n);
            quad(
                rock,
                &Mat4::IDENTITY,
                [p[k], q[k], q[k + 1], p[k + 1]],
                normal,
                dye,
            )?;
        }
        // Long, pale pendant ribs break off in clumps at the ochre tide line.
        if i % 7 != 4 {
            let tip = p[6].lerp(p[4], 0.87) + n * 0.053;
            let drip = tip - Vec3::Y * (0.095 + 0.27 * stain);
            let across = v(-n.z, 0., n.x);
            let left = p[6] - across * 0.103;
            let right = p[6] + across * 0.103;
            for sign in [-1., 1.] {
                let w = across * sign;
                let toe = drip + w * 0.019;
                let side = if sign < 0. { left } else { right };
                quad(
                    rock,
                    &Mat4::IDENTITY,
                    [side, p[6] + n * 0.089, drip + n * 0.052, toe],
                    (n + w * 0.48).normalize(),
                    cream.lerp(ochre, 0.53 * stain),
                )?;
            }
        }
        let mut bottom = |at| -> EngineResult<_> {
            let id = rock.add_point(at)?;
            rock.set_point_color(id, rgb(158, 183, 142))?;
            Ok(id)
        };
        let left = bottom(p[8])?;
        let right = bottom(q[8])?;
        rock.add_triangle(bed, right, left)?;
    }
    let lip = outlet.map(|out| top + out * (radius(out.z.atan2(out.x)).0 + 0.16));
    Ok((bowl_water(origin, top, r, rim)?, lip))
}

// Cinderwick's short trickles are below the waterfall renderer's 1 m minimum.
#[allow(clippy::too_many_arguments)]
fn pool(
    rock: &mut Mesh,
    water: &mut Mesh,
    spray: &mut Vec<ParticleEmitter>,
    still: &mut Vec<StillWater>,
    origin: Vec3,
    top: Vec3,
    r: f32,
    floor: f32,
    down: Option<Vec3>,
) -> EngineResult<()> {
    let outlet = down.map(|lower| (lower - top).with_y(0.).normalize());
    let (pool, lip) = bowl(rock, origin, top, r, floor, outlet, 0.32)?;
    still.push(pool);
    if let (Some(lower), Some(out), Some(lip)) = (down, outlet, lip) {
        let radius = |a| profile(top, r, a);
        let across = v(-out.z, 0., out.x);
        let angle = out.z.atan2(out.x);
        let toe = top.lerp(lower, 0.765).with_y(lower.y - 0.026);
        let fall = Fall::between(lip, toe);
        // Share the flight with the entrained droplets. Narrow the veil as
        // it accelerates and tear the edge into translucent strands.
        let mut rows = Vec::new();
        for j in 0..=14 {
            let mut row = Vec::new();
            for i in 0..=24 {
                let f = i as f32 / 12. - 1.;
                let a = angle + f * 0.32 / r;
                let t = ((j as f32 - 2.) / 12.).max(0.);
                let (sine, cosine) = (f * 13. + top.x + t * 2.).sin_cos();
                let at = match j {
                    0 => top + axis(a) * (radius(a).0 - 0.38) - Vec3::Y * 0.016,
                    1 => top + axis(a) * (radius(a).0 - 0.08) + Vec3::Y * 0.009,
                    _ => {
                        fall.at(t)
                            + across * f * (0.32 - 0.074 * t)
                            + out * (0.026 * sine + 0.013 * (f * 39.).sin())
                            + Vec3::Y * (0.007 * cosine)
                    }
                };
                let depth = (0.105 + 0.018 * sine + 0.009 * (f * 47. + t * 12.).sin())
                    * (1. - 0.86 * t.powi(5))
                    * (1. - 0.65 * f.abs().powi(5));
                row.push(wet(water, at, depth)?);
            }
            rows.push(row);
        }
        for pair in rows.windows(2) {
            for i in 0..24 {
                water.add_quad(pair[0][i], pair[0][i + 1], pair[1][i + 1], pair[1][i])?;
            }
        }
        fall.spray(origin, out, spray);
    }
    Ok(())
}

use crate::towns::landmarks::wet;

/// How far the bowl's centre lies under the water line.
const BED: f32 = 0.48;

/// The pool in a terrace bowl: Engine still water at the bowl's level over
/// the same floor the rock draws, the bed's cone out to the lip's inner
/// foot, then up the inner wall to the crest (`rim(a)` gives the rim's
/// profile points at angle `a`, the bowl's inner side last: 8, 7, 6).
fn bowl_water(
    origin: Vec3,
    top: Vec3,
    r: f32,
    rim: impl Fn(f32) -> [Vec3; 9],
) -> EngineResult<StillWater> {
    const CELL: f32 = 0.12;
    let centre = origin + top;
    // Whole cells either side, so a corner sits on the bed's lowest point.
    let reach = (r * 1.3 / CELL).ceil() * CELL;
    let min = Vec2::new(centre.x - reach, centre.z - reach);
    let floor = |x: f32, z: f32| {
        let off = Vec2::new(x - centre.x, z - centre.z);
        let d = off.length();
        let p = rim(off.y.atan2(off.x));
        let at = |k: usize| ((p[k] - top).with_y(0.).length(), p[k].y - top.y);
        let mut last = (0., -BED);
        for (dk, yk) in [at(8), at(7), at(6)] {
            if d <= dk {
                let t = ((d - last.0) / (dk - last.0).max(1e-4)).clamp(0., 1.);
                return Some(centre.y + last.1 + (yk - last.1) * t);
            }
            last = (dk, yk);
        }
        None // Past the crest: the outer flank, never water.
    };
    StillWater::fill(centre.y, min, min + Vec2::splat(reach * 2.), CELL, floor)
}

// Mutate only via Fall::between. A closed ornamental circuit, never a
// terrain source. The end of the arc is just under the receiving surface.
struct Fall {
    lip: Vec3,
    velocity: Vec3,
    flight: f32,
}

impl Fall {
    const GRAVITY: Vec3 = Vec3::new(0., -9.81, 0.);

    fn between(lip: Vec3, toe: Vec3) -> Self {
        let flight = (2. * (lip.y - toe.y) / -Self::GRAVITY.y).sqrt();
        Self {
            lip,
            velocity: (toe - lip).with_y(0.) / flight,
            flight,
        }
    }

    fn at(&self, fraction: f32) -> Vec3 {
        let t = self.flight * fraction;
        self.lip + self.velocity * t + Self::GRAVITY * (0.5 * t * t)
    }

    fn spray(&self, origin: Vec3, out: Vec3, emitters: &mut Vec<ParticleEmitter>) {
        let drops = |pos: Vec3, width| {
            ParticleEmitter::new(origin + pos)
                .with_orientation_xz(Vec2::new(out.x, out.z))
                .with_shape(ParticleShape::Plane)
                .with_spread(v(width, 0.012, 0.041))
                .with_blend(ParticleBlend::Alpha)
                .with_lighting(0.65)
                .with_emissive_intensity(0.52)
                .with_color(Color::rgba(208, 240, 244, 186))
                .with_secondary_color(Color::rgba(177, 219, 224, 76))
                .with_acceleration(Self::GRAVITY)
                .with_turbulence(0.)
                .with_size_variation(0.45)
        };
        let seed = self.lip.x.to_bits();
        emitters.push(
            drops(self.lip + Vec3::Y * 0.02, 0.28)
                .with_velocity(self.velocity)
                .with_velocity_jitter(Vec3::splat(0.093))
                .with_velocity_stretch(0.75)
                .with_seed(seed)
                .with_rate(84.)
                .with_size(0.024)
                .with_lifetime(self.flight),
        );
        emitters.push(
            drops(self.at(1.) + Vec3::Y * 0.062, 0.31)
                .with_velocity(Vec3::Y * 1.22 + out * 0.31)
                .with_velocity_jitter(v(0.52, 0.62, 0.52))
                .with_seed(seed ^ 0x5EED)
                .with_rate(54.)
                .with_size(0.052)
                .with_lifetime(0.29),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A terrace pool is Engine still water at its level, held by its bowl:
    /// deepest at the centre, dry past the crest, the outlet's veil apart.
    #[test]
    fn terrace_pools_are_still_water_in_their_bowl() {
        let (mut rock, mut veil, mut spray, mut still) = (Mesh::new(), Mesh::new(), vec![], vec![]);
        let origin = v(100., 5., -40.);
        let (top, lower) = (v(0., 1.2, 0.), v(0., 0.3, -5.));
        pool(
            &mut rock,
            &mut veil,
            &mut spray,
            &mut still,
            origin,
            top,
            2.,
            -0.5,
            Some(lower),
        )
        .unwrap();
        let [water] = &still[..] else {
            panic!("one pool, one water")
        };
        let c = origin + top;
        assert_eq!(water.level(), c.y);
        let deep = water.depth_at(c.x, c.z);
        assert!(
            deep.is_some_and(|d| (d - BED).abs() < 0.02),
            "the bed: {deep:?}"
        );
        assert_eq!(
            water.surface_at(c.x, c.z + 1.2),
            Some(c.y),
            "short of the rim"
        );
        assert_eq!(water.surface_at(c.x + 3., c.z), None, "past the crest");
        assert!(
            veil.point_count() > 0 && spray.len() == 2,
            "the outlet still falls"
        );
    }

    #[test]
    fn spill_and_spray_share_the_bounded_drop() {
        for drop in [0.34, 0.79, 0.84, 2.] {
            let lip = v(-1., drop, 2.);
            let toe = v(-2., 0., 3.);
            let fall = Fall::between(lip, toe);
            assert!(fall.at(1.).distance(toe) < 1e-5);
            assert!((fall.at(0.5).y - 0.75 * drop).abs() < 1e-5);
            let mut spray = Vec::new();
            fall.spray(Vec3::ZERO, (toe - lip).with_y(0.).normalize(), &mut spray);
            assert_eq!(spray.len(), 2);
            for emitter in spray {
                emitter.validate().unwrap();
            }
        }
    }
}
