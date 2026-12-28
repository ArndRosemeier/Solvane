//! The pilot sights the actual fires at Solkara. Only the unexplained
//! third glimmer is local to the inspection pier.
use super::*;
use crate::towns::landmarks::{Instrument, Motion};

const RADIUS: f32 = 4.45;
const FORK_Z: f32 = DIAL.z + 1.59;

impl Instrument {
    /// The third light is an image in the low sight. Its mesh lies out at sea
    /// for parallax, but only an observer behind the fork can see it.
    pub(in crate::towns::landmarks) fn sync_sight(self, world: &mut World, id: EntityId, tide: Option<f32>) -> EngineResult<()> {
        let Self::Glimmer(pier) = self else { return Ok(()) };
        let eye = world.camera().eye() - pier;
        let seen = tide.is_some_and(|t| t > Self::FIRST_LIGHT)
            && CHAMBER.contains(eye.x, eye.z)
            && eye.z <= FORK_Z
            && (ROOM..ROOM + HEADROOM).contains(&eye.y);
        world.set_unseen(id, !seen)
    }
}

fn boss(mesh: &mut Mesh, p: Vec3, r: f32, h: f32, dye: Color) -> EngineResult<()> {
    add_cylinder(mesh, &Mat4::from_translation(p), v(r * 2., h, r * 2.), dye)
}

#[test]
fn the_third_glimmer_is_only_visible_from_the_low_sight() {
    use crate::towns::landmarks::{Here, Moment, TownMaterials};

    let pier = v(87., -2., 360.);
    let mark = WINDOW_MARK + Vec3::Y * EYE;
    let sea = mark.with_z(WINDOW + 9.);
    let mut art = Art::default();
    Section {
        at: pier,
        art: &mut art,
        stone: Mesh::new(),
        paving: Mesh::new(),
        trim: Mesh::new(),
        glow: Mesh::new(),
    }.dial(v(30., 10., 480.)).unwrap();
    let mut world = World::new();
    world.look_at_up(pier + sea, pier + mark, Vec3::Y);
    let mut here = Here::default();
    let mut cache = TownMaterials::default();
    while !art.spawn_some(&mut world, &mut here, &mut cache, 1).unwrap() {}
    assert_eq!(here.wheels.len(), 2);
    let light = here.wheels.iter_mut().find(|w| matches!(w.motion, Motion::Dial(Instrument::Glimmer(_)))).unwrap();
    assert!(world.is_unseen(light.id), "no flash before the first snapshot");
    for (eye, t, visible) in [
        (sea, 1., false), // already open on reload
        (mark, 0., false),
        (mark, Instrument::FIRST_LIGHT, false),
        (mark, 0.62, true),
        (mark, 1., true),
        (sea, 1., false),
        (mark.with_y(ROOM - 0.1), 1., false),
        (mark.with_y(ROOM + HEADROOM), 1., false),
        (mark.with_x(OUTER - 0.1), 1., false),
        (mark.with_z(FORK_Z + 0.1), 1., false),
        (mark, 1., true),
    ] {
        world.look_at_up(pier + eye, pier + DIAL, Vec3::Y);
        light.advance(&mut world, 0., t, Moment::default()).unwrap();
        assert_eq!(!world.is_unseen(light.id), visible, "eye {eye:?}, dial {t}");
    }
}

impl Section<'_> {
    pub(super) fn pilot_lamp(&mut self, p: Vec3, lit: bool) -> EngineResult<()> {
        for (dy, r, h, dye) in [
            (0., 0.26, 0.12, bronze()),
            (0.53, 0.29, 0.09, bronze()),
            (0.62, 0.21, 0.09, patina()),
            (0.71, 0.12, 0.13, gold()),
        ] {
            boss(&mut self.trim, p + Vec3::Y * dy, r, h, dye)?;
        }
        for i in 0..6 {
            let (x, z) = (TAU * i as f32 / 6.).sin_cos();
            block(&mut self.trim, p + v(x * 0.2, 0.11, z * 0.2), v(0.04, 0.42, 0.04), bronze())?;
        }
        boss(&mut self.glow, p + Vec3::Y * 0.12, 0.18, 0.41, rgb(255, 156, 49))?;
        if lit {
            self.art.lanterns.push(self.at + p + Vec3::Y * 0.3);
        }
        Ok(())
    }

    pub(super) fn fork(mesh: &mut Mesh, foot: Vec3, across: Vec3, width: f32) -> EngineResult<()> {
        let neck = foot + Vec3::Y * width * 1.2;
        beam(mesh, foot, neck, width * 0.54, bronze())?;
        boss(mesh, neck - Vec3::Y * width * 0.24, width * 0.4, width * 0.2, gold())?;
        for sign in [-1., 1.] {
            let knee = neck + (across * sign * 0.77 + Vec3::Y * 0.48) * width;
            let tip = neck + (across * sign + Vec3::Y * 1.55) * width;
            beam(mesh, neck, knee, width * 0.33, bronze())?;
            beam(mesh, knee, tip, width * 0.29, gold())?;
        }
        Ok(())
    }

    pub(super) fn sight(&mut self, beacon: Vec3) -> EngineResult<()> {
        let aim = bearing(BENCH, beacon, 4.);
        let centre = v(aim.x, CLEARANCE + 4.8, aim.z);
        let base = v(aim.x, CLEARANCE, aim.z);
        self.masonry(base, v(9.1, 0.78, 1.32), ashlar())?;
        for side in [-1., 1.] {
            let p = base + Vec3::X * (side * 3.63);
            self.masonry(p, v(1.42, 2.45, 1.55), shadow())?;
            for (dy, w, h) in [(0., 1.7, 0.48), (1.95, 1.65, 0.28), (2.23, 1.51, 0.24)] {
                block(&mut self.stone, p + Vec3::Y * dy, v(w, h, w), coping())?;
            }
            boss(&mut self.trim, p + Vec3::Y * 2.45, 0.56, 0.23, bronze())?;
        }
        self.solar_rim(centre)?;
        // Leave the fire just clear of the lead's tip, even in silhouette.
        let top = centre + Vec3::Y * (RADIUS - 0.3);
        let tip = aim + Vec3::Y * 0.1;
        beam(&mut self.trim, top, tip, 0.05, bronze())?;
        for k in 0..8 {
            let r = 0.035 + (4 - (k as i32 - 4).abs()) as f32 * 0.042;
            boss(&mut self.trim, tip + Vec3::Y * (0.12 * k as f32), r, 0.125, gold())?;
        }
        // The small hood faces back into the shelter.
        let lamp = base + v(0., 0.78, -0.5);
        self.pilot_lamp(lamp, true)?;
        block(&mut self.trim, lamp + Vec3::Z * 0.24, v(0.68, 0.83, 0.095), patina())?;
        self.footmark(BENCH)?;
        let seat = BENCH + Vec3::X * 3.1;
        for side in [-1., 1.] {
            let leg = seat + Vec3::Z * side * 0.92;
            block(&mut self.stone, leg, v(0.59, 0.44, 0.33), shadow())?;
            block(&mut self.stone, leg, v(0.81, 0.13, 0.52), coping())?;
        }
        self.solid(seat, v(0.85, 0.64, 2.6));
        for i in -1..=1 {
            block(&mut self.trim, seat + v(0.28 * i as f32, 0.44, 0.), v(0.265, 0.17, 2.6), bronze())?;
        }
        Ok(())
    }

    fn solar_rim(&mut self, centre: Vec3) -> EngineResult<()> {
        const N: usize = 64;
        for i in 0..N {
            let angle = TAU * i as f32 / N as f32;
            let frame = Mat4::from_translation(centre) * Mat4::from_rotation_z(angle);
            let tint = bronze().lerp(patina(), ((i * 13 + 5) % 17) as f32 * 0.044);
            let band = |r| frame * Mat4::from_translation(Vec3::Y * r);
            // Neighbours overlap: every other plate stands a finger prouder.
            let depth = 0.62 + (i % 2) as f32 * 0.014;
            add_box(&mut self.trim, &band(RADIUS - 0.39), v(0.48, 0.78, depth), tint)?;
            for r in [RADIUS - 0.4, RADIUS + 0.33] {
                add_box(&mut self.trim, &band(r), v(0.49, 0.08, 0.73), gold())?;
            }
            if i % 4 == 0 {
                add_box(&mut self.trim, &band(RADIUS - 0.42), v(0.095, 0.82, 0.75), bronze())?;
                add_box(&mut self.trim, &band(RADIUS - 0.075), v(0.17, 0.15, 0.84), gold())?;
                if angle.cos() > -0.15 {
                    for k in 0..4 {
                        let w = 0.39 - k as f32 * 0.097;
                        let h = if i % 8 == 0 { 0.28 } else { 0.17 };
                        add_box(&mut self.trim, &band(RADIUS + 0.41 + h * k as f32), v(w, h, w), gold())?;
                    }
                }
            }
        }
        Ok(())
    }

    fn footmark(&mut self, p: Vec3) -> EngineResult<()> {
        for i in 0..16 {
            let (x, z) = (TAU * i as f32 / 16.).sin_cos();
            let axis = v(x, 0., z);
            let r = if i % 4 == 0 { 0.65 } else { 0.51 };
            beam(&mut self.trim, p + axis * 0.32, p + axis * r, 0.035, gold())?;
        }
        Ok(())
    }

    pub(super) fn dial(&mut self, temple: Vec3) -> EngineResult<()> {
        self.footmark(WINDOW_MARK)?;
        let axis = DIAL + Vec3::Z * 0.5;
        for (y, r, h, dye) in [
            (-2., 0.39, 1.49, patina()),
            (-0.51, 1.08, 0.18, bronze()),
            (-0.33, 1., 0.14, patina()),
            (-0.19, 0.34, 0.24, bronze()),
            (0.05, 0.24, 0.11, gold()),
        ] {
            boss(&mut self.trim, axis + Vec3::Y * y, r, h, dye)?;
        }
        for i in 0..56 {
            let (x, z) = (TAU * i as f32 / 56.).sin_cos();
            let r = if i % 7 == 0 { 0.41 } else { 0.79 };
            let p = axis - Vec3::Y * 0.18;
            let d = v(x, 0., z);
            beam(&mut self.trim, p + d * r, p + d * 0.98, 0.03, gold())?;
        }
        let aim = bearing(WINDOW_MARK, temple, FORK_Z);
        let hub = axis + Vec3::Y * 0.16;
        let foot = aim - Vec3::Y * 0.47 - hub;
        let mut hand = Mesh::new();
        beam(&mut hand, Vec3::ZERO, foot, 0.14, gold())?;
        beam(&mut hand, Vec3::ZERO, DIAL - hub, 0.13, bronze())?;
        boss(&mut hand, DIAL - hub - Vec3::Y * 0.08, 0.14, 0.16, patina())?;
        Self::fork(&mut hand, foot, Vec3::X, 0.22)?;
        hand.set_surface_material(SurfaceMaterial::METAL.with_variation(71., 3.5));
        self.art.animate(
            hand,
            Place { position: self.at + hub, ..Place::default() },
            Motion::Dial(Instrument::Hand),
        );

        // Just beyond the sea window, well above the waterline. The surveyed
        // ray through the fork conceals it in the true fire until it parts.
        let start = bearing(WINDOW_MARK, temple, WINDOW + 6.);
        let mut light = Mesh::new();
        for (dy, r, h) in [(-0.09, 0.07, 0.16), (-0.15, 0.023, 0.39), (-0.27, 0.014, 0.08)] {
            boss(&mut light, Vec3::Y * dy, r, h, rgb(255, 171, 83))?;
        }
        light.set_surface_material(SurfaceMaterial {
            emission: 4.2,
            ..SurfaceMaterial::DEFAULT
        });
        self.art.animate(
            light,
            Place { position: self.at + start, ..Place::default() },
            Motion::Dial(Instrument::Glimmer(self.at)),
        );
        Ok(())
    }
}
