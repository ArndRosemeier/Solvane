//! One style per plot, from planning through mesh generation. Keep the
//! usable rooms, doors, party walls and roads in the Engine's town plan.
use super::{courts, landmarks::Art};
use engine::prelude::*;
use engine::settlement::{
    building::{free_stretches, house_shape, house_shape_in},
    town::{BuildingForm, BuildingKind, RoofCover, RoofKind, TownBuilding, TownPlan, WallKind},
};
use solvane_areas::{
    continent::canopy::Style,
    world::{Construction, Entrance, RoofCraft, StreetStyle as Street, TownRecipe},
};

mod coil;
mod commons;
mod crown;
pub(crate) use crown::{panel, rib, sheet};
mod facade;
mod frontage;
mod overhangs;
use overhangs::Overhangs;
mod livelihood;
mod roofline;
mod structure;
mod works;
pub(super) use roofline::tusk;
use structure::Profile;

/// The two axes of a plot can have either handedness. Read the actual
/// inward direction from the plan rather than deriving it from the yaw.
pub(super) fn plot_axes(b: &TownBuilding) -> (Vec3, Vec3) {
    let (sin, cos) = b.angle.sin_cos();
    (
        Vec3::new(cos as f32, 0., sin as f32),
        Vec3::new(b.vx as f32, 0., b.vz as f32),
    )
}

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
    Loft,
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
        } else if b.seed % 5 == 4 && b.hu.min(b.hv) >= 2.7 && !landmark(b) {
            Self::Loft
        } else if b.seed % 5 == 4 {
            Self::Plain
        } else {
            Self::Lantern
        }
    }
}

/// Indexed exactly like Engine's Style::people, including its exceptions
/// for civic buildings. Never classify a plot a second time by bearing.
pub(super) struct Styles {
    crafts: Vec<Construction>,
    pub(super) coiled: bool,
}

impl Styles {
    pub(super) fn new(recipe: &TownRecipe<'_>) -> Self {
        Self {
            coiled: recipe.coiled,
            crafts: std::iter::once(recipe.style.construction())
                .chain(recipe.quarters.iter().map(|(_, a)| a.construction()))
                .collect(),
        }
    }

    fn style(&self, b: &TownBuilding) -> Street {
        let style = self.crafts[b.style.people].street;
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
        if self.coiled {
            coil::plan(plan, site);
            return Vec::new();
        }
        let spans = courts::fill(
            plan,
            site,
            self.crafts[0].street,
            place.street_courts,
            place.cross_lanes,
        );
        self.shape(&mut plan.buildings);
        if let Some(work) = place.local_work {
            for b in &mut plan.buildings {
                livelihood::dye(work, b);
            }
        }
        spans
    }

    pub(super) fn shape(&self, buildings: &mut [TownBuilding]) {
        for b in buildings {
            if self.style(b) != Street::Local {
                b.style.clad = true;
                Profile::new(self.crafts[b.style.people], b, &[]).shape(b);
            }
        }
    }

    pub(super) fn prepare(
        &self,
        plan: &TownPlan,
        spans: &[courts::StreetSpan],
        work: Option<solvane_areas::world::LocalWork>,
        art: &mut Option<Art>,
    ) -> EngineResult<()> {
        if self.coiled {
            return coil::build(plan, art.get_or_insert_with(Art::default));
        }
        if work.is_none() && self.crafts.iter().all(|s| s.street == Street::Local) {
            return Ok(());
        }
        let [x, z] = plan.centre;
        let industrial = art
            .as_mut()
            .map(|a| std::mem::take(&mut a.industrial_roofs))
            .unwrap_or_default();
        let mut batch = Batch::default();
        let mut space = Overhangs::new(plan);
        for span in spans {
            batch.common(plan, span, &mut space)?;
        }
        for b in &plan.buildings {
            let style = self.style(b);
            let base = Vec3::new((b.cx - x) as f32, b.floor_y as f32, (b.cz - z) as f32);
            let (u, v) = plot_axes(b);
            if b.form == BuildingForm::Burrow {
                batch.bower(b, base, u, -v, work, &mut space)?;
                continue;
            }
            if style == Street::Local && work.is_none() {
                continue;
            }
            let shell = house_shape(b);
            if let Some(work) = work {
                batch.provide(work, b, &shell, base, (u, v), &mut space)?;
            }
            let style = match style {
                Street::Local => continue,
                Street::Crystal => Style::Crystal,
                Street::Arbor => Style::Arbor,
                _ => {
                    let profile = Profile::new(self.crafts[b.style.people], b, &industrial);
                    batch.frontage(profile, b, &shell, base, (u, v), &mut space)?;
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
            // Woven timber goes round the end of a row too, and frames the
            // windows there.
            let (dressed, free) = match style {
                Style::Arbor => (house_shape_in(plan, b), free_stretches(plan, b)),
                Style::Crystal => (shell, Vec::new()),
            };
            batch.surrounds(style, &dressed, base, u, v)?;
            batch.facade(style, b, &dressed, base, u, v, &free)?;
            // Leave temple drums, lanterns and their sightlines intact.
            batch.raise(style, roof, b.sanctuary.is_some())?;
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
    vents: Vec<Vec3>,
    leaves: Vec<(Vec3, f32)>,
}

impl Batch {
    /// A cut of hide can be seen from either side. Use the same material for
    /// the rooftop shelter and the street canopy, including its hanging edge.
    fn hide_panel(&mut self, points: [Vec3; 4], tint: Color) -> EngineResult<()> {
        sheet(&mut self.hide, points, tint)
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
        // Vent positions stay local until the worker publishes the town.
        let frame = at.to_matrix();
        art.steam
            .extend(self.vents.into_iter().map(|p| frame.transform_point3(p)));
        art.plant(at, TreeSpecies::Linden, 75, self.leaves)
    }
}

#[cfg(test)]
mod tests;
