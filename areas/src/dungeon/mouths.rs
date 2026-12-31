//! Every open approach has a single survey point. Ground, vegetation,
//! discovery and travel all use that point, even at a side entrance.
use super::{PieceKind, Warren, WarrenError, WarrenFile};
use serde::Deserialize;
use solvane_base::flat;

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Entrance {
    /// A named daylight passage, starting 3 m inside its apron.
    pub tunnel: String,
    /// Separate discovery when the dungeon id already marks a surface survey.
    #[serde(default)]
    pub pin: Option<String>,
    pub name: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Mouth<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub at: [f32; 3],
    pub axis: [f32; 2],
}

impl Mouth<'_> {
    pub fn yaw(self) -> f32 {
        flat::yaw_of(self.axis)
    }
    pub(super) fn near(self, x: f32, z: f32, r: f32) -> bool {
        (x - self.at[0]).powi(2) + (z - self.at[2]).powi(2) < r * r
    }
    pub(super) fn local(self, x: f32, z: f32) -> (f32, f32) {
        let [a, _, b] = self.at;
        let [s, c] = self.axis;
        ((x - a) * c - (z - b) * s, (x - a) * s + (z - b) * c)
    }
}

#[derive(Clone, Debug, engine_shelf::Keep)]
pub(super) struct Approach {
    at: [f32; 3],
    axis: [f32; 2],
}

pub(super) fn survey(file: &WarrenFile) -> Result<Vec<Approach>, WarrenError> {
    let mut mouths = Vec::new();
    for e in &file.entrances {
        let bad = || {
            WarrenError(format!(
                "{}: invalid walk-in entrance {}",
                file.id, e.tunnel
            ))
        };
        let p = file
            .pieces
            .iter()
            .find(|p| p.id == e.tunnel)
            .ok_or_else(bad)?;
        let PieceKind::Tunnel {
            points,
            daylight: true,
            ..
        } = &p.kind
        else {
            return Err(bad());
        };
        let [[x, y, z], [a, b, c], ..] = points[..] else {
            return Err(bad());
        };
        let d = (a - x).hypot(c - z);
        if d < 5. || b != y || e.name.trim().is_empty() || !file.gates.is_empty() {
            return Err(bad());
        }
        let axis = [(a - x) / d, (c - z) / d];
        let at = [x - 3. * axis[0], y, z - 3. * axis[1]];
        // (To the centimetre: a mouth that looks askew is a rounded number.)
        let yard = file.site.yard.at;
        if mouths.is_empty() && (flat::dist(at, yard) > 0.01 || y != yard[1])
            || mouths
                .iter()
                .any(|m: &Approach| flat::dist(m.at, at) < 128.)
        {
            return Err(bad());
        }
        mouths.push(Approach { at, axis });
    }
    Ok(mouths)
}

impl Warren {
    pub fn is_walk_in(&self) -> bool {
        !self.approaches.is_empty()
            || !self.town_entries().is_empty()
            || self.hollow.is_some()
            || self.delve.is_some()
            || self.realm().is_some()
    }

    /// The original pin keeps its save key. Other mouths are discovered independently.
    pub fn mouths(&self) -> impl Iterator<Item = Mouth<'_>> {
        let generated = self
            .hollow
            .as_ref()
            .map(|h| h.axis)
            .or_else(|| self.delve.as_ref().map(|d| d.axis));
        // A cave that got a file of its own and names its entrances there has those.
        let generated = generated.filter(|_| self.approaches.is_empty());
        let single = generated.map(|axis| Mouth {
            id: self.id(),
            name: &self.file.name,
            at: self.file.site.yard.at,
            axis,
        });
        single.into_iter().chain(
            self.approaches
                .iter()
                .zip(&self.file.entrances)
                .enumerate()
                .map(|(i, (m, e))| Mouth {
                    id: e.pin.as_deref().unwrap_or(if i == 0 { self.id() } else { &e.tunnel }),
                    name: &e.name,
                    at: m.at,
                    axis: m.axis,
                }),
        )
    }

    pub fn hollow_exclusion(&self, x: f32, z: f32) -> bool {
        self.mouths().any(|m| m.near(x, z, 76.))
    }
}
