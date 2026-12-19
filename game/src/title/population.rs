//! A small lunar slide mounted on the fixed frame below the rotating band.
//! Pointer picking projects the very same stops used to build the brasswork.
use super::*;
use solvane_areas::overland_cells::Population;

#[derive(Default)]
pub(super) struct Slide {
    moon: Option<EntityId>,
    value: Population,
    pub(super) dragging: bool,
    changed: bool,
}

fn stop(t: f32) -> Vec3 {
    let theta = (t - 0.5) * 0.63;
    Vec3::new(0.0, 0.64, HEART.z) + Vec3::new(theta.sin(), 0., theta.cos()) * (BAND_R + 0.07)
}
fn step(n: u8) -> Vec3 {
    stop((n - 1) as f32 / (Population::MAX - 1) as f32)
}

impl Title {
    pub fn sync_population(&mut self, saved: Population) {
        if !self.slide.dragging {
            self.slide.value = saved;
        }
    }

    /// Commit once on release, never write options on every frame of a drag.
    pub fn take_population(&mut self) -> Option<Population> {
        (!self.slide.dragging && std::mem::take(&mut self.slide.changed))
            .then_some(self.slide.value)
    }

    pub(super) fn build_slide(
        &mut self,
        world: &mut World,
        brass: CustomMaterialId,
    ) -> EngineResult<()> {
        let mut frame = Mesh::new();
        let metal = brass_colour();
        let mut rod = |a: Vec3, b: Vec3, r| -> EngineResult<()> {
            frame.append_translated(
                &Shape::cylinder(
                    (a + b) * 0.5,
                    (b - a).normalize(),
                    r,
                    (b - a).length(),
                    12,
                    metal,
                )?,
                Vec3::ZERO,
            )?;
            Ok(())
        };
        for i in 1..Population::MAX {
            rod(step(i), step(i + 1), 0.018)?;
        }
        for i in 1..=Population::MAX {
            let at = step(i);
            let d = Vec3::Y
                * if i == 1 || i == Population::MAX {
                    0.094
                } else {
                    0.05
                };
            rod(at - d, at + d, 0.012)?;
        }
        for at in [step(1), step(Population::MAX)] {
            let foot = Vec3::new(at.x.signum() * 1.24, at.y, 2.);
            rod(foot, at, 0.036)?;
            rod(foot + Vec3::Y * 0.34, at, 0.019)?;
        }
        for at in [step(1), step(Population::MAX)] {
            for dy in [-0.094, 0.094] {
                frame
                    .append_translated(&Shape::ball(Vec3::ZERO, 0.03, metal)?, at + Vec3::Y * dy)?;
            }
        }
        let id = self.spawn(world, frame, Vec3::ZERO, 0.)?;
        world.set_custom_material(id, brass)?;
        let material = world.add_material(
            CustomMaterial::new("title_wild_moon", lit(MOON_WGSL))
                .param(0, [0.26, 0.87, 1.0, 0.85]),
        )?;
        // A row of moonstone pins makes the stops readable in shadow.
        let mut pins = Mesh::new();
        for n in 1..=Population::MAX {
            pins.append_translated(
                &Shape::ball(Vec3::ZERO, 0.021, rgb(220, 210, 160))?,
                step(n) + Vec3::Z * 0.018,
            )?;
        }
        let studs = self.spawn(world, pins, Vec3::ZERO, 0.)?;
        world.set_custom_material(studs, material)?;
        let moon = self.spawn(
            world,
            Shape::ball(Vec3::ZERO, 0.097, rgb(148, 235, 255))?,
            step(self.slide.value.into()),
            0.,
        )?;
        world.set_custom_material(moon, material)?;
        let rim = world.spawn(torus(0.119, 0.014, 32, 8, metal)?);
        world.set_custom_material(rim, brass)?;
        world.attach(rim, moon, Place::new(0., 0., 0.).with_pitch_deg(73.))?;
        self.entities.push(rim);
        self.slide.moon = Some(moon);
        Ok(())
    }

    pub(super) fn slide_input(
        &mut self,
        world: &mut World,
        frame: &Frame,
        words: f32,
        age: f32,
    ) -> EngineResult<bool> {
        use engine::egui::{CursorIcon, Key};
        let Some(moon) = self.slide.moon else {
            return Ok(false);
        };
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.);
        let size = ui.size();
        let project = |p| {
            world
                .screen_point(self.at(p), size.x, size.y)
                .map(|q| pos2(q.x, q.y))
        };
        let (Some(a), Some(b), Some(mid)) = (
            project(step(1)),
            project(step(Population::MAX)),
            project(stop(0.5)),
        ) else {
            return Ok(false);
        };
        let enabled = self.listening && self.leaving.is_none() && age >= INTRO_S;
        let hit = Rect::from_two_pos(a, b)
            .union(Rect::from_center_size(mid, vec2(1., 1.)))
            .expand(26.);
        let pointer = ui.pointer();
        let contact = enabled.then(|| ui.hit_rect("orrery-density", hit));
        let hover = contact.as_ref().is_some_and(|h| h.hovered);
        let down = contact.as_ref().is_some_and(|h| h.pressed);
        // Skin hits resolve a frame later. A release must commit the last
        // drag position even if the pointer has already left the rail.
        let adjust = down || (!self.slide.dragging && contact.is_some_and(|h| h.clicked));
        let captured = enabled && (self.slide.dragging || adjust);
        let delta = frame.ui.ctx().input(|i| {
            i.key_pressed(Key::Plus) as i8 + i.key_pressed(Key::Equals) as i8
                - i.key_pressed(Key::Minus) as i8
        });
        let mut next = u8::from(self.slide.value);
        if adjust {
            if let Some(q) = pointer {
                next = (1..=Population::MAX)
                    .min_by_key(|&n| {
                        project(step(n))
                            .map_or(u32::MAX, |p| ((p.x - q.x).abs() * 100.).round() as u32)
                    })
                    .unwrap_or(next);
            }
        } else if enabled && delta != 0 {
            next = next.saturating_add_signed(delta).clamp(1, Population::MAX);
        }
        if hover || captured {
            frame.ui.ctx().set_cursor_icon(if captured {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
        }
        self.slide.dragging = down;
        self.slide.changed |= next != u8::from(self.slide.value);
        self.slide.value = next.into();
        let at = self.at(step(next));
        world.set_place(moon, Place::new(at.x, at.y, at.z).with_yaw_deg(self.turn))?;
        if words > 0. {
            ui.label_faded(
                pos2(mid.x, mid.y - 44.),
                Align2::CENTER_CENTER,
                &format!("Mob density  ·  {next}×"),
                "banner",
                words,
            );
            if hover || captured {
                ui.label_faded(
                    pos2(mid.x, mid.y + 46.),
                    Align2::CENTER_CENTER,
                    "Drag the moon or use − / +     ·     Starter hunts stay the same",
                    "banner_sub",
                    words,
                );
            }
        }
        world.report("wilderness_density", next as u32);
        Ok(captured || hover)
    }
}
