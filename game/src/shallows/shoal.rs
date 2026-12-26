//! School paths are local to the reef. No terrain queries or network
//! traffic while the swimmer scatters them and they gather again.
use super::{fish, Site};
use engine::prelude::*;
use std::f32::consts::TAU;

pub(super) struct Fish {
    species: usize,
    variant: usize,
    center: Vec3,
    radii: [f32; 2],
    phase: f32,
    side: f32,
    length: f32,
    flight: f32,
    /// Which way its round is turned, and how fast it goes beside others.
    turn: Vec2,
    pace: f32,
}

impl Default for Fish {
    fn default() -> Self {
        Self {
            species: 0,
            variant: 0,
            center: Vec3::ZERO,
            radii: [1.; 2],
            phase: 0.,
            side: 1.,
            length: 0.25,
            flight: 0.,
            turn: Vec2::X,
            pace: 1.,
        }
    }
}

/// Hover over a patch of open sand at the edge of cover. Opposite
/// escape directions separate the pair when a swimmer disturbs them.
pub(super) fn pair(center: Vec3, variant: usize) -> [Fish; 2] {
    [-1., 1.].map(|side| Fish {
        species: 1,
        variant: variant % 3,
        center: center + Vec3::Y * side * 0.1,
        radii: [0.83, 0.51],
        phase: variant as f32 * 1.72 + side * 0.38,
        side,
        length: 0.34,
        ..Fish::default()
    })
}

pub(super) fn stock(site: Site) -> Vec<Fish> {
    let mut school = Vec::new();
    for i in 0..24 {
        let rank = (i / 4) as f32;
        let file = (i % 4) as f32 - 1.5;
        let variant = match i {
            3 | 8 | 14 => 1,
            5 | 16 | 22 => 2,
            _ => 0,
        };
        school.push(Fish {
            species: 0,
            variant,
            center: site.surface() + Vec3::new(-7., -0.7 + file * 0.13, 0.),
            radii: [5. + file * 0.4, 1.9 + file * 0.32],
            phase: rank * 0.23 + file * 0.07,
            side: file.signum(),
            length: 0.23 + rank * 0.013,
            ..Fish::default()
        });
    }
    for i in 0..4 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let bank = site.surface() + Vec3::new(-2. + (i / 2) as f32 * 7., -1.12, side * 2.65);
        school.extend(pair(bank, i));
    }
    if let Some([x, z]) = super::gardens::wreck() {
        school.extend(pair(Vec3::new(x, site.sea - 1.45, z - 2.), 1));
    }
    for i in 0..3 {
        school.push(Fish {
            species: 2,
            variant: i,
            center: site.bed + Vec3::new(3. + i as f32 * 2., 0.17, 0.),
            radii: [0.7, 1.25],
            phase: i as f32 * 2.,
            side: 1.,
            length: 0.42,
            ..Fish::default()
        });
    }
    school
}

impl Fish {
    pub(super) fn swim(&mut self, time: f32, dt: f32, focus: Vec3) -> (usize, Place) {
        let pace = self.pace * [0.35, 0.66, 0.23][self.species];
        let angle = time * pace + self.phase;
        // The reef pairs pause together, then hurry to the next shelf.
        let angle = if self.species == 1 {
            angle + 0.74 * angle.sin()
        } else {
            angle
        };
        let (s, c) = angle.sin_cos();
        let [rx, rz] = self.radii;
        let turned = |x: f32, y: f32, z: f32| {
            let to = self.turn.rotate(Vec2::new(x, z));
            Vec3::new(to.x, y, to.y)
        };
        let path = self.center + turned(rx * c, 0.075 * (angle * 3.).sin(), rz * s);
        let alarm = (1. - path.distance(focus) / 2.4).clamp(0., 1.);
        let last = self.flight;
        let response = if alarm > last { 9. } else { 1.6 };
        self.flight += (alarm - last) * (1. - (-dt * response).exp());
        let away = match self.species {
            0 => Vec3::new(0., 0.07, 1.45 * self.side),
            1 => Vec3::new(0., 0.21, 0.92 * self.side),
            _ => Vec3::new(1.05, 0.22, 0.),
        };
        let p = path + away * self.flight;
        let v = turned(-rx * s, 0., rz * c) * pace + away * ((self.flight - last) / dt);
        let yaw = engine::flat::yaw_of(v);
        let stroke = time * [2.1, 1.6, 1.15][self.species] + self.phase / TAU;
        let phase = (stroke * fish::PHASES as f32) as usize % fish::PHASES;
        let place = Place::new(p.x, p.y, p.z)
            .with_scale(self.length)
            .with_yaw_deg(yaw)
            .with_roll_deg(8. * s + 18. * self.flight * self.side)
            .with_tint(fish::tint(self.species, self.variant));
        (self.species * fish::PHASES + phase, place)
    }
}

/// Over the drowned street: a silver school round the arches, and pairs of
/// buttonfish that keep to the light of the lanterns. Nothing swims lower
/// than the broken walls.
pub(super) fn street(bed: Vec3) -> Vec<Fish> {
    let mut out: Vec<Fish> = (0..22)
        .map(|i| {
            let file = (i % 4) as f32 - 1.5;
            Fish {
                species: 0,
                variant: usize::from(i % 9 == 4),
                center: bed + Vec3::new(0., 4.1 + file * 0.15, -7.5),
                radii: [5.6 + file * 0.4, 6.4 + file * 0.45],
                phase: (i / 4) as f32 * 0.11 + file * 0.03,
                side: file.signum(),
                length: 0.26 + 0.02 * (i % 5) as f32,
                ..Fish::default()
            }
        })
        .collect();
    for (i, [x, y, z]) in [[-1.4, 1.9, -8.3], [1.3, 2.1, -6.2], [-6.8, 3.4, -4.], [7., 3.6, -9.4]].into_iter().enumerate() {
        out.extend(pair(bed + Vec3::new(x, y, z), i));
    }
    out
}

/// The dye of the shoal that pours through a gate of rock.
const YELLOW: usize = 5;

/// The round a stream of fish takes over a great reef, m along x and z.
pub(super) const ROUND: [f32; 2] = [5.6, 4.2];

/// Over a great reef: a ribbon of hand-long fish, orange or blue, that winds
/// on without an end and pours past the corals, a few larger ones behind it,
/// and some bright ones that hang over one head.
pub(super) fn stream(seed: u64, middle: Vec3) -> Vec<Fish> {
    const SMALL: usize = 220;
    let mut rng = super::Rng::new(seed);
    // Orange shows far through the blue; every third stream is blue.
    let colour = if rng.chance(0.67) { 3 } else { 4 };
    let start = rng.range([0., TAU]);
    let mut out: Vec<Fish> = (0..SMALL)
        .map(|i| {
            let [file, tier] = [rng.range([-1., 1.]), rng.range([-1., 1.])];
            // Thick in the middle of the ribbon, thin at its ends.
            let along = i as f32 / SMALL as f32;
            let thick = (along * std::f32::consts::PI).sin().sqrt();
            Fish {
                species: 0,
                variant: colour,
                center: middle + Vec3::Y * (0.1 + 0.6 * tier * thick),
                radii: [ROUND[0] + 1.1 * file * thick, ROUND[1] + 0.8 * file * thick],
                phase: start + along * 3.7,
                side: if file < 0. { -1. } else { 1. },
                length: rng.range([0.17, 0.28]),
                ..Fish::default()
            }
        })
        .collect();
    out.extend((0..3).map(|i| Fish {
        species: 0,
        variant: 0,
        center: middle + Vec3::Y * rng.range([0.1, 0.6]),
        radii: [ROUND[0] * 0.8, ROUND[1] * 0.8],
        phase: start + 4.5 + i as f32 * 0.2,
        side: if i % 2 == 0 { -1. } else { 1. },
        length: rng.range([0.3, 0.42]),
        ..Fish::default()
    }));
    let head = middle + Vec3::new(rng.range([-3., 3.]), -0.2, rng.range([-2., 2.]));
    out.extend((0..9).map(|i| Fish {
        species: 1,
        variant: 7 - colour,
        center: head + Vec3::new(rng.range([-1.2, 1.2]), rng.range([-0.3, 0.6]), rng.range([-1.2, 1.2])),
        radii: [rng.range([0.25, 0.7]), rng.range([0.2, 0.6])],
        phase: rng.range([0., TAU]),
        side: if i % 2 == 0 { -1. } else { 1. },
        length: rng.range([0.12, 0.2]),
        ..Fish::default()
    }));
    out
}

/// Through a gate of rock: hundreds of yellow fish that pour out of the
/// valley behind it, turn in the gate and stream back again. `yaw_deg` is the
/// way through.
pub(super) fn through(seed: u64, middle: Vec3, yaw_deg: f32) -> Vec<Fish> {
    const COUNT: usize = 560;
    let mut rng = super::Rng::new(seed);
    let turn = Vec2::from(engine::flat::toward(yaw_deg));
    let start = rng.range([0., TAU]);
    (0..COUNT)
        .map(|i| {
            let along = i as f32 / COUNT as f32;
            // Loose knots in a band that never quite ends.
            let thick = 0.45 + 0.55 * (along * 5. * TAU).sin().abs();
            let [file, tier] = [rng.range([-1., 1.]), rng.range([-1., 1.])];
            Fish {
                variant: YELLOW,
                center: middle + Vec3::Y * 1.5 * tier * thick,
                radii: [19. + 2.2 * file * thick, 2.6 + 1.5 * file * thick],
                phase: start + along * TAU + rng.range([-0.05, 0.05]),
                side: if file < 0. { -1. } else { 1. },
                length: rng.range([0.3, 0.5]),
                turn,
                pace: 0.3,
                ..Fish::default()
            }
        })
        .collect()
}

/// Through a torn hull: silver fish that pour in over its deck and out at
/// the gap, turn over the sand and stream back.
pub(super) fn through_a_hull(seed: u64, middle: Vec3, yaw_deg: f32) -> Vec<Fish> {
    let mut out = through(seed, middle, yaw_deg);
    for f in &mut out {
        f.variant = 0;
        f.length *= 0.66;
        f.radii = [f.radii[0] * 0.52, f.radii[1] * 0.7];
    }
    out
}

/// Between the stems of a kelp forest: a loose file of silver fish that
/// winds round them half way up, and a few larger ones that hang still.
pub(super) fn sardines(seed: u64, middle: Vec3) -> Vec<Fish> {
    let mut rng = super::Rng::new(seed);
    let mut out = stream(rng.next_u64(), middle);
    // (Every third of the reef's ribbon: a file, not a crowd.)
    let mut n = 0;
    out.retain(|f| {
        n += 1;
        f.species == 0 && n % 3 == 0
    });
    for f in &mut out {
        f.variant = 0;
        f.length *= 1.15;
        f.center.y += rng.range([-0.5, 0.9]);
    }
    out
}

/// Over a coral head of a lagoon: a small loose cloud of bright fish that
/// goes round it, close to the corals.
pub(super) fn over_a_head(seed: u64, middle: Vec3) -> Vec<Fish> {
    let mut rng = super::Rng::new(seed);
    let variant = rng.count([0, 2]) as usize;
    let side = if rng.chance(0.5) { -1. } else { 1. };
    (0..rng.count([20, 34]))
        .map(|k| Fish {
            // Every fifth is a larger one of another kind.
            species: usize::from(k % 5 == 0),
            variant: if k % 5 == 0 { (variant + 1) % 3 } else { variant },
            center: middle + Vec3::Y * rng.range([-0.7, 0.4]),
            radii: [rng.range([1.8, 6.4]), rng.range([1.6, 5.2])],
            phase: rng.range([0., TAU]),
            side,
            length: rng.range([0.2, 0.36]),
            ..Fish::default()
        })
        .collect()
}

/// In the open water by a drop-off: some hundreds of silver fish that turn
/// as one, a long ball with its fish thick on the outside.
pub(super) fn silver(seed: u64, middle: Vec3) -> Vec<Fish> {
    const COUNT: usize = 420;
    let mut rng = super::Rng::new(seed);
    (0..COUNT)
        .map(|_| {
            let up = rng.range([-1., 1.]);
            let round = (1. - up * up).sqrt() * rng.f32().powf(0.35);
            Fish {
                species: 0,
                variant: 0,
                center: middle + Vec3::Y * 1.9 * up,
                radii: [0.4 + 5.6 * round, 0.3 + 3.1 * round],
                phase: rng.range([0., TAU]),
                side: if rng.chance(0.5) { -1. } else { 1. },
                length: rng.range([0.4, 0.58]),
                ..Fish::default()
            }
        })
        .collect()
}

pub(super) fn wild(seed: u64, water: crate::land::seabed::Water) -> Vec<Fish> {
    let mut rng = super::Rng::new(seed);
    let species = if water.sea {
        rng.count([0, 2]) as usize
    } else if rng.chance(0.65) {
        0
    } else {
        2
    };
    let count = [17, 6, 3][species];
    let variant = rng.count([0, 2]) as usize;
    let depth = water.level - water.bed.y;
    let y = if species == 2 {
        water.bed.y + 0.53
    } else {
        water.level - rng.range([0.85, (depth - 0.65).min(5.)])
    };
    let phase = rng.range([0., TAU]);
    (0..count)
        .map(|k| {
            let side = if k % 2 == 0 { -1. } else { 1. };
            Fish {
                species,
                variant: if water.sea {
                    variant
                } else if species == 2 {
                    1
                } else {
                    0
                },
                center: water.bed.with_y(y + 0.09 * side),
                radii: [rng.range([1., 2.3]), rng.range([0.68, 1.6])],
                phase: phase + 0.34 * k as f32,
                side,
                length: rng.range([0.25, 0.42]),
                ..Fish::default()
            }
        })
        .collect()
}
