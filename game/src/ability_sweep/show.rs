//! The sweep in the running game (`SOLVANE_DEMO=abilities`): one step a
//! frame, the pictures it asks for (without the HUD), the run's values for
//! the verify report, and the end of the run once every class is done.

use super::{Sweep, Verdict};
use crate::host::Host;
use crate::intent::PlayerId;
use engine::prelude::*;

/// One frame of the sweep.
pub fn frame(
    world: &mut World,
    sweep: &mut Sweep,
    host: &mut Host,
    who: PlayerId,
    now: f32,
    ground: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    sweep
        .step(host, who, now, ground)
        .map_err(EngineError::InvalidValue)?;
    // The sweep's own camera, after the game's: every picture shows the
    // whole bench from the same place.
    if let Some((eye, at)) = sweep.view(ground) {
        world.look_at_up(eye, at, Vec3::Y);
    }
    for path in sweep.take_shots() {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", dir.display())))?;
        }
        world.take_screenshot(Screenshot::new(&path).without_ui().in_background());
    }
    let count = |v: Verdict| sweep.results().iter().filter(|r| r.verdict == v).count() as u32;
    world.report("sweep_abilities", sweep.results().len() as u32);
    world.report("sweep_as_expected", count(Verdict::Pass));
    world.report("sweep_not_as_expected", count(Verdict::Fail));
    world.report("sweep_unmeasurable", count(Verdict::Unchecked));
    world.report("sweep_now", sweep.status_line());
    if sweep.done() {
        world.check(
            "the ability sweep wrote its report",
            sweep.out().join("report.json").is_file(),
        );
        world.request_exit();
    }
    Ok(())
}
