//! A small cave with a dungeon file of its own. The generator makes the starter
//! hollows and the delves from a line in `hollows.json` or `delves.json`, so
//! nobody can move one room of one of them. `tools/own_cave.py <id>` writes what
//! the generator makes into `data/dungeons/<id>.json`, as it stands in the world,
//! and moves the line to the book's list `own`. From then on the cave is a dungeon
//! like any other, under its old id. What its looks and its doors still ask of it
//! stays in the file (`hollow`, `delve`) until somebody gives it others.
use super::delves::DelvePlan;
use super::form::Build;
use super::{Pool, Site, Warren, WarrenError, WarrenFile, PieceDef};
use serde::{Deserialize, Serialize};
use solvane_base::flat;
use std::path::{Path, PathBuf};

/// What a starter hollow keeps in a file of its own: the theme that dresses it
/// and hangs its doors, the level it is known by and the way its mouth faces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct HollowFile {
    pub theme: String,
    pub level: u32,
    pub yaw_deg: f32,
}

/// A line of the list `own` of `hollows.json` or `delves.json`: whoever plans the
/// land keeps clear of `at` without reading the whole dungeon.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OwnSite {
    pub id: String,
    pub at: [f32; 2],
}

/// How far the yard of a cave may lie from its line in the book, m.
const NEAR_M: f32 = 5.;

impl OwnSite {
    fn check(&self, w: &Warren) -> Result<(), WarrenError> {
        let off = flat::dist(self.at, w.file().site.yard.at);
        if off > NEAR_M {
            return Err(WarrenError(format!("{}: its yard is {off:.0} m from its place in the list `own`", self.id)));
        }
        Ok(())
    }
}

/// Every cave of `own` is among `sites`, and where its book says.
pub(super) fn check_own(own: &[OwnSite], sites: &[Warren]) -> Result<(), WarrenError> {
    own.iter().try_for_each(|o| {
        let w = sites.iter().find(|w| w.id() == o.id);
        w.ok_or_else(|| WarrenError(format!("{}: no dungeon file of its own", o.id))).and_then(|w| o.check(w))
    })
}

/// The caves of `own` from their files, for whoever asks for the caves of a `book` alone.
pub(super) fn load_own(book: &Path, own: &[OwnSite]) -> Result<Vec<Warren>, WarrenError> {
    let dir = dungeons_of(book);
    let sites = own.iter().map(|o| Warren::load(&dir, &o.id)).collect::<Result<Vec<_>, _>>()?;
    check_own(own, &sites)?;
    Ok(sites)
}

/// Where the dungeon files of the continent of a `book` are: only Veridia has
/// them outside its own folder.
fn dungeons_of(book: &Path) -> PathBuf {
    let world = book.parent().unwrap_or(book);
    if world.ends_with("world/veridia") {
        world.join("../../dungeons")
    } else {
        world.join("dungeons")
    }
}

impl Warren {
    /// Whether the generator made it when the world was loaded, and its people are
    /// rolled for it. A cave with a file of its own has them written down.
    pub fn rolled(&self) -> bool {
        (self.hollow.is_some() || self.delve.is_some()) && !self.own
    }

    /// Everything that is worked, read, opened or shut in it: what stands in its file as
    /// `fittings`, and what the plan of a delve has.
    pub fn fixtures(&self) -> impl Iterator<Item = &super::DelveFixture> {
        self.fittings.fixtures.iter().chain(self.delve.iter().flat_map(|d| &d.fixtures))
    }

    /// This cave as a dungeon file of its own: what a generated one is made of, and
    /// nothing else. `tools/own_cave.py` lays it out for people.
    pub fn written(&self) -> Result<String, WarrenError> {
        #[derive(Serialize)]
        struct Written<'a> {
            id: &'a str,
            lining: &'a Option<String>,
            name: &'a str,
            place: &'a str,
            seed: u64,
            note: &'a str,
            hollow: Option<HollowFile>,
            build: &'a Build,
            site: &'a Site,
            pools: &'a [Pool],
            pieces: &'a [PieceDef],
            delve: Option<&'a DelvePlan>,
        }
        let WarrenFile { id, lining, name, place, seed, note, build, site, pools, pieces, .. } = &self.file;
        let hollow = self.hollow().map(|h| HollowFile { theme: h.theme.clone(), level: h.level, yaw_deg: h.yaw_deg });
        let file = Written { id, lining, name, place, seed: *seed, note, hollow, build, site, pools, pieces, delve: self.delve() };
        serde_json::to_string(&file).map_err(|e| WarrenError(format!("{id}: {e}")))
    }

    /// Take over what the file of an own cave says beside its shape. Its written
    /// fittings join the plan of a delve, so that both are drawn and obeyed as one.
    pub(super) fn settle_own(&mut self) -> Result<(), WarrenError> {
        let (hollow, delve) = (self.file.hollow.take(), self.file.delve.take());
        self.own = hollow.is_some() || delve.is_some();
        self.hollow = hollow.map(|h| super::Hollow::of_file(h, &self.file.place));
        self.delve = delve;
        let id = &self.file.id;
        if self.hollow.is_some() && self.delve.is_some() {
            return Err(WarrenError(format!("{id}: a cave is a hollow or a delve, not both")));
        }
        if let Some(plan) = &mut self.delve {
            plan.join(id, &mut self.fittings)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn books() -> [PathBuf; 2] {
        ["hollows", "delves"].map(|b| solvane_base::repo::data().join(format!("world/veridia/{b}.json")))
    }

    /// The generator's caves can be written down and read again without losing a
    /// room, a door or the last digit of a number.
    #[test]
    fn a_cave_reads_the_same_from_a_file_of_its_own() {
        let [hollows, delves] = books();
        let mut caves = Warren::hollows_flat(&hollows, 55.).unwrap();
        caves.extend(Warren::delves_flat(&delves, 55.).unwrap());
        // (One that names its ways in was made by hand since, and is no longer the generator's.)
        for w in caves.iter().filter(|w| w.file().entrances.is_empty()) {
            let text = w.written().unwrap();
            let own = Warren::new(serde_json::from_str(&text).unwrap()).unwrap();
            assert!(!own.rolled(), "{}", w.id());
            assert_eq!(own.written().unwrap(), text, "{}", w.id());
            assert_eq!(own.delve(), w.delve(), "{}", w.id());
            assert_eq!(own.hollow().map(|h| h.axis), w.hollow().map(|h| h.axis), "{}", w.id());
            assert_eq!(own.bounds(), w.bounds(), "{}", w.id());
            let mouths = |w: &Warren| w.mouths().map(|m| (m.id.to_owned(), m.at, m.axis)).collect::<Vec<_>>();
            assert_eq!(mouths(&own), mouths(w));
        }
    }

    /// The planners of the land read only the books: a cave that left the generator
    /// stands in the list `own`, or something else is built on its door.
    #[test]
    fn every_cave_with_a_file_of_its_own_is_still_in_its_book() {
        let listed: BTreeSet<_> = books()
            .iter()
            .flat_map(|b| {
                let v: serde_json::Value = solvane_base::files::read_json(b).unwrap();
                v["own"].as_array().unwrap().iter().map(|o| o["id"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
            })
            .collect();
        for (id, file) in solvane_base::files::read_folder::<serde_json::Value>(&dungeons_of(&books()[0])).unwrap() {
            if file.get("hollow").is_some() || file.get("delve").is_some() {
                assert!(listed.contains(&id), "{id} is in no list `own`");
            }
        }
    }
}
