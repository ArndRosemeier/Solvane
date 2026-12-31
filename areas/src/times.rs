//! When somebody is out: the hours of the day and what the sky does.
//!
//! `active` in the data is a list of entries, and one of them is enough. An
//! entry is one word or several that all have to hold: `["night", "fog"]` is
//! by night and in any fog, `["night fog"]` only in the fog of a night.

/// The hours an entry may name. Day 6 to 20, night 20 to 6, dawn 4 to 8, dusk 17 to 21. Low water is about 9 to
/// 13 and 21 to 1, high water 3 to 7 and 15 to 19 (`solvane_base::tide`): for a coast with a daily tide.
pub const TIMES: [&str; 7] = ["always", "day", "night", "dawn", "dusk", "low_water", "high_water"];
/// What it may ask of the sky. A storm is rain too; `clear` is neither fog nor rain nor snow.
pub const SKIES: [&str; 5] = ["fog", "rain", "storm", "clear", "snow"];

/// What the sky does over a spot, as far as `active` asks. The default is a clear sky.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sky {
    pub fog: bool,
    pub rain: bool,
    pub storm: bool,
    pub snow: bool,
}

impl Sky {
    fn is(self, word: &str) -> bool {
        match word {
            "fog" => self.fog,
            "rain" => self.rain,
            "storm" => self.storm,
            "snow" => self.snow,
            _ => !(self.fog || self.rain || self.storm || self.snow),
        }
    }
}

/// Whether somebody with these `active` times is out at `hour` (0..24) under `sky`.
pub fn out_at(active: &[String], hour: f32, sky: Sky) -> bool {
    let h = hour.rem_euclid(24.0);
    let holds = |word: &str| match word {
        "always" => true,
        "day" => (6.0..20.0).contains(&h),
        "night" => !(6.0..20.0).contains(&h),
        "dawn" => (4.0..8.0).contains(&h),
        "dusk" => (17.0..21.0).contains(&h),
        "low_water" => solvane_base::tide::low_water(h),
        "high_water" => solvane_base::tide::high_water(h),
        w => sky.is(w),
    };
    active.is_empty() || active.iter().any(|entry| entry.split_whitespace().all(holds))
}

/// Whether the sky has a say in these times.
pub fn asks_the_sky(active: &[String]) -> bool {
    active.iter().flat_map(|e| e.split_whitespace()).any(|w| SKIES.contains(&w))
}

/// The entries that no hour and no sky can meet as they are written.
pub fn time_faults(active: &[String]) -> Vec<String> {
    let known = |w: &str| TIMES.contains(&w) || SKIES.contains(&w);
    let wrong = active.iter().filter(|e| e.trim().is_empty() || !e.split_whitespace().all(known));
    wrong.map(|e| format!("active {e:?} (use {TIMES:?} and {SKIES:?})")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn times(entries: &[&str]) -> Vec<String> {
        entries.iter().map(|e| (*e).to_owned()).collect()
    }

    #[test]
    fn an_entry_is_enough_and_all_its_words_have_to_hold() {
        let (clear, fog) = (Sky::default(), Sky { fog: true, ..Sky::default() });
        let either = times(&["night", "fog"]);
        assert!(out_at(&either, 23., clear) && out_at(&either, 12., fog) && !out_at(&either, 12., clear));
        let both = times(&["night fog"]);
        assert!(out_at(&both, 23., fog) && !out_at(&both, 23., clear) && !out_at(&both, 12., fog));
        let fair = times(&["day clear"]);
        assert!(out_at(&fair, 12., clear) && !out_at(&fair, 12., fog));
        assert!(out_at(&[], 3., fog) && out_at(&times(&["always"]), 3., fog));
        assert!(asks_the_sky(&both) && !asks_the_sky(&times(&["night", "dusk"])));
    }

    #[test]
    fn a_word_nobody_knows_is_a_fault() {
        assert!(time_faults(&times(&["always", "night fog", "storm"])).is_empty());
        assert_eq!(time_faults(&times(&["noon", "night mist", " "])).len(), 3);
    }
}
