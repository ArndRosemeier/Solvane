//! A tilted chalk headland cut through along a weaker joint. Every face,
//! including the underside of the surviving cap, belongs to Land::density.
use engine::glam::{Vec2, Vec3};
use engine::prelude::Noise;

/// Dimensions are metres at unit scale. Mutate only via ChalkWindow::new.
pub struct ChalkWindow {
    centre: Vec3,
    along: Vec2,
    scale: f32,
    half: Vec2,
    seed: u64,
    grain: Noise,
}

impl ChalkWindow {
    /// Centre the opening at ground level. The bearing is the direction
    /// through the window, in radians from +x towards +z.
    pub fn new(centre: Vec3, bearing: f32, scale: f32, seed: u32) -> Self {
        assert!(scale.is_finite() && scale > 0. && centre.is_finite() && bearing.is_finite());
        let along = Vec2::from_angle(bearing);
        let half = (along.abs() * 107. + along.perp().abs() * 184.) * scale;
        Self {
            centre,
            along,
            scale,
            half,
            seed: seed as u64,
            grain: Noise::new(seed),
        }
    }

    pub(super) fn centre(&self) -> Vec3 {
        self.centre
    }

    pub(super) fn peak(&self, min: Vec2, max: Vec2) -> Option<f32> {
        let c = Vec2::new(self.centre.x, self.centre.z);
        (min.cmple(c + self.half).all() && max.cmpge(c - self.half).all())
            .then_some(self.centre.y + self.scale * 156.)
    }

    pub(super) fn add(&self, p: Vec3, ground: f32) -> f32 {
        let q = (p - self.centre) / self.scale;
        let delta = Vec2::new(q.x, q.z);
        let t = self.along.dot(delta);
        let x = self.along.perp_dot(delta);
        let y = q.y;
        if x.abs() > 184. || t.abs() > 107. || !(-64. ..=156.).contains(&y) {
            return ground;
        }
        let d = self
            .rock(x, y, t)
            .min(184. - x.abs())
            .min(107. - t.abs())
            .min(156. - y)
            .min(64. + y);
        ground.max(d * self.scale)
    }

    // Each triangle interpolates three heights with a constant slope.
    // Neighbours share edge values but never average their slopes.
    fn plane(&self, u: f32, v: f32, salt: u64) -> f32 {
        use solvane_areas::noise::{hash3, unit};
        let (i, j) = (u.floor(), v.floor());
        let (x, y) = (u - i, v - j);
        let h =
            |a: i64, b: i64| 2. * unit(hash3(self.seed ^ salt, i as i64 + a, j as i64 + b)) - 1.;
        let (corner, side) = if x > y {
            (h(1, 0), x - y)
        } else {
            (h(0, 1), y - x)
        };
        h(0, 0) * (1. - x.max(y)) + corner * side + h(1, 1) * x.min(y)
    }

    fn rock(&self, x: f32, y: f32, t: f32) -> f32 {
        // Two oblique fracture families. A joint continues through several
        // beds but changes direction at a cross fault.
        let bed = y - 0.19 * x + 0.09 * t;
        let joint = x + 0.31 * t - 0.24 * y;
        let strike = joint + 8. * self.plane(joint / 51., bed / 67., 37);
        let split = (strike + 9.) / 34.;
        let block = split.floor();
        let frac = split - block;
        let slip = self.plane(block, 0., 201);
        let fissure = (1. - 6. * frac.min(1. - frac)).max(0.);
        let sheet = bed + 4.5 * self.plane(x / 53., t / 42., 305);
        let (layer, ledge) = if sheet < 32. {
            (0., 4.)
        } else if sheet < 67. {
            (1., -2.)
        } else if sheet < 84. {
            (2., -8.)
        } else if sheet < 109. {
            (3., 1.)
        } else {
            (4., 7.)
        };
        let wear = self.plane(block, layer, 812);
        let weak = ((5. - (sheet - 81.).abs()).max(0.) * 1.4 + (3.4 - (sheet - 31.).abs()).max(0.))
            * (0.65 + wear).clamp(0., 1.);
        let flake = 3.2 * self.plane((joint - 0.51 * t) / 9.3, sheet / 6.4, 511)
            + 1.25 * self.plane((x + 0.78 * t) / 4.3, bed / 2.5, 402);
        let grain = 4.8 * wear + flake - 9. * fissure - weak;
        let course = 13. * slip + 0.86 * ledge + 12. * (frac - 0.5);
        let face =
            (36. + 0.056 * x + 0.045 * y + t + course).min(44. - 0.135 * x - t + 0.62 * course);
        let ramp = (0.29 * (-x - 32.)).max(0.);
        // Anchor the rim to horizontal position. A joint leaning with y
        // must never shift the roof plane back up above its own cut.
        let rim = x + 0.31 * t - 0.24 * (114. + 0.17 * x - ramp);
        let saddle = (19. - (rim + 63.).abs() * 0.92).max(0.);
        let crest =
            114. + 0.17 * x - ramp - saddle + 8. * self.plane(rim / 34., 0., 201) - 0.095 * t.abs();
        let notch = (34. - (rim - 88.).abs() * 1.8).max(0.);
        let skyline = crest - notch
            + 9. * self.plane(rim / 23., t / 38., 15)
            + 3.5 * self.plane(x / 7., t / 9., 93);
        let end = (146. - x + 0.12 * y - 0.44 * t).min(160. + x - 0.20 * y + 0.34 * t);
        let rim_depth = skyline - y;
        // Taper the outer corners beneath each exposed cap. Limit the
        // throw of a fault near the sky so it cannot suspend thin flakes.
        let support = (rim_depth * 0.62 + 33. - t.abs()).min(end + rim_depth * 0.38);
        let cape = rim_depth
            .min(support)
            .min(face.min(end + 0.25 * ledge) + grain);
        // Outward-dipping slabs left where the cliff face retreated.
        let blade = |u: f32, width: f32, height: f32, depth: f32, slope: f32| {
            let cheek = (width - u).min(0.76 * width + u);
            let crown = height - y + slope * u - 0.13 * t;
            crown.min(cheek.min(depth + t - 0.09 * y).min(20. - t) + grain * 0.41)
        };
        let rib = blade(joint - 128., 22., 106., 62., -0.51).max(blade(
            x + 0.32 * t - 75. + 0.08 * y,
            14.,
            64.,
            55.,
            0.4,
        ));
        let spur = blade(x - 0.22 * t + 112. + 0.11 * y, 22., 54., 54., 0.31).max(blade(
            joint + 155.,
            15.,
            42.,
            40.,
            -0.28,
        ));
        let mass = cape.max(rib).max(spur);
        // The breach follows two intersecting faults: one leaning pier,
        // a skewed lintel and a recess that steps back under the cap.
        let throat = x + 0.15 * t - 0.24 * y + 7.;
        let wall = (45. - throat - 0.09 * y).min(51. + throat - 0.18 * y);
        let roof = (132. - 1.81 * throat)
            .min(73. + 0.38 * throat)
            .min(79. + 0.13 * t);
        let void = (wall - 0.55 * ledge).min(roof - y + 4. * slip) + 0.16 * t.abs() - 0.65 * grain
            + 4.1 * self.plane(t / 19., x / 31., 301);
        // Broken material fans away from each pier at a shallower
        // angle. Leave the lower route open under the throat.
        let rubble = 3.6 * self.plane(x / 8., t / 9., 67) + 1.4 * self.plane(x / 3., t / 3., 564);
        let toe = (49. - (x - 106.).abs() * 0.43 - (t + 21.).abs() * 0.72)
            .max(34. - (x + 94.).abs() * 0.56 - (t + 9.).abs() * 0.64);
        let apron = (toe - y + rubble)
            .min(12. + 0.7 * (x.abs() - 66.))
            .min(104. - t.abs());
        mass.min(-void).max(apron.min(x.abs() - 38.))
    }

    /// Place trees on the rim and small clusters on the apron. Look for
    /// a real upper surface with supporting rock across the root ball.
    pub(super) fn dress(&self, land: &super::Land, tile: &mut engine::stream::Tile) {
        use engine::prelude::Place;
        use engine::stream::{TerrainColumn, TerrainSurface};
        use solvane_areas::noise::{hash3, unit};
        if self.peak(tile.min(), tile.max()).is_none() {
            return;
        }
        let seed = tile.seed() as u64;
        let cells = (tile.size() / (3.4 * self.scale)).ceil().clamp(1., 72.) as i64;
        let step = tile.size() / cells as f32;
        for i in 0..cells {
            for j in 0..cells {
                let key = hash3(seed, i, j);
                let r = |k| unit(hash3(key, k, 23));
                let at = tile.min() + Vec2::new(i as f32 + r(0), j as f32 + r(1)) * step;
                let local = (at - Vec2::new(self.centre.x, self.centre.z)) / self.scale;
                let (x, t) = (self.along.perp_dot(local), self.along.dot(local));
                if x.abs() > 178. || t.abs() > 102. {
                    continue;
                }
                let clump = self.grain.sample2(x / 24., t / 13.);
                if r(2) > 0.53 + 0.65 * clump {
                    continue;
                }
                let column = TerrainColumn::new(land, at.x, at.y);
                let lo = column
                    .height_with(engine::stream::HeightQuery::Base)
                    .unwrap_or(self.centre.y);
                let hi = self.centre.y + self.scale * 157.;
                let Some(y) = column
                    .surfaces(lo, hi, 2. * self.scale)
                    .filter_map(|s| match s {
                        TerrainSurface::Floor(y) => Some(y),
                        _ => None,
                    })
                    .last()
                else {
                    continue;
                };
                let h = (y - lo) / self.scale;
                if h < 2. || column.density(y - 1.6) <= 0. || column.density(y + 1.6) > 0. {
                    continue;
                }
                let crown = h > 60.;
                let (kind, size, sink) = if crown && r(3) < 0.054 && clump > 0. {
                    ("stone_pine", 0.58 + r(4) * 0.61, 0.65)
                } else if !crown && r(3) < 0.45 {
                    ("boulder", 0.8 + r(4) * 2.9, 0.52)
                } else {
                    ("shrub", 0.83 + r(4) * 2.36, 0.42)
                };
                if ![Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y].into_iter().all(|d| {
                    let p = at + d * (0.6 * size);
                    let c = TerrainColumn::new(land, p.x, p.y);
                    c.density(y - 1.3) > 0. && c.density(y + 1.6) < 0.
                }) {
                    continue;
                }
                if let Some(model) = land.models.by_kind(kind, key) {
                    let place = Place::new(at.x, y - sink * size, at.y)
                        .with_yaw_deg(360. * r(5))
                        .with_stretch(Vec3::splat(size));
                    land.stand(tile, model, place);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_fracture_plane_has_a_constant_slope_and_a_sharp_joint() {
        let w = ChalkWindow::new(Vec3::ZERO, 0., 1., 873);
        // Crossing the diagonal must change slope without a jump or fillet.
        for cell in [-2., 0., 3.] {
            let at = |i: i32| w.plane(cell + 0.125 * i as f32, 0.5, 37);
            let slope = |i| at(i + 1) - at(i);
            for i in [0, 1, 2, 4, 5, 6] {
                assert!((slope(i) - slope(i + 1)).abs() < 1e-6);
            }
            assert!((slope(3) - slope(4)).abs() > 1e-5);
        }
    }

    #[test]
    fn a_rotated_window_keeps_its_opening_and_its_bounds() {
        let centre = Vec3::new(-720., 24., -233.);
        for (i, a) in [0., 1.2, 2.4].into_iter().enumerate() {
            let w = ChalkWindow::new(centre, a, 1., i as u32);
            let dir = Vec2::from_angle(a);
            let point = |x: f32, y: f32, t: f32| {
                let p = dir * t + dir.perp() * x;
                centre + Vec3::new(p.x, y, p.y)
            };
            for t in -20..=20 {
                let t = t as f32;
                assert!(w.add(point(0., 8., t), -8.) < 0.);
                assert!(w.add(point(0., 97., t), -97.) > 0.);
            }
            for x in [-94., 94.] {
                let p = point(x, 50., 0.);
                assert!(w.add(p, -50.) > 0.);
                let xz = Vec2::new(p.x, p.z);
                assert!(w.peak(xz, xz).unwrap() > p.y);
            }
            let away = point(320., 8., 0.);
            let xz = Vec2::new(away.x, away.z);
            assert!(w.peak(xz, xz).is_none());
            assert_eq!(w.add(away, -8.), -8.);
        }
    }
}
