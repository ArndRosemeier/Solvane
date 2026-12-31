//! A level crossing over an open chamber. A hollow root carries two walks.
//! Rendering, collision and creature footing use this same cross section.
use super::WarrenError;
use serde::Deserialize;
use solvane_base::flat;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum SpanKind {
    #[default]
    HollowRoot,
    Brig,
    Gantry,
    /// A level stone walk backed by a gallery, with an end rail.
    Gallery,
    /// A solid raised ledge extending into a dry chamber.
    Shelf,
    /// A stone bridge: on piers of columns under a realm's sky, or in one low arch over the
    /// water of a hall.
    Arch,
    /// Stone slabs hung on chains from the roof, with a low kerb and no rail.
    Hung,
    /// Planks on posts over the water of a hall, with a mooring post here and there.
    Jetty,
}

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Crossing {
    /// Centreline of the upper walk in world metres.
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub width_m: f32,
    #[serde(default)]
    pub kind: SpanKind,
    #[serde(default)]
    pub depth_m: f32,
}

impl Crossing {
    pub fn length(&self) -> f32 {
        flat::dist(self.to, self.from)
    }

    pub(super) fn validate(&self) -> Result<(), WarrenError> {
        if self.from[1] != self.to[1]
            || !(12.0..=160.0).contains(&self.length())
            || !(3.0..=9.0).contains(&self.width_m)
            || match self.kind {
                SpanKind::HollowRoot => !(8.0..=18.0).contains(&self.depth_m),
                SpanKind::Brig => self.depth_m != 0. || self.length() < 55. || self.width_m < 7.,
                SpanKind::Gantry | SpanKind::Gallery | SpanKind::Shelf | SpanKind::Arch | SpanKind::Hung | SpanKind::Jetty => self.depth_m != 0.,
            }
        {
            return Err(WarrenError(format!("invalid crossing {self:?}")));
        }
        Ok(())
    }

    fn floors(&self) -> impl Iterator<Item = f32> {
        let y = self.from[1];
        std::iter::once(y).chain((self.depth_m > 0.).then_some(y - self.depth_m))
    }

    /// Reject a sightline crossing either walk even in a completely open vault.
    pub(super) fn blocks(&self, a: [f32; 3], b: [f32; 3]) -> bool {
        if a[1] == b[1] {
            return false;
        }
        self.floors().any(|h| {
            let t = (h - a[1]) / (b[1] - a[1]);
            if !(0.0..=1.0).contains(&t) {
                return false;
            }
            let at = |i: usize| a[i] + (b[i] - a[i]) * t;
            self.below([at(0), h, at(2)], h).is_some()
        })
    }

    pub(super) fn below(&self, [x, y, z]: [f32; 3], end: f32) -> Option<f32> {
        let [a, _, b] = self.from;
        let (u, v) = (self.to[0] - a, self.to[2] - b);
        let d = self.length();
        let along = (x - a) * u + (z - b) * v;
        let across = (x - a) * v - (z - b) * u;
        if along < 0. || along > u * u + v * v || across.abs() > self.width_m * 0.5 * d {
            return None;
        }
        self.floors().find(|h| (end..=y).contains(h))
    }
}

#[test]
fn hollow_has_two_floors_and_open_air_below() {
    let mut r = Crossing {
        from: [1., 32., 2.],
        to: [31., 32., 42.],
        kind: SpanKind::HollowRoot,
        depth_m: 12.,
        width_m: 5.,
    };
    assert!(r.validate().is_ok());
    assert_eq!(r.below([16., 35., 22.], 0.), Some(32.));
    assert_eq!(r.below([16., 23., 22.], 0.), Some(20.));
    for (p, end) in [
        ([16., 19., 22.], 0.),
        ([16., 25., 22.], 21.),
        ([20., 34., 22.], 0.),
        ([0., 34., 1.], 0.),
    ] {
        assert_eq!(r.below(p, end), None);
    }
    assert!(r.blocks([16., 21., 22.], [16., 19., 22.]));
    assert!(!r.blocks([24., 21., 22.], [24., 19., 22.]));
    r.to[1] += 1.;
    assert!(r.validate().is_err());
}

#[test]
fn the_hold_is_open_under_a_single_deck() {
    let brig = Crossing {
        kind: SpanKind::Brig,
        from: [-40., -31., 3.],
        to: [40., -31., 3.],
        width_m: 8.,
        depth_m: 0.,
    };
    assert!(brig.validate().is_ok());
    assert_eq!(brig.below([0., -30., 4.], -60.), Some(-31.));
    assert_eq!(brig.below([0., -32., 4.], -60.), None);
    assert!(brig.blocks([0., -30., 4.], [1., -40., 4.]));
    assert!(!brig.blocks([0., -30., 12.], [0., -40., 12.]));
}
