//! `combat-sim --dungeon ID`: every group of a place against every class
//! alone, from the files the game itself reads.

use crate::groups::{each, party, tally};
use crate::Args;
use serde::Deserialize;
use solvane_rules::data::Rank;
use solvane_rules::{Foe, FoeKind, Rules, Simulation, Skirmish};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

/// One or two enemies are an ordinary fight, more an exception
/// (docs/dungeons/PRINCIPLES.md, 5).
const ORDINARY: usize = 2;

/// How a group is judged.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// One enemy or a pair, no veteran among them: everybody should win it.
    Ordinary,
    /// A veteran is a place's hard fight, met on purpose.
    Veteran,
    Many,
}

const KINDS: [(Kind, &str); 3] = [
    (Kind::Ordinary, "Ordinary fights, one enemy or a pair"),
    (Kind::Veteran, "Hard fights, a veteran alone or with one more"),
    (Kind::Many, "Exceptions, three enemies or more"),
];

#[derive(Deserialize)]
struct Place {
    camps: Vec<Camp>,
    /// Dens (docs/dungeons/crews.md): the ones at home and every pair are groups too.
    #[serde(default)]
    crews: Vec<Crew>,
}

#[derive(Deserialize)]
struct Crew {
    id: String,
    home: Home,
    pairs: Vec<Pair>,
}

#[derive(Deserialize)]
struct Home {
    mobs: Vec<Mob>,
}

#[derive(Deserialize)]
struct Pair {
    id: String,
    mobs: Vec<Mob>,
}

/// The monster densities from which on a member of a crew is there.
const DENSITIES: [&str; 3] = ["low", "normal", "high"];

impl Crew {
    /// Who can meet a visitor together, at each density: those at home, and each pair.
    fn groups(self) -> Vec<(String, Mobs)> {
        let mut out = Vec::new();
        let mut add = |id: String, mobs: &[Mob]| {
            for upto in 0..DENSITIES.len() {
                let there = |m: &&Mob| m.from.as_deref().is_none_or(|f| DENSITIES[..=upto].contains(&f));
                let mobs: Mobs = mobs.iter().filter(there).map(|m| (m.creature.clone(), m.level)).collect();
                if out.last().is_none_or(|(last, before): &(String, Mobs)| *last != id || before.len() < mobs.len()) {
                    out.push((id.clone(), mobs));
                }
            }
        };
        add(self.id.clone(), &self.home.mobs);
        self.pairs.iter().for_each(|p| add(format!("{}_{}", self.id, p.id), &p.mobs));
        out
    }
}

/// What this needs of a camp of `data/encounters/<place>.json`.
#[derive(Deserialize)]
struct Camp {
    id: String,
    mobs: Vec<Mob>,
    /// `[named, stand-in]`: only one of the two is ever there.
    #[serde(default)]
    named: Vec<[usize; 2]>,
}

#[derive(Deserialize)]
struct Mob {
    creature: String,
    level: u32,
    /// The lowest density it is there at, in a crew.
    #[serde(default)]
    from: Option<String>,
}

/// The recipes of the small caves (`data/encounters.json`).
#[derive(Deserialize)]
struct Recipes {
    hollows: BTreeMap<String, Hollow>,
    delves: BTreeMap<String, Delve>,
}

#[derive(Deserialize)]
struct Hollow {
    sentries: Vec<Vec<String>>,
    packs: Vec<Vec<String>>,
    wards: Vec<Vec<String>>,
    ambush: Vec<String>,
}

#[derive(Deserialize)]
struct Delve {
    sentries: Vec<Vec<String>>,
    packs: Vec<Vec<String>>,
    key_guards: Vec<Vec<String>>,
}

#[derive(Deserialize)]
struct Sites {
    sites: Vec<Site>,
}

/// A small cave: a hollow has a `level`, a delve `levels`.
#[derive(Deserialize)]
struct Site {
    id: String,
    theme: String,
    level: Option<u32>,
    levels: Option<[u32; 2]>,
}

/// Creatures and their levels.
type Mobs = Vec<(String, u32)>;

/// Enemies who fight together, and where they do.
struct Group {
    mobs: Mobs,
    places: Vec<String>,
}

impl Group {
    fn top(&self) -> u32 {
        self.mobs.iter().map(|m| m.1).max().unwrap_or(1)
    }
    fn kind(&self, rules: &Rules) -> Kind {
        let veteran = |m: &(String, u32)| rules.creature(&m.0).is_ok_and(|c| c.rank >= Rank::Veteran);
        match self.mobs.len() {
            n if n > ORDINARY => Kind::Many,
            _ if self.mobs.iter().any(veteran) => Kind::Veteran,
            _ => Kind::Ordinary,
        }
    }
    /// Whether steel alone passes through one of them.
    fn needs_magic(&self, rules: &Rules) -> bool {
        self.mobs.iter().any(|m| rules.creature(&m.0).is_ok_and(|c| rules.family(&c.family).is_ok_and(|f| f.needs_magic)))
    }
    fn says(&self) -> String {
        let mobs: Vec<String> = self.mobs.iter().map(|(id, l)| format!("{id} L{l}")).collect();
        format!("{}  ({})", mobs.join(" + "), self.places.join(", "))
    }
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    solvane_base::files::read_json(path).map_err(|e| e.to_string())
}

/// Every group of the place by its id, equal ones once.
fn groups(rules: &Rules, data: &Path, id: &str) -> Result<Vec<Group>, String> {
    let own = data.join("encounters").join(format!("{id}.json"));
    let found: Vec<(String, Mobs)> = if own.is_file() {
        let place: Place = read(&own)?;
        let crews = place.crews.into_iter().flat_map(Crew::groups);
        let camps = place.camps.into_iter().map(|c| {
            let there = |i: &usize| !c.named.iter().any(|n| n[0] == *i);
            let mobs = c.mobs.iter().enumerate().filter(|(i, _)| there(i));
            let mobs = mobs.map(|(_, m)| (m.creature.clone(), m.level)).collect();
            (c.id, mobs)
        });
        camps.chain(crews).collect()
    } else {
        small_cave(rules, data, id)?
    };
    let mut out: BTreeMap<Mobs, Vec<String>> = BTreeMap::new();
    for (camp, mut mobs) in found {
        mobs.sort();
        out.entry(mobs).or_default().push(camp);
    }
    let mut out: Vec<Group> = out.into_iter().filter(|(m, _)| !m.is_empty()).map(|(mobs, places)| Group { mobs, places }).collect();
    out.sort_by_key(|g| (g.mobs.len(), g.top()));
    Ok(out)
}

/// All groups a small cave can get from its recipe, at the levels the game
/// gives them (`game/src/encounters/hollows.rs`), its guardians left out.
fn small_cave(rules: &Rules, data: &Path, id: &str) -> Result<Vec<(String, Mobs)>, String> {
    let world = data.join("world/veridia");
    let mut sites = read::<Sites>(&world.join("hollows.json"))?.sites;
    sites.extend(read::<Sites>(&world.join("delves.json"))?.sites);
    let Some(site) = sites.iter().find(|s| s.id == id) else {
        let mut ids: Vec<String> = sites.into_iter().map(|s| s.id).collect();
        let files = std::fs::read_dir(data.join("encounters")).map_err(|e| e.to_string())?;
        ids.extend(files.flatten().filter_map(|f| Some(f.path().file_stem()?.to_str()?.to_string())));
        ids.sort();
        return Err(format!("no place `{id}`. There are: {}", ids.join(", ")));
    };
    let recipes: Recipes = read(&data.join("encounters.json"))?;
    let missing = || format!("{id}: no recipe for its theme `{}`", site.theme);
    let mut out: Vec<(String, Mobs)> = Vec::new();
    let mut add = |what: &str, table: &[Vec<String>], level: u32| -> Result<(), String> {
        for pack in table {
            let mobs = pack.iter().map(|c| {
                let [lo, hi] = rules.creature(c).map_err(|e| e.to_string())?.levels;
                Ok((c.clone(), level.clamp(lo, hi)))
            });
            out.push((what.to_string(), mobs.collect::<Result<_, String>>()?));
        }
        Ok(())
    };
    match (site.level, site.levels) {
        (Some(level), _) => {
            let r = recipes.hollows.get(&site.theme).ok_or_else(missing)?;
            add("sentries", &r.sentries, level)?;
            add("packs", &r.packs, level)?;
            add("wards", &r.wards, level)?;
            // The leader of an ambush is a level above the others.
            add("ambush", std::slice::from_ref(&r.ambush), level)?;
            let (_, mobs) = out.last_mut().ok_or_else(missing)?;
            let top = rules.creature(&mobs[0].0).map_err(|e| e.to_string())?.levels[1];
            mobs[0].1 = (level + 1).min(top);
        }
        (None, Some([lo, hi])) => {
            let r = recipes.delves.get(&site.theme).ok_or_else(missing)?;
            add("sentries", &r.sentries, lo)?;
            add("packs", &r.packs, ((lo + hi) / 2).max(lo))?;
            add("key guards", &r.key_guards, hi.saturating_sub(1).max(lo))?;
        }
        (None, None) => return Err(format!("{id}: a cave without a level")),
    }
    Ok(out)
}

/// Fights every group and says who fails. `Err` when an ordinary one does.
pub fn check(rules: &Rules, args: &Args, id: &str, level: Option<u32>, started: Instant) -> Result<(), String> {
    let sim = Simulation::load(&args.data).map_err(|e| e.to_string())?;
    let mut all = groups(rules, &args.data, id)?;
    if let Some(only) = &args.group.only {
        all.retain(|g| g.places.iter().any(|p| p.contains(only.as_str())));
        if all.is_empty() {
            return Err(format!("{id}: no group whose id has `{only}` in it"));
        }
    }
    // A boss is a fight of its own (`--boss`).
    let (bosses, groups): (Vec<_>, Vec<_>) = all.into_iter().partition(|g| g.mobs.iter().any(|m| rules.boss(&m.0).is_ok()));
    let classes: Vec<&String> = rules.classes.keys().collect();
    let pairs: Vec<(usize, usize)> = (0..groups.len()).flat_map(|g| (0..classes.len()).map(move |c| (g, c))).collect();
    let wins = each(&pairs, |&(g, c)| -> Result<f64, String> {
        let group = &groups[g];
        let foes = (group.mobs.iter())
            .map(|(id, level)| Foe { kind: FoeKind::Creature(id.clone()), level: *level, after_s: 0.0 })
            .collect();
        let spec: Skirmish = party(args, &sim, classes[c], level.unwrap_or(group.top()), foes)?;
        Ok(tally(rules, &spec, sim.check.fights)?.wins())
    });
    let wins = wins.into_iter().collect::<Result<Vec<f64>, String>>()?;

    let mut lost = vec![0; classes.len()];
    let (mut failed, mut ordinary) = (0, 0);
    for (kind, head) in KINDS {
        let of: Vec<usize> = (0..groups.len()).filter(|&g| groups[g].kind(rules) == kind).collect();
        println!("{head}: {} different", of.len());
        let mut hard = 0;
        for &g in &of {
            let row = &wins[g * classes.len()..][..classes.len()];
            let who: Vec<String> = (classes.iter().zip(row).enumerate())
                .filter(|(_, (_, w))| **w < sim.check.wins)
                .map(|(c, (class, w))| {
                    lost[c] += usize::from(kind == Kind::Ordinary);
                    format!("{class} {:.0}%", w * 100.0)
                })
                .collect();
            if !who.is_empty() {
                hard += 1;
                let group = &groups[g];
                println!("  {}\n      at level {}: {}", group.says(), level.unwrap_or(group.top()), who.join(", "));
                if group.needs_magic(rules) {
                    println!("      (only magic weapons, spells and pets hurt one of them)");
                }
            }
        }
        println!("  {} of {} are won by every class in {:.0}% of the fights or more\n", of.len() - hard, of.len(), sim.check.wins * 100.0);
        if kind == Kind::Ordinary {
            (failed, ordinary) = (hard, of.len());
        }
    }
    let by_class: Vec<String> = classes.iter().zip(&lost).map(|(c, n)| format!("{c} {n}")).collect();
    println!("Ordinary fights each class fails, of {ordinary}: {}", by_class.join(", "));
    if !bosses.is_empty() {
        println!("Not judged, a boss is among them (try --boss):");
        bosses.iter().for_each(|g| println!("  {}", g.says()));
    }
    println!("({} hands, {} fights each, {:.1} s)", args.hands(&sim), sim.check.fights, started.elapsed().as_secs_f64());
    match failed {
        0 => Ok(()),
        n => Err(format!("{id}: {n} of {ordinary} ordinary fights are too hard for somebody alone")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(id: &str) -> Vec<Group> {
        groups(solvane_rules::test_rules(), solvane_base::repo::data(), id).unwrap()
    }

    #[test]
    fn every_place_and_every_small_cave_has_groups_whose_enemies_exist() {
        let (rules, data) = (solvane_rules::test_rules(), solvane_base::repo::data());
        let mut ids: Vec<String> = Vec::new();
        for f in std::fs::read_dir(data.join("encounters")).unwrap() {
            ids.push(f.unwrap().path().file_stem().unwrap().to_str().unwrap().into());
        }
        for f in ["hollows", "delves"] {
            let sites: Sites = read(&data.join(format!("world/veridia/{f}.json"))).unwrap();
            ids.extend(sites.sites.into_iter().map(|s| s.id));
        }
        for id in ids {
            let all = of(&id);
            assert!(!all.is_empty(), "{id}");
            for (creature, level) in all.iter().flat_map(|g| &g.mobs) {
                assert!(*level > 0 && (rules.creature(creature).is_ok() || rules.boss(creature).is_ok()), "{id}: {creature}");
            }
        }
        assert!(groups(rules, data, "nowhere").is_err());
    }

    #[test]
    fn a_veteran_is_no_ordinary_fight() {
        let rules = solvane_rules::test_rules();
        let kind = |mobs: &[&str]| {
            let mobs = mobs.iter().map(|m| (m.to_string(), 20)).collect();
            let group = Group { mobs, places: Vec::new() };
            (group.kind(rules), group.needs_magic(rules))
        };
        assert_eq!(kind(&["frost_giant"]), (Kind::Ordinary, false));
        assert_eq!(kind(&["mist_wraith", "frost_giant"]), (Kind::Ordinary, true));
        assert_eq!(kind(&["door_mimic", "frost_giant"]), (Kind::Veteran, false));
        assert_eq!(kind(&["door_mimic", "frost_giant", "frost_giant"]), (Kind::Many, false));
    }

    #[test]
    fn a_crew_is_met_at_home_and_pair_by_pair() {
        let crew: Crew = serde_json::from_str(r#"{"id": "den",
            "home": {"at": [0, 0, 0], "mobs": [{"creature": "a", "level": 5}, {"creature": "b", "level": 5, "from": "high"}]},
            "pairs": [{"id": "shore", "from": "normal", "mobs": [{"creature": "a", "level": 4}, {"creature": "c", "level": 4}]}]}"#).unwrap();
        let met: Vec<(String, usize)> = crew.groups().into_iter().map(|(id, m)| (id, m.len())).collect();
        assert_eq!(met, [("den".into(), 1), ("den".into(), 2), ("den_shore".into(), 2)]);
    }

    #[test]
    fn a_named_enemy_and_its_stand_in_never_count_as_a_pair() {
        let file = solvane_base::repo::data().join("encounters/hall_of_the_frost_thane.json");
        let place: Place = read(&file).unwrap();
        let camp = place.camps.iter().find(|c| !c.named.is_empty()).expect("a camp with a named one");
        let group = of("hall_of_the_frost_thane").into_iter().find(|g| g.places.contains(&camp.id)).unwrap();
        assert_eq!(group.mobs.len(), camp.mobs.len() - camp.named.len());
    }
}
