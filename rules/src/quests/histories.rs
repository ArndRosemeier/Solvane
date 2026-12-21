//! Tivik's long histories of places: the text behind a topic's "read the full history" link.
//!
//! `data/world/<continent>/histories.json` beside `quests.json`, generated from the world bible
//! (`world_bible/07_histories_of_places.md`, `tools/build_histories.py`). A topic names one by
//! `history`; its reply carries the id and the talk window opens the book.
use super::*;
use std::sync::Arc;

/// One long history of a place.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct History {
    pub id: String,
    pub title: String,
    /// Map places and dungeons it tells of besides the one whose id it shares.
    #[serde(default)]
    pub places: Vec<String>,
    /// The chapter's heading it stands under ("Veridia: the Amber Riverlands").
    pub group: String,
    /// When and what, in one line ("Concord stone over the lower Valen ...").
    pub era: String,
    pub paragraphs: Vec<String>,
    /// Tivik's margin note, drawn last; may be empty.
    #[serde(default)]
    pub note: String,
}

impl History {
    /// Whether this history tells of a map place or dungeon (`id` as the map or bestiary has it).
    pub fn covers(&self, place: &str) -> bool {
        self.id == place || self.places.iter().any(|p| p == place)
    }

    /// Everything Tivik says in it, era, text and note, for searches.
    pub fn text(&self) -> String {
        let mut all = vec![self.era.as_str()];
        all.extend(self.paragraphs.iter().map(String::as_str));
        all.push(&self.note);
        all.join("\n")
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HistoryFile {
    #[serde(default)]
    #[allow(dead_code)]
    note: String,
    histories: Vec<History>,
}

/// A continent's histories by id, shared by every copy of the quest file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Histories(Arc<BTreeMap<String, History>>);

impl Histories {
    /// Reads `histories.json`; a continent without one has none.
    pub fn load(path: &Path) -> Result<Histories, LoadError> {
        if !path.exists() {
            return Ok(Histories::default());
        }
        let text = std::fs::read_to_string(path)
            .map_err(|e| LoadError(format!("{}: cannot read: {e}", path.display())))?;
        let file: HistoryFile = serde_json::from_str(&text)
            .map_err(|e| LoadError(format!("{}: {e}", path.display())))?;
        Self::from_list(file.histories).map_err(|e| LoadError(format!("{}: {}", path.display(), e.0)))
    }

    pub fn from_list(list: Vec<History>) -> Result<Histories, LoadError> {
        let mut map = BTreeMap::new();
        for h in list {
            if h.title.trim().is_empty() || h.paragraphs.iter().all(|p| p.trim().is_empty()) {
                return Err(LoadError(format!("history `{}` has no title or no text", h.id)));
            }
            let id = h.id.clone();
            if map.insert(id.clone(), h).is_some() {
                return Err(LoadError(format!("history `{id}` twice")));
            }
        }
        Ok(Histories(Arc::new(map)))
    }

    pub fn get(&self, id: &str) -> Option<&History> {
        self.0.get(id)
    }

    /// Every history, in id order.
    pub fn iter(&self) -> impl Iterator<Item = &History> {
        self.0.values()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl QuestBook {
    /// Every `history` a topic names is one of the continent's histories.
    pub(super) fn check_histories(&self) -> Result<(), LoadError> {
        for p in &self.file.people {
            for (k, t) in &p.topics {
                if let Some(h) = t.history.as_deref().filter(|h| self.file.histories.get(h).is_none()) {
                    return Err(LoadError(format!(
                        "person `{}`: topic `{k}` names unknown history `{h}`",
                        p.id
                    )));
                }
            }
        }
        Ok(())
    }

    /// The long history behind a reply's link.
    pub fn history(&self, id: &str) -> Option<&History> {
        self.file.histories.get(id)
    }

    pub fn histories(&self) -> &Histories {
        &self.file.histories
    }
}
