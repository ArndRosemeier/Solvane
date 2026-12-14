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

/// A companion's standing order, as the HUD shows and gives it. Each is sent
/// as the party-chat line the companion already understands ([`Travel::hear`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Wait,
    Follow,
    FallBack,
}

impl Order {
    pub const ALL: [Order; 3] = [Order::Wait, Order::Follow, Order::FallBack];

    /// What the player says to give it (after "<name>, ").
    pub fn phrase(self) -> &'static str {
        match self {
            Order::Wait => "wait here",
            Order::Follow => "follow me",
            Order::FallBack => "fall back",
        }
    }

    /// The medallion's label.
    pub fn title(self) -> &'static str {
        match self {
            Order::Wait => "Wait here",
            Order::Follow => "Follow",
            Order::FallBack => "Fall back",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Order::Wait => "Stay on this spot and only fight what attacks them.",
            Order::Follow => "Come along and help with your fights.",
            Order::FallBack => "Stay by you and only defend themselves.",
        }
    }

    /// The pet panel's art for the same meaning (reuse before creating).
    pub fn icon(self) -> &'static str {
        match self {
            Order::Wait => "icons/menu/pet_stay.webp",
            Order::Follow => "icons/menu/pet_follow.webp",
            Order::FallBack => "icons/menu/pet_defensive.webp",
        }
    }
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

    pub(crate) fn order(&self) -> Order {
        if self.waiting {
            Order::Wait
        } else if self.defensive {
            Order::FallBack
        } else {
            Order::Follow
        }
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

    #[test]
    fn every_hud_order_is_heard_and_reads_back() {
        let mut travel = Travel::default();
        assert_eq!(travel.order(), Order::Follow);
        for order in Order::ALL {
            assert!(travel
                .hear("Bram", &format!("Bram, {}", order.phrase()))
                .is_some());
            assert_eq!(travel.order(), order);
            let icon = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("ui")
                .join(order.icon());
            assert!(icon.is_file(), "{}", icon.display());
        }
    }
}
