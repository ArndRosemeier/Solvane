//! Transit volumes in world metres. Protection and buoyancy deliberately
//! have different extents. A landing can be safe without lift. Protection
//! is an axis-aligned box. A lift is an upright octagonal shaft inscribed
//! in its bounds, its flat sides facing the axes, like the wells' veils.
use crate::fight::Pos;

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub low: Pos,
    pub high: Pos,
}

impl Bounds {
    pub fn contains(&self, p: Pos) -> bool {
        (0..3).all(|i| p[i] >= self.low[i] && p[i] <= self.high[i])
    }

    /// Inside the upright octagon inscribed in the box: flat sides on the
    /// box's faces, the four vertical corners cut off at 45 degrees.
    pub fn holds_octagon(&self, p: Pos) -> bool {
        if !self.contains(p) {
            return false;
        }
        let along = |i: usize| {
            let half = (self.high[i] - self.low[i]) * 0.5;
            (p[i] - (self.low[i] + half)).abs() / half.max(f32::EPSILON)
        };
        along(0) + along(2) <= std::f32::consts::SQRT_2
    }

    /// Clip the entire segment, including grazing shots and point probes.
    fn cuts(&self, a: Pos, b: Pos) -> bool {
        let (mut start, mut end) = (0f32, 1f32);
        for i in [0, 2, 1] {
            if a[i].max(b[i]) < self.low[i] || a[i].min(b[i]) > self.high[i] {
                return false;
            }
            let delta = b[i] - a[i];
            if delta == 0. {
                continue;
            }
            let t = (self.low[i] - a[i]) / delta;
            let u = (self.high[i] - a[i]) / delta;
            start = start.max(t.min(u));
            end = end.min(t.max(u));
            if start > end {
                return false;
            }
        }
        true
    }
}

#[derive(Clone, Debug, Default)]
/// Mutate only via Passages registration methods.
pub struct Passages {
    extent: Option<Bounds>,
    safe: Vec<Bounds>,
    rooms: Vec<Bounds>,
    decks: Vec<Bounds>,
    lifts: Vec<Bounds>,
    entries: Vec<(Bounds, f32, f32)>,
}

impl Passages {
    /// Gather stationary sites before the first update of moving decks.
    pub fn include(&mut self, site: &Self) {
        for &zone in &site.safe {
            self.protect(zone);
        }
        self.lifts.extend_from_slice(&site.lifts);
        for &zone in &site.rooms {
            self.room(zone);
        }
        self.entries.extend_from_slice(&site.entries);
    }

    fn encompass(&mut self, zone: Bounds) {
        let e = self.extent.get_or_insert(zone);
        for i in 0..3 {
            e.low[i] = e.low[i].min(zone.low[i]);
            e.high[i] = e.high[i].max(zone.high[i]);
        }
    }

    /// An encounter stays inside its room. Both sides of the threshold
    /// remain ordinary combat space when attacker and target are together.
    pub fn room(&mut self, zone: Bounds) {
        self.encompass(zone);
        self.rooms.push(zone);
    }

    pub fn separates(&self, a: Pos, b: Pos) -> bool {
        self.rooms.iter().any(|room| room.contains(a) != room.contains(b))
    }

    pub fn protect(&mut self, zone: Bounds) {
        self.encompass(zone);
        self.safe.push(zone);
    }
    pub fn lift(&mut self, field: Bounds) {
        self.protect(field);
        self.lifts.push(field);
    }
    /// Only the entry changes. A rider above it keeps the usual controls,
    /// and slow descent and protection never switch off.
    pub fn periodic_lift(&mut self, field: Bounds, entry_top: f32, period: f32, duration: f32) {
        self.lift(field);
        let mut entry = field;
        entry.high[1] = entry_top;
        self.entries.push((entry, period, duration));
    }
    pub fn can_rise(&self, p: Pos, now: f32) -> bool {
        self.entries.iter().all(|(entry, period, duration)| {
            !entry.holds_octagon(p) || now.rem_euclid(*period) < *duration
        })
    }
    pub fn is_empty(&self) -> bool {
        self.extent.is_none() && self.decks.is_empty()
    }
    /// Only endpoints on transport are safe. Empty decks neither stop a
    /// shot across the shaft nor grant the buoyancy of an Ascension Well.
    pub fn moving_decks(&mut self, decks: impl Iterator<Item = Bounds>) {
        self.decks.clear();
        self.decks.extend(decks);
    }
    pub fn covers(&self, p: Pos) -> bool {
        if self.decks.iter().any(|d| d.contains(p)) {
            return true;
        }
        self.extent.is_some_and(|e| e.contains(p)) && self.safe.iter().any(|b| b.contains(p))
    }
    pub fn blocks(&self, a: Pos, b: Pos) -> bool {
        self.extent.is_some_and(|e| e.cuts(a, b))
            && (self.separates(a, b) || self.safe.iter().any(|v| v.cuts(a, b)))
    }
    /// At a junction the higher field takes over before the lower one brakes.
    pub fn ceiling(&self, p: Pos) -> Option<f32> {
        if !self.extent?.contains(p) {
            return None;
        }
        self.lifts
            .iter()
            .filter(|v| v.holds_octagon(p))
            .map(|v| v.high[1])
            .reduce(f32::max)
    }
}

#[test]
fn a_room_keeps_combat_on_one_floor_without_protecting_its_occupants() {
    let mut site = Passages::default();
    site.room(Bounds { low: [-4., 10., -4.], high: [4., 20., 4.] });
    let mut whole = Passages::default();
    whole.include(&site);
    let inside = [0., 12., 0.];
    assert!(!whole.covers(inside));
    assert!(!whole.blocks(inside, [4., 12., 2.]));
    for outside in [[0., 8., 0.], [4.1, 12., 2.], [0., 21., 0.]] {
        assert!(whole.blocks(inside, outside) && whole.blocks(outside, inside));
    }
}

#[test]
fn distant_wells_keep_independent_entry_rules_in_either_order() {
    let mut timed = Passages::default();
    timed.periodic_lift(Bounds { low: [-3.,0.,-3.], high:[3.,40.,3.] }, 1.,10.,2.);
    let mut open = Passages::default();
    open.lift(Bounds { low: [97.,0.,-3.], high:[103.,80.,3.] });
    for (a,b) in [(&open,&timed),(&timed,&open)] {
        let mut both=Passages::default();
        both.include(a);
        both.include(b);
        assert!(!both.can_rise([0.;3],2.));
        assert!(both.can_rise([0.;3],10.));
        assert!(both.can_rise([100.,0.,0.],2.));
        assert_eq!(both.ceiling([100.,0.,0.]),Some(80.));
        assert_eq!(both.ceiling([103.,0.,3.]),None);
        assert!(!both.covers([50.,0.,0.]));
        assert!(both.blocks([90.,30.,0.],[110.,30.,0.]));
    }
}

#[test]
fn transit_blocks_both_ways_but_leaves_the_floor_above_open() {
    let mut net = Passages::default();
    net.lift(Bounds {
        low: [-2., 0., -2.],
        high: [2., 12., 2.],
    });
    let a = [-12., 1., 0.];
    let b = [12., 8., 0.];
    assert!(net.blocks(a, b) && net.blocks(b, a));
    assert!(!net.blocks(a, [-3., 0., 0.]));
    assert!(!net.blocks([-8., 13., 0.], [8., 13., 0.]));
    assert!(net.blocks([0., -1., 0.], [0., 16., 0.]));
    assert!(!net.blocks([-3., 1., 1.], [1., 1., 9.]));
    net.lift(Bounds {
        low: [-2., 11., -2.],
        high: [2., 24., 2.],
    });
    assert_eq!(net.ceiling([0., 11., 0.]), Some(24.));
}

#[test]
fn a_lift_is_an_octagon_inside_its_bounds() {
    let mut net = Passages::default();
    net.lift(Bounds {
        low: [-2., 0., -2.],
        high: [2., 12., 2.],
    });
    assert_eq!(net.ceiling([1.9, 1., 0.]), Some(12.));
    assert_eq!(net.ceiling([1.3, 1., 1.3]), Some(12.));
    assert_eq!(net.ceiling([1.9, 1., 1.9]), None);
    assert!(net.covers([1.9, 1., 1.9]));
}

#[test]
fn closing_the_entry_keeps_the_shaft_and_return_safe() {
    let mut net = Passages::default();
    net.periodic_lift(
        Bounds {
            low: [-2., -2., -2.],
            high: [2., 45., 2.],
        },
        1.,
        60.,
        20.,
    );
    let foot = [0.; 3];
    assert!(net.can_rise(foot, 19.) && !net.can_rise(foot, 20.) && net.can_rise(foot, 60.));
    assert!(net.can_rise([0., 2., 0.], 21.));
    assert!(net.covers(foot) && net.ceiling(foot) == Some(45.));
}
