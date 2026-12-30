//! What a thread made for the world, cut into pieces that each go in within
//! one frame: a dungeon, the camps. A frame that somebody sees takes a
//! [`Share`] of them, a covered one as many as it has time for.

use engine::prelude::*;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// How much of what waits one frame takes in. At least one piece goes in.
#[derive(Clone, Copy, Debug)]
pub struct Share {
    pub time: Duration,
    /// What the graphics card has to take in the same frame.
    pub vertices: usize,
}

impl Share {
    /// For a frame that somebody sees.
    pub const SEEN: Share = Share { time: Duration::from_millis(1), vertices: 60_000 };

    /// Behind a flight: drawn, but nobody steers.
    pub const FLIGHT: Share = Share { time: Duration::from_millis(6), vertices: 400_000 };

    /// What a seen frame has time to spare for `work`; `None`: nothing in
    /// this one. Say what it took with `World::spend_spare`.
    pub fn spare(world: &mut World, work: &'static str) -> Option<Share> {
        let time = Duration::try_from_secs_f32(world.spare_ms(work) / 1000.0).unwrap_or(Duration::MAX);
        (!time.is_zero()).then(|| Share { time: time.min(Self::SEEN.time), ..Self::SEEN })
    }

    /// Behind the loading screen.
    pub fn covered(time: Duration) -> Share {
        Share { time, vertices: usize::MAX }
    }
}

type Put<T, K> = Box<dyn FnOnce(&mut World, &mut K, &mut T) -> EngineResult<()> + Send>;

/// The pieces of one thing, and what is known of it as they go in. `K` is
/// what several such things share in the world.
pub struct Pieces<T, K = ()> {
    left: VecDeque<(usize, Put<T, K>)>,
    pub made: T,
}

impl<T, K> Pieces<T, K> {
    pub fn new(made: T) -> Self {
        Self { left: VecDeque::new(), made }
    }

    /// One more piece, with the `vertices` it brings.
    pub fn put(&mut self, vertices: usize, put: impl FnOnce(&mut World, &mut K, &mut T) -> EngineResult<()> + Send + 'static) {
        self.left.push_back((vertices, Box::new(put)));
    }

    /// How many pieces are not in yet.
    pub fn waiting(&self) -> usize {
        self.left.len()
    }

    pub fn is_empty(&self) -> bool {
        self.left.is_empty()
    }

    /// Puts pieces in until `share` is used up: whether all are in.
    pub fn some(&mut self, world: &mut World, kept: &mut K, share: Share) -> EngineResult<bool> {
        let began = Instant::now();
        let time = if engine::env::verify_run() { Duration::MAX } else { share.time };
        let mut vertices = 0;
        while let Some((n, put)) = self.left.pop_front() {
            put(world, kept, &mut self.made)?;
            vertices += n;
            if vertices >= share.vertices || began.elapsed() >= time || world.picture_budget_spent() {
                break;
            }
        }
        Ok(self.left.is_empty())
    }

    /// Everything in one go (calibration, tests).
    pub fn all(mut self, world: &mut World, kept: &mut K) -> EngineResult<T> {
        while !self.some(world, kept, Share::covered(Duration::MAX))? {}
        Ok(self.made)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxes(n: usize) -> Pieces<usize> {
        let mut pieces = Pieces::new(0);
        for _ in 0..n {
            let mesh = Shape::box_at((0., 0., 0.), (1., 1., 1.), rgb(200, 190, 180)).unwrap().prepare();
            pieces.put(mesh.vertex_count(), move |world, _, spawned| {
                world.place_prepared(mesh, Place::default())?;
                *spawned += 1;
                Ok(())
            });
        }
        pieces
    }

    #[test]
    fn a_seen_frame_takes_a_part_and_a_covered_one_all_of_it() {
        let mut world = World::new();
        let mut coming = boxes(5);
        let two = Share { time: Duration::MAX, vertices: 2 * coming.left[0].0 };
        assert!(!coming.some(&mut world, &mut (), two).unwrap());
        assert_eq!((world.entity_count(), coming.made, coming.left.len()), (2, 2, 3));
        assert!(coming.some(&mut world, &mut (), Share::covered(Duration::MAX)).unwrap());
        assert_eq!(world.entity_count(), 5);
        // Even without any time something goes in, or it would never end.
        let mut slow = boxes(2);
        let none = Share { time: Duration::ZERO, vertices: 1 };
        assert!(!slow.some(&mut world, &mut (), none).unwrap());
        assert!(slow.some(&mut world, &mut (), none).unwrap());
    }
}
