//! Two strokes on the market bell, repeating until the pressure falls.
//! The flume gear and the growers' luminous cap stay raised after the repair.
use super::sluice::{brass, bronze, casting, patina};
use super::{hoist, place, Host, FLUMES, GROWERS, SIGNAL, SIGNAL_AT, Y, Z};
use crate::dungeon::{add_turned_box, glow};
use engine::prelude::*;

#[derive(engine_shelf::Keep)]
pub(super) struct Parts {
    frame: PreparedMesh,
    bowl: PreparedMesh,
    signals: [PreparedMesh; 2],
    chime: Sound,
}

pub(super) struct Bell {
    bowl: EntityId,
    signals: [EntityId; 2],
    shown: Option<usize>,
    chime: Sound,
    next: f32,
    stroke: u8,
}

const AXLE: Vec3 = Vec3::new(SIGNAL_AT[0], SIGNAL_AT[1] + 3.19, SIGNAL_AT[2]);
const X: Vec3 = Vec3::X;

impl Parts {
    pub(super) fn prepare(solids: &mut Vec<(Place, Vec3)>) -> EngineResult<Self> {
        let mut frame = Mesh::new();
        // Keep the bracket east of the cut and clear of the ladder to the south.
        let mut bowl = Mesh::new();
        for sign in [-1., 1.] {
            let at = Z * sign * 0.68;
            solids.push((place(AXLE + at - Y * 1.57), Vec3::new(0.095, 1.75, 0.1)));
            frame.add_box(at - Y * 1.57, [0.19, 3.5, 0.2], patina())?;
            for y in [-3.02, -2.74, -1.2, -0.07, 0.12] {
                frame.add_box(at + Y * y, [0.29, 0.107, 0.31], brass())?;
            }
            frame.append_translated(&Mesh::ball(at + Y * 0.31, 0.13, brass())?, Vec3::ZERO)?;
        }
        frame.add_box(Y * 0.18, [0.24, 0.14, 1.68], bronze())?;
        frame.append_translated(
            &Mesh::cylinder(Vec3::ZERO, Z, 0.08, 1.86, 12, brass())?,
            Vec3::ZERO,
        )?;
        let disc = |y, radius, depth, colour| Mesh::cylinder(-Y * y, Y, radius, depth, 24, colour);
        for (y, r, depth, c) in [
            (0.08, 0.115, 0.27, bronze()),
            (0.21, 0.275, 0.13, brass()),
            (0.36, 0.328, 0.25, bronze()),
            (0.5, 0.352, 0.071, brass()),
            (0.58, 0.378, 0.1, bronze()),
            (0.67, 0.42, 0.09, bronze()),
            (0.75, 0.488, 0.09, brass()),
            (0.89, 0.053, 0.24, patina()),
        ] {
            bowl.append_translated(&disc(y, r, depth, c)?, Vec3::ZERO)?;
        }
        bowl.append_translated(&Mesh::ball(-Y * 1.03, 0.095, brass())?, Vec3::ZERO)?;
        Ok(Self {
            frame: casting(frame)?,
            bowl: casting(bowl)?,
            signals: [emblem(true)?, emblem(false)?],
            chime: hoist::strike(494., 0.65)?,
        })
    }

    pub(super) fn spawn(self, world: &mut World, ids: &mut Vec<EntityId>) -> EngineResult<Bell> {
        let stand = world.place_prepared(self.frame, place(AXLE))?;
        let bowl = world.place_prepared(self.bowl, place(AXLE))?;
        ids.extend([stand, bowl]);
        let [gear, cap] = self.signals;
        let mut mount = |mesh| -> EngineResult<_> {
            let id = world.place_prepared(mesh, place(AXLE + Y * 0.89))?;
            world.set_unseen(id, true)?;
            world.set_casts_shadow(id, false)?;
            ids.push(id);
            Ok(id)
        };
        Ok(Bell {
            bowl,
            signals: [mount(gear)?, mount(cap)?],
            shown: None,
            chime: self.chime,
            next: 0.,
            stroke: 0,
        })
    }
}

/// Read the choice by silhouette even with the lamps turned down.
fn emblem(gear: bool) -> EngineResult<PreparedMesh> {
    let bright = if gear {
        rgb(255, 158, 42)
    } else {
        rgb(69, 245, 204)
    };
    let mut m = Mesh::new();
    m.add_box(-Y * 0.43, [0.155, 0.53, 0.11], brass())?;
    if gear {
        m.append_translated(
            &Mesh::cylinder(Vec3::ZERO, Z, 0.416, 0.14, 24, bright)?,
            Vec3::ZERO,
        )?;
        m.append_translated(
            &Mesh::cylinder(Vec3::ZERO, Z, 0.16, 0.18, 12, patina())?,
            Vec3::ZERO,
        )?;
        for i in 0..10 {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 10.).sin_cos();
            let axis = X * c + Y * s;
            add_turned_box(
                &mut m,
                axis * 0.45,
                [axis, Z.cross(axis), Z],
                Vec3::new(0.1, 0.06, 0.061),
                bright,
            )?;
        }
    } else {
        m.add_box(Vec3::ZERO, [0.17, 0.59, 0.17], bright)?;
        for (y, radius) in [(0.01, 0.58), (0.12, 0.49), (0.23, 0.36), (0.34, 0.19)] {
            m.append_translated(
                &Mesh::cylinder(Y * y, Y, radius, 0.12, 20, bright)?,
                Vec3::ZERO,
            )?;
        }
    }
    m.set_surface_material(glow(1.05));
    Ok(m.prepare())
}

impl Bell {
    pub(super) fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        if !host.mechanism_open(SIGNAL) {
            return Ok(());
        }
        let choice = [FLUMES, GROWERS]
            .iter()
            .position(|id| host.mechanism_open(id));
        if choice != self.shown {
            for (i, &id) in self.signals.iter().enumerate() {
                world.set_unseen(id, choice != Some(i))?;
            }
            self.shown = choice;
            world.set_place(self.bowl, place(AXLE))?;
        }
        if choice.is_some() || world.camera().eye().distance_squared(AXLE) > 40. * 40. {
            return Ok(());
        }
        let now = host.time_s();
        if now >= self.next {
            self.next = now + 18.;
            self.stroke = 0;
        }
        let t = now - (self.next - 18.);
        if t < 2.4 {
            let phase = t * std::f32::consts::PI / 0.8;
            let roll = 34. * phase.sin() * (1. - t / 2.4);
            world.set_place(self.bowl, place(AXLE).with_roll_deg(roll))?;
            if self.stroke < 2 && t >= 0.32 + self.stroke as f32 * 0.8 {
                self.stroke += 1;
                world.play_sound_at(&self.chime, AXLE);
            }
        } else if self.stroke != 3 {
            self.stroke = 3;
            world.set_place(self.bowl, place(AXLE))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dungeon::underways::fixtures::{HEART, SHUTTER},
        host::OpenGround,
    };
    use solvane_rules::save::WorldSave;

    #[test]
    #[ignore = "weathered bell geometry and a full warning cycle"]
    fn two_strokes_then_a_permanent_market_sign() -> EngineResult<()> {
        for (i, chosen) in [FLUMES, GROWERS].into_iter().enumerate() {
            let mut host = Host::new(
                solvane_rules::test_rules(),
                OpenGround,
                "Cinderwick",
                vec![],
            );
            let mut world = World::new();
            world.look_first_person(AXLE + Z * 6., 180., 0.);
            let mut bell = Parts::prepare(&mut vec![])?.spawn(&mut world, &mut vec![])?;
            bell.sync(&mut world, &host)?;
            assert_eq!(bell.next, 0.);
            let mut save = WorldSave::new("Cinderwick", "test", 0);
            save.opened_fixtures = vec![SHUTTER.into(), SIGNAL.into()];
            host.restore_world(&save);
            let mut strokes = vec![];
            while host.time_s() < 3. {
                bell.sync(&mut world, &host)?;
                if bell.stroke == 1 || bell.stroke == 2 {
                    if strokes.last() != Some(&bell.stroke) {
                        strokes.push(bell.stroke);
                    }
                }
                host.tick();
            }
            assert_eq!(strokes, [1, 2]);
            assert_eq!(bell.shown, None);
            save.opened_fixtures.extend([HEART.into(), chosen.into()]);
            host.restore_world(&save);
            bell.sync(&mut world, &host)?;
            assert_eq!(bell.shown, Some(i));
        }
        Ok(())
    }
}
