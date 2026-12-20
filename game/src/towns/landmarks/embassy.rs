//! Follow the standards under the roof of your city. From inside, the lamps
//! frame the way back out to the globe. See the Circle of Nations concepts.
//! Stonework faces -Z, so turn the entire workshop, including its solids.
use super::{
    beam,
    stonework::{block, section, taper, Palette, Workshop},
    valenport, Art, Exposure,
};
use crate::embassies::Station;
use crate::towns::architecture::{panel, rib, sheet, tusk};
use engine::prelude::*;
use engine::texgen::{layer, MedievalLayer};
use solvane_areas::continent::Continent;

mod crowns;
mod hall;
mod inscriptions;
#[cfg(test)]
mod tests;

use Vec3 as V;
fn v(x: f32, y: f32, z: f32) -> V {
    V::new(x, y, z)
}
const SIDES: [f32; 2] = [-1., 1.];
const FRONT: f32 = -4.25;
const POST: f32 = 4.65;
const EAVE: f32 = 5.55;

#[derive(Clone, Copy, PartialEq)]
enum House {
    Harbour,
    March,
    Shire,
    Tusks,
    Ember,
    Moot,
    Forge,
    Crown,
    Canopy,
}

impl House {
    fn of(city: &str) -> EngineResult<Self> {
        Ok(match city {
            "valenport" => Self::Harbour,
            "oakhaven" => Self::March,
            "brambleford" => Self::Shire,
            "grom_vash" => Self::Tusks,
            "solkara" => Self::Ember,
            "kraghold" => Self::Moot,
            "khaz_durn" => Self::Forge,
            "sylvaris" => Self::Crown,
            "vael_root" => Self::Canopy,
            _ => return Err(EngineError::InvalidValue(format!("No embassy for {city}"))),
        })
    }

    fn dyes(self) -> Palette {
        use House::*;
        let (stone, cloth) = match self {
            Harbour => (rgb(220, 202, 166), rgb(39, 78, 159)),
            March => (rgb(145, 141, 122), rgb(34, 96, 84)),
            Shire => (rgb(224, 185, 132), rgb(207, 97, 40)),
            Tusks => (rgb(145, 76, 52), rgb(158, 39, 36)),
            Ember => (rgb(108, 86, 82), rgb(179, 47, 42)),
            Moot => (rgb(144, 158, 167), rgb(48, 101, 130)),
            Forge => (rgb(91, 88, 98), rgb(54, 59, 81)),
            Crown => (rgb(231, 240, 228), rgb(55, 152, 165)),
            Canopy => (rgb(173, 125, 68), rgb(114, 139, 43)),
        };
        Palette {
            stone,
            cloth,
            ash: stone.lerp(rgb(255, 240, 199), 0.41),
            shadow: stone.lerp(rgb(34, 25, 30), 0.58),
            bronze: match self {
                Crown | Moot => rgb(222, 216, 184),
                _ => rgb(231, 171, 75),
            },
            light: match self {
                Crown => rgb(192, 243, 255),
                Ember | Tusks | Forge => rgb(255, 110, 31),
                _ => rgb(255, 183, 74),
            },
        }
    }
}

/// Mutate only via build on the town worker. Keep the route and the floor
/// identical on both shores, including in the absence of the portal effect.
struct Embassy<'a> {
    house: House,
    station: Station,
    at: Place,
    art: &'a mut Art,
    w: Workshop,
    wood: Mesh,
    roof: Mesh,
}

pub(super) fn build(art: &mut Art, _land: &Continent, s: &Station) -> EngineResult<()> {
    let mut e = Embassy::new(art, s)?;
    e.hall()?;
    e.crown()?;
    if e.roof.point_count() > 0 {
        layer(MedievalLayer::Shingle).apply_triplanar(&mut e.roof)?;
        e.art.add(e.roof, e.at);
    }
    valenport::add_oak(e.art, e.wood, e.at)?;
    e.w.install(e.art, e.at)
}

impl<'a> Embassy<'a> {
    fn new(art: &'a mut Art, s: &Station) -> EngineResult<Self> {
        let house = House::of(s.city)?;
        let [x, y, z] = s.feet;
        Ok(Self {
            house,
            station: *s,
            at: Place::new(x, y, z).with_yaw_deg(s.yaw + 180.),
            art,
            w: Workshop::new(house.dyes()),
            wood: Mesh::new(),
            roof: Mesh::new(),
        })
    }

    fn solid(&mut self, p: V, size: V) {
        let position = self.at.to_matrix().transform_point3(p);
        self.art.solid(
            Place {
                position,
                ..self.at
            },
            size * 0.5,
        );
    }

    fn masonry(&mut self, p: V, size: V, c: Color) -> EngineResult<()> {
        self.solid(p, size);
        block(&mut self.w.cut, p, size, 0.085, c)
    }
}
