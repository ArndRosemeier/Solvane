//! What one sees of high water (docs/dungeons/high_water.md): the canals of a place rise over
//! their quays and fall again. Engine's still water keeps its level, so a new sheet takes the
//! place of the old one whenever the water has moved. A worker makes it, one at a time; the main
//! thread only swaps them. Swimming follows the sheet.
use engine::parallel::Job;
use engine::prelude::*;
use engine::water::StillWaterId;
use solvane_areas::dungeon::{Warren, FLOOD_CELL_M};
use std::sync::Arc;

/// The water moves in steps of this much (m).
const STEP_M: f32 = 0.01;

/// The floor under one canal, up to where high water reaches.
struct Bed {
    low: f32,
    min: Vec2,
    max: Vec2,
    nx: usize,
    floors: Vec<Option<f32>>,
}

impl Bed {
    fn all(w: &Warren) -> Vec<Self> {
        let made = w.high_floods().map(|(pool, flood)| {
            let [x1, z1] = flood.max();
            let steps = |from: f32, to: f32| ((to - from) / FLOOD_CELL_M).ceil() as usize + 1;
            let (nx, nz) = (steps(flood.min[0], x1), steps(flood.min[1], z1));
            let at = |i: usize, from: f32| from + i as f32 * FLOOD_CELL_M;
            let floors = (0..nx * nz).map(|k| flood.sheet_floor(w, at(k % nx, flood.min[0]), at(k / nx, flood.min[1])));
            Self { low: w.file().pools[pool].level, min: Vec2::from(flood.min), max: Vec2::new(x1, z1), nx, floors: floors.collect() }
        });
        made.collect()
    }

    fn sheet(&self, up: f32) -> EngineResult<StillWater> {
        let cell = |v: f32| (v / FLOOD_CELL_M).round() as usize;
        let floor = |x: f32, z: f32| self.floors.get(cell(z - self.min.y) * self.nx + cell(x - self.min.x)).copied().flatten();
        Ok(StillWater::fill(self.low + up, self.min, self.max, FLOOD_CELL_M, floor)?.with_bank(super::BANK))
    }
}

type Sheets = (Arc<Vec<Bed>>, f32, Vec<StillWater>);

/// The canals of the place one is in.
#[derive(Default)]
pub struct Canals {
    place: Option<String>,
    beds: Option<Arc<Vec<Bed>>>,
    /// How far the water drawn now has risen.
    up: f32,
    drawn: Vec<StillWaterId>,
    job: Option<Job<EngineResult<Sheets>>>,
}

impl Canals {
    /// Once a frame. `at`: the place the camera is in, if any.
    pub fn update(&mut self, world: &mut World, at: Option<&Arc<Warren>>, host_time_s: f32) -> EngineResult<()> {
        let at = at.filter(|w| w.high_water().is_some());
        if at.map(|w| w.id()) != self.place.as_deref() {
            for id in std::mem::take(self).drawn {
                world.remove_still_water(id)?;
            }
            self.place = at.map(|w| w.id().to_string());
        }
        let Some((w, high)) = at.and_then(|w| Some((w, w.high_water()?))) else { return Ok(()) };
        // A guest's copy of the place has no host to set it.
        w.set_water_clock(host_time_s);
        if let Some(made) = self.job.as_ref().and_then(Job::poll) {
            self.job = None;
            let (beds, up, sheets) = made.map_err(EngineError::ThreadPanic)??;
            let old = std::mem::take(&mut self.drawn);
            for sheet in sheets {
                self.drawn.push(world.add_still_water(sheet)?);
            }
            for id in old {
                world.remove_still_water(id)?;
            }
            (self.beds, self.up) = (Some(beds), up);
        }
        let up = high.up(host_time_s);
        if self.job.is_none() && (self.beds.is_none() || (up - self.up).abs() >= STEP_M || (up == 0. && self.up > 0.)) {
            let (beds, w) = (self.beds.clone(), w.clone());
            let made = Job::start("canals", move || {
                let beds = beds.unwrap_or_else(|| Arc::new(Bed::all(&w)));
                let sheets = beds.iter().map(|b| b.sheet(up)).collect::<EngineResult<_>>()?;
                Ok((beds, up, sheets))
            });
            self.job = Some(made.map_err(|e| EngineError::ThreadPanic(e.to_string()))?);
        }
        Ok(())
    }
}
