//! Party voice in the game: the microphone, the friends' voices and the try-out
//! on the Voice page. `solvane_voice` packs and unpacks what is said, the game
//! server passes it on (`GameServer::say`, `DirectGuest::say`).
//!
//! The microphone is a private thing. It is open only while a friend is in the
//! world and the player lets it be ([`Mic`]): with a key to hold, from the first
//! press on, and with an open microphone at once. The try-out opens it for a
//! few seconds. Nothing heard is kept. A muted run never opens it: it hears a
//! made-up voice (`VoiceChat::new(true)`).

use crate::options::{Mic, Voice};
use engine::parallel::Job;
use engine::prelude::*;
use solvane_rules::fight::UnitId;
use solvane_voice::{Listener, Speaker, Talk, FRAME, RATE};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering::Relaxed};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// With a key to hold, the microphone closes when the key was not touched for
/// this long. (Opening it takes a moment that would cost each first word.)
const KEPT_OPEN: Duration = Duration::from_secs(120);
/// After a failure, the next try.
const TRY_AGAIN: Duration = Duration::from_secs(4);
/// The try-out listens this long, then plays what it heard.
const TRY_OUT: Duration = Duration::from_secs(4);
/// The list of microphones on the page is asked for again this often.
const NAMES_AGAIN: Duration = Duration::from_secs(4);
/// A friend counts as talking until this long after their last piece.
const STILL_TALKING: Duration = Duration::from_millis(250);
/// A friend this long silent gives their place in the mixer back.
const FORGOTTEN: Duration = Duration::from_secs(60);
/// Pieces waiting between two threads at most, over a second. What does not fit
/// is lost, as it would be on the way.
const WAITING: usize = 64;

/// One number for a meter, passed between threads.
#[derive(Default)]
struct Meter(AtomicU32);

impl Meter {
    fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Relaxed);
    }
    fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }
}

/// What the microphone's thread is told, and what it shows.
#[derive(Default)]
struct Shared {
    /// 0 off, 1 the key is held, 2 open.
    talk: AtomicU8,
    stop: AtomicBool,
    speaking: AtomicBool,
    level: Meter,
}

enum News {
    /// It runs, under this name.
    Live(String),
    Piece(Vec<u8>),
    Over(String),
}

/// The open microphone, on a thread of its own.
struct Ear {
    shared: Arc<Shared>,
    news: Receiver<News>,
    /// The microphone asked for.
    asked: Option<String>,
    /// The name of the one that runs.
    live: Option<String>,
}

impl Drop for Ear {
    fn drop(&mut self) {
        self.shared.stop.store(true, Relaxed);
    }
}

/// Where the sound comes from.
enum Source {
    Device(Microphone),
    /// A voice made up on the spot, for runs that must not listen.
    MadeUp { said: u64, began: Instant },
}

impl Source {
    fn wait(&mut self, out: &mut Vec<f32>, most: Duration) -> Result<(), String> {
        match self {
            Source::Device(m) => m.wait(out, most).map_err(|e| e.to_string()),
            Source::MadeUp { said, began } => {
                std::thread::sleep(most.min(Duration::from_millis(20)));
                let due = (began.elapsed().as_secs_f64() * f64::from(RATE)) as u64;
                out.extend((*said..due).map(made_up));
                *said = due;
                Ok(())
            }
        }
    }

    fn name(&self) -> Option<String> {
        match self {
            Source::Device(m) => match m.state() {
                MicState::Opening => None,
                MicState::Live(name) => Some(name.clone()),
            },
            Source::MadeUp { .. } => Some(MADE_UP.into()),
        }
    }
}

const MADE_UP: &str = "A made-up voice";

/// A buzz with a mouth's resonances that says "ma" three times a second.
fn made_up(i: u64) -> f32 {
    let t = i as f32 / RATE as f32;
    let open = (t * 3.0 * std::f32::consts::TAU).sin().max(0.0).sqrt();
    let voice: f32 = (1..24)
        .map(|k| {
            let hz = 130.0 * k as f32;
            let near = |at: f32, wide: f32| (-((hz - at) / wide).powi(2)).exp();
            let loud = near(650.0, 300.0) + 0.6 * near(1_200.0, 350.0) + 0.3 * near(2_600.0, 500.0);
            loud * (hz * t * std::f32::consts::TAU).sin()
        })
        .sum();
    0.06 * open * voice
}

impl Ear {
    fn open(made_up: bool, asked: Option<String>, start: u16) -> Result<Ear, String> {
        let (tell, news) = sync_channel(WAITING);
        let shared = Arc::new(Shared::default());
        let (heed, name) = (shared.clone(), asked.clone());
        // seam-ok: a voice must not wait behind loading, so not a background thread
        std::thread::Builder::new()
            .name("voice".into())
            .spawn(move || {
                if let Err(why) = hear(made_up, name.as_deref(), start, &heed, &tell) {
                    // (Nobody left to tell: the play is over.)
                    let _ = tell.send(News::Over(why));
                }
            })
            .map_err(|e| format!("no thread for the microphone: {e}"))?;
        Ok(Ear { shared, news, asked, live: None })
    }
}

/// The microphone's thread: hears, cleans and packs until told to stop.
fn hear(made_up: bool, name: Option<&str>, start: u16, heed: &Shared, tell: &SyncSender<News>) -> Result<(), String> {
    let mut source = if made_up {
        Source::MadeUp { said: 0, began: Instant::now() }
    } else {
        Source::Device(Microphone::open(name).map_err(|e| e.to_string())?)
    };
    let mut speaker = Speaker::new(start)?;
    let (mut heard, mut told) = (vec![], false);
    while !heed.stop.load(Relaxed) {
        heard.clear();
        source.wait(&mut heard, Duration::from_millis(40))?;
        if let Some(name) = source.name().filter(|_| !told) {
            told = tell.try_send(News::Live(name)).is_ok();
        }
        let talk = match heed.talk.load(Relaxed) {
            0 => Talk::Off,
            1 => Talk::Held,
            _ => Talk::Open,
        };
        // (Full while a long frame lasts: what is said now is lost.)
        speaker.hear(&heard, talk, |p| drop(tell.try_send(News::Piece(p.to_vec()))))?;
        heed.speaking.store(speaker.speaking(), Relaxed);
        heed.level.set(speaker.level());
    }
    Ok(())
}

/// A friend's voice in the mixer: asked for its next samples on the audio thread.
struct Heard {
    pieces: Receiver<Vec<u8>>,
    listener: Listener,
    level: Arc<Meter>,
}

impl LiveSound for Heard {
    fn rate(&self) -> u32 {
        RATE
    }

    fn fill(&mut self, out: &mut [f32]) -> bool {
        let gone = loop {
            match self.pieces.try_recv() {
                Ok(p) => self.listener.take(&p),
                Err(TryRecvError::Empty) => break false,
                Err(TryRecvError::Disconnected) => break true,
            }
        };
        let mut mono = [0.0f32; 256];
        for both in out.chunks_mut(2 * mono.len()) {
            let mono = &mut mono[..both.len() / 2];
            self.listener.fill(mono);
            for (two, s) in both.chunks_exact_mut(2).zip(mono) {
                two.fill(*s);
            }
        }
        self.level.set(self.listener.level());
        !gone
    }
}

struct Friend {
    pieces: SyncSender<Vec<u8>>,
    level: Arc<Meter>,
    heard_at: Instant,
}

impl Friend {
    fn new(world: &mut World) -> Result<Friend, String> {
        let (tell, pieces) = sync_channel(WAITING);
        let level = Arc::new(Meter::default());
        let voice = Heard { pieces, listener: Listener::new()?, level: level.clone() };
        world.play_live(voice, PlaySound::ui().bus(Bus::Voice));
        Ok(Friend { pieces: tell, level, heard_at: Instant::now() })
    }
}

/// The try-out on the Voice page.
#[derive(Clone, Debug, PartialEq)]
pub enum TryOut {
    No,
    /// Say something: this share of the time is over.
    Listening(f32),
    /// What was heard is played.
    Playing,
}

enum Trial {
    Listening { since: Option<Instant>, said: Vec<Vec<u8>> },
    Playing { since: Instant, said: Vec<Vec<u8>>, given: usize, to: Friend },
}

/// The microphones of this computer, as far as they are known.
#[derive(Clone, Debug, PartialEq)]
pub enum Names {
    Asking,
    Are(Vec<String>),
    Unknown(String),
}

/// How the player's own microphone stands, for its sign.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Own {
    /// Nobody to talk to, or the microphone is off in the settings.
    Hidden,
    /// Shut by a click on the sign.
    Shut,
    /// Ready, nothing is sent.
    Quiet,
    Opening,
    /// Friends hear it now, this loud.
    Talking(f32),
    Broken,
}

/// Everything about voices for the whole run (`Prefs::voice`).
pub struct VoiceChat {
    made_up: bool,
    ear: Option<Ear>,
    /// What the play asked for since the last frame: the key, and company.
    want: Option<(bool, bool)>,
    /// The same, as last taken in.
    company: bool,
    /// The number of the next piece this game sends.
    number: u16,
    used: Option<Instant>,
    failed: Option<Instant>,
    /// Why the microphone does not work, until it does.
    problem: Option<String>,
    /// A problem the player was not told of yet.
    untold: bool,
    pieces: Vec<Vec<u8>>,
    friends: BTreeMap<UnitId, Friend>,
    /// Friends whose voice the player does not want to hear, by name.
    silenced: BTreeSet<String>,
    /// The player shut their own microphone by its sign.
    pub shut: bool,
    trial: Option<Trial>,
    names: Names,
    asking: Option<Job<EngineResult<Vec<String>>>>,
    asked: Option<Instant>,
}

impl VoiceChat {
    /// `made_up`: a run that must not listen (muted, a demo, a test).
    pub fn new(made_up: bool) -> Self {
        let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        VoiceChat {
            made_up,
            ear: None,
            want: None,
            company: false,
            number: clock.map_or(0, |d| d.subsec_micros() as u16),
            used: None,
            failed: None,
            problem: None,
            untold: false,
            pieces: vec![],
            friends: BTreeMap::new(),
            silenced: BTreeSet::new(),
            shut: false,
            trial: None,
            names: Names::Asking,
            asking: None,
            asked: None,
        }
    }

    /// From the play, once a frame: whether the talk key is held and whether a
    /// friend is there to hear. Returns what to send them.
    pub fn talk(&mut self, key: bool, company: bool) -> Vec<Vec<u8>> {
        self.want = Some((key, company));
        std::mem::take(&mut self.pieces)
    }

    /// A piece of what the friend with this unit says.
    pub fn hear(&mut self, world: &mut World, unit: UnitId, name: &str, piece: Vec<u8>) {
        if self.silenced.contains(name) {
            return;
        }
        let piece = match self.friends.get_mut(&unit) {
            None => piece,
            Some(f) => match f.give(piece) {
                Ok(()) => return,
                // No longer there: the mixer was emptied, as between two worlds.
                Err(piece) => piece,
            },
        };
        match Friend::new(world) {
            Ok(mut f) => {
                // (Without a sound device nobody takes it.)
                let _ = f.give(piece);
                self.friends.insert(unit, f);
            }
            Err(why) => self.trouble(why),
        }
    }

    /// Whether this friend is heard now, and how loud (0 to 1).
    pub fn talking(&self, unit: UnitId) -> Option<f32> {
        let f = self.friends.get(&unit)?;
        (f.heard_at.elapsed() < STILL_TALKING).then(|| f.level.get())
    }

    pub fn silenced(&self, name: &str) -> bool {
        self.silenced.contains(name)
    }

    /// Stops listening to a friend, or listens again.
    pub fn silence(&mut self, name: &str) {
        if !self.silenced.remove(name) {
            self.silenced.insert(name.to_owned());
        }
    }

    pub fn own(&self, o: &Voice) -> Own {
        if !self.company || o.microphone == Mic::Off {
            return Own::Hidden;
        }
        if self.shut {
            return Own::Shut;
        }
        match &self.ear {
            Some(e) if e.live.is_none() => Own::Opening,
            Some(e) if e.shared.speaking.load(Relaxed) => Own::Talking(e.shared.level.get()),
            _ if self.problem.is_some() => Own::Broken,
            _ => Own::Quiet,
        }
    }

    /// Why the microphone does not work.
    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    /// The same, once for each time it happens.
    pub fn take_problem(&mut self) -> Option<String> {
        std::mem::take(&mut self.untold).then(|| self.problem.clone()).flatten()
    }

    fn trouble(&mut self, why: String) {
        self.untold |= self.problem.as_ref() != Some(&why);
        self.problem = Some(why);
        self.failed = Some(Instant::now());
        self.ear = None;
        self.trial = None;
    }

    /// Starts the try-out, or ends it.
    pub fn try_out(&mut self) {
        self.trial = match self.trial {
            Some(_) => None,
            None => {
                self.failed = None;
                Some(Trial::Listening { since: None, said: vec![] })
            }
        };
    }

    pub fn end_try_out(&mut self) {
        self.trial = None;
    }

    pub fn trying(&self) -> TryOut {
        match &self.trial {
            None => TryOut::No,
            Some(Trial::Listening { since, .. }) => {
                let gone = since.map_or(0.0, |s| s.elapsed().as_secs_f32());
                TryOut::Listening((gone / TRY_OUT.as_secs_f32()).min(1.0))
            }
            Some(Trial::Playing { .. }) => TryOut::Playing,
        }
    }

    /// How loud the try-out is now, what is heard or what is played.
    pub fn level(&self) -> f32 {
        match (&self.trial, &self.ear) {
            (Some(Trial::Playing { to, .. }), _) => to.level.get(),
            (Some(Trial::Listening { .. }), Some(e)) => e.shared.level.get(),
            _ => 0.0,
        }
    }

    /// The name of the microphone that is open.
    pub fn live(&self) -> Option<&str> {
        self.ear.as_ref()?.live.as_deref()
    }

    /// The microphones there are, asked for in the background while the page is
    /// open.
    pub fn names(&mut self) -> &Names {
        if self.made_up {
            self.names = Names::Are(vec![MADE_UP.into()]);
            return &self.names;
        }
        if let Some(answer) = self.asking.as_ref().and_then(Job::poll) {
            self.asking = None;
            self.names = match answer.map(|r| r.map_err(|e| e.to_string())) {
                Ok(Ok(names)) => Names::Are(names),
                Ok(Err(why)) | Err(why) => Names::Unknown(why),
            };
        }
        let due = self.asked.is_none_or(|t| t.elapsed() > NAMES_AGAIN);
        if self.asking.is_none() && due {
            self.asked = Some(Instant::now());
            match Job::start("microphones", Microphone::names) {
                Ok(job) => self.asking = Some(job),
                Err(e) => self.names = Names::Unknown(e.to_string()),
            }
        }
        &self.names
    }

    /// Every frame, in the menus too: opens and closes the microphone as the
    /// settings and the play want it, and takes in what it heard.
    pub fn keep(&mut self, world: &mut World, o: &Voice) {
        world.audio_mut().set_bus_volume(Bus::Voice, crate::options::Levels::gain(o.friends));
        self.friends.retain(|_, f| f.heard_at.elapsed() < FORGOTTEN);
        let (key, company) = self.want.take().unwrap_or_default();
        self.company = company;
        let testing = matches!(self.trial, Some(Trial::Listening { .. }));
        let talk = match o.microphone {
            _ if testing => Talk::Open,
            _ if !company || self.shut => Talk::Off,
            Mic::Hold if key => Talk::Held,
            Mic::Open => Talk::Open,
            Mic::Off | Mic::Hold => Talk::Off,
        };
        self.open_or_close(o, talk, company);
        self.take_in();
        self.carry_trial_on(world);
    }

    fn open_or_close(&mut self, o: &Voice, talk: Talk, company: bool) {
        let now = Instant::now();
        if talk != Talk::Off {
            self.used = Some(now);
        }
        let lately = self.used.is_some_and(|t| now - t < KEPT_OPEN);
        let wanted = talk != Talk::Off || company && !self.shut && o.microphone == Mic::Hold && lately;
        if !wanted || self.ear.as_ref().is_some_and(|e| e.asked != o.device) {
            self.ear = None;
        }
        if self.ear.is_none() && talk != Talk::Off && self.failed.is_none_or(|t| now - t > TRY_AGAIN) {
            match Ear::open(self.made_up, o.device.clone(), self.number) {
                Ok(ear) => self.ear = Some(ear),
                Err(why) => self.trouble(why),
            }
        }
        if let Some(e) = &self.ear {
            e.shared.talk.store(talk as u8, Relaxed);
        }
    }

    fn take_in(&mut self) {
        while let Some(news) = self.ear.as_ref().and_then(|e| e.news.try_recv().ok()) {
            match news {
                News::Live(name) => {
                    (self.problem, self.failed) = (None, None);
                    if let Some(e) = &mut self.ear {
                        e.live = Some(name);
                    }
                    if let Some(Trial::Listening { since, .. }) = &mut self.trial {
                        *since = Some(Instant::now());
                    }
                }
                News::Piece(p) => {
                    self.number = u16::from_le_bytes([p[0], p[1]]).wrapping_add(1);
                    match &mut self.trial {
                        Some(Trial::Listening { said, .. }) => said.push(p),
                        Some(Trial::Playing { .. }) => {}
                        None if self.company => self.pieces.push(p),
                        None => {}
                    }
                }
                News::Over(why) => self.trouble(why),
            }
        }
        // (An open microphone taken over from a talk is live already.)
        let live = self.live().is_some();
        if let Some(Trial::Listening { since: since @ None, .. }) = &mut self.trial {
            *since = live.then(Instant::now);
        }
    }

    fn carry_trial_on(&mut self, world: &mut World) {
        let piece_s = FRAME as f32 / RATE as f32;
        match &mut self.trial {
            Some(Trial::Listening { since: Some(s), said }) if s.elapsed() >= TRY_OUT => {
                let said = std::mem::take(said);
                match Friend::new(world) {
                    Ok(to) => self.trial = Some(Trial::Playing { since: Instant::now(), said, given: 0, to }),
                    Err(why) => self.trouble(why),
                }
            }
            Some(Trial::Playing { since, said, given, to }) => {
                // At the pace it was said, as if it came over the network.
                let due = (since.elapsed().as_secs_f32() / piece_s) as usize;
                while *given < due.min(said.len()) {
                    // (Without a sound device nobody takes it.)
                    let _ = to.give(std::mem::take(&mut said[*given]));
                    *given += 1;
                }
                // The rest of a second for the last words to be played.
                if due > said.len() + 40 {
                    self.trial = None;
                }
            }
            _ => {}
        }
    }
}

impl Friend {
    /// Hands a piece to the mixer, or back when the sound is no longer there.
    fn give(&mut self, piece: Vec<u8>) -> Result<(), Vec<u8>> {
        self.heard_at = Instant::now();
        match self.pieces.try_send(piece) {
            // (Full: the mixer stands still, and what is late is lost.)
            Ok(()) | Err(TrySendError::Full(_)) => Ok(()),
            Err(TrySendError::Disconnected(piece)) => Err(piece),
        }
    }
}

#[cfg(test)]
mod tests;
