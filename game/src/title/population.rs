//! Three detents on a rack beneath the orrery. Text lives on the same
//! moon-glass as the menu. Only the projected hit area uses screen space.
use super::*;
use solvane_areas::overland_cells::Population;

const SPACING: f32 = 0.79;
const Z: f32 = HEART.z + BAND_R + 0.065;
const RAIL: f32 = 0.415;
const LABEL: f32 = 0.662;

#[derive(Default)]
pub(super) struct Slide {
    carriage: Option<EntityId>,
    plates: Vec<CustomMaterialId>,
    value: Population,
    x: f32,
    velocity: f32,
    pub(super) dragging: bool,
    changed: bool,
}

fn stop(value: Population) -> f32 {
    (value as u8 as f32 - 1.) * SPACING
}

fn cylinder(
    m: &mut Mesh,
    p: Vec3,
    axis: Vec3,
    radius: f32,
    len: f32,
    color: Color,
) -> EngineResult<()> {
    m.append_translated(
        &Shape::cylinder(p, axis, radius, len, 24, color)?,
        Vec3::ZERO,
    )
}

/// A dark recessed housing, two turned axles, cast end bearings and the
/// brass collars at which the carriage locks. All fixed parts share a mesh.
fn housing() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let gold = rgb(227, 174, 85);
    let bronze = rgb(126, 67, 33);
    let iron = rgb(29, 34, 45);
    m.add_box((0., 0.51, -0.07), (2.43, 0.56, 0.12), bronze)?;
    m.add_box((0., RAIL, -0.004), (2.36, 0.29, 0.022), iron)?;
    m.add_box((0., 0.88, -0.07), (1.69, 0.236, 0.12), gold)?;
    for y in [0.246, 0.555, 0.778] {
        cylinder(&mut m, Vec3::new(0., y, 0.), Vec3::X, 0.018, 2.45, gold)?;
    }
    for y in [RAIL - 0.052, RAIL + 0.052] {
        cylinder(&mut m, Vec3::new(0., y, 0.065), Vec3::X, 0.021, 2.26, gold)?;
    }
    for side in [-1., 1.] {
        let x = 1.13 * side;
        // Legs of the orrery stand a little behind the case.
        let leg = (BAND_R - 0.15) * 22.5_f32.to_radians().sin();
        let depth = (BAND_R - 0.15) * 22.5_f32.to_radians().cos() + HEART.z - Z;
        let arm = Vec3::new(leg * side - x, 0., depth);
        cylinder(
            &mut m,
            Vec3::new(x, RAIL, 0.) + arm * 0.5,
            arm.normalize(),
            0.068,
            arm.length(),
            bronze,
        )?;
        let p = Vec3::new(x, RAIL, 0.072);
        cylinder(&mut m, p, Vec3::Z, 0.135, 0.165, bronze)?;
        cylinder(&mut m, p + Vec3::Z * 0.09, Vec3::Z, 0.108, 0.035, gold)?;
        cylinder(&mut m, p + Vec3::Z * 0.112, Vec3::Z, 0.082, 0.018, iron)?;
        cylinder(
            &mut m,
            p + Vec3::Z * 0.13,
            Vec3::Z,
            0.045,
            0.035,
            brass_colour(),
        )?;
        m.add_box((x, RAIL, 0.22), (0.058, 0.012, 0.006), iron)?;
        for y in [0.284, 0.534, 0.772] {
            m.append_translated(
                &Shape::ball(Vec3::ZERO, 0.026, gold)?,
                Vec3::new(1.19 * side, y, 0.02),
            )?;
        }
    }
    for value in Population::ALL {
        let x = stop(value);
        for dx in [-0.135, 0.135] {
            cylinder(
                &mut m,
                Vec3::new(x + dx, RAIL, 0.066),
                Vec3::Y,
                0.016,
                0.156,
                brass_colour(),
            )?;
        }
        m.add_box((x, RAIL, 0.014), (0.048, 0.226, 0.018), gold)?;
    }
    Ok(m)
}

/// Turned handpiece with an inset moonstone and a knurled outer wheel.
fn handpiece() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let gold = rgb(238, 185, 90);
    for (z, r, len, color) in [
        (0., 0.11, 0.105, brass_colour()),
        (0.072, 0.113, 0.063, rgb(67, 36, 23)),
        (0.107, 0.105, 0.02, gold),
        (0.12, 0.083, 0.02, rgb(24, 32, 43)),
    ] {
        cylinder(&mut m, Vec3::Z * z, Vec3::Z, r, len, color)?;
    }
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.;
        let ray = Vec3::new(a.sin(), a.cos(), 0.);
        cylinder(
            &mut m,
            ray * 0.115 + Vec3::Z * 0.071,
            ray,
            0.017,
            0.032,
            gold,
        )?;
    }
    Ok(m)
}

impl Title {
    pub fn sync_population(&mut self, saved: Population) {
        if !self.slide.dragging {
            self.slide.value = saved;
        }
    }

    pub fn take_population(&mut self) -> Option<Population> {
        (!self.slide.dragging && std::mem::take(&mut self.slide.changed))
            .then_some(self.slide.value)
    }

    pub(super) fn build_slide(
        &mut self,
        world: &mut World,
        brass: CustomMaterialId,
    ) -> EngineResult<()> {
        let case = self.spawn(world, housing()?, Vec3::Z * Z, 0.)?;
        world.set_custom_material(case, brass)?;
        for (i, pic) in self.pictures.density.iter().enumerate() {
            let (x, y, w, h) = if i == 0 {
                (0., 0.88, 1.65, 0.208)
            } else {
                (stop(Population::ALL[i - 1]), LABEL, SPACING - 0.02, 0.2)
            };
            let mat = plate_material(world, format!("title_density_{i}"), 0.1, 0.46 * i as f32)?;
            let id = world.spawn(panel(w, h, pic, 0.)?);
            world.attach(id, case, Place::new(x, y, 0.005))?;
            world.set_custom_material(id, mat)?;
            self.entities.push(id);
            if i > 0 {
                self.slide.plates.push(mat);
            }
        }
        self.slide.x = stop(self.slide.value);
        let id = world.spawn(handpiece()?);
        world.set_custom_material(id, brass)?;
        world.attach(id, case, carriage(self.slide.x))?;
        self.entities.push(id);
        self.slide.carriage = Some(id);
        let mat = world.add_material(
            CustomMaterial::new("title_selector", lit(MOON_WGSL)).param(0, [0.19, 0.83, 1., 0.68]),
        )?;
        let stone = world.spawn(Shape::ball(Vec3::ZERO, 0.069, rgb(115, 224, 255))?);
        world.set_custom_material(stone, mat)?;
        world.attach(stone, id, Place::new(0., 0., 0.122))?;
        self.entities.push(stone);
        Ok(())
    }

    pub(super) fn slide_input(
        &mut self,
        world: &mut World,
        frame: &Frame,
        age: f32,
    ) -> EngineResult<bool> {
        use engine::egui::{CursorIcon, Key};
        let Some(id) = self.slide.carriage else {
            return Ok(false);
        };
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.);
        let size = ui.size();
        let project = |x, y, z| {
            world
                .screen_point(self.at(Vec3::new(x, y, Z + z)), size.x, size.y)
                .map(|q| pos2(q.x, q.y))
        };
        let (Some(a), Some(b)) = (
            project(-1.19, LABEL + 0.1, 0.),
            project(1.19, RAIL - 0.13, 0.22),
        ) else {
            return Ok(false);
        };
        let enabled = self.listening && self.leaving.is_none() && age >= INTRO_S;
        let hit = Rect::from_two_pos(a, b).expand(4.);
        let contact = enabled.then(|| ui.hit_rect("orrery-density", hit));
        let hover = contact.as_ref().is_some_and(|h| h.hovered);
        let down = contact.as_ref().is_some_and(|h| h.pressed);
        let adjust = down || (!self.slide.dragging && contact.is_some_and(|h| h.clicked));
        let captured = enabled && (self.slide.dragging || adjust);
        let delta = frame.ui.ctx().input(|i| {
            i.key_pressed(Key::Plus) as i8 + i.key_pressed(Key::Equals) as i8
                - i.key_pressed(Key::Minus) as i8
        });
        let pointed = ui.pointer().and_then(|q| {
            Population::ALL.into_iter().min_by_key(|&v| {
                project(stop(v), LABEL, 0.).map_or(u32::MAX, |p| ((p.x - q.x).abs() * 100.) as u32)
            })
        });
        if hover || captured {
            frame.ui.ctx().set_cursor_icon(if captured {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
        }
        let next = if adjust {
            pointed.unwrap_or(self.slide.value)
        } else if enabled && delta != 0 {
            Population::ALL[(self.slide.value as i8 + delta).clamp(0, 2) as usize]
        } else {
            self.slide.value
        };
        self.slide.dragging = down;
        self.slide.changed |= next != self.slide.value;
        self.slide.value = next;
        let target = stop(next);
        if self.slide.x != target || self.slide.velocity != 0. {
            glide(
                &mut self.slide.x,
                &mut self.slide.velocity,
                target,
                490.,
                frame.dt.min(0.1),
            );
            if (self.slide.x - target).abs() < 0.0005 && self.slide.velocity.abs() < 0.01 {
                self.slide.x = target;
                self.slide.velocity = 0.;
            }
            world.set_place(id, carriage(self.slide.x))?;
        }
        for (value, &mat) in Population::ALL.into_iter().zip(&self.slide.plates) {
            let glow = if value == next {
                0.86
            } else if hover && Some(value) == pointed {
                0.34
            } else {
                0.
            };
            world.set_material_param(mat, 0, [glow, value as u8 as f32, 0., 0.])?;
        }
        world.report("wilderness_density", next as u32);
        Ok(captured || hover)
    }
}

fn carriage(x: f32) -> Place {
    Place::new(x, RAIL, 0.08).with_roll_deg(-x * 425.)
}
