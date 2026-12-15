//! A metre grid baked with a town. Leave the land generator's hot sampling
//! path independent of the number of walls and fixtures.
use engine::settlement::ground::TownPaint;
use engine::settlement::town::{FixtureKind, TownPlan};
use solvane_areas::noise::fbm2;

const SIDE: usize = 128;

/// Mutate only via Wear::bake. Sampling only exchanges paved weight for dirt.
pub(super) struct Wear {
    corner: [f32; 2],
    dirt: Box<[u8]>,
}

impl Wear {
    pub(super) fn bake(id: &str, plan: &TownPlan) -> Option<Self> {
        if id != "cinderwick" {
            return None;
        }
        let mut field = Self {
            corner: plan.centre.map(|c| c as f32 - SIDE as f32 * 0.5),
            dirt: vec![0; SIDE * SIDE].into_boxed_slice(),
        };
        // Rain collects at the foot of a wall. A series of overlapping
        // impressions follows its actual bearing, including attached rows.
        for b in &plan.buildings {
            let corners = b.poly.chunks_exact(2);
            for (p, q) in corners.clone().zip(corners.cycle().skip(1)) {
                let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
                let n = dx.hypot(dz).ceil() as usize;
                for i in 0..n {
                    let t = i as f64 / n as f64;
                    field.stamp(p[0] + dx * t, p[1] + dz * t, 2.45);
                }
            }
        }
        for f in &plan.fixtures {
            let r = match f.kind {
                FixtureKind::Stall | FixtureKind::Fishstall | FixtureKind::Well => 5.2,
                FixtureKind::Barrel
                | FixtureKind::Trough
                | FixtureKind::Workbench
                | FixtureKind::Woodpile
                | FixtureKind::Quench => 2.6,
                _ => continue,
            };
            field.stamp(f.x, f.z, r);
        }
        // Break up the aprons, leaving the centre of open streets legible.
        for (i, cell) in field.dirt.iter_mut().enumerate() {
            let x = (i % SIDE) as f32;
            let z = (i / SIDE) as f32;
            let grain = fbm2(0x5155, x * 0.51, z * 0.33, 3);
            let broad = fbm2(0x7142, x * 0.16, z * 0.12, 2);
            let load = *cell as f32 / 255.;
            // Height blending favours the raised cobbles. Keep one
            // dominant dirt layer and break the edges with exposed stone.
            let amount = 0.19 + 0.84 * load + 0.68 * grain + 0.55 * broad;
            let edge = x.min(z).min((SIDE - 1) as f32 - x.max(z));
            *cell = (255. * amount.clamp(0., 0.96) * (edge * 0.125).min(1.)) as u8;
        }
        Some(field)
    }

    fn stamp(&mut self, x: f64, z: f64, radius: f32) {
        let [a, b] = self.corner;
        let (x, z) = (x as f32 - a, z as f32 - b);
        for j in (z - radius) as usize..=((z + radius) as usize).min(SIDE - 1) {
            for i in (x - radius) as usize..=((x + radius) as usize).min(SIDE - 1) {
                let d2 = (i as f32 - x).powi(2) + (j as f32 - z).powi(2);
                let cell = &mut self.dirt[j * SIDE + i];
                *cell = (*cell).max((255. * (1. - d2 / (radius * radius))) as u8);
            }
        }
    }

    pub(super) fn apply(&self, x: f32, z: f32, p: &mut TownPaint) {
        let x = x - self.corner[0];
        let z = z - self.corner[1];
        let span = 0. ..(SIDE - 1) as f32;
        if p.paved <= 0. || !span.contains(&x) || !span.contains(&z) {
            return;
        }
        let i = z as usize * SIDE + x as usize;
        let row = |j: usize| {
            let a = self.dirt[j] as f32;
            a + x.fract() * (self.dirt[j + 1] as f32 - a)
        };
        let a = row(i);
        let fraction = (a + z.fract() * (row(i + SIDE) - a)) / 255.;
        let dirt = p.paved * fraction;
        p.paved -= dirt;
        // Dry traffic wear only. Rut mud also paints bank habitat and
        // admits GPU reed clumps, even with TownPaint::green at zero.
        p.earth += dirt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grime_stays_local_and_preserves_coverage() {
        let mut field = Wear {
            corner: [-10., -10.],
            dirt: vec![0; SIDE * SIDE].into_boxed_slice(),
        };
        field.stamp(0., 0., 3.);
        let at = |x| {
            let mut p = TownPaint {
                paved: 0.75,
                gravel: 0.10,
                green: 0.15,
                ..TownPaint::default()
            };
            field.apply(x, 0., &mut p);
            assert!((p.paved + p.earth + p.ruts - 0.75).abs() < 1e-6);
            assert_eq!((p.gravel, p.green, p.ruts), (0.10, 0.15, 0.));
            p.paved
        };
        assert!(at(0.) < at(0.5) && at(0.5) < at(1.));
        for x in [-11., 3., 117., 118.] {
            assert_eq!(at(x), 0.75);
        }
        assert!(!include_str!("../towns.rs").contains(".stamp("));
    }
}
