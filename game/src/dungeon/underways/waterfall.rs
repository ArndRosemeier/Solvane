//! A spillway under the gantry. The signal keeper can see a crab
//! scuttle across the drain, lit from behind through the broken grate.
use super::{bad, glow, place, weather, View, Y, Z};
use crate::towns::landmarks::beam;
use engine::{parallel::Job, prelude::*};
use engine_waterfalls::{ActiveFall, PreparedFall, Waterfall, WaterfallMaterial};

const X: Vec3 = Vec3::X;
// Six metres of approach sheet fit in the trough under the walkway.
const LIP: Vec3 = Vec3::new(-1.48, -0.91, 4.65);

fn spill(v: View) -> Waterfall {
    let lip = v.sill + LIP;
    Waterfall {
        lip,
        direction: Vec2::NEG_X,
        width: 1.05,
        drop_m: lip.y - v.floor,
        speed: 1.37,
        seed: 3442,
    }
}

pub(super) struct Plan {
    sill: Vec3,
    recipe: Waterfall,
    fall: PreparedFall,
    meshes: [PreparedMesh; 3],
}

impl Plan {
    pub(super) fn prepare(v: View) -> EngineResult<Self> {
        let recipe = spill(v);
        let mut vent = Mesh::box_at([-0.095, -1.08, 0.], [0.09, 1.44, 6.84], rgb(178, 215, 223))?;
        vent.set_surface_material(glow(1.05));
        Ok(Self {
            sill: v.sill,
            recipe,
            fall: recipe.prepare()?,
            meshes: [gutter()?.prepare(), vent.prepare(), crab()?.prepare()],
        })
    }

    pub(super) fn spawn(
        self,
        world: &mut World,
        entities: &mut Vec<EntityId>,
    ) -> EngineResult<Scene> {
        let mut ids = Vec::new();
        let [gutter, vent, crab] = self.meshes;
        let ledge = self.sill + scuttle(4.).expect("the crab pauses in the gap");
        for (mesh, at) in [(gutter, self.sill), (vent, self.sill), (crab, ledge)] {
            let id = world.place_prepared(mesh, place(at))?;
            world.set_casts_shadow(id, false)?;
            world.set_unseen(id, true)?;
            entities.push(id);
            ids.push(id);
        }
        Ok(Scene {
            sill: self.sill,
            ids,
            recipe: self.recipe,
            water: WaterfallMaterial::register(world)?,
            ready: Some(self.fall),
            active: None,
            loading: None,
        })
    }
}

pub(super) struct Scene {
    sill: Vec3,
    ids: Vec<EntityId>,
    recipe: Waterfall,
    water: WaterfallMaterial,
    ready: Option<PreparedFall>,
    active: Option<ActiveFall>,
    loading: Option<Job<EngineResult<PreparedFall>>>,
}

impl Scene {
    pub(super) fn sync(
        &mut self,
        world: &mut World,
        seconds: f32,
        visible: bool,
    ) -> EngineResult<()> {
        if world.is_unseen(self.ids[0]) == visible {
            for id in &self.ids[..2] {
                world.set_unseen(*id, !visible)?;
            }
        }
        let crab = self.ids[2];
        let walk = if visible && world.camera().eye().y < self.sill.y - 6. {
            scuttle(seconds)
        } else {
            None
        };
        if world.is_unseen(crab) == walk.is_some() {
            world.set_unseen(crab, walk.is_none())?;
        }
        if !visible {
            if let Some(active) = self.active.take() {
                active.remove(world);
            }
            return Ok(());
        }
        if let Some(offset) = walk {
            world.set_place(crab, place(self.sill + offset))?;
        }
        // Unloading a fall consumes its handle, including the two spray
        // emitters. Re-bake on a worker only when a visitor comes back.
        if self.active.is_none() {
            if let Some(job) = &self.loading {
                if let Some(result) = job.poll() {
                    self.ready = Some(result.map_err(bad)??);
                    self.loading = None;
                }
            } else if let Some(fall) = self.ready.take() {
                self.active = Some(self.water.install(world, fall)?);
            } else {
                let fall = self.recipe;
                self.loading =
                    Some(Job::start("gantry spill", move || fall.prepare()).map_err(bad)?);
            }
        }
        Ok(())
    }
}

/// A quick sideways run, a pause in the gap, then back under the grating.
/// Use host time, so guests at different ends see one crossing.
fn scuttle(seconds: f32) -> Option<Vec3> {
    let t = (seconds.rem_euclid(17.) - 4.).abs();
    if t >= 4. {
        return None;
    }
    let stride = ((t - 0.6) / 3.4).max(0.);
    let z = 0.52 - 5.44 * stride * stride * (3. - 2. * stride);
    Some(Vec3::new(-0.49, -1.79 + 0.035 * (z * 16.).sin().abs(), z))
}

fn gutter() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let metal = rgb(73, 89, 85);
    let rim = rgb(181, 111, 58);
    let trough = LIP + X * 3.1;
    m.add_box(trough - Y * 0.19, [6.19, 0.17, 1.48], metal)?;
    m.add_box(trough + X * 3., [0.31, 0.91, 1.42], metal)?;
    // The sill below the vent carries the crab all the way into the
    // recess behind the northern shield. Keep everything below the deck.
    m.add_box([-0.29, -1.87, -1.3], [0.81, 0.13, 10.], rim)?;
    m.add_box([-0.75, -1.15, -4.98], [0.16, 1.54, 2.67], metal)?;
    for z in [-6.19, -3.76] {
        m.add_box([-0.32, -0.46, z], [0.99, 0.13, 0.15], rim)?;
    }
    for side in [-1., 1.] {
        let edge = trough + Z * 0.632 * side;
        m.add_box(edge, [6.2, 0.49, 0.18], metal)?;
        m.add_box(edge + Y * 0.26, [6.22, 0.12, 0.21], rim)?;
        for x in [-1.6, 2.75] {
            m.add_box(edge + X * x, [0.16, 1.14, 0.23], rim)?;
        }
        m.add_box([-0.09, -1.11, side * 3.44], [0.25, 1.57, 0.27], metal)?;
    }
    for i in -3..=3 {
        m.add_box([-0.17, -1.11, i as f32 * 0.96], [0.093, 1.57, 0.063], metal)?;
    }
    weather::metal().apply_scaled(&mut m, 1.94)?;
    Ok(m)
}

/// The claws, spread legs and copper rim must read from 150 metres.
fn crab() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let ink = rgb(47, 21, 17);
    let copper = rgb(175, 75, 35);
    let shell = Y * 0.32;
    m.add_box(shell, [0.38, 0.38, 0.78], ink)?;
    m.add_box(shell + Y * 0.13, [0.42, 0.16, 0.94], copper)?;
    for side in [-1., 1.] {
        let d = Z * side;
        for i in 0..3 {
            let leg = d * (0.32 + i as f32 * 0.16);
            let knee = leg + Y * 0.24;
            beam(&mut m, shell + d * 0.16, knee, 0.089, ink)?;
            beam(&mut m, knee, leg + d * 0.18, 0.075, ink)?;
        }
        let eye = d * 0.22 + Y * 0.66;
        beam(&mut m, shell + d * 0.15, eye, 0.08, ink)?;
        m.add_box(eye, [0.13, 0.15, 0.15], ink)?;
        let claw = Y * 0.61 + d * 0.88;
        beam(&mut m, shell + d * 0.35, claw, 0.145, ink)?;
        m.add_box(claw, [0.23, 0.24, 0.31], copper)?;
        for jaw in [-1., 1.] {
            beam(
                &mut m,
                claw + d * jaw * 0.13,
                claw + d * jaw * 0.092 + Y * 0.31,
                0.106,
                ink,
            )?;
        }
    }
    m.set_surface_material(glow(0.52));
    Ok(m)
}

#[test]
fn the_crab_crosses_the_grate_and_the_fall_clears_the_window() {
    let v = View {
        sill: Vec3::new(-1455.925, -26., 3442.),
        window: Vec3::new(-1550., -146., 3442.),
        floor: -212.,
    };
    let stream = spill(v);
    let at = stream.impact().unwrap();
    assert!(at.x < v.sill.x && (at.y - v.floor).abs() < 0.001);
    for p in [stream.lip, at] {
        assert!(p.z - v.window.z - stream.width > 1.5);
    }
    assert!(scuttle(10.).is_none());
    assert_eq!(scuttle(4.), scuttle(21.));
    assert_ne!(scuttle(1.), scuttle(4.));
    // From the tower, both shell and pincers are backed by the vent.
    for y in [0.13, 0.92] {
        let ray = v.sill + scuttle(4.).unwrap() + Y * y - v.window;
        let grate = v.window + ray * ((v.sill.x - 0.14 - v.window.x) / ray.x) - v.sill;
        assert!(grate.z.abs() < 3.42 && (-1.8..-0.36).contains(&grate.y));
    }
}
