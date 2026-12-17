//! One style per plot, from planning through mesh generation. Keep the
//! usable rooms, doors, party walls and roads in the Engine's town plan.
use super::{courts, landmarks::Art};
use engine::prelude::*;
use engine::settlement::{
    building::house_shape,
    town::{BuildingForm, BuildingKind, RoofCover, RoofKind, TownBuilding, TownPlan, WallKind},
};
use solvane_areas::{
    continent::canopy::Style,
    world::{StreetStyle as Street, TownRecipe},
};

mod commons;
mod crown;
mod facade;
mod frontage;
mod roofline;
pub(super) use roofline::tusk;

/// Keep the Engine's unique drums, mills, warehouses and seats of rule.
pub(super) fn landmark(b: &TownBuilding) -> bool {
    b.form != BuildingForm::Framed
        || b.style.hoist
        || b.style.crest.is_some()
        || b.style.ruin.is_some()
        || b.sanctuary.is_some()
        || matches!(b.kind, BuildingKind::Mill | BuildingKind::Temple)
        || matches!(b.trade.as_str(), "warehouse" | "ruler")
}

/// Choose the installation once for the roof and the shop below.
/// A crane or furnace takes precedence over all smaller roof furniture.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum CopperRoof {
    Industrial,
    Still,
    Lantern,
    Plain,
}

impl CopperRoof {
    pub(super) fn choose(b: &TownBuilding, industrial: bool) -> Self {
        if industrial {
            Self::Industrial
        } else if b.hu.min(b.hv) < 2.25 {
            Self::Plain
        } else if b.seed % 5 < 2 && !landmark(b) {
            Self::Still
        } else if b.seed % 5 == 4 {
            Self::Plain
        } else {
            Self::Lantern
        }
    }
}

#[derive(Clone, Copy)]
struct Profile {
    street: Street,
    still: bool,
}

impl Profile {
    fn new(street: Street, b: &TownBuilding, industrial: &[usize]) -> Self {
        let still = street == Street::Still
            && CopperRoof::choose(b, industrial.contains(&b.id)) == CopperRoof::Still;
        Self { street, still }
    }
}

/// Indexed exactly like Engine's Style::people, including its exceptions
/// for civic buildings. Never classify a plot a second time by bearing.
pub(super) struct Styles(Vec<Street>);

impl Styles {
    pub(super) fn new(recipe: &TownRecipe<'_>) -> Self {
        Self(
            std::iter::once(recipe.style.street())
                .chain(recipe.quarters.iter().map(|(_, a)| a.street()))
                .collect(),
        )
    }

    fn style(&self, b: &TownBuilding) -> Street {
        let style = self.0[b.style.people];
        if b.form != BuildingForm::Framed {
            return Street::Local;
        }
        // Keep the Engine's unique drums, mills, warehouses and seats of rule.
        if !matches!(style, Street::Crystal | Street::Arbor) && landmark(b) {
            return Street::Local;
        }
        style
    }

    pub(super) fn plan_streets(
        &self,
        plan: &mut TownPlan,
        site: &engine::settlement::town::TownSite,
        place: &solvane_areas::world::Place,
    ) -> Vec<courts::StreetSpan> {
        let spans = courts::fill(plan, site, self.0[0], place.street_courts, place.cross_lanes);
        self.shape(&mut plan.buildings);
        spans
    }

    pub(super) fn shape(&self, buildings: &mut [TownBuilding]) {
        for b in buildings {
            let style = self.style(b);
            match style {
                Street::Local => continue,
                Street::WarTent => {
                    // The stretched street hide replaces the small stock door awning.
                    b.style.awning = None;
                    b.wall = WallKind::Stone;
                    b.style.ashlar = false;
                    b.style.stone = Some([169, 97 + (b.seed % 18) as u8, 72]);
                    b.style.timber = Some([73, 44, 35]);
                    b.style.paint = Some([127, 48, 34]);
                    continue;
                }
                Street::Timber | Street::Quay | Street::Longhouse => {
                    b.roof = RoofKind::Gable;
                    b.ridge_along_u = false;
                    if style == Street::Longhouse {
                        b.cover = RoofCover::Shingle;
                        b.pitch = 0.61;
                        b.style.no_jetty = true;
                        b.style.spires = false;
                    }
                    continue;
                }
                Street::Terrace | Street::StoneHall | Street::Eclipse | Street::Still => {
                    b.cover = RoofCover::Slate;
                    b.roof = RoofKind::Hip;
                    b.pitch = 0.045;
                    b.style.spires = false;
                    b.style.no_jetty = true;
                    b.style.crest = None;
                    if style != Street::Still {
                        b.wall = WallKind::Stone;
                        b.style.ashlar = true;
                        b.style.balcony = false;
                        b.style.shutters = Some(0.);
                    }
                    if style == Street::Terrace {
                        b.style.stone = Some([207, 165 + (b.seed % 17) as u8, 135]);
                        b.style.paint = Some([38, 118, 110]);
                        b.style.timber = Some([105, 59, 38]);
                    }
                    if style == Street::Still {
                        b.style.balcony = false;
                        b.style.shutters = Some(0.);
                        b.style.awning = None;
                        b.style.stone = Some([165, 121, 82]);
                        b.cover = RoofCover::Copper;
                        b.pitch = [0.09, 0.16, 0.24, 0.32][(b.seed >> 6) as usize % 4];
                        if !b.attached && b.seed & 8 != 0 {
                            b.roof = RoofKind::Gable;
                        }
                        b.style.wash = Some(
                            [
                                [218, 148, 64],
                                [173, 90, 54],
                                [114, 155, 126],
                                [231, 178, 99],
                            ][(b.seed >> 3) as usize % 4],
                        );
                        b.style.timber = Some([55, 102, 91]);
                        b.style.paint = Some([42, 127, 125]);
                    }
                    if style == Street::Eclipse {
                        b.style.stone = Some([67, 59, 86]);
                        b.style.wash = Some([86, 76, 108]);
                        b.style.paint = Some([104, 61, 115]);
                        b.style.timber = Some([50, 39, 59]);
                        b.style.pointed = true;
                    }
                    continue;
                }
                Street::Crystal | Street::Arbor => {}
            }
            // The original roof still closes the room, carries the chimney
            // and drains under the arches. Keep its axis and original covering.
            b.roof = RoofKind::Hip;
            b.pitch = 0.045;
            b.style.no_jetty = true;
            b.style.stone_base = false;
            b.style.spires = false;
            b.style.shutters = Some(0.);
            b.style.balcony = false;
            let v = (b.seed % 16) as u8;
            if style == Street::Crystal {
                b.wall = WallKind::Plaster;
                b.style.wash = Some([229 - v, 241 - v, 236 - v]);
                b.style.stone = Some([240 - v, 240 - v, 236 - v]);
                b.style.timber = Some([177, 191, 190]);
                b.style.paint = Some([58, 110 + v, 137]);
                b.style.ashlar = false;
                b.style.pointed = true;
            } else {
                b.wall = WallKind::Plaster;
                b.style.wash = Some([157 + v, 116 + v, 69 + v]);
                b.style.stone = Some([132, 112, 80]);
                b.style.timber = Some([105, 68 + v, 38]);
                b.style.paint = Some([61, 93 + v, 53]);
                b.style.pointed = false;
            }
        }
    }

    pub(super) fn prepare(
        &self,
        plan: &TownPlan,
        spans: &[courts::StreetSpan],
        art: &mut Option<Art>,
    ) -> EngineResult<()> {
        if self.0.iter().all(|s| *s == Street::Local) {
            return Ok(());
        }
        let [x, z] = plan.centre;
        let industrial = art
            .as_mut()
            .map(|a| std::mem::take(&mut a.industrial_roofs))
            .unwrap_or_default();
        let mut batch = Batch::default();
        for b in &plan.buildings {
            let style = self.style(b);
            if style == Street::Local {
                continue;
            };
            let shell = house_shape(b);
            let base = Vec3::new((b.cx - x) as f32, b.floor_y as f32, (b.cz - z) as f32);
            let u = Vec3::new(b.angle.cos() as f32, 0., b.angle.sin() as f32);
            let v = Vec3::new(b.vx as f32, 0., b.vz as f32);
            let style = match style {
                Street::Crystal => Style::Crystal,
                Street::Arbor => Style::Arbor,
                other => {
                    let profile = Profile::new(other, b, &industrial);
                    batch.frontage(profile, b, &shell, base, u, v)?;
                    batch.roofline(profile, b, &shell, base, u, v)?;
                    continue;
                }
            };
            let width = b.hu as f32;
            let depth = b.hv as f32;
            let top = base + Vec3::Y * shell.top as f32;
            let roof = Roof {
                centre: top,
                across: u * (width + if b.attached { -0.15 } else { 0.62 }),
                into: v * (depth + 0.62),
                seed: b.seed,
                free_eaves: !b.attached,
            };
            batch.surrounds(style, &shell, base, u, v)?;
            batch.facade(style, b, &shell, base, u, v)?;
            // Leave temple drums, lanterns and their sightlines intact.
            batch.raise(style, roof, b.sanctuary.is_some())?;
        }
        for span in spans {
            batch.common(plan, span)?;
        }
        batch.publish(
            art.get_or_insert_with(Art::default),
            Place::new(x as f32, 0., z as f32),
        )
    }
}

struct Roof {
    centre: Vec3,
    across: Vec3,
    into: Vec3,
    seed: u32,
    free_eaves: bool,
}

#[derive(Default)]
pub(crate) struct Batch {
    frame: Mesh,
    wood: Mesh,
    glass: Mesh,
    masonry: Mesh,
    glow: Mesh,
    hide: Mesh,
    leaves: Vec<(Vec3, f32)>,
}

impl Batch {
    /// A cut of hide can be seen from either side. Use the same material for
    /// the rooftop shelter and the street canopy, including its hanging edge.
    fn hide_panel(&mut self, [a, b, c, d]: [Vec3; 4], tint: Color) -> EngineResult<()> {
        crown::panel(&mut self.hide, [a, b, c], tint)?;
        crown::panel(&mut self.hide, [a, c, d], tint)
    }

    /// Pineward's existing corner branches already carry the loft. Fit
    /// the crown to their four tips in the same frame as the door.
    pub(crate) fn perch(&mut self, style: Style, at: Place, seed: u32) -> EngineResult<()> {
        let frame = at.to_matrix();
        self.raise(
            style,
            Roof {
                centre: frame.transform_point3(Vec3::Y * 2.92),
                across: frame.transform_vector3(Vec3::X * 2.95),
                into: frame.transform_vector3(Vec3::Z * 1.89),
                seed,
                free_eaves: false,
            },
            false,
        )
    }

    pub(crate) fn publish(mut self, art: &mut Art, at: Place) -> EngineResult<()> {
        if self.frame.face_count() > 0 {
            self.frame.set_surface_material(SurfaceMaterial {
                metallic: 0.36,
                roughness: 0.32,
                ..Default::default()
            });
            art.add(self.frame, at);
        }
        if self.glass.face_count() > 0 {
            art.glass(self.glass, at);
        }
        if self.masonry.face_count() > 0 {
            engine::texgen::layer(engine::texgen::MedievalLayer::Blockwork)
                .apply_triplanar(&mut self.masonry)?;
            art.add(self.masonry, at);
        }
        if self.wood.face_count() > 0 {
            engine::texgen::layer(engine::texgen::MedievalLayer::Oak)
                .apply_triplanar(&mut self.wood)?;
            art.add(self.wood, at);
        }
        if self.hide.face_count() > 0 {
            engine::texgen::layer(engine::texgen::MedievalLayer::Hide)
                .apply_triplanar(&mut self.hide)?;
            art.add(self.hide, at);
        }
        if self.glow.face_count() > 0 {
            self.glow.set_surface_material(SurfaceMaterial {
                emission: 4.5,
                ..Default::default()
            });
            art.add(self.glow, at);
        }
        art.plant(at, TreeSpecies::Linden, 75, self.leaves)
    }
}

#[cfg(test)]
mod tests;
