//! The guide and its review pages share one list. IDs survive changes to the
//! words, the order of the pages and the player's controls.

use crate::options::{Action as A, Keys};
use crate::top_bar::key_name;

// Keep the order, saved IDs and copy together. Resolve key names when read.
macro_rules! lessons {
    ($key:ident; $($lesson:ident => $id:literal, $title:literal, $first:expr, $second:expr;)+) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub(super) enum Lesson {
            $($lesson,)+
        }

        pub(super) const ALL: &[Lesson] = &[$(Lesson::$lesson,)+];

        impl Lesson {
            pub(super) fn id(self) -> &'static str {
                match self { $(Self::$lesson => $id,)+ }
            }

            pub(super) fn title(self) -> &'static str {
                match self { $(Self::$lesson => $title,)+ }
            }

            pub(super) fn lines(self, keys: &Keys) -> [String; 2] {
                let $key = |action| key_name(keys.get(action));
                match self { $(Self::$lesson => [$first.into(), $second.into()],)+ }
            }
        }
    };
}

lessons! {
    key;
    Move => "move", "Move and turn",
        format!("Move {}/{}. Turn {}/{}.", key(A::Forward), key(A::Back), key(A::TurnLeft), key(A::TurnRight)),
        format!("Hold {} to walk. {} jump. {} auto-run.", key(A::Walk), key(A::Jump), key(A::AutoRun));
    Camera => "camera", "Look around",
        "Left-drag to look. Right-drag to steer.",
        format!("Step sideways with {} or {}.", key(A::StepLeft), key(A::StepRight));
    Map => "map", "Find your bearings",
        format!("Open the map with {}. Scroll to zoom.", key(A::Map)),
        "Drag to find towns and their services.";
    Badge => "cinderwick_badge", "First job in Cinderwick",
        "Find Rissa Brass at the market scales.",
        "Pick “One Badge, Two Owners”, then Take it.";
    Talk => "talk", "Meet the locals",
        format!("Click a named person, or press {}.", key(A::Talk)),
        "At a shop, look for the Talk button.";
    Quest => "quest", "Ask about work",
        "Choose an available quest by level.",
        "Choose Take it to accept a quest.";
    Journal => "journal", "Follow a quest",
        format!("Open your journal with {}.", key(A::Journal)),
        "Pick a quest to see what to do next.";
    Faction => "faction", "Check your standing",
        format!("Press {} and choose Factions.", key(A::Journal)),
        "Better standing can lower shop prices.";
    Target => "target", "Size up a foe",
        format!("Click a foe or cycle foes with {}.", key(A::NextTarget)),
        "Blue is weaker, white equal, red deadly.";
    Attack => "attack", "Fight in range",
        format!("Press {} to toggle auto-attack.", key(A::AutoAttack)),
        "Click an ability or press its key.";
    Reserve => "reserve", "Pace your attacks",
        "Reserves refill faster near full.",
        "A burst now costs recovery time later.";
    Meditate => "meditate", "Catch your breath",
        "Click the beads to refill faster.",
        "Stay still and out of combat to meditate.";
    Loot => "loot", "Collect your spoils",
        "Step close and click a glinting body.",
        "Choose Take all. You get coin on kills.";
    Gear => "gear", "Equip an upgrade",
        format!("{} opens bags. A green ▲ marks upgrades.", key(A::Bags)),
        "Double-click gear to wear it.";
    Vendor => "vendor", "Buy and sell",
        format!("Click a merchant or press {} to trade.", key(A::Talk)),
        "Pick an item to see the deal first.";
    Bank => "bank", "Store valuables",
        format!("Press {} by a banker for your vault.", key(A::Talk)),
        "Click an item to move it in or out.";
    Inn => "inn", "Set a bind point",
        format!("At an inn, press {}. Pick Bind here.", key(A::Talk)),
        "You wake here when you release.";
    Train => "train", "Learn at your hall",
        format!("Press {} near your guild master.", key(A::Talk)),
        "Learn a skill or buy a scroll for later.";
    Learn => "learn", "Scribe a scroll",
        format!("Press {} to check the scroll's level.", key(A::Inventory)),
        "Once you qualify, click it to learn.";
    Bars => "bars", "Arrange your abilities",
        format!("Out of combat, press {} to edit bars.", key(A::ActionBars)),
        format!("Drag skills to slots. {} swaps bars.", key(A::SwitchBar));
    Rune => "rune", "Set a rune",
        format!("Press {}. Click a rune to set it.", key(A::Bags)),
        "Taken out, it comes back to your bags.";
    Augment => "augment", "Improve an ability",
        format!("Press {} and pick an ability.", key(A::Augments)),
        "Add an augment and Apply out of combat.";
    Pet => "pet", "Command your pet",
        "Pick a foe, then use Attack my target.",
        "On Passive your pet waits for orders.";
    Companion => "companion", "Travel with companions",
        "Find adventurers near class trainers.",
        format!("Press {} to recruit below your level.", key(A::Talk));
    Chat => "chat", "Talk to your party",
        "Click a group row to target. Enter chats.",
        "Ask by name, like “Bram, wait here”.";
    Exchange => "exchange", "Trade with a player",
        format!("Press {} near a player to trade.", key(A::Talk)),
        "Both must accept after any change.";
    Swim => "swim", "Watch your breath",
        format!("Hold {} to dive in deep water.", key(A::Dive)),
        format!("Hold {} to rise for air.", key(A::Jump));
    Climb => "climb", "Climb a wall",
        format!("Face the wall. Hold {} to climb.", key(A::Forward)),
        format!("Hold {} to climb back down.", key(A::Back));
    Lantern => "lantern", "Light the way",
        "Your belt lantern lights in the dark.",
        format!("Press {} to switch it on or off.", key(A::Lantern));
    Mechanism => "mechanism", "Explore a dungeon",
        format!("Click a lever or cache, or press {}.", key(A::Talk)),
        "Your party shares keys found inside.";
    Wonders => "wonders", "Seek a wonder",
        format!("Press {} for the Wonders of Veridia.", key(A::Wonders)),
        "Unknown pages hint where to explore.";
    Portal => "portal", "Open a portal",
        "Visit Way-Spires or Star-Circles first.",
        "Cast a portal, pick a place and enter.";
    Death => "death", "When you fall",
        "Wait for a friend to raise you or",
        "pick Release to wake at your bind point.";
    Recovery => "recovery", "Recover your coin",
        "Return to your grave or rent a room.",
        "Earning XP pays down your Ashen debt.";
    Settings => "settings", "Change your controls",
        format!("Press {} for Settings, then Controls.", key(A::Settings)),
        "Pick an action and press its new key.";
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::Controls;
    use std::collections::BTreeSet;

    #[test]
    fn lessons_have_unique_ids_and_fit_the_guide() {
        let keys = Controls::default().keys();
        let mut ids = BTreeSet::new();
        for &lesson in ALL {
            assert!(
                !lesson.id().is_empty() && ids.insert(lesson.id()),
                "{lesson:?}"
            );
            assert!(
                (1..=24).contains(&lesson.title().chars().count()),
                "{lesson:?}"
            );
            for line in lesson.lines(&keys) {
                assert!(
                    (1..=44).contains(&line.chars().count()),
                    "{lesson:?} {line}"
                );
            }
        }
    }

    #[test]
    fn lessons_follow_both_sides_of_a_key_swap() {
        let mut controls = Controls::default();
        let before = controls.keys();
        controls.bind(A::Map, before.get(A::ActionBars));
        let after = controls.keys();
        for (lesson, action, swapped) in [
            (Lesson::Map, A::Map, A::ActionBars),
            (Lesson::Bars, A::ActionBars, A::Map),
        ] {
            let old = key_name(before.get(action));
            let new = key_name(before.get(swapped));
            assert_ne!(old, new);
            assert_eq!(
                lesson.lines(&after)[0],
                lesson.lines(&before)[0].replace(&old, &new)
            );
        }
    }
}
