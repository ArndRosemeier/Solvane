//! Only the live host can take a consistent snapshot. Encoding its map,
//! serializing files and rotating backups belong to a single background writer.
//! There is at most one outstanding checkpoint per play session.
use crate::companions::{PartyFiles, Roster};
use solvane_rules::{
    inventory::Stack,
    save::{CharacterSave, SaveDir, SaveError, WorldSave},
};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError};
use std::thread::JoinHandle;

pub(super) struct Snapshot {
    pub hero: CharacterSave,
    pub world: Option<WorldSave>,
    pub chest: Option<Vec<Option<Stack>>>,
    pub party: PartyFiles,
}

impl Snapshot {
    /// Explicit saves are barriers: never leave on a failed write.
    pub fn finish_save(
        &mut self,
        saves: &SaveDir,
        roster: &mut Roster,
        leave: &mut Option<bool>,
    ) -> Result<(), SaveError> {
        match self.write(saves) {
            Ok(()) => {
                roster.acknowledge(&self.party);
                Ok(())
            }
            Err(e) => {
                *leave = None;
                Err(e)
            }
        }
    }

    // All saves share this order. A crash between the chest and the character
    // should leave a duplicate rather than lose an item. A broken companion
    // folder must not prevent the hero and world from being saved.
    fn write(&mut self, saves: &SaveDir) -> Result<(), SaveError> {
        self.hero.chart = self.hero.chart.to_save();
        let primary = (|| {
            if let Some(cells) = &self.chest {
                saves.save_heirloom(cells)?;
            }
            saves.save_character(&self.hero)?;
            if let Some(world) = &self.world {
                saves.save_world(world)?;
            }
            Ok(())
        })();
        primary.and(self.party.write())
    }
}

pub(super) struct Writer {
    send: Option<SyncSender<Snapshot>>,
    done: Receiver<Result<PartyFiles, SaveError>>,
    worker: Option<JoinHandle<()>>,
    pending: bool,
}

fn stopped() -> SaveError {
    SaveError("The autosave worker stopped. Use Save from the game menu.".into())
}

impl Writer {
    pub fn new(saves: SaveDir) -> std::io::Result<Self> {
        let (send, jobs) = mpsc::sync_channel::<Snapshot>(1);
        let (reply, done) = mpsc::sync_channel(1);
        let worker = engine::parallel::spawn_background("solvane-save", move || {
            while let Ok(mut job) = jobs.recv() {
                let result = job.write(&saves).map(|()| job.party);
                if reply.send(result).is_err() {
                    break;
                }
            }
        })?;
        Ok(Self {
            send: Some(send),
            done,
            worker: Some(worker),
            pending: false,
        })
    }

    pub fn pending(&self) -> bool {
        self.pending
    }

    pub fn submit(&mut self, job: Snapshot) -> Result<(), SaveError> {
        if self.pending {
            return Err(SaveError("Previous autosave still in progress".into()));
        }
        self.send
            .as_ref()
            .unwrap()
            .try_send(job)
            .map_err(|_| stopped())?;
        self.pending = true;
        Ok(())
    }

    /// Ordinary frames never wait. An explicit save, a guest leaving, or
    /// parting with a companion must finish the older write before replacing it.
    pub fn complete(&mut self, roster: &mut Roster, wait: bool) -> Option<Result<(), SaveError>> {
        if !self.pending {
            return None;
        }
        let result = if wait {
            self.done.recv().unwrap_or_else(|_| Err(stopped()))
        } else {
            match self.done.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => Err(stopped()),
            }
        };
        self.pending = false;
        Some(result.map(|files| roster.acknowledge(&files)))
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        // A single reply always fits, even when an unexpected exit skips polling.
        self.send.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[test]
#[ignore = "slow: writes and rotates real save files"]
fn autosaves_are_ordered_and_drain_on_exit() {
    use crate::{demo_character, now_s, test_rules, version};
    use solvane_rules::chart::Chart;
    let r = test_rules();
    let dir =
        std::env::temp_dir().join(format!("solvane-writer-{}-{}", std::process::id(), now_s()));
    std::fs::create_dir(&dir).unwrap();
    let saves = SaveDir::new(&dir, r);
    let mut hero = demo_character(r, "Dawn", "elf", "magician", 2).unwrap();
    hero.chart = Chart::new("test", [0., 0., 128., 128.], 2.);
    hero.chart.reveal_disc(20., 40., 9.);
    let snapshot = |time| {
        let mut hero = hero.clone();
        hero.saved_at = time;
        Snapshot {
            hero,
            world: Some(WorldSave::new("Test", version(), time)),
            chest: Some(vec![None, None]),
            party: PartyFiles::default(),
        }
    };
    let mut roster = Roster::default();
    let mut writer = Writer::new(saves.clone()).unwrap();
    // A failed chest write cannot commit the character or world.
    std::fs::create_dir(saves.heirloom_path()).unwrap();
    writer.submit(snapshot(1)).unwrap();
    assert!(writer.submit(snapshot(2)).is_err());
    assert!(writer.complete(&mut roster, true).unwrap().is_err());
    assert!(!saves.character_path(&hero.file_stem()).exists());
    std::fs::remove_dir(saves.heirloom_path()).unwrap();
    writer.submit(snapshot(3)).unwrap();
    writer.complete(&mut roster, true).unwrap().unwrap();
    assert!(writer.complete(&mut roster, false).is_none());
    assert_eq!(saves.load_heirloom().unwrap().len(), 2);
    let read = || saves.load_character(&hero.file_stem(), version()).unwrap();
    assert_eq!(read().chart, hero.chart.to_save());
    assert_eq!(read().saved_at, 3);
    writer.submit(snapshot(4)).unwrap();
    drop(writer);
    assert_eq!(read().saved_at, 4);
    assert_eq!(
        saves
            .load_world("Test", version())
            .unwrap()
            .unwrap()
            .saved_at,
        4
    );
    std::fs::remove_dir_all(dir).unwrap();
}
