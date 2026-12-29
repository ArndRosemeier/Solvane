//! Playing in a friend's world over the game server (`solvane_server`):
//! the guest's side. The guest's game connects to the host's game server
//! directly (`UdpLink::find`: the addresses the lobby lists, and the one
//! gamehub's introducer names), keeps a copy of what it sees
//! (`host::view`), moves its own character and sends everything else it
//! wants to the host.

use crate::coop::{moved_of, steers, HubConfig, Notice, MOVED_HZ};
use crate::host::server::{unwired, Brought, SeatNet, Solvane, WorldNet};
use crate::host::view::world_snap;
use crate::host::{Event, Host, WorldSnap};
use crate::intent::{Intent, PlayerId};
use engine::parallel::Job;
use solvane_rules::fight::UnitId;
use solvane_rules::save::CharacterSave;
use solvane_server::transport::udp::UdpLink;
use solvane_server::transport::Link;
use solvane_server::{Standing, View};
use std::net::SocketAddr;
use std::time::Instant;

/// How the guest stands: finding the host, or connected.
enum Stage {
    /// The introducer being looked up and the link opened, off the main thread.
    Finding {
        job: Job<Result<UdpLink, String>>,
        build: String,
        character: Box<CharacterSave>,
    },
    In(Box<View<Solvane, Box<dyn Link>>>),
}

pub struct DirectGuest {
    stage: Stage,
    me: Option<PlayerId>,
    /// The world clock the host last sent.
    pub clock_s: Option<f64>,
    /// The shared state last applied to the copy.
    shared: Option<WorldNet>,
    sent: Option<Intent>,
    sent_at: f32,
    over: bool,
    last_poll: Option<Instant>,
}

impl DirectGuest {
    fn new(stage: Stage) -> Self {
        DirectGuest {
            stage,
            me: None,
            clock_s: None,
            shared: None,
            sent: None,
            sent_at: -1.0,
            over: false,
            last_poll: None,
        }
    }

    /// Joins over `link` (a link already made: in this process, or tests).
    pub fn over(link: Box<dyn Link>, build: &str, character: CharacterSave) -> Self {
        let name = character.name.clone();
        Self::new(Stage::In(Box::new(View::join(
            link,
            build,
            &name,
            Brought(character),
        ))))
    }

    /// Joins the game listed as `code`: tries the addresses the lobby gave
    /// (`direct`, the host's own network) and asks the introducer of `cfg`
    /// for the address the internet sees it at.
    pub fn find(
        cfg: &HubConfig,
        code: &str,
        direct: &[String],
        build: &str,
        character: CharacterSave,
    ) -> Result<Self, String> {
        let tried: Vec<SocketAddr> = direct.iter().filter_map(|a| a.parse().ok()).collect();
        let (cfg, code) = (cfg.clone(), code.to_string());
        let job = Job::start("find the host", move || {
            // Without the introducer a host on the same network is still
            // found by its own addresses.
            let (via, unasked) = match cfg.introducer_addr() {
                Ok(via) => (via, None),
                Err(e) if !tried.is_empty() => (None, Some(e)),
                Err(e) => return Err(e),
            };
            if via.is_none() && tried.is_empty() {
                return Err("no address of the host's game, and no introducer to ask".into());
            }
            let link = UdpLink::find(&code, via, tried).map_err(|e| e.to_string())?;
            Ok(match unasked {
                Some(e) => link.without_introducer(e),
                None => link,
            })
        })
        .map_err(|e| format!("could not start looking for the host: {e}"))?;
        Ok(Self::new(Stage::Finding {
            job,
            build: build.to_string(),
            character: Box::new(character),
        }))
    }

    /// Our player in the host's world, once welcomed.
    pub fn me(&self) -> Option<PlayerId> {
        self.me
    }

    /// Whether the session has ended.
    pub fn is_over(&self) -> bool {
        self.over
    }

    fn end(&mut self, out: &mut Vec<Notice>, reason: String) {
        if !self.over {
            self.over = true;
            out.push(Notice::Over { reason });
        }
    }

    /// Once a frame: what the server sent onto `host`, our copy of the
    /// host's world (until the first view, a stand-in that is not a copy
    /// yet: `make` builds the copy from a snapshot of what we see).
    pub fn poll(
        &mut self,
        host: &mut Host,
        make: impl Fn(&WorldSnap, PlayerId) -> Result<Host, String>,
    ) -> Vec<Notice> {
        let mut out = vec![];
        if self.over {
            return out;
        }
        let now = Instant::now();
        let dt = self
            .last_poll
            .map_or(0.0, |t| now.duration_since(t).as_secs_f32());
        self.last_poll = Some(now);
        if let Stage::Finding {
            job,
            build,
            character,
        } = &self.stage
        {
            match job.poll().map(|r| r.and_then(|x| x)) {
                None => return out,
                Some(Ok(link)) => {
                    let c = (**character).clone();
                    let (name, build) = (c.name.clone(), build.clone());
                    let link: Box<dyn Link> = Box::new(link);
                    self.stage = Stage::In(Box::new(View::join(link, &build, &name, Brought(c))));
                }
                Some(Err(e)) => {
                    self.end(&mut out, format!("the host's game could not be found: {e}"));
                    return out;
                }
            }
        }
        let Stage::In(view) = &mut self.stage else {
            return out;
        };
        if let Err(e) = view.poll(dt) {
            let reason = format!("the host's game sent bad data: {e}");
            self.end(&mut out, reason);
            return out;
        }
        if let Standing::Out(reason) = &view.standing {
            let reason = reason.clone();
            self.end(&mut out, reason);
            return out;
        }
        if let Some(SeatNet(me)) = view.private().copied() {
            self.me = Some(me);
        }
        let Some(me) = self.me else { return out };
        if let Some(s) = view.shared() {
            self.clock_s = Some(s.clock_s as f64);
        }
        if !host.is_mirror() {
            let Some(snap) = world_snap(view) else {
                return out;
            };
            match make(&snap, me) {
                Ok(new) => {
                    *host = new;
                    view.take_changes();
                    view.take_events();
                    self.shared = view.shared().cloned();
                    out.push(Notice::Welcome { who: me });
                }
                Err(e) => self.end(&mut out, format!("could not read the host's world: {e}")),
            }
            return out;
        }
        let changes = view.take_changes();
        let events = view.take_events();
        for e in &events {
            match &e.event {
                Event::Joined { who, name } if *who != me => out.push(Notice::Joined {
                    who: *who,
                    name: name.clone(),
                }),
                Event::PlayerLeft { who, name } => out.push(Notice::Left {
                    who: *who,
                    name: name.clone(),
                }),
                _ => {}
            }
        }
        let shared_changed = view.shared() != self.shared.as_ref();
        if shared_changed {
            self.shared = view.shared().cloned();
        }
        if let Err(e) = host.apply_view(view, &changes, events, shared_changed, me) {
            self.end(&mut out, format!("the host's world went out of step: {e}"));
        }
        out
    }

    /// What our player wants: the steering part at home too (we move
    /// ourselves), everything to the host.
    pub fn act(&mut self, host: &mut Host, intent: Intent) {
        let Some(me) = self.me else { return };
        if steers(&intent) {
            host.apply_intent(me, intent.clone());
        }
        if let Stage::In(view) = &mut self.stage {
            view.act(intent);
        }
    }

    /// Where our character went (after Engine moved it): to the host at the
    /// rules rate, when it changed. `now`: seconds.
    pub fn report(&mut self, host: &Host, now: f32) {
        let Some(me) = self.me else { return };
        if now - self.sent_at < 1.0 / MOVED_HZ {
            return;
        }
        let Some(moved) = moved_of(host, me) else {
            return;
        };
        if self.sent.as_ref() == Some(&moved) {
            return;
        }
        self.sent_at = now;
        self.sent = Some(moved.clone());
        if let Stage::In(view) = &mut self.stage {
            view.act(moved);
        }
    }

    /// A piece of what our player says, to everyone else in the world.
    pub fn say(&mut self, piece: Vec<u8>) {
        if let Stage::In(view) = &mut self.stage {
            view.say(piece);
        }
    }

    /// What the others said since the last call: whose unit, and the piece.
    pub fn take_voices(&mut self) -> Vec<(UnitId, Vec<u8>)> {
        let Stage::In(view) = &mut self.stage else {
            return vec![];
        };
        let said = view.take_voices();
        said.into_iter().map(|(u, piece)| (unwired(u), piece)).collect()
    }

    /// Leave the host's world.
    pub fn leave(&mut self) {
        self.over = true;
        if let Stage::In(view) = &mut self.stage {
            view.leave();
            // The goodbye goes out now: nothing polls the link after this.
            let _ = view.poll(0.0);
        }
    }
}
