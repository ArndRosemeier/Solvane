//! Beyond the five shutters there are two independent ways to the crown.
//! A helical public promenade winds around the suspended pendulum. The
//! damaged pair of wells crosses the same height in two flights.
use super::carving::*;
use super::*;

mod crown;
mod gallery;
mod spiral;

/// The floor of the shutters' gallery.
const BASE: f32 = 102.84;

pub(super) fn build(w: &mut Carving) -> EngineResult<()> {
    approach(w)?;
    gallery::build(w)?;
    // The landings of the two wells, whose collars end on them.
    let mut pane = Mesh::new();
    for (top, x, z) in [(Vec3::new(204., BASE, 374.), 6., 6.5), (Vec3::new(222., BASE + 16., 374.), 6., 6.)] {
        let plan = oblong(x, z);
        w.solid.add_box(top - Y * 0.4, Vec3::new(2. * x, 0.8, 2. * z), ivory())?;
        terrace(w, top, &plan, 0.8)?;
        pendant(w, &mut pane, top - Y * 0.8, &plan, 1, 4.6)?;
    }
    w.panes.push(pane);
    crown::build(w)?;
    spiral::build(w)
}

/// From the last terrace of the city to the first shutter.
fn approach(w: &mut Carving) -> EngineResult<()> {
    // The steps go over the handrail without cutting the original deck.
    for j in 0..10 {
        let at = Vec3::new(145.25 + 0.5 * j as f32, 101. + (j + 1) as f32 * 1.84 / 11., 384.);
        w.solid.add_box(at - Y * 0.15, Vec3::new(0.5, 0.3, 5.6), ivory())?;
        w.paving.add_box(at - Y * 0.15, Vec3::new(0.5, 0.3, 5.6), ivory())?;
        let nose = at + Vec3::new(-0.25, -0.05, 0.);
        rib(&mut w.gilt, &[(nose - Vec3::Z * 2.8, 0.035), (nose + Vec3::Z * 2.8, 0.035)], gold())?;
    }
    // Turn the corner past the surviving gables. Keep the final approach
    // inside the cheeks so a closed shutter cannot be skirted.
    let v = Vec2::new;
    let turn = [v(-2., -13.), v(3., -13.), v(3., 3.), v(-6., 3.), v(-6., -3.), v(-2., -3.)];
    let top = Vec3::new(156., BASE, 384.);
    for (x, z, dx, dz) in [(154.5, 384., 9., 6.), (156.5, 376., 5., 10.)] {
        w.solid.add_box(Vec3::new(x, BASE - 0.38, z), Vec3::new(dx, 0.76, dz), ivory())?;
    }
    terrace(w, top, &turn, 0.76)?;
    let at = |x: f32, z: f32| Vec3::new(x, BASE, z);
    balustrade(w, &[at(158.85, 377.2), at(158.85, 386.85), at(150.2, 386.85)])?;
    balustrade(w, &[at(158.85, 371.15), at(154.15, 371.15)])
}
