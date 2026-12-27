//! The ground round the place where a play starts: as it stood when
//! somebody last left the world there, or first came into it.
use engine::error::EngineResult;
use engine::parallel::Job;
use engine::prelude::*;
use engine::stream::Surroundings;
use engine_shelf::Print;
use solvane_areas::continent::Continent;
use std::sync::Arc;

/// Starts this near to each other share a piece (metres).
const APART_M: f32 = 32.0;

fn name(at: Vec3) -> String {
    let [x, z] = [at.x, at.z].map(|v| (v / APART_M).round() as i32);
    format!("ground {x} {z}")
}

/// All else the ground comes from is in the print of the program and its files.
fn print(land: &Continent) -> Print {
    land.craters().print()
}

/// Reads what is kept of the ground round `at`, if there is any.
pub fn read(land: Arc<Continent>, at: Vec3) -> EngineResult<Job<Option<Surroundings>>> {
    let job = Job::start("ground from the disk", move || {
        let _timed = crate::loading::timeline::span("ground from the disk");
        super::find(&name(at), print(&land))
    });
    Ok(job?)
}

/// Keeps the ground as it stands round `at`, where the stream is now. (On
/// the main thread, which only shares the lists; land that is still coming
/// in is not kept.)
pub fn keep(world: &World, land: &Arc<Continent>, at: Vec3) {
    let Some(made) = world.stream().and_then(|s| s.surroundings(world)) else { return };
    let (name, print) = (name(at), print(land));
    super::later(Box::new(move || super::put(&name, print, &made)));
}
