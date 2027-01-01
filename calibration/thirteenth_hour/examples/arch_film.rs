//! The inverted arch from outside and along the walk, at 60 simulation steps/s.
//! Only ordinary controls drive the walker, including the look over the rail.
use engine::prelude::*;
use thirteenth_hour::{Arch, Controls, Gallery, Stage};

fn controls(n: u32) -> Controls {
    // First hold the overview, then start a second walk from the same door.
    let t = n.saturating_sub(600);
    let sweep = |frame: u32| {
        let phase = (frame.saturating_sub(655) as f32 / 138.).clamp(0., 1.);
        (1. - (phase * std::f32::consts::PI).cos()) * 0.5
    };
    let pan = sweep(t + 1) - sweep(t);
    Controls {
        overview: n < 600,
        restart: n == 600,
        use_key: true,
        movement: if t < 643 { Vec2::Y } else { Vec2::ZERO },
        look: Vec2::new(102., -12.) * pan,
        ..Default::default()
    }
}

fn main() -> EngineResult<()> {
    let mut gallery = Some(Gallery::prepare()?);
    let mut arch = None;
    let mut n = 0;
    let settings = Settings::default()
        .window(1920, 1080)
        .vsync(false)
        .audio(false);
    Engine::run_with_settings("Inverted arch", settings, move |w, _| {
        if let Some(g) = gallery.take() {
            arch = Some(Arch::install(w)?);
            g.place(w)?;
        }
        let path = arch.as_mut().expect("installed with the gallery");
        path.step(w, controls(n))?;
        if n == 1439 {
            w.check("reached the ceiling", path.stage() == Stage::Returning);
            w.request_exit();
        }
        n += 1;
        Ok(())
    })
}
