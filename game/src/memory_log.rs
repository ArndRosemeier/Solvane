//! Periodic snapshots for comparison before and after a journey. The frame
//! number is the renderer's last GPU census, which can trail the player.
//! Each says how even the frames since the last one were.

use engine::{census::ResourceCensus, prelude::Vec3, World};
use solvane_game::memory_watch::Snapshot;
use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc::{sync_channel, SyncSender};
use std::time::Instant;

const INTERVAL_S: f32 = 15.0;

// Mutate only via MemoryLog::sample.
#[derive(Default)]
pub struct MemoryLog {
    next: f32,
    last_frame: Option<Instant>,
    /// How long each frame since the last sample took.
    frames_ms: Vec<f32>,
    writer: Option<SyncSender<Sample>>,
}

#[derive(Default)]
pub struct TownMemory {
    pub pressure: bool,
    pub posts: usize,
    pub actors: usize,
}

struct Sample {
    path: PathBuf,
    time: f32,
    feet: Vec3,
    census: ResourceCensus,
    ram: Snapshot,
    town: TownMemory,
    pressure: engine::memory_budget::Pressure,
    mip_drop: u8,
    /// What the frame-rate tuner draws with now: LOD distances, render scale.
    detail: [f32; 2],
    frames_ms: Vec<f32>,
}

impl MemoryLog {
    pub fn sample(
        &mut self,
        world: &World,
        now: f32,
        feet: Vec3,
        town: impl FnOnce() -> TownMemory,
    ) {
        let Some(path) = world.hitch_log() else {
            return;
        };
        let begun = Instant::now();
        if let Some(last) = self.last_frame.replace(begun) {
            self.frames_ms.push((begun - last).as_secs_f32() * 1000.0);
        }
        if now < self.next {
            return;
        }
        self.next = now + INTERVAL_S;
        if self.writer.is_none() {
            let (tx, rx) = sync_channel::<Sample>(1);
            let worker = engine::parallel::spawn_background("memory log", move || {
                for sample in rx {
                    let line = sample.line();
                    if let Err(e) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&sample.path)
                        .and_then(|mut file| file.write_all(line.as_bytes()))
                    {
                        eprintln!("memory log {} failed: {e}", sample.path.display());
                    }
                }
            });
            if worker.is_err() {
                return;
            }
            self.writer = Some(tx);
        }
        if let Some(tx) = &self.writer {
            // A stalled disk may cost a sample. Never wait for it in a frame.
            let _ = tx.try_send(Sample {
                path: path.to_owned(),
                time: now,
                feet,
                census: world.resource_census(),
                ram: Snapshot::now(),
                town: town(),
                pressure: world.memory_pressure(),
                mip_drop: world.texture_mip_drop(),
                detail: [world.lod_bias(), world.render_scale()],
                frames_ms: std::mem::take(&mut self.frames_ms),
            });
        }
    }
}

/// How even the frames were: how many a second, the time that 99 of 100
/// stay under, and the longest.
fn evenness(mut ms: Vec<f32>) -> String {
    ms.sort_by(f32::total_cmp);
    let Some(longest) = ms.last() else {
        return "fps=- p99_ms=- longest_ms=-".into();
    };
    let p99 = ms[(ms.len() * 99 / 100).min(ms.len() - 1)];
    let fps = ms.len() as f32 * 1000.0 / ms.iter().sum::<f32>().max(1e-3);
    format!("fps={fps:.1} p99_ms={p99:.1} longest_ms={longest:.1}")
}

impl Sample {
    fn line(&self) -> String {
        let [x, y, z] = self.feet.to_array();
        let ram = &self.ram;
        let mib = |bytes: u64| bytes >> 20;
        format!(
            "MEMORY frame={} time_s={:.1} feet=({x:.1},{y:.1},{z:.1}) {} town_pressure={} town_posts={} town_actors={} vram_pressure={:?} texture_mip_drop={} lod_bias={:.2} render_scale={:.2} process_mib={} process_peak_mib={} in_ram_mib={} heap_mib={} ram_free_mib={} commit_free_mib={} {}\n",
            self.census.gpu.frame, self.time, self.census, u8::from(self.town.pressure), self.town.posts, self.town.actors, self.pressure, self.mip_drop, self.detail[0], self.detail[1],
            mib(ram.process), mib(ram.peak), mib(ram.working_set), mib(ram.heap), mib(ram.ram_free), mib(ram.commit_free), evenness(self.frames_ms.clone())
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_long_frame_shows_in_the_evenness_of_a_sample() {
        let mut ms = vec![10.0; 199];
        ms.push(60.0);
        assert_eq!(evenness(ms), "fps=97.6 p99_ms=10.0 longest_ms=60.0");
        assert_eq!(evenness(vec![]), "fps=- p99_ms=- longest_ms=-");
    }

    #[test]
    fn memory_samples_follow_the_hitch_log_without_catching_up() {
        let mut world = World::default();
        let (tx, rx) = sync_channel(1);
        let mut log = MemoryLog {
            writer: Some(tx),
            ..Default::default()
        };
        let feet = Vec3::new(1.0, -2.0, 3.0);
        log.sample(&world, 1.0, feet, TownMemory::default);
        assert!(rx.try_recv().is_err());

        world.set_hitch_log(Some("hitch.log".into()));
        log.sample(&world, 2.0, feet, || TownMemory {
            pressure: true,
            posts: 11,
            actors: 0,
        });
        let mut first = rx.try_recv().unwrap();
        assert_eq!(first.path, PathBuf::from("hitch.log"));
        first.census.gpu.frame = 450;
        first.census.gpu.vram_used_mib = 9091;
        first.census.gpu.vram_budget_mib = 10131;
        first.ram.process = 700 << 20;
        first.ram.peak = 900 << 20;
        let line = first.line();
        assert!(line.starts_with("MEMORY frame=450 time_s=2.0 feet=(1.0,-2.0,3.0) entities="));
        assert!(line.contains("vram_used_mib=9091 vram_budget_mib=10131"));
        assert!(line
            .contains("vram_pressure=Normal texture_mip_drop=0 lod_bias=1.00 render_scale=1.00 "));
        assert!(line.contains(" process_mib=700 process_peak_mib=900 "));
        assert!(line.contains("town_pressure=1 town_posts=11 town_actors=0"));
        assert_eq!(line.lines().count(), 1);
        assert!(line.ends_with('\n'));

        log.sample(&world, 16.9, feet, TownMemory::default);
        assert!(rx.try_recv().is_err());
        log.sample(&world, 17.0, feet, TownMemory::default);
        assert_eq!(rx.try_recv().unwrap().time, 17.0);
        log.sample(&world, 90.0, feet, TownMemory::default);
        assert_eq!(rx.try_recv().unwrap().time, 90.0);
        log.sample(&world, 90.1, feet, TownMemory::default);
        assert!(rx.try_recv().is_err());
    }
}
