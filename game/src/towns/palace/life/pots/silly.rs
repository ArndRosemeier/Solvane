//! Orrin counts his pots each morning and one is always missing. These are
//! the places it is found in.
use super::*;
use way::{ray, Act, LEGS, REACH, RISE};

pub struct Perch {
    /// Its foot in the palace's metres, and how it leans.
    foot: Vec3,
    turn: Quat,
    /// Where its roots hold on.
    holds: [Vec3; LEGS],
    /// On a floor, in somebody's way.
    pub stands: bool,
}

impl Perch {
    /// On a floor before something at hand height: it holds on to that with
    /// its two foremost roots, as somebody who reads or dines does.
    fn at_table(foot: Vec3, table: Vec3, edge: f32) -> Self {
        let to = (table - foot).with_y(0.);
        let ahead = to.normalize();
        let mut fore: Vec<_> = (0..LEGS).collect();
        fore.sort_by(|a, b| ray(*b).dot(ahead).total_cmp(&ray(*a).dot(ahead)));
        let holds = std::array::from_fn(|i| {
            if fore[..2].contains(&i) {
                let side = ray(i) - ahead * ray(i).dot(ahead);
                (table - ahead * (edge - 0.16)) + side.normalize_or_zero() * 0.3
            } else {
                foot + ray(i) * REACH
            }
        });
        let turn = Quat::from_axis_angle(Y.cross(ahead), 0.1);
        Self { foot: foot + Y * RISE, turn, holds, stands: true }
    }

    /// Astride of a rail or a beam that runs along `along`.
    fn astride(top: Vec3, along: Vec3, tip: f32) -> Self {
        let across = Y.cross(along);
        let holds = std::array::from_fn(|i| {
            let r = ray(i);
            top + across * 0.24 * r.dot(across).signum() + along * r.dot(along) * 0.62 - Y * (0.42 + 0.1 * (i % 3) as f32)
        });
        Self { foot: top + Y * 0.03, turn: Quat::from_axis_angle(along, tip), holds, stands: false }
    }

    /// Head down from the underside of a floor.
    fn hanging(under: Vec3) -> Self {
        Self {
            foot: under - Y * RISE,
            turn: Quat::from_rotation_z(std::f32::consts::PI) * Quat::from_rotation_y(0.4),
            holds: std::array::from_fn(|i| under + ray(i) * vec(-1., 0., 1.) * REACH),
            stands: false,
        }
    }

    pub fn foot(&self, origin: Vec3) -> Place {
        at(origin + self.foot).with_rotation(self.turn).with_scale(SIZE)
    }

    pub fn act(&self) -> Act {
        Act {
            at: self.foot,
            rise: 0.,
            sway: Vec3::ZERO,
            ahead: Z,
            feet: self.holds.map(|p| (p, 1.)),
            still: false,
        }
    }
}

pub fn perches(house: &Palace) -> Vec<Perch> {
    let deck = |k: &str| house.decks[k].center;
    let volume = house.fixtures().find(|f| f.1 == "thirteenth_hour/volume").expect("the library has its volume").0;
    vec![
        // Reading over the shoulder of whoever asks for Ada's book.
        Perch::at_table(volume - X * 1.45 + Z * 0.1, volume + Y * 1.03, 0.67),
        // Under the bridge that everybody sees from the well they came up by.
        Perch::hanging(deck("landing") + vec(-1.1, -0.48, -13.)),
        // At the table for two in Yesterday's Suite, where nobody sat down.
        Perch::at_table(deck("suite") + vec(0., 0., -3.35), deck("suite") + vec(0., 0.835, -5.), 0.93),
        // On the clock's sill, over the door to the chime.
        Perch::astride(deck("clock") + vec(4.6, 8.55, -17.86), X, 0.),
        // On the rail between the landing and the kitchen, a little drunk.
        Perch::astride(deck("landing") + vec(HALF, 1.375, 14.4), Z, 0.12),
    ]
}
