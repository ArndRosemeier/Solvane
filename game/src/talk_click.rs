//! A click on a named person does what the Talk key does by them (quest
//! givers, vendors, bankers, innkeepers, trainers, recruits). The key
//! stays; the click is the more natural way in.
//!
//! The click is resolved late in a frame (the world pick); the person
//! handlers read it at the start of the next, like the UI's own clicks.
//! The person clicked stays the one talked to while they are in reach,
//! even with another nearer (two keepers at one counter).

/// What a click on a person leaves for the next frame.
#[derive(Clone, Debug, Default)]
pub struct TalkClick {
    /// The person last clicked, kept while in reach.
    chosen: Option<String>,
    /// A click that stands in for one press of the Talk key.
    pressed: bool,
}

impl TalkClick {
    /// A click landed on person `id`, in reach.
    pub fn clicked(&mut self, id: &str) {
        self.chosen = Some(id.to_owned());
        self.pressed = true;
    }

    /// True once after a click: a press of the Talk key for the people.
    pub fn take_press(&mut self) -> bool {
        std::mem::take(&mut self.pressed)
    }

    /// The person to talk to among those in reach (`(distance, id)`): the
    /// one clicked while still in reach, else the nearest. Out of reach,
    /// the clicked one is forgotten.
    pub fn near<'a>(
        &mut self,
        in_reach: impl IntoIterator<Item = (f32, &'a str)>,
    ) -> Option<String> {
        self.near_before_inspection(in_reach, || None)
    }

    /// Between conversations, let a closer inscription or discovery have
    /// the key. Retain the selected person for the next press after reading.
    pub fn near_before_inspection<'a>(
        &mut self,
        in_reach: impl IntoIterator<Item = (f32, &'a str)>,
        inspection: impl FnOnce() -> Option<f32>,
    ) -> Option<String> {
        let mut nearest: Option<(f32, &str)> = None;
        let mut chosen_here = false;
        for (d, id) in in_reach {
            chosen_here |= self.chosen.as_deref() == Some(id);
            if nearest.is_none_or(|(n, _)| d < n) {
                nearest = Some((d, id));
            }
        }
        if !chosen_here {
            self.chosen = None;
            self.pressed = false;
        }
        let (distance, id) = nearest?;
        if !self.pressed && inspection().is_some_and(|d| d < distance) {
            return None;
        }
        self.chosen.clone().or_else(|| Some(id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clicked_person_stays_while_in_reach_and_one_click_is_one_press() {
        let mut t = TalkClick::default();
        assert_eq!(t.near([(2.0, "maren"), (1.0, "bo")]).as_deref(), Some("bo"));
        t.clicked("maren");
        assert_eq!(
            t.near([(2.0, "maren"), (1.0, "bo")]).as_deref(),
            Some("maren")
        );
        assert!(t.take_press());
        assert!(!t.take_press(), "a click presses once");
        // Walked off from Maren: the nearest again, and she is forgotten.
        assert_eq!(t.near([(1.0, "bo")]).as_deref(), Some("bo"));
        assert_eq!(t.near([(2.0, "maren"), (1.0, "bo")]).as_deref(), Some("bo"));
        assert_eq!(t.near([]), None);
    }
}
