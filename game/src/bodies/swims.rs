//! How creatures swim. One rule for all of them, as for their blows and stands:
//! a model with swimming clips of its own plays those (`swim` in `creatures.json`,
//! a crocodile), a body on two legs and with arms is lent the players' filmed
//! strokes (`swims` in `data/looks/moves.json`), and every other body paddles
//! with the legs it walks on. The flag "swim" ([`crate::host::Mob::afloat`])
//! says that it is afloat; how deep, the host's (`host_depth.rs`).
use super::blows::BlowBook;
use super::filmed::Film;
use super::tilt::Tilt;
use super::*;
use actors_core::ClipLibraryClips;
use serde::Deserialize;

/// The share of its height a body floats under the surface, feet down
/// ([`crate::land::afloat_y`]).
pub const FEET_UNDER: f32 = 0.75;
/// How deep the hips are while it strokes and while it treads water (leg lengths).
const STROKES_UNDER: f32 = 0.3;
const TREADS_UNDER: f32 = 0.62;
/// The speed over a body's scale (m/s) at which a filmed stroke goes as filmed.
const STROKE_MPS: f32 = 3.5;
/// A paddler's legs go round as at this share of its run, and slowly on the spot.
const PADDLE: f32 = 0.6;
/// How much of its way down or up a body tilts: beasts stay more level than a diver.
const TILTS: f32 = 0.6;

/// Two clips to swim with: on the spot, and getting on.
#[derive(Clone, Debug, Deserialize, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct SwimClips {
    pub tread: String,
    pub stroke: String,
}

/// The filmed ones, read from the clip library.
pub(super) struct Filmed {
    names: SwimClips,
    tread: Film,
    stroke: Film,
}

impl Filmed {
    pub fn load(library: &mut ClipLibraryClips, names: SwimClips) -> Result<Self, String> {
        let (tread, stroke) = (Film::round(library, &names.tread)?, Film::round(library, &names.stroke)?);
        Ok(Self { names, tread, stroke })
    }
}

/// How one creature swims.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct Swims {
    pub clips: SwimClips,
    /// Its speed over its scale (m/s) at which the stroke goes as it is.
    stroke_mps: f32,
    /// How fast the clip on the spot goes.
    tread: f32,
}

impl Swims {
    /// With clips made for swimming.
    pub fn with(clips: SwimClips) -> Self {
        Self { clips, stroke_mps: STROKE_MPS, tread: 1.0 }
    }

    /// With the legs it walks on.
    pub fn paddling(walk: &str, run_mps: f32) -> Self {
        let clips = SwimClips { tread: walk.into(), stroke: walk.into() };
        Self { clips, stroke_mps: (run_mps * PADDLE).max(0.1), tread: 0.6 }
    }

    /// Adds the states "tread" and "swim" to a graph, reached from `standing`
    /// (its states without a blow) and after a blow. Put it behind the
    /// transitions of death and blows: a trigger waits for nobody.
    pub fn install<'a>(&self, g: AnimGraph, standing: impl IntoIterator<Item = &'a str>, blow: bool) -> AnimGraph {
        let afloat = |more: When| When::all([When::flag("swim", true), When::flag("dead", false), more]);
        let on = STAND_MPS + 0.1;
        let mut g = g
            .state(AnimState::looped("tread", self.clips.tread.clone()).speed(self.tread))
            .state(AnimState::looped("swim", self.clips.stroke.clone()).match_speed("speed", self.stroke_mps))
            .transition("tread", "swim", afloat(When::above("speed", on)))
            .blend(0.35)
            .transition("swim", "tread", afloat(When::below("speed", STAND_MPS)))
            .blend(0.4);
        for s in ["tread", "swim"] {
            g = g.transition(s, "idle", When::flag("swim", false)).blend(0.35);
        }
        for s in standing {
            g = g
                .transition(s, "swim", afloat(When::above("speed", on)))
                .blend(0.35)
                .transition(s, "tread", afloat(When::below("speed", on)))
                .blend(0.35);
        }
        if blow {
            g = g
                .transition("attack", "tread", afloat(When::Finished))
                .blend(0.2)
                .transition("attack", "swim", afloat(When::above("speed", CANCEL_MPS * 1.5)))
                .blend(0.2);
        }
        g
    }
}

impl BlowBook {
    /// Lends `model`, `tall` metres high as it is made, the filmed strokes.
    pub(super) fn swim(&self, model: &mut AnimatedModel, rig: &LifeRig, stand: &str, tall: f32) -> EngineResult<Swims> {
        let f = &self.swims;
        // The surface over its feet, in leg lengths.
        let surface = tall * FEET_UNDER / rig.leg_m();
        for (name, film, under) in [(&f.names.tread, &f.tread, TREADS_UNDER), (&f.names.stroke, &f.stroke, STROKES_UNDER)] {
            let lift = film.lift_to(surface - under);
            let clip = engine::anim_moves::lend(model, rig, name, stand, film.seconds(), |t| film.afloat(t, lift))?;
            model.clips.push(clip);
        }
        Ok(Swims::with(f.names.clone()))
    }
}

/// How a creature lies along its way in the water, and how fast it goes there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Afloat {
    tilt: Tilt,
}

impl Afloat {
    /// Takes note of the way `velocity` (m/s) while it swims.
    /// Says how fast its legs go: in the water also up and down.
    pub fn follow(&mut self, velocity: Vec3, swims: bool, dt: f32) -> f32 {
        self.tilt.follow(velocity, swims, dt);
        if swims {
            self.tilt.mps()
        } else {
            velocity.x.hypot(velocity.z)
        }
    }

    /// For `Place::with_pitch_deg`.
    pub fn pitch_deg(self) -> f32 {
        self.tilt.pitch_deg() * TILTS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the game loads for every look has a way to swim, and its graph
    /// goes there and back.
    #[test]
    #[ignore = "slow: reads every creature model"]
    fn every_creature_swims() {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let (dir, licensed) = (solvane_base::repo::game().join("assets/creatures"), solvane_base::repo::assets());
        let mut files = BTreeMap::new();
        // (A dummy goes nowhere, nor does a nest, a bell or a bed: they stand still to walk.)
        let stays = |l: &crate::encounters::ModelLook| l.clips.as_ref().is_some_and(|c| c.walk == c.idle);
        for (id, l) in looks.models.iter().filter(|(id, l)| *id != "training-dummy" && !stays(l)) {
            files.entry(l.path(id, &dir, &licensed)).or_insert(id.clone());
        }
        let ids: Vec<String> = files.into_values().collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let wrong = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
                s.spawn(|| {
                    while let Some(id) = ids.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        let said = CreatureModels::load_one(&dir, &licensed, &looks, id).and_then(|m| {
                            let models = CreatureModels { models: BTreeMap::from([(id.clone(), m)]), looks: looks.clone() };
                            goes_round(&models, id)
                        });
                        if let Err(e) = said {
                            wrong.lock().unwrap().push(format!("{id}: {e}"));
                        }
                    }
                });
            }
        });
        let wrong = wrong.into_inner().unwrap();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    fn goes_round(models: &CreatureModels, id: &str) -> EngineResult<()> {
        let mut world = World::new();
        let e = world.spawn_animated_shared(models.models[id].model.clone(), Place::new(0.0, 100.0, 0.0))?;
        world.set_anim_graph(e, models.graph(id))?;
        let mut step = |swims: bool, speed: f32, blow: bool, s: f32, want: &[&str]| -> EngineResult<()> {
            world.set_anim_flag(e, "swim", swims)?;
            world.set_anim_flag(e, "fighting", true)?;
            world.set_anim_value(e, "speed", speed)?;
            if blow {
                world.anim_trigger(e, "attack")?;
            }
            for _ in 0..(s / 0.05) as usize {
                world.tick_animations(0.05);
            }
            match world.anim_state(e) {
                Some(is) if want.contains(&is) => Ok(()),
                is => Err(bad(format!("{is:?} instead of {want:?}"))),
            }
        };
        step(false, 0.0, false, 0.5, &["idle", "guard"])?;
        step(true, 0.0, false, 0.5, &["tread"])?;
        step(true, 2.0, false, 0.5, &["swim"])?;
        step(true, 0.0, true, 0.1, &["attack"])?;
        step(true, 0.0, false, 7.0, &["tread"])?;
        step(false, 2.0, false, 0.5, &["walk", "run"])?;
        up_and_down(&mut world, e, &models.models[id].climbs)
    }

    /// What climbs hand over hand takes the rungs and lets go of them again.
    fn up_and_down(world: &mut World, e: EntityId, climbs: &climbs::Climbs) -> EngineResult<()> {
        if climbs.clips().is_empty() {
            return Ok(());
        }
        for (on, rise, want) in [(true, 0.0, "hold"), (true, -2.0, "climb_down"), (true, 0.0, "hold"), (true, 2.0, "climb_up"), (false, 0.0, "walk")] {
            world.set_anim_flag(e, "climb", on)?;
            world.set_anim_value(e, "rise", rise)?;
            (0..20).for_each(|_| world.tick_animations(0.05));
            let is = world.anim_state(e);
            if is != Some(want) && (on || !matches!(is, Some("walk" | "run"))) {
                return Err(bad(format!("on the rungs {is:?} instead of {want}")));
            }
        }
        Ok(())
    }
}
