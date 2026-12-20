//! Closed, bevelled plate work in centimetres. A plate shares a single
//! skinned rivet with its host, so the metal never stretches across a joint.

use engine::{anim::SkinMesh, glam::Vec3};

pub(super) fn blank() -> SkinMesh {
    SkinMesh {
        positions: Default::default(),
        normals: Default::default(),
        colors: Default::default(),
        indices: Default::default(),
        joints: Default::default(),
        weights: Default::default(),
        uvs: Default::default(),
        push: Default::default(),
        double_sided: false,
        albedo: None,
        maps: engine::MaterialMaps {
            metallic: 0.46,
            roughness: 0.36,
            ..Default::default()
        },
        morphs: vec![],
        material: "armour_relief".into(),
    }
}

pub(super) struct Forge<'a> {
    pub mesh: &'a mut SkinMesh,
    pub host: &'a SkinMesh,
    pub scale: f32,
    pub pin: usize,
    pub dye: Vec3,
    pub rim: Vec3,
}

// Profiles run counterclockwise, from the point at the top.
pub(super) type Profile = &'static [(f32, f32)];
pub(super) const KITE: Profile = &[(0., 1.), (-1., 0.22), (0., -1.), (1., 0.22)];
pub(super) const LEAF: Profile = &[
    (0., 1.),
    (-0.88, 0.12),
    (-1., -0.44),
    (0., -1.),
    (1., -0.44),
    (0.88, 0.12),
];
pub(super) const SHELL: Profile = &[
    (0., 1.),
    (-1., 0.56),
    (-0.85, -0.38),
    (-0.5, -0.82),
    (0., -1.),
    (0.5, -0.82),
    (0.85, -0.38),
    (1., 0.56),
];
pub(super) const SHIELD: Profile = &[
    (-0.65, 1.),
    (-1., 0.6),
    (-0.92, -0.4),
    (0., -1.),
    (0.92, -0.4),
    (1., 0.6),
    (0.65, 1.),
];

impl Forge<'_> {
    /// Pick a real, visible rivet. Shared accessors can contain an entire
    /// outfit, and the fitter may have hidden part of the garment.
    pub fn anchor(&mut self, target: Vec3) -> Vec3 {
        let p = &self.host.positions;
        self.pin = self
            .host
            .indices
            .iter()
            .map(|&i| i as usize)
            .min_by(|&a, &b| {
                p[a].distance_squared(target)
                    .total_cmp(&p[b].distance_squared(target))
            })
            .expect("visible shell");
        p[self.pin]
    }

    fn face(&mut self, points: &[Vec3], colour: Vec3) {
        let start = self.mesh.positions.len() as u32;
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        for &p in points {
            self.mesh
                .positions
                .push(self.host.positions[self.pin] + p * self.scale);
            self.mesh.normals.push(normal);
            self.mesh.colors.push(colour.extend(1.));
            self.mesh.joints.push(self.host.joints[self.pin]);
            self.mesh.weights.push(self.host.weights[self.pin]);
            self.mesh.uvs.push([0., 0.]);
        }
        for i in 2..points.len() as u32 {
            self.mesh.indices.extend([start, start + i - 1, start + i]);
        }
    }

    /// The plane is defined by two half axes. 'out' chooses which side
    /// carries the inlay, including on mirrored limbs and the back.
    pub fn plate(
        &mut self,
        shape: Profile,
        center: Vec3,
        u: Vec3,
        v: Vec3,
        out: Vec3,
        depth: f32,
        colour: Vec3,
    ) {
        let normal = u.cross(v).normalize();
        let reverse = normal.dot(out) < 0.;
        let relief = normal * if reverse { -depth } else { depth };
        let point = |i: usize| {
            let (x, y) = shape[if reverse { shape.len() - 1 - i } else { i }];
            u * x + v * y
        };
        for i in 0..shape.len() {
            let a = point(i);
            let b = point((i + 1) % shape.len());
            let inset = |p: Vec3| center + p * 0.83 + relief * 0.36;
            self.face(&[center + a, center + b, inset(b), inset(a)], self.rim);
            self.face(&[inset(a), inset(b), center + relief], colour);
            self.face(
                &[center + b, center + a, center - relief * 0.58],
                colour * 0.68,
            );
        }
    }
}
