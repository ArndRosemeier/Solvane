//! The Ossuary channel is local to this visit. Only the host clock crosses
//! the wire. Replay, water cells and mesh preparation live on one worker.

use engine::prelude::{
    rgba, EngineError, EngineResult, EntityId, Mesh, Place, PreparedMesh, Vec2, Vec3, Water,
    WaterRegion, WaterSample, World,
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

/// Mutate only via Surface::sync. The mesh never decides whether a route is open.
pub(crate) struct Surface {
    at: Place,
    entity: Option<EntityId>,
    latest: Cycle,
    worker: Option<Worker>,
}

impl Surface {
    pub(crate) fn new(origin: Vec3) -> Self {
        Self {
            at: Place::new(origin.x, origin.y, origin.z),
            entity: None,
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
            self.worker = Some(Worker::start()?);
        }
        let Some(worker) = &mut self.worker else {
            return Ok(());
        };
        let frame = worker.poll(target)?;
        if target.is_none() || release != self.latest.release() || matches!(frame, Frame::Ready(_))
        {
            if let Some(old) = self.entity.take() {
                world.despawn(old);
            }
        }
        if let Frame::Ready(Some(mesh)) = frame {
            let id = world.place_prepared(mesh, self.at)?;
            world.set_casts_shadow(id, false)?;
            self.entity = Some(id);
        }
        Ok(())
    }
}

enum Frame {
    Pending,
    Ready(Option<PreparedMesh>),
}

/// Mutate only via Worker::poll. One outstanding batch, no queue of past ticks.
struct Worker {
    request: SyncSender<Option<Cycle>>,
    reply: Receiver<EngineResult<Frame>>,
    sent: Option<Cycle>,
    busy: bool,
}

impl Worker {
    fn start() -> EngineResult<Self> {
        let (request, work) = mpsc::sync_channel(1);
        let (done, reply) = mpsc::sync_channel(1);
        engine::parallel::spawn_background("Ossuary water", move || {
            let mut view = Projection::new(basin);
            while let Ok(target) = work.recv() {
                let frame = if let Some(clock) = target {
                    view.follow(clock, 16);
                    if view.caught_up() {
                        let water = view.water().expect("positive active tick");
                        sheet(water.region(), |p| water.sample(p))
                            .map(|mesh| Frame::Ready(mesh.map(Mesh::prepare)))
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
            // Never install a late mesh after leaving or starting another pulse.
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

/// Each wet column contributes one quad. Average only the neighbouring
/// wet columns at its corners, so dry gaps stay open around the tomb.
fn sheet(
    region: &WaterRegion,
    sample: impl Fn(Vec3) -> Option<WaterSample>,
) -> EngineResult<Option<Mesh>> {
    let stride = region.cells_x as usize + 1;
    let mut corners = vec![(Vec3::ZERO, 0u8); stride * (region.cells_z as usize + 1)];
    let mut faces = Vec::new();
    for z in 0..region.cells_z {
        for x in 0..region.cells_x {
            let p = region.column_centre(x, z);
            let Some(s) = sample(Vec3::new(p.x, LOWER_Y, p.y)) else {
                continue;
            };
            let i = z as usize * stride + x as usize;
            let face = [i, i + stride, i + stride + 1, i + 1];
            let contribution = Vec3::new(s.surface_y, s.water_depth, s.current.length());
            for j in face {
                corners[j].0 += contribution;
                corners[j].1 += 1;
            }
            faces.push(face);
        }
    }
    if faces.is_empty() {
        return Ok(None);
    }
    let mut mesh = Mesh::new();
    let mut ids = vec![None; corners.len()];
    let shallow = rgba(88, 161, 159, 92);
    let deep = rgba(23, 79, 94, 192);
    let foam = rgba(201, 231, 217, 220);
    for (i, (sum, count)) in corners.into_iter().enumerate() {
        if count == 0 {
            continue;
        }
        let [height, depth, speed] = (sum / count as f32).to_array();
        let p =
            region.min_xz + Vec2::new((i % stride) as f32, (i / stride) as f32) * region.cell_size;
        let y = height.max(bed(p.x) + 0.004);
        let id = mesh.add_point(Vec3::new(p.x, y, p.y))?;
        let color = shallow.lerp(deep, (depth / 0.5).min(1.));
        mesh.set_point_color(id, color.lerp(foam, ((speed - 1.) / 3.).clamp(0., 1.)))?;
        // Zero asks Engine for the averaged face normal on an indexed mesh.
        mesh.set_point_normal(id, Vec3::ZERO)?;
        ids[i] = Some(id);
    }
    for face in faces {
        let [a, b, c, d] = face.map(|i| ids[i].expect("wet corner"));
        mesh.add_quad(a, b, c, d)?;
    }
    Ok(Some(mesh))
}
