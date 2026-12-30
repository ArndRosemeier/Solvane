//! Butterwick's Kitchen cooks by itself: a long table and two ranges on the
//! side of Nell, the night baker, and an invisible, very good cook. One score
//! of 64 beats says who does what when, so that things take turns.
use super::*;
use engine::glam::FloatExt;
use solvane_base::ease::ease;

pub(super) mod candle;
pub(super) mod make;
mod pantry;
mod score;
use candle::Candle;
use score::{Hand, BEATS, BEAT_S};

/// In the kitchen's own metres (its middle, the floor): clear of the lanes to
/// the landing and the pantry, of the hearth, and of everybody's post.
const TABLE: Vec3 = Vec3::new(6., 0., 2.);
const TABLE_SIZE: Vec3 = Vec3::new(5.2, 0.92, 1.35);
const RANGES: [Vec3; 2] = [Vec3::new(4.62, 0., 6.75), Vec3::new(7.22, 0., 6.75)];
/// The palace's range is made for one cook: this kitchen feeds a household.
const RANGE: f32 = 1.25;
const HOB: f32 = 0.902 * RANGE;
const RACK_Z: f32 = 7.42;
const RACK_HIGH: f32 = 2.75;

const BOARD: Vec3 = Vec3::new(4.55, 0.92, 1.92);
/// How high the cutting board's top is over the table.
const BOARD_TOP: f32 = 0.053;
const DOUGH: Vec3 = Vec3::new(6.35, 0.922, 1.95);
const LOAF: Vec3 = Vec3::new(7.75, 0.92, 1.98);
const BASKET: Vec3 = Vec3::new(9.35, 0., 2.05);
const STEW: Vec3 = Vec3::new(5.15, HOB, 6.7);
const STEW_SIZE: (f32, f32) = (0.4, 0.5);
const LIDDED: Vec3 = Vec3::new(4.05, HOB, 6.7);
const LIDDED_SIZE: (f32, f32) = (0.31, 0.42);
const PAN: Vec3 = Vec3::new(7.3, HOB, 6.7);
const PAN_SCALE: f32 = 1.9;
const SALT: Vec3 = Vec3::new(5.88, HOB, 6.88);

const SLICES: usize = 12;
const SLICE: f32 = 0.055;
/// Nobody sees a spoon stir from farther than this.
const REACH_M: f32 = 60.;

/// Where things of the cast are, by what they are.
struct Things {
    spoon: usize,
    lid: usize,
    knife: [usize; 2],
    slices: Vec<usize>,
    pin: usize,
    dough: usize,
    loaf: usize,
    pan: usize,
    pancake: usize,
    salt: usize,
    /// What hangs from the rack: where, and how long it is.
    hung: Vec<(usize, Vec3, f32)>,
}

pub(super) struct Kitchen {
    cast: Cast,
    /// The middle of its floor in the world.
    at: Vec3,
    things: Things,
    candle: Candle,
    boxes: Vec<engine::solids::Solid>,
    solids: Option<engine::solids::SolidsId>,
    steam: Vec<Plume>,
    /// The beat of the frame before: what lies between is heard now.
    last: Option<f64>,
    pantry: pantry::Pantry,
}

/// Steam that is only there while somebody is near enough to see it.
pub(super) struct Plume {
    emitter: ParticleEmitter,
    live: Option<EmitterId>,
}

impl Plume {
    pub fn new(emitter: ParticleEmitter) -> Self {
        Self { emitter, live: None }
    }
    pub fn show(&mut self, world: &mut World, on: bool) -> EngineResult<()> {
        match (on, self.live) {
            (true, None) => self.live = Some(world.particles_mut().start(self.emitter)?),
            (false, Some(id)) => {
                world.particles_mut().stop(id)?;
                self.live = None;
            }
            _ => {}
        }
        Ok(())
    }
    /// It goes along with what it rises from.
    pub fn follow(&mut self, world: &mut World, at: Vec3) -> EngineResult<()> {
        self.emitter = self.emitter.at(at);
        match self.live {
            Some(id) => world.particles_mut().set_emitter_position(id, at),
            None => Ok(()),
        }
    }
    pub fn leave(&mut self, world: &mut World) {
        if let Some(id) = self.live.take() {
            // Everything goes at once: a source already gone is as good.
            let _ = world.particles_mut().stop(id);
        }
    }
}

/// White steam off something hot, `size` metres across.
pub(super) fn steam(at: Vec3, size: f32) -> ParticleEmitter {
    ParticleEmitter::smoke(at, size)
        .with_velocity(Vec3::new(0., 0.55, 0.))
        .with_color(rgba(250, 246, 238, 120))
        .with_secondary_color(rgba(226, 228, 236, 20))
        .with_lifetime(2.6)
        .with_lighting(0.5)
        .with_emissive_intensity(0.6)
}

fn place(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

/// Halfway in an arc from `a` to `b` that rises `up` over the straight line.
pub(super) fn arc(a: Vec3, b: Vec3, up: f32, t: f32) -> Vec3 {
    a.lerp(b, t) + Y * up * 4. * t * (1. - t)
}

/// How thick the carrot is `k` rounds from its tip.
fn thick(k: usize) -> f32 {
    0.022 + 0.0047 * k as f32
}

impl Kitchen {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let at = house.origin + house.decks["kitchen"].center;
        let mut cast = Cast::default();
        let mut still = |mesh: PreparedMesh, p: Place| {
            cast.add(mesh, Place { position: at + p.position, ..p });
        };
        furniture(&mut still)?;
        let things = Things::prepare(&mut cast, at)?;
        let candle = Candle::new(&mut cast, "palace_candelabrum", at + Vec3::new(5.62, 0.92, 2.42), 1.1)?;
        let solid = |c: Vec3, size: Vec3| engine::solids::Solid::cuboid(at + c + Y * size.y * 0.5, size * 0.5, 0.);
        let mut boxes = vec![solid(TABLE, TABLE_SIZE), solid(BASKET, Vec3::new(0.75, 0.6, 0.7))];
        boxes.extend(RANGES.map(|p| solid(p, Vec3::new(2.03, 1.2, 0.74) * RANGE)));
        boxes.extend([-1., 1.].map(|s| solid(Vec3::new(5.92 + s * 2.95, 0., RACK_Z), Vec3::new(0.2, RACK_HIGH, 0.2))));
        Ok(Self {
            steam: vec![
                Plume::new(steam(at + STEW + Y * 0.45, 0.36).with_rate(7.)),
                Plume::new(steam(at + LIDDED + Y * 0.4 + X * 0.2, 0.1).with_rate(7.).with_lifetime(1.7)),
            ],
            cast,
            at,
            things,
            candle,
            boxes,
            solids: None,
            last: None,
            pantry: pantry::Pantry::prepare(house)?,
        })
    }

    fn cook(&self, world: &mut World, beat: f32, round: f64) -> EngineResult<()> {
        let t = &self.things;
        let at = |p: Vec3| place(self.at + p);
        let put = |world: &mut World, k: usize, p: Place| self.cast.put(world, k, p);

        // The spoon: round and round, then two taps on the rim.
        let stir = score::stir(beat);
        let (sin, cos) = stir.round.sin_cos();
        let foot = STEW + Vec3::new(cos * 0.2, 0.3, sin * 0.2).lerp(Vec3::new(0.36, 0.62 - 0.1 * stir.tap, 0.05), stir.lifted);
        // It leans outwards as if held, and lies nearly level when it taps.
        let lean = Vec3::new(cos * 0.35, 1., sin * 0.35 - 0.25).lerp(Vec3::new(0.75, 0.55 + 0.35 * stir.tap, -0.5), stir.lifted);
        put(world, t.spoon, at(foot + lean.normalize() * 0.4).with_rotation(Quat::from_rotation_arc(Z, lean.normalize())).with_scale(2.9))?;

        let lift = score::lid(beat);
        let rattle = (beat * 23.).sin() * lift.min(0.6);
        put(world, t.lid, at(LIDDED + Y * (LIDDED_SIZE.1 + 0.09 * lift)).with_pitch_deg(11. * rattle).with_roll_deg(9. * lift + 5. * rattle))?;

        self.chop(world, beat)?;

        let roll = score::roll(beat);
        let (wide, high) = (0.42f32.lerp(0.98, roll.flat), 0.2f32.lerp(0.034, roll.flat));
        let pin_y = 0.06 + high * 0.96 * roll.on;
        let z = 0.52f32.lerp(0.34 * roll.along, roll.on);
        put(world, t.dough, at(DOUGH).with_stretch(Vec3::new(wide, high, wide * 0.94)))?;
        // It turns as far as it goes, so it rolls and does not slide.
        put(world, t.pin, at(DOUGH + Vec3::new(0., pin_y, z)).with_pitch_deg((z / 0.06).to_degrees()))?;

        let rise = score::rise(beat);
        let sag = score::Hand::over(beat, 54.5, 57.).bump();
        put(world, t.loaf, at(LOAF + Y * 0.052).with_stretch(Vec3::new(0.54 + 0.06 * rise + 0.07 * sag, 0.12 + 0.2 * rise, 0.44 + 0.06 * rise + 0.05 * sag)))?;

        let pan = score::pan(beat);
        let tip = Quat::from_rotation_x((-90. + pan.tip).to_radians());
        // The model hangs from its handle's end: its bowl lies 0.388 below.
        let grip = PAN + Vec3::new(0., 0.004 + pan.up, pan.back);
        put(world, t.pan, at(grip + tip * Y * 0.388 * PAN_SCALE).with_rotation(tip).with_scale(PAN_SCALE))?;
        // Every throw leaves its other side up for the next round.
        let turn = pan.turn + 180. * round.rem_euclid(2.) as f32;
        put(world, t.pancake, at(PAN + Vec3::new(0., 0.035 + pan.up + pan.fly, pan.back)).with_pitch_deg(turn))?;

        let salt = score::salt(beat);
        let over = STEW + Vec3::new(-0.05, STEW_SIZE.1 + 0.5, 0.05);
        let shake = salt.shake * 0.07;
        put(world, t.salt, at(SALT.lerp(over, salt.over) + Y * (0.35 * salt.over * (1. - salt.over) * 4. - shake)).with_roll_deg(140. * salt.over).with_scale(1.25))?;

        for (i, &(k, hook, long)) in t.hung.iter().enumerate() {
            // They swing a little, more when a lid has clattered beside them.
            let swing = (beat * (1.9 / long.sqrt()) + i as f32 * 1.7).sin() * (1.6 + 3.5 * score::stir_of_air(beat));
            put(world, k, at(hook).with_yaw_deg(180.).with_pitch_deg(swing).with_scale(1.5))?;
        }
        Ok(())
    }

    /// The knife, and the carrot from the basket over the board into the pot.
    fn chop(&self, world: &mut World, beat: f32) -> EngineResult<()> {
        let t = &self.things;
        let board = BOARD + Y * BOARD_TOP;
        let tip = 0.5 * SLICES as f32 * SLICE - 0.12;
        let knife = score::knife(beat);
        let cut = Vec3::new(tip - (knife.at + 1.) * SLICE, 0.003 + 0.2 * knife.up, 0.24);
        let rest = Vec3::new(-0.1, 0.004, 0.36);
        let p = place(self.at + board + cut.lerp(rest, ease(knife.rest)) + Y * 0.1 * Hand(knife.rest).bump())
            .with_yaw_deg(180. - 95. * ease(knife.rest))
            .with_pitch_deg(-14. * knife.up)
            .with_roll_deg(88. * ease(knife.rest));
        for k in t.knife {
            self.cast.put(world, k, p)?;
        }
        for (k, &id) in t.slices.iter().enumerate() {
            let slice = score::slice(beat, k);
            let r = thick(k) + 0.004;
            let whole = board + Vec3::new(tip - (k as f32 + 0.5) * SLICE, 0.074 * 0.4 + r * 0.6, 0.);
            // Cut, a round falls over on its side, a finger's breadth on.
            let fall = 74. * slice.fallen;
            let (sin, cos) = fall.to_radians().sin_cos();
            let lain = whole.with_y(board.y + r * cos + SLICE * 0.5 * sin) + X * slice.fallen * (0.17 - 0.011 * k as f32);
            let (from, turn) = if slice.brought < 1. {
                // The next carrot comes over the table out of the basket.
                let in_basket = BASKET + Vec3::new(0.05 + (5.5 - k as f32) * SLICE * 0.3, 0.52 + (5.5 - k as f32) * SLICE, 0.);
                let s = ease(slice.brought);
                (arc(in_basket, whole, 1.3, s), 90. * (1. - s))
            } else {
                (lain, -fall)
            };
            let pot = STEW + Vec3::new(0.06 * (k % 3) as f32 - 0.06, 0.33, 0.05 * (k % 2) as f32);
            let p = arc(from, pot, 1.7, slice.flown);
            self.cast.put(world, id, place(self.at + p).with_roll_deg(turn + 720. * slice.flown).with_yaw_deg(200. * slice.flown))?;
            self.cast.show(world, id, slice.flown < 1.)?;
        }
        Ok(())
    }

    /// What is heard, and the puffs of steam, between two beats.
    fn sound(&self, world: &mut World, from: f64, to: f64, see: &mut Seen<'_>) -> EngineResult<()> {
        for cue in score::cues().filter(|c| score::passed(c.beat, from, to)) {
            let at = self.at
                + match cue.what {
                    "kitchen_chop" => BOARD,
                    "kitchen_roll" => DOUGH,
                    "kitchen_sigh" => LOAF,
                    "kitchen_pancake" => PAN,
                    "kitchen_lid" => LIDDED + Y * 0.5,
                    _ => STEW + Y * 0.5,
                };
            see.heard.push((cue.what, at));
            if cue.what == "kitchen_lid" {
                let puff = steam(at + X * 0.2, 0.34).with_burst_count(9).with_velocity(Vec3::new(0.35, 0.9, 0.));
                world.particles_mut().burst(puff)?;
            }
        }
        Ok(())
    }
}

/// What stands there and does nothing.
fn furniture(still: &mut impl FnMut(PreparedMesh, Place)) -> EngineResult<()> {
    still(make::table(TABLE_SIZE)?, place(TABLE));
    let range = prop("palace_range")?.prepare();
    for p in RANGES {
        still(range.clone(), place(p).with_yaw_deg(180.).with_scale(RANGE));
    }
    still(make::rack(5.9, RACK_HIGH)?, place(Vec3::new(5.92, 0., RACK_Z)));
    still(make::pot(STEW_SIZE.0, STEW_SIZE.1)?, place(STEW));
    still(make::soup(STEW_SIZE.0 - 0.02)?, place(STEW + Y * 0.41));
    still(make::pot(LIDDED_SIZE.0, LIDDED_SIZE.1)?, place(LIDDED));
    let board = prop("palace_board")?.prepare();
    still(board.clone(), place(BOARD).with_scale(2.2).with_yaw_deg(180.));
    still(board, place(LOAF).with_scale(1.6).with_yaw_deg(180.).with_stretch(Vec3::new(1., 1.36, 1.)));
    still(make::matt(make::spill(Vec2::new(0.62, 0.52), 5)?, 0.95), place(DOUGH - Y * 0.0015));
    still(prop("palace_basket")?.prepare(), place(BASKET).with_scale(1.45).with_yaw_deg(35.));
    let jug = prop("palace_jug")?.prepare();
    still(jug.clone(), place(Vec3::new(8.1, HOB, 6.75)).with_scale(1.5).with_yaw_deg(60.));
    still(jug, place(Vec3::new(5.45, 0.92, 1.58)).with_scale(1.1).with_yaw_deg(-120.));
    let canister = prop("palace_canister")?.prepare();
    for (x, z, s) in [(7.02, 1.52, 1.25), (7.22, 1.6, 1.05)] {
        still(canister.clone(), place(Vec3::new(x, 0.92, z)).with_scale(s).with_yaw_deg(x * 90.));
    }
    still(prop("palace_onions")?.prepare(), place(Vec3::new(3.72, 0.92, 1.62)).with_scale(1.1));
    still(prop("palace_bread")?.prepare(), place(Vec3::new(8.3, 0.92, 1.62)).with_yaw_deg(18.));
    // More carrots wait in the basket.
    for (i, (x, z, lean)) in [(-0.16, 0.05, -14f32), (0.0, 0.2, 9.), (-0.05, -0.17, 17.)].into_iter().enumerate() {
        let whole = make::carrot(0.07, 0.03, 0.5, true)?;
        still(whole, place(BASKET + Vec3::new(x, 0.45, z)).with_roll_deg(-90. + lean).with_yaw_deg(40. * i as f32));
    }
    Ok(())
}

impl Things {
    fn prepare(cast: &mut Cast, at: Vec3) -> EngineResult<Self> {
        let mut add = |mesh: PreparedMesh| cast.add(mesh, place(at));
        let (blade, grip) = make::knife()?;
        let pans = ["palace_frying_pan", "palace_saucepan", "palace_sauteuse"].map(prop);
        let [frying, sauce, saute] = pans;
        let pans = [frying?.prepare(), sauce?.prepare(), saute?.prepare()];
        let herbs = [prop("palace_herbs_sage")?.prepare(), prop("palace_herbs_lavender")?.prepare()];
        let row = [&pans[1], &pans[0], &herbs[0], &pans[2], &pans[1], &herbs[1], &pans[2], &pans[0], &pans[1]];
        let hung = row
            .into_iter()
            .enumerate()
            .map(|(i, mesh)| {
                let x = 3.62 + 0.575 * i as f32;
                (add(mesh.clone()), Vec3::new(x, RACK_HIGH - 0.035, RACK_Z), 0.5 + 0.15 * (i % 3) as f32)
            })
            .collect();
        Ok(Self {
            spoon: add(prop("palace_spoon")?.prepare()),
            lid: add(make::lid(LIDDED_SIZE.0)?),
            knife: [add(blade), add(grip)],
            slices: (0..SLICES)
                .map(|k| Ok(add(make::carrot(thick(k + 1), thick(k), SLICE - 0.002, k + 1 == SLICES)?)))
                .collect::<EngineResult<_>>()?,
            pin: add(make::pin(1.15, 0.06)?),
            dough: add(make::dough(3, false)?),
            loaf: add(make::dough(8, true)?),
            pan: add(pans[0].clone()),
            pancake: add(make::pancake(0.29)?),
            salt: add(prop("palace_canister")?.prepare()),
            hung,
        })
    }
}

impl Part for Kitchen {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        if !self.boxes.is_empty() {
            self.solids = Some(world.add_solids(std::mem::take(&mut self.boxes))?);
        }
        Ok(self.cast.enter(world, 4)? && self.pantry.enter(world)?)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        self.pantry.step(world, see)?;
        self.candle.step(world, see)?;
        let near = see.eye.distance_squared(self.at + TABLE) < REACH_M * REACH_M;
        for plume in &mut self.steam {
            plume.show(world, near)?;
        }
        if !near {
            self.last = None;
            return Ok(());
        }
        let beats = see.now.seconds / BEAT_S;
        self.cook(world, beats.rem_euclid(BEATS) as f32, beats.div_euclid(BEATS))?;
        if let Some(last) = self.last.replace(beats) {
            self.sound(world, last, beats, see)?;
        }
        Ok(())
    }

    fn leave(&mut self, world: &mut World) {
        self.pantry.leave(world);
        self.candle.leave(world);
        self.cast.leave(world);
        self.steam.iter_mut().for_each(|p| p.leave(world));
        if let Some(id) = self.solids.take() {
            world.remove_solids(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kitchen's things leave the lanes, the hearth and the people their room.
    #[test]
    fn the_cooks_table_and_ranges_leave_everybody_room() {
        let half = |c: Vec3, size: Vec3| (c.x - size.x * 0.5, c.x + size.x * 0.5, c.z - size.z * 0.5, c.z + size.z * 0.5);
        let mut boxes = vec![half(TABLE, TABLE_SIZE), half(BASKET, Vec3::splat(0.75))];
        boxes.extend(RANGES.map(|p| half(p, Vec3::new(2.03, 1., 0.74) * RANGE)));
        // Pella, the footman and Nell; then the lanes, the hearth and a scullery bench.
        for (x, z) in [(-3.63, 5.86), (-5.02, 6.49), (6., 4.)] {
            for (a, b, c, d) in &boxes {
                let gap = (a - x).max(x - b).max(c - z).max(z - d);
                assert!(gap > 0.7, "somebody at {x},{z} has {gap} m");
            }
        }
        for (a, b, c, d) in boxes {
            assert!(a > HALF + 0.3, "the lane to the landing");
            assert!(a > -0.9 && b < 16. && c > -5. && d < 16.);
        }
    }

    #[test]
    fn a_carrot_is_brought_cut_and_eaten_in_that_order() {
        for k in 0..SLICES {
            let mut was = 0;
            // Until the next carrot is brought.
            for i in 0..590 {
                let s = score::slice(i as f32 * 0.1, k);
                let stage = usize::from(s.fallen > 0.) + usize::from(s.flown > 0.) + usize::from(s.flown >= 1.);
                if s.brought >= 1. {
                    assert!(stage >= was || i == 0, "round {k} goes back at beat {}", i as f32 * 0.1);
                    was = stage;
                }
            }
            assert_eq!(was, 3);
        }
    }
}
