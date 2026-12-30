//! The training dojo's room (target: `calibration/dojo/reference/paint_1.webp`):
//! dark worn boards, a field of tatami with cloth borders, limewashed walls
//! between dark timber posts and beams, lattice screens, racks of staves and
//! practice swords, benches with folded cloth, barrels and crates, paper
//! lanterns on cords, and a sunlit garden through the far doorway.
//!
//! Built on a background thread while the game loads ([`start`]): the
//! texture sets, the meshes and their preparation. The dojo spawns the
//! pieces once they are ready ([`Piece`]), all in its own space.

use engine::parallel::Job;
use engine::prelude::*;
use engine::{AlbedoMap, MaterialMaps};
use std::path::{Path, PathBuf};

/// One prepared part of the room and where it stands (room coordinates:
/// the bench's origin, +Z towards the garden).
pub struct Piece {
    pub mesh: PreparedMesh,
    pub at: Vec3,
}

/// The room's walls: x across, z from behind the copy to the far wall.
pub(crate) const X0: f32 = -9.0;
pub(crate) const X1: f32 = 9.0;
pub(crate) const Z0: f32 = -7.0;
pub(crate) const Z1: f32 = 16.0;
/// The ceiling's underside.
pub(crate) const CEILING: f32 = 5.3;
/// The doorway in the far wall: half its width and its height.
const DOOR_HALF: f32 = 2.4;
const DOOR_H: f32 = 3.6;
/// The lanterns over the mats (x, z), each with its lamp.
pub const LANTERNS: [(f32, f32); 4] = [(-3.0, 1.5), (3.0, 1.5), (-3.0, 8.5), (3.0, 8.5)];
/// A lantern's height (its middle).
pub const LANTERN_Y: f32 = 3.3;

/// Starts building the room on a background thread.
pub fn start(root: &Path) -> EngineResult<Job<Result<Vec<Piece>, String>>> {
    let root = root.to_path_buf();
    Job::start("dojo room", move || build(&root).map_err(|e| e.to_string()))
        .map_err(|e| EngineError::InvalidValue(format!("could not start the dojo room: {e}")))
}

fn build(root: &Path) -> EngineResult<Vec<Piece>> {
    let oak = MedievalLayer::Oak.generate(512);
    let lime = MedievalLayer::Limewash.generate(512);
    let mut pieces = vec![
        piece(floor(&oak)?),
        piece(mats(root)?),
        piece(walls(&lime)?),
        piece(timber(&oak)?),
        piece(garden(root)?),
        piece(lanterns()?),
    ];
    pieces.extend(props(root)?);
    Ok(pieces)
}

fn piece(mesh: Mesh) -> Piece {
    Piece {
        mesh: mesh.prepare(),
        at: Vec3::ZERO,
    }
}

/// A colour a little lighter or darker, the same for the same `i`.
fn jitter(c: (u8, u8, u8), i: u32, amount: f32) -> Color {
    let r = engine::rng::lowbias32(i.wrapping_mul(2_654_435_761));
    let k = 1.0 + ((r % 1000) as f32 / 1000.0 - 0.5) * amount;
    let f = |v: u8| (v as f32 * k).clamp(0.0, 255.0) as u8;
    rgb(f(c.0), f(c.1), f(c.2))
}

/// 0..n-1 from `i`, the same for the same `i`.
fn pick(i: u32, n: u32) -> u32 {
    engine::rng::lowbias32(i.wrapping_mul(0x9E37_79B9)) % n
}

/// Worn boards across the room, each its own shade and a hair's height
/// apart, in adzed oak.
fn floor(oak: &TextureLayer) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let board = 0.32;
    let mut z = Z0;
    let mut i = 0;
    while z < Z1 {
        i += 1;
        let lift = pick(i, 7) as f32 * 0.002;
        // Boards of two or three lengths, their joints staggered.
        let mut x = X0 - pick(i + 1000, 3) as f32 * 1.1;
        let mut j = 0;
        while x < X1 {
            j += 1;
            let len = 2.6 + pick(i * 31 + j, 4) as f32 * 0.7;
            let (a, b) = (x.max(X0), (x + len).min(X1));
            if b - a > 0.1 {
                m.add_box(
                    Vec3::new((a + b) * 0.5, -0.05 + lift, z + board * 0.5),
                    Vec3::new(b - a - 0.012, 0.1, board - 0.012),
                    jitter((96, 74, 58), i * 97 + j, 0.4),
                )?;
            }
            x += len;
        }
        z += board;
    }
    oak.apply_scaled(&mut m, 1.2)?;
    Ok(m)
}

/// The mat field: tatami of 0.9 by 1.8 m, each its own picture of one mat
/// (borders along the long sides), laid in rows across the middle.
fn mats(root: &Path) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let (w, l, top) = (0.9_f32, 1.8_f32, 0.05_f32);
    for ix in -6i32..6 {
        for iz in -1i32..6 {
            let (x0, z0) = (ix as f32 * w, iz as f32 * l + 1.0);
            let (x1, z1) = (x0 + w - 0.01, z0 + l - 0.01);
            let i = ((ix + 10) * 16 + iz + 4) as u32;
            let tone = jitter((176, 168, 150), i, 0.14);
            let corners = [
                (x0, z0, 0.0, 1.0),
                (x0, z1, 0.0, 0.0),
                (x1, z1, 1.0, 0.0),
                (x1, z0, 1.0, 1.0),
            ];
            let mut ids = vec![];
            for (x, z, u, v) in corners {
                let p = m.add_point(Vec3::new(x, top, z))?;
                m.set_point_uv(p, [u, v])?;
                m.set_point_color(p, tone)?;
                ids.push(p);
            }
            m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
            // The mat's thickness: its sides, in the colour of its border.
            m.add_box(
                Vec3::new((x0 + x1) * 0.5, top * 0.5, (z0 + z1) * 0.5),
                Vec3::new(x1 - x0, top - 0.004, z1 - z0),
                tone,
            )?;
        }
    }
    let albedo = image_rgba(&dojo_dir(root).join("tatami.jpg"))?;
    m.set_albedo_rgba(albedo.0, albedo.1, albedo.2)?;
    let normal = load_rgba8_png(dojo_dir(root).join("tatami_normal.png"))?;
    m.set_material_maps(MaterialMaps {
        normal: Some(AlbedoMap {
            width: normal.0,
            height: normal.1,
            rgba: normal.2.into(),
        }),
        normal_scale: 0.8,
        ..MaterialMaps::default()
    })?;
    Ok(m)
}

/// Limewashed walls: the sides and the back, and the far wall either side
/// of the doorway and over it.
fn walls(lime: &TextureLayer) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let h = CEILING;
    let cream = (214, 202, 180);
    let (mid, len) = ((Z0 + Z1) * 0.5, Z1 - Z0);
    for x in [X0 - 0.15, X1 + 0.15] {
        m.add_box(
            Vec3::new(x, h * 0.5, mid),
            Vec3::new(0.3, h, len),
            rgb(cream.0, cream.1, cream.2),
        )?;
    }
    m.add_box(
        Vec3::new(0.0, h * 0.5, Z0 - 0.15),
        Vec3::new(X1 - X0, h, 0.3),
        rgb(cream.0, cream.1, cream.2),
    )?;
    let side = (X1 - DOOR_HALF) - 0.0;
    for s in [-1.0_f32, 1.0] {
        let cx = s * (DOOR_HALF + side * 0.5);
        m.add_box(
            Vec3::new(cx, h * 0.5, Z1 + 0.15),
            Vec3::new(side, h, 0.3),
            rgb(cream.0, cream.1, cream.2),
        )?;
    }
    m.add_box(
        Vec3::new(0.0, (DOOR_H + h) * 0.5, Z1 + 0.15),
        Vec3::new(DOOR_HALF * 2.0, h - DOOR_H, 0.3),
        rgb(cream.0, cream.1, cream.2),
    )?;
    lime.apply_scaled(&mut m, 2.0)?;
    Ok(m)
}

/// Everything of dark timber: skirting, posts and beams with knee braces,
/// the ceiling's boards, the doorway's frame, lattice screens on the side
/// walls, racks of staves and swords, benches with folded cloth.
fn timber(oak: &TextureLayer) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let dark = (96, 74, 58);
    let mut n = 0u32;
    let mut next = || {
        n += 1;
        n
    };
    let (mid, len) = ((Z0 + Z1) * 0.5, Z1 - Z0);
    // Skirting along every wall.
    for x in [X0 + 0.03, X1 - 0.03] {
        m.add_box(
            Vec3::new(x, 0.25, mid),
            Vec3::new(0.08, 0.5, len),
            jitter(dark, next(), 0.1),
        )?;
    }
    m.add_box(
        Vec3::new(0.0, 0.25, Z0 + 0.03),
        Vec3::new(X1 - X0, 0.5, 0.08),
        jitter(dark, next(), 0.1),
    )?;
    // Posts down the sides with a beam across on each pair, braced.
    for k in 0..7 {
        let z = Z0 + 1.0 + k as f32 * 3.6;
        for s in [-1.0_f32, 1.0] {
            let x = s * (X1 - 0.2);
            m.add_box(
                Vec3::new(x, CEILING * 0.5, z),
                Vec3::new(0.34, CEILING, 0.34),
                jitter(dark, next(), 0.22),
            )?;
            // A knee brace: three short steps from the post up to the beam.
            for b in 0..3 {
                let t = b as f32;
                m.add_box(
                    Vec3::new(x - s * (0.35 + t * 0.3), 4.25 + t * 0.18, z),
                    Vec3::new(0.32, 0.16, 0.2),
                    jitter(dark, next(), 0.2),
                )?;
            }
        }
        m.add_box(
            Vec3::new(0.0, 4.85, z),
            Vec3::new(X1 - X0, 0.34, 0.28),
            jitter(dark, next(), 0.18),
        )?;
    }
    // Purlins along the room and the ceiling's boards over them.
    for x in [-6.0, -2.0, 2.0, 6.0] {
        m.add_box(
            Vec3::new(x, 5.1, mid),
            Vec3::new(0.2, 0.2, len),
            jitter(dark, next(), 0.15),
        )?;
    }
    let mut x = X0;
    while x < X1 {
        m.add_box(
            Vec3::new(x + 0.2, CEILING + 0.06, mid),
            Vec3::new(0.39, 0.12, len + 0.6),
            jitter((78, 60, 46), next(), 0.25),
        )?;
        x += 0.4;
    }
    // The doorway's frame and lintel.
    for s in [-1.0_f32, 1.0] {
        m.add_box(
            Vec3::new(s * (DOOR_HALF + 0.12), DOOR_H * 0.5, Z1 - 0.02),
            Vec3::new(0.24, DOOR_H, 0.36),
            jitter(dark, next(), 0.1),
        )?;
    }
    m.add_box(
        Vec3::new(0.0, DOOR_H + 0.12, Z1 - 0.02),
        Vec3::new(DOOR_HALF * 2.0 + 0.6, 0.24, 0.36),
        jitter(dark, next(), 0.1),
    )?;
    m.add_box(
        Vec3::new(0.0, 0.03, Z1 + 0.15),
        Vec3::new(DOOR_HALF * 2.0, 0.06, 0.4),
        jitter(dark, next(), 0.1),
    )?;
    lattice(&mut m, &mut next)?;
    racks(&mut m, &mut next)?;
    benches(&mut m, &mut next)?;
    oak.apply_scaled(&mut m, 1.0)?;
    Ok(m)
}

/// Paper screens in a lattice of thin bars on the side walls, between the
/// posts, up to the beam.
fn lattice(m: &mut Mesh, next: &mut impl FnMut() -> u32) -> EngineResult<()> {
    let bar = (70, 54, 42);
    for k in 0..6 {
        let (za, zb) = (Z0 + 1.25 + k as f32 * 3.6, Z0 + 4.35 + k as f32 * 3.6);
        // Leave the bays with racks and benches as plain wall below 1.8 m.
        for s in [-1.0_f32, 1.0] {
            let x = s * (X1 - 0.04);
            let bottom = 2.0;
            let top = 4.6;
            for c in 0..=6 {
                let z = za + (zb - za) * c as f32 / 6.0;
                m.add_box(
                    Vec3::new(x, (bottom + top) * 0.5, z),
                    Vec3::new(0.05, top - bottom, 0.05),
                    jitter(bar, next(), 0.1),
                )?;
            }
            for r in 0..=5 {
                let y = bottom + (top - bottom) * r as f32 / 5.0;
                m.add_box(
                    Vec3::new(x, y, (za + zb) * 0.5),
                    Vec3::new(0.05, 0.05, zb - za),
                    jitter(bar, next(), 0.1),
                )?;
            }
        }
    }
    Ok(())
}

/// Racks along the walls: two rails, staves and practice swords leaning.
fn racks(m: &mut Mesh, next: &mut impl FnMut() -> u32) -> EngineResult<()> {
    for (cz, s) in [(2.0, -1.0_f32), (9.5, -1.0), (5.5, 1.0), (12.5, 1.0)] {
        let x = s * (X1 - 0.55);
        for y in [0.45, 1.55] {
            m.add_box(
                Vec3::new(x, y, cz),
                Vec3::new(0.32, 0.07, 2.4),
                rgb(84, 62, 46),
            )?;
        }
        for e in [-1.15, 1.15] {
            m.add_box(
                Vec3::new(x, 0.85, cz + e),
                Vec3::new(0.08, 1.7, 0.08),
                rgb(84, 62, 46),
            )?;
        }
        for k in 0..9 {
            let z = cz - 1.0 + k as f32 * 0.25;
            let i = next();
            let tall = 1.5 + pick(i, 6) as f32 * 0.08;
            // Swords: a cross-guard a third of the way down.
            let sword = pick(i + 7, 3) == 0;
            let wood = if sword {
                (170, 140, 104)
            } else {
                (150, 112, 74)
            };
            m.add_box(
                Vec3::new(x + s * 0.05, tall * 0.5, z),
                Vec3::new(0.045, tall, 0.045),
                jitter(wood, i, 0.35),
            )?;
            if sword {
                m.add_box(
                    Vec3::new(x + s * 0.05, tall * 0.7, z),
                    Vec3::new(0.05, 0.035, 0.2),
                    rgb(70, 52, 40),
                )?;
            }
        }
    }
    Ok(())
}

/// Benches by the walls with folded cloth and a scroll or two on them.
fn benches(m: &mut Mesh, next: &mut impl FnMut() -> u32) -> EngineResult<()> {
    for (cx, cz) in [(-7.9, 14.0), (7.9, 1.0), (-7.9, -4.0), (5.0, 15.3)] {
        let along_x = cz > 15.0;
        let (sx, sz) = if along_x { (2.2, 0.5) } else { (0.5, 2.2) };
        m.add_box(
            Vec3::new(cx, 0.44, cz),
            Vec3::new(sx, 0.08, sz),
            jitter((110, 82, 58), next(), 0.2),
        )?;
        for d in [-0.9_f32, 0.9] {
            let (dx, dz) = if along_x { (d, 0.0) } else { (0.0, d) };
            m.add_box(
                Vec3::new(cx + dx, 0.2, cz + dz),
                if along_x {
                    Vec3::new(0.08, 0.4, 0.42)
                } else {
                    Vec3::new(0.42, 0.4, 0.08)
                },
                rgb(78, 58, 44),
            )?;
        }
        // Folded cloth: a stack of three, a little askew.
        let cloth = [(168, 52, 44), (222, 214, 196), (64, 84, 120)][pick(next(), 3) as usize];
        for k in 0..3 {
            let off = (k as f32 - 1.0) * 0.015;
            m.add_box(
                Vec3::new(cx + off, 0.51 + k as f32 * 0.05, cz - 0.35 + off),
                Vec3::new(0.34, 0.05, 0.42),
                jitter(cloth, next(), 0.15),
            )?;
        }
        m.add_box(
            Vec3::new(cx, 0.52, cz + 0.45),
            Vec3::new(0.08, 0.08, 0.36),
            rgb(214, 196, 160),
        )?;
    }
    Ok(())
}

/// The garden beyond the far doorway: a picture of it on a wall a few
/// metres back, gravel and stepping stones on the ground before it.
fn garden(root: &Path) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let (z, half, h) = (Z1 + 3.5, 4.2_f32, 6.3_f32);
    // Facing back into the room (-Z); seen from the room +X is on the left.
    let corners = [
        (-half, 0.0, 1.0, 1.0),
        (-half, h, 1.0, 0.0),
        (half, h, 0.0, 0.0),
        (half, 0.0, 0.0, 1.0),
    ];
    let mut ids = vec![];
    for (x, y, u, v) in corners {
        let p = m.add_point(Vec3::new(x, y - 0.6, z))?;
        m.set_point_uv(p, [u, v])?;
        m.set_point_color(p, rgb(255, 255, 255))?;
        ids.push(p);
    }
    m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
    let pic = image_rgba(&dojo_dir(root).join("garden.jpg"))?;
    m.set_albedo_rgba(pic.0, pic.1, pic.2)?;
    let mut lit = m.surface_material();
    // Daylight outside is brighter than the room: the picture shines a little.
    lit.emission = 0.35;
    m.set_surface_material(lit);
    Ok(m)
}

/// Paper lanterns on cords: a glowing drum with dark rims.
fn lanterns() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for (x, z) in LANTERNS {
        let c = Vec3::new(x, LANTERN_Y, z);
        let drum = Shape::cylinder(Vec3::ZERO, Vec3::Y, 0.24, 0.6, 14, rgb(255, 200, 130))?;
        m.append_translated(&drum, c)?;
    }
    let mut glow = m.surface_material();
    glow.emission = 2.5;
    m.set_surface_material(glow);
    // Rims and cords (no glow).
    let mut dark = Mesh::new();
    for (x, z) in LANTERNS {
        for dy in [-0.31, 0.31] {
            let rim = Shape::cylinder(Vec3::ZERO, Vec3::Y, 0.26, 0.04, 14, rgb(40, 30, 24))?;
            dark.append_translated(&rim, Vec3::new(x, LANTERN_Y + dy, z))?;
        }
        let cord_len = CEILING - (LANTERN_Y + 0.33);
        dark.add_box(
            Vec3::new(x, LANTERN_Y + 0.33 + cord_len * 0.5, z),
            Vec3::new(0.02, cord_len, 0.02),
            rgb(40, 30, 24),
        )?;
    }
    m.append_translated(&dark, Vec3::ZERO)?;
    Ok(m)
}

/// Barrels and crates by the walls (AssetGenerator props).
fn props(root: &Path) -> EngineResult<Vec<Piece>> {
    let dir = root.join("assets/props");
    let barrel = crate::material_assets::mesh(dir.join("pockets/prop_barrel.glb"), &dir)?.prepare();
    let crate_box =
        crate::material_assets::mesh(dir.join("pockets/prop_crate.glb"), &dir)?.prepare();
    let mut out = vec![];
    for at in [
        Vec3::new(8.1, 0.0, 14.8),
        Vec3::new(7.3, 0.0, 15.2),
        Vec3::new(-8.1, 0.0, 7.2),
    ] {
        out.push(Piece {
            mesh: barrel.clone(),
            at,
        });
    }
    for at in [Vec3::new(-7.2, 0.0, 15.2), Vec3::new(8.0, 0.0, -2.5)] {
        out.push(Piece {
            mesh: crate_box.clone(),
            at,
        });
    }
    Ok(out)
}

fn dojo_dir(root: &Path) -> PathBuf {
    root.join("assets/dojo")
}

/// A picture file as RGBA bytes (width, height, bytes).
pub(crate) fn image_rgba(path: &Path) -> EngineResult<(u32, u32, Vec<u8>)> {
    let img = image::open(path)
        .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))?
        .to_rgba8();
    Ok((img.width(), img.height(), img.into_raw()))
}

/// The pictures the room needs (for the start-up check of missing files).
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    let dir = dojo_dir(root);
    ["garden.jpg", "tatami.jpg", "tatami_normal.png"]
        .map(|f| dir.join(f))
        .into_iter()
        .chain(
            ["pockets/prop_barrel.glb", "pockets/prop_crate.glb"]
                .map(|f| root.join("assets/props").join(f)),
        )
        .filter(|p| !p.is_file())
        .collect()
}
