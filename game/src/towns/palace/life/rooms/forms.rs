//! Dress forms that turn after whoever is in the Dressing Room, and come a
//! step nearer. Nobody has ever seen them do it: they only move while the
//! view is somewhere else.
use super::*;
use engine::flat;

/// Where they stand, from the middle of the room: a pair behind whoever
/// comes in at the door, the others along the walls.
const STANDS: [(f32, f32); 7] = [(-12.8, 3.9), (-12.8, -4.1), (-7.4, 12.4), (2.2, 13.2), (9.6, 12.6), (-5.2, -13.), (13., 1.8)];
/// Half the width of the view with something to spare: what is farther from
/// its middle than this is out of the picture, corners and all.
const VIEW_DEG: f32 = 66.;
/// They make their move this long after one has looked away (s).
const DARES_S: f32 = 0.45;
/// A step, how many of them at most, and what they keep from a body (m).
const STEP_M: f32 = 0.42;
const STEPS: f32 = 5.;
const SHY_M: f32 = 2.6;
/// As tall as whoever wears what is on them.
const SIZE: f32 = 1.1;

#[derive(Default)]
struct Form {
    home: Vec3,
    inward: Vec3,
    /// How far it has come out from the wall.
    out: f32,
    yaw: f32,
    unseen: f32,
    solid: Option<SolidsId>,
}

impl Form {
    fn foot(&self) -> Vec3 {
        self.home + self.inward * self.out
    }

    /// Its answer to somebody at `feet`, once nobody looks.
    fn dare(&mut self, feet: Vec3, k: usize) {
        let gap = flat::dist(self.home + self.inward * (self.out + STEP_M), feet);
        if gap > SHY_M && self.out < STEP_M * (STEPS - 0.5) {
            self.out += STEP_M;
        }
        // Not quite at one: some a little past, as if by chance.
        self.yaw = flat::yaw_to(self.foot(), feet) + [0., 7., -5., 3., -8., 5., 0.][k % 7];
    }

    fn retire(&mut self) {
        self.out = 0.;
        self.yaw = flat::yaw_of(self.inward);
    }
}

/// True when something of a man's height at `foot` cannot be in the view.
fn out_of_view(eye: Vec3, look: Vec3, foot: Vec3) -> bool {
    [0.3, 1.0, 1.7].into_iter().all(|y| (foot + Y * y - eye).angle_between(look) > VIEW_DEG.to_radians())
}

pub(super) struct Forms {
    cast: Cast,
    middle: Vec3,
    half: Vec3,
    forms: Vec<Form>,
}

impl Forms {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let room = &house.decks["dressing"];
        let middle = house.origin + room.center;
        let mesh = prop("dress_form")?;
        let mut cast = Cast::default();
        let mut forms = vec![];
        for (x, z) in STANDS {
            let inward = if z.abs() > x.abs() { Z * -z.signum() } else { X * -x.signum() };
            let mut form = Form { home: middle + vec(x, 0., z), inward, ..Form::default() };
            form.retire();
            cast.add(mesh.clone(), at(form.home).with_yaw_deg(form.yaw).with_scale(SIZE));
            forms.push(form);
        }
        Ok(Self { cast, middle, half: room.half, forms })
    }

    fn within(&self, p: Vec3) -> bool {
        let d = (p - self.middle).abs();
        d.x < self.half.x + 1. && d.z < self.half.z + 1. && d.y < 6.
    }
}

impl Part for Forms {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        self.cast.enter(world, 3)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let camera = world.camera();
        let (eye, look) = (camera.eye(), camera.target() - camera.eye());
        let guest = see.who.feet.filter(|feet| self.within(*feet));
        for (k, form) in self.forms.iter_mut().enumerate() {
            let hidden = out_of_view(eye, look, form.foot()) || eye.distance(self.middle) > 45.;
            form.unseen = if hidden { form.unseen + see.dt } else { 0. };
            let moves = form.unseen > DARES_S * (1. + 0.4 * (k % 3) as f32);
            if form.solid.is_some() && !moves {
                continue;
            }
            let before = form.foot();
            if moves {
                form.unseen = 0.;
                match guest {
                    Some(feet) => form.dare(feet, k),
                    None => form.retire(),
                }
            }
            let foot = form.foot();
            self.cast.put(world, k, at(foot).with_yaw_deg(form.yaw).with_scale(SIZE))?;
            if form.solid.is_none() || foot != before {
                if let Some(old) = form.solid.take() {
                    world.remove_solids(old);
                }
                form.solid = Some(world.add_solids(vec![Solid::post(foot, 0.26, 1.7)])?);
            }
        }
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(self.cast.all().collect())
    }

    fn leave(&mut self, world: &mut World) {
        for form in &mut self.forms {
            if let Some(id) = form.solid.take() {
                world.remove_solids(id);
            }
        }
        self.cast.leave(world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dress_form_comes_nearer_only_so_far_and_faces_its_guest() {
        let mut form = Form { home: Z * 14., inward: -Z, ..Form::default() };
        let guest = X * 3.;
        for k in 0..20 {
            form.dare(guest, 0);
            assert!(form.out <= STEP_M * STEPS + 1e-3, "step {k}: {}", form.out);
        }
        assert!(form.out > STEP_M);
        let ahead = Quat::from_rotation_y(form.yaw.to_radians()) * Z;
        assert!(ahead.dot((guest - form.foot()).normalize()) > 0.99);
        assert!(out_of_view(guest, Vec3::NEG_Z, form.foot()));
        assert!(!out_of_view(guest, Z, form.foot()));
    }
}
