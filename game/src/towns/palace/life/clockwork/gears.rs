//! Trains of wheels where people walk by. Every tooth stands in a gap of the
//! wheel it drives, so what turns one turns them all.
use super::*;
use solvane_base::{ease::ease, flat};
use std::f32::consts::PI;

pub(super) struct Kind {
    model: &'static str,
    teeth: usize,
    /// From its axle to the end of a tooth, and to the foot of one (m).
    tip: f32,
    root: f32,
}

/// The three wheels of `palace/palace_gear_*.glb`: axle at the origin, along Z.
/// One size of tooth, and with every one of them a gap lies on its own X.
pub(super) const KINDS: [Kind; 3] = [
    Kind { model: "gear_large", teeth: 52, tip: 1.1, root: 1.02 },
    Kind { model: "gear_middle", teeth: 30, tip: 0.64, root: 0.57 },
    Kind { model: "gear_small", teeth: 16, tip: 0.34, root: 0.29 },
];

/// Its mesh, one for all of its places: gilt and steel wear one surface.
pub(super) fn wheel(kind: &Kind) -> EngineResult<Mesh> {
    let mut parts = glass::props::dressed(kind.model)?;
    match (parts.pop(), parts.is_empty()) {
        (Some(whole), true) => Ok(whole),
        _ => Err(EngineError::InvalidValue(format!("{} has more than one surface", kind.model))),
    }
}

const L: usize = 0;
const M: usize = 1;
const S: usize = 2;

/// Beyond this a train is not drawn (the great ones behind the dials: [`FAR_M`]).
const NEAR_M: f32 = 85.;
const FAR_M: f32 = 170.;

/// What turns the first wheel of a train.
#[derive(Clone, Copy)]
enum Drive {
    /// The minute hand of the dial on the same axle: it races back with it.
    Hand,
    /// A small step every second, so many radians.
    Tick(f64),
    /// Without a rest, radians a second.
    Run(f64),
    /// Tooth by tooth, let go by the sun in the stair.
    Escape,
}

impl Drive {
    fn turned(self, seconds: f64, hands: Hands) -> f64 {
        match self {
            Self::Hand => f64::from(hands.minute_rad()),
            Self::Tick(step) => step * (seconds.floor() + f64::from(ease((seconds.fract() * 5.) as f32))),
            Self::Run(rate) => rate * seconds,
            Self::Escape => heavens::escaped(seconds) * std::f64::consts::TAU / KINDS[L].teeth as f64,
        }
    }
}

struct Wheel {
    kind: usize,
    /// The wheel that drives it.
    #[cfg_attr(not(test), expect(dead_code, reason = "a test looks at the teeth of both"))]
    by: Option<usize>,
    /// In the plane of the train, metres.
    p: Vec2,
    /// How it stands when the first wheel stands at 0 (radians), and how far
    /// it turns for a turn of the first.
    stands: f64,
    ratio: f64,
}

pub(super) struct Train {
    /// The first axle in the world; the wheels look along +Z of this yaw.
    at: Vec3,
    yaw: f32,
    scale: f32,
    drive: Drive,
    reach: f32,
    wheels: Vec<Wheel>,
}

impl Train {
    fn new(at: Vec3, looks: Vec3, scale: f32, drive: Drive, kind: usize) -> Self {
        let wheels = vec![Wheel { kind, by: None, p: Vec2::ZERO, stands: 0., ratio: 1. }];
        Self { at, yaw: flat::yaw_of(looks), scale, drive, reach: NEAR_M, wheels }
    }

    /// Wheel `by` drives another one that stands off it at `deg` degrees from
    /// its right, upwards.
    fn mesh(mut self, by: usize, kind: usize, deg: f32) -> Self {
        let a = &self.wheels[by];
        let (one, two) = (&KINDS[a.kind], &KINDS[kind]);
        let apart = (one.tip + two.root).max(two.tip + one.root) + 0.005;
        let way = deg.to_radians();
        let p = a.p + Vec2::from_angle(way) * apart * self.scale;
        let ratio = one.teeth as f64 / two.teeth as f64;
        // How far into a tooth and its gap the first has come where they touch.
        // The other comes from the far side and runs against it.
        let half = std::f64::consts::PI / two.teeth as f64;
        let stands = f64::from(way + PI) - half + (f64::from(way) - a.stands) * ratio;
        let wheel = Wheel { kind, by: Some(by), p, stands, ratio: -a.ratio * ratio };
        self.wheels.push(wheel);
        self
    }

    fn along(&self) -> Vec3 {
        Quat::from_rotation_y(self.yaw.to_radians()) * X
    }

    fn axle(&self, w: &Wheel) -> Vec3 {
        self.at + self.along() * w.p.x + Y * w.p.y
    }

    fn place(&self, w: &Wheel, turned: f64) -> Place {
        let roll = (w.stands + w.ratio * turned).to_degrees().rem_euclid(360.) as f32;
        at(self.axle(w)).with_yaw_deg(self.yaw).with_roll_deg(roll).with_scale(self.scale)
    }

    /// What it hangs on: an axle for each wheel, bars from one to the next
    /// behind them, and struts back to `feet` (from the first axle, in the
    /// train's own right, up and outwards).
    fn frame(&self, feet: &[Vec3]) -> EngineResult<PreparedMesh> {
        let mut m = Mesh::new();
        let k = self.scale;
        let p = |w: &Wheel, z: f32| Vec3::new(w.p.x, w.p.y, z * k);
        for w in &self.wheels {
            let r = KINDS[w.kind].tip * k;
            let axle = [(-0.2, 0.05), (-0.16, 0.09), (-0.03, 0.06), (0.22, 0.05), (0.25, 0.09), (0.31, 0.06), (0.37, 0.012)];
            let path: Vec<_> = axle.iter().map(|&(z, t)| (p(w, z), t * k * (0.6 + 0.35 * r / k))).collect();
            rib(&mut m, &path, gold())?;
        }
        for pair in self.wheels.windows(2) {
            let (a, b) = (p(&pair[0], -0.12), p(&pair[1], -0.12));
            rib(&mut m, &[(a, 0.055 * k), (a.lerp(b, 0.5), 0.035 * k), (b, 0.055 * k)], ink())?;
        }
        for (i, &foot) in feet.iter().enumerate() {
            let w = &self.wheels[(i * (self.wheels.len() - 1)) / feet.len().saturating_sub(1).max(1)];
            let a = p(w, -0.13);
            let path = bend(a, Vec3::new(a.x, a.y, foot.z), foot, 7);
            rib(&mut m, &tapered(&path, 0.06 * k, 0.09 * k), ink())?;
        }
        m.set_surface_material(SurfaceMaterial { metallic: 0.7, roughness: 0.3, ..Default::default() });
        Ok(m.prepare())
    }
}

/// The middle of a deck's floor in the world, and half its size, by its name.
pub(super) type Decks<'a> = dyn Fn(&str) -> (Vec3, Vec3) + 'a;

/// All the trains of the house.
pub(super) struct Works {
    trains: Vec<Train>,
    /// The places of this frame, by kind of wheel.
    places: [Vec<Place>; 3],
}

impl Works {
    pub fn set(origin: Vec3, decks: &Decks<'_>, cast: &mut Cast) -> EngineResult<Self> {
        let mut works = Self { trains: vec![], places: Default::default() };
        works.motion_work(decks, cast)?;
        works.gallery(decks, cast)?;
        works.landings(decks, cast)?;
        works.drum(decks, cast)?;
        let head = origin + heavens::escapement();
        let escape = Train::new(head, X, 2.3, Drive::Escape, L).mesh(0, S, 118.).mesh(1, M, 60.);
        works.put(cast, escape, &[])?;
        Ok(works)
    }

    fn put(&mut self, cast: &mut Cast, train: Train, feet: &[Vec3]) -> EngineResult<()> {
        cast.add(train.frame(feet)?, at(train.at).with_yaw_deg(train.yaw));
        self.trains.push(train);
        Ok(())
    }

    /// Behind each dial of the tower, down towards whoever stands below: the
    /// first wheel sits on the axle of the minute hand.
    fn motion_work(&mut self, decks: &Decks<'_>, cast: &mut Cast) -> EngineResult<()> {
        let tower = decks("clock").0;
        for (n, out) in [X, Z, -X, -Z].into_iter().enumerate() {
            // No two walls alike: every other one is the other way round.
            let turn = |deg: f32| if n % 2 == 0 { deg } else { 180. - deg };
            let c = tower + out * (dial::OUT_M - 2.9) + Y * dial::UP_M;
            let mut train = Train::new(c, -out, 3., Drive::Hand, L)
                .mesh(0, M, turn(-62.))
                .mesh(1, S, turn(-118.))
                .mesh(2, L, turn(-84.))
                .mesh(3, M, turn(-168.))
                .mesh(3, S, turn(-28.));
            train.reach = FAR_M;
            let wall = -1.35;
            let feet = [Vec3::new(0., 0., wall), Vec3::new(0., -7., wall), Vec3::new(0., -14., wall)];
            self.put(cast, train, &feet)?;
        }
        Ok(())
    }

    /// On the wall of the gallery left and right of the way to the well.
    fn gallery(&mut self, decks: &Decks<'_>, cast: &mut Cast) -> EngineResult<()> {
        let (floor, half) = decks("gallery");
        for side in [-1., 1.] {
            let turn = |deg: f32| if side > 0. { deg } else { 180. - deg };
            // Seen from the room its right is -X.
            let first = floor + Vec3::new(-side * 6.3, 4.9, half.z - 0.95);
            let train = Train::new(first, -Z, 1.6, Drive::Tick(TAU as f64 / 60.), L)
                .mesh(0, M, turn(40.))
                .mesh(1, S, turn(-12.))
                .mesh(2, L, turn(-36.))
                .mesh(3, M, turn(-22.));
            let feet = [Vec3::new(0., 1.2, -0.8), Vec3::new(side * 3.6, 2.4, -0.8), Vec3::new(side * 7.2, 0.4, -0.8)];
            self.put(cast, train, &feet)?;
        }
        Ok(())
    }

    /// Outside the railings of the two small landings behind the tower.
    fn landings(&mut self, decks: &Decks<'_>, cast: &mut Cast) -> EngineResult<()> {
        for (key, side, turn) in [("chime", -X, 1.), ("pendulum", X, -1.)] {
            let (floor, half) = decks(key);
            let deg = |a: f32| if turn > 0. { a } else { 180. - a };
            let first = floor + side * (half.x + 1.15) + Y * 2.7 - Z * 1.9;
            let train = Train::new(first, -side, 1.35, Drive::Tick(-TAU as f64 / 39.), L)
                .mesh(0, S, deg(152.))
                .mesh(1, M, deg(112.))
                .mesh(2, L, deg(196.));
            // Down past the edge of the deck, where the struts take hold.
            let feet = [Vec3::new(0., -3.1, 0.9), Vec3::new(-turn * 2.2, -3.1, 0.9), Vec3::new(-turn * 4., -3.1, 0.9)];
            self.put(cast, train, &feet)?;
        }
        Ok(())
    }

    /// Behind the Hour Unbound: nothing holds these back.
    fn drum(&mut self, decks: &Decks<'_>, cast: &mut Cast) -> EngineResult<()> {
        let (floor, half) = decks("drum");
        let first = floor + Vec3::new(0., 5.25, -half.z + 1.1);
        let train = Train::new(first, Z, 2.2, Drive::Run(0.42), L)
            .mesh(0, M, 16.)
            .mesh(1, S, -52.)
            .mesh(2, L, -8.)
            .mesh(3, M, 14.)
            .mesh(0, M, 164.)
            .mesh(5, S, 232.)
            .mesh(6, L, 188.)
            .mesh(7, M, 166.);
        let feet = [-1., 1.].map(|s| Vec3::new(s * 3., 1., -0.95));
        self.put(cast, train, &feet)
    }

    /// Where every wheel stands now, by kind, those too far to see left out.
    pub fn turned(&mut self, eye: Vec3, seconds: f64, hands: Hands) -> &[Vec<Place>; 3] {
        self.places.iter_mut().for_each(Vec::clear);
        for train in self.trains.iter().filter(|t| t.at.distance(eye) < t.reach) {
            let turned = train.drive.turned(seconds, hands);
            for w in &train.wheels {
                self.places[w.kind].push(train.place(w, turned));
            }
        }
        &self.places
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every train as it hangs in the house.
    fn trains() -> Vec<Train> {
        let file = solvane_base::repo::data().join("world/veridia/thirteenth_hour.json");
        let source: PalaceSurvey = solvane_base::files::read_json(&file).unwrap();
        let decks = |key: &str| {
            let [x, y, z, u, v] = source.decks[key];
            (Vec3::new(x, y, z), Vec3::new(u, 0., v))
        };
        Works::set(Vec3::ZERO, &decks, &mut Cast::default()).unwrap().trains
    }

    /// How far into a tooth and its gap `w` is towards `way`: 0 in the middle of a gap.
    fn into(w: &Wheel, turned: f64, way: f64) -> f64 {
        let step = std::f64::consts::TAU / KINDS[w.kind].teeth as f64;
        ((way - w.stands - w.ratio * turned) / step).rem_euclid(1.)
    }

    #[test]
    fn every_tooth_stands_in_a_gap_however_far_the_train_has_turned() {
        for t in trains() {
            for b in &t.wheels[1..] {
                let a = &t.wheels[b.by.unwrap()];
                assert!(a.ratio * b.ratio < 0.);
                let way = f64::from((b.p - a.p).to_angle());
                for turned in [0., 0.37, 5.1, -2.2, 1234.5] {
                    // One runs up where the other runs down, half a step apart.
                    let off = (into(a, turned, way) + into(b, turned, way + std::f64::consts::PI) - 0.5).rem_euclid(1.);
                    assert!(off.min(1. - off) < 0.02, "{off}");
                }
            }
        }
    }

    #[test]
    fn wheels_touch_the_one_that_drives_them_and_no_other() {
        for (n, t) in trains().iter().enumerate() {
            for (j, b) in t.wheels.iter().enumerate() {
                for (i, a) in t.wheels[..j].iter().enumerate() {
                    let clear = a.p.distance(b.p) / t.scale - KINDS[a.kind].tip - KINDS[b.kind].tip;
                    let right = if b.by == Some(i) { (-0.09..-0.03).contains(&clear) } else { clear > 0. };
                    assert!(right, "train {n}, {i} and {j}: {clear}");
                }
            }
        }
    }
}
