//! The standalone server (`solvane-server`): the game's world with no window
//! and no player at a screen. It is the same game server that runs inside the
//! game ([`crate::game_server`]), started [`GameServer::standalone`]: every
//! player is a client that connects over UDP, finds it in gamehub's list of
//! open games and through the introducer.
//!
//! What the play loop does with Engine, the server does without it:
//! - **Mobs move on the land's heights** ([`move_mobs`]): the floor under them
//!   (towns, dungeon storeys) from the towns' ground, but nothing solid in
//!   the way. Trees, rocks and fences need the walk map that is not built yet
//!   (`server/SOLVANE_CHANGES.md`, section 3); until then a mob walks through
//!   them. Wild animals are moved by the game's wildlife, which the server
//!   does not run: they stand where they are unless a fight moves them.
//! - **Overland packs stream** around the players, as in the game.
//! - **The world is saved** every few minutes and when the server stops
//!   (`quit` on its console), in a world of its own.
//!
//! The world itself is built by the game's own setup (`main.rs`
//! `server_mode`), so the server and the game stand on the same land.

use crate::coop::Notice;
use crate::game_server::GameServer;
use crate::host::overland::{OverlandStreamer, MAX_CELLS_PER_TICK};
use crate::host::{Host, Mob, TICK_HZ};
use crate::intent::PlayerId;
use solvane_rules::fight::Depths;
use solvane_rules::save::{now_s, CharacterSave, SaveDir, WorldSave};
use std::io::Write;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// How far above its feet a moving mob looks for the floor (steps, slopes).
pub const STEP_M: f32 = 0.6;
/// The nominal height of a mob: the server has no models to measure.
pub const TALL_M: f32 = 1.6;
/// How often the world is saved while the server runs.
pub const SAVE_EVERY: Duration = Duration::from_secs(120);
/// How often the console says how the server is doing.
const REPORT_EVERY: Duration = Duration::from_secs(60);
/// Between two ticks, how long a player's voice may wait to be passed on.
const VOICES_EVERY: Duration = Duration::from_millis(4);

/// The floor under this mob at `[x, y, z]` and where it floats there.
pub type Ground = Box<dyn Fn(&Mob, [f32; 3]) -> Depths>;
/// Where a joining player stands.
pub type ArriveFn = Box<dyn Fn(&Host, PlayerId, &CharacterSave) -> ([f32; 3], f32)>;

/// Moves every awake mob that has an order for `dt` seconds, onto the floor
/// under it (`ground`); nothing solid stops it (see the module's notes).
pub fn move_mobs(h: &mut Host, dt: f32, ground: &dyn Fn(&Mob, [f32; 3]) -> Depths) {
    let units: Vec<_> = h.awake_mobs().iter().copied().collect();
    for u in units {
        let Some(o) = h.mob_order(u, dt) else {
            continue;
        };
        let Some(m) = h.mob(u) else { continue };
        let mut f = o.teleport.unwrap_or(m.feet);
        f[0] += o.velocity[0] * dt;
        f[2] += o.velocity[2] * dt;
        // A mob that stands still keeps its ground, unless it swims.
        if m.depth_due() || f[0] != m.feet[0] || f[2] != m.feet[2] || o.teleport.is_some() {
            let water = ground(m, [f[0], f[1] + STEP_M, f[2]]);
            f[1] = h.mob_depth(u, f[1], TALL_M, water, o.teleport.is_none().then_some(dt));
        }
        h.report_mob(u, f, false);
    }
}

/// Where the world is kept between runs.
pub struct Keep {
    pub saves: SaveDir,
    /// The world as it was loaded (what it carries that the host does not).
    pub base: WorldSave,
    pub build: String,
}

/// The standalone server's world and everything a tick needs.
pub struct ServerLoop {
    pub host: Host,
    pub server: GameServer,
    pub overland: Option<OverlandStreamer>,
    pub ground: Ground,
    pub arrive: ArriveFn,
    /// The world clock (seconds of world time) and how fast it runs.
    pub clock_s: f64,
    pub sky_speed: f64,
    pub keep: Option<Keep>,
}

/// A line on the console. Unlike `println!` it does not panic when nobody
/// reads the console any more: the world must still be saved then.
macro_rules! tell {
    ($($line:tt)*) => {{
        let _ = writeln!(std::io::stdout(), $($line)*);
    }};
}

/// Camps, vendors and the weather live by the world's clock.
pub fn tell_time(host: &mut Host, clock_s: f64) {
    host.set_hour(crate::sky_clock::SkyClock::sky_of(&host.rules().world, clock_s).0);
    host.set_clock(clock_s);
}

impl ServerLoop {
    /// One rules tick: the overland packs streamed round the players, the
    /// server's tick (players in, the world on, their shares out), the mobs
    /// moved, the clock on. Returns what happened to the hosted game.
    pub fn tick(&mut self) -> Result<Vec<Notice>, String> {
        if let Some(ov) = self.overland.as_mut() {
            ov.sync(&mut self.host, MAX_CELLS_PER_TICK)?;
        }
        tell_time(&mut self.host, self.clock_s);
        let dt = 1.0 / TICK_HZ;
        let ground = &self.ground;
        let mut mover = |h: &mut Host, dt: f32| move_mobs(h, dt, &**ground);
        self.server.tick_with(
            &mut self.host,
            self.clock_s,
            &*self.arrive,
            Some(&mut mover),
        );
        // Nobody at a screen reads the host's own news.
        let _ = self.host.take_events();
        let _ = self.host.take_fallen_companions();
        self.clock_s += dt as f64 * self.sky_speed;
        Ok(self.server.take_notices())
    }

    /// Writes the world as it is now.
    pub fn save(&self) -> Result<Option<std::path::PathBuf>, String> {
        let Some(k) = &self.keep else {
            return Ok(None);
        };
        let w = self
            .host
            .world_save(k.base.clone(), self.clock_s, now_s(), &k.build);
        k.saves.save_world(&w).map(Some).map_err(|e| e.0)
    }

    /// The players in the world now, by name.
    pub fn players(&self) -> Vec<String> {
        self.host.players().map(|(_, p)| p.name.clone()).collect()
    }

    /// Runs until `quit` on the console: 20 ticks a second, the world saved
    /// every [`SAVE_EVERY`] and at the end. `quit_with_console`: the console
    /// closing counts as `quit`, so a server never outlives the program that
    /// started it (`server_launcher/`).
    pub fn run(mut self, quit_with_console: bool) -> Result<(), String> {
        let console = console(quit_with_console);
        let step = Duration::from_secs_f32(1.0 / TICK_HZ);
        let mut next = Instant::now();
        let (mut saved, mut told) = (Instant::now(), Instant::now());
        let (mut ticks, mut busy, mut worst) = (0u32, Duration::ZERO, Duration::ZERO);
        tell!("Type `players`, `save` or `quit`.");
        loop {
            let began = Instant::now();
            for n in self.tick()? {
                tell!("{}", notice_line(&n));
            }
            let took = began.elapsed();
            (ticks, busy, worst) = (ticks + 1, busy + took, worst.max(took));
            if let Ok(line) = console.try_recv() {
                match line.trim() {
                    "quit" | "stop" | "exit" => break,
                    "save" => self.say_saved(),
                    "players" => tell!("Players: {}", list(&self.players())),
                    "" => {}
                    other => tell!("Unknown command `{other}`: try players, save or quit."),
                }
            }
            if saved.elapsed() >= SAVE_EVERY {
                self.say_saved();
                saved = Instant::now();
            }
            if told.elapsed() >= REPORT_EVERY {
                tell!(
                    "{} players, {} mobs awake; a tick took {:.1} ms on average, {:.1} ms at most",
                    self.host.players().count(),
                    self.host.awake_mobs().len(),
                    busy.as_secs_f64() * 1000.0 / ticks.max(1) as f64,
                    worst.as_secs_f64() * 1000.0,
                );
                (told, ticks, busy, worst) = (Instant::now(), 0, Duration::ZERO, Duration::ZERO);
            }
            next += step;
            let now = Instant::now();
            if next > now {
                self.listen_until(next);
            } else if now - next > Duration::from_secs(1) {
                // Far behind (the machine was busy): go on from now rather
                // than racing to catch up.
                next = now;
            }
        }
        tell!("Closing the game...");
        self.server.leave();
        // A few ticks for the goodbyes to go out.
        for _ in 0..5 {
            if let Err(e) = self.tick() {
                tell!("solvane-server: while closing: {e}");
            }
            std::thread::sleep(step);
        }
        self.say_saved();
        Ok(())
    }

    /// The rest of a tick's time: the players' voices are passed on as they come.
    fn listen_until(&mut self, next: Instant) {
        while let Some(left) = next.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) {
            // (No player sits here to hear them.)
            self.server.listen();
            std::thread::sleep(left.min(VOICES_EVERY));
        }
    }

    fn say_saved(&self) {
        match self.save() {
            Ok(Some(p)) => tell!("World saved ({}).", p.display()),
            Ok(None) => {}
            Err(e) => tell!("The world could not be saved: {e}"),
        }
    }
}

/// The console's lines, read on a thread of their own. Without a console
/// (stdin closed) the server runs until it is stopped, or stops there
/// (`quit_at_end`).
fn console(quit_at_end: bool) -> Receiver<String> {
    let (tx, rx) = channel();
    let reader = engine::parallel::spawn_background("server console", move || {
        for line in std::io::stdin().lines() {
            let line = match line {
                Ok(line) => line,
                Err(e) => {
                    eprintln!("solvane-server: the console cannot be read any more: {e}");
                    break;
                }
            };
            if tx.send(line).is_err() {
                return;
            }
        }
        if quit_at_end {
            // The server may have stopped by itself: then nobody listens.
            let _ = tx.send("quit".into());
        }
    });
    if let Err(e) = reader {
        eprintln!("solvane-server: no console commands, its thread did not start: {e}");
    }
    rx
}

fn list(names: &[String]) -> String {
    if names.is_empty() {
        "nobody".into()
    } else {
        names.join(", ")
    }
}

/// A notice of the hosted game as a line on the console.
pub fn notice_line(n: &Notice) -> String {
    match n {
        Notice::Opened { code } => format!("Listed among the open games (code {code})."),
        Notice::Joined { name, .. } => format!("{name} joined."),
        Notice::Left { name, .. } => format!("{name} left."),
        Notice::Failed { reason } => format!("Problem: {reason}"),
        other => format!("{other:?}"),
    }
}
