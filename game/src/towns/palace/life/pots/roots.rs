//! The skirt of roots a pot walks on: one supple mesh for all seven legs.
//! Lengths are the pot's own (its model's metres before it is scaled).
use super::*;
use crate::material_assets::layer;
use engine::{AlbedoMap, MaterialMaps};
use std::sync::Arc;
use supple::{grown, lean, Hang, Skin, Supple};
use way::{ray, Act, LEGS, REACH};

/// Where a root leaves the soil, hidden in the pot: from its axis and up.
const HIP: (f32, f32) = (0.27, 0.13);

fn hip(i: usize) -> Vec3 {
    ray(i) * HIP.0 + Y * HIP.1
}

/// The bow of a root from the pot to where it touches the floor.
fn bow(i: usize, foot: Vec3, side: f32) -> Hang {
    let (hip, out) = (hip(i), ray(i));
    let high = hip.y - foot.y;
    let across = out.cross(Y) * side;
    [
        hip,
        hip + out * 0.45 + Y * (0.02 + 0.10 * high) + across * 0.6,
        foot - out * 0.10 + Y * (0.05 + 0.75 * high) + across,
        foot + out * 0.13 + Y * 0.02,
    ]
}

fn rest(i: usize) -> Hang {
    bow(i, ray(i) * (REACH / SIZE) - Y * (way::RISE / SIZE), 0.)
}

pub struct Skirt {
    pub model: Arc<AnimatedModel>,
    rest: [Hang; LEGS],
}

impl Skirt {
    pub fn grow() -> EngineResult<Self> {
        let bark = layer(crate::land::textures_dir().join("bark"), 1.)?;
        let map = |rgba: &engine::mesh::MapBytes| AlbedoMap { width: bark.size, height: bark.size, rgba: rgba.clone() };
        let maps = MaterialMaps {
            normal: Some(map(&bark.normal)),
            orm: Some(map(&bark.orm)),
            normal_scale: bark.normal_scale,
            roughness: 1.,
            ..Default::default()
        };
        let mut skirt = Supple::new(Some(map(&bark.albedo)), maps);
        let rest = std::array::from_fn(rest);
        let mut rng = Rng::new(0x70_07);
        for hang in &rest {
            leg(&mut skirt, hang, &mut rng);
        }
        Ok(Self { model: skirt.finish(), rest })
    }

    /// The weights that set every root down where `act` says, seen from the
    /// pot at `at` in the palace at `origin`. A root that grows feels its way from side to side.
    pub fn pose(&self, act: &Act, at: Place, origin: Vec3, t: f32) -> [f32; 9 * LEGS] {
        let to_pot = at.to_matrix().inverse();
        let mut out = [0.; 9 * LEGS];
        for (i, (rest, (foot, share))) in self.rest.iter().zip(act.feet).enumerate() {
            let feel = (1. - share) * 0.16 * (t * 5.1 + i as f32 * 2.4).sin();
            let whole = bow(i, to_pot.transform_point3(origin + foot), feel);
            // The very end stays in the pot, or its tip would show as a dot.
            lean(rest, &grown(&whole, 0.02 + 0.98 * share), &mut out[9 * i..9 * i + 9]);
        }
        out
    }
}

/// Bent wood round a hang: thick and lobed where it leaves the pot, knotted,
/// thin at the toe, with hair roots along it and three toes on the floor.
fn leg(m: &mut Supple, hang: &Hang, rng: &mut Rng) {
    let handles = m.handles();
    let knots: [(f32, f32, f32); 4] =
        std::array::from_fn(|k| (0.16 + 0.2 * k as f32 + rng.range(-0.05, 0.05), rng.range(0.10, 0.28), rng.range(0., TAU)));
    let lobes = rng.range(0., TAU);
    let girth = rng.range(0.9, 1.12);
    let radius = |t: f32, a: f32| {
        let trunk = girth * (0.098 * (1. - t).powf(0.85) + 0.019);
        let knot: f32 = knots
            .iter()
            .map(|(at, big, to)| big * (-((t - at) / 0.035).powi(2)).exp() * (0.6 + 0.4 * (a - to).cos()))
            .sum();
        trunk * (1. + 0.13 * (3. * a + lobes + 5. * t).cos() + 0.05 * (5. * a - 9. * t).cos() + knot)
    };
    let bark = |t: f32| rgb(222, 180, 138).lerp(rgb(250, 226, 186), t * t).lerp(rgb(70, 48, 36), (1. - 5. * t).max(0.));
    m.tube(hang, handles, &Skin { sides: 12, rings: 34, radius: &radius, color: &bark });
    let tip = supple::along(hang, 1.);
    let ahead = (tip - supple::along(hang, 0.9)).with_y(0.).normalize();
    let across = ahead.cross(Y);
    let pale = |_: f32| rgb(246, 220, 180);
    for k in -1..=1 {
        let to = (ahead + across * 0.8 * k as f32).normalize();
        let long = 0.13 - 0.02 * (k as f32).abs() + rng.range(-0.02, 0.02);
        let from = tip - ahead * 0.05 + Y * 0.004;
        let curl = across * rng.range(-0.03, 0.03);
        let points = [0., 0.25, 0.5, 0.75, 1.].map(|u: f32| from + to * long * u + curl * u * u - Y * (0.012 * u));
        let thin = |t: f32, _: f32| 0.017 * (1. - t).powf(0.7) + 0.002;
        m.twig(&points, 1., handles, &Skin { sides: 6, rings: 4, radius: &thin, color: &pale });
    }
    for k in 0..9 {
        let t = 0.22 + 0.08 * k as f32 + rng.range(-0.03, 0.03);
        let from = supple::along(hang, t);
        let way = (supple::along(hang, t + 0.02) - from).normalize();
        let a = rng.range(0., TAU);
        let side = way.any_orthonormal_vector();
        let off = side * a.cos() + way.cross(side) * a.sin();
        let long = rng.range(0.08, 0.2);
        let bend = way * 0.6 - Y * rng.range(0.2, 0.7);
        let points = [0., 0.2, 0.4, 0.6, 0.8, 1.].map(|u: f32| from + (off * u + bend * u * u) * long);
        let thin = |t: f32, _: f32| 0.011 * (1. - t) + 0.0015;
        m.twig(&points, t, handles, &Skin { sides: 5, rings: 5, radius: &thin, color: &pale });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_root_reaches_its_foot_and_goes_back_into_the_pot() {
        let act = way::tests::walk().act(9.);
        for (i, (foot, share)) in act.feet.into_iter().enumerate() {
            let place = at(act.at + Y * act.rise).with_scale(SIZE);
            let whole = bow(i, place.to_matrix().inverse().transform_point3(foot), 0.);
            assert_eq!(share, 1.);
            let toe = place.to_matrix().transform_point3(supple::along(&whole, 1.));
            assert!((toe.y - foot.y).abs() < 0.03 && toe.distance(foot) < 0.13, "{toe} {foot}");
            // The hip stands in the pot, under its soil and over its foot.
            assert!(whole[0].with_y(0.).length() < 0.35 && (0.05..0.7).contains(&whole[0].y));
            let shut = grown(&whole, 0.02);
            assert!(shut.iter().all(|p| p.distance(whole[0]) < 0.04));
        }
    }
}
