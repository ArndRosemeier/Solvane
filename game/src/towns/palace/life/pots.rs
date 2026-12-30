//! Seven potted plants that stand about like any others until one shivers,
//! puts out roots, gets up and walks to where the sun falls in now. Where
//! they are goes by the world's clock. Only the fright of one that somebody
//! comes upon belongs to who sees it: it stops, half a step in the air,
//! until they go or look away, and makes up for the time later.
use super::*;
use engine::ease::{ease, smoothstep};
use engine::vegetation::{wild_plant_model, WildPlant};
use rooms::supple::{self, Puppets};
use engine::rng::SplitMix64 as Rng;
use solvane_rules::world::WorldFile;
use std::f32::consts::TAU;

mod roots;
mod silly;
mod way;

/// The planter's model is made for the garden's big plants.
const SIZE: f32 = 0.8;
/// Where the soil lies in it (its own metres).
const SOIL: f32 = 0.84;
/// Beyond this nobody can tell a step from a shiver (m).
const FAR_M: f32 = 75.;
/// How near somebody has to come to catch one at it, and how far they have
/// to go again (m).
const CAUGHT_M: f32 = 5.;
const GONE_M: f32 = 7.5;
/// Room for whoever stands in the way (m).
const ROOM_M: f32 = 1.5;

/// What grows in them, how big, and how the pot stands turned.
const PLANTS: [(WildPlant, u32, f32, f32); way::POTS] = [
    (WildPlant::Monstera, 0, 0.85, 20.),
    (WildPlant::HangingHeliconia, 1, 0.52, 75.),
    (WildPlant::DragonTree, 0, 0.2, 130.),
    (WildPlant::ClawHeliconia, 0, 0.85, -40.),
    (WildPlant::Lavender, 0, 1.3, 10.),
    (WildPlant::Foxglove, 1, 0.95, 200.),
    (WildPlant::Agave, 0, 0.42, 160.),
];

fn vec(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn at(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

/// One pot as this player sees it.
#[derive(Default)]
struct Pot {
    beat: Option<i64>,
    walk: way::Walk,
    /// How far (s) it is behind the clock, for all the times it stood caught.
    late: f64,
    caught: bool,
    /// Seconds since they last had it in view.
    unseen: f32,
    /// Today's silly place, if it is the one that is missing.
    away: Option<usize>,
    /// Its foot where it stands now, and the post that stops a walker there.
    stood: Vec3,
    post: Option<SolidsId>,
    rooted: bool,
    /// The plant goes on when the pot stops: its lean (m a metre) and how
    /// fast that changes, and the pot's own pace before.
    lean: Vec3,
    swing: Vec3,
    pace: Vec3,
    /// How far into its beat it was in the last frame.
    t: f32,
}

pub(super) struct Pots {
    origin: Vec3,
    cast: Cast,
    roots: Puppets,
    skirt: roots::Skirt,
    rounds: way::Rounds,
    silly: Vec<silly::Perch>,
    pots: Vec<Pot>,
    /// Where the player's feet were in the last frame.
    feet: Option<Vec3>,
}

impl Pots {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let file = crate::game_root().join("../data/world.json");
        let clock: WorldFile = solvane_base::files::read_json(&file).map_err(EngineError::InvalidValue)?;
        let skirt = roots::Skirt::grow()?;
        let (mut cast, mut roots) = (Cast::default(), Puppets::default());
        let pot = prop("planter")?;
        let hidden = at(house.origin - Y * 150.);
        for (plant, variant, _, _) in PLANTS {
            cast.add(pot.clone(), hidden);
            cast.add(wild_plant_model(plant, variant)?.near.prepare(), hidden);
            roots.add(&skirt.model, hidden);
        }
        Ok(Self {
            origin: house.origin,
            cast,
            roots,
            skirt,
            rounds: way::Rounds::plan(house, &clock),
            silly: silly::perches(house),
            pots: (0..way::POTS).map(|_| Pot::default()).collect(),
            feet: None,
        })
    }

    /// Sets pot `k` down: the pot, what grows in it and, if any, its roots.
    fn put(&self, world: &mut World, k: usize, foot: Place, lean: Vec3) -> EngineResult<()> {
        self.cast.put(world, 2 * k, foot)?;
        let (_, _, size, turn) = PLANTS[k];
        let soil = foot.to_matrix().transform_point3(Y * SOIL);
        let tilt = Quat::from_rotation_y(foot.yaw_degrees.to_radians())
            * Quat::from_rotation_x(foot.pitch_degrees.to_radians())
            * Quat::from_rotation_z(foot.roll_degrees.to_radians());
        let bow = Quat::from_rotation_arc(Y, (Y + lean).normalize());
        let turn = Quat::from_rotation_y(turn.to_radians());
        self.cast.put(world, 2 * k + 1, at(soil).with_rotation(bow * tilt * turn).with_scale(size))
    }

    /// The missing pot in the place it is found in today.
    fn perch(&mut self, world: &mut World, k: usize, spot: usize) -> EngineResult<()> {
        let perch = &self.silly[spot];
        let foot = perch.foot(self.origin);
        self.put(world, k, foot, Vec3::ZERO)?;
        self.roots.put(world, k, foot)?;
        self.roots.lean(world, k, &self.skirt.pose(&perch.act(), foot, self.origin, 0.))?;
        self.roots.show(world, k, true)?;
        let pot = &mut self.pots[k];
        pot.rooted = true;
        pot.stood = foot.position;
        Self::clear(world, pot);
        if perch.stands {
            pot.post = Some(world.add_solids(vec![Solid::post(foot.position, 0.52, 1.)])?);
        }
        Ok(())
    }

    fn clear(world: &mut World, pot: &mut Pot) {
        if let Some(id) = pot.post.take() {
            world.remove_solids(id);
        }
    }

    /// Whether the player catches pot `k` at it, or lets it go again.
    fn watch(&mut self, k: usize, world: &World, see: &Seen<'_>, speed: f32) {
        let pot = &mut self.pots[k];
        let camera = world.camera();
        let look = (camera.target() - camera.eye()).normalize();
        let to = pot.stood + Y * 0.7 - see.eye;
        // A wide view, so that nothing starts at the edge of it.
        let seen = to.normalize_or(look).dot(look) > 0.55;
        pot.unseen = if seen { 0. } else { pot.unseen + see.dt };
        let off = see.who.feet.map_or(f32::INFINITY, |f| f.distance(pot.stood));
        pot.caught = if pot.caught {
            off < ROOM_M || (off < GONE_M && pot.unseen < 1.4)
        } else {
            off < ROOM_M || (off < CAUGHT_M && speed > 0.6 && seen)
        };
    }

    /// Pot `k` for a frame.
    fn go(&mut self, k: usize, world: &mut World, see: &mut Seen<'_>, speed: f32) -> EngineResult<()> {
        self.watch(k, world, see, speed);
        let pot = &mut self.pots[k];
        let clock = see.now.seconds;
        let (beat, t) = self.rounds.beat(k, clock - pot.late);
        let first = pot.beat.is_none();
        if pot.beat != Some(beat) {
            pot.beat = Some(beat);
            pot.walk = self.rounds.walk(k, beat);
            pot.t = 0.;
        }
        let act = pot.walk.act(t);
        if act.still {
            // Nobody saw it stand still for longer or shorter.
            pot.late = if pot.late > self.rounds.beat_s && pot.unseen > 0. {
                0.
            } else {
                (pot.late - 3. * f64::from(see.dt)).max(0.)
            };
        } else if pot.caught {
            pot.late += f64::from(see.dt);
        } else {
            pot.late = (pot.late - 0.12 * f64::from(see.dt)).max(0.);
        }
        let floor = act.at;
        let place = {
            let way = act.ahead;
            let across = Y.cross(way);
            let q = Quat::from_axis_angle(across, act.sway.x.to_radians())
                * Quat::from_axis_angle(way, act.sway.z.to_radians())
                * Quat::from_rotation_y((PLANTS[k].3 + act.sway.y).to_radians());
            at(self.origin + floor + Y * act.rise).with_rotation(q).with_scale(SIZE)
        };
        let moved = place.position - pot.stood;
        let dt = see.dt.max(1e-3);
        if first || moved.length() > 2. {
            pot.pace = Vec3::ZERO;
        } else {
            // The plant is slower than its pot: it hangs back, swings and rests.
            let pace = moved / dt;
            let jolt = ((pace - pot.pace) / dt).clamp_length_max(14.);
            let toward = Self::shy(see, pot.stood, act.still);
            pot.swing += ((toward - pot.lean) * 34. - pot.swing * 3.4 - jolt.with_y(0.) * 0.35) * dt.min(0.03);
            pot.lean = (pot.lean + pot.swing * dt.min(0.03)).clamp_length_max(0.3);
            pot.pace = pace;
        }
        pot.stood = place.position;
        let before = std::mem::replace(&mut pot.t, t);
        for (name, when) in pot.walk.sounds() {
            if before < when && when <= t && t - before < 1. {
                see.heard.push((name, place.position));
            }
        }
        // A pot that stands, or stands caught, stops who walks into it.
        let firm = act.still || pot.caught;
        let near = see.who.feet.is_some_and(|f| f.distance(place.position) < 0.9);
        if !firm {
            Self::clear(world, pot);
        } else if pot.post.is_none() && !near {
            pot.post = Some(world.add_solids(vec![Solid::post(place.position, 0.52, 1.)])?);
        }
        let (lean, rooted) = (pot.lean, !act.still);
        if rooted {
            self.roots.put(world, k, place)?;
            self.roots.lean(world, k, &self.skirt.pose(&act, place, self.origin, t))?;
        }
        if first || rooted != self.pots[k].rooted {
            self.pots[k].rooted = rooted;
            self.roots.show(world, k, rooted)?;
        }
        self.put(world, k, place, lean)
    }

    /// Plants lean a little towards whoever stands beside them.
    fn shy(see: &Seen<'_>, pot: Vec3, still: bool) -> Vec3 {
        let Some(feet) = see.who.feet.filter(|_| still) else { return Vec3::ZERO };
        let to = (feet - pot).with_y(0.);
        to.normalize_or_zero() * 0.16 * (1. - smoothstep(1.6, 3.6, to.length()))
    }

    /// Which pot the gardener misses today, and where it is.
    fn missing(&self, seconds: f64) -> (usize, usize) {
        let day = seconds.div_euclid(self.rounds.day_s) as i64;
        // Seven pots and five places: it takes 35 days until one is found
        // in the same place again.
        (day.rem_euclid(way::POTS as i64) as usize, day.rem_euclid(self.silly.len() as i64) as usize)
    }
}

impl Part for Pots {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        Ok(self.cast.enter(world, 2)? && self.roots.enter(world, 1)?)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let speed = match (self.feet, see.who.feet) {
            (Some(a), Some(b)) => a.distance(b) / see.dt.max(1e-3),
            _ => 0.,
        };
        // Whoever comes by gate has not walked up to anything.
        let speed = if speed > 30. { 0. } else { speed };
        self.feet = see.who.feet;
        let (gone, spot) = self.missing(see.now.seconds);
        for k in 0..way::POTS {
            let away = (k == gone).then_some(spot);
            let pot = &self.pots[k];
            let fresh = pot.beat.is_none() && pot.away.is_none();
            let off = pot.stood.distance(see.eye);
            if !fresh && off > FAR_M && away == pot.away && k != gone {
                // Far away it is only kept up to date now and then.
                if see.now.seconds as i64 % way::POTS as i64 != k as i64 {
                    continue;
                }
            }
            if away != pot.away && (fresh || off > 25. || pot.unseen > 1.) {
                let pot = &mut self.pots[k];
                pot.away = away;
                pot.beat = None;
                Self::clear(world, pot);
                if let Some(spot) = away {
                    self.perch(world, k, spot)?;
                }
            }
            if self.pots[k].away.is_none() {
                self.go(k, world, see, speed)?;
            } else {
                self.watch(k, world, see, speed);
            }
        }
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(self.cast.all().chain(self.roots.all()).collect())
    }

    fn leave(&mut self, world: &mut World) {
        for pot in &mut self.pots {
            Self::clear(world, pot);
        }
        self.cast.leave(world);
        self.roots.leave(world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A whole day of all of them, against the house as it is built.
    #[test]
    #[ignore = "slow: the whole continent and the built palace"]
    fn no_pot_walks_through_the_house_or_another_pot() {
        let root = solvane_base::repo::data();
        let land = crate::land::game_continent(root, crate::land::game_area().unwrap(), 8.).unwrap();
        let house = Palace::survey(&land).unwrap();
        let clock: WorldFile = solvane_base::files::read_json(&root.join("world.json")).unwrap();
        let rounds = way::Rounds::plan(&house, &clock);
        let boxes: Vec<_> = house.build().unwrap().cover().collect();
        let blocked = |p: Vec3| {
            boxes.iter().find(|b| {
                let [cx, cy, cz] = b.center.map(|v| v as f32);
                let [hx, hy, hz] = b.half.map(|v| v as f32);
                let d = Quat::from_rotation_y(-(b.yaw_deg as f32).to_radians()) * (p - vec(cx, cy, cz));
                // The floor itself is no hindrance.
                let beside = d.y + 0.15 < hy && d.y + 1.2 > -hy;
                beside && d.x.abs() < hx + 0.5 && d.z.abs() < hz + 0.5
            })
        };
        let mut wrong = std::collections::BTreeSet::new();
        for s in 0..(rounds.day_s as usize / 2) {
            let seconds = 2. * s as f64;
            let feet: Vec<Vec3> = (0..way::POTS)
                .map(|k| {
                    let (beat, t) = rounds.beat(k, seconds);
                    house.origin + rounds.walk(k, beat).act(t).at
                })
                .collect();
            for (k, foot) in feet.iter().enumerate() {
                let local = (*foot - house.origin).round();
                if house.floor(foot.to_array()).is_none_or(|y| (y - foot.y).abs() > 0.03) {
                    wrong.insert(format!("pot {k} has no floor at {local}"));
                }
                if let Some(b) = blocked(*foot) {
                    wrong.insert(format!("pot {k} at {local} is in a box of {:?}", b.half));
                }
                if feet[..k].iter().any(|other| other.distance(*foot) < 1.25) {
                    wrong.insert(format!("pot {k} walks into another at {local}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
