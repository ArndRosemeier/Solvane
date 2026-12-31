//! Humanoid mobs: bandits, raiders, yeomanry and the other factions' people,
//! drawn as MetaHuman people bases (`assets/metahuman/peoples`) dressed in
//! their rank's garments, with weapons in hand and Mixamo/RBStudio clips
//! (`data/looks/humanoids.json`).
//!
//! They are creatures like any other to the rest of the game: each look is a
//! [`CreatureModel`] under the model id `<creature>#<variant>`, registered in
//! the creature looks at start ([`HumanoidSpec::register`]) and put into
//! [`CreatureModels`] once dressed. Dressing a creature's looks takes a few
//! seconds (clips baked onto each base, garments bound), so it runs on a
//! thread when the creature's first mob is about to be drawn
//! ([`Humanoids::want`]); until then that mob is not drawn. A verify run
//! dresses at once, so its frames stay the same. Looks dressed while the
//! game loads are kept on disk for the next start ([`crate::shelf`]).
//!
//! No stand-ins: a missing base, garment, clip or weapon is an error that
//! names it.

use solvane_base::rng::{name_hash, Rng};
use solvane_base::srgb::Srgb;
use crate::bodies::climbs::Climbs;
use crate::bodies::swims::{SwimClips, Swims, FEET_UNDER};
use crate::bodies::{CreatureModel, CreatureModels, Stands};
use crate::character::{self, Base};
use crate::clipbake::{lay_in_water, InWater};
use crate::clips::{ClipBook, Hold};
use crate::encounters::{CreatureClips, CreatureLook, CreatureLooks, ModelLook};
use crate::fx_bodies::VolumeLook;
use crate::held::{hand_local, place_of, read_model};
use crate::items_look::ItemLooks;
use crate::outfit::{Wardrobe, Wear};
use engine::prelude::*;
use serde::Deserialize;
use solvane_rules::data::WeaponStyle;
use solvane_rules::save::{Body, Look};
use solvane_rules::world_rules::LifeAct;
use solvane_rules::{Item, Rules};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

/// The spec's file under `data/`.
pub const FILE: &str = "looks/humanoids.json";

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FactionLook {
    /// Which peoples fill its ranks, by share (they need not add up to 1).
    pub peoples: BTreeMap<String, f32>,
    /// Share of women.
    pub women: f32,
    /// Its colours per garment id; each variant picks one.
    #[serde(default)]
    pub colours: BTreeMap<String, Vec<Srgb>>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct KindLook {
    /// Weapon style (clips.json `styles`): its attack and death clips and holds.
    pub style: WeaponStyle,
    /// What the right hand and the left hand hold (items.json `held.bases`).
    #[serde(default)]
    pub main: Option<String>,
    #[serde(default)]
    pub off: Option<String>,
    /// Outfits (garment ids); variant `v` wears `wear[v % len]`.
    pub wear: Vec<Vec<String>>,
    /// How many looks (the file's `variants` unless set).
    #[serde(default)]
    pub variants: Option<usize>,
    /// Woman or man, for somebody the texts call one. Left out: by the faction's share.
    #[serde(default)]
    pub body: Option<Body>,
    /// The people and colours of this faction, for somebody who belongs to none: the dead of a
    /// town still look like its people.
    #[serde(default)]
    pub folk: Option<String>,
    /// Skins to pick from instead of the people's own: the grey and green of the drowned. Their
    /// hair is dark and wet, and no colour is left in it.
    #[serde(default)]
    pub skin: Vec<Srgb>,
    /// How much taller than their people they stand.
    #[serde(default)]
    pub taller: Option<f32>,
    /// What shines on them beside what burns in their hands: a lantern at the belt.
    #[serde(default)]
    pub shines: Vec<VolumeLook>,
    /// The clip it works with again and again, for prisoners (`LifeAct::Work`).
    #[serde(default)]
    pub works: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct HumanoidSpec {
    #[serde(default)]
    pub about: String,
    pub variants: usize,
    pub walk_mps: f32,
    pub run_mps: f32,
    /// The clip each camp-life act plays (either clip library).
    pub life: BTreeMap<LifeAct, String>,
    #[serde(default)]
    pub life_note: String,
    pub factions: BTreeMap<String, FactionLook>,
    #[serde(default)]
    pub trades_note: String,
    /// What each trade of `mob_trades.json` looks like.
    pub trades: BTreeMap<String, KindLook>,
    /// Bestiary creature id -> the trade whose look it has ([`load`] puts them
    /// into `creatures`).
    ///
    /// [`load`]: HumanoidSpec::load
    in_trade: BTreeMap<String, String>,
    /// Bestiary creature id -> how it looks.
    pub creatures: BTreeMap<String, KindLook>,
}

impl KindLook {
    /// What it does in a camp: what all of them do, and its own work.
    fn life(&self, all: &BTreeMap<LifeAct, String>) -> BTreeMap<LifeAct, String> {
        let work = self.works.clone().map(|clip| (LifeAct::Work, clip));
        all.iter().map(|(a, c)| (*a, c.clone())).chain(work).collect()
    }

    /// Whose people and colours it has: its faction's, unless it says whose.
    fn folk(&self, rules: &Rules, id: &str) -> Option<String> {
        self.folk.clone().or_else(|| mob_faction(rules, id))
    }

    /// `id`'s garments go together and its weapons can be held.
    fn check(&self, id: &str, items: &ItemLooks) -> Result<(), String> {
        let e = |m: String| Err(format!("{FILE}: {m}"));
        if self.wear.is_empty() || self.wear.iter().any(|w| w.is_empty()) {
            return e(format!("{id}: every outfit needs garments"));
        }
        // They come through each other (docs/GARMENTS.md).
        for (a, b) in [("mantle", "sh_plate"), ("robe", "br_leather")] {
            let has = |w: &Vec<String>, g: &str| w.iter().any(|x| *x == format!("tailored/{g}"));
            if self.wear.iter().any(|w| has(w, a) && has(w, b)) {
                return e(format!("{id}: {a} or {b}, not both in one outfit"));
            }
        }
        for w in [&self.main, &self.off].into_iter().flatten() {
            if items.carried_model(w, 1).is_none() {
                return e(format!("{id}: {w} is no held base or prop in looks/items.json"));
            }
        }
        Ok(())
    }
}

/// A creature's or a named boss's faction: humanoid bosses (Captain Rook)
/// are dressed by their faction like its rank and file.
fn mob_faction(rules: &Rules, id: &str) -> Option<String> {
    match rules.creature(id) {
        Ok(c) => c.faction.clone(),
        Err(_) => rules.boss(id).ok().and_then(|b| b.faction.clone()),
    }
}

/// The model id of a creature's `v`-th look.
pub fn model_id(creature: &str, v: usize) -> String {
    format!("{creature}#{v}")
}

impl HumanoidSpec {
    pub fn load(data: &Path) -> Result<HumanoidSpec, String> {
        let path = data.join(FILE);
        let mut spec: HumanoidSpec = solvane_base::files::read_json(&path)?;
        for (id, trade) in &spec.in_trade {
            let look = spec.trades.get(trade).ok_or_else(|| format!("{FILE}: {id}: no look for the trade `{trade}`"))?;
            if spec.creatures.insert(id.clone(), look.clone()).is_some() {
                return Err(format!("{FILE}: {id} has a look of its own and one of its trade"));
            }
        }
        Ok(spec)
    }

    /// Every creature, faction, people and weapon named exists, and every
    /// humanoid bestiary creature of a faction here has a look.
    pub fn check(&self, rules: &Rules, items: &ItemLooks) -> Result<(), String> {
        let e = |m: String| Err(format!("{FILE}: {m}"));
        for (id, f) in &self.factions {
            rules.faction(id).map_err(|x| format!("{FILE}: {x}"))?;
            if f.peoples.is_empty() || f.peoples.values().any(|s| *s < 0.0) {
                return e(format!("faction {id}: peoples need positive shares"));
            }
            for p in f.peoples.keys() {
                if !character::PEOPLES.contains(&p.as_str()) {
                    return e(format!("faction {id}: unknown people {p}"));
                }
            }
            if !(0.0..=1.0).contains(&f.women) {
                return e(format!("faction {id}: women is a share 0..1"));
            }
        }
        self.check_trades(rules, items)?;
        for (id, k) in &self.creatures {
            if rules.creature(id).is_err() && rules.boss(id).is_err() {
                return e(format!("{FILE}: unknown creature or boss `{id}`"));
            }
            let Some(f) = k.folk(rules, id) else {
                return e(format!("{id} has no faction in the bestiary and no `folk` here"));
            };
            if !self.factions.contains_key(&f) {
                return e(format!("{id}: faction {f} has no look here"));
            }
            if k.taller.is_some_and(|t| !(0.8..=1.6).contains(&t)) {
                return e(format!("{id}: taller is a factor from 0.8 to 1.6"));
            }
            k.check(id, items)?;
            // The weapon in its hand is the one in its loot.
            let arms = rules.arms_of(id);
            let shown = |b: &&str| [&k.main, &k.off].into_iter().flatten().any(|w| w == *b);
            if arms.len() != 1 || !arms.iter().all(|b| shown(&b)) {
                return e(format!("{id}: loot.json arms gives it {arms:?}, which is not what it holds here"));
            }
        }
        Ok(())
    }

    /// Every trade has a look, with the weapon in hand that it fights with,
    /// and whoever wears it is of that trade.
    fn check_trades(&self, rules: &Rules, items: &ItemLooks) -> Result<(), String> {
        let e = |m: String| Err(format!("{FILE}: {m}"));
        for t in &rules.mob_trades.trades {
            // A trade without a weapon is an animal's, which looks like what it is.
            let Some(arms) = &t.arms else { continue };
            let Some(k) = self.trades.get(&t.id) else {
                return e(format!("no look for the trade {}", t.id));
            };
            k.check(&t.id, items)?;
            if ![&k.main, &k.off].into_iter().flatten().any(|w| w == arms) {
                return e(format!("{}: mob_trades.json arms it with {arms}", t.id));
            }
        }
        for (id, trade) in &self.in_trade {
            if rules.trade_of(id).is_none_or(|t| t.id != *trade) {
                return e(format!("{id} is no {trade} in the bestiary"));
            }
        }
        Ok(())
    }

    fn variants_of(&self, k: &KindLook) -> usize {
        k.variants.unwrap_or(self.variants).max(1)
    }

    /// Whether `creature` is drawn as a humanoid.
    pub fn has(&self, creature: &str) -> bool {
        self.creatures.contains_key(creature)
    }

    /// Adds every humanoid creature's looks to the creature looks (models
    /// with their life acts), so camps and checks see them like any model.
    pub fn register(&self, looks: &mut CreatureLooks) {
        for (id, k) in &self.creatures {
            let life = k.life(&self.life);
            let models: Vec<String> = (0..self.variants_of(k)).map(|v| model_id(id, v)).collect();
            for m in &models {
                looks.models.insert(
                    m.clone(),
                    ModelLook {
                        walk_mps: self.walk_mps,
                        run_mps: self.run_mps,
                        hit_at: None,
                        scale: 1.0,
                        tint: None,
                        life: life.clone(),
                        awakening: None,
                        casting: None,
                        aloft: None,
                        clips: None,
                        own_blow: false,
                        moves: Vec::new(),
                        shares_blow: false,
                        file: None,
                        glb: None,
                        height_m: None,
                        swim: None,
                        volumes: Vec::new(),
                        ghost: None,
                        grows: None,
                        figure: None,
                    },
                );
            }
            looks.creatures.insert(id.clone(), CreatureLook { models, volumes: None, ghost: None });
        }
    }
}

/// A weapon in one hand: its meshes and where they sit in the hand bone's space.
#[derive(Clone, engine_shelf::Keep)]
pub struct HeldPart {
    /// The item base it is, and how this one's hand holds it.
    pub base: String,
    pub side: &'static str,
    pub hold: Hold,
    pub bone: String,
    pub meshes: Vec<Mesh>,
    pub local: Place,
    /// Its business end in the bone's space, where it burns if it does.
    pub tip: Option<[f32; 3]>,
}

impl HeldPart {
    /// The flame of a thing that burns, riding on the hand of a body whose
    /// model is drawn at `scale`.
    fn flame(&self, items: &ItemLooks, scale: f32) -> Option<VolumeLook> {
        let mut flame = items.flame(&self.base)?.clone();
        let tip = Vec3::from_array(self.tip?) * scale;
        flame.at = (tip + Vec3::from_array(flame.at)).to_array();
        flame.bone = Some(self.bone.clone());
        (flame.in_bone, flame.stands) = (true, true);
        Some(flame)
    }
}

impl HumanoidLook {
    /// What burns in this one's hands ([`crate::fx_bodies`] draws it).
    pub fn flames(&self, items: &ItemLooks) -> Vec<VolumeLook> {
        self.held.iter().filter_map(|h| h.flame(items, self.model.scale)).collect()
    }
}

/// One dressed look and what goes with it beyond the model.
#[derive(engine_shelf::Keep)]
pub struct HumanoidLook {
    pub people: String,
    pub model: CreatureModel,
    pub face: Vec<(String, f32)>,
    pub held: Vec<HeldPart>,
}

struct Dressed {
    people: String,
    face: Vec<(String, f32)>,
    held: Vec<HeldPart>,
}

/// A creature's looks by model id.
type Looks = Vec<(String, HumanoidLook)>;

struct Built {
    looks: Looks,
    seconds: f32,
}

/// The humanoid looks dressed so far, and the creatures being dressed.
pub struct Humanoids {
    root: PathBuf,
    spec: Arc<HumanoidSpec>,
    book: Arc<ClipBook>,
    items: ItemLooks,
    rules: &'static Rules,
    /// Faces, weapons and people by model id (the models go into `CreatureModels`).
    extra: BTreeMap<String, Dressed>,
    /// Creatures dressed.
    done: BTreeSet<String>,
    building: BTreeMap<String, Receiver<Result<Built, String>>>,
    /// Creatures for a thread that has to finish others first.
    queue: VecDeque<String>,
    /// Who was asked for while the game loaded: kept for the next start.
    for_start: BTreeSet<String>,
    /// Looks dressed so far, and the seconds the threads took in all.
    pub made: usize,
    pub seconds: f32,
}

impl Humanoids {
    pub fn new(
        root: &Path,
        spec: HumanoidSpec,
        book: ClipBook,
        items: ItemLooks,
        rules: &'static Rules,
    ) -> Self {
        Humanoids {
            root: root.to_path_buf(),
            spec: Arc::new(spec),
            book: Arc::new(book),
            items,
            rules,
            extra: BTreeMap::new(),
            done: BTreeSet::new(),
            building: BTreeMap::new(),
            queue: VecDeque::new(),
            for_start: BTreeSet::new(),
            made: 0,
            seconds: 0.0,
        }
    }

    pub fn spec(&self) -> &HumanoidSpec {
        &self.spec
    }

    /// Whether `creature`'s looks are ready to draw. If it is a humanoid
    /// not dressed yet, a thread dresses it (a verify run waits for that)
    /// and this says no.
    pub fn want(&mut self, creature: &str, models: &mut CreatureModels) -> EngineResult<bool> {
        if !self.spec.has(creature) || self.done.contains(creature) {
            return Ok(true);
        }
        self.prepare(creature)?;
        if engine::env::verify_run() {
            // A verify run steps time by itself: it waits for the thread
            // (started early by `prepare`, so mostly done by now).
            if let Some(at) = self.queue.iter().position(|c| c == creature) {
                self.queue.remove(at);
                self.start(creature.to_string())?;
            }
            let rx = self.building.remove(creature).expect("prepared above");
            let built = rx.recv().unwrap_or_else(|_| Err("the dressing thread stopped".into()));
            self.take(creature, built, models)?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Has `creature` dressed on a thread, if it is a humanoid not dressed
    /// yet: call it for camps a player draws near, well before they wake.
    /// [`Self::tick`] starts the thread; who comes first is dressed first.
    pub fn prepare(&mut self, creature: &str) -> EngineResult<()> {
        if self.spec.has(creature) && !self.done.contains(creature) && !self.pending(creature) {
            self.faction_of(creature)?;
            self.queue.push_back(creature.to_string());
            if crate::shelf::loading() {
                self.for_start.insert(creature.to_string());
            }
        }
        Ok(())
    }

    fn start(&mut self, creature: String) -> EngineResult<()> {
        let faction = self.faction_of(&creature)?;
        let (tx, rx) = channel();
        let for_start = self.for_start.contains(&creature);
        let (root, spec, book) = (self.root.clone(), self.spec.clone(), self.book.clone());
        let (items, rules, c) = (self.items.clone(), self.rules, creature.clone());
        engine::parallel::spawn_background(format!("humanoids {creature}"), move || {
            let _timed = crate::loading::timeline::span(format!("humanoids {c}"));
            let began = std::time::Instant::now();
            let looks = crate::shelf::fetch_for(for_start, &format!("people {c}"), Default::default(), || {
                build(&root, &spec, &book, &items, rules, &faction, Some(&c))
            });
            let seconds = began.elapsed().as_secs_f32();
            let _ = tx.send(looks.map(|looks| Built { looks, seconds }));
        })?;
        self.building.insert(creature, rx);
        Ok(())
    }

    /// Takes in the looks the threads finished, and has at most `threads`
    /// dress the next (once a frame).
    pub fn tick(&mut self, models: &mut CreatureModels, threads: usize) -> EngineResult<()> {
        let ready: Vec<String> = self.building.keys().cloned().collect();
        for c in ready {
            let got = match self.building[&c].try_recv() {
                Ok(built) => built,
                Err(TryRecvError::Empty) => continue,
                Err(TryRecvError::Disconnected) => Err("the dressing thread stopped".into()),
            };
            self.building.remove(&c);
            self.take(&c, got, models)?;
        }
        while self.building.len() < threads {
            let Some(next) = self.queue.pop_front() else { break };
            self.start(next)?;
        }
        Ok(())
    }

    fn take(&mut self, creature: &str, built: Result<Built, String>, models: &mut CreatureModels) -> EngineResult<()> {
        let built = built.map_err(|e| {
            EngineError::InvalidValue(format!("humanoid looks of {creature} could not be made: {e}"))
        })?;
        crate::gnote!("solvane: {} looks of {creature} dressed in {:.1} s", built.looks.len(), built.seconds);
        self.seconds += built.seconds;
        for (id, look) in built.looks {
            let mut flames = look.flames(&self.items);
            flames.extend(self.spec.creatures.get(creature).into_iter().flat_map(|k| k.shines.iter().cloned()));
            let drawn = models.looks.models.get_mut(&id);
            drawn.ok_or_else(|| EngineError::InvalidValue(format!("{id} is no registered look")))?.volumes = flames;
            models.models.insert(id.clone(), look.model);
            self.extra.insert(
                id,
                Dressed {
                    people: look.people,
                    face: look.face,
                    held: look.held,
                },
            );
            self.made += 1;
        }
        self.done.insert(creature.to_string());
        Ok(())
    }

    /// The base actually dressed for this variant, including mixed factions.
    pub fn people_of(&self, model: &str) -> Option<&str> {
        self.extra.get(model).map(|look| look.people.as_str())
    }

    fn faction_of(&self, creature: &str) -> EngineResult<String> {
        let folk = self.spec.creatures.get(creature).and_then(|k| k.folk(self.rules, creature));
        folk.ok_or_else(|| EngineError::InvalidValue(format!("{creature} has no faction")))
    }

    /// Puts a freshly spawned humanoid body's face and weapons on (nothing
    /// for other creatures). Returns the weapon entities (despawn them with
    /// the body). Leaves out the weapon it `carries`: that one is an item of
    /// its own ([`crate::mob_arms`]).
    pub fn outfit(
        &self,
        world: &mut World,
        body: EntityId,
        model: &str,
        carries: Option<&Item>,
    ) -> EngineResult<Vec<EntityId>> {
        let Some(Dressed { face, held, .. }) = self.extra.get(model) else {
            return Ok(vec![]);
        };
        for (m, v) in face {
            world.set_morph_weight(body, m, *v)?;
        }
        let mut out = vec![];
        for h in held.iter().filter(|h| carries.is_none_or(|c| c.base != h.base)) {
            for mesh in &h.meshes {
                let mut mesh = mesh.clone();
                mesh.set_sheds_snow(true);
                let e = world.spawn(mesh);
                world.attach_to_bone(e, body, &h.bone, h.local)?;
                out.push(e);
            }
        }
        Ok(out)
    }

    /// The hand (`"r"` or `"l"`) in which this look holds a thing of `base`, and how.
    pub fn hand_for(&self, model: &str, base: &str) -> Option<(&'static str, Hold)> {
        let held = &self.extra.get(model)?.held;
        held.iter().find(|h| h.base == base).map(|h| (h.side, h.hold))
    }

    /// Whether `creature` is being dressed now, or waits for that.
    pub fn pending(&self, creature: &str) -> bool {
        self.building.contains_key(creature) || self.queue.iter().any(|c| c == creature)
    }

    /// Whether any creature is.
    pub fn busy(&self) -> bool {
        !self.building.is_empty() || !self.queue.is_empty()
    }
}

/// Dresses every look of `faction` here and now (a calibration scene;
/// the game dresses on a thread): model id and look.
pub fn dress_faction(
    root: &Path,
    rules: &'static Rules,
    faction: &str,
) -> Result<Looks, String> {
    let spec = HumanoidSpec::load(&root.join("../data"))?;
    let book = ClipBook::load(root.join("../data/looks/clips.json")).map_err(|e| e.to_string())?;
    let items =
        ItemLooks::load(root.join("../data/looks/items.json")).map_err(|e| e.to_string())?;
    build(root, &spec, &book, &items, rules, faction, None)
}

/// The library clip that `way` has for the first of `slots` it knows.
fn way_clip(book: &ClipBook, way: &[String], slots: &[&str]) -> Result<String, String> {
    slots
        .iter()
        .find_map(|s| book.slot_in(way, s))
        .and_then(|c| c.all().iter().find(|n| !n.starts_with("pack:")).cloned())
        .ok_or_else(|| format!("clips.json: styles {way:?} have no {slots:?}"))
}

/// How a mob stands in a fight: with its weapon up, not as it carries it.
fn way_guard(book: &ClipBook, way: &[String]) -> Result<String, String> {
    way_clip(book, way, &["combat.idle"])
}

/// The clips a mob moves with, by a [`ClipBook::way`].
fn way_clips(book: &ClipBook, way: &[String]) -> Result<CreatureClips, String> {
    let pick = |slots: &[&str]| way_clip(book, way, slots);
    Ok(CreatureClips {
        idle: pick(&["calm.idle", "idle"])?,
        walk: pick(&["calm.walk", "walk.forward"])?,
        run: pick(&["run.forward"])?,
        attack: pick(&["attack"])?,
        death: pick(&["death"])?,
    })
}

/// The clips it swims with, its weapon ready in the hand.
fn way_swims(book: &ClipBook, way: &[String]) -> Result<SwimClips, String> {
    let pick = |slots: &[&str]| way_clip(book, way, slots);
    Ok(SwimClips {
        tread: pick(&["combat.tread", "swim.tread"])?,
        stroke: pick(&["combat.swim", "swim.forward"])?,
    })
}

/// Lays them as high as a mob `tall` metres high (in the model's metres) floats.
fn afloat(m: &mut AnimatedModel, clips: SwimClips, tall: f32) -> Result<Swims, String> {
    let surface = tall * FEET_UNDER;
    lay_in_water(m, &clips.tread, InWater::Treads, surface)?;
    lay_in_water(m, &clips.stroke, InWater::Strokes, surface)?;
    Ok(Swims::with(clips))
}

/// Bakes `clips` onto a body, the made ones put together from their parts.
pub fn bake(model: &mut AnimatedModel, assets: &Path, book: &ClipBook, clips: BTreeSet<String>) -> Result<(), String> {
    let wanted: Vec<String> = clips.into_iter().collect();
    let parts = (book.parts_of(&wanted).into_iter())
        .filter(|c| model.find_clip(c).is_none())
        .collect();
    crate::townsfolk::bake_poses(model, assets, &parts)?;
    crate::clipbake::finish(model, book, &wanted)
}

/// How a mob of this kind moves and holds its things: what it holds may have
/// moves of its own (a halberd, a staff).
fn way_of(rules: &Rules, book: &ClipBook, k: &KindLook) -> Vec<String> {
    let held = k.main.as_ref().and_then(|m| rules.base(m).ok());
    book.way(k.style, held.map(|b| book.kind_of(b)))
}

/// What dresses mobs on this base, for bodies that play `clips`.
fn wardrobe(
    base: &Base,
    assets: &Path,
    book: &ClipBook,
    clips: BTreeSet<String>,
) -> Result<Wardrobe, String> {
    let mut model = base.crowd_model().map_err(|e| e.to_string())?;
    bake(&mut model, assets, book, clips)?;
    Ok(Wardrobe::crowd(&base.garments(), Arc::new(model)))
}

/// The clips a mob's clothes are fitted for: a fighting stance bends the body
/// far more than the plain idle does.
fn moves(c: &CreatureClips, guard: &str) -> BTreeSet<String> {
    [c.idle.as_str(), guard, &c.walk, &c.run, &c.attack]
        .map(str::to_string)
        .into()
}

/// The garments the `v`th look of this kind wears.
fn worn_by(k: &KindLook, v: usize) -> &[String] {
    &k.wear[v % k.wear.len()]
}

/// One look to dress: its people and body, by the faction's shares.
struct Plan {
    creature: String,
    v: usize,
    people: String,
    body: Body,
    seed: u64,
}

/// Their face, colours, build and height.
fn look_of(base: &Base, spec: &HumanoidSpec, p: &Plan) -> Look {
    let mut look = crate::townsfolk::rolled_look(base, p.body, p.seed, None);
    let kind = &spec.creatures[&p.creature];
    if let Some(skin) = Rng::raw(p.seed ^ 0xd2047).pick(&kind.skin) {
        look.skin_colour = Some(*skin);
        look.hair_colour = Some(Srgb([0x26, 0x2a, 0x26]));
    }
    look.height_m *= kind.taller.unwrap_or(1.0);
    let wear = worn_by(kind, p.v);
    character::roll_build(base, &mut look, wear, &mut Rng::raw(p.seed ^ 0xb111d));
    look
}

fn plans(spec: &HumanoidSpec, rules: &Rules, faction: &str, fl: &FactionLook) -> Vec<Plan> {
    let mut plans = vec![];
    let total: f32 = fl.peoples.values().sum::<f32>().max(1e-6);
    for (id, k) in spec.creatures.iter().filter(|(id, k)| k.folk(rules, id).as_deref() == Some(faction)) {
        for v in 0..spec.variants_of(k) {
            let seed = Rng::raw(
                name_hash(0, id) ^ (v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15),
            )
            .next_u64();
            let mut d = Rng::raw(seed);
            let mut x = d.f32() * total;
            let mut people = fl.peoples.keys().next().cloned().unwrap_or_default();
            for (p, s) in &fl.peoples {
                if x < *s {
                    people = p.clone();
                    break;
                }
                x -= s;
            }
            let body = if d.f32() < fl.women {
                Body::F
            } else {
                Body::M
            };
            plans.push(Plan {
                creature: id.clone(),
                v,
                people,
                body: k.body.unwrap_or(body),
                seed,
            });
        }
    }
    plans
}

/// Dresses every look of `faction`'s creatures, or of `only` one of them
/// (on a thread).
fn build(
    root: &Path,
    spec: &HumanoidSpec,
    book: &ClipBook,
    items: &ItemLooks,
    rules: &'static Rules,
    faction: &str,
    only: Option<&str>,
) -> Result<Looks, String> {
    let fl = spec
        .factions
        .get(faction)
        .ok_or_else(|| format!("{FILE}: no faction {faction}"))?;
    let assets = crate::bodies::assets(root);
    let mut plans = plans(spec, rules, faction, fl);
    plans.retain(|p| only.is_none_or(|c| c == p.creature));
    let mut looks = vec![];
    let mut groups: BTreeMap<(String, &'static str), Vec<&Plan>> = BTreeMap::new();
    for p in &plans {
        groups
            .entry((p.people.clone(), p.body.id()))
            .or_default()
            .push(p);
    }
    let mut held_cache: BTreeMap<String, Arc<crate::held::HeldModel>> = BTreeMap::new();
    for ((people, _), mut plans) in groups {
        let body = plans[0].body;
        let base = Base::find(root, &people, body).map_err(|e| e.to_string())?;
        let mut all: BTreeSet<String> = spec.life.values().cloned().collect();
        for p in &plans {
            let way = way_of(rules, book, &spec.creatures[&p.creature]);
            let c = way_clips(book, &way)?;
            all.extend(moves(&c, &way_guard(book, &way)?));
            all.insert(c.death);
            all.extend(spec.creatures[&p.creature].works.clone());
            let s = way_swims(book, &way)?;
            all.extend([s.tread, s.stroke]);
        }
        let mut wardrobe = wardrobe(&base, &assets, book, all)?;
        // (What was fitted for one way of moving and one build serves the next.)
        plans.sort_by_cached_key(|p| {
            let way = way_of(rules, book, &spec.creatures[&p.creature]);
            (way, crate::physique::by_build(&look_of(&base, spec, p)))
        });
        for p in plans {
            let k = &spec.creatures[&p.creature];
            let way = way_of(rules, book, k);
            let clips = way_clips(book, &way)?;
            let guard = way_guard(book, &way)?;
            wardrobe.check_in(moves(&clips, &guard));
            let mut pick = Rng::raw(p.seed ^ 0xc0105);
            let wear: Vec<Wear> = worn_by(k, p.v)
                .iter()
                .map(|g| Wear::plain(g.clone(), fl.colours.get(g).and_then(|c| pick.pick(c)).cloned()))
                .collect();
            let look = look_of(&base, spec, p);
            wardrobe.build_as(&look).map_err(|e| e.to_string())?;
            let mut m = wardrobe.dress(&wear).map_err(|e| e.to_string())?;
            character::dress(&mut m, &base, &look).map_err(|e| e.to_string())?;
            let hit_s = m
                .find_clip(&clips.attack)
                .map_or(0.4, |c| (c.duration * 0.42).clamp(0.15, 0.6));
            let scale = base.scale(&look);
            // Weapons in hand.
            let holds = book.holds_in(&way).unwrap_or_default();
            let tier = rules
                .tier_for(
                    rules
                        .creature(&p.creature)
                        .map(|c| c.levels[1])
                        .or_else(|_| rules.boss(&p.creature).map(|b| b.level))
                        .unwrap_or(10),
                )
                .tier;
            let mut held = vec![];
            for (side, base_id, hold) in [("r", &k.main, holds.main), ("l", &k.off, holds.off)] {
                let Some(base_id) = base_id else { continue };
                let file = items
                    .carried_model(base_id, tier)
                    .ok_or_else(|| format!("no held model for {base_id}"))?;
                if !held_cache.contains_key(&file) {
                    let hm = read_model(root, &file)?;
                    held_cache.insert(file.clone(), Arc::new(hm));
                }
                let hm = &held_cache[&file];
                let hold = hold.unwrap_or_default();
                let local = hand_local(&m, side, &hm.marks, &hold).ok_or_else(|| {
                    format!("{file} has no grip mark, or the {people} base no {side} hand with finger bones")
                })?;
                let tip = hm.marks.get("tip").map(|t| local.transform_point3(Vec3::from_array(t.point.map(|x| x as f32))).to_array());
                if tip.is_none() && items.flame(base_id).is_some() {
                    return Err(format!("{file} burns, but has no tip mark"));
                }
                held.push(HeldPart {
                    base: base_id.clone(),
                    side,
                    hold,
                    bone: format!("hand_{side}"),
                    meshes: hm.parts.clone(),
                    local: place_of(local),
                    tip,
                });
            }
            let height_m = look.height_m;
            let swims = afloat(&mut m, way_swims(book, &way)?, height_m / scale)?;
            looks.push((
                model_id(&p.creature, p.v),
                HumanoidLook {
                    people: people.clone(),
                    face: character::face_weights(&base, &look),
                    model: CreatureModel {
                        rig: Arc::new(LifeRig::of(&m)),
                        model: Arc::new(m),
                        walk_mps: spec.walk_mps,
                        run_mps: spec.run_mps,
                        scale,
                        hit_s,
                        height_m,
                        girth_m: 0.25 * height_m,
                        life: k.life(&spec.life).into_iter().collect(),
                        blows: vec![clips.attack.clone()],
                        deaths: crate::bodies::one_death(&clips),
                        clips,
                        swims,
                        climbs: Climbs::Upright,
                        lively: None,
                        stands: Stands { guard: Some(guard), ..Default::default() },
                        hands: None,
                    },
                    held,
                },
            ));
        }
    }
    Ok(looks)
}

#[cfg(test)]
mod tests {
    use super::*;
    

    use solvane_rules::test_rules as rules;

    fn items() -> ItemLooks {
        ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap()
    }

    #[test]
    fn the_humanoid_looks_fit_the_bestiary_factions_and_items() {
        let spec = HumanoidSpec::load(solvane_base::repo::data()).unwrap();
        spec.check(rules(), &items()).unwrap();
        // Every humanoid-family creature of a faction with a look is drawn:
        // dressed from here, or with a model of its own.
        let own = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        for c in &rules().bestiary.creatures {
            let humanoid = c.family.starts_with("humanoid");
            if let (true, Some(f)) = (humanoid, &c.faction) {
                if spec.factions.contains_key(f) {
                    assert!(spec.has(&c.id) || own.creatures.contains_key(&c.id), "{} has no look in {FILE}", c.id);
                }
            }
        }
        let mut looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        spec.register(&mut looks);
        assert_eq!(
            looks.models_of("blood_fang_raider").unwrap(),
            &[
                "blood_fang_raider#0",
                "blood_fang_raider#1",
                "blood_fang_raider#2"
            ]
        );
    }

    /// Dresses one faction's looks from the real assets (slow: bases, clips, garments).
    #[test]
    #[ignore = "slow"]
    fn a_faction_is_dressed_with_clips_and_weapons() {
        let spec = HumanoidSpec::load(solvane_base::repo::data()).unwrap();
        let book = ClipBook::load(solvane_base::repo::data().join("looks/clips.json")).unwrap();
        let f = engine::env::text("SOLVANE_TEST_FACTION").unwrap_or("cliff_bandits".into());
        let began = std::time::Instant::now();
        let looks = build(solvane_base::repo::game(), &spec, &book, &items(), rules(), &f, None).unwrap();
        assert!(!looks.is_empty());
        for (id, l) in &looks {
            let m = &l.model.model;
            let c = &l.model.clips;
            for c in [&c.idle, &c.walk, &c.run, &c.attack, &c.death] {
                assert!(m.find_clip(c).is_some(), "{id} lacks {c}");
            }
            for (_, c) in &l.model.life {
                assert!(m.find_clip(c).is_some(), "{id} lacks life clip {c}");
            }
            let creature = id.split('#').next().unwrap();
            let k = &spec.creatures[creature];
            let hands = k.main.is_some() as usize + k.off.is_some() as usize;
            assert_eq!(l.held.len(), hands, "{id} holds its weapons");
            assert!(l.model.height_m > 0.8 && l.model.scale > 0.3);
        }
        crate::glog!("{f}: {} looks in {:.1} s", looks.len(), began.elapsed().as_secs_f32());
    }

    /// Every mob's clothes stay in their order in the clips it moves in:
    /// how many points of an inner garment, a belt's cloth or the skin come
    /// through an outer one, over all poses. A ratchet against
    /// `game/mob-clipping-baseline.json`: `GATE_UPDATE=1` writes what went down
    /// or is new. Slow (a minute or two a faction); `SOLVANE_TEST_FACTION`
    /// names one.
    #[test]
    #[ignore = "slow: dresses every mob"]
    fn no_mobs_clothes_come_through_each_other() {
        let path = solvane_base::repo::game().join("mob-clipping-baseline.json");
        let mut baseline: std::collections::BTreeMap<String, usize> =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let update = engine::env::flag("GATE_UPDATE", false);
        let spec = HumanoidSpec::load(solvane_base::repo::data()).unwrap();
        let book = ClipBook::load(solvane_base::repo::data().join("looks/clips.json")).unwrap();
        let root = solvane_base::repo::game();
        let only = crate::faults::Only::whole("SOLVANE_TEST_FACTION");
        let mut bad = vec![];
        for (faction, fl) in &spec.factions {
            if !only.wants(faction) {
                continue;
            }
            for p in plans(&spec, rules(), faction, fl) {
                let k = &spec.creatures[&p.creature];
                let way = way_of(rules(), &book, k);
                let moves = moves(&way_clips(&book, &way).unwrap(), &way_guard(&book, &way).unwrap());
                let base = Base::find(root, &p.people, p.body).unwrap();
                let assets = crate::bodies::assets(root);
                let mut dresser = wardrobe(&base, &assets, &book, moves.clone()).unwrap();
                dresser.check_in(moves.clone());
                dresser.build_as(&look_of(&base, &spec, &p)).unwrap();
                let wear: Vec<Wear> = worn_by(k, p.v)
                    .iter()
                    .map(|g| Wear::plain(g.clone(), None))
                    .collect();
                let (model, layers) = dresser.dress_layered(&wear).unwrap();
                let times: Vec<Vec<f32>> = moves
                    .iter()
                    .map(|c| {
                        let long = model.find_clip(c).unwrap().duration;
                        (0..6).map(|i| long * (i as f32 + 0.37) / 6.0).collect()
                    })
                    .collect();
                let at: Vec<(&str, &[f32])> = moves
                    .iter()
                    .zip(&times)
                    .map(|(c, t)| (c.as_str(), t.as_slice()))
                    .collect();
                let r = engine::dress::clipping_in(&model, &layers, &at).unwrap();
                let who = format!("{} ({}-{})", model_id(&p.creature, p.v), p.people, p.body.id());
                println!("{who}: {r}");
                match baseline.get(&who) {
                    Some(&most) if r.total() > most => {
                        bad.push(format!("{who}: at most {most} allowed, {r}"));
                    }
                    None if !update => bad.push(format!("{who}: not in the baseline, {r}")),
                    _ => {
                        baseline.insert(who, r.total());
                    }
                }
            }
        }
        if update {
            let mut text = serde_json::to_string_pretty(&baseline).unwrap();
            text.push('\n');
            std::fs::write(&path, text).unwrap();
        }
        assert!(bad.is_empty(), "clothes come through:\n{}", bad.join("\n"));
    }
}
