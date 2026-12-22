//! Distance collection under VRAM pressure. The worker knows only indices,
//! locations and views. Only NearTowns::let_go can start incremental eviction.
use super::{NEAR_M, PREPARE_M};
use engine::prelude::{Vec3, World};
use solvane_base::flat;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::{Duration, Instant};

const KEEP: f32 = NEAR_M * 1.5;
type Snapshot = (Vec<(usize, [f32; 2])>, Vec<Vec3>);

// Mutate only via Collector::update and Collector::take.
#[derive(Default)]
pub(super) struct Collector {
    checked: Option<Instant>,
    pressure: bool,
    worker: Option<(SyncSender<Snapshot>, Receiver<Vec<usize>>)>,
    candidates: Vec<usize>,
}

pub(crate) fn distance(at: [f32; 2], views: &[Vec3]) -> f32 {
    views
        .iter()
        .map(|n| flat::dist(at, n))
        .fold(f32::MAX, f32::min)
}

fn collect((points, views): Snapshot) -> Vec<usize> {
    let mut far: Vec<_> = points
        .into_iter()
        .map(|(k, at)| (k, distance(at, &views)))
        .filter(|(_, d)| *d > KEEP)
        .collect();
    far.sort_by(|a, b| a.1.total_cmp(&b.1));
    far.into_iter().map(|(k, _)| k).collect()
}

impl Collector {
    fn budget(&mut self, used: u64, budget: u64) {
        // Enter at 88%, leave at 80% to avoid churning the preparation queue.
        self.pressure = budget > 0 && used * 100 >= budget * if self.pressure { 80 } else { 88 };
        if !self.pressure {
            self.candidates.clear();
        }
    }

    pub(super) fn under_pressure(&self) -> bool {
        self.pressure
    }

    pub(super) fn prepare_m(&self) -> f32 {
        if self.pressure {
            NEAR_M + 300.
        } else {
            PREPARE_M
        }
    }

    pub(super) fn update(
        &mut self,
        world: &World,
        near: &[Vec3],
        snapshot: impl FnOnce() -> Vec<(usize, [f32; 2])>,
    ) {
        if let Some((_, rx)) = &self.worker {
            if let Ok(list) = rx.try_recv() {
                if self.pressure {
                    self.candidates = list;
                }
            }
        }
        if self
            .checked
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
        {
            return;
        }
        self.checked = Some(Instant::now());
        let gpu = world.resource_census().gpu;
        self.budget(gpu.vram_used_mib, gpu.vram_budget_mib);
        if !self.pressure || near.is_empty() {
            return;
        }
        if self.worker.is_none() {
            let (send, input) = sync_channel(1);
            let (output, receive) = sync_channel(1);
            if engine::parallel::spawn_background("distance collection", move || {
                for sample in input {
                    if output.send(collect(sample)).is_err() {
                        break;
                    }
                }
            })
            .is_err()
            {
                return;
            }
            self.worker = Some((send, receive));
        }
        if let Some((tx, _)) = &self.worker {
            let _ = tx.try_send((snapshot(), near.to_vec()));
        }
    }

    /// The caller rechecks both residency and distance against this frame's views.
    pub(super) fn take(&mut self, current: impl Fn(usize) -> Option<f32>) -> Option<usize> {
        while let Some(k) = self.candidates.pop() {
            if current(k).is_some_and(|d| d > KEEP) {
                return Some(k);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distant_first_rechecks_views_and_releases_pressure_with_headroom() {
        let mut c = Collector::default();
        c.budget(9091, 10131);
        assert!(c.prepare_m() > NEAR_M && c.prepare_m() < KEEP);
        let views = vec![Vec3::ZERO, Vec3::X * 5000.];
        c.candidates = collect((
            vec![
                (0, [KEEP, 0.]),
                (1, [1700., 0.]),
                (2, [4900., 0.]),
                (3, [2100., 0.]),
                (4, [2000., 0.]),
            ],
            views,
        ));
        assert_eq!(c.candidates, [1, 4, 3]);
        assert_eq!(c.take(|k| Some(if k == 3 { 100. } else { 1900. })), Some(4));
        c.budget(84, 100);
        assert!(c.pressure);
        c.budget(79, 100);
        assert!(c.candidates.is_empty() && c.prepare_m() == PREPARE_M);
        c.budget(90, 100);
        c.budget(0, 0);
        assert!(!c.pressure);
    }
}
