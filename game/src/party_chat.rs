//! Party messages travel as ordinary player intents and host events.
//! Request interpretation stays on the receiving companion.

pub const MAX_CHARS: usize = 120;

/// One line on the wire. Reject oversized messages instead of turning a
/// truncated sentence into a different request.
pub(crate) fn message(raw: &str) -> Option<String> {
    if raw.len() > MAX_CHARS * 4 || raw.chars().count() > MAX_CHARS {
        return None;
    }
    let text = raw.trim();
    if text.is_empty()
        || text.chars().any(|c| {
            c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
    {
        return None;
    }
    Some(text.to_owned())
}

/// Travel preference outside combat. Mutate only via Travel::hear.
#[derive(Default)]
pub(crate) struct Travel {
    waiting: bool,
    defensive: bool,
}

impl Travel {
    pub(crate) fn following(&self) -> bool {
        !self.waiting
    }

    pub(crate) fn assisting(&self) -> bool {
        !self.waiting && !self.defensive
    }

    pub(crate) fn hear(&mut self, name: &str, text: &str) -> Option<&'static str> {
        let (to, request) = text.split_once(',')?;
        if !to.trim().eq_ignore_ascii_case(name) {
            return None;
        }
        let request = request.trim().trim_end_matches(['.', '!']);
        if request.eq_ignore_ascii_case("wait here") {
            self.waiting = true;
            Some("I'll wait here unless I have to fight.")
        } else if request.eq_ignore_ascii_case("follow me") {
            self.waiting = false;
            self.defensive = false;
            Some("Right behind you.")
        } else if request.eq_ignore_ascii_case("fall back") {
            self.waiting = false;
            self.defensive = true;
            Some("I'll stay by you and defend myself.")
        } else if request.eq_ignore_ascii_case("help me") {
            self.waiting = false;
            self.defensive = false;
            Some("I'll help with your fight.")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn party_chat_bounds_and_addresses() {
        for bad in ["  ", "one\ntwo", "a\u{2028}b", "a\u{202e}b", "a\0b"] {
            assert_eq!(message(bad), None);
        }
        let full = "道".repeat(MAX_CHARS);
        assert_eq!(message(&full).as_ref(), Some(&full));
        assert_eq!(message(&(full + "a")), None);
        let mut travel = Travel::default();
        for other in [
            "Elara, wait here",
            "Bram, wait here?",
            "wait here",
            "Bram, don't wait here",
        ] {
            assert!(travel.hear("Bram", other).is_none());
            assert!(travel.following());
        }
        assert!(travel.hear("Bram", "BRAM, Wait here!").is_some());
        assert!(!travel.following());
        assert!(!travel.assisting());
        assert!(travel.hear("Bram", "Bram, fall back").is_some());
        assert!(travel.following() && !travel.assisting());
        assert!(travel.hear("Bram", "Bram, help me").is_some());
        assert!(travel.following() && travel.assisting());
        assert!(travel.hear("Bram", "Bram, follow me.").is_some());
        assert!(travel.following());
    }
}
