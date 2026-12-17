//! Humanoid mobs: bandits, raiders, yeomanry and the other factions' people,
//! drawn as MetaHuman people bases (`assets/metahuman/peoples`) dressed in
//! their rank's garments, with weapons in hand and Mixamo/RBStudio clips
//! (`data/looks/humanoids.json`).
//!
//! They are creatures like any other to the rest of the game: each look is a
//! [`CreatureModel`] under the model id `<creature>#<variant>`, registered in
//! the creature looks at start ([`HumanoidSpec::register`]) and put into
//! [`CreatureModels`] once dressed. Dressing a faction's looks takes a few
//! seconds (clips baked onto each base, garments bound), so it runs on a
//! thread when the faction's first mob is about to be drawn
//! ([`Humanoids::want`]); until then that mob is not drawn. A verify run
//! dresses at once, so its frames stay the same.
//!
//! No stand-ins: a missing base, garment, clip or weapon is an error that
//! names it.

use crate::bodies::{CreatureModel, CreatureModels};
use crate::character::{self, Base, Dice};
use crate::clips::{style_key, ClipBook, StyleHolds};
use crate::encounters::{CreatureClips, CreatureLook, CreatureLooks, ModelLook};
use crate::held::{hand_local, place_of, read_model};
use crate::items_look::ItemLooks;
use crate::outfit::{Wardrobe, Wear};
use engine::prelude::*;
use serde::Deserialize;
use solvane_rules::data::WeaponStyle;
use solvane_rules::save::Body;
use solvane_rules::world_rules::LifeAct;
use solvane_rules::Rules;
use std::collections::{BTreeMap, BTreeSet};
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
    pub colours: BTreeMap<String, Vec<String>>,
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
    /// Bestiary creature id -> how it looks.
    pub creatures: BTreeMap<String, KindLook>,
}

/// The model id of a creature's `v`-th look.
/// A creature's or a named boss's faction: humanoid bosses (Captain Rook)
/// are dressed by their faction like its rank and file.
fn mob_faction(rules: &Rules, id: &str) -> Option<String> {
    match rules.creature(id) {
        Ok(c) => c.faction.clone(),
        Err(_) => rules.boss(id).ok().and_then(|b| b.faction.clone()),
    }
}

pub fn model_id(creature: &str, v: usize) -> String {
    format!("{creature}#{v}")
}

impl HumanoidSpec {
    pub fn load(data: &Path) -> Result<HumanoidSpec, String> {
        let path = data.join(FILE);
        crate::data_file::read_json(&path)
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
        for (id, k) in &self.creatures {
            if rules.creature(id).is_err() && rules.boss(id).is_err() {
                return e(format!("{FILE}: unknown creature or boss `{id}`"));
            }
            let Some(f) = mob_faction(rules, id) else {
                return e(format!("{id} has no faction in the bestiary"));
            };
            if !self.factions.contains_key(&f) {
                return e(format!("{id}: faction {f} has no look here"));
            }
            if k.wear.is_empty() || k.wear.iter().any(|w| w.is_empty()) {
                return e(format!("{id}: every outfit needs garments"));
            }
            for w in [&k.main, &k.off].into_iter().flatten() {
                if items.held_model(w, 1).is_none() {
                    return e(format!("{id}: {w} is not a held base in looks/items.json"));
                }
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
        let life: BTreeMap<LifeAct, String> = self.life.clone();
        for (id, k) in &self.creatures {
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
                        clips: None,
                        file: None,
                        glb: None,
                        height_m: None,
                        volumes: Vec::new(),
                        figure: None,
                    },
                );
            }
            looks.creatures.insert(id.clone(), CreatureLook { models, volumes: None });
        }
    }
}

/// A weapon in one hand: its meshes and where they sit in the hand bone's space.
#[derive(Clone)]
pub struct HeldPart {
    pub bone: String,
    pub meshes: Vec<Mesh>,
    pub local: Place,
}

/// One dressed look and what goes with it beyond the model.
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

struct Built {
    faction: String,
    looks: Vec<(String, HumanoidLook)>,
    seconds: f32,
}

/// The humanoid looks dressed so far, and the factions being dressed.
pub struct Humanoids {
    root: PathBuf,
    spec: Arc<HumanoidSpec>,
    book: Arc<ClipBook>,
    items: ItemLooks,
    rules: &'static Rules,
    /// Faces, weapons and people by model id (the models go into `CreatureModels`).
    extra: BTreeMap<String, Dressed>,
    done: BTreeSet<String>,
    building: BTreeMap<String, Receiver<Result<Built, String>>>,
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
            made: 0,
            seconds: 0.0,
        }
    }

    pub fn spec(&self) -> &HumanoidSpec {
        &self.spec
    }

    /// Whether `creature`'s looks are ready to draw. If it is a humanoid
    /// whose faction is not dressed yet, a thread starts dressing it (a
    /// verify run dresses it now) and this says no.
    pub fn want(&mut self, creature: &str, models: &mut CreatureModels) -> EngineResult<bool> {
        if !self.spec.has(creature) {
            return Ok(true);
        }
        let faction = self.faction_of(creature)?;
        if self.done.contains(&faction) {
            return Ok(true);
        }
        self.prepare(creature)?;
        if engine::env::verify_run() {
            // A verify run steps time by itself: it waits for the thread
            // (started early by `prepare`, so mostly done by now).
            let rx = self.building.remove(&faction).expect("prepared above");
            let built = rx
                .recv()
                .map_err(|_| "the dressing thread stopped".to_string())
                .and_then(|r| r)
                .map_err(|e| EngineError::InvalidValue(format!("humanoid looks: {e}")))?;
            self.take(built, models);
            return Ok(true);
        }
        Ok(false)
    }

    /// Starts dressing `creature`'s faction on a thread, if it is a
    /// humanoid not dressed or being dressed yet: call it for camps a
    /// player draws near, well before they wake.
    pub fn prepare(&mut self, creature: &str) -> EngineResult<()> {
        if !self.spec.has(creature) {
            return Ok(());
        }
        let faction = self.faction_of(creature)?;
        if self.done.contains(&faction) || self.building.contains_key(&faction) {
            return Ok(());
        }
        let (tx, rx) = channel();
        let (root, spec, book, items, rules, f) = (
            self.root.clone(),
            self.spec.clone(),
            self.book.clone(),
            self.items.clone(),
            self.rules,
            faction.clone(),
        );
        engine::parallel::spawn_background(format!("humanoids {faction}"), move || {
            let _ = tx.send(build(root, spec, book, items, rules, f));
        })?;
        self.building.insert(faction, rx);
        Ok(())
    }

    /// Takes in the looks the threads finished (once a frame).
    pub fn tick(&mut self, models: &mut CreatureModels) -> EngineResult<()> {
        let ready: Vec<String> = self.building.keys().cloned().collect();
        for f in ready {
            let got = match self.building.get(&f).map(|rx| rx.try_recv()) {
                Some(Ok(r)) => r,
                Some(Err(TryRecvError::Empty)) => continue,
                _ => Err("the dressing thread stopped".to_string()),
            };
            self.building.remove(&f);
            let built = got.map_err(|e| {
                EngineError::InvalidValue(format!("humanoid looks of {f} could not be made: {e}"))
            })?;
            self.take(built, models);
        }
        Ok(())
    }

    fn take(&mut self, built: Built, models: &mut CreatureModels) {
        crate::glog!(
            "solvane: {} looks of {} dressed in {:.1} s",
            built.looks.len(),
            built.faction,
            built.seconds
        );
        self.seconds += built.seconds;
        for (id, look) in built.looks {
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
        self.done.insert(built.faction);
    }

    /// The base actually dressed for this variant, including mixed factions.
    pub fn people_of(&self, model: &str) -> Option<&str> {
        self.extra.get(model).map(|look| look.people.as_str())
    }

    fn faction_of(&self, creature: &str) -> EngineResult<String> {
        mob_faction(&self.rules, creature).ok_or_else(|| EngineError::InvalidValue(format!("{creature} has no faction")))
    }

    /// Puts a freshly spawned humanoid body's face and weapons on (nothing
    /// for other creatures). Returns the weapon entities (despawn them with
    /// the body).
    pub fn outfit(
        &self,
        world: &mut World,
        body: EntityId,
        model: &str,
    ) -> EngineResult<Vec<EntityId>> {
        let Some(Dressed { face, held, .. }) = self.extra.get(model) else {
            return Ok(vec![]);
        };
        for (m, v) in face {
            world.set_morph_weight(body, m, *v)?;
        }
        let mut out = vec![];
        for h in held {
            for mesh in &h.meshes {
                let e = world.spawn(mesh.clone());
                world.attach_to_bone(e, body, &h.bone, h.local)?;
                out.push(e);
            }
        }
        Ok(out)
    }

    /// Whether `creature`'s faction is being dressed now.
    pub fn pending(&self, creature: &str) -> bool {
        self.spec.has(creature)
            && mob_faction(self.rules, creature).is_some_and(|f| self.building.contains_key(&f))
    }

    /// Whether any faction is being dressed now.
    pub fn busy(&self) -> bool {
        !self.building.is_empty()
    }
}

/// Dresses every look of `faction` here and now (a calibration scene;
/// the game dresses on a thread): model id and look.
pub fn dress_faction(
    root: &Path,
    rules: &'static Rules,
    faction: &str,
) -> Result<Vec<(String, HumanoidLook)>, String> {
    let spec = Arc::new(HumanoidSpec::load(&root.join("../data"))?);
    let book =
        Arc::new(ClipBook::load(root.join("../data/looks/clips.json")).map_err(|e| e.to_string())?);
    let items =
        ItemLooks::load(root.join("../data/looks/items.json")).map_err(|e| e.to_string())?;
    Ok(build(
        root.to_path_buf(),
        spec,
        book,
        items,
        rules,
        faction.to_string(),
    )?
    .looks)
}

/// One look of a faction: its creature, variant, people, body and seed.
struct Plan {
    creature: String,
    v: usize,
    people: String,
    body: Body,
    seed: u64,
}

/// What dressing a faction's looks reads (shared by its groups, which are
/// made side by side).
struct Dresser<'a> {
    root: &'a Path,
    spec: &'a HumanoidSpec,
    book: &'a ClipBook,
    items: &'a ItemLooks,
    rules: &'static Rules,
    assets: PathBuf,
    fl: &'a FactionLook,
}

impl Dresser<'_> {
    /// The clips every look of a base needs: its styles' attack and death,
    /// and the life acts.
    fn style_clips(&self, style: WeaponStyle) -> Result<CreatureClips, String> {
        let pick = |slot: &str| -> Result<String, String> {
            self.book
                .slot(style, slot)
                .and_then(|c| c.all().iter().find(|n| !n.starts_with("pack:")).cloned())
                .ok_or_else(|| format!("clips.json: style {} has no {slot}", style_key(style)))
        };
        Ok(CreatureClips {
            idle: pick("idle")?,
            walk: pick("walk.forward")?,
            run: pick("run.forward")?,
            attack: pick("attack")?,
            death: pick("death")?,
        })
    }

    /// The looks of one people and body: its base read, posed and dressed.
    fn group(&self, people: &str, plans: &[&Plan]) -> Result<Vec<(String, HumanoidLook)>, String> {
        let mut looks = vec![];
        let mut held_cache: BTreeMap<String, Arc<crate::held::HeldModel>> = BTreeMap::new();
        let body = plans[0].body;
        let base = Base::find(self.root, people, body).map_err(|e| e.to_string())?;
        let mut model = base.crowd_model().map_err(|e| e.to_string())?;
        let mut clips: BTreeSet<String> = self.spec.life.values().cloned().collect();
        for p in plans.iter() {
            let c = self.style_clips(self.spec.creatures[&p.creature].style)?;
            clips.extend([c.idle, c.walk, c.run, c.attack, c.death]);
        }
        crate::townsfolk::bake_poses(&mut model, &self.assets, &clips)?;
        let mut wardrobe = Wardrobe::crowd(&base.garments(), Arc::new(model));
        for p in plans.iter() {
            let k = &self.spec.creatures[&p.creature];
            let mut pick = Dice(p.seed ^ 0xc0105);
            let wear: Vec<Wear> = k.wear[p.v % k.wear.len()]
                .iter()
                .map(|g| Wear {
                    id: g.clone(),
                    colour: self.fl.colours.get(g).and_then(|c| pick.pick(c)).cloned(),
                })
                .collect();
            let mut m = wardrobe.dress(&wear).map_err(|e| e.to_string())?;
            let look = crate::townsfolk::rolled_look(&base, body, p.seed, None);
            character::dress(&mut m, &base, &look).map_err(|e| e.to_string())?;
            let clips = self.style_clips(k.style)?;
            let hit_s = m
                .find_clip(&clips.attack)
                .map_or(0.4, |c| (c.duration * 0.42).clamp(0.15, 0.6));
            let scale = base.scale(&look);
            // Weapons in hand.
            let holds: StyleHolds = self.book
                .holds
                .get(style_key(k.style))
                .copied()
                .unwrap_or_default();
            let tier = self.rules
                .tier_for(
                    self.rules
                        .creature(&p.creature)
                        .map(|c| c.levels[1])
                        .or_else(|_| self.rules.boss(&p.creature).map(|b| b.level))
                        .unwrap_or(10),
                )
                .tier;
            let mut held = vec![];
            for (side, base_id, hold) in [("r", &k.main, holds.main), ("l", &k.off, holds.off)] {
                let Some(base_id) = base_id else { continue };
                let file = self.items
                    .held_model(base_id, tier)
                    .ok_or_else(|| format!("no held model for {base_id}"))?;
                if !held_cache.contains_key(&file) {
                    let hm = read_model(self.root, &file)?;
                    held_cache.insert(file.clone(), Arc::new(hm));
                }
                let hm = &held_cache[&file];
                let grip = hm
                    .marks
                    .get("grip")
                    .ok_or_else(|| format!("{file} has no grip mark"))?;
                let mut hold = hold.unwrap_or_default();
                hold.strap = hold.strap && hm.marks.contains_key("strap");
                let local =
                    hand_local(&m, side, grip, &hold, hm.marks.get("strap")).ok_or_else(|| {
                        format!("the {people} base has no {side} hand with finger bones")
                    })?;
                held.push(HeldPart {
                    bone: format!("hand_{side}"),
                    meshes: hm.parts.clone(),
                    local: place_of(local),
                });
            }
            let height_m = look.height_m;
            looks.push((
                model_id(&p.creature, p.v),
                HumanoidLook {
                    people: people.to_string(),
                    face: character::face_weights(&base, &look),
                    model: CreatureModel {
                        model: Arc::new(m),
                        walk_mps: self.spec.walk_mps,
                        run_mps: self.spec.run_mps,
                        scale,
                        hit_s,
                        height_m,
                        life: self.spec.life.iter().map(|(a, c)| (*a, c.clone())).collect(),
                        clips,
                    },
                    held,
                },
            ));
        }
        Ok(looks)
    }
}

/// Dresses every look of `faction`'s creatures (on a thread).
fn build(
    root: PathBuf,
    spec: Arc<HumanoidSpec>,
    book: Arc<ClipBook>,
    items: ItemLooks,
    rules: &'static Rules,
    faction: String,
) -> Result<Built, String> {
    let started = std::time::Instant::now();
    let fl = spec
        .factions
        .get(&faction)
        .ok_or_else(|| format!("{FILE}: no faction {faction}"))?;
    let assets = crate::bodies::assets(&root);
    // Each look's people and body, by the faction's shares.
    let mut plans = vec![];
    let total: f32 = fl.peoples.values().sum::<f32>().max(1e-6);
    for (id, k) in spec.creatures.iter().filter(|(id, _)| {
        mob_faction(rules, id).as_deref() == Some(faction.as_str())
    }) {
        for v in 0..spec.variants_of(k) {
            let seed = Dice(
                id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                    (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
                }) ^ (v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15),
            )
            .roll();
            let mut d = Dice(seed);
            let mut x = d.unit() * total;
            let mut people = fl.peoples.keys().next().cloned().unwrap_or_default();
            for (p, s) in &fl.peoples {
                if x < *s {
                    people = p.clone();
                    break;
                }
                x -= s;
            }
            let body = if d.unit() < fl.women {
                Body::F
            } else {
                Body::M
            };
            plans.push(Plan {
                creature: id.clone(),
                v,
                people,
                body,
                seed,
            });
        }
    }
    let mut groups: BTreeMap<(String, &'static str), Vec<&Plan>> = BTreeMap::new();
    for p in &plans {
        groups
            .entry((p.people.clone(), p.body.id()))
            .or_default()
            .push(p);
    }
    // Each people and body is a base of its own (read, posed, dressed):
    // they are made side by side, on this background thread's pool, as a
    // faction mixing four peoples took 26 to 39 s one after another.
    let groups: Vec<((String, &'static str), Vec<&Plan>)> = groups.into_iter().collect();
    let dresser = Dresser {
        root: &root,
        spec: &spec,
        book: &book,
        items: &items,
        rules,
        assets,
        fl,
    };
    let looks = engine::parallel::build_all(&groups, |((people, _), plans)| {
        dresser.group(people, plans).map_err(EngineError::InvalidValue)
    })
    .map_err(|e| e.to_string())?
    .into_iter()
    .flatten()
    .collect();
    Ok(Built {
        faction,
        looks,
        seconds: started.elapsed().as_secs_f32(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| Rules::load(root().join("../data")).unwrap())
    }

    fn items() -> ItemLooks {
        ItemLooks::load(root().join("../data/looks/items.json")).unwrap()
    }

    #[test]
    fn the_humanoid_looks_fit_the_bestiary_factions_and_items() {
        let spec = HumanoidSpec::load(&root().join("../data")).unwrap();
        spec.check(rules(), &items()).unwrap();
        // Every humanoid-family creature of a faction with a look is drawn.
        for c in &rules().bestiary.creatures {
            let humanoid = c.family.starts_with("humanoid");
            if let (true, Some(f)) = (humanoid, &c.faction) {
                if spec.factions.contains_key(f) {
                    assert!(spec.has(&c.id), "{} has no look in {FILE}", c.id);
                }
            }
        }
        let mut looks = CreatureLooks::load(&root().join("../data/looks/creatures.json")).unwrap();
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
        let spec = Arc::new(HumanoidSpec::load(&root().join("../data")).unwrap());
        let book = Arc::new(ClipBook::load(root().join("../data/looks/clips.json")).unwrap());
        let f = std::env::var("SOLVANE_TEST_FACTION").unwrap_or("cliff_bandits".into());
        let built = build(root(), spec.clone(), book, items(), rules(), f.clone()).unwrap();
        assert!(!built.looks.is_empty());
        for (id, l) in &built.looks {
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
        crate::glog!("{f}: {} looks in {:.1} s", built.looks.len(), built.seconds);
    }
}
