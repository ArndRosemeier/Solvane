//! Things that bend without a skeleton (a root, a stem, a sheet of linen):
//! one mesh with shapes it leans into. A frame only sets the weights, so
//! nothing is built while somebody looks on.
use super::*;
use engine::{
    anim::{MeshMorph, Skeleton, SkinMesh},
    glam::Vec4,
    AlbedoMap, MaterialMaps,
};
use std::sync::Arc;

/// The four points a tube hangs on (a cubic), where they rest.
pub type Hang = [Vec3; 4];

/// How much each of the four points draws the tube at `t`.
fn pull(t: f32) -> [f32; 4] {
    let s = 1. - t;
    [s * s * s, 3. * s * s * t, 3. * s * t * t, t * t * t]
}

pub fn along(hang: &Hang, t: f32) -> Vec3 {
    pull(t).iter().zip(hang).map(|(k, p)| *p * *k).sum()
}

/// The first part of `hang`, up to `t`, as a hang of its own: what has grown
/// of it so far.
pub fn grown(hang: &Hang, t: f32) -> Hang {
    let [a, b, c, d] = *hang;
    let (ab, bc, cd) = (a.lerp(b, t), b.lerp(c, t), c.lerp(d, t));
    let (abc, bcd) = (ab.lerp(bc, t), bc.lerp(cd, t));
    [a, ab, abc, abc.lerp(bcd, t)]
}

/// The look of a tube along its way: radius and colour at `t`.
pub struct Skin<'a> {
    pub sides: usize,
    pub rings: usize,
    pub radius: &'a dyn Fn(f32, f32) -> f32,
    pub color: &'a dyn Fn(f32) -> Color,
}

pub struct Supple {
    mesh: SkinMesh,
    shapes: Vec<(Vec<u32>, Vec<Vec3>, Vec<Vec3>)>,
}

impl Supple {
    pub fn new(albedo: Option<AlbedoMap>, maps: MaterialMaps) -> Self {
        let mesh = SkinMesh {
            positions: Default::default(),
            normals: Default::default(),
            colors: Default::default(),
            uvs: Default::default(),
            joints: Default::default(),
            weights: Default::default(),
            indices: Default::default(),
            double_sided: false,
            albedo,
            maps,
            material: "supple".into(),
            morphs: vec![],
            push: Default::default(),
        };
        Self { mesh, shapes: vec![] }
    }

    pub fn both_sides(mut self) -> Self {
        self.mesh.double_sided = true;
        self
    }

    pub fn shape(&mut self) -> usize {
        self.shapes.push(Default::default());
        self.shapes.len() - 1
    }

    pub fn point(&mut self, p: Vec3, n: Vec3, c: Color, uv: [f32; 2]) -> u32 {
        let m = &mut self.mesh;
        m.positions.push(p);
        m.normals.push(n);
        m.colors.push(Vec4::new(c.r, c.g, c.b, 1.));
        m.uvs.push(uv);
        m.joints.push([0; 4]);
        m.weights.push([1., 0., 0., 0.]);
        m.positions.len() as u32 - 1
    }

    /// Where `shape` takes a point at weight 1, from its rest.
    pub fn moves(&mut self, shape: usize, id: u32, by: Vec3, turn: Vec3) {
        let (ids, at, normals) = &mut self.shapes[shape];
        ids.push(id);
        at.push(by);
        normals.push(turn);
    }

    pub fn face(&mut self, a: u32, b: u32, c: u32) {
        self.mesh.indices.extend([a, b, c]);
    }

    /// Three shapes (x, y, z) for each of the last three points of a hang.
    pub fn handles(&mut self) -> usize {
        let first = self.shapes.len();
        self.shapes.resize_with(first + 9, Default::default);
        first
    }

    /// A tube that follows its hang; `handles` as given by [`Self::handles`].
    pub fn tube(&mut self, hang: &Hang, handles: usize, skin: &Skin<'_>) {
        let way = |k: usize| along(hang, k as f32 / skin.rings as f32);
        let tie = |k: usize| k as f32 / skin.rings as f32;
        self.sleeve(way, tie, handles, skin);
    }

    /// A twig that hangs on the tube at `t` and goes along with it.
    pub fn twig(&mut self, points: &[Vec3], t: f32, handles: usize, skin: &Skin<'_>) {
        self.sleeve(|k| points[k], |_| t, handles, skin);
    }

    fn sleeve(&mut self, way: impl Fn(usize) -> Vec3, tie: impl Fn(usize) -> f32, handles: usize, skin: &Skin<'_>) {
        let n = skin.rings;
        let first = self.mesh.positions.len() as u32;
        let step = skin.sides as u32 + 1;
        let mut side = (way(1) - way(0)).normalize().any_orthonormal_vector();
        for k in 0..=n {
            let ahead = (way((k + 1).min(n)) - way(k.saturating_sub(1))).normalize();
            side = (side - ahead * side.dot(ahead)).normalize();
            let up = ahead.cross(side);
            let t = k as f32 / n as f32;
            for j in 0..=skin.sides {
                let a = TAU * j as f32 / skin.sides as f32;
                let out = side * a.cos() + up * a.sin();
                let r = (skin.radius)(t, if j == skin.sides { 0. } else { a });
                let id = self.point(way(k) + out * r, out, (skin.color)(t), [j as f32 / skin.sides as f32, t]);
                for (h, pull) in pull(tie(k)).into_iter().skip(1).enumerate() {
                    for (axis, dir) in [X, Y, Z].into_iter().enumerate() {
                        self.moves(handles + 3 * h + axis, id, dir * pull, Vec3::ZERO);
                    }
                }
                if k > 0 && j > 0 {
                    let (b, d) = (id - 1, id - step);
                    self.face(d - 1, d, id);
                    self.face(d - 1, id, b);
                }
            }
        }
        // Both ends run to nothing or into something: a fan closes them.
        for (k, flip) in [(0, true), (n as u32, false)] {
            let ring = first + k * step;
            for j in 1..step - 2 {
                let (a, b, c) = (ring, ring + j, ring + j + 1);
                if flip {
                    self.face(a, c, b);
                } else {
                    self.face(a, b, c);
                }
            }
        }
    }

    /// A leaf on the tube at `t`: `out` along its middle, `up` its upper side,
    /// a little hollow, with teeth along the edge.
    pub fn leaf(&mut self, foot: Vec3, out: Vec3, up: Vec3, t: f32, handles: usize, color: Color) {
        let side = out.cross(up).normalize();
        let rows = 6;
        let mut last = [0; 3];
        for k in 0..=rows {
            let s = k as f32 / rows as f32;
            let wide = out.length() * 0.36 * (PI * (0.06 + 0.94 * s).powf(0.8)).sin().max(0.) * if k % 2 == 0 { 1. } else { 0.86 };
            let mid = foot + out * s - up * out.length() * 0.28 * s * s;
            let row = [-1., 0., 1.].map(|a: f32| {
                let p = mid + side * a * wide + up * wide * 0.35 * a * a;
                let tint = color.lerp(rgb(150, 178, 110), if a == 0. { 0.35 } else { 0. });
                let id = self.point(p, (up - side * a * 0.5).normalize(), tint, [0.5, s]);
                for (h, pull) in pull(t).into_iter().skip(1).enumerate() {
                    for (axis, dir) in [X, Y, Z].into_iter().enumerate() {
                        self.moves(handles + 3 * h + axis, id, dir * pull, Vec3::ZERO);
                    }
                }
                id
            });
            if k > 0 {
                for i in 0..2 {
                    self.face(last[i], last[i + 1], row[i + 1]);
                    self.face(last[i], row[i + 1], row[i]);
                }
            }
            last = row;
        }
    }

    pub fn finish(self) -> Arc<AnimatedModel> {
        let Self { mut mesh, shapes } = self;
        let names = (0..shapes.len()).map(|i| format!("lean_{i}")).collect();
        mesh.morphs = shapes
            .into_iter()
            .enumerate()
            .map(|(target, (ids, at, normals))| MeshMorph {
                target,
                vertices: ids.into(),
                positions: at.into(),
                normals: normals.into(),
            })
            .collect();
        let model = AnimatedModel {
            skeleton: Skeleton {
                joint_names: vec!["foot".into()],
                parents: vec![None],
                inverse_bind: vec![Mat4::IDENTITY],
                joint_node_indices: vec![0],
                root_transforms: vec![Mat4::IDENTITY],
            },
            meshes: vec![mesh],
            clips: vec![],
            bind_local: vec![(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE)],
            morph_targets: names,
            colliders: vec![],
            cloth: None,
        };
        model.prepare();
        Arc::new(model)
    }
}

/// The nine weights that bring a tube from the hang it was made in to `now`.
pub fn lean(rest: &Hang, now: &Hang, out: &mut [f32]) {
    for h in 0..3 {
        out[3 * h..3 * h + 3].copy_from_slice(&(now[h + 1] - rest[h + 1]).to_array());
    }
}

/// Supple things of one part, like [`Cast`] for stiff ones.
#[derive(Default)]
pub struct Puppets {
    ready: VecDeque<(Arc<AnimatedModel>, Place)>,
    ids: Vec<EntityId>,
}

impl Puppets {
    pub fn add(&mut self, model: &Arc<AnimatedModel>, at: Place) -> usize {
        self.ready.push_back((model.clone(), at));
        self.ready.len() - 1
    }

    pub fn enter(&mut self, world: &mut World, some: usize) -> EngineResult<bool> {
        for _ in 0..some {
            let Some((model, at)) = self.ready.pop_front() else { break };
            let id = world.spawn_animated_shared(model, at)?;
            self.ids.push(id);
            world.set_exterior(id, true)?;
        }
        Ok(self.ready.is_empty())
    }

    pub fn all(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.ids.iter().copied()
    }

    pub fn put(&self, world: &mut World, k: usize, at: Place) -> EngineResult<()> {
        world.set_place(self.ids[k], at)
    }

    pub fn lean(&self, world: &mut World, k: usize, weights: &[f32]) -> EngineResult<()> {
        world.set_morph_weights(self.ids[k], weights)
    }

    pub fn show(&self, world: &mut World, k: usize, seen: bool) -> EngineResult<()> {
        world.set_unseen(self.ids[k], !seen)
    }

    pub fn leave(&mut self, world: &mut World) {
        self.ready.clear();
        for id in self.ids.drain(..) {
            world.despawn(id);
        }
    }
}
