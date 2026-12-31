//! The last evening of the Thornwalls (`data/looks/last_evening.json`): each
//! night the household sits down in the great hall once more, drinks to its
//! Lady and does not get up. Ghosts of the same kind as those of the Palace of
//! the Thirteenth Hour, dressed and moved by a [`Folk`] of their own, so that
//! nobody can talk to them, find them on a map or fight them. A round takes
//! `seconds` on the world's clock: friends see the same of it.

use crate::townsfolk::gesture::{load_things, Onlooker};
use crate::townsfolk::{Folk, FolkSpec, GiverLook};
use crate::clipbake::gesture::Made;
use engine::parallel::Job;
use engine::prelude::*;
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use solvane_base::flat;
use solvane_base::srgb::Srgb;
use solvane_rules::quests::{Lines, Person, QuestBook, QuestFile};
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// They are dressed when somebody comes this near, and go past the second distance (m).
const IN_M: f32 = 110.0;
const OUT_M: f32 = 150.0;
/// The Lady looks at whoever stands this near when her guests lie still (m).
const SEEN_M: f32 = 16.0;
/// They need this long to catch up with the world's clock (s).
const READY_S: f32 = 5.0;
const PLACE: &str = "last_evening";

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Evening {
    #[serde(default)]
    pub note: String,
    /// From this hour to that one.
    pub hours: [f32; 2],
    /// How long one round takes. Every guest's `made` clip is as long.
    pub seconds: f32,
    /// Seconds: they begin to show, are all there, begin to fade, are gone.
    pub shown: [f32; 4],
    /// What stands on the tables besides what the guests handle.
    pub table: Vec<Laid>,
    pub lights: Vec<Light>,
    pub guests: Vec<Guest>,
    pub made: BTreeMap<String, Made>,
    /// Who stands and looks up at the player between these seconds.
    pub looks_up: (String, [f32; 2]),
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Laid {
    pub model: String,
    pub at: [f32; 3],
    #[serde(default)]
    pub turn_deg: f32,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Light {
    pub at: [f32; 3],
    pub colour: Srgb,
    pub strength: f32,
    pub reach_m: f32,
}

/// One of the household, in the estate's metres (across, up over the gate, in).
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Guest {
    pub id: String,
    pub body: String,
    pub at: [f32; 3],
    /// The point (across, in) they face.
    pub faces: [f32; 2],
    /// The clips of a bench sit with their back to the front.
    #[serde(default)]
    pub backwards: bool,
    pub look: GiverLook,
}

impl Evening {
    pub fn load(root: &Path) -> Result<Self, String> {
        let evening: Self = solvane_base::files::read_json(&root.join("../data/looks/last_evening.json"))?;
        evening.check().map_err(|e| format!("last_evening.json: {e}"))?;
        Ok(evening)
    }

    fn check(&self) -> Result<(), String> {
        let ordered = self.shown.windows(2).all(|w| w[0] < w[1]) && self.shown[0] >= 0.0 && self.shown[3] < self.seconds;
        if !ordered {
            return Err(format!("shown {:?} is no order within {} s", self.shown, self.seconds));
        }
        for g in &self.guests {
            let clip = g.look.gesture.as_ref().map(|w| w.clip.as_str());
            let made = clip.and_then(|c| self.made.get(c)).ok_or_else(|| format!("{} has no clip of `made`", g.id))?;
            if made.seconds != self.seconds {
                return Err(format!("{}: a round of {} s, not of {}", g.id, made.seconds, self.seconds));
            }
            if g.look.ghost.is_none() {
                return Err(format!("{} is no ghost", g.id));
            }
        }
        match self.guests.iter().any(|g| g.id == self.looks_up.0) {
            true => Ok(()),
            false => Err(format!("nobody is called {}", self.looks_up.0)),
        }
    }

    fn at_night(&self, hour: f32) -> bool {
        let [from, to] = self.hours;
        hour >= from || hour < to
    }

    /// How much of them shows at this second of a round.
    fn presence(&self, second: f32) -> f32 {
        let [from, there, fades, gone] = self.shown;
        smoothstep(from, there, second) * (1.0 - smoothstep(fades, gone, second))
    }

    fn folk(&self, root: &Path, like: &FolkSpec, rules: &Rules) -> Result<Folk, String> {
        let people = self.guests.iter().map(|g| person(&g.id, &g.body)).collect::<Result<Vec<_>, _>>()?;
        let none = String::new;
        let lines = Lines { too_low: none(), not_yet: none(), on_it: none(), unknown: none() };
        let file = QuestFile { note: none(), lines, people, quests: vec![], histories: Default::default() };
        let spec = FolkSpec {
            givers: self.guests.iter().map(|g| (g.id.clone(), g.look.clone())).collect(),
            made: self.made.clone(),
            watch: BTreeMap::new(),
            ..like.clone()
        };
        spec.check()?;
        Folk::new(root, spec, Arc::new(QuestBook::new(file, rules).map_err(|e| e.to_string())?))
    }
}

/// A person of the quest book's kind who says nothing and has no name to show.
fn person(id: &str, body: &str) -> Result<Person, String> {
    let of = serde_json::json!({ "id": id, "name": "", "people": "human", "body": body, "town": PLACE, "post": "house", "hail": "..." });
    serde_json::from_value(of).map_err(|e| e.to_string())
}

/// The lamp with so much of its light.
fn lit(lamp: &Lamp, share: f32) -> Lamp {
    let mut lamp = lamp.clone();
    lamp.intensity *= share;
    lamp
}

/// The evening while somebody is near at night.
struct Out {
    laid: Option<Job<Result<BTreeMap<String, PreparedMesh>, String>>>,
    table: Vec<EntityId>,
    lamps: Vec<LampId>,
    /// How long all of them have been there, unseen, to find their places (s).
    ready_s: f32,
    /// Everybody was ready when a round began. (Nobody drops in at the soup.)
    begun: bool,
}

pub struct LastEvening {
    evening: Evening,
    folk: Folk,
    seats: Vec<(String, Vec3, f32)>,
    table: Vec<Place>,
    lamps: Vec<Lamp>,
    middle: Vec3,
    out: Option<Out>,
}

impl LastEvening {
    /// `at` takes the estate's metres to the world's (across, up over the gate, in).
    pub fn new(root: &Path, like: &FolkSpec, rules: &Rules, at: impl Fn([f32; 3]) -> Vec3) -> Result<Self, String> {
        let evening = Evening::load(root)?;
        let seats: Vec<_> = (evening.guests.iter())
            .map(|g| {
                let feet = at(g.at);
                let yaw = flat::yaw_to(feet, at([g.faces[0], g.at[1], g.faces[1]]));
                (g.id.clone(), feet, if g.backwards { yaw + 180.0 } else { yaw })
            })
            .collect();
        let across = flat::yaw_to(at([0.0; 3]), at([0.0, 0.0, 1.0]));
        let table = (evening.table.iter()).map(|l| {
            let p = at(l.at);
            Place::new(p.x, p.y, p.z).with_yaw_deg(across + l.turn_deg)
        });
        let lamps = (evening.lights.iter())
            .map(|l| Lamp::point(at(l.at), l.colour.into(), l.strength, l.reach_m).flicker(0.25));
        Ok(Self {
            folk: evening.folk(root, like, rules)?,
            middle: seats.iter().map(|s| s.1).sum::<Vec3>() / seats.len().max(1) as f32,
            table: table.collect(),
            lamps: lamps.collect(),
            seats,
            evening,
            out: None,
        })
    }

    /// Where the tables are.
    pub fn middle(&self) -> Vec3 {
        self.middle
    }

    /// Whether everybody is dressed and a round has begun.
    pub fn plays(&self) -> bool {
        self.out.as_ref().is_some_and(|o| o.begun)
    }

    pub fn step(&mut self, world: &mut World, hour: f32, see: &Onlooker) -> EngineResult<()> {
        let bad = EngineError::InvalidValue;
        let off = world.camera().eye().distance(self.middle);
        let night = self.evening.at_night(hour);
        if self.out.is_none() {
            if !night || off > IN_M {
                return Ok(());
            }
            self.folk.stand(PLACE, &self.seats).map_err(bad)?;
            self.out = Some(self.lay(world)?);
        }
        let second = see.now_s.rem_euclid(f64::from(self.evening.seconds)) as f32;
        let presence = self.evening.presence(second);
        let Some(out) = &mut self.out else { return Ok(()) };
        // The day does not break into a round: the last one ends first.
        if off > OUT_M || (!night && (presence <= 0.0 || !out.begun)) {
            return self.end(world);
        }
        out.lay_out(world, &self.evening.table, &self.table)?;
        let eyes = [world.camera().eye()];
        self.folk.tick(world, &eyes, false, &|_, _| 0.0)?;
        self.folk.perform(world, &Onlooker { talks_to: None, quests: None, unseen: !out.begun, ..*see })?;
        let all = self.folk.givers();
        let here = out.laid.is_none() && all.len() == self.seats.len() && all.iter().all(|g| g.entity.is_some());
        out.ready_s = if here { out.ready_s + see.dt } else { 0.0 };
        out.begun = here && (out.begun || (presence <= 0.0 && out.ready_s > READY_S));
        let presence = if out.begun { presence } else { 0.0 };
        for (id, lamp) in out.lamps.iter().zip(&self.lamps) {
            world.set_lamp(*id, lit(lamp, presence))?;
        }
        self.folk.fade(world, presence)?;
        self.look_up(world, second, see)
    }

    fn lay(&self, world: &mut World) -> EngineResult<Out> {
        let models: Vec<String> = self.evening.table.iter().map(|l| l.model.clone()).collect();
        let laid = Job::start("the last evening's table", move || load_things(models.iter().map(String::as_str)));
        let laid = laid.map_err(|e| EngineError::InvalidValue(e.to_string()))?;
        let dark = self.lamps.iter().map(|l| world.add_lamp(lit(l, 0.0)));
        Ok(Out { laid: Some(laid), table: vec![], lamps: dark.collect::<EngineResult<_>>()?, ready_s: 0.0, begun: false })
    }

    /// The Lady looks at who came in.
    fn look_up(&self, world: &mut World, second: f32, see: &Onlooker) -> EngineResult<()> {
        let (who, [from, to]) = &self.evening.looks_up;
        let Some((lady, at)) = self.folk.givers().iter().find(|g| g.id == *who).and_then(|g| Some((g.entity?, g.feet))) else {
            return Ok(());
        };
        let feet = see.feet.filter(|f| f.distance(at) < SEEN_M && (*from..*to).contains(&second));
        world.set_look_at(lady, feet.map(|f| LookAt::at(f + Vec3::Y * 1.6)))
    }

    fn end(&mut self, world: &mut World) -> EngineResult<()> {
        self.folk.town_gone(world, PLACE);
        if let Some(out) = self.out.take() {
            out.table.into_iter().for_each(|e| world.despawn(e));
            out.lamps.into_iter().for_each(|l| world.remove_lamp(l));
        }
        Ok(())
    }
}

impl Out {
    /// The table is laid when its things are read, the lamps are dark until they show.
    fn lay_out(&mut self, world: &mut World, what: &[Laid], places: &[Place]) -> EngineResult<()> {
        let Some(read) = self.laid.as_ref().and_then(Job::poll) else { return Ok(()) };
        let models = read.and_then(|r| r).map_err(EngineError::InvalidValue)?;
        self.laid = None;
        for (laid, place) in what.iter().zip(places) {
            let id = world.place_prepared(models[&laid.model].clone(), *place)?;
            world.set_exterior(id, true)?;
            world.set_passable(id, true)?;
            self.table.push(id);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_household_sits_at_its_tables_and_is_gone_between_two_rounds() {
        let game = solvane_base::repo::game();
        let evening = Evening::load(&game).unwrap();
        // (They can be dressed: a look, a clip and a place for each.)
        evening.folk(&game, &FolkSpec::load(&game).unwrap(), solvane_rules::test_rules()).unwrap();
        // The benches of the great hall's west tables (thornwall/houses.rs).
        for g in evening.guests.iter().filter(|g| g.backwards) {
            assert!((g.at[2] - 110.0).abs() > 1.1 && (g.at[2] - 110.0).abs() < 1.4, "{} sits beside the bench", g.id);
            assert!((1.9..=5.4).contains(&g.at[0]) || (5.9..=9.5).contains(&g.at[0]), "{} sits past the bench's end", g.id);
        }
        assert_eq!(evening.presence(0.0), 0.0);
        assert_eq!(evening.presence(evening.seconds - 0.5), 0.0);
        assert_eq!(evening.presence(20.0), 1.0);
        assert!(evening.at_night(23.0) && evening.at_night(3.0) && !evening.at_night(12.0));
    }
}
