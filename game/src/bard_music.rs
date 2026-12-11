//! The bard's music in the world (systems/MUSIC.md, "In the game"): a player bard who
//! keeps songs up is heard, and what is heard is one improvised piece per bard.
//!
//! Each frame the songs a bard has on themselves, whether they fight and the instrument
//! they wear are read from the fight and the inventory ([`wanted`]): the music follows the
//! state of the game, not a memory of events, so a death, a reset or a loaded save cannot
//! leave a song sounding. The piece itself is made on the audio thread ([`Weave`], a
//! [`LiveSound`]); the game tells it what changed through a channel.

use engine::prelude::*;
use solvane_rules::fight::{Fight, FightEvent, UnitId};
use solvane_rules::inventory::Inventory;
use solvane_song::{Gesture, Music, Style, Weaver, STYLES};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// Samples per second the weave is made at. Engine resamples when the device differs.
const RATE: u32 = 48_000;

/// What the game tells a weave.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Say {
    Song(Style, bool),
    Combat(bool),
    Held(Option<usize>),
    Gesture(Gesture),
}

/// One bard's piece, made as it plays.
struct Weave {
    weaver: Weaver,
    say: Receiver<Say>,
    left: Vec<f32>,
    right: Vec<f32>,
}

impl Weave {
    fn new(music: Arc<Music>, seed: u32, say: Receiver<Say>) -> Self {
        Weave {
            weaver: Weaver::new(music, RATE as f32, seed),
            say,
            left: vec![],
            right: vec![],
        }
    }
}

impl LiveSound for Weave {
    fn rate(&self) -> u32 {
        RATE
    }

    fn fill(&mut self, out: &mut [f32]) -> bool {
        while let Ok(say) = self.say.try_recv() {
            match say {
                Say::Song(style, on) => self.weaver.set_song(style, on),
                Say::Combat(on) => self.weaver.set_combat(on),
                Say::Held(held) => self.weaver.set_held(held),
                Say::Gesture(Gesture::Run) => self.weaver.thrust(),
                Say::Gesture(Gesture::Stab) => self.weaver.vex(),
            }
        }
        let frames = out.len() / 2;
        // Engine asks for the same number of frames every time: these grow once.
        self.left.resize(frames, 0.0);
        self.right.resize(frames, 0.0);
        self.weaver.process(&mut self.left, &mut self.right);
        for (frame, (l, r)) in out.chunks_mut(2).zip(self.left.iter().zip(&self.right)) {
            frame[0] = *l;
            frame[1] = *r;
        }
        // It ends when the game stops it, never by itself.
        true
    }
}

/// What a bard's music should be doing now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wanted {
    /// By `Style as usize`: the songs the bard keeps up.
    pub songs: [bool; STYLES],
    pub combat: bool,
    /// The instrument they wear (an index into `Music::held`), if any.
    pub held: Option<usize>,
}

impl Wanted {
    pub fn any_song(&self) -> bool {
        self.songs.iter().any(|on| *on)
    }
}

/// Reads what `unit`'s music should be doing from the fight and what they wear. A song
/// counts while its status is on the bard and comes from the bard (not a song another
/// bard's aura put there); the dead sing nothing.
pub fn wanted(music: &Music, fight: &Fight, unit: UnitId, inventory: &Inventory) -> Wanted {
    let u = fight.unit(unit);
    let mut want = Wanted {
        combat: u.engaged(),
        held: inventory
            .worn()
            .iter()
            .find_map(|w| music.held_of(&w.item.base)),
        ..Wanted::default()
    };
    if u.alive() {
        for (status, _, _, from) in u.statuses(fight.time()) {
            if from == unit {
                if let Some(style) = music.songs.get(&status.id) {
                    want.songs[*style as usize] = true;
                }
            }
        }
    }
    want
}

/// A player as the music sees them this frame.
pub struct Heard<'a> {
    pub unit: UnitId,
    pub inventory: &'a Inventory,
    /// Their body in the world; `None` while it is not drawn.
    pub body: Option<EntityId>,
    /// The player at this screen: their music is not placed in the world.
    pub own: bool,
}

struct Playing {
    unit: UnitId,
    sound: SoundId,
    say: Sender<Say>,
    told: Wanted,
    /// Seconds since the last song stopped.
    quiet_s: f32,
    /// Its volume from the data (own or another's), before the player's level.
    base: f32,
    /// The volume Engine plays it at now.
    applied: f32,
}

impl Playing {
    /// Tells the weave what changed. `Err` when the weave is gone.
    fn tell(&mut self, want: Wanted) -> Result<(), ()> {
        let mut says = vec![];
        for style in Style::ALL {
            let on = want.songs[style as usize];
            if on != self.told.songs[style as usize] {
                says.push(Say::Song(style, on));
            }
        }
        if want.combat != self.told.combat {
            says.push(Say::Combat(want.combat));
        }
        if want.held != self.told.held {
            says.push(Say::Held(want.held));
        }
        for say in says {
            self.say.send(say).map_err(|_| ())?;
        }
        self.told = want;
        Ok(())
    }
}

/// Every bard's music in the world.
pub struct BardMusic {
    music: Arc<Music>,
    playing: Vec<Playing>,
    /// Runs and stabs waiting for the next [`BardMusic::update`].
    gestures: Vec<(UnitId, Gesture)>,
    started: u32,
    seed: u32,
    /// The player's bard-song level as a gain (Settings, `options::Levels`).
    level: f32,
}

impl BardMusic {
    /// `path` is `data/music.json`. `seed` makes this session's improvisations its own.
    pub fn load(path: &Path, seed: u32) -> Result<Self, String> {
        Ok(BardMusic {
            music: Arc::new(Music::load(path)?),
            playing: vec![],
            gestures: vec![],
            started: 0,
            seed,
            level: 1.0,
        })
    }

    /// The player's bard-song level, 0..1 (Settings); every weave follows it.
    pub fn set_level(&mut self, level: f32) {
        self.level = crate::options::Levels::gain(level);
    }

    /// How many bards are heard now.
    pub fn weaves(&self) -> usize {
        self.playing.len()
    }

    /// An ability that is heard when used (`gestures` in the data): a run, a stab.
    pub fn on_event(&mut self, event: &FightEvent) {
        if let FightEvent::Used { unit, ability, .. } = event {
            if let Some(gesture) = self.music.gestures.get(ability) {
                self.gestures.push((*unit, *gesture));
            }
        }
    }

    /// Brings every player's music in step with the game: starts a weave with a bard's
    /// first song (or run), tells it what changed, and lets it ring out and fade once the
    /// last song has stopped.
    pub fn update(&mut self, world: &mut World, fight: &Fight, players: &[Heard], dt: f32) {
        let rules = self.music.world.clone();
        let gestures = std::mem::take(&mut self.gestures);
        // Weaves of players who left, and weaves Engine no longer plays.
        self.playing.retain(|p| {
            let here = players.iter().any(|h| h.unit == p.unit);
            let sounding = world.audio().is_playing(p.sound);
            if !here && sounding {
                world.stop_sound(p.sound, rules.fade_s);
            }
            here && sounding
        });
        for heard in players {
            let want = wanted(&self.music, fight, heard.unit, heard.inventory);
            let mine: Vec<Gesture> = gestures
                .iter()
                .filter(|(unit, _)| *unit == heard.unit)
                .map(|(_, g)| *g)
                .collect();
            let at = self.playing.iter().position(|p| p.unit == heard.unit);
            let at = match at {
                Some(at) => at,
                None if want.any_song() || !mine.is_empty() => {
                    let base = if heard.own {
                        rules.volume
                    } else {
                        rules.others_volume
                    };
                    let play = if heard.own {
                        PlaySound::ambient().reverb(0.0).volume(base * self.level)
                    } else if let Some(body) = heard.body {
                        PlaySound::following(body)
                            .range(rules.near_m, rules.range_m)
                            .doppler(0.0)
                            .volume(base * self.level)
                    } else {
                        // Not drawn, so nowhere to hear them from; they start when they are.
                        continue;
                    };
                    let (say, hears) = channel();
                    self.started += 1;
                    let seed = self
                        .seed
                        .wrapping_add(self.started.wrapping_mul(0x9E37_79B9))
                        .wrapping_add(heard.unit as u32);
                    let weave = Weave::new(self.music.clone(), seed, hears);
                    let sound = world.play_live(weave, play.bus(Bus::Music));
                    self.playing.push(Playing {
                        unit: heard.unit,
                        sound,
                        say,
                        told: Wanted::default(),
                        quiet_s: 0.0,
                        base,
                        applied: base * self.level,
                    });
                    self.playing.len() - 1
                }
                None => continue,
            };
            let p = &mut self.playing[at];
            if (p.applied - p.base * self.level).abs() > 1e-3 {
                p.applied = p.base * self.level;
                world.audio_mut().set_volume(p.sound, p.applied);
            }
            let mut alive = p.tell(want).is_ok();
            for gesture in mine {
                alive &= p.say.send(Say::Gesture(gesture)).is_ok();
            }
            if want.any_song() {
                p.quiet_s = 0.0;
            } else {
                p.quiet_s += dt;
            }
            if !alive || p.quiet_s >= rules.ring_out_s {
                world.stop_sound(p.sound, rules.fade_s);
                self.playing.remove(at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Host, Kit, OpenGround};
    use crate::intent::Intent;
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn data() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| Rules::load(data()).unwrap())
    }

    fn music() -> Arc<Music> {
        Arc::new(Music::load(&data().join("music.json")).unwrap())
    }

    fn loudness(frames: &[f32]) -> f32 {
        (frames.iter().map(|v| v * v).sum::<f32>() / frames.len().max(1) as f32).sqrt()
    }

    #[test]
    fn a_bards_songs_are_wanted_while_they_are_up_and_only_then() {
        let music = music();
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        let kit = Kit {
            class: "bard".into(),
            level: 60,
            ..Kit::default()
        };
        let me = host.join_as("Lyra", kit, [0.0; 3], 0.0).unwrap();
        let unit = host.player(me).unwrap().unit;
        let want = |host: &Host| {
            wanted(
                &music,
                host.fight(),
                unit,
                host.inventory(me).expect("an inventory"),
            )
        };
        assert!(!want(&host).any_song());
        // A bard starts with an instrument to play.
        let held = want(&host).held.expect("a bard wears an instrument");
        assert!(!music.held[held].prop);

        host.apply_intent(me, Intent::UseAbility("chant_of_flame".into()));
        host.tick();
        let now = want(&host);
        assert!(now.songs[Style::FireDance as usize], "{now:?}");
        assert_eq!(now.songs.iter().filter(|on| **on).count(), 1);
        assert!(!now.combat);

        // More songs play together (the pool is the limit, not slots).
        for song in [
            "hymn_of_restoration",
            "selos_accelerando",
            "anthem_of_alacrity",
        ] {
            for _ in 0..120 {
                host.tick();
            }
            host.apply_intent(me, Intent::UseAbility(song.into()));
            host.tick();
        }
        let now = want(&host);
        assert_eq!(now.songs.iter().filter(|on| **on).count(), 4, "{now:?}");
        assert!(now.songs[Style::FireDance as usize], "{now:?}");
        assert!(now.songs[Style::Fanfare as usize], "{now:?}");

        // Using a song again turns it off, and the music follows.
        for _ in 0..120 {
            host.tick();
        }
        host.apply_intent(me, Intent::UseAbility("chant_of_flame".into()));
        host.tick();
        let now = want(&host);
        assert!(!now.songs[Style::FireDance as usize], "{now:?}");
        assert_eq!(now.songs.iter().filter(|on| **on).count(), 3, "{now:?}");
    }

    #[test]
    #[ignore = "slow: 132 ms here, over the 100 ms fast-test limit"]
    fn a_bard_with_a_song_up_is_heard_in_the_world_until_they_leave() {
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        let kit = Kit {
            class: "bard".into(),
            level: 60,
            ..Kit::default()
        };
        let me = host.join_as("Lyra", kit, [0.0; 3], 0.0).unwrap();
        let unit = host.player(me).unwrap().unit;
        let mut world = World::new();
        let mut bards = BardMusic::load(&data().join("music.json"), 3).unwrap();
        let heard =
            |host: &'_ Host| -> Vec<UnitId> { host.players().map(|(_, p)| p.unit).collect() };
        let frame = |bards: &mut BardMusic, world: &mut World, host: &Host, here: bool| {
            let players: Vec<Heard> = heard(host)
                .into_iter()
                .filter(|_| here)
                .map(|u| Heard {
                    unit: u,
                    inventory: host.inventory(me).expect("an inventory"),
                    body: None,
                    own: true,
                })
                .collect();
            bards.update(world, host.fight(), &players, 1.0 / 60.0);
            world.tick_audio(1.0 / 60.0);
        };
        // No song: silence, and nothing is started.
        frame(&mut bards, &mut world, &host, true);
        assert_eq!(bards.weaves(), 0);
        host.apply_intent(me, Intent::UseAbility("chant_of_flame".into()));
        host.tick();
        // The run is heard with it (an ability with a gesture).
        bards.on_event(&FightEvent::Used {
            unit,
            ability: "resonant_thrust".into(),
            target: unit,
            distance: 0.0,
        });
        frame(&mut bards, &mut world, &host, true);
        frame(&mut bards, &mut world, &host, true);
        assert_eq!(bards.weaves(), 1);
        let four_seconds = world.audio_mut().render_offline(4 * 48_000);
        assert!(
            loudness(&four_seconds) > 0.005,
            "{}",
            loudness(&four_seconds)
        );
        // The player leaves: their music fades and is gone.
        frame(&mut bards, &mut world, &host, false);
        assert_eq!(bards.weaves(), 0);
        world.audio_mut().render_offline(3 * 48_000);
        assert!(loudness(&world.audio_mut().render_offline(4800)) < 1e-4);
    }

    #[test]
    #[ignore = "slow: 227 ms here, over the 100 ms fast-test limit"]
    fn a_weave_plays_what_it_is_told_and_goes_quiet_when_the_songs_stop() {
        let music = music();
        let (say, hears) = channel();
        let mut weave = Weave::new(music.clone(), 7, hears);
        let mut block = vec![0.0f32; 512];
        let mut make = |weave: &mut Weave, seconds: f32| {
            let mut all = vec![];
            for _ in 0..(seconds * RATE as f32 / 256.0) as usize {
                block.fill(0.0);
                assert!(weave.fill(&mut block), "a weave never ends by itself");
                all.extend_from_slice(&block);
            }
            all
        };
        assert!(loudness(&make(&mut weave, 0.2)) < 1e-4, "no song, no sound");
        say.send(Say::Held(music.held_of("lute"))).unwrap();
        say.send(Say::Combat(true)).unwrap();
        say.send(Say::Song(Style::FireDance, true)).unwrap();
        say.send(Say::Song(Style::Reel, true)).unwrap();
        let playing = make(&mut weave, 3.5);
        assert!(loudness(&playing) > 0.01, "{}", loudness(&playing));
        assert!(playing.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        say.send(Say::Song(Style::FireDance, false)).unwrap();
        say.send(Say::Song(Style::Reel, false)).unwrap();
        // The bar ends, the notes ring out: by 12 seconds on it is still.
        make(&mut weave, 12.0);
        assert!(loudness(&make(&mut weave, 0.5)) < 0.003);
    }
}
