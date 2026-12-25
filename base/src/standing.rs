//! A condition on somebody's standing with a faction, for the data files: who
//! may take a quest, whom an army takes. What the tiers (`factions.json`) are
//! worth is the rules' to say.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StandingGate {
    pub faction: String,
    /// The lowest tier let in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
    /// The lowest tier kept out again: friends of this faction need not ask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under: Option<String>,
}

impl StandingGate {
    /// The tiers it names.
    pub fn tiers(&self) -> impl Iterator<Item = &String> {
        self.tier.iter().chain(&self.under)
    }

    /// Whether a standing of `score` is let in; `min` is where a tier begins.
    pub fn lets(&self, score: f32, min: impl Fn(&str) -> f32) -> bool {
        self.tier.as_ref().is_none_or(|t| score >= min(t))
            && self.under.as_ref().is_none_or(|t| score < min(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gate_has_a_lower_and_an_upper_end() {
        let min = |t: &str| if t == "low" { -499.0 } else { 100.0 };
        let gate = |tier: Option<&str>, under: Option<&str>| StandingGate {
            faction: "clans".into(),
            tier: tier.map(Into::into),
            under: under.map(Into::into),
        };
        let let_in = |g: StandingGate| [-900.0, -499.0, 0.0, 100.0].map(|s| g.lets(s, min));
        assert_eq!(let_in(gate(Some("low"), None)), [false, true, true, true]);
        assert_eq!(let_in(gate(None, Some("high"))), [true, true, true, false]);
        assert_eq!(
            let_in(gate(Some("low"), Some("high"))),
            [false, true, true, false]
        );
    }
}
