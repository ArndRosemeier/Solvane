//! The bodies of models whose shape no tree trunk and no round rock stands
//! for: read off the model on the loading thread, so that what is drawn is
//! what stops a walker or a swimmer.

use super::Footing;
use engine::glam::Mat3;
use engine::mesh::BuiltMesh;
use engine::prelude::*;
use engine::solids::fit::FittedBox;
use engine::solids::Solid;

/// Lower than this at its own size, a box is left out: one steps over it (m).
const LOW_M: f32 = 0.12;

/// A box of a body that is one piece. A thin one (a cap on a rock, a layer of
/// a low coral) reaches down into the thing under it: alone it would be low
/// enough to step over, and one would sink into what looks solid.
pub(crate) fn reaching_down(b: FittedBox) -> FittedBox {
    /// Still high enough where the model stands at half its size.
    const LEAST_M: f32 = 2.5 * LOW_M;
    let more = (LEAST_M * 0.5 - b.half.y).max(0.);
    FittedBox { center: b.center - Vec3::Y * more, half: b.half + Vec3::Y * more }
}

/// A made thing with ways through it (a hull, a gate, an anchor): boxes of
/// about `cell` metres along everything it shows.
pub(super) fn made(mesh: &Mesh, cell: f32) -> Footing {
    super::made_body(&mesh.build(), cell)
}

/// `body` without the boxes that reach nearer than `room` metres to the line
/// from `from` to `to`: the edges of a hole one gets in by, where boxes along
/// slanting timber stand out into it.
pub(crate) fn with_way(body: Footing, [from, to]: [Vec3; 2], room: f32) -> Footing {
    let Footing::Body(boxes) = body else { return body };
    let steps = (from.distance(to) / 0.1).ceil().max(1.) as usize;
    let near = |b: &FittedBox| {
        (0..=steps).any(|k| {
            let p = from.lerp(to, k as f32 / steps as f32);
            ((p - b.center).abs() - b.half).max(Vec3::ZERO).length() < room
        })
    };
    Footing::Body(boxes.iter().filter(|b| !near(b)).copied().collect())
}

/// A grown thing without a way through it, that stands by the thousand (a
/// coral, a bed of plates): `layers` boxes on top of each other, each as wide
/// as the model is there. Single twigs stand out of them, corners do not.
pub(super) fn grown(mesh: &Mesh, layers: usize) -> Footing {
    grown_of(&mesh.build(), layers)
}

/// [`grown`], of a mesh that is built already.
fn grown_of(built: &BuiltMesh, layers: usize) -> Footing {
    let corners: Vec<Vec3> = built.indices.iter().map(|i| built.positions[*i as usize]).collect();
    let (low, high) = corners.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
    let tall = (high - low) / layers as f32;
    if tall <= 0. {
        return Footing::Body([].into());
    }
    let mut parts: Vec<Vec<(Vec3, f32)>> = vec![vec![]; layers];
    for t in corners.chunks_exact(3) {
        let area = (t[1] - t[0]).cross(t[2] - t[0]).length();
        // Fine enough that every layer a triangle crosses hears of it.
        let longest = t[0].distance(t[1]).max(t[1].distance(t[2])).max(t[2].distance(t[0]));
        let n = (longest / tall * 3.).ceil().clamp(1., 12.) as usize;
        for i in 0..n {
            for j in 0..n - i {
                let (u, v) = ((i as f32 + 0.33) / n as f32, (j as f32 + 0.33) / n as f32);
                let p = t[0] + (t[1] - t[0]) * u + (t[2] - t[0]) * v;
                let layer = (((p.y - low) / tall) as usize).min(layers - 1);
                parts[layer].push((p, area / (n * n) as f32));
            }
        }
    }
    let boxes = parts.into_iter().enumerate().filter(|(_, p)| !p.is_empty()).map(|(k, mut p)| {
        let [x0, x1] = spread(&mut p, |p| p.x);
        let [z0, z1] = spread(&mut p, |p| p.z);
        reaching_down(FittedBox {
            center: Vec3::new((x0 + x1) * 0.5, low + (k as f32 + 0.5) * tall, (z0 + z1) * 0.5),
            half: Vec3::new((x1 - x0) * 0.5, tall * 0.5, (z1 - z0) * 0.5),
        })
    });
    Footing::Body(boxes.collect())
}

/// From where to where a layer reaches along one axis, without the
/// twentieth of its surface that lies farthest out on either side.
fn spread(points: &mut [(Vec3, f32)], along: fn(Vec3) -> f32) -> [f32; 2] {
    points.sort_by(|a, b| along(a.0).total_cmp(&along(b.0)));
    let spare = points.iter().map(|p| p.1).sum::<f32>() * 0.05;
    let end = |points: &mut dyn Iterator<Item = &(Vec3, f32)>| {
        let mut left = spare;
        for (p, area) in points {
            left -= area;
            if left <= 0. {
                return along(*p);
            }
        }
        0.
    };
    [end(&mut points.iter()), end(&mut points.iter().rev())]
}

/// The upright boxes of a body whose model stands at `place`. One that lies
/// or leans takes the room it has there.
pub(super) fn solids<'a>(body: &'a [FittedBox], place: &'a Place) -> impl Iterator<Item = Solid> + 'a {
    let yaw = Quat::from_rotation_y(-place.yaw_degrees.to_radians());
    body.iter().filter_map(move |b| {
        let (at, half) = b.at(place);
        let lean = Mat3::from_quat(yaw) * Mat3::from_mat4(at.to_matrix());
        let half = lean.x_axis.abs() * half.x + lean.y_axis.abs() * half.y + lean.z_axis.abs() * half.z;
        (half.y * 2. >= LOW_M).then(|| Solid::cuboid(at.position, half, place.yaw_degrees))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table on a stem: slim below, wide above, and it goes along when its
    /// model is turned, sized and laid on its side.
    #[test]
    fn a_grown_body_is_as_wide_as_its_model_at_every_height() {
        let mut table = Shape::box_at((0., 0.5, 0.), (0.3, 1., 0.3), rgb(200, 90, 90)).unwrap();
        table.append_translated(&Shape::box_at((0., 1.25, 0.), (3., 0.5, 2.), rgb(200, 90, 90)).unwrap(), Vec3::ZERO).unwrap();
        let Footing::Body(body) = grown(&table, 3) else { panic!("no body") };
        assert_eq!(body.len(), 3);
        assert!(body[0].half.x < 0.2 && body[2].half.x > 1.3, "{body:?}");
        let sides = |place: Place| {
            let all: Vec<_> = solids(&body, &place).collect();
            let Solid::Box { center, half, .. } = all[2] else { panic!("no box") };
            (center, half)
        };
        let (center, half) = sides(Place::new(5., 0., 0.).with_scale(2.).with_yaw_deg(90.));
        assert!((center - Vec3::new(5., 2.5, 0.)).length() < 0.1 && half.x > 2.6, "{center} {half}");
        let (_, half) = sides(Place::new(0., 0., 0.).with_roll_deg(90.));
        assert!(half.y > 1.3 && half.x < 0.4, "{half}");
    }

    /// Cut into thin layers, a low thing was left without any body: each
    /// layer alone was low enough to step over.
    #[test]
    fn a_low_thing_in_thin_layers_still_stops_who_comes() {
        let low = Shape::box_at((0., 0.2, 0.), (0.8, 0.4, 0.8), rgb(200, 90, 90)).unwrap();
        let Footing::Body(boxes) = grown(&low, 5) else { panic!("no body") };
        assert_eq!(solids(&boxes, &Place::new(0., 0., 0.).with_scale(0.6)).count(), 5);
    }
}
