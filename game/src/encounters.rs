//! Where the mobs stand and what they look like: `data/encounters/<map>.json`
//! (the camps of one dungeon, site or piece of land), `data/encounters.json`
//! (the recipes of the small caves) and `data/looks/creatures.json` (models and clips).
//!
//! Engine-free: the host spawns from [`Encounters`], the Engine side loads
//! the models [`CreatureLooks`] names.

pub mod captives;
pub mod crew;
mod hollows;
mod underways;

pub use underways::UNDERWAYS_GUARD;

use crate::host::sides::{Clash, SidePost};
use serde::Deserialize;
use solvane_base::flat::{self, Frame, Turn};
use solvane_areas::overland_cells::Population;
use solvane_rules::world_rules::LifeAct;
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct EncountersFile {
    #[serde(default)]
    pub note: String,
    /// The camps of each place, from its own file (`encounters/<map>.json`).
    #[serde(skip)]
    pub maps: BTreeMap<String, MapEncounters>,
    #[serde(default)]
    hollows: BTreeMap<String, hollows::Recipe>,
    #[serde(default)]
    delves: BTreeMap<String, hollows::DelveRecipe>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct MapEncounters {
    /// Two groups who live here and fight each other (host_sides.rs).
    #[serde(default)]
    pub sides: Option<[PlaceSide; 2]>,
    /// The ground between their homes where a few of each meet and fight now
    /// and then (host_clash.rs).
    #[serde(default)]
    pub clashes: Vec<Clash>,
    pub camps: Vec<Camp>,
    /// The crews of its dens. Their camps are among `camps` once the file is read.
    #[serde(default)]
    pub crews: Vec<crew::Crew>,
    /// Nests and graves. They become camps too.
    #[serde(default)]
    pub nests: Vec<crew::Nest>,
    /// Prisoners who run for it once their guards are dead. They become camps too.
    #[serde(default)]
    pub captives: Vec<captives::Captives>,
}

impl MapEncounters {
    /// Puts the camps of its crews among the others.
    fn settle_crews(&mut self) -> Result<(), String> {
        for crew in &self.crews {
            self.camps.extend(crew.camps().map_err(|e| e.0)?);
        }
        for nest in &self.nests {
            self.camps.push(nest.camp().map_err(|e| e.0)?);
        }
        let stands = |id: &str| self.camps.iter().any(|c| c.id == id && c.nest.is_none());
        for n in &self.nests {
            if let Some(of) = n.captain.as_ref().filter(|of| !stands(of)) {
                return Err(format!("nest {}: its captain's camp {of} is not in this file", n.id));
            }
            if let Some(by) = n.called_by.as_ref().filter(|by| !stands(by)) {
                return Err(format!("a nest answers to {by}, but no camp here is called that"));
            }
            if let Some(r) = n.rite.as_ref().filter(|r| !stands(&r.by)) {
                return Err(format!("nest {}: {} sings its rite, but no camp here is called that", n.id, r.by));
            }
            if let Some(to) = n.rings.iter().find(|to| !stands(to)) {
                return Err(format!("nest {}: it rings for {to}, but no camp here is called that", n.id));
            }
        }
        for c in &self.camps {
            if let Some(id) = c.warns.as_ref().filter(|id| !self.crews.iter().any(|c| c.id == **id)) {
                return Err(format!("camp {} warns {id}, and no crew here is called that", c.id));
            }
        }
        for gang in &self.captives {
            let known = |id: &String| self.camps.iter().any(|c| c.id == *id);
            if let Some(id) = gang.guards.iter().find(|id| !known(id)) {
                return Err(format!("captives {}: no camp here is called {id}", gang.id));
            }
            if let Some(id) = gang.heard_by.as_ref().filter(|id| !self.crews.iter().any(|c| c.id == **id)) {
                return Err(format!("captives {}: no crew here is called {id}", gang.id));
            }
        }
        for gang in &self.captives {
            self.camps.push(gang.camp()?);
        }
        Ok(())
    }
}

/// One of the two sides of a place (host_sides.rs).
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PlaceSide {
    /// Who they are, in a word or two ("giant rats").
    pub name: String,
    /// The ids of its camps in this file; a crew's id stands for all of its groups.
    pub camps: Vec<String>,
    /// Those of them that never fight the other side: whoever a quest needs
    /// alive. Bosses and whoever carries a key keep out of it by themselves.
    #[serde(default)]
    pub apart: Vec<String>,
    /// How many of them the other side may kill on one visit, before both
    /// keep the peace. Left out: `ai.json` → `factions.sides.may_lose`.
    #[serde(default)]
    pub may_lose: Option<u32>,
}

impl MapEncounters {
    /// Makes the camps of its crews and tells every camp its side.
    pub(crate) fn take_sides(mut self, place: &str) -> Result<Self, String> {
        self.settle_crews()?;
        let Some(sides) = &self.sides else {
            return if self.clashes.is_empty() { Ok(self) } else { Err("`clashes` need two `sides`".into()) };
        };
        if self.clashes.iter().any(|c| c.size.is_some_and(|n| !(1..=3).contains(&n))) {
            return Err("one to three of each side come to a clash".into());
        }
        let names = sides.each_ref().map(|s| s.name.clone());
        let may_lose = sides.each_ref().map(|s| s.may_lose);
        for (side, of) in sides.iter().enumerate() {
            if of.name.is_empty() || of.camps.is_empty() {
                return Err("each of the two `sides` has a name and camps".into());
            }
            if let Some(id) = of.apart.iter().find(|id| !of.camps.contains(id)) {
                return Err(format!("{id} keeps apart from the fights of {}, but is none of theirs", of.name));
            }
            for id in &of.camps {
                let post = SidePost { place: place.into(), names: names.clone(), may_lose, clashes: self.clashes.clone(), side, apart: of.apart.contains(id) };
                let mut found = false;
                for camp in self.camps.iter_mut().filter(|c| c.id == *id || c.crew.as_ref().is_some_and(|p| p.crew == *id)) {
                    found = true;
                    if camp.side.replace(post.clone()).is_some() {
                        return Err(format!("camp {id} is named twice in `sides`"));
                    }
                }
                if !found {
                    return Err(format!("side {}: no camp {id} here", of.name));
                }
            }
        }
        Ok(self)
    }

    /// Both sides can come to every ground where they are to meet.
    pub(crate) fn check_clashes(&self, rules: &Rules) -> Result<(), String> {
        let reach = rules.ai.factions.sides.clash.reach_m;
        for clash in &self.clashes {
            for side in [0, 1] {
                let comes = |c: &&Camp| c.side.as_ref().is_some_and(|s| s.side == side && !s.apart);
                if !self.camps.iter().filter(comes).any(|c| flat::dist(c.at, clash.at) <= reach) {
                    return Err(format!("the clash at {:?} is more than {reach} m from all homes of one side", clash.at));
                }
            }
        }
        Ok(())
    }
}

#[derive(Deserialize, serde::Serialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Camp {
    pub id: String,
    pub name: String,
    /// Metres in the map's frame (x, z).
    pub at: [f32; 2],
    /// A camp that is a place (fire, shelters, totem): its people live at
    /// the spots it has for them (`ai.json` camp_life) and take no `at`.
    #[serde(default)]
    pub site: Option<CampSite>,
    /// A camp under the ground (a dungeon's): the height of the floor it
    /// stands on, roughly; each mob stands on the floor found under it.
    #[serde(default)]
    pub y: Option<f32>,
    /// The door it pretends to be (a fitting that opens as a `mimic`): it is
    /// up only once that door was tried, and never again once it was killed.
    #[serde(default)]
    pub poses_as: Option<String>,
    /// A camp on the move: its mobs walk this way together and are at
    /// home wherever they are on it.
    #[serde(default)]
    pub patrol: Option<Patrol>,
    pub mobs: Vec<CampMob>,
    /// Whether this camp sleeps while no player is near (`host_sleep.rs`).
    /// The game enables sleep for all world camps (planned and authored)
    /// unless a demo or shot keeps a specific camp awake.
    #[serde(skip)]
    pub sleeps: bool,
    /// When a planned camp is out (its habitat's `active`: day, night,
    /// dawn, dusk, always); empty: at all hours. Out of its hours it stays
    /// asleep, and an awake one goes when nobody is close.
    #[serde(default)]
    pub active: Vec<String>,
    /// Named rares (host_named.rs): `[named, placeholder]` indexes into
    /// `mobs`. Only one of the two is up at a time; each time the
    /// placeholder comes back, the named comes instead now and then.
    #[serde(default)]
    pub named: Vec<[usize; 2]>,
    /// A town's watch (`data/townsfolk.json` watch): its guards stand at
    /// their posts and fight every foe that comes into the town.
    #[serde(skip)]
    pub watch: Option<TownWatch>,
    /// The part of an owned road these guards walk (`roads.json`,
    /// host_roads.rs).
    #[serde(skip)]
    pub beat: Option<solvane_areas::life::roads::Beat>,
    /// What its first one carries along its round (`hauls.rs`): smugglers by night.
    #[serde(skip)]
    pub haul: Option<crew::Haul>,
    /// Its first one has a lantern burning at night (a camp recipe's `lantern`).
    #[serde(default)]
    pub lantern: bool,
    /// Newcomer patrols, generated or placed by hand, share the shorter
    /// `ai.json` respawn.starter time.
    #[serde(default)]
    pub starter: bool,
    /// Out only part of the time (a start town's roamer): `[every_s,
    /// out_s, phase_s]` of the host's clock; `None`: whenever `active` says.
    #[serde(skip)]
    pub window: Option<[f32; 3]>,
    /// It crosses the land once (host_great.rs): its dead do not come back.
    #[serde(skip)]
    pub crosses: bool,
    /// How high its route lies at each of its points, when it flies over the land (host_overflight.rs).
    #[serde(skip)]
    pub flies: Vec<f32>,
    /// Canonical elevated perch points (`tor`, `outcrop`, `boulder_field`,
    /// `updraft_monoliths`) for `way == "perch"` groups (harpies, griffins, drakes).
    #[serde(skip)]
    pub perches: Vec<solvane_areas::pockets::PerchPoint>,
    /// The ring a veteran of this camp roams (host_veterans.rs): points on
    /// dry, walkable land round the camp, in order round it. The plan
    /// finds them (`life_camps::roam_ring`, heights 0); `Host::spawn_camps`
    /// puts them on the ground. Empty: its mobs have no veterans.
    #[serde(skip)]
    pub roam: Vec<[f32; 3]>,
    /// The war front this camp fights on (host_front.rs).
    #[serde(skip)]
    pub front: Option<crate::host::front::FrontPost>,
    /// The side of its place it belongs to (host_sides.rs), out of the
    /// file's `sides`.
    #[serde(skip)]
    pub side: Option<crate::host::sides::SidePost>,
    /// The crew this camp belongs to (`crew.rs`, host_crew.rs).
    #[serde(skip)]
    pub crew: Option<crew::CrewPart>,
    /// The nest or grave this camp is (host_nests.rs).
    #[serde(skip)]
    pub nest: Option<crew::NestPart>,
    /// The crew that its alarm calls too: a post outside a den, or high over it.
    #[serde(default)]
    pub warns: Option<String>,
    /// The prisoners this camp is (host_captives.rs).
    #[serde(skip)]
    pub captive: Option<captives::CaptivePart>,
    /// What its beasts eat, `creature`s of the bestiary (host_prey.rs). A planned camp has it
    /// from its habitat.
    #[serde(default)]
    pub prey: Vec<String>,
}

impl Camp {
    /// What its first one carries round: a crew's `hauls`, or a smuggler's load.
    pub fn carried(&self) -> Option<&crew::Haul> {
        self.haul.as_ref().or_else(|| self.crew.as_ref()?.haul.as_ref())
    }

    /// Whether a fire or a lantern burns there: every built camp but the drowned village has one.
    pub fn has_a_fire(&self) -> bool {
        self.site.as_ref().is_some_and(|s| !matches!(s, CampSite::SunkenVillage { .. }))
    }

    /// Where mob `i` is put in the world, `[x, z]`, and the height its floor
    /// is near (`None`: on the land). A patrol's mobs stand at their places
    /// in its file at the first point of the route, facing the first leg, on
    /// that point's floor: where the patrol walks them
    /// ([`Patrol::file_place`]). Every other mob stands at the camp's `at`
    /// plus its own, near the camp's `y`.
    ///
    /// The one answer for putting a camp in the world and for every test of
    /// its floors: a patrol's `at` is a place in its file, not an offset on
    /// the map (on a narrow bridge, two steps to the side is off the deck).
    pub fn home(&self, i: usize) -> ([f32; 2], Option<f32>) {
        let m = &self.mobs[i];
        let Some(p) = &self.patrol else {
            return ([self.at[0] + m.at[0], self.at[1] + m.at[1]], self.y);
        };
        let first = p.route[0];
        let head = [self.at[0] + first[0], self.at[1] + first[1]];
        // Prisoners stand the way their work lies, not the way they will run.
        let yaw = self.captive.as_ref().map(|c| c.yaw_deg);
        let yaw = yaw.unwrap_or_else(|| p.route.get(1).map_or(0.0, |next| flat::yaw_to(first, next)));
        let near = p.floors.as_ref().and_then(|f| f.first().copied());
        (Patrol::file_place(head, yaw, m.at), near)
    }

    /// Whether these are guards at work, of a town or of a road: foes of
    /// every monster and outlaw, too.
    pub fn is_watch(&self) -> bool {
        self.watch.is_some() || self.beat.as_ref().is_some_and(|b| !b.foes)
    }

    /// Whether mob `i` carries its group's lantern at night.
    pub(crate) fn lights_the_way(&self, i: usize) -> bool {
        self.lantern && i == 0
    }

    /// Whether what stands at `p` is on the ground these guards keep.
    pub(crate) fn keeps(&self, p: [f32; 3]) -> bool {
        self.watch.is_some_and(|w| flat::dist(p, w.centre) <= w.radius)
            || self.beat.as_ref().is_some_and(|b| b.covers([p[0], p[2]]))
    }

    /// Why mob `i` found no floor at its [`Camp::home`], naming the camp,
    /// the mob and its place.
    pub fn floor_error(&self, i: usize, why: String) -> String {
        let m = &self.mobs[i];
        format!("camp {}: mob {i} ({}, place {:?}): {why}", self.id, m.creature, m.at)
    }

    /// A camp that is only its place, with nobody in it: for pictures and tests.
    pub fn stage(id: &str, name: &str, at: [f32; 2], site: CampSite) -> Self {
        Self { id: id.into(), name: name.into(), at, site: Some(site), ..Self::empty() }
    }

    /// A single fixed post. Formation and site details are optional.
    pub(crate) fn post(
        id: String,
        name: String,
        at: [f32; 2],
        creature: String,
        level: u32,
    ) -> Self {
        Self {
            id,
            name,
            at,
            sleeps: true,
            mobs: vec![CampMob {
                creature,
                level,
                at: [0.; 2],
                yaw_deg: 0.,
                role: folk(),
                perch_y: None,
                hangs: None,
                statue: None, lies: None,
                from: None,
            }],
            ..Self::empty()
        }
    }

    /// Empty sentinel stored in a recycled `Host::camps` slot after eviction
    /// (`Host::evict_sleepy_camp`). Never has mobs, sleeps, or a live id.
    pub(crate) fn evicted() -> Self {
        Self::empty()
    }

    pub(crate) fn empty() -> Self {
        Camp {
            id: String::new(),
            name: String::new(),
            at: [0.0, 0.0],
            site: None,
            y: None,
            patrol: None,
            mobs: Vec::new(),
            sleeps: false,
            active: Vec::new(),
            named: Vec::new(),
            watch: None,
            beat: None,
            lantern: false,
            starter: false,
            window: None,
            crosses: false,
            flies: vec![],
            poses_as: None,
            perches: Vec::new(),
            roam: Vec::new(),
            front: None,
            side: None,
            crew: None,
            haul: None,
            nest: None,
            captive: None,
            prey: Vec::new(),
            warns: None,
        }
    }

    /// Move an authored camp into a rotated site's frame. Only its centre
    /// translates. Formation offsets and patrol bends are relative to it.
    pub(crate) fn place_in_site(&mut self, centre: [f32; 2], yaw: f32) {
        self.at = centre;
        let turn = |own: [f32; 2]| Turn::deg(yaw).to_world(own);
        for mob in &mut self.mobs {
            mob.at = turn(mob.at);
            if self.site.is_none() && self.patrol.is_none() {
                mob.yaw_deg += yaw;
            }
        }
        if let Some(patrol) = &mut self.patrol {
            for bend in &mut patrol.route {
                *bend = turn(*bend);
            }
        }
        if let Some(site) = &mut self.site {
            match site {
                CampSite::Bivouac { .. } => {}
                CampSite::BanditHide { yaw_deg, .. }
                | CampSite::Waycamp { yaw_deg, .. }
                | CampSite::WatchPost { yaw_deg, .. }
                | CampSite::Caravan { yaw_deg, .. }
                | CampSite::WatchCamp { yaw_deg, .. }
                | CampSite::SunkenVillage { yaw_deg, .. } => *yaw_deg += yaw,
            }
        }
    }

    /// Whether this camp is out at world hour `hour` of a fair day, `now_s` seconds into
    /// the host's clock: inside its `active` hours and its `window`.
    pub fn out(&self, hour: f32, now_s: f32) -> bool {
        self.out_under(hour, now_s, Default::default())
    }

    /// The same under the `sky` there (`Host::camp_out`).
    pub fn out_under(&self, hour: f32, now_s: f32, sky: solvane_areas::times::Sky) -> bool {
        solvane_areas::places::out_at(&self.active, hour, sky)
            && self
                .window
                .is_none_or(|[every, out, phase]| (now_s + phase).rem_euclid(every) < out)
    }
}

/// The town a watch keeps: its middle (x, z) and how far it reaches, m.
#[derive(Clone, Copy, Debug, PartialEq, engine_shelf::Keep)]
pub struct TownWatch {
    pub centre: [f32; 2],
    pub radius: f32,
}

/// The way a patrol walks. Its mobs' `at` is their place in the file:
/// metres to the right of and behind the one in front ([1.5, 2] walks
/// on the right, two steps back).
#[derive(Deserialize, serde::Serialize, Clone, Debug, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Patrol {
    /// The points it walks through, relative to the camp's `at`, from the
    /// first to the last and back.
    pub route: Vec<[f32; 2]>,
    /// How long it stops at each point to look round (seconds, from..to).
    pub pause_s: [f32; 2],
    /// Under the ground (a dungeon camp, with a `y`): the floor's height at
    /// each point of the route, so it finds the right floor where passages
    /// run over each other. On the land: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floors: Option<Vec<f32>>,
}

impl Patrol {
    /// Where the one at `slot` (`[right, behind]`, metres) of a file stands
    /// when its head is at `head` (`[x, z]`) facing `yaw_deg`. Forward is
    /// (sin, cos) in x, z; facing +z the right hand is on -x, facing +x
    /// (yaw 90) it is on +z.
    pub fn file_place(head: [f32; 2], yaw_deg: f32, [right, behind]: [f32; 2]) -> [f32; 2] {
        Frame::new(head, yaw_deg).to_world([-right, -behind])
    }
}

fn default_shelters() -> usize {
    1
}

/// What stands at a camp (Engine's `settlement::camp` or Solvane's stage plans).
#[derive(Deserialize, serde::Serialize, Clone, Debug, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields, tag = "kind", rename_all = "snake_case")]
pub enum CampSite {
    /// An open camp round a cook fire: hide lean-tos (two beds each), logs
    /// to sit on, gear, and at will a bone totem with standing stones behind.
    Bivouac {
        seed: u32,
        shelters: usize,
        #[serde(default)]
        totem: bool,
        #[serde(default)]
        stones: usize,
        #[serde(default)]
        mark: Option<solvane_areas::life::ShelterMark>,
    },
    /// A hidden camp tucked inside cover (copse, thicket, gully): low-smoke
    /// fire ring, canvas tent, stacked crates & barrels, log seats, lookout.
    BanditHide {
        seed: u32,
        #[serde(default = "default_shelters")]
        shelters: usize,
        #[serde(default)]
        yaw_deg: f32,
        #[serde(default)]
        faction: Option<String>,
    },
    /// A patrol's flat rest pad by a road: fire ring, 1-2 canvas tents,
    /// crates/barrels, and the faction's banner.
    Waycamp {
        seed: u32,
        #[serde(default = "default_shelters")]
        shelters: usize,
        #[serde(default)]
        yaw_deg: f32,
        #[serde(default)]
        faction: Option<String>,
    },
    /// A perched lookout over a road or pass: timber scaffold + brazier +
    /// banner for Redjaw/frontier woods, or a low stone parapet + lantern/banner.
    WatchPost {
        seed: u32,
        #[serde(default)]
        yaw_deg: f32,
        #[serde(default)]
        faction: Option<String>,
        #[serde(default)]
        region: Option<String>,
    },
    /// A caravan stop that is a village of the map (`encampment.rs`): hide
    /// tents round a cook fire beside the road, carts and goods across it.
    Caravan {
        seed: u32,
        /// Along the road (0 faces +Z).
        #[serde(default)]
        yaw_deg: f32,
        #[serde(default)]
        faction: Option<String>,
    },
    /// A fortified watch-camp that is a village of the map (`encampment.rs`):
    /// tents round a great tree on the side away from the roads, stakes, a
    /// watchtower, banners at its mouth.
    WatchCamp {
        seed: u32,
        /// The camp's mouth faces local +X; 0 faces +Z.
        #[serde(default)]
        yaw_deg: f32,
        #[serde(default)]
        faction: Option<String>,
    },
    /// A drowned village that is a village of the map (`encampment.rs`):
    /// ruined houses standing in the flood round a leaning chapel tower.
    SunkenVillage {
        seed: u32,
        #[serde(default)]
        yaw_deg: f32,
        #[serde(default)]
        faction: Option<String>,
    },
}

#[derive(Deserialize, serde::Serialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct CampMob {
    /// `bestiary.json` creature id, or a boss id (`bosses`; its level is
    /// the boss's own).
    pub creature: String,
    pub level: u32,
    /// Relative to the camp (not in a camp with a `site`: there it takes
    /// a spot of the camp).
    #[serde(default)]
    pub at: [f32; 2],
    #[serde(default)]
    pub yaw_deg: f32,
    /// Its part in the life of a camp with a `site` (`ai.json` camp_life roles).
    #[serde(default = "folk")]
    pub role: String,
    /// Elevated world perch elevation (m) when perched on a rock crown or monolith.
    #[serde(skip)]
    pub perch_y: Option<f32>,
    /// It waits under the roof over its place and drops when a visitor comes this near (m)
    /// (host_hangs.rs, docs/dungeons/hangs.md). It may have further places to go on to.
    #[serde(default)]
    pub hangs: Option<Hanging>,
    /// It stands there like a statue and wakes when a visitor comes this near (m)
    /// (host_hangs.rs, docs/dungeons/statues.md).
    #[serde(default)]
    pub statue: Option<f32>,
    /// It crouches behind cover in the open and springs up when a visitor comes this near (m)
    /// (host_hangs.rs, docs/overland/traps.md).
    #[serde(default)]
    pub lies: Option<f32>,
    /// The lowest monster density at which it is there; left out: at every one.
    #[serde(default)]
    pub from: Option<Population>,
}

fn folk() -> String {
    "folk".into()
}

#[derive(Debug)]
pub struct EncounterError(pub String);

impl std::fmt::Display for EncounterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EncounterError {}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, EncounterError> {
    solvane_base::files::read_json(path).map_err(EncounterError)
}

impl EncountersFile {
    /// Reads `path` (`data/encounters.json`) and every place's own file in
    /// the folder of the same name beside it.
    pub fn load(path: &Path) -> Result<Self, EncounterError> {
        let mut file: Self = read(path)?;
        let maps: BTreeMap<String, MapEncounters> =
            solvane_base::files::read_folder(&path.with_extension("")).map_err(EncounterError)?;
        for (place, map) in maps {
            let map = map.take_sides(&place).map_err(|e| EncounterError(format!("encounters/{place}.json: {e}")))?;
            file.maps.insert(place, map);
        }
        Ok(file)
    }

    /// The camps of one place alone, out of `data`: no other file is read.
    pub fn place(data: &Path, map: &str) -> Result<Vec<Camp>, EncounterError> {
        let file: MapEncounters = read(&data.join(format!("encounters/{map}.json")))?;
        file.take_sides(map).map(|m| m.camps).map_err(|e| EncounterError(format!("encounters/{map}.json: {e}")))
    }

    /// Static sources for streaming. Full validation runs when the worker
    /// prepares each camp. Tools use camps() for strict whole-map checks.
    pub fn sources(&self, map: &str) -> Vec<Camp> {
        self.maps
            .get(map)
            .map(|m| m.camps.clone())
            .unwrap_or_default()
    }

    pub fn recipes_only(&self) -> Self {
        Self {
            note: String::new(),
            maps: BTreeMap::new(),
            hollows: self.hollows.clone(),
            delves: self.delves.clone(),
        }
    }

    /// The camps of `map`, checked against the bestiary (creature known,
    /// level in its range) and the looks (every creature has a model).
    pub fn camps(
        &self,
        map: &str,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<Vec<Camp>, EncounterError> {
        self.check_map(map, rules, looks)?;
        Ok(self.sources(map))
    }

    pub(crate) fn check_map(
        &self,
        map: &str,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<(), EncounterError> {
        if let Some(m) = self.maps.get(map) {
            for c in &m.camps {
                check_camp(c, rules, looks)?;
            }
            m.check_clashes(rules).map_err(|why| EncounterError(format!("{map}: {why}")))?;
        }
        Ok(())
    }
}

/// How somebody waits under a roof: how near (m) a visitor makes it let go, and where it flies
/// on to each time it has lost its share of blood (docs/dungeons/hangs.md, "It comes back").
#[derive(Deserialize, serde::Serialize, Clone, Debug, PartialEq, engine_shelf::Keep)]
#[serde(untagged)]
pub enum Hanging {
    Near(f32),
    Returns { near: f32, then: Vec<Roost> },
    /// In the open land, so high (m) over the ground on a thread from a crown.
    Silk { near: f32, high: f32 },
}

/// A further place under a roof, in world metres; `y` is the floor below it.
#[derive(Deserialize, serde::Serialize, Clone, Debug, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Roost {
    pub at: [f32; 2],
    pub y: f32,
    pub near: f32,
    #[serde(default)]
    pub yaw_deg: f32,
}

impl Hanging {
    pub fn near(&self) -> f32 {
        match self {
            Self::Near(near) | Self::Returns { near, .. } | Self::Silk { near, .. } => *near,
        }
    }
    pub fn then(&self) -> &[Roost] {
        match self {
            Self::Near(_) | Self::Silk { .. } => &[],
            Self::Returns { then, .. } => then,
        }
    }
    /// How high over the ground it hangs on silk in the open.
    pub fn silk(&self) -> Option<f32> {
        match self {
            Self::Silk { high, .. } => Some(*high),
            Self::Near(_) | Self::Returns { .. } => None,
        }
    }
}

/// Who waits under a roof or as a statue: where, and how many of them come at one visitor.
fn check_hangs(c: &Camp) -> Result<(), EncounterError> {
    let hung: Vec<f32> = c.mobs.iter().filter_map(|m| m.hangs.as_ref().map(Hanging::near).or(m.statue).or(m.lies)).collect();
    let roosts = || c.mobs.iter().flat_map(|m| m.hangs.iter().flat_map(Hanging::then));
    let mut why = vec![];
    if hung.iter().copied().chain(roosts().map(|r| r.near)).any(|m| !(2.0..=12.0).contains(&m)) {
        why.push("lets go at 2 to 12 m");
    }
    if hung.len() > 2 {
        why.push("holds no more than two of them: they come down together");
    }
    let silk: Vec<f32> = c.mobs.iter().filter_map(|m| m.hangs.as_ref().and_then(Hanging::silk)).collect();
    if silk.iter().any(|high| !(4.0..=12.0).contains(high)) {
        why.push("hangs 4 to 12 m high in the open");
    }
    let all_wait = silk.len() == c.mobs.len() || c.mobs.iter().all(|m| m.statue.is_some());
    let open = all_wait && c.y.is_none();
    let below = c.mobs.iter().all(|m| m.lies.is_none());
    if !hung.is_empty() && !open && ((below && c.y.is_none()) || !silk.is_empty()) {
        why.push("stands in a dungeon (`y`), or all of them on silk, as statues or behind cover in the open");
    }
    if !hung.is_empty() && (c.patrol.is_some() || c.site.is_some() || c.nest.is_some()) {
        why.push("stands still, without a patrol, a site or a nest");
    }
    if c.mobs.iter().any(|m| [m.hangs.is_some(), m.statue.is_some(), m.lies.is_some()].into_iter().filter(|w| *w).count() > 1) {
        why.push("has them under the roof, as statues or behind cover, one of these each");
    }
    if roosts().count() > 0 && c.mobs.len() > 1 {
        why.push("has nobody beside one that flies on");
    }
    match why.is_empty() {
        true => Ok(()),
        false => Err(EncounterError(format!("camp {}: a camp whose people lie in wait {}", c.id, why.join("; ")))),
    }
}

/// Checks camp `c` against the bestiary (creature known, level in its
/// range), the looks (every creature has a model) and its own rules (roles
/// only at a site, a patrol's route, a bivouac's size).
pub fn check_camp(c: &Camp, rules: &Rules, looks: &CreatureLooks) -> Result<(), EncounterError> {
    {
        {
            for mob in &c.mobs {
                if let Ok(b) = rules.boss(&mob.creature) {
                    if mob.level != b.level {
                        return Err(EncounterError(format!(
                            "camp {}: boss {} is level {}, not {}",
                            c.id, mob.creature, b.level, mob.level
                        )));
                    }
                } else if let (Some(nest), Some(source)) = (&c.nest, rules.mobs.sources.kinds.get(&mob.creature)) {
                    nest.check(&c.id, source)?;
                } else {
                    let def = rules
                        .creature(&mob.creature)
                        .map_err(|e| EncounterError(format!("camp {}: {e}", c.id)))?;
                    if mob.level < def.levels[0] || mob.level > def.levels[1] {
                        return Err(EncounterError(format!(
                            "camp {}: {} at level {} is outside its range {:?}",
                            c.id, mob.creature, mob.level, def.levels
                        )));
                    }
                }
                let models = looks.models_of(&mob.creature)?;
                if mob.statue.is_some() && models.iter().any(|m| looks.models[m].awakening.is_none()) {
                    return Err(EncounterError(format!("camp {}: {} has no `awakening` in looks/creatures.json, so it cannot stand as a statue", c.id, mob.creature)));
                }
                if c.site.is_some() {
                    if !rules.ai.camp_life.roles.contains_key(&mob.role) {
                        return Err(EncounterError(format!(
                            "camp {}: {} has role {}, which ai.json camp_life does not know",
                            c.id, mob.creature, mob.role
                        )));
                    }
                    if mob.at != [0.0, 0.0] || mob.yaw_deg != 0.0 {
                        return Err(EncounterError(format!(
                            "camp {}: {} has a place of its own, but the camp's site places its people",
                            c.id, mob.creature
                        )));
                    }
                } else if mob.role != folk() && !(c.watch.is_some() && mob.role == "guard") {
                    return Err(EncounterError(format!(
                        "camp {}: {} has a role, but the camp has no site to live in",
                        c.id, mob.creature
                    )));
                }
            }
            check_hangs(c)?;
            for mob in &c.mobs {
                if rules.creature(&mob.creature).is_ok_and(|d| d.captive) != c.captive.is_some() {
                    return Err(EncounterError(format!("camp {}: {} is a `captive` of the bestiary or not, and its camp must be the same (`captives`)", c.id, mob.creature)));
                }
            }
            if let Some(p) = &c.patrol {
                let mut why = Vec::new();
                if c.site.is_some() {
                    why.push("walks, without a site");
                }
                match (&c.y, &p.floors) {
                    (Some(_), None) => why.push("under the ground gives `floors`, one per point"),
                    (None, Some(_)) => why.push("on the land gives no `floors`"),
                    (Some(_), Some(f)) if f.len() != p.route.len() => {
                        why.push("gives one floor height per point of its route")
                    }
                    _ => {}
                }
                if p.route.len() < 2 || p.route.windows(2).any(|w| flat::dist(w[0], w[1]) < 1.0) {
                    why.push(
                        "needs a route of two or more points, each a metre or more from the last",
                    );
                }
                if !(p.pause_s[0] >= 0.0 && p.pause_s[0] <= p.pause_s[1]) {
                    why.push("pauses from..to seconds");
                }
                if c.mobs.iter().any(|m| m.yaw_deg != 0.0) {
                    why.push("faces the way it walks (no `yaw_deg`)");
                }
                if !why.is_empty() {
                    return Err(EncounterError(format!(
                        "camp {}: a patrol {}",
                        c.id,
                        why.join("; ")
                    )));
                }
            }
            if c.site.is_some() && c.y.is_some() {
                return Err(EncounterError(format!(
                    "camp {}: a site is built on the land, not under the ground (it has a `y`)",
                    c.id
                )));
            }
            match &c.site {
                Some(CampSite::Bivouac {
                    shelters,
                    stones,
                    totem,
                    ..
                }) => {
                    if !(1..=6).contains(shelters) || *stones > 9 || (*stones > 0 && !totem) {
                        return Err(EncounterError(format!(
                            "camp {}: a bivouac has 1 to 6 shelters and up to 9 stones behind a totem",
                            c.id
                        )));
                    }
                }
                Some(
                    CampSite::BanditHide { shelters, .. } | CampSite::Waycamp { shelters, .. },
                ) => {
                    if !(1..=4).contains(shelters) {
                        return Err(EncounterError(format!(
                            "camp {}: a bandit_hide or waycamp has 1 to 4 shelters",
                            c.id
                        )));
                    }
                }
                Some(
                    CampSite::WatchPost { .. }
                    | CampSite::Caravan { .. }
                    | CampSite::WatchCamp { .. }
                    | CampSite::SunkenVillage { .. },
                )
                | None => {}
            }
        }
    }
    Ok(())
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Awakening {
    pub perch: String,
    pub wake: String,
    /// Wing roots that finish opening even when the feet start running, on a body with wings.
    #[serde(default)]
    pub wings: Option<[String; 2]>,
}

/// The clips of a cast: `hold` loops while the cast bar runs (a dragon drawing
/// breath), `release` plays once as it goes off.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CastClips {
    pub hold: String,
    pub release: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModelLook {
    #[serde(default)]
    pub awakening: Option<Awakening>,
    /// How it shows a cast; without it a cast has no pose and ends in the attack clip.
    #[serde(default)]
    pub casting: Option<CastClips>,
    /// The clip it flies with when it covers ground on the wing (`bodies::wings`).
    #[serde(default)]
    pub aloft: Option<String>,
    /// The clips it swims with, when its file has some; every other creature
    /// swims as its build does (`bodies::swims`).
    #[serde(default)]
    pub swim: Option<crate::bodies::swims::SwimClips>,
    pub walk_mps: f32,
    pub run_mps: f32,
    /// Fraction of this model’s attack clip at which contact occurs.
    #[serde(default)]
    pub hit_at: Option<f32>,
    #[serde(default = "one")]
    pub scale: f32,
    /// A colour (sRGB) its whole coat is multiplied by when it loads: a
    /// named rare's darker coat over its kind's model.
    #[serde(default)]
    pub tint: Option<[u8; 3]>,
    /// What it can do in a camp besides standing and walking: the clip in
    /// its file for each act (`ai.json` camp_life). A creature only goes
    /// where its model can do something.
    #[serde(default)]
    pub life: BTreeMap<LifeAct, String>,
    /// This model's own clip names, where they are not the file's `clips`
    /// (an ooze that has no run uses its walk faster).
    #[serde(default)]
    pub clips: Option<CreatureClips>,
    /// Its file under the repository's `assets/` when it is a licensed
    /// model kept there (`wildmesh3d/hyena.glb`); otherwise it is
    /// `game/assets/creatures/<id>.glb`.
    #[serde(default)]
    pub file: Option<String>,
    /// Another model's file of game/assets/creatures, drawn as this one at
    /// this entry's scale (the wharf rat is the cavern rat, smaller).
    #[serde(default)]
    pub glb: Option<String>,
    /// How tall it stands (m, before `scale`), for a model whose mesh does
    /// not say (a licensed animal's mesh is stored in its own packed units);
    /// otherwise the mesh is measured.
    #[serde(default)]
    pub height_m: Option<f32>,
    /// Medium drawn round the body as Engine effect volumes: the grave-wisp's
    /// veil, the dust devil's column (`crate::fx_bodies`). The model then
    /// only carries what is solid (a heart-light, whirling stones).
    #[serde(default)]
    pub volumes: Vec<crate::fx_bodies::VolumeLook>,
    /// A spirit: its model is drawn as a ghost, never solid.
    #[serde(default)]
    pub ghost: Option<crate::fx_bodies::GhostLook>,
    /// Trees and bushes that took root on it while it slept.
    #[serde(default)]
    pub grows: Option<crate::bodies::growth::Growth>,
    /// A body made of its element instead of the model: its key in
    /// `data/looks/summons.json` (`crate::element_body`). The file then
    /// only lends its clip timings and is never drawn.
    #[serde(default)]
    pub figure: Option<String>,
    /// It strikes and dies with its file's own clips, not with the shared
    /// blows of `looks/moves.json` (a training dummy that only shudders).
    #[serde(default)]
    pub own_blow: bool,
    /// The moves of `looks/moves.json` it strikes with, by name, instead of all that suit its
    /// build (a goat butts and never bites). A licensed animal that names some shares them.
    #[serde(default)]
    pub moves: Vec<String>,
    /// A licensed animal without a filmed blow (a hart): it strikes and falls
    /// with the shared blows of `looks/moves.json`, as all built like it do.
    #[serde(default)]
    pub shares_blow: bool,
}

impl ModelLook {
    /// Whether it strikes, and falls, as all creatures built like it do.
    /// Licensed animals keep their filmed clips, unless `moves` names shared ones for them;
    /// a figure's file is never seen.
    pub fn shares_blows(&self) -> bool {
        self.shares_blow
            || !self.own_blow && self.figure.is_none() && (self.file.is_none() || !self.moves.is_empty())
    }

    /// Where model `id`'s file is: `creatures` is game/assets/creatures,
    /// `licensed` the repository's `assets/`.
    pub fn path(&self, id: &str, creatures: &Path, licensed: &Path) -> std::path::PathBuf {
        match (&self.file, &self.glb) {
            (Some(f), _) => licensed.join(f),
            (None, Some(g)) => creatures.join(format!("{g}.glb")),
            (None, None) => creatures.join(format!("{id}.glb")),
        }
    }
}

fn one() -> f32 {
    1.0
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CreatureLook {
    /// Models it is drawn with, varied by spawn (the n-th mob takes the n-th).
    pub models: Vec<String>,
    /// Optional medium specific to this kind, e.g. a spirit using a living wolf's rig.
    #[serde(default)]
    pub volumes: Option<Vec<crate::fx_bodies::VolumeLook>>,
    /// Makes this kind a ghost of its model, whatever the model says.
    #[serde(default)]
    pub ghost: Option<crate::fx_bodies::GhostLook>,
}

#[derive(Deserialize, Clone, Debug, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct CreatureClips {
    pub idle: String,
    pub walk: String,
    pub run: String,
    pub attack: String,
    pub death: String,
}

/// Model files that hold a pose while they cast, all under the same clip names.
/// Whatever look draws one of them shows its casts, without saying so itself;
/// a look with clips of its own keeps those (`ModelLook::casting`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
struct Casters {
    clips: CastClips,
    files: std::collections::BTreeSet<String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CreatureLooks {
    #[serde(default)]
    pub note: String,
    /// The files that carry a casting pose under the usual names; see [`Casters`].
    #[serde(default)]
    casters: Option<Casters>,
    #[serde(default)]
    rig_details: BTreeMap<String, RigDetail>,
    pub models: BTreeMap<String, ModelLook>,
    pub creatures: BTreeMap<String, CreatureLook>,
    pub clips: CreatureClips,
    /// Share of the attack clip where the blow lands.
    pub hit_at: f32,
}

/// Shared by every skin of one skeleton. Bone coordinates are in bind units.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RigDetail {
    pub mouth: Option<Mouth>,
    #[serde(default)]
    pub colors: BTreeMap<String, [u8; 3]>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mouth {
    pub bone: String,
    pub at: [f32; 3],
}

impl CreatureLooks {
    pub fn detail(&self, id: &str) -> Option<&RigDetail> {
        let look = self.models.get(id)?;
        self.rig_details.get(look.glb.as_deref().unwrap_or(id))
    }

    pub fn load(path: &Path) -> Result<Self, EncounterError> {
        let mut looks: CreatureLooks = read(path)?;
        looks.show_casts()?;
        for (id, m) in &looks.models {
            if let Some(a) = [LifeAct::Idle, LifeAct::Walk]
                .iter()
                .find(|a| m.life.contains_key(a))
            {
                return Err(EncounterError(format!(
                    "model look {id}: {} is not a life clip (the file's `clips` name it)",
                    a.id()
                )));
            }
        }
        for (id, m) in &looks.models {
            if !(0.0..=1.0).contains(&m.hit_at.unwrap_or(looks.hit_at)) {
                return Err(EncounterError(format!(
                    "model look {id}: hit_at must be a fraction"
                )));
            }
        }
        let by_model = looks.models.iter().map(|(id, m)| (id, &m.volumes));
        let by_kind = looks
            .creatures
            .iter()
            .filter_map(|(id, c)| c.volumes.as_ref().map(|v| (id, v)));
        for (id, volumes) in by_model.chain(by_kind) {
            for (i, v) in volumes.iter().enumerate() {
                v.volume(1.0, 1.0)
                    .validate()
                    .map_err(|e| EncounterError(format!("model look {id}: volume {i}: {e}")))?;
            }
        }
        let ghosts = (looks.models.iter().map(|(id, m)| (id, &m.ghost)))
            .chain(looks.creatures.iter().map(|(id, c)| (id, &c.ghost)));
        for (id, ghost) in ghosts {
            let Some(g) = ghost else { continue };
            g.validate()
                .map_err(|e| EncounterError(format!("look {id}: ghost: {e}")))?;
        }
        for (id, c) in &looks.creatures {
            if c.models.is_empty() {
                return Err(EncounterError(format!("creature look {id} has no model")));
            }
            for m in &c.models {
                if !looks.models.contains_key(m) {
                    return Err(EncounterError(format!(
                        "creature look {id}: unknown model {m}"
                    )));
                }
            }
        }
        Ok(looks)
    }

    /// Gives every look of a file in `casters` its casting clips.
    fn show_casts(&mut self) -> Result<(), EncounterError> {
        let Some(Casters { clips, files }) = self.casters.take() else {
            return Ok(());
        };
        let mut unused = files.clone();
        for (id, look) in &mut self.models {
            let file = look.glb.as_ref().unwrap_or(id);
            if look.file.is_none() && files.contains(file) {
                unused.remove(file);
                look.casting.get_or_insert_with(|| clips.clone());
            }
        }
        match unused.pop_first() {
            Some(f) => Err(EncounterError(format!("casters: no model look draws {f}"))),
            None => Ok(()),
        }
    }

    /// One resolver for camp and summoned bodies sharing a rig.
    pub fn medium_of(&self, creature: &str, model: &str) -> crate::fx_bodies::Medium<'_> {
        let (kind, model) = (&self.creatures[creature], &self.models[model]);
        crate::fx_bodies::Medium {
            volumes: kind.volumes.as_deref().unwrap_or(&model.volumes),
            ghost: kind.ghost.as_ref().or(model.ghost.as_ref()),
        }
    }

    pub fn model_for(&self, creature: &str, variant: usize) -> Result<&str, EncounterError> {
        let ids = self.models_of(creature)?;
        if ids.is_empty() {
            return Err(EncounterError(format!("no models for {creature}")));
        }
        let id = &ids[variant % ids.len()];
        if !self.models.contains_key(id) {
            return Err(EncounterError(format!("unknown model {id} for {creature}")));
        }
        Ok(id)
    }

    pub fn models_of(&self, creature: &str) -> Result<&[String], EncounterError> {
        self.creatures
            .get(creature)
            .map(|c| c.models.as_slice())
            .ok_or_else(|| {
                EncounterError(format!(
                    "no look for creature {creature} in looks/creatures.json"
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::prelude::{Mat4, Quat, Vec3};
    use std::path::PathBuf;

    #[test]
    fn thornwall_watch_fire_and_patrol_turn_with_the_estate() {
        let file = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
        let turned = |id: &str| {
            let mut camp = file.maps["thornwall_estate"]
                .camps
                .iter()
                .find(|c| c.id == id)
                .unwrap()
                .clone();
            camp.place_in_site([150., -36.], 90.);
            camp
        };
        let watch = turned("thornwall_gate_watch");
        assert_eq!(watch.at, [150., -36.]);
        let archer = &watch.mobs[1];
        assert!((archer.at[0] - 2.5).abs() < 1e-5 && (archer.at[1] + 0.5).abs() < 1e-5);
        assert_eq!(archer.yaw_deg, 270.);
        let route = turned("thornwall_kitchen_garden").patrol.unwrap().route;
        assert!((route[2][0] - 22.).abs() < 1e-5 && (route[2][1] - 10.).abs() < 1e-5);
        let fire = turned("thornwall_yard_fire").site;
        assert!(matches!(fire, Some(CampSite::BanditHide { yaw_deg, .. }) if yaw_deg == 90.));
    }

    #[test]
    #[ignore = "slow: reading both full adult dragon skeletons and clips reached 121 ms in CI"]
    fn adult_drakes_keep_their_wings_and_timed_bite() {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let dir = solvane_base::repo::game().join("assets/creatures");
        let mut checked = std::collections::BTreeSet::new();
        for kind in [
            "slag_wing",
            "young_lava_drake",
            "frost_drake",
            "crystal_wyrm",
        ] {
            for id in looks.models_of(kind).unwrap() {
                let look = &looks.models[id];
                assert_eq!(look.hit_at, Some(0.5));
                let path = look.path(id, &dir, &dir);
                if checked.insert(path.clone()) {
                    let doc = glb_metadata(&path).unwrap();
                    for joint in ["wing.L", "wing.R", "tail5"] {
                        assert!(
                            doc["nodes"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .any(|n| n["name"] == joint),
                            "{kind} {joint}"
                        );
                    }
                    for clip in ["Idle", "Walk", "Run", "Attack", "Death"] {
                        assert!(
                            doc["animations"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .any(|a| a["name"] == clip),
                            "{kind} {clip}"
                        );
                    }
                }
            }
        }
        assert!(checked.len() >= 2);
    }

    /// The casters' clips are in their files: the game refuses a model whose look names a missing clip.
    #[test]
    fn rig_details_use_real_skin_joints() {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let dir = solvane_base::repo::game().join("assets/creatures");
        assert!(!looks.rig_details.is_empty());
        for (file, rig) in &looks.rig_details {
            let (id, model) = looks.models.iter().find(|(id, m)| m.glb.as_ref().unwrap_or(id) == file).unwrap();
            let doc = glb_metadata(&model.path(id, &dir, &dir)).unwrap();
            let joints = doc["skins"][0]["joints"].as_array().unwrap();
            for bone in rig.colors.keys().chain(rig.mouth.iter().map(|m| &m.bone)) {
                assert!(joints.iter().any(|i| doc["nodes"][i.as_u64().unwrap() as usize]["name"] == bone.as_str()), "{file}: {bone}");
            }
            assert_eq!(looks.detail(id), Some(rig));
        }
    }

    #[test]
    #[ignore = "slow: reads the headers of every caster's file"]
    fn every_caster_ships_its_casting_clips() {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let dir = solvane_base::repo::game().join("assets/creatures");
        let mut seen = std::collections::BTreeSet::new();
        for (id, look) in looks.models.iter().filter(|(_, l)| l.casting.is_some()) {
            let path = look.path(id, &dir, &dir);
            if seen.insert(path.clone()) {
                check_motions(&looks, id, &glb_metadata(&path).unwrap());
            }
        }
        assert!(seen.len() >= 30, "{} casters", seen.len());
        assert!(looks.models["vane-knight"].casting.is_some(), "a look of a caster's file needs no line of its own");
    }

    fn check_motions(looks: &CreatureLooks, id: &str, doc: &serde_json::Value) {
        let look = &looks.models[id];
        let clips = look.clips.as_ref().unwrap_or(&looks.clips);
        let animations = doc["animations"].as_array().unwrap();
        let core = [&clips.idle, &clips.walk, &clips.run, &clips.attack, &clips.death];
        let cast = look.casting.iter().flat_map(|c| [&c.hold, &c.release]);
        for name in core.into_iter().chain(look.life.values()).chain(cast).chain(&look.aloft) {
            assert!(
                animations.iter().any(|a| a["name"] == name.as_str()),
                "{id} missing {name}"
            );
        }
    }

    #[test]
    #[ignore = "slow: reads four full animated GLB headers including their skin and clip data"]
    fn relic_expeditions_ship_distinct_bodies_with_their_own_rigs() {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let dir = solvane_base::repo::game().join("assets/creatures");
        let mut files = std::collections::BTreeSet::new();
        for (kind, joints) in [
            ("tusk_mother_brakk", ["trunk", "hind_foot.L"]),
            ("high_hierophant_ssketh", ["hand_r", "tail6"]),
            ("naga_priestess", ["hand_r", "tail6"]),
            ("scale_kin_spear_guard", ["shield", "foot_r"]),
        ] {
            let ids = looks.models_of(kind).unwrap();
            assert!(!ids.is_empty(), "{kind}");
            for id in ids {
                let path = looks.models[id].path(id, &dir, &dir);
                let doc = glb_metadata(&path).unwrap();
                assert!(files.insert(path), "{kind} reuses another creature's model");
                let bones = doc["skins"][0]["joints"].as_array().unwrap();
                for joint in joints {
                    assert!(bones.iter().any(|i| {
                        doc["nodes"][i.as_u64().unwrap() as usize]["name"] == joint
                    }), "{kind} missing {joint}");
                }
                check_motions(&looks, id, &doc);
            }
        }
    }

    #[test]
    fn mirror_thrall_ships_glass_and_all_pet_motions() {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let id = "creature_mirror_thrall";
        assert_eq!(looks.models_of("mirror_thrall").unwrap(), &[id]);
        let look = &looks.models[id];
        let dir = solvane_base::repo::game().join("assets/creatures");
        let doc = glb_metadata(&look.path(id, &dir, &dir)).unwrap();
        check_motions(&looks, id, &doc);
        let materials = doc["materials"].as_array().unwrap();
        let glass = materials
            .iter()
            .find(|m| m["name"] == "Living glass")
            .unwrap();
        assert_eq!(glass["alphaMode"], "BLEND");
        assert_eq!(glass["doubleSided"], true);
        assert!(glass["pbrMetallicRoughness"]["baseColorTexture"]["index"].is_number());
        assert!(materials.iter().any(|m| {
            let pbr = &m["pbrMetallicRoughness"];
            pbr["metallicFactor"].as_f64().unwrap_or_default() > 0.9
                && pbr["roughnessFactor"].as_f64().is_some_and(|r| r < 0.1)
        }));
        assert_eq!(look.hit_at, Some(0.4));
    }

    #[test]
    #[ignore = "slow: full Engine GLB import measured up to 158 ms in cloud"]
    fn mirror_thrall_imports_as_moving_translucent_glass() {
        use engine::prelude::{AnimatedModel, EngineLimits};
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let id = "creature_mirror_thrall";
        assert_eq!(looks.models_of("mirror_thrall").unwrap(), &[id]);
        let look = &looks.models[id];
        let dir = solvane_base::repo::game().join("assets/creatures");
        let model =
            AnimatedModel::load_with(look.path(id, &dir, &dir), &dir, &EngineLimits::default())
                .unwrap();
        let glass = model
            .meshes
            .iter()
            .find(|m| m.material == "Living glass")
            .unwrap();
        assert!(glass.double_sided && glass.albedo.is_some());
        assert!(glass.colors.iter().all(|c| (0.25..0.9).contains(&c.w)));
        assert!(glass.colors.iter().any(|c| c.w < 0.4));
        assert!(glass.colors.iter().any(|c| c.w > 0.7));
        assert!(model
            .meshes
            .iter()
            .any(|m| m.maps.metallic > 0.9 && m.maps.roughness < 0.1));
        let clips = look.clips.as_ref().unwrap_or(&looks.clips);
        for name in [
            &clips.idle,
            &clips.walk,
            &clips.run,
            &clips.attack,
            &clips.death,
        ] {
            assert!(model.find_clip(name).is_some_and(|c| c.duration > 0.));
        }
        let attack = model
            .clips
            .iter()
            .position(|c| c.name == clips.attack)
            .unwrap();
        let palm = model.skeleton.joint_index("palm").unwrap();
        let reach = |phase: f32| {
            let time = phase * model.clips[attack].duration;
            let pose = engine::anim::sample_joint_matrices(&model, attack, time);
            pose[palm].transform_point3(Vec3::new(0., 1.046, 0.)).z
        };
        assert!(reach(0.) < 0.1 && reach(look.hit_at.unwrap()) > 1. && reach(0.99) < 0.1);
    }

    #[test]
    fn summoned_elementals_have_their_own_timed_models() {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let summons =
            crate::element_body::Summons::load(&solvane_base::repo::data().join("looks/summons.json")).unwrap();
        for element in ["earth", "fire", "air", "water"] {
            let kind = format!("{element}_elemental");
            let id = &looks.models_of(&kind).unwrap()[0];
            let model = &looks.models[id];
            assert!(model.hit_at.is_some_and(|t| t > 0. && t < 1.));
            assert!(model.run_mps > model.walk_mps && model.walk_mps > 0.);
            match &model.figure {
                // Fire, air and water are bodies of their element; no art of
                // their own is drawn.
                Some(f) => assert_eq!(summons.bodies[f].element_name(), element),
                None => {
                    assert_eq!(id, "creature_earth_elemental");
                    assert!(model.glb.is_none() && model.file.is_none());
                    assert!(!looks.medium_of(&kind, id).volumes.is_empty());
                }
            }
        }
        // The old summon art lives on as plain mobs, no longer elementals.
        for mob in ["kiln_spark", "meltwater_shade", "vault_gale"] {
            let model = format!("creature_{mob}");
            assert_eq!(looks.models_of(mob).unwrap(), &[model.as_str()]);
            assert!(looks.models[&model].figure.is_none());
        }
        assert!(!looks.medium_of("spirit_wolf", "grey-wolf").volumes.is_empty());
        assert!(looks.medium_of("grey_timber_wolf", "grey-wolf").volumes.is_empty());
    }

    /// A lantern on a bone that is not there stops the game when night falls.
    // Over budget: a lantern with no bone to hang on stops the game when night falls.
    #[test]
    fn whoever_carries_a_lantern_has_a_hip_to_hang_it_on() {
        let (data, dir) = (solvane_base::repo::data(), solvane_base::repo::game().join("assets/creatures"));
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let mut seen = std::collections::HashSet::new();
        for file in std::fs::read_dir(data.join("areas/camps")).unwrap() {
            let camp: serde_json::Value = solvane_base::files::read_json(&file.unwrap().path()).unwrap();
            if camp["lantern"] != true {
                continue;
            }
            // (Those of the peoples have a person's bones and no model here.)
            let bearer = camp["mobs"][0]["creature"].as_str().unwrap();
            for model in looks.models_of(bearer).into_iter().flatten() {
                if !seen.insert(model) {
                    continue;
                }
                let doc = glb_metadata(&looks.models[model].path(model, &dir, &dir)).unwrap();
                let hip = |n: &serde_json::Value| crate::lantern::HIP_BONES.iter().any(|b| n["name"] == *b);
                assert!(doc["nodes"].as_array().unwrap().iter().any(hip), "{bearer}: {model} has no hip");
            }
        }
        assert!(!seen.is_empty(), "a goblin carries one");
    }

    /// The same for a load on a back: the smugglers stopped the game when one of them took up his crate.
    #[test]
    fn whoever_hauls_has_a_back_to_carry_on() {
        fn crews(v: &serde_json::Value, first: &mut Vec<String>) {
            if v["hauls"].is_object() {
                first.push(v["mobs"][0]["creature"].as_str().unwrap().into());
            }
            let below: Vec<_> = v.as_object().into_iter().flat_map(|o| o.values()).chain(v.as_array().into_iter().flatten()).collect();
            below.into_iter().for_each(|v| crews(v, first));
        }
        let (data, dir) = (solvane_base::repo::data(), solvane_base::repo::game().join("assets/creatures"));
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let read = |file: PathBuf| solvane_base::files::read_json::<serde_json::Value>(&file).unwrap();
        let mut haulers = vec![];
        for file in std::fs::read_dir(data.join("encounters")).unwrap() {
            crews(&read(file.unwrap().path()), &mut haulers);
        }
        assert!(!haulers.is_empty());
        for file in std::fs::read_dir(data.join("world/veridia/regions")).unwrap() {
            for way in read(file.unwrap().path())["smugglers"].as_array().into_iter().flatten() {
                let camp = read(data.join(format!("areas/camps/{}.json", way["recipe"].as_str().unwrap())));
                haulers.push(camp["mobs"][0]["creature"].as_str().unwrap().into());
            }
        }
        let person = solvane_base::repo::assets().join("metahuman/actors-player.glb");
        for who in haulers {
            let bodies: Vec<PathBuf> = match looks.models_of(&who) {
                Ok(models) => models.iter().map(|m| looks.models[m].path(m, &dir, &dir)).collect(),
                Err(_) => vec![person.clone()],
            };
            for body in bodies {
                let doc = glb_metadata(&body).unwrap_or_else(|| panic!("{who}: {} cannot be read", body.display()));
                let back = |n: &serde_json::Value| crate::hauls::BACK_BONES.iter().any(|b| n["name"] == *b);
                assert!(doc["nodes"].as_array().unwrap().iter().any(back), "{who}: {} has no back", body.display());
            }
        }
    }

    fn glb_metadata(path: &Path) -> Option<serde_json::Value> {
        use std::io::Read;
        let mut f = std::fs::File::open(path).ok()?;
        let mut head = [0u8; 20];
        f.read_exact(&mut head).ok()?;
        let len = u32::from_le_bytes(head[12..16].try_into().ok()?) as usize;
        let mut json = vec![0u8; len];
        f.read_exact(&mut json).ok()?;
        serde_json::from_slice(&json).ok()
    }

    /// Where each node of a .glb stands at rest, by name, read from its JSON chunk alone.
    fn rest_joints(path: &Path) -> Option<Vec<(String, Vec3)>> {
        let doc = glb_metadata(path)?;
        let nodes = doc["nodes"].as_array()?;
        let joints: Vec<usize> = doc["skins"][0]["joints"]
            .as_array()?
            .iter()
            .filter_map(|j| j.as_u64().map(|j| j as usize))
            .collect();
        let mut parent = vec![None; nodes.len()];
        for (i, n) in nodes.iter().enumerate() {
            for c in n["children"].as_array().into_iter().flatten() {
                parent[c.as_u64()? as usize] = Some(i);
            }
        }
        let num = |v: &serde_json::Value, k: usize, d: f32| {
            v.get(k).and_then(|x| x.as_f64()).map_or(d, |x| x as f32)
        };
        let local = |n: &serde_json::Value| {
            let (t, r, s) = (&n["translation"], &n["rotation"], &n["scale"]);
            Mat4::from_scale_rotation_translation(
                Vec3::new(num(s, 0, 1.), num(s, 1, 1.), num(s, 2, 1.)),
                Quat::from_xyzw(num(r, 0, 0.), num(r, 1, 0.), num(r, 2, 0.), num(r, 3, 1.)),
                Vec3::new(num(t, 0, 0.), num(t, 1, 0.), num(t, 2, 0.)),
            )
        };
        let world = |mut i: usize| {
            let mut m = local(&nodes[i]);
            while let Some(p) = parent[i] {
                m = local(&nodes[p]) * m;
                i = p;
            }
            m.w_axis.truncate()
        };
        Some(
            joints
                .iter()
                .map(|&j| {
                    (
                        nodes[j]["name"].as_str().unwrap_or("").to_lowercase(),
                        world(j),
                    )
                })
                .collect(),
        )
    }

    /// The files among `files` whose creature faces -Z (head behind the middle of its skeleton), so
    /// it walks backwards: the game walks a creature along +Z (yaw 0). AssetGenerator's kit
    /// creatures (then the feral dog, cave cricket and slimes) faced -Z until 2026-12-12 (the mangy cur).
    fn facing_backwards(files: impl IntoIterator<Item = PathBuf>) -> Vec<String> {
        let mut backwards = Vec::new();
        for file in files {
            let Some(joints) = rest_joints(&file) else {
                continue;
            };
            let Some((_, head)) = joints.iter().find(|(n, _)| n == "head" || n == "righead") else {
                continue;
            };
            let centre = joints.iter().map(|(_, p)| *p).sum::<Vec3>() / joints.len() as f32;
            let (lo, hi) = joints
                .iter()
                .fold((f32::MAX, f32::MIN), |(lo, hi), (_, p)| {
                    (lo.min(p.z), hi.max(p.z))
                });
            let behind = centre.z - head.z;
            if behind > 0.1 && behind > 0.1 * (hi - lo) {
                backwards.push(file.file_name().unwrap().to_string_lossy().into_owned());
            }
        }
        backwards
    }

    #[test]
    fn the_dog_and_the_cricket_face_forward() {
        let assets = solvane_base::repo::game().join("assets/creatures");
        let files = ["creature_feral_dog", "creature_cave_cricket"]
            .map(|id| assets.join(format!("{id}.glb")));
        assert_eq!(
            facing_backwards(files),
            Vec::<String>::new(),
            "they walk backwards"
        );
    }

    #[test]
    #[ignore = "slow: reads the JSON of every creature file (40 MB)"]
    fn every_creature_with_a_head_faces_forward() {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let assets = solvane_base::repo::game().join("assets/creatures");
        let licensed = solvane_base::repo::assets();
        let files: std::collections::BTreeSet<_> = looks
            .models
            .iter()
            .map(|(m, look)| look.path(m, &assets, &licensed))
            .collect();
        assert_eq!(
            facing_backwards(files),
            Vec::<String>::new(),
            "they walk backwards"
        );
    }

    /// Whoever clears the place has done the quest, without a wait for
    /// anyone to come back.
    #[test]
    fn a_kill_quest_never_asks_for_more_than_live_there() {
        let data = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let book = solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), &rules).unwrap();
        let file = EncountersFile::load(&data.join("encounters.json")).unwrap();
        // What roams the open land by a recipe has no fixed number.
        let recipes: String = std::fs::read_dir(data.join("areas/camps")).unwrap()
            .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
            .collect();
        let map = solvane_areas::world::WorldMap::load(&data, "veridia").unwrap();
        let palace = map.palace().unwrap();
        let live = |creature: &String| -> usize {
            file.maps.values().flat_map(|m| &m.camps)
                // A named one only ever stands in for another.
                .flat_map(|c| c.mobs.iter().enumerate().filter(|(i, _)| !c.named.iter().any(|n| n[0] == *i)))
                .filter(|(_, m)| m.creature == *creature)
                .count()
                + palace.encounters.iter().filter(|(_, _, _, id, _)| id == creature).count()
        };
        for q in &book.file.quests {
            // A war (`place` is its camp) sends wave after wave.
            let bounded = |s: &&solvane_rules::quests::Step| s.kind == solvane_rules::quests::StepKind::Kill && s.count > 1 && s.place.is_none();
            for s in q.steps.iter().filter(bounded) {
                if s.targets.iter().any(|t| recipes.contains(&format!("\"{t}\""))) {
                    continue;
                }
                let here: usize = s.targets.iter().map(live).sum();
                assert!(here >= s.count as usize, "{} asks for {} of {:?}, but only {here} live there", q.id, s.count, s.targets);
            }
        }
    }

    #[test]
    fn every_camp_is_valid_and_every_model_is_in_the_game() {
        let rules = solvane_rules::test_rules();
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let file = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
        // Humanoids (Thornwall's highwaymen) are dressed at run time from
        // their own looks file; the game registers them the same way.
        let mut with_humanoids = looks.clone();
        crate::humanoids::HumanoidSpec::load(solvane_base::repo::data())
            .unwrap()
            .register(&mut with_humanoids);
        for map in file.maps.keys() {
            let camps = file.camps(map, &rules, &with_humanoids).unwrap();
            assert!(!camps.is_empty());
        }
        let assets = solvane_base::repo::game().join("assets/creatures");
        let licensed = solvane_base::repo::assets();
        for (m, look) in &looks.models {
            let file = look.path(m, &assets, &licensed);
            assert!(file.exists(), "{} is missing", file.display());
            // The animals of `assets/` were converted long ago and have heads of 2 MB each.
            if file.starts_with(&assets) {
                assert!(!needs_an_extension(&file), "{} holds what the game cannot read: tools/creatures/plain_textures.py", file.display());
            }
        }
    }
    /// Whether a .glb says that a reader must know an extension, such as WebP pictures. Its head
    /// is searched as text: parsing a hundred of them takes seconds without optimisation.
    fn needs_an_extension(glb: &std::path::Path) -> bool {
        use std::io::Read;
        let mut file = std::fs::File::open(glb).unwrap();
        let mut start = [0u8; 20];
        file.read_exact(&mut start).unwrap();
        let mut head = vec![0; u32::from_le_bytes(start[12..16].try_into().unwrap()) as usize];
        file.read_exact(&mut head).unwrap();
        String::from_utf8(head).unwrap().contains("\"extensionsRequired\"")
    }
    /// A file under any other name would be read and its camps never stand anywhere.
    #[test]
    fn every_file_of_camps_is_named_after_a_place_and_no_camp_stands_in_two() {
        let data = solvane_base::repo::data();
        let file = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let sites = [
            "suncoast_patch",
            crate::dungeon::keep::SITE,
            solvane_areas::continent::veyn::SITE,
            solvane_areas::continent::thornwall::SITE,
        ];
        let mut seen = BTreeMap::new();
        for (place, map) in &file.maps {
            let carved = data.join(format!("dungeons/{place}.json")).is_file();
            assert!(carved || sites.contains(&place.as_str()), "encounters/{place}.json: no such place");
            for camp in &map.camps {
                let other = seen.insert(camp.id.clone(), place);
                assert!(other.is_none(), "{} stands in {place} and in {other:?}", camp.id);
            }
        }
    }
}
