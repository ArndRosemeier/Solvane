//! Rock breaking through the land (recipe `relief.rugged`). Round hills are
//! the exception (Arnd, 2026-12-20): where the land is steep, or along a
//! ridge's crest, the rock under the soil shows as real shape, never as
//! paint on a round hill. It breaks into flat faces along two families of
//! joints (crags, [`bedrock::fractures`]) and its hard beds stand out as
//! ledges with steep risers, where Engine's cliff faces push out blocks.
//!
//! Pure functions of the point and the land under it: the same in every
//! tile, at every level of detail, on every machine.
use super::bedrock;
use crate::noise::{fbm2, hash3, smoothstep, unit};
use crate::recipes::RuggedSpec;

/// How wide a ledge's riser is, metres: steep enough for rock to stand in
/// it, and wider than the near voxels so it never comes out as a seam.
const RISER_M: f32 = 2.2;
/// Over how far a ledge steps from one joint block to the next, metres.
const JOINT_W_M: f32 = 2.5;

/// The land before its rock, at a point.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Lay {
    /// Rise per metre.
    pub slope: f32,
    /// How near a map ridge's crest the point lies, 0..1 (1 on it).
    pub crest: f32,
    /// How far from places and placed things, 0..1: 0 keeps the rock
    /// out (a town, a pocket and the ground its people walk stay as the
    /// map has them), 1 lets it break through.
    pub calm: f32,
}

/// The bearing of the beds' strike and the direction they dip, as unit
/// vectors in x, z.
fn strike(s: &RuggedSpec) -> ([f32; 2], [f32; 2]) {
    let a = s.strike_deg.to_radians();
    let (sn, c) = a.sin_cos();
    ([c, sn], [-sn, c])
}

/// Whether the region's soil covers its rock here (0) or lets it show (1).
fn patch(seed: u64, s: &RuggedSpec, x: f32, z: f32) -> f32 {
    if s.share >= 1.0 {
        return 1.0;
    }
    let sc = s.patch_m.max(1.0);
    let n = fbm2(seed ^ 0x2A66_ED01, x / sc, z / sc, 3) * 0.5 + 0.5;
    // The noise centres on 0.5, mostly within 0.3 of it.
    let at = 0.5 + 0.3 * (1.0 - 2.0 * s.share.clamp(0.0, 1.0));
    smoothstep(at - 0.06, at + 0.06, n)
}

/// How much of the land at a point is broken rock, 0..1: the steep land and
/// the ridges' crests, where the region's soil lets it show.
pub(crate) fn rockiness(seed: u64, s: &RuggedSpec, x: f32, z: f32, lay: Lay) -> f32 {
    let steep = smoothstep(s.slope[0], s.slope[1].max(s.slope[0] + 0.01), lay.slope);
    let crest = s.ridges.clamp(0.0, 1.0) * smoothstep(0.55, 0.9, lay.crest);
    let r = steep.max(crest);
    if r <= 0.0 {
        return 0.0;
    }
    r * patch(seed, s, x, z) * lay.calm
}

/// How much the rock raises (or cuts into) the land at a point, metres,
/// on the height `h` it has so far.
pub(crate) fn rise(seed: u64, s: &RuggedSpec, x: f32, z: f32, h: f32, lay: Lay) -> f32 {
    let early = smoothstep(0.7 * s.slope[0], s.slope[0].max(1e-3), lay.slope);
    let crest = s.ridges.clamp(0.0, 1.0) * smoothstep(0.45, 0.8, lay.crest);
    if early.max(crest) <= 0.0 {
        return 0.0;
    }
    let shown = patch(seed, s, x, z);
    if shown <= 0.0 {
        return 0.0;
    }
    let r = rockiness(seed, s, x, z, lay);
    let mut add = 0.0;
    if r > 0.0 {
        add += r * crag(seed, s, x, z, h);
    }
    // Ledges show a little before the crags do: bands of rock across a
    // hillside that is still mostly soil.
    // On land already steep the crags are the rock: stepping it as well
    // laid level treads that grew grass and trees, and a mountainside of
    // broken faces read greener and smoother from afar than before.
    let w = early.max(crest) * shown * lay.calm * (1.0 - smoothstep(0.85, 1.3, lay.slope));
    add + w * ledge(seed, s, x, z, h + add, lay.slope)
}

/// The broken face: flat planes meeting at joints on the region's strike.
fn crag(seed: u64, s: &RuggedSpec, x: f32, z: f32, h: f32) -> f32 {
    let [amount, spacing] = s.crag_m;
    if amount <= 0.0 {
        return 0.0;
    }
    let sp = spacing.max(1.0);
    let ([ax, az], [bx, bz]) = strike(s);
    let u = (x * ax + z * az) / sp;
    let v = (x * bx + z * bz) / sp;
    let (r, _) = bedrock::fractures(seed ^ 0x5106_6ED0, u, v, h);
    // (About -0.75 .. 0.32: deep joints between faces that stand out.)
    amount * (r * 1.6).clamp(-1.0, 0.55)
}

/// The beds stepped into ledges: a hard bed's top stands as a near-level
/// shelf, its edge a riser of rock; a soft bed weathers back to the slope.
/// Along the strike the joints cut the ledges into blocks, each a little
/// higher or lower than the next. Measured from the land's mean, so the
/// hillside keeps its height.
fn ledge(seed: u64, s: &RuggedSpec, x: f32, z: f32, h: f32, slope: f32) -> f32 {
    if s.bed_m <= 0.0 {
        return 0.0;
    }
    let bed = s.bed_m.max(0.5);
    let ([ax, az], [bx, bz]) = strike(s);
    let along = x * ax + z * az;
    let across = x * bx + z * bz;
    let t0 = (h + s.dip * across) / bed;
    // Beds of uneven thickness: the count of beds runs faster and slower
    // with height (never backwards).
    let t0 = t0 + 0.3 * fbm2(seed ^ 0x7B1C, t0 / 1.7, 0.5, 2);
    // Joint blocks along the strike, their lengths wandering.
    let block = (bed * 5.0).max(12.0);
    let wander = 0.45 * block * fbm2(seed ^ 0x1E06, x / (block * 3.0), z / (block * 3.0), 2);
    let a = (along + wander) / block;
    let cell = a.floor();
    let into = (a - cell) * block;
    // Each block's shift wanders slowly from bed to bed (never so fast that
    // a higher bed comes out below a lower one).
    let lo = (t0 / 3.0).floor();
    let up = smoothstep(0.0, 1.0, t0 / 3.0 - lo);
    let shift = |c: f32| {
        let at = |b: f32| unit(hash3(seed ^ 0x5417_F7, c as i64, b as i64)) - 0.5;
        0.6 * (at(lo) + (at(lo + 1.0) - at(lo)) * up)
    };
    let here = shift(cell);
    let next = if into < block * 0.5 {
        shift(cell - 1.0)
    } else {
        shift(cell + 1.0)
    };
    let edge = into.min(block - into);
    let blend = 0.5 * (1.0 - smoothstep(0.0, JOINT_W_M, edge));
    let t = t0 + here + (next - here) * blend;
    let k = t.floor();
    let f = t - k;
    // A hard bed stands as a ledge; whether one is hard wanders across the
    // land, so the same bed is a cliff band here and a grassy slope there.
    let wobble = 0.3 * fbm2(seed ^ 0xBED5, x / 420.0, z / 420.0, 2);
    let roll = unit(hash3(seed ^ 0x4A2D, k as i64, 0x77));
    let hard = smoothstep(-0.08, 0.08, s.hard + wobble - roll);
    let keep = 0.25;
    let bank = (RISER_M * slope.max(0.02) / bed).clamp(0.04, 0.6);
    let stepped = keep * f + (1.0 - keep) * smoothstep(1.0 - bank, 1.0, f);
    let g = f + hard * (stepped - f);
    // g - f lies within -(1 - keep) .. 0 of a bed: centre it on the mean
    // (a constant, so no seam where a hard bed meets a soft one).
    ((g - f) + s.hard.clamp(0.0, 1.0) * (1.0 - keep) * 0.5) * bed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> RuggedSpec {
        RuggedSpec {
            note: None,
            slope: [0.3, 0.7],
            share: 0.6,
            patch_m: 200.0,
            crag_m: [8.0, 30.0],
            bed_m: 5.0,
            hard: 0.55,
            strike_deg: 30.0,
            dip: 0.05,
            ridges: 0.5,
            slabs: 0.3,
        }
    }

    #[test]
    fn flat_land_keeps_its_height_and_rock_stays_bounded() {
        let s = spec();
        let mut rough = 0;
        for i in 0..400 {
            let (x, z) = (i as f32 * 13.7 - 2000.0, i as f32 * 7.3 + 300.0);
            let flat = Lay {
                slope: 0.05,
                crest: 0.0,
                calm: 1.0,
            };
            assert_eq!(rise(7, &s, x, z, 40.0, flat), 0.0);
            let steep = Lay {
                slope: 0.9,
                crest: 0.0,
                calm: 1.0,
            };
            let r = rise(7, &s, x, z, 40.0 + i as f32 * 0.37, steep);
            assert!(r.is_finite() && r.abs() <= 8.0 + 5.0, "{r}");
            rough += (r.abs() > 1.0) as usize;
        }
        // Rock shows on a good part of the steep land, not all of it.
        assert!(rough > 80 && rough < 380, "{rough}");
    }

    #[test]
    fn the_rock_has_no_seams_between_neighbouring_points() {
        // Continuous: no step between two points 5 cm apart is a cliff
        // taller than a riser of a bed allows at that distance.
        let s = spec();
        let lay = Lay {
            slope: 0.8,
            crest: 0.0,
            calm: 1.0,
        };
        let mut worst = 0.0f32;
        for i in 0..4000 {
            let x = -500.0 + i as f32 * 0.25;
            let z = 120.0 + i as f32 * 0.11;
            let h = 60.0 + 0.8 * i as f32 * 0.25;
            let a = rise(3, &s, x, z, h, lay);
            let b = rise(3, &s, x + 0.05, z, h + 0.04, lay);
            worst = worst.max((a - b).abs());
        }
        assert!(worst < 0.5, "{worst}");
    }

    #[test]
    fn steep_land_breaks_into_ledges_with_steep_risers() {
        // Walk down a straight slope of 0.5: somewhere the rock must rise
        // more steeply than Engine's cliff faces need (1.1) over a metre.
        let s = RuggedSpec {
            share: 1.0,
            ..spec()
        };
        let lay = Lay {
            slope: 0.5,
            crest: 0.0,
            calm: 1.0,
        };
        let ground = |d: f32| 100.0 - 0.5 * d + rise(11, &s, 0.0, d, 100.0 - 0.5 * d, lay);
        let steepest = (0..400)
            .map(|i| (ground(i as f32 * 0.5) - ground(i as f32 * 0.5 + 1.0)).abs())
            .fold(0.0f32, f32::max);
        assert!(steepest > 1.1, "{steepest}");
    }
}
