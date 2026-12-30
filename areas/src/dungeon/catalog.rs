//! Select the live dungeon sources from the terrain being carved. Offline
//! tools can still survey individual files without baking a whole continent.
use super::own::{check_own, load_own};
use super::{Warren, WarrenError};
use crate::continent::Continent;
use std::path::{Path, PathBuf};

/// Mutate only via DungeonFiles::select. Draft worlds may omit a source
/// entirely. Missing Veridia books must still fail, as must unreadable files.
struct DungeonFiles {
    authored: Option<PathBuf>,
    hollows: Option<PathBuf>,
    delves: Option<PathBuf>,
}

impl DungeonFiles {
    fn select(
        data: &Path,
        continent: &str,
        exists: impl Fn(&Path) -> std::io::Result<bool>,
    ) -> Result<Self, WarrenError> {
        let id = continent.to_lowercase();
        let world = data.join("world").join(&id);
        // Only Veridia predates the per-continent layout. Its old folder is
        // never a fallback for another continent, even one with no dungeons.
        let legacy = id == "veridia";
        let source = |path: PathBuf| -> Result<Option<PathBuf>, WarrenError> {
            if legacy
                || exists(&path).map_err(|e| WarrenError(format!("{}: {e}", path.display())))?
            {
                Ok(Some(path))
            } else {
                Ok(None)
            }
        };
        let authored = if legacy { data } else { world.as_path() };
        Ok(Self {
            authored: source(authored.join("dungeons"))?,
            hollows: source(world.join("hollows.json"))?,
            delves: source(world.join("delves.json"))?,
        })
    }

    fn starters(&self, land: &Continent) -> Result<Vec<Warren>, WarrenError> {
        match &self.hollows {
            Some(path) => Warren::hollows(path, land),
            None => Ok(Vec::new()),
        }
    }
}

impl Warren {
    /// Authored warrens, starter hollows, then delves in stable order.
    /// Keep flat surveys separate. They intentionally take arbitrary input
    /// paths to validate individual recipes without a live continent.
    pub fn for_continent(data: &Path, land: &Continent) -> Result<Vec<Self>, WarrenError> {
        let files = DungeonFiles::select(data, &land.map.id, Path::try_exists)?;
        let mut sites = match &files.authored {
            Some(dir) => Self::load_all(dir)?,
            None => Vec::new(),
        };
        // The caves that have a file of their own came with the authored ones.
        if let Some(path) = &files.hollows {
            check_own(&Self::own_hollows(path)?, &sites)?;
        }
        if let Some(path) = &files.delves {
            check_own(&Self::own_delves(path)?, &sites)?;
        }
        sites.extend(files.starters(land)?);
        if let Some(path) = &files.delves {
            sites.extend(Self::delves(path, land)?);
        }
        Ok(sites)
    }

    /// The wildlife survey compares the same terrain with and without the
    /// starter hollows. It must use the same source as the full game.
    pub fn starter_hollows(data: &Path, land: &Continent) -> Result<Vec<Self>, WarrenError> {
        let files = DungeonFiles::select(data, &land.map.id, Path::try_exists)?;
        let mut sites = files.starters(land)?;
        if let Some(path) = &files.hollows {
            sites.extend(load_own(path, &Self::own_hollows(path)?)?);
        }
        Ok(sites)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veridias_authored_dungeons_include_the_cinderwick_openings() {
        let data = solvane_base::repo::data();
        let sources = DungeonFiles::select(&data, "Veridia", Path::try_exists).unwrap();
        let site = Warren::load(&sources.authored.unwrap(), "underways").unwrap();
        assert_eq!(site.id(), "underways");
        assert_eq!(site.file().place, "cinderwick");
        let [market, inn, outskirts @ ..] = site.town_entries() else {
            panic!("expected the market grate and inn hatch");
        };
        assert_eq!(market.pin, "underways_market");
        assert!(market.building.is_none() && !market.barred);
        assert_eq!(inn.pin, "underways_inn");
        assert!(inn.building.is_some() && inn.barred);
        assert_eq!(outskirts.len(), 4);
        assert!(outskirts.iter().all(|e| e.clearing_m.is_some() && !e.barred));
    }

    #[test]
    fn drafts_never_inherit_veridias_dungeons() {
        let data = Path::new("data");
        let draft = DungeonFiles::select(data, "empty_draft", |_| Ok(false)).unwrap();
        assert!(draft.authored.is_none() && draft.hollows.is_none() && draft.delves.is_none());
        let veridia = DungeonFiles::select(data, "Veridia", |_| Ok(false)).unwrap();
        assert_eq!(veridia.authored.unwrap(), data.join("dungeons"));
        assert_eq!(
            veridia.hollows.unwrap(),
            data.join("world/veridia/hollows.json")
        );
        assert_eq!(
            veridia.delves.unwrap(),
            data.join("world/veridia/delves.json")
        );

        let root = data.join("world/frozen_crown");
        let draft = DungeonFiles::select(data, "Frozen_Crown", |p| Ok(!p.ends_with("delves.json")))
            .unwrap();
        assert_eq!(draft.authored.unwrap(), root.join("dungeons"));
        assert_eq!(draft.hollows.unwrap(), root.join("hollows.json"));
        assert!(draft.delves.is_none());
        assert!(DungeonFiles::select(data, "draft", |_| Err(
            std::io::ErrorKind::PermissionDenied.into()
        ))
        .is_err());
    }
}
