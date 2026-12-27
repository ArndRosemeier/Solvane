//! The pay chest under the sail: copper, bound in iron and brass, with a
//! barrel lid that opens. It is a treasure like any other
//! ([`crate::towns::cove_cache`]), so whoever finds it finds something in it.
//! Everything is measured from the middle of its foot; its lock faces +Z.
use super::*;
use crate::towns::landmarks::machines::{brass, copper, dyed_metal, iron, verdigris};
use engine::mesh::PreparedMesh;
use solvane_areas::noise::Rng;
use std::f32::consts::PI;

/// The box round it, shut.
pub(crate) const SIZE: Vec3 = Vec3::new(1.59, 1.21, 0.92);
/// Its hinge: over its foot, and behind its middle.
pub(crate) const HINGE: [f32; 2] = [0.71, 0.425];
/// Where it stands in the cove.
const STANDS: [f32; 2] = [1.57, -3.23];
/// How far the lid is let down on the body: they never share a face.
const SEAM: f32 = 0.006;
/// Flat sides of the lid's barrel. Odd, so that one of them is its top.
const SIDES: usize = 13;

/// Where the chest stands on this map, if it has the cove.
pub(crate) fn stands(land: &Continent) -> Option<Vec3> {
    let [x, z] = land.map.places.iter().find(|p| p.id == COVE)?.at;
    let [x, z] = [x + STANDS[0], z + STANDS[1]];
    Some(v(x, land.drawn_height(x, z), z))
}

/// Its body, and its lid about its hinge.
pub(crate) fn prepare() -> EngineResult<[PreparedMesh; 2]> {
    Ok(meshes()?.map(Mesh::prepare))
}

pub(crate) fn meshes() -> EngineResult<[Mesh; 2]> {
    let mut both = [body()?, lid()?];
    for mesh in &mut both {
        dyed_metal(mesh)?;
    }
    Ok(both)
}

fn lining() -> Color {
    rgb(112, 76, 52)
}

fn body() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for s in [-1., 1.] {
        // Copper walls on the outside, boards on the inside.
        block(&mut m, v(0., 0., s * 0.39), v(1.56, 0.71, 0.07), verdigris())?;
        block(&mut m, v(s * 0.745, 0., 0.), v(0.07, 0.71, 0.71), verdigris())?;
        block(&mut m, v(0., 0.05, s * 0.343), v(1.42, 0.64, 0.024), lining())?;
        block(&mut m, v(s * 0.698, 0.05, 0.), v(0.024, 0.64, 0.662), lining())?;
        // The iron rim the lid shuts on.
        block(&mut m, v(0., 0.645, s * 0.425), v(1.59, 0.055, 0.07), iron())?;
        block(&mut m, v(s * 0.7775, 0.645, 0.), v(0.035, 0.055, 0.78), iron())?;
        for t in [-1., 1.] {
            block(&mut m, v(s * 0.64, 0.01, t * 0.426), v(0.12, 0.63, 0.05), brass())?;
        }
        for i in 0..3 {
            drum(&mut m, v(s * 0.64, 0.12 + 0.18 * i as f32, 0.45), Vec3::Z, 0.034, 0.05, iron())?;
        }
        // A ring to carry it by on either end.
        block(&mut m, v(s * 0.79, 0.4, 0.), v(0.024, 0.12, 0.2), brass())?;
        for t in [-1., 1.] {
            drum(&mut m, v(s * 0.81, 0.46, t * 0.07), Vec3::X, 0.022, 0.05, iron())?;
            beam(&mut m, v(s * 0.822, 0.46, t * 0.07), v(s * 0.822, 0.33, t * 0.1), 0.022, iron())?;
        }
        beam(&mut m, v(s * 0.822, 0.33, -0.1), v(s * 0.822, 0.33, 0.1), 0.024, iron())?;
    }
    boards(&mut m)?;
    plates(&mut m)?;
    // The lock's plate, with its keyhole under the hasp.
    block(&mut m, v(0., 0.33, 0.447), v(0.24, 0.31, 0.04), brass())?;
    drum(&mut m, v(0., 0.42, 0.466), Vec3::Z, 0.021, 0.008, iron())?;
    block(&mut m, v(0., 0.36, 0.466), v(0.018, 0.055, 0.007), iron())?;
    Ok(m)
}

/// The sheets it is clad in, riveted on one by one: green where the sea got at
/// them, copper where one was rubbed bare or put on anew.
fn plates(m: &mut Mesh) -> EngineResult<()> {
    let mut rng = Rng::new(0x9A7_C4E5);
    let mut plate = |m: &mut Mesh, at: Vec3, along: Vec3, out: Vec3, half: [f32; 2]| {
        let dye = match rng.f32() {
            r if r < 0.17 => copper(),
            r if r < 0.4 => verdigris().lerp(rgb(150, 132, 92), rng.range([0.3, 0.7])),
            _ => verdigris().lerp(rgb(84, 146, 128), rng.f32()),
        };
        let thick = rng.range([0.006, 0.013]);
        let size = Vec3::new(half[0] - 0.004, half[1] - 0.004, thick);
        crate::dungeon::add_turned_box(m, at, [along, Vec3::Y, out], size, dye)?;
        for (s, up) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let rivet = at + along * s * (half[0] - 0.028) + Vec3::Y * up * (half[1] - 0.028) + out * thick;
            drum(m, rivet, out, 0.0095, 0.008, brass())?;
        }
        Ok::<(), EngineError>(())
    };
    let rows = [(0.105, 0.095), (0.31, 0.11), (0.53, 0.11)];
    for (n, (y, tall)) in rows.into_iter().enumerate() {
        for s in [-1., 1.] {
            // Between the brass straps, every other row shifted by half a sheet.
            let cuts: &[f32] = if n % 2 == 0 { &[-0.575, -0.2, 0.19, 0.575] } else { &[-0.575, -0.38, -0.01, 0.37, 0.575] };
            for c in cuts.windows(2) {
                let half = [(c[1] - c[0]) * 0.5, tall];
                plate(m, v((c[0] + c[1]) * 0.5, y, s * 0.425), Vec3::X * s, Vec3::Z * s, half)?;
            }
            let cuts: &[f32] = if n % 2 == 0 { &[-0.4, 0.03, 0.4] } else { &[-0.4, -0.13, 0.14, 0.4] };
            for c in cuts.windows(2) {
                let half = [(c[1] - c[0]) * 0.5, tall];
                plate(m, v(s * 0.78, y, (c[0] + c[1]) * 0.5), Vec3::NEG_Z * s, Vec3::X * s, half)?;
            }
        }
    }
    Ok(())
}

/// The boards of its floor, worn and not quite level with each other.
fn boards(m: &mut Mesh) -> EngineResult<()> {
    for i in 0..5 {
        let z = -0.264 + 0.132 * i as f32;
        let dye = lining().lerp(rgb(74, 52, 40), 0.18 * (i * 3 % 5) as f32);
        block(m, v(0., 0.012, z), v(1.37, 0.05 + 0.004 * (i * 2 % 5) as f32, 0.126), dye)?;
    }
    Ok(())
}

/// The lid, its hinge at the origin and the axis of its barrel before it.
fn lid() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let axis = v(0., SEAM, HINGE[1]);
    shell(&mut m, axis, 1.53, [0.43, 0.392], [copper(), lining()])?;
    for s in [-1., 1.] {
        half_disc(&mut m, axis + Vec3::X * s * 0.735, 0.05, 0.394, copper())?;
        block(&mut m, axis + v(0., 0.006, s * 0.425), v(1.59, 0.045, 0.07), iron())?;
        block(&mut m, axis + v(s * 0.7775, 0.006, 0.), v(0.035, 0.045, 0.78), iron())?;
        shell(&mut m, axis + v(s * 0.64, 0.05, 0.), 0.105, [0.444, 0.4], [brass(), brass()])?;
    }
    for k in -2..=2 {
        let band = axis + Vec3::X * k as f32 * 0.25;
        shell(&mut m, band, 0.035, [0.441, 0.41], [iron(), iron()])?;
        for i in 0..4 {
            let a = TAU * (i as f32 + 0.23) / 8.;
            let n = v(0., a.sin(), a.cos());
            drum(&mut m, band + n * 0.442, n, 0.029, 0.025, brass())?;
        }
    }
    // The hasp comes down over the lock.
    block(&mut m, axis + v(0., 0.048, 0.44), v(0.17, 0.07, 0.11), brass())?;
    block(&mut m, axis + v(0., -0.2, 0.484), v(0.105, 0.29, 0.022), brass())?;
    drum(&mut m, axis + v(0., -0.13, 0.5), Vec3::Z, 0.03, 0.02, iron())?;
    Ok(m)
}

/// A point on the upper half of a barrel along X, from its back to its front.
fn rim(axis: Vec3, x: f32, r: f32, i: usize) -> Vec3 {
    let a = PI * i as f32 / SIDES as f32;
    axis + v(x, r * a.sin(), -r * a.cos())
}

/// The upper half of a pipe along X round `axis`: its outer and inner radius
/// and their colours.
fn shell(m: &mut Mesh, axis: Vec3, long: f32, [out, within]: [f32; 2], [skin, lining]: [Color; 2]) -> EngineResult<()> {
    let x = long * 0.5;
    let at = Mat4::IDENTITY;
    for i in 0..SIDES {
        let p = |x: f32, r: f32, k: usize| rim(axis, x, r, i + k);
        let n = (p(0., out, 0) + p(0., out, 1)) * 0.5 - axis;
        quad(m, &at, [p(-x, out, 0), p(x, out, 0), p(x, out, 1), p(-x, out, 1)], n, skin)?;
        quad(m, &at, [p(-x, within, 0), p(x, within, 0), p(x, within, 1), p(-x, within, 1)], -n, lining)?;
        for s in [-1., 1.] {
            let ring = [p(s * x, within, 0), p(s * x, out, 0), p(s * x, out, 1), p(s * x, within, 1)];
            quad(m, &at, ring, Vec3::X * s, skin)?;
        }
    }
    for i in [0, SIDES] {
        let p = |x: f32, r: f32| rim(axis, x, r, i);
        quad(m, &at, [p(-x, within), p(x, within), p(x, out), p(-x, out)], Vec3::NEG_Y, skin)?;
    }
    Ok(())
}

/// A half round plate across X, `thick` and `r` high.
fn half_disc(m: &mut Mesh, axis: Vec3, thick: f32, r: f32, dye: Color) -> EngineResult<()> {
    let x = thick * 0.5;
    let at = Mat4::IDENTITY;
    for i in 0..SIDES {
        let p = |x: f32, k: usize| rim(axis, x, r, i + k);
        let n = (p(0., 0) + p(0., 1)) * 0.5 - axis;
        quad(m, &at, [p(-x, 0), p(x, 0), p(x, 1), p(-x, 1)], n, dye)?;
    }
    for s in [-1., 1.] {
        for i in 0..SIDES / 2 {
            let p = |i: usize| rim(axis, s * x, r, i);
            quad(m, &at, [p(i), p(i + 1), p(SIDES - i - 1), p(SIDES - i)], Vec3::X * s, dye)?;
        }
    }
    let p = |x: f32, i: usize| rim(axis, x, r, i);
    quad(m, &at, [p(-x, 0), p(x, 0), p(x, SIDES), p(-x, SIDES)], Vec3::NEG_Y, dye)
}

/// One shut and one open beside it, to look at.
pub(in crate::towns) fn show(art: &mut Art, at: Place) -> EngineResult<()> {
    for (x, angle) in [(-1.3, 0.), (1.3, -100.)] {
        let [body, lid] = meshes()?;
        let foot = Place { position: at.position + Vec3::X * x, ..at };
        let hinge = Place { position: foot.position + v(0., HINGE[0], -HINGE[1]), ..at };
        art.add(body, foot);
        art.add(lid, hinge.with_pitch_deg(angle));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pay_chest_looks_out_shuts_and_does_not_flicker() {
        // (Without its metal: reading that from the disk takes longer than all of this.)
        let [body, lid] = [body().unwrap(), lid().unwrap()];
        let mut scan = engine::zfight::ZFightCheck::new();
        scan.add("body", &body, Place::default());
        scan.add("lid", &lid, Place::new(0., HINGE[0], -HINGE[1]));
        scan.run().assert_clean();
        for (name, mesh, up) in [("body", &body, 0.), ("lid", &lid, HINGE[0])] {
            let inside = engine::inside_out::find(&mesh.build());
            assert!(inside.is_empty(), "{name}: {inside:?}");
            let top = mesh.bounds().unwrap().1.y + up;
            assert!(top <= SIZE.y + 0.02, "{name} is {top} m high");
        }
    }
}
