//! The Ossuary channel is local to this visit. Only the host clock crosses
//! the wire. Replay, water cells and the shaped surface live on one worker;
//! the main thread only swaps Engine still water.

use engine::prelude::{
    EngineError, EngineResult, StillWater, StillWaterId, Vec2, Vec3, Water, WaterRegion,
    WaterSample, World,
};
use engine::water::HeightMapTerrain;
use solvane_rules::sluice::Cycle;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError};

mod projection;
use projection::Projection;
#[cfg(test)]
mod tests;

const CELL: f32 = 0.5;
const LOWER_Y: f32 = 2.; // Probe the same open span for source placement and rendering.
const LENGTH: f32 = 14.;
const HALF_WIDTH: f32 = 3.;

/// Local Y for both the stone channel and its water columns.
pub(crate) fn bed(x: f32) -> f32 {
    1.36 - 0.12 * x
}

fn raised(x: f32, z: f32) -> bool {
    !(0. ..LENGTH).contains(&x) || z.abs() >= HALF_WIDTH || ((4. ..6.).contains(&x) && z.abs() < 1.)
}

fn basin() -> Water {
    // The closed region ends at the banks. Only the sarcophagus breaks
    // the sloping bed here. The stream keeps its own outdoor water.
    let region = WaterRegion::new(
        Vec2::new(0., -HALF_WIDTH),
        Vec2::new(LENGTH, HALF_WIDTH),
        CELL,
        -3.,
        3.,
    );
    Water::new(
        region,
        &HeightMapTerrain(|x, z| if raised(x, z) { 2.75 } else { bed(x) }),
    )
}

/// Mutate only via Surface::sync. The water drawn never decides whether a route is open.
pub(crate) struct Surface {
    origin: Vec3,
    water: Option<StillWaterId>,
    latest: Cycle,
    worker: Option<Worker>,
}

impl Surface {
    pub(crate) fn new(origin: Vec3) -> Self {
        Self {
            origin,
            water: None,
            latest: Cycle::default(),
            worker: None,
        }
    }

    pub(crate) fn sync(
        &mut self,
        world: &mut World,
        clock: Cycle,
        nearby: bool,
    ) -> EngineResult<()> {
        let release = self.latest.release();
        self.latest.accept(clock);
        let target =
            (nearby && self.latest.active() && self.latest.tick() > 0).then_some(self.latest);
        if self.worker.is_none() && target.is_some() {
            self.worker = Some(Worker::start(self.origin)?);
        }
        let Some(worker) = &mut self.worker else {
            return Ok(());
        };
        let frame = worker.poll(target)?;
        if target.is_none() || release != self.latest.release() || matches!(frame, Frame::Ready(_))
        {
            if let Some(old) = self.water.take() {
                world.remove_still_water(old)?;
            }
        }
        if let Frame::Ready(Some(water)) = frame {
            self.water = Some(world.add_still_water(water)?);
        }
        Ok(())
    }
}

enum Frame {
    Pending,
    Ready(Option<StillWater>),
}

/// Mutate only via Worker::poll. One outstanding batch, no queue of past ticks.
struct Worker {
    request: SyncSender<Option<Cycle>>,
    reply: Receiver<EngineResult<Frame>>,
    sent: Option<Cycle>,
    busy: bool,
}

impl Worker {
    fn start(origin: Vec3) -> EngineResult<Self> {
        let (request, work) = mpsc::sync_channel(1);
        let (done, reply) = mpsc::sync_channel(1);
        engine::parallel::spawn_background("Ossuary water", move || {
            let mut view = Projection::new(basin);
            while let Ok(target) = work.recv() {
                let frame = if let Some(clock) = target {
                    view.follow(clock, 16);
                    if view.caught_up() {
                        let water = view.water().expect("positive active tick");
                        sheet(water.region(), origin, |p| water.sample(p)).map(Frame::Ready)
                    } else {
                        Ok(Frame::Pending)
                    }
                } else {
                    view = Projection::new(basin);
                    Ok(Frame::Ready(None))
                };
                if done.try_send(frame).is_err() {
                    break;
                }
            }
        })?;
        Ok(Self {
            request,
            reply,
            sent: None,
            busy: false,
        })
    }

    fn poll(&mut self, target: Option<Cycle>) -> EngineResult<Frame> {
        let stopped = || EngineError::ThreadPanic("Ossuary water worker stopped".into());
        let mut frame = Frame::Pending;
        let mut replay = false;
        if self.busy {
            let result = match self.reply.try_recv() {
                Ok(result) => result?,
                Err(TryRecvError::Empty) => return Ok(Frame::Pending),
                Err(TryRecvError::Disconnected) => return Err(stopped()),
            };
            self.busy = false;
            replay = matches!(result, Frame::Pending);
            // Never install late water after leaving or starting another pulse.
            if self.sent.map(Cycle::release) == target.map(Cycle::release) {
                frame = result;
            }
        }
        if replay || target != self.sent {
            self.request.try_send(target).map_err(|_| stopped())?;
            self.sent = target;
            self.busy = true;
        }
        Ok(frame)
    }
}

/// Each wet column covers its cell. A corner takes the mean surface of the
/// wet columns beside it, so dry gaps stay open around the tomb. The result
/// is Engine still water in world space, drawn and waded like any pool.
fn sheet(
    region: &WaterRegion,
    origin: Vec3,
    sample: impl Fn(Vec3) -> Option<WaterSample>,
) -> EngineResult<Option<StillWater>> {
    let stride = region.cells_x as usize + 1;
    let mut corners = vec![(0f32, 0u8); stride * (region.cells_z as usize + 1)];
    let mut wet = false;
    for z in 0..region.cells_z {
        for x in 0..region.cells_x {
            let p = region.column_centre(x, z);
            let Some(s) = sample(Vec3::new(p.x, LOWER_Y, p.y)) else {
                continue;
            };
            let i = z as usize * stride + x as usize;
            for j in [i, i + stride, i + stride + 1, i + 1] {
                corners[j].0 += s.surface_y;
                corners[j].1 += 1;
            }
            wet = true;
        }
    }
    if !wet {
        return Ok(None);
    }
    let size = Vec2::new(region.cells_x as f32, region.cells_z as f32) * region.cell_size;
    let min = region.min_xz + Vec2::new(origin.x, origin.z);
    let water = StillWater::shaped(min, min + size, region.cell_size, |x, z| {
        let local = (Vec2::new(x, z) - min) / region.cell_size;
        let i = local.y.round() as usize * stride + local.x.round() as usize;
        let (sum, count) = *corners.get(i)?;
        let floor = bed(x - origin.x);
        // A film over the bed keeps a thin edge wet rather than torn.
        (count > 0).then(|| {
            (
                origin.y + (sum / count as f32).max(floor + 0.004),
                origin.y + floor,
            )
        })
    })?;
    Ok(Some(water))
}
