//! What belongs to the player and not to a game: the look, the mouse, the hints,
//! the sound, the speed, and the rules chosen last. Kept beside the saved games.

use crate::first_language;
use crate::lang::Language;
use crate::rules::Setup;
use crate::rules::setup::{Art, Look, RuleSet};
use crate::saves::store;
use serde::{Deserialize, Serialize};

/// How fast the hero walks and a battle is shown.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Pace {
    Normal,
    Fast,
    Instant,
}

impl Pace {
    pub fn factor(self) -> f32 {
        match self {
            Pace::Normal => 1.0,
            Pace::Fast => 2.5,
            Pace::Instant => 1000.0,
        }
    }
}

pub const LOUDEST: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub language: Language,
    /// This, the mouse and the hints are those of the game played last: see `Look`.
    pub art: Art,
    /// Clicks lead the hero and the troops. Windows always take them.
    pub mouse: bool,
    /// See `look::hints`.
    pub hints: bool,
    pub sound: bool,
    /// `1..=LOUDEST`.
    pub volume: u8,
    pub pace: Pace,
    pub fullscreen: bool,
    /// For the next new game and the test battles.
    pub setup: Setup,
    /// The player's own rules, kept while a game with ready ones is played.
    pub own_rules: RuleSet,
    /// The look chosen together with them.
    pub own_look: Look,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            language: Language::English,
            art: Art::New,
            mouse: true,
            hints: true,
            sound: true,
            volume: 5,
            pace: Pace::Normal,
            fullscreen: false,
            setup: Setup::MODERN,
            own_rules: RuleSet::MODERN,
            own_look: Look::MODERN,
        }
    }
}

const FILE: &str = "settings.cfg";

/// Rules added after settings had been written, while one switch turned all the small
/// faults together. A rule added now is simply off in the own rules of old settings.
const LATER_FAULTS: [&str; 15] = [
    "clear_places",
    "town_in_reach",
    "no_weaker_dwellings",
    "honest_prices",
    "safe_exchange",
    "careful_magic",
    "kept_treasures",
    "full_strength",
    "true_growth",
    "plain_flight",
    "any_troops_fight",
    "sixth_taunt",
    "hire_all",
    "full_leadership",
    "own_shields",
];

impl Prefs {
    pub fn look(&self) -> Look {
        Look { art: self.art, mouse: self.mouse, hints: self.hints }
    }
    pub fn set_look(&mut self, look: Look) {
        (self.art, self.mouse, self.hints) = (look.art, look.mouse, look.hints);
    }
    /// Before the player has chosen anything: the usual values in the language of the system.
    fn first() -> Self {
        Prefs { language: first_language::of_system(), ..Self::default() }
    }
    /// Without a file, or with a spoilt one, everything is as at the first start.
    pub fn read() -> Self {
        let text = store::read(FILE).unwrap_or_default();
        let mut prefs = Self::parse(&text).unwrap_or_else(Self::first);
        // A browser fills the screen only after a key or a click.
        prefs.fullscreen &= cfg!(not(target_arch = "wasm32"));
        prefs.volume = prefs.volume.clamp(1, LOUDEST);
        prefs.setup.rules = prefs.setup.rules.sound();
        prefs.own_rules = prefs.own_rules.sound();
        prefs
    }
    fn parse(text: &str) -> Option<Self> {
        let mut file: serde_json::Value = serde_json::from_str(text).ok()?;
        // They follow the others of that switch.
        for rules in ["/setup/rules", "/own_rules"] {
            if let Some(rules) = file.pointer_mut(rules).and_then(|r| r.as_object_mut())
                && let Some(others) = rules.get("own_weapons").cloned()
            {
                for added in LATER_FAULTS {
                    rules.entry(added).or_insert(others.clone());
                }
            }
        }
        serde_json::from_value(file).ok()
    }
    /// A folder that cannot be written must not stop the game.
    pub fn write(&self) {
        let text = serde_json::to_string_pretty(self).expect("plain values can be written");
        let _ = store::write(FILE, &text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_or_empty_file_gets_the_usual_values() {
        let prefs: Prefs = serde_json::from_str("{}").unwrap();
        assert_eq!(prefs, Prefs::default());
        let prefs: Prefs = serde_json::from_str(r#"{"sound": false, "gone": 5}"#).unwrap();
        assert_eq!(prefs, Prefs { sound: false, ..Prefs::default() });
    }

    #[test]
    fn a_rule_added_to_a_switch_follows_the_switch() {
        for chosen in [RuleSet::CLASSIC, RuleSet::MODERN] {
            let prefs = Prefs { setup: Setup { rules: chosen }, own_rules: chosen, ..Prefs::default() };
            let mut old = serde_json::to_value(prefs).unwrap();
            for rules in ["/setup/rules", "/own_rules"] {
                let rules = old.pointer_mut(rules).unwrap().as_object_mut().unwrap();
                for added in LATER_FAULTS {
                    rules.remove(added).expect("it is written");
                }
            }
            assert_eq!(Prefs::parse(&old.to_string()), Some(prefs));
        }
    }

    #[test]
    fn a_file_with_the_former_comfort_can_be_read() {
        let old = r#"{"art": "Original", "setup": {"rules": {"sight": 3}, "comfort": {"map_mouse": false}}}"#;
        let prefs: Prefs = serde_json::from_str(old).unwrap();
        // Rules added later are off, as in a saved game.
        let rules = RuleSet { sight: 3, free_bumps: true, free_looks: true, free_stray_keys: true, one_act_a_round: true, ..RuleSet::CLASSIC };
        let setup = Setup { rules };
        assert_eq!(prefs, Prefs { art: Art::Original, setup, ..Prefs::default() });
    }
}
