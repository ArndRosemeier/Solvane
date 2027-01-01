//! The bodies the fight is drawn with: the player's MetaHuman with combat
//! clips baked from the Mixamo library, and the creatures'
//! AssetGenerator models. Each body gets an Engine animation graph; the
//! game drives it with a few values (speed, backwards), flags (in combat,
//! dead) and triggers (one per swing, ability and flinch clip).
//!
//! Which clip plays for what comes from `data/looks/clips.json` (the
//! [`ClipBook`]) for players and `data/looks/creatures.json` for creatures.

pub mod aloft;
pub mod hangs;
pub mod lamps_low;
pub mod arms;
mod awakening;
mod blows;
mod filmed;
pub mod growth;
pub mod heading;
#[cfg(test)]
mod in_place;
pub mod moves;
pub mod riding;
mod stands;
pub mod dives;
pub mod sweeps;
pub mod swims;
pub mod climbs;
#[cfg(test)]
mod footing;
mod gets_up;
pub use gets_up::first_seen;
#[cfg(test)]
mod unrest;
pub mod tilt;
pub mod wings;
pub use stands::Stands;

use crate::clipbake;
use crate::clips::ClipBook;
use crate::dungeon::ladder::step::STEP_S;
use crate::encounters::CreatureLooks;
use crate::host::LadderStep;
use actors_core::ClipLibraryClips;
use engine::prelude::*;
use solvane_rules::data::{Ability, WeaponStyle};
use solvane_rules::items::BaseDef;
use solvane_rules::world_rules::LifeAct;
use solvane_rules::Rules;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

/// Below this ground speed (m/s) a body counts as standing.
const STAND_MPS: f32 = 0.2;
/// How often a beast that feeds bites (s).
const BITE_EVERY_S: f32 = 2.6;
/// Above this getting up gives way to walking.
const CANCEL_MPS: f32 = 0.9;
/// Below this ground speed a swing or cast takes the whole body (feet too);
/// faster, only the upper body, eased in between.
const WHOLE_BODY_MPS: f32 = 0.6;
/// The layer swings and ability clips play on.
pub const UPPER: &str = "upper";
/// The additive layer flinches play on.
pub const FLINCH: &str = "flinch";
/// Walking turns into running above this.
const RUN_MPS: f32 = 2.6;
/// Afloat and slower than this (m/s), the body treads water.
const SWIM_MOVE_MPS: f32 = 0.35;

/// A locomotion state: which clip, how fast it moves as recorded, and when
/// it plays (in combat or not, backwards or not, walking or running).
struct Loco {
    state: &'static str,
    clip: String,
    mps: f32,
    fight: Option<bool>,
    back: bool,
    run: bool,
}

impl Loco {
    fn animation(&self) -> AnimState {
        let state = AnimState::looped(self.state, self.clip.clone());
        if self.state != "run" {
            return state.match_speed("speed", self.mps);
        }
        // Engine limits speed matching to half through twice the reference.
        // Centre that range on the running gait even for a goblin's short
        // stride or a giant's long one. The rate still equals speed / mps.
        let reference = self.mps.clamp(RUN_MPS, 2.0 * RUN_MPS);
        state.speed(reference / self.mps).match_speed("speed", reference)
    }
}

/// Authored contacts drive both step sounds and worn equipment effects.
pub const WALK_STEP: &str = "footstep";
pub const RUN_STEP: &str = "run_step";

/// How a player body animates: the graph, and which triggers exist.
pub struct PlayerRig {
    saddle: riding::Saddle,
    /// On a wall or a ceiling ([`PlayerRig::stand_on`]).
    on_wall: bool,
    fit: Option<crate::physique::Fit>,
    /// Whose body it is, for the clothes kept on disk (None: nobody's own).
    of: Option<engine_shelf::Print>,
    pub model: Arc<AnimatedModel>,
    /// "metahuman", for reports.
    pub kind: &'static str,
    /// The moves of the class's own weapon style.
    own: Moves,
    /// Its moves with a weapon in hand that has moves of its own (a halberd,
    /// a staff), each with the weapon kinds they are for.
    in_hand: Vec<(Vec<String>, Moves)>,
    /// Which of them goes with what is in hand ([`PlayerRig::take_up`]).
    taken_up: Option<usize>,
    /// The runs and strokes among its clips, which strain its clothes most.
    strains: BTreeSet<String>,
    /// How many clips were baked from the library, and how long it took.
    pub baked: usize,
    pub bake_s: f32,
    /// The model file (`actors-player.glb`, or `character.glb` of a people base).
    pub file: String,
    /// Where its garments are (`garments/` beside the MetaHuman), if any.
    pub garments: Option<PathBuf>,
}

/// One way a player body moves: its graph, and which triggers exist.
/// [`PlayerRig`] stands for the one that goes with what is in hand.
#[derive(Clone)]
pub struct Moves {
    graph: AnimGraph,
    holds: Option<crate::clips::StyleHolds>,
    /// Trigger names of the swing variants, in order.
    pub swings: Vec<String>,
    /// A bow class's swings with its close arms (the Ranger's blades), and
    /// how those arms are held; empty and None for everyone else.
    pub close_swings: Vec<String>,
    pub close_holds: Option<crate::clips::StyleHolds>,
    /// Ability id -> its trigger.
    pub abilities: BTreeMap<String, String>,
    /// A bow's draw, held and loosed (a bow class's rig only).
    pub shot: Option<crate::ability_pose::ShotClips>,
    /// Flinch triggers.
    pub flinches: Vec<String>,
    pub has_death: bool,
    /// Seconds from the start of a swing clip to the blow.
    pub swing_hit_s: f32,
    /// Each walk and run clip with the moments its feet plant (seconds),
    /// where its footsteps sound.
    pub footfalls: Vec<(String, Vec<f32>)>,
}

impl std::ops::Deref for PlayerRig {
    type Target = Moves;
    fn deref(&self) -> &Moves {
        self.taken_up.map_or(&self.own, |i| &self.in_hand[i].1)
    }
}

/// What a body fights with, as far as its clips go.
#[derive(Clone, Debug)]
pub struct Arms {
    pub style: WeaponStyle,
    /// A bow class's close-arms style (the Ranger's twin blades): its swings
    /// and its melee abilities are baked from that style.
    pub close: Option<WeaponStyle>,
    /// The weapon kinds it may take up that have moves of their own
    /// ([`ClipBook::in_hand`]).
    pub kinds: Vec<String>,
}

impl Arms {
    pub fn of(rules: &Rules, book: &ClipBook, class: &str) -> EngineResult<Arms> {
        let weapon = &rules.class(class).map_err(bad)?.weapon;
        let weapons = rules.items.class_use.get(class).map(|c| &c.weapons[..]).unwrap_or_default();
        let kinds: BTreeSet<&str> = (rules.items.bases.iter())
            .filter(|b| weapons.contains(&b.kind))
            .map(|b| book.kind_of(b))
            .filter(|k| book.in_hand.contains_key(*k))
            .collect();
        let kinds = kinds.into_iter().map(String::from).collect();
        Ok(Arms { style: weapon.style, close: weapon.close.as_ref().map(|c| c.style), kinds })
    }
}

/// The licensed assets the game ships in this repo: `assets/` (see
/// `systems/ASSETS.md`). `root` is the game crate's folder.
pub fn assets(root: &Path) -> PathBuf {
    root.join("../assets")
}

/// Where the MetaHumans are: `assets/metahuman/` (the player, the people
/// bases and their garments; Epic MetaHuman content, see the README there).
pub fn metahumans(root: &Path) -> PathBuf {
    assets(root).join("metahuman")
}

/// The encrypted Mixamo clip library ([`crate::cliplib`]).
pub fn clip_pack(root: &Path) -> PathBuf {
    assets(root).join(crate::cliplib::PACK)
}

/// The player's sit-down clip: `sit.up` played backwards.
const SIT_DOWN: &str = "sit down to floor";
/// The step off a ladder backwards: onto it from above.
const CLIMB_ON: &str = "climb ladder from top";

/// Loads the player's model (the Actors-made MetaHuman) and bakes the
/// combat clips of `style` and `abilities` onto it.
pub fn player_rig(
    root: &Path,
    book: &ClipBook,
    style: WeaponStyle,
    abilities: &[Ability],
) -> EngineResult<PlayerRig> {
    player_rig_as(root, book, &Arms { style, close: None, kinds: vec![] }, abilities, None)
}

/// [`player_rig`] for a made character: its people's base body
/// ([`crate::character::Base`]) dressed in its look (hair and tints; the face
/// sliders and height go on the entity). No stand-in: a model that is missing
/// or does not load is an error that names it.
pub fn player_rig_as(
    root: &Path,
    book: &ClipBook,
    arms: &Arms,
    abilities: &[Ability],
    character: Option<(&crate::character::Base, &solvane_rules::save::Look)>,
) -> EngineResult<PlayerRig> {
    let PlayerModel {
        mut model,
        fit,
        kind,
        dir,
        file,
    } = load_player_model(character, root)?;

    // The combat clips, from the encrypted library (opened in memory only).
    let pack = clip_pack(root);
    let mut speeds: BTreeMap<String, f32> = BTreeMap::new();
    let mut wanted: Vec<String> = vec![];
    let own = ClipSet::of_class(book, arms, abilities, &mut wanted);
    // (The hand closes round the post of a ladder.)
    wanted.extend((!own.climb_off.is_empty()).then(|| book.fist.from.clone()));
    let mut ways: Vec<(Vec<String>, Vec<String>)> = vec![];
    for kind in &arms.kinds {
        let way = book.way(arms.style, Some(kind));
        match ways.iter_mut().find(|(w, _)| *w == way) {
            Some((_, kinds)) => kinds.push(kind.clone()),
            None => ways.push((way, vec![kind.clone()])),
        }
    }
    let in_hand: Vec<_> = (ways.into_iter())
        .map(|(way, kinds)| (kinds, ClipSet::of(book, way, abilities, &mut wanted)))
        .collect();
    let saddle = riding::Saddle::fit(root, &mut model)?;
    let travel_of = climb_travel(
        &own.climb_hang,
        &[&own.climb_up, &own.climb_down, &own.climb_left, &own.climb_right],
        &[&own.climb_over, &own.climb_onto],
        &own.climb_off,
    );
    let BakedClips { library, baked, started, } =
        bake_library_clips(&pack, book, &mut wanted, &mut model, &mut speeds, &own.sit_up, &travel_of)?;
    if library {
        let (scale, tall) = character.map_or((1.0, 1.8), |(base, look)| (base.scale(look), look.height_m));
        step_off(&mut model, &own.climb_off, book, scale, tall)?;
        lay_swimmers(&mut model, in_hand.iter().map(|(_, set)| set).chain([&own]))?;
        aloft::cut_jumps(&mut model, in_hand.iter().map(|(_, set)| set).chain([&own]))?;
    }
    let scale = character.map_or(1.0, |(base, look)| base.scale(look));
    let body = Baked { model: &model, saddle: &saddle, speeds: &speeds, library, scale, file: &file };
    let strains: BTreeSet<String> = (in_hand.iter().map(|(_, set)| set))
        .chain([&own])
        .flat_map(ClipSet::strains)
        .filter(|c| model.find_clip(c).is_some())
        .cloned()
        .collect();
    let own = own.moves(book, &body)?;
    let in_hand = (in_hand.into_iter())
        .map(|(kinds, set)| Ok((kinds, set.moves(book, &body)?)))
        .collect::<EngineResult<Vec<_>>>()?;
    Ok(PlayerRig {
        saddle,
        on_wall: false,
        fit,
        of: character.map(|(_, look)| engine_shelf::Print::default().and(format!("{look:?} {:?} {strains:?}", arms.style).as_bytes())),
        model: Arc::new(model),
        kind,
        own,
        in_hand,
        taken_up: None,
        strains,
        baked,
        bake_s: started.elapsed().as_secs_f32(),
        garments: Some(dir.join("garments")),
        file,
    })
}

/// A body with its clips baked, as its [`Moves`] are made on it.
struct Baked<'a> {
    model: &'a AnimatedModel,
    saddle: &'a riding::Saddle,
    /// How fast each baked clip travels (m/s).
    speeds: &'a BTreeMap<String, f32>,
    library: bool,
    scale: f32,
    file: &'a str,
}

/// The library clips a body moves with, by what they are for.
struct ClipSet {
    holds: Option<crate::clips::StyleHolds>,
    close_holds: Option<crate::clips::StyleHolds>,
    idle: Vec<String>,
    walk: Vec<String>,
    ready: Vec<String>,
    fwalk: Vec<String>,
    travel: Vec<String>,
    frun: Vec<String>,
    walk_back: Vec<String>,
    run_back: Vec<String>,
    attacks: Vec<String>,
    flinch: Vec<String>,
    death: Vec<String>,
    get_up: Vec<String>,
    /// Meditation (sit, X): down onto the floor (the stand-up clip played
    /// backwards), sitting with the knees up, standing up again.
    sit: Vec<String>,
    sit_up: Vec<String>,
    /// In deep water: treading at the surface, swimming on, swimming under.
    tread: Vec<String>,
    swim_on: Vec<String>,
    swim_under: Vec<String>,
    /// The same three with the weapon held ready (in a fight).
    armed_swims: [Vec<String>; 3],
    /// On a wall: hanging, up, down, along; pulling up onto a ledge or a box.
    climb_hang: Vec<String>,
    climb_up: Vec<String>,
    climb_down: Vec<String>,
    climb_left: Vec<String>,
    climb_right: Vec<String>,
    climb_over: Vec<String>,
    climb_onto: Vec<String>,
    climb_off: Vec<String>,
    jumps: aloft::Jumps,
    close_attacks: Vec<String>,
    ability_clips: BTreeMap<String, String>,
    shot_plan: Option<ShotPlan>,
}

impl ClipSet {
    /// The clips of a class's own style, a bow class's shots and close arms
    /// with them, added to the clips to bake.
    fn of_class(book: &ClipBook, arms: &Arms, abilities: &[Ability], wanted: &mut Vec<String>) -> ClipSet {
        let (style, close) = (arms.style, arms.close);
        ClipSet {
            close_holds: close.and_then(|c| book.holds_in(&book.way(c, None))),
            close_attacks: close_attack_clips(book, close, wanted),
            ability_clips: ability_clips_of(abilities, wanted, |a| book.ability(ability_style(style, close, a), a)),
            shot_plan: shot_plan(book, style, close, abilities, wanted),
            ..ClipSet::of(book, book.way(style, None), &[], wanted)
        }
    }

    /// The clips of a [`ClipBook::way`], added to the clips to bake.
    fn of(book: &ClipBook, way: Vec<String>, abilities: &[Ability], wanted: &mut Vec<String>) -> ClipSet {
        let mut slot = |name: &str, n: usize| -> Vec<String> {
            let v: Vec<String> = book
                .slot_in(&way, name)
                .map(|c| {
                    c.all()
                        .iter()
                        .filter(|c| !c.starts_with("pack:"))
                        .take(n)
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            wanted.extend(v.iter().cloned());
            v
        };
        ClipSet {
            holds: book.holds_in(&way),
            close_holds: None,
            idle: slot("calm.idle", 1),
            walk: slot("calm.walk", 1),
            ready: slot("combat.idle", 1),
            fwalk: slot("walk.forward", 1),
            travel: slot("run.travel", 1),
            frun: slot("run.forward", 1),
            walk_back: slot("walk.back", 1),
            run_back: slot("run.back", 1),
            attacks: slot("attack", 5),
            flinch: slot("hit.light", 2),
            death: slot("death", 1),
            get_up: slot("react.get_up", 1),
            sit: slot("sit", 1),
            sit_up: slot("sit.up", 1),
            tread: slot("swim.tread", 1),
            swim_on: slot("swim.forward", 1),
            swim_under: slot("swim.under", 1),
            armed_swims: ["combat.tread", "combat.swim", "combat.dive"].map(|s| slot(s, 1)),
            climb_hang: slot("climb.hang", 1),
            climb_up: slot("climb.up", 1),
            climb_down: slot("climb.down", 1),
            climb_left: slot("climb.left", 1),
            climb_right: slot("climb.right", 1),
            climb_over: slot("climb.over", 1),
            climb_onto: slot("climb.onto", 1),
            climb_off: slot("climb.off", 1),
            jumps: aloft::Jumps { stand: slot("jump", 1), run: slot("jump.run", 1), fall: slot("fall", 1) },
            close_attacks: vec![],
            ability_clips: ability_clips_of(abilities, wanted, |a| book.slot_in(&way, book.ability_slot(a)?)),
            shot_plan: None,
        }
    }

    /// The clips that bend the body most, which its clothes are checked in.
    fn strains(&self) -> impl Iterator<Item = &String> {
        (self.travel.iter()).chain(&self.frun).chain(&self.attacks).chain(&self.close_attacks)
    }

    /// The graph over these clips on a baked body.
    fn moves(self, book: &ClipBook, body: &Baked) -> EngineResult<Moves> {
        let Baked { model, library, file, .. } = *body;
        let has = |c: &str| model.find_clip(c).is_some();
        let first = |v: &[String]| v.first().filter(|c| has(c)).cloned();
        let mps = |c: &str, fallback: f32| {
            body.speeds
                .get(c)
                .copied()
                .filter(|s| *s > 0.3)
                .unwrap_or(fallback)
        };
        let travel = if library {
            let clip = first(&self.travel).ok_or_else(|| bad("missing run.travel clip"))?;
            let stride = travel_stride(mps(&clip, 0.0), body.scale)?;
            Some((clip, stride))
        } else {
            has("jog").then(|| ("jog".to_string(), 3.2))
        };
        let walk = first(&self.walk).or_else(|| has("walk").then(|| "walk".to_string()));
        let locos = rig_locos(travel, walk, &self.ready, &self.fwalk, &self.frun, &self.walk_back, &self.run_back, &mps, &first);

        let idle = first(&self.idle).unwrap_or_else(|| "idle".into());
        let mut g = body.saddle.states(AnimGraph::new("idle").state(AnimState::looped("idle", idle)));
        let stand_fight = first(&self.ready);
        if let Some(c) = &stand_fight {
            g = g.state(AnimState::looped("ready", c.clone()));
        }
        for l in &locos {
            g = g.state(l.animation());
        }
        // One-shots on layers over the stance (Engine animation layers): swings
        // and abilities on "upper", so a running player keeps running while the
        // arms swing; standing still the whole body takes the clip (footwork).
        // Flinches add on top of whatever plays ("flinch", additive).
        let RigOverlays { swings, close_swings, abilities_t, flinches, swing_hit_s, shot, g, } =
            rig_overlays(&self.attacks, &self.close_attacks, g, &has, model, &self.ability_clips, &self.flinch, self.shot_plan)?;
        let DeathStates { has_death, g, } =
            death_states(&self.death, g, &self.get_up, &first)?;
        let MeditationStates { meditates, g, } =
            meditation_states(&self.sit, &self.sit_up, library, g, &has, &first)?;
        let mut g = moving_states(meditates, &stand_fight, &locos, has_death, &self.get_up, g, &self.tread, &self.swim_on, &self.swim_under, &self.armed_swims, library, model, &mps, &self.climb_hang, &self.climb_up, &self.climb_down, &self.climb_left, &self.climb_right, &self.climb_over, &self.climb_onto, &self.climb_off, &self.jumps, &first)?;
        // Footstep events share the clip's playback clock even at a different stride.
        let mut footfalls: Vec<(String, Vec<f32>)> = Vec::new();
        for l in &locos {
            // (A staff's calm walk is its fighting walk: its feet sound once.)
            if footfalls.iter().any(|(clip, _)| *clip == l.clip) {
                continue;
            }
            let clip = model.find_clip(&l.clip).expect("locomotion only uses loaded clips");
            let at = book.footfalls(&l.clip, clip.duration, || model.footfalls(&l.clip));
            if at.is_empty() {
                return Err(EngineError::InvalidValue(format!(
                    "player body {file}: no footfalls found in the `{}` clip ({})",
                    l.clip, l.state
                )));
            }
            for t in &at {
                g = g.event(l.clip.clone(), *t, if l.run { RUN_STEP } else { WALK_STEP });
            }
            footfalls.push((l.clip.clone(), at));
        }
        g.validate(model)?;
        Ok(Moves {
            graph: g,
            holds: self.holds,
            swings,
            close_swings,
            close_holds: self.close_holds,
            abilities: abilities_t,
            shot,
            flinches,
            has_death,
            swing_hit_s: swing_hit_s.unwrap_or(0.35),
            footfalls,
        })
    }
}

impl PlayerRig {
    /// The swing triggers to play now: the close arms' while a bow class
    /// fights at close quarters ([`solvane_rules::Fight::fights_close`]).
    pub fn swings_now(&self, close: bool) -> &[String] {
        if close && !self.close_swings.is_empty() {
            &self.close_swings
        } else {
            &self.swings
        }
    }

    /// How the hands hold what they hold now: the close arms' grip at close
    /// quarters, else the weapon style's.
    pub fn holds_now(&self, close: bool) -> Option<&crate::clips::StyleHolds> {
        self.close_holds.as_ref().filter(|_| close).or(self.holds.as_ref())
    }

    /// Moves the body the way what is now in hand is carried and swung: a
    /// halberd or a staff its own way, everything else in the class's style.
    /// `base` is what is in the main hand ([`crate::held::base_in_hand`]).
    /// Cheap when nothing changed.
    pub fn take_up(&mut self, world: &mut World, body: EntityId, base: Option<&BaseDef>) -> EngineResult<()> {
        let of = |k: &str| self.in_hand.iter().position(|(kinds, _)| kinds.iter().any(|x| x == k));
        let now = base.and_then(|b| of(&b.id).or_else(|| of(&b.kind)));
        if now == self.taken_up {
            return Ok(());
        }
        self.taken_up = now;
        world.set_anim_graph(body, self.graph())
    }
}

/// What `load_player_model` hands on to the rest of the setup.
struct PlayerModel {
    model: AnimatedModel,
    fit: Option<crate::physique::Fit>,
    kind: &'static str,
    dir: PathBuf,
    file: String,
}

/// The player's model: the chosen base (or SOLVANE_CHARACTER) with its fit and look.
fn load_player_model(character: Option<(&crate::character::Base, &solvane_rules::save::Look)>, root: &Path) -> EngineResult<PlayerModel> {
    let (dir, file) = match character {
        Some((b, _)) => (b.dir.clone(), b.file.clone()),
        None => (
            metahumans(root),
            engine::env::text("SOLVANE_CHARACTER")
                .unwrap_or_else(|| "actors-player.glb".into()),
        ),
    };
    if !dir.join(&file).is_file() {
        return Err(EngineError::InvalidValue(format!(
            "missing asset: {} (the player's body; see systems/ASSETS.md)",
            dir.join(&file).display()
        )));
    }
    let mut model = crate::character::load_model(dir.join(&file), &dir)?;
    let kind = "metahuman";
    crate::portrait::prepare(&mut model, character.map(|(base, _)| &base.portrait));
    crate::portrait::refine_eyes(&mut model)?;
    let fit = character
        .map(|(_, look)| crate::physique::Fit::for_player(&model, look))
        .transpose()?
        .flatten();
    if let Some(fit) = fit {
        fit.apply(&mut model, false);
    }
    if let Some((base, look)) = character {
        crate::character::dress(&mut model, base, look)?;
        if look.persona.disposition == solvane_rules::save::Disposition::Mischievous {
            crate::face::add_smirk(&mut model);
        }
    } else {
        // Legacy single-body export.
        for hair in ["hair", "eyelashes", "eyebrows", "beard", "lashes"] {
            model.set_look(hair, SurfaceLook::hair());
        }
        for cloth in ["shirt", "shorts"] {
            model.set_look(cloth, SurfaceLook::cloth([0.25, 0.25, 0.25]));
        }
    }
    Ok(PlayerModel {
        model,
        fit,
        kind,
        dir,
        file,
    })
}

/// What `bake_library_clips` hands on to the rest of the setup.
struct BakedClips {
    library: bool,
    baked: usize,
    started: std::time::Instant,
}

/// How each clip's travel is played: Engine moves a climber, so the wall
/// clips (`hang` and `wall`) and the pull-ups (`pulls`) give up their own
/// rise, and the wall clips hold where the hanging one holds.
fn climb_travel(hang: &[String], wall: &[&Vec<String>], pulls: &[&Vec<String>], off: &[String]) -> impl Fn(&str) -> clipbake::Travel {
    let names = |slots: &[&Vec<String>]| -> Vec<String> { slots.iter().flat_map(|v| v.iter().cloned()).collect() };
    let (hang, wall, pulls, off) = (hang.to_vec(), names(wall), names(pulls), off.to_vec());
    move |name: &str| {
        if hang.iter().any(|c| c == name) {
            clipbake::Travel::Hang
        } else if pulls.iter().any(|c| c == name) {
            clipbake::Travel::PullUp
        } else if wall.iter().any(|c| c == name) {
            clipbake::Travel::Wall
        } else if off.iter().any(|c| c == name) {
            clipbake::Travel::Off
        } else {
            clipbake::Travel::Ground
        }
    }
}

/// Fits the climb off the top of a ladder to the ladders of the game, and
/// makes the way onto one from above of it.
fn step_off(model: &mut AnimatedModel, off: &[String], book: &ClipBook, scale: f32, tall: f32) -> EngineResult<()> {
    for name in off {
        clipbake::top_out(model, name, book, scale, tall).map_err(bad)?;
        let on = model.find_clip(name).map(|c| clipbake::reversed(c, CLIMB_ON));
        model.clips.extend(on);
    }
    Ok(())
}

/// Lays the swim clips of `sets` as high in the water as they belong.
fn lay_swimmers<'a>(model: &mut AnimatedModel, sets: impl Iterator<Item = &'a ClipSet>) -> EngineResult<()> {
    use clipbake::InWater;
    let surface = clipbake::player_float_m();
    let clips: BTreeMap<&String, InWater> = sets
        .flat_map(|s| {
            let [tread, on, under] = &s.armed_swims;
            [(&s.tread, InWater::Treads), (&s.swim_on, InWater::Strokes), (&s.swim_under, InWater::Dives), (tread, InWater::Treads), (on, InWater::Strokes), (under, InWater::Dives)]
        })
        .flat_map(|(names, how)| names.iter().map(move |n| (n, how)))
        .collect();
    for (name, how) in clips {
        clipbake::lay_in_water(model, name, how, surface).map_err(bad)?;
    }
    Ok(())
}

/// Bake the combat clips the rig wants from the encrypted library, and make the sit-down clip from the rise.
fn bake_library_clips(pack: &PathBuf, book: &ClipBook, wanted: &mut Vec<String>, model: &mut AnimatedModel, speeds: &mut BTreeMap<String, f32>, sit_up: &Vec<String>, travel_of: &dyn Fn(&str) -> clipbake::Travel) -> EngineResult<BakedClips> {
    let started = std::time::Instant::now();
    let mut baked: usize = 0;
    // SOLVANE_CLIPS=off leaves the library out on purpose (reported as
    // `combat_clips` 0); otherwise a missing library is an error.
    let library = engine::env::flag("SOLVANE_CLIPS", true);
    if library && !pack.is_file() {
        return Err(EngineError::InvalidValue(format!(
            "missing asset: {} (the combat clip library; see systems/ASSETS.md)",
            pack.display()
        )));
    }
    if library {
        let source = crate::cliplib::open(&pack).map_err(bad)?;
        let mut lib = ClipLibraryClips::load(source, crate::cliplib::INDEX).map_err(bad)?;
        wanted.sort();
        wanted.dedup();
        let mut parts = book.parts_of(wanted);
        parts.retain(|c| model.find_clip(c).is_none());
        let names: Vec<&str> = parts.iter().map(String::as_str).collect();
        for (name, mps) in
            clipbake::add_library_clips_as(&mut *model, &mut lib, &names, 30.0, travel_of).map_err(bad)?
        {
            speeds.insert(name, mps);
            baked += 1;
        }
        clipbake::finish(model, book, wanted).map_err(bad)?;
        for (name, made) in &book.made {
            if let Some(mps) = speeds.get(&made.body).copied() {
                speeds.insert(name.clone(), mps);
            }
        }
    } else {
        crate::glog!("solvane: SOLVANE_CLIPS=off: the player fights without combat clips");
    }
    if let Some(up) = sit_up.first().and_then(|c| model.find_clip(c)) {
        // Only the getting up, reversed: the clip's still standing tail
        // (about 3 s) would make the player stand there before sitting.
        let rise = crate::clipbake::travel_done_at(up, 0.97);
        let down = crate::clipbake::reversed(&crate::clipbake::cut_at(up, rise + 0.1), SIT_DOWN);
        model.clips.push(down);
    }
    Ok(BakedClips { library, baked, started })
}

/// Retargeting already accounts for the skeleton. The entity's uniform
/// scale changes how much ground that same stride covers once drawn.
fn travel_stride(recorded_mps: f32, scale: f32) -> EngineResult<f32> {
    let speed = recorded_mps * scale;
    if speed.is_finite() && speed > 0.0 {
        Ok(speed)
    } else {
        Err(bad("run.travel needs a clip recorded with forward travel"))
    }
}

/// The travel run, relaxed walk, the style's combat clips and backward movement.
fn rig_locos(
    travel: Option<(String, f32)>,
    walk: Option<String>,
    ready: &[String],
    fwalk: &[String],
    frun: &[String],
    walk_back: &[String],
    run_back: &[String],
    mps: &dyn Fn(&str, f32) -> f32,
    first: &dyn Fn(&[String]) -> Option<String>,
) -> Vec<Loco> {
    let calm = first(ready).map(|_| false);
    let mut locos = vec![];
    if let Some((clip, mps)) = travel {
        locos.push(Loco { state: "run", clip, mps, fight: calm, back: false, run: true });
    }
    let mut add = |state: &'static str,
                   clip: Option<String>,
                   fallback_mps: f32,
                   fight: Option<bool>,
                   back: bool,
                   run: bool| {
        if let Some(clip) = clip {
            let m = mps(&clip, fallback_mps);
            locos.push(Loco {
                state,
                clip,
                mps: m,
                fight,
                back,
                run,
            });
        }
    };
    add("walk", walk, 1.4, calm, false, false);
    if calm.is_some() {
        add("fwalk", first(fwalk), 1.4, Some(true), false, false);
        add("frun", first(frun), 3.6, Some(true), false, true);
    }
    add("walk_back", first(walk_back), 1.3, None, true, false);
    add("run_back", first(run_back), 3.0, None, true, true);
    locos
}

/// A creature that dies in one clip, whatever struck it.
pub(crate) fn one_death(clips: &crate::encounters::CreatureClips) -> Vec<(Vec3, String)> {
    vec![(Vec3::NEG_Z, clips.death.clone())]
}

/// Works out how a creature falls when it is struck dead from ahead, from
/// behind and from either side, and adds the clips.
pub(crate) fn falls(model: &mut AnimatedModel, rig: &LifeRig, stand: &str) -> EngineResult<Vec<(Vec3, String)>> {
    [
        (Vec3::NEG_Z, "falls back"),
        (Vec3::Z, "falls forward"),
        (Vec3::X, "falls to its left"),
        (Vec3::NEG_X, "falls to its right"),
    ]
    .into_iter()
    .map(|(blow, name)| {
        let clip = engine::anim_fall::fall(model, rig, name, stand, blow)?;
        model.clips.push(clip);
        Ok((blow, name.to_owned()))
    })
    .collect()
}

/// What `death_states` hands on to the rest of the setup.
struct DeathStates {
    has_death: bool,
    g: AnimGraph,
}

/// Death, and getting up again when the clip is there.
fn death_states(death: &Vec<String>, mut g: AnimGraph, get_up: &Vec<String>, first: &dyn Fn(&[String]) -> Option<String>) -> EngineResult<DeathStates> {
    let death_clip = first(&death);
    let has_death = death_clip.is_some();
    if let Some(c) = death_clip {
        g = g.state(AnimState::once("death", c));
        let up = first(&get_up);
        if let Some(u) = &up {
            g = g.state(AnimState::once("get_up", u.clone()).then("idle"));
        }
        g = g
            .transition_any("death", When::flag("dead", true))
            .blend(0.25);
        g = g
            .transition(
                "death",
                if up.is_some() { "get_up" } else { "idle" },
                When::flag("dead", false),
            )
            .blend(0.3);
    }
    Ok(DeathStates { has_death, g })
}

/// What `meditation_states` hands on to the rest of the setup.
struct MeditationStates {
    meditates: bool,
    g: AnimGraph,
}

/// Meditation: down into the kneel while the flag is on, up again when it goes off (an error when the library lacks the clips).
fn meditation_states(sit: &Vec<String>, sit_up: &Vec<String>, library: bool, mut g: AnimGraph, has: &dyn Fn(&str) -> bool, first: &dyn Fn(&[String]) -> Option<String>) -> EngineResult<MeditationStates> {
    // Meditation: from standing into the kneel while the flag is on; getting
    // up when it goes off (moving or casting ends it in the fight).
    let (hold, up) = (first(&sit), first(&sit_up));
    let meditates = hold.is_some() && up.is_some() && has(SIT_DOWN);
    if library && !meditates {
        return Err(EngineError::InvalidValue(format!(
            "the clip library lacks the floor sitting clips (sit, sit.up in data/looks/clips.json): {:?} {:?}",
            sit, sit_up
        )));
    }
    if let (Some(hold), Some(up), true) = (hold, up, meditates) {
        g = g
            // The Mixamo clip takes almost 5 s; sitting and rising should not.
            .state(
                AnimState::once("sit_down", SIT_DOWN)
                    .speed(1.8)
                    .then("meditate"),
            )
            .state(AnimState::looped("meditate", hold))
            .state(AnimState::once("stand_up", up).speed(1.8).then("idle"))
            .transition(
                "idle",
                "sit_down",
                When::all([
                    When::flag("meditate", true),
                    When::below("speed", STAND_MPS),
                ]),
            )
            .blend(0.3)
            .transition("sit_down", "stand_up", When::flag("meditate", false))
            .blend(0.3)
            .transition("meditate", "stand_up", When::flag("meditate", false))
            .blend(0.3);
    }
    Ok(MeditationStates { meditates, g })
}

/// Locomotion from every state but death, then swimming and climbing (each whole, or an error when the library lacks a clip).
fn moving_states(meditates: bool, stand_fight: &Option<String>, locos: &Vec<Loco>, has_death: bool, get_up: &Vec<String>, mut g: AnimGraph, tread: &Vec<String>, swim_on: &Vec<String>, swim_under: &Vec<String>, armed_swims: &[Vec<String>; 3], library: bool, model: &AnimatedModel, mps: &dyn Fn(&str, f32) -> f32, climb_hang: &Vec<String>, climb_up: &Vec<String>, climb_down: &Vec<String>, climb_left: &Vec<String>, climb_right: &Vec<String>, climb_over: &Vec<String>, climb_onto: &Vec<String>, climb_off: &Vec<String>, jumps: &aloft::Jumps, first: &dyn Fn(&[String]) -> Option<String>) -> EngineResult<AnimGraph> {
    // Locomotion from every state but death: standing, then the moving ones.
    let mut from: Vec<String> = vec!["idle".into()];
    if meditates {
        // Moving cuts the kneel short (the fight has ended it already).
        from.extend(["sit_down".into(), "meditate".into(), "stand_up".into()]);
    }
    if stand_fight.is_some() {
        from.push("ready".into());
    }
    from.extend(locos.iter().map(|l| l.state.to_string()));
    if has_death && first(&get_up).is_some() {
        from.push("get_up".into());
    }
    if library {
        // Off the ground from all of these, from a landing and from a wall let go.
        let mut ground = from.clone();
        ground.extend([aloft::LAND, "hang", "climb_up", "climb_down", "climb_left", "climb_right"].map(String::from));
        g = aloft::states(g, jumps, &ground, model)?;
        from.extend([aloft::JUMP, aloft::LEAP, aloft::LAND].map(String::from));
    }
    g = loco_transitions(g, &from, &locos, &stand_fight);
    if library {
        g = aloft::rise(g, stand_fight.is_some());
    }
    // Swimming: from any state but death into the water's own, and back to
    // standing where the bottom comes up (the stand rules above take over).
    let mut every = from.clone();
    let swims = [
        ("tread", first(&tread)),
        ("swim", first(&swim_on)),
        ("dive", first(&swim_under)),
    ];
    if swims.iter().any(|(_, c)| c.is_none()) && library {
        return Err(EngineError::InvalidValue(format!(
            "the clip library lacks a swim clip (swim.tread, swim.forward, swim.under in data/looks/clips.json): {:?}",
            swims.iter().map(|(s, c)| (s, c.is_some())).collect::<Vec<_>>()
        )));
    }
    let armed: Vec<_> = (["armed_tread", "armed_swim", "armed_dive"].into_iter().zip(armed_swims))
        .filter_map(|(state, clips)| Some((state, first(clips)?)))
        .collect();
    g = swim_states(g, &swims, &armed, &from, &mut every, &model, &mps);
    // Climbing: on a wall from any state but death (out of the water too);
    // the pull-up from the wall over the top, or straight onto a box from
    // the ground; standing again when Engine lets go.
    let on_wall = [
        ("hang", first(&climb_hang)),
        ("climb_up", first(&climb_up)),
        ("climb_down", first(&climb_down)),
        ("climb_left", first(&climb_left)),
        ("climb_right", first(&climb_right)),
    ];
    let pulls = [
        ("climb_over", first(&climb_over)),
        ("climb_onto", first(&climb_onto)),
        ("climb_off", first(&climb_off)),
        ("climb_on", first(&[CLIMB_ON.to_string()])),
    ];
    let missing = on_wall.iter().chain(&pulls).any(|(_, c)| c.is_none());
    if missing && library {
        return Err(EngineError::InvalidValue(format!(
            "the clip library lacks a climb clip (climb.* in data/looks/clips.json): {:?}",
            on_wall
                .iter()
                .chain(&pulls)
                .map(|(s, c)| (s, c.is_some()))
                .collect::<Vec<_>>()
        )));
    }
    g = climb_states(g, missing, &on_wall, &pulls, &every, &model, mps);
    Ok(g)
}

/// What `rig_overlays` hands on to the rest of the setup.
struct RigOverlays {
    swings: Vec<String>,
    close_swings: Vec<String>,
    abilities_t: BTreeMap<String, String>,
    flinches: Vec<String>,
    swing_hit_s: Option<f32>,
    shot: Option<crate::ability_pose::ShotClips>,
    g: AnimGraph,
}

/// What a bow class's rig bakes for its shots: the held draw, the loosing
/// and which of its abilities are shots.
struct ShotPlan {
    hold: String,
    release: String,
    shots: std::collections::BTreeSet<String>,
}

fn shot_plan(
    book: &ClipBook,
    style: WeaponStyle,
    close: Option<WeaponStyle>,
    abilities: &[Ability],
    wanted: &mut Vec<String>,
) -> Option<ShotPlan> {
    if style != WeaponStyle::Ranged {
        return None;
    }
    let hold = book.slot(style, "shot.hold")?.pick(0).to_string();
    let release = book.slot(style, "shot.release")?.pick(0).to_string();
    let shots = (abilities.iter())
        .filter(|a| ability_style(style, close, a) == style && crate::fx::is_shot(a, true))
        .map(|a| a.id.clone())
        .collect();
    wanted.extend([hold.clone(), release.clone()]);
    Some(ShotPlan { hold, release, shots })
}

/// The held draw and the loosing as overlays on the upper body, timed by
/// the draw clip of the rig's first shot.
fn shot_overlays(
    plan: ShotPlan,
    mut g: AnimGraph,
    has: &dyn Fn(&str) -> bool,
    model: &AnimatedModel,
    ability_clips: &BTreeMap<String, String>,
) -> (Option<crate::ability_pose::ShotClips>, AnimGraph) {
    if plan.shots.is_empty() || !has(&plan.hold) || !has(&plan.release) {
        return (None, g);
    }
    let draw_s = (plan.shots.iter())
        .find_map(|id| model.find_clip(ability_clips.get(id)?))
        .map_or(0.6, |c| (c.duration * 0.8).clamp(0.2, 1.2));
    g = g.overlay(
        Overlay::new(UPPER, plan.hold.clone(), When::trigger("shot_hold"))
            .play(LayerPlay::once().hold().upper_body().fade_in(0.1).fade_out(0.25))
            .whole_body_below("speed", WHOLE_BODY_MPS),
    );
    g = g.overlay(
        Overlay::new(UPPER, plan.release.clone(), When::trigger("shot_release"))
            .play(LayerPlay::once().upper_body().fade_in(0.05).fade_out(0.25))
            .whole_body_below("speed", WHOLE_BODY_MPS),
    );
    let clips = crate::ability_pose::ShotClips {
        hold: "shot_hold".into(),
        release: "shot_release".into(),
        draw_s,
        shots: plan.shots,
    };
    (Some(clips), g)
}

/// One-shots on layers over the stance: swings and abilities on the upper body, flinches added on top.
#[allow(clippy::too_many_arguments)]
fn rig_overlays(attacks: &Vec<String>, close_attacks: &[String], mut g: AnimGraph, has: &dyn Fn(&str) -> bool, model: &AnimatedModel, ability_clips: &BTreeMap<String, String>, flinch: &Vec<String>, shot_plan: Option<ShotPlan>) -> EngineResult<RigOverlays> {
    // Carried: a blow often cuts the one before it short, from a lunge to a raised arm.
    let upper = |clip: &str, trigger: &str| {
        Overlay::new(UPPER, clip, When::trigger(trigger))
            .play(LayerPlay::once().upper_body().fade_in(0.12).fade_out(0.25).carried())
            .whole_body_below("speed", WHOLE_BODY_MPS)
    };
    let mut swings = vec![];
    for (i, c) in attacks.iter().filter(|c| has(c)).enumerate() {
        let s = format!("swing_{i}");
        g = g.overlay(upper(c, &s));
        swings.push(s);
    }
    if swings.is_empty() && has("sword attack") {
        g = g.overlay(upper("sword attack", "swing_0"));
        swings.push("swing_0".into());
    }
    let swing_hit_s = swings.first().and_then(|s| {
        let clip = if s == "swing_0" && attacks.is_empty() {
            "sword attack".to_string()
        } else {
            attacks[0].clone()
        };
        model
            .find_clip(&clip)
            .map(|c| (c.duration * 0.42).clamp(0.15, 0.6))
    });
    let mut close_swings = vec![];
    for (i, c) in close_attacks.iter().filter(|c| has(c)).enumerate() {
        let s = format!("close_swing_{i}");
        g = g.overlay(upper(c, &s));
        close_swings.push(s);
    }
    let mut abilities_t = BTreeMap::new();
    for (id, c) in ability_clips {
        if has(c) {
            let s = format!("ab_{id}");
            g = g.overlay(upper(c, &s));
            abilities_t.insert(id.clone(), s);
        }
    }
    let mut flinches = vec![];
    for (i, c) in flinch.iter().filter(|c| has(c)).enumerate() {
        let s = format!("flinch_{i}");
        g = g.overlay(
            Overlay::new(FLINCH, c.clone(), When::trigger(s.clone()))
                .play(LayerPlay::once().additive().weight(0.6).fade(0.1)),
        );
        flinches.push(s);
    }
    let (shot, g) = match shot_plan {
        Some(plan) => shot_overlays(plan, g, has, model, ability_clips),
        None => (None, g),
    };
    Ok(RigOverlays { swings, close_swings, abilities_t, flinches, swing_hit_s, shot, g })
}

/// Each ability's clip (by id), added to the clips to bake.
fn ability_clips_of<'a>(
    abilities: &'a [Ability],
    wanted: &mut Vec<String>,
    clips: impl Fn(&'a Ability) -> Option<&'a crate::clips::Clips>,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for a in abilities {
        if let Some(c) = clips(a)
            .map(|c| c.pick(0).to_string())
            .filter(|c| !c.starts_with("pack:"))
        {
            wanted.push(c.clone());
            out.insert(a.id.clone(), c);
        }
    }
    out
}

/// A bow class's swing clips with its close arms (none without them),
/// added to the clips to bake.
fn close_attack_clips(book: &ClipBook, close: Option<WeaponStyle>, wanted: &mut Vec<String>) -> Vec<String> {
    let Some(clips) = close.and_then(|c| book.slot(c, "attack")) else {
        return vec![];
    };
    let v: Vec<String> = clips.all().iter().filter(|c| !c.starts_with("pack:")).take(5).cloned().collect();
    wanted.extend(v.iter().cloned());
    v
}

/// The style an ability's clip comes from: a bow class's close-arms style
/// for its melee strikes on a foe (no range of their own), else its own.
pub fn ability_style(style: WeaponStyle, close: Option<WeaponStyle>, a: &Ability) -> WeaponStyle {
    match close {
        Some(c) if a.range == 0.0 && a.target == solvane_rules::data::TargetKind::Enemy => c,
        _ => style,
    }
}

/// Locomotion: from every state but death into each moving state, and back to standing.
fn loco_transitions(mut g: AnimGraph, from: &[String], locos: &[Loco], stand_fight: &Option<String>) -> AnimGraph {
    for f in from {
        let is_once = matches!(f.as_str(), "get_up" | "sit_down" | "meditate" | "stand_up" | aloft::LAND);
        for l in locos {
            if l.state == f.as_str() {
                continue;
            }
            let mut when = vec![
                When::flag("back", l.back),
                When::flag("swim", false),
                When::flag("hold", false),
                When::flag("air", false),
            ];
            if let Some(fight) = l.fight {
                when.push(When::flag("fight", fight));
            }
            if l.run {
                when.push(When::above("speed", RUN_MPS));
            } else {
                when.push(When::above(
                    "speed",
                    if is_once { CANCEL_MPS } else { STAND_MPS + 0.1 },
                ));
                when.push(When::below("speed", RUN_MPS));
            }
            g = g.transition(f.clone(), l.state, When::all(when)).blend(0.2);
        }
        if !is_once {
            // Standing.
            if stand_fight.is_some() {
                if f != "ready" {
                    g = g
                        .transition(
                            f.clone(),
                            "ready",
                            When::all([
                                When::below("speed", STAND_MPS),
                                When::flag("fight", true),
                                When::flag("swim", false),
                                When::flag("hold", false),
                                When::flag("air", false),
                            ]),
                        )
                        .blend(0.3);
                }
                if f != "idle" {
                    g = g
                        .transition(
                            f.clone(),
                            "idle",
                            When::all([
                                When::below("speed", STAND_MPS),
                                When::flag("fight", false),
                                When::flag("swim", false),
                                When::flag("hold", false),
                                When::flag("air", false),
                            ]),
                        )
                        .blend(0.4);
                }
            } else if f != "idle" {
                g = g
                    .transition(
                        f.clone(),
                        "idle",
                        When::all([
                            When::below("speed", STAND_MPS),
                            When::flag("swim", false),
                            When::flag("hold", false),
                            When::flag("air", false),
                        ]),
                    )
                    .blend(0.25);
            }
        }
    }
    g
}

/// Swimming: the water's states, the ways between them and out, and the stroke sounds, when every clip is there.
fn swim_states(mut g: AnimGraph, swims: &[(&'static str, Option<String>)], armed: &[(&'static str, String)], from: &[String], every: &mut Vec<String>, model: &AnimatedModel, mps: &dyn Fn(&str, f32) -> f32) -> AnimGraph {
    if swims.iter().all(|(_, c)| c.is_some()) {
        let unarmed = swims.iter().map(|(s, c)| (*s, c.clone().expect("checked")));
        // (The strokes of a made clip go as far as those it is made from.)
        let strokes: BTreeMap<&str, f32> = unarmed.clone().map(|(s, c)| (s, mps(&c, 0.6))).collect();
        let swims: Vec<(&str, String)> = unarmed.chain(armed.iter().cloned()).collect();
        let swims = &swims;
        let plain = |state: &'static str| state.strip_prefix("armed_").unwrap_or(state);
        for (state, clip) in swims {
            let looped = AnimState::looped(*state, clip.clone());
            g = g.state(match plain(state) {
                "tread" => looped,
                stroke => looped.match_speed("speed", strokes[stroke]),
            });
        }
        let into = |state: &'static str| -> When {
            let mut when = vec![When::flag("swim", true)];
            match plain(state) {
                "tread" => when.push(When::below("speed", SWIM_MOVE_MPS)),
                stroke => when.extend([When::flag("under", stroke == "dive"), When::above("speed", SWIM_MOVE_MPS)]),
            }
            if !armed.is_empty() {
                when.push(When::flag("fight", state != plain(state)));
            }
            When::all(when)
        };
        let mut all = from.to_vec();
        all.extend(swims.iter().map(|(s, _)| s.to_string()));
        *every = all.clone();
        for f in &all {
            for (to, _) in swims {
                if f != to {
                    g = g.transition(f.clone(), *to, into(to)).blend(0.35);
                }
            }
        }
        for (s, _) in swims {
            g = g
                .transition(*s, "idle", When::flag("swim", false))
                .blend(0.35);
        }
        // A stroke sound twice per loop of the swimming clips.
        for (_, clip) in swims.iter().filter(|(s, _)| plain(s) != "tread") {
            let clip = clip.clone();
            let half = model.find_clip(&clip).map_or(0.6, |c| c.duration * 0.5);
            g = g
                .event(clip.clone(), 0.1, "stroke")
                .event(clip, half + 0.1, "stroke");
        }
    }
    g
}

/// Climbing: the wall's states, the pull-ups and the ways on and off, when every clip is there.
fn climb_states(mut g: AnimGraph, missing: bool, on_wall: &[(&'static str, Option<String>)], pulls: &[(&'static str, Option<String>)], every: &[String], model: &AnimatedModel, mps: &dyn Fn(&str, f32) -> f32) -> AnimGraph {
    if !missing {
        for (state, clip) in on_wall {
            let clip = clip.clone().expect("checked");
            // The hands keep up with the climb: the loop plays as fast as
            // the body moves over the face (its own rise is taken out).
            let state = match *state {
                "hang" => AnimState::looped(*state, clip),
                _ => {
                    let m = mps(&clip, CLIMB_CLIP_MPS);
                    AnimState::looped(*state, clip).match_speed("climb_mps", m)
                }
            };
            g = g.state(state);
        }
        for (state, clip) in pulls {
            let clip = clip.clone().expect("checked");
            let len = model.find_clip(&clip).map_or(MANTLE_S, |c| c.duration);
            let takes = if matches!(*state, "climb_off" | "climb_on") { STEP_S } else { MANTLE_S };
            g = g.state(AnimState::once(*state, clip).speed(len / takes));
        }
        let still = |v: &str| {
            When::all([
                When::below(v, CLIMB_MOVE_MPS),
                When::above(v, -CLIMB_MOVE_MPS),
            ])
        };
        let into = |state: &str| -> When {
            let on = When::flag("climb", true);
            match state {
                "climb_up" => When::all([on, When::above("climb_up", CLIMB_MOVE_MPS)]),
                "climb_down" => When::all([on, When::below("climb_up", -CLIMB_MOVE_MPS)]),
                "climb_right" => When::all([
                    on,
                    still("climb_up"),
                    When::above("climb_side", CLIMB_MOVE_MPS),
                ]),
                "climb_left" => When::all([
                    on,
                    still("climb_up"),
                    When::below("climb_side", -CLIMB_MOVE_MPS),
                ]),
                _ => When::all([on, still("climb_up"), still("climb_side")]),
            }
        };
        let walls: Vec<String> = on_wall.iter().map(|(s, _)| s.to_string()).collect();
        let mut sources = every.to_vec();
        sources.extend(walls.iter().cloned());
        for f in &sources {
            for (to, _) in on_wall {
                if f != to {
                    g = g.transition(f.clone(), *to, into(to)).blend(0.25);
                }
            }
        }
        for f in &walls {
            g = g
                .transition(f.clone(), "climb_over", When::flag("mantle", true))
                .blend(0.2);
        }
        // On and off a ladder at its top, and on from there with the climb.
        for (state, flag) in [("climb_off", "ladder_off"), ("climb_on", "ladder_on")] {
            for f in &sources {
                g = g.transition(f.clone(), state, When::flag(flag, true)).blend(0.25);
            }
            for (to, _) in on_wall {
                g = g.transition(state, *to, into(to)).blend(0.25);
            }
        }
        for f in every {
            g = g
                .transition(f.clone(), "climb_onto", When::flag("mantle", true))
                .blend(0.2);
        }
        for s in walls
            .iter()
            .map(String::as_str)
            .chain(["climb_over", "climb_onto", "climb_off", "climb_on"])
        {
            g = g
                .transition(s, "idle", When::flag("hold", false))
                .blend(0.3);
        }
    }
    g
}

/// A body in deep water, for its clips: afloat, and the head under.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Afloat {
    pub swimming: bool,
    pub under: bool,
}

/// A body on a wall, for its clips: holding on or pulling up, and how fast
/// it climbs up (m/s, down below 0) and to its right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OnWall {
    pub climbing: bool,
    pub mantling: bool,
    pub up_mps: f32,
    pub right_mps: f32,
    /// Stepping off the top of a ladder or onto it (`mantling` too).
    pub step: Option<LadderStep>,
}

impl OnWall {
    /// From Engine's character state.
    pub fn of(s: &engine::physics::CharacterState) -> OnWall {
        // Facing the wall (-normal), its right is up x normal.
        let right = Vec3::Y.cross(s.wall_normal);
        OnWall {
            climbing: s.climbing,
            mantling: s.mantling,
            up_mps: s.velocity.y,
            right_mps: s.velocity.dot(right),
            step: None,
        }
    }

    /// The same body on a ladder's `step`.
    pub fn stepping(self, step: Option<LadderStep>) -> OnWall {
        OnWall { step, ..self }
    }
}

/// Seconds a pull-up onto a ledge takes (the player's `Climb::mantle_s`;
/// the pull-up clips are played to fit it).
pub const MANTLE_S: f32 = 1.5;
/// On a wall and slower than this (m/s) up and along, the body hangs.
const CLIMB_MOVE_MPS: f32 = 0.15;
/// A climbing clip's pace over the face when the library does not say (m/s).
const CLIMB_CLIP_MPS: f32 = 0.6;

impl PlayerRig {
    pub fn wardrobe(&self) -> Option<crate::outfit::Wardrobe> {
        self.garments
            .as_ref()
            .map(|dir| crate::outfit::Wardrobe::fitted(dir, self.model.clone(), self.fit, self.of).strained_by(self.strains.clone()))
    }

    pub fn graph(&self) -> AnimGraph {
        self.graph.clone()
    }

    /// Sets the graph's inputs for this frame.
    #[allow(clippy::too_many_arguments)]
    pub fn drive(
        &self,
        world: &mut World,
        body: EntityId,
        speed: f32,
        back: bool,
        fight: bool,
        dead: bool,
        water: Afloat,
        wall: OnWall,
        air: aloft::Aloft,
        meditating: bool,
    ) -> EngineResult<()> {
        let held = water.swimming || wall.climbing || wall.mantling;
        let air = aloft::Aloft { off_ground: air.off_ground && !held, ..air };
        // (Off the ground a swing takes the arms alone: its footwork needs a floor.)
        let speed = if air.off_ground { speed.max(WHOLE_BODY_MPS + 0.1) } else { speed };
        world.set_anim_value(body, "speed", speed)?;
        world.set_anim_flag(body, "back", back)?;
        let _ = world.set_anim_flag(body, "swim", water.swimming);
        let _ = world.set_anim_flag(body, "under", water.under);
        let _ = world.set_anim_flag(body, "climb", wall.climbing);
        let _ = world.set_anim_flag(body, "mantle", wall.mantling && wall.step.is_none());
        let _ = world.set_anim_flag(body, "ladder_off", wall.step == Some(LadderStep::Off));
        let _ = world.set_anim_flag(body, "ladder_on", wall.step == Some(LadderStep::On));
        let _ = world.set_anim_flag(body, "hold", wall.climbing || wall.mantling);
        let _ = world.set_anim_value(body, "climb_up", wall.up_mps);
        let _ = world.set_anim_value(body, "climb_side", wall.right_mps);
        let _ = world.set_anim_value(body, "climb_mps", wall.up_mps.hypot(wall.right_mps));
        aloft::drive(world, body, air);
        // The flags exist only when their states do.
        let _ = world.set_anim_flag(body, "fight", fight);
        let _ = world.set_anim_flag(body, "meditate", meditating);
        if self.has_death {
            world.set_anim_flag(body, "dead", dead)?;
        }
        if dead {
            // A swing or flinch in flight must not play over the fall.
            world.stop_layer(body, UPPER, 0.15)?;
            world.stop_layer(body, FLINCH, 0.15)?;
        }
        Ok(())
    }
}

/// Multiplies every vertex colour of `model` (which multiplies its texture)
/// by sRGB colour `tint`: one coat darker or redder for the whole model.
pub(crate) fn darken(model: &mut AnimatedModel, tint: [u8; 3]) {
    let k = Vec3::from(engine::srgb::Srgb(tint).linear());
    for m in &mut model.meshes {
        if m.colors.len() < m.positions.len() {
            m.colors.resize(m.positions.len(), engine::glam::Vec4::ONE);
        }
        for c in &mut m.colors {
            *c = (c.truncate() * k).extend(c.w);
        }
    }
    model.pack();
}

/// Blend the coat with the same weights that deform its skin, including
/// the folds at a wing root. Preserve the texture, vertex markings and alpha.
fn coat(model: &mut AnimatedModel, detail: &crate::encounters::RigDetail) {
    if detail.colors.is_empty() {
        return;
    }
    let palette: Vec<Vec3> = model.skeleton.joint_names.iter().map(|name| {
        detail.colors.get(name).map_or(Vec3::ONE, |&c| Vec3::from(engine::srgb::Srgb(c).linear()))
    }).collect();
    for m in &mut model.meshes {
        m.colors.resize(m.positions.len(), engine::glam::Vec4::ONE);
        for ((c, joints), weights) in m.colors.iter_mut().zip(m.joints.iter()).zip(m.weights.iter()) {
            let mut k = Vec3::ONE;
            for (&j, &w) in joints.iter().zip(weights) {
                if w > 0. { k += w * (palette[j as usize] - Vec3::ONE); }
            }
            *c = (c.truncate() * k).extend(c.w);
        }
    }
    model.pack();
}

/// One creature model, loaded once and shared by every mob that wears it.
#[derive(engine_shelf::Keep)]
pub struct CreatureModel {
    pub model: Arc<AnimatedModel>,
    pub walk_mps: f32,
    pub run_mps: f32,
    pub scale: f32,
    /// Seconds from the start of the attack clip to the blow.
    pub hit_s: f32,
    /// Head height (for labels and effects), metres.
    pub height_m: f32,
    /// How far its body reaches from its middle over the ground, without
    /// arms, wings and tail (metres).
    pub girth_m: f32,
    /// Its clips for camp life (`creatures.json` model `life`), by act.
    pub life: Vec<(LifeAct, String)>,
    /// Its clip names (`creatures.json` model `clips`, else the file's).
    pub clips: crate::encounters::CreatureClips,
    /// Weight, breath and follow-through over its clips, read from its body.
    /// People have none: their clips are filmed.
    pub lively: Option<Liveliness>,
    /// Its legs and its back, for standing on the ground as it is.
    pub rig: Arc<LifeRig>,
    /// How it stands at peace and in a fight.
    pub stands: Stands,
    /// How it swims.
    pub swims: swims::Swims,
    /// How it climbs a ladder.
    pub climbs: climbs::Climbs,
    /// The clips it strikes with, one of them each time.
    pub blows: Vec<String>,
    /// The clips it dies in, by where the last blow drives it.
    pub deaths: Vec<(Vec3, String)>,
    /// How it takes a weapon of the game in hand, or none, in place of the
    /// one its model came with. For creatures whose moves are shared.
    pub hands: Option<arms::Hands>,
}

impl CreatureModel {
    /// Seconds until it lies still, however it falls.
    pub fn death_s(&self) -> f32 {
        let clips = self.deaths.iter().filter_map(|(_, c)| self.model.find_clip(c));
        clips.map(|c| c.duration).fold(0.0, f32::max)
    }
}

/// Every creature model the camps need, by model id.
pub struct CreatureModels {
    pub models: BTreeMap<String, CreatureModel>,
    pub looks: CreatureLooks,
}

impl CreatureModels {
    /// How high such a creature stands (m), if it has a body of its own.
    pub fn height_of(&self, creature: &str) -> Option<f32> {
        let model = self.looks.model_for(creature, 0).ok()?;
        self.models.get(model).map(|m| m.height_m)
    }

    /// Loads the models `looks` names for `creatures` from `dir`
    /// (game/assets/creatures), or from `licensed` (the repository's
    /// `assets/`) for a model that names its `file` there.
    pub fn load(
        dir: &Path,
        licensed: &Path,
        looks: CreatureLooks,
        creatures: &[String],
    ) -> EngineResult<Self> {
        // Every model once, in the order the creatures name them.
        let mut ids: Vec<&String> = Vec::new();
        for c in creatures {
            for id in looks.models_of(c).map_err(bad)? {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        // Read and parsed on several threads (one by one it took 9 s on the
        // laptop, before the world shows).
        let load = |id: &String| Self::load_one(dir, licensed, &looks, id);
        let workers = std::thread::available_parallelism()
            .map_or(4, |n| n.get())
            .clamp(1, 8)
            .min(ids.len().max(1));
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut loaded: Vec<Option<EngineResult<CreatureModel>>> =
            (0..ids.len()).map(|_| None).collect();
        std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..workers)
                .map(|_| {
                    scope.spawn(|| {
                        let mut done = Vec::new();
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(id) = ids.get(i) else { break };
                            done.push((i, load(id)));
                        }
                        done
                    })
                })
                .collect();
            for job in jobs {
                let done = job
                    .join()
                    .map_err(|_| bad("a creature model thread panicked"))?;
                for (i, m) in done {
                    loaded[i] = Some(m);
                }
            }
            Ok::<(), engine::EngineError>(())
        })?;
        let mut models = BTreeMap::new();
        for (id, model) in ids.into_iter().zip(loaded) {
            let model = model.ok_or_else(|| bad(format!("creature model {id} not loaded")))??;
            models.insert(id.clone(),model);
        }
        Ok(CreatureModels { models, looks })
    }

    /// The same rig, tint and clip checks for pinned and streamed models.
    pub(crate) fn load_one(dir: &Path, licensed: &Path, looks: &CreatureLooks, id: &str) -> EngineResult<CreatureModel> {
        let ml = &looks.models[id];
        let path = ml.path(id, dir, licensed);
        let root = if ml.file.is_some() { licensed } else { dir };
        let mut model = crate::character::load_model(&path, root)?;
        if let Some(detail) = looks.detail(id) {
            coat(&mut model, detail);
        }
        if let Some(t) = ml.tint {
            darken(&mut model, t);
        }
        let empty = ml.shares_blows().then(|| arms::disarmed(&model)).flatten();
        let mut cm = Self::moving(licensed, looks, id, model)?;
        if let Some((grip, bare)) = empty {
            let mut armed = (*cm.model).clone();
            arms::disarm(&mut armed);
            cm.hands = Some(arms::Hands {
                grip,
                size: cm.height_m / cm.scale / arms::MAN_M,
                armed: Arc::new(armed),
                bare: Box::new(Self::moving(licensed, looks, id, bare)?),
            });
        }
        Ok(cm)
    }

    /// `model` with its clips checked, and with the moves its kind of body shares.
    fn moving(licensed: &Path, looks: &CreatureLooks, id: &str, mut model: AnimatedModel) -> EngineResult<CreatureModel> {
        let ml = &looks.models[id];
        let mut clips = ml.clips.clone().unwrap_or_else(|| looks.clips.clone());
        for name in [
            &clips.idle,
            &clips.walk,
            &clips.run,
            &clips.attack,
            &clips.death,
        ]
        .into_iter()
        .chain(ml.awakening.iter().flat_map(|a| [&a.perch, &a.wake]))
        .chain(ml.casting.iter().flat_map(|c| [&c.hold, &c.release]))
        .chain(&ml.aloft)
        .chain(ml.swim.iter().flat_map(|s| [&s.tread, &s.stroke]))
        {
            if model.find_clip(name).is_none() {
                return Err(bad(format!("creature model {id} has no clip {name}")));
            }
        }
        if let Some(a) = &ml.awakening {
            for wing in a.wings.iter().flatten() {
                if !model.skeleton.joint_names.contains(wing) {
                    return Err(bad(format!("creature model {id} has no joint {wing}")));
                }
            }
        }
        // A life clip the file names must be in the model.
        for (act, clip) in &ml.life {
            if model.find_clip(clip).is_none() {
                return Err(bad(format!(
                    "creature model {id} has no clip {clip} (its {} in looks/creatures.json)",
                    act.id()
                )));
            }
        }
        let mut hit_s = model
            .find_clip(&clips.attack)
            .map_or(0.4, |c| c.duration * ml.hit_at.unwrap_or(looks.hit_at));
        let height_m = ml.height_m.unwrap_or_else(|| model_height(&model)) * ml.scale;
        let lively = Liveliness::of(&model);
        let girth_m = girth(&model, lively.rig.plan(), height_m);
        let of_its_own = |e| bad(format!("creature model {id}: {e}"));
        let (mut blows, mut deaths) = (vec![clips.attack.clone()], one_death(&clips));
        let (mut stands, mut walk_mps, mut run_mps) = (Stands::default(), ml.walk_mps, ml.run_mps);
        if ml.shares_blows() {
            let book = blows::BlowBook::of(licensed)?;
            let paces;
            (stands, paces) = book
                .carry(&mut model, &lively.rig, &mut clips, height_m)
                .map_err(of_its_own)?;
            if let Some(p) = paces {
                (walk_mps, run_mps) = (p.walk, p.run);
            }
            // A blow starts and ends in the stand it fights from.
            let guard = stands.guard.as_ref().unwrap_or(&clips.idle);
            hit_s *= blows::weight(height_m);
            blows = book
                .teach(&mut model, &lively.rig, guard, hit_s, &ml.moves)
                .map_err(of_its_own)?;
            // A slime has nothing to fall: it goes flat in its own clip.
            if lively.rig.plan() != BodyPlan::Blob {
                deaths = falls(&mut model, &lively.rig, &clips.idle).map_err(of_its_own)?;
                gets_up::teach(&mut model, &lively.rig, &deaths, &clips.idle, height_m / ml.scale);
            }
        }
        let swims = match &ml.swim {
            Some(own) => swims::Swims::with(own.clone()),
            None if ml.shares_blows() && lively.rig.plan() == BodyPlan::Biped && lively.rig.armed() => {
                let book = blows::BlowBook::of(licensed)?;
                book.swim(&mut model, &lively.rig, &clips.idle, height_m / ml.scale).map_err(of_its_own)?
            }
            None => swims::Swims::paddling(&clips.walk, run_mps),
        };
        let climbs = match lively.rig.plan() {
            BodyPlan::Biped if ml.shares_blows() && lively.rig.armed() => {
                let book = blows::BlowBook::of(licensed)?;
                climbs::Climbs::HandOverHand(book.climb(&mut model, &lively.rig, &clips.idle).map_err(of_its_own)?)
            }
            BodyPlan::Beast | BodyPlan::Crawler => climbs::Climbs::OnAllFours,
            _ => climbs::Climbs::Upright,
        };
        let round: Vec<&String> = [&swims.clips.tread, &swims.clips.stroke, &clips.idle, &clips.walk, &clips.run].into_iter().chain(climbs.clips()).chain(&stands.guard).chain(&ml.aloft)
            .chain(ml.casting.iter().map(|c| &c.hold)).chain(ml.life.values()).collect();
        for clip in model.clips.iter().map(|c| c.name.clone()).collect::<Vec<_>>() {
            model.smooth_clip(&clip, round.contains(&&clip))?;
        }
        Ok(CreatureModel {
            rig: lively.rig.clone(),
            lively: Some(lively),
            stands,
            swims,
            climbs,
            blows,
            deaths,
            model: Arc::new(model),
            walk_mps,
            run_mps,
            scale: ml.scale,
            hit_s,
            height_m,
            girth_m,
            life: ml.life.iter().map(|(a, c)| (*a, c.clone())).collect(),
            clips,
            hands: None,
        })
    }

    /// The graph for a creature: idle, guard (its stand while the flag
    /// "fighting" is set), walk, run, attack (trigger), death (flag), and a state per camp-life act its model has a clip for
    /// (named as the act, entered while the flag of that name is set and it
    /// stands still; see [`CreatureModels::show_act`]).
    pub fn graph(&self, model: &str) -> AnimGraph {
        self.graph_with(model, false)
    }

    /// [`CreatureModels::graph`]; `bare`: for one that came without a weapon
    /// ([`arms::Hands`]).
    pub fn graph_with(&self, model: &str, bare: bool) -> AnimGraph {
        let m = &self.models[model];
        let m = m.hands.as_ref().filter(|_| bare).map_or(m, |h| &h.bare);
        let c = &m.clips;
        let mut g = m
            .stands
            .install(AnimGraph::new("idle"), &m.model, &c.idle)
            .state(AnimState::looped("walk", c.walk.clone()).match_speed("speed", m.walk_mps))
            .state(AnimState::looped("run", c.run.clone()).match_speed("speed", m.run_mps))
            .state(AnimState::once("attack", m.blows[0].clone()).or(&m.blows[1..]).then("idle"))
            .state(AnimState::struck("death", m.deaths.iter().cloned()).lifeless())
            .transition_any("death", When::flag("dead", true))
            .blend(0.2)
            .transition_any("attack", When::trigger("attack"))
            .blend(0.1);
        g = gets_up::install(g, &m.model);
        let acts = m.life.iter().map(|(a, _)| a.id());
        g = m
            .swims
            .install(g, ["idle", "guard", "walk", "run"].into_iter().chain(acts), true)
            .transition("attack", "guard", When::all([When::Finished, When::flag("fighting", true)]))
            .blend(0.15);
        g = m.climbs.install(g, ["idle", "guard", "walk", "run", "attack"]);
        // Into an act from anywhere (also from another act: sitting to
        // talking without standing up), out of it to idle when it ends.
        for (act, clip) in &m.life {
            let name = act.id();
            g = g
                .state(AnimState::looped(name, clip.clone()))
                .transition_any(
                    name,
                    When::all([When::flag(name, true), When::below("speed", STAND_MPS)]),
                )
                .blend(0.45);
        }
        for (act, _) in &m.life {
            g = g
                .transition(act.id(), "idle", When::flag(act.id(), false))
                .blend(0.4);
        }
        let life: Vec<&'static str> = m.life.iter().map(|(a, _)| a.id()).collect();
        let run_at = (m.walk_mps + m.run_mps) * 0.5;
        let awakening = self.looks.models[model].awakening.as_ref();
        for from in ["idle", "guard", "walk", "run", "attack"]
            .into_iter()
            .chain(life)
            .chain(awakening.map(|_| "wake"))
        {
            let moving = if from == "attack" {
                CANCEL_MPS * 1.5
            } else {
                STAND_MPS + 0.1
            };
            if from != "walk" {
                g = g
                    .transition(
                        from,
                        "walk",
                        When::all([When::above("speed", moving), When::below("speed", run_at)]),
                    )
                    .blend(0.2);
            }
            if from != "run" {
                g = g
                    .transition(from, "run", When::above("speed", run_at.max(moving)))
                    .blend(0.2);
            }
            if from == "walk" || from == "run" {
                g = g
                    .transition(
                        from,
                        "guard",
                        When::all([When::below("speed", STAND_MPS), When::flag("fighting", true)]),
                    )
                    .blend(0.25)
                    .transition(from, "idle", When::below("speed", STAND_MPS))
                    .blend(0.25);
            }
        }
        if let Some(a) = awakening {
            g = a.install(g);
        }
        g.life = m.lively.clone();
        moves::install(&self.looks.models[model], g)
    }

    /// Shows what a mob is doing in its camp: sets the flag of its act
    /// (and clears the others), which the graph of [`CreatureModels::graph`]
    /// turns into the clip.
    pub fn show_act(
        &self,
        world: &mut World,
        entity: EntityId,
        model: &str,
        act: LifeAct,
    ) -> EngineResult<()> {
        for (a, _) in &self.models[model].life {
            world.set_anim_flag(entity, a.id(), *a == act)?;
        }
        Ok(())
    }

    /// A beast without a clip for eating tears at what lies before it: a bite every now and then,
    /// not all of them (`who`) at once.
    pub fn show_bites(&self, world: &mut World, entity: EntityId, model: &str, act: LifeAct, who: usize, frame: &Frame) -> EngineResult<()> {
        let clip = self.models[model].life.iter().any(|(a, _)| *a == LifeAct::Eat);
        if act == LifeAct::Eat && !clip && (frame.time + who as f32 * 0.7) % BITE_EVERY_S < frame.dt {
            world.anim_trigger(entity, "attack")?;
        }
        Ok(())
    }
}

/// How tall a model stands in its bind pose, from its bounds (metres).
fn model_height(model: &AnimatedModel) -> f32 {
    model_extent(model).0
}

/// A model's bind pose bounds: how tall it stands and half its longer
/// side on the ground (metres). For clicking it and for what rises over
/// its head.
pub fn model_extent(model: &AnimatedModel) -> (f32, f32) {
    let (lo, hi) = model
        .meshes
        .iter()
        .flat_map(|m| m.positions.iter())
        .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
    if lo.x > hi.x {
        return (0.5, 0.25);
    }
    let d = hi - lo;
    (d.y.max(0.5), (d.x.max(d.z) * 0.5).max(0.1))
}

/// How far a body `height_m` tall reaches from its middle over the ground
/// (metres). A model's bounds hold spread arms, wings and a tail, so it goes
/// by how deep most of its skin lies, front to back, and never makes a rat
/// as broad as its tail is long.
fn girth(model: &AnimatedModel, plan: BodyPlan, height_m: f32) -> f32 {
    let most = |of: fn(&Vec3) -> f32| {
        let mut at: Vec<f32> = model.meshes.iter().flat_map(|m| m.positions.iter()).map(of).collect();
        let k = at.len() * 4 / 5;
        (k < at.len()).then(|| *at.select_nth_unstable_by(k, f32::total_cmp).1)
    };
    let (Some(deep), Some(wide)) = (most(|p| p.z.abs()), most(|p| p.x.abs())) else {
        return crate::host::host_room::PERSON_M;
    };
    // A licensed animal's mesh is in units of its own: its height tells the scale.
    let deep = deep.min(3.0 * wide) / model_height(model) * height_m;
    let upright = !matches!(plan, BodyPlan::Beast | BodyPlan::Crawler);
    deep.max(if upright { 0.25 * height_m } else { 0.0 }).clamp(0.25, 3.0)
}

/// How a mob's rank shows on its name (`ui.json` `rank_names`): the colour
/// stays its level ([`Con`]), the letters carry the rank.
pub fn rank_look(rules: &solvane_rules::Rules, rank: solvane_rules::data::Rank) -> NameLook {
    let r = rules.ui.rank_names.of(rank);
    let look = NameLook::PLAIN.scale(r.scale).bold(r.bold).italic(r.italic);
    match r.edge {
        Some(edge) => look.edge(edge.into(), r.edge_width).glow(r.glow),
        None => look,
    }
}

/// A mob's nameplate: its level as the colour ([`Con`]), its rank as the
/// look of the letters, over a body `height_m` tall.
pub fn mob_label(
    rules: &solvane_rules::Rules,
    m: &crate::host::Mob,
    con: Con,
    height_m: f32,
) -> Label {
    Label::new(m.name.clone())
        .size(14.0)
        .color(con.color())
        .look(rank_look(rules, m.rank))
        .above(height_m + 0.35)
        .max_distance(45.0)
}

/// The same combat comparison drives world labels, target HUD and map peril.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Con {
    Grey,
    Green,
    LightBlue,
    DarkBlue,
    White,
    Yellow,
    Orange,
    Red,
    /// A town guard at peace with the observer: a name like the townsfolk's,
    /// not the red of a foe far above a newcomer.
    Watch,
}

impl Con {
    /// How `unit` reads to player `who` of level `observer`.
    pub fn seen(
        host: &crate::host::Host,
        who: crate::intent::PlayerId,
        observer: u32,
        unit: solvane_rules::UnitId,
    ) -> Self {
        if host.keeps_watch_for(unit, who) {
            return Self::Watch;
        }
        Self::between(host.rules(), observer, host.fight().unit(unit).sheet().level)
    }

    pub fn between(rules: &solvane_rules::Rules, observer: u32, target: u32) -> Self {
        Self::from_row(rules.delta_row(target as i32 - observer as i32))
    }

    pub(crate) fn from_row(row: &solvane_rules::data::DeltaRow) -> Self {
        match row.con.as_str() {
            "grey" => Self::Grey,
            "green" => Self::Green,
            "light_blue" => Self::LightBlue,
            "dark_blue" | "blue" => Self::DarkBlue,
            "yellow" => Self::Yellow,
            "orange" => Self::Orange,
            "red" => Self::Red,
            _ => Self::White,
        }
    }

    pub fn srgb(self) -> [u8; 3] {
        match self {
            Self::Grey => [164, 170, 179],
            Self::Green => [72, 228, 99],
            Self::LightBlue => [91, 225, 255],
            Self::DarkBlue => [83, 132, 255],
            Self::White => [255, 255, 255],
            Self::Yellow => [255, 230, 57],
            Self::Orange => [255, 144, 45],
            Self::Red => [255, 68, 61],
            Self::Watch => [240, 222, 180],
        }
    }

    pub fn color(self) -> Color {
        let [r, g, b] = self.srgb();
        rgb(r, g, b)
    }
}

/// Who looks at whom: every living fighter with a living target turns its
/// head (and a little of its upper spine) toward the target's face, within
/// what a neck can turn (Engine look-at, after clips, layers and foot IK);
/// without one toward what caught its eye (`glance`), or the gaze eases back to the clip. Bodies whose skeleton has
/// no head joint are remembered in `headless` and left alone after the
/// first try. Returns how many are looking at someone.
pub fn look_at_targets(
    world: &mut World,
    fight: &solvane_rules::fight::Fight,
    bodies: &crate::fx::Bodies,
    headless: &mut std::collections::BTreeSet<EntityId>,
    glance: impl Fn(solvane_rules::UnitId) -> Option<Vec3>,
) -> usize {
    let mut looking = 0;
    for (u, b) in &bodies.units {
        if headless.contains(&b.entity) {
            continue;
        }
        let face = (b.alive)
            .then(|| fight.unit(*u).target())
            .flatten()
            .and_then(|t| bodies.get(t))
            .filter(|t| t.alive && t.entity != b.entity)
            .and_then(|t| {
                let feet = world.world_transform(t.entity).ok()?.w_axis.truncate();
                Some(feet + Vec3::Y * t.height_m * 0.9)
            })
            .or_else(|| glance(*u).filter(|_| b.alive));
        let look = face.map(|p| LookAt::at(p).response(5.0));
        if world.set_look_at(b.entity, look).is_err() {
            headless.insert(b.entity);
        } else if look.is_some() {
            looking += 1;
        }
    }
    looking
}

/// New mob bodies a frame of play may make. A camp that wakes brings eight
/// mobs at once, and a body costs one to two milliseconds to make (its
/// model, its clip rules, what it holds) and brings its maps and materials
/// to the renderer: all eight in one frame was a frame of 35 to 40 ms, two
/// a frame still gave two or three frames of 25 to 30 ms. One a frame
/// spreads the camp over eight frames; the others stand unseen that much
/// longer (a twentieth of a second at 150 frames a second).
pub const MOB_BODIES_PER_FRAME: u32 = 1;

/// One frame's count of new mob bodies ([`MOB_BODIES_PER_FRAME`]).
pub struct NewBodies {
    made: u32,
    limit: u32,
}

impl NewBodies {
    /// `all_at_once` for a verify run, which makes every body in the frame
    /// its mob appears (the same frames every time).
    pub fn for_frame(all_at_once: bool) -> Self {
        Self {
            made: 0,
            limit: if all_at_once { u32::MAX } else { MOB_BODIES_PER_FRAME },
        }
    }

    /// Whether another body may be made this frame (a frame that runs late
    /// makes none); counts it if so.
    pub fn admit(&mut self, world: &mut World) -> bool {
        let admitted = self.made < self.limit && world.spare_ms("mob bodies") > 0.0;
        self.made += u32::from(admitted);
        admitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_waking_camp_gets_its_bodies_over_several_frames() {
        let mut world = World::new();
        let mut waiting = 8;
        let mut frames = 0;
        while waiting > 0 {
            let mut frame = NewBodies::for_frame(false);
            let made = (0..waiting).filter(|_| frame.admit(&mut world)).count();
            assert!((1..=MOB_BODIES_PER_FRAME as usize).contains(&made));
            waiting -= made;
            frames += 1;
        }
        assert_eq!(frames, 8usize.div_ceil(MOB_BODIES_PER_FRAME as usize));
        // A verify run makes them all in one frame.
        let mut frame = NewBodies::for_frame(true);
        assert!((0..8).all(|_| frame.admit(&mut world)));
    }

    #[test]
    fn short_and_tall_runners_cover_the_same_ground() {
        for mps in [2.15, 2.4, 4.32, 7.29] {
            let mut loco = Loco {
                state: "run", clip: "example".into(), mps,
                fight: Some(false), back: false, run: true,
            };
            let state = loco.animation();
            let (_, reference) = state.match_speed.unwrap();
            for speed in [RUN_MPS + 0.01, 5.0] {
                let rate = state.speed * (speed / reference).clamp(0.5, 2.0);
                assert!((rate * mps - speed).abs() < 0.001);
            }
            loco.state = "frun";
            let combat = loco.animation();
            assert_eq!(combat.speed, 1.0);
            assert_eq!(combat.match_speed.unwrap().1, mps);
        }
    }

    #[test]
    fn travel_run_uses_the_scaled_stride_and_its_own_contacts() {
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let style = WeaponStyle::OneHandShield;
        let run = book.slot(style, "run.travel").unwrap().pick(0);
        assert_ne!(run, book.slot(style, "run.forward").unwrap().pick(0));
        assert_eq!(travel_stride(4.0, 0.75).unwrap(), 3.0);
        assert_eq!(travel_stride(4.0, 1.25).unwrap(), 5.0);
        assert!(travel_stride(0.0, 1.0).is_err());
        let at = book.footfalls(run, 0.8, || panic!("travel contacts should be authored"));
        assert!((at[1] - at[0] - 0.4).abs() < 0.001);
        assert_eq!(book.footfalls("walk", 1.0, || vec![0.1, 0.6]), [0.1, 0.6]);
    }

    #[test]
    #[ignore = "slow: retarget the travel run onto every player skeleton"]
    fn travel_run_lands_on_alternating_feet_without_bounding() {
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let run = book.shared["run.travel"].pick(0);
        let source = crate::cliplib::open(&clip_pack(root)).unwrap();
        let mut lib = ClipLibraryClips::load(source, crate::cliplib::INDEX).unwrap();
        for (id, base) in crate::character::Base::all(root).unwrap() {
            let mut model = base.crowd_model().unwrap();
            let speeds = clipbake::add_library_clips(&mut model, &mut lib, &[run], 30.).unwrap();
            let speed = speeds[0].1;
            assert!(speed > 0.3);
            let ci = model.clips.iter().position(|c| c.name == run).unwrap();
            let duration = model.clips[ci].duration;
            let [hips, left, right] = ["pelvis", "foot_l", "foot_r"]
                .map(|name| model.skeleton.joint_index(name).unwrap());
            let pose = |time| {
                let mut global = Vec::new();
                engine::anim::write_joint_matrices(
                    &model, ci, time, &mut Vec::new(), &mut global, &mut Vec::new(),
                );
                global
            };
            let h = base.height_m();
            let heights = (0..40).map(|i| pose(duration * i as f32 / 40.)[hips].w_axis.y);
            let bounce = heights.clone().fold(f32::MIN, f32::max) - heights.fold(f32::MAX, f32::min);
            eprintln!("{id}: {speed:.2} m/s, hip travel {:.1} cm", bounce * 100.);
            assert!(bounce < h * 0.08, "{id} rises {bounce} m");
            let at = book.footfalls(run, duration, || model.footfalls(run));
            for (time, foot, other) in [(at[0], left, right), (at[1], right, left)] {
                let joints = pose(time);
                let ankle = joints[foot].w_axis.y;
                assert!(ankle < 0.08 * h && ankle < joints[other].w_axis.y,
                    "{id}: foot at {ankle} m at {time} s");
            }
        }
    }

    #[test]
    #[ignore = "slow: loads the player's MetaHuman and bakes its clips"]
    fn every_walk_and_run_steps_once_per_foot_each_loop() {
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        for style in [
            WeaponStyle::OneHand,
            WeaponStyle::OneHandShield,
            WeaponStyle::DualWield,
            WeaponStyle::Staff,
            WeaponStyle::TwoHand,
            WeaponStyle::Ranged,
            WeaponStyle::Unarmed,
        ] {
            let rig = player_rig(&root, &book, style, &[]).unwrap();
            let state = |name| rig.graph.states.iter().find(|s| s.name == name).unwrap();
            for (name, slot) in [("run", "run.travel"), ("frun", "run.forward"), ("run_back", "run.back")] {
                assert_eq!(state(name).clip, book.slot(style, slot).unwrap().pick(0));
            }
            for (clip, at) in &rig.footfalls {
                let d = rig.model.find_clip(clip).unwrap().duration;
                eprintln!("{style:?} {clip}: {d:.3} s, footfalls {at:?}");
                assert_eq!(at.len(), 2, "{clip}: {at:?}");
                let gap = (at[1] - at[0]) / d;
                assert!(
                    (0.35..0.65).contains(&gap),
                    "{clip}: left and right {gap} of a loop apart"
                );
            }
        }
    }

    /// A warrior with a halberd stands and swings like one with a staff, by
    /// the same triggers, and goes back to his own ways with a sword.
    #[test]
    #[ignore = "slow: loads the player's MetaHuman and bakes its clips"]
    fn a_long_shaft_changes_how_a_body_moves_but_not_its_triggers() {
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let rules = solvane_rules::test_rules();
        for class in ["warrior", "shadowknight", "ranger", "monk", "necromancer"] {
            let arms = Arms::of(rules, &book, class).unwrap();
            assert!(!arms.kinds.is_empty(), "{class}");
            let abilities: Vec<Ability> = rules.class_spells(class).cloned().collect();
            let rig = player_rig_as(root, &book, &arms, &abilities, None).unwrap();
            println!("{class}: {} clips in {:.1} s", rig.baked, rig.bake_s);
            let idle = |m: &Moves| m.graph.states.iter().find(|s| s.name == "idle").unwrap().clip.clone();
            let calm = book.slot(rules.class(class).unwrap().weapon.style, "calm.idle").map_or("idle", |c| c.pick(0));
            assert_eq!(idle(&rig.own), calm);
            for (kinds, shaft) in &rig.in_hand {
                let great = kinds.iter().any(|k| k.starts_with("great"));
                assert_eq!(idle(shaft), if great { "stand with a great blade" } else { "stand with a shaft" }, "{kinds:?}");
                assert_eq!(rig.own.abilities, shaft.abilities, "{class}");
                assert!(!shaft.swings.is_empty() && !shaft.flinches.is_empty());
            }
        }
    }

    /// A blow that cuts another short takes the body over in a movement one
    /// can follow, whatever the two blows are.
    #[test]
    #[ignore = "slow: loads the player's MetaHuman and bakes its clips"]
    fn no_blow_snaps_the_body_over_from_the_last() {
        let root = solvane_base::repo::game();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let rules = solvane_rules::test_rules();
        for class in ["warrior", "monk", "enchanter"] {
            let arms = Arms::of(rules, &book, class).unwrap();
            let abilities: Vec<Ability> = rules.class_spells(class).cloned().collect();
            let rig = player_rig_as(root, &book, &arms, &abilities, None).unwrap();
            let blows: Vec<&String> = rig.own.swings.iter().chain(rig.own.abilities.values()).collect();
            let joints = ["head", "pelvis", "foot_l", "foot_r"];
            let mut world = World::new();
            let body = world.spawn_animated_shared(rig.model.clone(), Place::default()).unwrap();
            world.set_anim_graph(body, rig.own.graph.clone()).unwrap();
            let mut steps: Vec<(f32, String)> = Vec::new();
            for (i, first) in blows.iter().enumerate() {
                let second = blows[(i * 7 + 3) % blows.len()];
                let mut last: Option<Vec<Vec3>> = None;
                for picture in 0..60 {
                    match picture {
                        10 => world.anim_trigger(body, first).unwrap(),
                        22 => world.anim_trigger(body, second).unwrap(),
                        _ => {}
                    }
                    world.tick_animations(1.0 / 30.0);
                    let now: Vec<Vec3> = joints.iter().map(|j| world.joint_position(body, j).unwrap()).collect();
                    if let Some(last) = &last {
                        let step = now.iter().zip(last).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
                        steps.push((step, format!("{first} to {second}, picture {}", picture - 22)));
                    }
                    last = Some(now);
                }
            }
            steps.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("{class}: {} blows, longest steps {:?}", blows.len(), &steps[..6.min(steps.len())]);
            // The blows' own lunges reach 0.44 m a picture; a fixed fade of 0.22 s made it 0.93 m.
            assert!(steps[0].0 < 0.5, "{class} snaps over: {:?}", steps[0]);
        }
    }
}
