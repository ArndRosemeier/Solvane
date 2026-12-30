mod ada;
use engine::prelude::*;
use thirteenth_hour::{Arch, Controls, Gallery, Stage};

// Verification sends ordinary player inputs. No scripted positions or camera roll.
fn walk(stage: Stage, pause: &mut u32, frame: u32) -> Controls {
    if stage == Stage::Returning {
        *pause += 1;
    }
    let waiting = stage == Stage::Returning && *pause <= 35;
    Controls {
        movement: if waiting || stage == Stage::Complete {
            Vec2::ZERO
        } else {
            Vec2::Y
        },
        use_key: true,
        turn: *pause == 35 && stage == Stage::Returning,
        overview: frame >= 1320,
        ..Default::default()
    }
}

fn main() -> EngineResult<()> {
    if engine::env::flag("HOUR_ROOM", false) {
        return ada::run();
    }
    let mut prepared = Some(Gallery::prepare()?);
    let mut room = None;
    let (mut frames, mut pause) = (0, 0);
    let settings = Settings::default()
        .window(1280, 720)
        .vsync(!engine::env::verify_run())
        .audio(false);
    Engine::run_with_settings(
        "Solvane  /  The Inverted Arch",
        settings,
        move |world, frame| {
            if let Some(gallery) = prepared.take() {
                room = Some(Arch::install(world)?);
                gallery.place(world)?;
            }
            let arch = room.as_mut().expect("first frame installed the arch");
            let input = &frame.input;
            let cmd = if world.is_verifying() {
                walk(arch.stage(), &mut pause, frames)
            } else {
                let looking = input.mouse_down(MouseButton::Right);
                world.set_pointer_lock(looking);
                let (dx, dy) = if looking {
                    input.look_delta(0.12)
                } else {
                    (0., 0.)
                };
                Controls {
                    movement: input.move_xz(),
                    look: Vec2::new(dx, dy),
                    use_key: input.pressed(Key::F),
                    jump: input.pressed(Key::Space),
                    restart: input.pressed(Key::R),
                    turn: input.pressed(Key::Q),
                    overview: input.down(Key::V),
                }
            };
            arch.step(world, cmd)?;
            if world.is_verifying() {
                if frames == 1319 {
                    world.check(
                        "the spoon returned to the lower door",
                        arch.stage() == Stage::Complete,
                    );
                }
                world.report("task", arch.hint(world));
            }
            frame
                .ui
                .text_styled(Anchor::Top, arch.hint(world), 22., rgb(255, 235, 185));
            frame.ui.text(
                Anchor::Bottom,
                "WASD   Move      RMB   Look      Q   Turn around      V   Overview      R   Reset",
            );
            frames += 1;
            Ok(())
        },
    )
}
