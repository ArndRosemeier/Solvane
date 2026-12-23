//! Look for the pale broken stone between the fans. That lane of sand
//! leads to the arch from either direction. Everything here uses the
//! stream's instanced models, including the debris at the foot of a ledge.
use super::*;

fn height(kind: &str) -> f32 {
    match kind {
        GRASS => 0.62,
        KELP => 3.,
        IVORY => 1.52,
        PLATES => 1.3,
        TALUS => 0.66,
        FANS => 0.9,
        _ => unreachable!("unknown seabed model {kind}"),
    }
}

/// The same headroom applies to the top of a ledge and to roots on sand.
fn growth(
    kind: &'static str,
    mut at: Place,
    level: f32,
    rng: &mut Rng,
    put: &mut impl FnMut(&'static str, u64, Place),
) {
    at.scale = at.scale.min((level - at.position.y - 0.35) / height(kind));
    if at.scale >= 0.44 {
        put(kind, rng.next_u64(), at);
    }
}

impl Site {
    /// Each shelf has an offset cap (see rock::shelf). Group the larger
    /// specimens on its crest, with smaller, uneven satellites either side.
    fn ledges(self, put: &mut impl FnMut(&'static str, u64, Place)) {
        if !self.water.sea {
            return;
        }
        let mut rng = Rng::new(self.seed ^ 0xC0A1);
        let deep = self.water.depth() > SUNLIT_DEPTH;
        let bed = self.water.bed;
        let mut ledge = |s: Place, h: f32, main: &'static str| {
            let frame = s.to_matrix();
            let crown = |x, z| frame.transform_point3(Vec3::new(x + rock::CAP_SHIFT, h - 0.105, z));
            let mut place = |kind: &'static str, p: Vec3, size| {
                let yaw = s.yaw_degrees + rng.range([-36., 36.]);
                growth(
                    kind,
                    Place::new(p.x, p.y, p.z).with_scale(size).with_yaw_deg(yaw),
                    self.water.level,
                    &mut rng,
                    put,
                );
            };
            place(if deep { IVORY } else { main }, crown(0., 0.), 1.24);
            if deep {
                return;
            }
            let side = if main == KELP { PLATES } else { FANS };
            place(side, crown(-0.74, 0.22), 0.76);
            place(GRASS, crown(0.52, -0.43), 1.23);
            if s.stretch.x > 0.8 {
                place(FANS, crown(0.18, 0.74), 0.71);
                place(FANS, crown(0.72, 0.28), 0.92);
                place(GRASS, crown(-0.56, -0.38), 0.86);
            }
            // A shelf that stands alone has room for more.
            if self.form != Some(Form::Channel) {
                place(PLATES, crown(0.98, -0.12), 0.58);
                place(FANS, crown(-1.02, -0.2), 0.66);
            }
        };
        let at = Place::new(bed.x, bed.y, bed.z).with_yaw_deg(self.yaw);
        match self.form {
            Some(Form::Channel) => {
                for (i, (s, h)) in self.shoulders().enumerate() {
                    let main = if i % 3 == 0 {
                        KELP
                    } else if i % 2 == 0 {
                        FANS
                    } else {
                        PLATES
                    };
                    ledge(s, h, main);
                }
                // Even on the roof, leave the central crossing free.
                for side in [-1., 1.] {
                    let p =
                        at.to_matrix()
                            .transform_point3(Vec3::new(side * 2.35, 5.91, side * 0.68));
                    growth(
                        if deep { IVORY } else { PLATES },
                        Place::new(p.x, p.y, p.z)
                            .with_scale(1.05)
                            .with_yaw_deg(self.yaw),
                        self.water.level,
                        &mut rng,
                        put,
                    );
                }
            }
            Some(Form::Table(h)) => ledge(at, h, PLATES),
            None => {}
        }
    }

    /// The four toes trail down into the sand outside the mouths.
    /// Elsewhere the local heading makes two rough parallel banks with
    /// gaps and a raised head on each. A few deep fans survive in shade.
    fn banks(self, rng: &mut Rng, mut plant: impl FnMut(&'static str, [f32; 2], f32, f32)) {
        let sea = self.water.sea;
        let deep = self.water.depth() > SUNLIT_DEPTH;
        let channel = self.form == Some(Form::Channel);
        let frame = flat::Frame::new(self.water.bed, self.yaw);
        let count = if deep { 4 } else { 6 };
        for i in 0..count {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let end = if i % 4 < 2 { -1. } else { 1. };
            let flank = channel && i < 4;
            let (x, z) = if flank {
                (rng.range([3.65, 4.74]), rng.range([9.05, 9.78]))
            } else if channel {
                (rng.range([9.87, 10.75]), rng.range([0., 3.]))
            } else {
                let x = if self.form.is_some() {
                    rng.range([5.75, 8.])
                } else {
                    rng.range([3.85, 7.85])
                };
                (
                    x,
                    if i < 4 {
                        rng.range([5.1, 8.4])
                    } else {
                        rng.range([-1.9, 1.9])
                    },
                )
            };
            let bank = |dx, dz| frame.to_world([(x + dx) * side, (z + dz) * end]);
            let main = if !sea {
                GRASS
            } else if deep {
                IVORY
            } else if self.water.depth() < 2.4 {
                FANS
            } else if rng.chance(0.45) {
                KELP
            } else {
                PLATES
            };
            let yaw = self.yaw + rng.range([-29., 29.]);
            plant(main, bank(0., 0.), rng.range([0.83, 1.53]), yaw);
            if sea {
                plant(TALUS, bank(-0.37, 0.36), rng.range([0.72, 0.98]), yaw);
                if deep {
                    continue;
                }
                let second = if main == KELP && rng.chance(0.48) {
                    PLATES
                } else {
                    FANS
                };
                plant(
                    second,
                    bank(0.76, 0.61),
                    rng.range([0.78, 1.19]),
                    yaw + 113.,
                );
                plant(FANS, bank(-0.55, 0.97), rng.range([0.53, 0.89]), yaw - 54.);
            }
            // Long, broken ribbons of shorter weed fringe the broken stone.
            let tufts = if sea { 4 } else { 7 };
            for j in 0..tufts {
                let dx = rng.range([-1.14, 0.24]);
                let dz = rng.range([-0.23, 0.23]) + 0.58 * (j as f32 - 1.);
                plant(
                    GRASS,
                    bank(dx, dz),
                    rng.range([0.79, 1.63]),
                    rng.range([-30., 30.]),
                );
            }
        }
    }

    pub(super) fn plant(self, c: &Continent, mut put: impl FnMut(&'static str, u64, Place)) {
        self.ledges(&mut put);
        let mut rng = Rng::new(self.seed ^ 0xDA77);
        let mut variant = Rng::new(self.seed ^ 0xCA1C);
        // Only pay for the detailed reservation check when a bank could
        // reach a protected dive, road, town or dungeon.
        let bed = self.water.bed;
        let edge = protected(c, bed.x, bed.z, 17.);
        self.banks(&mut rng, |kind, [x, z], size, yaw| {
            let Some(w) = water(c, x, z) else { return };
            if w.sea != self.water.sea || c.under_deck(x, z) || (edge && protected(c, x, z, 2.)) {
                return;
            }
            growth(
                kind,
                Place::new(x, w.bed.y, z).with_scale(size).with_yaw_deg(yaw),
                w.level,
                &mut variant,
                &mut put,
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn chips_are_low_anchored_and_inside_their_clearance() -> EngineResult<()> {
        for seed in 1..=3 {
            let talus = rock::talus(seed)?;
            let (lo, hi) = talus.bounds().unwrap();
            assert!(lo.y < -0.15 && hi.y > 0.08 && hi.y < height(TALUS));
            let broken = talus.build();
            assert!(broken.triangle_count() <= 340);
            assert!(broken
                .positions
                .iter()
                .all(|p| flat::dist(*p, Vec3::ZERO) < 1.5));
        }
        Ok(())
    }

    #[test]
    fn both_mouths_have_layered_banks_and_an_open_swim_lane() {
        for seed in 1..=24 {
            let site = Site {
                water: Water {
                    bed: Vec3::new(-152.6, -9., 231.4),
                    level: 0.,
                    sea: true,
                },
                seed,
                form: Some(Form::Channel),
                yaw: seed as f32 * 23.7,
            };
            let frame = flat::Frame::new(site.water.bed, site.yaw);
            let mut sides = [false; 4];
            let mut layers = BTreeSet::new();
            let mut count = 0;
            let mut check = |kind: &'static str, p: Place| {
                let [x, z] = frame.to_own(p.position);
                let radius = match kind {
                    GRASS => 0.45,
                    PLATES | KELP => 1.17,
                    TALUS => 1.5,
                    _ => 1.,
                };
                assert!(x.abs() - p.scale * radius > 1., "{kind} at {x},{z}");
                assert!(p.position.y + p.scale * height(kind) <= -0.349);
                if z.abs() > 8. && kind == FANS {
                    sides[usize::from(x > 0.) + 2 * usize::from(z > 0.)] = true;
                }
                layers.insert(kind);
                count += 1;
            };
            site.ledges(&mut |kind, _, p| check(kind, p));
            site.banks(&mut Rng::new(seed), |kind, [x, z], scale, _| {
                check(kind, Place::new(x, -9., z).with_scale(scale))
            });
            assert!(sides.iter().all(|s| *s));
            assert_eq!(layers, BTreeSet::from([FANS, KELP, PLATES, GRASS, TALUS]));
            assert!(count <= 88);
        }
    }

    #[test]
    fn colony_heads_scale_to_shallow_water_and_skip_the_surf() {
        for kind in [FANS, KELP, PLATES, GRASS, TALUS, IVORY] {
            let mut rng = Rng::new(1);
            let mut sizes = vec![];
            for room in [0.1, 0.65, 2.] {
                growth(
                    kind,
                    Place::default(),
                    0.35 + height(kind) * room,
                    &mut rng,
                    &mut |_, _, p| sizes.push(p.scale),
                );
            }
            assert_eq!(sizes.len(), 2);
            assert!((sizes[0] - 0.65).abs() < 1e-5 && sizes[1] == 1.);
        }
    }
}
