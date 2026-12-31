//! Stone as a mason leaves it: blocks a little out of true with their edges
//! knocked off in flat breaks, never rounded. Shared by the castings of the
//! Undercroft and of the Quarry.
use super::*;
use engine::anim::sample_joint_matrices;
use solvane_areas::noise::Rng;
use std::path::Path;

/// Planes that touch: closer than this a cut takes nothing off.
const GRAZE_M: f32 = 1e-4;
/// Twice the size of the least triangle worth drawing.
const NO_FACE_M2: f32 = 1e-5;

/// The axes of a thing turned by `yaw_deg` about the upright.
pub(crate) fn axes(yaw_deg: f32) -> [Vec3; 3] {
    let m = Place::new(0., 0., 0.).with_yaw_deg(yaw_deg).to_matrix();
    [X, Y, Z].map(|a| m.transform_vector3(a))
}

/// The axes of a thing that came to rest as it fell: turned any way about the
/// upright and tipped by up to `tip_deg`. In a heap no two tops lie in one plane.
pub(crate) fn tumbled(tip_deg: f32, rng: &mut Rng) -> [Vec3; 3] {
    let m = Place::new(0., 0., 0.)
        .with_yaw_deg(rng.range([0., 360.]))
        .with_pitch_deg(rng.range([-tip_deg, tip_deg]))
        .with_roll_deg(rng.range([-tip_deg, tip_deg]))
        .to_matrix();
    [X, Y, Z].map(|a| m.transform_vector3(a))
}

/// A solid with flat faces, cut down plane by plane.
pub(crate) struct Cut {
    faces: Vec<Vec<Vec3>>,
}

impl Cut {
    /// Of the faces of a closed shape without hollows, each walked
    /// counter-clockwise as seen from outside.
    pub fn of(faces: Vec<Vec<Vec3>>) -> Self {
        Self { faces }
    }

    /// Knock off what lies outermost along `n`: `share` of its breadth there.
    pub fn knock(&mut self, n: Vec3, share: f32) {
        let n = n.normalize();
        let along = self.faces.iter().flatten().map(|p| n.dot(*p));
        let (low, high) = along.fold((f32::MAX, f32::MIN), |(a, b), d| (a.min(d), b.max(d)));
        self.cut(n, high - (high - low) * share);
    }

    fn boxed(h: Vec3) -> Self {
        let face = |n: Vec3, u: Vec3| {
            let v = n.cross(u);
            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(a, b)| (n + u * a + v * b) * h)
                .to_vec()
        };
        Self {
            faces: vec![
                face(X, Y),
                face(-X, Y),
                face(Y, Z),
                face(-Y, Z),
                face(Z, X),
                face(-Z, X),
            ],
        }
    }

    /// Take off everything past the plane `n·p = reach`.
    fn cut(&mut self, n: Vec3, reach: f32) {
        let mut rim: Vec<Vec3> = vec![];
        for face in &mut self.faces {
            let mut kept = Vec::with_capacity(face.len() + 1);
            for (i, &a) in face.iter().enumerate() {
                let b = face[(i + 1) % face.len()];
                let (da, db) = (n.dot(a) - reach, n.dot(b) - reach);
                if da <= GRAZE_M {
                    kept.push(a);
                }
                if (da > GRAZE_M) != (db > GRAZE_M) {
                    let p = a + (b - a) * (da / (da - db)).clamp(0., 1.);
                    kept.push(p);
                    rim.push(p);
                }
            }
            *face = kept;
        }
        self.faces.retain(|f| f.len() > 2);
        if rim.len() < 3 {
            return;
        }
        let mid = rim.iter().sum::<Vec3>() / rim.len() as f32;
        let u = n.any_orthonormal_vector();
        let v = n.cross(u);
        rim.sort_by(|a, b| {
            let turn = |p: &Vec3| (*p - mid).dot(v).atan2((*p - mid).dot(u));
            turn(a).total_cmp(&turn(b))
        });
        rim.dedup_by(|a, b| a.distance_squared(*b) < 1e-8);
        if rim.len() > 2 {
            self.faces.push(rim);
        }
    }

    /// Into a mesh, centred on `c` along `axes`, each face in its colour.
    /// Laid along left-handed axes the block stands mirrored: every face is
    /// then walked the other way, or it would look in.
    pub fn lay(&self, m: &mut Mesh, c: Vec3, axes: [Vec3; 3], color: impl Fn(usize) -> Color) -> EngineResult<()> {
        let mirrored = axes[0].cross(axes[1]).dot(axes[2]) < 0.;
        for (k, face) in self.faces.iter().enumerate() {
            let ids = (face.iter())
                .map(|p| {
                    let id = m.add_point(c + axes[0] * p.x + axes[1] * p.y + axes[2] * p.z)?;
                    m.set_point_color(id, color(k))?;
                    Ok(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            for i in 1..ids.len() - 1 {
                // Where a cut runs along an edge three points lie in line:
                // no face, and it would be lit from anywhere.
                if (face[i] - face[0]).cross(face[i + 1] - face[0]).length() < NO_FACE_M2 {
                    continue;
                }
                let (a, b) = if mirrored { (i + 1, i) } else { (i, i + 1) };
                m.add_triangle(ids[0], ids[a], ids[b])?;
            }
        }
        Ok(())
    }
}

/// How roughly a block was dressed.
#[derive(Clone, Copy)]
pub(crate) struct Dress {
    /// How deep its edges are broken, m.
    pub chip_m: f32,
    /// The share of its edges that are.
    pub worn: f32,
}

pub(crate) const SAWN: Dress = Dress { chip_m: 0.05, worn: 0.5 };
pub(crate) const SPLIT: Dress = Dress { chip_m: 0.16, worn: 0.85 };

/// One block, half sizes `h` along `axes`, centred on `c`.
pub(crate) fn block(
    m: &mut Mesh,
    c: Vec3,
    axes: [Vec3; 3],
    h: Vec3,
    color: Color,
    dress: Dress,
    rng: &mut Rng,
) -> EngineResult<()> {
    #[cfg(test)]
    {
        let long = axes[0] * h.x + axes[1] * h.y + axes[2] * h.z;
        crate::flicker::note(&[c - long, c + long], 0.02);
    }
    let mut s = Cut::boxed(h);
    let most = h.min_element() * 0.45;
    let chip = |rng: &mut Rng, share: f32| (dress.chip_m * rng.range([0.35, 1.3]) * share).min(most);
    // The twelve edges: a slanting break along each that was knocked.
    for (a, b, c) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
        for (sa, sb) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            if rng.f32() > dress.worn {
                continue;
            }
            let n = (a * sa + b * sb * rng.range([0.6, 1.5]) + c * rng.range([-0.03, 0.03])).normalize();
            let corner = n.abs().dot(h);
            s.cut(n, corner - chip(rng, 0.7));
        }
    }
    for i in 0..8 {
        if rng.f32() > dress.worn * 0.6 {
            continue;
        }
        let side = |bit: usize| if i >> bit & 1 == 0 { -1. } else { 1. };
        let n = Vec3::new(
            side(0) * rng.range([0.5, 1.3]),
            side(1) * rng.range([0.5, 1.3]),
            side(2) * rng.range([0.5, 1.3]),
        )
        .normalize();
        s.cut(n, n.abs().dot(h) - chip(rng, 2.2));
    }
    s.lay(m, c, axes, |_| color)
}

/// A long splinter snapped off at a slant, its foot at `foot` and its tip
/// `long` metres along `axes[1]`: flat faces that narrow unevenly, each a
/// shade of its own between `dark` and `bright`.
pub(crate) fn splinter(
    m: &mut Mesh,
    foot: Vec3,
    axes: [Vec3; 3],
    (long, wide): (f32, f32),
    [dark, bright]: [Color; 2],
    rng: &mut Rng,
) -> EngineResult<()> {
    let h = Vec3::new(wide * rng.range([0.42, 0.55]), long * 0.5, wide * rng.range([0.3, 0.5]));
    let mut s = Cut::boxed(h);
    // Its long faces: leaning in towards the tip, some from halfway up only.
    let turn = rng.range([0.0, std::f32::consts::TAU]);
    for i in 0..7 {
        let a = turn + (i as f32 + rng.range([-0.3, 0.3])) * std::f32::consts::TAU / 7.0;
        let lean = rng.range([0.04, 0.2]) * wide / long * 6.0;
        let n = Vec3::new(a.cos(), lean, a.sin()).normalize();
        // Where the face meets the axis' side at the foot and at the tip.
        s.cut(n, wide * rng.range([0.24, 0.4]) - n.y * h.y * rng.range([0.0, 0.7]));
    }
    // The break across its tip.
    let n = Vec3::new(rng.range([-1.0, 1.0]), rng.range([0.5, 0.9]), rng.range([-1.0, 1.0])).normalize();
    s.cut(n, n.y * h.y * rng.range([0.72, 0.9]));
    let shades: Vec<f32> = (0..s.faces.len()).map(|_| rng.f32()).collect();
    s.lay(m, foot + axes[1] * h.y, axes, |i| dark.lerp(bright, shades[i]))
}

/// A face of broken rock: it starts at `foot`, runs along `u` and up `w`
/// and looks along `out`.
pub(crate) struct Face {
    pub foot: Vec3,
    pub u: Vec3,
    pub w: Vec3,
    pub long: f32,
    pub high: f32,
}

/// Blocks jointed along one strike and tilted by one dip: some have fallen
/// out, so the next ones stand proud.
pub(crate) fn broken(
    rng: &mut Rng,
    [rock, ore, crystals]: [&mut Mesh; 3],
    f: &Face,
    cell: f32,
    free: impl Fn(Vec3) -> bool,
    lode_at: impl Fn(Vec3) -> Lode,
) -> EngineResult<()> {
    let out = f.u.cross(f.w);
    let rows = (f.high / (cell * 0.72)).ceil() as i32;
    let cols = (f.long / cell).ceil() as i32;
    for row in 0..=rows {
        for col in 0..=cols {
            let shift = if row % 2 == 0 { 0. } else { 0.5 };
            let along = (col as f32 + shift + rng.range([-0.16, 0.16])) * cell;
            let up = (row as f32 + rng.range([-0.12, 0.12])) * cell * 0.72;
            let proud = rng.f32().powi(2) * cell * 0.62 - cell * 0.42;
            let c = f.foot + f.u * along.min(f.long) + f.w * up.min(f.high) + out * proud;
            let half = Vec3::new(rng.range([0.52, 0.74]), rng.range([0.38, 0.56]), rng.range([0.5, 0.7])) * cell;
            if !free(c) {
                continue;
            }
            let dip = Quat::from_axis_angle(out, 0.24 + rng.range([-0.09, 0.09]))
                * Quat::from_axis_angle(f.w, 0.3 + rng.range([-0.2, 0.2]))
                * Quat::from_axis_angle(f.u, rng.range([-0.16, 0.1]));
            let shade = rng.range([0.62, 1.]);
            let axes = [dip * f.u, dip * f.w, dip * out];
            let dress = Dress { chip_m: cell * 0.12, worn: 0.75 };
            let lode = lode_at(c);
            let m = if matches!(lode, Lode::None) { &mut *rock } else { &mut *ore };
            block(m, c, axes, half, lode.dye(shade), dress, rng)?;
            if !matches!(lode, Lode::None) {
                // Ore breaks small: lumps stand out of the seam at every slant.
                for _ in 0..7 {
                    let (s, t) = (rng.range([-0.85, 0.85]), rng.range([-0.85, 0.85]));
                    let p = c + axes[2] * half.z * 0.96 + axes[0] * s * half.x + axes[1] * t * half.y;
                    let turn = Quat::from_axis_angle(axes[2], rng.range([0., 3.])) * Quat::from_axis_angle(axes[0], rng.range([-0.7, 0.7]));
                    let size = Vec3::new(rng.range([0.1, 0.3]), rng.range([0.08, 0.22]), rng.range([0.08, 0.2])) * (cell / 1.5).min(1.);
                    let dress = Dress { chip_m: size.min_element() * 0.5, worn: 1. };
                    block(&mut *ore, p, axes.map(|a| turn * a), size, lode.dye(rng.range([0.75, 1.])), dress, rng)?;
                }
            }
            if matches!(lode, Lode::Gold) {
                // Crystals grow out of the seam, square as pyrite is.
                for _ in 0..8 {
                    let p = c + axes[2] * (half.z + 0.06) + axes[0] * rng.range([-0.8, 0.8]) * half.x + axes[1] * rng.range([-0.8, 0.8]) * half.y;
                    let turn = Quat::from_rotation_y(rng.range([0., 3.])) * Quat::from_rotation_x(rng.range([0., 3.]));
                    let size = Vec3::splat(rng.range([0.035, 0.12]));
                    crate::dungeon::add_turned_box(crystals, p, [Vec3::X, Vec3::Y, Vec3::Z].map(|a| turn * a), size, rgb(255, 200, 84))?;
                }
            }
        }
    }
    Ok(())
}

/// What runs through the rock at a place.
pub(crate) enum Lode {
    None,
    Iron,
    Gold,
}

impl Lode {
    fn dye(&self, shade: f32) -> Color {
        let [r, g, b] = match self {
            Self::None => [255., 250., 246.],
            Self::Iron => [255., 176., 150.],
            Self::Gold => [255., 214., 120.],
        }
        .map(|c| (c * shade) as u8);
        rgb(r, g, b)
    }
}

/// The stone of a lining (`<name>_wall` or `<name>_floor`), so that what is
/// built of it matches the walls it stands against.
pub(crate) fn stone_of(set: &str, tile_m: f32, part: &mut Mesh) -> EngineResult<()> {
    if part.face_count() == 0 {
        return Ok(());
    }
    crate::material_assets::layer(crate::land::textures_dir().join(set), tile_m)?.apply_triplanar(part)
}

/// A six-sided column of basalt as it broke off: `r` from its middle to a
/// face and `h` along `axes[1]` from `foot`, its top a slanting break.
pub(super) fn column(m: &mut Mesh, foot: Vec3, axes: [Vec3; 3], [r, h]: [f32; 2], color: Color, rng: &mut Rng) -> EngineResult<()> {
    let corner = r / (PI / 6.).cos();
    #[cfg(test)]
    crate::flicker::note(&[foot, foot + axes[1] * h], r);
    let mut s = Cut::boxed(Vec3::new(r, h * 0.5, corner));
    for (x, z) in [(0.5, 0.866), (0.5, -0.866), (-0.5, 0.866), (-0.5, -0.866)] {
        s.cut(Vec3::new(x, 0., z), r * rng.range([0.94, 1.]));
    }
    // Broken across, and a splinter off the high side.
    for (lean, share) in [(rng.range([0.1, 0.45]), 0.9), (rng.range([0.7, 1.4]), 0.75)] {
        let way = Vec2::from_angle(rng.range([0., TAU]));
        let n = Vec3::new(way.x * lean, 1., way.y * lean).normalize();
        s.cut(n, n.y * h * 0.5 + r * lean * share * 0.5);
    }
    let shades: Vec<Color> = (0..s.faces.len()).map(|_| super::forms::dimmed(color, rng.range([0.82, 1.12]))).collect();
    s.lay(m, foot + axes[1] * h * 0.5, axes, |k| shades[k])
}

/// A creature caught in the middle of `clip` and turned to stone.
pub(super) fn petrified(
    creature: &str,
    clip: &str,
    at_s: f32,
    scale: f32,
    color: Color,
) -> EngineResult<Mesh> {
    let root = crate::game_root();
    let file = root.join(format!("assets/creatures/{creature}.glb"));
    posed((&file, &root), clip, at_s, scale, color)
}

/// The same of a model `file` under the folder `root`.
pub(super) fn posed(
    (file, root): (&Path, &Path),
    clip: &str,
    at_s: f32,
    scale: f32,
    color: Color,
) -> EngineResult<Mesh> {
    let model = AnimatedModel::load_with(file, root, &EngineLimits::default())?;
    let clip = (model.clip_names().position(|n| n == clip))
        .ok_or_else(|| bad(format!("{} has no clip {clip:?}", file.display())))?;
    let pose = sample_joint_matrices(&model, clip, at_s);
    let mut out = Mesh::new();
    for part in &model.meshes {
        let mut ids = Vec::with_capacity(part.positions.len());
        for i in 0..part.positions.len() {
            let (at, n) = bent(part, &pose, i);
            let id = out.add_point(at * scale)?;
            out.set_point_color(id, color)?;
            out.set_point_normal(id, n)?;
            ids.push(id);
        }
        let whole = without_scraps(&part.positions, &part.indices);
        for t in whole.chunks_exact(3) {
            out.add_triangle(ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize])?;
        }
    }
    Ok(out)
}

/// A model `file` under the folder `root` in the middle of `clip`, with its own colours and maps.
pub(crate) fn posed_as_it_is((file, root): (&Path, &Path), clip: &str, at_s: f32) -> EngineResult<Vec<Mesh>> {
    let model = AnimatedModel::load_with(file, root, &EngineLimits::default())?;
    let clip = (model.clip_names().position(|n| n == clip))
        .ok_or_else(|| bad(format!("{} has no clip {clip:?}", file.display())))?;
    let pose = sample_joint_matrices(&model, clip, at_s);
    let mesh = |part: &engine::anim::SkinMesh| {
        let mut out = Mesh::new();
        let mut ids = Vec::with_capacity(part.positions.len());
        for i in 0..part.positions.len() {
            let (at, n) = bent(part, &pose, i);
            let id = out.add_point(at)?;
            out.set_point_normal(id, n)?;
            if let Some(uv) = part.uvs.get(i) {
                out.set_point_uv(id, *uv)?;
            }
            ids.push(id);
        }
        for t in part.indices.chunks_exact(3) {
            out.add_triangle(ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize])?;
        }
        if let Some(map) = &part.albedo {
            out.set_albedo_map(map.clone())?;
        }
        out.set_material_maps(part.maps.clone())?;
        Ok(out)
    };
    model.meshes.iter().map(mesh).collect()
}

/// Point `i` of a model's `part` in a `pose`, and its normal.
fn bent(part: &engine::anim::SkinMesh, pose: &[Mat4], i: usize) -> (Vec3, Vec3) {
    let (mut at, mut n) = (Vec3::ZERO, Vec3::ZERO);
    for (j, w) in part.joints[i].iter().zip(part.weights[i]) {
        let joint = &pose[*j as usize];
        at += joint.transform_point3(part.positions[i]) * w;
        n += joint.transform_vector3(part.normals[i]) * w;
    }
    (at, n.normalize_or(Y))
}

/// A creature caught in the middle of `clip` in its own skin: for what shows itself for a
/// moment only and needs no life of its own.
pub(in crate::dungeon) fn caught((file, root): (&Path, &Path), clip: &str, at_s: f32, scale: f32) -> EngineResult<Mesh> {
    let model = AnimatedModel::load_with(file, root, &EngineLimits::default())?;
    let n = (model.clip_names().position(|n| n == clip)).ok_or_else(|| bad(format!("{} has no clip {clip:?}", file.display())))?;
    let [part] = &model.meshes[..] else { return Err(bad(format!("{} is not one mesh", file.display()))) };
    in_its_skin(part, &sample_joint_matrices(&model, n, at_s), scale, Vec3::ZERO)
}

/// The file of a dead animal's model, and the folder its pictures lie under.
pub(crate) fn file_of(of: &solvane_rules::prey::Remains) -> (std::path::PathBuf, std::path::PathBuf) {
    let root = crate::game_root();
    if of.model.contains('/') {
        let assets = root.join("../assets");
        (assets.join(&of.model), assets)
    } else {
        (root.join("assets/creatures").join(&of.model), root)
    }
}

/// A dead body presses this deep into the grass (m).
const LIES_IN_M: f32 = 0.05;

/// A dead animal as it lies at the end of its clip, in its own skin: all its parts, over the middle of its place.
pub fn remains_of(of: &solvane_rules::prey::Remains) -> EngineResult<Vec<Mesh>> {
    let (file, root) = file_of(of);
    let mut model = AnimatedModel::load_with(&file, &root, &EngineLimits::default())?;
    if of.clip.starts_with("falls ") {
        let rig = engine::LifeRig::of(&model);
        let stands = model.clip_names().find(|n| n.eq_ignore_ascii_case("idle")).map(str::to_owned);
        let stands = stands.ok_or_else(|| bad(format!("{} has no idle clip to fall from", file.display())))?;
        crate::bodies::falls(&mut model, &rig, &stands)?;
    }
    let n = (model.clip_names().position(|n| n == of.clip)).ok_or_else(|| bad(format!("{} has no clip {:?}", file.display(), of.clip)))?;
    let pose = sample_joint_matrices(&model, n, (model.clips[n].duration - 0.02).max(0.0));
    // The clip leaves it beside its place and a little over the ground: put it down.
    let points = model.meshes.iter().flat_map(|part| (0..part.positions.len()).map(|i| bent(part, &pose, i).0));
    let (lo, hi) = points.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
    let mid = (lo + hi) * 0.5;
    let down = Vec3::new(-mid.x, -lo.y - LIES_IN_M, -mid.z);
    model.meshes.iter().map(|part| in_its_skin(part, &pose, 1.0, down)).collect()
}

fn in_its_skin(part: &engine::anim::SkinMesh, pose: &[Mat4], scale: f32, by: Vec3) -> EngineResult<Mesh> {
    let (mut out, mut ids) = (Mesh::new(), Vec::with_capacity(part.positions.len()));
    for i in 0..part.positions.len() {
        let (at, normal) = bent(part, pose, i);
        let id = out.add_point(at * scale + by)?;
        out.set_point_normal(id, normal)?;
        out.set_point_uv(id, part.uvs[i])?;
        ids.push(id);
    }
    for t in part.indices.chunks_exact(3) {
        out.add_triangle(ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize])?;
    }
    if let Some(albedo) = part.albedo.clone() {
        out.set_albedo_map(albedo)?;
    }
    out.set_material_maps(part.maps.clone())?;
    Ok(out)
}

/// The triangles of a model without its loose scraps: a tuft or a strap end
/// that swings beside the living body would hang in the air beside a statue.
fn without_scraps(points: &[Vec3], indices: &[u32]) -> Vec<u32> {
    const SCRAP: usize = 48;
    // Points in one place belong together, whatever their normals and uvs.
    let mut first = std::collections::HashMap::new();
    let mut parent: Vec<usize> = (0..points.len())
        .map(|i| *first.entry((points[i] * 1e4).round().as_ivec3()).or_insert(i))
        .collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for t in indices.chunks_exact(3) {
        let a = root(&mut parent, t[0] as usize);
        for v in &t[1..] {
            let b = root(&mut parent, *v as usize);
            parent[b] = a;
        }
    }
    let mut size = vec![0; points.len()];
    for t in indices.chunks_exact(3) {
        size[root(&mut parent, t[0] as usize)] += 1;
    }
    let kept = indices.chunks_exact(3).filter(|t| size[root(&mut parent, t[0] as usize)] >= SCRAP);
    kept.flatten().copied().collect()
}

/// A room of the warren in its own axes: where it stands and its half sizes
/// (across, height, along).
pub(super) struct Hall {
    pub home: Place,
    pub half: Vec3,
    pub pillars: Vec<[f32; 2]>,
}

impl Hall {
    pub fn of(w: &Warren, id: &str) -> EngineResult<Self> {
        let piece = (w.file().pieces.iter().find(|p| p.id == id))
            .ok_or_else(|| bad(format!("{}: no room {id:?}", w.id())))?;
        let PieceKind::Chamber { at, size, yaw_deg, pillars, .. } = &piece.kind else {
            return Err(bad(format!("{id:?} is not a room")));
        };
        Ok(Self {
            home: Place::new(at[0], at[1], at[2]).with_yaw_deg(*yaw_deg),
            half: Vec3::from_array(*size),
            pillars: (pillars.iter().flatten())
                .map(|p| [p[0] * size[0], p[1] * size[2]])
                .collect(),
        })
    }

    pub fn world(&self, local: Vec3) -> Vec3 {
        self.home.to_matrix().transform_point3(local)
    }

    pub fn place(&self, local: Vec3, yaw_deg: f32) -> Place {
        let p = self.world(local);
        Place::new(p.x, p.y, p.z).with_yaw_deg(self.home.yaw_degrees + yaw_deg)
    }

    /// Spots `every` metres along both long walls where nothing `wide`
    /// opens: the point on the wall's foot, facing into the room.
    pub fn wall_spots(&self, w: &Warren, every: f32, wide: f32, inset: f32) -> Vec<Place> {
        let mut spots = vec![];
        for k in BOTH {
            let n = ((self.half.z * 2. - 1.) / every) as usize;
            for i in 0..n {
                let z = (i as f32 + 0.5 - n as f32 * 0.5) * every;
                let shut = [-0.5, -0.25, 0., 0.25, 0.5].iter().all(|t| {
                    [1.2, 2.6].iter().all(|y| {
                        let q = Vec3::new(k * (self.half.x + 1.6), *y, z + t * wide);
                        w.open(self.world(q).to_array()) < 0.
                    })
                });
                if shut {
                    let at = Vec3::new(k * (self.half.x - inset), 0., z);
                    spots.push(self.place(at, -90. * k));
                }
            }
        }
        spots
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_block_stays_closed_and_inside_its_box() -> EngineResult<()> {
        let mut rng = Rng::new(7);
        for _ in 0..20 {
            let mut m = Mesh::new();
            let h = Vec3::new(1.2, 0.5, 0.8);
            block(&mut m, Vec3::ZERO, [X, Y, Z], h, iron(), SPLIT, &mut rng)?;
            let (lo, hi) = m.bounds().unwrap();
            assert!((lo + h).min_element() > -0.01 && (h - hi).min_element() > -0.01, "{lo} {hi}");
            assert!(m.face_count() > 12, "no edge was knocked");
        }
        Ok(())
    }

    #[test]
    fn a_block_looks_out_along_any_axes() -> EngineResult<()> {
        for ax in [[X, Y, Z], [X, Y, -Z], [Z, Y, X]] {
            let mut m = Mesh::new();
            let h = Vec3::new(1.2, 0.5, 0.8);
            block(&mut m, Vec3::ZERO, ax, h, iron(), SPLIT, &mut Rng::new(7))?;
            splinter(&mut m, Vec3::X * 9., ax, (3., 0.6), [iron(); 2], &mut Rng::new(8))?;
            assert_eq!(engine::inside_out::find(&m.build()), [], "{ax:?}");
        }
        Ok(())
    }

    /// Whoever lives in a place stands clear of what was built there, and so
    /// do the caches, levers and signs one has to reach.
    #[test]
    #[ignore = "slow: builds every casting of both places"]
    fn nobody_stands_inside_a_set_piece() -> EngineResult<()> {
        let data = solvane_base::repo::data();
        let file = crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
        let only = crate::faults::Only::whole("DUNGEON");
        let mut stuck = vec![];
        for w in Warren::load_all(&data.join("dungeons")).unwrap() {
            if ![
                "ash_well_cisterns",
                "barrow_hill",
                "amber_weir_cistern",
                "bellkeepers_rest",
                "boiler_sink",
                "briarjaw_hollow",
                "caravan_pool_grotto",
                "crocodile_bend_sinkhole",
                "drowned_dynamo",
                "emberweb_rift",
                "greybough_deep",
                "hall_of_the_frost_thane",
                "griffin_shelf",
                "hollow_sun",
                "korrath_basalt_sump",
                "low_shift",
                "duskhollow_undercroft",
                "mirelles_flooded_dig",
                "mist_ferry_cellars",
                "old_mariners_barrow_delve",
                "quarry_of_ur_korrath",
                "root_maw_abyss",
                "saint_veyn_wards",
                "saltwick_cut",
                "the_lost_assay",
                "sea_cliff_roosts",
                "silk_salt",
                "silkroot_grotto",
                "split_tooth_ravine",
                "sunken_forge_of_bel_khaz",
                "pyre_field_catacombs",
                "the_copper_lode",
                "the_ash_vault",
                "the_blind_mint",
                "the_mill_race",
                "the_sunken_lens",
                "sunken_vanes_crossing",
                "the_drowning_sink",
                "ziggurat_of_the_shattered_fang",
                "undercroft_cisterns",
                "underways",
                "vault_of_the_pale_conclave",
                "the_sheared_spire",
                "underways",
            ].contains(&w.id())
                || !only.wants(w.id())
            {
                continue;
            }
            let looks = crate::dungeon::DungeonLooks::load(&data.join("looks/dungeons"), w.id())?;
            let (mut batches, mut lamps, mut stops) = (vec![], vec![], vec![]);
            let pit = w.file().pit.as_ref();
            let land = |x: f32, z: f32| pit.map_or(130., |p| p.height(x, z, 126.));
            super::super::prepare(&w, &looks, &land, &mut batches, &mut lamps, &mut stops)?;
            // (The ravine's trunks need the real land to reach across it.)
            if w.id() != "split_tooth_ravine" {
                super::super::built(looks.entrance_style, &w, &land, &mut batches, &mut lamps, &mut stops)?;
            }
            let mut clear = |what: String, at: [f32; 3], berth: f32| {
                for (place, half) in &stops {
                    // A lid lies on its own boat.
                    if flat::dist(place.position, at) < 0.01 {
                        continue;
                    }
                    let q = place.to_matrix().inverse().transform_point3(Vec3::from_array(at) + Y);
                    let out = (q.abs() - *half).max(Vec3::ZERO);
                    if out.y < 0.6 && out.x.hypot(out.z) < berth {
                        stuck.push(format!("{what} at {at:?} in {place:?} {half}"));
                    }
                }
            };
            for nest in &file.maps[w.id()].nests {
                clear(nest.id.clone(), nest.at, 0.9);
                for m in nest.broods.iter().flatten() {
                    let at = [nest.at[0] + m.at[0], nest.at[1], nest.at[2] + m.at[1]];
                    clear(format!("who comes out of {}", nest.id), at, 0.4);
                }
            }
            for camp in &file.maps[w.id()].camps {
                for i in 0..camp.mobs.len() {
                    let ([x, z], y) = camp.home(i);
                    let y = y.unwrap_or_else(|| land(x, z));
                    clear(format!("{} {i}", camp.id), [x, y, z], 0.5);
                }
                let route = camp.patrol.iter().flat_map(|p| &p.route);
                for (i, q) in route.enumerate() {
                    let (x, z) = (camp.at[0] + q[0], camp.at[1] + q[1]);
                    let y = camp.y.unwrap_or_else(|| land(x, z));
                    clear(format!("{} walks to {i}", camp.id), [x, y, z], 0.5);
                }
            }
        }
        assert!(stuck.is_empty(), "{}", stuck.join("\n"));
        Ok(())
    }
}
