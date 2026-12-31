//! How creatures strike.  A model of our own comes with one attack clip of a
//! hand's breadth; instead of making better ones model by model, every such
//! creature takes its blows from one book (`data/looks/moves.json`) by how it
//! is built: what stands on two legs and has arms is lent the players' filmed
//! blows that fit what its hands hold ([`super::filmed`]), everything else gets
//! the keyed moves of its body plan (Engine's `anim_moves`).  Each blow is made
//! to land at the same moment ([`CreatureModel::hit_s`](super::CreatureModel),
//! later for a big body: [`weight`]), so sounds, numbers and recoil need not
//! know which one was struck.
//! The same book says how they stand and walk ([`super::stands`]).
use super::filmed::Film;
use super::stands::{Carriage, Carried, Fidget};
use super::swims::SwimClips;
use crate::cliplib;
use actors_core::ClipLibraryClips;
use engine::anim::AnimationClip;
use engine::anim_moves::{self, Move};
use engine::prelude::*;
use serde::Deserialize;
use std::path::Path;
use std::sync::OnceLock;

/// How much longer a body this high takes over a blow than one of a person's
/// height: the same swing at the same speed makes a giant look like a toy.
/// Never so long that the next blow (2.5 s later) finds it still striking.
pub(super) fn weight(height_m: f32) -> f32 {
    (height_m / 2.0).powf(0.35).clamp(1.0, 1.5)
}

/// The book as the data file has it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    #[allow(dead_code)]
    note: String,
    moves: Vec<Move>,
    #[allow(dead_code)]
    by_name_note: String,
    by_name: Vec<Move>,
    #[allow(dead_code)]
    stands_note: String,
    stands: Vec<Fidget>,
    #[allow(dead_code)]
    filmed_note: String,
    filmed: Vec<Filmed>,
    #[allow(dead_code)]
    swims_note: String,
    swims: SwimClips,
    #[allow(dead_code)] // for whoever edits the file
    climbs_note: String,
    climbs: super::climbs::ClimbClips,
}

/// How a body on two legs stands, walks and strikes with one of `held` in its
/// hands (nothing: bare hands).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Filmed {
    held: Vec<String>,
    carriage: Carriage,
    blows: Vec<FilmedBlow>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct FilmedBlow {
    clip: String,
    /// From and to (seconds of the clip).
    part: [f32; 2],
    hit_s: f32,
    #[serde(default)]
    both: bool,
}

/// One filmed blow, read from the clip library.
struct Lent {
    name: String,
    film: Film,
    /// Seconds the actor takes from the start of the part to the hit, and for all of it.
    hit: f32,
    long: f32,
    both: bool,
}

/// The filmed moves for what the hands hold.
pub(super) struct Hold {
    held: Vec<String>,
    pub(super) carried: Carried,
    blows: Vec<Lent>,
}

/// Every blow a creature may be given, and every way to stand and walk.
pub struct BlowBook {
    moves: Vec<Move>,
    /// Only for models that ask for them ([`crate::encounters::ModelLook::moves`]).
    by_name: Vec<Move>,
    pub(super) fidgets: Vec<Fidget>,
    filmed: Vec<Hold>,
    pub(super) swims: super::swims::Filmed,
    pub(super) climbs: super::climbs::Filmed,
}

impl BlowBook {
    /// The book of the repository whose `assets/` folder is `licensed`, read
    /// once for the whole run (the clip library is decrypted for it).
    pub fn of(licensed: &Path) -> EngineResult<&'static BlowBook> {
        static BOOK: OnceLock<Result<BlowBook, String>> = OnceLock::new();
        BOOK.get_or_init(|| {
            BlowBook::load(
                &licensed.join("../data/looks/moves.json"),
                &licensed.join(cliplib::PACK),
            )
        })
        .as_ref()
        .map_err(|e| EngineError::InvalidValue(e.clone()))
    }

    fn load(path: &Path, pack: &Path) -> Result<BlowBook, String> {
        let page: Page = solvane_base::files::read_json(path)?;
        let both_sides = |page: Vec<Move>| -> Result<Vec<Move>, String> {
            let mut moves = Vec::new();
            for m in page {
                m.check().map_err(|e| format!("{}: {e}", path.display()))?;
                moves.extend(m.sides());
            }
            Ok(moves)
        };
        let (moves, by_name) = (both_sides(page.moves)?, both_sides(page.by_name)?);
        let mut fidgets = Vec::new();
        for f in page.stands {
            f.r#move.check().map_err(|e| format!("{}: {e}", path.display()))?;
            fidgets.extend(f.sides());
        }
        let source = cliplib::open(pack)?;
        let mut library =
            ClipLibraryClips::load(source, cliplib::INDEX).map_err(|e| e.to_string())?;
        let mut filmed = Vec::new();
        for row in page.filmed {
            let mut blows = Vec::new();
            for b in row.blows {
                let [from, to] = b.part;
                if !(from < b.hit_s && b.hit_s < to) {
                    return Err(format!("{}: {:?} lands outside its part", path.display(), b.clip));
                }
                blows.push(Lent {
                    film: Film::load(&mut library, &b.clip, b.part)?,
                    name: b.clip,
                    hit: b.hit_s - from,
                    long: to - from,
                    both: b.both,
                });
            }
            let carried = Carried::load(&mut library, row.carriage)?;
            filmed.push(Hold { held: row.held, carried, blows });
        }
        let swims = super::swims::Filmed::load(&mut library, page.swims)?;
        let climbs = super::climbs::Filmed::load(&mut library, page.climbs)?;
        Ok(BlowBook { moves, by_name, fidgets, filmed, swims, climbs })
    }

    /// Makes the blows that suit `model`, each landing `hit_s` seconds after
    /// it starts, from how it stands in its clip `stand`; adds them to its
    /// clips and gives their names. `asked`: these moves by name, instead of all that suit it.
    pub fn teach(
        &self,
        model: &mut AnimatedModel,
        rig: &LifeRig,
        stand: &str,
        hit_s: f32,
        asked: &[String],
    ) -> EngineResult<Vec<String>> {
        // The other side of a move has the move's name with a word behind it.
        let named = |m: &Move, a: &String| m.name.strip_prefix(a.as_str()).is_some_and(|r| r.is_empty() || r.starts_with(' '));
        let made = if !asked.is_empty() {
            let book = || self.moves.iter().chain(&self.by_name).filter(|m| m.suits(rig));
            if let Some(a) = asked.iter().find(|a| !book().any(|m| named(m, a))) {
                return Err(EngineError::InvalidValue(format!("looks/moves.json has no move {a:?} for a {:?}", rig.plan())));
            }
            book()
                .filter(|m| asked.iter().any(|a| named(m, a)))
                .map(|m| m.bake(model, rig, stand, hit_s / m.hit))
                .collect::<EngineResult<_>>()?
        } else if rig.plan() == BodyPlan::Biped && rig.armed() {
            self.lend(model, rig, stand, hit_s)?
        } else {
            self.moves
                .iter()
                .filter(|m| m.suits(rig))
                .map(|m| m.bake(model, rig, stand, hit_s / m.hit))
                .collect::<EngineResult<_>>()?
        };
        if made.is_empty() {
            return Err(EngineError::InvalidValue(format!(
                "no blow in looks/moves.json suits a {:?}",
                rig.plan()
            )));
        }
        let names = made.iter().map(|c| c.name.clone()).collect();
        model.clips.extend(made);
        Ok(names)
    }

    /// The filmed moves for what the hands of `model` hold.
    pub(super) fn hold(&self, model: &AnimatedModel, rig: &LifeRig) -> EngineResult<&Hold> {
        let held: Vec<&str> = rig.held(model).collect();
        let suits = |h: &&Hold| match held.is_empty() {
            true => h.held.is_empty(),
            false => h.held.iter().any(|w| held.contains(&w.as_str())),
        };
        self.filmed.iter().find(suits).ok_or_else(|| {
            EngineError::InvalidValue(format!(
                "looks/moves.json has no filmed moves for hands that hold {held:?}"
            ))
        })
    }

    fn lend(
        &self,
        model: &AnimatedModel,
        rig: &LifeRig,
        stand: &str,
        hit_s: f32,
    ) -> EngineResult<Vec<AnimationClip>> {
        let blows = &self.hold(model, rig)?.blows;
        let mut made = Vec::new();
        for b in blows {
            let long = b.long * hit_s / b.hit;
            let mut lend = |name: &str, mirrored: bool| {
                let posture = |t: f32| match mirrored {
                    false => b.film.posture(t),
                    true => b.film.posture(t).mirrored(),
                };
                anim_moves::lend(model, rig, name, stand, long, posture).map(|c| made.push(c))
            };
            lend(&b.name, false)?;
            if b.both {
                lend(&format!("{} (other side)", b.name), true)?;
            }
        }
        Ok(made)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_giant_strikes_slower_than_a_man_and_is_done_before_its_next_blow() {
        assert_eq!((weight(0.6), weight(1.8)), (1.0, 1.0));
        assert!(weight(6.0) > 1.4 && weight(6.0) > weight(3.5));
        // The longest filmed blow lands at 0.65 s of a person's 1.4 s.
        assert!(weight(40.0) * 1.6 < 2.5);
    }

    /// Someone on two legs whose hands hold a thing without moves in the book stops the game
    /// where it comes into view. (Reads only the list of bones at the front of each file.)
    #[test]
    fn whatever_a_hand_holds_has_filmed_moves() {
        use std::io::Read;
        let data = solvane_base::repo::data();
        let page: Page = solvane_base::files::read_json(&data.join("looks/moves.json")).unwrap();
        let looks = crate::encounters::CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let (dir, licensed) = (solvane_base::repo::game().join("assets/creatures"), solvane_base::repo::assets());
        let files: std::collections::BTreeMap<_, _> =
            looks.models.iter().filter(|(_, l)| l.shares_blows()).map(|(id, l)| (l.path(id, &dir, &licensed), id)).collect();
        let mut wrong = vec![];
        for (path, id) in files {
            let mut file = std::fs::File::open(&path).unwrap();
            let mut head = [0; 20];
            file.read_exact(&mut head).unwrap();
            let mut json = vec![0; u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize];
            file.read_exact(&mut json).unwrap();
            // Only the bones: the lists of the clips behind them are a hundred times as long.
            let json = std::str::from_utf8(&json).unwrap();
            let bones = &json[json.find("\"nodes\":[{").unwrap_or_else(|| panic!("{id} has no bones")) + 8..];
            let nodes = serde_json::Deserializer::from_str(bones).into_iter::<serde_json::Value>().next().unwrap().unwrap();
            let nodes = nodes.as_array().unwrap();
            let name = |i: usize| nodes[i]["name"].as_str().unwrap_or_default();
            if !(0..nodes.len()).any(|i| name(i) == "thigh.L") {
                continue;
            }
            let held: Vec<&str> = (0..nodes.len())
                .filter(|i| ["hand.L", "hand.R"].contains(&name(*i)))
                .flat_map(|i| nodes[i]["children"].as_array().into_iter().flatten())
                .map(|c| name(c.as_u64().unwrap() as usize))
                .filter(|n| !["hand", "finger", "thumb", "arm"].iter().any(|part| n.contains(part)))
                .collect();
            if !held.is_empty() && !page.filmed.iter().any(|h| h.held.iter().any(|w| held.contains(&w.as_str()))) {
                wrong.push(format!("{id} holds {held:?}: add one of them to a `held` of looks/moves.json"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn the_book_has_blows_for_every_kind_of_body() {
        let page: Page = solvane_base::files::read_json(&solvane_base::repo::data().join("looks/moves.json")).unwrap();
        for m in page.moves.iter().chain(&page.by_name) {
            m.check().unwrap();
        }
        let looks = crate::encounters::CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        for (id, l) in &looks.models {
            for a in &l.moves {
                assert!(page.moves.iter().chain(&page.by_name).any(|m| m.name == *a), "{id} asks for a move {a:?} that is not in the book");
            }
        }
        use BodyPlan::*;
        for plan in [Biped, Beast, Crawler, Serpent, Floating, Blob] {
            let n = page.moves.iter().filter(|m| m.plans.contains(&plan)).count();
            assert!(n >= 2, "{plan:?}: {n} moves, so it strikes the same way every time");
            let n = page.stands.iter().filter(|f| f.r#move.plans.contains(&plan)).count();
            assert!(n >= 2, "{plan:?}: does {n} things as it stands");
        }
        for f in &page.stands {
            f.r#move.check().unwrap();
        }
        assert!(page.filmed.iter().any(|r| r.held.is_empty()), "no blows for bare hands");
        for b in page.filmed.iter().flat_map(|r| &r.blows) {
            assert!(b.part[0] < b.hit_s && b.hit_s < b.part[1], "{} lands outside its part", b.clip);
        }
    }

    /// What the game loads for every look: more than one blow, all landing when
    /// the sound and the number do, and a fall for each side that ends on the ground.
    #[test]
    #[ignore = "slow: reads every creature model and works out its blows and falls"]
    fn every_creature_strikes_and_dies_in_more_than_one_way() {
        use super::super::CreatureModels;
        use crate::encounters::CreatureLooks;
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let (dir, licensed) = (solvane_base::repo::game().join("assets/creatures"), solvane_base::repo::assets());
        // Looks that share a file and clips differ in tint and size only.
        let mut files = std::collections::BTreeMap::new();
        for (id, l) in looks.models.iter().filter(|(_, l)| l.shares_blows()) {
            files.entry(l.path(id, &dir, &licensed)).or_insert(id);
        }
        assert!(files.len() > 50, "{} files", files.len());
        let ids: Vec<&String> = files.into_values().collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let wrong = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
                s.spawn(|| {
                    while let Some(id) = ids.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        let start = std::time::Instant::now();
                        let said = match CreatureModels::load_one(&dir, &licensed, &looks, id) {
                            Err(e) => Err(e.to_string()),
                            Ok(m) => check(&m),
                        };
                        println!("{id}: {:.2} s", start.elapsed().as_secs_f32());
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

    fn check(m: &super::super::CreatureModel) -> Result<(), String> {
        let blob = m.lively.as_ref().is_some_and(|l| l.rig.plan() == BodyPlan::Blob);
        if m.blows.len() < 2 {
            return Err(format!("only strikes with {:?}", m.blows));
        }
        for b in &m.blows {
            let long = m.model.find_clip(b).ok_or(format!("no clip {b}"))?.duration;
            if !(m.hit_s < long && long < 6.0) {
                return Err(format!("{b} takes {long} s and lands at {}", m.hit_s));
            }
        }
        if m.deaths.len() != if blob { 1 } else { 4 } {
            return Err(format!("falls in {:?}", m.deaths));
        }
        let s = &m.stands;
        if m.lively.is_some() && s.fidgets.is_empty() {
            return Err("only stands".into());
        }
        if let Some(c) = (s.fidgets.iter().chain(&s.taunts).chain(&s.guard)).find(|c| m.model.find_clip(c).is_none()) {
            return Err(format!("no clip {c}"));
        }
        match m.death_s() {
            t if (0.3..=6.0).contains(&t) => Ok(()),
            t => Err(format!("takes {t} s to die")),
        }
    }
}
