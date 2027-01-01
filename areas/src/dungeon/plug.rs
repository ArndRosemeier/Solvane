//! The rock before a false wall (docs/dungeons/secrets.md). Until somebody opens it the land is
//! drawn as if the hidden passage had never been carved: the room's own wall runs on across its
//! mouth, so there is nothing to see. Only the land asks for that ([`Warren::carve`]); walkers,
//! sight and the map know the passage ([`Warren::open`]) and are stopped by its door.
use super::{between_voxels, Hides, Secret, Warren};
use solvane_base::flat::Frame;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Before the wall that turns the rock reaches at least so far out from its foot, where the room's
/// own wall lies farther back (m); to the sides of it that fades out.
const LEAST_M: f32 = -0.1;
const FULL_ASIDE_M: f32 = 1.6;
const FULL_UP_M: f32 = 3.2;
const FADES: f32 = 0.7;
/// And at most so far: to the room's own wall where there is one so near, or over the wall that turns
/// where the hidden way runs on in the open before it.
const MOST_M: f32 = 4.5;
const NEXT_TO_IT_M: f32 = 0.6;
/// How far (m) before the wall's foot the passage is left out, where it runs on into the room,
/// how far behind it, and how far to each side and up and down.
const BEFORE_M: f32 = 5.;
pub(super) const BEHIND_M: f32 = 2.;
const ASIDE_M: f32 = 4.5;
const DOWN_M: f32 = 2.5;
const UP_M: f32 = 7.;
/// What is carved here (m behind the foot, over the floor) is the hidden way.
const HIDDEN_AT: [f32; 2] = [1.3, 1.];
/// Rock so deep looks the same to the voxels with or without the passage.
const DEEP_M: f32 = 3.;

/// One false wall's.
#[derive(Debug)]
struct Plug {
    id: String,
    at: [f32; 3],
    yaw_deg: f32,
    /// The pieces that are the hidden way.
    hidden: Vec<usize>,
    /// The farthest (m) from its foot that the rock reaches.
    most_m: f32,
    /// Whether the rock is out of the way.
    gone: AtomicBool,
}

impl Clone for Plug {
    fn clone(&self) -> Self {
        let Self { id, at, yaw_deg, hidden, most_m, gone } = self;
        Self { id: id.clone(), at: *at, yaw_deg: *yaw_deg, hidden: hidden.clone(), most_m: *most_m, gone: AtomicBool::new(gone.load(Relaxed)) }
    }
}

impl engine_shelf::Keep for Plug {
    fn put(&self, out: &mut engine_shelf::Out) {
        let Self { id, at, yaw_deg, hidden, most_m, gone: _ } = self;
        id.put(out);
        at.put(out);
        yaw_deg.put(out);
        hidden.put(out);
        most_m.put(out);
    }
    fn take(from: &mut engine_shelf::In<'_>) -> Result<Self, engine_shelf::Damaged> {
        use engine_shelf::Keep as K;
        Ok(Self { id: K::take(from)?, at: K::take(from)?, yaw_deg: K::take(from)?, hidden: K::take(from)?, most_m: K::take(from)?, gone: AtomicBool::new(false) })
    }
}

impl Plug {
    /// Where `p` lies in the wall's own frame (across, up, out of its face), if this plug has a say there.
    fn own(&self, p: [f32; 3]) -> Option<[f32; 3]> {
        let up = p[1] - self.at[1];
        if !(-DOWN_M..=UP_M).contains(&up) || (p[0] - self.at[0]).abs() > BEFORE_M + ASIDE_M || (p[2] - self.at[2]).abs() > BEFORE_M + ASIDE_M {
            return None;
        }
        let [across, out] = Frame::new(self.at, self.yaw_deg).to_own(p);
        (across.abs() <= ASIDE_M && (-BEHIND_M..=BEFORE_M).contains(&out)).then_some([across, up, out])
    }

    /// How open the place `own` is with the rock there, where it is `open` without.
    fn shut(&self, [across, up, out]: [f32; 3], open: f32, without: f32) -> f32 {
        let aside = (across.abs() - FULL_ASIDE_M).max(up - FULL_UP_M).max(0.);
        let least = out - LEAST_M + aside * FADES;
        open.min(without.max(out - self.most_m)).min(least)
    }
}

/// The rock before every false wall of a place.
#[derive(Clone, Debug, Default, engine_shelf::Keep)]
pub(super) struct Plugs(Vec<Plug>);

impl Plugs {
    pub(super) fn of(w: &Warren) -> Self {
        let walls = w.fittings.secrets.iter().filter(|s| s.is == Hides::Wall);
        let plug = |s: &Secret| {
            let [x, y, z] = super::delves::at_height(Frame::new(s.at, s.yaw_deg), [0., -HIDDEN_AT[0]], s.at[1] + HIDDEN_AT[1]);
            let hidden = w.pieces_at([x, y, z]);
            let room = |out: f32| w.air_without(super::delves::at_height(Frame::new(s.at, s.yaw_deg), [0., out], s.at[1] + HIDDEN_AT[1]), &hidden) > 0.;
            let most_m = if room(MOST_M - 0.3) { MOST_M } else { NEXT_TO_IT_M };
            Plug { id: s.id.clone(), at: s.at, yaw_deg: s.yaw_deg, hidden, most_m, gone: AtomicBool::new(false) }
        };
        Self(walls.map(plug).collect())
    }
}

impl Warren {
    /// [`Self::open`] as the land is to be drawn: shut up again wherever the rock before a false
    /// wall is in place; `all`: as if every one were.
    fn shut_up(&self, p: [f32; 3], all: bool) -> f32 {
        let open = self.open(p);
        if open < -DEEP_M {
            return open;
        }
        let plugs = self.plugs.0.iter().filter(|g| all || !g.gone.load(Relaxed));
        plugs.fold(open, |o, g| match g.own(p) {
            Some(own) => g.shut(own, o, self.air_without(p, &g.hidden)),
            None => o,
        })
    }

    /// [`Self::open`] for the land.
    pub(super) fn carved(&self, p: [f32; 3]) -> f32 {
        self.shut_up(p, false)
    }

    /// Whether `p`, a spot in the warren, is in the rock before a false wall just now.
    pub fn plugged(&self, p: [f32; 3]) -> bool {
        self.carved(p) <= 0. && self.open(p) > 0.
    }

    /// [`Self::open`] as if every false wall were rock.
    pub fn open_shut(&self, p: [f32; 3]) -> f32 {
        self.shut_up(p, true)
    }

    /// The land as it is drawn ([`Self::drawn_open`]) before anybody opened a false wall.
    pub fn drawn_shut(&self, p: [f32; 3]) -> f32 {
        between_voxels(p, |corner| self.shut_up(corner, true))
    }

    /// Takes the rock before the false wall `id` out of the land, or puts it back. Says which
    /// ground (x, z; low and high) is to be made anew, if anything changed.
    pub fn unplug(&self, id: &str, gone: bool) -> Option<[[f32; 2]; 2]> {
        let plug = self.plugs.0.iter().find(|g| g.id == id)?;
        if plug.gone.swap(gone, Relaxed) == gone {
            return None;
        }
        let frame = Frame::new(plug.at, plug.yaw_deg);
        let corners = [[-ASIDE_M, -BEHIND_M], [ASIDE_M, -BEHIND_M], [-ASIDE_M, BEFORE_M], [ASIDE_M, BEFORE_M]].map(|c| frame.to_world(c));
        let by = |k: usize, pick: fn(f32, f32) -> f32| corners.iter().map(|c| c[k]).reduce(pick).expect("four corners");
        Some([[by(0, f32::min), by(1, f32::min)], [by(0, f32::max), by(1, f32::max)]])
    }

    /// How far the rock before the false wall `s` reaches out from its foot, `across` from its middle
    /// and `up` from the floor (m), as it is drawn.
    pub fn rock_before(&self, s: &Secret, across: f32, up: f32) -> f32 {
        Self::rock_by(s, across, up, |corner| self.shut_up(corner, true))
    }

    /// [`Self::rock_before`], with what a `voxel`'s corner says.
    fn rock_by(s: &Secret, across: f32, up: f32, voxel: impl Fn([f32; 3]) -> f32) -> f32 {
        const STEP_M: f32 = 0.25;
        let frame = Frame::new(s.at, s.yaw_deg);
        let open = |out: f32| between_voxels(super::delves::at_height(frame, [across, out], s.at[1] + up), &voxel) > 0.;
        // From out in the room towards the wall. (A step of its floor may be before that.)
        let outs = (0..).map(|i| MOST_M + 0.5 - i as f32 * STEP_M).take_while(|out| *out > -0.6);
        let Some(rock) = outs.skip_while(|out| !open(*out)).find(|out| !open(*out)) else { return super::FALSE_WALL_M * 0.5 };
        let (mut lo, mut hi) = (rock, rock + STEP_M);
        for _ in 0..4 {
            let mid = (lo + hi) * 0.5;
            if open(mid) { hi = mid } else { lo = mid }
        }
        lo
    }

    pub(super) fn measure_rock(&mut self) {
        let rock = |s: &Secret| {
            // (The steps along these lines share nearly all their corners, and a corner is dear to ask for.)
            let known = RefCell::new(HashMap::new());
            let voxel = |p: [f32; 3]| *known.borrow_mut().entry(p.map(f32::to_bits)).or_insert_with(|| self.shut_up(p, true));
            super::secrets::ROCK_AT_M.map(|x| Self::rock_by(s, x, 0.8, voxel).max(Self::rock_by(s, x, 1.4, voxel)))
        };
        let all: Vec<_> = self.fittings.secrets.iter().map(|s| if s.is == Hides::Wall { rock(s) } else { [0.; 3] }).collect();
        for (s, rock) in self.fittings.secrets.iter_mut().zip(all) {
            s.rock_m = rock;
        }
    }

    /// Whether the rock before the false wall `id` would bury whoever stands at `feet`.
    pub fn plug_buries(&self, id: &str, [x, y, z]: [f32; 3]) -> bool {
        let p = [x, y + 0.9, z];
        // (As walkers feel the land: nobody who leans on the rock from outside is in it.)
        let near = self.plugs.0.iter().any(|g| g.id == id && g.own(p).is_some());
        near && self.drawn_shut(p) <= 0. && self.drawn_open(p) > 0.
    }

    /// Every false wall of the place.
    pub fn false_walls(&self) -> impl Iterator<Item = &Secret> {
        self.fittings.secrets.iter().filter(|s| s.is == Hides::Wall)
    }
}

#[cfg(test)]
mod tests {
    use super::super::WarrenFile;
    use super::*;

    /// Over every false wall of the game: as long as it is shut there is rock before it and none
    /// of the hidden way shows through, and opened it is the land that was carved.
    #[test]
    #[ignore = "slow: every dungeon of the game"]
    fn rock_shuts_every_false_wall_and_goes() {
        let (mut all, mut faults) = (0, vec![]);
        for entry in std::fs::read_dir(solvane_base::repo::data().join("dungeons")).unwrap() {
            let file: WarrenFile = solvane_base::files::read_json(&entry.unwrap().path()).unwrap();
            let w = Warren::new(file).unwrap();
            for s in w.false_walls() {
                all += 1;
                let frame = Frame::new(s.at, s.yaw_deg);
                let spot = |x: f32, y: f32, z: f32| super::super::delves::at_height(frame, [x, z], s.at[1] + y);
                let open = |x: f32, y: f32, z: f32| w.drawn_shut(spot(x, y, z)) > 0.;
                for (x, up) in [-1.2, 0., 1.2].into_iter().flat_map(|x| [0.8, 1.4, 2., 2.8].map(|y| (x, y))) {
                    let rock = w.rock_before(s, x, up);
                    let through = (1..15).map(|i| i as f32 * 0.1).find(|d| open(x, up, rock - d));
                    if !(-0.5..=5.).contains(&rock) || through.is_some() {
                        faults.push(format!("{} {} at {x}, {up}: rock to {rock}, a hole after {through:?}", w.id(), s.id));
                    }
                }
                let measured = super::super::secrets::ROCK_AT_M.map(|x| w.rock_before(s, x, 0.8).max(w.rock_before(s, x, 1.4)));
                assert_eq!(s.rock_m, measured, "{} {}", w.id(), s.id);
                // Somebody in the hidden way would be buried, somebody in the room is not.
                let room = spot(0., 0., s.rock_m.into_iter().fold(0.3, f32::max) + 1.);
                let buries = [room, spot(0., 0., -0.5)].map(|feet| w.plug_buries(&s.id, feet));
                if buries != [false, true] {
                    faults.push(format!("{} {} buries in the room, behind: {buries:?}; {:?}", w.id(), s.id, s.rock_m));
                }
                let behind = spot(0., 1., -0.5);
                assert!(w.carve(behind, 50.) > 0. && w.plugged(behind), "{} {} stands open", w.id(), s.id);
                assert!(w.unplug(&s.id, true).is_some() && w.unplug(&s.id, true).is_none());
                assert!(w.carve(behind, 50.) == -w.open(behind) && !w.plugged(behind));
            }
        }
        assert!(all > 200, "{all}");
        assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
    }
}
