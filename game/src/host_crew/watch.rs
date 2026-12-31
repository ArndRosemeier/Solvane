//! A crew that keeps watches (`bell_s`), as on a ship: whoever is at home strikes a bell every so many
//! seconds, by the clock of the world. At each stroke the next pair has the watch and sets out on its
//! round, and under an alarm it goes where the visitor was seen last. Between two strokes nobody
//! comes. When nobody at home is left to strike it, the watch changes no more: whoever is out walks
//! home and stays there.
use super::{Band, CrewWord};
use crate::host::Host;

#[derive(Default)]
pub(super) struct Watch {
    /// The stroke this crew heard last, counted from the beginning of the world.
    struck: Option<u64>,
    /// The pair that was called and has not set out yet.
    called: Option<usize>,
}

impl Host {
    /// Which of the pairs has the watch at stroke `stroke`: they take turns, those of this density.
    fn on_watch(&self, band: &Band, stroke: u64) -> Option<usize> {
        let pairs: Vec<usize> = (0..band.crew.pairs.len()).filter(|i| self.crew_part_out(band, Some(*i))).collect();
        pairs.get((stroke % pairs.len().max(1) as u64) as usize).copied()
    }

    /// For how long (s) pair `i` has had the watch now, by the clock. `None`: it is another's.
    pub(super) fn watch_since(&self, band: &Band, i: usize, now: f32) -> Option<f32> {
        let every = band.crew.bell_s?;
        (self.on_watch(band, (now / every) as u64) == Some(i)).then_some(now.rem_euclid(every))
    }

    /// Strikes the bell when it is time.
    pub(super) fn crew_watch(&mut self, band: &mut Band, now: f32) {
        let Some(every) = band.crew.bell_s else { return };
        let stroke = (now / every) as u64;
        if band.watch.struck.replace(stroke).is_none_or(|last| last == stroke) {
            return;
        }
        let ringer = self.crew_units(band, None).into_iter().find(|u| !self.fight.unit(*u).engaged() && !self.fight.unit(*u).charmed());
        let Some(ringer) = ringer else { return };
        let n = band.walks.len();
        let turn = self.on_watch(band, stroke).unwrap_or(0);
        band.watch.called = (0..n).map(|k| (turn + k) % n).find(|i| !self.crew_units(band, Some(*i)).is_empty());
        self.crew_says(ringer, CrewWord::Rings);
    }

    /// Whether the bell has called pair `i`, and it can go: never into a fight of the others.
    /// It has the watch from then on.
    pub(super) fn takes_the_watch(&self, band: &mut Band, i: usize) -> bool {
        let fights = |u| self.fight.unit(u).engaged() && self.fight.unit(u).alive();
        if band.watch.called != Some(i) || band.parts().flat_map(|p| self.crew_units(band, p)).any(fights) {
            return false;
        }
        band.watch.called = None;
        true
    }
}
