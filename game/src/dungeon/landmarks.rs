//! Reusable dungeon landmarks. Each casting is made once on the land
//! worker. Both the colliders and the batched instances use its local frame.
use super::{add_turned_box, bad, glow};
use crate::towns::architecture::{rib, sheet};
use engine::{
    prelude::*,
    texgen::{self, MedievalLayer},
};
use serde::Deserialize;
use solvane_areas::dungeon::{PieceKind, Warren};
use solvane_base::flat;
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

mod ash_vault;
mod ash_well;
mod barrow_hill;
mod bel_khaz;
pub(crate) mod below_market;
pub(crate) mod blackwater;
pub(crate) mod canals;
mod croc;
mod ember;
mod ferry;
mod griffin_shelf;
mod blocks;
pub(crate) mod briar;
mod clock;
mod cooper_den;
mod rat_king;
mod jetty;
pub(crate) mod lanterncap;
pub(crate) mod heart_works;
pub(crate) mod rustworks;
pub(super) mod conclave;
mod dock;
pub(crate) mod fang;
pub(crate) mod finish;
pub(crate) mod forms;
mod foundry;
pub(crate) use finish::{carved as pale_stone, cloth as pale_cloth};
mod reef;
pub(crate) mod hewn;
mod hollow_sun;
mod hollow_sun_dress;
mod household;
mod hollow_sun_low;
mod drowned;
mod graves;
mod lairs;
pub(super) mod melt;
mod bellkeeper;
mod star_barrow;
mod censer_house;
mod weir_cistern;
mod boiler;
mod low_shift;
mod mariner;
mod sunken_lens;
pub(crate) mod mill_race;
mod mint;
mod night_shift;
mod sinkhole;
mod quarry;
mod relics;
mod room;
mod salt_loom;
pub(super) mod roost;
mod root_maw;
mod roots;
mod ship;
mod ship_rooms;
mod silkroot;
mod spire;
mod stand;
mod undercroft;
mod vane;
mod veil;
pub(super) mod thane;
mod wards;
mod water_clock;
mod sea_cliff;
mod briarjaw;
mod greybough;
mod harbour;
mod korrath;
mod split_tooth;
mod water_sellers;
mod dig;
mod wild;
mod timekeeper;
mod towers;
mod works;
mod false_silver;
mod pyre_field;
mod wreckers;

#[cfg(test)]
pub(super) use forms::volume;

pub(in crate::dungeon) use forms::hoop;
// What the doors are made of (`delves/leaves.rs`).
pub(in crate::dungeon) use roots::bark;
pub(in crate::dungeon) use wild::{red_silk, silk, threads, web};
pub(in crate::dungeon) use works::{cord, rope, wooden};
use forms::{beam, boss, root, shard, spike, toadstool, turned};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    chamber: String,
    /// As for dressing, offsets are fractions of the core half extents.
    #[serde(default)]
    at: [f32; 2],
    form: Form,
    #[serde(default)]
    yaw_deg: f32,
    /// A keepers' hall deep in the rock has no windows.
    #[serde(default)]
    windowless: bool,
    /// For `spire_round`: how far from the chamber's middle the ways run
    /// round it, and up to what height over its floor.
    #[serde(default)]
    ways: Option<[f32; 2]>,
}

#[cfg(test)]
impl Setting {
    /// The room, where the ley holds the stones up or the rock itself is a sky:
    /// what hangs in the air there is meant to.
    pub(super) fn weightless(&self) -> Option<&str> {
        matches!(self.form, Form::SpireHanging | Form::SpireShaft | Form::ShipKeel)
            .then_some(self.chamber.as_str())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Form {
    RootArch,
    SluiceArch,
    HullArch,
    CountHouse,
    Aqueduct,
    Conks,
    Tangle,
    Stall,
    Turntable,
    Regulator,
    FurnaceOne,
    FurnaceTwo,
    FurnaceThree,
    FurnaceFour,
    Anvil,
    Forge,
    Prism,
    Dial,
    WaterClock,
    Rail,
    Eclipse,
    Pool,
    Sunrise,
    Watch,
    Arcade,
    Fangs,
    Rift,
    Mirrors,
    Standards,
    HighSeat,
    Spines,
    Hoard,
    // Laid against the walls of the room they stand in (`ship`).
    ShipFrames,
    ShipGuns,
    ShipBow,
    ShipMast,
    ShipKeel,
    /// The ropes a hammock hangs by, over the hammock laid at `at`.
    ShipSlings,
    ShipWindows,
    StarPool,
    BathRing,
    /// Warm steps to sit on round a small room of the bath.
    BathBenches,
    /// Sea charts on every wall.
    ShipCharts,
    Reef,
    // The same, in the Sheared Spire (`spire`).
    SpireHall,
    SpireStorey,
    SpireHanging,
    SpireShaft,
    SpireRound,
    SpireCut,
    // The same, in the lairs of the red steppe (`lairs`).
    Burrow,
    Brood,
    /// What a very large one has grown out of, in the middle of its room.
    OldSkin,
    SandWell,
    Flowstone,
    SpringRim,
    RimPools,
    SevenRiders,
    Awnings,
    // The same, under the fen (`drowned`).
    PeatRoof,
    HouseFronts,
    LaneBridges,
    SunkenChapel,
    BogOaks,
    TrollIsle,
    FenEye,
    // The same, in graves and digs (`graves`).
    Loculi,
    BurntFloor,
    LampBearers,
    StandingStones,
    SapBasin,
    Shoring,
    ToppledColumns,
    SeaGateMosaic,
}

#[derive(Default)]
struct Casting {
    stone: Mesh,
    bronze: Mesh,
    enamel: Mesh,
    cloth: Mesh,
    lens: Mesh,
    light: Mesh,
    stops: Vec<(Vec3, Vec3)>,
    /// Stops with a turn of their own, as local places: the yaw adds to the
    /// casting's, the pitch and roll are the box's own.
    turned: Vec<(Place, Vec3)>,
    lamps: Vec<(Vec3, Color, f32, f32)>,
    /// Bowls that burn: the middle of the coals and half across them.
    beds: Vec<(Vec3, f32)>,
}
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BOTH: [f32; 2] = [-1., 1.];
fn gold() -> Color {
    rgb(221, 152, 64)
}
fn iron() -> Color {
    rgb(66, 52, 47)
}
fn teal() -> Color {
    rgb(27, 139, 145)
}
fn warm() -> Color {
    rgb(255, 154, 52)
}
fn cold() -> Color {
    rgb(63, 226, 217)
}

impl Form {
    fn fits_its_room(self) -> bool {
        self >= Form::ShipFrames
    }
}

impl Setting {
    pub(super) fn stands(&self, w: &Warren) -> EngineResult<[f32; 3]> {
        w.chamber_spot(&self.chamber, self.at)
            .map(|(p, _)| p)
            .map_err(bad)
    }
    fn pose(&self, w: &Warren) -> EngineResult<Place> {
        let (p, yaw) = w.chamber_spot(&self.chamber, self.at).map_err(bad)?;
        Ok(Place::new(p[0], p[1], p[2]).with_yaw_deg(yaw + 90. + self.yaw_deg))
    }
    pub(super) fn anvil(&self, w: &Warren) -> Option<EngineResult<Place>> {
        (self.form == Form::Anvil).then(|| self.pose(w))
    }
}

type Batch = Vec<(PreparedMesh, Vec<Place>)>;
type Stops = Vec<(Place, Vec3)>;

/// A surface drawn by a moving material of its own.
#[derive(engine_shelf::Keep)]
pub(super) struct Live {
    pub mesh: PreparedMesh,
    pub at: Place,
    /// Surfaces of one name share the first one's material.
    pub name: &'static str,
    pub material: CustomMaterial,
}

/// Portals belong to a place, independently of the bridges inside it.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntranceStyle {
    #[default]
    Processional,
    /// The same, and the smiths' hidden rooms.
    BelKhaz,
    PyreField,
    Root,
    Sluice,
    Serpent,
    /// Two frames of a wrecked ship, with her name board across them.
    Hull,
    /// Nothing of its own: the monument round the mouth is the entrance.
    Bare,
    /// An open pit: its stone, engines and stair ([`quarry`]).
    Quarry,
    /// Under a living town, by ladders ([`undercroft`]).
    Undercroft,
    /// The dragon's skull of the Frost-Thane.
    Thane,
    /// The ribs and ice fangs of the Sky-Roost.
    Roost,
    /// The drowned academy builds its own water gate.
    Drowned,
    /// A cleft in the rock, and fish in the spring behind it ([`lairs`]).
    Spring,
    /// The first well of Grom-Vash ([`ash_well`]).
    AshWell,
    /// The broken star clock ([`ash_vault`]).
    AshVault,
    /// The hall of the Ironspine Gate is the entrance; rails lead in ([`low_shift`]).
    LowShift,
    /// The burned mill ([`mill_race`]).
    Mill,
    /// The house of the dead who were given bells ([`bellkeeper`]).
    BellHouse,
    /// The ring of stones under the druids' circle ([`star_barrow`]).
    StarBarrow,
    /// The waterworks that gnolls take apart ([`weir_cistern`]).
    WeirCistern,
    /// The great boiler and its engine ([`boiler`]).
    Boiler,
    /// The furnace that breathes, and the coiners' press ([`mint`]).
    Mint,
    /// The engine that stands under water ([`night_shift`]).
    Dynamo,
    /// The shaft where the fen gave way ([`sinkhole`]).
    Sinkhole,
    /// The houses of bog oak ([`barrow_hill`]).
    Barrow,
    /// The harpies’ chalk ([`sea_cliff`]).
    RoostCliff,
    /// The widow’s ravine ([`split_tooth`]).
    Ravine,
    /// The spiders’ caves under the forest ([`silkroot`]).
    Silkroot,
    /// The wolves’ den under the briar ([`briarjaw`]).
    WolfDen,
    /// The old bear under the dead tree ([`greybough`]).
    BearDen,
    /// The beasts' pool under the basalt ([`korrath`]).
    BasaltSump,
    /// The street whose people still keep house ([`vane`]).
    VaneStreet,
    /// The griffins’ ledges ([`griffin_shelf`]).
    GriffinShelf,
    /// The wardens who smoke the dead ([`censer_house`]).
    CenserHouse,
    /// The hulls under the Mist Ferry ([`ferry`]).
    FerrySlip,
    /// Kitchen and cellars of a dead house; its stair is the keep's own ([`household`]).
    Household,
    /// The wards under an abbey; one goes down to them from its crypt ([`wards`]).
    Wards,
    /// The fallen bank ([`croc`]).
    MudSlide,
    /// The fire spiders' cleft ([`ember`]).
    Ember,
    /// Captains under their own ships, turned over (`mariner`).
    Mariner,
    /// A lighthouse under the sand (`sunken_lens`).
    Lighthouse,
    /// The estate's cellars are entered by its ladders.
    Briar,
    /// The Loom-Key opens it from afar ([`veil`]).
    Veil,
    /// A salt mine full of what came off wrecks ([`wreckers`]).
    Wreckers,
    /// A silver mine without silver ([`false_silver`]).
    FalseSilver,
    /// The rope makers' salt cave ([`salt_loom`]).
    SaltLoom,
}

/// A burning bowl in the world: the middle of its coals and half across them.
pub(super) type Bed = (Vec3, f32);

/// What a dungeon's own module built beyond what stands still.
#[derive(Default)]
pub(super) struct Art {
    pub rotors: Vec<super::tide::Wheel>,
    pub live: Vec<Live>,
    /// The same, seen only until the local character has done a quest.
    pub until: Vec<(Live, &'static str)>,
    /// What flies at its falls of lava.
    pub drops: Vec<super::embers::Embers>,
    /// Water that falls: into its pools, or onto a wheel.
    pub falls: Vec<engine_waterfalls::Waterfall>,
    /// Water that stands or runs in troughs, beside the pools of its file.
    pub waters: Vec<StillWater>,
    /// Its fires.
    pub beds: Vec<Bed>,
    /// Its flames of a colour of their own: no coals, no smoke, no sound.
    pub pale: Vec<(Bed, [u8; 3])>,
}

/// The rooms of the dungeons that lay out their stone whole, in modules of
/// their own: what stands still goes into `batches`.
pub(super) fn built(
    style: EntranceStyle,
    w: &Warren,
    land: &dyn Fn(f32, f32) -> f32,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<Art> {
    let mut art = Art::default();
    match style {
        EntranceStyle::Serpent => art = fang::prepare(w, batches, lamps, solids)?,
        EntranceStyle::Drowned => {
            let made = conclave::prepare(w, land, batches, lamps, solids)?;
            art.live = made.live;
            art.rotors = made.wheels;
        }
        EntranceStyle::Briar => art.live = briar::prepare(w, batches, lamps, solids)?,
        EntranceStyle::Thane => art.beds = thane::prepare(w, batches, lamps, solids)?,
        EntranceStyle::Roost => art.beds = roost::prepare(w, batches, lamps, solids)?,
        EntranceStyle::Spring => {
            art = water_sellers::prepare(works::Works::new(w, "travertine_floor", 3., batches, lamps, solids))?;
            art.rotors = lairs::schools(w)?;
        }
        // (The quarry and the undercroft are laid out in [`prepare`].)
        EntranceStyle::Quarry | EntranceStyle::Undercroft => {}
        EntranceStyle::AshWell => art = ash_well::prepare(works::Works::new(w, "well_bands", 6., batches, lamps, solids))?,
        EntranceStyle::Boiler => art = boiler::prepare(works::Works::new(w, "basalt_face", 3.6, batches, lamps, solids))?,
        EntranceStyle::Mint => art = mint::prepare(works::Works::new(w, "rubble", 3., batches, lamps, solids))?,
        EntranceStyle::Dynamo => art = night_shift::prepare(works::Works::new(w, "mossy_flags", 3., batches, lamps, solids))?,
        EntranceStyle::Sinkhole => art = sinkhole::prepare(works::Works::new(w, "sink_mudstone", 3., batches, lamps, solids))?,
        EntranceStyle::AshVault => art = ash_vault::prepare(works::Works::new(w, "red_sandstone", 3., batches, lamps, solids))?,
        EntranceStyle::LowShift => art = low_shift::prepare(works::Works::new(w, "basalt_face", 3.6, batches, lamps, solids))?,
        EntranceStyle::Mill => {
            art = mill_race::prepare(works::Works::new(w, "mill_cobble", 3., batches, lamps, solids), land)?
        }
        EntranceStyle::StarBarrow => art = star_barrow::prepare(works::Works::new(w, "granite", 5., batches, lamps, solids))?,
        EntranceStyle::WeirCistern => art = weir_cistern::prepare(works::Works::new(w, "concord_face", 3., batches, lamps, solids))?,
        EntranceStyle::BellHouse => art = bellkeeper::prepare(works::Works::new(w, "ashlar", 3., batches, lamps, solids))?,
        EntranceStyle::Barrow => art = barrow_hill::prepare(works::Works::new(w, "bog_logs", 4., batches, lamps, solids))?,
        EntranceStyle::RoostCliff => art = sea_cliff::prepare(works::Works::new(w, "flint_chalk", 5., batches, lamps, solids))?,
        EntranceStyle::Ravine => art = split_tooth::prepare(works::Works::new(w, "granite", 4., batches, lamps, solids), land)?,
        EntranceStyle::Silkroot => art = silkroot::prepare(works::Works::new(w, "bedded_limestone", 4., batches, lamps, solids))?,
        EntranceStyle::WolfDen => art = briarjaw::prepare(works::Works::new(w, "earth_wall", 4., batches, lamps, solids))?,
        EntranceStyle::BearDen => art = greybough::prepare(works::Works::new(w, "earth_wall", 4., batches, lamps, solids), land)?,
        EntranceStyle::BasaltSump => art = korrath::prepare(works::Works::new(w, "basalt_face", 3.6, batches, lamps, solids), land)?,
        EntranceStyle::Root => art = root_maw::prepare(works::Works::new(w, "marsh_daub", 2.6, batches, lamps, solids))?,
        EntranceStyle::VaneStreet => art = vane::prepare(works::Works::new(w, "marsh_daub", 2.6, batches, lamps, solids))?,
        EntranceStyle::GriffinShelf => art = griffin_shelf::prepare(works::Works::new(w, "lichen_crag", 5., batches, lamps, solids), land)?,
        EntranceStyle::CenserHouse => art = censer_house::prepare(works::Works::new(w, "concord_face", 1.5, batches, lamps, solids))?,
        EntranceStyle::FerrySlip => art = ferry::prepare(works::Works::new(w, "ferry_hull", 4., batches, lamps, solids))?,
        EntranceStyle::Household => art = household::prepare(works::Works::new(w, "ashlar", 3., batches, lamps, solids))?,
        EntranceStyle::Wards => art = wards::prepare(works::Works::new(w, "ashlar", 3., batches, lamps, solids))?,
        EntranceStyle::Wreckers => art = wreckers::prepare(works::Works::new(w, "salt_wall", 4., batches, lamps, solids))?,
        EntranceStyle::BelKhaz => art = bel_khaz::prepare(works::Works::new(w, "forge_basalt", 4., batches, lamps, solids))?,
        EntranceStyle::PyreField => art = pyre_field::prepare(works::Works::new(w, "scorched_plaster", 3., batches, lamps, solids))?,
        EntranceStyle::FalseSilver => art = false_silver::prepare(works::Works::new(w, "false_silver", 4., batches, lamps, solids))?,
        EntranceStyle::SaltLoom => art = salt_loom::prepare(works::Works::new(w, "salt_wall", 5., batches, lamps, solids))?,
        EntranceStyle::Veil => art = veil::prepare(w, batches, lamps, solids)?,
        EntranceStyle::MudSlide => art = croc::prepare(works::Works::new(w, "pudding_stone", 3., batches, lamps, solids))?,
        EntranceStyle::Ember => art = ember::prepare(works::Works::new(w, ember::STONE, 3., batches, lamps, solids))?,
        EntranceStyle::Lighthouse => art = sunken_lens::prepare(works::Works::new(w, "ember_sandstone", 4., batches, lamps, solids))?,
        EntranceStyle::Mariner => art = mariner::prepare(works::Works::new(w, "flint_chalk", 3., batches, lamps, solids))?,
        EntranceStyle::Sluice if w.id() == super::underways::ID => {
            art = cooper_den::prepare(works::Works::new(w, "sewer_brick", 3., batches, lamps, solids))?
        }
        EntranceStyle::Sluice if w.id() == harbour::ID => {
            art = harbour::prepare(works::Works::new(w, "sewer_brick", 3., batches, lamps, solids))?
        }
        EntranceStyle::Processional if w.id() == hollow_sun::ID => {
            art = hollow_sun::prepare(works::Works::new(w, "sun_wall", 4., batches, lamps, solids))?
        }
        EntranceStyle::Bare if w.id() == dig::ID => art = dig::prepare(works::Works::new(w, "concord_face", 3., batches, lamps, solids))?,
        EntranceStyle::Processional
        | EntranceStyle::Sluice
        | EntranceStyle::Hull
        | EntranceStyle::Bare => {}
    }
    Ok(art)
}

/// Build the place's castings. Returns the bowls of cold blue fire among them.
pub(super) fn prepare(
    w: &Warren,
    looks: &super::DungeonLooks,
    land: &dyn Fn(f32, f32) -> f32,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<Vec<Bed>> {
    let mut groups = BTreeMap::<Form, Vec<Place>>::new();
    let mut cold = vec![];
    use solvane_areas::dungeon::SpanKind;
    for span in &w.file().crossings {
        match span.kind {
            SpanKind::HollowRoot => roots::crossing(span, batches, lamps, solids)?,
            SpanKind::Gallery => super::underways::gallery::build(span, batches, solids)?,
            SpanKind::Shelf => super::underways::gallery::shelf(span, batches, solids)?,
            SpanKind::Arch if w.realm().is_some() => veil::bridge(w, span, batches, solids)?,
            SpanKind::Arch => undercroft::bridge(w, span, batches, lamps, solids)?,
            SpanKind::Hung => towers::walk(w, span, batches, lamps, solids)?,
            SpanKind::Jetty => jetty::crossing(w, span, batches, lamps, solids)?,
            SpanKind::Brig | SpanKind::Gantry => dock::crossing(w, span, batches, lamps, solids)?,
        }
    }
    for s in &looks.landmarks {
        if s.form >= Form::Loculi {
            graves::build(w, s, batches, lamps, solids)?;
            continue;
        }
        if s.form >= Form::PeatRoof {
            drowned::build(w, s, batches, lamps, solids)?;
            continue;
        }
        if s.form >= Form::Burrow {
            lairs::build(w, s, batches, lamps, solids)?;
            continue;
        }
        if s.form >= Form::SpireHall {
            spire::build(w, s, batches, lamps, solids)?;
            continue;
        }
        if s.form == Form::Reef {
            reef::build(w, s, batches, lamps, solids)?;
            continue;
        }
        if s.form.fits_its_room() {
            ship::build(w, s, batches, lamps, solids)?;
            continue;
        }
        groups.entry(s.form).or_default().push(s.pose(w)?);
    }
    match looks.entrance_style {
        EntranceStyle::Quarry => quarry::prepare(w, land, batches, lamps, solids)?,
        EntranceStyle::Undercroft => undercroft::prepare(w, batches, lamps, solids, &mut cold)?,
        _ => {}
    }
    for (i, m) in w.mouths().enumerate() {
        let at = Vec3::from_array(m.at);
        let form = match looks.entrance_style {
            EntranceStyle::Serpent
            | EntranceStyle::Drowned
            | EntranceStyle::Briar
            | EntranceStyle::Quarry
            | EntranceStyle::Undercroft
            | EntranceStyle::Thane
            | EntranceStyle::Roost
            | EntranceStyle::Spring
            | EntranceStyle::AshWell
            | EntranceStyle::AshVault
            | EntranceStyle::LowShift
            | EntranceStyle::Mill
            | EntranceStyle::BellHouse
            | EntranceStyle::StarBarrow
            | EntranceStyle::WeirCistern
            | EntranceStyle::Boiler
            | EntranceStyle::Mint
            | EntranceStyle::Dynamo
            | EntranceStyle::Sinkhole
            | EntranceStyle::Barrow
            | EntranceStyle::RoostCliff
            | EntranceStyle::Ravine
            | EntranceStyle::Silkroot
            | EntranceStyle::WolfDen
            | EntranceStyle::BearDen
            | EntranceStyle::BasaltSump
            | EntranceStyle::VaneStreet
            | EntranceStyle::GriffinShelf
            | EntranceStyle::CenserHouse
            | EntranceStyle::FerrySlip
            | EntranceStyle::Household
            | EntranceStyle::Wards
            | EntranceStyle::MudSlide
            | EntranceStyle::Ember
            | EntranceStyle::Mariner
            | EntranceStyle::Lighthouse
            | EntranceStyle::Veil
            | EntranceStyle::Wreckers
            | EntranceStyle::FalseSilver
            | EntranceStyle::SaltLoom
            | EntranceStyle::PyreField
            | EntranceStyle::Bare => continue,
            EntranceStyle::Hull => Form::HullArch,
            EntranceStyle::Root => Form::RootArch,
            EntranceStyle::Sluice => Form::SluiceArch,
            EntranceStyle::Processional | EntranceStyle::BelKhaz if i == 0 => Form::Sunrise,
            EntranceStyle::Processional | EntranceStyle::BelKhaz => Form::Watch,
        };
        groups.entry(form).or_default().push(
            Place::new(at.x, at.y, at.z)
                .with_yaw_deg(m.yaw() + if form == Form::RootArch { 90. } else { 180. }),
        );
    }
    // A long, straight level approach earns a procession of ribs. Cut off
    // both ends before reaching the chamber floors.
    for p in &w.file().pieces {
        let PieceKind::Tunnel {
            points,
            width_m,
            height_m,
            ..
        } = &p.kind
        else {
            continue;
        };
        if *width_m < 12. || *height_m < 10. || points.len() < 4 {
            continue;
        }
        // The first and last spans run from a chamber's centre to
        // its lip. Arches there would cut through the room's fittings.
        for pair in points[1..points.len() - 1].windows(2) {
            let [a, b] = [pair[0], pair[1]].map(Vec3::from_array);
            let d = b - a;
            if d.length() < 32. || d.y.abs() > 0.01 {
                continue;
            }
            for j in 1..=3 {
                let v = a + d * (j as f32 * 0.25);
                groups
                    .entry(Form::Arcade)
                    .or_default()
                    .push(Place::new(v.x, v.y, v.z).with_yaw_deg(flat::yaw_of(d)));
            }
        }
    }
    for (form, places) in groups {
        Casting::make(form)?.publish(places, batches, lamps, solids)?;
    }
    Ok(cold)
}

/// A mesh made in the world's metres, for a place at `at`. Give it its picture afterwards.
fn made_round(m: &Mesh, at: Vec3) -> EngineResult<Mesh> {
    let mut moved = Mesh::new();
    moved.append_translated(m, -at)?;
    Ok(moved)
}

impl Casting {
    /// Stop walkers at the box round everything in `part` (laid square to
    /// the casting's axes).
    fn solid(&mut self, part: &Mesh) {
        if let Some((lo, hi)) = part.bounds() {
            self.stops.push(((lo + hi) * 0.5, (hi - lo) * 0.5));
        }
    }
    /// The same casting for a place that stands at `at`, where it was made in the world's own
    /// metres. How far a thing is drawn is measured from its place: see `stops::near_its_place`.
    fn made_round(mut self, at: Vec3) -> EngineResult<Self> {
        for m in [&mut self.stone, &mut self.bronze, &mut self.enamel, &mut self.cloth, &mut self.lens, &mut self.light] {
            *m = made_round(m, at)?;
        }
        self.stops.iter_mut().for_each(|(v, _)| *v -= at);
        self.turned.iter_mut().for_each(|(p, _)| p.position -= at);
        self.lamps.iter_mut().for_each(|l| l.0 -= at);
        self.beds.iter_mut().for_each(|b| b.0 -= at);
        Ok(self)
    }
    fn make(form: Form) -> EngineResult<Self> {
        let mut m = Self::default();
        match form {
            Form::Sunrise | Form::Watch | Form::Arcade => m.gate(form)?,
            Form::Eclipse => m.orrery(1.)?,
            Form::Dial => m.orrery(0.52)?,
            Form::WaterClock => m.water_clock()?,
            Form::Rail => m.rail()?,
            Form::Forge => m.balance()?,
            Form::RootArch | Form::Conks | Form::Tangle => m.grove(form)?,
            Form::SluiceArch | Form::CountHouse | Form::Aqueduct => m.quays(form)?,
            Form::HullArch => m.hull_arch()?,
            Form::Turntable => m.turntable()?,
            Form::Regulator => m.regulator()?,
            Form::FurnaceOne => m.furnace(1)?,
            Form::FurnaceTwo => m.furnace(2)?,
            Form::FurnaceThree => m.furnace(3)?,
            Form::FurnaceFour => m.furnace(4)?,
            Form::Anvil => m.anvil()?,
            Form::Stall => m.broken()?,
            Form::Prism | Form::Pool => m.crystals(form == Form::Pool)?,
            Form::Fangs | Form::Rift => m.fangs(form == Form::Rift)?,
            Form::Mirrors => m.mirrors()?,
            Form::Standards | Form::HighSeat => m.standard(form == Form::HighSeat)?,
            Form::Spines | Form::Hoard => m.spines(form == Form::Hoard)?,
            Form::ShipFrames
            | Form::ShipGuns
            | Form::ShipBow
            | Form::ShipMast
            | Form::ShipKeel
            | Form::ShipSlings
            | Form::ShipWindows
            | Form::StarPool
            | Form::BathRing
            | Form::BathBenches
            | Form::ShipCharts
            | Form::Reef
            | Form::SpireHall
            | Form::SpireStorey
            | Form::SpireHanging
            | Form::SpireShaft
            | Form::SpireRound
            | Form::SpireCut
            | Form::Burrow
            | Form::Brood
            | Form::OldSkin
            | Form::SandWell
            | Form::Flowstone
            | Form::SpringRim
            | Form::RimPools
            | Form::SevenRiders
            | Form::Awnings
            | Form::PeatRoof
            | Form::HouseFronts
            | Form::LaneBridges
            | Form::SunkenChapel
            | Form::BogOaks
            | Form::TrollIsle
            | Form::FenEye
            | Form::Loculi
            | Form::BurntFloor
            | Form::LampBearers
            | Form::StandingStones
            | Form::SapBasin
            | Form::Shoring
            | Form::ToppledColumns
            | Form::SeaGateMosaic => return Err(bad(format!("{form:?} needs a room to fit"))),
        }
        Ok(m)
    }
    fn publish(
        mut self,
        places: Vec<Place>,
        batches: &mut Batch,
        lamps: &mut Vec<Lamp>,
        solids: &mut Stops,
    ) -> EngineResult<()> {
        for p in &places {
            let world = |a| p.to_matrix().transform_point3(a);
            for (v, half) in &self.stops {
                let mut at = *p;
                at.position = world(*v);
                solids.push((at, *half));
            }
            for (local, half) in &self.turned {
                let mut at = *p;
                at.position = world(local.position);
                at.yaw_degrees += local.yaw_degrees;
                at.pitch_degrees = local.pitch_degrees;
                at.roll_degrees = local.roll_degrees;
                solids.push((at, *half));
            }
            for &(v, c, power, r) in &self.lamps {
                lamps.push(Lamp::point(world(v), c, power, r));
            }
        }
        if self.stone.face_count() > 0 && self.stone.material_maps().is_none() {
            texgen::layer(MedievalLayer::Blockwork).apply_triplanar(&mut self.stone)?;
        }
        // The maps are pale, so that each part keeps the colour it was given.
        if self.bronze.face_count() > 0 && self.bronze.material_maps().is_none() {
            finish::bronze()?.apply_triplanar(&mut self.bronze)?;
            self.bronze.set_surface_material(SurfaceMaterial {
                metallic: 0.66,
                roughness: 0.52,
                ..Default::default()
            });
        }
        if self.enamel.face_count() > 0 && self.enamel.material_maps().is_none() {
            finish::carved()?.apply_triplanar(&mut self.enamel)?;
        }
        if self.cloth.face_count() > 0 {
            finish::cloth()?.apply_triplanar(&mut self.cloth)?;
        }
        self.lens.set_surface_material(SurfaceMaterial {
            metallic: 0.96,
            roughness: 0.58,
            ..Default::default()
        });
        self.light.set_surface_material(glow(1.34));
        for mesh in [
            self.stone,
            self.bronze,
            self.enamel,
            self.cloth,
            self.light,
            self.lens,
        ] {
            if mesh.face_count() > 0 {
                batches.push((mesh.prepare(), places.clone()));
            }
        }
        #[cfg(test)]
        crate::flicker::placed_all(&places);
        Ok(())
    }

    fn pier(&mut self, p: Vec3, h: f32, r: f32) -> EngineResult<()> {
        self.stops
            .push((p + Y * h * 0.5, Vec3::new(r * 0.82, h * 0.5, r * 0.82)));
        // A square plinth, a moulded base, a fluted shaft that swells a little
        // and a moulded head, held by bronze collars.
        let grey = rgb(119, 118, 116);
        // The plinth's foot goes into the floor, which is never quite level.
        let (sunk, head) = (h * -0.15, h * 0.09);
        self.stone.add_box(
            p + Y * (sunk + head) * 0.5,
            Vec3::new(r * 1.6, head - sunk, r * 1.6),
            grey,
        )?;
        let flute = r * 0.055;
        turned(
            &mut self.stone,
            p,
            [
                (h * 0.088, r * 0.76, 0.),
                (h * 0.11, r * 0.82, 0.),
                (h * 0.135, r * 0.8, 0.),
                (h * 0.15, r * 0.7, 0.),
                (h * 0.18, r * 0.69, 0.),
                (h * 0.2, r * 0.75, 0.),
                (h * 0.225, r * 0.73, 0.),
                (h * 0.24, r * 0.655, 0.),
                (h * 0.26, r * 0.65, flute),
                (h * 0.52, r * 0.645, flute),
                (h * 0.8, r * 0.57, flute),
                (h * 0.82, r * 0.565, 0.),
                (h * 0.85, r * 0.6, 0.),
                (h * 0.88, r * 0.63, 0.),
                (h * 0.93, r * 0.79, 0.),
                (h * 0.945, r * 0.8, 0.),
            ],
            24,
            grey,
        )?;
        self.stone.add_box(
            p + Y * h * 0.97,
            Vec3::new(r * 1.62, h * 0.06, r * 1.62),
            grey,
        )?;
        for (t, out) in [(0.25, 0.655), (0.81, 0.568)] {
            hoop(
                &mut self.bronze,
                p + Y * (t * h),
                X,
                Z,
                r * out,
                r * 0.13,
                gold(),
            )?;
        }
        // Bosses on the lower collar, the way straps are pinned.
        for i in 0..8 {
            let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.) * r * 0.72;
            boss(
                &mut self.bronze,
                p + Vec3::new(d.x, h * 0.25, d.y),
                r * 0.07,
                gold(),
            )?;
        }
        Ok(())
    }

    fn gate(&mut self, form: Form) -> EngineResult<()> {
        let inside = form == Form::Arcade;
        let r = if inside { 5.35 } else { 3.65 };
        let h = if inside { 5.35 } else { 3.15 };
        let tint = if form == Form::Watch { cold() } else { warm() };
        for k in BOTH {
            let v = X * (r * k);
            self.pier(v, h, 0.95)?;
            self.crystal(v + Z * 0.84 + Y * 1.52, 0.54, tint)?;
            if inside {
                continue;
            }
            let end = X * k * 6.9;
            self.pier(end, 3.8, 1.24)?;
            let orb = end + Y * 4.62;
            hoop(&mut self.bronze, orb, X, Y, 0.81, 0.074, gold())?;
            hoop(&mut self.bronze, orb, X, Z, 0.98, 0.067, gold())?;
            hoop(
                &mut self.bronze,
                orb,
                (X + Z * k).normalize(),
                Y,
                0.86,
                0.042,
                iron(),
            )?;
            jewel(&mut self.light, orb, 0.21, tint)?;
            self.banner(
                end + Y * 3.48 + Z,
                1.,
                0.86,
                if form == Form::Watch {
                    teal()
                } else {
                    rgb(114, 41, 26)
                },
            )?;
        }
        for i in 0..25 {
            let a = (i as f32 + 0.5) * PI / 25.;
            let d = X * a.cos() + Y * a.sin();
            let tangent = X * a.sin() - Y * a.cos();
            let p = Y * h + d * r;
            // The pale voussoirs stand 2 cm proud: neighbours overlap at
            // the joint, and two colours in one plane would flicker.
            let (col, depth) = if i % 3 == 0 {
                (rgb(144, 134, 119), 0.7)
            } else {
                (rgb(109, 108, 110), 0.68)
            };
            add_turned_box(
                &mut self.stone,
                p,
                [tangent, d, Z],
                Vec3::new(r * 0.061, 0.47, depth),
                col,
            )?;
            // Copper edging follows both faces of the voussoirs.
            for k in BOTH {
                let edge = p + Z * (k * 0.696) - d * 0.27;
                // Ends short of the stone's joints, so their caps stand clear.
                beam(
                    &mut self.bronze,
                    edge - tangent * (r * 0.055),
                    edge + tangent * (r * 0.055),
                    0.065,
                    gold(),
                )?;
                boss(&mut self.bronze, p + Z * (k * 0.69), 0.085, gold())?;
            }
            if i % 4 == 0 {
                add_turned_box(
                    &mut self.bronze,
                    p,
                    [tangent, d, Z],
                    Vec3::new(0.15, 0.54, 0.73),
                    gold(),
                )?;
                jewel(&mut self.light, p + Z * 0.74, 0.095, tint)?;
            }
            if !inside && (3..22).contains(&i) && (i % 2 == 0 || form == Form::Sunrise) {
                let apex = p + d * if i % 2 == 0 { 1.76 } else { 1.08 };
                rib(
                    &mut self.bronze,
                    [(p + d * 0.34, 0.20), (apex, 0.015)],
                    gold(),
                )?;
            }
            let point = |i: usize| {
                let a = i as f32 * PI / 25.;
                Y * h + (X * a.cos() + Y * a.sin()) * (r - 0.44)
            };
            beam(&mut self.bronze, point(i), point(i + 1), 0.17, gold())?;
        }
        self.lamps.push((Y * 3. + Z * 2., tint, 3.8, 10.));
        Ok(())
    }
}
fn jewel(m: &mut Mesh, p: Vec3, r: f32, color: Color) -> EngineResult<()> {
    rib(m, [(p - Y * r, 0.01), (p, r), (p + Y * r, 0.01)], color)
}

#[cfg(test)]
mod tests;
