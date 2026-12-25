//! Named service points in a settlement. One authored address serves the
//! person, their map pin and a visitor standing in front of them.
use super::Place;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Venue {
    pub id: String,
    pub name: String,
    pub kind: VenueKind,
    /// Local metres from the district origin. In a hold +Z leads into the city, with zero height at its heart.
    pub at: [f32; 3],
    /// Facing, from east towards south, in degrees.
    pub yaw_deg: f32,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VenueKind {
    Hall,
    Inn,
    Market,
    Temple,
    Workshop,
    Smithy,
    Bakery,
    Stable,
}

impl VenueKind {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Hall => "hall",
            Self::Inn => "inn",
            Self::Market => "market",
            Self::Temple => "temple",
            Self::Workshop => "workshop",
            Self::Smithy => "smithy",
            Self::Bakery => "bakery",
            Self::Stable => "stable",
        }
    }
}

impl Place {
    /// Do people live here who work the land round it? A built settlement of
    /// hamlet size or more: not a waystation, a camp, a ruin or a field
    /// station. Fields on the continent need one near (`FarmSpec::home_m`).
    pub fn farms(&self) -> bool {
        self.kind == "settlement"
            && self.outpost.is_none()
            && !matches!(self.size.as_deref(), None | Some("waystation"))
            && !matches!(
                self.culture.as_deref(),
                None | Some("orc_camp" | "camp" | "ruin")
            )
    }

    pub fn venue(&self, id: &str) -> Option<&Venue> {
        self.venues.iter().find(|v| v.id == id)
    }

    /// The height component is relative to the market datum, even on a
    /// bridge above a gorge. Only the terrain owner knows that datum.
    pub fn venue_position(&self, venue: &Venue) -> [f32; 3] {
        if let Some(site) = &self.hold {
            return site.address(self.at, venue.at);
        }
        let [x, y, z] = self
            .canopy
            .as_ref()
            .map_or([self.at[0], 0., self.at[1]], |s| s.origin(self.at, 0.));
        let [dx, dy, dz] = venue.at;
        [x + dx, y + dy, z + dz]
    }

    pub fn venue_yaw(&self, v: &Venue) -> f32 {
        v.yaw_deg - self.hold.as_ref().map_or(0., |site| site.yaw())
    }

    pub fn district_name(&self) -> &str {
        self.hold.as_ref().map_or(&self.name, |s| &s.name)
    }

    pub(super) fn check_venues(&self, say: &mut impl FnMut(String)) {
        let mut seen = std::collections::BTreeSet::new();
        for v in &self.venues {
            if self.kind != "settlement"
                || v.id.is_empty()
                || v.name.trim().is_empty()
                || !v
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
                || !seen.insert(&v.id)
                || !v.at.iter().all(|x| x.is_finite())
                || !v.yaw_deg.is_finite()
            {
                say(format!("{}: invalid or duplicate venue {}", self.id, v.id));
            }
        }
    }
}
