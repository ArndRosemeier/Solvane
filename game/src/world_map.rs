//! The world map (M) and the minimap (`systems/MAP.md`).
//!
//! - [`Charting`]: what the character knows of the land. A new character
//!   knows what every citizen knows (`knowledge.json`: the great towns,
//!   roads and rivers, the coast); walking charts the land around the
//!   party (`sight_m`) and the places it comes to. Kept in the character's
//!   save (`CharacterSave::chart`). In co-op every client charts round every
//!   player it sees outdoors. Dungeon plans record only this character's sight.
//! - [`MapArt`]: a background thread that reads the baked tiles
//!   (`assets/map/<world>/`, [`crate::atlas`]) and blends ink and painted
//!   land by the chart, for the map's tiles and the minimap's window. The
//!   main thread only uploads finished pictures, a few a frame.
//! - [`MapUi`]: the map screen (a vellum page in brass: the land, names,
//!   you and your party) and the minimap in its brass dial, on the skin.

mod destination;

use crate::atlas::{self, AtlasMeta, Knowledge, TilePixels, TILE_PX};
use engine::egui::{self, pos2, vec2, Align2, Pos2, Rect, Vec2};
use engine::prelude::*;
use engine::ui_skin::{Glyph, Window};
use solvane_areas::world::WorldMap;
use solvane_base::flat;
use solvane_rules::chart::Chart;
use crate::bodies::Con;
use solvane_rules::quests::{Person, QuestBook, QuestMark};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

// ------------------------------------------------------------------ chart

/// A named place of the map, as the map shows it.
#[derive(Clone, Debug)]
pub struct MapPlace {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub size: Option<String>,
    pub at: [f32; 2],
    pub footprint_m: f32,
    /// Override the usual footprint plus the continent's discovery margin.
    /// A small opening in a busy street has to be approached individually.
    pub discovery_m: Option<f32>,
    /// A camp of a war front.
    pub at_war: bool,
}

impl MapPlace {
    /// How big its name is written: 0 a capital .. 3 a small spot.
    pub fn rank(&self) -> u8 {
        match (self.kind.as_str(), self.size.as_deref()) {
            ("settlement", Some("capital")) => 0,
            ("settlement", Some("town")) => 1,
            ("settlement", _) | ("dungeon", _) | ("way_spire", _) => 2,
            _ => 3,
        }
    }
}

/// What a character knows of the land (see the module doc).
pub struct Charting {
    gates: Vec<GateMark>,
    pub chart: Chart,
    pub know: Knowledge,
    pub places: Vec<MapPlace>,
    /// Region names and where they are written.
    pub regions: Vec<(String, String, [f32; 2])>,
    /// Bumped whenever the chart changes.
    pub gen: u64,
    /// Map rectangles (min x, min z, max x, max z) charted since a
    /// generation, for redrawing only the tiles they touch.
    changes: VecDeque<(u64, [f32; 4])>,
    /// Where each player was last charted from.
    last: HashMap<u8, [f32; 2]>,
}

impl Charting {
    pub fn new(map: &WorldMap, data: &Path) -> Result<Charting, String> {
        let know = Knowledge::load(data, &map.id)?;
        let chart = Chart::new(&map.id, map.bounds, know.chart.cell_m);
        let places = map
            .places
            .iter()
            .filter(|p| p.in_map.is_none() || p.kind == "landmark" || p.kind == "hand_area")
            .map(|p| MapPlace {
                id: p.id.clone(),
                name: p.name.clone(),
                kind: p.kind.clone(),
                size: p.size.clone(),
                at: p.at,
                footprint_m: p.footprint_m.unwrap_or(40.0),
                discovery_m: None,
                at_war: p.outpost.is_some_and(|o| o.at_war()),
            })
            .collect();
        let regions = map
            .charted()
            .map(|r| {
                let at = r.label_at.unwrap_or_else(|| {
                    let o = &r.outline[0];
                    let n = o.len().max(1) as f32;
                    [
                        o.iter().map(|p| p[0]).sum::<f32>() / n,
                        o.iter().map(|p| p[1]).sum::<f32>() / n,
                    ]
                });
                (r.id.clone(), r.name.clone(), at)
            })
            .collect();
        Ok(Charting {
            gates: GateMark::chart(map),
            chart,
            know,
            places,
            regions,
            gen: 1,
            changes: VecDeque::new(),
            last: HashMap::new(),
        })
    }

    /// The character's saved chart, laid over this (empty) one.
    pub fn load(&mut self, saved: &Chart) {
        self.chart.merge_saved(saved);
        self.gen += 1;
        self.changes
            .push_back((self.gen, [f32::MIN, f32::MIN, f32::MAX, f32::MAX]));
    }

    /// The chart to keep in the character's save.
    pub fn save(&self) -> Chart {
        self.chart.to_save()
    }

    /// Whether the character knows `place` (common knowledge or found).
    pub fn knows(&self, place: &MapPlace) -> bool {
        self.know.knows_place(&place.id) || self.chart.places.contains(&place.id)
    }

    /// Whether `place` was found by walking there (not only heard of).
    pub fn found(&self, place: &MapPlace) -> bool {
        self.chart.places.contains(&place.id)
    }

    /// Add discoverable places (e.g. micro-recipe pockets from `pockets.json`)
    /// without touching `map.json` or `knowledge.json`.
    pub fn add_places(&mut self, extra: impl IntoIterator<Item = MapPlace>) {
        for p in extra {
            if !self.places.iter().any(|old| old.id == p.id) {
                self.places.push(p);
            }
        }
    }

    /// Charts the land round each player (`who`, feet x and z); returns the
    /// names of places found now.
    pub fn update(&mut self, players: &[(u8, [f32; 2], f32)]) -> Vec<String> {
        self.update_found(players)
            .into_iter()
            .map(|(_, name)| name)
            .collect()
    }

    /// Charts the land round each player (`who`, feet x and z, and metres its
    /// detection adds to `sight_m`); returns `(id, name)` for every place newly
    /// added to the character's chart.
    pub fn update_found(&mut self, players: &[(u8, [f32; 2], f32)]) -> Vec<(String, String)> {
        let rules = self.know.chart.clone();
        let mut found = vec![];
        for &(who, at, detection) in players {
            let sight = rules.sight_m + detection.max(0.0);
            // Every 8 m is enough: the sight circle is far wider.
            if self.last.get(&who).is_some_and(|l| flat::dist(l, at) < 8.0) {
                continue;
            }
            self.last.insert(who, at);
            let new = self.chart.reveal_disc(at[0], at[1], sight);
            if !new.is_empty() {
                let r = sight + rules.cell_m;
                self.changed([at[0] - r, at[1] - r, at[0] + r, at[1] + r]);
            }
            for p in &self.places {
                if self.chart.places.contains(&p.id) {
                    continue;
                }
                let d = flat::dist(p.at, at);
                if d <= p.discovery_m.unwrap_or(p.footprint_m + rules.place_m) {
                    found.push((p.id.clone(), p.name.clone(), p.at, p.footprint_m));
                }
            }
        }
        let mut added = vec![];
        for (id, name, at, r) in found {
            if self.chart.places.insert(id.clone()) {
                self.chart.reveal_disc(at[0], at[1], r);
                let r = r + self.know.chart.cell_m;
                self.changed([at[0] - r, at[1] - r, at[0] + r, at[1] + r]);
                added.push((id, name));
            }
        }
        added
    }

    /// Marks a place found by other means than passing near it (a wonder
    /// seen in a cave): it goes on the chart with the land round it.
    /// Returns whether it is new.
    pub fn mark_found(&mut self, id: &str, at: [f32; 2], radius_m: f32) -> bool {
        if !self.chart.places.insert(id.to_string()) {
            return false;
        }
        self.chart.reveal_disc(at[0], at[1], radius_m);
        let r = radius_m + self.know.chart.cell_m;
        self.changed([at[0] - r, at[1] - r, at[0] + r, at[1] + r]);
        true
    }

    /// The cheat menu's "Reveal the map": every cell charted and every
    /// place found (kept in the character's save like any charting).
    pub fn reveal_all(&mut self) {
        self.chart.reveal_all();
        for p in &self.places {
            self.chart.places.insert(p.id.clone());
        }
        self.changed([f32::MIN, f32::MIN, f32::MAX, f32::MAX]);
    }

    fn changed(&mut self, rect: [f32; 4]) {
        self.gen += 1;
        self.changes.push_back((self.gen, rect));
        while self.changes.len() > 512 {
            self.changes.pop_front();
        }
    }

    /// Whether anything charted after `gen` touches the map rectangle.
    pub fn touched_since(&self, gen: u64, rect: [f32; 4]) -> bool {
        if self.changes.front().is_some_and(|c| c.0 > gen + 1)
            && gen + (self.changes.len() as u64) < self.gen
        {
            return true; // older than what is remembered
        }
        self.changes
            .iter()
            .rev()
            .take_while(|c| c.0 > gen)
            .any(|(_, r)| r[0] <= rect[2] && r[2] >= rect[0] && r[1] <= rect[3] && r[3] >= rect[1])
    }
}

// ------------------------------------------------------------------ art

mod interior;
pub use interior::Floor;
mod peril;
pub use peril::Peril;
mod gm;
pub use gm::GmSource;
mod gm_ui;
pub use gm_ui::{GmMap, GmMob, Overlay};

enum Job {
    Peril {
        survey: Arc<Peril>,
        viewer: u32,
    },
    Interior {
        floor: Floor,
        centre: [f32; 2],
    },
    Tile {
        level: usize,
        col: usize,
        row: usize,
        chart: Arc<Chart>,
        gen: u64,
    },
    Window {
        level: usize,
        centre: [f32; 2],
        chart: Arc<Chart>,
        gen: u64,
    },
}

/// A finished picture from the art thread.
pub enum Done {
    Peril {
        img: egui::ColorImage,
        viewer: u32,
    },
    Interior {
        floor: Floor,
        centre: [f32; 2],
        img: egui::ColorImage,
    },
    Tile {
        level: usize,
        col: usize,
        row: usize,
        gen: u64,
        img: egui::ColorImage,
    },
    Window {
        level: usize,
        centre: [f32; 2],
        gen: u64,
        img: egui::ColorImage,
    },
}

/// Pixels on a side of the minimap's window.
pub const WINDOW_PX: usize = 512;

/// The map's art: baked tiles read and blended on a background thread.
pub struct MapArt {
    pub meta: AtlasMeta,
    jobs: Sender<Job>,
    done: Receiver<Done>,
}

impl MapArt {
    /// Starts the art thread for the atlas in `dir`.
    pub fn start(dir: PathBuf) -> Result<MapArt, String> {
        let meta = AtlasMeta::load(&dir)?;
        // Every tile must be there (no silent gaps in the map).
        for (level, l) in meta.levels.iter().enumerate() {
            for r in 0..l.rows {
                for c in 0..l.cols {
                    for layer in ["painted", "ink"] {
                        let p = atlas::tile_path(&dir, layer, level, c, r);
                        if !p.exists() {
                            return Err(format!("world map tile missing: {}", p.display()));
                        }
                    }
                }
            }
        }
        let (jobs, rx) = channel::<Job>();
        let (tx, done) = channel::<Done>();
        let m = meta.clone();
        engine::parallel::spawn_background("world map art", move || {
            let mut cache = TileCache::new(dir, 64);
            while let Ok(job) = rx.recv() {
                // Only the newest window matters: skip the stale ones.
                let out = match job {
                    Job::Peril { survey, viewer } => Done::Peril {
                        img: survey.paint(viewer),
                        viewer,
                    },
                    Job::Interior { mut floor, centre } => Done::Interior {
                        img: floor.paint(centre),
                        floor,
                        centre,
                    },
                    Job::Tile {
                        level,
                        col,
                        row,
                        chart,
                        gen,
                    } => {
                        let (ink, painted) = match (
                            cache.get("ink", level, col, row),
                            cache.get("painted", level, col, row),
                        ) {
                            (Ok(a), Ok(b)) => (a, b),
                            (Err(e), _) | (_, Err(e)) => {
                                crate::glog!("solvane: world map: {e}");
                                continue;
                            }
                        };
                        let rgba = compose_fast(&m, level, col, row, &ink, &painted, &chart);
                        // Premultiplied here, not on the main thread.
                        let img =
                            egui::ColorImage::from_rgba_unmultiplied([TILE_PX, TILE_PX], &rgba);
                        Done::Tile {
                            level,
                            col,
                            row,
                            gen,
                            img,
                        }
                    }
                    Job::Window {
                        level,
                        centre,
                        chart,
                        gen,
                    } => {
                        let rgba = window(&m, &mut cache, level, centre, &chart);
                        let img =
                            egui::ColorImage::from_rgba_unmultiplied([WINDOW_PX, WINDOW_PX], &rgba);
                        Done::Window {
                            level,
                            centre,
                            gen,
                            img,
                        }
                    }
                };
                if tx.send(out).is_err() {
                    break;
                }
            }
        })
        .map_err(|e| format!("world map thread: {e}"))?;
        Ok(MapArt { meta, jobs, done })
    }

    pub fn tile(&self, level: usize, col: usize, row: usize, chart: Arc<Chart>, gen: u64) {
        let _ = self.jobs.send(Job::Tile {
            level,
            col,
            row,
            chart,
            gen,
        });
    }

    pub fn window(&self, level: usize, centre: [f32; 2], chart: Arc<Chart>, gen: u64) {
        let _ = self.jobs.send(Job::Window {
            level,
            centre,
            chart,
            gen,
        });
    }

    pub fn finished(&self) -> Vec<Done> {
        self.done.try_iter().collect()
    }

    /// A level's tile's map rectangle (min x, min z, max x, max z).
    pub fn tile_rect(&self, level: usize, col: usize, row: usize) -> [f32; 4] {
        let m = self.meta.levels[level].m_per_px * TILE_PX as f32;
        let (x, z) = (
            self.meta.bounds[0] + col as f32 * m,
            self.meta.bounds[1] + row as f32 * m,
        );
        [x, z, x + m, z + m]
    }
}

struct TileCache {
    dir: PathBuf,
    cap: usize,
    tiles: HashMap<(&'static str, usize, usize, usize), Arc<TilePixels>>,
    order: VecDeque<(&'static str, usize, usize, usize)>,
}

impl TileCache {
    fn new(dir: PathBuf, cap: usize) -> Self {
        TileCache {
            dir,
            cap,
            tiles: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn get(
        &mut self,
        layer: &'static str,
        level: usize,
        col: usize,
        row: usize,
    ) -> Result<Arc<TilePixels>, String> {
        let key = (layer, level, col, row);
        if let Some(t) = self.tiles.get(&key) {
            return Ok(t.clone());
        }
        let t = Arc::new(atlas::read_tile(&atlas::tile_path(
            &self.dir, layer, level, col, row,
        ))?);
        self.tiles.insert(key, t.clone());
        self.order.push_back(key);
        while self.order.len() > self.cap {
            if let Some(k) = self.order.pop_front() {
                self.tiles.remove(&k);
            }
        }
        Ok(t)
    }
}

/// [`atlas::compose`], but a tile with nothing charted near it is its ink.
fn compose_fast(
    meta: &AtlasMeta,
    level: usize,
    col: usize,
    row: usize,
    ink: &TilePixels,
    painted: &TilePixels,
    chart: &Chart,
) -> Vec<u8> {
    let m = meta.levels[level].m_per_px * TILE_PX as f32;
    let (x0, z0) = (
        meta.bounds[0] + col as f32 * m,
        meta.bounds[1] + row as f32 * m,
    );
    let pad = chart.cell_m * 2.0;
    let (c0, r0) = chart.cell_of(x0 - pad, z0 - pad);
    let (c1, r1) = chart.cell_of(x0 + m + pad, z0 + m + pad);
    let any = (r0..=r1).any(|r| (c0..=c1).any(|c| chart.seen(c, r)));
    if !any {
        let mut out = vec![255u8; TILE_PX * TILE_PX * 4];
        for (k, px) in ink.chunks(3).enumerate() {
            out[k * 4..k * 4 + 3].copy_from_slice(px);
        }
        return out;
    }
    atlas::compose(meta, level, col, row, ink, painted, chart)
}

/// The minimap's window: `WINDOW_PX` square of a level round `centre`.
fn window(
    meta: &AtlasMeta,
    cache: &mut TileCache,
    level: usize,
    centre: [f32; 2],
    chart: &Chart,
) -> Vec<u8> {
    let l = &meta.levels[level];
    let m = l.m_per_px;
    let half = WINDOW_PX as f32 * 0.5 * m;
    let (ox, oz) = (centre[0] - half, centre[1] - half);
    let mut out = vec![255u8; WINDOW_PX * WINDOW_PX * 4];
    let mut tiles: HashMap<(usize, usize), Option<(Arc<TilePixels>, Arc<TilePixels>)>> =
        HashMap::new();
    for j in 0..WINDOW_PX {
        let z = oz + (j as f32 + 0.5) * m;
        for i in 0..WINDOW_PX {
            let x = ox + (i as f32 + 0.5) * m;
            let (px, py) = ((x - meta.bounds[0]) / m, (z - meta.bounds[1]) / m);
            let k = (j * WINDOW_PX + i) * 4;
            if px < 0.0 || py < 0.0 {
                out[k..k + 3].copy_from_slice(&[40, 70, 80]);
                continue;
            }
            let (px, py) = (px as usize, py as usize);
            let (c, r) = (px / TILE_PX, py / TILE_PX);
            if c >= l.cols || r >= l.rows {
                out[k..k + 3].copy_from_slice(&[40, 70, 80]);
                continue;
            }
            let t = tiles.entry((c, r)).or_insert_with(|| {
                match (
                    cache.get("ink", level, c, r),
                    cache.get("painted", level, c, r),
                ) {
                    (Ok(a), Ok(b)) => Some((a, b)),
                    _ => None,
                }
            });
            let Some((ink, painted)) = t else { continue };
            let s = ((py % TILE_PX) * TILE_PX + px % TILE_PX) * 3;
            let a = [ink[s], ink[s + 1], ink[s + 2]];
            let b = [painted[s], painted[s + 1], painted[s + 2]];
            let v = atlas::reveal(chart, x, z);
            out[k..k + 3].copy_from_slice(&atlas::blend(a, b, v));
        }
    }
    out
}

// ------------------------------------------------------------------ ui

/// What the map and minimap draw this frame besides the land.
pub struct MapView<'a> {
    /// The player's feet (x, z) and heading (Engine yaw, degrees).
    pub me: [f32; 2],
    /// Local player's unrecovered stone after release, including storey.
    pub grave: Option<[f32; 3]>,
    pub yaw_deg: f32,
    /// The party's other members (x, z).
    pub party: &'a [[f32; 2]],
    /// The foes the player has noticed (`noticing.rs`).
    pub foes: &'a [crate::noticing::FoeMark],
    /// The region and named place the player is in.
    pub region: &'a str,
    pub site: Option<&'a str>,
    /// The hour of the day (0..24).
    pub hour: f32,
    /// The day, counted from 1.
    pub day: u32,
    /// The world event to be found out there.
    pub event: Option<crate::events::EventMark<'a>>,
    /// Where the followed quest goes on, if that is a hunt or takes a dungeon's ways.
    pub goal: Option<MapGoal>,
    /// Named townsfolk standing near: where, who and what they do.
    pub people: &'a [MapPerson<'a>],
    /// The war fronts, as they stand.
    pub fronts: &'a [crate::front_ui::FrontMark<'a>],
    /// The GM switch is on: the map shows the GM layers (`gm_ui.rs`).
    pub gm: bool,
    /// With it, every living mob (filled only while the map is open).
    pub gm_mobs: &'a [GmMob],
}

/// The next stop of the followed quest that no person stands for.
pub struct MapGoal {
    pub name: String,
    /// How far, and by which entrance.
    pub how: String,
    /// Where to go now: the next bend, the door, or the place itself.
    pub spot: [f32; 2],
    /// What the world map marks.
    pub mark: [f32; 2],
}

/// A named person on the map and minimap.
/// Construct via MapPerson::live for play, or MapPerson::new for catalogue checks.
pub struct MapPerson<'a> {
    at: [f32; 2],
    name: &'a str,
    destination: Option<&'a str>,
    /// Where they live, for a contact too far off to stand in the world.
    town: Option<&'a str>,
    sign: Option<QuestMark>,
    /// The colour of their work for this player, as a creature of its level has.
    con: Con,
    role: Role,
    my_trainer: bool,
    independent: bool,
}

impl<'a> MapPerson<'a> {
    pub fn new(
        rules: &solvane_rules::Rules,
        book: &'a QuestBook,
        id: &str,
        at: [f32; 2],
        my_hall: Option<&str>,
    ) -> Option<Self> {
        let person = book.person(id)?;
        Some(Self::at_post(person, at, my_hall, Role::of(rules, book, person)?))
    }

    fn at_post(person: &'a Person, at: [f32; 2], hall: Option<&str>, role: Role) -> Self {
        Self {
            at,
            name: &person.name,
            destination: None,
            town: None,
            sign: None,
            con: Con::White,
            role,
            independent: person.independent_merchant(),
            // Only trainers have halls. Keep the highlight even if a master gives quests.
            my_trainer: hall.is_some() && person.hall.as_deref() == hall,
        }
    }

    /// The live map includes active speakers even when they offer no other service.
    pub fn live(
        rules: &solvane_rules::Rules,
        book: &'a QuestBook,
        id: &str,
        at: [f32; 2],
        hall: Option<&str>,
        kit: &crate::host::Kit,
        day: u64,
        contact: Option<&str>,
        show_locked: bool,
    ) -> Option<Self> {
        let person = book.person(id)?;
        // Whoever the player follows is shown, their job open yet or not.
        let show_locked = show_locked || contact == Some(id);
        let sign = book.quest_mark(&kit.quests, kit.quest_access(day), id, show_locked);
        let role = match sign {
            None => Role::service(rules, person)?,
            Some(QuestMark::Locked) => Role::service(rules, person).unwrap_or(Role::Quest),
            // A shop is a shop again once its errands are far below the player.
            Some(_) if work_con(rules, sign, kit.level) == Con::Grey && contact != Some(id) => {
                Role::service(rules, person).unwrap_or(Role::Quest)
            }
            Some(_) => Role::Quest,
        };
        let mut pin = Self::at_post(person, at, hall, role);
        if role == Role::Quest {
            pin.sign = sign;
            pin.con = work_con(rules, sign, kit.level);
        }
        pin.destination = (contact == Some(id)).then_some(person.post.as_str());
        Some(pin)
    }

    /// The contact at their home on the map, while they are too far off to stand in the world.
    pub fn afar(rules: &solvane_rules::Rules, book: &'a QuestBook, home: &'a crate::host::QuestHome, kit: &crate::host::Kit, day: u64) -> Option<Self> {
        let person = book.person(&home.person)?;
        let mut pin = Self::at_post(person, home.at, None, Role::Quest);
        pin.sign = book.quest_mark(&kit.quests, kit.quest_access(day), &person.id, true);
        pin.con = work_con(rules, pin.sign, kit.level);
        pin.destination = Some(person.post.as_str());
        pin.town = Some(&home.place);
        Some(pin)
    }

    fn symbol(&self, ui: &engine::ui_skin::SkinUi, p: Pos2) {
        let (glyph, style) = match self.sign {
            Some(QuestMark::Talk) => ("?", "quest_talk"),
            Some(QuestMark::Return) => ("?", "quest_return"),
            Some(QuestMark::Locked) => ("!", "quest_locked"),
            Some(QuestMark::Offer(_)) => {
                let [r, g, b] = self.con.srgb();
                ui.label_colored(p, Align2::CENTER_CENTER, "!", "quest_offer", egui::Color32::from_rgb(r, g, b));
                return;
            }
            None => return ui.map_pin(p, MapPin::Quest, 1.),
        };
        ui.label(p, Align2::CENTER_CENTER, glyph, style);
    }

    /// The lit brass stud crowns the familiar pin without adding a clickable widget.
    fn draw(&self, ui: &engine::ui_skin::SkinUi, p: Pos2, size: f32, hover: Option<Pos2>) -> bool {
        let size = if self.my_trainer {
            (size + 4.0).max(20.0)
        } else {
            size
        };
        let crown = p - vec2(0.0, size * 0.5);
        if self.my_trainer {
            ui.pips(crown, 1, 1);
        }
        if self.sign.is_some() {
            self.symbol(ui, p);
        } else {
            person_pin(ui, p, self.role, size, 1.0);
        }
        hover.is_some_and(|h| {
            (h - p).length() < (size * 0.5).max(9.0)
                || (self.my_trainer && (h - crown).length() < 7.0)
        })
    }
}

/// The colour of an offer for a player of `level`; of any other sign, white.
fn work_con(rules: &solvane_rules::Rules, sign: Option<QuestMark>, level: u32) -> Con {
    match sign {
        Some(QuestMark::Offer(quest)) => Con::between(rules, level, quest),
        _ => Con::White,
    }
}

/// What a named person is there for, as the map shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// Gives or takes back a quest: the gold quest mark.
    Quest,
    Merchant,
    /// A guild master who trains a class.
    Trainer,
    Banker,
    Innkeeper,
    GraveKeeper,
    GateKeeper,
    Historian,
    Resident,
}

impl Role {
    /// A person's role from the quest book (quests win over trade, trade
    /// over a service). None: nobody the map shows.
    fn of(rules: &solvane_rules::Rules, book: &QuestBook, p: &Person) -> Option<Role> {
        if book.gives_quests(&p.id) {
            return Some(Role::Quest);
        }
        Self::service(rules, p)
    }

    fn service(rules: &solvane_rules::Rules, p: &Person) -> Option<Role> {
        if p.trade.is_some() {
            return Some(Role::Merchant);
        }
        if p.post == "archive" {
            return Some(Role::Historian);
        }
        if p.serves.is_none() && p.venue().is_some() && !p.topics.is_empty() {
            return Some(Role::Resident);
        }
        let kind = p.serves.as_deref()?;
        if rules.service(kind).ok()?.gate.is_some() {
            return Some(Role::GateKeeper);
        }
        match kind {
            "trainer" => Some(Role::Trainer),
            "banker" => Some(Role::Banker),
            "innkeeper" => Some(Role::Innkeeper),
            "grave_keeper" => Some(Role::GraveKeeper),
            _ => None,
        }
    }

    /// Use the portal glyph for public gates. None uses the gold quest mark.
    fn icon(self) -> Option<&'static str> {
        Some(match self {
            Role::Quest => return None,
            Role::Merchant => "img/map/npc/merchant.webp",
            Role::Trainer => "img/map/npc/trainer.webp",
            Role::Banker => "img/map/npc/banker.webp",
            Role::Innkeeper => "img/map/npc/innkeeper.webp",
            Role::GraveKeeper => "img/map/npc/grave_keeper.webp",
            Role::GateKeeper => "icons/menu/gate.webp",
            Role::Historian => "icons/menu/journal.webp",
            Role::Resident => "icons/menu/voice.webp",
        })
    }

    /// What the tooltip says they do.
    fn noun(self) -> &'static str {
        match self {
            Role::Quest => "quest",
            Role::Merchant => "merchant",
            Role::Trainer => "guild master",
            Role::Banker => "banker",
            Role::Innkeeper => "innkeeper",
            Role::GraveKeeper => "grave keeper",
            Role::GateKeeper => "public gates",
            Role::Historian => "historian",
            Role::Resident => "resident",
        }
    }

    const ALL: [Role; 9] = [
        Role::Quest,
        Role::Merchant,
        Role::Trainer,
        Role::Banker,
        Role::Innkeeper,
        Role::GraveKeeper,
        Role::GateKeeper,
        Role::Historian,
        Role::Resident,
    ];
}

/// Draws a person's pin at `p`, `size` across for a picture pin.
fn person_pin(ui: &engine::ui_skin::SkinUi, p: Pos2, role: Role, size: f32, alpha: f32) {
    match role.icon() {
        None => ui.map_pin(p, MapPin::Quest, alpha),
        Some(img) => ui.picture(Rect::from_center_size(p, Vec2::splat(size)), img, alpha),
    }
}

// The gate chart is public. At town scale the Circle gets one marker;
// at walking scale every building gets its own, at the actual threshold.
#[derive(Clone, Copy)]
struct GateMark {
    at: [f32; 2],
    name: &'static str,
    individual: bool,
    cluster: bool,
}

impl GateMark {
    fn chart(map: &WorldMap) -> Vec<Self> {
        let mut marks = Vec::new();
        let mut sum = [0., 0.];
        let mut count = 0;
        for s in solvane_areas::embassies::markers(map) {
            let at = s.at();
            if s.hub {
                count += 1;
                sum[0] += at[0];
                sum[1] += at[1];
            }
            marks.push(Self {
                at,
                name: s.destination_name(),
                individual: s.hub,
                cluster: false,
            });
        }
        if count > 0 {
            marks.push(Self {
                at: sum.map(|x| x / count as f32),
                name: "Circle of Nations",
                individual: false,
                cluster: true,
            });
        }
        marks
    }

    fn visible(self, detail: bool) -> bool {
        (!self.individual || detail) && (!self.cluster || !detail)
    }

    fn draw(
        self,
        ui: &SkinUi<'_>,
        p: Pos2,
        size: f32,
        hover: Option<Pos2>,
        tip: &mut Option<(Pos2, String)>,
    ) {
        person_pin(ui, p, Role::GateKeeper, size, 1.);
        ui.pips(p - vec2(0., size * 0.5), 1, 1);
        if hover.is_some_and(|h| (h - p).length() < size * 0.57) {
            let label = if self.cluster {
                self.name.to_owned()
            } else if self.name == "Sylvaris" {
                "Gate to Sylvaris outskirts".to_owned()
            } else {
                format!("Gate to {}", self.name)
            };
            *tip = Some((p, label));
        }
    }
}

impl Charting {
    fn gate_dial(
        &self,
        ui: &SkinUi<'_>,
        centre: Pos2,
        me: [f32; 2],
        metres: f32,
        tip: &mut Option<(Pos2, String)>,
    ) {
        let detail = metres == MINI_RADII_M[0];
        let mut rim = None;
        for &gate in &self.gates {
            let delta = vec2(gate.at[0] - me[0], gate.at[1] - me[1]);
            let d = delta.length();
            let offset = delta * (MINI_RADIUS / metres);
            if offset.length() < MINI_RADIUS - 8. {
                if gate.visible(detail) {
                    gate.draw(
                        ui,
                        centre + offset,
                        if gate.individual { 17. } else { 24. },
                        ui.pointer(),
                        tip,
                    );
                }
            } else if gate.visible(false) && d < 550. {
                rim = Some((gate, delta));
            }
        }
        if let Some((gate, delta)) = rim {
            let out = delta.normalized();
            let deg = crate::attractions::screen_bearing([out.x, out.y]);
            ui.map_pin(centre + out * (MINI_RADIUS + 9.), MapPin::Pointer(deg), 1.);
            gate.draw(
                ui,
                centre + out * (MINI_RADIUS - 17.),
                23.,
                ui.pointer(),
                tip,
            );
        }
    }
}

/// The named destination is drawn separately after every other marker.
/// Give quests priority over ordinary services and over quests far below the
/// player, then keep the trainer visible.
fn sorted_people<'a>(people: &'a [MapPerson<'a>]) -> Vec<&'a MapPerson<'a>> {
    let mut list: Vec<&MapPerson> = people.iter().filter(|m| m.destination.is_none()).collect();
    list.sort_by_key(|m| (m.my_trainer, m.role == Role::Quest && m.con != Con::Grey, m.independent));
    list
}

/// The tooltip line for a person.
fn person_tip(m: &MapPerson) -> String {
    let noun = match (m.my_trainer, m.role) {
        _ if m.sign == Some(QuestMark::Talk) => "quest conversation",
        _ if m.sign == Some(QuestMark::Return) => "ready to turn in",
        _ if m.sign == Some(QuestMark::Locked) => "locked quest",
        (true, Role::Trainer) => "your guild master",
        (_, Role::Merchant) if m.independent => "merchant, trades with everyone",
        _ => m.role.noun(),
    };
    if let Some(QuestMark::Offer(level)) = m.sign {
        return format!("{} ({noun}, level {level})", m.name);
    }
    format!("{} ({noun})", m.name)
}

// On Veridia these frame a town (448 m across) and a street (28 m).
const NEAR_ZOOM: f32 = 32.;
const MAX_ZOOM: f32 = 512.;

fn map_fit(b: [f32; 4], vp: Rect) -> f32 {
    ((b[2] - b[0]) / vp.width()).max((b[3] - b[1]) / vp.height())
}

fn town_icon_size(zoom: f32) -> f32 {
    (10.0 + zoom * 3.0).min(30.0)
}

/// One scale division, in metres. Keep both divisions on the page even at street scale.
fn scale_step(mpu: f32) -> f32 {
    [1., 2., 5., 10., 20., 50., 100., 250., 500., 1000., 2000.]
        .into_iter()
        .find(|m| m / mpu >= 100.)
        .unwrap_or(2000.)
}

/// The minimap's zoom steps: metres from its middle to its rim.
const MINI_RADII_M: [f32; 3] = [140.0, 260.0, 480.0];
const MINI_RADIUS: f32 = 88.0;
/// How far the minimap reaches in from the right edge, its rim and the
/// pointers on it included, in design units: the HUD beside it ends there.
pub const MINIMAP_LEFT: f32 = 246.0;

fn town_icon(kind: &str) -> String {
    if kind == "dungeon" {
        return "img/map/dungeon.webp".into();
    }
    format!("img/map/use/{kind}.webp")
}

/// Collected on the play preparation worker. Town plans arrive later, so
/// include the small set of possible service markers up front.
fn entry_icons(places: &[MapPlace]) -> Vec<String> {
    let markers: std::collections::BTreeSet<_> = places
        .iter()
        .map(icon)
        .chain(Role::ALL.into_iter().filter_map(Role::icon))
        .collect();
    let services = [
        "inn", "smithy", "bakery", "temple", "hall", "market", "stable", "workshop",
    ];
    markers
        .into_iter()
        .map(str::to_owned)
        .chain(services.into_iter().map(town_icon))
        .collect()
}

struct Shown {
    tex: egui::TextureHandle,
    gen: u64,
}

/// The map screen and the minimap.
pub struct MapUi {
    pub art: MapArt,
    survey: Arc<Peril>,
    viewer: u32,
    pub peril_enabled: bool,
    peril_pending: bool,
    wash: Option<(u32, egui::TextureHandle)>,
    ramp: Option<egui::TextureHandle>,
    pub open: bool,
    /// The key that opens it, as its title names it (follows Settings).
    pub key: String,
    skin: Arc<UiSkin>,
    entry_icons: Vec<String>,
    tiles: HashMap<(usize, usize, usize), Shown>,
    /// Tiles asked for and not back yet.
    asked: HashMap<(usize, usize, usize), u64>,
    mini: Option<(egui::TextureHandle, usize, [f32; 2], u64)>,
    mini_asked: Option<([f32; 2], u64, f32)>,
    /// When the minimap's picture was last asked for.
    mini_requested: f32,
    /// The towns' inns, smithies, temples... (set by the game once the
    /// towns are known).
    pub uses: Option<crate::town_uses::TownUses>,
    /// Dungeons and pockets the minimap points to (set by the game once the
    /// dungeons are known; `attractions.rs`).
    pub attractions: crate::attractions::Attractions,
    mini_zoom: usize,
    indoor_zoom: usize,
    indoor: Option<(egui::TextureHandle, Floor, [f32; 2])>,
    indoor_pending: bool,
    /// The map screen's view: middle (map x, z) and metres per design unit.
    centre: [f32; 2],
    zoom: f32,
    /// The chart as the art thread last got it.
    chart_shared: Option<(u64, Arc<Chart>)>,
    pending: VecDeque<Done>,
    opened_at: f32,
    /// The GM layers (shown only with the GM switch on).
    pub gm: GmMap,
    /// The GM's "reveal everything": tiles are painted from a full chart.
    reveal: bool,
    full_chart: Option<Arc<Chart>>,
}

/// A place on the open world map: where its symbol and name go (`MapUi::screen`).
struct Mark<'p> {
    place: &'p MapPlace,
    at: Pos2,
    icon: Rect,
    name_at: Pos2,
    align: Align2,
    name: Rect,
    style: &'static str,
    alpha: f32,
}

fn grave_pin(ui: &SkinUi<'_>, at: Pos2) {
    named_spot(ui, at, "Grave", 60.);
}

/// A small mark with its name on a plaque over it.
fn named_spot(ui: &SkinUi<'_>, at: Pos2, name: &str, wide: f32) {
    ui.map_pin(at, MapPin::Spot, 1.);
    let plaque = Rect::from_center_size(at - vec2(0., 18.), vec2(wide, 22.));
    ui.glass_panel(plaque, [4.; 4]);
    ui.label(plaque.center(), Align2::CENTER_CENTER, name, "small");
}

/// What there is one of on the minimap: the own gravestone and a world event.
fn single_spots(ui: &SkinUi<'_>, grave: Option<Pos2>, event: Option<Pos2>) {
    if let Some(p) = grave {
        grave_pin(ui, p);
    }
    if let Some(p) = event {
        ui.map_pin(p, MapPin::Spot, 1.3);
    }
}

/// How wide the plaque of an event's name is.
const EVENT_WIDE: f32 = 104.;

impl crate::noticing::FoeMark {
    fn draw(&self, ui: &engine::ui_skin::SkinUi, p: Pos2) {
        if self.vague {
            // Only heard or felt: something is about there.
            let red = egui::Color32::from_rgb(214, 74, 52).gamma_multiply(self.strength);
            ui.label_colored(p, Align2::CENTER_CENTER, "?", "quest_offer", red);
        } else {
            ui.map_pin(p, MapPin::Foe, 0.9 * self.strength);
        }
    }
}

impl MapUi {
    pub fn new(
        assets: &Path,
        world: &str,
        skin: UiSkin,
        survey: Peril,
        gm: GmSource,
        places: &[MapPlace],
    ) -> Result<MapUi, String> {
        let art = MapArt::start(atlas::atlas_dir(assets, world))?;
        let b = art.meta.bounds;
        Ok(MapUi {
            survey: Arc::new(survey),
            viewer: 1,
            peril_enabled: true,
            peril_pending: false,
            wash: None,
            ramp: None,
            art,
            open: false,
            key: crate::top_bar::key_name(crate::options::Action::Map.default_key()),
            skin: Arc::new(skin),
            entry_icons: entry_icons(places),
            tiles: HashMap::new(),
            asked: HashMap::new(),
            mini: None,
            mini_asked: None,
            mini_requested: -1.0e6,
            uses: None,
            attractions: Default::default(),
            mini_zoom: 0,
            indoor_zoom: 1,
            indoor: None,
            indoor_pending: false,
            centre: [(b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5],
            zoom: 1.0,
            chart_shared: None,
            pending: VecDeque::new(),
            opened_at: 0.0,
            gm: GmMap::new(gm),
            reveal: false,
            full_chart: None,
        })
    }

    /// M (as bound in Settings) opens and shuts the map (Escape and the close
    /// button shut its window).
    pub fn keys(&mut self, frame: &Frame, me: [f32; 2], map: Key) {
        self.key = crate::top_bar::key_name(map);
        if frame.ui.ctx().wants_keyboard_input() {
            return;
        }
        if frame.input.pressed(map) {
            self.set_open(!self.open, frame.time, me);
        }
    }

    pub fn set_open(&mut self, open: bool, now: f32, me: [f32; 2]) {
        if open && !self.open {
            self.opened_at = now;
            self.centre = me;
            self.zoom = 1.0;
        }
        self.open = open;
    }

    /// Sets the map screen's zoom from the whole continent to a single street.
    pub fn zoom_to(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(1.0, MAX_ZOOM);
    }

    /// How many map tiles have arrived (verify runs check it).
    pub fn tiles_shown(&self) -> usize {
        self.tiles.len()
    }

    fn shared(&mut self, charting: &Charting) -> Arc<Chart> {
        if self.reveal {
            return self
                .full_chart
                .get_or_insert_with(|| {
                    let mut all = charting.chart.clone();
                    all.reveal_all();
                    Arc::new(all)
                })
                .clone();
        }
        match &self.chart_shared {
            Some((g, c)) if *g == charting.gen => c.clone(),
            _ => {
                let c = Arc::new(charting.chart.clone());
                self.chart_shared = Some((charting.gen, c.clone()));
                c
            }
        }
    }

    /// The GM's "reveal everything": repaint the land from a full chart
    /// (or from the character's own again).
    fn set_reveal(&mut self, on: bool) {
        if on != self.reveal {
            self.reveal = on;
            self.full_chart = None;
            self.tiles.clear();
            self.asked.clear();
            self.mini = None;
        }
    }

    /// The map has a separate skin cache from the combat and menu skins.
    pub fn poll_art(&self, frame: &Frame) -> EngineResult<bool> {
        let paths: Vec<_> = self.entry_icons.iter().map(String::as_str).collect();
        frame.ui.skin(&self.skin, frame.time).poll_preload(&paths)
    }

    /// Build the legend and the dial's procedural materials under cover.
    pub fn warm_minimap(&mut self, frame: &Frame, viewer: u32, enabled: bool) {
        self.upload(frame.ui.ctx(), viewer, enabled, None);
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        ui.dial("warm_minimap", pos2(-3000.0, -3000.0), MINI_RADIUS, 0.0);
    }

    /// Takes the art thread's finished pictures and uploads a few (call
    /// once a frame, before drawing).
    pub fn upload(&mut self, ctx: &egui::Context, viewer: u32, enabled: bool, mut chart: Option<&mut Chart>) {
        self.viewer = viewer;
        self.peril_enabled = enabled;
        if self.ramp.is_none() {
            let pixels = peril::KEY
                .iter()
                .map(|&(_, [r, g, b], _)| egui::Color32::from_rgb(r, g, b))
                .collect();
            let img = egui::ColorImage::new([1, peril::KEY.len()], pixels);
            self.ramp = Some(ctx.load_texture("peril legend", img, egui::TextureOptions::LINEAR));
        }
        if self.open
            && enabled
            && !self.peril_pending
            && self.wash.as_ref().is_none_or(|(level, _)| *level != viewer)
        {
            self.peril_pending = self
                .art
                .jobs
                .send(Job::Peril {
                    survey: self.survey.clone(),
                    viewer: self.viewer,
                })
                .is_ok();
        }
        self.pending.extend(self.art.finished());
        // At most two pictures a frame (a 1 MB copy each).
        for _ in 0..2 {
            let Some(d) = self.pending.pop_front() else {
                break;
            };
            match d {
                Done::Peril { img, viewer } => {
                    self.peril_pending = false;
                    if viewer == self.viewer {
                        let tex = match self.wash.take() {
                            Some((_, mut tex)) => {
                                tex.set(img, egui::TextureOptions::LINEAR);
                                tex
                            }
                            None => ctx.load_texture("peril", img, egui::TextureOptions::LINEAR),
                        };
                        self.wash = Some((viewer, tex));
                    }
                }
                Done::Interior { floor, centre, img } => {
                    self.indoor_pending = false;
                    if let Some(chart) = chart.as_deref_mut() {
                        floor.remember(chart);
                    }
                    let tex = match self.indoor.take() {
                        Some((mut tex, ..)) => {
                            tex.set(img, egui::TextureOptions::LINEAR);
                            tex
                        }
                        None => ctx.load_texture("local floor", img, egui::TextureOptions::LINEAR),
                    };
                    self.indoor = Some((tex, floor, centre));
                }
                Done::Tile {
                    level,
                    col,
                    row,
                    gen,
                    img,
                } => {
                    let key = (level, col, row);
                    // Not asked for (any more): painted before the GM's
                    // reveal was switched.
                    if self.asked.remove(&key).is_none() {
                        continue;
                    }
                    match self.tiles.get_mut(&key) {
                        Some(s) => {
                            s.tex.set(img, egui::TextureOptions::LINEAR);
                            s.gen = gen;
                        }
                        None => {
                            let tex = ctx.load_texture(
                                format!("worldmap-{level}-{col}-{row}"),
                                img,
                                egui::TextureOptions::LINEAR,
                            );
                            self.tiles.insert(key, Shown { tex, gen });
                        }
                    }
                }
                Done::Window {
                    level,
                    centre,
                    gen,
                    img,
                } => {
                    self.mini_asked = None;
                    match &mut self.mini {
                        Some((tex, l, c, g)) => {
                            tex.set(img, egui::TextureOptions::LINEAR);
                            *l = level;
                            *c = centre;
                            *g = gen;
                        }
                        None => {
                            let tex =
                                ctx.load_texture("minimap", img, egui::TextureOptions::LINEAR);
                            self.mini = Some((tex, level, centre, gen));
                        }
                    }
                }
            }
        }
    }

    /// Asks for a tile when it is missing or older than the chart there.
    fn want_tile(&mut self, charting: &Charting, level: usize, col: usize, row: usize) {
        let key = (level, col, row);
        if self.asked.contains_key(&key) || self.asked.len() > 6 {
            return;
        }
        let stale = match self.tiles.get(&key) {
            None => true,
            Some(s) => {
                let r = self.art.tile_rect(level, col, row);
                let pad = charting.know.chart.cell_m * 2.0;
                charting.touched_since(s.gen, [r[0] - pad, r[1] - pad, r[2] + pad, r[3] + pad])
            }
        };
        if stale {
            let chart = self.shared(charting);
            self.art.tile(level, col, row, chart, charting.gen);
            self.asked.insert(key, charting.gen);
        }
    }

    fn request_surface(&mut self, frame: &Frame, charting: &Charting, v: &MapView) {
        let level = 0;
        let m = self.art.meta.levels[level].m_per_px;
        // The picture must cover the whole round window: how far its centre
        // may lag behind the player before it is redrawn (per axis), and the
        // grid its centre snaps to, shrink with the window's radius (at the
        // widest zoom, 480 m of a 512 m half picture, only 28 m are left).
        let half = WINDOW_PX as f32 * 0.5 * m;
        let lag = (half - MINI_RADII_M[self.mini_zoom] - 4.0).clamp(8.0, 72.0);
        let snap = (lag / 1.5).min(48.0);
        let want = [
            (v.me[0] / snap).round() * snap,
            (v.me[1] / snap).round() * snap,
        ];
        let fresh = self.mini.as_ref().is_some_and(|(_, l, c, g)| {
            *l == level
                && (c[0] - v.me[0]).abs() < lag
                && (c[1] - v.me[1]).abs() < lag
                && (*g == charting.gen
                    || !charting.touched_since(
                        *g,
                        [c[0] - 600.0, c[1] - 600.0, c[0] + 600.0, c[1] + 600.0],
                    ))
        });
        let asked_ok = self.mini_asked.is_some_and(|(c, _, t)| {
            (c[0] - want[0]).abs() < 1.0 && (c[1] - want[1]).abs() < 1.0 || frame.time - t < 0.4
        });
        // Walking charts new land every few metres: a picture that is only
        // out of date (not off-centre) is redrawn once a second, not after
        // every step.
        let near = self.mini.as_ref().is_some_and(|(_, l, c, _)| {
            *l == level && (c[0] - v.me[0]).abs() < lag && (c[1] - v.me[1]).abs() < lag
        });
        let recent = frame.time - self.mini_requested < 1.0;
        if !fresh && !asked_ok && !(near && recent) {
            self.mini_requested = frame.time;
            let chart = self.shared(charting);
            self.art.window(level, want, chart, charting.gen);
            self.mini_asked = Some((want, charting.gen, frame.time));
        }
    }

    /// Keep exploring when the player hides the HUD or opens a page.
    pub fn explore(&mut self, floor: &Floor, at: [f32; 2]) {
        self.local_picture(floor, at);
    }

    /// The indoor and outdoor pictures have separate caches and zoom settings.
    /// Never show a delayed worker reply for the wrong storey or gate state.
    fn local_picture(
        &mut self,
        floor: &Floor,
        at: [f32; 2],
    ) -> Option<(egui::TextureId, [f32; 2], f32)> {
        let current = self.indoor.as_ref().filter(|(_, f, _)| floor.same(f));
        let offset = current.map_or(f32::INFINITY, |(_, _, c)| {
            (c[0] - at[0]).abs().max((c[1] - at[1]).abs())
        });
        let moved = current.is_some_and(|(_, prev, _)| floor.moved_from(prev));
        if !self.indoor_pending && (offset > 10. || moved) {
            let centre = at.map(|v| (v / 8.).round() * 8.);
            self.indoor_pending = self
                .art
                .jobs
                .send(Job::Interior {
                    floor: floor.clone(),
                    centre,
                })
                .is_ok();
        }
        current
            .filter(|_| offset + interior::RADII[self.indoor_zoom] <= interior::SPAN / 2.)
            .map(|(tex, _, c)| (tex.id(), *c, interior::SPAN))
    }

    fn attraction_pointers(
        ui: &SkinUi, near: &[crate::attractions::Near<'_>], rm: f32, c: Pos2, r: f32,
        hover: Option<Pos2>, tip: &mut Option<(Pos2, String)>,
    ) {
        let mut pointed: Vec<f32> = Vec::new();
        for n in near.iter().filter(|n| n.distance_m >= rm) {
            if pointed.len() >= crate::attractions::MAX_POINTERS {
                break;
            }
            let deg = crate::attractions::screen_bearing(n.dir);
            // Two in nearly the same direction: the nearer one speaks for both.
            if pointed
                .iter()
                .any(|d| engine::angle::turn_deg(deg, *d).abs() < 12.0)
            {
                continue;
            }
            pointed.push(deg);
            let (s, co) = deg.to_radians().sin_cos();
            let out = vec2(s, -co);
            let a = if n.found { 0.75 } else { 1.0 };
            ui.map_pin(c + out * (r + 9.0), MapPin::Pointer(deg), a);
            let at = c + out * (r - 17.0);
            ui.picture(
                Rect::from_center_size(at, Vec2::splat(24.0)),
                icon(n.place),
                a,
            );
            if hover.is_some_and(|h| {
                (h - at).length() < 13.0 || (h - (c + out * (r + 9.0))).length() < 11.0
            }) {
                *tip = Some((at, n.tip()));
            }
        }
    }

    /// The minimap: a round window onto the chart or the current floor.
    pub fn minimap(
        &mut self,
        frame: &Frame,
        charting: &Charting,
        v: &MapView,
        floor: Option<&Floor>,
    ) {
        let (picture, rm) = if let Some(f) = floor {
            (self.local_picture(f, v.me), interior::RADII[self.indoor_zoom])
        } else {
            self.request_surface(frame, charting, v);
            let span = WINDOW_PX as f32 * self.art.meta.levels[0].m_per_px;
            (
                self.mini
                    .as_ref()
                    .map(|(tex, _, c, _)| (tex.id(), *c, span)),
                MINI_RADII_M[self.mini_zoom],
            )
        };
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, frame.time).design_height(900.0);
        let w = ui.size().x;
        let c = pos2(w - 132.0, 128.0);
        let r = MINI_RADIUS;
        // A click on the window opens the map: through a hit area made
        // before the studs, so they and any window drawn over it come first.
        let open_hit = ui.hit_disc("minimap-open", c, r - 4.0);
        if let Some((tex, centre, span)) = picture {
            let uv = pos2(
                0.5 + (v.me[0] - centre[0]) / span,
                0.5 + (v.me[1] - centre[1]) / span,
            );
            ui.texture_disc(c, r, tex, uv, Vec2::splat(rm / span), 0.0, 1.0);
        } else {
            ui.texture_disc(
                c,
                r,
                egui::TextureId::default(),
                pos2(0.0, 0.0),
                Vec2::ZERO,
                0.0,
                0.0,
            );
        }
        let to = |p: [f32; 2]| -> Option<Pos2> {
            let d = vec2(p[0] - v.me[0], p[1] - v.me[1]) / rm * r;
            (d.length() < r - 6.0 && floor.is_none_or(|f| f.known(p))).then(|| c + d)
        };
        // What one can use in the towns, then quest givers, then foes.
        if let Some(uses) = self.uses.as_mut() {
            uses.poll();
        }
        let hover = ui.pointer();
        let mut tip: Option<(Pos2, String)> = None;
        if let Some(uses) = self.uses.as_ref().filter(|_| floor.is_none()) {
            let size = [26.0, 22.0, 18.0][self.mini_zoom];
            let mut drawn: Vec<Pos2> = Vec::new();
            let mut list: Vec<&crate::town_uses::TownUse> = uses
                .all()
                .iter()
                .filter(|u| self.mini_zoom < 2 || u.major())
                .collect();
            // The main ones win a crowded spot.
            list.sort_by_key(|u| !u.major());
            for u in list {
                let Some(p) = to(u.at) else { continue };
                if drawn.iter().any(|d| (*d - p).length() < size * 0.8) {
                    continue;
                }
                drawn.push(p);
                ui.picture(
                    Rect::from_center_size(p, Vec2::splat(size)),
                    &town_icon(u.kind),
                    1.0,
                );
                if hover.is_some_and(|h| (h - p).length() < size * 0.5) {
                    tip = Some((p, u.name.clone()));
                }
            }
        }
        let pin = [20.0, 18.0, 16.0][self.mini_zoom];
        for m in sorted_people(v.people) {
            let Some(p) = to(m.at) else { continue };
            if m.draw(&ui, p, pin, hover) {
                tip = Some((p, person_tip(m)));
            }
        }
        // Dungeons and pockets: on the minimap within its rim, a pointer on
        // the dial toward those further out (drawn after the dial).
        let near = if floor.is_some() {
            Vec::new()
        } else {
            self.attractions
                .near(charting, v.me, crate::attractions::REACH_M)
        };
        let sym = [24.0, 20.0, 18.0][self.mini_zoom];
        for n in near.iter().filter(|n| n.distance_m < rm) {
            let Some(p) = to(n.place.at) else { continue };
            let a = if n.found { 1.0 } else { 0.8 };
            ui.picture(
                Rect::from_center_size(p, Vec2::splat(sym)),
                icon(n.place),
                a,
            );
            if hover.is_some_and(|h| (h - p).length() < sym * 0.5) {
                tip = Some((p, n.tip()));
            }
        }
        for (f, p) in v.foes.iter().filter_map(|f| Some((f, to(f.at)?))) {
            f.draw(&ui, p);
        }
        if floor.is_none() {
            crate::front_ui::on_minimap(&ui, v.fronts, &to, sym * 1.2, hover, &mut tip);
        }
        for p in v.party.iter().filter_map(|f| to(*f)) {
            ui.map_pin(p, MapPin::Friend, 1.0);
        }
        let grave = v.grave.filter(|at| floor.is_none_or(|f| f.shows(*at)));
        // Under the open sky only: an event has no place in a dungeon's plan.
        let event = v.event.filter(|_| floor.is_none());
        single_spots(&ui, grave.and_then(|[x, _, z]| to([x, z])), event.and_then(|e| to(e.at)));
        ui.map_pin(c, MapPin::You(bearing(v.yaw_deg)), 1.0);
        ui.dial("minimap", c, r, 0.0);
        Self::attraction_pointers(&ui, &near, rm, c, r, hover, &mut tip);
        if floor.is_none() { charting.gate_dial(&ui, c, v.me, rm, &mut tip); }
        let zin = ui.round_button("mini+", c + vec2(78.0, 64.0), 11.0, Glyph::Text("+"), "");
        let zout = ui.round_button("mini-", c + vec2(96.0, 36.0), 11.0, Glyph::Text("-"), "");
        let zoom = if floor.is_some() {
            &mut self.indoor_zoom
        } else {
            &mut self.mini_zoom
        };
        if zin.clicked && *zoom > 0 {
            *zoom -= 1;
        }
        if zout.clicked && *zoom + 1 < MINI_RADII_M.len() {
            *zoom += 1;
        }
        let plaque = where_and_when(&ui, v, c + vec2(0., r + 40.), w);
        if floor.is_none() && self.peril_enabled {
            if let (Some(ramp), Some((_, value))) =
                (&self.ramp, self.survey.read(v.me, self.viewer))
            {
                let t = (value + 0.5) / peril::KEY.len() as f32;
                let mark =
                    Rect::from_center_size(plaque.center_bottom() - vec2(0., 2.), vec2(88., 3.));
                ui.texture(
                    mark,
                    ramp.id(),
                    Rect::from_min_max(pos2(0., t), pos2(1., t)),
                    None,
                    0.92,
                );
                if ui.pointer().is_some_and(|p| plaque.contains(p)) {
                    tip = Some((
                        plaque.left_center(),
                        format!("Peril · {}", peril::KEY[value.round() as usize].0),
                    ));
                }
            }
        }
        destination::dial(&ui, v, floor, c, rm, plaque, &mut tip);
        if floor.is_none() {
            crate::front_ui::gauge(&ui, v.fronts, v.me, plaque.center_bottom() + vec2(0.0, 6.0));
        }
        if let Some((p, name)) = tip {
            let lines: [(&str, &str); 0] = [];
            ui.tooltip(
                ("mini-tip", name.as_str()),
                p + vec2(-250.0, 10.0),
                &engine::ui_skin::Tooltip {
                    title: &name,
                    title_color: None,
                    lines: &lines,
                    width: 200.0,
                },
            );
        }
        if open_hit.clicked {
            self.set_open(true, frame.time, v.me);
        }
        let _ = charting;
    }

    fn legend(&mut self, ui: &engine::ui_skin::SkinUi, lg: Rect) {
        let legend = ui.book("worldmap-legend", lg, false);
        ui.label(
            pos2(lg.center().x, lg.min.y + 30.0),
            Align2::CENTER_CENTER,
            "Legend",
            "ink_label",
        );
        let rows: [(&str, &str); 8] = [
            ("img/map/capital.webp", "City"),
            ("img/map/town.webp", "Town"),
            ("img/map/village.webp", "Village"),
            ("img/map/dungeon.webp", "Dungeon"),
            ("img/map/way_spire.webp", "Way-Spire"),
            ("img/map/star_circle.webp", "Star-Circle"),
            ("img/map/landmark.webp", "Landmark"),
            ("", "You"),
        ];
        for (k, (img, name)) in rows.iter().enumerate() {
            let y = lg.min.y + 66.0 + k as f32 * 35.0;
            let at = pos2(lg.min.x + 46.0, y);
            if img.is_empty() {
                ui.map_pin(at, MapPin::You(0.0), 1.0);
            } else {
                ui.picture(
                    Rect::from_center_size(at + vec2(0.0, -2.0), vec2(34.0, 34.0)),
                    img,
                    1.0,
                );
            }
            ui.label(
                pos2(lg.min.x + 84.0, y),
                Align2::LEFT_CENTER,
                name,
                "ink_minor",
            );
        }
        // Who stands in the towns, by what they do.
        let top = lg.min.y + 66.0 + rows.len() as f32 * 35.0;
        ui.label(
            pos2(lg.center().x, top),
            Align2::CENTER_CENTER,
            "People",
            "ink_label",
        );
        let divider = lg.top() + 550.;
        let stride = (divider - top - 28.0) / Role::ALL.len() as f32;
        for (k, role) in Role::ALL.iter().enumerate() {
            let y = top + 29.0 + k as f32 * stride;
            let at = pos2(lg.min.x + 46.0, y);
            person_pin(ui, at, *role, stride.min(28.0), 1.0);
            let name = match role {
                Role::Quest => "Quest giver",
                Role::Merchant => "Merchant",
                Role::Trainer => "Guild master",
                Role::Banker => "Banker",
                Role::Innkeeper => "Innkeeper",
                Role::GraveKeeper => "Grave keeper",
                Role::GateKeeper => "Public gates",
                Role::Historian => "Historian",
                Role::Resident => "Resident",
            };
            ui.label(
                pos2(lg.min.x + 84.0, y),
                Align2::LEFT_CENTER,
                name,
                "ink_minor",
            );
        }
        let mid = lg.center().x;
        let y = divider;
        ui.ink_rule(
            &legend,
            pos2(lg.left() + 22., y),
            pos2(lg.right() - 22., y),
            0.,
        );
        let toggle = ui.button(
            "map-peril",
            Rect::from_center_size(pos2(mid, y + 30.), vec2(188., 36.)),
            if self.peril_enabled {
                "Peril · On"
            } else {
                "Peril · Off"
            },
            if self.peril_enabled {
                engine::ui_skin::ButtonKind::Primary
            } else {
                engine::ui_skin::ButtonKind::Normal
            },
            true,
        );
        if toggle.clicked {
            self.peril_enabled = !self.peril_enabled;
        }
        if toggle.hovered {
            ui.tooltip(
                "map-peril-help",
                pos2(lg.left() - 268., y),
                &engine::ui_skin::Tooltip {
                    title: "Peril",
                    title_color: None,
                    lines: &[
                        ("Show or hide danger for your level, even in uncharted lands.", "tip"),
                        ("Hover over open ground to judge a hunt. Dungeons have their own dangers.", "quiet"),
                    ],
                    width: 260.,
                },
            );
        }
        if let Some(ramp) = &self.ramp {
            let key = Rect::from_min_size(pos2(lg.left() + 38., y + 59.), vec2(13., 147.));
            ui.texture(
                key,
                ramp.id(),
                Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                None,
                if self.peril_enabled { 0.92 } else { 0.32 },
            );
            for (i, (name, _, _)) in peril::KEY.iter().enumerate() {
                let at = pos2(
                    key.right() + 14.,
                    key.top() + (i as f32 + 0.5) * key.height() / peril::KEY.len() as f32,
                );
                ui.label_faded(
                    at,
                    Align2::LEFT_CENTER,
                    name,
                    "ink_minor",
                    if self.peril_enabled { 1. } else { 0.5 },
                );
            }
        }
    }

    /// Under the legend, so neither shortcut covers a pin or takes a drag on the map.
    fn zoom_buttons(&mut self, ui: &SkinUi<'_>, legend: Rect, me: [f32; 2]) {
        for (x, label, zoom, tip) in [
            (-62., "Near me", NEAR_ZOOM, "Zoom in around your position."),
            (62., "World", 1., "Show the whole map."),
        ] {
            let at = legend.center_bottom() + vec2(x, 27.);
            let hit = ui.button(
                ("map-zoom", label),
                Rect::from_center_size(at, vec2(114., 36.)),
                label,
                engine::ui_skin::ButtonKind::Normal,
                true,
            );
            if hit.clicked {
                self.centre = me;
                self.zoom_to(zoom);
            }
            if hit.hovered {
                ui.tooltip(
                    ("map-zoom-tip", label),
                    legend.left_bottom() - vec2(0., 76.),
                    &engine::ui_skin::Tooltip {
                        title: label,
                        title_color: None,
                        lines: &[(tip, "tip")],
                        width: legend.width(),
                    },
                );
            }
        }
    }

    /// The map screen. Returns true while it is open.
    pub fn screen(&mut self, frame: &Frame, charting: &Charting, v: &MapView) -> bool {
        if !self.open {
            return false;
        }
        let b = self.art.meta.bounds;
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, frame.time).design_height(900.0);
        let size = ui.size();
        let win = ui.window(
            Window::bare("worldmap", Rect::from_min_size(pos2(0.0, 0.0), size)).no_close_button().dim(1.0),
        );
        self.set_reveal(v.gm && self.gm.shows(Overlay::Reveal));
        let (page, gm_panel, legend_w) = Self::layout(b, size, v.gm);
        let book = ui.book("worldmap", page, false);
        let vp = page.shrink(4.0);
        // The view: the whole map at zoom 1.
        let fit = map_fit(b, vp);
        let ctx = frame.ui.ctx().clone();
        let pan = ui.wheel_rect("worldmap-pan", vp);
        let hover = ui.pointer().filter(|p| vp.contains(*p));
        self.pan_zoom(frame, &pan, hover, vp, fit);
        let mpu = fit / self.zoom;
        let zoom = self.zoom;
        // Keep the land in view.
        let (hw, hh) = (vp.width() * 0.5 * mpu, vp.height() * 0.5 * mpu);
        let clamp = |c: f32, lo: f32, hi: f32, half: f32| {
            if hi - lo <= 2.0 * half {
                (lo + hi) * 0.5
            } else {
                c.clamp(lo + half, hi - half)
            }
        };
        self.centre[0] = clamp(self.centre[0], b[0], b[2], hw);
        self.centre[1] = clamp(self.centre[1], b[1], b[3], hh);
        let centre = self.centre;
        let to_ui = |p: [f32; 2]| vp.center() + vec2(p[0] - centre[0], p[1] - centre[1]) / mpu;
        self.draw_land(&ctx, mpu, centre, hw, hh, b, charting, &ui, vp, &to_ui);
        // One translucent sheet under all live ink. Its coordinates are
        // independent of tile LOD, discovery and the pan/zoom cache.
        if let Some((_, tex)) = (self.wash.as_ref())
            .filter(|(level, _)| self.peril_enabled && *level == self.viewer)
        {
            let extent = Rect::from_min_max(to_ui([b[0], b[1]]), to_ui([b[2], b[3]]));
            let full = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
            ui.texture(extent, tex.id(), full, Some(vp), 1.);
        }
        let view = [centre[0] - hw, centre[1] - hh, centre[0] + hw, centre[1] + hh];
        let gm_tip = v.gm.then(|| self.gm_layers(frame, &ui, &book, &pan, hover, vp, mpu, view, v, &to_ui)).flatten();
        ui.page_edges(page, 1.0);
        let age = frame.time - self.opened_at;
        let fade = |start: f32| ((age - start) / 0.5).clamp(0.0, 1.0);
        // Places, biggest first: work out where symbols and names go, so the
        // region names can keep clear of them.
        let marks = Self::place_marks(charting, self.reveal, &vp, zoom, &ui, &fade, &to_ui);
        // Region names (known to all): moved up or down off any place's name
        // and the compass. The GM's region borders name them with their levels.
        let compass_at = page.right_bottom() + vec2(-78.0, -82.0);
        let compass = Rect::from_center_size(compass_at, vec2(140.0, 140.0));
        if zoom < NEAR_ZOOM && !(v.gm && self.gm.shows(Overlay::Regions)) {
            Self::draw_region_names(charting, self.reveal, &ui, &vp, &compass, &marks, &fade, &to_ui);
        }
        let mut hovered: Option<&MapPlace> = None;
        for m in &marks {
            ui.picture(
                m.icon.expand(m.icon.width() * 0.15 / 0.7),
                icon(m.place),
                m.alpha,
            );
            ui.label_faded(m.name_at, m.align, &m.place.name, m.style, m.alpha);
            if hover.is_some_and(|h| (h - m.at).length() < 10.0 || m.name.contains(h)) {
                hovered = Some(m.place);
            }
        }
        // Close in, the towns' usable places where one has been.
        let mut use_tip = self.draw_town_uses(zoom, &vp, charting, &ui, &fade, &hover, &to_ui);
        self.draw_pins(zoom, v, &vp, &ui, hover, &mut use_tip, &to_ui);
        self.draw_titles(&ui, page);
        let lg = Rect::from_min_size(pos2(page.max.x + 34.0, 66.0), vec2(legend_w, 780.0));
        self.legend(&ui, lg);
        self.zoom_buttons(&ui, lg, v.me);
        if let Some(panel) = gm_panel {
            let under = hover.map(|p| self.to_map(p, vp, fit));
            self.gm.panel(&ui, panel, under);
        }
        // The compass: the minimap's brass ring, north up.
        ui.compass_rose("worldmap-compass", compass_at, 44.0, 0.0);
        self.draw_scale(mpu, &page, &ui, &book);
        if let (None, None, Some((p, title, lines))) = (hovered, &use_tip, &gm_tip) {
            let lines: Vec<(&str, &str)> = lines.iter().map(|l| (l.as_str(), "tip")).collect();
            let tip = engine::ui_skin::Tooltip { title, title_color: None, lines: &lines, width: 300.0 };
            ui.tooltip("map-gm-camp", *p + vec2(16.0, 12.0), &tip);
        } else {
            self.draw_tips(&hovered, &use_tip, &pan, &hover, &compass, vp, fit, charting, &ui, &to_ui);
        }
        let close = ui.round_button(
            "map-close",
            ui.at(Anchor::TopRight, vec2(42.0, 38.0)),
            22.0,
            Glyph::Close,
            "",
        );
        ui.label(
            pos2(page.center().x, lg.bottom() + 27.),
            Align2::CENTER_CENTER,
            &format!("{} or Escape closes · wheel zooms · drag moves", self.key),
            "caption",
        );
        if close.clicked || win.closed {
            self.open = false;
        }
        self.open
    }

    /// The page (the map's shape), the GM panel left of it when the GM
    /// switch is on, and the legend's width (it stands to the page's right).
    fn layout(b: [f32; 4], size: Vec2, gm: bool) -> (Rect, Option<Rect>, f32) {
        let aspect = (b[2] - b[0]) / (b[3] - b[1]);
        let legend_w = 238.0;
        let gm_w = if gm { 250.0 + 34.0 } else { 0.0 };
        let ph = 780.0_f32.min((size.x - legend_w - gm_w - 66.).max(1.) / aspect);
        let pw = ph * aspect;
        let left = gm_w + (size.x - gm_w - (pw + 34.0 + legend_w)) * 0.5;
        let page = Rect::from_min_size(pos2(left, 66.0 + (780. - ph) * 0.5), vec2(pw, ph));
        let panel = gm.then(|| Rect::from_min_size(pos2(left - gm_w, 66.0), vec2(250.0, 780.0)));
        (page, panel, legend_w)
    }

    /// Dragging pans and the wheel zooms: on the page itself (not on a
    /// window over it).
    fn pan_zoom(&mut self, frame: &Frame, pan: &engine::ui_skin::Hit, hover: Option<Pos2>, vp: Rect, fit: f32) {
        let Some(p) = hover else { return };
        let ctx = frame.ui.ctx();
        let scroll = pan.wheel.y;
        if scroll.abs() > 0.1 {
            let before = self.to_map(p, vp, fit);
            // Three wheel notches double the scale, three back halve it.
            self.zoom_to(self.zoom * (scroll / 120.).exp2());
            let after = self.to_map(p, vp, fit);
            self.centre[0] += before[0] - after[0];
            self.centre[1] += before[1] - after[1];
        }
        if pan.pressed {
            let d = ctx.input(|i| i.pointer.delta()) / (ctx.screen_rect().height() / 900.0);
            let mpu = fit / self.zoom;
            self.centre[0] -= d.x * mpu;
            self.centre[1] -= d.y * mpu;
        }
    }

    /// The GM layers: washes and marks over the land, and a Ctrl+click on
    /// the page asks to go there. Returns the tooltip of the camp under the
    /// pointer.
    #[allow(clippy::too_many_arguments)]
    fn gm_layers(
        &mut self,
        frame: &Frame,
        ui: &SkinUi<'_>,
        book: &engine::ui_skin::Book,
        pan: &engine::ui_skin::Hit,
        hover: Option<Pos2>,
        vp: Rect,
        mpu: f32,
        view: [f32; 4],
        v: &MapView,
        to_ui: &dyn Fn([f32; 2]) -> Pos2,
    ) -> Option<(Pos2, String, Vec<String>)> {
        let ctx = frame.ui.ctx();
        self.gm.poll(ctx);
        let px_per_unit = ctx.screen_rect().height() / 900.0 * ctx.pixels_per_point();
        self.gm.want(view, mpu, px_per_unit, frame.time);
        self.gm.draw_rasters(ui, vp, to_ui);
        if pan.clicked && ctx.input(|i| i.modifiers.ctrl) {
            if let Some(p) = hover {
                let o = to_ui([0.0, 0.0]);
                self.gm.teleport = Some([(p.x - o.x) * mpu, (p.y - o.y) * mpu]);
            }
        }
        self.gm.draw_marks(ui, book, vp, mpu, hover, v.gm_mobs, to_ui)
    }

    /// The page's title and the hint under it.
    fn draw_titles(&self, ui: &SkinUi<'_>, page: Rect) {
        ui.label(
            page.min + vec2(34.0, 40.0),
            Align2::LEFT_CENTER,
            &crate::top_bar::titled("Map of Veridia", &self.key),
            "ink_title",
        );
        ui.label(
            page.min + vec2(36.0, 76.0),
            Align2::LEFT_CENTER,
            if self.peril_enabled {
                "Hover to judge the peril."
            } else {
                "Charted as you explore."
            },
            "ink_sub",
        );
    }

    /// Close in, the towns' usable places where one has been; the one under the pointer for its tip.
    #[allow(clippy::too_many_arguments)]
    fn draw_town_uses(
        &mut self,
        zoom: f32,
        vp: &Rect,
        charting: &Charting,
        ui: &SkinUi<'_>,
        fade: &dyn Fn(f32) -> f32,
        hover: &Option<Pos2>,
        to_ui: &dyn Fn([f32; 2]) -> Pos2,
    ) -> Option<(Pos2, String)> {
        let mut use_tip: Option<(Pos2, String)> = None;
        if let Some(uses) = self.uses.as_mut() {
            uses.poll();
        }
        if zoom >= 3.0 {
            if let Some(uses) = &self.uses {
                let size = town_icon_size(zoom);
                let mut drawn: Vec<Pos2> = Vec::new();
                for u in uses.all() {
                    let p = to_ui(u.at);
                    if !vp.shrink(12.0).contains(p) || !charting.chart.seen_at(u.at[0], u.at[1]) {
                        continue;
                    }
                    if drawn.iter().any(|d| (*d - p).length() < size * 0.8) {
                        continue;
                    }
                    drawn.push(p);
                    ui.picture(
                        Rect::from_center_size(p, Vec2::splat(size)),
                        &town_icon(u.kind),
                        fade(0.3),
                    );
                    if hover.is_some_and(|h| (h - p).length() < size * 0.5) {
                        use_tip = Some((p, u.name.clone()));
                    }
                }
            }
        }
        if zoom >= 2. {
            for &gate in &charting.gates {
                let p = to_ui(gate.at);
                if gate.visible((to_ui([gate.at[0] + 27., gate.at[1]]) - p).length() > 19.)
                    && vp.shrink(12.).contains(p)
                {
                    gate.draw(ui, p, 20., *hover, &mut use_tip);
                }
            }
        }
        use_tip
    }

    /// Pins: the people you know where they are, the party, and you.
    #[allow(clippy::too_many_arguments)]
    fn draw_pins(
        &mut self,
        zoom: f32,
        v: &MapView<'_>,
        vp: &Rect,
        ui: &SkinUi<'_>,
        hover: Option<Pos2>,
        use_tip: &mut Option<(Pos2, String)>,
        to_ui: &dyn Fn([f32; 2]) -> Pos2,
    ) {
        let pin = (8.0 + zoom * 2.4).min(24.0);
        for m in sorted_people(v.people) {
            let p = to_ui(m.at);
            if vp.contains(p) && m.draw(&ui, p, pin, hover) {
                *use_tip = Some((p, person_tip(m)));
            }
        }
        for f in v.fronts {
            let p = to_ui(f.at);
            if vp.shrink(14.).contains(p) && f.draw(ui, p, (22.0 + zoom * 2.0).min(38.0), hover) {
                *use_tip = Some((p, f.tip()));
            }
        }
        // The party and you.
        for f in v.party {
            let p = to_ui(*f);
            if vp.contains(p) {
                ui.map_pin(p, MapPin::Friend, 1.0);
            }
        }
        if let Some([x, _, z]) = v.grave {
            let at = to_ui([x, z]);
            if vp.shrink(30.).contains(at) {
                grave_pin(ui, at);
            }
        }
        if let Some(e) = &v.event {
            let at = to_ui(e.at);
            if vp.shrink(30.).contains(at) {
                named_spot(ui, at, e.name, EVENT_WIDE);
                if hover.is_some_and(|h| (h - at).length() < 14.) {
                    *use_tip = Some((at, format!("{}: {}", e.name, e.about)));
                }
            }
        }
        let me = to_ui(v.me);
        if vp.contains(me) {
            ui.map_pin(me, MapPin::You(bearing(v.yaw_deg)), 1.0);
        }
        destination::page(ui, v, *vp, to_ui, use_tip);
    }

    /// Tooltips: the peril under the pointer, a town's usable place, or the hovered place's card.
    #[allow(clippy::too_many_arguments)]
    fn draw_tips(
        &mut self,
        hovered: &Option<&MapPlace>,
        use_tip: &Option<(Pos2, String)>,
        pan: &engine::ui_skin::Hit,
        hover: &Option<Pos2>,
        compass: &Rect,
        vp: Rect,
        fit: f32,
        charting: &Charting,
        ui: &SkinUi<'_>,
        to_ui: &dyn Fn([f32; 2]) -> Pos2,
    ) {
        if self.peril_enabled && hovered.is_none() && use_tip.is_none() && !pan.pressed {
            if let Some(p) = hover.filter(|p| !compass.contains(*p)) {
                if let Some((region, value)) =
                    self.survey.read(self.to_map(p, vp, fit), self.viewer)
                {
                    let (rating, _, hint) = peril::KEY[value.round() as usize];
                    let title = charting
                        .regions
                        .get(region)
                        .filter(|(id, _, _)| charting.know.knows_region(id))
                        .map_or("Peril", |(_, name, _)| name.as_str());
                    ui.tooltip(
                        "map-peril-tip",
                        p + vec2(16., 12.),
                        &engine::ui_skin::Tooltip {
                            title,
                            title_color: None,
                            lines: &[(rating, "tip"), (hint, "quiet")],
                            width: 256.,
                        },
                    );
                }
            }
        }
        if let (None, Some((p, name))) = (hovered, &use_tip) {
            let lines: [(&str, &str); 0] = [];
            ui.tooltip(
                ("map-use-tip", name.as_str()),
                *p + vec2(16.0, 12.0),
                &engine::ui_skin::Tooltip {
                    title: name,
                    title_color: None,
                    lines: &lines,
                    width: 220.0,
                },
            );
        }
        if let Some(p) = hovered {
            let kind = place_kind(p);
            let state = if charting.found(p) {
                "Visited"
            } else {
                "Known to all, not yet visited"
            };
            let lines = [(kind.as_str(), "tip"), (state, "quiet")];
            ui.tooltip(
                ("map-tip", p.id.as_str()),
                to_ui(p.at) + vec2(16.0, 12.0),
                &engine::ui_skin::Tooltip {
                    title: &p.name,
                    title_color: None,
                    lines: &lines,
                    width: 260.0,
                },
            );
        }
    }

    /// The land: the coarse level, the fine one when close.
    #[allow(clippy::too_many_arguments)]
    fn draw_land(
        &mut self,
        ctx: &engine::egui::Context,
        mpu: f32,
        centre: [f32; 2],
        hw: f32,
        hh: f32,
        b: [f32; 4],
        charting: &Charting,
        ui: &SkinUi<'_>,
        vp: Rect,
        to_ui: &dyn Fn([f32; 2]) -> Pos2,
    ) {
        // The land: the coarse level, the fine one when close.
        let screen_px_per_unit = ctx.screen_rect().height() / 900.0 * ctx.pixels_per_point();
        let level = if mpu / screen_px_per_unit < 2.6 { 0 } else { 1 };
        let lm = self.art.meta.levels[level].clone();
        let tile_m = lm.m_per_px * TILE_PX as f32;
        let view = [
            centre[0] - hw,
            centre[1] - hh,
            centre[0] + hw,
            centre[1] + hh,
        ];
        let c0 = ((view[0] - b[0]) / tile_m).floor().max(0.0) as usize;
        let r0 = ((view[1] - b[1]) / tile_m).floor().max(0.0) as usize;
        let c1 = (((view[2] - b[0]) / tile_m).ceil() as usize).min(lm.cols);
        let r1 = (((view[3] - b[1]) / tile_m).ceil() as usize).min(lm.rows);
        for row in r0..r1 {
            for col in c0..c1 {
                self.want_tile(charting, level, col, row);
                let rect = self.art.tile_rect(level, col, row);
                let r = Rect::from_min_max(to_ui([rect[0], rect[1]]), to_ui([rect[2], rect[3]]));
                let full = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                if let Some(s) = self.tiles.get(&(level, col, row)) {
                    ui.texture(r, s.tex.id(), full, Some(vp), 1.0);
                } else if level == 0 {
                    // The coarse tile under it until the fine one is here.
                    let tm1 = self.art.meta.levels[1].m_per_px * TILE_PX as f32;
                    let (cc, rr) = (
                        ((rect[0] - b[0]) / tm1) as usize,
                        ((rect[1] - b[1]) / tm1) as usize,
                    );
                    self.want_tile(charting, 1, cc, rr);
                    if let Some(s) = self.tiles.get(&(1, cc, rr)) {
                        let o = self.art.tile_rect(1, cc, rr);
                        let uv = Rect::from_min_max(
                            pos2((rect[0] - o[0]) / tm1, (rect[1] - o[1]) / tm1),
                            pos2((rect[2] - o[0]) / tm1, (rect[3] - o[1]) / tm1),
                        );
                        ui.texture(r, s.tex.id(), uv, Some(vp), 1.0);
                    }
                }
            }
        }
    }

    /// Places, biggest first: where symbols and names go, so the region names can keep clear of them.
    fn place_marks<'p>(charting: &'p Charting, reveal: bool, vp: &Rect, zoom: f32, ui: &SkinUi<'_>, fade: &dyn Fn(f32) -> f32, to_ui: &dyn Fn([f32; 2]) -> Pos2) -> Vec<Mark<'p>> {
        let mut marks: Vec<Mark> = Vec::new();
        for rank in 0..4u8 {
            for place in charting
                .places
                .iter()
                .filter(|p| p.rank() == rank && (reveal || charting.knows(p)))
            {
                let p = to_ui(place.at);
                if !vp.shrink(10.0).contains(p) {
                    continue;
                }
                // Small places only once the map is close enough.
                if rank == 3 && zoom < 1.8 {
                    continue;
                }
                // Once the streets fill the page, leave the market and its pins clear.
                if zoom >= NEAR_ZOOM && place.kind == "settlement" && charting.found(place) {
                    continue;
                }
                let s =
                    [64.0, 50.0, 38.0, 30.0][rank as usize] * (1.0 + (zoom - 1.0) * 0.08).min(1.4);
                let icon_rect = Rect::from_min_size(p - vec2(s * 0.5, s * 0.78), vec2(s, s));
                let style = [
                    "ink_place",
                    "ink_place_small",
                    "ink_minor_map",
                    "ink_small_map",
                ][rank as usize];
                // Names to the right, or to the left near the page's right edge.
                let w = ui.text_width(&place.name, style);
                let h = [24.0, 20.0, 16.0, 15.0][rank as usize];
                let (name_at, align, name) = if p.x + s * 0.5 + 3.0 + w > vp.max.x - 8.0 {
                    let at = p + vec2(-s * 0.5 - 3.0, -s * 0.3);
                    (
                        at,
                        Align2::RIGHT_CENTER,
                        Rect::from_min_size(at - vec2(w, h * 0.5), vec2(w, h)),
                    )
                } else {
                    let at = p + vec2(s * 0.5 + 3.0, -s * 0.3);
                    (
                        at,
                        Align2::LEFT_CENTER,
                        Rect::from_min_size(at - vec2(0.0, h * 0.5), vec2(w, h)),
                    )
                };
                let alpha = fade(0.25 + rank as f32 * 0.12);
                marks.push(Mark {
                    place,
                    at: p,
                    icon: icon_rect.shrink(s * 0.15),
                    name_at,
                    align,
                    name,
                    style,
                    alpha,
                });
            }
        }
        marks
    }

    /// Region names (known to all): moved up or down off any place's name and the compass.
    #[allow(clippy::too_many_arguments)]
    fn draw_region_names(
        charting: &Charting,
        reveal: bool,
        ui: &SkinUi<'_>,
        vp: &Rect,
        compass: &Rect,
        marks: &[Mark<'_>],
        fade: &dyn Fn(f32) -> f32,
        to_ui: &dyn Fn([f32; 2]) -> Pos2,
    ) {
        for (id, name, at) in &charting.regions {
            if !reveal && !charting.know.knows_region(id) {
                continue;
            }
            let text = spaced(name);
            let w = ui.text_width(&text, "ink_region_map");
            let p0 = to_ui(*at);
            let free = |p: Pos2| {
                let r = Rect::from_center_size(p, vec2(w, 22.0));
                vp.shrink(6.0).contains_rect(r)
                    && !compass.intersects(r)
                    && !marks
                        .iter()
                        .any(|m| m.name.intersects(r) || m.icon.intersects(r))
            };
            let p = [0.0, -26.0, 26.0, -52.0, 52.0, -78.0, 78.0]
                .iter()
                .map(|dy| p0 + vec2(0.0, *dy))
                .find(|p| free(*p));
            if let Some(p) = p {
                ui.label_faded(
                    p,
                    Align2::CENTER_CENTER,
                    &text,
                    "ink_region_map",
                    0.8 * fade(0.1),
                );
            }
        }
    }

    /// The scale: two steps of a round length that keeps the bar near 220 px.
    fn draw_scale(&mut self, mpu: f32, page: &Rect, ui: &SkinUi<'_>, book: &engine::ui_skin::Book) {
        let step_m = scale_step(mpu);
        let px = step_m / mpu;
        let bar = page.left_bottom() + vec2(40.0, -38.0);
        let (unit, per) = if step_m >= 1000.0 {
            ("km", 1000.0)
        } else {
            ("m", 1.0)
        };
        for k in 0..=2 {
            let n = k as f32 * step_m / per;
            ui.label(
                bar + vec2(k as f32 * px, -14.0),
                Align2::CENTER_CENTER,
                &format!("{n}"),
                "ink_small",
            );
        }
        ui.label(
            bar + vec2(2.0 * px + 26.0, -14.0),
            Align2::LEFT_CENTER,
            unit,
            "ink_small",
        );
        ui.ink_rule(&book, bar, bar + vec2(2.0 * px, 0.0), 0.0);
        for k in 0..=2 {
            ui.ink_rule(
                &book,
                bar + vec2(k as f32 * px, -5.0),
                bar + vec2(k as f32 * px, 5.0),
                0.0,
            );
        }
    }

    fn to_map(&self, p: Pos2, vp: Rect, fit: f32) -> [f32; 2] {
        let mpu = fit / self.zoom;
        let d = (p - vp.center()) * mpu;
        [self.centre[0] + d.x, self.centre[1] + d.y]
    }
}

/// A map arrow's turn (0 up = north, clockwise) from Engine's yaw (0 faces
/// south, 90 east).
pub fn bearing(yaw_deg: f32) -> f32 {
    (180.0 - yaw_deg).rem_euclid(360.0)
}

fn part_of_day(h: f32) -> &'static str {
    match h as u32 {
        5..=7 => "Dawn",
        8..=11 => "Morning",
        12..=13 => "Midday",
        14..=16 => "Afternoon",
        17..=19 => "Evening",
        20..=21 => "Dusk",
        _ => "Night",
    }
}

/// "Brambleford Vale" as a map writes a region: in spaced capitals.
fn spaced(name: &str) -> String {
    // "Oakhaven & the Pineward March": the town has its own name on the map.
    let name = match name.split_once(" & ") {
        Some((_, rest)) if rest.to_lowercase().starts_with("the ") => rest.to_string(),
        Some((first, _)) => first.to_string(),
        None => name.to_string(),
    };
    name.to_uppercase()
        .chars()
        .map(|c| {
            if c == ' ' {
                "   ".to_string()
            } else {
                format!("{c}\u{2009}")
            }
        })
        .collect::<String>()
        .trim_end()
        .to_string()
}

/// The ink symbol of a place (`game/ui/img/map/`).
pub fn icon(p: &MapPlace) -> &'static str {
    match (p.kind.as_str(), p.size.as_deref(), p.id.as_str()) {
        ("settlement", Some("capital"), _) => "img/map/capital.webp",
        ("settlement", _, "grom_vash") => "img/map/fortress.webp",
        ("settlement", Some("town"), _) => "img/map/town.webp",
        (
            "settlement",
            _,
            "hanging_tree_crossroads" | "scholars_cliff_camp" | "nomad_caravan_oasis",
        ) => "img/map/camp.webp",
        _ if p.at_war => "img/map/camp.webp",
        ("settlement", _, "vanes_crossing") => "img/map/ruin.webp",
        ("settlement", _, _) => "img/map/village.webp",
        ("dungeon", _, _) => "img/map/dungeon.webp",
        ("wonder", _, _) => "img/map/wonder.webp",
        ("way_spire", _, _) => "img/map/way_spire.webp",
        ("star_circle", _, _) => "img/map/star_circle.webp",
        ("camp", _, _) => "img/map/camp.webp",
        (_, _, "lighthouse_of_solarius") => "img/map/lighthouse.webp",
        (_, _, id) if id.contains("bridge") => "img/map/bridge.webp",
        (_, _, id)
            if id.contains("fort")
                || id.contains("aqueduct")
                || id.contains("wall")
                || id.contains("wreck")
                || id.contains("barrow") =>
        {
            "img/map/ruin.webp"
        }
        _ => "img/map/landmark.webp",
    }
}

fn place_kind(p: &MapPlace) -> String {
    match (p.kind.as_str(), p.size.as_deref()) {
        ("settlement", Some("capital")) => "City".into(),
        ("settlement", Some("town")) => "Town".into(),
        ("settlement", _) => "Village".into(),
        ("dungeon", _) => "Dungeon".into(),
        ("way_spire", _) => "Way-Spire".into(),
        ("star_circle", _) => "Star-Circle".into(),
        ("camp", _) => "Camp".into(),
        ("landmark", _) => "Landmark".into(),
        ("pocket", _) => "Wonder".into(),
        ("wonder", _) => "Wonder".into(),
        _ => "Place".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::{person_tip, sorted_people, MapPerson, Role};
    use solvane_rules::quests::QuestBook;
    
    

    #[test]
    fn near_me_frames_the_smithy_and_street_zoom_separates_adjacent_posts() {
        use super::{map_fit, scale_step, town_icon_size, vec2, AtlasMeta, MapUi, MAX_ZOOM, NEAR_ZOOM};
        let dir = solvane_base::repo::assets().join("map/veridia");
        let bounds = AtlasMeta::load(&dir).unwrap().bounds;
        for gm in [false, true] {
            let (page, _, _) = MapUi::layout(bounds, vec2(1600., 900.), gm);
            let vp = page.shrink(4.);
            let fit = map_fit(bounds, vp);
            // From the scales to the smithy in Cinderwick, and back.
            assert!(157. / (fit / NEAR_ZOOM) + town_icon_size(NEAR_ZOOM) < vp.width() / 2.);
            // Street posts can be just 1.5 m apart. Even the larger building tokens fit.
            let mpu = fit / MAX_ZOOM;
            assert!(1.5 / mpu > town_icon_size(MAX_ZOOM));
            for zoom in [1., NEAR_ZOOM, MAX_ZOOM] {
                let mpu = fit / zoom;
                let bar = 2. * scale_step(mpu) / mpu;
                assert!(bar > 150. && bar + 100. < vp.width());
            }
        }
    }

    #[test]
    fn embassy_marks_collapse_only_the_hub() {
        let map = solvane_areas::world::WorldMap::load(
            solvane_base::repo::data(), "veridia"
        ).unwrap();
        let marks = super::GateMark::chart(&map);
        assert_eq!(marks.iter().filter(|m| m.visible(true)).count(), 18);
        assert_eq!(marks.iter().filter(|m| m.visible(false)).count(), 10);
        assert!(marks.iter().any(|m| m.name == "Sylvaris" && m.individual));
    }

    #[test]
    fn minimap_preloads_its_own_markers_once() {
        let hollow = super::MapPlace {
            id: "hollow".into(),
            name: "Hollow".into(),
            kind: "dungeon".into(),
            size: None,
            at: [0.; 2],
            footprint_m: 10.,
            discovery_m: None,
            at_war: false,
        };
        let icons = super::entry_icons(&[hollow.clone(), hollow.clone()]);
        for path in Role::ALL
            .into_iter()
            .filter_map(Role::icon)
            .chain([super::icon(&hollow)])
        {
            assert_eq!(icons.iter().filter(|s| s.as_str() == path).count(), 1);
        }
        assert!(icons.contains(&super::town_icon("market")));
        let main = concat!(include_str!("main.rs"), include_str!("play_loop.rs"));
        let entry = main.split_once("map_ui.poll_art(frame)").unwrap().1;
        let covered = entry.split_once("world.hide_loading(").unwrap().0;
        assert!(covered.contains("map_ui.warm_minimap("));
        assert!(!main.contains("img/map/"));
    }

    /// Every named person of Veridia has a function the map can show, and
    /// each function's pin picture is there.
    #[test]
    fn every_named_person_has_a_map_pin() {
        let root = solvane_base::repo::game();
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(root.join("../data/world/veridia/quests.json"), &rules).unwrap();
        for p in book.all_people() {
            assert!(
                MapPerson::new(&rules, &book, &p.id, [0.0; 2], None).is_some(),
                "{} has nothing the map shows",
                p.id
            );
        }
        let pin = |id: &str, class: &str| {
            let hall = rules.hall_of(class).map(|(key, _)| key);
            MapPerson::new(&rules, &book, id, [0.0; 2], hall).unwrap()
        };
        let resident = pin("th_steward", "enchanter");
        assert_eq!(resident.role, Role::Resident);
        assert_eq!(pin("pella_butterwick", "enchanter").role, Role::Quest);
        // Classified through the service data.
        let mut keeper = book.person("bess_marlowe").unwrap().clone();
        keeper.id = "test_keeper".into();
        keeper.trade = None;
        keeper.serves = Some("way_keeper".into());
        assert_eq!(Role::of(&rules, &book, &keeper), Some(Role::GateKeeper));
        let quest = pin("urda_redclay", "warrior");
        let merchant = pin("ghorza_ironhide", "warrior");
        let master = pin("captain_dorran_vell", "warrior");
        assert_eq!(pin("tivik", "monk").role, Role::Quest);
        // Tivik keeps his historian pin until he has a job for this reader.
        let mut reader = crate::host::Kit::new("monk", "human", 1);
        let tivik = |kit: &crate::host::Kit| {
            MapPerson::live(rules, &book, "tivik", [0.; 2], None, kit, 0, None, false).unwrap().role
        };
        assert_eq!(tivik(&reader), Role::Historian);
        reader = crate::host::Kit::new("monk", "human", 5);
        reader.quests.done.insert("lower_copper".into());
        assert_eq!(tivik(&reader), Role::Quest);
        // A guild master with a job for later is a guild master until then.
        let recruit = crate::host::Kit::new("warrior", "orc", 5);
        let drogg = MapPerson::live(rules, &book, "warmaster_drogg", [0.; 2], None, &recruit, 0, None, false);
        assert_eq!(drogg.unwrap().role, Role::Trainer);
        assert_eq!(quest.role, Role::Quest);
        assert_eq!(merchant.role, Role::Merchant);
        let dealer = pin("cassia_rook", "necromancer");
        assert!(person_tip(&dealer).contains("trades with everyone"));
        assert!(!person_tip(&merchant).contains("trades with everyone"));
        assert_eq!(master.role, Role::Trainer);
        assert!(master.my_trainer);
        assert!(pin("warmaster_drogg", "monk").my_trainer);
        assert!(!pin("warmaster_drogg", "wizard").my_trainer);
        assert!(!pin("warmaster_drogg", "unknown").my_trainer);
        assert!(!pin("ghorza_ironhide", "unknown").my_trainer);
        let crowd = [master, quest, merchant];
        let sorted = sorted_people(&crowd);
        assert!(sorted[2].my_trainer);
        assert_eq!(sorted[1].role, Role::Quest);
        for r in Role::ALL {
            if let Some(img) = r.icon() {
                assert!(root.join("ui").join(img).is_file(), "{img} missing");
            }
        }
    }
}

/// The plaque under the minimap: where you are and the hour.
fn where_and_when(ui: &SkinUi<'_>, v: &MapView, anchor: Pos2, screen_width: f32) -> Rect {
    let name = v.site.unwrap_or(v.region);
    let (h, mi) = (v.hour.floor() as u32 % 24, (v.hour.fract() * 60.0) as u32);
    let clock = format!("Day {} · {} · {h:02}:{mi:02}", v.day, part_of_day(v.hour));
    let content = ui.text_width(name, "name").max(ui.text_width(&clock, "small"));
    let plaque = location_plaque(anchor, screen_width, content);
    ui.glass_panel(plaque, [6.0; 4]);
    ui.label(plaque.center() + vec2(0., -8.), Align2::CENTER_CENTER, name, "name");
    ui.label(plaque.center() + vec2(0., 11.), Align2::CENTER_CENTER, &clock, "small");
    plaque
}

/// Keep short names centred below the compass. Long names expand to the left
/// once the plaque reaches the right inset.
fn location_plaque(anchor: Pos2, screen_width: f32, text_width: f32) -> Rect {
    let width = (text_width.ceil() + 28.).max(196.);
    let x = anchor.x.min(screen_width - 12. - width * 0.5);
    Rect::from_center_size(pos2(x, anchor.y), vec2(width, 44.))
}

#[test]
fn location_plaque_fits_long_names_inside_the_right_edge() {
    let anchor = pos2(1468., 256.);
    assert_eq!(location_plaque(anchor, 1600., 85.).center(), anchor);
    let long = location_plaque(anchor, 1600., 269.7);
    assert!(long.width() >= 269.7 + 28.);
    assert!(long.right() <= 1588.);
}
