//! Settlement architecture shared by every continent. In map.json a named
//! town palette can be reused by places and districts, e.g.
//! `"town_palettes":[{"id":"harbour","paints":[[25,80,95]],"arcades":0.5}]`
//! and `"culture":"coastal","palette":"harbour"`. Folk and music still
//! use the base culture. Only the supplied details replace its defaults.

use super::{Place, Quarter, WorldMap};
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

/// The construction of ordinary buildings. Independent of road layout,
/// inhabitants and dyes. A quarter can keep its own style in a host city.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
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

/// A named set of overrides for the Engine's built-in architectural styles.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownPalette {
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
    street: StreetStyle,
    palette: Option<&'a TownPalette>,
}

impl Architecture<'_> {
    pub fn base(&self) -> TownCulture {
        self.base
    }

    pub fn street(&self) -> StreetStyle {
        self.street
    }

    pub fn palette(&self) -> Option<&TownPalette> {
        self.palette
    }
}

#[derive(Debug)]
pub struct TownRecipe<'a> {
    pub size: f64,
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
                Ok::<_, AreaError>(Architecture {
                    base,
                    street,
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
