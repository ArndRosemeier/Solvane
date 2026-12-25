//! What lies on a shrine altar for a traveller to take or to read: the key a
//! delve hides, or the pages somebody left. Both lie on the slab.
use super::BRASS;
use engine::prelude::*;
use solvane_areas::noise::Rng;

/// The altar's slab (`prop_shrine_altar`), and the hair a thing lies over it.
const SLAB_M: f32 = 0.98;
const HAIR_M: f32 = 0.004;

/// Where it lies. A key that is taken sinks into the plinth; pages stay.
pub(super) fn pose(at: Vec3, yaw_deg: f32, written: bool, taken: bool) -> Place {
    let gone = taken && !written;
    let up = if gone { 0.2 } else { SLAB_M + HAIR_M };
    Place::new(at.x, at.y + up, at.z)
        .with_yaw_deg(yaw_deg)
        .with_scale(if gone { 0.05 } else { 1.0 })
}

/// A brass key lying flat: the bow a ring, the shaft with a collar, two teeth.
/// It reaches over the basin in the slab's middle.
pub(super) fn key() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let brass = rgb(BRASS[0], BRASS[1], BRASS[2]);
    let worn = brass.lerp(rgb(70, 48, 24), 0.35);
    super::super::landmarks::hoop(
        &mut m,
        Vec3::new(-0.19, 0.018, 0.),
        Vec3::X,
        Vec3::Z,
        0.075,
        0.032,
        brass,
    )?;
    for (mid, size, color) in [
        ([0.045, 0.018, 0.], [0.34, 0.032, 0.036], brass),
        ([-0.095, 0.02, 0.], [0.03, 0.04, 0.056], worn),
        ([0.175, 0.017, 0.05], [0.034, 0.026, 0.075], brass),
        ([0.115, 0.017, 0.042], [0.028, 0.026, 0.058], worn),
    ] {
        m.add_box(mid, size, color)?;
    }
    Ok(m)
}

/// Two written pages, one half under the other, their ends curling up and a
/// stone on a corner.
pub(super) fn pages(seed: u64) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(seed ^ 0x9a6e_5017);
    page(&mut m, &mut rng, Vec3::new(-0.09, 0., -0.03), -11., true)?;
    page(&mut m, &mut rng, Vec3::new(0.08, 0.006, 0.02), 6., false)?;
    m.append_translated(
        &Mesh::ball(Vec3::ZERO, 0.032, rgb(92, 88, 82))?,
        Vec3::new(0.2, 0.034, -0.1),
    )?;
    Ok(m)
}

/// A page 40 by 29 cm in a fine net of points, so that the lines of ink are
/// part of it and never a second surface over it. One that lies `under`
/// another curls only on its free side.
fn page(m: &mut Mesh, rng: &mut Rng, mid: Vec3, turn_deg: f32, under: bool) -> EngineResult<()> {
    const ALONG: usize = 26;
    const DOWN: usize = 40;
    let size = Vec2::new(0.29, 0.40);
    let turn = Quat::from_rotation_y(turn_deg.to_radians());
    let paper = rgb(206, 184, 140);
    let ink = rgb(52, 36, 26);
    let curl = [rng.range([0.02, 0.045]), rng.range([0.012, 0.03])];
    let mut ids = Vec::with_capacity((ALONG + 1) * (DOWN + 1));
    let mut below = Vec::with_capacity(ids.capacity());
    for j in 0..=DOWN {
        let v = j as f32 / DOWN as f32;
        // A line of writing every other row, each as long as it happens to be.
        let written = j % 2 == 1 && (4..DOWN - 4).contains(&j);
        let line = if written {
            [3, ALONG - 3 - rng.range([0., 7.]) as usize]
        } else {
            [0, 0]
        };
        for i in 0..=ALONG {
            let u = i as f32 / ALONG as f32;
            // The two ends lift off the stone.
            let lift = curl[0] * ((v - 0.78) / 0.22).max(0.).powi(2)
                + curl[1] * ((0.16 - v) / 0.16).max(0.).powi(2);
            let free = if under {
                ((0.5 - u) / 0.3).clamp(0., 1.)
            } else {
                1.
            };
            let lift = lift * free * free;
            let wave = 0.0015 * (1. + (u * 9. + v * 5.).sin());
            // Torn a little at the edge.
            let edge = i == 0 || i == ALONG || j == 0 || j == DOWN;
            let torn = if edge { rng.range([-0.004, 0.004]) } else { 0. };
            let p = Vec3::new(
                (u - 0.5) * size.x + torn,
                lift + wave,
                (v - 0.5) * size.y + torn,
            );
            let id = m.add_point(mid + turn * p)?;
            // The underside has points of its own: light falls the other way.
            let back = m.add_point(mid + turn * p - Vec3::Y * 0.001)?;
            m.set_point_color(back, paper.lerp(rgb(120, 88, 52), 0.3))?;
            below.push(back);
            let word = written && (line[0]..line[1]).contains(&i) && rng.f32() > 0.22;
            let stain = rng.range([0., 0.12]) + if edge { 0.35 } else { 0. };
            let color = if word {
                paper.lerp(ink, 0.85)
            } else {
                paper.lerp(rgb(120, 88, 52), stain)
            };
            m.set_point_color(id, color)?;
            ids.push(id);
        }
    }
    let row = ALONG + 1;
    for j in 0..DOWN {
        for i in 0..ALONG {
            let [a, b] = [j * row + i, j * row + i + 1];
            let [c, d] = [a + row, b + row];
            m.add_quad(ids[a], ids[c], ids[d], ids[b])?;
        }
    }
    underside(m, &below, row)
}

/// The page's underside, which shows where an end curls.
fn underside(m: &mut Mesh, ids: &[PointId], row: usize) -> EngineResult<()> {
    let rows = ids.len() / row;
    for j in (0..rows - 1).filter(|j| *j < 7 || *j > rows - 11) {
        for i in 0..row - 1 {
            let a = j * row + i;
            m.add_quad(ids[a], ids[a + 1], ids[a + row + 1], ids[a + row])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_lies_on_an_altar_lies_on_its_slab() {
        for (mesh, written) in [(key().unwrap(), false), (pages(3).unwrap(), true)] {
            let (lo, hi) = mesh.bounds().unwrap();
            let up = pose(Vec3::ZERO, 0., written, false).position.y;
            assert!((SLAB_M..SLAB_M + 0.01).contains(&(up + lo.y)), "{lo}");
            // On the slab (1.45 by 0.75 m), between the candles near its ends.
            assert!(
                lo.x > -0.45 && hi.x < 0.45 && lo.z > -0.36 && hi.z < 0.36,
                "{lo} {hi}"
            );
            assert_eq!(pose(Vec3::ZERO, 0., written, true).scale == 1., written);
        }
    }
}
