//! Settlement architecture shared by every continent. In map.json a named
//! town palette can be reused by places and districts, e.g.
//! `"town_palettes":[{"id":"harbour","paints":[[25,80,95]],"arcades":0.5}]`
//! and `"culture":"coastal","palette":"harbour"`. Folk and music still
//! use the base culture. Only the supplied details replace its defaults.

use super::{dist, Place, Quarter, WorldMap};
use crate::AreaError;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TownCulture {
    Human,
    Halfling,
    Coastal,
    Frontier,
    Dwarf,
    Elf,
    Sylvan,
    OrcFortress,
}

/// Local building practices can cross cultural boundaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum LocalWork {
    Forestry,
    Coaching,
    Market,
    Orchard,
    Vigil,
    HotSprings,
    Hearth,
    RainGarden,
    Shipwrights,
    Ferry,
    HopFarm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Outpost {
    Survey,
    FireWatch,
    /// The camps of the war fronts (fronts.json), by who built them.
    BloodFangWarCamp,
    IronTuskWarCamp,
    YeomanryWarCamp,
    BanditWarCamp,
    DawnwardenWarCamp,
    OssuaryWarCamp,
    VanguardWarCamp,
    FangWarCamp,
    ThaneWarCamp,
    BroodWarCamp,
}

impl Outpost {
    /// Whether it is a camp of a war front.
    pub fn at_war(self) -> bool {
        !matches!(self, Outpost::Survey | Outpost::FireWatch)
    }

    /// The nearest camp of `places` that `own`, built this way, fights.
    pub fn foe_of<'a>(self, own: &Place, places: &'a [Place]) -> Option<&'a Place> {
        (places.iter())
            .filter(|p| p.outpost.is_some_and(|o| o != self && o.at_war()))
            .min_by(|a, b| dist(a.at, own.at).total_cmp(&dist(b.at, own.at)))
    }
}

/// The construction of ordinary buildings. Independent of road layout,
/// inhabitants and dyes. A quarter can keep its own style in a host city.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum StreetStyle {
    Local,
    Timber,
    Quay,
    Crystal,
    Arbor,
    StoneHall,
    Eclipse,
    Longhouse,
    Terrace,
    Still,
    WarTent,
}

/// Independent parts of an ordinary street. Presets live here so the planner
/// and renderer cannot disagree about the roof supporting a given entrance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum RoofCraft {
    #[serde(skip)]
    Original,
    Gable,
    Ribbed,
    Hide,
    Fortress,
    Stepped,
    Fire,
    Eclipse,
    Copper,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Entrance {
    Wall,
    Hide,
    Arcade,
    Workshop,
}

/// Wall construction independent of the street colour and the outer frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum WallFabric {
    Rubble,
    Ashlar,
    Timber,
    Plaster,
    TimberOnStone,
    PlasterOnStone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Construction {
    pub street: StreetStyle,
    pub supports: StreetStyle,
    pub walls: Option<WallFabric>,
    pub roof: RoofCraft,
    pub entrance: Entrance,
}

impl From<StreetStyle> for Construction {
    fn from(street: StreetStyle) -> Self {
        use StreetStyle::*;
        let (roof, entrance) = match street {
            Local | Crystal | Arbor => (RoofCraft::Original, Entrance::Wall),
            Timber | Quay => (RoofCraft::Gable, Entrance::Wall),
            Longhouse => (RoofCraft::Ribbed, Entrance::Wall),
            WarTent => (RoofCraft::Fortress, Entrance::Hide),
            Still => (RoofCraft::Copper, Entrance::Workshop),
            Terrace => (RoofCraft::Fire, Entrance::Arcade),
            Eclipse => (RoofCraft::Eclipse, Entrance::Wall),
            StoneHall => (RoofCraft::Stepped, Entrance::Wall),
        };
        Self {
            street,
            supports: street,
            walls: None,
            roof,
            entrance,
        }
    }
}

impl Construction {
    fn resolve(street: StreetStyle, palette: Option<&TownPalette>) -> Result<Self, String> {
        let mut kit = Self::from(street);
        let Some(p) = palette else { return Ok(kit) };
        let custom =
            p.roof.is_some() || p.entrance.is_some() || p.walls.is_some() || p.supports.is_some();
        if custom && kit.roof == RoofCraft::Original {
            return Err(format!(
                "needs a framed street style for palette '{}'",
                p.id
            ));
        }
        kit.supports = p.supports.unwrap_or(kit.supports);
        kit.walls = p.walls;
        kit.roof = p.roof.unwrap_or(kit.roof);
        kit.entrance = p.entrance.unwrap_or(kit.entrance);
        // A still feeds the shop through one continuous copper pipe.
        if (kit.roof == RoofCraft::Copper) != (kit.entrance == Entrance::Workshop) {
            return Err(format!(
                "palette '{}' must pair a copper roof with a workshop entrance",
                p.id
            ));
        }
        Ok(kit)
    }
}

/// A named set of overrides for the Engine's built-in architectural styles.
#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct TownPalette {
    pub supports: Option<StreetStyle>,
    pub walls: Option<WallFabric>,
    pub roof: Option<RoofCraft>,
    pub entrance: Option<Entrance>,
    id: String,
    #[serde(default)]
    pub stones: Vec<[u8; 3]>,
    #[serde(default)]
    pub paints: Vec<[u8; 3]>,
    #[serde(default)]
    pub washes: Vec<[u8; 3]>,
    #[serde(default)]
    pub timbers: Vec<[u8; 3]>,
    pub copper_roofs: Option<f64>,
    pub arcades: Option<f64>,
    pub balconies: Option<f64>,
    pub spires: Option<f64>,
    pub pointed: Option<bool>,
    pub ashlar: Option<bool>,
    pub crested: Option<bool>,
    /// Tall door steps run along the house fronts to a landing at the door,
    /// not out into the street (Engine's `Culture::wall_stairs`).
    pub wall_stairs: Option<bool>,
}

/// Mutate only via WorldMap::town_recipe.
#[derive(Debug)]
pub struct Architecture<'a> {
    base: TownCulture,
    construction: Construction,
    palette: Option<&'a TownPalette>,
}

impl Architecture<'_> {
    pub fn base(&self) -> TownCulture {
        self.base
    }

    pub fn street(&self) -> StreetStyle {
        self.construction.street
    }

    pub fn construction(&self) -> Construction {
        self.construction
    }

    pub fn palette(&self) -> Option<&TownPalette> {
        self.palette
    }
}

#[derive(Debug)]
pub struct TownRecipe<'a> {
    pub size: f64,
    pub coiled: bool,
    pub farmland: bool,
    pub style: Architecture<'a>,
    pub quarters: Vec<(&'a Quarter, Architecture<'a>)>,
}

impl WorldMap {
    /// Reject a bad palette even when unused.
    pub(super) fn check_towns(&self) -> Result<(), AreaError> {
        let mut ids = std::collections::BTreeSet::new();
        for p in &self.town_palettes {
            if p.id.trim().is_empty() || !ids.insert(&p.id) {
                return Err(AreaError(format!(
                    "empty or repeated town palette '{}'",
                    p.id
                )));
            }
            if p.supports
                .is_some_and(|s| Construction::from(s).roof == RoofCraft::Original)
            {
                return Err(AreaError(format!(
                    "town palette '{}' needs framed supports",
                    p.id
                )));
            }
            for (field, chance) in [
                ("copper_roofs", p.copper_roofs),
                ("arcades", p.arcades),
                ("balconies", p.balconies),
                ("spires", p.spires),
            ] {
                if chance.is_some_and(|x| !(0.0..=1.0).contains(&x)) {
                    return Err(AreaError(format!(
                        "town palette '{}' needs {field} in 0..1",
                        p.id
                    )));
                }
            }
        }
        for place in &self.places {
            let recipe = self.town_recipe(place)?;
            if place.local_work.is_some() && recipe.is_none() {
                return Err(AreaError(format!(
                    "{}: local_work requires a town plan",
                    place.id
                )));
            }
            if place.outpost.is_some()
                && (recipe.is_some()
                    || !matches!(place.kind.as_str(), "settlement" | "landmark" | "camp")
                    || place.culture.as_deref() == Some("ruin")
                    || place.in_map.is_some()
                    || place.ground != "pad"
                    || place.footprint_m.unwrap_or_default() < 20.)
            {
                return Err(AreaError(format!(
                    "{}: outpost requires its own 20 m pad",
                    place.id
                )));
            }
            if place.coiled
                && !recipe.as_ref().is_some_and(|t| {
                    t.quarters.is_empty()
                        && t.style.street() == StreetStyle::Terrace
                        && !t.farmland
                        && place.wall.is_none()
                        && place.harbour.is_none()
                        && place.hold.is_none()
                        && place.local_work.is_none()
                        && place.street_courts == 0
                        && place.cross_lanes == 0
                })
            {
                return Err(AreaError(format!(
                    "{}: coiled streets need an open terrace town with no other layout",
                    place.id
                )));
            }
            if (place.street_courts > 0 || place.cross_lanes > 0)
                && !recipe.is_some_and(|t| {
                    t.quarters.is_empty()
                        && matches!(
                            t.style.street(),
                            StreetStyle::Still | StreetStyle::WarTent | StreetStyle::Terrace
                        )
                })
            {
                return Err(AreaError(format!(
                    "{}: street_courts and cross_lanes require a single workshop, fortress or terrace style",
                    place.id
                )));
            }
        }
        Ok(())
    }

    /// The one decision for town planning and map validation. A typo cannot
    /// turn a town into a camp, or silently remove one of its quarters.
    pub fn town_recipe<'a>(&'a self, p: &'a Place) -> Result<Option<TownRecipe<'a>>, AreaError> {
        if p.kind != "settlement" || p.in_map.is_some() {
            return Ok(None);
        }
        let base = p.culture.as_deref().unwrap_or_default();
        if matches!(base, "orc_camp" | "camp" | "ruin") {
            if p.palette.is_some() || p.street_style.is_some() || !p.districts.is_empty() {
                return Err(AreaError(format!(
                    "{}: {base} cannot have town architecture",
                    p.id
                )));
            }
            return Ok(None);
        }
        let size = match p.size.as_deref() {
            Some("waystation") => 0.0,
            Some("hamlet") => 1.0,
            Some("village") => 2.0,
            Some("town") => 3.0,
            Some("capital") => 4.0,
            other => return Err(AreaError(format!("{}: invalid town size {other:?}", p.id))),
        };
        let resolve =
            |name: &str, palette: Option<&str>, street: Option<StreetStyle>, part: &str| {
                let from = serde::de::value::StrDeserializer::<serde::de::value::Error>::new(name);
                let base = TownCulture::deserialize(from)
                    .map_err(|_| AreaError(format!("{}: unknown {part} culture '{name}'", p.id)))?;
                let palette = palette
                    .map(|id| {
                        self.town_palettes
                            .iter()
                            .find(|p| p.id == id)
                            .ok_or_else(|| {
                                AreaError(format!("{}: unknown {part} palette '{id}'", p.id))
                            })
                    })
                    .transpose()?;
                let street = street.unwrap_or(match base {
                    TownCulture::Elf => StreetStyle::Crystal,
                    TownCulture::Sylvan => StreetStyle::Arbor,
                    TownCulture::Dwarf => StreetStyle::StoneHall,
                    TownCulture::OrcFortress => StreetStyle::WarTent,
                    _ => StreetStyle::Local,
                });
                let construction = Construction::resolve(street, palette)
                    .map_err(|why| AreaError(format!("{}: {part} {why}", p.id)))?;
                Ok::<_, AreaError>(Architecture {
                    base,
                    construction,
                    palette,
                })
            };
        let canopy = p.canopy.as_ref().map(|site| match site.style {
            crate::continent::canopy::Style::Crystal => StreetStyle::Crystal,
            crate::continent::canopy::Style::Arbor => StreetStyle::Arbor,
        });
        if canopy.is_some() && p.street_style.is_some() && canopy != p.street_style {
            return Err(AreaError(format!(
                "{}: conflicting canopy and street styles",
                p.id
            )));
        }
        let style = resolve(
            base,
            p.palette.as_deref(),
            canopy.or(p.street_style),
            "town",
        )?;
        let mut quarters = Vec::with_capacity(p.districts.len());
        for q in &p.districts {
            quarters.push((
                q,
                resolve(&q.culture, q.palette.as_deref(), q.street_style, "quarter")?,
            ));
        }
        Ok(Some(TownRecipe {
            size,
            coiled: p.coiled,
            farmland: p.farmland.unwrap_or(true),
            style,
            quarters,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> WorldMap {
        serde_json::from_str(include_str!("../../tests/fixtures/town_palette.json")).unwrap()
    }

    #[test]
    fn construction_can_mix_traditions_without_splitting_a_workshop() {
        let mut map = sample();
        map.places[0].street_style = Some(StreetStyle::Quay);
        map.town_palettes[0] = serde_json::from_value(json!({
            "id":"quay", "roof":"hide", "entrance":"arcade", "walls":"timber_on_stone", "supports":"war_tent"
        }))
        .unwrap();
        let town = map.town_recipe(&map.places[0]).unwrap().unwrap();
        for (area, street) in [
            (&town.style, StreetStyle::Quay),
            (&town.quarters[0].1, StreetStyle::StoneHall),
        ] {
            assert_eq!(
                area.construction(),
                Construction {
                    street,
                    supports: StreetStyle::WarTent,
                    walls: Some(WallFabric::TimberOnStone),
                    roof: RoofCraft::Hide,
                    entrance: Entrance::Arcade
                }
            );
        }
        map.town_palettes[0].supports = Some(StreetStyle::Arbor);
        assert!(map.check_towns().is_err());
        map.town_palettes[0].supports = None;
        map.town_palettes[0].roof = Some(RoofCraft::Copper);
        assert!(map.check_towns().is_err());
        map.town_palettes[0].entrance = Some(Entrance::Workshop);
        map.check_towns().unwrap();
        map.town_palettes[0].roof = None;
        assert!(map.check_towns().is_err());
        map.town_palettes[0].entrance = Some(Entrance::Hide);
        for style in [StreetStyle::Crystal, StreetStyle::Arbor, StreetStyle::Local] {
            map.places[0].street_style = Some(style);
            assert!(map.check_towns().is_err());
        }
        assert!(
            serde_json::from_value::<TownPalette>(json!({"id":"unused", "roof":"unknown"}))
                .is_err()
        );
    }

    #[test]
    fn a_field_station_needs_its_own_ground() {
        let mut map = sample();
        map.places[0].local_work = Some(LocalWork::Coaching);
        map.check_towns().unwrap();
        map.places[0].outpost = Some(Outpost::Survey);
        assert!(map.check_towns().is_err());
        map.places[0].kind = "landmark".into();
        assert!(map.check_towns().is_err());
        map.places[0].local_work = None;
        map.places[0].ground = "pad".into();
        map.places[0].footprint_m = Some(19.);
        assert!(map.check_towns().is_err());
        map.places[0].footprint_m = Some(20.);
        map.check_towns().unwrap();
    }

    #[test]
    fn coiled_streets_need_the_whole_site() {
        let mut map = sample();
        let p = &mut map.places[0];
        p.coiled = true;
        p.street_style = Some(StreetStyle::Terrace);
        p.farmland = Some(false);
        assert!(map.check_towns().is_err());
        map.places[0].districts.clear();
        map.check_towns().unwrap();
        map.places[0].cross_lanes = 1;
        assert!(map.check_towns().is_err());
    }

    #[test]
    fn courts_need_a_supported_town_style() {
        let mut map = sample();
        map.places[0].cross_lanes = 1;
        assert!(map.check_towns().is_err());
        map.places[0].cross_lanes = 0;
        map.places[0].street_courts = 2;
        assert!(map.check_towns().is_err());
        map.places[0].districts.clear();
        map.places[0].street_style = Some(StreetStyle::Still);
        map.check_towns().unwrap();
        map.places[0].street_style = Some(StreetStyle::Local);
        assert!(map.check_towns().is_err());
    }

    #[test]
    fn town_and_quarter_share_a_validated_palette() {
        let map = sample();
        map.check_towns().unwrap();
        let town = map.town_recipe(&map.places[0]).unwrap().unwrap();
        assert_eq!(town.style.base(), TownCulture::Coastal);
        assert_eq!(town.quarters[0].1.base(), TownCulture::Dwarf);
        let style = town.style.palette().unwrap();
        assert!(std::ptr::eq(style, town.quarters[0].1.palette().unwrap()));
        assert_eq!(style.paints, [[25, 80, 95]]);
        assert_eq!(style.arcades, Some(1.0));
        for culture in ["camp", "orc_camp", "ruin"] {
            let mut camp = map.places[0].clone();
            camp.culture = Some(culture.into());
            camp.districts.clear();
            camp.palette = None;
            assert!(map.town_recipe(&camp).unwrap().is_none());
        }

        for (field, value) in [
            ("copper_roofs", 1.1),
            ("arcades", -0.01),
            ("spires", 1.01),
            ("balconies", 2.),
        ] {
            let mut bad = sample();
            bad.town_palettes
                .push(serde_json::from_value(json!({"id":"unused", (field):value})).unwrap());
            assert!(bad.check_towns().unwrap_err().0.contains(field));
        }
        let mut bad = sample();
        bad.town_palettes.push(bad.town_palettes[0].clone());
        assert!(bad.check_towns().is_err());
        let mut bad = sample();
        bad.places[0].size = Some("capitalship".into());
        assert!(bad.check_towns().is_err());
        let mut bad = sample();
        bad.places[0].culture = Some("coastel".into());
        assert!(bad.check_towns().unwrap_err().0.contains("coastel"));
        let mut bad = sample();
        bad.places[0].districts[0].culture = "camp".into();
        assert!(bad.check_towns().unwrap_err().0.contains("quarter"));
        let mut bad = sample();
        bad.places[0].districts[0].palette = Some("unknown".into());
        assert!(bad.check_towns().unwrap_err().0.contains("unknown"));
    }

    #[test]
    fn continent_name_is_a_single_matching_map_id() {
        use super::super::continent_folder;
        for s in ["", ".", "..", "a/b", r"a\b", "C:", "a b"] {
            assert!(continent_folder(s).is_err());
        }
        assert_eq!(continent_folder("South_Rim-2").unwrap(), "south_rim-2");
        assert!(sample().check_identity("delta").is_ok());
        assert!(sample().check_identity("veridia").is_err());
    }
}
