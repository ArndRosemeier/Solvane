//! A continent's macro map (`data/world/<continent>/map.json`): coast,
//! regions, ridges, rivers, lakes, roads and places. The authored map says
//! where things are; biome recipes, POI recipes and hand areas fill it in.
//!
//! Coordinates are metres in Engine's frame: x east, z south (north is -z),
//! y up. The origin is the centre of the Suncoast patch, so its own map file
//! keeps its coordinates.

use solvane_base::srgb::Srgb;
use serde::Deserialize;
use std::path::Path;

use crate::{AreaError, Site, SiteKind};

mod settlement;
mod venue;
mod palace;
pub use palace::PalaceSurvey;
pub mod winding;
pub use venue::{Venue, VenueKind};
pub use settlement::{
    Architecture, Construction, Entrance, LocalWork, Outpost, RoofCraft, StreetStyle, TownCulture,
    TownPalette, TownRecipe, WallFabric,
};

pub type P2 = [f32; 2];

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct WorldMap {
    pub id: String,
    pub seed: u64,
    /// min x, min z, max x, max z.
    pub bounds: [f32; 4],
    pub frame: Frame,
    pub land: LandRules,
    /// Mutate only via WorldMap::load. Every land query uses shorelines().
    coast: Vec<P2>,
    #[serde(default)]
    islands: Vec<Vec<P2>>,
    pub regions: Vec<Region>,
    pub ridges: Vec<Ridge>,
    pub rivers: Vec<River>,
    /// The small streams, from `brooks.json` ([`WorldMap::load`]).
    #[serde(skip)]
    pub brooks: Vec<Brook>,
    pub lakes: Vec<Lake>,
    /// Level strips in broken country, where an army finds room to stand.
    #[serde(default)]
    pub flats: Vec<Flat>,
    pub roads: Vec<Road>,
    pub maps: Vec<MapRef>,
    pub places: Vec<Place>,
    /// Mutate only via WorldMap::load. Resolve through WorldMap::town_recipe.
    #[serde(default)]
    town_palettes: Vec<TownPalette>,
    /// Figures cut into hillsides (`figures.json` beside the map).
    #[serde(skip)]
    figures: Vec<crate::continent::figure::Figure>,
    /// Active volcanoes (`volcanoes.json` beside the map).
    #[serde(skip)]
    volcanoes: Vec<crate::continent::volcano::VolcanoSpec>,
    /// Lava led through built channels (`lava_runs.json` beside the map).
    #[serde(skip)]
    lava_runs: Vec<crate::continent::lava_run::RunSpec>,
    /// Great coral reefs (`reefs.json` beside the map).
    #[serde(skip)]
    reefs: Vec<crate::continent::coral::ReefSpec>,
    /// Forests of giant kelp (`kelp.json` beside the map).
    #[serde(skip)]
    kelp: Vec<crate::continent::kelp::ForestSpec>,
    /// Lagoons with coral islands (`lagoons.json` beside the map).
    #[serde(skip)]
    lagoons: Vec<crate::continent::lagoon::LagoonSpec>,
    /// Valleys under the sea behind a gate of rock (`arches.json` beside the map).
    #[serde(skip)]
    arches: Vec<crate::continent::arch::ArchSpec>,
    /// Wide valleys under the sea that whales pass over (`valleys.json`
    /// beside the map).
    #[serde(skip)]
    valleys: Vec<crate::continent::valley::ValleySpec>,
    /// Where its wars are fought (`fronts.json` beside the map).
    #[serde(skip)]
    war_ground: crate::fronts::WarGround,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Frame {
    pub x: String,
    pub z: String,
    pub sea_level_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct LandRules {
    pub blend_m: f32,
    pub relief_scale_m: f32,
    pub relief_octaves: u32,
    pub shore_m: f32,
    pub cliff_shore_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Region {
    /// The bestiary zone id.
    pub id: String,
    /// Mutate only via WorldMap::load. Resolve through region_continent().
    #[serde(default)]
    continent: Option<String>,
    pub name: String,
    /// Where the world map writes its name.
    #[serde(default)]
    pub label_at: Option<P2>,
    pub levels: [u32; 2],
    pub biome: String,
    /// The region's ground, sea included, as one or more rings.
    pub outline: Vec<Vec<P2>>,
    pub base_m: f32,
    pub relief_m: f32,
    pub cliffs: bool,
    pub colour: Srgb,
    /// In the alpha slice.
    pub alpha: bool,
    /// A placeholder look until the region has its biome recipe (world plan W1).
    #[serde(default)]
    pub look: RegionLook,
}

/// A region's placeholder look: enough to tell the regions apart while
/// walking, until each gets its biome recipe (W2).
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct RegionLook {
    /// 1 grass, 0 bare dry ground.
    pub green: f32,
    /// How much of the open ground is bare soil or rock.
    pub dry: f32,
    /// Long, uncut grass (0 grazed, 1 wild).
    pub wild: f32,
    /// Trees: 0 none, 1 groves and lone trees, 3 forest.
    pub trees: f32,
    /// cypress, oak or pine.
    pub tree: String,
    /// Rocks and boulders: 0 none, 1 some, 2 many.
    pub rocks: f32,
}

impl Default for RegionLook {
    fn default() -> Self {
        RegionLook {
            green: 0.9,
            dry: 0.1,
            wild: 0.4,
            trees: 0.5,
            tree: "oak".into(),
            rocks: 0.3,
        }
    }
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Ridge {
    pub id: String,
    pub line: Vec<P2>,
    pub height_m: f32,
    pub half_width_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct River {
    pub id: String,
    pub name: String,
    /// From the source to the mouth.
    pub line: Vec<P2>,
    pub width_m: f32,
    pub depth_m: f32,
    pub valley_m: f32,
}

/// A small stream of the land's own drainage, traced from the land by the
/// game's example `trace_brooks` into `brooks.json` beside the map.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Brook {
    pub id: String,
    /// From the source to what it runs into.
    pub line: Vec<P2>,
    /// Its width at the source and at the mouth.
    pub width_m: [f32; 2],
}

/// `brooks.json`. A brook that joins another is listed after it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct BrooksFile {
    #[serde(rename = "note")]
    _note: String,
    brooks: Vec<Brook>,
}

/// A strip of ground ice and meltwater have worn level. The land comes down
/// (or up) to it over `fade_m`; its height is the mean of the land it had.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Flat {
    pub id: String,
    pub line: [P2; 2],
    /// Level this far to either side of the line.
    pub half_m: f32,
    pub fade_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Lake {
    pub id: String,
    pub name: Option<String>,
    pub kind: String,
    pub outline: Vec<P2>,
    pub level_m: f32,
    pub depth_m: f32,
    #[serde(default)]
    pub island: Option<Island>,
    #[serde(default)]
    pub rivers: Option<LakeRivers>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Island {
    pub at: P2,
    pub radius_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct LakeRivers {
    #[serde(rename = "in")]
    pub inflow: Vec<String>,
    pub out: String,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Road {
    pub id: String,
    pub name: String,
    /// causeway, road or track.
    pub class: String,
    pub width_m: f32,
    pub surface: String,
    /// As drawn; in a continent's map, as laid (wound when `wind_m` asks).
    pub line: Vec<P2>,
    #[serde(default)]
    pub crossings: Vec<Crossing>,
    /// How far (m) the road may wander off its drawn line; its corners
    /// become curves of about four times that. 0 keeps the line as drawn.
    #[serde(default)]
    pub wind_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Crossing {
    pub river: String,
    pub at: P2,
    /// bridge or ford.
    pub kind: String,
    #[serde(default)]
    pub name: Option<String>,
    /// A bridge's room over the water (m), when it is more than the usual
    /// deck clearance: a bridge of high arches.
    #[serde(default)]
    pub clearance_m: Option<f32>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct MapRef {
    pub id: String,
    pub file: String,
    pub at: P2,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Place {
    pub id: String,
    pub name: String,
    /// settlement, dungeon, way_spire, star_circle, landmark, hand_area, camp.
    pub kind: String,
    pub region: String,
    pub at: P2,
    /// Radius of the ground it takes; none when an authored map holds it.
    #[serde(default)]
    pub footprint_m: Option<f32>,
    /// pad (levelled), raise, cut (into a slope), keep (as the land is), offshore.
    pub ground: String,
    /// capital, town or village, for settlements.
    #[serde(default)]
    pub size: Option<String>,
    #[serde(default)]
    pub culture: Option<String>,
    /// Local livelihood layered onto the town's construction.
    #[serde(default)]
    pub local_work: Option<LocalWork>,
    /// Permanent field station independent of the encounter population.
    #[serde(default)]
    pub outpost: Option<Outpost>,
    /// Who lives there (a people of `data/races.json`): its signposts and
    /// waymarks are made in their style (`data/signposts.json`).
    #[serde(default)]
    pub people: Option<String>,
    #[serde(default)]
    palette: Option<String>,
    #[serde(default)]
    street_style: Option<StreetStyle>,
    /// An open spiral of inward-facing terraces around the market.
    #[serde(default)]
    pub coiled: bool,
    /// Maximum number of public courts and of short street pairs on free frontage.
    #[serde(default)]
    pub street_courts: u8,
    /// Maximum number of inhabited lanes connecting existing streets across open blocks.
    #[serde(default)]
    pub cross_lanes: u8,
    /// The authored map that builds it (e.g. the Suncoast patch).
    #[serde(default)]
    pub in_map: Option<String>,
    /// A wall round a settlement.
    #[serde(default)]
    pub wall: Option<TownWall>,
    /// Quarters where other peoples live, inside a settlement.
    #[serde(default)]
    pub districts: Vec<Quarter>,
    /// Mutate only via WorldMap::load. Exposed through town_recipe.
    #[serde(default)]
    farmland: Option<bool>,
    /// Where a coastal settlement's harbour goes.
    #[serde(default)]
    pub harbour: Option<Harbour>,
    #[serde(default)]
    pub canopy: Option<crate::continent::canopy::Site>,
    #[serde(default)]
    pub hold: Option<crate::continent::holds::Site>,
    #[serde(default)]
    pub venues: Vec<Venue>,
}

/// A wall round a settlement.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
pub struct TownWall {
    /// palisade or stone.
    pub kind: String,
    #[serde(default)]
    pub height_m: Option<f32>,
    #[serde(default)]
    pub towers_every_m: Option<f32>,
}

/// A quarter of another people: a wedge round the settlement's centre, from
/// `from` times its footprint outward.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
pub struct Quarter {
    pub culture: String,
    #[serde(default)]
    palette: Option<String>,
    #[serde(default)]
    street_style: Option<StreetStyle>,
    /// The wedge's middle as a compass bearing from the centre (0 north, 90 east).
    pub bearing_deg: f32,
    /// Half the wedge's angle.
    pub spread_deg: f32,
    /// Where it starts, as a share of the footprint radius.
    pub from: f32,
}

/// A harbour: a point on the shore and the way out to sea (a unit vector, x east, z south).
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
pub struct Harbour {
    pub at: P2,
    pub out: P2,
}

fn continent_folder(name: &str) -> Result<String, AreaError> {
    if name.is_empty()
        || !name.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
    {
        return crate::bad(format!("invalid continent id '{name}'"));
    }
    Ok(name.to_ascii_lowercase())
}

impl WorldMap {
    /// Load `data/world/<continent>/map.json` from the data folder. The
    /// folder is lower case (`Veridia` reads `veridia/`), for every caller.
    pub fn load(data: &Path, continent: &str) -> Result<WorldMap, AreaError> {
        let folder = continent_folder(continent)?;
        let path = data.join("world").join(&folder).join("map.json");
        let mut map: Self = crate::read(&path)?;
        if let Some(house) = map.palace() {
            let town = map.places.iter_mut().find(|p| p.id == "cinderwick").unwrap();
            town.venues.extend(house.post_venues());
        }
        // (A continent whose brooks were never traced has none.)
        let brooks = path.with_file_name("brooks.json");
        if brooks.exists() {
            map.brooks = crate::read::<BrooksFile>(&brooks)?.brooks;
        }
        map.check_identity(&folder)
            .and_then(|_| map.check_towns())
            .map_err(|e| AreaError(format!("{}: {e}", path.display())))?;
        let path = path.with_file_name("figures.json");
        if path.exists() {
            map.figures = crate::continent::figure::load(&path, &map.places)?;
        }
        let path = path.with_file_name("volcanoes.json");
        if path.exists() {
            map.volcanoes = crate::continent::volcano::load(&path, &map.places)?;
        }
        let path = path.with_file_name("lava_runs.json");
        if path.exists() {
            map.lava_runs = crate::continent::lava_run::load(&path)?;
        }
        let path = path.with_file_name("reefs.json");
        if path.exists() {
            map.reefs = crate::continent::coral::load(&path)?;
        }
        let path = path.with_file_name("kelp.json");
        if path.exists() {
            map.kelp = crate::continent::kelp::load(&path)?;
        }
        let path = path.with_file_name("lagoons.json");
        if path.exists() {
            map.lagoons = crate::continent::lagoon::load(&path)?;
        }
        let path = path.with_file_name("arches.json");
        if path.exists() {
            map.arches = crate::continent::arch::load(&path)?;
        }
        let path = path.with_file_name("valleys.json");
        if path.exists() {
            map.valleys = crate::continent::valley::load(&path)?;
        }
        if let Some(world) = path.parent() {
            map.war_ground = crate::fronts::WarGround::new(&crate::fronts::Front::load_all(world, &map)?);
        }
        Ok(map)
    }

    /// Where its wars are fought: nobody else lives or walks there.
    pub fn war_ground(&self) -> &crate::fronts::WarGround {
        &self.war_ground
    }

    /// The figures cut into its hillsides.
    pub fn figures(&self) -> &[crate::continent::figure::Figure] {
        &self.figures
    }

    /// Its volcanoes, as `volcanoes.json` has them.
    pub fn volcanoes(&self) -> &[crate::continent::volcano::VolcanoSpec] {
        &self.volcanoes
    }

    /// Its built lava channels, as `lava_runs.json` has them.
    pub fn lava_runs(&self) -> &[crate::continent::lava_run::RunSpec] {
        &self.lava_runs
    }

    /// Its great coral reefs, as `reefs.json` has them.
    pub fn reefs(&self) -> &[crate::continent::coral::ReefSpec] {
        &self.reefs
    }

    /// Its forests of giant kelp, as `kelp.json` has them.
    pub fn kelp(&self) -> &[crate::continent::kelp::ForestSpec] {
        &self.kelp
    }

    /// Its lagoons, as `lagoons.json` has them.
    pub fn lagoons(&self) -> &[crate::continent::lagoon::LagoonSpec] {
        &self.lagoons
    }

    /// Its valleys behind a gate of rock, as `arches.json` has them.
    pub fn arches(&self) -> &[crate::continent::arch::ArchSpec] {
        &self.arches
    }

    /// Its wide valleys of whales, as `valleys.json` has them.
    pub fn valleys(&self) -> &[crate::continent::valley::ValleySpec] {
        &self.valleys
    }

    fn check_identity(&self, folder: &str) -> Result<(), AreaError> {
        if !self.id.eq_ignore_ascii_case(folder) {
            return crate::bad(format!("expected {folder}, found {}", self.id));
        }
        Ok(())
    }

    pub fn region(&self, id: &str) -> Option<&Region> {
        self.regions.iter().find(|r| r.id == id)
    }

    pub fn river(&self, id: &str) -> Option<&River> {
        self.rivers.iter().find(|r| r.id == id)
    }

    /// The regions a map of Solvane shows: all but the realms beyond the Veil.
    pub fn charted(&self) -> impl Iterator<Item = &Region> {
        self.regions.iter().filter(|r| self.region_continent(r) != "beyond_the_veil")
    }

    /// Whether a point lies in a realm beyond the Veil, far off the map's bounds.
    pub fn in_a_realm(&self, p: P2) -> bool {
        (self.regions.iter())
            .filter(|r| self.region_continent(r) == "beyond_the_veil")
            .any(|r| r.outline.iter().any(|ring| inside(ring, p)))
    }

    /// A neighbouring island can share the playable grid while retaining its homeland.
    pub fn region_continent<'a>(&'a self, region: &'a Region) -> &'a str {
        region.continent.as_deref().unwrap_or(&self.id)
    }

    /// The authored coastal rings, shared by rasterisation, access and placement.
    pub(crate) fn shorelines(&self) -> impl Iterator<Item = &Vec<P2>> {
        std::iter::once(&self.coast).chain(&self.islands)
    }

    /// A map-local index, zero on the mainland. Never persist an index in a save.
    pub fn landmass(&self, p: P2) -> Option<usize> {
        self.shorelines().position(|ring| inside(ring, p))
    }

    pub fn on_land(&self, p: P2) -> bool {
        self.landmass(p).is_some()
    }

    fn shore_distance(&self, p: P2) -> f32 {
        self.shorelines()
            .map(|ring| polyline_distance(ring, p, true))
            .fold(f32::MAX, f32::min)
    }

    /// The map's settlements as named places one arrives at: the ground
    /// they take (`footprint_m`) is how near counts as being there.
    /// Places an authored map builds (`in_map`) are its sites, not these.
    pub fn town_sites(&self) -> Vec<Site> {
        self.places
            .iter()
            .filter(|p| p.kind == "settlement" && p.in_map.is_none())
            // `problems` refuses a settlement without a footprint.
            .filter_map(|p| {
                Some(Site {
                    name: p.name.clone(),
                    kind: SiteKind::Town,
                    at: p.at,
                    radius_m: p.footprint_m?,
                    points: vec![p.at],
                })
            })
            .collect()
    }

    /// The region whose outline holds the point; beyond every outline, the nearest.
    pub fn region_at(&self, p: P2) -> &Region {
        if let Some(r) = self
            .regions
            .iter()
            .find(|r| r.outline.iter().any(|ring| inside(ring, p)))
        {
            return r;
        }
        self.regions
            .iter()
            .min_by(|a, b| {
                ring_set_distance(&a.outline, p).total_cmp(&ring_set_distance(&b.outline, p))
            })
            .expect("a map has regions")
    }

    fn check_construction(&self, say: &mut impl FnMut(String)) {
        // Town walls, quarters and harbours say what Engine can build.
        for p in &self.places {
            if let Some(w) = &p.wall {
                if w.kind != "palisade" && w.kind != "stone" {
                    say(format!(
                        "{}: wall kind {} is neither palisade nor stone",
                        p.id, w.kind
                    ));
                }
            }
            for q in &p.districts {
                if !(0.0..1.0).contains(&q.from) || !(0.0..=90.0).contains(&q.spread_deg) {
                    say(format!(
                        "{}: the {} quarter needs from in 0..1 and spread 0..90",
                        p.id, q.culture
                    ));
                }
            }
            p.check_venues(say);
            if let Some(h) = &p.hold {
                if p.kind != "settlement" || p.canopy.is_some() || h.name.trim().is_empty()
                    || !(40. ..=240.).contains(&h.approach_m) || h.rise_m.abs() > 32. {
                    say(format!("{}: invalid ceremonial approach", p.id));
                }
            }
            if let Some(site) = &p.canopy {
                if p.kind != "settlement" || site.entrance(self, p.at).is_none() {
                    say(format!("{}: upper town needs a market and room for the eastern approach", p.id));
                }
            }
            if let Some(h) = &p.harbour {
                let len = (h.out[0] * h.out[0] + h.out[1] * h.out[1]).sqrt();
                let out = |s: f32| [h.at[0] + h.out[0] * s, h.at[1] + h.out[1] * s];
                if (len - 1.0).abs() > 0.02 {
                    say(format!("{}: harbour out is not a unit vector", p.id));
                } else if self.shore_distance(h.at) > 30.0 {
                    say(format!("{}: harbour is not on the shore", p.id));
                } else if self.on_land(out(60.0)) || self.on_land(out(200.0)) {
                    say(format!("{}: harbour does not face the sea", p.id));
                }
                if dist(h.at, p.at) > p.footprint_m.unwrap_or(0.0) {
                    say(format!("{}: harbour lies outside its footprint", p.id));
                }
            }
        }
    }

    /// Everything that is wrong with the map, as sentences; empty when it holds.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut say = |s: String| out.push(s);
        if self.frame.x != "east" || self.frame.z != "south" {
            say(format!(
                "frame must be x east, z south, not x {}, z {}",
                self.frame.x, self.frame.z
            ));
        }
        // Ids are unique within their kind.
        fn dupes<'a>(kind: &str, ids: impl Iterator<Item = &'a str>, say: &mut impl FnMut(String)) {
            let mut seen = std::collections::BTreeSet::new();
            for id in ids {
                if !seen.insert(id) {
                    say(format!("two {kind} called {id}"));
                }
            }
        }
        dupes(
            "regions",
            self.regions.iter().map(|r| r.id.as_str()),
            &mut say,
        );
        dupes(
            "rivers",
            self.rivers.iter().map(|r| r.id.as_str()),
            &mut say,
        );
        dupes("lakes", self.lakes.iter().map(|r| r.id.as_str()), &mut say);
        dupes("roads", self.roads.iter().map(|r| r.id.as_str()), &mut say);
        dupes(
            "places",
            self.places.iter().map(|r| r.id.as_str()),
            &mut say,
        );

        for r in &self.regions {
            if r.levels[0] > r.levels[1] {
                say(format!("{}: levels {:?} run backwards", r.id, r.levels));
            }
        }
        // Places stand on land, inside their own region, and keep apart.
        for p in &self.places {
            if self.region(&p.region).is_none() {
                say(format!("{}: unknown region {}", p.id, p.region));
                continue;
            }
            if p.ground == "offshore" {
                continue;
            }
            if !self.on_land(p.at) {
                say(format!("{} stands in the sea at {:?}", p.id, p.at));
            }
            let got = &self.region_at(p.at).id;
            if got != &p.region {
                say(format!(
                    "{} belongs to {} but stands in {}",
                    p.id, p.region, got
                ));
            }
            if p.kind == "settlement" && p.in_map.is_none() && p.footprint_m.is_none() {
                say(format!("{}: a settlement needs footprint_m", p.id));
            }
            if let Some(m) = &p.in_map {
                if !self.maps.iter().any(|r| &r.id == m) {
                    say(format!("{}: unknown map {m}", p.id));
                }
            }
        }
        for (i, a) in self.places.iter().enumerate() {
            for b in &self.places[i + 1..] {
                if let (Some(ra), Some(rb)) = (a.footprint_m, b.footprint_m) {
                    let d = dist(a.at, b.at);
                    if d < ra + rb {
                        say(format!(
                            "{} and {} overlap ({d:.0} m apart, need {:.0})",
                            a.id,
                            b.id,
                            ra + rb
                        ));
                    }
                }
            }
        }
        // Lakes lie on land; rivers run from a source to the sea, a lake or another river.
        for l in &self.lakes {
            if let Some(p) = l.outline.iter().find(|p| !self.on_land(**p)) {
                say(format!("lake {} reaches the sea at {p:?}", l.id));
            }
            if let Some(rv) = &l.rivers {
                for id in rv.inflow.iter().chain([&rv.out]) {
                    if self.river(id).is_none() {
                        say(format!("lake {}: unknown river {id}", l.id));
                    }
                }
            }
        }
        for r in &self.rivers {
            let (Some(src), Some(mouth)) = (r.line.first(), r.line.last()) else {
                say(format!("river {} has no line", r.id));
                continue;
            };
            if !self.on_land(*src) {
                say(format!("river {} rises in the sea", r.id));
            }
            let ends_well = !self.on_land(*mouth)
                || self.shore_distance(*mouth) < 60.0
                || self.lakes.iter().any(|l| {
                    inside(&l.outline, *mouth) || polyline_distance(&l.outline, *mouth, true) < 30.0
                })
                || self
                    .rivers
                    .iter()
                    .any(|o| o.id != r.id && polyline_distance(&o.line, *mouth, false) < o.width_m);
            if !ends_well {
                say(format!(
                    "river {} ends at {mouth:?}, not at the sea, a lake or a river",
                    r.id
                ));
            }
        }
        // Every road crossing a river does so on a listed bridge or ford.
        for road in &self.roads {
            for river in &self.rivers {
                for at in crossings(&road.line, &river.line) {
                    // Inside a lake the road is a causeway over still water.
                    if self.lakes.iter().any(|l| inside(&l.outline, at)) {
                        continue;
                    }
                    let listed = road
                        .crossings
                        .iter()
                        .any(|c| c.river == river.id && dist(c.at, at) < 15.0);
                    if !listed {
                        say(format!(
                            "{} crosses the {} at {at:?} with no bridge or ford",
                            road.id, river.id
                        ));
                    }
                }
            }
            for c in &road.crossings {
                if c.kind != "bridge" && c.kind != "ford" {
                    say(format!(
                        "{}: crossing kind {} is neither bridge nor ford",
                        road.id, c.kind
                    ));
                }
            }
        }
        if let Err(e) = self.check_towns() {
            say(e.0);
        }
        self.check_construction(&mut say);
        // Every settlement needs a road. Streets form one connected network
        // per landmass. The transport service covers open water.
        let net = road_networks(&self.roads);
        let mut homes = std::collections::BTreeMap::new();
        for p in self
            .places
            .iter()
            .filter(|p| p.kind == "settlement" && p.culture.as_deref() != Some("ruin"))
        {
            let reach = p.footprint_m.unwrap_or(0.0) + 20.0;
            let on = self
                .roads
                .iter()
                .position(|r| polyline_distance(&r.line, p.at, false) <= reach);
            match on {
                None => say(format!("{} is on no road", p.id)),
                Some(i) => {
                    let (first, n) = homes.entry(self.landmass(p.at)).or_insert((&p.id, net[i]));
                    if *n != net[i] {
                        say(format!("{} has no road to {first}", p.id))
                    }
                }
            }
        }
        out
    }
}

/// Squared distance between two map points.
pub fn dist2(a: P2, b: P2) -> f32 {
    let (dx, dz) = (a[0] - b[0], a[1] - b[1]);
    dx * dx + dz * dz
}

/// Distance between two map points.
pub fn dist(a: P2, b: P2) -> f32 {
    dist2(a, b).sqrt()
}

/// Even-odd point in polygon.
pub fn inside(ring: &[P2], p: P2) -> bool {
    let mut c = false;
    let n = ring.len();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + n - 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            c = !c;
        }
    }
    c
}

/// Distance from `p` to the segment `ab`, and the parameter (0..1) of the
/// nearest point along it.
pub fn seg_dist(p: P2, a: P2, b: P2) -> (f32, f32) {
    let (vx, vz) = (b[0] - a[0], b[1] - a[1]);
    let l2 = vx * vx + vz * vz;
    let t = if l2 > 0.0 {
        (((p[0] - a[0]) * vx + (p[1] - a[1]) * vz) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (dist(p, [a[0] + vx * t, a[1] + vz * t]), t)
}

/// Distance from a point to a line (or to a closed ring's edge).
pub fn polyline_distance(line: &[P2], p: P2, closed: bool) -> f32 {
    let mut d = f32::MAX;
    for w in line.windows(2) {
        d = d.min(seg_dist(p, w[0], w[1]).0);
    }
    if closed && line.len() > 2 {
        d = d.min(seg_dist(p, line[line.len() - 1], line[0]).0);
    }
    d
}

fn ring_set_distance(rings: &[Vec<P2>], p: P2) -> f32 {
    rings
        .iter()
        .map(|r| polyline_distance(r, p, true))
        .fold(f32::MAX, f32::min)
}

/// Where two polylines cross.
pub fn crossings(a: &[P2], b: &[P2]) -> Vec<P2> {
    let mut out = Vec::new();
    for s in a.windows(2) {
        for t in b.windows(2) {
            let (p, r) = (s[0], [s[1][0] - s[0][0], s[1][1] - s[0][1]]);
            let (q, w) = (t[0], [t[1][0] - t[0][0], t[1][1] - t[0][1]]);
            let den = r[0] * w[1] - r[1] * w[0];
            if den.abs() < 1e-9 {
                continue;
            }
            let qp = [q[0] - p[0], q[1] - p[1]];
            let u = (qp[0] * w[1] - qp[1] * w[0]) / den;
            let v = (qp[0] * r[1] - qp[1] * r[0]) / den;
            if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                out.push([p[0] + u * r[0], p[1] + u * r[1]]);
            }
        }
    }
    out
}

/// Which network each road belongs to: roads join where one comes within
/// 25 m of another.
fn road_networks(roads: &[Road]) -> Vec<usize> {
    let mut net: Vec<usize> = (0..roads.len()).collect();
    fn root(net: &mut [usize], mut i: usize) -> usize {
        while net[i] != i {
            net[i] = net[net[i]];
            i = net[i];
        }
        i
    }
    for i in 0..roads.len() {
        for j in i + 1..roads.len() {
            let touch = roads[i]
                .line
                .iter()
                .any(|p| polyline_distance(&roads[j].line, *p, false) < 25.0)
                || roads[j]
                    .line
                    .iter()
                    .any(|p| polyline_distance(&roads[i].line, *p, false) < 25.0);
            if touch {
                let (a, b) = (root(&mut net, i), root(&mut net, j));
                net[a] = b;
            }
        }
    }
    (0..roads.len()).map(|i| root(&mut net, i)).collect()
}
