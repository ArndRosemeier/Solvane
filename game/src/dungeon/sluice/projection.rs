//! A disposable solver for a single visit. Rebuild on a worker from the
//! authoritative clock, in bounded batches. Never save water or source ids.

use super::{CELL, LENGTH, LOWER_Y};
use engine::glam::Vec3;
use engine::water::{SourceId, Water, WaterSource};
use solvane_rules::sluice::{Cycle, Valve, CHARGE, DT, FEED};

/// Mutate only via Projection::follow. A world reset discards the projection.
pub(super) struct Projection {
    basin: fn() -> Water,
    latest: Cycle,
    cursor: Cycle,
    section: Option<Section>,
}

impl Projection {
    pub(super) fn new(basin: fn() -> Water) -> Self {
        Self {
            basin,
            latest: Cycle::default(),
            cursor: Cycle::default(),
            section: None,
        }
    }

    pub(super) fn caught_up(&self) -> bool {
        self.cursor == self.latest
    }

    pub(super) fn water(&self) -> Option<&Water> {
        self.section.as_ref().map(|section| &section.water)
    }

    /// Skipping a finished release must never replay its feed. On an active
    /// release, replay through the same command sequence as a steady viewer.
    /// Equal and older snapshots cannot refill or rewind this projection.
    pub(super) fn follow(&mut self, target: Cycle, budget: u16) -> u16 {
        // Retry the same target across bounded batches. Comparing with the
        // replay cursor alone would let earlier packets supersede a pending one.
        if target != self.latest && !self.latest.accept(target) {
            return 0;
        }
        if !target.active() {
            // Terminal state is authoritative even when a client is behind.
            // Retire the basin, including the last puddles and all source ids.
            self.section = None;
            self.cursor = target;
            return 0;
        }
        if self.cursor.release() != target.release() {
            self.section = None;
            self.cursor = target.start_of_pulse();
        }
        let steps = budget.min(target.tick() - self.cursor.tick());
        if steps > 0 {
            let wet = self
                .section
                .get_or_insert_with(|| Section::new((self.basin)()));
            for _ in 0..steps {
                wet.step(self.cursor.advance().expect("within an active release"));
            }
        }
        steps
    }
}

/// Mutate only via Projection::follow. One release starts from an empty lower basin.
struct Section {
    water: Water,
    valve: Valve,
    ports: Vec<SourceId>,
}

impl Section {
    fn new(water: Water) -> Self {
        Self {
            water,
            valve: Valve::Shut,
            ports: vec![],
        }
    }

    fn step(&mut self, next: Valve) {
        if next != self.valve {
            for id in self.ports.drain(..) {
                self.water.remove_source(id);
            }
            self.valve = next;
            // Each port sits at the centre of one 50 cm column in the lower span.
            let (x, count, rate) = match next {
                Valve::Feed => (1.25, 8, CHARGE / (FEED as f32 * DT)),
                Valve::Shut => (0., 0, 0.),
                Valve::Drain => (LENGTH - 0.5 * CELL, 12, -6.),
                Valve::Relief => (LENGTH - 1.5 * CELL, 12, -6.),
            };
            for i in 0..count {
                let z = (i as f32 + 0.5 - count as f32 * 0.5) * CELL;
                self.ports.push(self.water.add_source(WaterSource {
                    position: Vec3::new(x, LOWER_Y, z),
                    rate: rate / count as f32,
                }));
            }
        }
        self.water.update(DT);
        #[cfg(test)]
        assert!((self.water.stats().simulated_seconds - DT).abs() < 1e-5);
    }
}
