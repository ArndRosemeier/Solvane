//! Cut the bedrock into the elevation field. Walkers, water, distant
//! terrain and the near voxel mesh must agree on each major ledge.
use super::{smoothstep, Grove, FALLS, MOUTH, SOURCE};
use crate::noise::{hash3, noise2, unit};

/// Flat-faced ribs separated by steep joints. Adjacent ribs can run into
/// one another. The three courses slip past each other along the river.
fn rib(seed: u64, along: f32, span: f32) -> f32 {
    let at = along / span;
    let cell = at.floor() as i64;
    let mut relief = 0_f32;
    for i in cell - 1..=cell + 1 {
        let h = hash3(seed, i, 0);
        let x = at - (i as f32 + 0.24 + 0.52 * unit(h));
        let width = 0.19 + 0.35 * unit(h.rotate_left(21));
        let strength = 0.25 + 0.75 * unit(h.rotate_left(43));
        let face = (width - x.abs()) * 4.8 + 0.25;
        relief = relief.max(strength * face.min(1. - x * 0.33));
    }
    relief
}

impl Grove {
    pub(super) fn carve(&self, x: f32, z: f32, plateau: f32) -> f32 {
        let v = z - self.origin[2];
        let dx = x - self.center(z);
        let d = dx.abs();
        if d >= 48. || !(MOUTH - 1. ..=SOURCE + 1.).contains(&v) {
            return plateau;
        }
        let y = self.level(z);
        let mut bed = y - 8.;
        let mut ridge = 0_f32;
        let mut free = 1_f32;
        let mut radius = 20. + 10. * noise2(0xc18f, x / 33., z / 31.);
        for lip in FALLS {
            let dz = v - lip.z;
            // Keep each waterfall clear over its full width, including
            // the travelling sheet on the downstream side.
            let spread = if dz < 0. { 6. } else { 0. };
            let blend = 1. - smoothstep(2., if dz < 0. { 26. } else { 14. }, dz.abs());
            free *= 1. - blend;
            radius += (lip.width * 0.5 + spread - radius) * blend;
            if (0. ..6.).contains(&dz) {
                bed += (y - 0.55 - bed) * (1. - dz / 6.).powi(2);
            }
            if let Some(mid) = lip.split {
                let at = (dx - mid).hypot(dz * 0.45);
                ridge = ridge
                    .max((1. - at / 3.8).max(0.) * if dz < 0. { lip.height + 12. } else { 9. });
            }
        }
        let seed = if dx > 0. { 0xbade } else { 0x55ab };
        let along = z + 0.24 * x;
        let buttress = rib(seed, along, 21.);
        let middle = rib(seed ^ 42, along, 13.);
        let crest = rib(seed ^ 78, along, 16.);
        let cut = noise2(0x82, x / 5., z / 6.);
        let foot = radius - free * (7. * buttress + 1.7 * cut);
        let a = d - foot;
        // A talus toe, then two set-backs. Break the shelves laterally
        // so no contour becomes a continuous horizontal band.
        let ledge = 5. + 4. * buttress - 4. * middle;
        let rim = ledge + 5. + 4. * middle - 4. * crest;
        let low = 0.27 + 0.16 * buttress;
        let high = 0.63 + 0.18 * middle;
        let rise = low * smoothstep(0., 3., a)
            + (high - low) * smoothstep(ledge, ledge + 2.8, a)
            + (1. - high) * smoothstep(rim, rim + 3., a);
        let crown = smoothstep(rim, rim + 2., a) * (1. - smoothstep(rim + 3., rim + 11., a));
        let bank = plateau.max(y + 4.);
        let rock = bed
            + (bank - bed) * rise
            + ridge
            + (crest * 9. + 1.8 * cut) * crown
            + 3. * cut * rise * (1. - rise);
        let end = smoothstep(MOUTH - 1., MOUTH + 12., v)
            * (1. - smoothstep(SOURCE - 12., SOURCE + 1., v));
        plateau + (rock - plateau) * end * (1. - smoothstep(36., 48., d))
    }
}

#[test]
fn the_banks_break_the_skyline_and_leave_an_open_channel() {
    for style in [super::Style::Crystal, super::Style::Arbor] {
        let g = Grove {
            town: 0,
            style,
            origin: [0.; 3],
            entry: [-300., 0., -120.],
        };
        for side in [-1., 1.] {
            let mut crown = 0_f32;
            let mut shelves = 0;
            for k in (93..145).step_by(3) {
                let z = k as f32;
                let x = g.center(z);
                let cut = |d: f32| g.carve(x + side * d, z, 22.);
                assert!(cut(5.) < g.level(z));
                assert_eq!(cut(48.), 22.);
                for i in 12..44 {
                    let d = i as f32;
                    let h = cut(d);
                    crown = crown.max(h - 22.);
                    if h > g.level(z) + 1. && h < 17. && (cut(d + 2.) - h).abs() < 1. {
                        shelves += 1;
                    }
                }
            }
            assert!(
                crown > 3. && shelves > 3,
                "{style:?} {side} {crown} {shelves}"
            );
        }
    }
}
