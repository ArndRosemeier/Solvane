//! Life on the land (world plan W4): how strong the land's creatures are
//! where ([`LevelField`]), and where their camps stand ([`plan_camps`]).
//!
//! Each region of the world map has a file `data/world/<continent>/regions/<id>.json`
//! ([`RegionLife`]): anchors for its level field and the table of camps that
//! live in it. A camp is built from a recipe in `data/areas/camps/<id>.json`
//! ([`CampRecipe`]): a bivouac with its people, a watch, a patrol or a pack.
//!
//! The level field is lowest at a region's town and rises towards its far
//! edges; anchors pull it to a level near a spot (the Redjaw scouting party
//! east of Valenport stands at 9-10 in a land that is 5 there by distance).
//! Across a border the regions' fields blend as the regions do.
//!
//! The plan is deterministic: the same map, files and seed give the same
//! camps, so the host, every guest and the map tool agree without sending
//! them anywhere.

pub mod great;

use crate::continent::Continent;
use crate::noise::{hash3, Rng};
use crate::places::{
    homes, load_habitats, pick_homes, plan_pockets, region_samples, Clump, Habitat,
    HabitatPocketPlan, Home, KeepOut, PlacedPocket, PocketKinds,
};
use crate::world::{Place, WorldMap, P2};
use crate::{read, spread, AreaError};
use serde::Deserialize;
use solvane_base::flat;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod holders;
pub use holders::{held_camps, newcomers, HeldBy, HeldPlace, Holder, Holding};
mod ring_moves;
pub mod roads;
pub mod signs;
pub mod smugglers;
pub mod trails;
pub mod traps;
use trails::{Trail, TrailRules};

/// The JSON files of a folder, in order; none when there is no such folder.
fn listed(dir: &Path) -> Result<Vec<PathBuf>, AreaError> {
    let files = std::fs::read_dir(dir)
        .and_then(|list| list.map(|e| Ok(e?.path())).collect::<Result<Vec<_>, _>>());
    let mut files = match files {
        Ok(files) => files,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
        Err(e) => return Err(AreaError(format!("{}: cannot list: {e}", dir.display()))),
    };
    files.retain(|p| p.extension().is_some_and(|x| x == "json"));
    files.sort();
    Ok(files)
}

/// A region's life: `data/world/<continent>/regions/<id>.json`.
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct RegionLife {
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub levels: Levels,
    /// Habitat pockets per km² of its land, by pocket kind
    /// (`data/world/pocket_kinds.json`).
    #[serde(default)]
    pub pockets: BTreeMap<String, f32>,
    /// The groups that live in its open land, in the order they are placed
    /// (prey before predators: predators keep to their own territories).
    #[serde(default)]
    pub life: Vec<LifeLine>,
    /// How strongly life gathers into neighbourhoods.
    #[serde(default)]
    pub clump: Clump,
    /// Camps at the map's own places (a gulch, a roost): there whatever
    /// the table says.
    #[serde(default)]
    pub at_places: Vec<AtPlace>,
    /// Places that several groups hold in turn (`life/holders.rs`).
    #[serde(default)]
    pub holders: Vec<Holding>,
    /// A bog (the fen): pools everywhere, so a group without a site needs
    /// only its own spot dry, not a dry ring round it.
    #[serde(default)]
    pub bog: bool,
    /// Steep country (mountains, snowfields): the steepest middle a
    /// stateless pack's home takes here, instead of `rules::PACK_SLOPE`.
    /// Never above `rules::WALK_SLOPE`; each habitat's own `slope` still
    /// decides who lives there.
    #[serde(default)]
    pub pack_slope: Option<f32>,
    /// How near to each other groups of two enemy sides may live in its wild (m),
    /// instead of `rules::FACTION_GAP_M`: where something else keeps them apart
    /// (at the Aurora Peaks the sky: one side is out while it is clear, the other
    /// while it snows). Never under `rules::GROUP_GAP_M`. Across a border the
    /// smaller of the two regions' gaps counts.
    #[serde(default)]
    pub faction_gap_m: Option<f32>,
    /// Something big, now and then: what may cross its wild.
    #[serde(default)]
    pub great: Option<great::Great>,
    /// Pits and snares on the way to its people's camps, and ambushes beside
    /// its roads (docs/overland/traps.md).
    #[serde(default)]
    pub traps: Vec<traps::TrapLine>,
    #[serde(default)]
    pub ambushes: Vec<traps::AmbushLine>,
    /// What blows out of its ground on a beat: steam, melt, dust, a gust of wind.
    #[serde(default)]
    pub vents: Vec<crate::vents::OpenVent>,
    /// Trails that lead somewhere, for whoever has the eyes for them.
    #[serde(default)]
    pub trails: Vec<Trail>,
    /// Who carries what by night to something buried at a trail's end.
    #[serde(default)]
    pub smugglers: Vec<smugglers::SmugglerLine>,
    /// What circles over its dead; else gulls near the sea and crows (ravens) inland.
    #[serde(default)]
    pub birds: Option<SkyBird>,
}

/// Birds that say something from afar: over a carcass, or up out of a wood.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, serde::Serialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum SkyBird {
    Crow,
    Vulture,
    Gull,
    /// Cave land.
    Bat,
}

/// Who lives at the story pockets: `data/world/<continent>/story_life.json`,
/// by story pocket id (`pockets.json`).
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct StoryLife {
    #[serde(default)]
    pub note: String,
    pub pockets: BTreeMap<String, Vec<StoryLine>>,
}

/// A group at a story pocket.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct StoryLine {
    /// A camp recipe (`data/areas/camps/<id>.json`).
    pub recipe: String,
    /// How likely it is there at all (the world's seed decides; 1: always).
    #[serde(default = "one")]
    pub chance: f32,
    /// When it is out (`places::TIMES`, `places::SKIES`); else its habitat's, else always.
    #[serde(default)]
    pub active: Option<Vec<String>>,
    /// How far from the pocket's middle it stands (m).
    #[serde(default)]
    pub off_m: f32,
    /// Which way from the middle it stands (degrees, 0 along +Z, 90 along
    /// +X), where only one side has room, say beside a dungeon's mouth;
    /// else the world's seed picks the side.
    #[serde(default)]
    pub bearing_deg: Option<f32>,
}

fn one() -> f32 {
    1.0
}

/// Dense low-level hunting round the towns new characters start in:
/// `data/world/<continent>/starter_rings.json`. Each start town gets a
/// ring of small, mostly wandering groups from just outside its edge to
/// `outer_m` from its middle, and the level field there follows the ring:
/// `levels[0]` at the inner edge, `levels[1]` at `outer_m`, fading back to
/// the region's own field over `fade_m`.
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct StarterRings {
    #[serde(default)]
    pub note: String,
    /// From the town's edge (its footprint) to the ring's inner edge.
    pub inner_m: f32,
    /// From the town's middle to the ring's outer edge.
    pub outer_m: f32,
    /// Past `outer_m`, the level field blends back to the region's own.
    pub fade_m: f32,
    /// The level at the inner edge and at `outer_m`.
    pub levels: [f32; 2],
    /// How the level rises across the ring: 1 evenly, above 1 slowly at
    /// first (more of the ring's area stays at the lowest levels).
    pub curve: f32,
    /// Least metres between two of a ring's groups.
    pub gap_m: f32,
    /// How far a group keeps from the tougher camps a landmark brings.
    pub tougher: TougherGap,
    /// The ring's bands, inside out: how far each reaches past the ring's
    /// inner edge, its mob levels and group sizes, and how many groups.
    pub bands: Vec<RingBand>,
    /// By the map's place id of each start town.
    pub towns: BTreeMap<String, StarterRing>,
}

impl StarterRings {
    /// How far from where a ring begins its last band ends.
    pub fn width_m(&self) -> f32 {
        self.bands.last().map_or(0.0, |b| b.to_m)
    }

    /// What is wrong with the rings' own measures.
    fn faults(&self) -> Vec<String> {
        let mut why = vec![];
        if !(self.gap_m >= 10.0)
            || self.tougher.levels == 0
            || !(self.tougher.gap_m >= self.gap_m)
            || self.bands.is_empty()
            || self.bands.windows(2).any(|w| w[1].to_m <= w[0].to_m)
            || self.bands.iter().any(|b| {
                !(b.to_m > 0.0)
                    || b.levels[0] < 1
                    || b.levels[1] < b.levels[0]
                    || b.most == 0
                    || !(0.0..=1.0).contains(&b.singles)
                    || b.count == 0
                    || b.stays_days == Some(0)
            })
        {
            why.push(
                "starter_rings.json: gap_m >= 10; tougher levels >= 1, tougher gap_m >= gap_m; bands rising to_m > 0, levels 1 <= from <= to, most >= 1, singles 0..1, count >= 1, stays_days >= 1"
                    .into(),
            );
        }
        if !(self.inner_m >= 0.0 && self.outer_m > self.inner_m && self.fade_m > 0.0)
            || !(self.levels[0] >= 1.0 && self.levels[1] >= self.levels[0])
            || !(0.25..=4.0).contains(&self.curve)
        {
            why.push(
                "starter_rings.json: 0 <= inner_m < outer_m, fade_m > 0, levels 1 <= from <= to, curve 0.25..4"
                    .into(),
            );
        }
        why
    }
}

/// The level field keeps the land's own higher camps out of a ring, but a
/// landmark's camps stand where it does, whatever the field says there.
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct TougherGap {
    /// A camp counts from this many levels above the group.
    pub levels: u32,
    /// Least metres between the two.
    pub gap_m: f32,
}

/// A band of every start town's ring (Arnd, 2026-12-12: a level 1
/// character must find plenty it can safely take on right outside the
/// gate, so the inner band holds level 1 singles only).
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct RingBand {
    /// Metres past the ring's inner edge where this band ends (it starts
    /// where the band before it ends).
    pub to_m: f32,
    /// Mob levels: the first at the band's inner edge, rising evenly to the
    /// second at its outer edge.
    pub levels: [u32; 2],
    /// The most mobs in one group.
    pub most: u32,
    /// Share of the groups that are one mob alone (when `most` > 1).
    pub singles: f32,
    /// Groups in this band.
    pub count: u32,
    /// How many days a group stays before it moves to its second home; none: for ever.
    #[serde(default)]
    pub stays_days: Option<u64>,
}

/// One start town's ring.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct StarterRing {
    #[serde(default)]
    pub note: String,
    /// Its kinds, picked by weight among those whose levels fit a spot.
    pub groups: Vec<RingLine>,
    /// Stronger beasts that walk the whole ring now and then.
    #[serde(default)]
    pub roamers: Vec<RingRoamer>,
    /// How far apart its groups are, where a town has the room for more than `gap_m`.
    #[serde(default)]
    pub gap_m: Option<f32>,
}

/// A boss (bestiary `bosses`) that walks a circuit of a start town's ring:
/// out for `out_s` of every `every_s` seconds, to keep newcomers on their
/// toes (Arnd, 2026-12-12).
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct RingRoamer {
    pub boss: String,
    pub every_s: f32,
    pub out_s: f32,
}

/// A kind of group in a start town's ring.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct RingLine {
    /// A camp recipe (`data/areas/camps/<id>.json`).
    pub recipe: String,
    /// How often it is picked, against the town's other lines that fit.
    pub weight: f32,
    /// When it is out (`places::TIMES`); default always.
    #[serde(default)]
    pub active: Option<Vec<String>>,
    /// The recipe that has the same spot the other half of the day. The line
    /// itself is then out by `day` or by `night` alone.
    #[serde(default)]
    pub in_turn: Option<String>,
}

impl RingLine {
    /// Who may stand on its spot: the recipe and its hours, one or two in turn.
    fn shifts(&self) -> Vec<(&String, Vec<String>)> {
        let own = self.active.clone().unwrap_or_else(|| vec!["always".into()]);
        let other = if own == ["day"] { "night" } else { "day" };
        let next = self.in_turn.iter().map(|r| (r, vec![other.to_owned()]));
        std::iter::once((&self.recipe, own)).chain(next).collect()
    }

    /// What is wrong with it: a recipe nobody wrote, odd numbers or hours.
    fn faults(&self, town: &str, recipes: &BTreeMap<String, CampRecipe>) -> Vec<String> {
        let mut why = vec![];
        for (recipe, _) in self.shifts() {
            if !recipes.contains_key(recipe) {
                why.push(format!("no camp recipe {recipe}"));
            }
        }
        if !(self.weight > 0.0) {
            why.push(format!("{} weight > 0", self.recipe));
        }
        let half = self.active.as_ref().is_some_and(|a| *a == ["day"] || *a == ["night"]);
        if self.in_turn.is_some() && !half {
            why.push(format!("{} has its spots in turn, so its active is [\"day\"] or [\"night\"]", self.recipe));
        }
        why.extend(crate::places::time_faults(self.active.as_deref().unwrap_or_default()));
        why.into_iter().map(|w| format!("starter_rings.json {town}: {w}")).collect()
    }
}

impl RegionLife {
    /// The steepest middle a stateless pack's home takes in this region.
    pub fn pack_slope(&self) -> f32 {
        self.pack_slope
            .map_or(rules::PACK_SLOPE, |s| s.min(rules::WALK_SLOPE))
    }

    /// The least distance between the homes of enemy sides' groups in this region.
    pub fn faction_gap(&self) -> f32 {
        self.faction_gap_m
            .map_or(rules::FACTION_GAP_M, |m| m.clamp(rules::GROUP_GAP_M, rules::FACTION_GAP_M))
    }
}

/// One line of a region's life table.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct LifeLine {
    /// A camp recipe (`data/areas/camps/<id>.json`) with a habitat profile.
    pub recipe: String,
    /// Groups per km² of the region's land (the clump field decides where).
    pub per_km2: f32,
    /// When it is out here (`places::TIMES`, `places::SKIES`); else its habitat's times.
    #[serde(default)]
    pub active: Option<Vec<String>>,
}

/// How a region's level field is shaped beyond "low at the town, high at
/// the far edge".
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Levels {
    /// The place the field is lowest at (the region's band start); by
    /// default its largest settlement.
    #[serde(default)]
    pub town: Option<String>,
    #[serde(default)]
    pub anchors: Vec<Anchor>,
}

/// A spot the level field is pulled to.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    pub at: P2,
    pub level: f32,
    /// Fully this level within half the radius, fading out at the radius.
    pub radius_m: f32,
    #[serde(default)]
    pub note: String,
}

/// A camp at a place of the map.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct AtPlace {
    pub place: String,
    pub recipe: String,
    /// East and south of the pin, to leave visitor paths and structures clear.
    #[serde(default)]
    pub offset_m: P2,
    /// When it is out here; else its habitat's times.
    #[serde(default)]
    pub active: Option<Vec<String>>,
}

/// How a kind of camp is made: `data/areas/camps/<id>.json`.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct CampRecipe {
    #[serde(default)]
    pub note: String,
    pub id: String,
    /// What a camp of this kind is called (its mobs keep their own names).
    pub name: String,
    /// An open camp round a fire (Engine's bivouac).
    #[serde(default)]
    pub site: Option<SiteRecipe>,
    /// A camp on the move, along a round it picks from the land.
    #[serde(default)]
    pub patrol: Option<PatrolRecipe>,
    /// Who lives there.
    pub mobs: Vec<MobRecipe>,
    /// The faction its people belong to (`factions.json`), if any.
    #[serde(default)]
    pub faction: Option<String>,
    /// Mobs of a camp without a site or patrol stand within this of its middle.
    #[serde(default = "default_spread")]
    pub spread_m: f32,
    /// At night the first of them has a burning lantern at the belt (a
    /// humanoid), seen from afar.
    #[serde(default)]
    pub lantern: bool,
}

impl CampRecipe {
    /// A resident group uses the normal stationary-camp formation. Decide
    /// before `make` so it neither requests a long patrol route nor spawns
    /// in marching order. The shared recipe still serves roaming groups.
    pub(crate) fn tends_home(&self, habitat: &Habitat, pocket: bool, seed: u64) -> bool {
        pocket && self.patrol.as_ref().is_some_and(|p| !p.road)
            && Rng::new(seed ^ 0xD311).chance(habitat.resident_chance)
    }

    pub(crate) fn resident_at(&self, habitat: &Habitat, home: &Home, seed: u64) -> Option<Self> {
        if !self.tends_home(habitat, home.pocket.is_some(), seed) {
            return None;
        }
        let mut resident = self.clone();
        resident.patrol = None;
        Some(resident)
    }

    /// True for stateless open-land packs and non-road patrols streamed
    /// on-demand per 128 m overland cell (`overland_cells.rs`), false for
    /// terrain-coupled camp sites (`site.is_some()`) and clashing road patrols.
    pub fn is_overland(&self) -> bool {
        self.site.is_none() && !self.patrol.as_ref().is_some_and(|p| p.road)
    }
}

fn default_spread() -> f32 {
    5.0
}

/// Visual & structural stage of a camp with a site (`pocket_kinds.json` stages).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum CampStage {
    #[default]
    Bivouac,
    BanditHide,
    Waycamp,
    WatchPost,
    /// A caravan stop at a map place: hide tents round a cook fire on one
    /// side of the road, carts and goods on the other (an orc camp village).
    Caravan,
    /// A fortified watch-camp at a map place, set off the roads that meet
    /// there: tents round a great tree, stakes, a watchtower (a camp village).
    WatchCamp,
    /// A drowned village at a map place sunk under still water (map ground
    /// `flooded`): ruined houses in the flood round a leaning chapel tower,
    /// its cursed people in the shallows.
    SunkenVillage,
}

/// Equipment lashed to a bivouac's front posts, with its local dye.
#[derive(Clone, Copy, Debug, Deserialize, serde::Serialize, PartialEq, Eq, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum ShelterMark {
    Streamers([u8; 3]),
    Vane([u8; 3]),
    Trophies([u8; 3]),
    Chimes([u8; 3]),
}

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct SiteRecipe {
    #[serde(default)]
    pub mark: Option<ShelterMark>,
    /// Visual stage for this camp (defaults to `bivouac`).
    #[serde(default)]
    pub stage: Option<CampStage>,
    pub shelters: [u32; 2],
    /// The chance of a bone totem.
    #[serde(default)]
    pub totem: f32,
    /// Standing stones behind the totem (when it has one).
    #[serde(default)]
    pub stones: [u32; 2],
}

impl SiteRecipe {
    fn check(&self, id: &str, why: &mut Vec<String>) {
        if self.shelters[0] < 1 || self.shelters[0] > self.shelters[1] || self.shelters[1] > 6 {
            why.push(format!("camp recipe {id}: 1 to 6 shelters"));
        }
        if self.mark.is_some() && self.stage.unwrap_or_default() != CampStage::Bivouac {
            why.push(format!("camp recipe {id}: shelter marks need a bivouac"));
        }
    }
}

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct PatrolRecipe {
    /// Points of the round after its start.
    pub legs: [u32; 2],
    /// Length of each leg (m).
    pub leg_m: [f32; 2],
    pub pause_s: [f32; 2],
    /// How far one walks behind the one in front of it (m): about two
    /// body lengths (a rat pack close, a lion pride wide).
    #[serde(default = "file_m")]
    pub file_m: f32,
    /// Walks a stretch of road out and back (wardens, highwaymen, war
    /// parties), instead of a round over open land. Starts on a road;
    /// `legs` × `leg_m` is how far along it goes.
    #[serde(default)]
    pub road: bool,
}

fn file_m() -> f32 {
    3.2
}

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct MobRecipe {
    /// A bestiary creature.
    pub creature: String,
    pub count: [u32; 2],
    /// Its part in a camp with a site (`ai.json` camp_life roles).
    #[serde(default)]
    pub role: Option<String>,
    /// Levels above (or below) the camp's.
    #[serde(default)]
    pub level: i32,
    /// It waits on a thread of silk that comes down from a crown.
    #[serde(default)]
    pub silk: Option<Silk>,
    /// It sits or stands there like a stone, and wakes when a visitor comes this near
    /// (m; docs/dungeons/statues.md, "In the open").
    #[serde(default)]
    pub statue: Option<f32>,
}

/// How one waits on its thread in the open land (docs/dungeons/hangs.md, "In the open").
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Silk {
    /// A visitor this near (m) makes it let go.
    pub near_m: f32,
    /// How high over the ground it hangs (m).
    pub high_m: f32,
}

impl MobRecipe {
    fn check(&self, camp: &CampRecipe, why: &mut Vec<String>) {
        if self.silk.is_none() && self.statue.is_none() {
            return;
        }
        if camp.patrol.is_some() || camp.site.is_some() || camp.mobs.iter().map(|m| m.count[1]).sum::<u32>() > 2 {
            why.push(format!("camp recipe {}: whoever waits on silk or as a statue stands still, without a site, and no more than two of them", camp.id));
        }
        if self.statue.is_some_and(|near_m| !(2.0..=12.0).contains(&near_m)) {
            why.push(format!("camp recipe {}: a statue wakes for a visitor within 2 to 12 m", camp.id));
        }
    }
}

/// Everything life on a continent is planned from.
#[derive(Clone, Debug, Default, engine_shelf::Keep)]
pub struct LifeData {
    /// By region id; a region without a file has no camps and a plain field.
    pub regions: BTreeMap<String, RegionLife>,
    pub recipes: BTreeMap<String, CampRecipe>,
    /// Habitat pocket kinds (`data/world/pocket_kinds.json`).
    pub kinds: PocketKinds,
    /// How each recipe chooses its home (`data/areas/habitats/<id>.json`).
    pub habitats: BTreeMap<String, Habitat>,
    /// Who lives at the story pockets.
    pub story: StoryLife,
    /// What all trails have in common (`data/world/trails.json`).
    pub trails: TrailRules,
    /// The start towns' rings of low-level life.
    pub starters: StarterRings,
    /// What shows who holds a place that changes hands (`data/areas/signs/<id>.json`).
    pub signs: BTreeMap<String, signs::Sign>,
    /// Who owns the roads, and who walks them.
    pub roads: roads::Roads,
    /// Mutate only via LifeData::reserve_rare_home. One camp per named slot.
    rare_homes: BTreeMap<String, BTreeMap<String, usize>>,
}

impl LifeData {
    /// Record a host required by the game's rare table before planning.
    pub fn reserve_rare_home(&mut self, region: &str, recipe: &str) {
        *self
            .rare_homes
            .entry(region.to_owned())
            .or_default()
            .entry(recipe.to_owned())
            .or_default() += 1;
    }

    /// One bounded reservation pass, specialists before generalists.
    /// Then the ordinary order, keeping the original line seeds and quotas.
    fn turns(&self, region: &str, lines: &[LifeLine]) -> Vec<(usize, usize)> {
        let mut turns = Vec::new();
        if let Some(needs) = self.rare_homes.get(region) {
            for (recipe, &count) in needs {
                if let Some(i) = lines.iter().position(|l| &l.recipe == recipe) {
                    turns.push((i, count));
                }
            }
            turns.sort_by_key(|&(i, _)| {
                let homes = &self.habitats[&lines[i].recipe].homes;
                (
                    crate::places::FEATURES
                        .iter()
                        .any(|k| homes.contains_key(*k)),
                    homes.len(),
                    i,
                )
            });
        }
        turns.extend((0..lines.len()).map(|i| (i, 0)));
        turns
    }

    /// Reads `data/world/<continent>/regions/*.json` and `data/areas/camps/*.json`.
    pub fn load(data: &Path, map: &WorldMap) -> Result<LifeData, AreaError> {
        let folder = map.frame_continent().to_lowercase();
        let dir = data.join("world").join(&folder).join("regions");
        let mut regions = BTreeMap::new();
        for r in &map.regions {
            let path = dir.join(format!("{}.json", r.id));
            if path.exists() {
                regions.insert(r.id.clone(), read::<RegionLife>(&path)?);
            }
        }
        for p in listed(&dir)? {
            let id = p.file_stem().unwrap_or_default().to_string_lossy();
            if map.region(&id).is_none() {
                return Err(AreaError(format!("{}: the map has no region {id}", p.display())));
            }
        }
        let mut recipes = BTreeMap::new();
        let cdir = data.join("areas").join("camps");
        for p in listed(&cdir)? {
            let r: CampRecipe = read(&p)?;
            if r.id != p.file_stem().unwrap_or_default().to_string_lossy() {
                return Err(AreaError(format!(
                    "{}: id {} is not the file's name",
                    p.display(),
                    r.id
                )));
            }
            recipes.insert(r.id.clone(), r);
        }
        let kinds = PocketKinds::load(data)?;
        let habitats = load_habitats(data, &kinds)?;
        let story_path = data.join("world").join(&folder).join("story_life.json");
        let story: StoryLife = read(&story_path)?;
        let starters: StarterRings =
            read(&data.join("world").join(&folder).join("starter_rings.json"))?;
        let life = LifeData {
            regions,
            recipes,
            kinds,
            habitats,
            story,
            trails: read(&data.join("world").join("trails.json"))?,
            starters,
            signs: signs::load(data)?,
            roads: roads::Roads::load(data, map)?,
            rare_homes: BTreeMap::new(),
        };
        life.check(map)?;
        great::check(&life.regions, map)?;
        Ok(life)
    }

    /// What is wrong with who lives at region `id`'s places.
    fn check_places(&self, id: &str, r: &RegionLife, map: &WorldMap, why: &mut Vec<String>) {
        for a in &r.at_places {
            if !self.recipes.contains_key(&a.recipe) {
                why.push(format!("region {id}: no camp recipe {}", a.recipe));
            }
            if !map.places.iter().any(|p| p.id == a.place) {
                why.push(format!("region {id}: the map has no place {}", a.place));
            }
        }
        why.extend(crate::vents::faults(&r.vents, map).into_iter().map(|f| format!("region {id}: {f}")));
        let times = r.life.iter().filter_map(|l| l.active.as_ref()).chain(r.at_places.iter().filter_map(|a| a.active.as_ref()));
        why.extend(times.flat_map(|t| crate::places::time_faults(t)).map(|f| format!("region {id}: {f}")));
        why.extend(r.holders.iter().flat_map(|h| h.faults(id, self)));
        why.extend(r.trap_faults(id, self, map).into_iter().chain(r.smuggler_faults(id, self, map)));
    }

    /// When the camps of `recipe` are out in `region`: the region's own word, else their habitat's.
    pub(crate) fn times(&self, region: &str, recipe: &str) -> &[String] {
        let lines = self.regions.get(region).map_or(&[][..], |r| &r.life);
        let own = lines.iter().find(|l| l.recipe == recipe).and_then(|l| l.active.as_ref());
        own.unwrap_or(&self.habitats[recipe].active)
    }

    /// What does not fit together: recipes a table names but nobody wrote,
    /// places that are not on the map, empty or odd ranges.
    fn check(&self, map: &WorldMap) -> Result<(), AreaError> {
        let mut story_why = Vec::new();
        for (pocket, lines) in &self.story.pockets {
            for l in lines {
                if !self.recipes.contains_key(&l.recipe) {
                    story_why.push(format!(
                        "story pocket {pocket}: no camp recipe {}",
                        l.recipe
                    ));
                }
                if !(l.chance > 0.0 && l.chance <= 1.0) {
                    story_why.push(format!("story pocket {pocket}: chance 0 < c <= 1"));
                }
                let times = crate::places::time_faults(l.active.as_deref().unwrap_or_default());
                story_why.extend(times.into_iter().map(|f| format!("story pocket {pocket}: {f}")));
                if !(l.off_m >= 0.0 && l.off_m < 200.0) {
                    story_why.push(format!("story pocket {pocket}: off_m 0..200"));
                }
            }
        }
        let st = &self.starters;
        story_why.extend(st.faults());
        for (town, ring) in &st.towns {
            match map.places.iter().find(|p| &p.id == town) {
                Some(p) if p.kind == "settlement" => {
                    if p.footprint_m.unwrap_or(0.0) + st.inner_m >= st.outer_m {
                        story_why.push(format!(
                            "starter_rings.json {town}: the ring ends inside the town"
                        ));
                    }
                }
                _ => story_why.push(format!("starter_rings.json: no settlement {town}")),
            }
            story_why.extend(ring.groups.iter().flat_map(|l| l.faults(town, &self.recipes)));
            for r in &ring.roamers {
                if !(r.out_s > 0.0 && r.every_s >= r.out_s) {
                    story_why.push(format!(
                        "starter_rings.json {town}: {} out_s > 0 and every_s >= out_s",
                        r.boss
                    ));
                }
            }
        }
        if !story_why.is_empty() {
            return Err(AreaError(story_why.join("; ")));
        }
        let mut why = self.trail_faults(map);
        for (id, r) in &self.regions {
            for l in &r.life {
                if !self.recipes.contains_key(&l.recipe) {
                    why.push(format!("region {id}: no camp recipe {}", l.recipe));
                }
                if !self.habitats.contains_key(&l.recipe) {
                    why.push(format!(
                        "region {id}: {} has no habitat profile (data/areas/habitats/<recipe>.json)",
                        l.recipe
                    ));
                }
                if l.per_km2 <= 0.0 {
                    why.push(format!("region {id}: {} at no groups per km²", l.recipe));
                }
            }
            for (k, n) in &r.pockets {
                match self.kinds.kinds.get(k) {
                    None => why.push(format!("region {id}: no pocket kind {k}")),
                    Some(kind) if kind.stage => why.push(format!(
                        "region {id}: {k} is a camp stage, not a habitat pocket"
                    )),
                    _ => {}
                }
                if *n <= 0.0 {
                    why.push(format!("region {id}: pocket {k} at no pockets per km²"));
                }
            }
            if r.clump.wavelength_m < 50.0
                || r.clump.swing[0] < 0.0
                || r.clump.swing[0] > r.clump.swing[1]
            {
                why.push(format!(
                    "region {id}: clump wavelength_m >= 50, swing from..to"
                ));
            }
            self.check_places(id, r, map, &mut why);
            if let Some(t) = &r.levels.town {
                if !map.places.iter().any(|p| &p.id == t) {
                    why.push(format!("region {id}: the map has no place {t}"));
                }
            }
            for a in &r.levels.anchors {
                if a.radius_m <= 0.0 {
                    why.push(format!(
                        "region {id}: an anchor at {:?} with no radius",
                        a.at
                    ));
                }
            }
        }
        for (id, r) in &self.recipes {
            if r.mobs.is_empty()
                || r.mobs
                    .iter()
                    .any(|m| m.count[0] > m.count[1] || m.count[1] == 0)
            {
                why.push(format!(
                    "camp recipe {id}: mobs with counts from..to, at least one"
                ));
            }
            if r.site.is_some() && r.patrol.is_some() {
                why.push(format!("camp recipe {id}: a site or a patrol, not both"));
            }
            for m in &r.mobs {
                m.check(r, &mut why);
            }
            if r.patrol.is_some() && self.habitats.get(id).is_some_and(|h| h.way == "perch") {
                why.push(format!("camp recipe {id}: walks its rounds or sits on a perch (its habitat's `way`), not both"));
            }
            if let Some(s) = &r.site {
                s.check(id, &mut why);
                if r.mobs.iter().any(|m| m.role.is_none()) {
                    why.push(format!("camp recipe {id}: everyone at a site has a role"));
                }
            } else if r.mobs.iter().any(|m| m.role.is_some()) {
                why.push(format!("camp recipe {id}: a role needs a site to live in"));
            }
            if let Some(p) = &r.patrol {
                if p.legs[0] < 1
                    || p.legs[0] > p.legs[1]
                    || p.leg_m[0] < 10.0
                    || p.leg_m[0] > p.leg_m[1]
                {
                    why.push(format!(
                        "camp recipe {id}: a patrol has 1 or more legs of 10 m or more"
                    ));
                }
                if !(0.8..=10.0).contains(&p.file_m) {
                    why.push(format!(
                        "camp recipe {id}: file_m is 0.8 to 10 m between walkers"
                    ));
                }
            }
        }
        if why.is_empty() {
            Ok(())
        } else {
            Err(AreaError(why.join("; ")))
        }
    }
}

impl WorldMap {
    /// The continent this map is of, as its data folder names it.
    pub fn frame_continent(&self) -> &str {
        &self.id
    }
}

/// How strong the land's creatures are at a point.
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct LevelField {
    regions: Vec<RegionField>,
    rings: Vec<RingField>,
    /// Whose the roads are: what roams keeps off those with guards.
    roads: roads::Roads,
}

/// A start town's ring on the level field.
#[derive(Clone, Debug, engine_shelf::Keep)]
struct RingField {
    at: P2,
    /// Where the ring starts and ends, from the town's middle.
    from_m: f32,
    to_m: f32,
    fade_m: f32,
    levels: [f32; 2],
    curve: f32,
}

impl RingField {
    /// The ring's level at `d` m from the town's middle, and how much it
    /// counts there (1 inside the ring, fading to 0 past it).
    fn at(&self, d: f32) -> (f32, f32) {
        let t = ((d - self.from_m) / (self.to_m - self.from_m))
            .clamp(0.0, 1.0)
            .powf(self.curve);
        let level = self.levels[0] + (self.levels[1] - self.levels[0]) * t;
        let w = 1.0 - crate::noise::smoothstep(self.to_m, self.to_m + self.fade_m, d);
        (level, w)
    }
}

#[derive(Clone, Debug, engine_shelf::Keep)]
struct RegionField {
    band: [f32; 2],
    town: P2,
    /// From the town to the region's farthest edge.
    reach_m: f32,
    anchors: Vec<Anchor>,
}

impl LevelField {
    /// Whether `p` lies less than `band_m` outside the edge of a start town.
    fn by_a_start_town(&self, p: P2, band_m: f32) -> bool {
        self.rings.iter().any(|r| dist(r.at, p) < r.from_m + band_m)
    }

    /// Include the entire outer hunting band even for unusually large towns.
    pub fn crosses_starter(&self, a: P2, b: P2, margin: f32, band_m: f32) -> bool {
        self.rings.iter().any(|r| {
            flat::to_line(r.at, a, b).0 < r.to_m.max(r.from_m + band_m) + margin
        })
    }

    pub fn new(map: &WorldMap, life: &LifeData) -> LevelField {
        let regions = map
            .regions
            .iter()
            .map(|r| {
                let rl = life.regions.get(&r.id);
                let town = rl
                    .and_then(|l| l.levels.town.as_ref())
                    .and_then(|t| map.places.iter().find(|p| &p.id == t))
                    .or_else(|| main_town(map, &r.id))
                    .map(|p| p.at)
                    .unwrap_or_else(|| centre(&r.outline));
                let reach_m = r
                    .outline
                    .iter()
                    .flatten()
                    .map(|q| flat::dist(q, town))
                    .fold(1.0_f32, f32::max);
                RegionField {
                    band: [r.levels[0] as f32, r.levels[1] as f32],
                    town,
                    reach_m,
                    anchors: rl.map(|l| l.levels.anchors.clone()).unwrap_or_default(),
                }
            })
            .collect();
        let st = &life.starters;
        let rings = st
            .towns
            .keys()
            .filter_map(|t| map.places.iter().find(|p| &p.id == t))
            .map(|p| RingField {
                at: p.at,
                from_m: p.footprint_m.unwrap_or(0.0) + st.inner_m,
                to_m: st.outer_m,
                fade_m: st.fade_m,
                levels: st.levels,
                curve: st.curve,
            })
            .collect();
        LevelField { regions, rings, roads: life.roads.clone() }
    }

    /// The level of region `r`'s own field at a point.
    pub fn of_region(&self, r: usize, p: P2) -> f32 {
        let f = &self.regions[r];
        let d = flat::dist(p, f.town);
        let t = (d / f.reach_m).clamp(0.0, 1.0);
        let mut level = f.band[0] + (f.band[1] - f.band[0]) * t;
        for a in &f.anchors {
            let d = flat::dist(p, a.at);
            let w = 1.0 - crate::noise::smoothstep(a.radius_m * 0.5, a.radius_m, d);
            level += (a.level - level) * w;
        }
        level.clamp(f.band[0], f.band[1])
    }

    /// The level at a point, blended across region borders as the land is,
    /// and following a start town's ring near one.
    pub fn at(&self, continent: &Continent, p: P2) -> f32 {
        let mut level = self.regions_at(continent, p);
        for r in &self.rings {
            let (ring, w) = r.at(dist(r.at, p));
            level += (ring - level) * w;
        }
        level
    }

    /// Whether a group of `level` may walk over `p`: its land ends where
    /// those who live there are more than [`rules::ABOVE_LAND`] below it. Over
    /// a border a level can jump from 10 to 36, and whoever hunts there has
    /// no reason to expect such a foe. (Start towns' rings keep strangers
    /// off by themselves, `crosses_starter`.)
    pub fn takes(&self, continent: &Continent, level: u32, p: P2) -> bool {
        let region = &continent.map.regions[continent.region_index(p[0], p[1])];
        level <= band_level(self.regions_at(continent, p), region) + rules::ABOVE_LAND
    }

    /// The ground that whoever lives at `home` keeps to on a round: off every
    /// war, off the roads whose guards are not of its `faction`
    /// ([`roads::Roads::roams`]), and on land that [`takes`](Self::takes) them.
    /// (A den of the story may stand far above its own land, or beside a road.
    /// Then the land's level, or the road, does not bound it.)
    pub fn rounds<'a>(&'a self, continent: &'a Continent, level: u32, home: P2, faction: Option<&'a str>) -> impl Fn(P2) -> bool + 'a {
        let bound = self.takes(continent, level, home);
        let off_roads = self.roads.roams(continent, faction, home);
        move |p| {
            !continent.map.war_ground().near(p, 0.0)
                && (!bound || self.takes(continent, level, p))
                && (!off_roads || self.roads.roams(continent, faction, p))
        }
    }

    /// Whether a work of `front` belongs at `p`: on land about as strong as
    /// that under its camps (a border can run right past a battlefield, and
    /// the land behind it is another traveller's), and out of the ring where
    /// newcomers hunt, `band_m` wide.
    pub fn takes_work(&self, continent: &Continent, front: &crate::fronts::Front, p: P2, band_m: f32) -> bool {
        let here = land_level(self, continent, p);
        let own = |&camp: &P2| here.abs_diff(land_level(self, continent, camp)) <= rules::ABOVE_LAND;
        front.at.iter().any(own) && !self.crosses_starter(p, p, crate::fronts::WORK_M, band_m)
    }

    /// The level at a point from the regions alone, without the start
    /// towns' rings: what hand-placed life (the map's places, the story
    /// pockets) is set at, so a den near a start town keeps its strength.
    pub fn regions_at(&self, continent: &Continent, p: P2) -> f32 {
        continent
            .regions_at(p[0], p[1])
            .iter()
            .filter(|(_, w)| *w > 0.0)
            .map(|&(r, w)| self.of_region(r, p) * w)
            .sum::<f32>()
    }
}

/// A region's largest settlement.
fn main_town<'a>(map: &'a WorldMap, region: &str) -> Option<&'a Place> {
    let rank = |s: Option<&str>| match s {
        Some("capital") => 4,
        Some("town") => 3,
        Some("village") => 2,
        Some("hamlet") => 1,
        _ => 0,
    };
    map.places
        .iter()
        .filter(|p| p.kind == "settlement" && p.region == region)
        .max_by_key(|p| rank(p.size.as_deref()))
}

fn centre(rings: &[Vec<P2>]) -> P2 {
    let pts: Vec<&P2> = rings.iter().flatten().collect();
    let n = pts.len().max(1) as f32;
    [
        pts.iter().map(|p| p[0]).sum::<f32>() / n,
        pts.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

/// Equipment rolled once for the site, shared by simulation and scenery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiteEquipment {
    pub shelters: usize,
    pub totem: bool,
    pub stones: usize,
    pub mark: Option<ShelterMark>,
}

/// A camp the plan put on the land.
#[derive(Clone, Debug, PartialEq)]
pub struct PlannedCamp {
    pub id: String,
    pub name: String,
    pub region: String,
    pub recipe: String,
    pub at: P2,
    /// The level field here, rounded.
    pub level: u32,
    pub seed: u32,
    pub site: Option<SiteEquipment>,
    /// Visual stage for camps with a site (defaults to `Bivouac`).
    pub stage: CampStage,
    /// Its round (relative to `at`) and pauses.
    pub patrol: Option<(Vec<P2>, [f32; 2])>,
    pub mobs: Vec<PlannedMob>,
    /// The habitat pocket it lives in (its id), if any.
    pub pocket: Option<String>,
    /// Its people's faction (`factions.json`), if any.
    pub faction: Option<String>,
    /// When it is out (`places::TIMES`; its habitat's `active`).
    pub active: Vec<String>,
    /// Part of a start town's ring (`starter_rings.json`): it comes back
    /// sooner after a kill.
    pub starter: bool,
    /// Out only part of the time: `[every_s, out_s, phase_s]` (a start
    /// town's roamer); `None`: whenever its `active` hours say.
    pub window: Option<[f32; 3]>,
    /// The part of an owned road its guards keep.
    pub beat: Option<roads::Beat>,
    /// Its first one has a lantern burning at night.
    pub lantern: bool,
    /// What its first one carries from the start of the round to its last point (a .glb).
    pub carries: Option<String>,
}

/// Everything the plan put on the land: the habitat pockets and the camps.
#[derive(Clone, Debug, Default)]
pub struct LifePlan {
    pub pockets: Vec<PlacedPocket>,
    pub camps: Vec<PlannedCamp>,
    /// Where patrols of enemy factions pass each other: they fight there.
    pub clashes: Vec<Clash>,
    /// Pits, snares and ambushes.
    pub hidden: Vec<traps::Hidden>,
    /// Traps and ambushes the region files ask for that found no spot, with the reasons.
    pub hidden_short: Vec<String>,
    /// The places that change hands, with whose camps are whose.
    pub held: Vec<HeldPlace>,
    /// Kinds of places a region wants to change hands that found no room, with the reasons.
    pub held_short: Vec<String>,
}

/// Two patrols of enemy factions whose walks come close.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct Clash {
    /// Where the first one's walk comes closest to the other's.
    pub at: P2,
    /// The two camps' ids.
    pub camps: [String; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlannedMob {
    pub creature: String,
    pub level: u32,
    pub role: Option<String>,
    /// Relative to the camp (its place in the file for a patrol); zero at a site.
    pub at: P2,
    pub yaw_deg: f32,
    /// It waits on silk over its place.
    pub silk: Option<Silk>,
    /// It waits like a statue, until somebody is this near (m).
    pub statue: Option<f32>,
}

/// What the plan asks of the land beyond the continent's own answers.
pub trait LifeLand: Sync {
    /// meadow, wood_edge or wood; `None` where nothing lives (water, town,
    /// bare rock, road).
    fn habitat(&self, x: f32, z: f32) -> Option<&'static str>;
}

/// Rules a camp's ground keeps.
pub mod rules {
    /// From a settlement's edge, so its mobs never leash into the town.
    pub const TOWN_M: f32 = 120.0;
    /// From the edge of any other place of the map (dungeons, landmarks).
    pub const PLACE_M: f32 = 60.0;
    /// From a camp of a war front: its field reaches half the way to the
    /// other camp, 105 m from this one.
    pub const WAR_CAMP_M: f32 = 95.0;
    /// Nobody without a part in a war lives or makes a round this near its
    /// ground (the field between the camps, and its works in the country
    /// round it). A road may pass nearer, and those on it with it.
    pub const WAR_GROUND_M: f32 = 40.0;
    /// A walk leads over land at most this many levels below its walkers.
    pub const ABOVE_LAND: u32 = 5;
    /// Beyond the pads of the Circle of Nations, its embassies and the
    /// Athenaeum (Arnd, 2026-12-20: keep mobs away from them): no camp
    /// stands and no walk passes nearer.
    pub const EMBASSY_M: f32 = 42.0;
    /// From the middle of a giant tree, whose foot and roots are solid.
    pub const GIANT_M: f32 = 17.0;
    /// From a road's middle and a river's.
    pub const ROAD_M: f32 = 45.0;
    /// No camp and no patrol nearer than this to lava.
    pub const LAVA_M: f32 = 26.0;
    pub const RIVER_M: f32 = 40.0;
    /// From the coast.
    pub const COAST_M: f32 = 60.0;
    /// Steepest ground a camp's middle and its ring stand on (rise per metre).
    pub const SLOPE: f32 = 0.2;
    /// Steepest middle for a camp without a site (packs, patrols): they lie in the open.
    pub const PACK_SLOPE: f32 = 0.28;
    /// Steepest ground a patrol walks over.
    pub const WALK_SLOPE: f32 = 0.45;
    /// Steepest rise from cell to cell of [`super::Reach`] a character
    /// walks up (Engine's character climbs 45 degree slopes; a little
    /// under, for the coarse cells).
    pub const REACH_SLOPE: f32 = 0.9;
    /// The ring checked round a camp's middle.
    pub const RING_M: f32 = 14.0;
    /// Least distance between any two groups.
    pub const GROUP_GAP_M: f32 = 40.0;
    /// Clear of an authored map (it has its own camps).
    pub const PATCH_M: f32 = 120.0;
    /// Least distance between the homes of two enemy factions' groups.
    pub const FACTION_GAP_M: f32 = 300.0;
    /// Patrols of enemy factions whose walks come this close clash.
    pub const CLASH_M: f32 = 40.0;
    /// An enemy road patrol this near on the same road: walk to meet it.
    pub const MEET_M: f32 = 900.0;
    /// Patrols sent to meet are at most this many levels apart; each then
    /// steps up to [`CLASH_STEP`] levels towards the other (within two of
    /// its land), so the fight is close.
    pub const MEET_LEVELS: u32 = 3;
    pub const CLASH_STEP: i32 = 2;
    /// Road patrols start this far apart along a road at most (candidates).
    pub const ROAD_STEP_M: f32 = 60.0;
}

fn story_camps(
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    levels: LevelsOf,
    keep: &[KeepOut],
    seed: u64,
) -> Result<Vec<PlannedCamp>, AreaError> {
    let map = &continent.map;
    // They were set down by hand: a guarded road past their door does not
    // hold them (its guards fight them when they come near).
    let field = &LevelField { roads: roads::Roads::default(), ..field.clone() };
    let mut out: Vec<PlannedCamp> = Vec::new();
    // The story pockets' own people first (they are what makes the place).
    // Every misfit at once, not the first only.
    let mut story_why: Vec<String> = Vec::new();
    for (pid, lines) in &life.story.pockets {
        let Some(k) = keep.iter().find(|k| &k.id == pid) else {
            return Err(AreaError(format!(
                "story_life.json: no story pocket {pid} in pockets.json"
            )));
        };
        let ri = continent.region_index(k.at[0], k.at[1]);
        let region = &map.regions[ri];
        for (li, line) in lines.iter().enumerate() {
            let s = hash3(seed, li as i64 + 7, pid.len() as i64 * 131 + k.at[0] as i64);
            let mut rng = Rng::new(s);
            if rng.f32() >= line.chance {
                continue;
            }
            // Round the pocket, each line a golden angle on from the last.
            let base = (hash3(seed, pid.len() as i64, 0x5707) % 360) as f32;
            let a = line.bearing_deg.unwrap_or(base + li as f32 * 137.5).to_radians();
            // The recipe belongs to the centre's region. If the offset
            // crosses a border, try the nearest bearings on the same ring.
            let at = (0..12).find_map(|i| {
                let turn = ((i + 1) / 2) as f32 * if i % 2 == 0 { -30. } else { 30. };
                let angle = a + turn.to_radians();
                let p = [
                    k.at[0] + line.off_m * angle.sin(),
                    k.at[1] + line.off_m * angle.cos(),
                ];
                (continent.region_index(p[0], p[1]) == ri
                    && out
                        .iter()
                        .all(|other| dist(other.at, p) >= rules::GROUP_GAP_M))
                .then_some(p)
            });
            let Some(at) = at else {
                story_why.push(format!(
                    "story pocket {pid}: no room for {} in {}",
                    line.recipe, region.id
                ));
                continue;
            };
            let recipe = &life.recipes[&line.recipe];
            let lvl = band_level(field.regions_at(continent, at), region);
            // A story pocket set on a map place (a hand area, a camp ground)
            // belongs to it: its people may walk that place's ground.
            let home = map
                .places
                .iter()
                .filter(|pl| pl.kind != "settlement")
                .find(|pl| dist(pl.at, k.at) < pl.footprint_m.unwrap_or(0.0) + rules::PLACE_M)
                .map(|pl| pl.id.as_str());
            let Some(mut camp) = make(
                continent,
                field,
                recipe,
                region,
                ri,
                0,
                at,
                lvl,
                rng.next_u64(),
                levels,
                home,
                None,
            ) else {
                story_why.push(format!(
                    "story pocket {pid}: {} does not fit there (level {lvl}, region {}; or no room for its round)",
                    recipe.id, region.id
                ));
                continue;
            };
            camp.id = format!("{pid}_{li}");
            camp.active = match &line.active {
                Some(a) => a.clone(),
                None => life
                    .habitats
                    .get(&recipe.id)
                    .map_or_else(|| vec!["always".into()], |h| h.active.clone()),
            };
            camp.pocket = Some(pid.clone());
            out.push(camp);
        }
    }
    if !story_why.is_empty() {
        return Err(AreaError(story_why.join("; ")));
    }
    Ok(out)
}

/// Plans the habitat pockets and ALL camps of every alpha region of
/// `continent` (both fixed special places and open-land packs/patrols):
/// used by offline world surveys and calibration tools.
#[allow(clippy::too_many_arguments)]
pub fn plan_camps(
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    land: &dyn LifeLand,
    levels: LevelsOf,
    enemies: &dyn Fn(&str, &str) -> bool,
    keep: &[KeepOut],
    seed: u64,
) -> Result<LifePlan, AreaError> {
    plan_camps_scoped(continent, life, field, land, levels, enemies, keep, seed, true)
}

/// Plans habitat pockets and ONLY the fixed special places of `continent`:
/// story pockets, authored `at_places`, starter town rings & roamers,
/// reserved named-rare host camps, terrain-coupled camp sites (`site.is_some()`),
/// and clashing road patrols (`patrol.road`). Stateless open-land packs and
/// non-road patrols are evaluated on-demand per 128 m cell via
/// [`crate::overland_cells::OverlandGuidelines`].
#[allow(clippy::too_many_arguments)]
pub fn plan_fixed_camps(
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    land: &dyn LifeLand,
    levels: LevelsOf,
    enemies: &dyn Fn(&str, &str) -> bool,
    keep: &[KeepOut],
    seed: u64,
) -> Result<LifePlan, AreaError> {
    plan_camps_scoped(continent, life, field, land, levels, enemies, keep, seed, false)
}

#[allow(clippy::too_many_arguments)]
fn plan_camps_scoped(
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    land: &dyn LifeLand,
    levels: LevelsOf,
    enemies: &dyn Fn(&str, &str) -> bool,
    keep: &[KeepOut],
    seed: u64,
    include_overland: bool,
) -> Result<LifePlan, AreaError> {
    for r in life.recipes.values() {
        for m in &r.mobs {
            if levels(&m.creature).is_none() {
                return Err(AreaError(format!(
                    "camp recipe {}: no creature {}",
                    r.id, m.creature
                )));
            }
        }
    }
    let mixes: BTreeMap<String, (BTreeMap<String, f32>, Clump)> = life
        .regions
        .iter()
        .map(|(id, r)| (id.clone(), (r.pockets.clone(), r.clump.clone())))
        .collect();
    let pockets = plan_pockets(continent, land, &life.kinds, &mixes, keep, seed)?;
    let shapes = HabitatPocketPlan::resolve(continent, &pockets, &life.kinds);
    let mut out = story_camps(continent, life, field, levels, keep, seed)?;
    let mut taken: BTreeMap<String, Vec<P2>> = BTreeMap::new();
    for camp in &out {
        taken.entry(camp.recipe.clone()).or_default().push(camp.at);
    }
    place_at_places(continent, life, field, levels, seed, &mut out, &mut taken)?;
    let held_spots = holders::spots(continent, life, keep);
    let moving = plant_starter_rings(continent, life, field, levels, seed, &held_spots, &mut out, &mut taken)?;
    let before = out.len();
    place_region_life(
        continent,
        life,
        field,
        land,
        &pockets,
        &shapes,
        levels,
        enemies,
        seed,
        include_overland,
        &mut out,
        &mut taken,
    );
    // The packs the game brings in near a player, after everything here.
    let packs = (out[before..].iter())
        .filter(|c| include_overland && life.recipes[&c.recipe].is_overland())
        .map(|c| c.id.clone())
        .collect();
    let (hidden, hidden_short) = traps::plan(continent, life, field, levels, enemies, seed, &mut out)?;
    // Last, so that no constant home moves (or loses its save key) for them.
    // The packs keep clear of them, in the game as in a survey.
    let (mut held, held_short) = holders::Lots { continent, life, field, levels, enemies, keep, pockets: &shapes, packs, seed }.plan(&mut out)?;
    held.extend(smugglers::plan(continent, life, field, levels, seed, &mut out)?);
    held.extend(moving);
    send_to_meet(continent, field, &mut out, enemies, life);
    let clashes = clashes(&out, enemies, &held_camps(&held));
    even_out(&mut out, &clashes, levels);
    // Last: whoever owns a road, the wild has its homes where it had them.
    out.extend(roads::plan(continent, &life.roads, field, levels, seed)?);
    Ok(LifePlan {
        pockets,
        camps: out,
        clashes,
        hidden,
        hidden_short,
        held,
        held_short,
    })
}

fn place_at_places(
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    levels: LevelsOf,
    seed: u64,
    out: &mut Vec<PlannedCamp>,
    taken: &mut BTreeMap<String, Vec<P2>>,
) -> Result<(), AreaError> {
    let map = &continent.map;
    for (ri, region) in map.regions.iter().enumerate() {
        let Some(rl) = life.regions.get(&region.id) else {
            continue;
        };
        for (n, ap) in rl.at_places.iter().enumerate() {
            let place = map
                .places
                .iter()
                .find(|p| p.id == ap.place)
                .expect("checked at load");
            let recipe = &life.recipes[&ap.recipe];
            let at = [place.at[0] + ap.offset_m[0], place.at[1] + ap.offset_m[1]];
            let lvl = band_level(field.regions_at(continent, at), region);
            let s = hash3(seed, ri as i64 * 7919, n as i64 + 100_000);
            let mut camp = make(
                continent,
                field,
                recipe,
                region,
                ri,
                n,
                at,
                lvl,
                s,
                levels,
                Some(&place.id),
                None,
            )
            .ok_or_else(|| {
                AreaError(format!(
                    "region {}: {} does not fit at {} (level {lvl})",
                    region.id, recipe.id, place.id
                ))
            })?;
            if ap.offset_m != [0., 0.] {
                let [dx, dz] = ap.offset_m;
                camp.id = format!("{}_at_{}_{}_{}_{}", region.id, place.id, recipe.id, dx, dz);
            }
            if let Some(times) = ap.active.as_ref().or(life.habitats.get(&recipe.id).map(|h| &h.active)) {
                camp.active = times.clone();
            }
            taken.entry(recipe.id.clone()).or_default().push(camp.at);
            out.push(camp);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn place_region_life(
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    land: &dyn LifeLand,
    pockets: &[PlacedPocket],
    shapes: &[crate::places::ResolvedHabitatPocket],
    levels: LevelsOf,
    enemies: &dyn Fn(&str, &str) -> bool,
    seed: u64,
    include_overland: bool,
    out: &mut Vec<PlannedCamp>,
    taken: &mut BTreeMap<String, Vec<P2>>,
) {
    for (ri, region) in continent.map.regions.iter().enumerate() {
        // Any region with a life table lives, in the alpha or not.
        let Some(rl) = life.regions.get(&region.id) else {
            continue;
        };
        let mut n = rl.at_places.len();
        let rseed = hash3(seed, ri as i64, 0x90C);
        let (_, km2) = region_samples(continent, ri, 400, rseed);
        let mut reserved = vec![0; rl.life.len()];
        let mut candidates = BTreeMap::new();
        for (li, priority) in life.turns(&region.id, &rl.life) {
            let line = &rl.life[li];
            let recipe = &life.recipes[&line.recipe];
            if !include_overland && priority == 0 && recipe.is_overland() {
                continue;
            }
            let habitat = &life.habitats[&line.recipe];
            let lseed = hash3(rseed, li as i64, 0x11FE);
            let mut rng = Rng::new(lseed);
            let quota = (line.per_km2 * km2 * rng.range([0.8, 1.2])).round() as usize;
            let want = if priority > 0 {
                priority
            } else {
                quota.saturating_sub(reserved[li])
            };
            if want == 0 {
                continue;
            }
            let slope = if recipe.site.is_some() {
                rules::SLOPE
            } else {
                rules::PACK_SLOPE
            };
            let ok = |p: P2| {
                if rl.bog && recipe.site.is_none() {
                    bog_ground_ok(continent, p, slope)
                } else {
                    ground_ok(continent, p, None, slope)
                }
            };
            let level_fit = |p: P2| {
                let lvl = band_level(field.at(continent, p), region);
                if fits_level(recipe, lvl, levels) {
                    1.0
                } else {
                    0.0
                }
            };
            let on_road = recipe.patrol.as_ref().is_some_and(|p| p.road);
            let hs = candidates.remove(&li).unwrap_or_else(|| {
                if on_road {
                    road_homes(continent, ri, lseed, &level_fit)
                } else {
                    homes(
                        continent,
                        land,
                        habitat,
                        shapes,
                        ri,
                        quota.max(priority),
                        &rl.clump,
                        lseed,
                        &ok,
                        &level_fit,
                    )
                }
            });
            let all: Vec<P2> = out.iter().map(|c| c.at).collect();
            let sites: Vec<P2> = out
                .iter()
                .filter(|c| c.site.is_some())
                .map(|c| c.at)
                .collect();
            let camp_m = habitat.avoids.get("camp").copied().unwrap_or(0.0);
            let mut same = taken.get(&recipe.id).cloned().unwrap_or_default();
            let picks = pick_homes(
                &hs,
                want * 2,
                habitat.territory_m,
                rules::GROUP_GAP_M,
                camp_m,
                &mut same,
                &all,
                &sites,
                lseed,
            );
            let mut placed = 0usize;
            for i in picks {
                if placed >= want {
                    break;
                }
                if let Some(f) = &recipe.faction {
                    let near_enemy = out.iter().any(|c| {
                        c.faction
                            .as_deref()
                            .is_some_and(|g| enemies(f, g) || enemies(g, f))
                            && dist(c.at, hs[i].at) < rules::FACTION_GAP_M
                    });
                    if near_enemy {
                        continue;
                    }
                }
                let h = hash3(lseed, i as i64, n as i64);
                let lvl = band_level(field.at(continent, hs[i].at), region);
                let resident = recipe.resident_at(habitat, &hs[i], h);
                let Some(mut c) = make(
                    continent,
                    field,
                    resident.as_ref().unwrap_or(recipe),
                    region,
                    ri,
                    n,
                    hs[i].at,
                    lvl,
                    h,
                    levels,
                    None,
                    None,
                ) else {
                    continue;
                };
                c.pocket = hs[i].pocket.map(|k| pockets[k].id.clone());
                c.active = life.times(&region.id, &recipe.id).to_vec();
                taken.entry(recipe.id.clone()).or_default().push(c.at);
                out.push(c);
                n += 1;
                placed += 1;
            }
            if priority > 0 {
                reserved[li] = placed;
                candidates.insert(li, hs);
            }
        }
    }
}

/// Places each start town's ring (`starter_rings.json`): its groups in
/// order, each at a spot of the ring where the level field fits it, clear
/// of the town by the ring's `inner_m` (its rounds too), of every other
/// group and of the places that change hands (`held`) by `gap_m`, and of a
/// landmark's tougher camps by `tougher`. A line
/// that finds room for fewer than half its groups is an error: the ring
/// would be thin without anyone noticing.
fn plant_starter_rings(
    continent: &Continent,
    life: &LifeData,
    field: &LevelField,
    levels: LevelsOf,
    seed: u64,
    held: &[P2],
    out: &mut Vec<PlannedCamp>,
    taken: &mut BTreeMap<String, Vec<P2>>,
) -> Result<Vec<HeldPlace>, AreaError> {
    let st = &life.starters;
    let rings: Vec<StartRing> = (st.towns.iter().enumerate())
        .map(|(ti, (town, ring))| {
            let place = continent
                .map
                .places
                .iter()
                .find(|p| &p.id == town)
                .expect("checked at load");
            StartRing { ti, town, ring, place, st, field }
        })
        .collect();
    let others = standing(out, held);
    // Rings too far apart to meet are planted side by side; one that could
    // meet a ring before it waits for that one's groups.
    let planted = spread::map(&rings, |r| {
        let alone = rings[..r.ti].iter().all(|o| {
            dist(o.place.at, r.place.at) > o.farthest() + r.farthest() + r.gap_m()
        });
        alone.then(|| r.plant(continent, life, levels, seed, &others))
    });
    let mut moving = vec![];
    for (r, planted) in rings.iter().zip(planted) {
        let (camps, places) = match planted {
            Some(camps) => camps?,
            None => {
                r.plant(continent, life, levels, seed, &standing(out, held))?
            }
        };
        for c in camps.iter().filter(|c| c.window.is_none()) {
            taken.entry(c.recipe.clone()).or_default().push(c.at);
        }
        out.extend(camps);
        moving.extend(places);
    }
    Ok(moving)
}

/// A camp that stands before a ring is planted.
struct Standing {
    at: P2,
    /// The level a ring's group shies from. A group of another ring has none.
    top: Option<u32>,
}

fn standing(camps: &[PlannedCamp], held: &[P2]) -> Vec<Standing> {
    let top = |c: &PlannedCamp| c.mobs.iter().map(|m| m.level).max().filter(|_| !c.starter);
    let held = held.iter().map(|&at| Standing { at, top: None });
    camps.iter().map(|c| Standing { at: c.at, top: top(c) }).chain(held).collect()
}

/// What creatures of a kind may be: its levels.
pub type LevelsOf<'a> = &'a (dyn Fn(&str) -> Option<[u32; 2]> + Sync);

/// A start town and its ring.
struct StartRing<'a> {
    ti: usize,
    town: &'a String,
    ring: &'a StarterRing,
    place: &'a Place,
    st: &'a StarterRings,
    field: &'a LevelField,
}

impl StartRing<'_> {
    /// Where its groups begin, metres from the town's middle.
    fn from(&self) -> f32 {
        self.place.footprint_m.unwrap_or(0.0) + self.st.inner_m
    }

    /// How far out its groups may walk.
    fn rim(&self) -> f32 {
        self.from() + self.st.bands.last().expect("checked").to_m + 120.0
    }

    /// The middle of the ring, where its roamers go round.
    fn mid(&self) -> f32 {
        (self.from() + self.st.outer_m) * 0.5
    }

    /// No group of it is made farther out than this.
    fn farthest(&self) -> f32 {
        self.rim().max(self.mid() + ROAM_OUT_M)
    }

    /// Its groups and roamers, clear of the `others` that stand already, and
    /// which of them have two homes.
    fn plant(
        &self,
        continent: &Continent,
        life: &LifeData,
        levels: LevelsOf,
        seed: u64,
        others: &[Standing],
    ) -> Result<(Vec<PlannedCamp>, Vec<HeldPlace>), AreaError> {
        let &StartRing { ti, town, ring, place, st, field } = self;
        let map = &continent.map;
        let mut out: Vec<PlannedCamp> = vec![];
        let from = self.from();
        let keep = Some((place.at, from));
        // Only ground a new character walks to from the gate: no starter
        // camp up on a mesa top or bench the cliffs cut off.
        let rim = self.rim();
        let reach = Reach::from_town(continent, place, rim + Reach::CELL_M * 2.0);
        let tseed = hash3(seed, ti as i64 + 1, 0x57A7);
        let mut rng = Rng::new(tseed);
        // Spots of the ring, even over its area, in a seeded order.
        let home_ri = continent.region_index(place.at[0], place.at[1]);
        let mut n = 0usize;
        let mut inner = from;
        for (bi, band) in st.bands.iter().enumerate() {
            let outer = from + band.to_m;
            // Spots of the band, even over its area, in a seeded order.
            let mut placed = 0u32;
            // A ring short of ground looks four times as long, before the game refuses to start.
            let tries = band.count as usize * 40;
            for si in 0..tries * 4 {
                if placed >= band.count || (si >= tries && placed * 2 >= band.count) {
                    break;
                }
                let a = rng.f32() * std::f32::consts::TAU;
                let r2 = inner * inner + (outer * outer - inner * inner) * rng.f32();
                let r = r2.sqrt();
                let p = [place.at[0] + r * a.sin(), place.at[1] + r * a.cos()];
                if !self.open(continent, &reach, p, self.gap_m(), others, out.iter().map(|c| c.at)) {
                    continue;
                }
                let lvl = Self::level_at(band, [inner, outer], r);
                let tough = lvl + st.tougher.levels;
                if others.iter().any(|o| o.top >= Some(tough) && dist(o.at, p) < st.tougher.gap_m) {
                    continue;
                }
                // Only in the town's own region: its kinds live there (the
                // bestiary's `where`), and a neighbour's levels may be higher.
                let ri = continent.region_index(p[0], p[1]);
                if ri != home_ri {
                    continue;
                }
                let region = &map.regions[ri];
                // A kind whose every mob can be this level.
                let fit: Vec<&RingLine> = ring
                    .groups
                    .iter()
                    .filter(|l| {
                        l.shifts().iter().flat_map(|(r, _)| &life.recipes[*r].mobs).all(|m| {
                            levels(&m.creature).is_some_and(|[lo, hi]| lo <= lvl && lvl <= hi)
                        })
                    })
                    .collect();
                let total: f32 = fit.iter().map(|l| l.weight).sum();
                if fit.is_empty() {
                    continue;
                }
                let mut pick = rng.f32() * total;
                let line = fit
                    .iter()
                    .find(|l| {
                        pick -= l.weight;
                        pick < 0.0
                    })
                    .unwrap_or(fit.last().expect("not empty"));
                let h = hash3(tseed, bi as i64, si as i64);
                // Everybody who has the spot in turn finds room on it, or nobody does:
                // so those two get a few rounds to choose from.
                let shifts = line.shifts();
                let rounds = if shifts.len() > 1 { 8 } else { 1 };
                let find = |k: usize, recipe: &String, active: &[String]| {
                    (0..rounds).find_map(|round| {
                        let nth = (k * rounds + round) as i64;
                        let h = if nth == 0 { h } else { hash3(h, nth, 0x7A2) };
                        let mut c = make(
                            continent, field, &life.recipes[recipe], region, ri, n + k, p, lvl, h, levels,
                            Some(town), keep,
                        )?;
                        // Its walk stays near the ring (no wandering far past the
                        // rim) and on ground the gate reaches.
                        let strays = self.strays(&c, &reach);
                        c.id = format!("{town}_start_{}", n + k);
                        c.starter = true;
                        c.active = active.to_vec();
                        (!strays).then_some(c)
                    })
                };
                let camps: Vec<PlannedCamp> =
                    shifts.iter().enumerate().filter_map(|(k, (recipe, active))| find(k, recipe, active)).collect();
                if camps.len() <= usize::from(line.in_turn.is_some()) {
                    continue;
                }
                let size = if band.most <= 1 || rng.f32() < band.singles {
                    1
                } else {
                    2 + (rng.f32() * (band.most - 1) as f32) as usize
                };
                for mut c in camps {
                    c.mobs.truncate(size.min(band.most as usize).max(1));
                    for m in &mut c.mobs {
                        m.level = lvl;
                    }
                    out.push(c);
                    n += 1;
                }
                placed += 1;
            }
            if placed * 2 < band.count {
                return Err(AreaError(format!(
                    "starter_rings.json {town}: room for only {placed} of {} groups in band {bi} (ground or spacing)",
                    band.count
                )));
            }
            inner = outer;
        }
        self.send_roamers(continent, &reach, tseed, &mut rng, &mut out)?;
        // Last, so that no home of before moves for them.
        let places = self.second_homes(continent, life, levels, tseed, &reach, others, &mut out);
        Ok((out, places))
    }

    /// The bosses that walk round the town, each a circuit of its own.
    fn send_roamers(
        &self,
        continent: &Continent,
        reach: &Reach,
        tseed: u64,
        rng: &mut Rng,
        out: &mut Vec<PlannedCamp>,
    ) -> Result<(), AreaError> {
        let &StartRing { town, ring, place, st, .. } = self;
        let keep = Some((place.at, self.from()));
        for (k, r) in ring.roamers.iter().enumerate() {
            let mid = self.mid();
            let start = rng.f32() * std::f32::consts::TAU;
            let walk = ring_circuit(continent, place, town, keep, reach, mid, start).ok_or_else(
                || {
                    AreaError(format!(
                        "starter_rings.json {town}: no walkable circuit for {} round the ring",
                        r.boss
                    ))
                },
            )?;
            let at = walk[0];
            let ri = continent.region_index(at[0], at[1]);
            let region = &continent.map.regions[ri];
            let route: Vec<P2> = walk.iter().map(|q| [q[0] - at[0], q[1] - at[1]]).collect();
            let phase = (hash3(tseed, k as i64, 0xB055) % 10_000) as f32 / 10_000.0 * r.every_s;
            out.push(PlannedCamp {
                id: format!("{town}_roamer_{k}"),
                name: r.boss.clone(),
                region: region.id.clone(),
                recipe: format!("roamer:{}", r.boss),
                at,
                level: st.levels[1].round() as u32,
                seed: (hash3(tseed, k as i64, 0x5EED) >> 32) as u32,
                site: None,
                stage: CampStage::default(),
                patrol: Some((route, [6.0, 20.0])),
                mobs: vec![PlannedMob {
                    creature: r.boss.clone(),
                    // The boss's own level (the game reads it from the bestiary).
                    level: 0,
                    role: None,
                    at: [0.0, 0.0],
                    yaw_deg: 0.0,
                    silk: None,
                    statue: None,
                }],
                pocket: None,
                faction: None,
                active: vec!["always".into()],
                starter: true,
                window: Some([r.every_s, r.out_s, phase]),
                beat: None,
                lantern: false,
                carries: None,
            });
        }
        Ok(())
    }
}

/// A circuit round a start town at about `mid` m from its middle: sixteen
/// points a step apart, each moved in or out to walkable ground, joined by
/// legs a walker can take, back to the first where it can (round a mesa
/// the cliffs leave an arc, walked there and back). Try finer steps round
/// fields when no coarse route works. `None` if what can be
/// joined is under 400 m long.
fn ring_circuit(
    continent: &Continent,
    place: &Place,
    town: &str,
    keep: Option<(P2, f32)>,
    reach: &Reach,
    mid: f32,
    start: f32,
) -> Option<Vec<P2>> {
    let walkable = |p: P2| {
        // Over roads too: a circuit round a town crosses the roads out of it.
        open_walk(continent, p, Some(town))
            && keep.is_none_or(|(c, m)| dist(c, p) >= m)
            && reach.reached(p)
    };
    let leg_ok = |a: P2, b: P2| {
        let n = (dist(a, b) / 8.0).ceil().max(1.0) as usize;
        (1..=n).all(|k| {
            let f = k as f32 / n as f32;
            walkable([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f])
        }) && !continent.farm_bound_across(a, b, BOUND_CLEAR_M)
    };
    // From each of the sixteen bearings in turn (cliffs can cut a
    // bearing off): the longest chain wins.
    let chain = |first: usize| {
        let mut pts: Vec<P2> = Vec::new();
        for i in first..first + 16 {
            let a = start + i as f32 * std::f32::consts::TAU / 16.0;
            let found = [0.0, 50.0, -50.0, 100.0, -100.0, 150.0, -150.0, ROAM_OUT_M]
                .iter()
                .find_map(|dr| {
                    let r = mid + dr;
                    let p = [place.at[0] + r * a.sin(), place.at[1] + r * a.cos()];
                    (walkable(p) && pts.last().is_none_or(|&l| leg_ok(l, p))).then_some(p)
                });
            if let Some(p) = found {
                pts.push(p);
            }
        }
        // Close the loop where the last leg allows it.
        if pts.len() >= 2 && leg_ok(pts[pts.len() - 1], pts[0]) {
            pts.push(pts[0]);
        }
        pts
    };
    // Prefer existing routes, but discard short arcs before ranking by points.
    let length = |pts: &[P2]| pts.windows(2).map(|w| dist(w[0], w[1])).sum::<f32>();
    spread::each(16, chain)
        .into_iter()
        .filter(|p| length(p) >= ROAM_M)
        .max_by_key(|p| p.len())
        .or_else(|| field_arc(place.at, mid, start, walkable, leg_ok))
}

const ROAM_M: f32 = 400.0;
/// How far outside its circle a roamer's round may bulge ([`field_arc`] too).
const ROAM_OUT_M: f32 = 200.0;

/// The coarse bearings can be over 170 m apart at a capital. A single
/// field wall can veto every chord. Only then try short legs, retaining a
/// way to each radius so a dead end inside a field cannot hide a way round.
/// The same walk and leg checks apply. The walker retraces an open arc.
fn field_arc(
    centre: P2,
    mid: f32,
    start: f32,
    walkable: impl Fn(P2) -> bool,
    leg_ok: impl Fn(P2, P2) -> bool,
) -> Option<Vec<P2>> {
    const STEPS: usize = 192;
    const LANES: usize = 29; // -150 to +200 m at 12.5 m intervals
    let mut prev = vec![Vec::<P2>::new(); LANES];
    // Two turns cover any arc straddling the starting bearing.
    for i in 0..2 * STEPS {
        let a = start + (i % STEPS) as f32 * std::f32::consts::TAU / STEPS as f32;
        let (x, z) = a.sin_cos();
        let mut next = vec![Vec::new(); LANES];
        for (j, path) in next.iter_mut().enumerate() {
            let r = mid - 150.0 + j as f32 * 12.5;
            let p = [centre[0] + r * x, centre[1] + r * z];
            if r <= 0.0 || !walkable(p) {
                continue;
            }
            // Prefer a level radius on ties, then allow one step in or out.
            for k in [j, j.wrapping_sub(1), j + 1] {
                let Some(candidate) = prev.get(k) else {
                    continue;
                };
                if candidate.len() > path.len() && leg_ok(candidate[candidate.len() - 1], p) {
                    path.clone_from(candidate);
                }
            }
            path.push(p);
            if dist(path[0], p) >= ROAM_M {
                return Some(std::mem::take(path));
            }
        }
        prev = next;
    }
    None
}

/// The ground round a town that a walker reaches on foot from the roads
/// out of it: a grid of cells, flooded from where each road leaves the
/// town over steps a character walks up ([`rules::REACH_SLOPE`]). The
/// town's own ground is not part of it.
pub struct Reach {
    at: P2,
    half_m: f32,
    n: usize,
    /// 0 off the grid or in the town, 1 walkable but cut off, 2 reached.
    cells: Vec<u8>,
}

impl Reach {
    /// The cell size, metres.
    pub const CELL_M: f32 = 6.0;

    /// Flood the ground within `half_m` of `place` (a square) from the
    /// roads where they leave its footprint, or from its whole edge if no
    /// road reaches it.
    pub fn from_town(continent: &Continent, place: &Place, half_m: f32) -> Reach {
        let cell = Self::CELL_M;
        let n = (2.0 * half_m / cell).ceil() as usize;
        let edge = place.footprint_m.unwrap_or(0.0);
        let centre = |i: usize, j: usize| {
            [
                place.at[0] - half_m + (i as f32 + 0.5) * cell,
                place.at[1] - half_m + (j as f32 + 0.5) * cell,
            ]
        };
        let mut h = vec![f32::NAN; n * n];
        let mut cells = vec![0u8; n * n];
        for j in 0..n {
            for i in 0..n {
                let p = centre(i, j);
                if dist(p, place.at) > edge {
                    h[j * n + i] = continent.height(p[0], p[1]);
                    cells[j * n + i] = 1;
                }
            }
        }
        // Seeds: cells just outside the footprint on a road out of town.
        let out_band = |p: P2| {
            let d = dist(p, place.at);
            d > edge && d < edge + cell * 3.0
        };
        let roads = &continent.map.roads;
        let mut seeds: Vec<usize> = (0..n * n)
            .filter(|&k| {
                let p = centre(k % n, k / n);
                out_band(p)
                    && roads.iter().any(|r| {
                        crate::world::polyline_distance(&r.line, p, false) < r.width_m * 0.5 + cell
                    })
            })
            .collect();
        if seeds.is_empty() {
            seeds = (0..n * n)
                .filter(|&k| out_band(centre(k % n, k / n)))
                .collect();
        }
        let mut todo = Vec::new();
        for k in seeds {
            if cells[k] == 1 {
                cells[k] = 2;
                todo.push(k);
            }
        }
        while let Some(k) = todo.pop() {
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            for (di, dj) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let (u, v) = (i + di, j + dj);
                if u < 0 || v < 0 || u >= n as i64 || v >= n as i64 {
                    continue;
                }
                let q = v as usize * n + u as usize;
                if cells[q] != 1 {
                    continue;
                }
                let run = cell * ((di * di + dj * dj) as f32).sqrt();
                if (h[q] - h[k]).abs() <= rules::REACH_SLOPE * run {
                    cells[q] = 2;
                    todo.push(q);
                }
            }
        }
        Reach {
            at: place.at,
            half_m,
            n,
            cells,
        }
    }

    /// `Some(true)` where reached on foot, `Some(false)` on ground that is
    /// cut off, `None` off the grid or inside the town.
    pub fn state(&self, p: P2) -> Option<bool> {
        let i = ((p[0] - self.at[0] + self.half_m) / Self::CELL_M).floor();
        let j = ((p[1] - self.at[1] + self.half_m) / Self::CELL_M).floor();
        if i < 0.0 || j < 0.0 || i >= self.n as f32 || j >= self.n as f32 {
            return None;
        }
        match self.cells[j as usize * self.n + i as usize] {
            0 => None,
            c => Some(c == 2),
        }
    }

    /// Reached on foot from the town's roads.
    pub fn reached(&self, p: P2) -> bool {
        self.state(p) == Some(true)
    }
}

/// The level of a camp of `region` where the field says `level`: inside
/// the region's band (the field blends across borders).
pub(crate) fn band_level(level: f32, region: &crate::world::Region) -> u32 {
    (level.round() as u32).clamp(region.levels[0].max(1), region.levels[1].max(1))
}

/// The level of whoever lives at `p`: the field's, inside the band of the region there.
pub fn land_level(field: &LevelField, continent: &Continent, p: P2) -> u32 {
    band_level(field.at(continent, p), &continent.map.regions[continent.region_index(p[0], p[1])])
}

/// The way from `a` to `b` in steps of at most 4 m, both ends included: a
/// border or a battlefield is not stepped over.
pub fn along(a: P2, b: P2) -> impl Iterator<Item = P2> {
    let n = (dist(a, b) / 4.0).ceil().max(1.0) as usize;
    (0..=n).map(move |i| {
        let f = i as f32 / n as f32;
        [0, 1].map(|k| a[k] + (b[k] - a[k]) * f)
    })
}

fn dist(a: P2, b: P2) -> f32 {
    flat::dist(a, b)
}

/// How a spot treats the authored map (the Suncoast patch).
#[derive(Clone, Copy, PartialEq, Eq)]
enum OnPatch {
    /// Keep off it and `PATCH_M` round it: a camp with a site lays a pad
    /// the patch's own ground would not take.
    Out,
    /// Walkers and stateless packs may use it, `PLACE_M` clear of what was
    /// built there (its landmark, hand spot pieces and POIs).
    ClearOfSights,
}

/// Both a camp and its walkers keep off authored maps, hollow entrances
/// and other places. A starter group can approach its own town on purpose.
fn clear_of_places(
    continent: &Continent,
    p: P2,
    home: Option<&str>,
    coast_m: f32,
    patch: OnPatch,
) -> bool {
    if continent.lava_near(p, rules::LAVA_M) {
        return false;
    }
    use rules::*;
    let map = &continent.map;
    let [x, z] = p;
    if !map.on_land(p) || continent.coast_distance(x, z) < coast_m {
        return false;
    }
    let off_patch = match patch {
        OnPatch::Out => continent.outside_patch(x, z) >= PATCH_M,
        OnPatch::ClearOfSights => !continent.near_patch_sight(x, z, PLACE_M),
    };
    if !off_patch || continent.dungeons.iter().any(|d| d.hollow_exclusion(x, z)) {
        return false;
    }
    if continent.embassy_clearance(x, z, EMBASSY_M) || map.war_ground().near(p, 0.0) {
        return false;
    }
    // A hold's ramp and great hall run well beyond the town's footprint.
    if continent.holds.iter().any(|h| h.off_walls(x, z) < PLACE_M) {
        return false;
    }
    for pl in map.places.iter().filter(|pl| Some(pl.id.as_str()) != home) {
        let edge = pl.footprint_m.unwrap_or(0.0);
        let keep = if pl.kind == "settlement" {
            TOWN_M
        } else if pl.outpost.is_some_and(|o| o.at_war()) {
            WAR_CAMP_M
        } else {
            PLACE_M
        };
        if dist(pl.at, p) < edge + keep {
            return false;
        }
    }
    true
}

/// Far enough from every war for a home, or a round about it. Who belongs to
/// a place (`home`) may live right beside a war's ground, never on it
/// (`clear_of_places`): Grom-Vash's newcomers have little other land.
fn off_the_wars(continent: &Continent, p: P2, home: Option<&str>) -> bool {
    home.is_some() || !continent.map.war_ground().near(p, rules::WAR_GROUND_M)
}

/// Can a camp stand here? `home`: the map place a camp belongs to (its
/// own ground does not keep it away).
pub fn ground_ok(continent: &Continent, p: P2, home: Option<&str>, max_slope: f32) -> bool {
    use rules::*;
    if !clear_of_places(continent, p, home, COAST_M, OnPatch::Out) || !off_the_wars(continent, p, home) {
        return false;
    }
    let [x, z] = p;
    if continent.road_at(x, z).is_some_and(|r| r.distance < ROAD_M) {
        return false;
    }
    if continent
        .river_at(x, z)
        .is_some_and(|r| r.distance < RIVER_M + r.width_m * 0.5)
    {
        return false;
    }
    let h = continent.height(x, z);
    if continent.water_level(x, z).is_some_and(|l| l > h - 0.5) {
        return false;
    }
    camp_ground(continent, p, max_slope)
}

/// A spot in a bog (`RegionLife::bog`): clear of places, roads and
/// rivers, gentle and dry itself, whatever water lies round it.
pub(crate) fn bog_ground_ok(continent: &Continent, p: P2, max_slope: f32) -> bool {
    clear_of_places(continent, p, None, rules::COAST_M, OnPatch::Out)
        && off_the_wars(continent, p, None)
        && open_ground(continent, p, max_slope)
}

/// A stateless pack's home (overland cells): like a bog spot, but it lays
/// no pad, so the authored patch takes it clear of what was built there.
pub(crate) fn pack_ground_ok(continent: &Continent, p: P2, max_slope: f32) -> bool {
    clear_of_places(continent, p, None, rules::COAST_M, OnPatch::ClearOfSights)
        && off_the_wars(continent, p, None)
        && open_ground(continent, p, max_slope)
}

/// Off roads and rivers, gentle and dry itself.
fn open_ground(continent: &Continent, p: P2, max_slope: f32) -> bool {
    use rules::*;
    let [x, z] = p;
    continent.road_at(x, z).is_none_or(|r| r.distance >= ROAD_M)
        && continent
            .river_at(x, z)
            .is_none_or(|r| r.distance >= RIVER_M + r.width_m * 0.5)
        && continent.slope(x, z) < max_slope
        && continent
            .water_level(x, z)
            .is_none_or(|l| l < continent.height(x, z) - 0.3)
}

/// Where a patrol walks: like a camp's ground, but any slope a walker takes.
pub fn walk_ok(continent: &Continent, p: P2, home: Option<&str>) -> bool {
    open_walk(continent, p, home)
        && off_the_wars(continent, p, home)
        && continent
            .road_at(p[0], p[1])
            .is_none_or(|r| r.distance > r.width_m)
}

/// The places of a patrol's people in the file: two abreast, staggered, `f` metres apart.
fn in_file(mobs: &mut [PlannedMob], f: f32) {
    for (i, m) in mobs.iter_mut().enumerate() {
        m.at = [
            if i % 2 == 1 { f * 0.65 } else { 0.0 },
            (i / 2) as f32 * f + (i % 2) as f32 * f * 0.35,
        ];
        m.yaw_deg = 0.0;
    }
}

/// Land a walker may cross, roads included: off the coast and authored
/// maps, clear of towns and places, not too steep, dry.
pub fn open_walk(continent: &Continent, p: P2, home: Option<&str>) -> bool {
    let [x, z] = p;
    if !clear_of_places(continent, p, home, rules::COAST_M * 0.5, OnPatch::ClearOfSights) {
        return false;
    }
    let h = continent.height(x, z);
    continent.slope(x, z) < rules::WALK_SLOPE
        && continent.water_level(x, z).is_none_or(|l| l < h - 0.3)
}

/// Starts for road patrols in region `ri`: points along its roads, clear
/// of towns, scored by level fit and a little chance.
fn road_homes(
    continent: &Continent,
    ri: usize,
    seed: u64,
    level_fit: &dyn Fn(P2) -> f32,
) -> Vec<Home> {
    let mut rng = Rng::new(seed ^ 0x40AD);
    let mut out = Vec::new();
    for road in &continent.roads {
        let mut carry = rng.f32() * rules::ROAD_STEP_M;
        for w in road.line.windows(2) {
            let len = dist(w[0], w[1]);
            let mut t = carry;
            while t < len {
                let f = t / len;
                let p = [
                    w[0][0] + (w[1][0] - w[0][0]) * f,
                    w[0][1] + (w[1][1] - w[0][1]) * f,
                ];
                t += rules::ROAD_STEP_M;
                if continent.region_index(p[0], p[1]) != ri {
                    continue;
                }
                if !open_walk(continent, p, None) {
                    continue;
                }
                let fit = level_fit(p);
                if fit > 0.0 {
                    out.push(Home {
                        at: p,
                        pocket: None,
                        score: fit * rng.range([0.5, 1.0]),
                    });
                }
            }
            carry = t - len;
        }
    }
    out
}

/// A road patrol's walk: along the road it stands on, out to its far end
/// and back the same way. Stops short of towns and places, and where the
/// land is no longer its `own`.
fn road_round(continent: &Continent, at: P2, p: &PatrolRecipe, rng: &mut Rng, own: &dyn Fn(P2) -> bool) -> Option<Vec<P2>> {
    let forward = rng.chance(0.5);
    let want: f32 = (0..rng.count(p.legs)).map(|_| rng.range(p.leg_m)).sum();
    road_walk(continent, at, want, forward, own)
}

/// Along the road from `at` for `want` metres (`forward`: the way the road
/// line runs), then back: `None` if that is under 40 m.
fn road_walk(continent: &Continent, at: P2, want: f32, forward: bool, own: &dyn Fn(P2) -> bool) -> Option<Vec<P2>> {
    let near = continent.road_at(at[0], at[1])?;
    let line = &continent.roads[near.road].line;
    // The vertex after the nearest point, walking one way or the other.
    let (mut seg, mut best) = (0usize, f32::MAX);
    for (i, w) in line.windows(2).enumerate() {
        let d = flat::to_line(at, w[0], w[1]).0;
        if d < best {
            (seg, best) = (i, d);
        }
    }
    let step = 25.0;
    let mut pts = vec![[0.0, 0.0]];
    let mut here = at;
    let mut walked = 0.0;
    let mut k = if forward { seg + 1 } else { seg };
    'walk: while walked < want {
        let next = line[k];
        let len = dist(here, next);
        let mut t = step;
        while t < len {
            if walked + t >= want {
                break 'walk;
            }
            let f = t / len;
            let q = [
                here[0] + (next[0] - here[0]) * f,
                here[1] + (next[1] - here[1]) * f,
            ];
            if !open_walk(continent, q, None) || !own(q) {
                break 'walk;
            }
            pts.push([q[0] - at[0], q[1] - at[1]]);
            t += step;
        }
        walked += len;
        here = next;
        if !open_walk(continent, here, None) || !own(here) {
            break;
        }
        pts.push([here[0] - at[0], here[1] - at[1]]);
        if forward {
            if k + 1 >= line.len() {
                break;
            }
            k += 1;
        } else {
            if k == 0 {
                break;
            }
            k -= 1;
        }
    }
    // Road vertices can sit closer than a metre (or on the start): drop
    // those, a route's points are each a metre or more from the last.
    pts.dedup_by(|b, a| dist(*a, *b) < 1.0);
    // Long enough to be a walk: then back the same way.
    let far = pts.iter().map(|q| q[0].hypot(q[1])).fold(0.0, f32::max);
    if far < 40.0 {
        return None;
    }
    let back: Vec<P2> = pts[1..pts.len() - 1].iter().rev().copied().collect();
    pts.extend(back);
    Some(pts)
}

/// Rival camps can be on the same side of the road. If they share a
/// nearby story site, meet on open ground before joining the road. Keep
/// the return leg symmetric, including the approaches to the meeting.
fn meet_at_site(land: &Continent, a: &mut PlannedCamp, b: &mut PlannedCamp) -> bool {
    if a.pocket.is_none() || a.pocket != b.pocket || dist(a.at, b.at) > 2. * rules::CLASH_M {
        return false;
    }
    let mid = [(a.at[0] + b.at[0]) * 0.5, (a.at[1] + b.at[1]) * 0.5];
    let clear = |p: P2| {
        !land.farm_bound_across(p, mid, BOUND_CLEAR_M)
            && (0..=8).all(|k| {
                let t = k as f32 / 8.;
                open_walk(
                    land,
                    [p[0] + (mid[0] - p[0]) * t, p[1] + (mid[1] - p[1]) * t],
                    None,
                )
            })
    };
    let (Some((wa, _)), Some((wb, _))) = (&mut a.patrol, &mut b.patrol) else {
        return false;
    };
    for (at, walk) in [(a.at, &*wa), (b.at, &*wb)] {
        let q = walk[1];
        if !clear(at) || !clear([at[0] + q[0], at[1] + q[1]]) {
            return false;
        }
    }
    for (at, walk) in [(a.at, wa), (b.at, wb)] {
        let q = [mid[0] - at[0], mid[1] - at[1]];
        walk.insert(1, q);
        walk.push(q);
    }
    true
}

/// War parties go looking for their enemies: a road patrol with an enemy
/// road patrol on the same road within [`rules::MEET_M`] walks to it, so
/// their walks cross (and they fight there) instead of turning back short.
fn send_to_meet(
    continent: &Continent,
    field: &LevelField,
    camps: &mut [PlannedCamp],
    enemies: &dyn Fn(&str, &str) -> bool,
    life: &LifeData,
) {
    let road_of = |c: &PlannedCamp| -> Option<usize> {
        let r = life.recipes.get(&c.recipe)?;
        r.patrol.as_ref().filter(|p| p.road)?;
        c.faction.as_ref()?;
        continent.road_at(c.at[0], c.at[1]).map(|n| n.road)
    };
    let roads: Vec<Option<usize>> = camps.iter().map(road_of).collect();
    let mut met = vec![false; camps.len()];
    for i in 0..camps.len() {
        let Some(ra) = roads[i] else { continue };
        if met[i] {
            continue;
        }
        let fa = camps[i].faction.clone().unwrap_or_default();
        // The nearest enemy on the same road.
        let other = (0..camps.len())
            // One already sent to meet another keeps that walk.
            .filter(|&j| j != i && !met[j] && roads[j] == Some(ra))
            .filter(|&j| {
                let fb = camps[j].faction.as_deref().unwrap_or("");
                enemies(&fa, fb) || enemies(fb, &fa)
            })
            // A close fight: enemies of about one level (a war party of 15
            // would cut one of 6 down without a blow back).
            .filter(|&j| camps[i].level.abs_diff(camps[j].level) <= rules::MEET_LEVELS)
            .map(|j| (j, dist(camps[i].at, camps[j].at)))
            .filter(|&(_, d)| d < rules::MEET_M)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((j, d)) = other else { continue };
        let (left, right) = camps.split_at_mut(i.max(j));
        if meet_at_site(continent, &mut left[i.min(j)], &mut right[0]) {
            met[i] = true;
            met[j] = true;
            continue;
        }
        // The way along the road that heads towards `to`, far enough to pass it.
        let towards = |at: P2, level: u32, to: P2| {
            // A story camp may stand back from the road. Aim for its
            // access to the road, which both patrols can actually reach.
            let setback = continent.road_at(to[0], to[1])?.distance;
            [true, false]
                .into_iter()
                .filter_map(|fw| road_walk(continent, at, d * 1.4 + 30.0, fw, &|q| field.takes(continent, level, q)))
                .map(|w| {
                    let gap = w
                        .iter()
                        .map(|q| dist([at[0] + q[0], at[1] + q[1]], to))
                        .fold(f32::MAX, f32::min);
                    (w, gap)
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .filter(|(_, gap)| *gap < setback + rules::CLASH_M)
                .map(|(w, _)| w)
        };
        // Both set off towards each other (one walking away would keep
        // ahead of the other until it turned back).
        let (a, b) = (&camps[i], &camps[j]);
        let (wi, wj) = (towards(a.at, a.level, b.at), towards(b.at, b.level, a.at));
        if wi.is_some() || wj.is_some() {
            if let (Some(w), Some(p)) = (wi, camps[i].patrol.as_mut()) {
                p.0 = w;
            }
            if let (Some(w), Some(p)) = (wj, camps[j].patrol.as_mut()) {
                p.0 = w;
            }
            met[i] = true;
            met[j] = true;
        }
    }
}

/// The two sides of each clash step towards each other's level (each up to
/// [`rules::CLASH_STEP`], within two of its own land and inside its
/// creatures' bestiary range), so neither cuts the other down unopposed.
fn even_out(
    camps: &mut [PlannedCamp],
    clashes: &[Clash],
    levels: LevelsOf,
) {
    let mean = |c: &PlannedCamp| {
        c.mobs.iter().map(|m| m.level as f32).sum::<f32>() / c.mobs.len().max(1) as f32
    };
    for cl in clashes {
        let index = |id: &str| camps.iter().position(|c| c.id == id);
        let (Some(a), Some(b)) = (index(&cl.camps[0]), index(&cl.camps[1])) else {
            continue;
        };
        let (la, lb) = (mean(&camps[a]), mean(&camps[b]));
        let mid = (la + lb) * 0.5;
        for (k, own) in [(a, la), (b, lb)] {
            let shift = ((mid - own).round() as i32).clamp(-rules::CLASH_STEP, rules::CLASH_STEP);
            let camp = &mut camps[k];
            let (lo, hi) = (camp.level as i32 - 2, camp.level as i32 + 2);
            for m in &mut camp.mobs {
                let [blo, bhi] = levels(&m.creature).unwrap_or([1, 60]);
                let want = (m.level as i32 + shift).clamp(lo.max(1), hi);
                m.level = (want.clamp(blo as i32, bhi as i32)) as u32;
            }
        }
    }
}

/// Patrols of enemy factions whose walks pass within [`rules::CLASH_M`].
/// Who holds a place only in turn (`held`) is not there to be counted on.
fn clashes(camps: &[PlannedCamp], enemies: &dyn Fn(&str, &str) -> bool, held: &std::collections::BTreeSet<&str>) -> Vec<Clash> {
    let walks: Vec<(&PlannedCamp, &str, Vec<P2>)> = camps
        .iter()
        .filter(|c| !held.contains(c.id.as_str()))
        .filter_map(|c| {
            let f = c.faction.as_deref()?;
            let (pts, _) = c.patrol.as_ref()?;
            let w = pts
                .iter()
                .map(|q| [c.at[0] + q[0], c.at[1] + q[1]])
                .collect();
            Some((c, f, w))
        })
        .collect();
    let mut out = Vec::new();
    for (i, (a, fa, wa)) in walks.iter().enumerate() {
        for (b, fb, wb) in &walks[i + 1..] {
            if !(enemies(fa, fb) || enemies(fb, fa))
                || a.level.abs_diff(b.level) > rules::MEET_LEVELS
            {
                continue;
            }
            let mut best: Option<(f32, P2)> = None;
            for pa in wa {
                for sb in wb.windows(2) {
                    let d = flat::to_line(*pa, sb[0], sb[1]).0;
                    if best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, *pa));
                    }
                }
            }
            // Only two that set off towards each other meet: one walking
            // away would keep ahead of the other until it turned back.
            let closes = |me: &PlannedCamp, w: &[P2], them: &PlannedCamp| {
                let gap = |q: P2| dist(q, them.at);
                w.iter()
                    .find(|q| dist(**q, me.at) > 20.0)
                    .is_none_or(|q| gap(*q) < gap(me.at))
            };
            if !(closes(a, wa, b) && closes(b, wb, a)) {
                continue;
            }
            if let Some((_, p)) = best.filter(|(d, _)| *d < rules::CLASH_M) {
                out.push(Clash {
                    at: p,
                    camps: [a.id.clone(), b.id.clone()],
                });
            }
        }
    }
    out
}

/// A camp's middle and the ring round it: gentle and dry.
fn camp_ground(continent: &Continent, p: P2, max_slope: f32) -> bool {
    use rules::*;
    let [x, z] = p;
    let ring = (0..8).map(|k| {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        [x + RING_M * a.cos(), z + RING_M * a.sin()]
    });
    std::iter::once(p).chain(ring).all(|q| {
        continent.slope(q[0], q[1]) < max_slope
            && continent
                .water_level(q[0], q[1])
                .is_none_or(|l| l < continent.height(q[0], q[1]) - 0.5)
    })
}

/// Every creature of the recipe can live at `lvl` give or take two.
pub(crate) fn fits_level(r: &CampRecipe, lvl: u32, levels: LevelsOf) -> bool {
    r.mobs.iter().all(|m| {
        let want = lvl as i32 + m.level;
        levels(&m.creature).is_some_and(|[lo, hi]| want + 2 >= lo as i32 && want - 2 <= hi as i32)
    })
}

/// A mob's level: the camp's (plus its offset, give or take one), inside
/// its bestiary range and within two of the camp's.
fn mob_level(lvl: u32, off: i32, range: [u32; 2], rng: &mut Rng) -> u32 {
    let jitter = (rng.next_u64() % 3) as i32 - 1;
    let want = lvl as i32 + off + jitter;
    let lo = (range[0] as i32).max(lvl as i32 - 2).max(1);
    let hi = (range[1] as i32).min(lvl as i32 + 2);
    want.clamp(lo, hi.max(lo)) as u32
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn make(
    continent: &Continent,
    field: &LevelField,
    recipe: &CampRecipe,
    region: &crate::world::Region,
    ri: usize,
    n: usize,
    at: P2,
    lvl: u32,
    h: u64,
    levels: LevelsOf,
    home: Option<&str>,
    keep: Option<(P2, f32)>,
) -> Option<PlannedCamp> {
    if !fits_level(recipe, lvl, levels) {
        return None;
    }
    let mut rng = Rng::new(h);
    let mut mobs = Vec::new();
    for m in &recipe.mobs {
        // Inside the region's band too, where the creature's range allows.
        let range = levels(&m.creature)?;
        let band = [
            range[0].max(region.levels[0]),
            range[1].min(region.levels[1]),
        ];
        let range = if band[0] <= band[1] { band } else { range };
        for _ in 0..rng.count(m.count) {
            mobs.push(PlannedMob {
                creature: m.creature.clone(),
                level: mob_level(lvl, m.level, range, &mut rng),
                role: m.role.clone(),
                at: [0.0, 0.0],
                yaw_deg: 0.0,
                silk: m.silk,
                statue: m.statue,
            });
        }
    }
    if mobs.is_empty() {
        return None;
    }
    let site = recipe.site.as_ref().map(|s| {
        let shelters = rng.count(s.shelters) as usize;
        let totem = rng.chance(s.totem);
        let stones = if totem {
            rng.count(s.stones) as usize
        } else {
            0
        };
        SiteEquipment { shelters, totem, stones, mark: s.mark }
    });
    let patrol = match &recipe.patrol {
        Some(p) => {
            in_file(&mut mobs, p.file_m);
            let own = |q: P2| field.takes(continent, lvl, q) && !continent.map.war_ground().near(q, 0.0);
            let walk = if p.road {
                road_round(continent, at, p, &mut rng, &own)?
            } else {
                let off_road = |q: P2| field.roads.roams(continent, recipe.faction.as_deref(), q);
                // A place of the story may lie beside a road.
                let beside = !off_road(at);
                round(continent, at, p, &mut rng, home, &|q| own(q) && (beside || off_road(q)) && keep.is_none_or(|(c, m)| dist(c, q) >= m))?
            };
            Some((walk, p.pause_s))
        }
        None => {
            if site.is_none() {
                // A pack or a watch: about its middle, facing out.
                let k = mobs.len() as f32;
                for (i, m) in mobs.iter_mut().enumerate() {
                    let a = (i as f32 + rng.f32() * 0.5) / k * std::f32::consts::TAU;
                    let r = if k > 1.0 {
                        recipe.spread_m * (0.5 + 0.5 * rng.f32())
                    } else {
                        0.0
                    };
                    m.at = [r * a.sin(), r * a.cos()];
                    m.yaw_deg = a.to_degrees() + rng.range([-40.0, 40.0]);
                }
            }
            None
        }
    };
    let stage = recipe
        .site
        .as_ref()
        .and_then(|s| s.stage)
        .unwrap_or_default();
    Some(PlannedCamp {
        id: format!("{}_{}", region.id, n),
        name: recipe.name.clone(),
        region: region.id.clone(),
        recipe: recipe.id.clone(),
        at,
        level: lvl,
        seed: (h >> 32) as u32 ^ ri as u32,
        site,
        stage,
        patrol,
        mobs,
        pocket: None,
        faction: recipe.faction.clone(),
        active: vec!["always".into()],
        starter: false,
        window: None,
        beat: None,
        lantern: recipe.lantern,
        carries: None,
    })
}

/// A walk's leg keeps this far from a field's wall or hedgerow (m): a
/// body's half width and half the hedge, so no leg runs into one.
const BOUND_CLEAR_M: f32 = 1.2;

/// A patrol's round from its start: legs that keep to good ground which is
/// its `own`.
fn round(
    continent: &Continent,
    at: P2,
    p: &PatrolRecipe,
    rng: &mut Rng,
    home: Option<&str>,
    own: &dyn Fn(P2) -> bool,
) -> Option<Vec<P2>> {
    let legs = rng.count(p.legs);
    let mut pts = vec![[0.0, 0.0]];
    let mut heading = rng.f32() * std::f32::consts::TAU;
    let mut here = at;
    for _ in 0..legs {
        let mut found = None;
        for t in 0..12 {
            let turn = (t as f32 * 0.5).ceil() * if t % 2 == 0 { 0.45 } else { -0.45 };
            let a = heading + turn;
            let len = rng.range(p.leg_m);
            let q = [here[0] + len * a.sin(), here[1] + len * a.cos()];
            let ok = (1..=8).all(|k| {
                let f = k as f32 / 8.0;
                let s = [
                    here[0] + (q[0] - here[0]) * f,
                    here[1] + (q[1] - here[1]) * f,
                ];
                walk_ok(continent, s, home)
            }) && along(here, q).all(own);
            // Not across a field's wall or hedgerow (a gap is a gate).
            if ok && !continent.farm_bound_across(here, q, BOUND_CLEAR_M) {
                found = Some((q, a));
                break;
            }
        }
        let (q, a) = found?;
        pts.push([q[0] - at[0], q[1] - at[1]]);
        here = q;
        heading = a + rng.range([-0.9, 0.9]);
    }
    (pts.len() >= 2).then_some(pts)
}

#[cfg(test)]
mod tests {
    use super::{dist, field_arc, CampRecipe, Habitat, Home, RingField, P2, ROAM_M};

    #[test]
    fn one_bounded_reservation_turn_per_host_before_general_placement() {
        let mut life = super::LifeData::default();
        for (recipe, homes) in [
            ("boars", r#"{"meadow":1,"thicket":1}"#),
            ("scorpions", r#"{"outcrop":1,"dry_wash":1}"#),
        ] {
            let habitat: Habitat = serde_json::from_str(&format!(
                r#"{{"homes":{homes},"way":"pack","territory_m":80}}"#
            ))
            .unwrap();
            life.habitats.insert(recipe.into(), habitat);
            life.reserve_rare_home("crags", recipe);
        }
        life.reserve_rare_home("crags", "scorpions");
        let lines = ["boars", "scorpions", "moths"].map(|id| super::LifeLine {
            recipe: id.into(),
            per_km2: 2.,
            active: None,
        });
        assert_eq!(
            life.turns("crags", &lines),
            [(1, 2), (0, 1), (0, 0), (1, 0), (2, 0)]
        );
        assert_eq!(life.turns("fen", &lines), [(0, 0), (1, 0), (2, 0)]);
    }

    #[test]
    fn whoever_sits_like_a_stone_stands_still_and_wakes_within_reach() {
        let faults = |count: &str, near: &str, more: &str| {
            let camp: CampRecipe =
                serde_json::from_str(&format!(r#"{{"id":"w","name":"w","mobs":[{{"creature":"troll","count":{count},"statue":{near}}}]{more}}}"#)).unwrap();
            let mut why = vec![];
            for m in &camp.mobs {
                m.check(&camp, &mut why);
            }
            why.len()
        };
        assert_eq!(faults("[1,1]", "8", ""), 0);
        assert_eq!(faults("[1,3]", "8", ""), 1);
        assert_eq!(faults("[1,1]", "20", ""), 1);
        assert_eq!(faults("[1,1]", "8", r#","patrol":{"legs":[2,3],"leg_m":[20,40],"pause_s":[5,9]}"#), 1);
    }

    #[test]
    fn whoever_waits_on_silk_stands_still_and_in_no_crowd() {
        let faults = |count: &str, more: &str| {
            let silk = r#""silk":{"near_m":5,"high_m":6}"#;
            let recipe: CampRecipe =
                serde_json::from_str(&format!(r#"{{"id":"w","name":"w","mobs":[{{"creature":"spider","count":{count},{silk}}}]{more}}}"#)).unwrap();
            let mut why = vec![];
            recipe.mobs[0].check(&recipe, &mut why);
            why.len()
        };
        assert_eq!(faults("[1,2]", ""), 0);
        assert_eq!(faults("[1,3]", ""), 1);
        assert_eq!(faults("[1,1]", r#","patrol":{"legs":[2,3],"leg_m":[30,70],"pause_s":[10,20]}"#), 1);
    }

    #[test]
    fn only_a_wilderness_pocket_can_turn_a_roaming_group_into_residents() {
        let mut habitat: Habitat = serde_json::from_str(
            r#"{"homes":{"copse":1},"way":"pack","territory_m":80,"resident_chance":1}"#,
        )
        .unwrap();
        let mut recipe: CampRecipe = serde_json::from_str(
            r#"{"id":"wolves","name":"wolves","mobs":[{"creature":"wolf","count":[2,3]}],
             "patrol":{"legs":[2,3],"leg_m":[30,70],"pause_s":[10,20]}}"#,
        )
        .unwrap();
        let mut home = Home {
            at: [50.0, 40.0],
            pocket: None,
            score: 1.0,
        };
        assert!(recipe.resident_at(&habitat, &home, 3).is_none());
        home.pocket = Some(0);
        let settled = recipe.resident_at(&habitat, &home, 3).unwrap();
        assert!(settled.patrol.is_none());
        assert_eq!(settled.mobs[0].count, recipe.mobs[0].count);
        recipe.patrol.as_mut().unwrap().road = true;
        assert!(recipe.resident_at(&habitat, &home, 3).is_none());
        recipe.patrol.as_mut().unwrap().road = false;
        habitat.resident_chance = 0.0;
        assert!(recipe.resident_at(&habitat, &home, 3).is_none());
    }

    /// A start town's ring: its lowest level at the inner edge, its top at
    /// the outer edge, rising slowly at first, and no say past the fade.
    #[test]
    fn short_legs_find_a_way_round_fields_without_crossing_walls() {
        let clear = |a: P2, b: P2| dist(a, b) < 24.0 && !(a[0] < 0.0 && b[0] >= 0.0);
        let open = |p: P2| p[1] > 0.0 && p[0] > -110.0 && p[0] < 500.0;
        let path = field_arc([0.; 2], 450., -0.3, open, clear).unwrap();
        assert!(path.iter().copied().all(open));
        assert!(path.windows(2).all(|w| clear(w[0], w[1])));
        assert!(dist(path[0], *path.last().unwrap()) >= ROAM_M);
        assert!(field_arc([0.; 2], 450., 0., open, |_, _| false).is_none());
    }

    #[test]
    fn a_start_rings_level_rises_from_the_gate_and_fades_out() {
        let r = RingField {
            at: [0.0, 0.0],
            from_m: 200.0,
            to_m: 600.0,
            fade_m: 250.0,
            levels: [1.0, 5.0],
            curve: 1.6,
        };
        assert_eq!(r.at(150.0), (1.0, 1.0));
        assert_eq!(r.at(600.0), (5.0, 1.0));
        let (mid, w) = r.at(400.0);
        assert!(mid < 3.0 && w == 1.0, "half way: level {mid}");
        assert_eq!(r.at(900.0).1, 0.0);
        let (_, half) = r.at(725.0);
        assert!(half > 0.3 && half < 0.7, "in the fade: weight {half}");
    }
}
