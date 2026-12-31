//! Follow the broken white balusters to the gap in the west rail. Look
//! through the timber repair for a keeper crossing one amber window.
//! The Underways gantry frames this view. The window is a
//! surface on the tower, never a screen-space light or another population.

pub mod apprentice;
pub(super) mod cache;
pub(crate) mod cheese;
mod controls;
pub(crate) mod deep;
pub mod fixtures;
pub(super) mod gallery;
mod notices;
pub mod slime;
pub mod sluice;
mod waterfall;

use super::{bad, glow, weather};
use engine::prelude::*;
use solvane_areas::dungeon::{PieceKind, SpanKind, Warren};

pub const ID: &str = "underways";
pub(super) const ABYSS: &str = "abyss";
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// The dock's usual 31 m hangers would end at +5 m, above parts of
/// Cinderwick. Sink each end just into the first rock over its post.
pub(super) fn anchor(w: &Warren, from: Vec3, to: Vec3) -> EngineResult<Vec3> {
    let steps = (from.distance(to) * 2.).ceil() as usize;
    (1..=steps)
        .map(|i| from.lerp(to, i as f32 / steps as f32))
        .find(|at| w.open(at.to_array()) < -0.15)
        .ok_or_else(|| bad("Underways gantry hanger has no roof"))
}

/// The existing gantry owns the deck, timber rails, collision and lanterns.
/// Attach the broken stone to its west rail. The tower rises from the
/// actual chamber floor, with its signal facing east.
#[derive(Clone, Copy, engine_shelf::Keep)]
struct View {
    sill: Vec3,
    window: Vec3,
    floor: f32,
}

impl View {
    fn locate(w: &Warren) -> EngineResult<Self> {
        let Some(span) = w
            .file()
            .crossings
            .iter()
            .find(|s| s.kind == SpanKind::Gantry)
        else {
            return Err(bad("Underways needs its overlook"));
        };
        let a = Vec3::from_array(span.from);
        let b = Vec3::from_array(span.to);
        if span.kind != SpanKind::Gantry || a.x != b.x || a.z <= b.z {
            return Err(bad("Underways needs a northbound gantry"));
        }
        let sill = (a + b) * 0.5 - Vec3::X * (span.width_m * 0.5 - 0.075);
        let Some(PieceKind::Chamber { at, .. }) = w
            .file()
            .pieces
            .iter()
            .find(|p| p.id == ABYSS)
            .map(|p| &p.kind)
        else {
            return Err(bad("Underways has no abyss"));
        };
        let window = Vec3::from_array(*at) + Vec3::new(-60., 66., 0.);
        Ok(Self {
            sill,
            window,
            floor: at[1],
        })
    }

    fn sighting(&self, feet: Vec3, eye: Vec3, direction: Vec3) -> bool {
        // A tour camera on its own cannot earn a sketch. Require a walker
        // in the open bay and a downward look through the repaired guard.
        let at = feet - self.sill;
        if !self.in_view(eye)
            || eye.distance_squared(feet) > 12. * 12.
            || !(0.1..=4.8).contains(&at.x)
            || at.y.abs() > 0.6
            || at.z.abs() > 1.16
        {
            return false;
        }
        let ray = self.window - eye;
        if ray.normalize().dot(direction) < 0.94 {
            return false;
        }
        // The beam has depth, so test the full vertical interval cut
        // through it, not just the centreline.
        let at_face = |x| eye + ray * ((self.sill.x + x - eye.x) / ray.x) - self.sill;
        let near = at_face(0.075);
        let far = at_face(-0.075);
        eye.x > self.sill.x
            && near.z.abs().max(far.z.abs()) < 0.65
            && far.y > 0.0
            && [(0.41, 0.55), (1.07, 1.21)]
                .iter()
                .all(|(low, high)| near.y < *low || far.y > *high)
    }

    fn reverse(&self, feet: Vec3, eye: Vec3, direction: Vec3) -> bool {
        let offset = feet - self.window;
        if !(-3.5..=-0.2).contains(&offset.x)
            || (offset.y + 2.).abs() > 0.5
            || offset.z.abs() > 2.2
            || eye.x >= self.window.x
            || eye.distance_squared(feet) > 16.
        {
            return false;
        }
        let ray = self.sill + Y * 0.8 - eye;
        let p = eye + ray * ((self.window.x - eye.x) / ray.x) - self.window;
        p.z.abs() < 1.28 && (-1.6..2.2).contains(&p.y) && ray.normalize().dot(direction) > 0.94
    }

    fn in_view(&self, eye: Vec3) -> bool {
        // Exclude the surface even while terrain streams. Normal depth
        // testing still applies throughout the approach and reverse view.
        eye.y < self.sill.y + 8.
            && eye.y > self.floor - 1.
            && eye.x > self.window.x - 12.
            && eye.x < self.sill.x + 16.
            && (eye.z - self.sill.z).abs() < 30.
    }
}

#[derive(engine_shelf::Keep)]
pub(super) struct Prepared {
    view: View,
    meshes: [PreparedMesh; 4],
    cheese: cheese::Plan,
    apprentice: apprentice::Plan,
    fixtures: fixtures::Prepared,
    controls: controls::Plan,
    deep: deep::Plan,
    notices: notices::Plan,
    waterfall: waterfall::Plan,
}

impl Prepared {
    pub(super) fn prepare(
        w: &Warren,
        solids: &mut Vec<(Place, Vec3)>,
    ) -> EngineResult<Option<Self>> {
        if w.id() != ID {
            return Ok(None);
        }
        let view = View::locate(w)?;
        Ok(Some(Self {
            view,
            cheese: cheese::Plan::prepare(w, solids)?,
            apprentice: apprentice::Plan::prepare(w)?,
            fixtures: fixtures::Prepared::prepare(w, solids)?,
            controls: controls::Plan::prepare()?,
            deep: deep::Plan::prepare(w, solids)?,
            notices: notices::Plan::prepare(w, solids)?,
            waterfall: waterfall::Plan::prepare(view)?,
            meshes: [
                parapet()?.prepare(),
                tower(view.window.y - view.floor)?.prepare(),
                window()?.prepare(),
                silhouette()?.prepare(),
            ],
        }))
    }

    pub(super) fn lamps(&self) -> impl Iterator<Item = Lamp> + '_ {
        self.deep.lamps().chain([Lamp::point(
            self.view.window - Vec3::X * 2. + Y,
            rgb(255, 171, 66),
            47.,
            10.,
        )
        .shadows(false)])
    }

    pub(super) fn spawn(
        self,
        world: &mut World,
        entities: &mut Vec<EntityId>,
        water: std::sync::Arc<engine_waterfalls::WaterfallMaterial>,
    ) -> EngineResult<Reveal> {
        let view = self.view;
        let [stone, tower, glass, shadow] = self.meshes;
        let ids = [
            // The broadest stone reaches the same inside edge as the guard.
            world.place_prepared(stone, place(view.sill - Vec3::X * 0.075))?,
            world.place_prepared(tower, place(view.window))?,
            world.place_prepared(glass, place(view.window))?,
            world.place_prepared(shadow, place(view.window + crossing(0.)))?,
        ];
        for id in ids {
            world.set_casts_shadow(id, false)?;
            world.set_unseen(id, true)?;
            entities.push(id);
        }
        Ok(Reveal {
            view,
            ids,
            visible: false,
            cheese: self.cheese.spawn(world, entities)?,
            apprentice: self.apprentice.spawn(world, entities)?,
            fixtures: self.fixtures.spawn(world, entities)?,
            controls: self.controls.spawn(world, entities)?,
            deep: self.deep.spawn(world, entities)?,
            notices: self.notices.spawn(world, entities)?,
            waterfall: self.waterfall.spawn(world, entities, water)?,
            distant: false,
        })
    }
}

fn place(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

pub struct Reveal {
    view: View,
    ids: [EntityId; 4],
    visible: bool,
    cheese: cheese::Scene,
    apprentice: apprentice::Scene,
    fixtures: fixtures::Scene,
    controls: controls::Scene,
    deep: deep::Scene,
    notices: notices::Scene,
    waterfall: waterfall::Scene,
    distant: bool,
}

impl Reveal {
    pub fn sync_story(
        &mut self,
        world: &mut World,
        host: &crate::host::Host,
        dt: f32,
    ) -> EngineResult<()> {
        self.fixtures.sync(world, host, dt)?;
        self.controls.sync(world, host)?;
        self.cheese.sync(world, host)
    }

    pub fn notice(
        &self,
        observer: Option<&crate::host::Avatar>,
    ) -> Option<&crate::pockets::Inspectable> {
        self.notices.near(observer)
    }

    pub fn sighting(&self, feet: Vec3, eye: Vec3, direction: Vec3) -> bool {
        self.view.sighting(feet, eye, direction)
    }

    pub fn reverse(&self, feet: Vec3, eye: Vec3, direction: Vec3) -> bool {
        self.view.reverse(feet, eye, direction)
    }

    pub fn sync(&mut self, world: &mut World, seconds: f32) -> EngineResult<()> {
        self.apprentice.sync(world)?;
        self.deep.sync(world)?;
        let eye = world.camera().eye();
        let visible = self.view.in_view(eye);
        self.notices.sync(world)?;
        self.waterfall.sync(world, seconds, visible)?;
        if visible != self.visible {
            for id in [self.ids[0], self.ids[1]] {
                world.set_unseen(id, !visible)?;
            }
            self.visible = visible;
        }
        // From the balcony use an emissive silhouette. Inside the
        // signal room the player sees the real keeper and the view back.
        let distant = visible && eye.distance_squared(self.view.window) > 24. * 24.;
        if distant != self.distant {
            for id in [self.ids[2], self.ids[3]] {
                world.set_unseen(id, !distant)?;
            }
            self.distant = distant;
        }
        if distant {
            world.set_place(self.ids[3], place(self.view.window + crossing(seconds)))?;
        }
        Ok(())
    }
}

/// A hooded keeper crosses, disappears behind the thick jamb, returns.
/// The host clock gives a late guest the same phase without simulation.
fn crossing(seconds: f32) -> Vec3 {
    let walk = (seconds.rem_euclid(12.) - 6.).abs().min(4.);
    Vec3::new(
        0.16,
        -1.74 + 0.055 * (walk * std::f32::consts::TAU).sin().abs(),
        1.15 * walk - 2.3,
    )
}

/// Low courses of fired brick and old stone over the timber posts. Leave
/// the centre of one bay clear all the way down to the existing guard.
fn parapet() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let marble = rgb(238, 226, 205);
    let aged = rgb(164, 166, 152);
    for side in [-1., 1.] {
        let run = if side < 0. { 3.35 } else { 2.82 };
        let end = if side < 0. { 0.66 } else { 0.87 };
        let strip = Z * side * (run + end) * 0.5;
        m.add_box(strip + Y * 0.08, [0.34, 0.21, run - end], aged)?;
        m.add_box(strip + Y * 1.12, [0.35, 0.21, run - end], marble)?;
        m.add_box(
            strip + Y * 1.25,
            [0.28, 0.05, run - end - 0.04],
            rgb(255, 244, 227),
        )?;
        for i in 0..4 {
            let at = Z * side * (end + 0.19 + i as f32 * 0.56);
            if i == 0 && side > 0. {
                m.add_box(at + Y * 0.29, [0.25, 0.24, 0.24], aged)?;
                continue;
            }
            for (height, radius, length, tint) in [
                (0.23, 0.16, 0.13, aged),
                (0.38, 0.127, 0.19, marble),
                (0.72, 0.091, 0.55, marble),
                (0.91, 0.133, 0.065, aged),
                (1.01, 0.16, 0.14, marble),
            ] {
                m.append_translated(
                    &Mesh::cylinder(at + Y * height, Y, radius, length, 8, tint)?,
                    Vec3::ZERO,
                )?;
            }
        }
        // The breach steps back unevenly. Keep every brick on the course
        // below, with the older flood line visible on the two lowest rows.
        for row in 0..(if side < 0. { 7 } else { 4 }) {
            for j in 0..(4 - row / 2) {
                let p =
                    Z * side * (run - 0.22 - j as f32 * 0.43) + Y * (1.381 + row as f32 * 0.215);
                let tint = if row < 2 {
                    rgb(116, 72, 60)
                } else if (row + j) % 3 == 0 {
                    rgb(189, 89, 53)
                } else {
                    rgb(153, 63, 42)
                };
                m.add_box(p, [0.31, 0.215, 0.422], tint)?;
            }
        }
    }
    weather::ruin().apply_scaled(&mut m, 1.31)?;
    Ok(m)
}

/// Most of the tower is eclipsed by its own high roof. Set the eaves back
/// from the light so they cannot mask it on the steep view down the shaft.
fn tower(height: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let slate = rgb(31, 48, 62);
    let rim = rgb(68, 87, 94);
    // Tuck the masonry under the gallery paving. The chamber behind
    // the jambs opens west onto the keeper’s approach.
    m.add_box(
        [-3.12, (-2.04 - height) * 0.5, 0.],
        [6.16, height - 2.04, 6.6],
        slate,
    )?;
    m.add_box([-3.12, 3.22, 0.], [6.16, 0.36, 6.6], slate)?;
    for side in [-1., 1.] {
        m.add_box([0.11, 0., side * 2.4], [0.66, 6.8, 1.8], slate)?;
        m.add_box(
            [0.12, (3.65 - height) * 0.5, side * 3.19],
            [1.32, height + 3.73, 0.78],
            rim,
        )?;
        m.add_box([0.12, 4.3, side * 3.19], [0.53, 1.6, 0.53], slate)?;
    }
    m.add_box([0.18, -2.10, 0.], [0.63, 0.26, 6.8], rim)?;
    m.add_box([0.08, 3.29, 0.], [0.36, 0.28, 6.84], rim)?;
    let apex = m.add_point([-3., 11.6, 0.])?;
    m.set_point_color(apex, rim)?;
    let mut corners = vec![];
    for (x, z) in [(0.23, 3.54), (0.23, -3.54), (-6.54, -3.54), (-6.54, 3.54)] {
        let pt = m.add_point([x, 3.4, z])?;
        m.set_point_color(pt, slate)?;
        corners.push(pt);
    }
    for i in 0..4 {
        m.add_triangle(corners[i], corners[(i + 1) % 4], apex)?;
    }
    m.add_box([-3., 11.8, 0.], [0.19, 2.6, 0.19], rim)?;
    Ok(m)
}

/// A single emissive arch with warm edges. Keep the centre uninterrupted
/// for the crossing, roughly ten pixels across at 720p.
fn window() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    panel(&mut m, -2., 1.5, 0.78, 1.5, rgb(255, 163, 54))?;
    panel(&mut m, 0.78, 1.5, 1.61, 0.95, rgb(255, 134, 28))?;
    panel(&mut m, 1.61, 0.95, 2., 0.17, rgb(254, 102, 19))?;
    m.set_surface_material(glow(2.4));
    Ok(m)
}

/// Faceted cards face east. Widths are half-extents in z.
fn panel(
    m: &mut Mesh,
    low: f32,
    bottom: f32,
    high: f32,
    top: f32,
    color: Color,
) -> EngineResult<()> {
    let mut points = vec![];
    for (y, z) in [(low, -bottom), (high, -top), (high, top), (low, bottom)] {
        let id = m.add_point([0., y, z])?;
        m.set_point_color(id, color)?;
        points.push(id);
    }
    m.add_face(&points)
}

fn silhouette() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let ink = rgb(9, 8, 15);
    for (lo, base, hi, top) in [
        (0., 0.4, 0.96, 0.28),
        (0.96, 0.28, 1.42, 0.42),
        (1.42, 0.42, 1.61, 0.18),
        (1.61, 0.18, 1.87, 0.25),
        (1.87, 0.25, 2.1, 0.095),
    ] {
        panel(&mut m, lo, base, hi, top, ink)?;
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    

    fn prototype() -> Warren {
        Warren::load(
            &solvane_base::repo::data().join("dungeons"),
            "underways",
        )
        .unwrap()
    }

    #[test]
    fn hangers_stop_in_rock_below_the_street() {
        let w = prototype();
        let v = View::locate(&w).unwrap();
        let from = v.sill + Y;
        let roof = anchor(&w, from, from + Y * 30.).unwrap();
        assert!(roof.y < 0. && w.open(roof.to_array()) < 0.);
        assert!(anchor(&w, from, from + Y * 0.5).is_err());
    }

    #[test]
    fn both_sides_see_the_same_amber_arch_between_the_rails() {
        let w = prototype();
        let view = View::locate(&w).unwrap();
        let eye = Vec3::new(-1455.33, -24.4, 3442.);
        assert_eq!(view.window, Vec3::new(-1550., -146., 3442.));
        assert!(view.in_view(eye) && view.in_view(view.window));
        let ray = (view.window - eye).normalize();
        let feet = eye - Y * 1.6;
        assert!(view.sighting(feet, eye, ray));
        assert!(!view.sighting(feet, eye, -ray));
        assert!(!view.sighting(feet + Z * 6., eye, ray));
        assert!(!view.sighting(feet, eye + Z * 2., ray));
        assert!(!view.sighting(feet, eye - Y * 0.34, ray));
        // The middle of an odd number of bays is clear of dock posts.
        let span = w.file().crossings.iter().find(|s| s.kind == SpanKind::Gantry).unwrap();
        assert_eq!((span.length() / 2.5).round() as u32 % 2, 1);
        for y in [-2., 0., 2.] {
            for z in [-1.5, 0., 1.5] {
                let target = view.window + Y * y + Z * z;
                assert!(w.clear_line(eye.to_array(), target.to_array()));
                assert!(w.clear_line(target.to_array(), eye.to_array()));
                // Both faces of the gantry's timber guards, with clearance
                // for the marble fragments extending in from both sides.
                for side in [-0.075, 0.075] {
                    let t = (view.sill.x + side - eye.x) / (target.x - eye.x);
                    let p = eye.lerp(target, t) - view.sill;
                    assert!(p.z.abs() < 0.6 && (0.55..1.07).contains(&p.y), "{p:?}");
                }
            }
        }
    }

    #[test]
    #[ignore = "slow: prepare light placements for all nine districts"]
    fn the_abyss_stays_dark_below_the_window() {
        let w = prototype();
        let view = View::locate(&w).unwrap();
        let spots = super::super::cave_spots(&w, &Default::default());
        assert!(!spots.is_empty());
        assert!(spots.iter().all(|s| s.at[1] > view.window.y
            || (s.at[2] - view.window.z).abs() > 12.
            || (s.at[0] + 1490.).abs() > 80.));
    }

    #[test]
    fn look_back_through_the_arch_from_the_keeper_floor() {
        let w = prototype();
        let view = View::locate(&w).unwrap();
        let at = Vec3::from_array(fixtures::SHUTTER_AT);
        let eye = at + Y * 1.6;
        let target = view.sill + Y * 0.8;
        let ray = (target - eye).normalize();
        assert!(view.reverse(at, eye, ray));
        assert!(w.clear_line(eye.to_array(), target.to_array()));
        assert!(!view.reverse(at, eye, -ray));
        assert!(!view.reverse(at + Y * 12., eye, ray));
        assert!(!view.reverse(at, eye + Z * 2., ray));
    }

    #[test]
    fn the_keeper_crosses_the_window_only_in_the_underways() {
        let w = prototype();
        let v = View::locate(&w).unwrap();
        for entry in w.town_entries() {
            assert!(!v.in_view(Vec3::from_array(entry.at) + Y * 1.6));
        }
        assert_eq!(window().unwrap().prepare().triangle_count(), 6);
        assert_eq!(silhouette().unwrap().prepare().triangle_count(), 10);
        assert!(crossing(0.).z > 1.9 && crossing(6.).z < -1.9);
        assert_eq!(crossing(4.), crossing(16.));
        let mut file = w.file().clone();
        file.id = "different_site".into();
        let other = Warren::new(file).unwrap();
        assert!(Prepared::prepare(&other, &mut vec![]).unwrap().is_none());
    }

    #[test]
    #[ignore = "slow: prepare the weathered parapet and exercise real world visibility"]
    fn a_single_moving_card_goes_dark_on_return_to_town() {
        let mut world = World::new();
        let mut entities = Vec::new();
        let w = prototype();
        let view = Prepared::prepare(&w, &mut vec![]).unwrap().unwrap();
        assert_eq!(view.meshes[2].triangle_count(), 6);
        assert_eq!(view.meshes[3].triangle_count(), 10);
        let water = std::sync::Arc::new(engine_waterfalls::WaterfallMaterial::register(&mut world).unwrap());
        let mut reveal = view.spawn(&mut world, &mut entities, water).unwrap();
        assert!(entities.len() > 4);
        let entities = &entities[..4];
        assert!(entities.iter().all(|id| world.is_unseen(*id)));
        let v = reveal.view;
        world.look_at_up(v.sill + Y * 1.6, v.window, Y);
        reveal.sync(&mut world, 0.).unwrap();
        assert!(entities.iter().all(|id| !world.is_unseen(*id)));
        let start = world.world_transform(entities[3]).unwrap();
        reveal.sync(&mut world, 4.).unwrap();
        assert_ne!(world.world_transform(entities[3]).unwrap(), start);
        for entry in w.town_entries() {
            world.look_at_up(Vec3::from_array(entry.at) + Y * 1.6, v.window, Y);
            reveal.sync(&mut world, 9.).unwrap();
            assert!(entities.iter().all(|id| world.is_unseen(*id)));
        }
    }
}
