//! Shuttered reliefs on the exposed ends of merchant rows. Inspired by
//! calibration/landmarks/reference/port-street.png. No actual openings.
use super::{add_box, add_box_on_wall, chalk, offset, quad, Street};
use engine::prelude::*;

const BAYS: usize = 144;

// Mutate only via Budget::dress. All end walls share the existing three batches.
#[derive(Default)]
pub(super) struct Budget(usize);

impl Budget {
    pub(super) fn dress(
        &mut self,
        s: &mut Street,
        frame: Mat4,
        width: f32,
        height: f32,
        seed: u32,
        storey: usize,
    ) -> EngineResult<()> {
        let n = (width / 3.1).round().clamp(2., 5.) as usize;
        if height < 2.85 || width < 4.5 || self.0 + n > BAYS {
            return Ok(());
        }
        self.0 += n;
        let tint = [
            rgb(67, 138, 132),
            rgb(96, 141, 107),
            rgb(96, 130, 162),
            rgb(165, 88, 59),
        ][seed.count_ones() as usize % 4];
        let pitch = (width - 0.55) / n as f32;
        let rise = (height * 0.51).clamp(1.42, 2.14);
        let y = (height - rise) * 0.44;
        add_box_on_wall(
            &mut s.stone,
            &offset(frame, 0., height - 0.24, 0.05),
            Vec3::new(width - 0.03, 0.14, 0.16),
            chalk(),
        )?;
        for i in 0..n {
            let x = (i as f32 - (n - 1) as f32 * 0.5) * pitch;
            let f = offset(frame, x, y, 0.);
            // Deep shade behind pairs of folded panels, with a bright
            // sill, raised stiles and a shallow segmental arch.
            add_box_on_wall(
                &mut s.oak,
                &offset(f, 0., 0., 0.024),
                Vec3::new(1.14, rise, 0.084),
                rgb(57, 46, 40),
            )?;
            for side in [-1., 1.] {
                add_box(
                    &mut s.canvas,
                    &offset(f, side * 0.267, 0.045, 0.088),
                    Vec3::new(0.502, rise - 0.09, 0.064),
                    tint,
                )?;
                add_box(
                    &mut s.stone,
                    &offset(f, side * 0.617, 0., 0.055),
                    Vec3::new(0.126, rise, 0.156),
                    chalk(),
                )?;
            }
            for rail in [0.14, rise - 0.22] {
                // Painted crossbars sit flush on the two shutter leaves.
                quad(
                    &mut s.canvas,
                    &offset(f, 0., rail, 0.128),
                    [
                        Vec3::new(-0.527, 0., 0.),
                        Vec3::new(0.527, 0., 0.),
                        Vec3::new(0.527, 0.072, 0.),
                        Vec3::new(-0.527, 0.072, 0.),
                    ],
                    Vec3::Z,
                    rgb(78, 64, 51),
                )?;
            }
            add_box_on_wall(
                &mut s.stone,
                &offset(f, 0., -0.15, 0.108),
                Vec3::new(1.6, 0.16, 0.26),
                chalk(),
            )?;
            let arch = |j: usize, y: f32, z: f32| {
                let t = j as f32 / 3. - 1.;
                Vec3::new(t * 0.72, rise + 0.22 * (1. - t * t) + y, z)
            };
            for j in 0..6 {
                quad(
                    &mut s.stone,
                    &f,
                    [
                        arch(j, 0., 0.16),
                        arch(j + 1, 0., 0.16),
                        arch(j + 1, 0.16, 0.16),
                        arch(j, 0.16, 0.16),
                    ],
                    Vec3::Z,
                    chalk(),
                )?;
                quad(
                    &mut s.stone,
                    &f,
                    [
                        arch(j, 0., 0.16),
                        arch(j + 1, 0., 0.16),
                        arch(j + 1, 0., -0.02),
                        arch(j, 0., -0.02),
                    ],
                    -Vec3::Y,
                    rgb(190, 149, 110),
                )?;
            }
            let key = seed.rotate_left(11).wrapping_add(storey as u32 * 7);
            if i == key as usize % n && (storey == 0 || key % 3 != 0) {
                super::super::blossom(&mut s.canvas, offset(f, 0., -0.05, 0.21), y + 0.48, key)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relief_fits_above_ground_and_stops_at_the_street_budget() {
        let mut budget = Budget(BAYS - 3);
        let mut s = Street::default();
        for _ in 0..2 {
            budget
                .dress(&mut s, offset(Mat4::IDENTITY, 0., 3.5, 0.), 9., 3.5, 71, 0)
                .unwrap();
        }
        assert_eq!(budget.0, BAYS);
        for m in [&s.stone, &s.oak, &s.canvas] {
            let (lo, hi) = m.bounds().unwrap();
            assert!(lo.y > 2.55 && hi.y < 7.);
            assert!(lo.x >= -4.5 && hi.x <= 4.5 && hi.z < 0.48);
            assert!(m.face_count() < 260);
        }
    }
}
