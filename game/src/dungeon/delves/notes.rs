//! What something written is on, by [`NoteOn`]: a standing stone, boards between two
//! posts, a packing case or a cask. The altar is a model of its own. All in the
//! note's frame, its foot in the middle and +Z the way it is read from.
use super::cut_stone;
use crate::dungeon::landmarks::forms::{beam, boss, dimmed, hoop, lathe};
use crate::dungeon::landmarks::hewn::{block, Dress, SPLIT};
use crate::dungeon::landmarks::wooden;
use crate::dungeon::weather;
use engine::prelude::*;
use solvane_areas::dungeon::NoteOn;
use solvane_areas::noise::Rng;

const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];

/// What a note is on, ready to be set down.
#[derive(engine_shelf::Keep)]
pub(super) struct Stand {
    pub meshes: Vec<PreparedMesh>,
    /// Half of the box that stops whoever walks into it.
    pub half: Vec3,
    /// How high the pages lie on it. `None`: it is written on the thing itself.
    pub pages_m: Option<f32>,
}

impl Stand {
    /// `None` for the altar.
    pub fn make(on: NoteOn, seed: u64) -> EngineResult<Option<Self>> {
        let mut rng = Rng::new(seed ^ 0x7e57_ab1e);
        Ok(Some(match on {
            NoteOn::Altar => return Ok(None),
            NoteOn::Slab => slab(&mut rng)?,
            NoteOn::Board => board(&mut rng)?,
            NoteOn::Crate => packing_case(&mut rng)?,
            NoteOn::Barrel => cask(&mut rng)?,
        }))
    }
}

/// Lines of signs made of short strokes, on the plane `z` in front of the middle.
fn signs(m: &mut Mesh, [wide, from, to]: [f32; 3], z: f32, size: f32, color: Color, rng: &mut Rng) -> EngineResult<()> {
    let lines = ((from - to) / (size * 1.7)) as usize;
    for line in 0..lines {
        let y = from - (line as f32 + 0.5) * size * 1.7;
        let mut x = -wide * 0.5;
        // The last line is as long as it happens to be.
        let end = if line + 1 == lines { wide * rng.range([-0.2, 0.3]) } else { wide * 0.5 };
        while x + size * 0.7 < end {
            if rng.f32() > 0.16 {
                let (l, r) = (x + size * 0.1, x + size * 0.6);
                let (up, down) = (y + size * 0.5, y - size * 0.5);
                let at = |x: f32, y: f32| Vec3::new(x, y, z);
                beam(m, at(l, up), at(l, down), size * 0.13, color)?;
                let bend = y + size * rng.range([-0.3, 0.3]);
                let tip = if rng.f32() > 0.5 { up } else { down };
                // A hair behind the upright, or the two would share a face.
                beam(m, at(l, bend) - Vec3::Z * 0.004, at(r, tip) - Vec3::Z * 0.004, size * 0.13, color)?;
            }
            x += size * 0.82;
        }
    }
    Ok(())
}

/// A stone set on end, broken at the top, with lines cut into its face.
fn slab(rng: &mut Rng) -> EngineResult<Stand> {
    let mut m = Mesh::new();
    let half = Vec3::new(rng.range([0.46, 0.56]), rng.range([0.8, 0.95]), 0.13);
    let grey = rgb(112, 108, 102);
    let rough = Dress { chip_m: 0.11, worn: 0.95 };
    // Whole up to its shoulders, then splinters of different heights where it broke.
    let shoulder = half.y * 2. - 0.34;
    let up = (shoulder + 0.1) * 0.5;
    block(&mut m, Vec3::Y * (up - 0.1), AXES, Vec3::new(half.x, up, half.z), grey, rough, rng)?;
    let mut x = -half.x;
    for (i, share) in [0.36, 0.4, 0.24].into_iter().enumerate() {
        let wide = half.x * share;
        let tall = [rng.range([0.05, 0.1]), rng.range([0.14, 0.17]), rng.range([0.08, 0.13])][i];
        // Each a little thinner than the next, or their faces would share a plane.
        let deep = half.z - 0.014 * (i + 1) as f32;
        let shade = dimmed(grey, rng.range([0.82, 1.08]));
        block(&mut m, Vec3::new(x + wide, shoulder - 0.03 + tall, 0.), AXES, Vec3::new(wide - 0.004, tall + 0.03, deep), shade, rough, rng)?;
        x += wide * 2.;
    }
    // Wedged with two stones at its foot.
    for x in [-1., 1.] {
        let at = Vec3::new(x * (half.x - 0.12), 0.05, 0.2 * x);
        block(&mut m, at, AXES, Vec3::new(0.17, 0.12, 0.12), dimmed(grey, 0.85), SPLIT, rng)?;
    }
    cut_stone()?.apply_scaled(&mut m, 0.9)?;
    m.set_growth(Growth { moss: 0.4, lichen: 0.35, stains: 0.6 })?;
    let mut cut = Mesh::new();
    signs(&mut cut, [half.x * 1.45, shoulder - 0.09, 0.46], half.z, 0.1, rgb(30, 27, 24), rng)?;
    Ok(Stand { meshes: vec![m.prepare(), cut.prepare()], half: Vec3::new(half.x, half.y - 0.05, 0.2), pages_m: None })
}

/// Four boards between two posts, painted in a hurry.
fn board(rng: &mut Rng) -> EngineResult<Stand> {
    let mut m = Mesh::new();
    let oak = |rng: &mut Rng| dimmed(rgb(150, 114, 76), rng.range([0.7, 1.05]));
    for x in [-0.56, 0.56] {
        let tall = rng.range([1.75, 1.95]);
        let color = oak(rng);
        block(&mut m, Vec3::new(x, tall * 0.5 - 0.08, -0.07), AXES, Vec3::new(0.06, tall * 0.5, 0.055), color, Dress { chip_m: 0.03, worn: 0.7 }, rng)?;
    }
    let mut nails = Mesh::new();
    for i in 0..4 {
        let y = 0.86 + 0.215 * i as f32;
        let long = rng.range([0.66, 0.78]);
        let color = oak(rng);
        // Every other board a hair farther out.
        let z = 0.004 * (i % 2) as f32;
        block(&mut m, Vec3::new(rng.range([-0.03, 0.03]), y, z), AXES, Vec3::new(long, 0.102, 0.024), color, Dress { chip_m: 0.03, worn: 0.8 }, rng)?;
        for x in [-0.56, 0.56] {
            boss(&mut nails, Vec3::new(x, y, z + 0.024), 0.014, rgb(66, 62, 60))?;
        }
    }
    wooden(&mut m)?;
    let mut paint = Mesh::new();
    signs(&mut paint, [0.98, 1.6, 0.78], 0.03, 0.115, rgb(226, 214, 186), rng)?;
    paint.append_translated(&nails, Vec3::ZERO)?;
    Ok(Stand { meshes: vec![m.prepare(), paint.prepare()], half: Vec3::new(0.66, 0.9, 0.1), pages_m: None })
}

/// A case of boards with battens at its edges.
fn packing_case(rng: &mut Rng) -> EngineResult<Stand> {
    let half = Vec3::new(0.5, 0.36, 0.36);
    let mut m = Mesh::new();
    let deal = |rng: &mut Rng| dimmed(rgb(164, 130, 88), rng.range([0.7, 1.05]));
    let dress = Dress { chip_m: 0.025, worn: 0.6 };
    // The sides in three boards each, round a dark middle; the lid in four.
    block(&mut m, Vec3::Y * half.y, AXES, half - Vec3::splat(0.035), rgb(52, 40, 28), Dress { chip_m: 0., worn: 0. }, rng)?;
    let tall = half.y * 2. / 3.;
    for i in 0..3 {
        let y = tall * (i as f32 + 0.5);
        for side in [-1., 1.] {
            let color = deal(rng);
            block(&mut m, Vec3::new(0., y, side * (half.z - 0.015)), AXES, Vec3::new(half.x - 0.032, tall * 0.5 - 0.005, 0.015), color, dress, rng)?;
            let color = deal(rng);
            block(&mut m, Vec3::new(side * (half.x - 0.015), y, 0.), AXES, Vec3::new(0.015, tall * 0.5 - 0.005, half.z - 0.034), color, dress, rng)?;
        }
    }
    for i in 0..4 {
        let deep = half.z * 0.5;
        let color = deal(rng);
        let z = -half.z + deep * (i as f32 + 0.5);
        block(&mut m, Vec3::new(rng.range([-0.01, 0.01]), half.y * 2. - 0.012, z), AXES, Vec3::new(half.x + 0.012, 0.018, deep * 0.5 - 0.004), color, dress, rng)?;
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let color = deal(rng);
            block(&mut m, Vec3::new(x * (half.x - 0.05), half.y - 0.017, z * (half.z + 0.011)), AXES, Vec3::new(0.05, half.y - 0.02, 0.014), color, dress, rng)?;
        }
    }
    wooden(&mut m)?;
    Ok(Stand { meshes: vec![m.prepare()], half, pages_m: Some(half.y * 2. + 0.007) })
}

/// A cask on its end, four hoops round it.
fn cask(rng: &mut Rng) -> EngineResult<Stand> {
    const TALL: f32 = 0.92;
    let bulge = |t: f32| 0.3 + 0.075 * (1. - (t * 2. - 1.).powi(2));
    let mut m = Mesh::new();
    const STAVES: usize = 18;
    // Stave beside stave, each a shade of its own.
    for i in 0..STAVES {
        let turn = std::f32::consts::TAU * i as f32 / STAVES as f32;
        let out = Vec3::new(turn.sin(), 0., turn.cos());
        let side = Vec3::new(out.z, 0., -out.x);
        let color = dimmed(rgb(146, 106, 66), rng.range([0.72, 1.02]));
        for k in 0..4 {
            let (a, b) = (k as f32 / 4., (k + 1) as f32 / 4.);
            let (ra, rb) = (bulge(a), bulge(b));
            let mid = out * ((ra + rb) * 0.5 - 0.02) + Vec3::Y * TALL * (a + b) * 0.5;
            let up = (out * (rb - ra) + Vec3::Y * TALL * 0.25).normalize();
            let face = side.cross(up).normalize();
            let wide = (ra.min(rb) - 0.004) * std::f32::consts::PI / STAVES as f32;
            let size = Vec3::new(wide, TALL * 0.127, 0.02);
            block(&mut m, mid, [side, up, face], size, color, Dress { chip_m: 0.008, worn: 0.3 }, rng)?;
        }
    }
    let lid = TALL - 0.05;
    lathe(&mut m, Vec3::ZERO, [Vec3::Y, Vec3::X], &[(0.02, 0.27, 0.), (lid, 0.275, 0.)], 20, |_| rgb(132, 98, 62))?;
    wooden(&mut m)?;
    let mut iron = Mesh::new();
    for y in [0.07, 0.27, 0.66, 0.86] {
        hoop(&mut iron, Vec3::Y * y, Vec3::X, Vec3::Z, bulge(y / TALL) + 0.004, 0.036, rgb(84, 78, 74))?;
    }
    weather::metal().apply_scaled(&mut iron, 1.6)?;
    Ok(Stand { meshes: vec![m.prepare(), iron.prepare()], half: Vec3::new(0.33, TALL * 0.5, 0.33), pages_m: Some(TALL + 0.012) })
}

#[cfg(test)]
mod tests {
    use super::super::leaves::tests::ends;
    use super::*;

    const ON: [NoteOn; 4] = [NoteOn::Slab, NoteOn::Board, NoteOn::Crate, NoteOn::Barrel];

    #[test]
    #[ignore = "slow: builds slab, board, crate and cask with their textures"]
    fn what_a_note_is_on_stands_on_the_floor_and_fits_its_box() {
        for on in ON {
            let s = Stand::make(on, 3).unwrap().unwrap();
            let (lo, hi) = ends(&s.meshes[0]);
            assert!(lo.y < 0.03 && lo.y > -0.25, "{on:?} begins at {}", lo.y);
            assert!((hi.y - s.half.y * 2.).abs() < 0.25, "{on:?} ends at {}", hi.y);
            for m in &s.meshes {
                assert!(engine::inside_out::find(m.built()).is_empty(), "{on:?}");
            }
        }
    }
}
