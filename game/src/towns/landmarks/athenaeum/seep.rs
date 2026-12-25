//! The deepest picture does not hold what it shows: snow blows out of the
//! Sky-Roost and lies under its frame, frost climbs the wall beside it, and a
//! little of the hoard has rolled out. When somebody sets the needles by the
//! compass it draws a breath ([`Moment::seep`]). It is Tivik's first proof
//! that a picture can be a door, seen before he hands anyone the key.
use super::*;
use crate::dungeon::landmarks::forms::{dimmed, spike};
use solvane_areas::cellars::Picture;
use solvane_areas::noise::{fbm2, Rng};
use solvane_base::ease::smoothstep;

/// The picture that leaks: the last on the lowest floor.
pub(super) const LEAKS: &str = "sky_roost_of_vaelryx";
/// How far from the wall the canvas hangs, and half its frame's width, m.
const CANVAS: f32 = 0.18;
const HALF: f32 = 3.38 + 0.18;
/// The lower and the upper edge of the frame over the floor, m.
const LOW: f32 = 0.55;
const TOP: f32 = 5.2;
/// The drift's lattice, m, and how far it reaches along the wall and out.
const CELL: f32 = 0.075;
const ALONG: f32 = 4.2;
const OUT: f32 = 2.9;
/// How long the picture blows out once the needles are set, seconds.
const BLOWS_S: f32 = 7.;

/// Before one picture: `along` metres to the right as one looks at it, `out`
/// from the wall, `up` from the floor.
struct Bay {
    turn: f32,
    floor: f32,
}

impl Bay {
    fn at(&self, along: f32, out: f32, up: f32) -> Vec3 {
        p(self.turn - along / (R - CANVAS), R - out, self.floor + up)
    }
    /// Right, up and out into the room, `along` metres to the right.
    fn axes(&self, along: f32) -> [Vec3; 3] {
        let out = p(self.turn - along / (R - CANVAS) + PI, 1., 0.);
        [UP.cross(out), UP, out]
    }
}

/// How deep the snow lies. It fell from the left of the canvas, where the
/// wind blows, and was carried along the wall.
fn deep(along: f32, out: f32) -> f32 {
    let bump = |mid: f32, wide: f32| (-((along - mid) / wide).powi(2)).exp();
    let ragged = fbm2(0x5e_e9, along * 1.3, out * 1.3, 3);
    let reach = 0.5 + 1.75 * bump(-1.3, 1.6) + 0.85 * bump(1.9, 1.1) + ragged * 0.65;
    let high = 0.12 + 0.46 * bump(-1.2, 1.5) + 0.25 * bump(2.2, 1.1);
    let ends = smoothstep(ALONG, ALONG - 0.9, along.abs());
    let t = (1. - out / reach.max(0.1)).clamp(-0.4, 1.);
    let ripple = 0.03 * fbm2(0x5e_ea, along * 3.1 + out, out * 3.7, 3);
    if t <= 0. {
        return t * 0.12;
    }
    (high * t.powf(1.45) * (1. + 0.4 * ragged) + 0.02 + ripple) * ends - 0.03 * (1. - ends)
}

/// A frost needle: three flat faces to a point.
fn needle(m: &mut Mesh, foot: Vec3, tip: Vec3, r: f32, c: Color) -> EngineResult<()> {
    let along = (tip - foot).normalize();
    let side = along.any_orthonormal_vector();
    let other = along.cross(side);
    let ring = [0f32, 1., 2.].map(|k| {
        let a = k * TAU / 3.;
        foot + (side * a.cos() + other * a.sin()) * r
    });
    for k in 0..3 {
        let mut point = |q| {
            let id = m.add_point(q)?;
            m.set_point_color(id, c)?;
            EngineResult::Ok(id)
        };
        let [a, b, t] = [point(ring[k])?, point(ring[(k + 1) % 3])?, point(tip)?];
        m.add_triangle(a, b, t)?;
    }
    Ok(())
}

fn blowing(now: Moment) -> bool {
    now.seep.is_some_and(|t| t < BLOWS_S)
}

fn first_breath(now: Moment) -> bool {
    now.seep.is_some_and(|t| t < 0.6)
}

impl Hall<'_> {
    pub(super) fn seep(&mut self, work: &Picture) -> EngineResult<()> {
        let bay = Bay {
            turn: work.turn(),
            floor: -((work.floor + 1) as f32) * H,
        };
        self.drift(&bay)?;
        self.frost(&bay)?;
        self.spilled_gold(&bay)?;
        self.cold_air(&bay);
        for (along, out, up, color, radius, power) in [
            (-1.6, 1.3, 1.0, rgb(255, 190, 110), 3., 1.3),
            (2.5, 1.5, 1.3, rgb(104, 170, 255), 5., 9.),
        ] {
            let at = self.at.to_matrix().transform_point3(bay.at(along, out, up));
            self.art
                .fixtures
                .push((Lamp::point(at, color, radius, power), Exposure::Sheltered));
        }
        Ok(())
    }

    /// Real snow against the wall, thinning out over the flagstones. It is
    /// low enough to wade through.
    fn drift(&mut self, bay: &Bay) -> EngineResult<()> {
        let mut snow = Mesh::new();
        let (nx, nz) = ((ALONG / CELL) as i32, (OUT / CELL) as i32);
        let mut ids = std::collections::BTreeMap::new();
        for i in -nx..=nx {
            for j in 0..=nz {
                let (along, out) = (i as f32 * CELL, j as f32 * CELL);
                let y = deep(along, out);
                let id = snow.add_point(bay.at(along, out - 0.02, y))?;
                snow.set_point_color(
                    id,
                    dimmed(rgb(216, 233, 255), 0.88 + 0.3 * y.clamp(0., 0.4)),
                )?;
                ids.insert((i, j), (id, y));
            }
        }
        for i in -nx..nx {
            for j in 0..nz {
                let q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|k| ids[&k]);
                if q.iter().any(|(_, y)| *y > 0.) {
                    snow.add_quad(q[0].0, q[1].0, q[2].0, q[3].0)?;
                }
            }
        }
        self.ledge_snow(&mut snow, bay)?;
        let set =
            crate::material_assets::layer(crate::land::textures_dir().join("roost_floor"), 1.7)?;
        set.apply_triplanar(&mut snow)?;
        self.art
            .levels(vec![(snow, collection::WORK_REACH)], self.at);
        Ok(())
    }

    /// What the wind laid on the lower bar of the frame: one ridge, now high,
    /// now blown bare.
    fn ledge_snow(&mut self, snow: &mut Mesh, bay: &Bay) -> EngineResult<()> {
        let mut before: Option<[_; 4]> = None;
        for k in 0..=150 {
            let along = (HALF - 0.05) * (k as f32 / 75. - 1.);
            let ends = smoothstep(HALF - 0.05, HALF - 0.6, along.abs());
            let high = (0.075
                + 0.11 * fbm2(0x5e_eb, along * 1.6, 0., 3)
                + 0.03 * fbm2(0x5e_ec, along * 9., 0., 2))
                * ends;
            let mut lay = |(out, share): (f32, f32)| {
                let y = if share < 0. {
                    -0.035
                } else {
                    high * share - 0.01
                };
                let out = out + 0.012 * fbm2(0x5e_ed, along * 7., out * 9., 2);
                let id = snow.add_point(bay.at(along, out, LOW + 0.2 + y))?;
                snow.set_point_color(id, rgb(222, 236, 255))?;
                EngineResult::Ok(id)
            };
            let ids = [
                lay((0.185, 0.6))?,
                lay((0.25, 1.))?,
                lay((0.325, 0.62))?,
                lay((0.372, -0.6))?,
            ];
            if let Some(last) = before.replace(ids) {
                for n in 0..3 {
                    snow.add_quad(last[n], last[n + 1], ids[n + 1], ids[n])?;
                }
            }
        }
        Ok(())
    }

    /// Icicles off the frame, ice that has grown out of the painted fall on
    /// the right, and hoarfrost in ferns over the stones.
    fn frost(&mut self, bay: &Bay) -> EngineResult<()> {
        let mut ice = Mesh::new();
        let mut rng = Rng::new(0x5ee9_0002);
        let blue = |rng: &mut Rng| dimmed(rgb(134, 190, 236), rng.range([0.75, 1.1]));
        for k in 0..44 {
            // Along the lower edge, thickest under the ice of the picture;
            // the last hang into the canvas from above.
            let under = k < 34;
            let along = if under {
                rng.range([-0.4, HALF])
            } else {
                rng.range([1.9, HALF - 0.3])
            };
            let most = if under {
                0.1 + 0.34 * smoothstep(-0.4, 3., along)
            } else {
                0.42
            };
            let long = most * rng.range([0.35, 1.]);
            let r = 0.014 + long * 0.055;
            let up = if under { LOW + 0.06 } else { TOP - 0.17 };
            let top = bay.at(along, rng.range([0.24, 0.36]), up);
            spike(
                &mut ice,
                &[
                    (top, r * 1.5),
                    (top - UP * long * 0.35, r),
                    (top - UP * long, 0.003),
                ],
                900 + k,
                blue(&mut rng),
            )?;
        }
        // The frozen fall comes over the frame's right edge and down to the floor.
        for k in 0..96 {
            let up = rng.range([0.5, 4.7]);
            let along = HALF + rng.range([-0.62, 0.24]);
            let long = (rng.range([0.4, 1.3])).min(up + 0.05);
            let r = rng.range([0.05, 0.13]);
            let top = bay.at(along, rng.range([0.1, 0.4]), up);
            let [x, _, z] = bay.axes(along);
            let tip = top - UP * long + x * rng.range([-0.04, 0.05]) + z * rng.range([0., 0.1]);
            spike(
                &mut ice,
                &[
                    (top + UP * 0.12, r * 0.4),
                    (top, r),
                    (top.lerp(tip, 0.45), r * 0.72),
                    (tip, 0.004),
                ],
                1700 + k,
                blue(&mut rng),
            )?;
        }
        // Where it reaches the flagstones it has built up, spike by spike.
        for k in 0..60 {
            let along = 3.0 + rng.range([-1.1, 0.9]);
            let out = rng.range([0.05, 0.95]) * (1.25 - (along - 3.0).abs() * 0.6);
            let long = rng.range([0.12, 0.5]) * (1.15 - out * 0.7).max(0.2);
            let r = 0.05 + long * 0.2;
            let [x, _, z] = bay.axes(along);
            let foot = bay.at(along, out, -0.04);
            let tip =
                foot + UP * long + x * rng.range([-0.12, 0.12]) + z * rng.range([-0.02, 0.16]);
            spike(
                &mut ice,
                &[(foot, r), (foot.lerp(tip, 0.4), r * 0.75), (tip, 0.004)],
                2600 + k,
                blue(&mut rng),
            )?;
        }
        for _ in 0..230 {
            self.fern(&mut ice, bay, &mut rng)?;
        }
        let set = crate::dungeon::landmarks::finish::old_ice()?;
        set.apply_triplanar(&mut ice)?;
        self.art
            .levels(vec![(ice, collection::WORK_REACH)], self.at);
        Ok(())
    }

    /// One fern of hoarfrost, growing away from the frame, most of them
    /// where the picture is coldest.
    fn fern(&mut self, ice: &mut Mesh, bay: &Bay, rng: &mut Rng) -> EngineResult<()> {
        let white = dimmed(rgb(222, 236, 250), rng.range([0.85, 1.1]));
        let (along, up, way) = match rng.count([0, 9]) {
            0..=4 => (HALF, rng.range([0.7, TOP]), 0.),
            5 | 6 => (rng.range([-1.6, HALF]), TOP, PI * 0.5),
            7 | 8 => (rng.range([-0.6, HALF]), LOW, -PI * 0.5),
            _ => (-HALF, rng.range([0.7, 2.2]), PI),
        };
        let [x, y, z] = bay.axes(along);
        let way = way + rng.range([-0.8, 0.8]);
        let grows = x * way.cos() + y * way.sin();
        let across = z.cross(grows);
        let long = rng.range([0.12, 0.6]) * if along > 0. { 1. } else { 0.6 };
        let foot = bay.at(along, rng.range([0.1, 0.2]), up);
        let tip = foot + grows * long + z * rng.range([0.02, 0.09]);
        needle(ice, foot, tip, 0.008 + long * 0.016, white)?;
        for k in 1..9 {
            let from = foot.lerp(tip, k as f32 / 9.5);
            let side = long * 0.36 * (1. - k as f32 / 10.);
            for s in [-1., 1.] {
                needle(
                    ice,
                    from,
                    from + (grows * 0.75 + across * s + z * 0.25) * side,
                    0.005 + long * 0.009,
                    white,
                )?;
            }
        }
        Ok(())
    }

    /// A little of the hoard rolled out of the lower left corner.
    fn spilled_gold(&mut self, bay: &Bay) -> EngineResult<()> {
        let mut gold = Mesh::new();
        let mut rng = Rng::new(0x5ee9_0003);
        for k in 0..210 {
            let far = (k as f32 / 210.).powf(0.8);
            // On the frame's ledge first, then down the drift in a fan.
            let on_ledge = k < 34;
            let along = if on_ledge {
                rng.range([-2.7, -1.5])
            } else {
                -2.1 - 0.35 * far + rng.range([-0.7, 0.7]) * (0.3 + far)
            };
            let out = if on_ledge {
                rng.range([0.24, 0.33])
            } else {
                0.34 + far * rng.range([0.9, 2.1])
            };
            let r = rng.range([0.028, 0.044]);
            let lies = if on_ledge {
                LOW + rng.range([0.27, 0.34])
            } else {
                deep(along, out).max(0.) + rng.range([0.004, 0.02])
            };
            let [x, y, z] = bay.axes(along);
            let tilt = if on_ledge { 0.25 } else { 0.55 };
            let face =
                (y + x * rng.range([-tilt, tilt]) + z * rng.range([-tilt, tilt])).normalize();
            let c = dimmed(rgb(255, 172, 44), rng.range([0.7, 1.]));
            let coin = Mesh::cylinder(bay.at(along, out, lies), face, r, 0.009, 12, c)?;
            gold.append_translated(&coin, Vec3::ZERO)?;
        }
        gold.set_surface_material(SurfaceMaterial {
            metallic: 0.55,
            roughness: 0.3,
            ..SurfaceMaterial::DEFAULT
        });
        self.art.levels(vec![(gold, 40.)], self.at);
        Ok(())
    }

    /// Snow drifting out of the canvas and mist on the floor; a gale of both
    /// while the needles find their way.
    fn cold_air(&mut self, bay: &Bay) {
        let turn = self.at.to_matrix();
        let at = |along: f32, out: f32, up: f32| turn.transform_point3(bay.at(along, out, up));
        let inward = turn.transform_vector3(bay.axes(0.)[2]);
        let flakes = ParticleEmitter::new(at(0.2, 0.36, 3.1))
            .with_shape(ParticleShape::Plane)
            .with_orientation_xz(Vec2::new(inward.x, inward.z))
            .with_spread(Vec3::new(3.1, 1.9, 0.04))
            .with_silhouette(ParticleSilhouette::SoftOrb)
            .with_blend(ParticleBlend::Alpha)
            .with_velocity(inward * 0.5 - UP * 0.3)
            .with_velocity_jitter(Vec3::new(0.22, 0.14, 0.22))
            .with_acceleration(UP * -0.07)
            .with_turbulence(0.5)
            .with_drag(0.18)
            .with_lifetime(4.6)
            .with_size(0.03)
            .with_size_variation(0.6)
            .with_size_over_life(SizeOverLife::FadeInOut)
            .with_color(rgba(238, 245, 255, 235))
            .with_secondary_color(rgba(206, 224, 250, 150))
            .with_lighting(0.35);
        let mist = ParticleEmitter::new(at(0.5, 1.2, 0.16))
            .with_shape(ParticleShape::Plane)
            .with_orientation_xz(Vec2::new(inward.x, inward.z))
            .with_spread(Vec3::new(2.9, 0.06, 0.8))
            .with_silhouette(ParticleSilhouette::Puff)
            .with_blend(ParticleBlend::Alpha)
            .with_velocity(inward * 0.16)
            .with_velocity_jitter(Vec3::new(0.12, 0.02, 0.12))
            .with_lifetime(6.)
            .with_size(0.5)
            .with_size_over_life(SizeOverLife::GrowThenFade)
            .with_color(rgba(196, 216, 240, 62))
            .with_secondary_color(rgba(180, 204, 236, 0))
            .with_lighting(0.5);
        let gale = flakes
            .clone()
            .with_velocity(inward * 5.2 + UP * 0.5)
            .with_velocity_jitter(Vec3::new(1.5, 0.9, 1.5))
            .with_turbulence(1.6)
            .with_drag(0.45)
            .with_size(0.05)
            .with_seed(7);
        let cloud = mist
            .clone()
            .at(at(0.2, 0.5, 2.7))
            .with_spread(Vec3::new(2.6, 1.6, 0.1))
            .with_velocity(inward * 3.1)
            .with_velocity_jitter(Vec3::new(0.7, 0.4, 0.7))
            .with_drag(0.5)
            .with_lifetime(4.2)
            .with_size(1.1)
            .with_color(rgba(214, 230, 250, 120))
            .with_seed(8);
        let lights = flakes
            .clone()
            .with_blend(ParticleBlend::Additive)
            .with_velocity(inward * 3.4 + UP * 0.7)
            .with_turbulence(1.9)
            .with_size(0.075)
            .with_color(rgba(96, 255, 178, 255))
            .with_secondary_color(rgba(168, 96, 255, 200))
            .with_emissive_intensity(2.6)
            .with_seed(9);
        self.art.emitter(flakes.with_rate(60.));
        self.art.emitter(mist.with_rate(6.));
        self.art.emitter_when(gale.with_rate(900.), blowing);
        self.art.emitter_when(cloud.with_rate(26.), blowing);
        self.art.emitter_when(lights.with_rate(90.), blowing);
        self.art
            .strike("cold_breath", at(0., 0.4, 2.8), first_breath);
    }
}

#[test]
fn the_deepest_picture_leaks_and_one_can_wade_through_its_snow() {
    let below = Gallery::load(&solvane_base::repo::data(), "veridia").unwrap();
    let last = below.pictures.last().unwrap();
    assert_eq!(
        (last.dungeon.as_str(), last.floor),
        (LEAKS, solvane_areas::cellars::FLOORS - 1)
    );
    for i in -40..=40 {
        let along = i as f32 * 0.1;
        assert!(deep(along, OUT) < 0., "the drift ends in a step at {along}");
        for k in 0..29 {
            let out = k as f32 * 0.1;
            let most = if out < 0.9 { 0.75 } else { 0.4 };
            assert!(
                deep(along, out) < most,
                "too deep to wade at {along}, {out}"
            );
        }
    }
    let after = |t| Moment {
        seep: Some(t),
        ..Moment::default()
    };
    assert!(first_breath(after(0.1)) && blowing(after(5.)) && !blowing(after(BLOWS_S)));
    assert!(!blowing(Moment::default()));
}
