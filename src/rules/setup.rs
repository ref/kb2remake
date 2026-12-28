//! What a game is played by: the rules that may differ from those of 1993. They
//! are chosen for a new game, saved with it and stay until it ends.
//!
//! No behaviour of the rules changes without a field here.

use serde::{Deserialize, Serialize};

/// Every deliberate difference of the rules from 1993. A missing field of an old
/// saved game means the behaviour it was played with. For the first fields that is
/// `Default`, the modern rules; a rule added later names its old behaviour itself.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleSet {
    /// How many tiles around the hero sees. Enemies always notice him at 2.
    pub sight: u8,
    /// Bumping into an obstacle takes no move.
    pub free_bumps: bool,
    /// Looking at the army, the map or the cargo takes no move.
    pub free_looks: bool,
    /// A key without a meaning takes no move.
    pub free_stray_keys: bool,
    /// A troop that has acted does not act again after a visit to the reserve.
    pub one_act_a_round: bool,
    /// Scrolls and the wizard strengthen the troops of the player, not the enemies.
    #[serde(default = "as_in_1993")]
    pub own_weapons: bool,
    /// After a defeat the hero lands away from enemies and can walk to a town or
    /// a dwelling.
    #[serde(default = "as_in_1993")]
    pub safe_landing: bool,
    /// Castles and towns never cover a dwelling or a tunnel.
    #[serde(default = "as_in_1993")]
    pub clear_places: bool,
    /// The hero begins, and lands safely after a defeat, where he can walk to a town.
    #[serde(default = "as_in_1993")]
    pub town_in_reach: bool,
    /// When the dwellings of an island change, no weaker creatures move in.
    #[serde(default = "as_in_1993")]
    pub no_weaker_dwellings: bool,
    /// Nobody takes gold for what the player already has or does not get.
    #[serde(default = "as_in_1993")]
    pub honest_prices: bool,
    /// Exchanging troops with the guard or the reserve loses none.
    #[serde(default = "as_in_1993")]
    pub safe_exchange: bool,
    /// A wrong cell wastes no scroll, and just enough power is enough for a ritual.
    #[serde(default = "as_in_1993")]
    pub careful_magic: bool,
    /// Armies and the black mage leave the treasures and scrolls they walk over.
    #[serde(default = "as_in_1993")]
    pub kept_treasures: bool,
    /// The strength of very large troops is not cut, and the enemy knows how they have
    /// grown.
    #[serde(default = "as_in_1993")]
    pub full_strength: bool,
    /// Magic and blood raise a troop by what they give, never above the most a troop can
    /// have, and a scroll that would do nothing is kept.
    #[serde(default = "as_in_1993")]
    pub true_growth: bool,
    /// After a flight the turn stays with the flyer, and no second scroll may be cast.
    #[serde(default = "as_in_1993")]
    pub plain_flight: bool,
    /// Troops from a scroll or a guard count as an army.
    #[serde(default = "as_in_1993")]
    pub any_troops_fight: bool,
    /// An enemy castle may say any of its six taunts.
    #[serde(default = "as_in_1993")]
    pub sixth_taunt: bool,
    /// A town hires out all its workers at once.
    #[serde(default = "as_in_1993")]
    pub hire_all: bool,
    /// Very high leadership never turns into a low limit of troops.
    #[serde(default = "as_in_1993")]
    pub full_leadership: bool,
    /// Every troop has shields of its own, not one stock for its species on both sides.
    #[serde(default = "as_in_1993")]
    pub own_shields: bool,
}

/// The value of a rule that a saved game did not know yet.
fn as_in_1993() -> bool {
    false
}

pub const LEAST_SIGHT: u8 = 2;
pub const MOST_SIGHT: u8 = 6;

impl RuleSet {
    /// The same with values a hand-made file may not have.
    pub fn sound(self) -> Self {
        RuleSet { sight: self.sight.clamp(LEAST_SIGHT, MOST_SIGHT), ..self }
    }
    pub const CLASSIC: Self = RuleSet {
        sight: 2,
        free_bumps: false,
        free_looks: false,
        free_stray_keys: false,
        one_act_a_round: false,
        own_weapons: false,
        safe_landing: false,
        clear_places: false,
        town_in_reach: false,
        no_weaker_dwellings: false,
        honest_prices: false,
        safe_exchange: false,
        careful_magic: false,
        kept_treasures: false,
        full_strength: false,
        true_growth: false,
        plain_flight: false,
        any_troops_fight: false,
        sixth_taunt: false,
        hire_all: false,
        full_leadership: false,
        own_shields: false,
    };
    pub const MODERN: Self = RuleSet {
        sight: 4,
        free_bumps: true,
        free_looks: true,
        free_stray_keys: true,
        one_act_a_round: true,
        own_weapons: true,
        safe_landing: true,
        clear_places: true,
        town_in_reach: true,
        no_weaker_dwellings: true,
        honest_prices: true,
        safe_exchange: true,
        careful_magic: true,
        kept_treasures: true,
        full_strength: true,
        true_growth: true,
        plain_flight: true,
        any_troops_fight: true,
        sixth_taunt: true,
        hire_all: true,
        full_leadership: true,
        own_shields: true,
    };
}

impl Default for RuleSet {
    fn default() -> Self {
        Self::MODERN
    }
}

/// The pictures and letters of the whole screen.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Art {
    Original,
    New,
}

/// How a game is shown and led. It changes no rules, but every game remembers its
/// own, so that one of 1993 and a modern one can be played in turn.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub art: Art,
    /// Clicks lead the hero and the troops. Windows always take them.
    pub mouse: bool,
    /// See `look::hints`.
    pub hints: bool,
}

impl Look {
    pub const CLASSIC: Self = Look { art: Art::Original, mouse: false, hints: false };
    pub const MODERN: Self = Look { art: Art::New, mouse: true, hints: true };
}

/// Kept in the saved games. Those of older versions also hold the comfort of the
/// player here; it is no longer read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub rules: RuleSet,
}

impl Setup {
    pub const CLASSIC: Self = Setup { rules: RuleSet::CLASSIC };
    pub const MODERN: Self = Setup { rules: RuleSet::MODERN };
    /// The ready rules, in the order of the menu.
    pub const READY: [Self; 2] = [Self::CLASSIC, Self::MODERN];
}

#[cfg(test)]
mod tests {
    use super::super::testing::play_with;
    use super::super::*;
    use super::*;

    #[test]
    fn a_saved_game_keeps_its_setup_and_an_old_one_gets_the_modern_rules() {
        let game = Game::with_setup(0, 4, Setup::CLASSIC);
        let text = game.save();
        assert_eq!(Game::load(&text, 1).unwrap().setup, Setup::CLASSIC);
        let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
        old.as_object_mut().unwrap().remove("setup").expect("it is saved");
        assert_eq!(Game::load(&old.to_string(), 1).unwrap().setup, Setup::MODERN);
        // A rule that did not exist yet.
        let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
        old["setup"]["rules"].as_object_mut().unwrap().remove("one_act_a_round").unwrap();
        let rules = Game::load(&old.to_string(), 1).unwrap().setup.rules;
        assert_eq!(rules, RuleSet { one_act_a_round: true, ..RuleSet::CLASSIC });
        // Rules added later stay off in a game that was played without them.
        let mut old: serde_json::Value = serde_json::from_str(&Game::new(0, 4).save()).unwrap();
        let later = [
            "own_weapons",
            "safe_landing",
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
        for name in later {
            old["setup"]["rules"].as_object_mut().unwrap().remove(name).unwrap();
        }
        let rules = Game::load(&old.to_string(), 1).unwrap().setup.rules;
        assert_eq!(rules, before_later_rules());
    }

    /// The modern set as it was before the later rules.
    fn before_later_rules() -> RuleSet {
        RuleSet { own_weapons: false, safe_landing: false, clear_places: false, ..before_fair_rules() }
    }

    /// The modern set before the start, the dwellings and the prices were repaired.
    fn before_fair_rules() -> RuleSet {
        RuleSet {
            town_in_reach: false,
            no_weaker_dwellings: false,
            honest_prices: false,
            safe_exchange: false,
            careful_magic: false,
            ..before_colleague_rules()
        }
    }

    /// The modern set before the rules found in KB2 Continued.
    fn before_colleague_rules() -> RuleSet {
        RuleSet {
            kept_treasures: false,
            full_strength: false,
            true_growth: false,
            plain_flight: false,
            any_troops_fight: false,
            sixth_taunt: false,
            hire_all: false,
            full_leadership: false,
            own_shields: false,
            ..RuleSet::MODERN
        }
    }

    #[test]
    fn a_saved_game_keeps_its_look_and_an_old_one_has_none() {
        let mut game = Game::with_setup(0, 4, Setup::CLASSIC);
        game.look = Some(Look { hints: true, ..Look::CLASSIC });
        let text = game.save();
        assert_eq!(Game::load(&text, 1).unwrap().look, game.look);
        let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
        old.as_object_mut().unwrap().remove("look").expect("it is saved");
        assert_eq!(Game::load(&old.to_string(), 1).unwrap().look, None);
    }

    #[test]
    fn sight_follows_the_rules() {
        for sight in LEAST_SIGHT..=MOST_SIGHT {
            let setup = Setup { rules: RuleSet { sight, ..RuleSet::CLASSIC } };
            let mut game = Game::with_setup(3, 4, setup);
            let island = game.island;
            game.islands[island].forget();
            game.hero = (30, 30);
            game.look_around();
            let seen = (0..SIZE as i32).filter(|&x| game.map().is_seen((x, 30))).count();
            assert_eq!(seen, sight as usize * 2 + 1);
        }
    }

    /// The same random game must always go the same way. If a change of the code
    /// moves these numbers, it has changed the rules: that needs its own field in
    /// `RuleSet`, or a decision written down in `docs/decisions.md`.
    #[test]
    fn the_ready_sets_play_as_before() {
        let trace = |setup| {
            let mut sum = 0xcbf2_9ce4_8422_2325u64;
            for seed in [2, 5, 9] {
                let (game, _) = play_with(setup, seed as usize % 4, seed, 1500, true);
                let army = game.army.iter().flatten().map(|s| s.count as i64);
                let tiles = game.islands.iter().flat_map(|i| {
                    (0..SIZE as i32).flat_map(move |x| (0..SIZE as i32).map(move |y| i.tile((x, y)) as i64))
                });
                let state = [game.days, game.weeks, game.gold, game.hero.0, game.hero.1, game.leadership];
                for n in state.map(|n| n as i64).into_iter().chain(army).chain(tiles) {
                    sum = (sum ^ n as u64).wrapping_mul(0x0100_0000_01b3);
                }
            }
            sum
        };
        assert_eq!(
            [trace(Setup::CLASSIC), trace(Setup::MODERN)],
            [1_935_450_690_668_672_972, 3_863_758_002_686_831_238],
        );
        // Each later rule moves only the games that have it.
        assert_eq!(trace(Setup { rules: before_colleague_rules() }), 14_782_042_925_451_269_275);
        assert_eq!(trace(Setup { rules: before_fair_rules() }), 13_999_834_231_929_272_423);
        let rules = RuleSet { clear_places: false, ..before_fair_rules() };
        assert_eq!(trace(Setup { rules }), 795_248_855_792_861_266);
        assert_eq!(trace(Setup { rules: before_later_rules() }), 2_199_076_712_894_755_584);
    }
}
