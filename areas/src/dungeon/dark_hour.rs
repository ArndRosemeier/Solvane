//! A place whose light turns from time to time (docs/dungeons/dark_hours.md): the lamps of some of
//! its wings take another colour, and while they do its enemies are stronger. One sees it coming,
//! and it ends by itself. Lamps in the `spared` rooms stay as they are, and nobody is stronger there.
use super::{HazardPhase, PieceKind, Warren, WarrenError, WarrenFile};
use serde::Deserialize;

/// The shortest warning, and the least of the time that is left calm.
const WARNS_S: f32 = 4.;
const CALM: f32 = 0.6;

#[derive(Clone, Debug, Deserialize, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct DarkHour {
    /// From one to the next (s), how long it lasts, and for how long one sees it coming.
    pub every_s: f32,
    pub lasts_s: f32,
    pub warns_s: f32,
    /// The wings it comes to, by name.
    pub wings: Vec<String>,
    /// Rooms and passages of those wings that it never reaches.
    #[serde(default)]
    pub spared: Vec<String>,
    /// The colour of the lamps while it lasts (sRGB).
    pub color: [u8; 3],
    /// What one is told when it comes, and when it is over.
    pub says: String,
    pub over: String,
}

impl DarkHour {
    /// The same for the host and for every guest: it hangs on the host's clock alone.
    pub fn phase(&self, host_time_s: f32) -> HazardPhase {
        HazardPhase::at(host_time_s, self.every_s, self.warns_s / self.every_s, self.lasts_s / self.every_s)
    }

    /// How long it still lasts (s), if it is on.
    pub fn left_s(&self, host_time_s: f32) -> Option<f32> {
        match self.phase(host_time_s) {
            HazardPhase::Active(p) => Some((1. - p) * self.lasts_s),
            _ => None,
        }
    }

    pub(super) fn check(&self, file: &WarrenFile) -> Result<(), WarrenError> {
        let wrong = |why: String| Err(WarrenError(format!("{}: dark_hour {why}", file.id)));
        let times = [self.every_s, self.lasts_s, self.warns_s];
        if times.iter().any(|t| !t.is_finite() || *t <= 0.) || self.warns_s < WARNS_S {
            return wrong(format!("needs times above 0, and a warning of {WARNS_S} s"));
        }
        if self.lasts_s + self.warns_s > self.every_s * (1. - CALM) {
            return wrong(format!("leaves less than {} % of the time calm", CALM * 100.));
        }
        if let Some(w) = self.wings.iter().find(|w| file.wings.iter().all(|f| f.name != **w)) {
            return wrong(format!("names no wing of the place: {w}"));
        }
        if let Some(r) = self.spared.iter().find(|r| file.pieces.iter().all(|p| p.id != **r)) {
            return wrong(format!("spares no room of the place: {r}"));
        }
        if self.wings.is_empty() || self.says.trim().is_empty() || self.over.trim().is_empty() {
            return wrong("needs wings, `says` and `over`".into());
        }
        Ok(())
    }
}

impl Warren {
    pub fn dark_hour(&self) -> Option<&DarkHour> {
        self.file.dark_hour.as_ref()
    }

    /// Whether the dark hour comes to where these feet stand.
    pub fn dark_at(&self, feet: [f32; 3]) -> bool {
        let Some(d) = self.dark_hour() else { return false };
        let p = [feet[0], feet[1] + 1., feet[2]];
        let there = self.wing_index(p).is_some_and(|i| d.wings.contains(&self.file.wings[i].name));
        there && !self.spared_at(d, feet)
    }

    /// A room that is spared is so to its walls; a passage only outside of other rooms.
    fn spared_at(&self, d: &DarkHour, feet: [f32; 3]) -> bool {
        let (mut spared, mut room) = ([false; 2], false);
        self.occupied_pieces(feet, |i| {
            let chamber = matches!(self.file.pieces[i].kind, PieceKind::Chamber { .. });
            let is = d.spared.contains(&self.file.pieces[i].id);
            spared[usize::from(chamber)] |= is;
            room |= chamber && !is;
        });
        spared[1] || spared[0] && !room
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hour() -> DarkHour {
        DarkHour {
            every_s: 200.,
            lasts_s: 30.,
            warns_s: 6.,
            wings: vec!["The Water Clock".into()],
            spared: vec!["dripstone".into()],
            color: [255, 40, 20],
            says: "a".into(),
            over: "b".into(),
        }
    }

    #[test]
    fn it_comes_at_its_time_to_its_wings_and_spares_its_rooms() {
        let with = |d: DarkHour| {
            let mut file: WarrenFile = serde_json::from_str(include_str!("../../../data/dungeons/hollow_sun.json")).unwrap();
            file.dark_hour = Some(d);
            Warren::new(file).map_err(|e| e.0)
        };
        let w = with(hour()).unwrap();
        let d = w.dark_hour().unwrap();
        assert_eq!((d.phase(10.), d.left_s(10.)), (HazardPhase::Dormant, None));
        assert!(matches!(d.phase(167.), HazardPhase::Warning(_)));
        assert!((d.left_s(180.).unwrap() - 20.).abs() < 0.01 && d.left_s(380.).is_some());
        let at = |id: &str| match w.file.pieces.iter().find(|p| p.id == id).map(|p| &p.kind) {
            Some(PieceKind::Chamber { at, .. }) => *at,
            _ => panic!("no room {id}"),
        };
        assert!(w.dark_at(at("water_clock")) && w.dark_at(at("toll")));
        assert!(!w.dark_at(at("dripstone")), "a spared room keeps its light");
        assert!(!w.dark_at(at("false_dawn")), "another wing");
        assert!(with(DarkHour { wings: vec!["Nowhere".into()], ..hour() }).unwrap_err().contains("Nowhere"));
        assert!(with(DarkHour { spared: vec!["nowhere".into()], ..hour() }).is_err());
        assert!(with(DarkHour { lasts_s: 90., ..hour() }).unwrap_err().contains("calm"));
    }
}
